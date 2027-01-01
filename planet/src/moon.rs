// The ground of the second moon: nothing but craters, on low hills. Every size of crater has a lattice of its own; shaders/rock.glsl has the same lattices, the
// same hash and the same shape, so the moon in the sky has the craters that one comes to stand in. A change here has to be made there too.

use crate::d3::{mix, smooth, D3};
use crate::ground::{hash, next, octaves, part, Site};

pub const RADIUS: f64 = 3000.0;
pub const LOWEST: f64 = -330.0;
const REACH: f64 = 2.2; // radii: what a crater throws out lies as far as this
const MOST: f64 = 0.34; // radii in cells. MOST * REACH is under 0.75 cells: 27 cells are enough to look at
const LEAST: f64 = 0.15;
// the width of a cell, metres, and how many of them have a crater. The finest are only in the shader: too fine for corners
const SIZES: [(f64, f64); 6] = [(2400.0, 0.90), (900.0, 0.90), (330.0, 0.85), (120.0, 0.70), (44.0, 0.50), (16.0, 0.40)];

#[derive(Clone, Copy)]
pub struct Moon {}

// The height of a crater of radius r at x radii from its middle.
fn profile(x: f64, r: f64) -> f64 {
    let depth = (0.40 * r).min(26.0 + 0.15 * r);
    let rim = 0.22 * depth;
    let out = rim / (x * x * x).max(0.1) * (1.0 - smooth(1.3, REACH, x));
    if x > 1.4 {
        return out;
    }
    let bowl = ((x * x - 1.0) * (depth + rim) * 1.15 + rim).max(-depth + 0.10 * depth * x);
    // the crest is worn round
    let k = 0.7 * rim;
    let t = (0.5 + 0.5 * (out - bowl) / k).max(0.0).min(1.0);
    let b = mix(out, bowl, t) - k * t * (1.0 - t);
    // the large ones have a peak in the middle
    if r > 200.0 { b + 0.42 * depth * (1.0 - smooth(0.0, 0.24, x)) } else { b }
}

// How much of the craters with cells this wide the corners of a mesh show that stand so far apart; the rest is shaded in, dot by dot (rock.frag).
fn shown(cell: f64, apart: f64) -> f64 {
    smooth(6.0, 12.0, cell / apart.max(0.01))
}

impl Moon {
    pub fn site_for(&self, d: D3, apart: f64) -> Site {
        let mut h = 70.0 * octaves(d * 2.1, 3, 901) + 9.0 * octaves(d * 23.0, 2, 902) + 0.8 * octaves(d * 260.0, 2, 903);
        let mut fresh = 0.0f64;
        for (i, &(cell, chance)) in SIZES.iter().enumerate() {
            let much = shown(cell, apart);
            if much <= 0.0 {
                break;
            }
            let often = RADIUS / cell;
            let p = d * often;
            let (cx, cy, cz) = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
            for k in 0..27 {
                let (x, y, z) = (cx + k % 3 - 1, cy + (k / 3) % 3 - 1, cz + k / 9 - 1);
                if (D3::new(x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5).length() - often).abs() > 1.12 {
                    continue;
                }
                let a = hash(x, y, z, 700 + i as u32);
                let b = next(a);
                let c = next(b);
                let at = D3::new(x as f64 + part(a), y as f64 + part(b), z as f64 + part(c));
                if (at.length() - often).abs() > 0.25 {
                    continue;
                }
                let e = next(c);
                if part(e) >= chance {
                    continue;
                }
                let f = next(e);
                let r = mix(LEAST, MOST, part(f) * part(f)) * cell;
                let far = (d - at.unit()).length() * RADIUS / r;
                if far >= REACH {
                    continue;
                }
                let age = part(next(f)); // 1: it has just happened
                h += profile(far, r) * mix(0.30, 1.0, age) * much;
                if age > 0.86 {
                    fresh = fresh.max(if far < 1.05 { 0.75 } else { 0.75 * (1.0 - smooth(1.0, REACH, far)) });
                }
            }
        }
        // (boulders lie where something was thrown out; there is no water, and nothing grows)
        Site { hollow: 0.0, wheat: 0.0, over: 100.0, stream: 1000.0, still: crate::waters::DRY, lake: false, raised: 0.0, dunes: 0.0, height: h.max(LOWEST), dry: 0.0, wood: 0.0, barren: 0.25 + 0.75 * fresh, fresh: fresh, warmth: 0.5 }
    }

    pub fn height(&self, d: D3) -> f64 {
        self.site_for(d, 0.0).height
    }
}
