// Shapes made of rings round an axis (a tree, a cactus, a stone, the hull of the ship), as indexed corners for things.vert.

use fang::color::Color;
use fang::math::{cos, sin, Vec3, TWO_PI};
use fangvk::mesh::Vertex;

pub const PLAIN: u8 = 255; // the colour's alpha, as things.frag reads it

pub struct Shape {
    pub verts: Vec<Vertex>,
    pub index: Vec<u32>,
}

fn snorm(v: f32) -> i8 {
    (v.max(-1.0).min(1.0) * 127.0) as i8
}

// A corner. A normal of length 0 says that the triangle's own is to be used.
pub fn corner(p: Vec3, n: Vec3, c: Color, kind: u8) -> Vertex {
    Vertex { pos: [p.x, p.y, p.z], normal: [snorm(n.x), snorm(n.y), snorm(n.z), 0], color: [c.r, c.g, c.b, kind] }
}

// One ring: how far along the axis, how wide, and its colour.
#[derive(Clone, Copy)]
pub struct Ring {
    pub up: f32,
    pub wide: f32,
    pub color: Color,
}

pub fn ring(up: f32, wide: f32, color: Color) -> Ring {
    Ring { up: up, wide: wide, color: color }
}

impl Shape {
    pub fn new() -> Shape {
        Shape { verts: Vec::new(), index: Vec::new() }
    }

    // Rings of `sides` corners round the axis from `foot` along `up`, `a` and `b` across it; `size` scales up and across. A ring of width 0 is one corner.
    // `uneven` moves the corners in and out by that part, out of `seed`. With `round` the corners have normals (a hull), else the faces are flat.
    pub fn turned(&mut self, foot: Vec3, up: Vec3, a: Vec3, b: Vec3, size: (f32, f32), rings: &[Ring], sides: u32, uneven: f32, seed: u32, round: bool, kind: u8) {
        let mut h = seed;
        let mut before: Option<(u32, bool)> = None; // where the last ring starts, and whether it is a point
        for i in 0..rings.len() {
            let r = rings[i];
            let start = self.verts.len() as u32;
            let point = r.wide <= 0.0;
            // how the outline leans here: the mean of the pieces before and after
            let (p, q) = (rings[if i > 0 { i - 1 } else { 0 }], rings[(i + 1).min(rings.len() - 1)]);
            let (du, dw) = ((q.up - p.up) * size.0, (q.wide - p.wide) * size.1);
            for k in 0..(if point { 1 } else { sides }) {
                let t = (k as f32 + if i % 2 == 1 && !round { 0.5 } else { 0.0 }) / sides as f32 * TWO_PI;
                h = h.wrapping_mul(1664525).wrapping_add(1013904223);
                let k = 1.0 + uneven * (((h >> 16) & 255) as f32 / 127.5 - 1.0);
                let out = a * cos(t) + b * sin(t);
                let place = foot + up * (r.up * size.0) + out * (r.wide * size.1 * k);
                let n = if !round {
                    Vec3::ZERO
                } else if point {
                    up * (if i == 0 { -1.0 } else { 1.0 })
                } else {
                    (out * du - up * dw).normalized()
                };
                self.verts.push(corner(place, n, r.color, kind));
            }
            if let Some((s, was_point)) = before {
                for k in 0..sides {
                    let l = (k + 1) % sides;
                    if !was_point && !point {
                        self.index.extend_from_slice(&[s + k, s + l, start + l, s + k, start + l, start + k]);
                    } else if point && !was_point {
                        self.index.extend_from_slice(&[s + k, s + l, start]);
                    } else if !point {
                        self.index.extend_from_slice(&[s, start + l, start + k]);
                    }
                }
            }
            before = Some((start, point));
        }
    }
}
