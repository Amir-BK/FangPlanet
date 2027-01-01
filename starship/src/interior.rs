// interior - Star Citizen-style walkable ship-local deck grid, room detection, wall/prop collision,
// proximity bulkhead door, interaction prompts, and seamless Ship-Local <-> World-Ground grid transitions.
// All coordinates are in metres in the ship's local frame (+X starboard, +Y up, -Z forward, +Z aft).

use fang::math::{Quat, Vec3};

pub const DECK_Y: f32 = 1.15;
pub const RAMP_Z0: f32 = 6.40;
pub const RAMP_Z1: f32 = 9.62;
pub const RAMP_HALF_W: f32 = 1.05;
pub const DOOR_Z: f32 = 2.20;
pub const DOOR_HALF_W: f32 = 0.85;
pub const SEAT_POS: Vec3 = Vec3 { x: 0.0, y: DECK_Y, z: -5.75 };
pub const PLAYER_RADIUS: f32 = 0.34;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Room {
    Outside,
    Ramp,
    CargoBay,
    HabLounge,
    Cockpit,
}

impl Room {
    pub fn name(self) -> &'static str {
        match self {
            Room::Outside => "Exterior",
            Room::Ramp => "Boarding Ramp",
            Room::CargoBay => "Cargo & Airlock",
            Room::HabLounge => "Habitation Lounge",
            Room::Cockpit => "Panoramic Bridge",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Action {
    None,
    SitPilot,
    ToggleRamp,
    ToggleDoor,
}

impl Action {
    pub fn prompt(self, ramp_open: f32, door_open: f32) -> Option<&'static str> {
        match self {
            Action::None => None,
            Action::SitPilot => Some("[F] Sit in Pilot Chair"),
            Action::ToggleRamp => Some(if ramp_open > 0.5 { "[E] Raise Boarding Ramp" } else { "[E] Lower Boarding Ramp" }),
            Action::ToggleDoor => Some(if door_open > 0.5 { "[E] Close Airlock Door" } else { "[E] Open Airlock Door" }),
        }
    }
}

pub fn room_at(p: Vec3) -> Room {
    if p.z > RAMP_Z0 && p.z <= RAMP_Z1 + 0.3 && p.x.abs() <= RAMP_HALF_W + 0.25 && p.y >= -0.2 && p.y <= DECK_Y + 2.2 {
        return Room::Ramp;
    }
    if p.z >= DOOR_Z && p.z <= RAMP_Z0 && p.x.abs() <= 1.75 {
        return Room::CargoBay;
    }
    if p.z >= -3.0 && p.z < DOOR_Z && p.x.abs() <= 1.95 {
        return Room::HabLounge;
    }
    if p.z >= -7.6 && p.z < -3.0 && p.x.abs() <= 1.90 {
        return Room::Cockpit;
    }
    Room::Outside
}

// Walkable floor height in ship-local metres at (x, z), or None outside the walkable ship footprint.
pub fn deck_height(x: f32, z: f32, ramp_open: f32) -> Option<f32> {
    if z > RAMP_Z0 && z <= RAMP_Z1 {
        if ramp_open > 0.65 && x.abs() <= RAMP_HALF_W + 0.1 {
            let t = (z - RAMP_Z0) / (RAMP_Z1 - RAMP_Z0);
            return Some(DECK_Y * (1.0 - t.max(0.0).min(1.0)));
        }
        return None;
    }
    if z >= DOOR_Z && z <= RAMP_Z0 && x.abs() <= 1.65 {
        return Some(DECK_Y);
    }
    if z >= -3.0 && z < DOOR_Z && x.abs() <= 1.85 {
        return Some(DECK_Y);
    }
    if z >= -7.5 && z < -3.0 {
        let t = (-3.0 - z) / 4.5;
        let hw = 1.85 * (1.0 - t) + 1.02 * t;
        if x.abs() <= hw {
            return Some(DECK_Y);
        }
    }
    None
}

// What a ramp that ends `foot` metres above or below the ship's own level adds to the height of the deck at z.
pub fn ramp_adds(z: f32, foot: f32) -> f32 {
    if z > RAMP_Z0 { foot * ((z - RAMP_Z0) / (RAMP_Z1 - RAMP_Z0)).min(1.0) } else { 0.0 }
}

// Push (x, z) outside a solid 2D rectangle [x0..x1, z0..z1] expanded by `r`.
fn push_out_box(x: &mut f32, z: &mut f32, x0: f32, z0: f32, x1: f32, z1: f32, r: f32) {
    let lx = x0 - r;
    let hx = x1 + r;
    let lz = z0 - r;
    let hz = z1 + r;
    if *x > lx && *x < hx && *z > lz && *z < hz {
        let dl = *x - lx;
        let dr = hx - *x;
        let df = *z - lz;
        let db = hz - *z;
        let m = dl.min(dr).min(df.min(db));
        if m == dl {
            *x = lx;
        } else if m == dr {
            *x = hx;
        } else if m == df {
            *z = lz;
        } else {
            *z = hz;
        }
    }
}

// Clamp & slide player inside ship-local cabin walls, closed doors/ramp, and interior props.
pub fn resolve_local(pos: Vec3, radius: f32, ramp_open: f32, door_open: f32) -> Vec3 {
    let mut x = pos.x;
    let mut z = pos.z;

    // On the boarding ramp: stay between the rails
    if z > RAMP_Z0 {
        let max_z = if ramp_open > 0.65 { RAMP_Z1 + 0.30 } else { RAMP_Z0 - radius };
        if z > max_z {
            z = max_z;
        }
        if z > RAMP_Z0 - 0.05 {
            let max_x = RAMP_HALF_W - radius * 0.45;
            x = x.max(-max_x).min(max_x);
        }
    }

    // Closed rear hatch keeps player inside CargoBay
    if ramp_open <= 0.65 && z > RAMP_Z0 - radius {
        z = RAMP_Z0 - radius;
    }

    // Outer room hull walls
    if z <= RAMP_Z0 {
        let hw = if z >= DOOR_Z {
            1.65
        } else if z >= -3.0 {
            1.85
        } else {
            let t = ((-3.0 - z) / 4.5).max(0.0).min(1.0);
            1.85 * (1.0 - t) + 1.02 * t
        };
        let lim = (hw - radius).max(0.15);
        x = x.max(-lim).min(lim);
    }

    // Forward cockpit bulkhead / dashboard nose wall
    if z < -6.30 + radius {
        z = -6.30 + radius;
    }

    // Cargo <-> Hab bulkhead wall at z = 2.20 (door opening x in [-0.95, 0.95])
    if (z - DOOR_Z).abs() < 0.16 + radius {
        if door_open <= 0.65 || x.abs() > DOOR_HALF_W - radius * 0.25 {
            if z >= DOOR_Z {
                z = DOOR_Z + 0.16 + radius;
            } else {
                z = DOOR_Z - 0.16 - radius;
            }
        }
    }

    // Hab <-> Cockpit bulkhead archway at z = -3.00 (always open, doorway x in [-1.10, 1.10])
    if (z + 3.00).abs() < 0.16 + radius && x.abs() > 1.08 - radius * 0.25 {
        if z >= -3.00 {
            z = -3.00 + 0.16 + radius;
        } else {
            z = -3.00 - 0.16 - radius;
        }
    }

    // Solid interior props (Cargo Bay)
    push_out_box(&mut x, &mut z, -1.65, 3.20, -1.08, 5.40, radius * 0.85); // EVA suit locker
    push_out_box(&mut x, &mut z, 1.02, 3.25, 1.65, 5.22, radius * 0.85);   // Starboard cargo crates

    // Solid interior props (Hab Lounge)
    push_out_box(&mut x, &mut z, -1.78, -0.96, -0.62, 0.16, radius * 0.78); // Holo-table pedestal
    push_out_box(&mut x, &mut z, -1.85, -2.65, -1.18, -1.98, radius * 0.78); // Port-forward bonsai planter
    push_out_box(&mut x, &mut z, 0.92, -0.15, 1.85, 1.80, radius * 0.85);   // Sleeper bunk
    push_out_box(&mut x, &mut z, 0.94, -2.48, 1.85, -0.37, radius * 0.85);  // Galley counter

    // Solid interior props (Cockpit) — leaves generous >0.75 m aisles past central pilot chair
    push_out_box(&mut x, &mut z, -1.45, -4.60, -0.78, -3.90, radius * 0.7); // Port jump seat
    push_out_box(&mut x, &mut z, 0.78, -4.60, 1.45, -3.90, radius * 0.7);   // Starboard jump seat

    let y = deck_height(x, z, ramp_open).unwrap_or(DECK_Y);
    Vec3::new(x, y, z)
}

// Keep a walking player outside the parked ship's exterior hull & nacelles (except the open ramp entry corridor).
pub fn resolve_exterior(local: Vec3, radius: f32, ramp_open: f32) -> Vec3 {
    let mut x = local.x;
    let mut z = local.z;
    // Allow walking onto the open ramp cleanly
    if ramp_open > 0.65 && z > RAMP_Z0 && z <= RAMP_Z1 + 1.0 && x.abs() <= RAMP_HALF_W + 0.15 {
        return Vec3::new(x, local.y, z);
    }
    // Fuselage footprint
    push_out_box(&mut x, &mut z, -2.42, -9.8, 2.42, 6.55, radius);
    // Twin nacelles
    push_out_box(&mut x, &mut z, -4.15, 1.75, -2.15, 8.95, radius);
    push_out_box(&mut x, &mut z, 2.15, 1.75, 4.15, 8.95, radius);
    Vec3::new(x, local.y, z)
}

pub fn local_to_world(ship_pos: [f64; 3], ship_rot: Quat, local: Vec3) -> [f64; 3] {
    let w = ship_rot.rotate(local);
    [ship_pos[0] + w.x as f64, ship_pos[1] + w.y as f64, ship_pos[2] + w.z as f64]
}

pub fn world_to_local(ship_pos: [f64; 3], ship_rot: Quat, world: [f64; 3]) -> Vec3 {
    let rel = Vec3::new((world[0] - ship_pos[0]) as f32, (world[1] - ship_pos[1]) as f32, (world[2] - ship_pos[2]) as f32);
    ship_rot.conjugate().rotate(rel)
}

pub fn should_auto_open_door(on_ship: bool, local: Vec3) -> bool {
    on_ship && (local.z - DOOR_Z).abs() < 2.25 && local.x.abs() < 1.75
}

pub fn nearest_action(on_ship: bool, seated: bool, local: Vec3, landed: bool) -> Action {
    if seated {
        return Action::None;
    }
    if on_ship {
        let dist_seat = ((local.x - SEAT_POS.x) * (local.x - SEAT_POS.x) + (local.z - SEAT_POS.z) * (local.z - SEAT_POS.z)).sqrt();
        if dist_seat < 1.55 {
            return Action::SitPilot;
        }
        if landed && local.z > 4.8 && local.x.abs() < 1.5 {
            return Action::ToggleRamp;
        }
        if (local.z - DOOR_Z).abs() < 2.0 && local.x.abs() < 1.6 {
            return Action::ToggleDoor;
        }
    } else if landed {
        let d_ramp = (local.x * local.x + (local.z - (RAMP_Z1 + 0.6)) * (local.z - (RAMP_Z1 + 0.6))).sqrt();
        if d_ramp < 3.4 {
            return Action::ToggleRamp;
        }
    }
    Action::None
}
