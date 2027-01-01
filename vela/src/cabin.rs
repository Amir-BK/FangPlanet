// The rooms themselves (SPEC.md 11): the lounge's and the cargo bay's floors, liners and headliners, the windows' reveals, the two bulkheads, the surround of the
// hatch and the ceiling lamps. The cockpit's shell is flight.rs's.

use fang::math::{cos, sin, Vec3, TWO_PI};

use crate::form::{self, hull_half};
use crate::kit::*;
use crate::shape::*;

// Half of the lounge's section (x, y), from the crown to where the wall is upright (SPEC.md 11.3), and of the cargo bay's (11.4).
const LOUNGE: [(f32, f32); 9] = [(0.0, 3.5), (0.6, 3.495), (1.05, 3.48), (1.35, 3.447), (1.535, 3.39), (1.665, 3.3), (1.765, 3.17), (1.825, 3.02), (1.85, 2.86)];
const CARGO: [(f32, f32); 7] = [(0.0, 3.5), (0.8, 3.495), (1.22, 3.46), (1.42, 3.39), (1.56, 3.26), (1.63, 3.09), (1.65, 2.925)];

// How far out the lounge's wall is at a height.
pub fn wall_x(y: f32) -> f32 {
    if y <= 2.86 {
        return 1.85;
    }
    curve(&[(2.86, 1.85), (3.02, 1.825), (3.17, 1.765), (3.3, 1.665), (3.39, 1.535), (3.447, 1.35), (3.48, 1.05), (3.495, 0.6)], y)
}
// How high the lounge's ceiling is at a distance from the middle.
pub fn lounge_ceiling(x: f32) -> f32 {
    let x = x.abs();
    curve(&[(-0.6, 3.495), (0.0, 3.5), (0.6, 3.495), (1.05, 3.48), (1.35, 3.447), (1.535, 3.39), (1.665, 3.3)], x)
}
fn cargo_ceiling(x: f32) -> f32 {
    curve(&[(-0.8, 3.495), (0.0, 3.5), (0.8, 3.495), (1.22, 3.46), (1.42, 3.39), (1.56, 3.26)], x.abs())
}

// A closed section as a room has it, for the bulkheads: `grow` outwards, down to `floor`.
pub fn room(half: &[(f32, f32)], grow: f32, floor: f32) -> Vec<(f32, f32)> {
    let mut right: Vec<(f32, f32)> = Vec::new();
    let wall = half[half.len() - 1].0;
    right.push((wall + grow, floor));
    for p in half.iter().rev() {
        right.push((p.0 + grow * p.0 / wall, p.1 + grow));
    }
    let mut all = right.clone();
    for p in right.iter().rev().skip(0) {
        if p.0 > 1.0e-4 {
            all.push((-p.0, p.1));
        }
    }
    all
}

// An opening with round corners, as a path from its foot on the right over the top to its foot on the left (closed, it has the floor as its last side).
pub fn arch(half: f32, bottom: f32, top: f32, r_top: f32, r_foot: f32) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    for (cx, cy, r, from) in [(half - r_foot, bottom + r_foot, r_foot, 3.0f32), (half - r_top, top - r_top, r_top, 0.0), (-half + r_top, top - r_top, r_top, 1.0), (-half + r_foot, bottom + r_foot, r_foot, 2.0)] {
        for i in 0..7 {
            let a = (from + i as f32 / 6.0) * TWO_PI * 0.25;
            out.push((cx + r * cos(a), cy + r * sin(a)));
        }
    }
    resample(&out, 0.14, false)
}

// A profile of (outwards from the outline, z) carried round an opening in a bulkhead.
fn edge(m: &mut Mesh, path: &[(f32, f32)], profile: &[(f32, f32)], lean: f32) {
    let n = outward(path, false);
    let p: Vec<Vec3> = path.iter().map(|q| v3(q.0, q.1, 0.0)).collect();
    let across: Vec<Vec3> = n.iter().map(|q| v3(q.0, q.1, 0.0)).collect();
    let up = vec![AFT; p.len()];
    sweep(m, &p, &across, &up, profile, false, |q| v3(-q.x, 2.2 - q.y, lean).normalized());
}
fn grown(path: &[(f32, f32)], by: f32) -> Vec<(f32, f32)> {
    let n = outward(path, false);
    let mut out = Vec::new();
    for i in 0..path.len() {
        out.push((path[i].0 + n[i].0 * by, path[i].1 + n[i].1 * by));
    }
    out
}

// The reveal of a window: along the outline `pts` (z, y) that runs counter-clockwise, from the liner at `liner_x(y, z)` with a rounded lip `proud` of it, out to
// just inside the hull's skin. `side` is -1 or 1, `middle` a place (z, y) that the opening looks towards.
pub fn reveal<L: Fn(f32, f32) -> f32>(m: &mut Mesh, side: f32, pts: &[(f32, f32)], closed: bool, liner_x: L, sill: f32, middle: (f32, f32)) {
    let n = outward(pts, closed);
    let round = 0.027;
    let proud = |k: usize| mix(0.006, sill, smooth(0.5, 0.95, -n[k].1));
    let at = |k: usize, off: f32| (pts[k].0 + n[k].0 * off, pts[k].1 + n[k].1 * off);
    let skin = |z: f32, y: f32| hull_half(y, z) - 0.03;
    let count = pts.len();
    let nu = if closed { count } else { count - 1 };
    m.paint(IVORY).grain(2);
    lattice(m, nu, 9, closed, |i, j| {
        let (off, x) = match j {
            0 => (0.036, liner_x(at(i, 0.036).1, at(i, 0.036).0) + 0.008),
            1 => (0.032, liner_x(at(i, 0.032).1, at(i, 0.032).0) - proud(i)),
            2 | 3 | 4 | 5 => {
                let t = (j - 2) as f32 / 3.0 * TWO_PI * 0.25;
                let off = round * (1.0 - sin(t));
                (off, liner_x(at(i, off).1, at(i, off).0) - proud(i) + round * (1.0 - cos(t)))
            }
            _ => {
                let t = (j - 5) as f32 / 4.0;
                let from = liner_x(pts[i].1, pts[i].0) - proud(i) + round;
                (0.0, mix(from, skin(pts[i].0, pts[i].1).max(from + 0.02), t))
            }
        };
        let (z, y) = at(i, off);
        v3(side * x, y, z)
    }, |p| v3(-side * 0.6, middle.1 - p.y, middle.0 - p.z));
    // the seal at the glass
    m.paint(RUBBER);
    let profile = [(0.002, -0.042), (-0.008, -0.036), (-0.012, -0.02), (-0.012, 0.0), (0.003, 0.002)];
    lattice(m, nu, profile.len() - 1, closed, |i, j| {
        let (off, back) = profile[j];
        let (z, y) = at(i, off);
        v3(side * (skin(pts[i].0, pts[i].1) + back), y, z)
    }, |p| v3(-side, middle.1 - p.y, middle.0 - p.z));
}

// A recessed can in a ceiling: `at` is the place on the ceiling. The ceiling has a square hole of 0.048 there, under the bezel.
pub fn can(m: &mut Mesh, at: Vec3, inner: f32) {
    let outer = 0.037;
    m.paint(TITANIUM).tint(0.8).grain(1);
    m.turned(at, UP, &[(-0.002, inner), (-0.0065, inner + 0.005), (-0.0065, outer - 0.006), (-0.0035, outer), (0.003, outer)], 16);
    m.paint(CAVITY);
    m.turned(at, UP, &[(0.027, inner), (-0.002, inner)], 16);
    m.paint(LAMP);
    m.turned(at, UP, &[(0.022, 0.0), (0.022, inner + 0.001)], 16);
}

// Numbers from a to b about `step` apart, with more of them near an end that is a joint, and with the `more` that must be there.
pub fn samples(a: f32, b: f32, step: f32, joint_a: bool, joint_b: bool, more: &[f32]) -> Vec<f32> {
    let mut all = vec![a, b];
    for d in [0.006, 0.015, 0.027, 0.042] {
        if joint_a {
            all.push(a + d);
        }
        if joint_b {
            all.push(b - d);
        }
    }
    let (from, to) = (if joint_a { a + 0.042 } else { a }, if joint_b { b - 0.042 } else { b });
    let n = ((to - from) / step) as usize + 1;
    for i in 0..n + 1 {
        all.push(from + (to - from) * i as f32 / n as f32);
    }
    for x in more.iter() {
        all.retain(|v| (v - x).abs() > 0.012 || *v == a || *v == b);
    }
    for x in more.iter() {
        if *x > a && *x < b {
            all.push(*x);
        }
    }
    all.sort_by(|p, q| p.total_cmp(q));
    let mut out: Vec<f32> = Vec::new();
    for v in all {
        if out.is_empty() || v - out[out.len() - 1] > 0.002 {
            out.push(v);
        }
    }
    out
}

// How far a panel's edge is turned back from its face, near a joint at `end`.
fn turned_back(z: f32, end: f32) -> f32 {
    let t = 1.0 - smooth(0.0, 0.042, (z - end).abs());
    0.014 * t * t
}

const LAMPS_Z: [f32; 3] = [-2.34, -0.72, 1.06];

fn lounge_headliner(m: &mut Mesh) {
    let panels = [(-2.97, -1.78, false, true), (-1.78, -0.54, true, true), (-0.54, 0.70, true, true), (0.70, 1.92, true, true), (1.92, 2.15, true, false)];
    let mut across = samples(-1.578, 1.578, 0.17, false, false, &[-1.054, -1.006, 1.006, 1.054]);
    across.retain(|x| x.abs() <= 1.5781);
    // the ceiling's outward normal in the section, and the height with the panel's soft swell
    let up = |x: f32| {
        let s = (lounge_ceiling(x.abs() + 0.01) - lounge_ceiling((x.abs() - 0.01).max(0.0))) / 0.02 * if x < 0.0 { -1.0 } else { 1.0 };
        let l = (1.0 + s * s).sqrt();
        (-s / l, 1.0 / l)
    };
    for (a, b, ja, jb) in panels {
        let (a0, b0) = (a + if ja { 0.0035 } else { 0.0 }, b - if jb { 0.0035 } else { 0.0 });
        let more: Vec<f32> = LAMPS_Z.iter().flat_map(|z| [z - 0.024, z + 0.024]).collect();
        let along = samples(a0, b0, 0.3, ja, jb, &more);
        let lift = |z: f32| {
            let mut off = -0.007 * smooth(a0, a0 + 0.16, z) * smooth(b0, b0 - 0.16, z);
            if ja {
                off += turned_back(z, a0);
            }
            if jb {
                off += turned_back(z, b0);
            }
            off
        };
        m.paint(HEADLINER).grain(0);
        holed(m, along.len() - 1, across.len() - 1, false, |i, j| {
            let (x, z) = (across[j], along[i]);
            let n = up(x);
            let off = lift(z);
            v3(x + n.0 * off, lounge_ceiling(x) + n.1 * off, z)
        }, |p| v3(-p.x * 0.3, -1.0, 0.0), |i, j| {
            let (x, z) = ((across[j] + across[j + 1]) * 0.5, (along[i] + along[i + 1]) * 0.5);
            LAMPS_Z.iter().any(|l| (z - l).abs() < 0.024 && (x.abs() - 1.03).abs() < 0.024)
        });
        for l in LAMPS_Z {
            if l > a && l < b {
                for x in [-1.03f32, 1.03] {
                    can(m, v3(x, lounge_ceiling(x) + up(x).1 * lift(l), l), 0.0215);
                    m.paint(HEADLINER).grain(0);
                }
            }
        }
        // behind the joint
        if jb {
            m.paint(HEADLINER).tint(0.86);
            let more: Vec<f32> = Vec::new();
            let wide = samples(-1.578, 1.578, 0.16, false, false, &more);
            lattice(m, 1, wide.len() - 1, false, |i, j| {
                let x = wide[j];
                let n = up(x);
                v3(x + n.0 * 0.019, lounge_ceiling(x) + n.1 * 0.019, b - 0.022 + 0.044 * i as f32)
            }, |_| DOWN);
        }
    }
}

// A wall panel on a side: upright between two heights, its ends turned back at the joints.
fn wall_panel(m: &mut Mesh, side: f32, x: f32, y0: f32, y1: f32, a: f32, b: f32, ja: bool, jb: bool) {
    let (a0, b0) = (a + if ja { 0.004 } else { 0.0 }, b - if jb { 0.004 } else { 0.0 });
    let along = samples(a0, b0, 0.9, ja, jb, &[]);
    let high = [y0, mix(y0, y1, 0.5), y1 - 0.012, y1 - 0.004, y1];
    lattice(m, along.len() - 1, high.len() - 1, false, |i, j| {
        let z = along[i];
        let mut off = 0.0;
        if ja {
            off += turned_back(z, a0) * 0.8;
        }
        if jb {
            off += turned_back(z, b0) * 0.8;
        }
        off += if j == 4 { 0.007 } else if j == 3 { 0.002 } else { 0.0 };
        v3(side * (x + off), high[j], z)
    }, |_| v3(-side, 0.0, 0.0));
}

fn lounge(m: &mut Mesh) {
    // the floor
    m.paint(PLANKS).grain(2);
    quad(m, v3(-1.87, 1.15, -3.0), v3(1.87, 1.15, -3.0), v3(1.87, 1.15, 2.165), v3(-1.87, 1.15, 2.165), UP);
    lounge_headliner(m);
    let window = thin(&form::lounge_window(), 0.002, 0.3);
    for side in [-1.0f32, 1.0] {
        // the ivory upper wall, with the window cut out of it
        m.paint(IVORY).grain(2);
        let high = |v: f32| if v < 0.6 { mix(1.96, 2.86, v / 0.6) } else { mix(2.86, 3.362, (v - 0.6) / 0.4) };
        m.cut_surface(50, 20, side < 0.0, |u, v| {
            let y = high(v);
            v3(side * wall_x(y), y, mix(-2.98, 2.15, u))
        }, |_, _, p| -(inside_of(&window, p.z, p.y) + 0.008));
        reveal(m, side, &window, true, |y, _| wall_x(y.min(3.36)), 0.03, (-0.6, 2.68));
        // mushroom panels below, over a shadow gap
        let joints = [-2.98, -1.70, -0.45, 0.80, 2.15];
        for k in 0..4 {
            m.paint(MUSHROOM).grain(1).tint(0.98 + 0.012 * (k % 3) as f32);
            wall_panel(m, side, 1.85, 1.145, 1.953, joints[k], joints[k + 1], k > 0, k < 3);
        }
        m.paint(MUSHROOM).tint(0.7);
        for k in 1..4 {
            quad(m, v3(side * 1.869, 1.145, joints[k] - 0.03), v3(side * 1.869, 1.145, joints[k] + 0.03), v3(side * 1.869, 1.958, joints[k] + 0.03), v3(side * 1.869, 1.958, joints[k] - 0.03), v3(-side, 0.0, 0.0));
        }
        quad(m, v3(side * 1.866, 1.93, -2.98), v3(side * 1.866, 1.93, 2.15), v3(side * 1.866, 1.975, 2.15), v3(side * 1.866, 1.975, -2.98), v3(-side, 0.0, 0.0));
        // the toe strip
        m.paint(GRAPHITE).grain(2);
        m.block(v3(side * 1.851, 1.161, -0.41), v3(0.014, 0.027, 5.09), 0.005, 2);
        // the cove: a lip that hides a strip of light under the headliner
        m.paint(IVORY).grain(2);
        let lip = [(1.594, 3.341), (1.55, 3.342), (1.539, 3.346), (1.533, 3.355), (1.533, 3.374), (1.536, 3.379), (1.542, 3.378), (1.546, 3.363), (1.6, 3.362)];
        run(m, v3(0.0, 0.0, -2.96), v3(0.0, 0.0, 2.13), v3(side, 0.0, 0.0), UP, &lip, |p| v3(side * (p.x * side - 1.565), p.y - 3.354, 0.0));
        m.paint(LAMP);
        quad(m, v3(side * 1.552, 3.3665, -2.94), v3(side * 1.575, 3.3665, -2.94), v3(side * 1.575, 3.3665, 2.11), v3(side * 1.552, 3.3665, 2.11), UP);
    }
}

fn arch_bulkhead(m: &mut Mesh) {
    let (fore, aft) = (-3.08, -2.95);
    let path = arch(1.08, 1.15, 3.34, 0.31, 0.045);
    let outer = room(&LOUNGE, 0.028, 1.10);
    let round = 0.03;
    m.paint(OAK).grain(1);
    ring(m, &grown(&path, round), &outer, (0.0, 2.2), fore, FORE);
    m.paint(OAK).grain(1).tint(1.02);
    ring(m, &grown(&path, round), &outer, (0.0, 2.2), aft, AFT);
    // the rounded reveal, in one piece with the faces
    m.paint(OAK).grain(3);
    let mut profile = Vec::new();
    for i in 0..4 {
        let t = i as f32 / 3.0 * TWO_PI * 0.25;
        profile.push((round * (1.0 - sin(t)), fore + round * (1.0 - cos(t))));
    }
    for i in 0..4 {
        let t = (3 - i) as f32 / 3.0 * TWO_PI * 0.25;
        profile.push((round * (1.0 - sin(t)), aft - round * (1.0 - cos(t))));
    }
    edge(m, &path, &profile, 0.0);
    // a thin nickel line inside it, and the threshold
    m.paint(NICKEL).grain(3);
    edge(m, &path, &[(0.003, -3.023), (-0.004, -3.021), (-0.0055, -3.0165), (-0.004, -3.012), (0.003, -3.01)], 0.0);
    m.paint(NICKEL).grain(0);
    m.block(v3(0.0, 1.1495, -3.0), v3(2.16, 0.013, 0.07), 0.004, 2);
}

fn door_bulkhead(m: &mut Mesh) {
    let path = arch(0.85, 1.15, 3.31, 0.22, 0.012);
    let lounge = room(&LOUNGE, 0.028, 1.10);
    let cargo = room(&CARGO, 0.028, 1.10);
    let round = 0.014;
    // the two skins, each a face and a dark side to the pocket
    m.paint(OAK).grain(1);
    ring(m, &grown(&path, round), &lounge, (0.0, 2.2), 2.125, FORE);
    m.paint(COMPOSITE).grain(1);
    ring(m, &grown(&path, round), &cargo, (0.0, 2.2), 2.275, AFT);
    m.paint(CAVITY);
    ring(m, &path, &lounge, (0.0, 2.2), 2.165, AFT);
    ring(m, &path, &cargo, (0.0, 2.2), 2.235, FORE);
    for s in [-1.0f32, 1.0] {
        quad(m, v3(s * 1.775, 1.13, 2.165), v3(s * 1.775, 1.13, 2.235), v3(s * 1.775, 3.37, 2.235), v3(s * 1.775, 3.37, 2.165), v3(-s, 0.0, 0.0));
    }
    quad(m, v3(-1.775, 3.37, 2.165), v3(1.775, 3.37, 2.165), v3(1.775, 3.37, 2.235), v3(-1.775, 3.37, 2.235), DOWN);
    // the edges of the opening
    let mut front = Vec::new();
    let mut back = Vec::new();
    for i in 0..3 {
        let t = i as f32 / 2.0 * TWO_PI * 0.25;
        front.push((round * (1.0 - sin(t)), 2.125 + round * (1.0 - cos(t))));
        back.push((round * (1.0 - sin(t)), 2.275 - round * (1.0 - cos(t))));
    }
    front.push((0.0, 2.165));
    back.push((0.0, 2.235));
    m.paint(OAK).grain(3).tint(0.94);
    edge(m, &path, &front, -1.0);
    m.paint(COMPOSITE).grain(3).tint(0.94);
    edge(m, &path, &back, 1.0);
    // the seals, the threshold and the guide in it
    m.paint(RUBBER);
    edge(m, &path, &[(0.003, 2.154), (-0.005, 2.157), (-0.005, 2.163), (0.003, 2.1665)], 0.0);
    edge(m, &path, &[(0.003, 2.2335), (-0.005, 2.237), (-0.005, 2.243), (0.003, 2.246)], 0.0);
    m.paint(ALLOY).grain(0);
    chamfer(m, v3(0.0, 1.137, 2.2), v3(3.54, 0.018, 0.072), 0.002);
    m.paint(CAVITY);
    chamfer(m, v3(0.0, 1.1462, 2.2), v3(3.5, 0.0066, 0.016), 0.001);
}

// Half the cargo bay's section as many points, from the crown down the wall to a height.
fn cargo_side(to: f32) -> Vec<(f32, f32)> {
    let mut half: Vec<(f32, f32)> = CARGO.to_vec();
    half.push((1.65, to));
    resample(&half, 0.16, false)
}

fn cargo(m: &mut Mesh) {
    m.paint(CARGO_FLOOR).grain(2);
    quad(m, v3(-1.67, 1.15, 2.235), v3(1.67, 1.15, 2.235), v3(1.67, 1.15, 6.40), v3(-1.67, 1.15, 6.40), UP);
    // the liner round from the wall over the ceiling to the wall
    let half = cargo_side(2.2);
    let mut section: Vec<(f32, f32)> = half.iter().rev().map(|p| (-p.0, p.1)).collect();
    section.pop();
    section.extend_from_slice(&half);
    let mut with: Vec<(f32, f32)> = Vec::new();
    for i in 0..section.len() {
        with.push(section[i]);
        if i + 1 < section.len() {
            // the lines that the lamps' holes lie on
            for x in [-0.844f32, -0.796, 0.796, 0.844] {
                if section[i].0 + 0.005 < x && section[i + 1].0 - 0.005 > x {
                    with.push((x, cargo_ceiling(x)));
                }
            }
        }
    }
    let n = outward(&with, false);
    let blend = 0.06;
    let into = |z: f32| {
        let t = (z - (6.36 - blend)).max(0.0).min(blend);
        blend - (blend * blend - t * t).max(0.0).sqrt()
    };
    let lamps = [3.35f32, 5.57];
    let panels = [(2.25, 3.25, false, true), (3.25, 4.60, true, true), (4.60, 5.85, true, true), (5.85, 6.36, true, false)];
    for (a, b, ja, jb) in panels {
        let (a0, b0) = (a + if ja { 0.004 } else { 0.0 }, b - if jb { 0.004 } else { 0.0 });
        let mut more = vec![3.326, 3.374, 5.546, 5.594];
        if !jb {
            more.extend_from_slice(&[6.30, 6.322, 6.338, 6.35]);
        }
        let along = samples(a0, b0, 0.6, ja, jb, &more);
        let off = |z: f32| {
            let mut o = -into(z);
            if ja {
                o += turned_back(z, a0) * 0.8;
            }
            if jb {
                o += turned_back(z, b0) * 0.8;
            }
            o
        };
        m.paint(IVORY).grain(2).tint(0.99);
        // (the section runs from left to right: its outward normal there is the other way round)
        holed(m, along.len() - 1, with.len() - 1, false, |i, j| {
            let o = off(along[i]);
            v3(with[j].0 - n[j].0 * o, with[j].1 - n[j].1 * o, along[i])
        }, |p| v3(-p.x, 2.2 - p.y, 0.0), |i, j| {
            let (x, z) = ((with[j].0 + with[j + 1].0) * 0.5, (along[i] + along[i + 1]) * 0.5);
            lamps.iter().any(|l| (z - l).abs() < 0.024 && (x.abs() - 0.82).abs() < 0.024)
        });
        for side in [-1.0f32, 1.0] {
            if jb {
                // behind the lower joint
                m.paint(CAVITY);
                quad(m, v3(side * 1.671, 1.145, b - 0.03), v3(side * 1.671, 1.145, b + 0.03), v3(side * 1.671, 2.2, b + 0.03), v3(side * 1.671, 2.2, b - 0.03), v3(-side, 0.0, 0.0));
            }
            m.paint(COMPOSITE).grain(1);
            let high = [1.145, 1.5, 1.85, 2.182, 2.19, 2.194];
            lattice(m, along.len() - 1, high.len() - 1, false, |i, j| {
                let back = if j == 5 { 0.007 } else if j == 4 { 0.002 } else { 0.0 };
                v3(side * (1.65 + off(along[i]) + back), high[j], along[i])
            }, |_| v3(-side, 0.0, 0.0));
        }
        if jb {
            m.paint(IVORY).tint(0.8);
            let wide = cargo_side(2.2);
            for side in [-1.0f32, 1.0] {
                lattice(m, 1, wide.len() - 1, false, |i, j| {
                    let p = wide[j];
                    let out = (p.0 / 1.65 * smooth(3.5, 3.0, p.1), 1.0 - smooth(3.4, 3.0, p.1) * 0.0);
                    v3(side * (p.0 + 0.017 * out.0), p.1 + 0.017 * (1.0 - smooth(3.4, 2.9, p.1)), b - 0.024 + 0.048 * i as f32)
                }, |p| v3(-p.x, 2.2 - p.y, 0.0));
            }
        }
    }
    for side in [-1.0f32, 1.0] {
        m.paint(CAVITY);
        quad(m, v3(side * 1.678, 2.17, 2.25), v3(side * 1.678, 2.17, 6.366), v3(side * 1.678, 2.215, 6.366), v3(side * 1.678, 2.215, 2.25), v3(-side, 0.0, 0.0));
        for z in lamps {
            can(m, v3(side * 0.82, cargo_ceiling(0.82), z), 0.026);
        }
    }
}

// The wall round the hatch and its frame, seen from the cargo bay.
fn hatch_surround(m: &mut Mesh) {
    let path = arch(1.05, 1.15, 3.35, 0.245, 0.012);
    let mut half: Vec<(f32, f32)> = Vec::new();
    half.extend_from_slice(&CARGO);
    m.paint(COMPOSITE).grain(1);
    ring(m, &grown(&path, 0.102), &room(&half, 0.02, 1.10), (0.0, 2.2), 6.366, FORE);
    m.paint(IVORY).grain(3);
    edge(m, &path, &[(0.112, 6.374), (0.097, 6.348), (0.088, 6.340), (0.044, 6.339), (0.034, 6.346), (0.031, 6.374)], -1.5);
    m.paint(GRAPHITE).grain(3);
    edge(m, &path, &[(0.036, 6.372), (0.031, 6.353), (0.016, 6.35), (0.011, 6.374)], -1.5);
    m.paint(RUBBER);
    edge(m, &path, &[(0.017, 6.368), (0.011, 6.356), (0.0008, 6.357), (0.0008, 6.37)], -0.5);
    m.paint(ALLOY).grain(3);
    edge(m, &path, &[(0.0045, 6.364), (0.0045, 6.398), (0.02, 6.40)], 0.0);
    // two small lamps over the opening
    for x in [-0.6f32, 0.6] {
        let at = v3(x, 3.417, 6.341);
        m.paint(TITANIUM).tint(0.8);
        washer(m, at, FORE, 0.017, 0.025, 0.008, 16);
        m.paint(LAMP);
        puck(m, at, FORE, 0.018, 0.007, 0.002, 16);
    }
}

pub fn build(m: &mut Mesh) {
    lounge(m);
    arch_bulkhead(m);
    door_bulkhead(m);
    cargo(m);
    hatch_surround(m);
}
