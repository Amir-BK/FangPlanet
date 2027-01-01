// What stands in the lounge beside the galley (SPEC.md 12): the round table, the plant, the bunk and the runner.

use fang::math::{cos, sin, Vec3, TWO_PI};

use crate::galley::{band, level};
use crate::kit::*;
use crate::shape::*;

fn table(m: &mut Mesh) {
    let (x, z) = (-1.2, -0.4);
    let at = |y: f32| v3(x, y, z);
    m.paint(ALLOY).grain(0);
    puck(m, at(1.147), UP, 0.215, 0.019, 0.005, 36);
    m.paint(NICKEL).grain(0);
    puck(m, at(1.16), UP, 0.196, 0.048, 0.009, 36);
    // the pedestal: thirty-two ribs round a darker ground
    let cross = [(0.0, 0.0), (0.17, 0.0), (0.27, 0.0105), (0.5, 0.013), (0.73, 0.0105), (0.83, 0.0)];
    let around = 32 * cross.len();
    let high = [1.19, 1.84];
    m.paint(OAK).grain(1);
    let first = lattice(m, around, high.len() - 1, true, |i, j| {
        let (f, out) = cross[i % cross.len()];
        let a = (i / cross.len()) as f32 * TWO_PI / 32.0 + f * TWO_PI / 32.0;
        let r = 0.166 + out;
        v3(x + r * cos(a), high[j], z + r * sin(a))
    }, |p| v3(p.x - x, 0.0, p.z - z));
    for k in first..m.v.len() {
        let c = m.v[k];
        let r = ((c.p.x - x) * (c.p.x - x) + (c.p.z - z) * (c.p.z - z)).sqrt();
        if r < 0.1675 {
            m.v[k].tint = 0.74;
        }
    }
    m.paint(NICKEL).grain(0);
    puck(m, at(1.82), UP, 0.205, 0.036, 0.009, 36);
    m.paint(OAK_DARK).grain(0);
    puck(m, at(1.849), UP, 0.49, 0.032, 0.012, 40);
    // the top, with its own band round the edge
    m.paint(OAK).grain(0);
    m.turned(at(1.878), UP, &[(0.0, 0.0), (0.0, 0.531), (0.0015, 0.539), (0.0056, 0.5444), (0.012, 0.549), (0.019, 0.55), (0.033, 0.55), (0.040, 0.549), (0.0464, 0.5444), (0.0505, 0.539), (0.052, 0.531)], 52);
    m.turned(at(1.878), UP, &[(0.052, 0.531), (0.052, 0.0)], 52);
}

fn plant(m: &mut Mesh) {
    let (x, z) = (-1.515, -2.315);
    let foot = v3(x, 1.15, z);
    m.paint(NICKEL).grain(0);
    washer(m, v3(x, 1.148, z), UP, 0.14, 0.181, 0.014, 28);
    m.paint(CERAMIC);
    m.turned(foot, UP, &[(0.006, 0.0), (0.006, 0.157), (0.009, 0.165), (0.018, 0.176), (0.07, 0.180), (0.30, 0.1828), (0.50, 0.187), (0.56, 0.192), (0.575, 0.1905), (0.585, 0.184), (0.587, 0.174), (0.585, 0.165), (0.57, 0.1625), (0.53, 0.161)], 28);
    m.paint(SOIL);
    lattice(m, 16, 3, true, |i, j| {
        let a = i as f32 / 16.0 * TWO_PI;
        let r = [0.162, 0.11, 0.055, 0.0][j];
        let lump = [0.0, 0.007 * chance(i as u32 + 40), 0.005 * chance(i as u32 + 70), 0.006][j];
        v3(x + r * cos(a), 1.695 + lump, z - r * sin(a))
    }, |_| UP);
    // the stem and its branches
    let stem = [(v3(-1.515, 1.68, -2.315), 0.025), (v3(-1.530, 1.96, -2.335), 0.021), (v3(-1.495, 2.22, -2.310), 0.016), (v3(-1.545, 2.48, -2.285), 0.011), (v3(-1.510, 2.76, -2.300), 0.005), (v3(-1.52, 2.9, -2.31), 0.0025)];
    m.paint(OAK_DARK).tint(0.62).grain(1);
    m.tube(&stem, 3, 7);
    let on_stem = |y: f32| {
        let mut i = 0;
        while i + 2 < stem.len() && y > stem[i + 1].0.y {
            i += 1;
        }
        stem[i].0.lerp(stem[i + 1].0, ((y - stem[i].0.y) / (stem[i + 1].0.y - stem[i].0.y)).max(0.0).min(1.0))
    };
    let kept = |p: Vec3| v3(p.x.max(-1.835).min(-1.195), p.y.min(2.99), p.z.max(-2.635).min(-1.995));
    let mut sprigs: Vec<(Vec3, Vec3, Vec3)> = Vec::new();
    for k in 0..17u32 {
        let high = 2.02 + k as f32 * 0.05;
        let a = k as f32 * 2.39996;
        let long = mix(0.29, 0.14, k as f32 / 16.0) * (0.8 + 0.3 * chance(k));
        let from = on_stem(high);
        let dir = v3(cos(a), 0.5 + 0.5 * chance(k + 20), sin(a)).normalized();
        let mid = kept(from + dir * (long * 0.55) + UP * 0.012);
        let end = kept(from + dir * long + UP * (0.03 + 0.03 * chance(k + 60)));
        m.paint(OAK_DARK).tint(0.68).grain(1);
        m.tube(&[(from, 0.0065), (mid, 0.0042), (end, 0.002)], 2, 4);
        sprigs.push((from, mid, end));
    }
    sprigs.push((on_stem(2.6), on_stem(2.76), v3(-1.52, 2.93, -2.31)));
    // leaves in pairs along the outer part of each
    let mut n = 0u32;
    for (from, mid, end) in sprigs {
        for i in 0..19 {
            n += 1;
            let t = 0.22 + 0.78 * i as f32 / 18.0;
            let p = if t < 0.55 { from.lerp(mid, t / 0.55) } else { mid.lerp(end, (t - 0.55) / 0.45) };
            let way = (end - from).normalized();
            let side = way.cross(UP).normalized();
            let turn = i as f32 * 2.2 + chance(n) * 1.5;
            let aside = side * cos(turn) + way.cross(side).normalized() * sin(turn);
            let along = (way * (0.5 + 0.5 * chance(n + 500)) + aside * 0.8 + UP * (chance(n + 900) - 0.35) * 0.5).normalized();
            let long = 0.062 + 0.042 * chance(n + 1300);
            let wide = 0.0105 + 0.0055 * chance(n + 1700);
            let across = along.cross(UP + aside * (chance(n + 2100) - 0.5)).normalized();
            let normal = across.cross(along).normalized();
            let tip = kept(p + along * long - normal * 0.006);
            let half = p + along * (long * 0.5);
            let (l, r, c) = (kept(half - across * wide), kept(half + across * wide), kept(half - normal * 0.004));
            let shade = 0.88 + 0.24 * chance(n + 2500);
            m.paint(LEAF).tint(shade);
            m.tri(p, c, l);
            m.tri(p, r, c);
            m.tri(l, c, tip);
            m.tri(c, r, tip);
            let d = normal * -0.0007;
            m.paint(LEAF_UNDER).tint(shade);
            m.tri(p + d, l + d, c + d);
            m.tri(p + d, c + d, r + d);
            m.tri(l + d, tip + d, c + d);
            m.tri(c + d, tip + d, r + d);
        }
    }
}

// A drawer under the bunk, with its slot to pull it by.
fn drawer(m: &mut Mesh, z: f32) {
    m.paint(OAK).grain(2);
    chamfer(m, v3(0.9265, 1.325, z), v3(0.023, 0.195, 0.914), 0.01);
    m.paint(CAVITY);
    chamfer(m, v3(0.916, 1.383, z), v3(0.008, 0.018, 0.165), 0.0038);
    let rim = round_rect(z, 1.383, 0.17, 0.023, 0.0115, 2);
    let line: Vec<Vec3> = rim.iter().map(|p| v3(0.9135, p.1, p.0)).collect();
    m.paint(NICKEL).grain(2);
    cord(m, &line, 0.003, 4, true);
}

fn throw(m: &mut Mesh) {
    // over the mattress from the wall side and down its inner edge (x, y)
    let lie = [(1.838, 1.7045), (1.6, 1.706), (1.3, 1.705), (1.05, 1.706), (0.975, 1.7055), (0.94, 1.699), (0.917, 1.683), (0.9085, 1.65), (0.906, 1.60), (0.903, 1.545)];
    let along = resample(&lie, 0.07, false);
    let normals = outward(&along, false);
    let (n, wide) = (along.len(), 14);
    let place = |i: usize, z: f32, lift: f32| {
        let (x, y) = along[i];
        let (nx, ny) = normals[i];
        let t = i as f32 / (n - 1) as f32;
        let wave = 0.0045 * (1.0 + sin(z * 29.0 + t * 9.0)) * 0.5 + 0.004 * (1.0 + sin(z * 13.0 - t * 17.0)) * 0.5;
        let hem = if i + 1 == n { 0.014 * sin(z * 17.0) } else { 0.0 };
        v3(x + nx * (lift + wave), y + ny * (lift + wave) + hem, z + 0.012 * (1.0 - t) * sin(t * 7.0))
    };
    let (z0, z1) = (-0.025, 0.555);
    let first = m.v.len();
    m.paint(THROW).grain(0);
    // the top, the under side, and the strips that close its two sides and its ends
    lattice(m, n - 1, wide, false, |i, j| place(i, mix(z0, z1, j as f32 / wide as f32), 0.012), |p| v3(0.95 - p.x, p.y - 1.5, 0.0));
    lattice(m, n - 1, 5, false, |i, j| place(i, mix(z0, z1, j as f32 / 5.0), 0.001), |p| v3(p.x - 0.95, 1.5 - p.y, 0.0));
    for (z, way) in [(z0, FORE), (z1, AFT)] {
        for i in 0..n - 1 {
            quad(m, place(i, z, 0.001), place(i + 1, z, 0.001), place(i + 1, z, 0.012), place(i, z, 0.012), way);
        }
    }
    for (i, way) in [(0, RIGHT), (n - 1, DOWN)] {
        for j in 0..wide {
            let (a, b) = (mix(z0, z1, j as f32 / wide as f32), mix(z0, z1, (j + 1) as f32 / wide as f32));
            quad(m, place(i, a, 0.001), place(i, b, 0.001), place(i, b, 0.012), place(i, a, 0.012), way);
        }
    }
    // two woven stripes near the hem
    for k in first..m.v.len() {
        let y = m.v[k].p.y;
        if y < 1.645 && y > 1.59 {
            m.v[k].tint = 0.86;
        }
    }
    // the fringe
    m.paint(THROW).tint(0.9);
    for k in 0..44u32 {
        let z = z0 + 0.006 + (z1 - z0 - 0.012) * k as f32 / 43.0;
        let top = place(n - 1, z, 0.006);
        let end = top + v3(-0.004 * chance(k), -0.032 - 0.007 * chance(k + 99), 0.007 * (chance(k + 199) - 0.5));
        cord(m, &[top + UP * 0.004, end], 0.0024, 3, false);
    }
}

fn bunk(m: &mut Mesh) {
    let (x, z) = (1.385, 0.825);
    m.paint(OAK_DARK).grain(2);
    chamfer(m, v3(1.425, 1.211, z), v3(0.77, 0.122, 1.79), 0.018);
    m.paint(OAK).grain(2);
    m.block(v3(1.391, 1.325, z), v3(0.918, 0.286, 1.95), 0.045, 2);
    m.paint(OAK_DARK).grain(2);
    chamfer(m, v3(0.938, 1.325, z), v3(0.022, 0.215, 1.904), 0.003);
    drawer(m, 0.340);
    drawer(m, 1.310);
    m.paint(OAK_DARK).grain(2);
    m.block(v3(x, 1.475, z), v3(0.9, 0.045, 1.92), 0.021, 1);
    // the mattress and its fitted cover
    m.paint(LINEN).grain(2);
    pad(m, v3(x, 1.590, z), v3(0.91, 0.205, 1.92), 0.077, 2, [1, 1, 1], |p| p);
    let bend = |p: Vec3| {
        let up = smooth(0.0, 0.03, p.y);
        v3(p.x, p.y - up * 0.003 * (1.0 + sin(p.x * 17.0) * sin(p.z * 9.0)), p.z)
    };
    m.paint(LINEN).grain(2).tint(1.035);
    pad(m, v3(x, 1.667, z), v3(0.92, 0.075, 1.93), 0.034, 2, [6, 1, 10], bend);
    let welt = resample(&round_rect(x, z, 0.92 - 0.018, 1.93 - 0.018, 0.028, 4), 0.25, true);
    let line: Vec<Vec3> = welt.iter().map(|p| v3(p.0, 1.667 + 0.0375 - 0.0085, p.1)).collect();
    m.paint(LINEN).tint(0.9);
    cord(m, &line, 0.0045, 4, true);
    // the pillow: plump in the middle, thin at its seam, a shallow hollow where the head was
    let h = v3(0.355, 0.0925, 0.215);
    let mid = v3(1.39, 1.792, 1.493);
    let soft = |p: Vec3| {
        let (a, b) = (p.x / h.x, p.z / h.z);
        let full = (1.0 - 0.55 * a * a * a * a) * (1.0 - 0.5 * b * b * b * b);
        let dent = 0.028 * hump(p.x, 0.15) * hump(p.z, 0.1) * smooth(0.0, 0.05, p.y);
        let y = if p.y > 0.0 { p.y * full } else { p.y * (0.55 + 0.45 * full) };
        v3(p.x * (1.0 + 0.035 * b * b - 0.035), y - dent, p.z * (1.0 + 0.05 * a * a - 0.05))
    };
    m.paint(PILLOW).grain(0);
    pad(m, mid, h * 2.0, 0.086, 3, [8, 1, 5], soft);
    let seam = resample(&round_rect(0.0, 0.0, h.x * 2.0 - 0.0, h.z * 2.0 - 0.0, 0.08, 5), 0.06, true);
    let line: Vec<Vec3> = seam.iter().map(|p| {
        // on the pad's rounded side at mid height
        let (dx, dz) = (p.0.abs() - (h.x - 0.086), p.1.abs() - (h.z - 0.086));
        let (mut px, mut pz) = (p.0, p.1);
        if dx > 0.0 && dz > 0.0 {
            let l = (dx * dx + dz * dz).sqrt().max(1.0e-5);
            px = p.0.signum() * (h.x - 0.086 + dx / l * 0.086);
            pz = p.1.signum() * (h.z - 0.086 + dz / l * 0.086);
        }
        mid + soft(v3(px, 0.0, pz)) * 1.004
    }).collect();
    m.paint(PILLOW).tint(0.88);
    cord(m, &line, 0.0045, 4, true);
    throw(m);
}

fn runner(m: &mut Mesh) {
    let inner = round_rect(0.09, -0.34, 1.02 - 0.064, 4.56 - 0.064, 0.012, 3);
    m.paint(RUNNER).grain(2);
    level(m, &inner, 1.158);
    m.paint(RUNNER).tint(0.86).grain(2);
    band(m, &inner, &[(0.0, 1.158), (0.005, 1.1625), (0.018, 1.1635), (0.027, 1.1625), (0.031, 1.1575), (0.032, 1.149)], |_| UP);
}

pub fn build(m: &mut Mesh) {
    table(m);
    plant(m);
    bunk(m);
    runner(m);
}
