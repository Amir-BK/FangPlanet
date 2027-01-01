// pilot - whoever is aboard, as FangWorld's own player: worldlib's Character (its gait, Motion's weight, leaning, turning and feet on the ground, its
// jump, its seat) driven over the ship's decks and over whatever lies outside. The decks and the ground are flat here, a grid of metres with y up; the
// Character lives in a plane of its own that is never moved under it, so that what it keeps of places (planted feet, the camera's spring arm) stays true.
// Supports EVA Explorer Flight Suit and classic Survivor palettes, and 1st/3rd-person cameras.

use fang::math::{atan2, cos, sin, Mat4, Quat, Vec3, PI};
use fangvk::mesh::{push_soft, Vertex};
use worldlib::boats::{self, Grasp, Seated};
use worldlib::character::{Character, SWIM_DEPTH};
use worldlib::people::{self, Mien, Outfit};
use worldlib::{hair, rigdata, vault};

use crate::interior::{self, DECK_Y, SEAT_POS};

pub const UNITS: f64 = 60.0 / 1.8; // worldlib's game units to a metre: its figure is 60 of them tall
pub const EYE_HEIGHT: f32 = 1.62; // m above feet
pub const PULL: f64 = vault::JUMP_GRAV; // what a jump comes down with on FangWorld

const HEAD: usize = 5; // rigdata::BONE_NAMES
const JOG_ABOARD: f64 = 0.6; // Shift in the cabin: of FangWorld's running pace, which is too much for 14 m of ship

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PlayerGrid {
    OnGround,
    OnShip,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FootCam {
    FirstPerson,
    ThirdPerson,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FlightCam {
    Cockpit,
    Chase,
    Wide,
    Orbit,
}

// What is wanted of the figure for one step, and what it walks in. `fwd` and `right` are -1..1 from where one looks.
#[derive(Clone, Copy)]
pub struct Go {
    pub fwd: f32,
    pub right: f32,
    pub fast: bool,
    pub jump: bool,   // the key is down
    pub crouch: bool, // likewise
    pub eyes: bool,   // one looks out of its eyes: the body turns with the view
    pub wading: bool,
    pub deep: f64, // the water there, metres from its still surface to the bed; where that is over SWIM_DEPTH `ground_y` is that far under the surface, not the bed
    pub wave: f64, // and how far it stands over that surface now
    pub pull: f64,  // down, in a jump: PULL on FangWorld
    pub datum: f64, // how high the grid's y = 0 is, metres: on a round world it goes up and down under a grid that goes along
}

impl Go {
    pub fn still() -> Go {
        Go { fwd: 0.0, right: 0.0, fast: false, jump: false, crouch: false, eyes: false, wading: false, deep: 0.0, wave: 0.0, pull: PULL, datum: 0.0 }
    }
}

// Where the figure was before a step, for one that may not be taken.
#[derive(Clone, Copy)]
struct Was {
    x: f64,
    y: f64,
    z: f64,
    spin: f32,
    lift: f64,
    yaw: f32,
    grid: PlayerGrid,
    local: Vec3,
}

// The explorer: FangWorld's planar man in a pearl white flight jacket and dark trousers; with the pack, for where there is no air.
fn explorer(pack: u8) -> (Outfit, Mien) {
    let o = Outfit { top: people::TOP_JACKET, pants: people::PANTS_BLACK, pack: pack, ..Outfit::default() };
    (o, Mien { tint: Some([206, 213, 224]), ..Mien::none() })
}

// The seat of the pilot's chair (model.rs build_pilot_chair), told as a boat's (ahead, up, to starboard; a third of the metres): the feet on the deck,
// the left hand on the throttle, the right on the stick.
fn chair() -> Seated {
    let k = 1.0 / 3.0;
    Seated {
        clip: rigdata::CLIP_DRIVE,
        x: 0.0,
        y: 0.0,
        angle: -0.5 * PI as f64,
        pose: boats::Pose { z: 0.0, pitch: 0.0, roll: 0.0 },
        seat: Vec3::new(0.0, 0.56, 0.0) * k,
        floor: 0.0,
        aft: false,
        left: Vec3::new(0.17, 0.88, -0.31) * k,
        right: Vec3::new(0.17, 0.89, 0.305) * k,
        hold: Grasp::Across,
        lean: -0.06,
    }
}

// (x, z) turned about +y: a heading grows by `a`.
fn turned(x: f64, z: f64, a: f32) -> (f64, f64) {
    let (c, s) = (cos(a) as f64, sin(a) as f64);
    (x * c + z * s, z * c - x * s)
}

fn heading(q: Quat) -> f32 {
    let f = q.rotate(Vec3::new(0.0, 0.0, -1.0));
    atan2(-f.x, -f.z)
}

pub struct Pilot {
    pub ch: Character, // worldlib's player; its x, y are the plane's, z its height, in game units
    pub use_eva: bool,
    pub pack: bool, // the explorer's, on the back
    pub ramp_foot: f32, // how high the ground is where the ramp comes down, from the ship's pads
    spin: f32,      // the plane's headings less the grid's
    off: [f64; 2],  // where the grid's (0, 0) is in the plane
    lift: f64,      // what ch.z has on top of the grid's height
    local: Mat4,    // the figure from its feet, metres, in the grid's axes, as last posed
    rest_head: [Vec3; 3], // the axes of the head bone as the mesh was made
    skin_scratch: Vec<Mat4>,
    posed_scratch: Vec<Vertex>,
    was: Was,
    jump_held: bool,
    // Location state
    pub grid: PlayerGrid,
    pub seated: bool,
    pub local_pos: Vec3,   // ship-local metres when OnShip
    pub world_pos: [f64; 3], // world metres when OnGround
    pub yaw: f32,          // where one looks, radians, 0 faces -Z (ship forward), +CCW around +Y; the body's own is body_yaw()
    pub pitch: f32,        // look pitch radians (+ up)
    pub speed: f32,        // m/s
    pub hop: f64,          // in a jump, metres over the ground
    pub fell: Option<f64>, // in the last step the feet came down from a jump: from how high, metres
    pub head: Vec3,        // its middle, where push_mesh put it last
    pub head_off: Vec3,    // and from the feet, metres, the grid's axes, as last posed
}

impl Pilot {
    pub fn new(world_pos: [f64; 3], yaw: f32) -> Pilot {
        let mut ch = Character::new();
        let (o, mien) = explorer(people::PACK_NONE);
        ch.set_outfit(o);
        ch.set_mien(mien);
        ch.set_rich(true); // the dressed figure: it alone has weight (motion.rs)
        let skel = hair::skeleton();
        let mut rest = Vec::new();
        skel.world(&skel.rest_pose(), &mut rest);
        let axis = |v: Vec3| rest[HEAD].transform_dir(v).normalized();
        let rest_head = [axis(Vec3::new(1.0, 0.0, 0.0)), axis(Vec3::new(0.0, 1.0, 0.0)), axis(Vec3::new(0.0, 0.0, 1.0))];
        let was = Was { x: 0.0, y: 0.0, z: 0.0, spin: 0.0, lift: 0.0, yaw: 0.0, grid: PlayerGrid::OnGround, local: Vec3::ZERO };
        let mut p = Pilot {
            ch: ch,
            use_eva: true,
            pack: false,
            ramp_foot: 0.0,
            spin: 0.0,
            off: [0.0; 2],
            lift: 0.0,
            local: Mat4::IDENTITY,
            rest_head: rest_head,
            skin_scratch: Vec::new(),
            posed_scratch: Vec::new(),
            was: was,
            jump_held: false,
            grid: PlayerGrid::OnGround,
            seated: false,
            local_pos: Vec3::new(0.0, DECK_Y, 4.5),
            world_pos: world_pos,
            yaw: yaw,
            pitch: 0.0,
            speed: 0.0,
            hop: 0.0,
            fell: None,
            head: Vec3::ZERO,
            head_off: Vec3::new(0.0, 1.66, 0.0),
        };
        p.place_on_ground(world_pos, yaw);
        p
    }

    fn pos(&self) -> (f64, f64, f64) {
        match self.grid {
            PlayerGrid::OnShip => (self.local_pos.x as f64, self.local_pos.y as f64, self.local_pos.z as f64),
            PlayerGrid::OnGround => (self.world_pos[0], self.world_pos[1], self.world_pos[2]),
        }
    }

    // Puts the figure there anew: standing still, nothing under way.
    fn put(&mut self, yaw: f32) {
        let (x, y, z) = self.pos();
        self.yaw = yaw;
        self.speed = 0.0;
        self.hop = 0.0;
        self.fell = None;
        self.jump_held = false;
        self.spin = 0.0;
        self.lift = 0.0;
        self.off = [0.0; 2];
        self.ch.place(x * UNITS, z * UNITS, yaw);
        self.ch.z = y * UNITS;
        if self.seated {
            self.ch.sit(chair(), 0.02);
        } else {
            self.ch.animate(0.02);
        }
        self.repose();
    }

    pub fn place_on_ship(&mut self, local: Vec3, yaw: f32, seated: bool) {
        self.grid = PlayerGrid::OnShip;
        self.seated = seated;
        self.local_pos = local;
        self.put(yaw);
    }

    pub fn place_on_ground(&mut self, world: [f64; 3], yaw: f32) {
        self.grid = PlayerGrid::OnGround;
        self.seated = false;
        self.world_pos = world;
        self.put(yaw);
    }

    // The grid has been moved or turned under the figure (its position and `yaw` are told anew): the plane stays, what maps it to the grid changes.
    // `datum`: how high the new grid's 0 is. `turn`: by how much headings in the new grid are more than in the old one.
    pub fn regrid(&mut self, turn: f32, datum: f64) {
        self.spin -= turn;
        self.yaw += turn;
        let (_, y, _) = self.pos();
        self.lift = self.ch.z - (datum + y) * UNITS;
        self.sync(datum);
    }

    // Where the grid lies in the plane, from where the figure is on both.
    pub fn sync(&mut self, datum: f64) {
        let (x, y, z) = self.pos();
        let (a, b) = turned(x, z, self.spin);
        self.off = [self.ch.x - a * UNITS, self.ch.y - b * UNITS];
        if !self.ch.airborne() && !self.seated {
            self.ch.z = (datum + y) * UNITS + self.lift;
        }
    }

    // A point of the plane on the grid, metres.
    pub fn to_grid(&self, x: f64, y: f64) -> (f64, f64) {
        turned((x - self.off[0]) / UNITS, (y - self.off[1]) / UNITS, -self.spin)
    }

    fn to_plane(&self, x: f64, z: f64) -> (f64, f64) {
        let (a, b) = turned(x, z, self.spin);
        (self.off[0] + a * UNITS, self.off[1] + b * UNITS)
    }

    // A height of the grid, metres, as the plane's, and back.
    pub fn up_of(&self, y: f64, datum: f64) -> f64 {
        (datum + y) * UNITS + self.lift
    }

    pub fn height_of(&self, z: f64, datum: f64) -> f64 {
        (z - self.lift) / UNITS - datum
    }

    // A heading of the plane in the grid, and back: the camera's boom works in the plane.
    pub fn grid_yaw(&self, plane: f32) -> f32 {
        plane - self.spin
    }

    pub fn plane_yaw(&self, grid: f32) -> f32 {
        grid + self.spin
    }

    // Which way the body faces, on the grid.
    pub fn body_yaw(&self) -> f32 {
        self.grid_yaw(self.ch.yaw)
    }

    // The last step is not taken: back to where it began, standing. (In a jump it goes on up and down, on the spot.)
    pub fn stay(&mut self) {
        let w = self.was;
        self.ch.x = w.x;
        self.ch.y = w.y;
        if self.ch.airborne() {
            self.ch.vault.vx = 0.0;
            self.ch.vault.vy = 0.0;
        } else {
            self.ch.z = w.z;
        }
        self.ch.speed = 0.0;
        self.speed = 0.0;
        self.spin = w.spin;
        self.lift = w.lift;
        self.yaw = w.yaw;
        self.grid = w.grid;
        self.local_pos = w.local;
    }

    // Advance walking animation & movement. `fwd` and `right` are -1..1 input axes.
    pub fn step_foot(&mut self, fwd: f32, right: f32, sprint: bool, dt: f32, ship_pos: [f64; 3], ship_rot: Quat, landed: bool, ramp_open: f32, door_open: f32, ground_y: &dyn Fn(f64, f64) -> f64) {
        let go = Go { fwd: fwd, right: right, fast: sprint, ..Go::still() };
        self.walk(&go, dt, ship_pos, ship_rot, landed, ramp_open, door_open, ground_y);
    }

    pub fn walk(&mut self, go: &Go, dt: f32, ship_pos: [f64; 3], ship_rot: Quat, landed: bool, ramp_open: f32, door_open: f32, ground_y: &dyn Fn(f64, f64) -> f64) {
        self.fell = None;
        if self.seated {
            self.local_pos = SEAT_POS;
            self.speed = 0.0;
            self.ch.sit(chair(), dt);
            self.repose();
            return;
        }
        self.sync(go.datum);
        self.was = Was { x: self.ch.x, y: self.ch.y, z: self.ch.z, spin: self.spin, lift: self.lift, yaw: self.yaw, grid: self.grid, local: self.local_pos };
        let len = (go.fwd * go.fwd + go.right * go.right).sqrt();
        let look = self.plane_yaw(self.yaw);
        let dir = if len > 0.001 {
            let (mf, mr) = (go.fwd / len, go.right / len);
            Some((-sin(look) * mf + cos(look) * mr, -cos(look) * mf - sin(look) * mr))
        } else {
            None
        };
        // aside and backwards, and seen out of its own eyes, it keeps facing where one looks
        let face = if go.eyes || go.right != 0.0 || go.fwd < 0.0 { Some(look) } else { None };
        let aboard = self.grid == PlayerGrid::OnShip;
        self.ch.wading = go.wading && !aboard;
        self.ch.log_pace = if aboard && go.fast { JOG_ABOARD as f32 } else { 1.0 };
        self.ch.set_sneaking(go.crouch);
        if go.jump && !self.jump_held && !aboard && !self.ch.airborne() && !self.ch.swimming {
            self.ch.start_jump(go.fast, dir);
        }
        self.jump_held = go.jump;
        let (ox, oy) = (self.ch.x, self.ch.y);
        if self.ch.airborne() {
            self.ch.step_air(dt, dir, face);
        } else {
            let walk = go.crouch || (aboard && !go.fast);
            self.ch.step(dt, dir, face, walk, go.fast && !go.crouch && !aboard);
            if go.eyes && dir.is_none() {
                self.ch.turn_to(look, dt);
            }
        }

        // where that leads on the grid, what is in the way, and onto the ramp or off it
        let (nx, nz) = self.to_grid(self.ch.x, self.ch.y);
        let mut held = (nx, nz); // and where it gets to
        match self.grid {
            PlayerGrid::OnShip => {
                let next = Vec3::new(nx as f32, self.local_pos.y, nz as f32);
                if landed && ramp_open > 0.65 && next.z > interior::RAMP_Z1 - 0.12 && next.x.abs() <= interior::RAMP_HALF_W + 0.1 {
                    let wp = interior::local_to_world(ship_pos, ship_rot, next);
                    let from = heading(ship_rot);
                    self.world_pos = [wp[0], ground_y(wp[0], wp[2]), wp[2]];
                    self.grid = PlayerGrid::OnGround;
                    self.spin -= from;
                    self.yaw += from;
                    held = (wp[0], wp[2]);
                } else {
                    let mut to = interior::resolve_local(next, interior::PLAYER_RADIUS, ramp_open, door_open);
                    to.y += interior::ramp_adds(to.z, self.ramp_foot);
                    self.local_pos = to;
                    if to.x != next.x || to.z != next.z {
                        held = (to.x as f64, to.z as f64);
                    }
                }
            }
            PlayerGrid::OnGround => {
                // up a wall nobody walks: one goes along it, or stops
                let (x0, z0) = self.to_grid(self.was.x, self.was.y);
                let feet = ground_y(x0, z0) + self.hop;
                let (dx, dz) = (nx - x0, nz - z0);
                let far = (dx * dx + dz * dz).sqrt();
                let (mut nx, mut nz) = (nx, nz);
                if far > 1.0e-5 {
                    let wall = |x: f64, z: f64| {
                        let rise = |on: f64| ground_y(x0 + x * on, z0 + z * on) - feet;
                        rise(far + 0.4) > 0.9 || rise(far + 1.2) > 2.3
                    };
                    let (dx, dz) = (dx / far, dz / far);
                    if wall(dx, dz) {
                        (nx, nz) = (x0, z0);
                        for (c, s) in [(0.906, 0.423), (0.906, -0.423), (0.643, 0.766), (0.643, -0.766), (0.259, 0.966), (0.259, -0.966)] {
                            let (x, z) = (dx * c - dz * s, dx * s + dz * c);
                            if !wall(x, z) {
                                (nx, nz) = (x0 + x * far * c, z0 + z * far * c);
                                break;
                            }
                        }
                        held = (nx, nz);
                    }
                }
                let ny = ground_y(nx, nz);
                self.world_pos = [nx, ny, nz];
                if landed {
                    let loc = interior::world_to_local(ship_pos, ship_rot, self.world_pos);
                    // (short of where one steps off it: from the same place one would be on the ramp and off it turn about, and past its end the
                    // deck's height is the cabin's, a step of 1.15 m)
                    if ramp_open > 0.65 && loc.z >= interior::RAMP_Z0 && loc.z <= interior::RAMP_Z1 - 0.14 && loc.x.abs() < 1.05 && loc.y < 1.2 {
                        self.local_pos = interior::resolve_local(loc, interior::PLAYER_RADIUS, ramp_open, door_open);
                        self.local_pos.y += interior::ramp_adds(self.local_pos.z, self.ramp_foot);
                        self.grid = PlayerGrid::OnShip;
                        let to = heading(ship_rot);
                        self.spin += to;
                        self.yaw -= to;
                        self.ch.clear_jump_vault();
                        held = (self.local_pos.x as f64, self.local_pos.z as f64);
                        // the ship's grid has another 0: the height goes on as it was
                        self.lift = self.ch.z - self.local_pos.y as f64 * UNITS;
                    } else if loc.z > -10.5 && loc.z < 9.5 && loc.x.abs() < 4.6 {
                        let pushed = interior::resolve_exterior(loc, interior::PLAYER_RADIUS, ramp_open);
                        if pushed.x != loc.x || pushed.z != loc.z {
                            let wp = interior::local_to_world(ship_pos, ship_rot, pushed);
                            self.world_pos = [wp[0], ground_y(wp[0], wp[2]), wp[2]];
                            held = (wp[0], wp[2]);
                        }
                    }
                }
            }
        }
        // the plane follows what the grid allowed
        let (gx, _, gz) = self.pos();
        let (a, b) = turned(gx, gz, self.spin);
        if self.grid != self.was.grid {
            self.off = [self.ch.x - a * UNITS, self.ch.y - b * UNITS];
        } else if held != (nx, nz) {
            let (dx, dy) = (self.ch.x - ox, self.ch.y - oy);
            self.ch.x = self.off[0] + a * UNITS;
            self.ch.y = self.off[1] + b * UNITS;
            let far = dx * dx + dy * dy;
            if far > 1.0e-9 {
                // sliding along a wall it is slowed, head on it stops (Character::collide)
                let got = (((self.ch.x - ox) * dx + (self.ch.y - oy) * dy) / far).max(0.0).min(1.0) as f32;
                self.ch.speed *= 0.3 + 0.7 * got;
                self.ch.vault.vx *= (0.25 + 0.75 * got) as f64;
                self.ch.vault.vy *= (0.25 + 0.75 * got) as f64;
            }
        }

        // up and down
        let aboard = self.grid == PlayerGrid::OnShip;
        let datum = if aboard { 0.0 } else { go.datum };
        let (_, y, _) = self.pos();
        let floor = self.up_of(y, datum);
        if !aboard && self.was.grid == self.grid && !self.ch.airborne() && self.ch.z - floor > 0.6 * UNITS {
            // over an edge: it falls, as fast ahead as it was
            let course = self.ch.yaw + self.ch.aside;
            self.ch.vault.vx = -(sin(course) * self.ch.speed) as f64;
            self.ch.vault.vy = -(cos(course) * self.ch.speed) as f64;
            self.ch.vault.vz = 0.0;
            self.ch.vault.air = true;
            self.ch.vault.air_t = 0.0;
            self.ch.vault.peak_z = self.ch.z;
        }
        if self.ch.airborne() {
            let high = self.ch.vault.peak_z;
            if let Some(far) = self.ch.step_jump_over(dt, floor, go.pull) {
                self.fell = Some(far / UNITS);
                if far > 40.0 {
                    self.ch.motion.stumble((far as f32 / 160.0).min(0.32));
                }
            } else if self.ch.vault.peak_z < high {
                self.ch.vault.peak_z = high;
            }
        } else {
            self.ch.z = floor;
        }
        let deep = if aboard || self.ch.airborne() { 0.0 } else { go.deep * UNITS };
        if deep > 0.0 || self.ch.drawn_z() != self.ch.z || self.ch.swimming {
            self.ch.in_water(deep, floor + deep.min(SWIM_DEPTH), go.wave * UNITS, dt);
        }
        self.hop = if self.ch.airborne() { ((self.ch.z - floor) / UNITS).max(0.0) } else { 0.0 };
        self.speed = self.ch.speed / UNITS as f32;

        self.ch.animate(dt);
        self.ch.motion.look_pitch = self.pitch;
        {
            let (off, spin, lift) = (self.off, self.spin, self.lift);
            let was_y = self.local_pos.y as f64;
            let ch_z = self.ch.z;
            let stand = |x: f64, z: f64, _from: f64| {
                let (gx, gz) = turned((x - off[0]) / UNITS, (z - off[1]) / UNITS, -spin);
                let h = if aboard { interior::deck_height(gx as f32, gz as f32, ramp_open).map(|h| (h + interior::ramp_adds(gz as f32, self.ramp_foot)) as f64).unwrap_or(was_y) } else { ground_y(gx, gz) };
                if h.is_finite() { (datum + h) * UNITS + lift } else { ch_z }
            };
            self.ch.settle_over(&stand, aboard, dt);
        }
        self.repose();
    }

    // Poses the figure and keeps it from its feet, in metres along the grid's axes.
    fn repose(&mut self) {
        // (worldlib draws in hundredths of its units: three metres)
        let three = Mat4::trs(Vec3::ZERO, Quat::IDENTITY, 100.0 / UNITS as f32);
        self.local = if self.seated {
            let m = self.ch.pose(0.0, 0.0);
            three.mul(&m)
        } else {
            let (x, y) = (self.ch.x, self.ch.y);
            let m = self.ch.pose(x, y);
            let up = (self.ch.z * 0.01) as f32;
            let grid = Mat4::trs(Vec3::ZERO, Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), -self.spin), 1.0);
            grid.mul(&three).mul(&Mat4::translation(Vec3::new(0.0, -up, 0.0))).mul(&m)
        };
        self.head_off = self.head_in(&self.local);
    }

    fn head_in(&self, model: &Mat4) -> Vec3 {
        let bones = self.ch.bones();
        if bones.len() <= HEAD {
            return model.transform_point(Vec3::new(0.0, 1.66, 0.0));
        }
        let joint = model.transform_point(bones[HEAD].transform_point(Vec3::ZERO));
        joint + self.head_axes_in(model, Vec3::new(0.0, 0.10, 0.015))
    }

    // `v` of the model, as the mesh was made, turned as the head is now.
    fn head_axes_in(&self, model: &Mat4, v: Vec3) -> Vec3 {
        let bones = self.ch.bones();
        let r = &self.rest_head;
        let of = Vec3::new(v.dot(r[0]), v.dot(r[1]), v.dot(r[2]));
        model.mul(&bones[HEAD]).transform_dir(of)
    }

    // The head's own right, up and ahead (the model's x, y, z), along the grid's axes: what is on the head turns with it.
    pub fn head_axes(&self) -> [Vec3; 3] {
        let a = |v: Vec3| self.head_axes_in(&self.local, v).normalized();
        [a(Vec3::new(1.0, 0.0, 0.0)), a(Vec3::new(0.0, 1.0, 0.0)), a(Vec3::new(0.0, 0.0, 1.0))]
    }

    // The two ankles in the plane (x, y) and over the feet (z), metres, as last posed: for seeing whether feet that are down slide.
    pub fn ankles(&self) -> [[f64; 3]; 2] {
        let mut out = [[0.0; 3]; 2];
        for (i, bone) in [16, 20].iter().enumerate() {
            let bones = self.ch.bones();
            if *bone < bones.len() {
                let at = self.local.transform_point(bones[*bone].transform_point(Vec3::ZERO));
                let (x, z) = turned(at.x as f64, at.z as f64, self.spin);
                out[i] = [self.ch.x / UNITS + x, self.ch.y / UNITS + z, at.y as f64];
            }
        }
        out
    }

    pub fn world_feet(&self, ship_pos: [f64; 3], ship_rot: Quat) -> [f64; 3] {
        match self.grid {
            PlayerGrid::OnShip => interior::local_to_world(ship_pos, ship_rot, self.local_pos),
            PlayerGrid::OnGround => self.world_pos,
        }
    }

    // What is worn: the suit, with or without its pack, or the survivor's things.
    fn dress(&mut self) {
        let (o, mien) = if self.use_eva { explorer(if self.pack { people::PACK_TACTICAL } else { people::PACK_NONE }) } else { (Outfit::default(), Mien::none()) };
        self.ch.set_mien(mien);
        self.ch.wear(o);
    }

    // Append skinned character triangles into `out`, scaled by `to_render` relative to `origin`.
    pub fn push_mesh(&mut self, ship_pos: [f64; 3], ship_rot: Quat, origin: [f64; 3], to_render: f32, out: &mut Vec<Vertex>) {
        self.dress();
        let feet = self.world_feet(ship_pos, ship_rot);
        let rel = Vec3::new((feet[0] - origin[0]) as f32 * to_render, (feet[1] - origin[1]) as f32 * to_render, (feet[2] - origin[2]) as f32 * to_render);
        let q = if self.grid == PlayerGrid::OnShip { ship_rot } else { Quat::IDENTITY };
        let model = Mat4::trs(rel, q, to_render).mul(&self.local);
        self.head = self.head_in(&model);
        let from = out.len();
        if let Some(mesh) = self.ch.dressed() {
            push_soft(mesh, self.ch.bones(), &model, &mut self.skin_scratch, &mut self.posed_scratch, out);
        }
        if self.use_eva && self.pack {
            // the pack carries air: what is olive on it becomes light grey (nothing else that the explorer wears is olive)
            for v in out[from..].iter_mut() {
                let [r, g, b, _] = v.color;
                if g >= r && g as i32 > b as i32 + 3 {
                    let k = (g as u32 * 2 + 24).min(255) as u8;
                    v.color = [k, k, (k as u32 + 8).min(255) as u8, 255];
                }
            }
        }
    }

    // Returns (eye_world_m, target_world_m, up_vec) in real metres.
    pub fn foot_camera(&self, mode: FootCam, ship_pos: [f64; 3], ship_rot: Quat) -> ([f64; 3], [f64; 3], Vec3) {
        let feet = self.world_feet(ship_pos, ship_rot);
        let up = match self.grid {
            PlayerGrid::OnShip => ship_rot.rotate(Vec3::new(0.0, 1.0, 0.0)),
            PlayerGrid::OnGround => Vec3::new(0.0, 1.0, 0.0),
        };
        let cp = cos(self.pitch);
        let sp = sin(self.pitch);
        let look_local = Vec3::new(-sin(self.yaw) * cp, sp, -cos(self.yaw) * cp);
        let look_w = match self.grid {
            PlayerGrid::OnShip => ship_rot.rotate(look_local),
            PlayerGrid::OnGround => look_local,
        };
        let head = [
            feet[0] + (up.x * EYE_HEIGHT) as f64,
            feet[1] + (up.y * EYE_HEIGHT) as f64,
            feet[2] + (up.z * EYE_HEIGHT) as f64,
        ];
        match mode {
            FootCam::FirstPerson => {
                let tgt = [head[0] + (look_w.x * 8.0) as f64, head[1] + (look_w.y * 8.0) as f64, head[2] + (look_w.z * 8.0) as f64];
                (head, tgt, up)
            }
            FootCam::ThirdPerson => {
                let dist = if self.grid == PlayerGrid::OnShip { 1.35 } else { 3.2 };
                let lift = if self.grid == PlayerGrid::OnShip { 0.28 } else { 0.65 };
                let eye = [
                    head[0] - (look_w.x * dist) as f64 + (up.x * lift) as f64,
                    head[1] - (look_w.y * dist) as f64 + (up.y * lift) as f64,
                    head[2] - (look_w.z * dist) as f64 + (up.z * lift) as f64,
                ];
                let tgt = [head[0] + (look_w.x * 5.0) as f64, head[1] + (look_w.y * 5.0) as f64, head[2] + (look_w.z * 5.0) as f64];
                (eye, tgt, up)
            }
        }
    }
}
