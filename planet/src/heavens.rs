// What else there is in the sky: the gas giant whose moon the planet is, drawn by sky.frag alone, and a second moon, a bare rock, which has ground of its own
// (moon.rs) for who comes near. This says where they are and what they mean to the ship. A moon always shows its planet the same face, so the giant stands still over one half of the land.

use crate::d3::{smooth, D3};
use crate::globe::Globe;
use crate::ground::{Planet, RADIUS};
use crate::moon::{self, Moon};

pub const GIANT: f64 = 62000.0; // the radius at which its clouds end, metres; giants.glsl has the same numbers
const GIANT_FAR: f64 = 235000.0;
pub const MOON: f64 = moon::RADIUS;
const MOON_FAR: f64 = 70000.0;
pub const AXIS: D3 = D3 { x: 0.3015, y: 0.9045, z: 0.3015 }; // the giant turns about it
pub const EDGE: f64 = 420000.0; // no further from the planet than this
const DEEPEST: f64 = 9000.0; // so far below its cloud tops the giant lets nobody through

#[derive(Clone, Copy, PartialEq)]
pub enum Near {
    Planet,
    Giant,
    Moon,
}

#[derive(Clone, Copy)]
pub struct Heavens {
    pub giant: D3, // from the planet's middle
    pub moon: D3,
    pub rock: Moon,
}

// What a place in space is like for a ship: which body is the nearest, which way is up from it, how high one is (over the land, the clouds or the rock), and
// how much of an up there is at all, 1 near a body, 0 between them.
#[derive(Clone, Copy)]
pub struct Where {
    pub near: Near,
    pub up: D3,
    pub over: f64,
    pub level: f64,
}

impl Heavens {
    // `giant` is a direction; the moon stands beside it.
    pub fn new(giant: D3) -> Heavens {
        let g = giant.unit();
        let (e, n) = g.ground();
        Heavens { giant: g * GIANT_FAR, moon: (g * 0.80 + e * 0.52 + n * 0.20).unit() * MOON_FAR, rock: Moon {} }
    }

    pub fn at(&self, planet: &Planet, p: D3) -> Where {
        let (g, m) = (p - self.giant, p - self.moon);
        let (over_g, over_m, over) = (g.length() - GIANT, m.length() - MOON, p.length() - RADIUS);
        if over_g < over && over_g < over_m {
            Where { near: Near::Giant, up: g.unit(), over: over_g, level: 1.0 - smooth(6000.0, 40000.0, over_g) }
        } else if over_m < over {
            let up = m.unit();
            let over = if over_m < 2000.0 { over_m - self.rock.height(up) } else { over_m };
            Where { near: Near::Moon, up: up, over: over, level: 1.0 - smooth(1500.0, 7000.0, over_m) }
        } else {
            let up = p.unit();
            let over = if over < 3000.0 { p.length() - RADIUS - planet.floor(up) } else { over };
            Where { near: Near::Planet, up: up, over: over, level: 1.0 - smooth(2500.0, 9000.0, over) }
        }
    }

    // The body with ground that is the nearest, and its middle.
    pub fn ground(&self, planet: &Planet, near: Near) -> Option<(D3, Globe)> {
        match near {
            Near::Planet => Some((D3::ZERO, Globe::Planet(*planet))),
            Near::Moon => Some((self.moon, Globe::Moon(self.rock))),
            Near::Giant => None,
        }
    }

    // Where a ship at p has to be instead: not too deep in the giant, not too far away.
    pub fn held(&self, p: D3) -> D3 {
        let g = p - self.giant;
        if g.length() < GIANT - DEEPEST {
            return self.giant + g.unit() * (GIANT - DEEPEST);
        }
        if p.length() > EDGE { p.unit() * EDGE } else { p }
    }
}
