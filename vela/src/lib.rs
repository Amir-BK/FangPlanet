// Vela, the explorer's ship of the tiny planet: a model made by code, inside and out, and how its moving parts stand. Designed by Codex Astra (SPEC.md is that design,
// with all its measures); README.md says what is made of it and where it differs.
//
//   kit      the tools: surfaces, rounded boxes, turned shapes, tubes, cushions; a corner knows its material
//   form     the hull's sections, which the outside, the windows and the cabin all measure by
//   outside  hull, glass, engines, wings, fins, lights          gear   the legs, the ramp and the doors, and where they are at a moment
//   inside   cockpit, lounge, cargo bay: cabin (the rooms), flight (the cockpit), seats, galley, lounge (table, bed, plant), cargo; shape has their tools
//   solid    how far every place in and round the ship is from the nearest part of it: for shadows and dark corners
//
// Metres. x right, y up, z to the stern; y = 0 is the ground that the ship stands on, the deck is at 1.15.

mod bay;
mod cabin;
mod cargo;
mod flight;
pub mod form;
mod galley;
pub mod gear;
pub mod inside;
pub mod kit;
pub mod leg;
mod lounge;
pub mod outside;
mod ramp;
mod seats;
mod shape;
pub mod solid;

use fang::math::{Quat, Vec3};
use kit::Mesh;

// What moves by itself. A part's mesh is told in its own frame, which `gear::pose` puts into the ship's. Hull is the ship's own frame.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Joint {
    Hull,
    Fan(usize),         // 0 left, 1 right; turns about z
    Ramp,               // the upper leaf, which is the hatch as well: from its hinge, along +z
    RampEnd,            // the lower leaf, which slides out of it
    DoorLeft,           // between lounge and cargo bay
    DoorRight,
    Flap(usize),        // the wings' elevons
    Rudder(usize),
    Leg(usize, usize),  // which leg (0 nose, 1 left, 2 right) and which piece of it (gear.rs says which there are)
}

pub struct Part {
    pub joint: Joint,
    pub solid: Mesh,
    pub glass: Mesh, // what one looks through
}

impl Part {
    pub fn new(joint: Joint) -> Part {
        Part { joint: joint, solid: Mesh::new(), glass: Mesh::new() }
    }
}

// What the ship is doing.
#[derive(Clone, Copy)]
pub struct State {
    pub legs: f32,          // 1 out, 0 folded away behind closed doors
    pub ground: [f32; 3],   // for each leg how high the ground is under its foot (y in the ship's frame, -0.70 to 0.50; what it reaches for when it is in the air is -0.35)
    pub lies: [Vec3; 3],    // and which way the ground faces there (unit, in the ship's frame)
    pub ramp: f32,          // 1 down
    pub ramp_ground: f32,   // how high the ground is where it comes down
    pub door: f32,          // 1 open
    pub fan: f32,           // how far the fans have turned, radians
    pub nose: f32,          // what the pilot does with the flaps, -1 to 1
    pub roll: f32,
    pub yaw: f32,
}

impl State {
    pub fn parked() -> State {
        State { legs: 1.0, ground: [0.0; 3], lies: [Vec3::new(0.0, 1.0, 0.0); 3], ramp: 0.0, ramp_ground: 0.0, door: 0.0, fan: 0.0, nose: 0.0, roll: 0.0, yaw: 0.0 }
    }
}

#[derive(Clone, Copy)]
pub struct Pose {
    pub at: Vec3,
    pub turned: Quat,
    pub seen: bool,
}

// The whole ship.
pub fn parts() -> Vec<Part> {
    let mut all = outside::parts();
    all.extend(gear::parts());
    all.extend(inside::parts());
    all
}
