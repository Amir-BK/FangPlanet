// How far each place in and round the ship is from the nearest solid part that does not move: a block of numbers that the shaders walk through on the way to the sun
// (the hull's shadow on itself, on the floor of the cabin through its windows, and on the meadow) and look at round a corner, to make it dark.

use fang::math::Vec3;

use crate::kit::v3;
use crate::{Joint, Part};

pub const CELL: f32 = 0.1;
pub const FROM: [f32; 3] = [-8.0, 0.2, -10.4];
pub const SIZE: [usize; 3] = [161, 52, 196];
pub const FAR: f32 = 1.6; // what 255 means

fn to_triangle(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> f32 {
    // Ericson's closest point of a triangle
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return ap.length();
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return bp.length();
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return (ap - ab * (d1 / (d1 - d3))).length();
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return cp.length();
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return (ap - ac * (d2 / (d2 - d6))).length();
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        return (bp - (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)))).length();
    }
    let n = ab.cross(ac);
    ap.dot(n).abs() / n.length().max(1.0e-9)
}

// The distances in metres, x first, then y, then z.
pub fn distances(parts: &[Part]) -> Vec<f32> {
    let [nx, ny, nz] = SIZE;
    let mut d = vec![FAR; nx * ny * nz];
    let band = 2.2;
    for m in parts.iter().filter(|p| p.joint == Joint::Hull).map(|p| &p.solid) {
        for t in m.i.chunks_exact(3) {
            let (a, b, c) = (m.v[t[0] as usize].p, m.v[t[1] as usize].p, m.v[t[2] as usize].p);
            let cell = |v: f32, k: usize| (v - FROM[k]) / CELL;
            let low = |x: f32, y: f32, z: f32, k: usize| (cell(x.min(y).min(z), k) - band).max(0.0) as usize;
            let high = |x: f32, y: f32, z: f32, k: usize| ((cell(x.max(y).max(z), k) + band).max(-1.0) + 1.0).min(SIZE[k] as f32) as usize;
            for z in low(a.z, b.z, c.z, 2)..high(a.z, b.z, c.z, 2) {
                for y in low(a.y, b.y, c.y, 1)..high(a.y, b.y, c.y, 1) {
                    for x in low(a.x, b.x, c.x, 0)..high(a.x, b.x, c.x, 0) {
                        let p = v3(FROM[0] + x as f32 * CELL, FROM[1] + y as f32 * CELL, FROM[2] + z as f32 * CELL);
                        let k = (z * ny + y) * nx + x;
                        d[k] = d[k].min(to_triangle(p, a, b, c));
                    }
                }
            }
        }
    }
    // further off: from neighbour to neighbour, there and back
    for back in [false, true] {
        for n in 0..d.len() {
            let k = if back { d.len() - 1 - n } else { n };
            let (x, y, z) = ((k % nx) as i32, (k / nx % ny) as i32, (k / (nx * ny)) as i32);
            let s = if back { 1 } else { -1 };
            let mut best = d[k];
            for (i, j, l) in [(s, 0, 0), (0, s, 0), (0, 0, s), (s, s, 0), (-s, s, 0), (s, 0, s), (-s, 0, s), (0, s, s), (0, -s, s), (s, s, s), (-s, s, s), (s, -s, s), (-s, -s, s)] {
                let (a, b, c) = (x + i, y + j, z + l);
                if a >= 0 && b >= 0 && c >= 0 && a < nx as i32 && b < ny as i32 && c < nz as i32 {
                    best = best.min(d[(c as usize * ny + b as usize) * nx + a as usize] + CELL * ((i * i + j * j + l * l) as f32).sqrt());
                }
            }
            d[k] = best;
        }
    }
    d
}

pub const ROOM: [usize; 3] = [81, 27, 99]; // the same block, in cells of 0.2

// How much of the sky is open from each place, as it is seen to the right, left, up, down, aft and ahead: six numbers from 0 to 255, in two words. What comes
// through a window and what a deep corner gets is told by it.
fn light(d: &[f32]) -> Vec<u32> {
    let [nx, ny, nz] = SIZE;
    const WAYS: usize = 48;
    let ways: Vec<Vec3> = (0..WAYS).map(|i| {
        let y = 1.0 - (i as f32 + 0.5) / WAYS as f32 * 2.0;
        let (r, a) = ((1.0 - y * y).max(0.0).sqrt(), i as f32 * 2.3999632);
        v3(r * fang::math::cos(a), y, r * fang::math::sin(a))
    }).collect();
    let open = |from: [f32; 3], w: Vec3| {
        // in cells; the first ones are not looked at, for every place is near something
        let mut t = 1.6f32;
        for _ in 0..70 {
            let (x, y, z) = (from[0] + w.x * t + 0.5, from[1] + w.y * t + 0.5, from[2] + w.z * t + 0.5);
            if x < 0.0 || y < 0.0 || z < 0.0 || x >= nx as f32 || y >= ny as f32 || z >= nz as f32 {
                return true;
            }
            let near = d[(z as usize * ny + y as usize) * nx + x as usize];
            if near < 0.062 {
                return false;
            }
            t += (near / CELL * 0.8).max(0.7);
        }
        false
    };
    let slice = |z: usize| {
        let mut out = Vec::with_capacity(ROOM[0] * ROOM[1] * 2);
        for y in 0..ROOM[1] {
            for x in 0..ROOM[0] {
                let mut sums = [0.0f32; 6];
                let mut all = [0.0f32; 6];
                for w in ways.iter() {
                    let on = if open([x as f32 * 2.0, y as f32 * 2.0, z as f32 * 2.0], *w) { 1.0 } else { 0.0 };
                    for (k, c) in [w.x, -w.x, w.y, -w.y, w.z, -w.z].iter().enumerate() {
                        sums[k] += c.max(0.0) * on;
                        all[k] += c.max(0.0);
                    }
                }
                let b = |k: usize| (sums[k] / all[k] * 255.0 + 0.5) as u32;
                out.push(b(0) | b(1) << 8 | b(2) << 16 | b(3) << 24);
                out.push(b(4) | b(5) << 8);
            }
        }
        out
    };
    // (a few slices to each of eight hands)
    std::thread::scope(|s| {
        let hands: Vec<_> = (0..8).map(|h| {
            let slice = &slice;
            s.spawn(move || (h * ROOM[2] / 8..(h + 1) * ROOM[2] / 8).flat_map(|z| slice(z)).collect::<Vec<u32>>())
        }).collect();
        hands.into_iter().flat_map(|h| h.join().expect("light")).collect()
    })
}

// For the shader (hold.glsl): a word for each place, with it the next in x, in y, and in both; and then the light.
pub fn words(parts: &[Part]) -> Vec<u32> {
    let d = distances(parts);
    let [nx, ny, nz] = SIZE;
    let b = |x: usize, y: usize, z: usize| (d[(z * ny + y.min(ny - 1)) * nx + x.min(nx - 1)] / FAR * 255.0 + 0.5) as u32;
    let mut out = Vec::with_capacity(d.len());
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                out.push(b(x, y, z) | b(x + 1, y, z) << 8 | b(x, y + 1, z) << 16 | b(x + 1, y + 1, z) << 24);
            }
        }
    }
    out.extend(light(&d));
    out
}
