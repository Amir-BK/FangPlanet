// What the clouds overhead mean for whoever is under them (clouds.rs says where they are): drops or flakes round the eye, wind in the trees, lightning. Nothing here
// decides that it rains; it rains where the map has rain. What a spell is like, its wind, its gusts and the flicker of its lightning, is worldgen's (weather.rs),
// which FangWorld has too.

use fang::color::Color;
use fang::math::{self, Vec3};
use fangvk::mesh::Vertex;
use worldgen::hash::Seed;
use worldgen::weather::{self, Weather, Winds};

use crate::clouds::{self, Clouds, Cover};
use crate::d3::{mix, smooth, D3};
use crate::ground::{next, part, RADIUS};
use crate::shape::corner;

const BOX: f64 = 26.0; // metres: the drops round the eye
const DROPS: usize = 3200;
const FLAKES: usize = 4200;
pub const FRAME: usize = 8 * 4; // the numbers that the shaders get for each frame (clouds.glsl)
const WINDOW: f64 = 2.6; // seconds: in each a storm may have a stroke of lightning

#[derive(Clone, Copy)]
struct Bolt {
    at: D3, // where it leaves the cloud
    bright: f64,
    age: f64,
    down: bool, // to the ground
    own: u32,
}

pub struct Skies {
    seed: Seed,
    salt: u32,
    pub clouds: Clouds,
    winds: Winds,
    held: Option<u8>, // a weather that stays, round `held_at`
    held_at: Option<D3>,
    time: f64,
    pub now: Weather,
    wind: D3,   // along the ground, a storm's is about 1 long
    fallen: D3, // how far the drops have come since the start
    falls: D3,  // metres a second
    bolts: Vec<Bolt>,
    over: f64,
}

// The next of the weathers one can hold; after the last the seed's own.
fn after(held: Option<u8>) -> Option<u8> {
    match held {
        None => Some(weather::CLEAR),
        Some(k) if (k as usize) + 1 < weather::WORDS.len() => Some(k + 1),
        _ => None,
    }
}

// The sky of a weather that is held.
fn sky_of(spell: u8) -> Cover {
    let c = |much: f32, tall: f32, storm: f32, rain: f32| Cover { much: much, tall: tall, storm: storm, rain: rain };
    match spell {
        weather::WINDY => c(0.52, 0.24, 0.05, 0.0),
        weather::RAIN => c(0.95, 0.42, 0.42, 0.55),
        weather::STORM => c(1.0, 0.95, 0.95, 1.0),
        weather::SNOW => c(0.92, 0.36, 0.22, 0.60),
        weather::BLIZZARD => c(1.0, 0.55, 0.60, 1.0),
        _ => c(0.34, 0.16, 0.0, 0.0),
    }
}

// Whether what falls is snow (air.glsl `frozen`). `high`: metres over the sea.
fn frozen(d: D3, high: f64) -> f64 {
    smooth(0.34, 0.26, 1.12 - 1.25 * d.y * d.y - high / 900.0)
}

impl Skies {
    pub fn new(seed: u32) -> Skies {
        let s = Seed::new(&format!("planet{}", seed));
        Skies { winds: Winds::new(&s), seed: s, salt: seed, clouds: Clouds::new(seed), held: None, held_at: None, time: 0.0, now: weather::forced(weather::CLEAR), wind: D3::ZERO, fallen: D3::ZERO, falls: D3::ZERO, bolts: Vec::new(), over: 0.0 }
    }

    // Holds a weather over wherever the eye is at the next step; None: lets the seed's own be.
    pub fn hold(&mut self, spell: Option<u8>) {
        self.held = spell;
        self.held_at = None;
    }

    // The weather that is held, and over which place.
    pub fn holds(&self) -> Option<(u8, D3)> {
        Some((self.held?, self.held_at?))
    }

    pub fn hold_next(&mut self) {
        self.hold(after(self.held));
    }


    // What is over a place (the shaders' `over`).
    fn cover(&self, d: D3) -> Cover {
        let c = self.clouds.over(d, self.time);
        match (self.held, self.held_at) {
            (Some(k), Some(at)) => {
                let w = sky_of(k);
                let t = smooth(3300.0, 1700.0, (d - at).length() * RADIUS);
                let m = |a: f32, b: f32| mix(a as f64, b as f64, t) as f32;
                Cover { much: m(c.much, w.much), tall: m(c.tall, w.tall), storm: m(c.storm, w.storm), rain: m(c.rain, w.rain) }
            }
            _ => c,
        }
    }

    // `d`: over which place; `over`: how high above the sea; a `dt` below 0 says that one has just come there.
    pub fn step(&mut self, d: D3, over: f64, time: f64, dt: f64) {
        self.over = over;
        self.time = time;
        if dt < 0.0 || self.held_at.is_none() {
            self.held_at = Some(d);
        }
        let c = self.cover(d);
        let (rain, storm) = (c.rain as f64, c.storm as f64);
        let snow = match self.held {
            Some(weather::SNOW) | Some(weather::BLIZZARD) => true,
            _ => frozen(d, over) > 0.5,
        };
        let spell = match self.held {
            Some(k) if (self.held_at.unwrap_or(d) - d).length() * RADIUS < 2500.0 => k,
            _ if storm > 0.5 && rain > 0.3 => if snow { weather::BLIZZARD } else { weather::STORM },
            _ if rain > 0.1 => if snow { weather::SNOW } else { weather::RAIN },
            _ if c.much > 0.5 => weather::WINDY,
            _ => weather::CLEAR,
        };
        // (the wind of a storm begins before its rain)
        let blows = rain.max(storm * 0.9).max(if spell == weather::WINDY { smooth(0.4, 0.8, c.much as f64) } else { 0.0 });
        let mut w = weather::forced(spell);
        w.raining = rain > 0.02 && !snow;
        w.snowing = rain > 0.02 && snow;
        w.intensity = rain;
        w.storm = if spell == weather::STORM || spell == weather::BLIZZARD { storm } else { 0.0 };
        for p in w.pulls.iter_mut() {
            p.blend *= blows;
        }
        let there = time + 1800.0;
        let wind = self.winds.at(there, &w);
        let gust = weather::gust_lift(weather::gust_at(there, &self.seed), wind.gust);
        let (e, n) = d.ground();
        let to = e * math::cos(wind.dir as f32) as f64 + n * math::sin(wind.dir as f32) as f64;
        self.wind = to * (wind.strength + gust).min(1.3);
        self.falls = if w.snowing { self.wind * 6.5 - d * 1.5 } else { self.wind * 9.0 - d * 9.5 };
        self.fallen = self.fallen + self.falls * dt.max(0.0);
        self.now = w;
        self.lightning(d);
    }

    // The strokes of all storms at this moment: each storm has its own, out of the seed and the time alone.
    fn lightning(&mut self, eye: D3) {
        self.bolts.clear();
        let held = match (self.held, self.held_at) {
            (Some(k), Some(at)) if k == weather::STORM => Some((at, 1700.0)),
            _ => None,
        };
        let n = self.clouds.storms.len();
        for k in 0..n + 1 {
            let (middle, wide) = if k < n { (self.clouds.middle(k, self.time), self.clouds.storms[k].wide * 0.55) } else if let Some(h) = held { h } else { continue };
            let (e, u) = middle.ground();
            for lane in 0..2u32 {
                let t = self.time / WINDOW + k as f64 * 0.37 + lane as f64 * 0.5;
                let mut h = next(self.salt ^ (t.floor() as i64 as u32).wrapping_mul(0x9e3779b9) ^ (k as u32) << 8 ^ lane);
                let mut draw = || {
                    h = next(h);
                    part(h)
                };
                let age = (t - t.floor()) * WINDOW - 1.6 * draw();
                let (a, r) = ((draw() * 6.2831853) as f32, draw().sqrt() * wide / RADIUS);
                let (power, high, down, spikes) = (0.4 + 0.6 * draw(), draw(), draw() < 0.55, if draw() < 0.5 { 2 } else { 3 });
                let at = (middle + (e * math::cos(a) as f64 + u * math::sin(a) as f64) * r).unit();
                let here = self.cover(at);
                let bright = weather::flash_envelope(age * 1000.0, spikes) * power * smooth(0.35, 0.7, here.storm as f64);
                if bright > 0.004 {
                    let high = if down { 40.0 } else { 120.0 + 420.0 * high * here.tall as f64 };
                    self.bolts.push(Bolt { at: at * (RADIUS + clouds::BASE + high), bright: bright, age: age, down: down, own: h });
                }
            }
        }
        // the shaders take four: those that one sees the most of
        let worth = |b: &Bolt| b.bright / (1.0 + (b.at.unit() - eye).length() * 1.5);
        self.bolts.sort_by(|a, b| worth(b).partial_cmp(&worth(a)).unwrap_or(std::cmp::Ordering::Equal));
        self.bolts.truncate(4);
    }

    // How hard it rains at the eye, 0 to 1 (snow is none), and the way the drops go, metres a second.
    pub fn rains(&self) -> f64 {
        if self.now.raining { self.now.intensity * smooth(clouds::BASE + 60.0, clouds::BASE - 50.0, self.over) } else { 0.0 }
    }
    pub fn falls(&self) -> D3 {
        self.falls
    }

    // The wind without the rounding for the card.
    pub fn blows(&self) -> D3 {
        self.wind
    }

    pub fn wind(&self) -> Vec3 {
        self.wind.small()
    }

    // What all shaders are told of this frame (clouds.glsl `frame`).
    pub fn frame(&self) -> [f32; FRAME] {
        let mut out = [0.0f32; FRAME];
        let a = self.clouds.gone(self.time);
        out[0] = math::cos(a as f32);
        out[1] = math::sin(a as f32);
        out[2] = (self.time * 0.9) as f32;
        if let (Some(k), Some(at)) = (self.held, self.held_at) {
            let c = sky_of(k);
            out[4..12].copy_from_slice(&[at.x as f32, at.y as f32, at.z as f32, 1.0, c.much, c.tall, c.storm, c.rain]);
            out[14] = (k == weather::SNOW || k == weather::BLIZZARD) as i32 as f32;
        }
        out[15] = (150.0 * clouds::TURNS) as f32;
        for (i, b) in self.bolts.iter().enumerate() {
            out[16 + 4 * i..20 + 4 * i].copy_from_slice(&[b.at.x as f32, b.at.y as f32, b.at.z as f32, b.bright as f32]);
        }
        out
    }

    // The strokes that come down to the ground, as bands of light, from the eye.
    pub fn strokes(&self, eye: D3, out: &mut Vec<Vertex>) {
        for b in self.bolts.iter().filter(|b| b.down && b.age < 0.34) {
            let up = b.at.unit();
            let (e, n) = up.ground();
            let mut h = b.own;
            let far = (b.at - eye).length();
            let light = (b.bright * 1.6).min(1.0);
            let limb = |from: D3, steps: usize, wide: f64, light: f64, lean: D3, mut h: u32, out: &mut Vec<Vertex>, forks: &mut Vec<(D3, u32, f64)>| {
                let long = clouds::BASE * 1.06 / 15.0;
                let mut p = from;
                for i in 0..steps {
                    h = next(h);
                    let a = part(h) * 6.2831853;
                    h = next(h);
                    let side = (0.25 + 0.75 * part(h)) * long * 0.62;
                    let q = p - up * long + (e * math::cos(a as f32) as f64 + n * math::sin(a as f32) as f64) * side + lean * long;
                    let (p0, q0) = ((p - eye).small(), (q - eye).small());
                    let across = (q0 - p0).cross(p0).normalized();
                    // (never thinner than a dot; and round it a wide glow)
                    for (w, l) in [(wide.max(far * 0.0007), 1.0), (wide * 5.0 + far * 0.004, 0.16)] {
                        let (w0, w1) = ((w * (1.0 - 0.5 * i as f64 / steps as f64)) as f32, (w * (1.0 - 0.5 * (i + 1) as f64 / steps as f64)) as f32);
                        let c = Color::rgb(214, 222, 255).scaled((light * l) as f32);
                        let v = |r: Vec3| corner(r, Vec3::ZERO - p0.normalized(), c, 255);
                        let (a0, a1, b0, b1) = (v(p0 - across * w0), v(p0 + across * w0), v(q0 - across * w1), v(q0 + across * w1));
                        out.extend_from_slice(&[a0, a1, b1, a0, b1, b0]);
                    }
                    h = next(h);
                    if i > 1 && part(h) < 0.30 {
                        forks.push((q, next(h), light * 0.5));
                    }
                    p = q;
                }
            };
            let mut forks = Vec::new();
            limb(b.at, 15, 1.3, light, D3::ZERO, h, out, &mut forks);
            if b.age < 0.16 {
                let twigs = forks.clone();
                let mut none = Vec::new();
                for (from, own, l) in twigs {
                    h = next(own);
                    let a = (part(h) * 6.2831853) as f32;
                    limb(from, 4, 0.5, l, (e * math::cos(a) as f64 + n * math::sin(a) as f64) * 0.9, own, out, &mut none);
                }
            }
        }
    }

    // The drops or flakes round the eye, from it; `goes`: how fast the eye moves, `day` how light it is. Each is a thin blade along its way past the eye.
    pub fn drops(&self, eye: D3, goes: D3, day: f32, out: &mut Vec<Vertex>) {
        out.clear();
        let much = self.now.intensity * smooth(clouds::BASE + 60.0, clouds::BASE - 50.0, self.over);
        if much < 0.02 {
            return;
        }
        let snow = self.now.snowing;
        let past = self.falls - goes;
        let speed = past.length().max(0.1);
        let along = (past * (1.0 / speed)).small();
        // as long as a drop goes while a picture is taken
        let long = if snow { (0.004 * speed).min(0.5) as f32 } else { (0.035 * speed).max(0.2).min(2.2) as f32 };
        let c = if snow { Color::rgb(236, 240, 246) } else { Color::rgb(206, 216, 228) }.scaled(0.12 + 0.88 * day);
        let mut h = 77u32;
        for _ in 0..((if snow { FLAKES } else { DROPS }) as f64 * much) as usize {
            let (h1, h2, h3) = (next(h), next(next(h)), next(next(next(h))));
            h = next(h3);
            let own = |base: f64, fallen: f64, eye: f64, r: f64| {
                let v = (base * BOX + fallen * (0.85 + 0.3 * r) - eye) / BOX;
                (v - v.floor() - 0.5) * BOX
            };
            let r = part(h);
            let p = Vec3::new(own(part(h1), self.fallen.x, eye.x, r) as f32, own(part(h2), self.fallen.y, eye.y, r) as f32, own(part(h3), self.fallen.z, eye.z, r) as f32);
            let far = p.length();
            if far < if snow { 2.2 } else { 0.8 } {
                continue;
            }
            let across = p.cross(along).normalized() * if snow { 0.016 + 0.014 * r as f32 + 0.0015 * far } else { 0.003 + 0.0011 * far };
            let l = along * (if snow { long.max(0.04 + 0.003 * far) } else { long } * 0.5);
            let fade = (1.0 - (far / (BOX as f32 * 0.5)).min(1.0)) * (0.35 + 0.65 * r as f32);
            let a = (255.0 * if snow { (1.6 * fade).min(0.9) } else { (0.9 * fade).min(0.50) }) as u8;
            let v = |q: Vec3| corner(q, Vec3::ZERO, c, a);
            let (p0, p1, p2, p3) = (v(p - l - across), v(p - l + across), v(p + l + across), v(p + l - across));
            out.extend_from_slice(&[p0, p1, p2, p0, p2, p3]);
        }
    }

    pub fn word(&self) -> &'static str {
        let w = &self.now;
        if w.intensity > 0.05 {
            if w.storm > 0.5 && w.raining { "thunderstorm" } else if w.snowing { if self.wind.length() > 0.6 { "blizzard" } else { "snow" } } else { "rain" }
        } else if self.wind.length() > 0.45 {
            "wind"
        } else {
            "clear"
        }
    }
}
