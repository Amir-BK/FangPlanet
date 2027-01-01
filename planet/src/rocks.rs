// Stones: a dozen shapes made out of numbers when the program starts (blocks broken along planes, slabs, weathered boulders, sharp ejecta, split rocks), where they
// lie, and the lists of them that are drawn (shaders/rock_thing.*). A shape is a function of the direction from its middle, so its three levels of detail are one
// and the same rock, and the coarse ones have the slopes of the fine one.
//
// Where they lie is worked out cell by cell of a lattice over each face of the cube, from the seed and the body's ground alone, never from the corners of a square:
// so squares of every level agree. A square lists the stones that are large enough to be seen at the distances at which it is drawn (`least`).

use fang::color::Color;
use fang::math::{cos, sin, Vec3};
use fangvk::compute::DrawerId;
use fangvk::gpu::{Gpu, GroveDraw, MeshId, OWN_FLOATS};
use fangvk::mesh::{corners_once, GroveInstance, Vertex};

use crate::d3::{mix, smooth, D3};
use crate::globe::Globe;
use crate::ground::{cell_hash, next, noise, part, Site};
use crate::patch::{self, Key, DEEPEST};
use crate::stream::Streamer;

pub const KINDS: usize = 12;
const LEVELS: [usize; 3] = [14, 7, 3]; // quads along a side of the cube that a shape is sampled on: 2352, 588 and 108 triangles
pub const ROOM: usize = 40000; // records a frame

const REACH: f64 = 380.0; // a stone of a metre is seen up to so many metres
const FARTHEST: f64 = 900.0;
const MIDDLING: f64 = 0.55; // metres across: what is smaller is listed by the finest squares alone,
const LARGE: f64 = 1.5; // and what is smaller than this by the two finest levels
const SMALLEST: f64 = 0.32; // below this a stone is a pebble
const NEAR: [f32; 2] = [17.0, 23.0]; // widths of a stone away from the eye at which its finest shape gives way to the next,
const MIDDLE: [f32; 2] = [55.0, 75.0]; // and that to the coarsest

// One stone of a square.
#[derive(Clone, Copy)]
pub struct Rock {
    pub foot: Vec3, // on the ground, from the square's middle
    pub size: f32,  // metres across
    pub kind: u8,   // which shape
    pub turn: u8,
    pub seed: u8,
    pub sink: u8,        // the part of its height that is in the ground, of 255
    pub slope: [f32; 2], // how the ground leans: its normal along east and north
    pub ground: Color,   // the ground round it (the planet's)
    pub stone: u8,       // the planet: how red (desert); the moon: how bright the ground is with what was thrown out
    pub corner: u16,     // of the square: whose ground it stands on (patch.rs, for the shade)
}

impl Rock {
    // Metres from the eye at which it is gone.
    pub fn end(&self) -> f32 {
        if (self.size as f64) < SMALLEST { 12.0 + 260.0 * self.size } else { (self.size as f64 * REACH).min(FARTHEST) as f32 }
    }

    // How high it stands out of the ground, metres.
    pub fn high(&self) -> f32 {
        self.size * height(self.kind as usize) * (1.0 - self.sink as f32 / 255.0)
    }
}

// ---- the shapes --------------------------------------------------------------------------------------------------------

// How high a shape is for its width, about (the vertex shader gets the exact figure of each).
fn height(kind: usize) -> f32 {
    match family(kind) {
        Family::Block => 0.70,
        Family::Slab => 0.36,
        Family::Round => 0.66,
        Family::Ejecta => 0.75,
        Family::Split => 0.58,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Family {
    Block,
    Slab,
    Round,
    Ejecta,
    Split,
}

fn family(kind: usize) -> Family {
    match kind {
        0 | 1 | 2 => Family::Block,
        3 | 4 => Family::Slab,
        5 | 6 | 7 => Family::Round,
        8 | 9 => Family::Ejecta,
        _ => Family::Split,
    }
}

// A plane that cuts a piece: everything further along `n` than `h` is gone. `fresh`: a break that has not weathered.
#[derive(Clone, Copy)]
struct Cut {
    n: D3,
    h: f64,
    fresh: bool,
}

// A piece of a shape: a star round its own middle.
struct Piece {
    cuts: Vec<Cut>,
    boxed: f64, // 2 a ball, more a box
    hard: f64,  // how sharp the edges of the cuts are
    aspect: D3,
    at: D3,
    seed: u32,
    rough: [f64; 3], // lumps, ridges, fine unevenness
}

fn roll(h: &mut u32) -> f64 {
    *h = next(*h);
    part(*h)
}

fn any_way(h: &mut u32) -> D3 {
    loop {
        let v = D3::new(roll(h) * 2.0 - 1.0, roll(h) * 2.0 - 1.0, roll(h) * 2.0 - 1.0);
        let l = v.length();
        if l > 0.15 && l < 1.0 {
            return v * (1.0 / l);
        }
    }
}

impl Piece {
    // How far its surface is from its middle in the direction d, before it is squashed; and the part of that which a fresh break makes.
    fn radius(&self, d: D3) -> (f64, f64) {
        let p = self.boxed;
        let mut base = (d.x.abs().powf(p) + d.y.abs().powf(p) + d.z.abs().powf(p)).powf(-1.0 / p);
        if p > 2.5 {
            base *= 1.04;
        }
        // the soft minimum of the ball and the planes: edges that are sharp but not knives
        let k = self.hard;
        let mut sum = base.powf(-k);
        let mut fresh = 0.0;
        for c in self.cuts.iter() {
            let a = d.dot(c.n);
            if a > 0.05 {
                let t = (a / c.h).powf(k);
                sum += t;
                if c.fresh {
                    fresh += t;
                }
            }
        }
        let mut r = sum.powf(-1.0 / k);
        let lumps = noise(d * 1.7, self.seed) + 0.5 * noise(d * 3.6, self.seed ^ 0x11);
        let ridge = 1.0 - noise(d * 2.9, self.seed ^ 0x22).abs() * 2.0;
        let fine = noise(d * 7.5, self.seed ^ 0x33) + 0.5 * noise(d * 15.0, self.seed ^ 0x44);
        r *= 1.0 + self.rough[0] * lumps + self.rough[1] * (ridge.max(0.0) * ridge.max(0.0) - 0.35) + self.rough[2] * fine;
        (r.max(0.2), fresh / sum)
    }

    fn point(&self, d: D3) -> D3 {
        let r = self.radius(d).0;
        D3::new(d.x * r * self.aspect.x, d.y * r * self.aspect.y, d.z * r * self.aspect.z) + self.at
    }

    // The slope at a direction, from the function itself: `eps` radians to either side.
    fn normal(&self, d: D3, eps: f64) -> D3 {
        let (a, b) = d.ground();
        let u = self.point((d + a * eps).unit()) - self.point((d - a * eps).unit());
        let v = self.point((d + b * eps).unit()) - self.point((d - b * eps).unit());
        let n = u.cross(v).unit();
        if n.dot(self.point(d) - self.at) < 0.0 { -n } else { n }
    }

    // How much a place sticks out: 1 on a sharp edge or corner.
    fn edge(&self, d: D3, n: D3) -> f64 {
        let here = self.point(d);
        let (a, b) = d.ground();
        let mut out = 0.0;
        for way in [a, -a, b, -b] {
            out += (-n.dot((self.point((d + way * 0.09).unit()) - here).unit())).max(0.0);
        }
        (out * 0.9 - 0.08).max(0.0).min(1.0)
    }

    // How much of the sky a place of the surface sees: less in hollows and under what stands out.
    fn open(&self, d: D3, n: D3) -> f64 {
        let here = self.point(d);
        let (a, b) = d.ground();
        let mut hidden = 0.0;
        for i in 0..8 {
            let t = i as f32 * 0.7854;
            let way = a * cos(t) as f64 + b * sin(t) as f64;
            for &far in [0.16, 0.42].iter() {
                let q = self.point((d + way * far).unit()) - here;
                hidden += n.dot(q.unit()).max(0.0);
            }
        }
        (1.0 - hidden / 16.0 * 3.2).max(0.25)
    }
}

fn pieces(kind: usize) -> Vec<Piece> {
    let mut h = 0x9d2c5680u32.wrapping_add((kind as u32).wrapping_mul(0x6c078965));
    let fam = family(kind);
    let piece = |h: &mut u32, many: u32, deep: (f64, f64), boxed: f64, hard: f64, aspect: D3, rough: [f64; 3]| {
        let mut cuts = Vec::new();
        for i in 0..many {
            let mut n = any_way(h);
            if fam == Family::Slab && i < 2 {
                // its two beds, not quite level
                n = (D3::new(0.0, if i == 0 { 1.0 } else { -1.0 }, 0.0) + n * 0.16).unit();
            } else if fam == Family::Block && i < 3 {
                // joints across each other
                let axis = match i { 0 => D3::new(0.0, 1.0, 0.0), 1 => D3::new(1.0, 0.0, 0.0), _ => D3::new(0.0, 0.0, 1.0) };
                n = (axis + n * 0.25).unit();
            }
            cuts.push(Cut { n: n, h: mix(deep.0, deep.1, roll(h)), fresh: i % 4 == 1 });
        }
        // and small pieces knocked off its corners and edges
        for i in 0..7 {
            cuts.push(Cut { n: any_way(h), h: mix(0.72, 0.98, roll(h)) * if boxed > 2.5 { 0.94 } else { 1.0 }, fresh: i % 6 == 1 });
        }
        Piece { cuts: cuts, boxed: boxed, hard: hard, aspect: aspect, at: D3::ZERO, seed: next(*h), rough: rough }
    };
    let w = |h: &mut u32| 0.85 + 0.3 * roll(h);
    match fam {
        Family::Block => {
            let a = D3::new(w(&mut h), 0.72 * w(&mut h), 0.86 * w(&mut h));
            vec![piece(&mut h, 9, (0.42, 0.88), 6.0, 60.0, a, [0.028, 0.014, 0.011])]
        }
        Family::Slab => {
            let a = D3::new(1.15 * w(&mut h), 0.40 * w(&mut h), 0.85 * w(&mut h));
            vec![piece(&mut h, 9, (0.46, 0.86), 6.0, 56.0, a, [0.032, 0.016, 0.012])]
        }
        Family::Round => {
            let a = D3::new(w(&mut h), 0.68 * w(&mut h), 0.9 * w(&mut h));
            vec![piece(&mut h, 7, (0.56, 0.94), 2.6, 30.0, a, [0.066, 0.026, 0.015])]
        }
        Family::Ejecta => {
            let a = D3::new(1.25 * w(&mut h), 0.78 * w(&mut h), 0.70 * w(&mut h));
            vec![piece(&mut h, 11, (0.34, 0.90), 2.4, 56.0, a, [0.060, 0.034, 0.018])]
        }
        Family::Split => {
            // two halves of one block, a little apart, each with the face of the break
            let a = D3::new(1.05 * w(&mut h), 0.65 * w(&mut h), 0.9 * w(&mut h));
            let same = h;
            let break_ = (D3::new(1.0, 0.18, 0.0) + any_way(&mut h) * 0.2).unit();
            let mut out = Vec::new();
            for side in 0..2 {
                let mut k = same;
                let mut p = piece(&mut k, 10, (0.66, 0.96), if kind == KINDS - 1 { 2.4 } else { 4.0 }, 30.0, a, [0.045, 0.018, 0.012]);
                let n = if side == 0 { break_ } else { -break_ };
                p.cuts.push(Cut { n: n, h: 0.07, fresh: true });
                p.at = D3::new(-n.x * 0.085, if side == 0 { 0.0 } else { -0.05 }, -n.z * 0.085 + if side == 0 { 0.03 } else { -0.03 });
                out.push(p);
            }
            out
        }
    }
}

// A step across a face of the cube that gives about equal angles.
fn across(i: usize, n: usize) -> f64 {
    if i == 0 {
        -1.0
    } else if i == n {
        1.0
    } else {
        let a = (i as f32 / n as f32 * 2.0 - 1.0) * 0.7853982;
        (sin(a) / cos(a)) as f64
    }
}

struct Made {
    levels: Vec<(Vec<Vertex>, Vec<u32>)>,
    high: f32, // of a width
}

fn make(kind: usize) -> Made {
    let pieces = pieces(kind);
    // its width and its middle, from the surface itself
    let (mut lo, mut hi) = (D3::new(9.0, 9.0, 9.0), D3::new(-9.0, -9.0, -9.0));
    let each = |n: usize, f: &mut dyn FnMut(usize, [D3; 4])| {
        for face in 0..6 {
            for j in 0..n {
                for i in 0..n {
                    let d = |i: usize, j: usize| {
                        let (a, b) = (across(i, n), across(j, n));
                        match face {
                            0 => D3::new(1.0, a, b),
                            1 => D3::new(-1.0, b, a),
                            2 => D3::new(b, 1.0, a),
                            3 => D3::new(a, -1.0, b),
                            4 => D3::new(a, b, 1.0),
                            _ => D3::new(b, a, -1.0),
                        }
                        .unit()
                    };
                    f(face, [d(i, j), d(i + 1, j), d(i, j + 1), d(i + 1, j + 1)]);
                }
            }
        }
    };
    for p in pieces.iter() {
        each(LEVELS[0], &mut |_, q| {
            for d in q {
                let v = p.point(d);
                lo = D3::new(lo.x.min(v.x), lo.y.min(v.y), lo.z.min(v.z));
                hi = D3::new(hi.x.max(v.x), hi.y.max(v.y), hi.z.max(v.z));
            }
        });
    }
    let wide = (hi.x - lo.x).max(hi.z - lo.z);
    let middle = (lo + hi) * 0.5;
    let k = 1.0 / wide;
    let mut levels = Vec::new();
    for (level, &quads) in LEVELS.iter().enumerate() {
        // (a split one has two pieces: each of them coarser, so that it costs what the others do)
        let n = if pieces.len() > 1 { (quads * 5 / 7).max(2) } else { quads };
        let eps = 0.35 / n as f64;
        let mut verts = Vec::new();
        for p in pieces.iter() {
            let corner = |d: D3| {
                let at = (p.point(d) - middle) * k;
                // the fine surface's slopes, over what one corner stands for
                let mut sum = p.normal(d, 0.018) * 1.0;
                let (a, b) = d.ground();
                let round = if level == 0 { 0.006 } else { eps };
                for way in [a, -a, b, -b] {
                    sum = sum + p.normal((d + way * round).unit(), 0.018) * if level == 0 { 0.12 } else { 0.55 };
                }
                let normal = sum.unit();
                // (two pieces hide from each other what the break shows)
                let mut open = p.open(d, p.normal(d, 0.03));
                if pieces.len() > 1 {
                    let inner = p.cuts[p.cuts.len() - 1];
                    open *= 1.0 - 0.45 * smooth(0.5, 0.9, d.dot(inner.n));
                }
                let byte = |v: f64| (v.max(0.0).min(1.0) * 255.0) as u8;
                let snorm = |v: f64| (v.max(-1.0).min(1.0) * 127.0) as i8;
                Vertex { pos: [at.x as f32, at.y as f32, at.z as f32], normal: [snorm(normal.x), snorm(normal.y), snorm(normal.z), snorm(p.radius(d).1)], color: [byte(open), byte(p.edge(d, p.normal(d, 0.03))), 0, 255] }
            };
            // (every corner is shared by up to four squares of the cube's faces: worked out once)
            let mut known: Vec<(u64, Vertex)> = Vec::new();
            each(n, &mut |_, q| {
                let mut c = [Vertex { pos: [0.0; 3], normal: [0; 4], color: [0; 4] }; 4];
                for i in 0..4 {
                    let key = (q[i].x.to_bits() ^ q[i].y.to_bits().rotate_left(21) ^ q[i].z.to_bits().rotate_left(42)).wrapping_mul(0x9e3779b97f4a7c15);
                    c[i] = match known.binary_search_by(|e| e.0.cmp(&key)) {
                        Ok(at) => known[at].1,
                        Err(at) => {
                            let v = corner(q[i]);
                            known.insert(at, (key, v));
                            v
                        }
                    };
                }
                // split along the shorter diagonal: breaks stay straight
                let far = |a: Vertex, b: Vertex| (0..3).fold(0.0f32, |s, i| s + (a.pos[i] - b.pos[i]) * (a.pos[i] - b.pos[i]));
                let order: [usize; 6] = if far(c[0], c[3]) < far(c[1], c[2]) { [0, 1, 3, 0, 3, 2] } else { [0, 1, 2, 1, 3, 2] };
                for i in order {
                    verts.push(c[i]);
                }
            });
        }
        let (once, index) = corners_once(&verts);
        levels.push((once, index));
    }
    Made { levels: levels, high: ((hi.y - lo.y) * k) as f32 }
}

// ---- where they lie -----------------------------------------------------------------------------------------------------

// Cells along a side of a finest square: both bodies have cells of about 18 m.
fn cells(globe: &Globe) -> i32 {
    match globe {
        Globe::Planet(_) => 4,
        Globe::Moon(_) => 2,
    }
}

// The smallest stone that a square of this level lists.
fn least(level: u32) -> f64 {
    if level >= DEEPEST { SMALLEST } else if level + 1 == DEEPEST { MIDDLING } else { LARGE }
}
pub const FIRST: u32 = DEEPEST - 2; // coarser squares have no stones: they are further off than any is seen

// A stone before it is put on the ground: where in its cell, and what it is.
#[derive(Clone, Copy)]
struct Spot {
    s: f64, // 0 to 1 across the cell
    t: f64,
    size: f64,
    h: u32,
    torn: f64, // how much was thrown out where it lies, 0 to 1 (from the ground as every level has it)
}

// How many stones a place wants, 0 to 1: where something has been thrown out, on the crests of rims, and at the foot of slopes.
fn wanted(globe: &Globe, d: D3) -> (f64, Site) {
    let site = globe.site_for(d, 0.0);
    let (e, n) = d.ground();
    let far = 14.0 / globe.radius();
    let (mut sum, mut steep) = (0.0, 0.0f64);
    for way in [e, -e, n, -n] {
        let h = globe.site_for((d + way * far).unit(), 0.0).height;
        sum += h;
        steep = steep.max((h - site.height).abs() / 14.0);
    }
    let hollow = sum / 4.0 - site.height; // below 0: a crest
    let rim = smooth(0.5, 2.6, -hollow);
    let foot = smooth(0.4, 2.0, hollow) * smooth(0.18, 0.5, steep);
    let much = match globe {
        Globe::Moon(_) => 0.30 + 0.40 * site.fresh + 0.45 * rim + 0.40 * foot,
        Globe::Planet(_) => {
            if site.over < 0.6 {
                0.0
            } else {
                let bare = site.barren.max(site.fresh);
                (0.035 + 0.30 * bare + 0.16 * site.dry + 0.16 * smooth(0.25, 0.7, steep) + 0.55 * foot + 0.20 * rim * bare.max(site.dry)) * (1.0 - 0.6 * smooth(0.5, 0.9, site.wood))
            }
        }
    };
    (much, site)
}

const MOST: f64 = 0.75; // no place wants more: cells whose roll is higher are not looked at

// The groups of a cell: a large stone or a few, with smaller and smaller ones gathered round.
fn gathered(globe: &Globe, key: Key, cx: i32, cy: i32, per_face: i32, out: &mut Vec<Spot>) -> Option<Site> {
    let mut h = cell_hash(key.face, cx, cy, globe.seed() ^ 0x70c5);
    let first = roll(&mut h);
    if first >= MOST {
        return None;
    }
    let (s, t) = (0.2 + 0.6 * roll(&mut h), 0.2 + 0.6 * roll(&mut h));
    let u = |c: i32, k: f64| (c as f64 + k) / per_face as f64 * 2.0 - 1.0;
    let (much, site) = wanted(globe, patch::direction(key.face, u(cx, s), u(cy, t)));
    let much = much.min(MOST);
    if first >= much {
        return None;
    }
    let cell = globe.radius() * 1.5708 / per_face as f64;
    // few large, many small
    let mut size = (0.62 / (1.0 - roll(&mut h) * 0.985).powf(0.55)).min(match globe {
        Globe::Moon(_) => 5.0,
        Globe::Planet(_) => 4.2,
    });
    if first > much * 0.6 {
        size = size.min(1.3); // some groups are of small ones only
    }
    let torn = if matches!(globe, Globe::Moon(_)) { site.fresh } else { site.barren.max(site.fresh) * 0.6 };
    let mut put = |s: f64, t: f64, size: f64, h: u32| out.push(Spot { s: s.max(0.02).min(0.98), t: t.max(0.02).min(0.98), size: size, h: h, torn: torn });
    put(s, t, size, next(h));
    let many = 3 + (size * 3.5) as u32 + (much * 6.0) as u32;
    for _ in 0..many {
        let r = (0.55 + 1.9 * roll(&mut h).powf(1.4)) * size.max(0.9) / cell;
        let a = roll(&mut h) as f32 * 6.2831853;
        let q = roll(&mut h);
        let small = (size * (0.06 + 0.42 * q * q * q)).max(0.12 + 0.2 * roll(&mut h));
        put(s + r * cos(a) as f64, t + r * sin(a) as f64, small, next(h));
    }
    // and what has split off them, lying against their feet
    if size > 0.9 {
        for _ in 0..(6 + (size * 4.0) as u32) {
            let r = (0.46 + 0.38 * roll(&mut h)) * size / cell;
            let a = roll(&mut h) as f32 * 6.2831853;
            let q = roll(&mut h);
            put(s + r * cos(a) as f64, t + r * sin(a) as f64, 0.08 + 0.22 * q * q, next(h));
        }
    }
    Some(site)
}

// The stones and pebbles of a square. `on`: the ground at a place of the square (s, t from 0 to 1) on the triangles that are drawn, and the site there.
// `ground`: the middle of the square.
pub fn scatter<O: Fn(f64, f64) -> (D3, D3, usize)>(globe: &Globe, key: Key, sites: &[Site], middle: D3, on: &O, out: &mut Vec<Rock>) {
    if key.level < FIRST {
        return;
    }
    let alive = matches!(globe, Globe::Planet(_));
    let each = cells(globe) << (DEEPEST - key.level);
    let per_face = each << key.level;
    let smallest = least(key.level);
    let mut spots: Vec<Spot> = Vec::new();
    let place = |s: f64, t: f64, size: f64, h: u32, torn: f64, out: &mut Vec<Rock>| {
        let (at, normal, k) = on(s, t);
        let site = &sites[k];
        if site.over < if site.stream < 4.0 { -1.6 } else { 0.25 } {
            return;
        }
        let up = at.unit();
        let (e, n) = up.ground();
        let mut q = h;
        let r = roll(&mut q);
        // the shapes: on rims and what was thrown out lie sharp ones, on old ground the worn ones
        let sharp = if alive { 0.5 * torn } else { 0.22 + 0.5 * torn };
        let kind = if r < sharp {
            [8, 9, 0, 10][(roll(&mut q) * 3.999) as usize]
        } else {
            [0, 1, 2, 3, 4, 5, 6, 7, 5, 6, 7, 11, 1, 2][(roll(&mut q) * 13.999) as usize]
        };
        // (a split pebble would look like a coffee bean)
        let kind = if size < SMALLEST && kind >= 10 { kind - 6 } else { kind };
        let sink = 0.18 + 0.24 * roll(&mut q) * if size > 1.0 { 1.0 } else { 0.8 };
        let dry = smooth(0.3, 0.7, site.dry);
        let turn = (q >> 9) as u8;
        out.push(Rock {
            corner: k as u16, foot: (at - middle).small(), size: size as f32, kind: kind as u8, turn: turn, seed: (next(q) >> 16) as u8,
            sink: (sink * 255.0) as u8, slope: [normal.dot(e) as f32, normal.dot(n) as f32], ground: soil(site, at),
            stone: ((if alive { dry } else { site.fresh }) * 255.0) as u8,
        });
    };
    let n = each as f64;
    for j in 0..each {
        for i in 0..each {
            let (cx, cy) = (key.x as i32 * each + i, key.y as i32 * each + j);
            spots.clear();
            gathered(globe, key, cx, cy, per_face, &mut spots);
            // and single ones anywhere
            let mut h = cell_hash(key.face, cx, cy, globe.seed() ^ 0x1a7e);
            for _ in 0..4 {
                let often = if alive { 0.05 } else { 0.5 };
                let (r, s, t, q) = (roll(&mut h), roll(&mut h), roll(&mut h), roll(&mut h));
                if r < often {
                    spots.push(Spot { s: s, t: t, size: SMALLEST + 0.75 * q * q * q, h: next(h), torn: 0.0 });
                }
            }
            // in a river and along it the stream has left the large ones
            if alive {
                for _ in 0..9 {
                    let (r, s, t, q) = (roll(&mut h), roll(&mut h), roll(&mut h), roll(&mut h));
                    let (_, _, k) = on((i as f64 + s) / n, (j as f64 + t) / n);
                    let beyond = sites[k].stream;
                    if r < 0.42 * smooth(4.0, 1.0, beyond) * smooth(-5.0, -0.5, beyond).max(0.2) {
                        spots.push(Spot { s: s, t: t, size: 0.40 + 1.9 * q * q * q, h: next(h), torn: 0.0 });
                    }
                }
            }
            for spot in spots.iter() {
                if spot.size < smallest {
                    continue;
                }
                let (s, t) = ((i as f64 + spot.s) / n, (j as f64 + spot.t) / n);
                if alive {
                    // stones do not lie in every wood and field
                    let (_, _, k) = on(s, t);
                    let site = &sites[k];
                    if site.wood > 0.85 && spot.size < 1.0 {
                        continue;
                    }
                }
                place(s, t, spot.size, spot.h, spot.torn, out);
            }
        }
    }
    if key.level < DEEPEST {
        return;
    }
    // pebbles, where nothing grows that would hide them: a lattice of about 1.2 m
    let many = if alive { 56 } else { 30 };
    for j in 0..many {
        for i in 0..many {
            let mut h = cell_hash(key.face, key.x as i32 * many + i, key.y as i32 * many + j, globe.seed() ^ 0x9eb1);
            let r = roll(&mut h);
            if r > 0.62 {
                continue;
            }
            let (s, t) = ((i as f64 + roll(&mut h)) / many as f64, (j as f64 + roll(&mut h)) / many as f64);
            let (at, _, k) = on(s, t);
            let site = &sites[k];
            let bare = if alive { smooth(0.35, 0.65, site.dry).max(site.barren).max(site.fresh) * 0.75 } else { 1.0 };
            // (they lie in drifts)
            let drift = 0.10 + 0.52 * smooth(-0.15, 0.35, noise(at * 0.13, 0x51));
            if r > drift * bare {
                continue;
            }
            let q = roll(&mut h);
            place(s, t, 0.05 + (SMALLEST - 0.06) * q * q * q, next(h), 0.0, out);
        }
    }
    // the largest first: a far square's list can be left as soon as the rest is too small to be seen
    out.sort_by(|a, b| b.size.partial_cmp(&a.size).unwrap_or(std::cmp::Ordering::Equal));
}

// The colour of the ground there, about as ground.frag has it, as its square root (bytes are too coarse for dark colours as they are).
fn soil(s: &Site, at: D3) -> Color {
    let mixed = |a: [f64; 3], b: [f64; 3], t: f64| [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)];
    let big = (0.5 + 1.2 * noise(at * 0.012, 0x77)).max(0.0).min(1.0);
    let mut c = mixed([0.088, 0.142, 0.030], [0.190, 0.215, 0.055], big);
    c = mixed(c, [0.050, 0.062, 0.022], smooth(0.25, 0.7, s.wood));
    c = mixed(c, mixed([0.50, 0.29, 0.125], [0.62, 0.41, 0.20], big), smooth(0.30, 0.70, s.dry));
    c = mixed(c, mixed([0.155, 0.140, 0.135], [0.27, 0.245, 0.225], big), smooth(0.25, 0.75, s.barren));
    c = mixed(c, [0.50, 0.47, 0.43], 0.72 * smooth(0.12, 0.85, s.fresh));
    let b = |v: f64| (v.max(0.0).sqrt() * 255.0).min(255.0) as u8;
    Color::rgb(b(c[0]), b(c[1]), b(c[2]))
}

// The largest group's large stone within `within` metres of a direction: where it lies. For a place to look at one (places.rs).
pub fn boulder(globe: &Globe, near: D3, within: f64) -> (D3, f64) {
    let per_face = cells(globe) << DEEPEST;
    let mut best = (0.0, near);
    let close = 1.0 - (within / globe.radius()) * (within / globe.radius()) * 0.5;
    let mut spots = Vec::new();
    for face in 0..6 {
        for cy in 0..per_face {
            for cx in 0..per_face {
                let u = |c: i32, k: f64| (c as f64 + k) / per_face as f64 * 2.0 - 1.0;
                if patch::direction(face, u(cx, 0.5), u(cy, 0.5)).dot(near) < close {
                    continue;
                }
                spots.clear();
                gathered(globe, Key { face: face, level: DEEPEST, x: 0, y: 0 }, cx, cy, per_face, &mut spots);
                if let Some(s) = spots.first() {
                    if s.size > best.0 {
                        best = (s.size, patch::direction(face, u(cx, s.s), u(cy, s.t)));
                    }
                }
            }
        }
    }
    (best.1, best.0)
}

// ---- drawing ------------------------------------------------------------------------------------------------------------

struct ShapeOf {
    levels: [(MeshId, u32); 3],
    high: f32,
}

pub struct Rocks {
    shapes: Vec<ShapeOf>,
    lists: Vec<Vec<GroveInstance>>, // by shape and level
    pub drawn: usize,
}

impl Rocks {
    // `Gpu::grove_reserve` has to have made room for ROOM records beside the woods' (woods.rs).
    pub fn new(gpu: &mut Gpu) -> Result<Rocks, String> {
        let hands: Vec<_> = (0..KINDS).map(|k| std::thread::spawn(move || make(k))).collect();
        let mut shapes = Vec::new();
        for h in hands {
            let made = h.join().map_err(|_| "a stone did not come out".to_string())?;
            let mut levels = [(0 as MeshId, 0u32); 3];
            for (l, (verts, index)) in made.levels.iter().enumerate() {
                levels[l] = (gpu.upload_shape(verts, index)?, index.len() as u32);
            }
            shapes.push(ShapeOf { levels: levels, high: made.high });
        }
        Ok(Rocks { shapes: shapes, lists: (0..KINDS * 3).map(|_| Vec::new()).collect(), drawn: 0 })
    }

    fn sort(&mut self, gpu: &Gpu, s: &Streamer, solid: f32) {
        for l in self.lists.iter_mut() {
            l.clear();
        }
        let mut left = ROOM;
        self.drawn = 0;
        for d in s.draws.iter() {
            let (rocks, reach) = s.stones(d.node);
            if rocks.is_empty() {
                continue;
            }
            let middle = d.at.small();
            let closest = middle.length() - reach;
            if closest > FARTHEST as f32 || !gpu.in_view(middle, reach) {
                continue;
            }
            let (from, to) = (d.from * solid * 255.0, d.to * solid * 255.0);
            for r in rocks.iter() {
                let end = r.end();
                // (end falls with the size all the way down, pebbles too)
                if end < closest {
                    break;
                }
                let foot = middle + r.foot;
                let far = foot.length();
                if far >= end || (far > r.size * 3.0 && !gpu.in_view(foot, r.size)) {
                    continue;
                }
                if left < 2 {
                    return;
                }
                // it goes into the ground at the end of what it is seen from
                let whole = ((end - far) / (0.18 * end)).min(1.0);
                let away = far / r.size;
                let pebble = (r.size as f64) < SMALLEST;
                // the level, and with which part of the dots the next one takes over
                let (first, t) = if pebble {
                    (1, ((away - NEAR[0]) / (NEAR[1] - NEAR[0])).max(0.0).min(1.0))
                } else if away < MIDDLE[0] {
                    (0, ((away - NEAR[0]) / (NEAR[1] - NEAR[0])).max(0.0).min(1.0))
                } else {
                    (1, ((away - MIDDLE[0]) / (MIDDLE[1] - MIDDLE[0])).min(1.0))
                };
                let cut = (to - (to - from) * t) as u8;
                let ground = r.ground;
                for (level, a, b) in [(first, from as u8, cut), (first + 1, cut, to as u8)] {
                    if a >= b {
                        continue;
                    }
                    left -= 1;
                    self.drawn += 1;
                    let angle = r.turn as f32 * (6.2831853 / 256.0);
                    self.lists[r.kind as usize * 3 + level].push(GroveInstance {
                        foot: [foot.x, foot.y, foot.z, r.size * whole],
                        form: [cos(angle), sin(angle), r.slope[0], r.slope[1]],
                        leaf: [ground.r, ground.g, ground.b, a],
                        bark: [r.stone, r.sink, r.seed, b],
                    });
                }
            }
        }
    }

    // `solid`: the part of the dots that the body's ground has (the moon comes out of its picture). `own`: the frame's constants. After begin_frame.
    pub fn draw(&mut self, gpu: &mut Gpu, painter: DrawerId, s: &Streamer, solid: f32, own: &[f32; OWN_FLOATS]) {
        self.sort(gpu, s, solid);
        // the finest first: they are the nearest, and hide the others
        for level in 0..3 {
            for k in 0..KINDS {
                let list = &self.lists[k * 3 + level];
                if let Some(first) = if list.is_empty() { None } else { gpu.grove_load(list) } {
                    let (mesh, verts) = self.shapes[k].levels[level];
                    let mut o = *own;
                    o[3] = self.shapes[k].high;
                    gpu.paint_grove(painter, &GroveDraw { shape: mesh, verts: verts, blades: 0, first: first, count: list.len() as u32, time: 0.0 }, &o);
                }
            }
        }
    }
}
