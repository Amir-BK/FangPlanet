// The pilot's chair and the two jump seats (SPEC.md 13.1 and 13.3).

use fang::math::{cos, sin, Vec3, TWO_PI};

use crate::kit::*;
use crate::shape::*;

// The chair's back, section by section: height, half-width, front z, rear z, how square the section is (the spec's table, closed below and above).
const BACK: [(f32, f32, f32, f32, f32); 13] = [
    (1.405, 0.03, -5.70, -5.60, 2.0),
    (1.414, 0.15, -5.785, -5.525, 2.2),
    (1.43, 0.225, -5.82, -5.49, 2.4),
    (1.52, 0.30, -5.81, -5.41, 2.8),
    (1.65, 0.354, -5.77, -5.355, 3.1),
    (1.82, 0.365, -5.69, -5.325, 3.2),
    (2.02, 0.335, -5.625, -5.29, 3.2),
    (2.18, 0.305, -5.565, -5.265, 3.0),
    (2.29, 0.271, -5.52, -5.255, 2.7),
    (2.34, 0.22, -5.465, -5.265, 2.3),
    (2.362, 0.17, -5.44, -5.278, 2.2),
    (2.374, 0.10, -5.41, -5.30, 2.0),
    (2.378, 0.01, -5.375, -5.345, 2.0),
];

#[derive(Clone, Copy)]
struct Back {
    w: f32,
    zc: f32,
    d: f32,
    n: f32,
}

fn back(y: f32) -> Back {
    let mut of = [[(0.0f32, 0.0f32); 13]; 4];
    for (i, s) in BACK.iter().enumerate() {
        of[0][i] = (s.0, s.1);
        of[1][i] = (s.0, s.2);
        of[2][i] = (s.0, s.3);
        of[3][i] = (s.0, s.4);
    }
    let (w, front, rear, n) = (curve(&of[0], y), curve(&of[1], y), curve(&of[2], y), curve(&of[3], y));
    Back { w: w, zc: (front + rear) * 0.5, d: (rear - front) * 0.5, n: n }
}
// How far the shell's front is hollowed out, for the upholstery to lie in.
fn hollow(x: f32, w: f32, y: f32) -> f32 {
    0.062 * smooth(0.97, 0.72, x.abs() / w) * smooth(1.45, 1.54, y) * smooth(2.32, 2.23, y)
}
// The depth of the section at a distance from its middle line, as a part of its half-depth.
fn reach(b: &Back, x: f32) -> f32 {
    pow(1.0 - pow((x / b.w).abs().min(1.0), b.n), 1.0 / b.n)
}
fn rear_z(x: f32, y: f32) -> f32 {
    let b = back(y);
    b.zc + b.d * reach(&b, x)
}
fn front_z(x: f32, y: f32) -> f32 {
    let b = back(y);
    b.zc - b.d * reach(&b, x) + hollow(x, b.w, y)
}

fn shell(m: &mut Mesh) {
    let mut ys = vec![1.405, 1.409, 1.416, 1.43];
    let mut y = 1.46;
    while y < 2.15 {
        ys.push(y);
        y += 0.05;
    }
    for y in [2.15, 2.166, 2.178, 2.19, 2.203, 2.216, 2.228, 2.24, 2.258, 2.285, 2.31, 2.33, 2.344, 2.356, 2.365, 2.372, 2.378] {
        ys.push(y);
    }
    let high = |v: f32| {
        let t = v * (ys.len() - 1) as f32;
        let k = (t as usize).min(ys.len() - 2);
        mix(ys[k], ys[k + 1], t - k as f32)
    };
    let place = |turn: f32, y: f32| {
        let b = back(y);
        let (c, s) = (cos(turn), sin(turn));
        let p = |v: f32| if v < 0.0 { -pow(-v, 2.0 / b.n) } else { pow(v, 2.0 / b.n) };
        let x = b.w * p(c);
        v3(x, y, b.zc + b.d * p(s) + if s < 0.0 { hollow(x, b.w, y) } else { 0.0 })
    };
    let slot = round_rect(0.0, 2.203, 0.254, 0.062, 0.029, 5);
    // the lower rear is dark, up to a line that falls away at the sides
    let line = |x: f32| 1.745 - 0.085 * pow((x / 0.34).abs(), 4.0);
    let nv = ys.len() - 1;
    let rear = |u: f32, v: f32| place(u * TWO_PI * 0.5, high(v));
    let open = |p: Vec3| -inside_of(&slot, p.x, p.y);
    m.paint(IVORY).grain(1);
    m.cut_surface(30, nv, true, rear, |_, _, p| open(p).min(p.y - line(p.x)));
    m.paint(GRAPHITE).grain(1);
    m.cut_surface(30, nv, true, rear, |_, _, p| line(p.x) - p.y);
    m.paint(IVORY).grain(1);
    m.surface(18, nv, true, |u, v| place((1.0 + u) * TWO_PI * 0.5, high(v)));
    // the welt between the two colours
    let mut along = Vec::new();
    for i in 0..29 {
        // (round the rear, by the angle)
        let turn = (i as f32 / 28.0) * TWO_PI * 0.5;
        let mut y = 1.72;
        for _ in 0..8 {
            y = line(place(turn, y).x);
        }
        let p = place(turn, y);
        let b = back(y);
        let out = v3(p.x / (b.w * b.w), 0.0, (p.z - b.zc) / (b.d * b.d)).normalized();
        along.push(p + out * 0.0015);
    }
    m.paint(RUBBER);
    cord(m, &along, 0.0042, 4, false);
    // the handle's slot: an ivory return, dark walls and a floor
    let n = outward(&slot, true);
    let at = |i: usize, off: f32, back_by: f32| {
        let (x, y) = (slot[i].0 + n[i].0 * off, slot[i].1 + n[i].1 * off);
        v3(x, y, rear_z(x, y) + back_by)
    };
    let around = slot.len();
    let lip = [(0.015, -0.001), (0.012, 0.004), (0.006, 0.0062), (0.0015, 0.0045), (-0.001, -0.001)];
    m.paint(IVORY).grain(0);
    lattice(m, around, lip.len() - 1, true, |i, j| at(i, lip[j].0, lip[j].1), |p| v3(-p.x, (2.203 - p.y) * 2.0, 0.3));
    m.paint(CAVITY);
    let walls = [(-0.001, -0.001), (-0.002, -0.02), (-0.006, -0.037), (-0.012, -0.039)];
    lattice(m, around, walls.len() - 1, true, |i, j| at(i, walls[j].0, walls[j].1), |p| v3(-p.x, (2.203 - p.y) * 3.0, 0.05));
    let floor: Vec<Vec3> = (0..around).map(|i| at(i, -0.012, -0.039)).collect();
    fill(m, &floor, AFT);
}

// The leather that lies in the shell's hollow.
fn upholstery(m: &mut Mesh) {
    let (low, high) = (1.50, 2.275);
    let place = |s: f32, t: f32, lift: f32| {
        let y = mix(low, high, t);
        let b = back(y);
        // corners drawn in, above and below
        let round = pow((1.0 - pow((2.0 * t - 1.0).abs(), 7.0)).max(0.0), 0.3);
        let half = b.w * 0.81 * (0.55 + 0.45 * round);
        let x = s * half;
        let near = ((1.0 - s.abs()) * half).min(t.min(1.0 - t) * (high - low));
        let k = (near / 0.05).max(0.0).min(1.0);
        let edge = (1.0 - (1.0 - k) * (1.0 - k)).max(0.0).sqrt();
        let mut thick = 0.066;
        thick += 0.026 * hump(s.abs() - 0.73, 0.16) * smooth(0.86, 0.6, t);
        thick -= 0.016 * hump(s.abs() - 0.47, 0.055) * smooth(0.74, 0.68, t);
        thick -= 0.013 * hump(t - 0.71, 0.022);
        thick += 0.008 * hump(s, 0.3) * hump(t - 0.3, 0.12);
        v3(x, y, front_z(x, y) + 0.004 - thick * edge - lift)
    };
    let across = [-1.0, -0.985, -0.95, -0.9, -0.84, -0.77, -0.70, -0.62, -0.54, -0.50, -0.47, -0.44, -0.40, -0.31, -0.18, 0.0, 0.18, 0.31, 0.40, 0.44, 0.47, 0.50, 0.54, 0.62, 0.70, 0.77, 0.84, 0.9, 0.95, 0.985, 1.0];
    let up = [0.0, 0.008, 0.02, 0.04, 0.065, 0.1, 0.16, 0.23, 0.31, 0.40, 0.49, 0.58, 0.65, 0.685, 0.71, 0.735, 0.77, 0.83, 0.89, 0.93, 0.955, 0.975, 0.99, 1.0];
    m.paint(LEATHER).grain(1);
    lattice(m, across.len() - 1, up.len() - 1, false, |i, j| place(across[i], up[j], 0.0), |_| FORE);
    m.paint(LEATHER).tint(0.72).grain(1);
    for s in [-0.47f32, 0.47] {
        let line: Vec<Vec3> = (0..15).map(|i| place(s, mix(0.035, 0.70, i as f32 / 14.0), 0.0005)).collect();
        cord(m, &line, 0.0034, 4, false);
    }
    let line: Vec<Vec3> = (0..19).map(|i| place(mix(-0.95, 0.95, i as f32 / 18.0), 0.71, 0.0008)).collect();
    cord(m, &line, 0.0034, 4, false);
    // round the edge
    let mut rim = Vec::new();
    for i in 0..16 {
        rim.push(place(0.97, mix(0.02, 0.98, i as f32 / 15.0), 0.002));
    }
    for i in 1..8 {
        rim.push(place(mix(0.97, -0.97, i as f32 / 8.0), 0.988, 0.002));
    }
    for i in 0..16 {
        rim.push(place(-0.97, mix(0.98, 0.02, i as f32 / 15.0), 0.002));
    }
    for i in 1..8 {
        rim.push(place(mix(-0.97, 0.97, i as f32 / 8.0), 0.012, 0.002));
    }
    cord(m, &rim, 0.0036, 4, true);
}

// A leather cushion: a rounded pad with a welt round its top. `dent` is how deep the sitter's hollow is, `sides` how high the bolsters.
fn cushion(m: &mut Mesh, mid: Vec3, size: Vec3, r: f32, dent: f32, sides: f32, cells: [usize; 3]) {
    let h = size * 0.5;
    let bend = |p: Vec3| {
        let up = smooth(0.0, h.y, p.y);
        let hollow = -dent * hump(p.x, h.x * 0.45) * hump(p.z, h.z * 0.6);
        let bolster = sides * hump(p.x.abs() - h.x * 0.76, h.x * 0.17);
        v3(p.x, p.y + up * (hollow + bolster), p.z)
    };
    m.paint(LEATHER).grain(2);
    pad(m, mid, size, r, 2, cells, bend);
    // the welt, on the top's rounded edge
    let welt = round_rect(0.0, 0.0, size.x - r * 0.62, size.z - r * 0.62, r * 0.75, 4);
    let line: Vec<Vec3> = resample(&welt, 0.08, true).iter().map(|q| mid + bend(v3(q.0 * 1.006, h.y - r * 0.27 + 0.0012, q.1 * 1.006))).collect();
    m.paint(LEATHER).tint(0.72);
    cord(m, &line, 0.0034, 4, true);
}

fn base(m: &mut Mesh) {
    let z = -5.75;
    m.paint(NICKEL).grain(0);
    washer(m, v3(0.0, 1.147, z), UP, 0.246, 0.315, 0.033, 28);
    for i in 0..8 {
        let a = (i as f32 + 0.5) / 8.0 * TWO_PI;
        m.paint(ALLOY);
        puck(m, v3(0.28 * cos(a), 1.176, z + 0.28 * sin(a)), UP, 0.011, 0.01, 0.003, 6);
    }
    m.paint(GRAPHITE);
    washer(m, v3(0.0, 1.148, z), UP, 0.148, 0.249, 0.05, 20);
    m.paint(ALLOY).grain(1);
    m.turned(v3(0.0, 1.15, z), UP, &[(0.0, 0.165), (0.052, 0.165), (0.052, 0.165), (0.064, 0.152), (0.064, 0.152), (0.2, 0.152), (0.2, 0.152), (0.215, 0.14), (0.215, 0.14), (0.215, 0.0)], 20);
    for y in [1.255, 1.318] {
        m.paint(GRAPHITE);
        washer(m, v3(0.0, y, z), UP, 0.148, 0.16, 0.016, 20);
    }
    m.paint(NICKEL).grain(1);
    puck(m, v3(0.0, 1.30, z), UP, 0.109, 0.16, 0.008, 20);
    // the cradle
    m.paint(GRAPHITE).grain(0);
    m.block(v3(0.0, 1.45, z), v3(0.43, 0.085, 0.41), 0.036, 1);
    // two dampers with their springs, and the links between them
    let back = z + 0.11;
    for s in [-1.0f32, 1.0] {
        let x = s * 0.172;
        m.paint(ALLOY).grain(1);
        puck(m, v3(x, 1.205, back), UP, 0.023, 0.095, 0.004, 10);
        m.paint(NICKEL).grain(1);
        puck(m, v3(x, 1.29, back), UP, 0.0125, 0.13, 0.002, 8);
        m.paint(ALLOY);
        for y in [1.218, 1.392] {
            washer(m, v3(x, y, back), UP, 0.012, 0.033, 0.01, 10);
        }
        let spring: Vec<Vec3> = (0..46).map(|i| {
            let t = i as f32 / 45.0;
            let a = t * 5.0 * TWO_PI;
            v3(x + 0.027 * cos(a), mix(1.228, 1.394, t), back + 0.027 * sin(a))
        }).collect();
        m.paint(NICKEL);
        cord(m, &spring, 0.0048, 4, false);
    }
    for y in [1.205, 1.418] {
        m.paint(ALLOY).grain(0);
        m.bar(v3(-0.205, y, back), v3(0.205, y, back), 0.017, 8);
        for x in [-0.207f32, -0.14, 0.14, 0.207] {
            m.paint(NICKEL);
            m.bar(v3(x - 0.008, y, back), v3(x + 0.008, y, back), 0.024, 8);
        }
    }
}

fn arms(m: &mut Mesh) {
    for s in [-1.0f32, 1.0] {
        // the shell's wing that carries the arm
        m.paint(IVORY).grain(1);
        pad(m, v3(s * 0.328, 1.678, -5.70), v3(0.07, 0.26, 0.31), 0.032, 2, [1, 4, 3], |p| {
            let low = smooth(0.06, -0.13, p.y);
            v3(p.x - s * low * 0.05, p.y, p.z * (1.0 - 0.35 * low) - p.y * 0.28)
        });
        m.paint(IVORY).grain(2);
        m.block(v3(s * 0.353, 1.778, -5.815), v3(0.143, 0.042, 0.395), 0.019, 2);
        cushion(m, v3(s * 0.354, 1.828, -5.815), v3(0.135, 0.083, 0.38), 0.035, -0.006, 0.0, [2, 1, 4]);
        m.paint(ALLOY).grain(0);
        puck(m, v3(s * 0.285, 1.733, -5.57), v3(s, 0.0, 0.0), 0.044, 0.086, 0.01, 14);
        m.paint(NICKEL);
        puck(m, v3(s * 0.366, 1.733, -5.57), v3(s, 0.0, 0.0), 0.017, 0.012, 0.003, 12);
    }
    // the sidestick on the right
    let foot = v3(0.354, 1.866, -5.94);
    m.paint(NICKEL).grain(1);
    washer(m, foot, UP, 0.03, 0.044, 0.021, 16);
    m.paint(RUBBER);
    m.turned(foot, UP, &[(0.008, 0.033), (0.022, 0.032), (0.028, 0.022), (0.036, 0.025), (0.042, 0.016), (0.046, 0.019), (0.052, 0.009)], 14);
    let lean = v3(0.0, 1.0, 0.176).normalized();
    let from = foot + lean * 0.046;
    m.paint(GRAPHITE).grain(1);
    m.turned(from, lean, &[(0.0, 0.013), (0.018, 0.0135), (0.032, 0.0225), (0.062, 0.020), (0.095, 0.0235), (0.118, 0.0225), (0.13, 0.017), (0.136, 0.009), (0.137, 0.0)], 14);
    m.paint(NICKEL);
    puck(m, from + lean * 0.108 + v3(0.0, -0.005, 0.017), v3(0.0, 0.17, 0.985).normalized(), 0.009, 0.01, 0.003, 12);
    // the throttle on the left: a slot and its tab
    m.paint(CAVITY);
    m.block(v3(-0.354, 1.869, -5.855), v3(0.024, 0.012, 0.115), 0.005, 2);
    m.paint(NICKEL).grain(0);
    m.block(v3(-0.354, 1.884, -5.878), v3(0.034, 0.026, 0.022), 0.008, 2);
}

fn headrest(m: &mut Mesh) {
    for s in [-1.0f32, 1.0] {
        m.paint(NICKEL).grain(1);
        m.bar(v3(s * 0.102, 2.33, -5.372), v3(s * 0.102, 2.432, -5.40), 0.012, 10);
        m.paint(RUBBER);
        washer(m, v3(s * 0.102, 2.362, -5.381), v3(0.0, 0.965, -0.262), 0.01, 0.02, 0.01, 10);
    }
    let mid = v3(0.0, 2.447, -5.41);
    let bend = |p: Vec3| {
        let cup = 0.022 * hump(p.x, 0.1) * hump(p.y, 0.08) * smooth(0.0, -0.06, p.z);
        v3(p.x, p.y, p.z + cup - 0.04 * (p.x / 0.205) * (p.x / 0.205))
    };
    m.paint(LEATHER).grain(0);
    pad(m, mid, v3(0.41, 0.205, 0.175), 0.075, 3, [6, 2, 1], bend);
    let seam = round_rect(0.0, 0.0, 0.41 - 0.09, 0.205 - 0.08, 0.05, 4);
    // (where the pad's rounded back is at a place across it)
    let behind = |x: f32, y: f32| {
        let (dx, dy) = ((x.abs() - (0.205 - 0.075)).max(0.0), (y.abs() - (0.1025 - 0.075)).max(0.0));
        0.0875 - 0.075 + (0.075 * 0.075 - dx * dx - dy * dy).max(0.0).sqrt()
    };
    let line: Vec<Vec3> = resample(&seam, 0.04, true).iter().map(|q| mid + bend(v3(q.0, q.1, behind(q.0, q.1) + 0.0014))).collect();
    m.paint(LEATHER).tint(0.72);
    cord(m, &line, 0.0028, 4, true);
}

pub fn pilot(m: &mut Mesh) {
    base(m);
    shell(m);
    upholstery(m);
    cushion(m, v3(0.0, 1.562, -5.815), v3(0.565, 0.155, 0.555), 0.065, 0.02, 0.022, [10, 1, 7]);
    arms(m);
    headrest(m);
}

// A strap lying along points, `wide` across.
fn strap(m: &mut Mesh, pts: &[Vec3], wide: f32, up: &[Vec3]) {
    let across = vec![RIGHT; pts.len()];
    let half = wide * 0.5;
    let profile = [(-half, -0.004), (-half, 0.0015), (-half * 0.75, 0.0035), (half * 0.75, 0.0035), (half, 0.0015), (half, -0.004)];
    let mid = pts[pts.len() / 2];
    sweep(m, pts, &across, up, &profile, false, |p| v3(0.0, 1.0, -1.0) * (1.0 + (p - mid).length()));
}

// One jump seat, on the right side.
fn jump(m: &mut Mesh) {
    m.paint(CAVITY);
    chamfer(m, v3(1.135, 1.167, -4.21), v3(0.45, 0.05, 0.44), 0.008);
    m.paint(GRAPHITE).grain(0);
    m.block(v3(1.115, 1.285, -4.22), v3(0.535, 0.23, 0.52), 0.04, 1);
    m.paint(IVORY).grain(2);
    m.block(v3(1.115, 1.43, -4.27), v3(0.635, 0.075, 0.575), 0.035, 2);
    cushion(m, v3(1.115, 1.522, -4.29), v3(0.622, 0.13, 0.562), 0.06, 0.016, 0.018, [6, 1, 5]);
    m.paint(IVORY).grain(1);
    pad(m, v3(1.115, 1.804, -3.998), v3(0.61, 0.6, 0.145), 0.06, 2, [4, 3, 1], |p| {
        v3(p.x * (1.0 - 0.06 * smooth(0.0, 0.3, p.y)), p.y, p.z - 0.022 * (p.x / 0.3) * (p.x / 0.3))
    });
    let bend = |p: Vec3| {
        let face = smooth(0.0, -0.045, p.z);
        v3(p.x, p.y, p.z - face * (0.022 * hump(p.x.abs() - 0.2, 0.05) - 0.006 * hump(p.x, 0.1)))
    };
    m.paint(LEATHER).grain(1);
    pad(m, v3(1.115, 1.818, -4.08), v3(0.545, 0.515, 0.09), 0.042, 2, [8, 4, 1], bend);
    let welt = round_rect(0.0, 0.0, 0.545 - 0.027, 0.515 - 0.027, 0.032, 4);
    let line: Vec<Vec3> = resample(&welt, 0.1, true).iter().map(|q| v3(1.115, 1.818, -4.08) + bend(v3(q.0 * 1.005, q.1 * 1.005, -0.0348))).collect();
    m.paint(LEATHER).tint(0.72);
    cord(m, &line, 0.0034, 4, true);
    m.paint(ALLOY).grain(0);
    m.bar(v3(0.843, 1.438, -4.025), v3(1.387, 1.438, -4.025), 0.035, 10);
    // belts: two over the shoulders, one across the lap, with their buckles
    for s in [-1.0f32, 1.0] {
        let x = 1.115 + s * 0.115;
        m.paint(GRAPHITE).grain(1);
        let pts = [v3(x, 2.05, -4.062), v3(x, 2.01, -4.122), v3(x, 1.88, -4.133), v3(x, 1.74, -4.133), v3(x - s * 0.05, 1.64, -4.136), v3(x - s * 0.085, 1.605, -4.17)];
        let up = [v3(0.0, 1.0, -0.4).normalized(), v3(0.0, 0.5, -1.0).normalized(), FORE, FORE, v3(0.0, 0.4, -1.0).normalized(), UP];
        strap(m, &pts, 0.042, &up);
        m.paint(NICKEL).grain(0);
        chamfer(m, v3(x, 1.86, -4.1375), v3(0.05, 0.034, 0.012), 0.004);
    }
    m.paint(GRAPHITE).grain(0);
    let lap: Vec<Vec3> = (0..11).map(|i| {
        let x = mix(-0.29, 0.29, i as f32 / 10.0);
        let y = 1.522 + 0.065 - 0.016 * hump(x, 0.14) * hump(-0.09, 0.17) + 0.018 * hump(x.abs() - 0.236, 0.053);
        v3(1.115 + x, y + 0.002, -4.20)
    }).collect();
    let along = vec![AFT; lap.len()];
    let ups = vec![UP; lap.len()];
    sweep(m, &lap, &along, &ups, &[(-0.022, -0.004), (-0.022, 0.002), (-0.016, 0.004), (0.016, 0.004), (0.022, 0.002), (0.022, -0.004)], false, |_| UP);
    m.paint(NICKEL).grain(0);
    m.block(v3(1.115, 1.586, -4.20), v3(0.075, 0.022, 0.058), 0.007, 2);
    m.paint(CAVITY);
    chamfer(m, v3(1.115, 1.599, -4.20), v3(0.028, 0.012, 0.028), 0.004);
}

pub fn jumps(m: &mut Mesh) {
    m.both(jump);
}
