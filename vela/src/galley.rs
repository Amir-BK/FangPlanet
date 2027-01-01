// The galley (SPEC.md 12.4): joinery with one countertop, a sink with its tap and a cooking surface.

use fang::math::{atan2, cos, sin, Vec3, TWO_PI};

use crate::kit::*;
use crate::shape::*;

// A profile of (outwards, height) carried round an outline in the floor's plane (x, z).
pub fn band<O: Fn(Vec3) -> Vec3>(m: &mut Mesh, outline: &[(f32, f32)], profile: &[(f32, f32)], out: O) {
    let n = outward(outline, true);
    let path: Vec<Vec3> = outline.iter().map(|p| v3(p.0, 0.0, p.1)).collect();
    let side: Vec<Vec3> = n.iter().map(|p| v3(p.0, 0.0, p.1)).collect();
    let up = vec![UP; path.len()];
    sweep(m, &path, &side, &up, profile, true, out);
}

// A flat shape in the floor's plane, facing up.
pub fn level(m: &mut Mesh, outline: &[(f32, f32)], y: f32) {
    let pts: Vec<Vec3> = outline.iter().map(|p| v3(p.0, y, p.1)).collect();
    fill(m, &pts, UP);
}

const ROUND: f32 = 0.02;
const COUNTER: f32 = 2.055;

fn counter(m: &mut Mesh) {
    // in plan: the flat of the top, which the rounded edge goes round, and the sink's opening
    let flat = round_rect(1.398, -1.425, 0.928 - 2.0 * ROUND, 2.11 - 2.0 * ROUND, 0.035, 3);
    let hole = round_rect(1.42, -1.955, 0.475, 0.55, 0.065, 4);
    m.paint(IVORY).grain(2);
    // the ends of the top are whole, only the stretch with the sink is cut to its hole
    let (x0, x1) = (1.398 - 0.444, 1.398 + 0.444);
    // (underneath the hole is wider, so that no corner of it shows inside the bowl)
    for (y, up, lip) in [(COUNTER, true, -0.003), (1.995, false, -0.025)] {
        for (z, far) in [(-2.33f32, -1.0f32), (-1.58, 1.0)] {
            let mut end: Vec<(f32, f32)> = flat.iter().cloned().filter(|p| (p.1 - z) * far > 0.0).collect();
            end.push((x0, z));
            end.push((x1, z));
            let c = (1.398, -1.425 + far * 0.9);
            end.sort_by(|a, b| atan2(a.1 - c.1, a.0 - c.0).partial_cmp(&atan2(b.1 - c.1, b.0 - c.0)).unwrap_or(std::cmp::Ordering::Equal));
            let pts: Vec<Vec3> = end.iter().map(|p| v3(p.0, y, p.1)).collect();
            fill(m, &pts, if up { UP } else { DOWN });
        }
        m.cut_surface(14, 14, up, |u, v| v3(mix(x0, x1, u), y, mix(-2.33, -1.58, v)), |_, _, p| lip - inside_of(&hole, p.x, p.z));
    }
    let mut edge = Vec::new();
    for i in 0..4 {
        let t = i as f32 / 3.0 * TWO_PI * 0.25;
        edge.push((ROUND * sin(t), COUNTER - ROUND * (1.0 - cos(t))));
    }
    for i in 0..4 {
        let t = i as f32 / 3.0 * TWO_PI * 0.25;
        edge.push((ROUND * cos(t), 1.995 + ROUND * (1.0 - sin(t))));
    }
    edge.push((-0.004, 1.9952));
    band(m, &flat, &edge, |p| v3((p.x - 1.398) * 2.0, (p.y - 2.025) * 20.0, p.z + 1.425));
    // the sink: a thin raised lip, the bowl, its floor and the drain
    m.paint(NICKEL).grain(0);
    let bowl = [(0.013, 2.054), (0.009, 2.0615), (0.001, 2.0615), (-0.004, 2.057), (-0.006, 2.04), (-0.008, 1.93), (-0.012, 1.903), (-0.022, 1.887), (-0.036, 1.88), (-0.05, 1.879)];
    band(m, &hole, &bowl, |p| v3((1.42 - p.x) * 3.0, 1.0, (-1.955 - p.z) * 3.0));
    let floor = round_rect(1.42, -1.955, 0.375, 0.45, 0.015, 4);
    level(m, &floor, 1.879);
    m.paint(ALLOY);
    washer(m, v3(1.48, 1.8785, -1.955), UP, 0.02, 0.032, 0.007, 16);
    m.paint(CAVITY);
    puck(m, v3(1.48, 1.875, -1.955), UP, 0.021, 0.0075, 0.001, 12);
    // the backsplash
    m.paint(IVORY).grain(2);
    m.block(v3(1.828, 2.103, -1.425), v3(0.038, 0.105, 2.056), 0.016, 2);
}

fn tap(m: &mut Mesh) {
    let z = -1.955;
    m.paint(NICKEL).grain(1);
    puck(m, v3(1.735, 2.053, z), UP, 0.034, 0.045, 0.006, 20);
    puck(m, v3(1.735, 2.096, z), UP, 0.021, 0.075, 0.003, 14);
    let path: Vec<(Vec3, f32)> = [(1.735, 2.12), (1.735, 2.265), (1.715, 2.355), (1.645, 2.405), (1.555, 2.398), (1.495, 2.340), (1.495, 2.275)].iter().map(|p| (v3(p.0, p.1, z), 0.016)).collect();
    m.tube(&path, 4, 12);
    puck(m, v3(1.495, 2.258, z), UP, 0.019, 0.026, 0.004, 14);
    m.paint(CAVITY);
    puck(m, v3(1.495, 2.253, z), UP, 0.011, 0.008, 0.001, 10);
    // the lever, towards the stern
    m.paint(NICKEL).grain(2);
    m.bar(v3(1.735, 2.14, z + 0.012), v3(1.735, 2.14, z + 0.046), 0.013, 14);
    m.bar(v3(1.735, 2.14, z + 0.043), v3(1.72, 2.158, z + 0.118), 0.0072, 10);
}

fn cooking(m: &mut Mesh) {
    let (cx, cz) = (1.395, -0.915);
    let glass = round_rect(cx, cz, 0.555, 0.68, 0.045, 3);
    m.paint(SCREEN);
    level(m, &glass, 2.064);
    band(m, &glass, &[(0.0, 2.064), (0.0028, 2.0625), (0.0035, 2.054)], |p| v3(p.x - cx, 0.2, p.z - cz));
    // the two burners' thin rings
    m.paint(ALLOY).grain(0);
    for (x, z, r) in [(1.365f32, -1.085f32, 0.125f32), (1.45, -0.755, 0.105)] {
        let ring: Vec<(f32, f32)> = (0..32).map(|i| {
            let a = i as f32 / 32.0 * TWO_PI;
            (x + r * cos(a), z + r * sin(a))
        }).collect();
        band(m, &ring, &[(-0.0018, 2.0638), (0.0, 2.0684), (0.0018, 2.0638)], |_| UP);
    }
    m.paint(NICKEL).grain(0);
    puck(m, v3(1.19, 2.062, -0.67), UP, 0.026, 0.012, 0.004, 18);
    m.paint(CAVITY);
    chamfer(m, v3(1.176, 2.0775, -0.67), v3(0.018, 0.004, 0.004), 0.0015);
}

fn cabinet(m: &mut Mesh) {
    m.paint(OAK_DARK).grain(2);
    chamfer(m, v3(1.455, 1.208, -1.425), v3(0.79, 0.116, 1.99), 0.018);
    // the body: low and whole, above that round the sink's bowl
    m.paint(OAK).grain(2);
    chamfer(m, v3(1.407, 1.545, -1.425), v3(0.866, 0.638, 2.012), 0.012);
    chamfer(m, v3(1.067, 1.925, -1.425), v3(0.186, 0.146, 2.012), 0.008);
    chamfer(m, v3(1.762, 1.925, -1.425), v3(0.156, 0.146, 2.012), 0.008);
    chamfer(m, v3(1.42, 1.925, -2.342), v3(0.54, 0.144, 0.176), 0.008);
    chamfer(m, v3(1.42, 1.925, -1.03), v3(0.54, 0.144, 1.218), 0.008);
    // the end panels, grain upright
    m.grain(1);
    for z in [-2.448f32, -0.402] {
        m.block(v3(1.405, 1.615, z), v3(0.865, 0.768, 0.04), 0.018, 2);
    }
    // the shadow under the counter's edge, and behind the drawers
    m.paint(OAK_DARK).grain(2);
    chamfer(m, v3(1.03, 1.9855, -1.425), v3(0.152, 0.019, 2.064), 0.004);
    chamfer(m, v3(0.9785, 1.6045, -1.425), v3(0.021, 0.747, 2.006), 0.003);
    // three drawers in each of two bays, each with a slim nickel edge to its finger channel
    for (a, b) in [(-2.425f32, -1.4285f32), (-1.4215, -0.425)] {
        for y in [1.355f32, 1.605, 1.852] {
            m.paint(OAK).grain(2).tint(0.99 + 0.02 * chance((y * 100.0) as u32));
            chamfer(m, v3(0.963, y, (a + b) * 0.5), v3(0.034, 0.232, b - a), 0.009);
        }
        m.paint(NICKEL).grain(2);
        for y in [1.4795f32, 1.7285] {
            chamfer(m, v3(0.962, y, (a + b) * 0.5), v3(0.012, 0.0045, b - a - 0.03), 0.0018);
        }
    }
}

pub fn build(m: &mut Mesh) {
    cabinet(m);
    counter(m);
    tap(m);
    cooking(m);
}
