// The trees and plants near the eye: FangWorld's own. The trees are worldlib's eztree.rs (branches and thousands of leaves, eight species) and the plants its
// groundcover.rs (turf, meadow, flowers, ferns, reeds, shrubs). Both go through the engine's lists of trees (fangvk's gpu/grove.rs) and are drawn with this
// program's shaders (Gpu::paint_grove), which know that up is another way at each place.
//
// As in worldvk's groves.rs the trees of a frame are sorted into lists that share a shape and about a level of detail: how many of its leaves a tree keeps
// falls with the square of its distance, and the shader makes the last of them shrink away.

use fang::color::Color;
use fang::math::{cos, sin, Vec3};
use fangvk::compute::DrawerId;
use fangvk::gpu::{Gpu, GroveDraw, MeshId, OWN_FLOATS};
use fangvk::mesh::{corners_once, GroveInstance, Vertex};
use worldlib::eztree::{self, Vert, BARKS, SPECIES, VARIANTS};
use worldlib::groundcover;

use crate::fields;
use crate::rocks;
use crate::stream::Streamer;
use crate::trail;

const SHAPES: usize = SPECIES * VARIANTS;
const STEPS: usize = 9; // lists by the share of the leaves kept: more than 1/2, more than 1/4 ...
const PARTS: usize = STEPS + BARKS;
const FULL: f32 = 2.6; // all of a tree's leaves up to so many of its heights from the eye
const FEWEST: f32 = 30.0; // blades of the farthest
const BARK_NEAR: f32 = 4.0; // heights up to which the bark has every twig, and then its larger branches
const BARK_MIDDLE: f32 = 22.0;
const ROOM: usize = 160000; // records a frame
const PLANTS_TO: f32 = 95.0; // metres from the eye
const SWARD_TO: f32 = 240.0; // and the grass and the wheat
const THICK: f32 = 6.0; // up to here every blade stands
const BEND: [f32; 2] = [8.0, 26.0]; // up to here a blade has all its bends, and one
pub const PLANTS: usize = groundcover::SHRUB + 1; // kinds of plant

// One tree of a square: its foot from the square's middle, metres.
#[derive(Clone, Copy)]
pub struct Tree {
    pub foot: Vec3,
    pub tall: f32,
    pub turn: u8,
    pub species: u8,
    pub variant: u8,
    pub leaf: Color,
}

// A plant, likewise. Those of low `rank` go first with the distance.
#[derive(Clone, Copy)]
pub struct Plant {
    pub foot: Vec3,
    pub size: f32,
    pub kind: u8,
    pub turn: u8,
    pub rank: u8,
    pub color: Color,
}

// The trunks' colours, by species (worldlib's grove.rs).
pub const BARK: [u32; SPECIES] = [0xb07046, 0x685a4a, 0x624e3e, 0xd6d2c8, 0x544c42, 0x969884, 0x6a5848, 0x6e6252];
// and the two that a crown is between
const CROWNS: [[u32; 2]; SPECIES] = [[0x4c6648, 0x6d8258], [0x54683a, 0x74814a], [0x34503c, 0x4d6a4a], [0x6f8650, 0x93a066], [0x40573a, 0x5a6f46], [0x74866a, 0x949f7c], [0x3b5440, 0x55704e], [0x5a6e40, 0x7f8f56]];

pub fn hex(c: u32) -> Color {
    Color::rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

pub fn crown(species: usize, k: f64) -> Color {
    hex(CROWNS[species][0]).mix(hex(CROWNS[species][1]), (0.15 + 0.7 * k) as f32)
}

struct ShapeOf {
    bark: [(MeshId, u32); BARKS],
    leaves: MeshId,
    blades: u32,
}

struct List {
    all: Vec<GroveInstance>,
    keep: f32, // the largest share of the leaves among them
}

pub struct Woods {
    shapes: Vec<ShapeOf>,
    plants: Vec<(MeshId, u32)>,
    lists: Vec<List>,
    rows: Vec<Vec<GroveInstance>>, // of plants, by kind
    fields: Vec<(MeshId, u32, u32)>, // the shapes of grass and wheat: corners and triangles of a blade
    patches: Vec<List>, // by kind and shape
    pub drawn: usize,
}

fn vertices(from: &[Vert]) -> Vec<Vertex> {
    let mut out = Vec::with_capacity(from.len());
    for v in from.iter() {
        let mut q = Vertex::new(v.pos, v.normal, Color::rgb(v.color[0], v.color[1], v.color[2]));
        q.color[3] = v.color[3];
        q.normal[3] = v.mat as i8;
        out.push(q);
    }
    out
}

// Blades of six corners as four vertices and six indices each, in their order: the shader counts four to a blade.
fn four_a_blade(six: &[Vertex]) -> (Vec<Vertex>, Vec<u32>) {
    let (mut four, mut index) = (Vec::new(), Vec::new());
    for k in 0..six.len() / 6 {
        let n = four.len() as u32;
        for j in [0usize, 1, 2, 5] {
            four.push(six[k * 6 + j]);
        }
        for j in [0u32, 1, 2, 0, 2, 3] {
            index.push(n + j);
        }
    }
    (four, index)
}

// One kind of plant as corners: a colour is a factor (200 is one) on the plant's own, except where the material is none.
fn plant(kind: usize) -> Vec<Vertex> {
    let b = groundcover::template(kind);
    let mut out = Vec::new();
    for t in 0..b.colors.len() {
        for j in 0..3 {
            let i = b.indices[t * 3 + j] as usize;
            let blended = i < b.smooth_colors.len() && i < b.smooth_normals.len();
            let mut v = Vertex::new(b.positions[i], if blended { b.smooth_normals[i] } else { b.normals[t] }, if blended { b.smooth_colors[i] } else { b.colors[t] });
            v.normal[3] = b.mats[t] as i8;
            v.color[3] = 255;
            out.push(v);
        }
    }
    out
}

impl Woods {
    pub fn new(gpu: &mut Gpu) -> Result<Woods, String> {
        // growing them takes a moment: a thread to a species
        let hands: Vec<_> = (0..SPECIES).map(|s| std::thread::spawn(move || (0..VARIANTS).map(|v| eztree::tree(s, v)).collect::<Vec<_>>())).collect();
        let mut shapes = Vec::new();
        for h in hands {
            for t in h.join().map_err(|_| "a tree did not grow".to_string())? {
                let mut bark = [(0 as MeshId, 0u32); BARKS];
                for k in 0..BARKS {
                    let (once, index) = corners_once(&vertices(&t.bark[k]));
                    bark[k] = (gpu.upload_shape(&once, &index)?, index.len() as u32);
                }
                let (four, index) = four_a_blade(&vertices(&t.leaves));
                shapes.push(ShapeOf { bark: bark, leaves: gpu.upload_shape(&four, &index)?, blades: (index.len() / 6) as u32 });
            }
        }
        let mut plants = Vec::new();
        for k in 0..PLANTS {
            let (once, index) = corners_once(&plant(k));
            plants.push((gpu.upload_shape(&once, &index)?, index.len() as u32));
        }
        let mut fields = Vec::new();
        for k in 0..fields::KINDS * fields::FINE {
            let (verts, index, corners, sides) = fields::shape(k / fields::FINE, k % fields::FINE);
            fields.push((gpu.upload_shape(&verts, &index)?, corners, sides));
        }
        gpu.grove_reserve(ROOM + rocks::ROOM)?; // (the stones draw their lists from the same buffer)
        let lists = (0..SHAPES * PARTS).map(|_| List { all: Vec::new(), keep: 0.0 }).collect();
        Ok(Woods { shapes: shapes, plants: plants, lists: lists, rows: (0..PLANTS).map(|_| Vec::new()).collect(), fields: fields, patches: (0..fields::KINDS * fields::FINE).map(|_| List { all: Vec::new(), keep: 0.0 }).collect(), drawn: 0 })
    }

    fn sort(&mut self, gpu: &Gpu, s: &Streamer, eye: Vec3, trod: &[(Vec3, Vec3, f32)]) {
        for l in self.lists.iter_mut().chain(self.patches.iter_mut()) {
            l.all.clear();
            l.keep = 0.0;
        }
        for r in self.rows.iter_mut() {
            r.clear();
        }
        let mut left = ROOM;
        self.drawn = 0;
        for d in s.draws.iter() {
            let (trees, plants) = s.grown(d.node);
            let middle = d.at.small();
            if (trees.is_empty() && plants.is_empty() && s.swards(d.node).is_empty()) || !gpu.in_view(middle, 75.0) {
                continue;
            }
            // the dots that the square covers go with each of its trees
            let (from, to) = ((d.from * 255.0) as u8, (d.to * 255.0) as u8);
            for t in trees.iter() {
                let foot = middle + t.foot;
                let far = foot.length();
                if left < 2 || (far > t.tall * 2.0 && !gpu.in_view(foot, t.tall * 1.2)) {
                    continue;
                }
                left -= 2;
                self.drawn += 1;
                let away = far / t.tall;
                let k = t.species as usize * VARIANTS + t.variant as usize;
                let most = 4.0 / 3.0; // at which no leaf is shrinking
                let keep = ((FULL / away.max(0.1)) * (FULL / away.max(0.1))).min(1.0).max(FEWEST / self.shapes[k].blades as f32) * most;
                let a = t.turn as f32 * (6.2831853 / 256.0);
                let b = hex(BARK[t.species as usize]);
                let r = GroveInstance { foot: [foot.x, foot.y, foot.z, t.tall], form: [cos(a), sin(a), 1.0, keep], leaf: [t.leaf.r, t.leaf.g, t.leaf.b, from], bark: [b.r, b.g, b.b, to] };
                let (mut step, mut top) = (0, 0.5f32);
                while step + 1 < STEPS && keep <= top {
                    top *= 0.5;
                    step += 1;
                }
                let l = &mut self.lists[k * PARTS + step];
                l.keep = l.keep.max(keep);
                l.all.push(r);
                let bark = if away < BARK_NEAR { 0 } else if away < BARK_MIDDLE { 1 } else { 2 };
                self.lists[k * PARTS + STEPS + bark].all.push(r);
            }
            for p in s.swards(d.node).iter() {
                let foot = middle + p.foot;
                let far = foot.length();
                let end = SWARD_TO * (0.75 + 0.25 * p.rank as f32 / 255.0);
                let whole = ((end - far) / (0.35 * end)).min(1.0);
                if whole <= 0.0 || left == 0 || (far > 4.0 && !gpu.in_view(foot, 1.9)) {
                    continue;
                }
                left -= 1;
                // fewer of them the further off, and those as much wider that the ground stays covered
                let thin = (THICK / far.max(THICK)).min(1.0);
                let keep = fields::power(thin, 1.25);
                let wider = fields::power(thin, -0.80).min(12.0);
                let share = (keep * p.much as f32 / 255.0 * (4.0 / 3.0)).min(4.0 / 3.0);
                // what leads through it, and with that the turn, in whole numbers that a float holds
                let t = if trod.is_empty() {
                    [[0, 128, 0]; 2]
                } else {
                    // (the axes that blade.vert has)
                    let up = (foot + eye).normalized();
                    let e = if up.y.abs() > 0.999 { Vec3::new(1.0, 0.0, 0.0) } else { Vec3::new(0.0, 1.0, 0.0) }.cross(up).normalized();
                    trail::through(trod, foot, e, up.cross(e))
                };
                let packed = [p.turn as f32 + 256.0 * t[0][0] as f32 + 65536.0 * t[0][1] as f32, t[1][0] as f32 + 256.0 * t[1][1] as f32 + 65536.0 * t[1][2] as f32];
                let fine = if far < BEND[0] { 0 } else if far < BEND[1] { 1 } else { 2 };
                let l = &mut self.patches[p.kind as usize * fields::FINE + fine];
                l.keep = l.keep.max(share);
                l.all.push(GroveInstance { foot: [foot.x, foot.y, foot.z, p.tall * whole], form: [packed[0], packed[1], wider, share], leaf: [p.color.r, p.color.g, p.color.b, from], bark: [p.lean[0], p.lean[1], t[0][2], to] });
            }
            if middle.length() > PLANTS_TO + 55.0 {
                continue;
            }
            for p in plants.iter() {
                let foot = middle + p.foot;
                let far = foot.length();
                // bushes and what stands high are seen from further off than turf
                let end = PLANTS_TO * (0.45 + 0.55 * p.rank as f32 / 255.0) * if p.size > 1.1 { 1.0 } else { 0.72 };
                let whole = ((end - far) / (0.16 * end)).min(1.0);
                if whole <= 0.0 || left == 0 || !gpu.in_view(foot, p.size * 1.5) {
                    continue;
                }
                left -= 1;
                let a = p.turn as f32 * (6.2831853 / 256.0);
                self.rows[p.kind as usize].push(GroveInstance { foot: [foot.x, foot.y, foot.z, p.size * whole], form: [cos(a), sin(a), 1.0, 1.0], leaf: [p.color.r, p.color.g, p.color.b, from], bark: [0, 0, 0, to] });
            }
        }
    }

    // `trod`: Trail::near. `own`: the frame's constants with the wind in the first four (tree.vert). After begin_frame.
    pub fn draw(&mut self, gpu: &mut Gpu, trees: DrawerId, plants: DrawerId, blades: DrawerId, s: &Streamer, trod: &[(Vec3, Vec3, f32)], own: &[f32; OWN_FLOATS]) {
        self.sort(gpu, s, Vec3::new(own[4], own[5], own[6]), trod);
        // the lists with the most leaves hold the nearest trees: first, so that they hide the others
        for part in 0..PARTS {
            for k in 0..SHAPES {
                let l = &self.lists[k * PARTS + part];
                if let Some(first) = if l.all.is_empty() { None } else { gpu.grove_load(&l.all) } {
                    let shape = &self.shapes[k];
                    let (mesh, verts) = if part < STEPS { (shape.leaves, 6 * ((shape.blades as f32 * l.keep.min(1.0)).ceil() as u32).min(shape.blades)) } else { shape.bark[part - STEPS] };
                    let mut o = *own;
                    o[3] = if part < STEPS { shape.blades as f32 } else { 0.0 };
                    gpu.paint_grove(trees, &GroveDraw { shape: mesh, verts: verts, blades: 0, first: first, count: l.all.len() as u32, time: 0.0 }, &o);
                }
            }
        }
        for i in 0..fields::KINDS * fields::FINE {
            let k = (i % fields::KINDS) * fields::FINE + i / fields::KINDS; // the nearest first
            let l = &self.patches[k];
            if let Some(first) = if l.all.is_empty() { None } else { gpu.grove_load(&l.all) } {
                let (mesh, corners, sides) = self.fields[k];
                let many = ((fields::BLADES as f32 * l.keep).ceil() as u32).min(fields::BLADES as u32);
                let mut o = *own;
                o[3] = fields::BLADES as f32 * 64.0 + corners as f32;
                gpu.paint_grove(blades, &GroveDraw { shape: mesh, verts: many * sides * 3, blades: 0, first: first, count: l.all.len() as u32, time: 0.0 }, &o);
            }
        }
        for k in 0..PLANTS {
            if let Some(first) = if self.rows[k].is_empty() { None } else { gpu.grove_load(&self.rows[k]) } {
                gpu.paint_grove(plants, &GroveDraw { shape: self.plants[k].0, verts: self.plants[k].1, blades: 0, first: first, count: self.rows[k].len() as u32, time: 0.0 }, own);
            }
        }
    }
}
