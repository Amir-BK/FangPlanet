// The way somebody has gone through the grass: the steps of the last minutes, and for a patch of blades the one or two stretches of it that lead through there. A
// patch takes them along in its record (woods.rs), and blade.vert lays the blades down along them.

use fang::math::Vec3;

use crate::d3::D3;

const PACE: f64 = 0.45; // metres from one step that is kept to the next
const KEPT: usize = 700; // steps: 300 m
const LASTS: f64 = 240.0; // seconds until the grass has risen again
const REACH: f32 = 1.5; // metres from a patch's middle from which a stretch matters to it

#[derive(Clone, Copy)]
struct Step {
    at: D3, // from the planet's middle
    time: f64,
    begins: bool, // no stretch leads here from the one before: somebody stepped off the ramp, or came down from a jump
}

pub struct Trail {
    steps: Vec<Step>,
    down: bool, // on the ground last time
    now: D3,
}

// A stretch as a patch takes it along: which way it leads (256ths of a turn from the patch's first axis, before its own turn), how far beside the patch's middle
// (128 is none, 100 to the metre), and how flat the grass is there.
pub type Stretch = [u8; 3];

impl Trail {
    pub fn new() -> Trail {
        Trail { steps: Vec::new(), down: false, now: D3::ZERO }
    }

    pub fn clear(&mut self) {
        self.steps.clear();
        self.down = false;
    }

    // Somebody is at `at` now, on the ground or not.
    pub fn step(&mut self, at: D3, down: bool, time: f64) {
        let far = self.steps.last().map_or(1.0e9, |s| (at - s.at).length());
        if down && (far > PACE || !self.down) {
            if self.steps.len() >= KEPT {
                self.steps.remove(0);
            }
            self.steps.push(Step { at: at, time: time, begins: !self.down || far > 4.0 * PACE });
        }
        self.down = down;
        self.now = at;
    }

    // The steps near the eye, as woods.rs asks for them: from the eye, where each begins and ends, and how flat it is.
    pub fn near(&self, eye: D3, time: f64, within: f64, out: &mut Vec<(Vec3, Vec3, f32)>) {
        out.clear();
        for i in 1..self.steps.len() {
            let (a, b) = (self.steps[i - 1], self.steps[i]);
            let left = 1.0 - (time - b.time) / LASTS;
            if b.begins || left <= 0.0 || (b.at - eye).length() > within {
                continue;
            }
            out.push(((a.at - eye).small(), (b.at - eye).small(), left.min(1.0).sqrt() as f32));
        }
        if let Some(s) = if self.down { self.steps.last() } else { None } {
            out.push(((s.at - eye).small(), (self.now - eye).small(), 1.0));
        }
    }
}

// The flattest stretches through the patch at `foot`, whose axes on the ground are `e` and `n`; the second leads another way than the first.
pub fn through(near: &[(Vec3, Vec3, f32)], foot: Vec3, e: Vec3, n: Vec3) -> [Stretch; 2] {
    let mut best = [[0u8, 128, 0]; 2];
    let mut ways = [Vec3::ZERO; 2];
    for &(a, b, flat) in near.iter() {
        let to = (a + b) * 0.5 - foot;
        if to.length() > REACH {
            continue;
        }
        let way = b - a;
        let (x, y) = (way.dot(e), way.dot(n));
        let long = (x * x + y * y).sqrt();
        if long < 0.05 {
            continue;
        }
        let (x, y) = (x / long, y / long);
        let beside = to.dot(n) * x - to.dot(e) * y;
        // the nearest of the steps through a patch tells best how the way leads there
        let press = ((flat * (1.0 - 0.35 * to.length() / REACH)) * 255.0) as u8;
        let turn = fang::math::atan2(y, x) * (256.0 / 6.2831853);
        let it = [(turn + 256.5) as i32 as u8, (128.0 + beside * 100.0).max(0.0).min(255.0) as u8, press];
        let same = |w: Vec3| (w.x * x + w.y * y).abs() > 0.8;
        if best[0][2] == 0 || (same(ways[0]) && press > best[0][2]) {
            best[0] = it;
            ways[0] = Vec3::new(x, y, 0.0);
        } else if !same(ways[0]) && press > best[1][2] {
            best[1] = it;
            ways[1] = Vec3::new(x, y, 0.0);
        }
    }
    best
}
