// The planet's clouds: where there are some, how high they tower, where it storms and where rain falls. All of it is one map of the whole ball, made once out of the
// seed by a few threads. The shaders read it (shaders/clouds.glsl) and so does the program, for the rain round the eye and for what somebody hears of it: so what one
// sees from orbit is what one gets into. The map turns about the planet's axis with the winds, and with that the weather of a place comes and goes.
//
// It also makes the block of noise out of which the shaders carve the clouds themselves.

use fang::math;

use crate::d3::{mix, smooth, D3};
use crate::ground::{next, noise, part, Planet, RADIUS};

const N: usize = 512; // steps along an edge of the cube: 18 m in the middle of a face
const W: usize = N + 1;
pub const TURNS: f64 = 0.0009; // radians a second
pub const BASE: f64 = 430.0; // the clouds' feet, metres over the sea; clouds.glsl has it too
// (the highest tower stands 1130 over that: clouds.glsl CROWN)

// What there is over a place, each 0 to 1.
#[derive(Clone, Copy, Default)]
pub struct Cover {
    pub much: f32,  // how much of the sky
    pub tall: f32,  // how high the clouds tower
    pub storm: f32, // how dark and heavy they are
    pub rain: f32,
}

// A storm: the middle where it was at the start, how wide, metres, whether it is the great one that turns about its eye.
#[derive(Clone, Copy)]
pub struct Storm {
    pub at: D3,
    pub wide: f64,
    pub great: bool,
}

pub struct Clouds {
    pub map: Vec<u32>,
    pub storms: Vec<Storm>,
    first: f64, // how far round they are when the game begins
}

// The direction of a corner of the map.
fn corner_at(face: usize, x: usize, y: usize) -> D3 {
    let (u, v) = (2.0 * x as f64 / N as f64 - 1.0, 2.0 * y as f64 / N as f64 - 1.0);
    match face {
        0 => D3::new(1.0, v, u),
        1 => D3::new(-1.0, v, u),
        2 => D3::new(u, 1.0, v),
        3 => D3::new(u, -1.0, v),
        4 => D3::new(u, v, 1.0),
        _ => D3::new(u, v, -1.0),
    }
    .unit()
}

// The same the other way: the face, and where on it, 0 to N. (clouds.glsl `on_cube`)
fn on_cube(d: D3) -> (usize, f64, f64) {
    let (x, y, z) = (d.x.abs(), d.y.abs(), d.z.abs());
    let (face, a, b, m) = if x >= y && x >= z {
        (if d.x > 0.0 { 0 } else { 1 }, d.z, d.y, x)
    } else if y >= z {
        (if d.y > 0.0 { 2 } else { 3 }, d.x, d.z, y)
    } else {
        (if d.z > 0.0 { 4 } else { 5 }, d.x, d.y, z)
    };
    let on = |v: f64| ((v / m + 1.0) * 0.5 * N as f64).max(0.0).min(N as f64 - 1.0e-6);
    (face, on(a), on(b))
}

fn turned(d: D3, a: f64) -> D3 {
    let (c, s) = (math::cos(a as f32) as f64, math::sin(a as f32) as f64);
    D3::new(d.x * c - d.z * s, d.y, d.x * s + d.z * c)
}

fn storms(seed: u32) -> Vec<Storm> {
    let mut out: Vec<Storm> = Vec::new();
    let mut h = next(seed ^ 0x5707);
    let mut tries = 0;
    while out.len() < 7 && tries < 400 {
        tries += 1;
        let mut draw = || {
            h = next(h);
            part(h)
        };
        let great = out.is_empty();
        let y = (draw() * 2.0 - 1.0) * if great { 0.45 } else { 0.80 };
        let (a, r) = ((draw() * 6.2831853) as f32, (1.0 - y * y).sqrt());
        let s = Storm { at: D3::new(r * math::cos(a) as f64, y, r * math::sin(a) as f64), wide: if great { 2500.0 } else { 900.0 + 700.0 * draw() }, great: great };
        // well apart: between two there is clear sky
        if out.iter().all(|o| (o.at - s.at).length() * 6000.0 > (o.wide + s.wide) * 1.25) {
            out.push(s);
        }
    }
    out
}

fn layers(p: D3, seed: u32, n: usize) -> f64 {
    let (mut sum, mut a, mut p) = (0.0, 0.5, p);
    for i in 0..n {
        sum += a * noise(p, seed ^ (i as u32).wrapping_mul(0x9e37));
        p = D3::new(p.y * 2.03 + 11.3, p.z * 2.03 - 5.1, p.x * 2.03 + 7.7);
        a *= 0.5;
    }
    sum
}

fn cover(d: D3, seed: u32, storms: &[Storm]) -> Cover {
    // fair weather: fields of heaps with wide gaps between them, in streets that the wind has drawn out a little
    let q = D3::new(d.x, d.y * 1.7, d.z);
    let w = D3::new(noise(q * 2.3, seed ^ 0xa1), noise(q * 2.3, seed ^ 0xa2), noise(q * 2.3, seed ^ 0xa3));
    let region = smooth(-0.28, 0.34, noise(q * 1.9 + w * 0.5, seed ^ 0xb1) + 0.12);
    let field = layers(q * 5.5 + w * 1.4, seed ^ 0xb2, 5);
    let mut much = smooth(0.02, 0.42, field + 0.34 * region - 0.12) * mix(0.30, 1.0, region);
    let mut tall = 0.10 + 0.20 * smooth(0.0, 0.45, field) * region;
    let (mut storm, mut rain) = (0.0f64, 0.0f64);
    for s in storms.iter() {
        let way = d - s.at;
        let far = way.length() * 6000.0 / s.wide;
        if far > 1.5 {
            continue;
        }
        let ragged = layers(d * 9.0, seed ^ 0xc1, 4);
        if s.great {
            let (e, n) = s.at.ground();
            let (x, y) = (way.dot(e), way.dot(n));
            let bearing = math::atan2(y as f32, x as f32) as f64;
            let r = far.max(0.02);
            // two arms and their feathers, wound up towards the eye
            let wind = bearing + 3.1 * (fang::math::log2(r as f32) as f64) * 0.6931 * if s.at.y > 0.0 { 1.0 } else { -1.0 };
            let arms = 0.5 + 0.5 * math::cos((2.0 * wind) as f32) as f64;
            let feathers = 0.5 + 0.5 * math::cos((7.0 * wind + 5.0 * ragged) as f32) as f64;
            let inner = smooth(0.52, 0.22, r);
            let body = (inner + (1.0 - inner) * (0.78 * arms * arms + 0.30 * feathers + 0.5 * ragged - 0.06)) * smooth(1.28 + 0.3 * ragged, 0.72, r);
            let eye = smooth(0.050, 0.085, r + 0.012 * ragged);
            let wall = smooth(0.34, 0.11, r) * eye;
            let clear = smooth(1.45, 1.0, r);
            much = mix(much, smooth(0.10, 0.55, body) * eye, clear);
            tall = mix(tall, 0.10 + 0.26 * smooth(0.2, 0.9, body) * smooth(1.0, 0.3, r) + 0.26 * wall, clear);
            storm = storm.max(smooth(0.28, 0.85, body) * smooth(0.95, 0.55, r) * eye);
            rain = rain.max(smooth(0.40, 0.85, body) * smooth(0.92, 0.6, r) * eye);
        } else {
            let r = far + 0.34 * ragged;
            let core = smooth(0.86, 0.10, r);
            let skirt = smooth(1.12, 0.62, r);
            much = mix(much, 1.0, skirt).max(0.0) * mix(1.0, smooth(1.5, 1.15, far).max(0.25), smooth(1.5, 1.2, far) * (1.0 - skirt));
            tall = mix(tall, 0.22 + 0.72 * core * (0.84 + 0.4 * ragged), skirt);
            storm = storm.max(smooth(1.05, 0.42, r));
            rain = rain.max(smooth(0.95, 0.45, r));
        }
    }
    Cover { much: much as f32, tall: tall.max(0.0).min(1.0) as f32, storm: storm as f32, rain: rain as f32 }
}

fn packed(c: Cover) -> u32 {
    let b = |v: f32| (v.max(0.0).min(1.0) * 255.0 + 0.5) as u32;
    b(c.much) | b(c.tall) << 8 | b(c.storm) << 16 | b(c.rain) << 24
}

// How many threads there is work for.
pub fn hands() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).max(1).min(16)
}

impl Clouds {
    pub fn new(seed: u32) -> Clouds {
        let storms = storms(seed);
        let rows = 6 * W;
        let threads = hands();
        let work: Vec<_> = (0..threads).map(|k| {
            let storms = storms.clone();
            std::thread::spawn(move || {
                let mut out = Vec::new();
                for r in (k..rows).step_by(threads) {
                    out.push((r, (0..W).map(|x| packed(cover(corner_at(r / W, x, r % W), seed, &storms))).collect::<Vec<u32>>()));
                }
                out
            })
        }).collect();
        let mut map = vec![0u32; rows * W];
        for h in work {
            for (r, row) in h.join().unwrap_or_default() {
                map[r * W..(r + 1) * W].copy_from_slice(&row);
            }
        }
        Clouds { map: map, storms: storms, first: 0.0 }
    }

    // How far the clouds have gone round at a time (radians).
    pub fn gone(&self, time: f64) -> f64 {
        self.first + time * TURNS
    }

    // Lets them begin where it is dry, and not all grey, over as many of these places as can be, and where the sun shines on them: each with the way to the sun.
    // (Planet 1 begins as it always did: places.rs `giant` says why.)
    pub fn begin_dry(&mut self, seed: u32, over: &[(D3, D3)]) {
        if seed == 1 {
            self.first = 1.5708;
            return;
        }
        let mut least = (f64::MAX, 0.0);
        for k in 0..240 {
            self.first = k as f64 * 0.02618;
            let bad: f64 = over.iter().map(|(d, sun)| {
                let (e, n) = d.ground();
                // (there, and a little way off to each side)
                [D3::ZERO, e, -e, n, -n].iter().map(|o| {
                    let c = self.over((*d + *o * 0.05).unit(), 0.0);
                    3.0 * c.rain as f64 + smooth(0.45, 0.80, c.much as f64)
                }).sum::<f64>() + [200.0, 420.0, 640.0].iter().map(|h| {
                    // what stands between it and the sun
                    let c = self.over((*d * RADIUS + *sun * (h / sun.dot(*d).max(0.2))).unit(), 0.0);
                    1.5 * smooth(0.15, 0.50, c.much as f64)
                }).sum::<f64>()
            }).sum();
            if bad < least.0 {
                least = (bad, self.first);
            }
        }
        self.first = least.1;
    }

    // What is over a place at a time.
    pub fn over(&self, d: D3, time: f64) -> Cover {
        let (face, u, v) = on_cube(turned(d, self.gone(time)));
        let (x, y) = (u as usize, v as usize);
        let (fx, fy) = ((u - x as f64) as f32, (v - y as f64) as f32);
        let mut c = [0.0f32; 4];
        for (i, j, k) in [(0, 0, (1.0 - fx) * (1.0 - fy)), (1, 0, fx * (1.0 - fy)), (0, 1, (1.0 - fx) * fy), (1, 1, fx * fy)] {
            let w = self.map[(face * W + y + j) * W + x + i];
            for b in 0..4 {
                c[b] += k * ((w >> (8 * b as u32)) & 255) as f32 / 255.0;
            }
        }
        Cover { much: c[0], tall: c[1], storm: c[2], rain: c[3] }
    }

    // Where the middle of a storm is at a time.
    pub fn middle(&self, k: usize, time: f64) -> D3 {
        turned(self.storms[k].at, -self.gone(time))
    }

    // That the storms are found where the map has them, and that there is clear sky too.
    pub fn check(&self, planet: &Planet) -> Result<(), String> {
        let n = 20000;
        let (mut clear, mut wet, mut land) = (0, 0, 0);
        for i in 0..n {
            let d = Planet::spread(i, n);
            let c = self.over(d, 100.0);
            clear += (c.much < 0.25) as usize;
            wet += (c.rain > 0.3) as usize;
            land += (c.rain > 0.3 && planet.site(d).over > 0.0) as usize;
        }
        println!("{} storms; {:.0} % of the sky is clear, it rains on {:.1} % of the planet, {:.1} % of it land", self.storms.len(), clear as f64 * 100.0 / n as f64, wet as f64 * 100.0 / n as f64, land as f64 * 100.0 / wet.max(1) as f64);
        for k in 1..self.storms.len() {
            let c = self.over(self.middle(k, 777.0), 777.0);
            if c.storm < 0.5 || c.rain < 0.3 {
                return Err(format!("storm {} is not where the map should have it: {:.2} {:.2}", k, c.storm, c.rain));
            }
        }
        if clear * 4 < n || wet * 4 > n {
            return Err("the sky is never clear, or it rains everywhere".to_string());
        }
        Ok(())
    }
}

const SIDE: usize = 64; // cells of the block of noise, which repeats

// The block: for each cell its eight corners in one piece, so that a shader has a place's noise with one look. Twice: smooth noise, and round heaps with cracks between them.
pub fn volume() -> Vec<u32> {
    let at = |x: usize, y: usize, z: usize| ((z & 63) * SIDE + (y & 63)) * SIDE + (x & 63);
    let mut h = 0x1357u32;
    let plain: Vec<u8> = (0..SIDE * SIDE * SIDE).map(|_| { h = next(h); (h >> 13) as u8 }).collect();
    let threads = hands();
    let work: Vec<_> = (0..threads).map(|k| std::thread::spawn(move || {
        let sets: Vec<(usize, Vec<[f32; 3]>)> = [8usize, 16, 32].iter().map(|n| {
            let mut h = 0x77aa ^ *n as u32;
            let mut draw = || { h = next(h); part(h) as f32 };
            (*n, (0..n * n * n).map(|_| [draw(), draw(), draw()]).collect())
        }).collect();
        let mut out = Vec::new();
        for z in (k..SIDE).step_by(threads) {
            let mut slice = vec![0.0f32; SIDE * SIDE];
            for y in 0..SIDE {
                for x in 0..SIDE {
                    let mut sum = 0.0;
                    for (i, (n, points)) in sets.iter().enumerate() {
                        let n = *n as i32;
                        let p = [x as f32 * n as f32 / SIDE as f32, y as f32 * n as f32 / SIDE as f32, z as f32 * n as f32 / SIDE as f32];
                        let mut near = 9.0f32;
                        for c in 0..27 {
                            let cell = [p[0] as i32 + c % 3 - 1, p[1] as i32 + c / 3 % 3 - 1, p[2] as i32 + c / 9 - 1];
                            let w = |v: i32| ((v + n) % n) as usize;
                            let q = points[(w(cell[2]) * n as usize + w(cell[1])) * n as usize + w(cell[0])];
                            let o = [cell[0] as f32 + q[0] - p[0], cell[1] as f32 + q[1] - p[1], cell[2] as f32 + q[2] - p[2]];
                            near = near.min(o[0] * o[0] + o[1] * o[1] + o[2] * o[2]);
                        }
                        sum += [0.62, 0.26, 0.12][i] * (1.0 - near.sqrt());
                    }
                    slice[y * SIDE + x] = sum;
                }
            }
            out.push((z, slice));
        }
        out
    })).collect();
    let mut heaps = vec![0.0f32; SIDE * SIDE * SIDE];
    for h in work {
        for (z, slice) in h.join().unwrap_or_default() {
            heaps[z * SIDE * SIDE..(z + 1) * SIDE * SIDE].copy_from_slice(&slice);
        }
    }
    let (low, high) = heaps.iter().fold((9.0f32, -9.0f32), |m, v| (m.0.min(*v), m.1.max(*v)));
    let round: Vec<u8> = heaps.iter().map(|v| ((v - low) / (high - low).max(1.0e-6) * 255.0) as u8).collect();
    let mut out = Vec::with_capacity(SIDE * SIDE * SIDE * 4);
    for z in 0..SIDE {
        for y in 0..SIDE {
            for x in 0..SIDE {
                for from in [&plain, &round] {
                    for k in 0..2 {
                        let c = |i: usize, j: usize| from[at(x + i, y + j, z + k)] as u32;
                        out.push(c(0, 0) | c(1, 0) << 8 | c(0, 1) << 16 | c(1, 1) << 24);
                    }
                }
            }
        }
    }
    out
}
