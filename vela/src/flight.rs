// The flight deck (SPEC.md 11.5 and 13): the ceiling and the windows' reveals, the dashboard with its instruments, the side walls with their padded rail, and the
// ledge that runs from them round the nose under the glass.

use fang::math::{cos, sin, Quat, Vec3, TWO_PI};

use crate::cabin::reveal;
use crate::form::{self, hull_half, hull_top};
use crate::kit::*;
use crate::shape::*;

// The cockpit's half-width (SPEC.md 11.1).
pub fn wide(z: f32) -> f32 {
    1.02 + 0.83 * ((z.max(-7.5).min(-3.0) + 7.5) / 4.5)
}

// The lowest and the highest place of the windshield's outline (z, y) at a z, below the roof's top.
fn edges(outline: &[(f32, f32)], z: f32) -> (f32, f32) {
    let (mut low, mut high) = (f32::MAX, f32::MIN);
    for i in 0..outline.len() {
        let (a, b) = (outline[i], outline[(i + 1) % outline.len()]);
        if (a.0 > z) != (b.0 > z) {
            let y = a.1 + (z - a.0) / (b.0 - a.0) * (b.1 - a.1);
            if y < 3.7 {
                low = low.min(y);
                high = high.max(y);
            }
        }
    }
    (low, high)
}

// A line through points, straight between them.
fn straight(points: &[(f32, f32)], x: f32) -> f32 {
    let n = points.len();
    if x <= points[0].0 {
        return points[0].1;
    }
    for i in 0..n - 1 {
        let (a, b) = (points[i], points[i + 1]);
        if x <= b.0 {
            return mix(a.1, b.1, (x - a.0) / (b.0 - a.0));
        }
    }
    points[n - 1].1
}

// The dashboard's sections (SPEC.md 13.2): at a distance from the middle, its front and its rear z, its bottom and its top.
fn front(x: f32) -> f32 {
    curve(&[(0.0, -6.85), (0.3, -6.84), (0.6, -6.80), (0.9, -6.70), (1.1, -6.56), (1.25, -6.32), (1.32, -6.02)], x.abs())
}
fn rear(x: f32) -> f32 {
    curve(&[(0.0, -6.35), (0.3, -6.34), (0.6, -6.305), (0.9, -6.23), (1.1, -6.105), (1.25, -5.92), (1.32, -5.68)], x.abs())
}
fn bottom(x: f32) -> f32 {
    curve(&[(0.0, 1.635), (0.3, 1.63), (0.6, 1.62), (0.9, 1.60), (1.1, 1.575), (1.25, 1.55), (1.32, 1.52)], x.abs())
}
fn top(x: f32) -> f32 {
    curve(&[(0.0, 2.08), (0.3, 2.075), (0.6, 2.06), (0.9, 2.04), (1.1, 1.995), (1.25, 1.94), (1.32, 1.90)], x.abs())
}
// The instrument face, which leans away from the pilot at its top; the displays lie 0.008 behind it at the places of the spec's table.
fn face(x: f32, y: f32) -> f32 {
    let at = [(0.0, -6.339), (0.4475, -6.339), (0.8625, -6.281), (0.99, -6.246), (1.1, -6.15), (1.2, -6.01), (1.32, -5.76)];
    straight(&at, x.abs()) - (y - 1.88) * 0.268
}

fn dash_places() -> Vec<f32> {
    let half = [0.0, 0.14, 0.29, 0.40, 0.4475, 0.56, 0.655, 0.76, 0.8625, 0.93, 0.99, 1.045, 1.1, 1.15, 1.2, 1.245, 1.285, 1.32];
    let mut all = Vec::new();
    for i in 1..half.len() {
        all.push(-half[half.len() - i]);
    }
    all.extend_from_slice(&half);
    all
}

// One piece of the dashboard's section (z, y) carried across.
fn across<F: Fn(f32) -> Vec<(f32, f32)>, O: Fn(Vec3) -> Vec3>(m: &mut Mesh, section: F, out: O) {
    let xs = dash_places();
    let all: Vec<Vec<(f32, f32)>> = xs.iter().map(|x| section(*x)).collect();
    lattice(m, xs.len() - 1, all[0].len() - 1, false, |i, j| v3(xs[i], all[i][j].1, all[i][j].0), out);
}

fn dashboard(m: &mut Mesh) {
    // the leather top with its brow
    m.paint(LEATHER_DARK).grain(0);
    across(m, |x| {
        let (f, r, t) = (front(x), rear(x), top(x));
        let mid = |k: f32, up: f32| (mix(f, r, k), t + up);
        vec![(f, t - 0.045), (f + 0.013, t - 0.013), (f + 0.045, t), mid(0.32, 0.018), mid(0.58, 0.024), mid(0.80, 0.017), (r - 0.032, t + 0.003), (r - 0.01, t - 0.005), (r, t - 0.019), (r - 0.007, t - 0.031), (r - 0.022, t - 0.035), (face(x, t - 0.035) - 0.002, t - 0.035)]
    }, |p| v3(0.0, p.y - 1.9, (p.z + 6.6) * 0.3));
    // a seam along the brow and one along the front
    for (k, lift) in [(0.83f32, 0.0168f32), (0.2, 0.0142)] {
        let line: Vec<Vec3> = (0..37).map(|i| {
            let x = mix(-1.25, 1.25, i as f32 / 36.0);
            v3(x, top(x) + lift, mix(front(x), rear(x), k))
        }).collect();
        m.paint(LEATHER).tint(0.55);
        cord(m, &line, 0.0034, 4, false);
    }
    // the face, with the displays' openings
    let holes = [round_rect(-0.655, 1.868, 0.439, 0.259, 0.028, 5), round_rect(0.0, 1.891, 0.769, 0.279, 0.028, 5), round_rect(0.655, 1.868, 0.439, 0.259, 0.028, 5)];
    m.paint(GRAPHITE).grain(0);
    m.cut_surface(76, 7, false, |u, v| {
        let x = mix(-1.32, 1.32, u);
        let y = mix(bottom(x) + 0.07, top(x) - 0.035, v);
        v3(x, y, face(x, y))
    }, |_, _, p| {
        let mut keep = 1.0f32;
        for h in holes.iter() {
            keep = keep.min(-inside_of(h, p.x, p.y));
        }
        keep
    });
    // in each opening: the walls, the dark bezel, the picture and a thin metal lip
    for (k, h) in holes.iter().enumerate() {
        let (cx, cy, w, high) = if k == 1 { (0.0, 1.891, 0.745, 0.255) } else { (if k == 0 { -0.655 } else { 0.655 }, 1.868, 0.415, 0.235) };
        let glass = round_rect(cx, cy, w, high, 0.018, 5);
        let on = |p: (f32, f32), deep: f32| v3(p.0, p.1, face(p.0, p.1) - deep);
        let n = h.len();
        m.paint(CAVITY);
        lattice(m, n, 1, true, |i, j| on(h[i], -0.001 + 0.009 * j as f32), |p| v3(cx - p.x, cy - p.y, 0.05));
        lattice(m, n, 1, true, |i, j| on(if j == 0 { h[i] } else { glass[i] }, 0.008), |_| AFT);
        m.paint(if k == 0 { DISPLAY_LEFT } else if k == 1 { DISPLAY_MIDDLE } else { DISPLAY_RIGHT });
        // (strips from edge to edge, so that it follows the face)
        let xs: Vec<f32> = (0..13).map(|i| mix(cx - w * 0.5, cx + w * 0.5, i as f32 / 12.0)).collect();
        let side = |x: f32| {
            let dx = ((x - cx).abs() - (w * 0.5 - 0.018)).max(0.0);
            high * 0.5 - 0.018 + (0.018f32 * 0.018 - dx * dx).max(0.0).sqrt()
        };
        let mut fine = xs.clone();
        for d in [0.002, 0.007, 0.018] {
            fine.push(cx - w * 0.5 + d);
            fine.push(cx + w * 0.5 - d);
        }
        fine.sort_by(|a, b| a.total_cmp(b));
        lattice(m, fine.len() - 1, 4, false, |i, j| on((fine[i], cy + side(fine[i]) * (j as f32 * 0.5 - 1.0)), 0.008), |_| AFT);
        m.paint(ALLOY).tint(0.8).grain(0);
        let lip: Vec<Vec3> = resample(h, 0.14, true).iter().map(|p| on(*p, -0.0012)).collect();
        cord(m, &lip, 0.0042, 4, true);
    }
    // the satin edge under the face
    m.paint(NICKEL).grain(0);
    across(m, |x| {
        let y = bottom(x) + 0.07;
        let z = face(x, y);
        vec![(z - 0.002, y + 0.001), (z + 0.01, y - 0.001), (z + 0.017, y - 0.007), (z + 0.015, y - 0.014), (z + 0.002, y - 0.019)]
    }, |p| v3(0.0, p.y - 1.7, 0.6));
    // the casing below and in front
    m.paint(MUSHROOM).grain(0);
    across(m, |x| {
        let (f, b, t) = (front(x), bottom(x), top(x));
        let z = face(x, b + 0.07);
        vec![(z + 0.004, b + 0.052), (z - 0.002, b + 0.028), (z - 0.02, b + 0.008), (z - 0.048, b), ((f + z) * 0.5, b), (f + 0.07, b + 0.005), (f + 0.018, b + 0.035), (f, b + 0.09), (f, t - 0.045)]
    }, |p| v3(0.0, p.y - 1.82, (p.z + 6.6) * 0.5));
    // its ends
    for x in [-1.32f32, 1.32] {
        let (f, r, b, t) = (front(x), rear(x), bottom(x), top(x));
        let end = [v3(x, t - 0.045, f), v3(x, t, f + 0.045), v3(x, t + 0.02, mix(f, r, 0.6)), v3(x, t - 0.019, r), v3(x, t - 0.035, face(x, t - 0.035)), v3(x, b + 0.06, face(x, b + 0.06)), v3(x, b, face(x, b + 0.07) - 0.05), v3(x, b, f + 0.07), v3(x, b + 0.09, f)];
        m.paint(LEATHER_DARK);
        fill(m, &end, v3(x, 0.0, 0.0));
    }
    // the light under each return
    m.paint(LAMP);
    for s in [-1.0f32, 1.0] {
        let xs: Vec<f32> = (0..8).map(|i| s * mix(0.28, 0.98, i as f32 / 7.0)).collect();
        lattice(m, xs.len() - 1, 1, false, |i, j| v3(xs[i], bottom(xs[i]) - 0.0048, front(xs[i]) + 0.16 + 0.018 * j as f32), |_| DOWN);
    }
    switches(m);
}

// A knurled knob on the face.
fn knob(m: &mut Mesh, x: f32, y: f32) {
    let at = v3(x, y, face(x, y));
    let slope = (face(x + 0.02, y) - face(x - 0.02, y)) / 0.04;
    let n = v3(-slope, 0.268, 1.0).normalized();
    m.paint(CAVITY);
    washer(m, at - n * 0.003, n, 0.018, 0.033, 0.008, 12);
    let a = n.cross(UP).normalized();
    let b = n.cross(a);
    let outline = [(0.0, 0.0215), (0.009, 0.026), (0.026, 0.025), (0.031, 0.021), (0.033, 0.012), (0.033, 0.0)];
    m.paint(NICKEL).grain(1);
    lattice(m, 24, outline.len() - 1, true, |i, j| {
        let t = i as f32 / 24.0 * TWO_PI;
        let teeth = if j == 1 || j == 2 { if i % 2 == 0 { 0.0016 } else { -0.0006 } } else { 0.0 };
        let r = outline[j].1 + teeth;
        at + n * outline[j].0 + (a * cos(t) + b * sin(t)) * r
    }, |p| p - at - n * 0.015);
    // its index
    m.paint(IVORY);
    puck(m, at + n * 0.03 + (b * -0.011), n, 0.0032, 0.0075, 0.001, 6);
}

fn switches(m: &mut Mesh) {
    for s in [-1.0f32, 1.0] {
        for y in [1.785, 1.895] {
            knob(m, s * 0.963, y);
        }
        // three rockers in a dark surround
        let x = s * 1.046;
        let y = 1.84;
        let slope = (face(x + 0.02, y) - face(x - 0.02, y)) / 0.04;
        let turned = Quat::from_axis_angle(UP, fang::math::atan(-slope)).mul(Quat::from_axis_angle(RIGHT, -0.262));
        let mut set = Mesh::new();
        set.paint(CAVITY);
        chamfer(&mut set, v3(0.0, 0.0, 0.002), v3(0.096, 0.058, 0.009), 0.004);
        for k in 0..3 {
            let dx = (k as f32 - 1.0) * 0.031;
            set.paint(GRAPHITE);
            chamfer(&mut set, v3(dx, 0.0, 0.009), v3(0.022, 0.044, 0.012), 0.005);
            set.paint(IVORY);
            quad(&mut set, v3(dx - 0.0022, 0.005, 0.0192), v3(dx + 0.0022, 0.005, 0.0192), v3(dx + 0.0022, 0.015, 0.0192), v3(dx - 0.0022, 0.015, 0.0192), AFT);
        }
        m.add(&set, v3(x, y, face(x, y)), turned);
    }
}

// The lower wall runs in one line along each side and round under the dashboard: its places (x, z), from the bulkhead on the right forward to the middle.
fn wall_line() -> Vec<(f32, f32)> {
    let points = [(wide(-3.06), -3.06), (wide(-3.6), -3.6), (wide(-4.2), -4.2), (wide(-4.8), -4.8), (wide(-5.35), -5.35), (1.34, -5.78), (1.29, -6.05), (1.17, -6.29), (0.96, -6.48), (0.68, -6.59), (0.34, -6.63), (0.0, -6.635)];
    let steps = [2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 2];
    let mut out = Vec::new();
    for i in 0..points.len() - 1 {
        for k in 0..steps[i] {
            out.push(spline(&points, i as f32 + k as f32 / steps[i] as f32));
        }
    }
    out.push(points[points.len() - 1]);
    out
}

// The height of the oak band's top, how far the console stands out from the wall, and the height of the ledge.
fn band(z: f32) -> f32 {
    curve(&[(-6.7, 1.70), (-5.95, 1.735), (-5.5, 1.815), (-3.3, 1.765), (-3.0, 1.765)], z)
}
fn jut(z: f32) -> f32 {
    curve(&[(-6.65, 0.014), (-6.05, 0.022), (-5.5, 0.11), (-4.7, 0.082), (-3.3, 0.07), (-3.0, 0.068)], z)
}
fn ledge(outline: &[(f32, f32)], z: f32) -> f32 {
    if z > -3.9 { edges(outline, -3.9).0.min(2.0) } else { edges(outline, z).0 }
}

fn walls(m: &mut Mesh, outline: &[(f32, f32)]) {
    let right = wall_line();
    let mut line = right.clone();
    for p in right.iter().rev().skip(1) {
        line.push((-p.0, p.1));
    }
    // inwards at each place
    let n: Vec<(f32, f32)> = outward(&line, false).iter().enumerate().map(|(i, q)| if q.0 * -line[i].0 + q.1 * (-4.6 - line[i].1) < 0.0 { (-q.0, -q.1) } else { *q }).collect();
    let count = line.len();
    let place = |i: usize, a: f32, y: f32| v3(line[i].0 + n[i].0 * a, y, line[i].1 + n[i].1 * a);
    let into = |p: Vec3| v3(-p.x, 0.3, -4.6 - p.z);
    // the nickel strip at the floor
    m.paint(NICKEL).grain(2);
    let foot = [(-0.002, 1.146), (0.012, 1.148), (0.015, 1.168), (0.008, 1.176), (-0.003, 1.178)];
    lattice(m, count - 1, foot.len() - 1, false, |i, j| place(i, foot[j].0, foot[j].1), into);
    // the mushroom panels
    m.paint(MUSHROOM).grain(1);
    lattice(m, count - 1, 4, false, |i, j| {
        let t = band(line[i].1);
        let p = [(0.0, 1.172), (0.0, 1.35), (0.0, t - 0.142), (0.0, t - 0.133), (-0.005, t - 0.128)][j];
        place(i, p.0, p.1)
    }, into);
    // a shadow gap with a thread of light in it
    m.paint(CAVITY);
    lattice(m, count - 1, 3, false, |i, j| {
        let t = band(line[i].1);
        let p = [(-0.004, t - 0.129), (-0.016, t - 0.126), (-0.016, t - 0.119), (-0.004, t - 0.117)][j];
        place(i, p.0, p.1)
    }, into);
    m.paint(LAMP);
    for i in 0..count - 1 {
        if line[i].1 > -5.4 && line[i + 1].1 > -5.4 {
            let (a, b) = (band(line[i].1), band(line[i + 1].1));
            quad(m, place(i, -0.0105, a - 0.125), place(i + 1, -0.0105, b - 0.125), place(i + 1, -0.0105, b - 0.1205), place(i, -0.0105, a - 0.1205), into(place(i, 0.0, a)));
        }
    }
    // the oak band, which is the front of the console
    m.paint(OAK).grain(2);
    lattice(m, count - 1, 6, false, |i, j| {
        let (t, d) = (band(line[i].1), jut(line[i].1));
        let p = [(-0.006, t - 0.118), (d - 0.008, t - 0.118), (d - 0.002, t - 0.115), (d, t - 0.108), (d, t - 0.008), (d - 0.006, t), (d - 0.04, t - 0.002)][j];
        place(i, p.0, p.1)
    }, |p| v3(-p.x, p.y - 1.7, -4.6 - p.z));
    // the padded rail, up to the ledge
    m.paint(LEATHER_DARK).grain(2);
    lattice(m, count - 1, 8, false, |i, j| {
        let (t, d, z) = (band(line[i].1), jut(line[i].1), line[i].1);
        let up = (ledge(outline, z) - 0.008).max(t + 0.055);
        let p = [(d - 0.02, t - 0.001), (d + 0.008, t + 0.004), (d + 0.017, t + 0.018), (d + 0.016, t + 0.034), (d + 0.004, t + 0.047), (d - 0.018, t + 0.053), (d * 0.45, mix(t + 0.053, up, 0.55)), (0.022, up - 0.004), (-0.004, up)][j];
        place(i, p.0, p.1)
    }, |p| v3(-p.x * 0.6, 1.0, (-4.6 - p.z) * 0.6));
    let seam: Vec<Vec3> = (0..count).map(|i| {
        let (t, d) = (band(line[i].1), jut(line[i].1));
        place(i, d + 0.0165, t + 0.036)
    }).collect();
    m.paint(LEATHER).tint(0.55);
    cord(m, &seam, 0.0033, 4, false);
    // joints in the panels
    m.paint(CAVITY);
    for z in [-5.35, -4.62, -3.72] {
        for s in [-1.0f32, 1.0] {
            let x = s * (wide(z) - 0.002);
            let t = band(z);
            chamfer(m, v3(x, (1.175 + t - 0.135) * 0.5, z), v3(0.012, t - 0.135 - 1.175, 0.006), 0.002);
        }
    }
    // the carpet
    m.paint(CARPET).grain(2);
    for i in 0..right.len() - 1 {
        let (a, b) = (right[i], right[i + 1]);
        quad(m, v3(-a.0 - 0.005, 1.15, a.1), v3(a.0 + 0.005, 1.15, a.1), v3(b.0 + 0.005, 1.15, b.1), v3(-b.0 - 0.005, 1.15, b.1), UP);
    }
    let a = right[0];
    quad(m, v3(-a.0, 1.15, -3.0), v3(a.0, 1.15, -3.0), v3(a.0, 1.15, a.1), v3(-a.0, 1.15, a.1), UP);
}

// The ledge under the glass: the sill along the sides, and in front of the dashboard a hooded shelf out to the nose.
fn sill(m: &mut Mesh, outline: &[(f32, f32)]) {
    let skin = |z: f32| hull_half(ledge(outline, z), z) - 0.03;
    let zs = [-9.47, -9.40, -9.28, -9.05, -8.75, -8.4, -8.0, -7.6, -7.25, -6.95, -6.7, -6.45, -6.25, -6.05, -5.85, -5.7, -5.35, -4.9, -4.4, -3.9, -3.7];
    let inner = |z: f32| {
        if z >= -5.7 {
            wide(z) - 0.002
        } else {
            straight(&[(-9.5, 0.0), (-6.8, 0.0), (-6.4, 0.85), (-6.05, 1.2), (-5.7, wide(-5.7) - 0.002)], z)
        }
    };
    let height = |x: f32, z: f32| {
        let dome = 0.11 * smooth(-8.3, -6.8, z) * smooth(-6.0, -6.6, z);
        ledge(outline, z.min(-3.9)) - 0.008 + dome * (1.0 - smooth(0.25, 1.0, x / skin(z).max(0.05)))
    };
    m.both(|m| {
        m.paint(LEATHER_DARK).grain(2);
        lattice(m, zs.len() - 1, 7, false, |i, j| {
            let z = zs[i];
            // (the sides' inner edge is tucked under the rail)
            let tuck = if z >= -5.7 { 0.028 } else { 0.0 };
            let (a, b) = (inner(z).min(skin(z) - 0.01) - tuck, skin(z));
            let x = mix(a, b, [0.0, 0.14, 0.3, 0.48, 0.66, 0.82, 0.93, 1.0][j]);
            v3(x, height(x, z) - if j == 0 { tuck * 0.3 } else { 0.0 }, z)
        }, |_| UP);
        // the bead at the glass
        let bead: Vec<Vec3> = zs.iter().map(|z| v3(skin(*z) - 0.006, height(skin(*z), *z) + 0.004, *z)).collect();
        m.paint(RUBBER);
        cord(m, &bead, 0.009, 6, false);
        let seam: Vec<Vec3> = zs.iter().map(|z| v3(skin(*z) - 0.075, height(skin(*z) - 0.075, *z) + 0.0012, *z)).collect();
        m.paint(LEATHER).tint(0.55);
        cord(m, &seam, 0.0033, 4, false);
    });
}

// The ceiling's half section at z, from low on the wall to the crown. Beside the windshield it is a hood that reaches out to the glass's upper edge; behind it,
// the section of SPEC.md 11.5.
fn ceiling_section(outline: &[(f32, f32)], z: f32) -> [(f32, f32); 8] {
    let w = wide(z);
    let g = 1.0 - smooth(-3.62, -3.28, z);
    let b = edges(outline, z.min(-3.53)).1;
    let h = if z < -3.53 { (b + 0.03).max(3.5) } else { 3.5 };
    let e = hull_half(b + 0.006, z) - 0.05;
    let behind = [(e.min(w * 0.995), 3.2), (e, b + 0.005), (e - 0.11, mix(b, h, 0.68)), (e * 0.55, h - 0.006)];
    let open = [(w * 0.98, h - 0.26), (w * 0.9, h - 0.145), (w * 0.76, h - 0.065), (w * 0.48, h - 0.018)];
    let mut all = [(w + 0.006, 1.74), (w + 0.006, 2.5), (w, h - 0.41), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0), (0.0, h)];
    for i in 0..4 {
        all[3 + i] = (mix(open[i].0, behind[i].0, g), mix(open[i].1, behind[i].1, g));
    }
    all
}
// The ceiling's height at a distance from the middle.
fn ceiling_y(outline: &[(f32, f32)], x: f32, z: f32) -> f32 {
    let s = ceiling_section(outline, z);
    let x = x.abs();
    let mut last = spline(&s, 7.0);
    for i in 1..25 {
        let p = spline(&s, 7.0 - i as f32 * 0.125);
        if p.0 >= x {
            return mix(last.1, p.1, ((x - last.0) / (p.0 - last.0).max(1.0e-5)).max(0.0).min(1.0));
        }
        last = p;
    }
    last.1
}

const CEILING_FRONT: f32 = -7.40;

fn ceiling(m: &mut Mesh, outline: &[(f32, f32)]) {
    let sky = form::skylight();
    let place = |u: f32, v: f32| {
        let z = mix(CEILING_FRONT, -2.97, u);
        let s = v * 2.0 - 1.0;
        let p = spline(&ceiling_section(outline, z), (1.0 - s.abs()) * 7.0);
        v3(if s < 0.0 { -p.0 } else { p.0 }, p.1, z)
    };
    let open = |p: Vec3| {
        let mut k = -inside_of(outline, p.z, p.y) - 0.002;
        if p.y > 3.0 {
            k = k.min(0.048 - inside_of(&sky, p.x, p.z));
        }
        k
    };
    m.paint(HEADLINER).grain(2);
    m.cut_surface(38, 46, true, place, |_, _, p| open(p).min(p.y - 3.36));
    m.paint(IVORY).grain(2);
    m.cut_surface(38, 46, true, place, |_, _, p| open(p).min(3.36 - p.y));
    // the hood's front edge, rounded, and up to the roof
    let s = ceiling_section(outline, CEILING_FRONT);
    let mut edge: Vec<(f32, f32)> = (0..13).map(|i| spline(&s, 4.0 + i as f32 * 0.25)).collect();
    for i in (0..12).rev() {
        edge.push((-edge[i].0, edge[i].1));
    }
    m.paint(IVORY).grain(0);
    lattice(m, edge.len() - 1, 6, false, |i, j| {
        let (x, y) = edge[i];
        let roof = hull_top(x, CEILING_FRONT - 0.04) - 0.025;
        let p = [(0.03, y - 0.002), (0.012, y - 0.01), (-0.008, y - 0.008), (-0.022, y + 0.004), (-0.026, y + 0.022), (-0.03, mix(y + 0.022, roof, 0.5)), (-0.034, roof.max(y + 0.03))][j];
        v3(x, p.1, CEILING_FRONT + p.0)
    }, |p| v3(0.0, -0.6, -1.0) * (1.0 + p.x.abs() * 0.01));
    // seams along the ceiling
    for side in [-1.0f32, 1.0] {
        let line: Vec<Vec3> = (0..17).map(|i| {
            let z = mix(CEILING_FRONT + 0.02, -3.12, i as f32 / 16.0);
            let x = 0.60 + 0.28 * smooth(-7.4, -4.6, z) - 0.06 * smooth(-4.6, -3.1, z);
            v3(side * x, ceiling_y(outline, x, z) - 0.0012, z)
        }).collect();
        m.paint(HEADLINER).tint(0.86);
        cord(m, &line, 0.0045, 4, false);
    }
    // the reading lamps
    for side in [-1.0f32, 1.0] {
        let y = ceiling_y(outline, 0.72, -4.36);
        let at = v3(side * 0.72, y + 0.004, -4.36);
        m.paint(TITANIUM).tint(0.8);
        washer(m, at, DOWN, 0.021, 0.037, 0.015, 20);
        m.paint(LAMP);
        puck(m, at, DOWN, 0.022, 0.0095, 0.002, 20);
    }
    skylight(m, outline, &sky);
}

// The well of the roof light: from the ceiling up to the skin, flaring to the pane's outline.
fn skylight(m: &mut Mesh, outline: &[(f32, f32)], sky: &[(f32, f32)]) {
    let pane = thin(sky, 0.002, 0.3);
    let n = outward(&pane, true);
    let hole: Vec<(f32, f32)> = (0..pane.len()).map(|i| (pane[i].0 - n[i].0 * 0.048, pane[i].1 - n[i].1 * 0.048)).collect();
    let count = pane.len();
    let low = |i: usize| ceiling_y(outline, hole[i].0, hole[i].1);
    let at = |i: usize, off: f32, y: f32| v3(hole[i].0 + n[i].0 * off, y, hole[i].1 + n[i].1 * off);
    let roof = |i: usize| hull_top(pane[i].0, pane[i].1) - 0.028;
    let round = 0.03;
    m.paint(IVORY).grain(2);
    lattice(m, count, 8, true, |i, j| {
        let y = low(i);
        match j {
            0 => at(i, 0.044, y + 0.012),
            1 => at(i, 0.036, y - 0.007),
            2 | 3 | 4 | 5 => {
                let t = (j - 2) as f32 / 3.0 * TWO_PI * 0.25;
                at(i, round * (1.0 - sin(t)), y - 0.007 + round * (1.0 - cos(t)))
            }
            6 => at(i, 0.002, mix(y, roof(i), 0.45)),
            7 => at(i, 0.02, mix(y, roof(i), 0.75)),
            _ => at(i, 0.048, roof(i)),
        }
    }, |p| v3(-p.x * 2.0, -0.5, -6.0 - p.z));
    m.paint(RUBBER);
    let seal: Vec<Vec3> = (0..count).map(|i| at(i, 0.04, roof(i) - 0.012)).collect();
    cord(m, &seal, 0.012, 6, true);
}

// The windshield's reveal where the cabin has a wall or the hood to meet it: its back edge and its upper edge.
fn pillars(m: &mut Mesh, outline: &[(f32, f32)]) {
    let path: Vec<(f32, f32)> = outline[55..].iter().take_while(|p| p.0 > -7.46 && p.1 < 3.62).cloned().collect();
    let path = thin(&path, 0.002, 0.25);
    for side in [-1.0f32, 1.0] {
        reveal(m, side, &path, false, |y, z| {
            // where the hood and the wall are at that height
            let sect = ceiling_section(outline, z.max(CEILING_FRONT));
            let mut last = spline(&sect, 0.0);
            for i in 1..33 {
                let p = spline(&sect, i as f32 * 0.125);
                if p.1 >= y {
                    return mix(last.0, p.0, ((y - last.1) / (p.1 - last.1).max(1.0e-5)).max(0.0).min(1.0)) + 0.002;
                }
                last = p;
            }
            sect[4].0
        }, 0.006, (-5.0, 2.7));
    }
}

pub fn build(m: &mut Mesh) {
    let outline = form::windshield();
    ceiling(m, &outline);
    pillars(m, &outline);
    dashboard(m);
    walls(m, &outline);
    sill(m, &outline);
}
