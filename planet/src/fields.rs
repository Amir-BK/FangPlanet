// Grass and wheat as they stand in a field: patches of some hundred blades, each blade a curve that its own weight and the wind bend (blade.vert). A patch is one
// record. The blades of a shape are in such an order that the first so many of them are spread evenly over it: what is further away keeps fewer, which are wider,
// and none of them goes from one picture to the next. Their colour is that of the ground under them (ground.frag has the same two functions), so a field goes on
// in its own colour where the last blades end.

use fang::color::Color;
use fang::math::Vec3;
use fangvk::mesh::Vertex;
use worldlib::mats::MAT_GRASS;

use crate::d3::{smooth, D3};
use crate::ground::part;

pub const GRASS: usize = 0;
pub const WHEAT: usize = 1;
pub const KINDS: usize = 2;
pub const FINE: usize = 3; // how many shapes of each: with every bend, with one, and plain triangles
pub const BLADES: usize = 960; // in a patch near the eye
pub const SIDE: i32 = 48; // patches along a side of a finest square
pub const WIDE: f64 = 1.54; // metres from one to the next: 74 m / SIDE
pub const LEAN: f32 = 1.6; // the steepest ground that a record can tell, metres a metre

// One patch: its middle from the square's, metres.
#[derive(Clone, Copy)]
pub struct Sward {
    pub foot: Vec3,
    pub tall: f32,
    pub lean: [u8; 2], // how the ground rises along the patch's two sides: 128 is level, 0 and 255 are LEAN
    pub kind: u8,
    pub turn: u8,
    pub rank: u8,
    pub much: u8, // the share of its blades that stand
    pub color: Color,
}

pub fn power(v: f32, p: f32) -> f32 {
    fang::math::exp2(fang::math::log2(v) * p)
}

// ---- the colours of the ground, as ground.frag has them -----------------------------------------------------------------

fn dice(x: i32, y: i32, z: i32) -> f32 {
    let on = |v: i32| (v as u32).wrapping_mul(1664525).wrapping_add(1013904223);
    let (mut x, mut y, mut z) = (on(x), on(y), on(z));
    x = x.wrapping_add(y.wrapping_mul(z));
    y = y.wrapping_add(z.wrapping_mul(x));
    z = z.wrapping_add(x.wrapping_mul(y));
    x ^= x >> 16;
    y ^= y >> 16;
    z ^= z >> 16;
    x.wrapping_add(y.wrapping_mul(z)) as f32 * (1.0 / 4294967295.0)
}

// air.glsl's noise(), to the same numbers.
fn noise(p: D3) -> f32 {
    let (fx, fy, fz) = (p.x.floor(), p.y.floor(), p.z.floor());
    let (ix, iy, iz) = (fx as i32, fy as i32, fz as i32);
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v, w) = (ease((p.x - fx) as f32), ease((p.y - fy) as f32), ease((p.z - fz) as f32));
    let along = |j: i32, k: i32| {
        let (a, b) = (dice(ix, iy + j, iz + k), dice(ix + 1, iy + j, iz + k));
        a + (b - a) * u
    };
    let level = |k: i32| {
        let (a, b) = (along(0, k), along(1, k));
        a + (b - a) * v
    };
    let (a, b) = (level(0), level(1));
    a + (b - a) * w
}

fn fbm(p: D3, n: usize) -> f32 {
    let (mut p, mut sum, mut a, mut all) = (p, 0.0, 0.5, 0.0);
    for _ in 0..n {
        sum += a * noise(p);
        all += a;
        p = D3::new(-0.80 * p.y - 0.60 * p.z, 0.80 * p.x + 0.36 * p.y - 0.48 * p.z, 0.60 * p.x - 0.48 * p.y + 0.64 * p.z) * 2.03;
        a *= 0.5;
    }
    sum / all
}

// The colour at a place, metres from the planet's middle, of a kind on ground that is so dry.
pub fn tone(kind: usize, p: D3, dry: f64) -> Color {
    let (big, mid) = (fbm(p * 0.006, 3), noise(p * 0.045));
    let mix = |a: [f32; 3], b: [f32; 3], t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
    let ease = |a: f32, b: f32, x: f32| smooth(a as f64, b as f64, x as f64) as f32;
    let c = if kind == WHEAT {
        mix([0.370, 0.270, 0.100], [0.560, 0.410, 0.180], ease(0.32, 0.66, big * 0.6 + mid * 0.4))
    } else {
        let c = mix([0.088, 0.142, 0.030], [0.190, 0.215, 0.055], ease(0.30, 0.72, big + (mid - 0.5) * 0.3));
        mix(c, [0.30, 0.25, 0.09], ease(0.05, 0.45, dry as f32) * 0.75)
    };
    // (tree.frag takes a colour to the power of 2.2)
    let byte = |v: f32| (power(v, 1.0 / 2.2) * 255.0 + 0.5) as u8;
    Color::rgb(byte(c[0]), byte(c[1]), byte(c[2]))
}

// ---- the shapes ---------------------------------------------------------------------------------------------------------

struct Blade {
    root: [f32; 2],
    high: f32, // of the patch's height
    bend: f32, // 0 to 1
    wide: f32, // of the widest
    way: u8,   // which way it falls, 256ths of a circle
    own: u8,
    part: f32, // 0 grass, 1 a stalk with an ear, 0.5 a leaf of the stalk's
}

// `steps`, along a blade: how far up (1 the tip; a beard goes beyond it) and how far to the side, of its width.
fn strip(out: &mut Vec<Vertex>, index: &mut Vec<u32>, b: &Blade, steps: &[(f32, f32)]) {
    let first = out.len() as u32;
    for (i, &(t, side)) in steps.iter().enumerate() {
        let k = first + 2 * i as u32;
        for s in if side == 0.0 { [0.0f32, 9.0] } else { [-1.0, 1.0] } {
            if s < 2.0 {
                out.push(told(b, t, s * side));
            }
        }
        if i > 0 {
            let (p, q) = (k - 2, k - 1);
            if side == 0.0 {
                index.extend_from_slice(&[p, q, k]);
            } else {
                index.extend_from_slice(&[p, q, k + 1, p, k + 1, k]);
            }
        }
    }
}

fn told(b: &Blade, t: f32, side: f32) -> Vertex {
    let small = |v: f32| (v.max(0.0).min(1.0) * 127.0 + 0.5) as i8;
    Vertex {
        pos: [b.root[0], b.high, b.root[1]],
        normal: [small(b.part), small(b.bend), small(b.wide), MAT_GRASS as i8],
        color: [b.way, (128.0 + side * 63.0) as u8, (t / 1.3 * 255.0) as u8, b.own],
    }
}

// The shape of a kind, how many corners a blade has in it, and how many triangles.
pub fn shape(kind: usize, fine: usize) -> (Vec<Vertex>, Vec<u32>, u32, u32) {
    let (mut out, mut index) = (Vec::new(), Vec::new());
    let mut h = 0x51f15eedu32 ^ kind as u32;
    let mut roll = || {
        h = crate::ground::next(h);
        part(h) as f32
    };
    // tussocks: blades that stand together are about as high, and part from each other
    let clumps: Vec<[f32; 3]> = (0..34).map(|_| [roll() * 1.7 - 0.85, roll() * 1.7 - 0.85, roll()]).collect();
    let half = WIDE as f32 * 0.5 * 1.16; // (patches overlap: they are turned, and squares on a ball are not square)
    for i in 0..BLADES {
        // the first so many of this row are always spread evenly
        let on = |k: f64| { let v = 0.5 + k * (i as f64 + 1.0); (v - v.floor()) as f32 * 2.0 - 1.0 };
        let mut root = [on(0.7548776662466927) * half + 0.10 * (roll() - 0.5), on(0.5698402909980532) * half + 0.10 * (roll() - 0.5)];
        let (r, q, turn) = (roll(), roll(), roll());
        let mut b = if kind == GRASS {
            let (mut near, mut c) = (1.0e9f32, clumps[0]);
            for k in clumps.iter() {
                let d = (root[0] - k[0]) * (root[0] - k[0]) + (root[1] - k[1]) * (root[1] - k[1]);
                if d < near {
                    near = d;
                    c = *k;
                }
            }
            let out_of = [root[0] - c[0], root[1] - c[1]];
            root = [root[0] - out_of[0] * 0.30, root[1] - out_of[1] * 0.30];
            let apart = fang::math::atan2(out_of[1], out_of[0]) / 6.2831853 + 1.0 + (turn - 0.5) * 0.55;
            Blade { root: root, high: (0.58 + 0.24 * c[2]) * (0.70 + 0.45 * r), bend: 0.30 + 0.60 * q, wide: 0.62 + 0.38 * roll(), way: ((apart - apart.floor()) * 255.0) as u8, own: 0, part: 0.0 }
        } else if i % 8 == 3 {
            // (a leaf of the wheat's)
            Blade { root: root, high: 0.45 + 0.30 * r, bend: 0.55 + 0.45 * q, wide: 0.75, way: (turn * 255.0) as u8, own: 0, part: 0.5 }
        } else {
            Blade { root: root, high: 0.80 + 0.20 * r, bend: 0.15 + 0.85 * q * q, wide: 0.80 + 0.20 * roll(), way: (turn * 255.0) as u8, own: 0, part: 1.0 }
        };
        b.own = (roll() * 255.0) as u8;
        if kind == GRASS && i % 17 == 4 {
            // (in the grass too some have gone to seed, and look out of it)
            b = Blade { high: 0.98 + 0.20 * r, bend: 0.3 + 0.5 * q, wide: 0.9, part: 1.0, ..b };
        }
        let ear = b.part == 1.0;
        if kind == GRASS && ear {
            strip(&mut out, &mut index, &b, match fine { 0 => &[(0.0, 0.22), (0.78, 0.18), (0.88, 0.52), (1.06, 0.0)], 1 => &[(0.0, 0.24), (0.86, 0.50), (1.06, 0.0)], _ => &[(0.0, 0.5), (1.0, 0.0)] });
        } else if kind == GRASS {
            strip(&mut out, &mut index, &b, match fine { 0 => &[(0.0, 0.85), (0.36, 1.0), (0.70, 0.72), (1.0, 0.0)], 1 => &[(0.0, 0.9), (0.55, 0.88), (1.0, 0.0)], _ => &[(0.0, 1.0), (1.0, 0.0)] });
        } else if fine == 0 {
            strip(&mut out, &mut index, &b, if ear { &[(0.0, 0.26), (0.60, 0.22), (0.850, 0.20), (0.862, 0.72), (0.875, 0.55), (0.888, 0.95), (0.901, 0.68), (0.914, 1.0), (0.927, 0.70), (0.940, 0.90), (0.955, 0.55), (0.970, 0.62), (1.0, 0.0)] } else { &[(0.0, 0.4), (0.1, 0.55), (0.2, 0.7), (0.3, 0.75), (0.4, 0.8), (0.5, 0.75), (0.6, 0.7), (0.68, 0.6), (0.75, 0.55), (0.82, 0.45), (0.9, 0.3), (0.95, 0.15), (1.0, 0.0)] });
            // the beard: bristles from the ear's sides out past its tip
            for (t, s, u, v) in [(0.88f32, 0.55f32, 1.03f32, 1.95f32), (0.90, -0.60, 1.06, -1.6), (0.95, 0.0, 1.10, 0.35)] {
                let k = out.len() as u32;
                let (t, s, u, v) = if ear { (t, s, u, v) } else { (0.5, 0.0, 0.5, 0.0) };
                out.push(told(&b, t, s));
                out.push(told(&b, t + 0.012, s * 1.1 + 0.10));
                out.push(told(&b, u, v));
                index.extend_from_slice(&[k, k + 1, k + 2]);
            }
        } else if fine == 1 {
            strip(&mut out, &mut index, &b, if ear { &[(0.0, 0.3), (0.85, 0.28), (0.91, 1.1), (1.05, 0.0)] } else { &[(0.0, 0.6), (0.35, 0.8), (0.7, 0.6), (1.0, 0.0)] });
        } else {
            strip(&mut out, &mut index, &b, if ear { &[(0.0, 0.35), (0.90, 0.9), (1.05, 0.0)] } else { &[(0.0, 0.7), (0.5, 0.8), (1.0, 0.0)] });
        }
    }
    let (corners, sides) = (out.len() / BLADES, index.len() / 3 / BLADES);
    assert!(corners < 64 && out.len() == corners * BLADES && index.len() == sides * 3 * BLADES); // (blade.vert counts on it)
    (out, index, corners as u32, sides as u32)
}
