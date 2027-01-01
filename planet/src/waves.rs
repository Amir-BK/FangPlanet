// The waves of the sea and the lakes: a sum of plane waves that go straight through the whole planet, each in a direction of its own, and of which a place on its
// surface sees the part that lies along the ground. So they have no seam anywhere, they stand still in the world while the eye goes round it, and the ship, the
// swimmer (here) and the shaders (waves.glsl) agree on how high the water is. Out of many the ones that the wind at the eye raises are told to the shaders, each as
// strong as it is there; what comes ashore is a wave of its own kind, made in waves.glsl out of the way to the beach (waters.rs `shore`).
//
// How high the sea goes follows from the wind as in Pierson and Moskowitz' spectrum, with shorter and lower waves: the planet is too small for long ones.

use fang::math::{self, Vec3};

use crate::d3::{mix, smooth, D3};
use crate::ground::{next, part, Planet, RADIUS};

pub const MANY: usize = 40; // that the shaders add up
pub const FRAME: usize = 4 * (3 + 2 * MANY); // the numbers they get for them (waves.glsl)
const ALL: usize = 220;
const LONG: f64 = 130.0; // metres, the longest and the shortest of them
const SHORT: f64 = 1.5;
const PULL: f64 = 9.81;
const TURN: f64 = 6.283185307179586;

#[derive(Clone, Copy)]
struct Wave {
    way: D3,  // radians a metre
    often: f64, // radians a second
    start: f64,
}

// One of those that are there now.
#[derive(Clone, Copy)]
struct Runs {
    way: Vec3,
    high: f32,
    phase: f32, // at the eye
    keen: f32,  // how far its crests are drawn together, 0 to 1
}

pub struct Waves {
    all: Vec<Wave>,
    now: Vec<Runs>,
    wind: D3, // what the sea feels of it: a gust raises no waves
    eye: D3,
    pub high: f64, // from trough to crest, the higher third of them
}

pub const DRY_THERE: [f32; 2] = [-20000.0, 0.0]; // no water

impl Waves {
    pub fn new(seed: u32) -> Waves {
        let mut all = Vec::with_capacity(ALL);
        let mut h = next(seed ^ 0x3a7e5);
        for i in 0..ALL {
            let mut draw = || {
                h = next(h);
                part(h)
            };
            let t = (i as f64 + draw()) / ALL as f64;
            let long = LONG * math::exp2((t * math::log2((SHORT / LONG) as f32) as f64) as f32) as f64;
            let k = TURN / long;
            let way = Planet::spread((i * 89) % ALL, ALL);
            all.push(Wave { way: way * k, often: (PULL * k).sqrt(), start: draw() * TURN });
        }
        Waves { all: all, now: Vec::new(), wind: D3::ZERO, eye: D3::ZERO, high: 0.0 }
    }

    // `wind`: along the ground at the eye, a storm's is about 1 long. A `dt` below 0: one has just come there.
    pub fn step(&mut self, eye: D3, wind: D3, time: f64, dt: f64) {
        let up = eye.unit();
        let t = if dt < 0.0 { 1.0 } else { 1.0 - math::exp2((-dt / 9.0) as f32) as f64 };
        self.wind = self.wind + (wind - self.wind) * t;
        self.wind = self.wind - up * self.wind.dot(up);
        self.eye = eye;
        let blows = self.wind.length().max(0.02);
        let to = self.wind * (1.0 / blows);
        let u = 2.5 + 12.0 * blows;
        let (long, high) = ((0.45 * u * u).min(100.0), (0.0115 * u * u).min(3.2));
        // the swell from elsewhere: always the same way round the planet
        let axis = D3::new(0.35, 0.88, 0.32).unit();
        let rolls = axis.cross(up);
        let steady = smooth(0.15, 0.5, rolls.length());
        let rolls = rolls.unit();
        let mut some: Vec<(f64, f64, usize, f64)> = Vec::with_capacity(ALL); // of the wind's sea, of the swell, which, its sign
        let (mut wind_all, mut swell_all) = (0.0, 0.0);
        for (i, w) in self.all.iter().enumerate() {
            let along = w.way - up * w.way.dot(up);
            let (k, k0) = (along.length(), w.way.length());
            let lies = smooth(0.55, 0.85, k / k0);
            if lies <= 0.0 {
                continue;
            }
            let d = along * (1.0 / k);
            let (c, s) = (d.dot(to), d.dot(rolls));
            let x = TURN / long / k; // its length, in those of the longest
            let sea = lies * x * x * math::exp2((-0.9 * x * x) as f32) as f64 * c * c;
            let l = TURN / k;
            let swell = lies * smooth(34.0, 52.0, l) * smooth(115.0, 80.0, l) * steady * s * s * s * s;
            wind_all += sea;
            swell_all += swell;
            some.push((sea, swell, i, if c * sea * high + s * swell * 0.4 < 0.0 { -1.0 } else { 1.0 }));
        }
        // (a sum of waves of amplitude a has a height of 4 times the root of half the sum of a squared)
        let (wa, sa) = (high * high / 8.0 / wind_all.max(1.0e-9), 0.42 * 0.42 / 8.0 / swell_all.max(1.0e-9));
        let mut out: Vec<(f64, usize, f64, f64)> = some.iter().map(|s| { let a = (s.0 * wa + s.1 * sa).sqrt(); (a * self.all[s.2].way.length().sqrt(), s.2, a, s.3) }).collect();
        out.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        // the weakest come and go as the eye moves: they do so at a height of 0
        let last = if out.len() > MANY { out[MANY].0 } else { 0.0 };
        out.truncate(MANY);
        self.now.clear();
        let mut all = 0.0;
        for &(m, i, a, sign) in out.iter() {
            let w = self.all[i];
            let a = a * (1.0 - last / m.max(1.0e-12));
            all += a * a;
            let p = w.way.dot(eye) - sign * w.often * time + w.start;
            let k = w.way.length();
            self.now.push(Runs { way: w.way.small(), high: a as f32, phase: ((p / TURN - (p / TURN).floor()) * TURN) as f32, keen: smooth(0.25, 0.9, blows).max(0.35 * smooth(0.5, 0.2, k)) as f32 });
        }
        // (what the weaker ones would have added the others get)
        let want = (high * high + 0.42 * 0.42 * steady) / 8.0;
        let more = (want / all.max(1.0e-9)).sqrt().min(6.0);
        for r in self.now.iter_mut() {
            r.high *= more as f32;
        }
        self.high = 4.0 * (all * more * more * 0.5).sqrt();
    }

    // How much of a wave is left in water of a depth (waves.glsl `felt` is the same). Lakes have only the short ones.
    fn felt(k: f32, deep: f32, lake: bool) -> f32 {
        let a = (deep * k * 0.9).max(0.0).min(1.0);
        a * a * (3.0 - 2.0 * a) * if lake { 0.55 * smooth(0.35, 1.1, k as f64) as f32 } else { 1.0 }
    }

    // How far the water stands over its level at a place on its still surface, metres, where it is `deep`. (The waves go through the planet: under the surface they are others.)
    pub fn at(&self, p: D3, deep: f64, lake: bool) -> f64 {
        let off = (p - self.eye).small();
        self.now.iter().map(|w| { let k = w.way.length(); w.high * Waves::felt(k, deep as f32, lake) * math::cos(w.way.dot(off) + w.phase) }).sum::<f32>() as f64
    }

    // The same over the planet, whatever water is there.
    pub fn over(&self, planet: &Planet, p: D3, deep: f64) -> f64 {
        let s = planet.site(p.unit());
        if s.still < -1000.0 { 0.0 } else { self.at(p.unit() * (RADIUS + s.still), deep, s.lake) }
    }

    // How strong the surf is: the height of a wave before it breaks, metres.
    fn breaks(&self) -> f64 {
        mix(0.45, 1.5, smooth(0.3, 2.6, self.high))
    }

    // And how high one may stand where it is `deep` (waves.glsl `surf`).
    pub fn surf(&self, deep: f64) -> f64 {
        (1.3 * self.breaks() * smooth(9.0, 2.5, deep)).min(0.74 * deep.max(0.0) + 0.05)
    }

    // `eye`: that the picture is drawn from; `giant`: from the planet's middle, `wide` its radius.
    // `person`, `ship`: how high over the sea the water stands round them, and what water that is (under.glsl `in_water`).
    pub fn frame(&self, eye: D3, giant: D3, wide: f64, person: [f32; 2], ship: [f32; 2]) -> [f32; FRAME] {
        let mut out = [0.0f32; FRAME];
        let w = self.wind.small();
        out[..8].copy_from_slice(&[self.now.len() as f32, self.high as f32, self.breaks() as f32, person[0], w.x, w.y, w.z, self.wind.length() as f32]);
        let (to, moved) = (giant - eye, (eye - self.eye).small());
        let g = to.unit().small();
        out[8..12].copy_from_slice(&[g.x, g.y, g.z, (wide / to.length().max(wide * 1.01)) as f32]);
        for (i, r) in self.now.iter().enumerate() {
            let k = r.way.length();
            out[12 + 8 * i..20 + 8 * i].copy_from_slice(&[r.way.x, r.way.y, r.way.z, r.high, r.phase + r.way.dot(moved), r.keen, k, 0.0]);
        }
        // (in the last numbers of the first three waves, which are free)
        out[19] = person[1];
        out[27] = ship[0];
        out[35] = ship[1];
        out
    }

    // That for whatever is at p, from the planet's middle.
    pub fn round(&self, planet: &Planet, p: D3) -> [f32; 2] {
        let s = planet.site(p.unit());
        if s.still < -1000.0 || s.still < s.height {
            return DRY_THERE;
        }
        [(s.still + self.at(p.unit() * (RADIUS + s.still), s.still - s.height, s.lake)) as f32, s.warmth.max(0.0).min(1.0) as f32 + if s.lake { 2.0 } else { 0.0 }]
    }
}
