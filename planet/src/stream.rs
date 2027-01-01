// Which squares of the planet exist and are drawn. Near the eye they are fine, far away coarse; behind the horizon nothing is made finer. Threads make them;
// a square stays on the screen until all four of its quarters are there, and then gives way to them within a moment, dot by dot, so nothing pops.

use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

use fang::math;
use fangvk::gpu::{Gpu, MeshId};

use crate::d3::D3;
use crate::fields::Sward;
use crate::globe::Globe;
use crate::patch::{self, Key, Patch, DEEPEST};
use crate::rocks::Rock;
use crate::woods::{Plant, Tree};

const NONE: usize = usize::MAX;
const TURN: f32 = 0.45; // seconds in which a square gives way to its quarters
const KEEP: f32 = 6.0; // seconds for which quarters that are not wanted any more are kept: one often comes back
const A_FRAME: usize = 10; // squares that go to the card in one frame

struct Node {
    key: Key,
    middle: D3,
    reach: f64,
    top: f64,
    ready: bool,
    asked: bool,
    ground: MeshId,
    things: Option<MeshId>,
    shades: Option<MeshId>,
    water: Option<MeshId>,
    sea: Option<MeshId>,
    trees: Vec<Tree>,
    plants: Vec<Plant>,
    swards: Vec<Sward>,
    rocks: Vec<Rock>,
    kids: usize, // the first of four that follow each other, or NONE
    open: f32,   // 0 the square itself is drawn, 1 its quarters are
    idle: f32,   // for how long the quarters have not been wanted
}

// A mesh to draw: where it lies from the eye, the part of the dots it covers, and its level.
#[derive(Clone, Copy)]
pub struct Draw {
    pub ground: MeshId,
    pub things: Option<MeshId>,
    pub shades: Option<MeshId>,
    pub water: Option<MeshId>,
    pub sea: Option<MeshId>,
    pub at: D3,
    pub from: f32,
    pub to: f32,
    pub level: u32,
    pub node: usize, // for Streamer::grown
}

pub struct Streamer {
    globe: Globe,
    nodes: Vec<Node>,
    spare: Vec<usize>, // the first of four free nodes
    ask: Sender<(usize, Key)>,
    got: Receiver<(usize, Patch)>,
    out: usize, // asked for and not yet here
    hands: usize,
    wants: Vec<(f64, usize)>,
    pub draws: Vec<Draw>,
    pub made: u64, // squares made since the start
    pub meshes: usize, // squares on the card
    pub detail: f64, // how many of its own widths away a square is halved
    pub level: u32, // the finest one drawn
}

fn node(key: Key, radius: f64) -> Node {
    Node { key: key, middle: key.place(0.5, 0.5) * radius, reach: key.wide(radius), top: 0.0, ready: false, asked: false, ground: 0, things: None, shades: None, water: None, sea: None, trees: Vec::new(), plants: Vec::new(), swards: Vec::new(), rocks: Vec::new(), kids: NONE, open: 0.0, idle: 0.0 }
}

impl Streamer {
    pub fn new(globe: Globe) -> Streamer {
        let (ask, jobs) = channel::<(usize, Key)>();
        let (done, got) = channel::<(usize, Patch)>();
        let jobs = Arc::new(Mutex::new(jobs));
        // some of the processor stays free for the frame itself and for whatever else runs
        let hands = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).max(3) / 2;
        let hands = hands.min(10);
        for _ in 0..hands {
            let (jobs, done) = (Arc::clone(&jobs), done.clone());
            std::thread::spawn(move || loop {
                let job = match jobs.lock() {
                    Ok(j) => j.recv(),
                    Err(_) => return,
                };
                match job {
                    Ok((i, key)) => {
                        if done.send((i, patch::build(&globe, key))).is_err() {
                            return;
                        }
                    }
                    Err(_) => return, // the program ends
                }
            });
        }
        let mut nodes = Vec::new();
        for f in 0..6 {
            nodes.push(node(Key { face: f, level: 0, x: 0, y: 0 }, globe.radius()));
        }
        Streamer { globe: globe, nodes: nodes, spare: Vec::new(), ask: ask, got: got, out: 0, hands: hands, wants: Vec::new(), draws: Vec::new(), made: 0, meshes: 0, detail: 2.7, level: 0 }
    }

    // Between frames: takes what the threads have made, decides what is wanted from `eye` (metres from the body's middle), and lists what to draw.
    // True when everything wanted is there and nothing is changing places.
    pub fn step(&mut self, gpu: &mut Gpu, eye: D3, dt: f32) -> Result<bool, String> {
        let mut taken = 0;
        while taken < A_FRAME {
            match self.got.try_recv() {
                Ok((i, p)) => {
                    self.out -= 1;
                    taken += 1;
                    self.take(gpu, i, p)?;
                }
                Err(_) => break,
            }
        }
        self.wants.clear();
        self.draws.clear();
        self.level = 0;
        let mut calm = true;
        for i in 0..6 {
            if !self.nodes[i].ready {
                self.want(i, 0.0);
                calm = false;
                continue;
            }
            calm &= self.walk(gpu, i, eye, dt);
            self.list(i, eye, 0.0, 1.0);
        }
        // the most urgent first, and never more on the way than the threads have hands for: what is wanted changes with every frame
        let room = (self.hands * 2).max(self.out) - self.out;
        let mut wants = std::mem::take(&mut self.wants);
        wants.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        for &(_, i) in wants.iter().take(room) {
            self.nodes[i].asked = true;
            self.out += 1;
            self.ask.send((i, self.nodes[i].key)).map_err(|_| "the threads that make the ground are gone".to_string())?;
        }
        let done = calm && wants.is_empty() && self.out == 0;
        self.wants = wants;
        Ok(done)
    }

    // The trees and plants of a square that is drawn, their feet from its middle.
    pub fn grown(&self, node: usize) -> (&[Tree], &[Plant]) {
        (&self.nodes[node].trees, &self.nodes[node].plants)
    }

    pub fn swards(&self, node: usize) -> &[Sward] {
        &self.nodes[node].swards
    }

    // The stones of a square, the largest first, and how far from its middle they may lie.
    pub fn stones(&self, node: usize) -> (&[Rock], f32) {
        (&self.nodes[node].rocks, self.nodes[node].reach as f32)
    }

    fn want(&mut self, i: usize, urgency: f64) {
        if !self.nodes[i].asked && !self.nodes[i].ready {
            self.wants.push((urgency, i));
        }
    }

    fn take(&mut self, gpu: &mut Gpu, i: usize, p: Patch) -> Result<(), String> {
        let ground = gpu.upload_shape(&p.ground.verts, &p.ground.index)?;
        let mut some = |s: &crate::shape::Shape| if s.index.is_empty() { Ok(None) } else { gpu.upload_shape(&s.verts, &s.index).map(Some) };
        let (things, shades, water, sea) = (some(&p.things)?, some(&p.shades)?, some(&p.water)?, some(&p.sea)?);
        let n = &mut self.nodes[i];
        n.ground = ground;
        n.things = things;
        n.shades = shades;
        n.water = water;
        n.sea = sea;
        n.trees = p.trees;
        n.plants = p.plants;
        n.swards = p.swards;
        n.rocks = p.rocks;
        n.middle = p.middle;
        n.reach = p.reach;
        n.top = p.top;
        n.ready = true;
        self.made += 1;
        self.meshes += 1;
        Ok(())
    }

    // Whether a square can be seen over the curve of the planet. A thing of height h shows when it is no further round than the horizon plus its own.
    fn hidden(&self, i: usize, eye: D3) -> bool {
        let n = &self.nodes[i];
        let far = eye.length();
        let (low, radius) = (self.globe.low(), self.globe.radius());
        if far <= low {
            return false;
        }
        let round = |r: f64| {
            let c = (low / r).min(1.0);
            math::atan2((1.0 - c * c).max(0.0).sqrt() as f32, c as f32) as f64
        };
        let c = n.middle.unit().dot(eye * (1.0 / far));
        let s = (1.0 - c * c).max(0.0).sqrt();
        let angle = math::atan2(s as f32, c as f32) as f64;
        angle > round(far) + round(radius + n.top + 14.0) + n.reach / radius * 1.02 + 0.002
    }

    // Decides for one square and all below it. True if nothing there is changing.
    fn walk(&mut self, gpu: &mut Gpu, i: usize, eye: D3, dt: f32) -> bool {
        let key = self.nodes[i].key;
        let far = (self.nodes[i].middle - eye).length() / key.wide(self.globe.radius());
        let hidden = self.hidden(i, eye);
        let wanted = key.level < DEEPEST && far < self.detail && !hidden;
        let mut calm = true;
        if wanted {
            self.nodes[i].idle = 0.0;
            if self.nodes[i].kids == NONE {
                let first = match self.spare.pop() {
                    Some(f) => f,
                    None => {
                        for _ in 0..4 {
                            self.nodes.push(node(key, self.globe.radius()));
                        }
                        self.nodes.len() - 4
                    }
                };
                for q in 0..4 {
                    let (dx, dy) = (q as u32 & 1, q as u32 >> 1);
                    self.nodes[first + q] = node(Key { face: key.face, level: key.level + 1, x: key.x * 2 + dx, y: key.y * 2 + dy }, self.globe.radius());
                }
                self.nodes[i].kids = first;
            }
            let kids = self.nodes[i].kids;
            let mut all = true;
            for q in 0..4 {
                if !self.nodes[kids + q].ready {
                    all = false;
                    self.want(kids + q, far);
                }
            }
            calm = all && self.nodes[i].open >= 1.0;
            if all {
                self.nodes[i].open = (self.nodes[i].open + dt / TURN).min(1.0);
            }
        } else if self.nodes[i].kids != NONE {
            self.nodes[i].open = (self.nodes[i].open - dt / TURN).max(0.0);
            calm = self.nodes[i].open <= 0.0;
            if calm {
                self.nodes[i].idle += dt;
                if self.nodes[i].idle > KEEP && self.may_go(i) {
                    self.drop_kids(gpu, i);
                }
            }
        }
        let kids = self.nodes[i].kids;
        if kids != NONE && self.nodes[i].open > 0.0 {
            for q in 0..4 {
                calm &= self.walk(gpu, kids + q, eye, dt);
            }
        }
        calm
    }

    // Whether no thread is at work on anything below a square.
    fn may_go(&self, i: usize) -> bool {
        let kids = self.nodes[i].kids;
        kids == NONE || (0..4).all(|q| (self.nodes[kids + q].ready || !self.nodes[kids + q].asked) && self.may_go(kids + q))
    }

    fn drop_kids(&mut self, gpu: &mut Gpu, i: usize) {
        let kids = self.nodes[i].kids;
        if kids == NONE {
            return;
        }
        for q in 0..4 {
            self.drop_kids(gpu, kids + q);
            let n = &mut self.nodes[kids + q];
            if n.ready {
                gpu.release_mesh(n.ground);
                for t in [n.things, n.shades, n.water, n.sea].into_iter().flatten() {
                    gpu.release_mesh(t);
                }
                self.meshes -= 1;
            }
            n.ready = false;
            n.trees = Vec::new();
            n.plants = Vec::new();
            n.swards = Vec::new();
            n.rocks = Vec::new();
        }
        self.spare.push(kids);
        self.nodes[i].kids = NONE;
        self.nodes[i].open = 0.0;
    }

    // A square covers the dots from `a` to `b` of the pattern in the shaders (0 to 1: all). While it gives way its quarters take a growing part of them.
    fn list(&mut self, i: usize, eye: D3, a: f32, b: f32) {
        if self.hidden(i, eye) {
            return;
        }
        let n = &self.nodes[i];
        let cut = a + (b - a) * n.open;
        let kids = n.kids;
        if n.open < 1.0 {
            self.level = self.level.max(n.key.level);
            let d = Draw { ground: n.ground, things: n.things, shades: n.shades, water: n.water, sea: n.sea, at: n.middle - eye, from: cut, to: b, level: n.key.level, node: i };
            self.draws.push(d);
        }
        if n.open > 0.0 {
            for q in 0..4 {
                self.list(kids + q, eye, a, cut);
            }
        }
    }
}
