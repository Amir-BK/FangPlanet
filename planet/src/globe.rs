// What the squares (patch.rs, stream.rs), the ship and whoever walks need of a body one can stand on: the planet or its rocky neighbour. Directions are unit
// vectors from the body's own middle.

use crate::d3::D3;
use crate::ground::{self, Planet, Site};
use crate::moon::{self, Moon};

#[derive(Clone, Copy)]
pub enum Globe {
    Planet(Planet),
    Moon(Moon),
}

impl Globe {
    pub fn radius(&self) -> f64 {
        match self {
            Globe::Planet(_) => ground::RADIUS,
            Globe::Moon(_) => moon::RADIUS,
        }
    }

    // Nothing that stands in the way of a look at the horizon is lower than this, from the middle.
    pub fn low(&self) -> f64 {
        match self {
            Globe::Planet(_) => ground::RADIUS - 1.0, // the sea
            Globe::Moon(_) => moon::RADIUS + moon::LOWEST,
        }
    }

    pub fn seed(&self) -> u32 {
        match self {
            Globe::Planet(p) => p.seed,
            Globe::Moon(_) => 77,
        }
    }

    pub fn site_for(&self, d: D3, apart: f64) -> Site {
        match self {
            Globe::Planet(p) => p.site_for(d, apart),
            Globe::Moon(m) => m.site_for(d, apart),
        }
    }

    // What a ship stands on: the ground, or the water over it; metres over the radius.
    pub fn floor(&self, d: D3) -> f64 {
        match self {
            Globe::Planet(p) => p.floor(d),
            Globe::Moon(m) => m.site_for(d, 0.0).height,
        }
    }
}
