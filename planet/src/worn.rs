// What running water has made of the land in a long time: the valleys, which join on their way down, and the ridges between them. Noise alone has neither: in it
// every slope is the same all over, and nothing leads anywhere.
//
// It is worked out once for a planet, on the cells of a cube (as waters.rs does with the rivers). The land as ground.rs gives it is what it would like to be: it
// rises towards that in steps, and in every step each cell sends its water to one of its neighbours below it, all the water is added up on its way down, and a
// cell is cut down towards the next by how much comes through and how steep it goes (the "stream power" law; solved from the mouths up, so that long steps are
// safe: J. Braun and S. Willett, "A very efficient O(n), implicit and parallel method to solve the stream power equation", 2013). What is then steeper than rock
// can stand comes down. First on a coarse grid, where the large valleys find their way, then on a finer one.
//
// What is kept is by how much the land is lower or higher than before, and ground.rs adds that.

use std::sync::mpsc::channel;

use crate::d3::{mix, smooth, D3};
use crate::ground::{noise, Planet, RADIUS};
use crate::waters::{beside_of, middle_of, spot_of, ROUND};

const COARSE: usize = 256; // cells along an edge of the cube: 37 m
const FINE: usize = 512;
const EDGE: usize = 2; // cells of the neighbours round each face, to look things up over its edges
const WIDE: usize = FINE + 2 * EDGE;
const RISES: f32 = 0.10; // of what it lacks, in a step
const BITES: f32 = 0.12;
const NONE: u32 = u32::MAX;

pub struct Worn {
    by: Vec<f32>, // metres, for every cell of every face and those round it
    hollow: Vec<f32>, // what lies lower than the land some fifty metres round it, 0 to 1, and what stands over it, 0 to -1: likewise
}

// What the steps need to know of a cell.
#[derive(Clone, Copy)]
struct Stone {
    was: f32,    // the height it would like to have
    soft: f32,   // how well water cuts it
    stands: f32, // the steepest it can be, metres a metre
}

fn stone(planet: &Planet, d: D3) -> Stone {
    let (h, dry, barren, _) = planet.old_land(d);
    let kind = noise(d * 26.0, 0x77) + 0.5 * noise(d * 71.0, 0x78);
    Stone {
        was: h as f32,
        // (nothing at the sea: the beaches stay as they are. And little where it never rains.)
        soft: (smooth(3.0, 22.0, h) * mix(1.0, 0.30, dry) * mix(1.0, 0.35, barren) * (1.0 + 0.5 * kind)) as f32,
        stands: (0.95 + 0.55 * kind + 1.2 * dry) as f32,
    }
}

fn hands() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).max(1).min(16)
}

// A number for every cell of a grid, by all the threads there are.
fn all<T: Send + Copy + 'static, F: Fn(usize) -> T + Send + Copy + 'static>(cells: usize, each: F) -> Vec<T> {
    let hands = hands();
    let (done, got) = channel::<(usize, Vec<T>)>();
    let part = (cells + hands - 1) / hands;
    for t in 0..hands {
        let done = done.clone();
        std::thread::spawn(move || {
            let _ = done.send((t, (t * part..((t + 1) * part).min(cells)).map(each).collect()));
        });
    }
    drop(done);
    let mut parts: Vec<(usize, Vec<T>)> = got.iter().collect();
    parts.sort_by_key(|p| p.0);
    let mut out = Vec::with_capacity(cells);
    for (_, p) in parts {
        out.extend_from_slice(&p);
    }
    out
}

// Where the water of a cell goes, and in which direction that is: into the one below it that it is steepest to, or nowhere.
fn lowest(c: usize, many: usize, far: &[f32; 8], stones: &[Stone], h: &[f32], salt: u32) -> (u32, u8) {
    if stones[c].was < 0.0 {
        return (NONE, 0);
    }
    let (mut best, mut to, mut way) = (0.0f32, NONE, 0);
    let mut dice = (c as u32 ^ salt).wrapping_mul(0x9e3779b1);
    for k in 0..8 {
        let n = beside_of(c, ROUND[k].0, ROUND[k].1, many);
        dice = (dice ^ (dice >> 15)).wrapping_mul(0x2c1b3c6d);
        let down = (h[c] - h[n]) / far[k] * (0.72 + 0.56 * ((dice >> 8) & 0xffff) as f32 / 65536.0);
        if down > best {
            best = down;
            to = n as u32;
            way = k as u8;
        }
    }
    (to, way)
}

fn steps(many: usize, stones: &[Stone], h: &mut Vec<f32>, times: u32, salt: u32) {
    let cells = 6 * many * many;
    let wide = (RADIUS * 1.5708 / many as f64) as f32;
    let far = [wide, wide, wide, wide, 1.4142 * wide, 1.4142 * wide, 1.4142 * wide, 1.4142 * wide];
    let mut to = vec![NONE; cells];
    let mut way = vec![0u8; cells];
    let mut order: Vec<u32> = Vec::with_capacity(cells);
    let mut above = vec![0u8; cells]; // how many cells send their water here
    let mut water = vec![0.0f32; cells];
    let mut before = vec![0.0f32; cells];
    let part = (cells + hands() - 1) / hands();
    for time in 0..times {
        for c in 0..cells {
            h[c] += RISES * (stones[c].was - h[c]);
        }
        // where the water of each goes: mostly the steepest way, but not quite, or all valleys would run in the eight directions of the grid
        for a in above.iter_mut() {
            *a = 0;
        }
        let (high, salted) = (&h[..], salt ^ (time / 4).wrapping_mul(0x85ebca6b));
        std::thread::scope(|sc| {
            for (i, (to, way)) in to.chunks_mut(part).zip(way.chunks_mut(part)).enumerate() {
                sc.spawn(move || {
                    for k in 0..to.len() {
                        let (t, w) = lowest(i * part + k, many, &far, stones, high, salted);
                        to[k] = t;
                        way[k] = w;
                    }
                });
            }
        });
        for c in 0..cells {
            if to[c] != NONE {
                above[to[c] as usize] += 1;
            }
        }
        // from the tops down
        order.clear();
        for c in 0..cells {
            water[c] = wide * wide * 1.0e-4;
            if above[c] == 0 {
                order.push(c as u32);
            }
        }
        let mut i = 0;
        while i < order.len() {
            let c = order[i] as usize;
            i += 1;
            if to[c] != NONE {
                let t = to[c] as usize;
                water[t] += water[c];
                above[t] -= 1;
                if above[t] == 0 {
                    order.push(t as u32);
                }
            }
        }
        // and from the mouths up
        for &c in order.iter().rev() {
            let c = c as usize;
            if to[c] == NONE {
                continue;
            }
            let t = to[c] as usize;
            let s = &stones[c];
            let cut = BITES * s.soft * (water[c]).sqrt() * 100.0 / far[way[c] as usize];
            let low = (h[c] + cut * h[t]) / (1.0 + cut);
            let stands = h[t] + s.stands * far[way[c] as usize];
            h[c] = low.min(mix(low as f64, stands as f64, smooth(2.0, 15.0, s.was as f64)) as f32);
        }
        // what has come down lies evenly
        if time % 2 == 0 {
            before.copy_from_slice(h);
            let high = &before[..];
            std::thread::scope(|sc| {
                for (i, h) in h.chunks_mut(part).enumerate() {
                    sc.spawn(move || {
                        for k in 0..h.len() {
                            let c = i * part + k;
                            if stones[c].soft > 0.0 {
                                let mean = 0.25 * (0..4).map(|k| high[beside_of(c, ROUND[k].0, ROUND[k].1, many)]).sum::<f32>();
                                h[k] += 0.06 * (mean - h[k]);
                            }
                        }
                    });
                }
            });
        }
    }
}

// A number between the cells of one grid, for another.
fn between(grid: &[f32], many: usize, d: D3) -> f32 {
    let (f, u, v) = spot_of(d, many);
    let (x, y) = ((u - 0.5).floor(), (v - 0.5).floor());
    let (p, q) = ((u - 0.5 - x) as f32, (v - 0.5 - y) as f32);
    let at = |dx: i32, dy: i32| {
        let (a, b) = (x as i32 + dx, y as i32 + dy);
        let (i, j) = (a.max(0).min(many as i32 - 1), b.max(0).min(many as i32 - 1));
        let c = f * many * many + j as usize * many + i as usize;
        grid[if a == i && b == j { c } else { beside_of(c, a - i, b - j, many) }]
    };
    (at(0, 0) * (1.0 - p) + at(1, 0) * p) * (1.0 - q) + (at(0, 1) * (1.0 - p) + at(1, 1) * p) * q
}

// The same with the cells of the neighbours round each face.
fn bordered(by: &[f32]) -> Vec<f32> {
    let mut out = vec![0.0f32; 6 * WIDE * WIDE];
    for f in 0..6 {
        for y in 0..WIDE {
            for x in 0..WIDE {
                let (a, b) = (x as i32 - EDGE as i32, y as i32 - EDGE as i32);
                let (i, j) = (a.max(0).min(FINE as i32 - 1), b.max(0).min(FINE as i32 - 1));
                let c = f * FINE * FINE + j as usize * FINE + i as usize;
                out[f * WIDE * WIDE + y * WIDE + x] = if a == i && b == j { by[c] } else { between(by, FINE, middle_of(c, a - i, b - j, FINE)) };
            }
        }
    }
    out
}

impl Worn {
    // `planet` has not been worn yet.
    pub fn wear(planet: &Planet) -> Worn {
        let p = *planet;
        let stones = all(6 * FINE * FINE, move |c| stone(&p, middle_of(c, 0, 0, FINE)));
        // the coarse one: every second of them
        let few: Vec<Stone> = (0..6 * COARSE * COARSE).map(|c| {
            let (f, y, x) = (c / (COARSE * COARSE), (c / COARSE) % COARSE, c % COARSE);
            stones[f * FINE * FINE + 2 * y * FINE + 2 * x]
        }).collect();
        let mut h: Vec<f32> = few.iter().map(|s| s.was * 0.5).collect();
        steps(COARSE, &few, &mut h, 60, planet.seed);
        let mut g: Vec<f32> = (0..6 * FINE * FINE).map(|c| between(&h, COARSE, middle_of(c, 0, 0, FINE))).collect();
        steps(FINE, &stones, &mut g, 16, planet.seed ^ 0x5555);
        let by: Vec<f32> = (0..g.len()).map(|c| (g[c] - stones[c].was) * smooth(2.0, 15.0, stones[c].was as f64) as f32).collect();
        let mut mean = g.clone();
        for _ in 0..5 {
            let m = mean.clone();
            for c in 0..m.len() {
                mean[c] = 0.2 * (m[c] + (0..4).map(|k| m[beside_of(c, ROUND[k].0, ROUND[k].1, FINE)]).sum::<f32>());
            }
        }
        let hollow: Vec<f32> = (0..g.len()).map(|c| ((mean[c] - g[c]) * 0.11).max(-1.0).min(1.0)).collect();
        Worn { by: bordered(&by), hollow: bordered(&hollow) }
    }

    // (between the cells only straight across: a few metres of it do not matter)
    pub fn hollow(&self, d: D3) -> f64 {
        let (f, u, v) = spot_of(d, FINE);
        let (x, y) = ((u - 0.5).floor(), (v - 0.5).floor());
        let (p, q) = (u - 0.5 - x, v - 0.5 - y);
        let c = f * WIDE * WIDE + (y as i32 + EDGE as i32) as usize * WIDE + (x as i32 + EDGE as i32) as usize;
        let at = |i: usize| self.hollow[c + i] as f64;
        mix(mix(at(0), at(1), p), mix(at(WIDE), at(WIDE + 1), p), q)
    }

    // By how much the land at d is higher than it was.
    pub fn at(&self, d: D3) -> f64 {
        let (f, u, v) = spot_of(d, FINE);
        let (x, y) = ((u - 0.5).floor(), (v - 0.5).floor());
        let (p, q) = (u - 0.5 - x, v - 0.5 - y);
        // through the cells, without a corner (Catmull and Rom)
        let w = |t: f64| [t * (-0.5 + t * (1.0 - 0.5 * t)), 1.0 + t * t * (-2.5 + 1.5 * t), t * (0.5 + t * (2.0 - 1.5 * t)), t * t * (-0.5 + 0.5 * t)];
        let (a, b) = (w(p), w(q));
        let first = f * WIDE * WIDE + (y as i32 + EDGE as i32 - 1) as usize * WIDE + (x as i32 + EDGE as i32 - 1) as usize;
        let mut sum = 0.0;
        for j in 0..4 {
            let r = &self.by[first + j * WIDE..first + j * WIDE + 4];
            sum += b[j] * (a[0] * r[0] as f64 + a[1] * r[1] as f64 + a[2] * r[2] as f64 + a[3] * r[3] as f64);
        }
        sum
    }
}
