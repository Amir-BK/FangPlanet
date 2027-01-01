// Rain that strikes the ship: where a drop hits the hull it bursts, a few bright specks fly off and a little mist hangs there for a moment. In flight they strike what is
// ahead. All of it is told in the ship's frame, from between its pads.

use fang::color::Color;
use fang::math::{Quat, Vec3};
use fangvk::mesh::Vertex;

use crate::ground::{next, part};
use crate::shape::corner;
use crate::vessel::{Vessel, LIFT};

const MANY: f64 = 2600.0; // bursts a second in the hardest rain
const MOST: usize = 600;
const LASTS: f32 = 0.26;

struct Splash {
    at: Vec3,
    out: Vec3, // the way the skin faces
    age: f32,
    lasts: f32,
    hard: f32, // 0 to 1: how fast the drop came
    own: u32,
}

pub struct Splashes {
    all: Vec<Splash>,
    due: f64,
    h: u32,
}

fn beside(n: Vec3) -> (Vec3, Vec3) {
    let a = if n.y.abs() > 0.8 { Vec3::new(1.0, 0.0, 0.0) } else { Vec3::new(0.0, 1.0, 0.0) };
    let e = a.cross(n).normalized();
    (e, n.cross(e))
}

impl Splashes {
    pub fn new() -> Splashes {
        Splashes { all: Vec::new(), due: 0.0, h: 4711 }
    }

    // `along`: how the drops come, metres a second in the ship's frame; `much`: how hard it rains. `dt` below 0: one has just come here.
    pub fn step(&mut self, vessel: &Vessel, along: Vec3, much: f64, dt: f64) {
        if dt < 0.0 {
            self.all.clear();
        }
        let new = dt < 0.0;
        for s in self.all.iter_mut() {
            s.age += dt.max(0.0) as f32;
        }
        self.all.retain(|s| s.age < s.lasts);
        let fast = along.length();
        if much < 0.02 || fast < 0.5 {
            self.due = 0.0;
            return;
        }
        let way = along * (1.0 / fast);
        let (e, n) = beside(way);
        self.due += MANY * much * if new { LASTS as f64 * 0.8 } else { dt };
        while self.due >= 1.0 {
            self.due -= 1.0;
            let mut draw = || {
                self.h = next(self.h);
                part(self.h) as f32
            };
            let (a, b, c, d) = (draw() * 2.0 - 1.0, draw() * 2.0 - 1.0, draw(), draw());
            if self.all.len() >= MOST {
                continue;
            }
            let from = Vec3::new(0.0, LIFT, -0.5) + e * (a * 10.5) + n * (b * 10.5) - way * 26.0;
            if let Some((t, p)) = vessel.struck(from, way) {
                if t > 50.0 {
                    continue;
                }
                self.all.push(Splash { at: p, out: vessel.faces(p), age: if new { c * LASTS * 0.6 } else { 0.0 }, lasts: LASTS * (0.6 + 0.8 * d), hard: (fast / 60.0).min(1.0), own: self.h });
            }
        }
    }

    // As corners for the painter of the rain. `ship`: its middle from the eye.
    pub fn draw(&self, ship: Vec3, q: Quat, day: f32, out: &mut Vec<Vertex>) {
        let bright = Color::rgb(226, 234, 242).scaled(0.12 + 0.88 * day);
        for s in self.all.iter() {
            let up = q.rotate(s.out);
            let at = ship + q.rotate(s.at - Vec3::new(0.0, LIFT, 0.0)) + up * 0.05;
            let far = at.length();
            if far < 0.4 || far > 130.0 {
                continue;
            }
            let (e, n) = beside(up);
            let k = s.age / s.lasts;
            let look = at * (1.0 / far);
            let v = |p: Vec3, a: f32| corner(p, Vec3::ZERO, bright, (255.0 * a.max(0.0).min(1.0)) as u8);
            let mut h = s.own;
            // the specks: thrown out to all sides, and down again
            for _ in 0..4 {
                h = next(h);
                let turn = part(h) as f32 * 6.2831853;
                h = next(h);
                let steep = 0.5 + 0.9 * part(h) as f32;
                let way = (e * fang::math::cos(turn) + n * fang::math::sin(turn) + up * steep).normalized();
                let fly = |age: f32| at + way * (age * (1.3 + 1.8 * s.hard)) + up * (-3.5 * age * age);
                let (a, b) = (fly(s.age), fly(s.age + 0.045));
                let wide = (b - a).cross(look).normalized() * (0.004 + 0.0008 * far);
                let light = 0.80 * (1.0 - k);
                let (p0, p1, p2, p3) = (v(a - wide, light), v(a + wide, light), v(b + wide, light), v(b - wide, light));
                out.extend_from_slice(&[p0, p1, p2, p0, p2, p3]);
            }
            // the mist: a soft round patch that grows and is gone
            if s.own & 1 == 0 {
                let wide = 0.10 + (0.34 + 0.20 * s.hard) * k;
                let (x, y) = beside(look);
                let middle = at + up * (0.05 + 0.10 * k);
                let c = v(middle, 0.30 * (1.0 - k) * (far * 0.5).min(1.0));
                let rim = |i: i32| {
                    let a = i as f32 * 1.0471976;
                    v(middle + x * (wide * fang::math::cos(a)) + y * (wide * fang::math::sin(a)), 0.0)
                };
                for i in 0..6 {
                    out.extend_from_slice(&[c, rim(i), rim(i + 1)]);
                }
            }
        }
    }
}
