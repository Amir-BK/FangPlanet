// flight - planetary & orbital VTOL/cruise flight controller behind a clean SpaceField trait.
// Works on flat outpost terrain here (FlatOutpostField) and plugs straight into the planet's Planet + Heavens
// via a ~15-line adapter (the tiny planet does not use it: y is always up in it).
//
// Features:
//   - Smooth arcade-tactile VTOL + cruise flight (W/S ahead/back, A/D + mouse yaw/pitch, Space/Ctrl up/down, Shift boost)
//   - Automatic ramp seal on takeoff
//   - Automatic landing gear deployment/retraction (or manual toggle)
//   - Gentle hands-off touchdown when hovering low over the ground
//   - Cruise hold when the pilot leaves the seat mid-flight to walk around inside the ship!

use fang::math::{exp2, Quat, Vec3};

use crate::model::AnimState;

#[derive(Clone, Copy)]
pub struct FieldSample {
    pub up: Vec3,         // local planet up (unit)
    pub altitude: f64,    // height of landing pads (y = 0) above ground surface, metres
    pub level: f64,       // 1.0 near a gravity well (horizon auto-levels), 0.0 in deep space
    pub max_speed: f64,   // metres/s envelope at current altitude
    pub ground_y: f64,    // ground surface y below the ship (used by flat worlds)
}

pub trait SpaceField {
    fn sample(&self, pos: [f64; 3]) -> FieldSample;
    fn ground_height(&self, x: f64, z: f64) -> f64;
}

// Flat planetary outpost basin: landing pad is flat at y = 0.0 out to r = 18 m, crater rim rises beyond r = 42 m.
pub struct FlatOutpostField;

impl FlatOutpostField {
    pub fn crater_height(x: f64, z: f64) -> f64 {
        let r = (x * x + z * z).sqrt();
        if r <= 24.0 {
            return 0.0;
        }
        let t = ((r - 24.0) / 145.0).max(0.0).min(1.0);
        let rim = t * t * (3.0 - 2.0 * t);
        let ang = z.atan2(x);
        let ridge = 1.0 + 0.24 * (ang * 3.0 + 0.5).sin() + 0.14 * (ang * 7.0 - 1.1).cos();
        let rolling = (x * 0.045).sin() * (z * 0.042).cos() * 2.6 + ((x + z) * 0.09).sin() * 0.9;
        let fade = ((r - 24.0) / 18.0).max(0.0).min(1.0);
        let outer = if r > 180.0 { 1.0 - ((r - 180.0) / 120.0).max(0.0).min(0.45) } else { 1.0 };
        (rim * 28.0 * ridge * outer + rolling * fade).max(-0.2)
    }
}

impl SpaceField for FlatOutpostField {
    fn sample(&self, pos: [f64; 3]) -> FieldSample {
        let g = FlatOutpostField::crater_height(pos[0], pos[2]);
        let alt = pos[1] - g;
        let pace = (32.0 + 0.55 * alt.max(0.0)).min(420.0);
        FieldSample { up: Vec3::new(0.0, 1.0, 0.0), altitude: alt, level: 1.0, max_speed: pace, ground_y: g }
    }
    fn ground_height(&self, x: f64, z: f64) -> f64 {
        FlatOutpostField::crater_height(x, z)
    }
}

#[derive(Clone, Copy)]
pub struct Stick {
    pub ahead: f64,
    pub turn: f64,  // + right
    pub nose: f64,  // + up
    pub rise: f64,  // + up
    pub boost: bool,
}

impl Stick {
    pub fn idle() -> Stick {
        Stick { ahead: 0.0, turn: 0.0, nose: 0.0, rise: 0.0, boost: false }
    }
}

pub struct ShipState {
    pub pos: [f64; 3], // metres (ship origin at landing pad plane y = 0.0 when landed)
    pub vel: [f64; 3],
    pub rot: Quat,     // -Z forward, +Y up
    yaw_rate: f64,
    pitch_rate: f64,
    pub bank: f32,
    pub gear: f32,
    pub gear_manual: Option<bool>,
    pub ramp: f32,
    pub ramp_want: f32,
    pub door: f32,
    pub door_manual: Option<bool>,
    pub flame: f32,
    pub vtol_flame: f32,
    pub altitude: f64,
    pub landed: bool,
    pub cruise_hold: bool,
}

fn ease(rate: f64, dt: f64) -> f64 {
    1.0 - exp2((-rate * dt * 1.442695) as f32) as f64
}

fn mix64(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

fn v_add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn v_sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn v_mul(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn v_dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn v_len(a: [f64; 3]) -> f64 {
    v_dot(a, a).sqrt()
}

pub fn facing(ahead: Vec3, up: Vec3) -> Quat {
    let f = ahead.normalized();
    let u0 = up.normalized();
    let r = f.cross(u0).normalized();
    let u = r.cross(f).normalized();
    let (m00, m10, m20) = (r.x, r.y, r.z);
    let (m01, m11, m21) = (u.x, u.y, u.z);
    let (m02, m12, m22) = (-f.x, -f.y, -f.z);
    let q = [
        (1.0 + m00 + m11 + m22).max(0.0).sqrt(),
        (1.0 + m00 - m11 - m22).max(0.0).sqrt(),
        (1.0 - m00 + m11 - m22).max(0.0).sqrt(),
        (1.0 - m00 - m11 + m22).max(0.0).sqrt(),
    ];
    let mut k = 0;
    for i in 1..4 {
        if q[i] > q[k] {
            k = i;
        }
    }
    let s = 0.5 / q[k].max(1.0e-6);
    let (w, x, y, z) = match k {
        0 => (q[0] * 0.5, (m21 - m12) * s, (m02 - m20) * s, (m10 - m01) * s),
        1 => ((m21 - m12) * s, q[1] * 0.5, (m10 + m01) * s, (m02 + m20) * s),
        2 => ((m02 - m20) * s, (m10 + m01) * s, q[2] * 0.5, (m21 + m12) * s),
        _ => ((m10 - m01) * s, (m02 + m20) * s, (m21 + m12) * s, q[3] * 0.5),
    };
    Quat::new(x, y, z, w).normalized()
}

impl ShipState {
    pub fn parked(pos: [f64; 3], ahead: Vec3) -> ShipState {
        ShipState {
            pos: pos,
            vel: [0.0; 3],
            rot: facing(ahead, Vec3::new(0.0, 1.0, 0.0)),
            yaw_rate: 0.0,
            pitch_rate: 0.0,
            bank: 0.0,
            gear: 1.0,
            gear_manual: None,
            ramp: 1.0,
            ramp_want: 1.0,
            door: 0.0,
            door_manual: None,
            flame: 0.16,
            vtol_flame: 0.0,
            altitude: 0.0,
            landed: true,
            cruise_hold: false,
        }
    }

    pub fn ahead(&self) -> Vec3 {
        self.rot.rotate(Vec3::new(0.0, 0.0, -1.0)).normalized()
    }

    pub fn up(&self) -> Vec3 {
        self.rot.rotate(Vec3::new(0.0, 1.0, 0.0)).normalized()
    }

    pub fn speed(&self) -> f64 {
        v_len(self.vel)
    }

    pub fn anim(&self, time: f32) -> AnimState {
        AnimState { gear: self.gear, ramp: self.ramp, door: self.door, flame: self.flame, vtol_flame: self.vtol_flame, time: time }
    }

    pub fn step(&mut self, field: &dyn SpaceField, stick: &Stick, door_auto_open: bool, dt: f64) {
        let f = field.sample(self.pos);
        self.altitude = f.altitude;
        let up = [f.up.x as f64, f.up.y as f64, f.up.z as f64];

        // Takeoff command automatically seals the rear boarding ramp!
        let wants_takeoff = stick.rise > 0.1 || stick.ahead > 0.15;
        if self.landed && wants_takeoff {
            self.ramp_want = 0.0;
        }
        // Smoothly animate ramp, bulkhead door, and landing gear
        let ramp_rate = 1.45 * dt as f32;
        if self.ramp < self.ramp_want {
            self.ramp = (self.ramp + ramp_rate).min(self.ramp_want);
        } else if self.ramp > self.ramp_want {
            self.ramp = (self.ramp - ramp_rate).max(self.ramp_want);
        }
        let door_want = match self.door_manual {
            Some(true) => 1.0,
            Some(false) => 0.0,
            None => if door_auto_open { 1.0 } else { 0.0 },
        };
        let door_rate = 2.2 * dt as f32;
        if self.door < door_want {
            self.door = (self.door + door_rate).min(door_want);
        } else if self.door > door_want {
            self.door = (self.door - door_rate).max(door_want);
        }

        let speed = v_len(self.vel);
        let auto_gear = f.altitude < 34.0 || (f.altitude < 55.0 && speed < 30.0);
        let gear_want = if self.landed {
            1.0
        } else {
            match self.gear_manual {
                Some(true) => 1.0,
                Some(false) => 0.0,
                None => if auto_gear { 1.0 } else { 0.0 },
            }
        };
        let gear_rate = 0.9 * dt as f32;
        if self.gear < gear_want {
            self.gear = (self.gear + gear_rate).min(gear_want);
        } else if self.gear > gear_want {
            self.gear = (self.gear - gear_rate).max(gear_want);
        }

        // Steering & orientation
        let turn_cmd = if self.cruise_hold { 0.0 } else { stick.turn };
        let nose_cmd = if self.cruise_hold { 0.0 } else { stick.nose };
        self.yaw_rate = mix64(self.yaw_rate, turn_cmd * if self.landed { 0.35 } else { 1.0 }, ease(5.0, dt));
        self.pitch_rate = mix64(self.pitch_rate, nose_cmd, ease(5.0, dt));

        let right = self.rot.rotate(Vec3::new(1.0, 0.0, 0.0));
        let yaw_q = Quat::from_axis_angle(f.up, (-self.yaw_rate * 1.15 * dt) as f32);
        let climb = self.ahead().dot(f.up) as f64;
        let pitch_limit = if (self.pitch_rate > 0.0 && climb > 0.90) || (self.pitch_rate < 0.0 && climb < -0.90) { 0.0 } else { 1.0 };
        let pitch_q = Quat::from_axis_angle(right, (self.pitch_rate * 0.88 * dt * pitch_limit) as f32);
        self.rot = yaw_q.mul(pitch_q).mul(self.rot).normalized();

        // Desired velocity
        let boost = if stick.boost { 2.4 } else { 1.0 };
        let ah = self.ahead();
        let ah_d = [ah.x as f64, ah.y as f64, ah.z as f64];
        let want = if self.cruise_hold {
            // Smoothly hold current horizontal cruise speed while keeping altitude flat
            let horiz = v_sub(self.vel, v_mul(up, v_dot(self.vel, up)));
            horiz
        } else if self.landed && self.ramp > 0.35 {
            [0.0; 3]
        } else {
            let fwd_speed = f.max_speed * boost * if stick.ahead < 0.0 { stick.ahead * 0.35 } else { stick.ahead };
            let rise_speed = stick.rise * (12.0 + 0.35 * f.max_speed) * boost.min(1.5);
            v_add(v_mul(ah_d, fwd_speed), v_mul(up, rise_speed))
        };

        let resp = if self.cruise_hold { 2.5 } else if stick.ahead == 0.0 && stick.rise == 0.0 { 1.8 } else { 1.4 };
        self.vel = v_add(self.vel, v_mul(v_sub(want, self.vel), ease(resp, dt)));

        // Gentle hands-off auto-touchdown when hovering low
        if !self.cruise_hold && !self.landed && stick.ahead == 0.0 && stick.rise == 0.0 && speed < 6.5 && f.altitude < 12.0 {
            let sink = (1.5 + 0.25 * f.altitude) * ease(3.0, dt);
            self.vel = v_sub(self.vel, v_mul(up, sink));
        }

        // Integrate position
        self.pos = v_add(self.pos, v_mul(self.vel, dt));

        // Ground contact
        let after = field.sample(self.pos);
        self.altitude = after.altitude;
        if self.pos[1] <= after.ground_y + 0.02 && (!wants_takeoff || self.ramp > 0.35) {
            self.pos[1] = after.ground_y;
            if self.vel[1] < 0.0 {
                self.vel[1] = 0.0;
            }
            if stick.ahead == 0.0 {
                self.vel = v_mul(self.vel, 1.0 - ease(6.0, dt));
            }
            self.landed = true;
            self.cruise_hold = false;
        } else if self.pos[1] > after.ground_y + 0.15 {
            self.landed = false;
        }

        // Horizon leveling (always when landed or cruise_hold, gentle roll-leveling in flight)
        let mut flat_fwd = self.ahead();
        if self.landed || self.cruise_hold {
            flat_fwd = flat_fwd - f.up * flat_fwd.dot(f.up);
        }
        if flat_fwd.length_sq() > 1.0e-4 {
            let flat = facing(flat_fwd, f.up);
            let target = if self.rot.dot(flat) < 0.0 { Quat::new(-flat.x, -flat.y, -flat.z, -flat.w) } else { flat };
            let level_rate = if self.landed || self.cruise_hold { 4.8 } else { 3.5 * f.level };
            self.rot = self.rot.nlerp(target, ease(level_rate, dt) as f32).normalized();
        }

        // Banking visual tilt
        let bank_goal = if self.landed || self.cruise_hold { 0.0 } else { -self.yaw_rate * 0.58 * (speed / 28.0).min(1.0) };
        self.bank = mix64(self.bank as f64, bank_goal, ease(4.0, dt)) as f32;

        // Thruster plumes
        let fwd_burn = if self.cruise_hold {
            (speed / 35.0).max(0.25).min(1.2)
        } else {
            (stick.ahead.max(0.0) * boost).max(if self.landed { 0.14 } else { 0.25 })
        };
        let vtol_goal = if self.landed {
            0.0
        } else if self.altitude < 22.0 {
            ((1.0 - self.altitude / 22.0) * 0.9 + stick.rise.abs() * 0.6).min(1.4)
        } else {
            stick.rise.abs() * 0.5
        };
        self.flame = mix64(self.flame as f64, fwd_burn, ease(6.0, dt)) as f32;
        self.vtol_flame = mix64(self.vtol_flame as f64, vtol_goal, ease(6.0, dt)) as f32;
    }

    // Visual orientation including banking roll.
    pub fn visual_rot(&self) -> Quat {
        self.rot.mul(Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), self.bank)).normalized()
    }
}
