// The ship as one sees it, inside and out: the model of the crate vela goes to the card once, as one mesh whose corners know which part they belong to; each frame says
// where the parts are (`frame`), and ship.vert puts them there. Also the person and what they wear where there is no air.

use fang::color::Color;
use fang::math::{Quat, Vec3};
use fangvk::mesh::Vertex;
use vela::{gear, solid, Joint, State};
use worldlib::mats::{MAT_CARGLASS, MAT_CARPAINT, MAT_INDOOR, MAT_SKIN};

use crate::shape::{corner, ring, Shape};

// The colour's alpha, as things.frag reads it (and shape.rs PLAIN: a stone, a person outside).
const INDOORS: u8 = 128; // what light falls on it is in its colour
const PAINT: u8 = 215; // clear coat: the sky is mirrored in it
const SATIN: u8 = 238;

pub const LIFT: f32 = 2.0; // the ship's middle, about which it turns, is so high over its pads
const PARTS: usize = 96;
pub const FRAME: usize = 4 * (2 + 2 * PARTS + 1); // the numbers the shaders get about it each frame (hold.glsl)

pub struct Vessel {
    joints: Vec<Joint>,
    pub solid: Shape, // empty once they are on the card
    pub glass: Shape,
    pub hold: Vec<u32>, // what hold.glsl walks through
}

impl Vessel {
    pub fn new() -> Vessel {
        let inside = vela::inside::parts().len();
        let parts = vela::parts();
        let mut v = Vessel { joints: Vec::new(), solid: Shape::new(), glass: Shape::new(), hold: solid::words(&parts) };
        for (k, part) in parts.iter().enumerate() {
            let j = match v.joints.iter().position(|j| *j == part.joint) {
                Some(j) => j,
                None => {
                    v.joints.push(part.joint);
                    v.joints.len() - 1
                }
            };
            let indoors = k + inside >= parts.len() || part.joint == Joint::DoorLeft || part.joint == Joint::DoorRight;
            for (from, to) in [(&part.solid, &mut v.solid), (&part.glass, &mut v.glass)] {
                let first = to.verts.len() as u32;
                for c in from.v.iter() {
                    let s = |k: f32| (k * 127.0).max(-127.0).min(127.0) as i8;
                    let n = c.n;
                    let tint = (c.tint * 100.0 + 0.5).max(0.0).min(255.0) as u8;
                    to.verts.push(Vertex { pos: [c.p.x, c.p.y, c.p.z], normal: [s(n.x), s(n.y), s(n.z), 0], color: [c.mat, tint, c.grain | if indoors { 4 } else { 0 }, j as u8] });
                }
                to.index.extend(from.i.iter().map(|i| i + first));
            }
        }
        assert!(v.joints.len() <= PARTS, "the ship has more moving parts than the shaders have room for");
        v
    }

    // Where a look from `s` along `way` (unit), both in the ship's frame, meets a solid part of it that does not move: how far on, and the place (hold.glsl `past_ship`).
    pub fn struck(&self, s: Vec3, way: Vec3) -> Option<(f32, Vec3)> {
        let ([nx, ny, nz], from) = (solid::SIZE, solid::FROM);
        let mut t = 0.0f32;
        while t < 400.0 {
            let p = s + way * t;
            let g = [(p.x - from[0]) / solid::CELL, (p.y - from[1]) / solid::CELL, (p.z - from[2]) / solid::CELL];
            if g[0] >= 0.0 && g[1] >= 0.0 && g[2] >= 0.0 && g[0] < nx as f32 && g[1] < ny as f32 && g[2] < nz as f32 {
                let word = self.hold[(g[2] as usize * ny + g[1] as usize) * nx + g[0] as usize];
                let d = (word & 255) as f32 / 255.0 * solid::FAR;
                if d < 0.06 {
                    return Some((t, p));
                }
                t += (d * 0.7).max(0.03);
            } else {
                t += 0.5;
            }
        }
        None
    }

    // How far a place is from the solid parts, about, metres.
    fn off(&self, p: Vec3) -> f32 {
        let ([nx, ny, nz], from) = (solid::SIZE, solid::FROM);
        let g = [(p.x - from[0]) / solid::CELL, (p.y - from[1]) / solid::CELL, (p.z - from[2]) / solid::CELL];
        if !(g[0] >= 0.0 && g[1] >= 0.0 && g[2] >= 0.0 && g[0] < nx as f32 && g[1] < ny as f32 && g[2] < nz as f32) {
            return solid::FAR;
        }
        (self.hold[(g[2] as usize * ny + g[1] as usize) * nx + g[0] as usize] & 255) as f32 / 255.0 * solid::FAR
    }

    // Which way its skin faces there.
    pub fn faces(&self, p: Vec3) -> Vec3 {
        let k = 0.2;
        let on = |v: Vec3| self.off(p + v * k) - self.off(p - v * k);
        let n = Vec3::new(on(Vec3::new(1.0, 0.0, 0.0)), on(Vec3::new(0.0, 1.0, 0.0)), on(Vec3::new(0.0, 0.0, 1.0)));
        if n.length() > 0.01 { n.normalized() } else { Vec3::new(0.0, 1.0, 0.0) }
    }

    // `at`: the ship's middle from the eye; `lamps`: how strong the cabin's are, 0 to 1; `dials`: speed, height over the ground, thrust and legs, for the instruments.
    pub fn frame(&self, at: Vec3, q: Quat, state: &State, lamps: f32, dials: [f32; 4]) -> [f32; FRAME] {
        let mut out = [0.0f32; FRAME];
        let low = at - q.rotate(Vec3::new(0.0, LIFT, 0.0));
        out[..8].copy_from_slice(&[q.x, q.y, q.z, q.w, low.x, low.y, low.z, lamps]);
        for (j, joint) in self.joints.iter().enumerate().take(PARTS) {
            let p = gear::pose(*joint, state);
            out[8 + 8 * j..16 + 8 * j].copy_from_slice(&[p.turned.x, p.turned.y, p.turned.z, p.turned.w, p.at.x, p.at.y, p.at.z, if p.seen { 1.0 } else { 0.0 }]);
        }
        out[FRAME - 4..].copy_from_slice(&dials);
        out
    }

    // The fire of the engines: a box round each jet, in which flame.frag sees it. `much`: 0 to 1, and over that with the booster.
    pub fn flames(&self, at: Vec3, q: Quat, much: f32, out: &mut Vec<Vertex>) {
        if much < 0.03 {
            return;
        }
        let long = 1.2 + 7.5 * much.min(1.0) + 4.0 * (much - 1.0).max(0.0); // (flame.frag `long_`)
        for side in [-1.0f32, 1.0] {
            let (lo, hi) = (Vec3::new(3.15 * side - 1.3, 2.46 - LIFT - 1.3, 8.05), Vec3::new(3.15 * side + 1.3, 2.46 - LIFT + 1.3, 8.05 + long));
            let told = Color::rgb(if side > 0.0 { 255 } else { 0 }, (much * 102.0).min(255.0) as u8, 0);
            let mut all: Vec<Vertex> = Vec::new();
            for axis in 0..3 {
                for top in [false, true] {
                    let of = |u: bool, v: bool| {
                        let on = match axis { 0 => [top, u, v], 1 => [u, top, v], _ => [u, v, top] };
                        Vec3::new(if on[0] { hi.x } else { lo.x }, if on[1] { hi.y } else { lo.y }, if on[2] { hi.z } else { lo.z })
                    };
                    let k = if top { 1.0 } else { -1.0 };
                    let n = match axis { 0 => Vec3::new(k, 0.0, 0.0), 1 => Vec3::new(0.0, k, 0.0), _ => Vec3::new(0.0, 0.0, k) };
                    for (u, v) in [(false, false), (true, false), (true, true), (false, false), (true, true), (false, true)] {
                        all.push(corner(of(u, v), n, told, 0));
                    }
                }
            }
            placed(&all, at, q, out);
        }
    }
}

fn linear(c: u8) -> f32 {
    fang::math::exp2(2.2 * fang::math::log2((c as f32 / 255.0).max(0.001)))
}
fn stored(v: f32) -> u8 {
    (fang::math::exp2(fang::math::log2(v.max(0.0001).min(1.0)) / 2.2) * 255.0 + 0.5) as u8
}

// The light of the cabin on a person, from the ship's pads and axes: its lamps (ship.frag LAMP), and the day.
fn cabin(p: Vec3, n: Vec3) -> [f32; 3] {
    let mut l = [0.20f32, 0.18, 0.155];
    for z in [-4.36f32, -2.34, -0.72, 1.06, 3.35, 5.57] {
        for x in [-0.95f32, 0.95] {
            let to = Vec3::new(x, 3.43, z) - p;
            let far = to.length().max(0.2);
            let on = (n.dot(to) / far * 0.72 + 0.28).max(0.0) * 0.34 / (0.35 + far * far);
            for (k, c) in [1.0f32, 0.84, 0.64].iter().enumerate() {
                l[k] += c * on;
            }
        }
    }
    l
}

fn dress(v: &mut Vertex) {
    let m = v.normal[3] as u8;
    let p = Vec3::new(v.pos[0], v.pos[1], v.pos[2]);
    let n = Vec3::new(v.normal[0] as f32, v.normal[1] as f32, v.normal[2] as f32) * (1.0 / 127.0);
    v.normal[3] = 0;
    v.color[3] = if m & MAT_INDOOR != 0 {
        let l = cabin(p, n);
        for k in 0..3 {
            v.color[k] = stored(linear(v.color[k]) * l[k]);
        }
        INDOORS
    } else if m == MAT_CARPAINT || m == MAT_CARGLASS {
        PAINT
    } else {
        SATIN
    };
    v.pos[1] -= LIFT;
}

// Turned and moved into place, from the eye.
fn placed(from: &[Vertex], at: Vec3, q: Quat, out: &mut Vec<Vertex>) {
    out.reserve(from.len());
    let (x, y, z) = (q.rotate(Vec3::new(1.0, 0.0, 0.0)), q.rotate(Vec3::new(0.0, 1.0, 0.0)), q.rotate(Vec3::new(0.0, 0.0, 1.0)));
    for v in from.iter() {
        let p = at + x * v.pos[0] + y * v.pos[1] + z * v.pos[2];
        let n = x * v.normal[0] as f32 + y * v.normal[1] as f32 + z * v.normal[2] as f32;
        let s = |k: f32| k.max(-127.0).min(127.0) as i8;
        out.push(Vertex { pos: [p.x, p.y, p.z], normal: [s(n.x), s(n.y), s(n.z), v.normal[3]], color: v.color });
    }
}

// The corners of the person that starship's Pilot has made, in the frame `at` and `q`; aboard, the cabin's lamps fall on them (then the frame is the ship's, at its pads).
// Whoever looks out of their `own_eyes` does not see the head. Where there is no air they wear `gloves`.
pub fn person(from: &[Vertex], at: Vec3, q: Quat, aboard: bool, head: Vec3, own_eyes: bool, gloves: bool, out: &mut Vec<Vertex>) {
    let mut made = Vec::with_capacity(from.len());
    for t in from.chunks_exact(3) {
        let hides = |v: &Vertex| own_eyes && v.pos[1] > head.y - 0.27 && (v.pos[0] - head.x).abs() < 0.34 && (v.pos[2] - head.z).abs() < 0.34;
        if t.iter().any(hides) {
            continue;
        }
        for v in t.iter() {
            let mut v = *v;
            // (the skin that is not about the head: the hands, wherever they swing)
            if gloves && v.normal[3] == MAT_SKIN as i8 && (Vec3::new(v.pos[0], v.pos[1], v.pos[2]) - head).length() > 0.24 {
                v.color = [96, 104, 116, 255];
            }
            made.push(v);
        }
    }
    for v in made.iter_mut() {
        if aboard {
            v.normal[3] = MAT_INDOOR as i8;
            dress(v);
            v.pos[1] += LIFT;
        } else {
            v.normal[3] = 0;
            v.color[3] = crate::shape::PLAIN;
        }
    }
    placed(&made, at, q, out);
}

// A helmet: where there is no air one wears it. A pane all round, and a collar, turned as the head is (`turn`: its right, up and ahead).
pub fn helmet(head: Vec3, turn: [Vec3; 3], at: Vec3, q: Quat, solid: &mut Vec<Vertex>, glass: &mut Vec<Vertex>) {
    let [x, y, z] = turn;
    let mut ball = Shape::new();
    let tint = Color::rgb(120, 170, 200);
    let mut rings = Vec::new();
    for k in 0..13 {
        let a = -1.05 + k as f32 / 12.0 * (1.05 + 1.5708);
        rings.push(ring(fang::math::sin(a), if k == 12 { 0.0 } else { fang::math::cos(a) }, tint));
    }
    ball.turned(head, y, x, z, (0.205, 0.195), &rings, 20, 0.0, 1, true, PAINT);
    let mut collar = Shape::new();
    let white = Color::rgb(196, 200, 206);
    collar.turned(head - y * 0.175, y, x, z, (1.0, 1.0), &[ring(-0.035, 0.10, white), ring(-0.03, 0.135, white), ring(0.02, 0.13, white), ring(0.03, 0.10, white)], 20, 0.0, 1, true, SATIN);
    for (shape, out) in [(&ball, glass), (&collar, solid)] {
        let all: Vec<Vertex> = shape.index.iter().map(|i| shape.verts[*i as usize]).collect();
        placed(&all, at, q, out);
    }
}

