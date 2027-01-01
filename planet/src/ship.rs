// How the ship flies; what it looks like is in vessel.rs. (The crate starship has a flight of its own, over flat ground.) It is meant to be flown at once by anybody: it goes where its nose points, hangs in the air when one lets
// go, keeps itself level to the ground below, wherever on the planet that is, and is as fast as its height allows.

use fang::math::{self, Quat, Vec3};
use vela::State;

use crate::d3::{mix, smooth, D3};
use crate::globe::Globe;
use crate::ground::{Planet, RADIUS};
use crate::heavens::{Heavens, Near, Where};
use crate::vessel::LIFT;
use crate::waves::Waves;

pub const LEGS: f64 = LIFT as f64; // the ship's middle over the ground when it stands
pub const SIZE: f32 = 6.5; // for the shade under it

// What the pilot wants, each -1 to 1.
#[derive(Clone, Copy)]
pub struct Stick {
    pub ahead: f64,
    pub turn: f64, // right
    pub nose: f64, // up
    pub rise: f64,
    pub roll: f64, // the right wing down
    pub fast: bool,
}

pub struct Ship {
    pub at: D3,
    pub way: D3, // metres a second
    pub turned: Quat,
    turning: f64,
    nosing: f64,
    rolling: f64,
    free: f64, // 1 while the pilot rolls it and a moment after: so far nothing levels it
    pub bank: f32,
    pub legs: f32,  // 1 out
    pub flame: f32, // 0 to 1, and over that with the booster
    pub lift: f32,  // the jets below
    pub ramp: f32,  // 1 down
    pub ramp_wanted: f32,
    pub door: f32,  // between the rooms, 1 open
    pub standing: bool,
    pub over: f64,  // height over the ground or the sea
    pub feet: [f32; 3], // how high the ground is under each pad, from the plane the ship stands on (vela::State)
    lies: [Vec3; 3],
    pub ramp_ground: f32,
    fan: f32,
    swell: f64,     // afloat: so much the waves lift it, metres, and lean it, to the right and back; only what is seen of it
    rocks: [f32; 2],
}

// Where the pads are: ahead, left and right.
const PADS: [(f64, f64); 3] = [(0.0, -6.85), (-2.75, 2.85), (2.75, 2.85)];
const REACH: f32 = -0.35; // where a leg holds its foot in the air

// The rotation that has -z along `ahead` and y as near to `up` as that allows.
pub fn facing(ahead: D3, up: D3) -> Quat {
    let f = ahead.unit();
    let r = f.cross(up).unit();
    let u = r.cross(f);
    // the matrix with the columns r, u, -f as a quaternion
    let (m00, m10, m20) = (r.x, r.y, r.z);
    let (m01, m11, m21) = (u.x, u.y, u.z);
    let (m02, m12, m22) = (-f.x, -f.y, -f.z);
    let q = [(1.0 + m00 + m11 + m22).max(0.0).sqrt(), (1.0 + m00 - m11 - m22).max(0.0).sqrt(), (1.0 - m00 + m11 - m22).max(0.0).sqrt(), (1.0 - m00 - m11 + m22).max(0.0).sqrt()];
    // from the largest part, which is far from 0
    let mut k = 0;
    for i in 1..4 {
        if q[i] > q[k] {
            k = i;
        }
    }
    let s = 0.5 / q[k];
    let (w, x, y, z) = match k {
        0 => (q[0] * 0.5, (m21 - m12) * s, (m02 - m20) * s, (m10 - m01) * s),
        1 => ((m21 - m12) * s, q[1] * 0.5, (m10 + m01) * s, (m02 + m20) * s),
        2 => ((m02 - m20) * s, (m10 + m01) * s, q[2] * 0.5, (m21 + m12) * s),
        _ => ((m10 - m01) * s, (m02 + m20) * s, (m21 + m12) * s, q[3] * 0.5),
    };
    Quat::new(x as f32, y as f32, z as f32, w as f32).normalized()
}

// The shortest rotation that takes the unit vector a to b, which are close to each other.
pub fn carried(a: D3, b: D3) -> Quat {
    let c = a.cross(b);
    Quat::new(c.x as f32, c.y as f32, c.z as f32, (1.0 + a.dot(b)) as f32).normalized()
}

impl Ship {
    pub fn new(at: D3, ahead: D3) -> Ship {
        Ship { at: at, way: D3::ZERO, turned: facing(ahead, at.unit()), turning: 0.0, nosing: 0.0, rolling: 0.0, free: 0.0, bank: 0.0, legs: 0.0, flame: 0.0, lift: 0.0, ramp: 0.0, ramp_wanted: 0.0, door: 0.0, standing: false, over: 0.0, feet: [REACH; 3], lies: [Vec3::new(0.0, 1.0, 0.0); 3], ramp_ground: 0.0, fan: 0.0, swell: 0.0, rocks: [0.0; 2] }
    }

    pub fn ahead(&self) -> D3 {
        D3::of(self.turned.rotate(Vec3::new(0.0, 0.0, -1.0)))
    }

    // Where its pads are, or would be.
    pub fn pads(&self) -> D3 {
        self.at - D3::of(self.turned.rotate(Vec3::new(0.0, LIFT, 0.0)))
    }

    // As it is drawn: it leans into a bow, and rocks on the water.
    pub fn shown(&self) -> Quat {
        self.turned.mul(Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), self.bank + self.rocks[0])).mul(Quat::from_axis_angle(Vec3::new(1.0, 0.0, 0.0), self.rocks[1])).normalized()
    }
    pub fn shown_at(&self) -> D3 {
        self.at + self.at.unit() * self.swell
    }

    // After a step: what the waves do with it where it floats.
    pub fn float(&mut self, planet: &Planet, waves: &Waves, dt: f64) {
        let d = self.at.unit();
        let (mut to, mut lean) = (0.0, [0.0f64; 2]);
        if self.standing && self.at.length() < 2.0 * RADIUS {
            let s = planet.site(d);
            let deep = s.still - s.height;
            if s.still > -1000.0 && deep > 0.5 {
                let at = |x: f64, z: f64| waves.at((self.at + D3::of(self.turned.rotate(Vec3::new(x as f32, 0.0, z as f32)))).unit() * (RADIUS + s.still), deep, s.lake);
                let (n, l, r) = (at(0.0, -6.5), at(-4.0, 3.5), at(4.0, 3.5));
                to = (n + l + r) / 3.0;
                lean = [(r - l) / 8.0, (n - 0.5 * (l + r)) / 10.0];
            }
        }
        // (it is heavy: short waves pass under it)
        let k = (1.0 - math::exp2((-2.6 * dt) as f32)) as f64;
        self.swell += (to - self.swell) * k;
        for i in 0..2 {
            self.rocks[i] += ((lean[i] * 0.7) as f32 - self.rocks[i]) * k as f32;
        }
    }

    // What the instruments show (ship.frag): metres a second, height over the ground, thrust, legs.
    pub fn dials(&self) -> [f32; 4] {
        [self.way.length() as f32, self.over as f32, self.flame, self.legs]
    }
    pub fn state(&self) -> State {
        State { legs: self.legs, ground: self.feet, lies: self.lies, ramp: self.ramp, ramp_ground: self.ramp_ground, door: self.door, fan: self.fan, nose: self.nosing as f32, roll: (self.turning + self.rolling).max(-1.0).min(1.0) as f32, yaw: self.turning as f32 }
    }

    // Each leg finds the ground under its own pad; in the air it hangs a little low, so that it is there first. At once with dt over 1.
    fn feel(&mut self, land: Option<(D3, Globe)>, dt: f64) {
        let ease = (1.0 - math::exp2((-6.0 * dt * 1.4427) as f32)) as f32;
        let low = self.pads();
        let back = self.turned.conjugate();
        for k in 0..3 {
            let (x, z) = PADS[k];
            let mut want = if self.standing { -0.70 } else { REACH };
            let mut lies = Vec3::new(0.0, 1.0, 0.0);
            if let Some((middle, globe)) = land.as_ref().filter(|_| self.over < 12.0) {
                // (straight down the ship's own mast)
                let under = |x: f64, z: f64| {
                    let p = low + D3::of(self.turned.rotate(Vec3::new(x as f32, 0.0, z as f32))) - *middle;
                    globe.radius() + globe.floor(p.unit()) - p.length()
                };
                let h = under(x, z) as f32;
                let (a, b) = ((under(x + 0.3, z) - under(x - 0.3, z)) as f32 / 0.6, (under(x, z + 0.3) - under(x, z - 0.3)) as f32 / 0.6);
                want = want.max(h.min(0.50));
                lies = Vec3::new(-a, 1.0, -b).normalized().lerp(lies, (((-h - 0.35) * 1.4).max(0.0)).min(1.0)).normalized();
                self.feet[k] = self.feet[k].max(h.min(0.50));
            }
            self.feet[k] += (want - self.feet[k]) * ease;
            self.lies[k] = self.lies[k].lerp(lies, ease).normalized();
        }
        if let Some((middle, globe)) = land.filter(|_| self.standing) {
            let p = low + D3::of(self.turned.rotate(Vec3::new(0.0, 0.0, 9.4))) - middle;
            self.ramp_ground = (globe.radius() + globe.floor(p.unit()) - p.length()) as f32;
        }
        let _ = back;
    }

    // How the ship stands on the ground below: how high over the body's radius the plane is that its pads are made for, and which way that faces. The hull stays level as
    // far as the legs reach, and leans with the slope only for what is left; neither the nose nor the ramp's end go into the ground.
    pub fn footing(globe: &Globe, up: D3, ahead: D3) -> (f64, D3) {
        let f = (ahead - up * ahead.dot(up)).unit();
        let r = f.cross(up);
        let radius = globe.radius();
        let h = |x: f64, z: f64| globe.floor((up + (r * x - f * z) * (1.0 / radius)).unit());
        let (nose, left, right) = (h(0.0, -6.85), h(-2.75, 2.85), h(2.75, 2.85));
        // the plane through the three
        let across = (right - left) / 5.5;
        let along = ((left + right) * 0.5 - nose) / 9.7; // towards the tail
        let left_over = |slope: f64, long: f64, reach: f64| (slope.abs() * long - reach).max(0.0).min(0.30 * long) / long * slope.signum();
        let (across, along) = (left_over(across, 5.5, 0.55), left_over(along, 9.7, 0.65));
        // what the legs have to make up for, half of it up and half of it down
        let rest = [nose + 6.85 * along, left + 2.75 * across - 2.85 * along, right - 2.75 * across - 2.85 * along];
        let mid = (rest[0].max(rest[1]).max(rest[2]) + rest[0].min(rest[1]).min(rest[2])) * 0.5;
        let mut high = mid;
        for (x, z, over) in [(0.0, -6.85, 0.45), (-2.75, 2.85, 0.45), (2.75, 2.85, 0.45), (0.0, -10.0, 0.9), (0.0, 9.6, 0.25), (0.0, 0.0, 0.7), (-7.5, 4.0, 1.2), (7.5, 4.0, 1.2)] {
            high = high.max(h(x, z) - over - across * x - along * z);
        }
        (high, (up - r * across + f * along).unit())
    }

    // Put on its legs on the ground below.
    pub fn stand(&mut self, planet: &Planet, sky: &Heavens) {
        let there = sky.at(planet, self.at);
        if let Some((middle, globe)) = sky.ground(planet, there.near) {
            let (high, lies) = Ship::footing(&globe, there.up, self.ahead());
            self.at = middle + there.up * (globe.radius() + high + LEGS);
            let f = self.ahead();
            self.turned = facing(f - lies * f.dot(lies), lies);
            self.over = LEGS;
            self.standing = true;
            self.feel(Some((middle, globe)), 2.0);
        }
    }

    // How fast it goes at a height: slowly among the trees, round the planet in a minute from above, and to the giant in another.
    pub fn pace(over: f64) -> f64 {
        (32.0 + 0.55 * over.max(0.0)).min(900.0) + 0.10 * (over - 9000.0).max(0.0)
    }

    pub fn step(&mut self, planet: &Planet, sky: &Heavens, s: &Stick, dt: f64) {
        let Where { near, up, over, level } = sky.at(planet, self.at);
        // close to the ground it is the ground under the pads that counts
        let mut seat = None;
        let over = match sky.ground(planet, near) {
            Some((middle, globe)) if over < 30.0 => {
                let (high, facing) = Ship::footing(&globe, up, self.ahead());
                seat = Some((high, facing));
                (self.at - middle).length() - globe.radius() - high
            }
            _ => over,
        };
        self.over = over;
        // the ramp comes up before it goes
        let mut s = *s;
        if self.standing && (s.ahead > 0.1 || s.rise > 0.1) {
            self.ramp_wanted = 0.0;
        }
        if self.standing && self.ramp > 0.3 {
            s = Stick { ahead: 0.0, turn: 0.0, nose: 0.0, rise: 0.0, roll: 0.0, fast: false };
        }
        let s = &s;
        let to = |v: f32, want: f32, rate: f64| if v < want { (v + (rate * dt) as f32).min(want) } else { (v - (rate * dt) as f32).max(want) };
        if !self.standing {
            self.ramp_wanted = 0.0;
        }
        self.ramp = to(self.ramp, self.ramp_wanted, 1.3);
        let land = sky.ground(planet, near).filter(|_| over < if near == Near::Moon { 1400.0 } else { 2900.0 }); // that it can touch
        let home = land.is_some();
        let standing = home && over < LEGS + 0.15;
        self.standing = standing;
        let ease = |rate: f64| 1.0 - math::exp2((-rate * dt * 1.4427) as f32) as f64;
        // steering
        self.turning = mix(self.turning, s.turn * if standing { 0.5 } else { 1.0 }, ease(5.0));
        self.nosing = mix(self.nosing, s.nose, ease(5.0));
        // (not so low that a wing would go into the ground: there it comes level at once)
        let room = if standing { 0.0 } else if home { smooth(LEGS + 2.0, LEGS + 9.0, over) } else { 1.0 };
        self.rolling = mix(self.rolling, s.roll * room, ease(6.0));
        // let go, it hangs there for a moment and then comes level by and by
        self.free = if s.roll != 0.0 { 1.0 } else { (self.free - dt / 1.8).max(0.0) }.min(room);
        let right = D3::of(self.turned.rotate(Vec3::new(1.0, 0.0, 0.0)));
        // between the bodies nothing is up: there it turns about itself, and so it does while it is rolled
        let flat = level * (1.0 - smooth(0.0, 0.5, self.free));
        let mast = D3::of(self.turned.rotate(Vec3::new(0.0, 1.0, 0.0)));
        let turn = Quat::from_axis_angle((mast * (1.0 - flat) + up * flat).unit().small(), (-self.turning * 1.15 * dt) as f32);
        let climb = self.ahead().dot(up);
        // no loops: the nose stops short of straight up and down
        let free = if self.nosing * mast.dot(up) > 0.0 { smooth(0.99, 0.93, climb) } else { smooth(0.99, 0.93, -climb) };
        let nose = Quat::from_axis_angle(right.small(), (self.nosing * 0.9 * dt * mix(1.0, free, level)) as f32);
        let roll = Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), (-self.rolling * 2.2 * dt) as f32);
        self.turned = turn.mul(nose).mul(self.turned).mul(roll).normalized();
        // where it goes
        let boost = if s.fast { 2.6 } else { 1.0 };
        let pace = Ship::pace(match near {
            Near::Planet => over,
            Near::Giant => over.max(0.0) + 700.0,
            Near::Moon => over + 60.0,
        });
        let mut want = self.ahead() * (pace * boost * if s.ahead < 0.0 { s.ahead * 0.35 } else { s.ahead }) + up * (s.rise * (6.0 + 0.5 * pace) * boost.min(1.8));
        // it keeps clear of what it is about to run into
        let speed = self.way.length();
        if let Some((middle, globe)) = land.filter(|_| speed > 12.0) {
            for k in 1..4 {
                let t = 0.35 * k as f64;
                let p = self.at + self.way * t - middle;
                let need = globe.radius() + globe.floor(p.unit()) + 4.0 + 0.06 * speed - p.length();
                if need > 0.0 {
                    want = want + up * (need / t * 1.3);
                }
            }
        }
        self.way = self.way + (want - self.way) * ease(if s.ahead == 0.0 && s.rise == 0.0 { 1.7 } else { 1.3 });
        // left alone close to the ground it sets itself down
        if s.ahead == 0.0 && s.rise == 0.0 && speed < 6.0 && home && self.over < 14.0 && !standing {
            self.way = self.way - up * ((1.4 + 0.25 * self.over) * ease(3.0));
        }
        self.at = self.at + self.way * dt;
        let kept = sky.held(self.at);
        if (kept - self.at).length() > 0.0 {
            // what stops it takes the part of its way that goes there
            let out = (kept - self.at).unit();
            self.way = self.way - out * self.way.dot(out).min(0.0);
            self.at = kept;
        }
        let there = sky.at(planet, self.at);
        let now = if there.near == near { there.up } else { up };
        if let Some((middle, globe)) = land {
            let floor = match seat {
                Some((high, _)) => high.max(globe.floor(now) - 0.7),
                None => globe.floor(now),
            } + globe.radius() + LEGS;
            if (self.at - middle).length() < floor {
                self.at = middle + now * floor;
                let down = self.way.dot(now);
                if down < 0.0 {
                    self.way = self.way - now * down;
                }
                if s.ahead == 0.0 {
                    self.way = self.way * (1.0 - ease(5.0));
                }
            }
        }
        // the ground bends away below it, and it with the ground
        if level > 0.0 {
            self.turned = Quat::IDENTITY.nlerp(carried(up, now), level as f32).mul(self.turned);
        }
        // level: what is right of it stays as high as what is left; standing on its legs the nose comes down too
        let mut f = self.ahead();
        if standing {
            f = f - now * (f.dot(now) * ease(3.0));
        }
        // and it lies as the ground does
        let tilt = match seat {
            Some((_, facing)) => (now + (facing - now) * smooth(LEGS + 2.5, LEGS + 0.2, self.over)).unit(),
            None => now,
        };
        if standing {
            f = f - tilt * (f.dot(tilt) * ease(3.0));
        }
        let flat = facing(f, tilt);
        self.turned = self.turned.nlerp(if self.turned.dot(flat) < 0.0 { Quat::new(-flat.x, -flat.y, -flat.z, -flat.w) } else { flat }, ease(4.0 * level * (1.0 - smooth(0.0, 0.8, self.free)) * smooth(0.0, 0.05, 1.0 - f.unit().dot(now).abs())) as f32).normalized();
        self.over = match (land, seat) {
            (Some((middle, globe)), Some((high, _))) => (self.at - middle).length() - globe.radius() - high,
            _ => there.over,
        };
        self.bank = mix(self.bank as f64, -self.turning * 0.65 * smooth(4.0, 30.0, speed), ease(4.0)) as f32;
        let out = if home && self.over < 26.0 && speed < 30.0 { 1.0 } else { 0.0 };
        self.legs = mix(self.legs as f64, out, ease(3.0)) as f32;
        let burn = (s.ahead.max(0.0) * boost).max(0.35 * s.rise.abs()).max(if standing { 0.0 } else { 0.16 + 0.44 * smooth(15.0, 400.0, self.way.length()) });
        self.flame = mix(self.flame as f64, burn, ease(6.0)) as f32;
        let jets = if standing { 0.0 } else if home { 1.1 * smooth(45.0, 8.0, self.over) + 0.5 * s.rise.max(0.0) } else { 0.0 };
        self.lift = mix(self.lift as f64, jets, ease(5.0)) as f32;
        self.fan = (self.fan + (if standing { 1.5 } else { 14.0 } + 26.0 * self.flame.min(1.5)) * dt as f32) % 6.2831853;
        let land = sky.ground(planet, near).filter(|_| home);
        self.feel(land, dt);
    }
}
