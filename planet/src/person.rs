// Whoever flies the ship: they can get up from the chair, walk about aboard while it flies, go down the ramp and walk on the planet or the second moon. The figure
// and how it moves are FangWorld's player (worldlib's Character, through starship's pilot.rs), the camera behind it FangWorld's spring arm, and the ship's rooms
// are starship's. All of that walks on flat ground. So outside it is given a flat frame of a step's size that goes along with the person: y is up from the body's
// middle at that place, -z the way that a yaw of 0 looks.

use fang::math::{cos, sin, Quat, Vec3};
use starship::interior::{self, Action, DECK_Y, SEAT_POS};
use starship::pilot::{Go, Pilot, PlayerGrid, PULL, UNITS};
use worldlib::character::{Boom, LEVEL_TILT, SWIM_DEPTH};

use crate::d3::D3;
use crate::globe::Globe;
use crate::ground::Planet;
use crate::heavens::Heavens;
use crate::ship::{carried, facing, Ship};
use crate::waves::Waves;

const SWIMS: f64 = SWIM_DEPTH / UNITS; // a swimmer's feet are so far under the still water, however deep it is
const SLOWS: f64 = 0.25; // and from this depth on one is slower
const MOONS: f64 = 1.62 / 9.81; // of the pull, on the second moon

#[derive(Clone, Copy)]
pub struct Steps {
    pub ahead: f32,
    pub right: f32,
    pub fast: bool,
    pub jump: bool,
    pub crouch: bool,
    pub turn: f32, // radians, to the right
    pub nose: f32, // up
}

pub struct Person {
    pub pilot: Pilot,
    pub at: D3, // the feet, when outside, from the planet's middle
    pub frame: Quat,
    pub hop: f64, // over the ground
    datum: f64,   // how high `at` is over the body's radius
    pub eyes_out: bool, // outside: seen through their own eyes, instead of from behind
    pub eyes_in: bool,  // and aboard
    boom: Boom,
    snap: bool, // the boom is to be put where it belongs at once
    eyes: Vec3, // where one's own eyes are from the feet, eased
    eyes_snap: bool, // and they are to be put there at once
}

fn on_ball(middle: D3, globe: &Globe, p: D3) -> (D3, f64) {
    let up = (p - middle).unit();
    let s = globe.site_for(up, 0.0);
    // through water one wades on its bed, and swims where that is too deep
    let deep = -s.over.min(0.0);
    (middle + up * (globe.radius() + s.height + (deep - SWIMS).max(0.0)), deep)
}

// Whether a place in the ship, from its pads, is air that the camera may be in.
fn in_cabin(p: Vec3, ramp: f32, door: f32) -> bool {
    if p.z > interior::RAMP_Z0 {
        // through the open hatch: between its sides, and beyond the ramp anywhere
        return ramp > 0.65 && (p.z > interior::RAMP_Z1 || p.x.abs() < interior::RAMP_HALF_W) && (p.z > interior::RAMP_Z0 + 0.3 || p.y < 3.25);
    }
    let half = if p.z >= interior::DOOR_Z {
        1.65
    } else if p.z >= -3.0 {
        1.85
    } else {
        let t = ((-3.0 - p.z) / 4.5).max(0.0).min(1.0);
        1.85 * (1.0 - t) + 1.02 * t
    };
    if p.z < -6.4 || p.x.abs() > half - 0.14 || p.y > 3.25 || p.y < DECK_Y + 0.15 {
        return false;
    }
    // the two bulkheads have their doorways
    if (p.z - interior::DOOR_Z).abs() < 0.22 && (door <= 0.65 || p.x.abs() > interior::DOOR_HALF_W - 0.1 || p.y > 3.0) {
        return false;
    }
    !((p.z + 3.0).abs() < 0.22 && p.x.abs() > 0.98)
}

impl Person {
    pub fn new() -> Person {
        let mut p = Person { pilot: Pilot::new([0.0; 3], 0.0), at: D3::ZERO, frame: Quat::IDENTITY, hop: 0.0, datum: 0.0, eyes_out: false, eyes_in: true, boom: Boom::new(0.0), snap: true, eyes: Vec3::ZERO, eyes_snap: true };
        p.sit();
        p
    }

    pub fn aboard(&self) -> bool {
        self.pilot.grid == PlayerGrid::OnShip
    }

    pub fn flies(&self) -> bool {
        self.pilot.seated
    }

    pub fn sit(&mut self) {
        self.pilot.place_on_ship(SEAT_POS, 0.0, true);
        self.pilot.pitch = 0.0;
        self.pilot.push_mesh([0.0; 3], Quat::IDENTITY, [0.0; 3], 1.0, &mut Vec::new()); // (for where the head is)
        self.placed();
    }

    pub fn get_up(&mut self) {
        self.pilot.place_on_ship(Vec3::new(0.0, DECK_Y, -4.65), 3.1416, false);
        self.pilot.pitch = 0.0;
        self.placed();
    }

    pub fn stand_aboard(&mut self, x: f32, z: f32, yaw: f32) {
        self.pilot.place_on_ship(Vec3::new(x, DECK_Y, z), yaw, false);
        self.pilot.pitch = 0.0;
        self.placed();
    }

    fn placed(&mut self) {
        self.hop = 0.0;
        self.snap = true;
        self.eyes_snap = true;
    }

    // Outside, at a place told from the ship's pads.
    pub fn stand_outside(&mut self, planet: &Planet, sky: &Heavens, ship: &Ship, x: f32, z: f32, yaw: f32) {
        if let Some((middle, globe)) = sky.ground(planet, sky.at(planet, ship.at).near) {
            self.pilot.place_on_ground([0.0; 3], yaw);
            self.pilot.pitch = 0.0;
            let p = ship.pads() + D3::of(ship.turned.rotate(Vec3::new(x, 0.0, z)));
            self.at = on_ball(middle, &globe, p).0;
            self.level(middle, ship.ahead());
            self.datum = (self.at - middle).length() - globe.radius();
            self.pilot.sync(self.datum);
            self.placed();
        }
    }

    // Outside again, as they stood (report.rs).
    pub fn put_back(&mut self, planet: &Planet, sky: &Heavens, at: D3, frame: Quat, hop: f64, yaw: f32) {
        if let Some((middle, globe)) = sky.ground(planet, sky.at(planet, at).near) {
            self.pilot.place_on_ground([0.0; 3], yaw);
            self.at = at;
            self.frame = frame;
            self.datum = (at - middle).length() - globe.radius();
            self.pilot.sync(self.datum);
            self.placed();
            self.hop = hop;
        }
    }

    fn level(&mut self, middle: D3, ahead: D3) {
        let up = (self.at - middle).unit();
        self.frame = facing(ahead - up * ahead.dot(up), up);
    }

    // Where they are, from the ship's pads and along its axes.
    pub fn from_ship(&self, ship: &Ship) -> Vec3 {
        if self.aboard() { self.pilot.local_pos } else { ship.turned.conjugate().rotate((self.at - ship.pads()).small()) }
    }

    // What is at hand: the chair, the ramp.
    pub fn at_hand(&self, ship: &Ship) -> Action {
        match interior::nearest_action(self.aboard(), self.pilot.seated, self.from_ship(ship), ship.standing) {
            Action::ToggleDoor => Action::None, // (it opens by itself)
            a => a,
        }
    }

    pub fn step(&mut self, planet: &Planet, sky: &Heavens, waves: &Waves, ship: &Ship, s: &Steps, dt: f64) {
        self.pilot.yaw -= s.turn;
        self.pilot.pitch = (self.pilot.pitch + s.nose).max(-1.35).min(1.35);
        let zero = [0.0f64; 3];
        self.pilot.ramp_foot = ship.ramp_ground;
        let (near, floor) = (sky.at(planet, if self.aboard() { ship.at } else { self.at }).near, |g: D3, base: D3, q: Quat| q.conjugate().rotate((g - base).small()).y as f64);
        let land = sky.ground(planet, near);
        let pull = match land {
            Some((_, Globe::Moon(_))) => PULL * MOONS,
            _ => PULL,
        };
        let mut go = Go { fwd: s.ahead, right: s.right, fast: s.fast, jump: s.jump, crouch: s.crouch, eyes: self.own_eyes() && !self.flies(), wading: false, deep: 0.0, wave: 0.0, pull: pull, datum: 0.0 };
        if self.aboard() {
            let pads = ship.pads();
            let below = |x: f64, z: f64| match land {
                Some((middle, globe)) => floor(on_ball(middle, &globe, pads + D3::of(ship.turned.rotate(Vec3::new(x as f32, 0.0, z as f32)))).0, pads, ship.turned),
                None => 0.0,
            };
            self.pilot.walk(&go, dt as f32, zero, Quat::IDENTITY, ship.standing, ship.ramp, ship.door, &below);
            self.landed();
            if !self.aboard() {
                // off the ramp
                let w = self.pilot.world_pos;
                if let Some((middle, globe)) = land {
                    self.at = on_ball(middle, &globe, pads + D3::of(ship.turned.rotate(Vec3::new(w[0] as f32, 0.0, w[2] as f32)))).0;
                    self.level(middle, ship.ahead());
                    self.datum = (self.at - middle).length() - globe.radius();
                    self.pilot.world_pos = zero;
                    self.pilot.regrid(0.0, self.datum);
                }
            }
            return;
        }
        let (middle, globe) = match land {
            Some(l) => l,
            None => return,
        };
        let close = ship.standing && (ship.at - self.at).length() < 40.0; // close enough to bump into it, or to go in
        let (at, frame) = (self.at, self.frame);
        let place = |x: f64, z: f64| on_ball(middle, &globe, at + D3::of(frame.rotate(Vec3::new(x as f32, 0.0, z as f32))));
        let below = |x: f64, z: f64| floor(place(x, z).0, at, frame);
        let from = frame.conjugate().rotate((ship.pads() - at).small());
        let here = place(0.0, 0.0).1;
        go.datum = self.datum;
        go.wading = here > SLOWS;
        go.deep = here;
        go.wave = if here > 0.0 { waves.over(planet, at - middle, here) } else { 0.0 };
        self.pilot.world_pos = zero;
        self.pilot.walk(&go, dt as f32, [from.x as f64, from.y as f64, from.z as f64], frame.conjugate().mul(ship.turned).normalized(), close, ship.ramp, ship.door, &below);
        self.landed();
        if self.aboard() {
            return;
        }
        let w = self.pilot.world_pos;
        let to = place(w[0], w[2]).0;
        let (a, b) = ((at - middle).unit(), (to - middle).unit());
        self.at = to;
        self.frame = carried(a, b).mul(frame).normalized();
        self.datum = (to - middle).length() - globe.radius();
    }

    // After a step: how high they are, and the camera gives with a landing.
    fn landed(&mut self) {
        self.hop = self.pilot.hop;
        if let Some(far) = self.pilot.fell {
            self.boom.land_dip((0.28 + (far * UNITS) as f32 / 130.0).min(1.0));
        }
    }

    // The frame in which the crate tells of the person: aboard the ship's, from its pads.
    pub fn base(&self, ship: &Ship) -> (D3, Quat) {
        if self.aboard() { (ship.shown_at() - D3::of(ship.shown().rotate(Vec3::new(0.0, crate::vessel::LIFT, 0.0))), ship.shown()) } else { (self.at, self.frame) }
    }

    // The feet in that frame.
    pub fn feet(&self) -> Vec3 {
        if self.aboard() { self.pilot.local_pos } else { Vec3::new(0.0, self.hop as f32, 0.0) }
    }

    pub fn own_eyes(&self) -> bool {
        if self.aboard() { self.eyes_in } else { self.eyes_out }
    }

    // Whether the own head is left out of the picture: seen from inside it, or from a camera that a wall has pushed into it.
    pub fn head_hidden(&self) -> bool {
        self.own_eyes() || self.boom.close
    }

    // What the pilot sees from the chair; the mouse steers, so they look ahead.
    pub fn chair(&self, ship: &Ship) -> (D3, Quat) {
        let (at, q) = self.base(ship);
        (at + D3::of(q.rotate(self.pilot.head + Vec3::new(0.0, 0.03, -0.10))), q.mul(Quat::from_axis_angle(Vec3::new(1.0, 0.0, 0.0), -0.06)).normalized())
    }

    // The eye, and how it is turned. `dt` 0: put there at once.
    pub fn camera(&mut self, planet: &Planet, sky: &Heavens, ship: &Ship, dt: f64) -> (D3, Quat) {
        let (at, q) = self.base(ship);
        let aboard = self.aboard();
        let land = sky.ground(planet, sky.at(planet, if aboard { ship.at } else { self.at }).near);
        if !aboard {
            self.pilot.world_pos = [0.0, self.hop, 0.0];
        }
        let datum = if aboard { 0.0 } else { self.datum };
        self.pilot.sync(datum);
        let feet = self.feet();
        let (yaw, pitch) = (self.pilot.yaw, self.pilot.pitch);
        let (eye, yaw, pitch) = if self.own_eyes() {
            // the eyes go with the head, but less than it does: a run is felt, and does not make one seasick
            let head = self.pilot.head_off;
            // (a stride is about a third of a second: at these rates the eyes get about half of its bob)
            let (side, up) = if self.eyes_snap || dt <= 0.0 { (1.0, 1.0) } else { ((dt as f32 * 10.0).min(1.0), (dt as f32 * 7.0).min(1.0)) };
            self.eyes_snap = false;
            self.eyes = self.eyes + Vec3::new((head.x - self.eyes.x) * side, (head.y - self.eyes.y) * up, (head.z - self.eyes.z) * side);
            let ahead = Vec3::new(-sin(yaw), 0.0, -cos(yaw)) * 0.07;
            self.boom.close = false;
            self.snap = true; // (the boom finds its place anew when one steps out behind again)
            (feet + self.eyes + ahead, yaw, pitch)
        } else {
            let snap = self.snap || dt <= 0.0;
            self.snap = false;
            self.eyes_snap = true;
            let plane = self.pilot.plane_yaw(yaw);
            self.boom.yaw = plane;
            self.boom.look(0.0, LEVEL_TILT - pitch - self.boom.tilt);
            let pilot = &self.pilot;
            let (at0, frame) = (self.at, self.frame);
            // (who stands in water, or swims, is so low that it would push the camera into them: main.rs keeps it over the waves)
            let sunk = match land {
                Some((middle, globe)) => (globe.radius() + globe.floor((at0 - middle).unit()) - (at0 - middle).length()).max(0.0).min(SWIMS),
                None => 0.0,
            };
            // the ground or the water under a point of the grid, metres in the grid
            let under = |x: f64, z: f64| -> f64 {
                if aboard {
                    return interior::deck_height(x as f32, z as f32, ship.ramp).map(|h| (h + interior::ramp_adds(z as f32, ship.ramp_ground)) as f64).unwrap_or(feet.y as f64);
                }
                match land {
                    Some((middle, globe)) => {
                        let up = (at0 + D3::of(frame.rotate(Vec3::new(x as f32, 0.0, z as f32))) - middle).unit();
                        let on = middle + up * (globe.radius() + globe.floor(up) - sunk);
                        frame.conjugate().rotate((on - at0).small()).y as f64
                    }
                    None => 0.0,
                }
            };
            let floor = |x: f64, y: f64| {
                let (gx, gz) = pilot.to_grid(x, y);
                pilot.up_of(under(gx, gz), datum)
            };
            // how much of the way from the figure to the camera is clear of the ship
            let free = |a: [f64; 3], b: [f64; 3]| -> f32 {
                let point = |p: [f64; 3]| {
                    let (gx, gz) = pilot.to_grid(p[0], p[1]);
                    Vec3::new(gx as f32, pilot.height_of(p[2], datum) as f32, gz as f32)
                };
                let (a, b) = (point(a), point(b));
                let steps = 32;
                for i in 1..(steps + 1) {
                    let p = a.lerp(b, i as f32 / steps as f32);
                    let clear = if aboard {
                        in_cabin(p, ship.ramp, ship.door)
                    } else if ship.standing {
                        let l = ship.turned.conjugate().rotate((at0 + D3::of(frame.rotate(p)) - ship.pads()).small());
                        let out = interior::resolve_exterior(l, 0.2, ship.ramp);
                        // (the way onto the ramp is open in that, and over the hatch is hull)
                        let lintel = l.z <= interior::RAMP_Z0 + 0.3 && l.x.abs() < 2.4 && l.y > 3.25;
                        l.y > 4.6 || l.y < 0.0 || (out.x == l.x && out.z == l.z && !(lintel && l.z > -9.8))
                    } else {
                        true
                    };
                    if !clear {
                        return (i - 1) as f32 / steps as f32;
                    }
                }
                1.0
            };
            let v = self.boom.update_open(&pilot.ch, &floor, &free, aboard, dt as f32, snap);
            let (x, z) = pilot.to_grid(v.x, v.y);
            (Vec3::new(x as f32, pilot.height_of(v.alt, datum) as f32, z as f32), pilot.grid_yaw(v.yaw), v.pitch)
        };
        let look = Vec3::new(-sin(yaw) * cos(pitch), sin(pitch), -cos(yaw) * cos(pitch));
        (at + D3::of(q.rotate(eye)), facing(D3::of(q.rotate(look)), D3::of(q.rotate(Vec3::new(0.0, 1.0, 0.0)))))
    }
}
