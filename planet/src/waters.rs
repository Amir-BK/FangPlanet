// The rivers and lakes of the planet, found as worldgen finds those of an island (basins.rs, islerivers.rs): the land is laid on a grid and flooded from the sea
// inward, so every cell learns the level at which water in it would spill and the way it would leave by; the rain is added up along those ways; where enough
// comes together a river runs, as wide as worldgen's `half_of` says, and a hollow that enough rain reaches is a lake. The heap and the widths are
// worldgen's own. The rest is written again for a ball: there the grid is a square map with towns, roads and airfields to keep dry, here it is the six
// faces of a cube, whose edges water has to cross.
//
// A river is a row of reaches, one to a cell: a bow from the middle of the way in to the middle of the way out. Where the land drops away under one, the water
// does not slide down it like a sheet on a roof: it runs on nearly level, falls over a lip, and goes on below in a gorge. rivers.rs makes the water's own mesh
// out of the reaches; here the land is cut for it.
//
// It is worked out once for a planet, in a fraction of a second, and only read after that.

use std::sync::mpsc::channel;

use fang::math;
use worldgen::islerivers::{half_of, Heap, TRIB_SOURCE};

use crate::d3::{mix, smooth, D3};
use crate::ground::{noise, Planet, Site, RADIUS};
use crate::patch::direction;

const N: usize = 256; // cells along an edge of the cube: 37 m
const CELLS: usize = 6 * N * N;
const GAME_UNIT: f64 = 0.03; // metres
const WETTER: f32 = 1.507 * 2.6; // a cell's area in worldgen's cells of 900 m2, and so many times its rain: the planet's lands are small
const CUT: f32 = 0.9; // a river lies so far under the land it runs through
const HOLDS: f32 = 2.5; // a hollow less deep than this is no lake
const REACH: f64 = 36.0; // so far beyond its edge a river shapes the land, metres
const NONE: u32 = u32::MAX;
const PIECES: usize = 6; // of a reach, for the land
const SEA_LEAST: usize = 400; // cells: less water than this at the sea's own height is no sea
const SWASH: f32 = 2.2; // metres a second: how fast a wave goes that runs up the beach
pub const WRAP: f32 = 512.0; // the way along a river is told from 0 to this, and starts again (river.frag `period`)
pub const COARSEST: f64 = 40.0; // corners further apart than this know nothing of rivers

// The river in one cell, or the last bit of one on its way into another water. Unit vectors, metres; `s` goes from 0 to 1.
#[derive(Clone, Copy)]
pub struct Reach {
    way: [D3; 3],
    high: [f32; 3],
    half: [f32; 2],
    pub along: f32, // where on its way down the river is at the start
    pub long: f32,
    pub lip: f32,  // the `s` at which it falls, or 2
    pub rises: bool, // starts here, out of the ground or a lake
    pub ends: f32, // it is gone this many metres before the end (0: it goes on)
    pub joins: bool, // ends in another river
    meets: [f32; 2], // another one comes in half way: how much of a half width it has, and from which side (1: the right)
}

const MEET: f32 = 0.5; // the `s` of that

impl Reach {
    fn new(way: [D3; 3], high: [f32; 3], half: [f32; 2], rises: bool, ends: f32) -> Reach {
        let mut r = Reach { way: way, high: high, half: half, along: 0.0, long: 0.0, lip: 2.0, rises: rises, ends: ends, joins: false, meets: [0.0; 2] };
        for k in 0..8 {
            r.long += ((r.at((k + 1) as f32 / 8.0) - r.at(k as f32 / 8.0)).length() * RADIUS) as f32;
        }
        let drop = high[0] - high[2];
        // (out of a lake it goes over a sill however little lower it runs on: till there it is as high as the lake)
        let leaves = rises && high[0] > high[1];
        if drop > 4.0 && drop > r.long * 0.14 || leaves && drop > 0.5 {
            r.lip = if leaves { 0.55 } else { (5.0 / r.long).min(0.3) }; // (out of a lake not before its shore)
        }
        r
    }

    pub fn at(&self, s: f32) -> D3 {
        let s = s as f64;
        (self.way[0] * ((1.0 - s) * (1.0 - s)) + self.way[1] * (2.0 * s * (1.0 - s)) + self.way[2] * (s * s)).unit()
    }

    // The way the water goes at s, along the ground.
    pub fn goes(&self, s: f32) -> D3 {
        let s = s as f64;
        let d = (self.way[1] - self.way[0]) * (1.0 - s) + (self.way[2] - self.way[1]) * s;
        let up = self.at(s as f32);
        (d - up * d.dot(up)).unit()
    }

    pub fn falls(&self) -> bool {
        self.lip < 1.0
    }

    // How high its water starts.
    pub fn high_at(&self) -> f64 {
        self.high[0] as f64
    }

    // How far it goes down where it does not fall.
    fn gentle(&self) -> f32 {
        (self.long * 0.045).min((self.high[0] - self.high[2]) * 0.3)
    }

    // And before the lip: nothing where it comes out of a lake, for till there it is the lake.
    fn before(&self) -> f32 {
        if self.rises { 0.0 } else { self.gentle() }
    }

    // The water at the lip, above and below.
    pub fn fall(&self) -> (f32, f32) {
        let g = self.gentle();
        (self.high[0] - self.before() * self.lip, self.high[2] + g * (1.0 - self.lip))
    }

    // The height of the water. `below` is asked at the lip itself.
    pub fn level(&self, s: f32, below: bool) -> f32 {
        if self.falls() {
            let g = self.gentle();
            if s < self.lip || s == self.lip && !below { self.high[0] - self.before() * s } else { self.high[2] + g * (1.0 - s) }
        } else {
            (1.0 - s) * (1.0 - s) * self.high[0] + 2.0 * s * (1.0 - s) * self.high[1] + s * s * self.high[2]
        }
    }

    // Half its width; under a fall lies a pool.
    pub fn half(&self, s: f32, below: bool) -> f32 {
        let w = self.half[0] + (self.half[1] - self.half[0]) * s;
        let from = (s - self.lip) * self.long;
        // (and where another river has come in it is wider for a while)
        let w = w + self.meets[0] * 0.45 * (smooth(0.15, MEET as f64, s as f64) * smooth(1.0, 0.65, s as f64)) as f32;
        if self.falls() && (from > 0.0 || from == 0.0 && below) { w * (1.0 + 0.7 * (-from / 5.0).exp()) + 0.6 * (-from / 5.0).exp() } else { w }
    }

    // How much the water foams, 0 to 1, where that of another river meets it, `across` metres from the middle: from that one's mouth the line between the two runs down
    // the stream and comes out into its middle.
    pub fn meeting(&self, s: f32, across: f32) -> f32 {
        if self.meets[0] <= 0.0 {
            return 0.0;
        }
        let (q, half) = ((s - MEET) * self.long, self.half(s, true));
        let on = self.meets[1] * half * (0.80 - 0.75 * smooth(-2.0, 16.0, q as f64) as f32);
        let off = (across - on) / (half * 0.30 + 0.3);
        (smooth(-4.0, 1.0, q as f64) * smooth(1.0, 0.75, s as f64)) as f32 * (-(q.max(0.0)) / 16.0).exp() * (-off * off).exp()
    }
}

// So far before the lip of a fall the land gives way: what the water falls over is a mesh of its own (rivers.rs `ledge`).
pub fn under(apart: f64) -> f64 {
    0.5 + 0.6 * apart
}

// How high the land beside a river may be, over its water, `b` metres from where its banks start.
fn bank(b: f64, steep: f64) -> f64 {
    b * steep + b * b * 0.018
}

// How deep a river of a half width is in its middle.
pub fn depth(half: f32) -> f32 {
    0.4 + 0.35 * half.min(6.0)
}

// A short straight part of a river: its ends (unit vectors), the height of the water there and half its width, metres.
#[derive(Clone, Copy)]
struct Piece {
    a: D3,
    b: D3,
    high: [f32; 2],
    half: [f32; 2],
    ends: i8,  // 1: it ends at a lip, -1: it starts under one
    side: f32, // how steep its banks are
    part: i8,  // of a river that falls: 1 what is above the lip, -1 what is below it
    lip: D3,   // where that is
    way: D3,   // and the way the water goes there
    top: f32,  // the water above it, or no end
}

pub struct Waters {
    reaches: Vec<Reach>,
    of: Vec<(u32, u32)>, // the cell of each, in the order of the cells
    sea: Vec<u8>,     // 1 in the sea or within two cells of it
    time: Vec<f32>,   // of the sea's cells and those beside them: how long a wave takes from there to the shore, seconds; below 0 on land
    open: Vec<f32>,   // how much water lies round a cell, 0 to 1: a bay is calmer than a coast
    lake: Vec<f32>,   // the level of the lake in or beside a cell, or NAN
    inside: Vec<u8>,  // 1 in a lake or beside it
    from: Vec<u32>,   // of `list`: where a cell's pieces start (one more at the end)
    list: Vec<u32>,
    pieces: Vec<Piece>,
    pub lakes: usize,
    pub rivers: f64, // metres of them, all together
}

fn unbend(a: f64) -> f64 {
    let mut u = math::atan2(a as f32, 1.0) as f64 * 1.2732395447;
    for _ in 0..2 {
        let s = u * u;
        let f = u * (0.7853981634 + s * (0.1614910 + s * 0.0531108366)) - a;
        u -= f / (0.7853981634 + s * (0.484473 + s * 0.265554183));
    }
    u
}

// Where a direction lies on the cube: the face, and u and v from 0 to `many`, the cells along an edge.
pub fn spot_of(d: D3, many: usize) -> (usize, f64, f64) {
    let (x, y, z) = (d.x.abs(), d.y.abs(), d.z.abs());
    let (face, a, b) = if x >= y && x >= z {
        if d.x > 0.0 { (0, -d.z / x, d.y / x) } else { (1, d.z / x, d.y / x) }
    } else if y >= z {
        if d.y > 0.0 { (2, d.x / y, -d.z / y) } else { (3, d.x / y, d.z / y) }
    } else if d.z > 0.0 {
        (4, d.x / z, d.y / z)
    } else {
        (5, -d.x / z, d.y / z)
    };
    let n = many as f64;
    let on = |v: f64| ((unbend(v) + 1.0) * 0.5 * n).max(0.0).min(n - 1.0e-6);
    (face, on(a), on(b))
}

pub fn middle_of(c: usize, dx: i32, dy: i32, many: usize) -> D3 {
    let (f, y, x) = (c / (many * many), (c / many) % many, c % many);
    let n = many as f64;
    direction(f as u32, (x as f64 + 0.5 + dx as f64) / n * 2.0 - 1.0, (y as f64 + 0.5 + dy as f64) / n * 2.0 - 1.0)
}

pub fn beside_of(c: usize, dx: i32, dy: i32, many: usize) -> usize {
    let (y, x) = ((c / many) % many, c % many);
    let (p, q) = (x as i32 + dx, y as i32 + dy);
    if p >= 0 && q >= 0 && p < many as i32 && q < many as i32 {
        return (c as i32 + dy * many as i32 + dx) as usize;
    }
    let (f, u, v) = spot_of(middle_of(c, dx, dy, many), many); // over an edge of the cube
    f * many * many + v as usize * many + u as usize
}

fn spot(d: D3) -> (usize, f64, f64) {
    spot_of(d, N)
}

fn cell(d: D3) -> usize {
    let (f, u, v) = spot(d);
    f * N * N + v as usize * N + u as usize
}

fn middle(c: usize, dx: i32, dy: i32) -> D3 {
    middle_of(c, dx, dy, N)
}

fn beside(c: usize, dx: i32, dy: i32) -> usize {
    beside_of(c, dx, dy, N)
}

pub const ROUND: [(i32, i32); 8] = [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1)];

// What waters.rs makes of a place.
pub struct Laid {
    pub height: f64, // the ground there
    pub over: f64,   // how high that lies over the nearest water (below 0: under it)
    pub stream: f64, // how far beyond the edge of a river (below 0: in it; 1000: none near)
    pub still: f64,  // the level of the sea or the lake that reaches here, or DRY
    pub lake: bool,  // and which of the two
}
pub const DRY: f64 = -1.0e6;

// What a wave meets at a place of the sea.
pub struct Shore {
    pub time: f64, // seconds to the shore, below 0 on the beach
    pub away: D3,  // from the shore out to sea, along the ground; its length says how sure that is, 0 to 1
    pub open: f64, // 0 a pond, 1 the open sea
}

// Ground below the sea's own height that the sea does not reach is a pan: nearly level, a little above it.
fn pan(h: f64) -> f64 {
    if h < 0.5 { 0.3 + 0.2 * math::exp2(((h - 0.5) * 0.36) as f32) as f64 } else { h }
}

// The cells round each of `some`, added to it, so many times.
fn grown(some: &[u8], times: usize) -> Vec<u8> {
    let mut all = some.to_vec();
    for _ in 0..times {
        let before = all.clone();
        for c in 0..CELLS {
            if before[c] == 1 {
                for (dx, dy) in ROUND {
                    all[beside(c, dx, dy)] = 1;
                }
            }
        }
    }
    all
}

// How long a wave takes to the shore from every cell of the sea: a flood from the shore out, at the speed that the depth allows.
fn times(land: &[f32], sea: &[u8]) -> Vec<f32> {
    let wide = (RADIUS * 1.5708 / N as f64) as f32;
    let wet = |c: usize| land[c] < 0.0 && sea[c] == 1;
    let pace = |c: usize| (9.81 * (-land[c]).max(0.5).min(14.0)).sqrt();
    let far = |dx: i32, dy: i32| if dx != 0 && dy != 0 { 1.4142 * wide } else { wide };
    let mut time = vec![f32::MAX; CELLS];
    let mut open = Heap { v: Vec::new() };
    for c in 0..CELLS {
        if wet(c) {
            for (dx, dy) in ROUND {
                let n = beside(c, dx, dy);
                if !wet(n) {
                    // the shore lies somewhere between the two
                    let t = far(dx, dy) * (-land[c] / (land[n].max(0.1) - land[c])).max(0.05).min(1.0) / pace(c);
                    time[c] = time[c].min(t);
                }
            }
            if time[c] < f32::MAX {
                open.push(time[c], c as u32);
            }
        }
    }
    while let Some((t, c)) = open.pop() {
        let c = c as usize;
        if t > time[c] {
            continue;
        }
        for (dx, dy) in ROUND {
            let n = beside(c, dx, dy);
            let to = t + far(dx, dy) * 2.0 / (pace(c) + pace(n));
            if wet(n) && to < time[n] {
                time[n] = to;
                open.push(to, n as u32);
            }
        }
    }
    // on land it goes on, below 0
    let mut out: Vec<f32> = time.iter().map(|t| if *t < f32::MAX { t.min(250.0) } else { -60.0 }).collect();
    for c in 0..CELLS {
        if !wet(c) {
            for (dx, dy) in ROUND {
                let n = beside(c, dx, dy);
                if wet(n) {
                    let on = far(dx, dy) * (land[c].max(0.1) / (land[c].max(0.1) - land[n])).max(0.05).min(1.0);
                    out[c] = out[c].max(-on / SWASH);
                }
            }
        }
    }
    // (the ring after that: only so that the beach does not feel an edge there)
    let before = out.clone();
    for c in 0..CELLS {
        if before[c] <= -60.0 {
            for (dx, dy) in ROUND {
                let n = beside(c, dx, dy);
                if before[n] > -60.0 {
                    out[c] = out[c].max(before[n] - wide / SWASH);
                }
            }
        }
    }
    out
}

// How much water there is round each cell.
fn openness(water: &[bool]) -> Vec<f32> {
    let mut all: Vec<f32> = water.iter().map(|w| if *w { 1.0 } else { 0.0 }).collect();
    for _ in 0..14 {
        let b = all.clone();
        for c in 0..CELLS {
            all[c] = (b[c] + b[beside(c, 1, 0)] + b[beside(c, -1, 0)] + b[beside(c, 0, 1)] + b[beside(c, 0, -1)]) * 0.2;
        }
    }
    all
}

impl Waters {
    // `planet` has no waters yet.
    pub fn find(planet: &Planet) -> Waters {
        // the land, by all the threads there are
        let hands = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).max(1).min(16);
        let (done, got) = channel::<(usize, Vec<(f32, f32)>)>();
        for t in 0..hands {
            let (done, planet) = (done.clone(), *planet);
            std::thread::spawn(move || {
                let mut row = t;
                while row < 6 * N {
                    let line = (0..N).map(|x| { let s = planet.bare(middle(row * N + x, 0, 0)); (s.height as f32, s.dry as f32) }).collect();
                    if done.send((row, line)).is_err() {
                        return;
                    }
                    row += hands;
                }
            });
        }
        drop(done);
        let mut land = vec![0.0f32; CELLS];
        let mut rain = vec![0.0f32; CELLS];
        while let Ok((row, line)) = got.recv() {
            for x in 0..N {
                land[row * N + x] = line[x].0;
                rain[row * N + x] = WETTER * (1.0 - 0.93 * line[x].1);
            }
        }
        // the sea: what lies below its height in one large piece, and a little round that for its inlets. Other hollows are pans, or lakes if the rain fills them.
        let mut sea = vec![0u8; CELLS];
        let mut seen = vec![false; CELLS];
        for first in 0..CELLS {
            if seen[first] || land[first] >= 0.0 {
                continue;
            }
            let mut all = vec![first as u32];
            seen[first] = true;
            let mut i = 0;
            while i < all.len() {
                let c = all[i] as usize;
                i += 1;
                for (dx, dy) in ROUND {
                    let n = beside(c, dx, dy);
                    if !seen[n] && land[n] < 0.0 {
                        seen[n] = true;
                        all.push(n as u32);
                    }
                }
            }
            if all.len() >= SEA_LEAST {
                for c in all {
                    sea[c as usize] = 1;
                }
            }
        }
        // what lies so low beside it is the sea's as well, as a whole: with only a part of it the water would end along the border of a cell
        let mut wide = grown(&sea, 2);
        loop {
            let mut next: Vec<u32> = (0..CELLS as u32).filter(|c| sea[*c as usize] == 0 && wide[*c as usize] == 1 && land[*c as usize] < 0.5).collect();
            if next.is_empty() {
                break;
            }
            while let Some(c) = next.pop() {
                if sea[c as usize] == 0 && land[c as usize] < 0.5 {
                    sea[c as usize] = 1;
                    for (dx, dy) in ROUND {
                        next.push(beside(c as usize, dx, dy) as u32);
                    }
                }
            }
            wide = grown(&sea, 2);
        }
        let sea = wide;
        for c in 0..CELLS {
            if sea[c] == 0 {
                land[c] = pan(land[c] as f64) as f32;
            }
        }
        let time = times(&land, &sea);
        // the flood, from the sea up
        let mut level = land.clone();
        let mut to = vec![NONE; CELLS];
        let mut known = vec![false; CELLS];
        let mut open = Heap { v: Vec::new() };
        for c in 0..CELLS {
            if land[c] < 0.0 {
                known[c] = true;
                level[c] = 0.0;
                open.push(0.0, c as u32);
            }
        }
        let mut order: Vec<u32> = Vec::with_capacity(CELLS);
        while let Some((p, c)) = open.pop() {
            order.push(c);
            for (dx, dy) in ROUND {
                let n = beside(c as usize, dx, dy);
                if !known[n] {
                    known[n] = true;
                    to[n] = c;
                    level[n] = land[n].max(p + 1.0e-4);
                    open.push(level[n], n as u32);
                }
            }
        }
        // in the desert a hollow holds nothing and lets nothing through: what comes there is gone into the sand
        let arid: Vec<bool> = rain.iter().map(|r| *r < WETTER * 0.5).collect();
        let sinks = |c: usize| arid[c] && level[c] - land[c] > 1.0;
        let gift = rain.clone();
        // the rain, down again; and of the ways into a cell the one that brings the most
        let mut main = vec![NONE; CELLS];
        for &c in order.iter().rev() {
            let t = to[c as usize];
            if t != NONE && !sinks(c as usize) {
                rain[t as usize] += rain[c as usize];
                let m = main[t as usize];
                if m == NONE || rain[m as usize] < rain[c as usize] {
                    main[t as usize] = c;
                }
            }
        }
        // the lakes: hollows that touch each other, with the level of the lowest place they spill over
        let enough = TRIB_SOURCE as f32;
        let mut water = vec![f32::NAN; CELLS]; // the lake's level
        let mut lakes = 0;
        let mut dried = vec![false; CELLS]; // in a hollow that holds no water
        for c in 0..CELLS {
            dried[c] = sinks(c);
        }
        let mut seen = vec![false; CELLS];
        for first in 0..CELLS {
            if seen[first] || arid[first] || level[first] - land[first] < 0.3 || land[first] < 0.0 {
                continue;
            }
            let mut all = vec![first as u32];
            seen[first] = true;
            let (mut i, mut low, mut deep, mut most) = (0, f32::MAX, 0.0f32, 0.0f32);
            while i < all.len() {
                let c = all[i] as usize;
                i += 1;
                low = low.min(level[c]);
                deep = deep.max(level[c] - land[c]);
                most = most.max(rain[c]);
                for (dx, dy) in ROUND {
                    let n = beside(c, dx, dy);
                    if !seen[n] && level[n] - land[n] >= 0.3 && land[n] >= 0.0 && (level[n] - level[c]).abs() < 0.2 {
                        seen[n] = true;
                        all.push(n as u32);
                    }
                }
            }
            // (one that reaches far into the desert has dried up)
            let sand = all.iter().filter(|c| arid[**c as usize]).count();
            if sand * 6 < all.len() && deep >= HOLDS && most >= enough * 0.8 && all.len() >= 3 {
                lakes += 1;
                for &c in all.iter() {
                    if !arid[c as usize] { water[c as usize] = low - 0.5; }
                }
            } else if deep >= HOLDS {
                for &c in all.iter() {
                    dried[c as usize] = level[c as usize] - land[c as usize] > 1.0;
                }
            }
        }
        // what runs into such a hollow stays there: no river leaves it, and none crosses it on a dam as high as its rim
        let mut left = gift;
        for &c in order.iter().rev() {
            let (c, t) = (c as usize, to[c as usize]);
            if t != NONE && !dried[c] {
                left[t as usize] += left[c];
            }
        }
        let rain = left;
        // the rivers' water, from the mouth up: never lower than what they run into
        let mut high = vec![0.0f32; CELLS];
        for &c in order.iter() {
            let c = c as usize;
            high[c] = if !water[c].is_nan() { water[c] } else if to[c] == NONE { 0.0 } else if dried[c] { land[c] + 0.2 } else { (level[c] - CUT).max(high[to[c] as usize]) };
        }
        // their course: the cells' middles moved about, so that nothing follows the grid
        let moved = |c: usize| {
            let d = middle(c, 0, 0);
            let (e, n) = d.ground();
            let k = 24.0 / RADIUS;
            (d + e * (k * noise(d * 95.0, planet.seed ^ 0x51)) + n * (k * noise(d * 95.0, planet.seed ^ 0x52))).unit()
        };
        // and no sharp corners: each lies partly between the one above and the one below
        let bend = |c: usize| {
            let (u, t) = (main[c], to[c]);
            let b = moved(c);
            (b * 2.0 + if u == NONE { b } else { moved(u as usize) } + if t == NONE { b } else { moved(t as usize) }).unit()
        };
        let runs = |c: usize| to[c] != NONE && rain[c] >= enough && water[c].is_nan() && !dried[c];
        let half = |c: usize| (half_of(rain[c] as u32) * GAME_UNIT) as f32;
        // the way along each river, from its source
        let mut reaches: Vec<Reach> = Vec::new();
        let mut of: Vec<(u32, u32)> = Vec::new();
        let mut mine = vec![NONE; CELLS];
        let mut rivers = 0.0;
        for &c in order.iter().rev() {
            let c = c as usize;
            if !runs(c) {
                continue;
            }
            let t = to[c] as usize;
            let here = bend(c);
            let u = main[c];
            let source = u == NONE || !runs(u as usize);
            let spring = source && !(u != NONE && !water[u as usize].is_nan());
            let start = if spring { here } else if source { bend(u as usize) } else { (here + bend(u as usize)).unit() }; // (out of a lake: from well within it)
            let end = (here + bend(t)).unit();
            let (hs, he) = (if spring { high[c] } else if source { high[u as usize] } else { 0.5 * (high[c] + high[u as usize]) }, 0.5 * (high[c] + high[t]));
            let (ws, we) = (if source { half(c) * if spring { 0.4 } else { 1.0 } } else { 0.5 * (half(c) + half(u as usize).min(half(c))) }, if runs(t) { 0.5 * (half(c) + half(t).min(half(c) * 1.6)) } else { half(c) });
            let mut r = Reach::new([start, (here + (start + end).unit() * if spring { 1.0 } else { 0.0 }).unit(), end], [hs, high[c], he], [ws, we], source, 0.0);
            if !source && mine[u as usize] != NONE {
                let b = &reaches[mine[u as usize] as usize];
                r.along = (b.along + b.long) % WRAP;
            }
            rivers += r.long as f64;
            mine[c] = reaches.len() as u32;
            of.push((c as u32, reaches.len() as u32));
            reaches.push(r);
        }
        // where one joins another, or a lake or the sea, it goes on to the middle of that
        for i in 0..of.len() {
            let c = of[i].0 as usize;
            let t = to[c] as usize;
            if main[t] == c as u32 && runs(t) {
                continue;
            }
            let b = reaches[mine[c] as usize];
            let joins = runs(t);
            let (into, high, gone) = if joins {
                let m = &reaches[mine[t] as usize];
                (m.at(MEET), m.level(MEET, true), m.half(MEET, true) * 0.35)
            } else {
                // (a cell's middle may still lie on the shore)
                let on = if to[t] != NONE { to[t] as usize } else { t };
                (bend(if high[on] == high[t] { on } else { t }), high[t], 0.5)
            };
            let from = b.at(1.0);
            let mut by = (from + into).unit();
            let mut wide = b.half[1];
            if joins {
                // it swings round into the other's course, and widens towards its mouth
                let m = &mut reaches[mine[t] as usize];
                let far = (into - from).length();
                by = (by * 2.0 + (from + b.goes(1.0) * (far * 0.5)).unit() + (into - m.goes(MEET) * (far * 0.45)).unit()).unit();
                wide = (wide * 1.6).min(m.half[0].max(wide));
                if b.half[1] > m.meets[0] {
                    m.meets = [b.half[1], if (from - into).dot(m.goes(MEET).cross(into)) > 0.0 { 1.0 } else { -1.0 }];
                }
            }
            let mut r = Reach::new([from, by, into], [b.high[2], if joins { b.high[2] * 0.35 + high * 0.65 } else { 0.5 * (b.high[2] + high) }, high], [b.half[1], wide], false, gone);
            r.joins = joins;
            if joins && !r.falls() && b.high[2] - high > 2.0 && b.high[2] - high > r.long * 0.10 {
                r.lip = 0.4; // (out of its own valley it falls into the deeper one)
            }
            r.along = (b.along + b.long) % WRAP;
            of.push((c as u32, reaches.len() as u32));
            reaches.push(r);
        }
        of.sort();
        // straight pieces of them, which cut the land
        let mut pieces: Vec<Piece> = Vec::new();
        for r in reaches.iter() {
            let first = if r.falls() { 1 } else { 0 };
            for k in 0..PIECES {
                let (p, q) = if first == 0 {
                    (k as f32 / PIECES as f32, (k + 1) as f32 / PIECES as f32)
                } else if k == 0 {
                    (0.0, r.lip)
                } else {
                    let n = (PIECES - 1) as f32;
                    (r.lip + (1.0 - r.lip) * (k - 1) as f32 / n, r.lip + (1.0 - r.lip) * k as f32 / n)
                };
                let ends = if first == 1 && k == 0 { 1 } else if first == 1 && k == 1 { -1 } else { 0 };
                pieces.push(Piece { a: r.at(p), b: r.at(q), high: [r.level(p, true), r.level(q, false)], half: [r.half(p, true), r.half(q, false)], ends: ends, side: if first == 1 && k > 0 { 1.3 } else { 0.5 }, part: if first == 0 { 0 } else if k == 0 { 1 } else { -1 }, lip: r.at(r.lip.min(1.0)), way: r.goes(r.lip.min(1.0)), top: if first == 1 && k > 0 { r.fall().0 } else { 1.0e6 } });
            }
        }
        // which pieces matter in which cell
        let mut put: Vec<(u32, u32)> = Vec::new();
        for (i, p) in pieces.iter().enumerate() {
            let c = cell((p.a + p.b).unit());
            put.push((c as u32, i as u32));
            for (dx, dy) in ROUND {
                put.push((beside(c, dx, dy) as u32, i as u32));
            }
        }
        put.sort();
        put.dedup();
        let mut from = vec![0u32; CELLS + 1];
        for p in put.iter() {
            from[p.0 as usize + 1] += 1;
        }
        for c in 0..CELLS {
            from[c + 1] += from[c];
        }
        // a lake reaches into the cells beside its own
        let mut lake = water.clone();
        let mut inside = vec![0u8; CELLS];
        for c in 0..CELLS {
            if !water[c].is_nan() {
                inside[c] = 1;
                for (dx, dy) in ROUND {
                    let n = beside(c, dx, dy);
                    if water[n].is_nan() {
                        inside[n] = 1;
                        lake[n] = if lake[n].is_nan() { water[c] } else { lake[n].min(water[c]) };
                    }
                }
            }
        }
        let wet: Vec<bool> = (0..CELLS).map(|c| !water[c].is_nan() || sea[c] == 1 && land[c] < 0.0).collect();
        let open = openness(&wet);
        Waters { reaches: reaches, of: of, sea: sea, time: time, open: open, lake: lake, inside: inside, from: from, list: put.iter().map(|p| p.1).collect(), pieces: pieces, lakes: lakes, rivers: rivers }
    }

    // The reaches of a cell: its column and row on a face.
    pub fn reaches(&self, face: u32, x: u32, y: u32) -> impl Iterator<Item = &Reach> + '_ {
        let c = (face as usize * N * N + y as usize * N + x as usize) as u32;
        let first = self.of.partition_point(|o| o.0 < c);
        self.of[first..].iter().take_while(move |o| o.0 == c).map(move |o| &self.reaches[o.1 as usize])
    }

    // What a wave meets at a place of the sea or its beach.
    pub fn shore(&self, d: D3) -> Shore {
        let (e, n) = d.ground();
        let k = 9.0 / RADIUS;
        let (t, open) = self.timed(d);
        let g = (e * (self.timed(d + e * k).0 - self.timed(d - e * k).0) + n * (self.timed(d + n * k).0 - self.timed(d - n * k).0)) * (1.0 / 18.0);
        // (a wave does less than a metre a second nowhere)
        let steep = g.length();
        Shore { time: t, away: g * (1.0 / steep.max(0.02)), open: open }
    }

    // The time to the shore and how open the water is, smooth over the cells (a quadratic spline through them).
    fn timed(&self, d: D3) -> (f64, f64) {
        let (face, u, v) = spot(d);
        let c = face * N * N + v as usize * N + u as usize;
        let w = |t: f64| [0.5 * (1.0 - t) * (1.0 - t), 0.5 + t * (1.0 - t), 0.5 * t * t];
        let (a, b) = (w(u.fract()), w(v.fract()));
        let (mut t, mut o) = (0.0, 0.0);
        for j in 0..3 {
            for i in 0..3 {
                let n = if i == 1 && j == 1 { c } else { beside(c, i as i32 - 1, j as i32 - 1) };
                t += a[i] * b[j] * self.time[n] as f64;
                o += a[i] * b[j] * self.open[n] as f64;
            }
        }
        (t, o)
    }

    // What the water makes of the land at a place whose height is `h`. `apart`: how far the corners stand from each other for which one asks; a river's bed is so
    // much wider, or the land between two of them would lie over the water.
    pub fn shape(&self, d: D3, h: f64, apart: f64) -> Laid {
        let (face, u, v) = spot(d);
        let c = face * N * N + v as usize * N + u as usize;
        let mut h = h;
        // the lake: how much of what lies round is in it
        let (dx, dy) = (if u.fract() < 0.5 { -1 } else { 1 }, if v.fract() < 0.5 { -1 } else { 1 });
        let (tx, ty) = ((u.fract() - 0.5).abs(), (v.fract() - 0.5).abs());
        let four = [(c, (1.0 - tx) * (1.0 - ty)), (beside(c, dx, 0), tx * (1.0 - ty)), (beside(c, 0, dy), (1.0 - tx) * ty), (beside(c, dx, dy), tx * ty)];
        let (mut share, mut level, mut coast) = (0.0, f64::MAX, 0.0);
        for (n, w) in four {
            coast += w * self.sea[n] as f64;
            if self.inside[n] == 1 {
                share += w;
                level = level.min(self.lake[n] as f64);
            }
        }
        if coast < 1.0 {
            h = mix(pan(h), h, smooth(0.0, 0.5, coast));
        }
        let mut over = h + 4.0 * (1.0 - coast) * smooth(0.0, 1.0, h); // (low ground far from the sea is no beach)
        // (that bank is whole at this share: what lies lower outside of it is no part of the lake)
        let (still, lake) = if share > 0.35 { (level, true) } else if coast > 0.0 { (0.0, false) } else { (DRY, false) };
        if share > 0.0 {
            // a gap in the rim that the grid has not seen is closed by a bank
            if h < level + 0.6 {
                h += (level + 0.6 - h) * (smooth(0.0, 0.35, share) * (1.0 - smooth(0.5, 0.85, share)));
            }
            over = if share > 0.35 || h > level { mix(over, h - level, smooth(0.0, 0.30, share)) } else { over.max(1.0) };
        }
        if apart > COARSEST || self.from[c] == self.from[c + 1] {
            return Laid { height: h, over: over, stream: 1000.0, still: still, lake: lake };
        }
        // the river: the nearest piece of it. Cliffs and the feet of banks wander, the water's own edge does not.
        let under = under(apart);
        let near = |d: D3| {
            let mut lip = f64::MAX; // how far up or down the river the next one is
            let mut best: Option<(f64, f64, f64, f64, f64, f64)> = None; // metres beyond its edge, from its middle, half its width, the water's height, its banks
            for i in self.from[c]..self.from[c + 1] {
                let p = &self.pieces[self.list[i as usize] as usize];
                let (ab, ad) = (p.b - p.a, d - p.a);
                if p.part != 0 {
                    // the land steps down along one line right across, and what is on its one side has nothing to say on the other
                    let past = (d - p.lip).dot(p.way) * RADIUS + under;
                    lip = lip.min(past.abs());
                    if past * p.part as f64 > 0.0 && past.abs() < 40.0 {
                        continue;
                    }
                }
                let t = ad.dot(ab) / ab.dot(ab).max(1.0e-18);
                let more = under / (ab.length() * RADIUS).max(0.1);
                let (low, top) = (if p.ends < 0 { -more } else { 0.0 }, if p.ends > 0 { (1.0 - more).max(0.0) } else { 1.0 });
                let t = t.max(low).min(top);
                let far = (ad - ab * t).length() * RADIUS;
                let t = t.max(0.0);
                let half = mix(p.half[0] as f64, p.half[1] as f64, t);
                if best.map(|b| far - half < b.0).unwrap_or(true) {
                    best = Some((far - half, far, half, mix(p.high[0] as f64, p.high[1] as f64, t), p.side as f64, p.top as f64));
                }
            }
            (best, lip)
        };
        let (mut best, lip) = near(d);
        if let Some(b) = best {
            if b.0 > 2.0 && b.0 < REACH {
                let (e, n) = d.ground();
                // (not high up in the wall of a gorge, where a step aside is ten metres up: it would stand in teeth)
                let k = 3.0 * smooth(2.0, 9.0, b.0) * smooth(22.0, 11.0, b.0) * smooth(1.5, 9.0, lip) / RADIUS; // (nor by a lip: rivers.rs puts its rock where the land steps down)
                best = near(d + e * (k * noise(d * 700.0, 0x53)) + n * (k * noise(d * 700.0, 0x54))).0;
            }
        }
        if let Some((beyond, far, half, high, steep, top)) = best {
            // where a river leaves a lake by a fall, or runs by below it, a sill of rock holds the lake back: outside of that there is none of it
            let below = share > 0.0 && high < level - 1.0;
            let (mut still, mut lake) = (still, lake);
            if below {
                let b = (beyond - 1.2f64.max(0.75 * apart)).max(0.0);
                let rises = if beyond < REACH { (high + bank(b, steep)).min(top + bank(b, 0.5)) - level } else { 1000.0 }; // the gorge's side, over the lake
                h = h.max(mix(h.min(level + 0.8), level + 0.8, smooth(22.0, 8.0, rises) * smooth(0.10, 0.35, share)));
                if rises < 0.4 {
                    still = DRY;
                    lake = false;
                }
            }
            if over < 0.0 && share > 0.5 && !below {
                return Laid { height: h, over: over, stream: 1000.0, still: still, lake: lake }; // it has come to its lake
            }
            let wider = 1.2f64.max(0.75 * apart);
            let sunk = if still > DRY { smooth(-0.2, -1.6, h - still) } else { 0.0 }; // (no banks out in the sea)
            if beyond < 0.0 {
                let x = far / half;
                h = high - 0.15 - (depth(half as f32) as f64 - 0.15) * (1.0 - x * x).max(0.0).sqrt();
            } else if beyond < REACH {
                // (where it is still its lake the bank rises evenly through the water's line, which so runs straight across the triangles; a river's own water needs the shelf)
                let calm = still > DRY && (high - still).abs() < 0.3;
                let b = (beyond - if calm { wider + 1.3 } else { wider }).max(0.0);
                let first = -0.15 + 0.4 * if calm { (beyond / (wider + 1.3)).min(1.0) } else { smooth(0.0, 1.5, b) };
                let side = first + (high + bank(b, steep)).min(top + bank(b, 0.5)); // (nowhere higher than beside the river above the fall)
                let bank = high + first - (b - 2.0).max(0.0) * 0.3;
                // (to the end of its reach it has gone over into the land, however high that is: no wall is left standing there)
                h = mix(h.min(side), h, smooth(16.0, REACH, beyond)).max(bank - 60.0 * sunk);
            }
            over = over.min(mix(h - high, h.max(0.01), smooth(8.0, REACH, beyond)));
            return Laid { height: h, over: over, stream: beyond, still: still, lake: lake };
        }
        Laid { height: h, over: over, stream: 1000.0, still: still, lake: lake }
    }
}

impl Waters {
    // That every river arrives: each part of one goes on in another at the same height, or ends in water that stands as high. Gives how many parts there are and how
    // many end on dry land or at a step of more than half a metre.
    pub fn arrive(&self, planet: &Planet) -> (usize, usize) {
        let key = |d: D3| ((d.x * RADIUS * 4.0).round() as i64, (d.y * RADIUS * 4.0).round() as i64, (d.z * RADIUS * 4.0).round() as i64);
        let mut starts: Vec<((i64, i64, i64), f32)> = self.reaches.iter().map(|r| (key(r.at(0.0)), r.level(0.0, false))).collect();
        starts.sort_by(|a, b| a.0.cmp(&b.0));
        let mut lost = 0;
        for r in self.reaches.iter() {
            let high = r.level(1.0, true);
            let ok = if r.ends == 0.0 {
                let (x, y, z) = key(r.at(1.0));
                let mut found = false;
                for dx in -1..2 {
                    for dy in -1..2 {
                        for dz in -1..2 {
                            let k = (x + dx, y + dy, z + dz);
                            let first = starts.partition_point(|s| s.0 < k);
                            found |= starts[first..].iter().take_while(|s| s.0 == k).any(|s| (s.1 - high).abs() < 0.5);
                        }
                    }
                }
                found
            } else {
                let s = planet.site(r.at((1.0 - r.ends / r.long.max(0.1)).max(0.0)));
                s.over < 0.0 && (s.height < high as f64 + 0.1) && (s.still <= s.height || (s.still - high as f64).abs() < 0.5)
            };
            if !ok {
                lost += 1;
            }
        }
        (self.reaches.len(), lost)
    }

    // That no lake hangs in the air: round the highest `many` falls, how many places were looked at on lakes, and where the water, over a metre deep, just ends.
    pub fn spills(&self, planet: &Planet, many: usize) -> (usize, Vec<(D3, f64, f64)>) {
        let (mut seen, mut bad) = (0, Vec::new());
        for (d, f, _, _) in self.sights(false).into_iter().take(many) {
            let right = f.cross(d);
            let line = |j: i32| -> Vec<(D3, Site)> { (-24..25).map(|i| { let p = (d + f * (j as f64 * 2.0 / RADIUS) + right * (i as f64 * 2.0 / RADIUS)).unit(); (p, planet.site_for(p, 1.15)) }).collect() };
            let mut before = line(-25);
            for j in -24..25 {
                let now = line(j);
                for i in 1..now.len() {
                    for (a, b) in [(&now[i], &now[i - 1]), (&now[i], &before[i])] {
                        for (a, b) in [(a, b), (b, a)] {
                            if a.1.lake && a.1.still - a.1.height > 1.0 {
                                seen += 1;
                                if b.1.still <= DRY && b.1.height < a.1.still {
                                    bad.push((a.0, a.1.still - a.1.height, a.1.stream));
                                }
                            }
                        }
                    }
                }
                before = now;
            }
        }
        (seen, bad)
    }

    // A place in the middle of a wide river, on low land where `mark` is best, and the way the water runs there.
    pub fn view<F: Fn(D3) -> f64>(&self, mark: F) -> Option<(D3, D3)> {
        let mut found: Option<(f64, D3, D3)> = None;
        for p in self.pieces.iter().filter(|p| p.half[0] > 2.2 && p.high[0] > 4.0) {
            let d = p.a.unit();
            let m = p.half[0].min(7.0) as f64 * mark(d);
            if found.map(|f| m > f.0).unwrap_or(true) {
                found = Some((m, d, (p.b - p.a).unit()));
            }
        }
        found.map(|f| (f.1, f.2))
    }

    // The best waterfall by `mark`: its lip, the way the water goes there, and the heights above and below.
    pub fn fall<F: Fn(D3, f64) -> f64>(&self, mark: F) -> Option<(D3, D3, f64, f64)> {
        let mut found: Option<(f64, D3, D3, f64, f64)> = None;
        for r in self.reaches.iter().filter(|r| r.falls()) {
            let (top, low) = r.fall();
            let d = r.at(r.lip);
            let m = r.half(r.lip, false) as f64 * mark(d, (top - low) as f64);
            if found.map(|f| m > f.0).unwrap_or(true) {
                found = Some((m, d, r.goes(r.lip), top as f64, low as f64));
            }
        }
        found.map(|f| (f.1, f.2, f.3, f.4))
    }

    // The falls, or the places where two rivers meet, the highest or widest first: where, the way the water goes there, its height, and how high or wide.
    pub fn sights(&self, meetings: bool) -> Vec<(D3, D3, f64, f64)> {
        let mut all: Vec<(D3, D3, f64, f64)> = self.reaches.iter().filter(|r| if meetings { r.meets[0] > 0.0 } else { r.falls() }).map(|r| {
            let s = if meetings { MEET } else { r.lip };
            (r.at(s), r.goes(s), r.level(s, false) as f64, if meetings { r.meets[0] } else { r.fall().0 - r.fall().1 } as f64)
        }).collect();
        all.sort_by(|a, b| b.3.partial_cmp(&a.3).unwrap_or(std::cmp::Ordering::Equal));
        all
    }

    // Where rivers come out into a lake or the sea, the widest first; told as `sights` are.
    pub fn mouths(&self) -> Vec<(D3, D3, f64, f64)> {
        let mut all: Vec<(D3, D3, f64, f64)> = self.reaches.iter().filter(|r| r.ends > 0.0 && !r.joins).map(|r| (r.at(0.5), r.goes(0.5), r.level(1.0, false) as f64, 2.0 * r.half(1.0, true) as f64)).collect();
        all.sort_by(|a, b| b.3.partial_cmp(&a.3).unwrap_or(std::cmp::Ordering::Equal));
        all
    }

    pub fn falls(&self) -> usize {
        self.reaches.iter().filter(|r| r.falls()).count()
    }
}
