// Places worth a look, found by going over the planet: every seed has its own.

use crate::d3::{mix, smooth, D3};
use crate::clouds;
use crate::globe::Globe;
use crate::ground::{Planet, Site, RADIUS};
use crate::rocks;
use crate::heavens::{Heavens, GIANT, MOON};
use crate::ship::LEGS;
use crate::skies::Skies;

#[derive(Clone, Copy)]
pub struct Place {
    pub name: &'static str,
    pub at: D3, // of the ship
    pub ahead: D3,
    pub sun: D3,
    pub away: bool, // not on the planet
}

// The mean of a mark over a place and eight round it, `wide` metres away.
fn around<F: Fn(&Site) -> f64>(planet: &Planet, d: D3, wide: f64, mark: &F) -> f64 {
    let (e, n) = d.ground();
    let mut sum = mark(&planet.site(d));
    for k in 0..8 {
        let a = k as f32 * 0.7854;
        let to = e * fang::math::cos(a) as f64 + n * fang::math::sin(a) as f64;
        sum += mark(&planet.site((d + to * (wide / RADIUS)).unit()));
    }
    sum / 9.0
}

// The place with the best mark, of many.
fn best<F: Fn(&Site) -> f64>(planet: &Planet, wide: f64, mark: F) -> D3 {
    let n = 5000;
    let mut found = (f64::MIN, D3::new(1.0, 0.0, 0.0));
    for i in 0..n {
        let d = Planet::spread(i, n);
        if d.y.abs() > 0.93 || mark(&planet.site(d)) <= found.0 {
            continue;
        }
        let m = around(planet, d, wide, &mark);
        if m > found.0 {
            found = (m, d);
        }
    }
    found.1
}

// Close to d, where the ground is the most even under a ship.
fn level(planet: &Planet, d: D3) -> D3 {
    let (e, n) = d.ground();
    let mut found = (f64::MAX, d);
    for i in 0..23 * 23 {
        let c = (d + (e * (i % 23 - 11) as f64 + n * (i / 23 - 11) as f64) * (14.0 / RADIUS)).unit();
        let s = planet.site(c);
        if s.over < 2.0 {
            continue;
        }
        let mut m = 0.0f64;
        for k in 0..8 {
            let a = k as f32 * 0.7854;
            let p = (c + (e * fang::math::cos(a) as f64 + n * fang::math::sin(a) as f64) * (10.0 / RADIUS)).unit();
            m = m.max((planet.floor(p) - planet.floor(c)).abs());
        }
        let clear = [(16.0, 0.0), (-16.0, 0.0), (0.0, 16.0), (0.0, -16.0)].iter().fold(s.wood, |w, o| w.max(planet.site((c + (e * o.0 + n * o.1) * (1.0 / RADIUS)).unit()).wood));
        m += 12.0 * smooth(0.05, 0.4, clear);
        if m < found.0 {
            found = (m, c);
        }
    }
    found.1
}

fn land(s: &Site) -> f64 {
    smooth(1.0, 6.0, s.over)
}

// The ship over a place, its nose along the ground by `bearing`, down by `dip` (metres a metre), the sun behind its right shoulder.
fn over(planet: &Planet, name: &'static str, d: D3, bearing: f64, high: f64, dip: f64) -> Place {
    let (e, n) = d.ground();
    let a = bearing as f32;
    let f = e * fang::math::sin(a) as f64 + n * fang::math::cos(a) as f64;
    let ground = planet.floor(d);
    look(name, d * (RADIUS + ground + high), f, dip)
}

fn look(name: &'static str, at: D3, along: D3, dip: f64) -> Place {
    let up = at.unit();
    let right = along.cross(up).unit();
    Place { name: name, at: at, ahead: (along - up * dip).unit(), sun: (up * 0.50 + right * 0.72 - along * 0.30).unit(), away: false }
}

// The bearing in which a mark is best along the way.
fn towards<F: Fn(&Site) -> f64>(planet: &Planet, d: D3, mark: F) -> f64 {
    let (e, n) = d.ground();
    let mut found = (f64::MIN, 0.0);
    for k in 0..16 {
        let a = k as f64 * 0.3927;
        let f = e * fang::math::sin(a as f32) as f64 + n * fang::math::cos(a as f32) as f64;
        let mut sum = 0.0;
        for i in 1..9 {
            sum += mark(&planet.site((d + f * (i as f64 * 110.0 / RADIUS)).unit()));
        }
        if sum > found.0 {
            found = (sum, a);
        }
    }
    found.1
}

pub fn find(planet: &Planet) -> Vec<Place> {
    let mut out = Vec::new();
    // from above: where most kinds of land are in sight at once
    let n = 400;
    let mut top = (f64::MIN, D3::new(1.0, 0.0, 0.0));
    for i in 0..n {
        let d = Planet::spread(i, n);
        let mut have = [0.0f64; 6];
        for k in 0..160 {
            let p = Planet::spread(k * 7 % 1200, 1200);
            let c = p.dot(d);
            if c < 0.45 {
                continue;
            }
            let s = planet.site(p);
            let l = land(&s) * c;
            for (j, v) in [s.dry * l, s.wood * l, s.barren * l, (1.0 - s.dry - s.wood - s.barren).max(0.0) * l, (s.height > 170.0) as i32 as f64 * 2.0, (1.0 - land(&s)) * 0.6].iter().enumerate() {
                have[j] += v;
            }
        }
        let sum: f64 = have.iter().map(|v| v.min(9.0).sqrt()).sum();
        if sum > top.0 {
            top = (sum, d);
        }
    }
    let (e, _) = top.1.ground();
    out.push(Place { name: "orbit", at: top.1 * (RADIUS + 9500.0), ahead: (-top.1 + e * 0.06).unit(), sun: (top.1 * 0.72 + e * 0.62 + D3::new(0.0, 0.25, 0.0)).unit(), away: false });

    let craters = planet.craters();
    // the largest crater of an age with dry land all round it
    let pick = |old: bool| {
        let mut found: Option<(f64, D3, f64)> = None;
        for c in craters.iter().filter(|c| c.old == old && c.at.y.abs() < 0.85) {
            let dry = around(planet, c.at, c.radius * 1.35, &land);
            let s = planet.site(c.at);
            // best with a dry floor, no snow, and no wood that hides it
            let m = c.radius.min(520.0) * dry * dry * (1.0 - 0.6 * s.wood) * mix(0.35, 1.0, smooth(-6.0, 3.0, s.height)) * smooth(0.2, 0.45, s.warmth) * smooth(190.0, 60.0, around(planet, c.at, c.radius * 1.2, &|s: &Site| s.height.max(0.0)));
            if found.map(|f| m > f.0).unwrap_or(true) {
                found = Some((m, c.at, c.radius));
            }
        }
        found.map(|f| (f.1, f.2)).unwrap_or((D3::new(1.0, 0.0, 0.0), 300.0))
    };
    for (name, old) in [("impact crater", false), ("worn crater", true)] {
        let (at, r) = pick(old);
        // from outside the rim, down into it
        let (e, n) = at.ground();
        let from = (at + (e * 0.7 - n * 0.7) * (r * if old { 1.75 } else { 2.0 } / RADIUS)).unit();
        let high = (r * if old { 1.2 } else { 0.95 } + planet.floor(at).max(planet.floor(from) * 0.8)).min(clouds::BASE - 40.0).max(planet.floor(from) + 30.0); // (under the clouds)
        let eye = from * (RADIUS + high);
        let up = eye.unit();
        let to = (at * (RADIUS + planet.floor(at)) - eye).unit();
        let along = (to - up * to.dot(up)).unit();
        out.push(look(name, eye, along, -to.dot(up) / to.dot(along) * 0.80));
    }

    let desert = |s: &Site| s.dunes * smooth(140.0, 60.0, s.height);
    let d = best(planet, 420.0, desert);
    // the dunes run east and west with their steep side to the north: a low sun from the south leaves that dark, and one looks at it from the north
    let (e, n) = d.ground();
    let mut place = over(planet, "desert", d, 2.45, 38.0, 0.16);
    place.sun = (d * 0.52 - n * 0.72 - e * 0.45).unit();
    out.push(place);
    let forest = |s: &Site| s.wood * land(s) * smooth(120.0, 50.0, s.height);
    let d = best(planet, 420.0, forest);
    out.push(over(planet, "forest", d, towards(planet, d, forest), 34.0, 0.15));
    let plain = |s: &Site| (1.0 - s.wood) * (1.0 - s.dry) * (1.0 - s.barren) * land(s) * smooth(0.35, 0.5, s.warmth) * smooth(90.0, 30.0, s.height);
    let d = best(planet, 420.0, plain);
    out.push(over(planet, "grass plains", d, towards(planet, d, plain), 24.0, 0.12));
    let high = |s: &Site| s.height * (1.0 - 0.8 * s.dry);
    let d = best(planet, 200.0, high);
    let from = (d + d.ground().0 * (900.0 / RADIUS)).unit();
    let eye = from * (RADIUS + planet.floor(d) + 40.0);
    out.push(look("mountains", eye, (d - from).unit(), 0.16));
    let table = |s: &Site| s.height * s.dry;
    let d = best(planet, 200.0, table);
    let from = (d + d.ground().0 * (850.0 / RADIUS)).unit();
    out.push(look("tableland", from * (RADIUS + planet.floor(d) + 20.0), (d - from).unit(), 0.14));
    // where the ship can stand, with a view: a meadow by a wood
    let meadow = |s: &Site| (1.0 - (s.wood - 0.35).abs() * 2.0).max(0.0) * (1.0 - s.dry) * (1.0 - s.barren) * smooth(6.0, 14.0, s.height) * smooth(70.0, 40.0, s.height) * smooth(0.36, 0.5, s.warmth);
    let d = best(planet, 90.0, meadow);
    out.push(over(planet, "landed", level(planet, d), towards(planet, d, forest), LEGS, 0.0));
    // and in the wheat (put after the river, which has a key of its own)
    let field = |s: &Site| s.wheat * smooth(70.0, 35.0, s.height);
    let d = best(planet, 120.0, field);
    let wheat = over(planet, "wheat", level(planet, d), towards(planet, d, field), LEGS, 0.0);
    // up a river, or down it, from low over the water
    if let Some((d, along)) = planet.waters.and_then(|w| w.view(|d| { let s = planet.site(d); (0.3 + s.wood.min(0.6)) * smooth(0.25, 0.4, s.warmth) * (1.0 - s.barren) * smooth(110.0, 50.0, s.height) })) {
        let back = (d - along * (60.0 / RADIUS)).unit();
        out.push(look("river", back * (RADIUS + planet.floor(d).max(planet.floor(back)) + 17.0), along, 0.17));
    }
    // before a waterfall, from the pool
    if let Some((d, along, top, low)) = planet.waters.and_then(|w| w.fall(|d, drop| { let s = planet.site(d); smooth(7.0, 14.0, drop) * smooth(26.0, 18.0, drop) * (0.3 + s.wood.min(0.5)) * smooth(0.28, 0.42, s.warmth) * (1.0 - s.barren) * (1.0 - s.dry) })) {
        let drop = top - low;
        let foot = d * (RADIUS + low + 0.5 * drop);
        // (from where no rock stands before it)
        let mut best = (f64::MIN, D3::ZERO);
        for side in [0.35, -0.35, 0.2, -0.2, 0.0] {
            let from = (d + (along * 1.0 + along.cross(d) * side) * ((16.0 + 1.3 * drop) / RADIUS)).unit();
            let eye = from * (RADIUS + planet.floor(from).max(low) + 4.0 + 0.35 * drop);
            let clear = (0..16).map(|k| { let p = eye + (foot - eye) * (k as f64 / 20.0); p.length() - RADIUS - planet.floor(p.unit()) }).fold(3.0, f64::min);
            if clear > best.0 { best = (clear, eye); }
        }
        let eye = best.1;
        let mut place = look("waterfall", eye, (d * (RADIUS + low + 0.5 * drop) - eye).unit(), 0.0);
        place.sun = (d * 0.62 + along * 0.55 + along.cross(d) * 0.45).unit();
        out.push(place);
    }
    out.push(wheat);
    if let Some(w) = planet.waters {
        // on a beach, along the surf and out to sea
        let n = 24000;
        let mut found = (f64::MIN, D3::new(1.0, 0.0, 0.0), D3::ZERO);
        let mut lake = (f64::MIN, D3::new(1.0, 0.0, 0.0));
        let mut out_ = (f64::MIN, D3::new(1.0, 0.0, 0.0));
        for i in 0..n {
            let d = Planet::spread(i, n);
            let s = planet.site(d);
            if s.still < -1000.0 || d.y.abs() > 0.80 {
                continue;
            }
            let shore = w.shore(d);
            let warm = smooth(0.35, 0.6, s.warmth) * (1.0 - s.barren) * (1.0 - s.fresh);
            if s.lake {
                let m = shore.open * smooth(-1.0, -4.0, s.height - s.still) * (0.3 + 0.7 * smooth(0.22, 0.4, s.warmth));
                if m > lake.0 { lake = (m, d); }
            } else if s.height < -40.0 {
                let m = shore.open + 0.1 * warm;
                if m > out_.0 { out_ = (m, d); }
            } else if s.height > 0.3 && s.height < 1.2 {
                let m = warm * smooth(0.2, 0.5, shore.open) * shore.away.length() - 0.3 * s.wood;
                if m > found.0 { found = (m, d, shore.away.unit()); }
            }
        }
        let (d, away) = (found.1, found.2);
        out.push(look("beach", d * (RADIUS + planet.floor(d) + 2.4), (away * 0.55 + away.cross(d)).unit(), 0.10));
        // the same from the air, out over the surf
        let over_ = (d - away * (70.0 / RADIUS)).unit();
        out.push(look("surf", over_ * (RADIUS + 26.0), (away * 0.5 + away.cross(d)).unit(), 0.34));
        let (d, e) = (lake.1, lake.1.ground().0);
        // across it, from a few metres off the shore, where no tree stands before one
        let mut k = 0.0;
        while k < 600.0 && planet.site((d - e * (k / RADIUS)).unit()).over < 1.0 { k += 3.0; }
        let from = (d - e * ((k - 16.0) / RADIUS)).unit();
        out.push(look("lake", from * (RADIUS + planet.floor(from) + 5.0), e, 0.12));
        // a small one among hills, from its shore
        let mut tarn = (f64::MIN, D3::new(1.0, 0.0, 0.0), D3::ZERO);
        for i in 0..n * 4 {
            let d = Planet::spread(i, n * 4);
            if d.y.abs() > 0.78 {
                continue;
            }
            let s = planet.site(d);
            if !s.lake || s.height > s.still || s.still - s.height > 1.2 {
                continue;
            }
            let (e, n) = d.ground();
            for k in 0..8 {
                let a = k as f32 * 0.7853982;
                let way = e * fang::math::cos(a) as f64 + n * fang::math::sin(a) as f64;
                let t = |m: f64| planet.site((d + way * (m / RADIUS)).unit());
                let (b, w, c) = (t(-7.0), t(45.0), t(260.0));
                if b.over < 0.5 || w.height > w.still - 1.5 {
                    continue;
                }
                let m = smooth(0.0, 60.0, c.height - s.still) + b.wood + 0.6 * smooth(0.3, 0.5, s.warmth) - s.barren;
                if m > tarn.0 { tarn = (m, d, way); }
            }
        }
        let from = (tarn.1 - tarn.2 * (8.0 / RADIUS)).unit();
        out.push(look("tarn", from * (RADIUS + planet.floor(from) + 3.0), tarn.2, 0.16));
        let d = out_.1;
        out.push(over(planet, "open sea", d, 0.8, 9.0, 0.06));
    }
    out
}

// Where the giant stands over the planet: low in the sky ahead at as many of the places as can be, and never behind the planet as one sees that from afar.
// (Planet 1 keeps the sky it has: the places move whenever the ground is shaped anew, and reports and pictures of it would have another sky each time.)
pub fn giant(seed: u32, places: &[Place]) -> D3 {
    if seed == 1 {
        return D3::new(-0.8565033052953821, 0.4900000257499664, 0.16217910711037267);
    }
    let mut found = (f64::MIN, D3::new(1.0, 0.0, 0.0));
    let late = ["beach", "surf", "lake", "tarn", "open sea"]; // (places found later: for them it does not move)
    for i in 0..900 {
        let d = Planet::spread(i, 900);
        let mut sum = 0.0;
        for p in places.iter().filter(|p| !p.away && p.name != "orbit" && p.name != "landed" && p.name != "forest" && !late.contains(&p.name)) {
            let up = p.at.unit();
            let ahead = (p.ahead - up * p.ahead.dot(up)).unit();
            let high = d.dot(up); // the sine of its height
            let on = d.dot(ahead);
            sum += smooth(0.03, 0.14, high) * smooth(0.34, 0.22, high) * smooth(0.72, 0.90, on) * if p.name == "river" { 1.6 } else { 1.0 };
        }
        if sum > found.0 {
            found = (sum, d);
        }
    }
    found.1
}

// A forest looks the same all round: there one looks at the giant.
pub fn turn(places: &mut [Place], giant: D3) {
    for p in places.iter_mut().filter(|p| p.name == "forest") {
        let up = p.at.unit();
        let high = giant.dot(up);
        if high > 0.0 && high < 0.5 {
            *p = look(p.name, p.at, (giant - up * high).unit(), 0.10);
        }
    }
}

// The ship on its legs on the second moon: level ground beside a crater, the giant and the planet both over the horizon ahead.
fn on_moon(sky: &Heavens) -> Place {
    let (giant, planet) = ((sky.giant - sky.moon).unit(), -sky.moon.unit());
    let n = 6000;
    let mut found = (f64::MIN, D3::new(1.0, 0.0, 0.0));
    for i in 0..n {
        let d = Planet::spread(i, n);
        let (hg, hp) = (giant.dot(d), planet.dot(d)); // the sines of their heights
        let seen = smooth(0.10, 0.25, hg) * smooth(0.55, 0.38, hg) + 0.8 * smooth(0.06, 0.12, hp) * smooth(0.60, 0.35, hp);
        if seen < 0.3 {
            continue;
        }
        let (e, u) = d.ground();
        let at = |a: f64, b: f64| sky.rock.height((d + (e * a + u * b) * (1.0 / MOON)).unit());
        let h = at(0.0, 0.0);
        let uneven = [(9.0, 0.0), (-9.0, 0.0), (0.0, 9.0), (0.0, -9.0)].iter().fold(0.0f64, |m, p| m.max((at(p.0, p.1) - h).abs()));
        let hills = [(160.0, 0.0), (-160.0, 0.0), (0.0, 160.0), (0.0, -160.0)].iter().fold(0.0f64, |m, p| m.max((at(p.0, p.1) - h).abs()));
        let m = seen - 0.5 * uneven + 0.4 * smooth(5.0, 40.0, hills);
        if m > found.0 {
            found = (m, d);
        }
    }
    let d = found.1;
    let ahead = giant + planet * 0.6;
    let along = (ahead - d * ahead.dot(d)).unit();
    let right = along.cross(d);
    Place { name: "on the second moon", at: sky.moon + d * (MOON + sky.rock.height(d) + LEGS), ahead: along, sun: (d * 0.38 + right * 0.85 - along * 0.25).unit(), away: true }
}

// The places that are not on the planet.
pub fn above(sky: &Heavens) -> Vec<Place> {
    let g = sky.giant.unit();
    let (e, n) = g.ground();
    let place = |name: &'static str, at: D3, ahead: D3, sun: D3| Place { name: name, at: at, ahead: ahead.unit(), sun: sun.unit(), away: true };
    // the planet with the giant behind it
    let from = (g * -0.88 + e * 0.38 + n * 0.20).unit() * (RADIUS * 6.2);
    let out = (g * -1.0 + e * 0.55 + n * 0.25).unit();
    let at = sky.giant + out * (GIANT * 1.9);
    let low = (g * -0.75 + e * 0.60 + n * 0.28).unit();
    let along = (e * -0.55 + n * 0.35 - g * 0.55).unit();
    let along = (along - low * along.dot(low)).unit();
    let sun = low * 0.42 + along * 0.55 + low.cross(along) * 0.72;
    // among its clouds: a place with caverns, the same on every planet, for the giant is the same
    let deep = D3::new(1.0, 0.2, 0.1).unit();
    let (a, b) = deep.ground();
    let on = a * -0.416 + b * 0.909;
    let m = sky.moon + (g * -0.7 + e * -0.5 + n * 0.3).unit() * (MOON * 2.6);
    vec![
        place("moon of a giant", from, g * 0.62 - from.unit() * 0.38, g * -0.55 + e * 0.75 + n * 0.30),
        place("gas giant", at, sky.giant - at, g * -0.62 - e * 0.62 + n * 0.30),
        place("giant clouds", sky.giant + low * (GIANT + 3600.0), along - low * 0.13, sun),
        place("inside the giant", sky.giant + deep * (GIANT - 2500.0), on, deep * 0.75 + on * 0.45 + deep.cross(on) * 0.48),
        place("second moon", m, sky.moon - m + e * 900.0, g * -0.35 - e * 0.80 + n * 0.35),
        on_moon(sky),
    ]
    .into_iter()
    .chain(std::iter::once(by_boulder(sky)))
    .collect()
}

// Close to a large stone of the second moon, near where one lands there.
fn by_boulder(sky: &Heavens) -> Place {
    let landed = on_moon(sky);
    let (d, size) = rocks::boulder(&Globe::Moon(sky.rock), (landed.at - sky.moon).unit(), 250.0);
    let up = d;
    let along = (landed.ahead - up * landed.ahead.dot(up)).unit();
    let from = (d - along * ((size * 1.5 + 2.0) / MOON)).unit();
    let at = sky.moon + from * (MOON + sky.rock.height(from) + LEGS);
    let right = along.cross(up);
    Place { name: "boulder", at: at, ahead: along, sun: (up * 0.46 + right * 0.70 - along * 0.55).unit(), away: true }
}

const STORMS: [&str; 3] = ["a storm from orbit", "before a storm", "in a storm"];

// The places that go with the clouds; where they are now says `now`.
pub fn storms() -> Vec<Place> {
    let up = D3::new(0.0, 1.0, 0.0);
    STORMS.iter().map(|n| Place { name: *n, at: up * (RADIUS + 9000.0), ahead: D3::new(1.0, 0.0, 0.0), sun: up, away: false }).collect()
}

// The ship `back` metres from the middle of a storm, looking at it, the sun behind its right shoulder; `high` over the sea or the ground.
fn by_storm(planet: &Planet, middle: D3, name: &'static str, back: f64, high: f64, dip: f64) -> Place {
    // from the side on which there is the most land
    let (e, n) = middle.ground();
    let mut found = (f64::MIN, e);
    for k in 0..12 {
        let a = k as f32 * 0.5236;
        let to = e * fang::math::cos(a) as f64 + n * fang::math::sin(a) as f64;
        let m: f64 = (0..8).map(|i| land(&planet.site((middle + to * (back * i as f64 / 8.0 / RADIUS)).unit()))).sum();
        if m > found.0 {
            found = (m, to);
        }
    }
    let at = (middle + found.1 * (back / RADIUS)).unit();
    let along = (middle - at * middle.dot(at)).unit();
    look(name, at * (RADIUS + planet.floor(at).max(0.0) + high), if back < 1.0 { found.1 } else { along }, dip)
}

// A place as it is at this moment: the storms wander.
pub fn now(p: Place, planet: &Planet, skies: &Skies, time: f64) -> Place {
    let storms = &skies.clouds.storms;
    if !STORMS.contains(&p.name) || storms.is_empty() {
        return p;
    }
    // the one with the most land under it
    let mut best = (f64::MIN, storms.len() - 1);
    for k in 1..storms.len() {
        let d = skies.clouds.middle(k, time);
        let m = around(planet, d, storms[k].wide, &land) + around(planet, d, storms[k].wide * 0.4, &land);
        if m > best.0 {
            best = (m, k);
        }
    }
    let (middle, wide) = (skies.clouds.middle(best.1, time), storms[best.1].wide);
    if p.name == STORMS[0] {
        let d = skies.clouds.middle(0, time);
        let (e, n) = d.ground();
        let at = (d + e * 0.34 - n * 0.30).unit() * (RADIUS + 5600.0);
        return Place { name: p.name, at: at, ahead: (d * (RADIUS * 1.06) - at).unit(), sun: (d * 0.55 - e * 0.60 + n * 0.45).unit(), away: false };
    }
    if p.name == STORMS[1] { by_storm(planet, middle, p.name, wide * 1.15 + 1500.0, 170.0, -0.03) } else { by_storm(planet, middle, p.name, wide * 0.25, 45.0, 0.02) }
}

// The sun so high over the horizon, and so far to the right of straight ahead, in degrees: "HIGH,RIGHT". (--sun)
pub fn sun(told: &str, p: &Place) -> Result<D3, String> {
    let n: Vec<f64> = told.split(',').filter_map(|v| v.trim().parse().ok()).collect();
    if n.len() != 2 {
        return Err("--sun HIGH,RIGHT: degrees over the horizon, and to the right of straight ahead".to_string());
    }
    let (a, b) = ((n[0] * 0.017453292) as f32, (n[1] * 0.017453292) as f32);
    let up = p.at.unit();
    let along = (p.ahead - up * p.ahead.dot(up)).unit();
    let (ca, sa, cb, sb) = (fang::math::cos(a) as f64, fang::math::sin(a) as f64, fang::math::cos(b) as f64, fang::math::sin(b) as f64);
    Ok((up * sa + (along * cb + along.cross(up) * sb) * ca).unit())
}

// Places along a way, for a row of pictures: what one sees is to change little by little and never all at once. (--strip)
pub fn strip(way: &str, planet: &Planet, sky: &Heavens, skies: &Skies, time: f64) -> Result<Vec<Place>, String> {
    let blank = storms();
    match way {
        "storm" => {
            let to = now(blank[2], planet, skies, time);
            let end = now(blank[1], planet, skies, time);
            let (u, out) = (to.at.unit(), (end.at.unit() - to.at.unit()).unit());
            Ok((0..12).map(|i| {
                let f = 1.0 - i as f64 / 11.0;
                let at = (u + out * (5200.0 * f * f / RADIUS)).unit() * mix(to.at.length(), RADIUS + 2600.0, f * f);
                let along = (u - at.unit() * u.dot(at.unit())).unit();
                Place { name: "storm", at: at, ahead: if i == 11 { to.ahead } else { (along - at.unit() * (0.45 * f)).unit() }, sun: end.sun, away: false }
            }).collect())
        }
        "giant" => {
            let all = above(sky);
            let p = all.iter().find(|p| p.name == "giant clouds").ok_or("no giant")?;
            let up = (p.at - sky.giant).unit();
            let along = (p.ahead - up * p.ahead.dot(up)).unit();
            Ok([90000.0, 60000.0, 40000.0, 27000.0, 18000.0, 12000.0, 8000.0, 5200.0, 3400.0, 2000.0, 900.0, -300.0, -1400.0, -2400.0, -3300.0].iter().enumerate().map(|(i, h)| {
                let d = (up - along * (0.9 * (h + 4000.0) / (GIANT + h))).unit();
                let at = sky.giant + d * (GIANT + h);
                let f = (along - d * along.dot(d)).unit();
                let dip = mix(0.10, 1.4, smooth(0.0, 60000.0, *h));
                Place { name: "giant", at: at, ahead: (f - d * dip).unit(), sun: p.sun, away: i < 99 }
            }).collect())
        }
        _ => Err(format!("--strip storm or giant, not {}", way)),
    }
}
