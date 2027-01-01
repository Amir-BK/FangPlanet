// The ship from inside (SPEC.md 11 to 14): cockpit, lounge, cargo bay.

use crate::{cabin, cargo, flight, galley, lounge, seats, Joint, Part};

pub fn parts() -> Vec<Part> {
    let mut all = Part::new(Joint::Hull);
    cabin::build(&mut all.solid);
    flight::build(&mut all.solid);
    seats::pilot(&mut all.solid);
    seats::jumps(&mut all.solid);
    galley::build(&mut all.solid);
    lounge::build(&mut all.solid);
    cargo::build(&mut all.solid);
    vec![all]
}
