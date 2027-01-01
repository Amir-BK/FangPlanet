// The legs' bays (SPEC.md 9.7): the dark boxes that stand still, their doors, cut from the very skin, and the rams that push these.
//
// With the gear down a bay is shut again but for the slot that the leg comes out through: in the nose two narrow leaves along the middle stand open, in a main bay
// one leaf of the front half, which hangs on the inboard side, behind the leg. All the others open only while the leg is on its way.

use fang::math::{atan2, Quat, Vec3};

use crate::form::{main_bay, nose_bay, section, HULL, NACELLE};
use crate::gear::{aim, cbox, ease, extrude, hose, hull2, phase, ring, side_of};
use crate::kit::{v3, Mesh, ALLOY, BELLY, CAVITY, GRAPHITE, NICKEL, RUBBER};
use crate::leg::{put_away, ACTUATOR, DOOR};
use crate::{Joint, Part, Pose, State};

const SUNK: f32 = 0.0070; // the leaves' outer face lies this far inside the skin round them
const THICK: f32 = 0.028 + SUNK; // and their inner face this far
const SEAM: f32 = 0.0045; // half of the shadow gap round a leaf
const CORNER: f32 = 0.07; // as the bays' outlines have it (form.rs)
pub const NOSE_ROOF: f32 = 1.105;
pub const MAIN_ROOF: f32 = 2.02; // (room for the carriage over the stowed leg)
const SPLIT_Z: f32 = 3.84; // between a main bay's front leaves and its after ones
const SLOT: f32 = 0.150; // half the width of the nose bay's slot
const MIDDLE: [f32; 2] = [2.47, 3.03]; // from where to where (|x|) the leg goes through a main bay

// Which bay a skin belongs to: its table and the middle line of its sections.
#[derive(Clone, Copy)]
struct Skin {
    nose: bool,
    middle: f32,
}

// The height of the underside at a place, and the direction out of the ship there.
impl Skin {
    fn of(leg: usize) -> Skin {
        Skin { nose: leg == 0, middle: if leg == 0 { 0.0 } else { side_of(leg - 1) * 3.15 } }
    }
    fn under(&self, x: f32, z: f32) -> f32 {
        let s = if self.nose { section(&HULL, z) } else { section(&NACELLE, z) };
        let u = ((x - self.middle).abs() / s.w.max(1.0e-5)).min(0.999);
        s.m - (s.m - s.b) * crate::kit::pow(1.0 - crate::kit::pow(u, s.nl), 1.0 / s.nl)
    }
    fn out(&self, x: f32, z: f32) -> Vec3 {
        let e = 0.004;
        let dx = (self.under(x + e, z) - self.under(x - e, z)) / (2.0 * e);
        let dz = (self.under(x, z + e) - self.under(x, z - e)) / (2.0 * e);
        v3(dx, -1.0, dz).normalized()
    }
    // A place `deep` inside the skin.
    fn at(&self, x: f32, z: f32, deep: f32) -> Vec3 {
        v3(x, self.under(x, z), z) - self.out(x, z) * deep
    }
}

// A leaf: a rectangle seen from below, with the corners that are the bay's rounded.
#[derive(Clone, Copy)]
struct Leaf {
    skin: Skin,
    x0: f32,
    x1: f32,
    z0: f32,
    z1: f32,
    round: [f32; 4], // at (x0, z0), (x1, z0), (x0, z1), (x1, z1)
    outer_x: bool,   // hinged along x1 (else x0)
    open: f32,       // degrees
    hangs: bool,     // stays open with the gear down
    reach: f32,      // how far from the hinge its ram takes hold (0: it has none)
}

fn leaves(leg: usize) -> Vec<Leaf> {
    let skin = Skin::of(leg);
    let r = CORNER;
    let leaf = |x0: f32, x1: f32, z0: f32, z1: f32, outer_x: bool, open: f32, hangs: bool, reach: f32| {
        // (the bay's own corners are round)
        let (end0, end1) = if leg == 0 { (-0.44, 0.44) } else if side_of(leg - 1) > 0.0 { (2.28, 3.22) } else { (-3.22, -2.28) };
        let (front, back) = if leg == 0 { (-8.00, -5.82) } else { (2.42, 4.92) };
        let at = |x: f32, end: f32, z: f32, last: f32| if (x - end).abs() < 0.001 && (z - last).abs() < 0.001 { r } else { 0.0 };
        let round = [at(x0, end0, z0, front), at(x1, end1, z0, front), at(x0, end0, z1, back), at(x1, end1, z1, back)];
        Leaf { skin: skin, x0: x0, x1: x1, z0: z0, z1: z1, round: round, outer_x: outer_x, open: open, hangs: hangs, reach: reach }
    };
    if leg == 0 {
        let (z0, z1) = (-8.00, -5.82);
        return vec![
            leaf(-0.44, -SLOT, z0, z1, false, 92.0, false, 0.13),
            leaf(SLOT, 0.44, z0, z1, true, 92.0, false, 0.13),
            leaf(-SLOT, 0.0, z0, z1, false, 96.0, true, 0.0),
            leaf(0.0, SLOT, z0, z1, true, 96.0, true, 0.0),
        ];
    }
    let side = side_of(leg - 1);
    // from |x| = a to b, hinged on the inboard or the outboard edge
    let strip = |a: f32, b: f32, z0: f32, z1: f32, inboard: bool, open: f32, hangs: bool, reach: f32| {
        let (x0, x1) = if side > 0.0 { (a, b) } else { (-b, -a) };
        leaf(x0, x1, z0, z1, (side > 0.0) != inboard, open, hangs, reach)
    };
    vec![
        strip(2.28, MIDDLE[0], 2.42, SPLIT_Z, true, 45.0, false, 0.0),
        strip(MIDDLE[0], MIDDLE[1], 2.42, SPLIT_Z, true, 74.0, true, 0.22),
        strip(MIDDLE[1], 3.22, 2.42, SPLIT_Z, false, 92.0, false, 0.0),
        strip(2.28, 2.75, SPLIT_Z, 4.92, true, 50.0, false, 0.22),
        strip(2.75, 3.22, SPLIT_Z, 4.92, false, 92.0, false, 0.19),
    ]
}

impl Leaf {
    // The axis it turns about: a point of it (it runs along z).
    fn hinge(&self) -> Vec3 {
        let x = if self.outer_x { self.x1 } else { self.x0 };
        let z = (self.z0 + self.z1) * 0.5;
        v3(x, self.skin.under(x, z) + 0.020, z)
    }
    // How it is turned when `open` of the way (0 to 1), with the ground `high` under its leg.
    fn turned(&self, open: f32, high: f32) -> Quat {
        let mut most = self.open * 0.0174533;
        if self.skin.nose {
            // not into the ground that the nose stands on, but always clear of the strut
            let room = ((self.hinge().y - high - 0.02) / (self.x1 - self.x0)).max(0.0).min(1.0);
            most = most.min(atan2(room, (1.0 - room * room).max(0.0).sqrt()).max(0.70));
        }
        let way = if self.outer_x { 1.0 } else { -1.0 };
        Quat::from_axis_angle(v3(0.0, 0.0, 1.0), way * most * open)
    }
}

// How far a leaf is open (0 to 1).
fn openness(leaf: &Leaf, high: f32, s: &State) -> f32 {
    let t = 1.0 - s.legs.max(0.0).min(1.0);
    let shut = 1.0 - ease(phase(t, 0.84, 1.0));
    if leaf.hangs {
        return shut;
    }
    let mut open = ease(phase(t, 0.0, 0.18));
    if leaf.skin.nose {
        // on a high hump the nose leg is pushed so far in that its torque links need the whole bay
        open = open.max(ease(phase(high, 0.39, 0.44)));
    }
    open * shut
}

pub fn door_pose(leg: usize, k: usize, s: &State) -> Pose {
    let all = leaves(leg);
    let leaf = &all[k.min(all.len() - 1)];
    let high = s.ground[leg].max(-0.70).min(0.50);
    Pose { at: leaf.hinge(), turned: leaf.turned(openness(leaf, high, s), high), seen: true }
}

// ------------------------------------------------------------------ the rams

// A leaf's ram: where it is held in the bay, and where it takes hold of the leaf (in the leaf's own frame).
fn ram(leg: usize, leaf: &Leaf) -> (Vec3, Vec3) {
    let z = if leaf.z1 > 4.0 { leaf.z1 - 0.14 } else { leaf.z0 + 0.20 };
    let hinge = leaf.hinge();
    let inward = if leaf.outer_x { -1.0 } else { 1.0 };
    let anchor = if leg == 0 {
        v3(-inward * 0.375, 1.025, z)
    } else {
        let side = side_of(leg - 1);
        if hinge.x.abs() < 3.0 { v3(side * 2.62, 1.965, z) } else { v3(side * 3.085, 1.800, z) }
    };
    let x = hinge.x + inward * leaf.reach;
    (anchor, leaf.skin.at(x, z, THICK + 0.036) - hinge)
}

// The shortest and the longest that a ram gets.
fn reach_of(leg: usize, leaf: &Leaf) -> (f32, f32) {
    let (anchor, lug) = ram(leg, leaf);
    let (mut least, mut most) = (f32::MAX, 0.0f32);
    for i in 0..17 {
        let d = (leaf.hinge() + leaf.turned(i as f32 / 16.0, -0.70).rotate(lug) - anchor).length();
        least = least.min(d);
        most = most.max(d);
    }
    (least, most)
}

pub fn actuator_pose(leg: usize, k: usize, s: &State) -> Pose {
    let all = leaves(leg);
    let leaf = &all[(k / 2).min(all.len() - 1)];
    let (anchor, lug) = ram(leg, leaf);
    let door = door_pose(leg, k / 2, s);
    let lug = door.at + door.turned.rotate(lug);
    let mut p = if k % 2 == 0 { aim(anchor, lug, v3(0.0, 0.0, 1.0)) } else { aim(lug, anchor, v3(0.0, 0.0, 1.0)) };
    p.seen = !put_away(s);
    p
}

// ------------------------------------------------------------------ the leaves' meshes

// A sheet that follows the skin between two depths, over a rectangle with round corners, closed all round. `face` is what its outer side is made of.
fn sheet(m: &mut Mesh, skin: &Skin, from: Vec3, x: [f32; 2], z: [f32; 2], round: [f32; 4], deep: [f32; 2], across: usize, step: f32, face: u8, back: u8) {
    // rows along z: close together where a corner bends
    let mut rows = vec![z[0]];
    let (first, last) = (round[0].max(round[1]), round[2].max(round[3]));
    if first > 0.0 {
        for i in 1..5 {
            rows.push(z[0] + first * (1.0 - fang::math::cos(i as f32 * 0.3927)));
        }
    }
    let (a, b) = (z[0] + first, z[1] - last);
    let n = ((b - a) / step).ceil().max(1.0) as usize;
    for i in 0..n + 1 {
        let v = a + (b - a) * i as f32 / n as f32;
        if v > rows[rows.len() - 1] + 1.0e-4 {
            rows.push(v);
        }
    }
    if last > 0.0 {
        for i in (0..4).rev() {
            rows.push(z[1] - last * (1.0 - fang::math::cos(i as f32 * 0.3927)));
        }
    }
    let ends = |v: f32| {
        let cut = |r: f32, into: f32| if r > 0.0 && into < r { r - (r * r - (r - into) * (r - into)).max(0.0).sqrt() } else { 0.0 };
        (x[0] + cut(round[0], v - z[0]).max(cut(round[2], z[1] - v)), x[1] - cut(round[1], v - z[0]).max(cut(round[3], z[1] - v)))
    };
    let w = across + 1;
    let mut places = Vec::with_capacity(rows.len() * w);
    for v in rows.iter() {
        let (l, r) = ends(*v);
        for i in 0..w {
            places.push((l + (r - l) * i as f32 / across as f32, *v));
        }
    }
    let h = rows.len();
    for (side, mat) in [(0usize, face), (1, back)] {
        m.paint(mat);
        let start = m.v.len() as u32;
        for p in places.iter() {
            let out = skin.out(p.0, p.1);
            m.corner(skin.at(p.0, p.1, deep[side]) - from, if side == 0 { out } else { Vec3::ZERO - out });
        }
        for j in 0..h - 1 {
            for i in 0..across {
                let k = start + (j * w + i) as u32;
                let w = w as u32;
                m.i.extend_from_slice(&if side == 0 { [k, k + 1, k + w + 1, k, k + w + 1, k + w] } else { [k, k + w + 1, k + 1, k, k + w, k + w + 1] });
            }
        }
    }
    // the edge, round the four sides in turn
    let mut rim: Vec<(f32, f32)> = Vec::new();
    for i in 0..across {
        rim.push(places[i]);
    }
    for j in 0..h - 1 {
        rim.push(places[j * w + across]);
    }
    for i in (1..w).rev() {
        rim.push(places[(h - 1) * w + i]);
    }
    for j in (1..h).rev() {
        rim.push(places[j * w]);
    }
    m.paint(back);
    for k in 0..rim.len() {
        let (a, b) = (rim[k], rim[(k + 1) % rim.len()]);
        let (p, q) = (skin.at(a.0, a.1, deep[0]) - from, skin.at(b.0, b.1, deep[0]) - from);
        let (r, s) = (skin.at(a.0, a.1, deep[1]) - from, skin.at(b.0, b.1, deep[1]) - from);
        m.quad(p, r, s, q);
    }
}

fn leaf_mesh(m: &mut Mesh, leg: usize, leaf: &Leaf) {
    let from = leaf.hinge();
    let skin = &leaf.skin;
    let x = [leaf.x0 + SEAM, leaf.x1 - SEAM];
    let z = [leaf.z0 + SEAM, leaf.z1 - SEAM];
    let round = [(leaf.round[0] - SEAM).max(0.0), (leaf.round[1] - SEAM).max(0.0), (leaf.round[2] - SEAM).max(0.0), (leaf.round[3] - SEAM).max(0.0)];
    let across = (((leaf.x1 - leaf.x0) / 0.07) as usize).max(3).min(8);
    sheet(m, skin, from, x, z, round, [SUNK, THICK], across, 0.12, BELLY, GRAPHITE);
    // the frame inside: a rail along each long edge, ribs across, and a hat along the middle
    let (a, b) = (x[0] + 0.022, x[1] - 0.022);
    let deep = [THICK - 0.004, THICK + 0.012];
    let hat = if b - a > 0.20 { 3 } else { 2 };
    for (l, r) in [(a, a + 0.030), (b - 0.030, b), ((a + b) * 0.5 - 0.016, (a + b) * 0.5 + 0.016)].iter().take(hat).cloned() {
        sheet(m, skin, from, [l, r], [z[0] + 0.046, z[1] - 0.046], [0.0; 4], deep, 1, 0.08, ALLOY, ALLOY);
    }
    let long = z[1] - z[0] - 0.14;
    let ribs = (long / 0.36).ceil() as usize;
    for i in 0..ribs + 1 {
        let c = z[0] + 0.07 + long * i as f32 / ribs as f32;
        sheet(m, skin, from, [a + 0.012, b - 0.012], [c - 0.016, c + 0.016], [0.0; 4], [THICK, THICK + 0.007], 4, 0.04, GRAPHITE, GRAPHITE);
    }
    // the hinge's knuckles
    let inward = if leaf.outer_x { -1.0 } else { 1.0 };
    for f in [0.16f32, 0.5, 0.84] {
        let c = z[0] + (z[1] - z[0]) * f - from.z;
        // (the axis is straight and the skin is not: none where it would show outside)
        let mut shows = false;
        for e in [-0.055f32, 0.0, 0.055] {
            for (dx, dy) in [(-0.016f32, 0.0f32), (0.016, 0.0), (0.0, -0.016), (-0.011, -0.011), (0.011, -0.011)] {
                shows = shows || from.y + dy < skin.under(from.x + dx, from.z + c + e) + 0.002;
            }
        }
        if shows {
            continue;
        }
        m.paint(ALLOY);
        m.bar(v3(0.0, 0.0, c - 0.055), v3(0.0, 0.0, c + 0.055), 0.012, 10);
        let at = skin.at(from.x + inward * 0.050, from.z + c, THICK + 0.004) - from;
        m.paint(GRAPHITE);
        for e in [-0.028f32, 0.028] {
            m.bar(v3(0.0, 0.0, c + e), at + v3(0.0, 0.0, e), 0.010, 8);
        }
    }
    if leaf.reach == 0.0 {
        return;
    }
    // where the ram takes hold
    let (_, lug) = ram(leg, leaf);
    let foot = skin.at(from.x + lug.x, from.z + lug.z, THICK + 0.010) - from;
    m.paint(GRAPHITE);
    cbox(m, foot, v3(0.052, 0.020, 0.075), 0.007);
    m.paint(ALLOY);
    m.bar(foot, lug, 0.014, 8);
    m.paint(NICKEL);
    m.bar(lug - v3(0.0, 0.0, 0.022), lug + v3(0.0, 0.0, 0.022), 0.012, 10);
}

pub fn parts() -> Vec<Part> {
    let mut all = Vec::new();
    for leg in 0..3 {
        for (k, leaf) in leaves(leg).iter().enumerate() {
            let mut door = Part::new(Joint::Leg(leg, DOOR + k));
            leaf_mesh(&mut door.solid, leg, leaf);
            all.push(door);
            if leaf.reach == 0.0 {
                continue;
            }
            let (least, _) = reach_of(leg, leaf);
            let long = least - 0.022;
            let mut barrel = Part::new(Joint::Leg(leg, ACTUATOR + 2 * k));
            let m = &mut barrel.solid;
            m.paint(GRAPHITE);
            m.bar(v3(0.0, 0.0, 0.016), v3(0.0, 0.0, long), 0.0165, 12);
            m.paint(ALLOY);
            ring(m, Vec3::ZERO, v3(1.0, 0.0, 0.0), 0.008, 0.021, 0.028, 12);
            ring(m, v3(0.0, 0.0, long - 0.010), v3(0.0, 0.0, 1.0), 0.010, 0.0205, 0.022, 12);
            all.push(barrel);
            let mut rod = Part::new(Joint::Leg(leg, ACTUATOR + 2 * k + 1));
            let m = &mut rod.solid;
            m.paint(NICKEL);
            m.bar(v3(0.0, 0.0, 0.012), v3(0.0, 0.0, long), 0.0095, 10);
            m.paint(ALLOY);
            ring(m, Vec3::ZERO, v3(1.0, 0.0, 0.0), 0.012, 0.020, 0.022, 12);
            all.push(rod);
        }
    }
    all
}

pub fn slides() -> Vec<(Joint, [f32; 2], Joint, [f32; 2], f32)> {
    let mut all = Vec::new();
    for leg in 0..3 {
        for (k, leaf) in leaves(leg).iter().enumerate() {
            if leaf.reach == 0.0 {
                continue;
            }
            let long = reach_of(leg, leaf).0 - 0.022;
            all.push((Joint::Leg(leg, ACTUATOR + 2 * k), [0.016, long], Joint::Leg(leg, ACTUATOR + 2 * k + 1), [0.012, long], 0.02));
        }
    }
    all
}

// ------------------------------------------------------------------ the boxes

// An outline with points added so that none are more than `step` apart: what follows it then follows the skin.
fn finer(outline: &[(f32, f32)], step: f32) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    for i in 0..outline.len() {
        let (a, b) = (outline[i], outline[(i + 1) % outline.len()]);
        let long = ((b.0 - a.0) * (b.0 - a.0) + (b.1 - a.1) * (b.1 - a.1)).sqrt();
        if long < 1.0e-5 {
            continue;
        }
        let n = (long / step).ceil() as usize;
        for k in 0..n {
            let f = k as f32 / n as f32;
            out.push((a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f));
        }
    }
    out
}

// The walls and the roof of a bay over `outline` (x, z), seen from inside it.
fn walls(m: &mut Mesh, skin: &Skin, outline: &[(f32, f32)], roof: f32) {
    let round = finer(outline, 0.07);
    let n = round.len();
    m.paint(CAVITY).tint(1.25);
    let first = m.v.len() as u32;
    for i in 0..n {
        let (p, q, o) = (round[(i + n - 1) % n], round[(i + 1) % n], round[i]);
        let into = v3(-(q.1 - p.1), 0.0, q.0 - p.0).normalized();
        // (a hair below the skin, so that no slit is left between the two)
        m.corner(v3(o.0, skin.under(o.0, o.1) - 0.002, o.1), into);
        m.corner(v3(o.0, roof, o.1), into);
    }
    for k in 0..n as u32 {
        let (a, b) = (first + 2 * k, first + 2 * ((k + 1) % n as u32));
        m.i.extend_from_slice(&[a, b, b + 1, a, b + 1, a + 1]);
    }
    let (mut cx, mut cz) = (0.0, 0.0);
    for p in round.iter() {
        cx += p.0 / n as f32;
        cz += p.1 / n as f32;
    }
    m.paint(GRAPHITE).tint(0.85);
    for i in 0..n {
        let (a, b) = (round[i], round[(i + 1) % n]);
        m.tri(v3(cx, roof, cz), v3(a.0, roof, a.1), v3(b.0, roof, b.1));
    }
    // the seal that the doors shut on
    let mut seal: Vec<(Vec3, f32)> = Vec::new();
    for p in finer(outline, 0.24).iter() {
        let (x, z) = (cx + (p.0 - cx) * (1.0 - 0.012 / (p.0 - cx).abs().max(0.2)), cz + (p.1 - cz) * (1.0 - 0.012 / (p.1 - cz).abs().max(0.2)));
        seal.push((v3(x, skin.under(x, z) + 0.037, z), 0.008));
    }
    let first = seal[0];
    seal.push(first);
    m.paint(RUBBER);
    m.tube(&seal, 1, 5);
}

pub fn fixed(m: &mut Mesh) {
    // the nose's
    let skin = Skin::of(0);
    walls(m, &skin, &nose_bay(), NOSE_ROOF);
    m.paint(GRAPHITE).tint(1.15);
    for z in [-7.72f32, -7.18, -6.62, -5.93] {
        cbox(m, v3(0.0, NOSE_ROOF, z), v3(0.86, 0.022, 0.040), 0.006);
    }
    for s in [-1.0f32, 1.0] {
        for z in [-7.45f32, -6.90, -6.35] {
            cbox(m, v3(s * 0.437, 0.91, z), v3(0.018, 0.36, 0.044), 0.006);
        }
        m.paint(RUBBER);
        hose(m, &[v3(s * 0.385, 1.060, -7.93), v3(s * 0.395, 1.072, -7.20), v3(s * 0.380, 1.062, -6.55), v3(s * 0.330, 1.068, -6.20), v3(s * 0.215, 1.080, -6.05)], 0.011);
        m.paint(ALLOY);
        hose(m, &[v3(s * 0.335, 1.078, -7.93), v3(s * 0.340, 1.078, -6.80), v3(s * 0.300, 1.078, -5.90)], 0.007);
        m.paint(GRAPHITE).tint(1.15);
    }
    // the main ones
    for leg in 1..3 {
        let side = side_of(leg - 1);
        let skin = Skin::of(leg);
        let outline: Vec<(f32, f32)> = if side > 0.0 { main_bay() } else { main_bay().iter().rev().map(|p| (-p.0, p.1)).collect() };
        walls(m, &skin, &outline, MAIN_ROOF);
        m.paint(GRAPHITE).tint(1.15);
        for z in [2.53f32, 3.36, 4.12, 4.66] {
            cbox(m, v3(side * 2.75, MAIN_ROOF, z), v3(0.90, 0.022, 0.045), 0.006);
        }
        for z in [2.75f32, 3.25, 3.75, 4.25, 4.70] {
            let (x, low) = (side * 3.215, skin.under(side * 3.215, z) + 0.065);
            cbox(m, v3(x, (low + MAIN_ROOF) * 0.5, z), v3(0.018, MAIN_ROOF - low, 0.046), 0.006);
        }
        for (off, r) in [(0.385f32, 0.014f32), (0.330, 0.009)] {
            m.paint(RUBBER);
            hose(m, &[v3(side * (2.75 + off), 1.91, 2.46), v3(side * (2.75 + off), 1.965, 2.90), v3(side * (2.75 + off + 0.02), 1.95, 3.80), v3(side * (2.75 + off), 1.97, 4.50), v3(side * (2.75 + off - 0.05), 1.995, 4.86)], r);
        }
        m.paint(ALLOY);
        hose(m, &[v3(side * 2.36, 1.995, 2.46), v3(side * 2.37, 1.990, 3.40), v3(side * 2.36, 1.995, 4.86)], 0.012);
        // a manifold that the hoses come from
        m.paint(ALLOY).tint(0.85);
        cbox(m, v3(side * 3.09, 1.965, 3.55), v3(0.16, 0.085, 0.24), 0.018);
        m.paint(NICKEL);
        for z in [3.47f32, 3.55, 3.63] {
            m.bar(v3(side * 3.04, 1.925, z), v3(side * 3.04, 1.895, z), 0.018, 10);
        }
    }
    // where the rams are held
    for leg in 0..3 {
        for leaf in leaves(leg).iter().filter(|l| l.reach > 0.0) {
            let (anchor, _) = ram(leg, leaf);
            let roof = if leg == 0 { NOSE_ROOF } else { MAIN_ROOF };
            m.paint(GRAPHITE);
            extrude(m, v3(0.0, 0.0, anchor.z + 0.026), v3(1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0), &hull2(&[(anchor.x, anchor.y, 0.020), (anchor.x - 0.030, roof, 0.012), (anchor.x + 0.030, roof, 0.012)], 6), 0.008, 0.002);
            extrude(m, v3(0.0, 0.0, anchor.z - 0.026), v3(1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0), &hull2(&[(anchor.x, anchor.y, 0.020), (anchor.x - 0.030, roof, 0.012), (anchor.x + 0.030, roof, 0.012)], 6), 0.008, 0.002);
            m.paint(NICKEL);
            m.bar(anchor - v3(0.0, 0.0, 0.040), anchor + v3(0.0, 0.0, 0.040), 0.009, 10);
        }
    }
}
