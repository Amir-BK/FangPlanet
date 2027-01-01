// The water of the rivers as meshes of its own, over the bed that waters.rs cuts for them: a ribbon that follows each reach, and where it falls the rock it falls
// over, two curtains of water and the spray at their foot. A square of the planet lists those of its own cells. What moves on them is river.frag's.

use fang::math::Vec3;
use fangvk::mesh::Vertex;

use crate::d3::{mix, smooth, D3};
use crate::ground::{cell_hash, next, noise, part, Planet, RADIUS};
use crate::patch::{folded, told, Key};
use crate::shape::Shape;
use crate::waters::{under, Reach, Waters};

pub const FIRST: u32 = 3; // squares of this level and finer ones have rivers
const CELLS: u32 = 8; // the level whose squares are the cells of waters.rs
const LIFT: f64 = 0.03;
const MARGIN: f32 = 1.2; // the ribbon goes so far beyond the water's edge: river.frag ends it there by its own line
const FALLING: f32 = 8.0; // metres of the pattern that go by in a second on a curtain
const PULL: f64 = 3.7; // half of what the falling water gains in a second, metres: less than a stone does, for the air holds it up

// How fast the water goes over a lip, metres a second: the river gathers this speed on its way there, and the curtain starts with it.
fn over_lip(drop: f64) -> f64 {
    (2.6 + 0.05 * drop).min(4.0)
}

// What a corner is: river.vert reads it out of the last byte.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Water, // 0 to 100: how much of it there is
    Curtain, // 101 to 201
    Spray, // 255
}

// A corner of the water. `along` and `across` in metres, `half` the river's half width there, `white` how much it foams, `speed` metres a second.
fn wet(p: Vec3, along: f32, across: f32, half: f32, white: f32, speed: f32, kind: Kind, there: f32) -> Vertex {
    let w = |v: f32| ((v.max(-1.0).min(1.0) * 32767.0) as i16).to_le_bytes();
    let (a, b) = (w(along / 1024.0), w(across / 32.0));
    let byte = |v: f32| (v.max(0.0).min(1.0) * 255.0 + 0.5) as u8;
    let there = there.max(0.0).min(1.0) * 100.0 + 0.5;
    let last = match kind {
        Kind::Water => there as u8,
        Kind::Curtain => 101 + there as u8,
        Kind::Spray => 255,
    };
    Vertex { pos: [p.x, p.y, p.z], normal: [a[0] as i8, a[1] as i8, b[0] as i8, b[1] as i8], color: [byte(half / 16.0), byte(white), byte(speed / 10.0), last] }
}

fn grid(out: &mut Shape, first: u32, rows: u32, wide: u32) {
    for j in 0..rows {
        for i in 0..wide {
            let a = first + j * (wide + 1) + i;
            out.index.extend_from_slice(&[a, a + 1, a + wide + 2, a, a + wide + 2, a + wide + 1]);
        }
    }
}

// Everything in a square: `middle` is the square's, `apart` how far its corners stand from each other. The rock goes to `ground`.
pub fn build(planet: &Planet, key: Key, middle: D3, apart: f64, ground: &mut Shape, out: &mut Shape) {
    let waters: &Waters = match planet.waters {
        Some(w) => w,
        None => return,
    };
    if key.level < FIRST || key.level > CELLS {
        return;
    }
    let n = 1u32 << (CELLS - key.level);
    for y in key.y * n..(key.y + 1) * n {
        for x in key.x * n..(key.x + 1) * n {
            for r in waters.reaches(key.face, x, y) {
                let mouth = mouth(planet, r);
                if r.falls() {
                    ribbon(planet, r, 0.0, r.lip, false, None, middle, apart, out);
                    ribbon(planet, r, r.lip, 1.0, true, mouth, middle, apart, out);
                    let seed = cell_hash(key.face, x as i32, y as i32, planet.seed ^ 0xfa11);
                    if apart < 12.0 {
                        ledge(planet, r, middle, apart, ground);
                    }
                    curtain(r, middle, apart, seed, out);
                } else {
                    ribbon(planet, r, 0.0, 1.0, false, mouth, middle, apart, out);
                }
            }
        }
    }
}

// A frame along the ground: the place, the way the water goes, and to its right.
fn frame(r: &Reach, s: f32) -> (D3, D3, D3) {
    let (d, f) = (r.at(s), r.goes(s));
    (d, f, f.cross(d).unit())
}

// How steep the water runs at s, metres a metre.
fn steep(r: &Reach, s: f32) -> f32 {
    let (a, b) = ((s - 0.06).max(if r.falls() && s >= r.lip { r.lip + 0.001 } else { 0.0 }), (s + 0.06).min(if r.falls() && s < r.lip { r.lip - 0.001 } else { 1.0 }));
    ((r.level(a, true) - r.level(b, false)) / ((b - a) * r.long).max(0.1)).max(0.0)
}

// Where a river comes out into a lake or the sea: the `s` from which it is in that water and has more of it beside it, and how high that stands. There its ribbon ends,
// however far the reach goes on under that water.
const MELTS: f32 = 4.5; // metres in which it is lost there
fn mouth(planet: &Planet, r: &Reach) -> Option<(f32, f64)> {
    if r.joins || r.rises {
        return None;
    }
    let open = |s: f32| -> Option<f64> {
        let (d, _, right) = frame(r, s);
        let aside = (r.half(s, true) as f64 + 3.0) / RADIUS;
        let under = |k: f64| {
            let l = planet.site((d + right * k).unit());
            if l.still - l.height < 0.12 { None } else { Some(l.still) }
        };
        // (one side will do: along a steep shore the other one stays a bank for long)
        let still = under(0.0)?;
        under(-aside).or_else(|| under(aside)).map(|_| still)
    };
    let still = open(1.0)?;
    // (from the end back to the last place that has a bank)
    let (mut a, mut b) = (1.0f32, 1.0f32);
    while a > 0.0 && open(a).is_some() {
        b = a;
        a -= 4.0 / r.long.max(8.0);
    }
    if a <= 0.0 {
        return Some((if r.falls() { r.lip } else { -MELTS / r.long }, still)); // (all of it is under that water)
    }
    for _ in 0..3 {
        let m = 0.5 * (a + b);
        if open(m).is_some() { b = m } else { a = m }
    }
    Some((if r.falls() { b.max(r.lip) } else { b }, still))
}

fn ribbon(planet: &Planet, r: &Reach, from: f32, to: f32, below: bool, mouth: Option<(f32, f64)>, middle: D3, apart: f64, out: &mut Shape) {
    let to = mouth.map(|m| (m.0 + MELTS / r.long).min(to)).unwrap_or(to);
    if to <= from + 0.001 {
        return;
    }
    let long = (to - from) * r.long;
    let rows = (long / (apart as f32 * 0.55)).ceil().max(1.0).min(48.0) as u32;
    let wide: u32 = if apart < 1.5 { 14 } else if apart < 3.0 { 10 } else if apart < 6.0 { 8 } else if apart < 12.0 { 4 } else { 2 };
    // from afar a river is as wide as can be seen
    let least = if apart < 12.0 { 0.0 } else { apart as f32 * 0.22 };
    let first = out.verts.len() as u32;
    // (where the river goes down in steps: so many to the reach)
    let drop = r.level(from, below) - r.level(to, false);
    let steps = if !r.falls() && apart < 6.0 && drop > r.long * 0.035 { (drop / 0.7).ceil().min(7.0) } else { 0.0 };
    // (out of a lake it is seen only from where the lake's own water ends)
    for j in 0..rows + 1 {
        let s = from + (to - from) * j as f32 / rows as f32;
        let (d, f, right) = frame(r, s);
        // (the pool reaches in under the fall, up to the rock)
        let d = if below && j == 0 { (d - f * (2.5 / RADIUS)).unit() } else { d };
        let half = r.half(s, below).max(least);
        let lean = steep(r, s);
        let mut white = smooth(0.05, 0.26, lean as f64) as f32;
        let past = (s - r.lip) * r.long;
        if r.falls() {
            white = white.max(if below { (1.35 * (-past / 6.0).exp()).min(1.0) } else { 0.55 * (past / 3.0).exp() });
        }
        let level = r.level(s, below);
        let mut speed = (0.45 + 5.0 * lean.sqrt()).min(4.5);
        if r.falls() {
            // faster and faster towards the lip; and what has come down is fast until the pool has taken it in
            let lip = over_lip((r.fall().0 - r.fall().1) as f64) as f32;
            speed += (lip - speed).max(0.0) * if below { 0.8 * (-past / 4.0).exp() } else { (past / 7.0).exp() };
        }
        let left = r.long * (1.0 - s);
        let there = if r.rises && apart < 12.0 { let on = planet.site(r.at((s + 8.0 / r.long).min(1.0))); if on.lake && on.height < on.still { 0.0 } else { (s * r.long / 5.0).min(1.0) } } else { 1.0 } * if r.ends > 0.0 { ((left - r.ends) / if r.joins { (r.ends * 1.5).max(0.8) } else { 5.0 }).max(0.0).min(1.0) } else { 1.0 };
        let there = if below && j == 0 { 0.0 } else { there };
        // (and it comes down to that water where it is lost in it)
        let (there, level) = match mouth {
            Some((at, still)) => {
                let past = ((s - at) * r.long / MELTS) as f64;
                (there.min((1.0 - past).max(0.0).min(1.0) as f32), mix(level as f64, still, smooth(-0.6, 0.5, past)) as f32)
            }
            None => (there, level),
        };
        for i in 0..wide + 1 {
            let x = i as f32 / wide as f32 * 2.0 - 1.0;
            let across = x * (half + MARGIN);
            let (mut h, mut white) = (level as f64, white);
            if steps > 0.0 {
                // no step runs straight across: they hang down the stream in the middle, are broken up by what lies there, and run on as smooth chutes between
                let (a, b, own) = (across as f64, (s * r.long) as f64, r.along as f64 + r.high_at() * 0.7);
                let wander = (0.55 - 1.1 * x * x + 1.9 * noise(D3::new(a * 0.24, b * 0.09, own), 9) as f32 + 1.1 * noise(D3::new(a * 0.75, b * 0.22, own), 10) as f32) * smooth(0.0, 0.12, (s - from) as f64) as f32 * smooth(1.0, 0.88, s as f64) as f32;
                let broken = smooth(-0.30, 0.15, noise(D3::new(a * 0.5, b * 0.16, own + 40.0), 11)) as f32;
                let t = (s * steps + wander).max(0.0).min(steps);
                let k = t.floor();
                let stair = (k + smooth(0.50, 0.95, (t - k) as f64) as f32) / steps;
                h += ((t / steps - stair) * drop * 0.55) as f64;
                let tumbling = smooth(0.45, 0.75, (t - k) as f64) as f32;
                white = white.max(0.05).max(tumbling * (0.25 + 0.65 * broken) * smooth(0.03, 0.10, lean as f64) as f32);
            }
            let mut foam = white.max(0.95 * r.meeting(s, across));
            if r.joins {
                foam = foam.max(0.75 * (-((left - 2.5 * r.ends) / (2.0 * r.ends + 1.0)).powi(2)).exp());
            }
            let p = (d + right * (across as f64 / RADIUS)).unit() * (RADIUS + h + LIFT) - middle;
            out.verts.push(wet(p.small(), r.along + s * r.long, across, half, foam, speed, Kind::Water, there));
        }
    }
    grid(out, first, rows, wide);
}

// The rock under a lip: from a little way up the river over the edge and down into the pool, and to both sides as far as the land steps down there. It asks the land how
// high it is above and below the step, and so ends in it on all sides.
fn ledge(planet: &Planet, r: &Reach, middle: D3, apart: f64, ground: &mut Shape) {
    let (d, f, right) = frame(r, r.lip);
    let (top, low) = r.fall();
    let (top, low) = (top as f64, low as f64);
    let half = r.half(r.lip, false) as f64;
    let under = under(apart);
    let site = |out: f64, a: f64| planet.site_for((d + f * (out / RADIUS) + right * (a / RADIUS)).unit(), apart);
    let step = |a: f64| (site(-under - 0.05, a), site(0.3, a).height);
    // how far it goes to each side
    let fine = (apart * 0.45).max(0.6);
    let end = |side: f64| {
        let mut a = half + 1.0;
        while a < half + 30.0 {
            let (t, l) = step(a * side);
            if t.height - l < 0.15 {
                break;
            }
            a += fine;
        }
        a + 1.5 * apart + 0.5
    };
    let (left, far) = (-end(-1.0), end(1.0));
    let wide = (((far - left) / fine).ceil() as usize).max(4).min(64);
    let down = ((top - low + 1.3) / fine).ceil().min(30.0) as usize;
    let back = under + 1.5 * apart + 0.6;
    const FLAT: usize = 5;
    let rows = FLAT + down;
    let mut at: Vec<D3> = vec![D3::ZERO; (rows + 1) * (wide + 1)];
    let mut over: Vec<f64> = vec![0.0; at.len()];
    let mut above: Vec<[u8; 4]> = Vec::with_capacity(wide + 1); // the top is coloured as the land that it goes on from
    for i in 0..wide + 1 {
        let a = left + (far - left) * i as f64 / wide as f64;
        let beyond = a.abs() - half;
        let (land, foot) = step(a);
        let high = land.height;
        above.push(told(&land));
        let tall = high - foot;
        // in the river its edge lies just under the water, beside it a little under the ground, and where there is no step any more well under it
        let some = smooth(0.15, 1.4, tall);
        let inside = top - 0.10 - 0.25 * (1.0 - (a / half) * (a / half)).max(0.0).sqrt();
        let edge = if beyond < 0.0 { inside } else { mix(inside, high - 0.05, smooth(0.0, 1.0, beyond)) } - 0.6 * (1.0 - some);
        let foot = foot.min(edge) - 1.0;
        let bulge = |deep: f64| {
            let q = D3::new(a * 0.35, deep * 0.5, top * 0.37);
            let side = smooth(-0.5, 2.5, beyond);
            // layers of rock stand out over softer ones, and the sides come forward round the water
            (0.9 * noise(q, 12) + 0.45 * noise(q * 2.7, 13) + 0.35 * noise(D3::new(a * 0.08, deep * 1.1, top), 14) + side * (0.7 + 0.05 * deep) - (1.0 - side) * (0.7 + 0.03 * deep)) * some
        };
        for j in 0..rows + 1 {
            let (out, h) = if j < FLAT {
                let t = j as f64 / FLAT as f64;
                let out = -back * (1.0 - t) + bulge(0.0) * t;
                // (up the river the land is not as high as at the lip)
                let land = if beyond > 0.0 && out < -under { (site(out, a).height - high) * smooth(0.0, 1.0, beyond) } else { 0.0 };
                (out, edge + land - 0.12 * (1.0 - t) - 0.5 * (1.0 - t) * (1.0 - t))
            } else {
                let deep = (j - FLAT) as f64 / down as f64 * (edge - foot);
                (bulge(deep) + 0.10 * deep * smooth(0.0, 4.0, beyond) * some, edge - deep)
            };
            at[j * (wide + 1) + i] = (d + f * (out / RADIUS) + right * (a / RADIUS)).unit() * (RADIUS + h);
            over[j * (wide + 1) + i] = if j < FLAT { if beyond < 0.3 { 0.9 } else { (h - top + 0.9).max(0.9) } } else { (h - low).max(0.9) };
        }
    }
    let first = ground.verts.len() as u32;
    let w = wide + 1;
    for j in 0..rows + 1 {
        for i in 0..w {
            let p = at[j * w + i];
            let n = (at[j * w + (i + 1).min(wide)] - at[j * w + if i > 0 { i - 1 } else { 0 }]).cross(at[(j + 1).min(rows) * w + i] - at[if j > 0 { j - 1 } else { 0 } * w + i]).unit();
            let n = if n.dot(d + f) < 0.0 { -n } else { n };
            let n = if j >= FLAT && over[j * w + i] > 1.0 { (n + f * 0.8).unit() } else { n }; // (bare rock, also where it is flat: ground.frag has grass there)
            let v = p - middle;
            let high = (((0.5 + over[j * w + i] / 64.0).max(0.0).min(1.0)) * 255.0 + 0.5) as u8;
            ground.verts.push(Vertex { pos: [v.x as f32, v.y as f32, v.z as f32], normal: folded(n), color: if j <= FLAT { above[i] } else { [high, above[i][1], above[i][2], above[i][3]] } });
        }
    }
    grid(ground, first, rows as u32, wide as u32);
}

fn curtain(r: &Reach, middle: D3, apart: f64, seed: u32, out: &mut Shape) {
    let (d, f, right) = frame(r, r.lip);
    let (top, low) = r.fall();
    let drop = (top - low) as f64;
    let half = r.half(r.lip, false).max(if apart < 12.0 { 0.0 } else { apart as f32 * 0.22 });
    let time = ((drop + 0.15) / PULL).sqrt(); // (a little into the pool, where it fades)
    let speed = over_lip(drop);
    let (rows, wide) = if apart < 6.0 { ((drop * 1.1).max(8.0).min(26.0) as u32, 14u32) } else if apart < 12.0 { (8, 6) } else { (5, 2) };
    for sheet in 0..if apart < 12.0 { 2 } else { 1 } {
        let first = out.verts.len() as u32;
        for j in 0..rows + 1 {
            let t = time * j as f64 / rows as f64;
            let fell = PULL * t * t;
            for i in 0..wide + 1 {
                let x = i as f64 / wide as f64 * 2.0 - 1.0;
                // it hangs in folds, and the further out one leaves the lip the thinner it is
                let fold = noise(D3::new(x * half as f64 * 0.9, sheet as f64 * 5.0, top as f64), 15);
                let v = speed * (1.0 + 0.45 * fold + 0.30 * sheet as f64);
                let a = x * half as f64 * (1.0 + 0.10 * t) + 0.25 * t * noise(D3::new(x * 3.0, t * 1.5, top as f64), 16);
                let lift = if sheet == 1 { 0.05 } else { 0.0 };
                let p = (d + f * ((v * t - 0.05) / RADIUS) + right * (a / RADIUS)).unit() * (RADIUS + top as f64 - fell + LIFT + lift) - middle;
                let along = r.along + r.lip * r.long + t as f32 * FALLING + sheet as f32 * 137.0;
                out.verts.push(wet(p.small(), along, (x * half as f64) as f32, half, t as f32 / 4.0, FALLING, Kind::Curtain, if j == rows { 0.0 } else if sheet == 0 { 1.0 } else { 0.55 }));
            }
        }
        grid(out, first, rows, wide);
    }
    if apart > 12.0 {
        return;
    }
    // spray: soft pictures that always face the eye and rise one after the other
    let mut h = seed;
    let mut draw = || {
        h = next(h);
        part(h)
    };
    let many = (5.0 + drop * 0.5 + half as f64).min(20.0) as u32;
    for _ in 0..many {
        let a = (draw() * 2.0 - 1.0) * (half as f64 + 1.0);
        let b = speed * time + (draw() - 0.35) * (1.5 + 0.12 * drop);
        let size = mix(0.8, 1.6, draw()) * (1.0 + 0.10 * drop);
        let p = ((d + f * (b / RADIUS) + right * (a / RADIUS)).unit() * (RADIUS + low as f64 + 0.3 * size) - middle).small();
        let phase = draw() as f32;
        let s = out.verts.len() as u32;
        for (x, y) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            out.verts.push(wet(p, x * 1000.0, y * 30.0, size as f32, phase, 0.0, Kind::Spray, 1.0));
        }
        out.index.extend_from_slice(&[s, s + 1, s + 2, s, s + 2, s + 3]);
    }
}
