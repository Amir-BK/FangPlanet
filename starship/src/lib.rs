// starship - SOLARIS-IX: a sleek, shiny, Star-Citizen-style walkable explorer spaceship.
// All dimensions, physics, collision, and character coordinates are in real human-scale metres:
//   +X starboard (right), +Y up, -Z forward (nose), +Z aft (thrusters).
// Scale to fangvk richer-look renderer units (1 unit = 3 m) at the host layer when rendering with
// worldvk's shadow cascades, GTAO, and lamp attenuation; use scale 1.0 directly in the planet.

pub mod flight;
pub mod interior;
pub mod model;
pub mod pilot;
