// The ship from outside (SPEC.md 3 to 8): hull, glass, engines, wings, fins, lights. Hull, engine, wing and fin are four shapes that flow into one another: each says how
// far a place is from it, `skin` blends the four, and every surface is made by letting the points of one shape settle on the blend (`settle`), and kept only where
// that shape is the nearest. So two of them meet in one line, with the same slope on both sides.

use fang::math::{cos, sin, tan, Vec3, TWO_PI};

use crate::form::{self, hatch, lounge_window, main_bay, nose_bay, section, skylight, windshield, ENGINE_X, HULL, NACELLE};
use crate::kit::{self, curve, inside_of, mix, outline, pow, round_rect, smooth, v3, Mesh, ALLOY, BELLY, CAVITY, GRAPHITE, LAMP_GREEN, LAMP_RED, LENS, NICKEL, ORANGE, PANE, RUBBER, TITANIUM};
use crate::{Joint, Part};

// ---- wings and fins: an aerofoil along a row of stations

struct Foil {
    wing: bool,
    rows: &'static [[f32; 6]],
    root: &'static [(f32, f32, f32)], // the root of the chord's part, over, under (times the thickness)
    tip: &'static [(f32, f32, f32)],
}

// |x|, leading edge, trailing edge, height, thickness, twist in degrees
static WING_ROWS: [[f32; 6]; 12] = [
    [3.55, 2.55, 7.61, 2.505, 1.020, 2.0],
    [3.85, 2.64, 7.56, 2.520, 0.905, 2.0],
    [4.15, 2.85, 7.41, 2.535, 0.760, 1.8],
    [4.45, 3.10, 7.17, 2.545, 0.600, 1.6],
    [4.85, 3.55, 6.95, 2.550, 0.475, 1.2],
    [5.35, 4.08, 6.91, 2.550, 0.368, 0.7],
    [5.95, 4.72, 7.02, 2.545, 0.285, 0.1],
    [6.55, 5.35, 7.26, 2.535, 0.218, -0.5],
    [7.10, 5.92, 7.52, 2.525, 0.168, -1.1],
    [7.48, 6.31, 7.73, 2.510, 0.135, -1.5],
    [7.70, 6.57, 7.83, 2.500, 0.110, -1.8],
    [7.80, 6.76, 7.81, 2.495, 0.085, -2.0],
];
static WING_ROOT: [(f32, f32, f32); 15] = [
    (0.0, 0.0, 0.0), (0.0894, 0.135, -0.105), (0.1581, 0.255, -0.200), (0.2449, 0.380, -0.285), (0.3464, 0.486, -0.363), (0.4472, 0.553, -0.405), (0.5477, 0.583, -0.417), (0.6325, 0.565, -0.408),
    (0.7071, 0.508, -0.370), (0.7746, 0.428, -0.311), (0.8367, 0.330, -0.245), (0.8944, 0.225, -0.175), (0.9487, 0.116, -0.103), (0.9823, 0.048, -0.052), (1.0, 0.017, -0.017),
];
static WING_TIP: [(f32, f32, f32); 15] = [
    (0.0, 0.0, 0.0), (0.0894, 0.115, -0.095), (0.1581, 0.242, -0.191), (0.2449, 0.365, -0.293), (0.3464, 0.468, -0.381), (0.4472, 0.540, -0.425), (0.5477, 0.560, -0.440), (0.6325, 0.535, -0.430),
    (0.7071, 0.473, -0.388), (0.7746, 0.390, -0.323), (0.8367, 0.298, -0.254), (0.8944, 0.202, -0.180), (0.9487, 0.105, -0.110), (0.9823, 0.049, -0.055), (1.0, 0.022, -0.022),
];
// height, leading edge, trailing edge, |x|, thickness
static FIN_ROWS: [[f32; 6]; 11] = [
    [3.53, 3.85, 6.95, 3.130, 0.290, 0.0],
    [3.67, 4.08, 6.92, 3.150, 0.260, 0.0],
    [3.80, 4.35, 6.88, 3.175, 0.225, 0.0],
    [4.00, 4.70, 6.84, 3.220, 0.192, 0.0],
    [4.25, 5.05, 6.86, 3.285, 0.157, 0.0],
    [4.50, 5.40, 6.96, 3.355, 0.125, 0.0],
    [4.75, 5.78, 7.12, 3.435, 0.101, 0.0],
    [4.98, 6.20, 7.34, 3.525, 0.080, 0.0],
    [5.12, 6.52, 7.51, 3.590, 0.063, 0.0],
    [5.18, 6.78, 7.57, 3.625, 0.049, 0.0],
    [5.20, 7.04, 7.53, 3.640, 0.032, 0.0],
];
static FIN_ROOT: [(f32, f32, f32); 11] = [(0.0, 0.0, 0.0), (0.1225, 0.175, -0.175), (0.2236, 0.305, -0.305), (0.3162, 0.395, -0.395), (0.4472, 0.472, -0.472), (0.5477, 0.5, -0.5), (0.6708, 0.468, -0.468), (0.7746, 0.381, -0.381), (0.8660, 0.252, -0.252), (0.9487, 0.115, -0.115), (1.0, 0.025, -0.025)];
static FIN_TIP: [(f32, f32, f32); 11] = [(0.0, 0.0, 0.0), (0.1225, 0.160, -0.160), (0.2236, 0.290, -0.290), (0.3162, 0.385, -0.385), (0.4472, 0.470, -0.470), (0.5477, 0.5, -0.5), (0.6708, 0.460, -0.460), (0.7746, 0.370, -0.370), (0.8660, 0.245, -0.245), (0.9487, 0.110, -0.110), (1.0, 0.035, -0.035)];

const WING: Foil = Foil { wing: true, rows: &WING_ROWS, root: &WING_ROOT, tip: &WING_TIP };
const FIN: Foil = Foil { wing: false, rows: &FIN_ROWS, root: &FIN_ROOT, tip: &FIN_TIP };

// One station of a foil, worked out once.
struct Rib {
    s: f32,
    lead: f32,
    chord: f32,
    at: f32,
    thick: f32,
    twist: f32,
    way: f32,
}

impl Foil {
    fn rib(&self, s: f32) -> Rib {
        let (first, last) = (self.rows[0][0], self.rows[self.rows.len() - 1][0]);
        let k = |j: usize| {
            let mut near = [(0.0f32, 0.0f32); 4];
            let mut i = 0;
            while i + 2 < self.rows.len() && s > self.rows[i + 1][0] {
                i += 1;
            }
            let from = if i > 0 { i - 1 } else { 0 };
            let to = (i + 3).min(self.rows.len());
            for (n, row) in self.rows[from..to].iter().enumerate() {
                near[n] = (row[0], row[j]);
            }
            curve(&near[..to - from], s)
        };
        // the end is closed round
        let close = if self.wing { 0.10 } else { 0.045 };
        let t = ((s - (last - close)) / close).max(0.0).min(1.0);
        Rib { s: s, lead: k(1), chord: k(2) - k(1), at: k(3), thick: k(4) * (1.0 - t * t).max(0.0).sqrt().max(0.02), twist: tan(k(5) * TWO_PI / 360.0), way: ((s - first) / (last - first)).max(0.0).min(1.0) }
    }
    // A place on the surface: `w` from -1 (the trailing edge below, or inboard) over 0, the leading edge, to 1. The part of the chord is its square.
    fn at(&self, r: &Rib, w: f32) -> Vec3 {
        let c = w * w;
        let k = w.abs();
        let pick = |t: &[(f32, f32, f32)]| {
            let mut i = 0;
            while i + 2 < t.len() && k > t[i + 1].0 {
                i += 1;
            }
            let (from, to) = (if i > 0 { i - 1 } else { 0 }, (i + 3).min(t.len()));
            let mut near = [(0.0f32, 0.0f32); 4];
            for (n, p) in t[from..to].iter().enumerate() {
                near[n] = (p.0, if w >= 0.0 { p.1 } else { p.2 });
            }
            curve(&near[..to - from], k)
        };
        let off = mix(pick(self.root), pick(self.tip), r.way) * r.thick;
        let z = r.lead + c * r.chord;
        if self.wing { v3(r.s, r.at + off - r.twist * (c - 0.25) * r.chord, z) } else { v3(r.at + off, r.s, z) }
    }
    // How far a place is from it, minus inside: measured in the plane of its station.
    fn off(&self, p: Vec3) -> f32 {
        let (s, a) = if self.wing { (p.x.abs(), p.y) } else { (p.y, p.x.abs()) };
        let (first, last) = (self.rows[0][0], self.rows[self.rows.len() - 1][0]);
        let r = self.rib(s.max(first).min(last));
        let edge: Vec<(f32, f32)> = (0..36).map(|i| {
            let q = self.at(&r, i as f32 / 18.0 - 1.0);
            (q.z, if self.wing { q.y } else { q.x })
        }).collect();
        let d = -inside_of(&edge, p.z, a);
        if s > last { (d.max(0.0) * d.max(0.0) + (s - last) * (s - last)).sqrt() } else { d }
    }
}

// ---- the blend

fn round_off(s: &form::Section, x: f32, y: f32) -> f32 {
    let dy = y - s.m;
    let (n, h) = if dy >= 0.0 { (s.nu, s.c - s.m) } else { (s.nl, s.m - s.b) };
    let f = pow(pow(x.abs() / s.w.max(1.0e-4), n) + pow(dy.abs() / h.max(1.0e-4), n), 1.0 / n);
    (x * x + dy * dy).sqrt() * (1.0 - 1.0 / f.max(0.02))
}
fn hull_off(p: Vec3) -> f32 {
    round_off(&section(&HULL, p.z.max(-9.9).min(6.40)), p.x, p.y).max(p.z - 6.40)
}
fn engine_off(p: Vec3) -> f32 {
    round_off(&section(&NACELLE, p.z.max(1.75).min(8.60)), p.x.abs() - ENGINE_X, p.y).max(1.75 - p.z)
}
fn soft_min(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0);
    a.min(b) - h * h / (4.0 * k.max(1.0e-4))
}

const HULL_IS: usize = 0;
const ENGINE_IS: usize = 1;
const WING_IS: usize = 2;
const FIN_IS: usize = 3;
const FAR: f32 = 9.0;

// How far a place is from each of the four; what is too far off to matter is not looked at.
fn offs(p: Vec3) -> [f32; 4] {
    let x = p.x.abs();
    let hull = if x < 3.1 { hull_off(p) } else { FAR };
    let engine = if p.z > 1.4 && x > 1.2 && x < 5.0 { engine_off(p) } else { FAR };
    let wing = if x > 3.5 && p.z > 2.2 { WING.off(p) } else { FAR };
    let fin = if p.y > 3.3 && x > 2.6 && x < 4.2 && p.z > 3.4 { FIN.off(p) } else { FAR };
    [hull, engine, wing, fin]
}
fn skin(p: Vec3) -> f32 {
    let d = offs(p);
    let shoulder = curve(&[(1.80, 0.02), (2.05, 0.10), (2.40, 0.30), (2.85, 0.44), (3.80, 0.56), (4.80, 0.52), (5.60, 0.38), (6.15, 0.20), (6.40, 0.05)], p.z);
    let root = mix(0.70, 0.02, smooth(3.9, 4.75, p.x.abs()));
    let foot = mix(0.34, 0.02, smooth(3.85, 4.25, p.y));
    soft_min(d[HULL_IS], soft_min(soft_min(d[ENGINE_IS], d[WING_IS], root), d[FIN_IS], foot), shoulder)
}
// A place of one shape moved on to the blend.
fn settle(mut p: Vec3, own: usize) -> Vec3 {
    let d = offs(p);
    if (0..4).all(|k| k == own || d[k] > 0.75) {
        return p;
    }
    for _ in 0..6 {
        let v = skin(p);
        if v.abs() < 2.0e-4 {
            break;
        }
        let e = 0.004;
        let g = |a: Vec3| (skin(p + a) - skin(p - a)) * (0.5 / e);
        let n = v3(g(v3(e, 0.0, 0.0)), g(v3(0.0, e, 0.0)), g(v3(0.0, 0.0, e)));
        p = p - n * (v / n.dot(n).max(0.2)).max(-0.25).min(0.25);
    }
    p
}
// A place on the blend, `e` metres under it.
fn sunk(p: Vec3, e: f32) -> Vec3 {
    let h = 0.004;
    let g = |a: Vec3| skin(p + a) - skin(p - a);
    p - v3(g(v3(h, 0.0, 0.0)), g(v3(0.0, h, 0.0)), g(v3(0.0, 0.0, h))).normalized() * e
}
// The corners made since `from` get the blend's own slope where two shapes flow into one another.
fn smoothed(m: &mut Mesh, from: usize, own: usize) {
    for c in m.v[from..].iter_mut() {
        let d = offs(c.p);
        if (0..4).any(|k| k != own && d[k] < 0.75) {
            let h = 0.006;
            let g = |a: Vec3| skin(c.p + a) - skin(c.p - a);
            let n = v3(g(v3(h, 0.0, 0.0)), g(v3(0.0, h, 0.0)), g(v3(0.0, 0.0, h))).normalized();
            if n.dot(c.n) > 0.4 {
                c.n = n;
            }
        }
    }
}
// Over 0 where a shape is the nearest.
fn mine(p: Vec3, own: usize) -> f32 {
    let d = offs(p);
    let mut best = FAR;
    for k in 0..4 {
        if k != own {
            best = best.min(d[k]);
        }
    }
    best - d[own] + 0.003 // (they overlap by a hair, so that no light falls between them)
}

// ---- the hull's skin and what is cut out of it

struct Cuts {
    shield: Vec<(f32, f32)>,
    roof: Vec<(f32, f32)>,
    lounge: Vec<(f32, f32)>,
    eyes: Vec<(f32, f32)>,
    nose: Vec<(f32, f32)>,
    main: Vec<(f32, f32)>,
}

impl Cuts {
    fn new() -> Cuts {
        let eyes = outline(&[(-9.24, 1.275), (-9.07, 1.230), (-8.58, 1.235), (-8.42, 1.320), (-8.39, 1.425), (-8.64, 1.440), (-9.02, 1.390)], 5);
        Cuts { shield: windshield(), roof: skylight(), lounge: lounge_window(), eyes: eyes, nose: nose_bay(), main: main_bay() }
    }
    fn in_shield(&self, p: Vec3) -> f32 {
        if p.z < -3.0 && p.y > 1.5 { inside_of(&self.shield, p.z, p.y) } else { -1.0 }
    }
    fn in_roof(&self, p: Vec3) -> f32 {
        if p.z > -7.7 && p.z < -4.5 && p.y > 3.0 { inside_of(&self.roof, p.x, p.z) } else { -1.0 }
    }
    fn in_lounge(&self, p: Vec3) -> f32 {
        if p.z > -3.4 && p.z < 2.2 && p.y > 1.7 && p.x.abs() > 1.2 { inside_of(&self.lounge, p.z, p.y) } else { -1.0 }
    }
    fn in_eyes(&self, p: Vec3) -> f32 {
        if p.z < -8.0 && p.y < 1.8 && p.x.abs() > 0.3 { inside_of(&self.eyes, p.z, p.y) } else { -1.0 }
    }
    fn in_bays(&self, p: Vec3) -> f32 {
        if p.y < 1.25 && p.z < -5.0 {
            inside_of(&self.nose, p.x, p.z)
        } else if p.y < 2.2 && p.z > 2.0 {
            inside_of(&self.main, p.x.abs(), p.z)
        } else {
            -1.0
        }
    }
    // How far a place on the skin is from the nearest opening.
    fn skin(&self, p: Vec3) -> f32 {
        -self.in_shield(p).max(self.in_roof(p)).max(self.in_lounge(p)).max(self.in_eyes(p)).max(self.in_bays(p))
    }
    // The skin stands a little proud over the cockpit's sides: a brow.
    fn lip(&self, p: Vec3) -> f32 {
        0.040 * smooth(3.25, 3.42, p.y) * smooth(-7.75, -7.30, p.z) * smooth(0.19, 0.02, -self.in_shield(p))
    }
}

// The rings of the hull lie closer where it bends more.
fn hull_z(v: f32) -> f32 {
    curve(&[(0.0, -10.0), (0.012, -9.995), (0.04, -9.95), (0.09, -9.75), (0.15, -9.40), (0.34, -7.70), (0.60, -3.40), (0.97, 6.20), (1.0, 6.40)], v)
}
fn hull_at(u: f32, v: f32) -> Vec3 {
    let z = hull_z(v);
    section(&HULL, z).round(u, z)
}
fn outwards(p: Vec3) -> Vec3 {
    let e = 0.004;
    let g = |a: Vec3| hull_off(p + a) - hull_off(p - a);
    v3(g(v3(e, 0.0, 0.0)), g(v3(0.0, e, 0.0)), g(v3(0.0, 0.0, e))).normalized()
}
// Where the white skin ends and the graphite begins.
fn belly(z: f32) -> f32 {
    curve(&[(-10.0, 1.40), (-9.94, 1.38), (-9.55, 1.21), (-8.80, 1.085), (-7.50, 1.095), (-5.75, 1.165), (-3.00, 1.235), (0.0, 1.295), (2.20, 1.320), (4.50, 1.285), (6.40, 1.245)], z)
}

// The place on the skin over a point of an outline seen from the side: on the right.
fn from_side(z: f32, y: f32) -> Vec3 {
    v3(form::hull_half(y, z), y, z)
}

// The same outline with a point at least every 5 cm, for the skin bends between two of them.
fn finer(edge: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    for i in 0..edge.len() {
        let (a, b) = (edge[i], edge[(i + 1) % edge.len()]);
        let d = ((a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1)).sqrt();
        let m = (d / 0.05) as usize + 1;
        for k in 0..m {
            out.push((mix(a.0, b.0, k as f32 / m as f32), mix(a.1, b.1, k as f32 / m as f32)));
        }
    }
    out
}
// A wall inwards from an outline that lies on a skin, `deep` metres, facing into the opening. `at` gives the place for a point of the outline, `out` the skin's normal.
fn lining<A: Fn(f32, f32) -> Vec3, N: Fn(Vec3) -> Vec3>(m: &mut Mesh, edge: &[(f32, f32)], from: f32, deep: f32, at: A, out: N) {
    let edge = finer(edge);
    let n = edge.len();
    let p: Vec<Vec3> = edge.iter().map(|e| at(e.0, e.1)).collect();
    let o: Vec<Vec3> = p.iter().map(|p| out(*p)).collect();
    // the outline may go round either way
    let middle = p.iter().fold(Vec3::ZERO, |a, b| a + *b) * (1.0 / n as f32);
    let flip = (0..n).map(|i| o[i].cross(p[(i + 1) % n] - p[i]).dot(middle - p[i])).sum::<f32>() < 0.0;
    let mut first = Vec::new();
    for i in 0..n {
        let way = (p[(i + 1) % n] - p[(i + n - 1) % n]).normalized();
        let mut side = o[i].cross(way).normalized();
        if flip {
            side = Vec3::ZERO - side;
        }
        first.push((m.corner(p[i] + o[i] * from, side), m.corner(p[i] - o[i] * deep, side)));
    }
    for i in 0..n {
        let (a, b) = (first[i], first[(i + 1) % n]);
        if (p[i] - p[(i + 1) % n]).length() > 0.5 {
            continue;
        }
        m.i.extend_from_slice(&if flip { [a.0, b.1, b.0, a.0, a.1, b.1] } else { [a.0, b.0, b.1, a.0, b.1, a.1] });
    }
}

fn hull(solid: &mut Mesh, glass: &mut Mesh) {
    let cuts = Cuts::new();
    let (nu, nv) = (112, 156);
    // (each of the large surfaces by a hand of its own: together they are most of the work)
    let shell = || {
        let mut m = Mesh::new();
        m.paint(kit::HULL).near(0.01);
        m.cut_surface(nu, nv, false, |u, v| {
            let p = hull_at(u, v);
            if p.y < belly(p.z) - 0.4 {
                return p;
            }
            let l = cuts.lip(p);
            let p = settle(p, HULL_IS);
            if l > 0.0 { p + outwards(p) * l } else { p }
        }, |_, _, p| (p.y - belly(p.z)).min(cuts.skin(p)).min(mine(p, HULL_IS)));
        smoothed(&mut m, 0, HULL_IS);
        m
    };
    // the belly, set in a little, and the seam between the two
    let under = || {
        let mut m = Mesh::new();
        m.paint(BELLY);
        m.cut_surface(nu, nv, false, |u, v| {
            let p = hull_at(u, v);
            if p.y > belly(p.z) + 0.4 {
                return p;
            }
            sunk(settle(p, HULL_IS), 0.007)
        }, |_, _, p| (belly(p.z) - 0.004 - p.y).min(cuts.skin(p)).min(mine(p, HULL_IS)));
        smoothed(&mut m, 0, HULL_IS);
        m
    };
    // the panes: a dark edge as of ceramic, and the glass. What is nowhere near a pane is not worked out.
    let pane = |k: usize| {
        let edge = [0.048, 0.036, 0.040][k];
        let inside = |p: Vec3| match k {
            0 => cuts.in_shield(p),
            1 => cuts.in_roof(p),
            _ => cuts.in_lounge(p),
        };
        let set_in = |u: f32, v: f32, deep: f32| {
            let p = hull_at(u, v);
            if inside(p) < -0.3 {
                return p;
            }
            let p = settle(p, HULL_IS);
            p - outwards(p) * deep
        };
        let (mut dark, mut clear) = (Mesh::new(), Mesh::new());
        // (on the flat sides the hull's squares are wider than this edge is)
        dark.paint(CAVITY).near(0.01);
        dark.cut_surface(nu * 4, nv * 2, false, |u, v| set_in(u, v, 0.012), |_, _, p| (inside(p) + 0.012).min(edge - inside(p)));
        clear.paint(PANE);
        clear.cut_surface(nu, nv, false, |u, v| set_in(u, v, 0.016), |_, _, p| inside(p) - edge + 0.010);
        (dark, clear)
    };
    let (white, black, panes) = std::thread::scope(|s| {
        let (a, b) = (s.spawn(&shell), s.spawn(&under));
        let c: Vec<_> = (0..3).map(|k| {
            let pane = &pane;
            s.spawn(move || pane(k))
        }).collect();
        (a.join().expect("the hull"), b.join().expect("the belly"), c.into_iter().map(|h| h.join().expect("a pane")).collect::<Vec<(Mesh, Mesh)>>())
    });
    let whole = |to: &mut Mesh, from: &Mesh| to.add(from, Vec3::ZERO, fang::math::Quat::IDENTITY);
    whole(solid, &white);
    whole(solid, &black);
    solid.paint(CAVITY);
    solid.both(|m| m.surface(1, 120, false, |u, v| {
        let z = mix(-9.96, 2.6, v);
        let y = belly(z) + mix(-0.012, 0.006, u);
        let p = from_side(z, y);
        p - outwards(p) * mix(0.0085, 0.016, u)
    }));
    for (dark, clear) in panes.iter() {
        whole(solid, dark);
        whole(glass, clear);
    }
    // what one sees of the skin's thickness round them
    solid.paint(RUBBER);
    let low = |z: f32, y: f32| settle(from_side(z, y), HULL_IS);
    solid.both(|m| {
        lining(m, &cuts.lounge, 0.0, 0.030, low, outwards);
        // (the windshield's upper edge ends at the crown, ahead of the brow)
        let edge: Vec<(f32, f32)> = finer(&cuts.shield).iter().filter(|p| p.1 < form::hull_top(0.0, p.0) - 0.002).cloned().collect();
        let n = edge.len();
        for i in 0..n {
            let (a, b) = (edge[i], edge[(i + 1) % n]);
            let (p, q) = (from_side(a.0, a.1), from_side(b.0, b.1));
            if (p - q).length() > 0.6 {
                continue;
            }
            let (o, r) = (outwards(p), outwards(q));
            let (l, k) = (0.002 + cuts.lip(p), 0.002 + cuts.lip(q));
            m.quad(p + o * (l - 0.002), q + r * (k - 0.002), q - r * 0.03, p - o * 0.03);
        }
    });
    let roof = |x: f32, z: f32| v3(x, form::hull_top(x, z), z);
    lining(solid, &cuts.roof, 0.0, 0.030, roof, outwards);
    // a narrow post in the cockpit's side pane
    solid.paint(CAVITY);
    solid.both(|m| m.surface(2, 24, false, |u, v| {
        let (y, z) = (mix(1.90, 3.46, v), -5.10 + mix(0.014, -0.014, u));
        let p = from_side(z, y);
        p + outwards(p) * (0.004 - 0.010 * (2.0 * u - 1.0) * (2.0 * u - 1.0))
    }));
    // the lamps in the nose
    solid.paint(CAVITY);
    solid.both(|m| {
        lining(m, &cuts.eyes, 0.0, 0.085, low, outwards);
        m.cut_surface(nu, nv, false, |u, v| {
            let p = hull_at(u, v);
            p - outwards(p) * 0.082
        }, |_, _, p| if p.x > 0.0 { inside_of(&cuts.eyes, p.z, p.y) + 0.02 } else { -1.0 });
        for (z, y, r) in [(-8.93, 1.322, 0.052), (-8.70, 1.340, 0.060)] {
            let p = from_side(z, y);
            let o = (outwards(p) + v3(0.1, 0.0, -0.75)).normalized();
            let foot = p - outwards(p) * 0.086;
            m.paint(NICKEL);
            m.turned(foot, o, &[(0.0, 0.0), (0.0, r), (0.0, r), (0.055, r), (0.062, r * 0.96), (0.055, r * 0.90), (0.020, r * 0.72)], 24);
            m.paint(LENS);
            m.turned(foot, o, &[(0.018, r * 0.80), (0.034, r * 0.66), (0.046, r * 0.38), (0.050, 0.0)], 24);
        }
        m.paint(CAVITY);
    });
    glass.paint(LENS);
    glass.both(|m| m.cut_surface(nu, nv, false, |u, v| {
        let p = hull_at(u, v);
        p - outwards(p) * 0.006
    }, |_, _, p| if p.x > 0.0 { inside_of(&cuts.eyes, p.z, p.y) + 0.005 } else { -1.0 }));
    // two flush latches in the cover beside the cockpit
    solid.paint(NICKEL);
    solid.both(|m| for z in [-4.86, -4.02] {
        let p = from_side(z, 1.56);
        let out = outwards(p);
        let right = v3(0.0, 0.0, -1.0);
        m.slab(p + out * 0.005, right, out.cross(right).normalized(), &round_rect(0.0, 0.0, 0.078, 0.040, 0.019, 5), 0.02);
    });
    transom(solid);
}

// The hatch's outline, `e` wider all round.
fn hatch_out(e: f32) -> Vec<(f32, f32)> {
    let base = hatch();
    let n = base.len();
    (0..n).map(|i| {
        let (p, q) = (base[(i + n - 1) % n], base[(i + 1) % n]);
        let (dx, dy) = (q.0 - p.0, q.1 - p.1);
        let l = (dx * dx + dy * dy).sqrt().max(1.0e-5);
        (base[i].0 + dy / l * e, base[i].1 - dx / l * e)
    }).collect()
}

// The stern round the cargo hatch.
fn transom(solid: &mut Mesh) {
    let s = section(&HULL, 6.40);
    let rim = |q: (f32, f32)| {
        let dy = q.1 - s.m;
        let (n, h) = if dy >= 0.0 { (s.nu, s.c - s.m) } else { (s.nl, s.m - s.b) };
        let f = pow(pow(q.0.abs() / s.w, n) + pow(dy.abs() / h, n), 1.0 / n);
        (q.0 / f, s.m + dy / f)
    };
    // (what closes the gap behind the belly's edge)
    solid.paint(CAVITY);
    solid.surface(112, 1, true, |u, v| {
        let p = s.round(u, 6.399);
        p.lerp(v3(0.0, s.m, 6.399), 0.10 * v)
    });
    // one band after the other, from within: how wide, how far aft its two edges stand
    let bands = [(0.000, 0.026, 6.372, 6.372, RUBBER), (0.026, 0.034, 6.372, 6.408, CAVITY), (0.034, 0.100, 6.408, 6.412, GRAPHITE), (0.100, 0.110, 6.412, 6.425, CAVITY)];
    for (a, b, za, zb, mat) in bands.iter() {
        let (p, q) = (hatch_out(*a), hatch_out(*b));
        solid.paint(*mat);
        let n = p.len();
        for i in 0..n {
            let k = (i + 1) % n;
            solid.quad(v3(p[i].0, p[i].1, *za), v3(q[i].0, q[i].1, *zb), v3(q[k].0, q[k].1, *zb), v3(p[k].0, p[k].1, *za));
        }
    }
    // the white moulding: round, and out to the hull's edge
    let mut inner = Vec::new();
    for p in hatch_out(0.110) {
        // (more corners along the straight sides, for what it meets is curved)
        if let Some(l) = inner.last().cloned() {
            let l: (f32, f32) = l;
            let d = ((p.0 - l.0) * (p.0 - l.0) + (p.1 - l.1) * (p.1 - l.1)).sqrt();
            let m = (d / 0.09) as usize;
            for k in 1..m + 1 {
                inner.push((mix(l.0, p.0, k as f32 / (m + 1) as f32), mix(l.1, p.1, k as f32 / (m + 1) as f32)));
            }
        }
        inner.push(p);
    }
    let (a, b) = (inner[inner.len() - 1], inner[0]);
    for k in 0..8 {
        inner.push((mix(a.0, b.0, k as f32 / 8.0 + 0.06), mix(a.1, b.1, k as f32 / 8.0 + 0.06)));
    }
    let n = inner.len();
    solid.paint(kit::HULL);
    solid.surface(n, 10, true, |u, v| {
        let i = ((u * n as f32 + 0.0001) as usize).min(n - 1);
        let f = u * n as f32 - i as f32;
        let (p, q) = (inner[i], inner[(i + 1) % n]);
        let e = (mix(p.0, q.0, f), mix(p.1, q.1, f));
        let o = rim(e);
        let t = 1.0 - (1.0 - v) * (1.0 - v);
        let t = mix(v, t, 0.5);
        v3(mix(e.0, o.0, t), mix(e.1, o.1, t), 6.425 + 0.045 * (sin(v * TWO_PI * 0.5) * (1.0 - 0.5 * v)) - 0.025 * v)
    });
    // the lamps over the ramp and beside it
    for x in [-0.97f32, 0.97] {
        solid.paint(NICKEL);
        solid.turned(v3(x, 3.418, 6.400), v3(0.0, 0.0, 1.0), &[(0.0, 0.034), (0.020, 0.034), (0.024, 0.030), (0.018, 0.026), (0.014, 0.0)], 16);
        solid.paint(kit::LAMP);
        solid.turned(v3(x, 3.418, 6.400), v3(0.0, 0.0, 1.0), &[(0.0, 0.022), (0.0195, 0.021), (0.021, 0.0)], 16);
    }
}

// ---- the engines

fn engine_at(u: f32, z: f32) -> Vec3 {
    let p = section(&NACELLE, z).round(u, z);
    v3(p.x + ENGINE_X, p.y, p.z)
}
fn engine_out(p: Vec3) -> Vec3 {
    let e = 0.004;
    let g = |a: Vec3| engine_off(p + a) - engine_off(p - a);
    v3(g(v3(e, 0.0, 0.0)), g(v3(0.0, e, 0.0)), g(v3(0.0, 0.0, e))).normalized()
}
fn engine_top(x: f32, z: f32) -> Vec3 {
    let s = section(&NACELLE, z);
    let t = ((x - ENGINE_X) / s.w).abs().min(1.0);
    v3(x, s.m + (s.c - s.m) * pow(1.0 - pow(t, s.nu), 1.0 / s.nu), z)
}

// The right engine.
fn engine(m: &mut Mesh) {
    let cuts = Cuts::new();
    // two openings that let the air out: one across the back of it, one on the shoulder; (x, z)
    let back = outline(&[(ENGINE_X - 0.50, 7.60), (ENGINE_X - 0.38, 7.46), (ENGINE_X, 7.40), (ENGINE_X + 0.38, 7.46), (ENGINE_X + 0.50, 7.60), (ENGINE_X + 0.40, 7.66), (ENGINE_X, 7.60), (ENGINE_X - 0.40, 7.66)], 6);
    let side = outline(&[(3.66, 3.02), (3.76, 3.10), (3.865, 3.55), (3.86, 4.05), (3.80, 4.36), (3.775, 4.05), (3.765, 3.55), (3.70, 3.20)], 6);
    let vents = |p: Vec3| if p.y > 2.9 { inside_of(&back, p.x, p.z).max(inside_of(&side, p.x, p.z)) } else { -1.0 };
    // before the one at the back the skin rises to a hood
    let hood = |p: Vec3| 0.055 * smooth(6.75, 7.44, p.z) * smooth(8.05, 7.62, p.z) * smooth(0.72, 0.35, (p.x - ENGINE_X).abs()) * smooth(2.9, 3.2, p.y);
    let low = |z: f32| curve(&[(1.9, 1.20), (2.2, 1.50), (2.9, 1.60), (4.3, 1.60), (5.4, 1.53), (6.1, 1.44), (6.5, 1.30), (7.0, 1.0)], z);
    let at = |u: f32, z: f32, in_: f32| {
        let p = engine_at(u, z);
        let l = hood(p);
        let p = settle(p, ENGINE_IS);
        if in_ > 0.0 { sunk(p, in_) } else if l > 0.0 { p + engine_out(p) * l } else { p }
    };
    let z_of = |v: f32| mix(1.866, 8.47, v);
    // (what one of the skins does not keep is not worked out)
    let near = |u: f32, z: f32, in_: f32, keeps: &dyn Fn(f32) -> bool| {
        let p = engine_at(u, z);
        if keeps(p.y - low(p.z)) { at(u, z, in_) } else { p }
    };
    let white = |u0: f32| {
        let mut m = Mesh::new();
        m.paint(kit::HULL);
        m.cut_surface(52, 124, false, |u, v| near(u0 + u * 0.5, z_of(v), 0.0, &|h| h > -0.4), |_, _, p| (p.y - low(p.z)).min(mine(p, ENGINE_IS)).min(-cuts.in_bays(p)).min(-vents(p)));
        smoothed(&mut m, 0, ENGINE_IS);
        m
    };
    let black = || {
        let mut m = Mesh::new();
        m.paint(BELLY);
        m.cut_surface(104, 90, false, |u, v| near(u, mix(1.866, 6.9, v), 0.005, &|h| h < 0.4), |_, _, p| (low(p.z) - 0.005 - p.y).min(mine(p, ENGINE_IS)).min(-cuts.in_bays(p)));
        m
    };
    // the seam between the two
    let seam = || {
        let mut m = Mesh::new();
        m.paint(CAVITY).near(0.06);
        m.cut_surface(104, 90, false, |u, v| near(u, mix(1.87, 6.9, v), 0.0115, &|h| h.abs() < 0.4), |_, _, p| (0.012 - (p.y - low(p.z)).abs()).min(mine(p, ENGINE_IS)).min(-cuts.in_bays(p)));
        m
    };
    let skins = std::thread::scope(|s| {
        let all = [s.spawn(|| white(0.0)), s.spawn(|| white(0.5)), s.spawn(&black), s.spawn(&seam)];
        all.map(|h| h.join().expect("an engine's skin"))
    });
    for skin in skins.iter() {
        m.add(skin, Vec3::ZERO, fang::math::Quat::IDENTITY);
    }
    // the vents
    for (edge, deep) in [(&back, 0.15f32), (&side, 0.11)] {
        m.paint(CAVITY);
        let lift = |p: Vec3| {
            let p = settle(p, ENGINE_IS);
            p + engine_out(p) * hood(p)
        };
        lining(m, edge, 0.0, deep, |x, z| lift(engine_top(x, z)), engine_out);
        m.cut_surface(104, 124, false, |u, v| {
            let p = engine_at(u, mix(2.6, 8.2, v));
            p - engine_out(p) * (deep - 0.004 - hood(p))
        }, |_, _, p| if p.y > 2.6 { inside_of(edge, p.x, p.z) + 0.03 } else { -1.0 });
    }
    m.paint(GRAPHITE);
    for k in 0..3 {
        let z = 7.46 + k as f32 * 0.052;
        m.surface(14, 2, false, |u, v| {
            let x = ENGINE_X + mix(-0.45, 0.45, u);
            let p = engine_top(x, z);
            p + engine_out(p) * (hood(p) - 0.055 - 0.045 * v) + v3(0.0, 0.0, 0.045 * v)
        });
        m.surface(14, 2, true, |u, v| {
            let x = ENGINE_X + mix(-0.45, 0.45, u);
            let p = engine_top(x, z + 0.009);
            p + engine_out(p) * (hood(p) - 0.055 - 0.045 * v) + v3(0.0, 0.0, 0.045 * v)
        });
    }
    m.surface(104, 1, false, |u, v| {
        let p = engine_at(u, mix(1.852, 1.880, v));
        p - engine_out(p) * 0.010
    });
    // the mouth: a thick dark lip, and the duct
    m.paint(GRAPHITE);
    m.surface(104, 9, false, |u, v| {
        let z = mix(1.750, 1.862, v * v);
        engine_at(u, z)
    });
    let axis = v3(0.0, 0.0, 1.0);
    let mouth = v3(ENGINE_X, 2.49, 0.0);
    m.turned(mouth, axis, &[(2.00, 0.700), (1.930, 0.702), (1.815, 0.718), (1.778, 0.740), (1.757, 0.768), (1.750, 0.795), (1.752, 0.803)], 104);
    m.paint(CAVITY);
    m.turned(mouth, axis, &[(2.262, 0.682), (2.110, 0.694), (2.00, 0.700)], 64);
    m.paint(ALLOY);
    m.turned(mouth, axis, &[(2.44, 0.672), (2.365, 0.675), (2.262, 0.682)], 64);
    m.paint(CAVITY);
    m.turned(mouth, axis, &[(2.44, 0.0), (2.44, 0.672)], 64);
    // behind the fan what guides the air: blades that stand still
    m.paint(GRAPHITE);
    for k in 0..23 {
        let a = k as f32 / 23.0 * TWO_PI;
        let (o, s) = (v3(cos(a), sin(a), 0.0), v3(-sin(a), cos(a), 0.0));
        for side in [false, true] {
            m.surface(1, 3, side, |u, v| mouth + o * mix(0.19, 0.674, v) + s * (0.045 * (u - 0.5)) + v3(0.0, 0.0, 2.412 + 0.022 * u + if side { 0.004 } else { 0.0 }));
        }
    }
    exhaust(m);
    // two small orange marks
    m.paint(ORANGE);
    for (z, y, long, high) in [(2.66, 2.37, 0.29, 0.062), (8.05, 2.50, 0.20, 0.062)] {
        let s = section(&NACELLE, z);
        let p = v3(ENGINE_X + s.half(y), y, z);
        let n = engine_out(p);
        let along = v3(0.0, 0.0, -1.0);
        let along = (along - n * along.dot(n)).normalized();
        m.slab(p + n * 0.007, along, n.cross(along), &round_rect(0.0, 0.0, long, high, 0.030, 6), 0.02);
    }
}

fn exhaust(m: &mut Mesh) {
    let axis = v3(0.0, 0.0, 1.0);
    let c = v3(ENGINE_X, 2.46, 0.0);
    m.paint(CAVITY);
    m.turned(c, axis, &[(8.455, 0.880), (8.475, 0.884), (8.500, 0.880)], 64);
    m.paint(TITANIUM).grain(3);
    m.turned(c, axis, &[(8.488, 0.870), (8.488, 0.892), (8.488, 0.892), (8.625, 0.874), (8.780, 0.850), (8.900, 0.829), (8.938, 0.820), (8.950, 0.805), (8.948, 0.786), (8.935, 0.766), (8.910, 0.747)], 72);
    m.paint(ALLOY);
    m.turned(c, axis, &[(8.910, 0.747), (8.740, 0.722), (8.480, 0.690), (8.220, 0.645), (7.980, 0.610)].map(|p: (f32, f32)| p), 72);
    m.paint(CAVITY);
    m.turned(c, axis, &[(7.980, 0.610), (7.790, 0.600), (7.790, 0.600), (7.790, 0.0)], 48);
    // petals, each with an edge over the next
    for k in 0..24 {
        let a0 = (k as f32 - 0.02) / 24.0 * TWO_PI;
        m.paint(TITANIUM).tint(if k % 2 == 0 { 0.82 } else { 0.70 }).grain(2);
        m.surface(4, 6, true, |u, v| {
            let z = mix(8.10, 8.80, v);
            let r = curve(&[(8.10, 0.600), (8.45, 0.655), (8.80, 0.712)], z) - 0.014 * u;
            let a = a0 + u * (16.2 / 360.0 * TWO_PI);
            c + v3(cos(a) * r, sin(a) * r, z)
        });
        // (its end, as thick as it is)
        m.surface(4, 1, true, |u, v| {
            let a = a0 + u * (14.9 / 360.0 * TWO_PI);
            let r = 0.712 - 0.014 * u + 0.022 * v;
            c + v3(cos(a) * r, sin(a) * r, 8.80 - 0.004 * v)
        });
    }
    // what stands still in the middle: a cone, and the blades behind it
    m.paint(ALLOY).grain(3);
    m.turned(c, axis, &[(7.80, 0.238), (7.92, 0.238), (8.05, 0.215), (8.20, 0.155), (8.32, 0.075), (8.37, 0.0)], 32);
    m.paint(GRAPHITE);
    for k in 0..16 {
        let a = k as f32 / 16.0 * TWO_PI;
        let (o, s) = (v3(cos(a), sin(a), 0.0), v3(-sin(a), cos(a), 0.0));
        for side in [false, true] {
            m.surface(3, 4, side, |u, v| c + o * mix(0.22, 0.604, v) + s * (0.10 * (u - 0.5) + if side { -0.016 } else { 0.016 } * u * (1.0 - u)) + v3(0.0, 0.0, 7.86 + 0.07 * u + 0.02 * sin(u * 3.1)));
        }
    }
}

fn fan(k: usize) -> Part {
    let mut part = Part::new(Joint::Fan(k));
    let m = &mut part.solid;
    let axis = v3(0.0, 0.0, 1.0);
    m.paint(GRAPHITE).grain(3);
    m.turned(Vec3::ZERO, axis, &[(0.060, 0.208), (0.005, 0.208), (-0.100, 0.200), (-0.210, 0.172), (-0.300, 0.125), (-0.355, 0.065), (-0.375, 0.0)].iter().rev().cloned().collect::<Vec<_>>(), 40);
    m.paint(TITANIUM);
    m.turned(Vec3::ZERO, axis, &[(-0.030, 0.207), (-0.028, 0.212), (-0.012, 0.213), (-0.010, 0.207)], 40);
    let hand = if k == 0 { -1.0 } else { 1.0 };
    for b in 0..19 {
        m.paint(ALLOY).tint(if b % 2 == 0 { 0.94 } else { 1.06 });
        let a0 = b as f32 / 19.0 * TWO_PI;
        for side in [false, true] {
            m.surface(6, 7, !side, |u, v| {
                let r = mix(0.165, 0.664, v);
                // swept back at the tip, twisted from the hub outwards
                let a = a0 + hand * (0.20 * v * v);
                let (o, s) = (v3(cos(a), sin(a), 0.0), v3(-sin(a), cos(a), 0.0));
                let twist = mix(0.55, 1.05, v) * hand;
                let chord = mix(0.120, 0.150, v) * (1.0 - 0.25 * smooth(0.85, 1.0, v));
                let c = (u - 0.5) * chord;
                let thick = 0.0075 * (1.0 - (2.0 * u - 1.0) * (2.0 * u - 1.0)) * mix(1.4, 0.7, v) * if side { -1.0 } else { 1.0 };
                let bow = 0.018 * (1.0 - (2.0 * u - 1.0) * (2.0 * u - 1.0));
                let (ct, st) = (cos(twist), sin(twist));
                // along the chord and across it
                o * r + s * (c * st - (thick + bow) * ct) + axis * (c * ct + (thick + bow) * st)
            });
        }
    }
    part
}

// ---- wings and fins

// A piece of a foil's surface: stations s0 to s1, along `w` from w0 to w1 (Foil::at).
fn sheet(m: &mut Mesh, f: &Foil, own: usize, s: (f32, f32), w: (f32, f32), ns: usize, nw: usize, whole: bool) {
    let less = if own == FIN_IS { 0.006 } else { 0.0 }; // (the fin's dark edge does not lie over the white it stands on)
    // (kit's surface asks for the corners row by row: the stations are worked out once)
    let ribs: Vec<Rib> = (0..ns * 50 + 1).map(|i| {
        let t = i as f32 / (ns * 50) as f32;
        // (closer to the end the stations lie closer)
        let e = f.rows[f.rows.len() - 1][0];
        let t = if s.1 > e - 0.01 { 1.0 - (1.0 - t) * (1.0 - t) } else { t };
        f.rib(mix(s.0, s.1, t))
    }).collect();
    let from = m.v.len();
    m.cut_surface(ns, nw, f.wing, |u, v| {
        let r = &ribs[((u * (ns * 50) as f32 + 0.5) as usize).min(ns * 50)];
        let p = f.at(r, mix(w.0, w.1, v));
        if whole { settle(p, own) } else { p }
    }, |_, _, p| if whole { mine(p, own) - less } else { 1.0 });
    if whole {
        smoothed(m, from, own);
    }
}
// The blunt trailing edge, and the wall where a foil is cut off at `w`, from under to over; facing aft, or ahead.
fn end_wall(m: &mut Mesh, f: &Foil, s: (f32, f32), w: f32, ns: usize, ahead: bool, bulge: f32) {
    m.surface(ns, if bulge != 0.0 { 6 } else { 1 }, f.wing == ahead, |u, v| {
        let r = f.rib(mix(s.0, s.1, u));
        let p = f.at(&r, -w).lerp(f.at(&r, w), v);
        p + v3(0.0, 0.0, bulge * sin(v * TWO_PI * 0.5))
    });
}
// The same where the foil grows out of what it stands on.
fn root_wall(m: &mut Mesh, f: &Foil, own: usize, s: (f32, f32), ns: usize) {
    m.cut_surface(ns, 1, f.wing == false, |u, v| {
        let r = f.rib(mix(s.0, s.1, u));
        settle(f.at(&r, -1.0), own).lerp(settle(f.at(&r, 1.0), own), v)
    }, |_, _, p| mine(p, own) + 0.02);
}
// The wall across a foil at a station, from `w0` to the trailing edge; facing out, or back to the root.
fn rib_wall(m: &mut Mesh, f: &Foil, s: f32, w0: f32, w1: f32, out: bool) {
    let r = f.rib(s);
    m.surface(1, 8, f.wing != out, |u, v| {
        let w = mix(w0, w1, v);
        f.at(&r, -w).lerp(f.at(&r, w), u)
    });
}

fn wing(m: &mut Mesh, flap: &mut Mesh) {
    let f = &WING;
    let (a, b, c) = (4.95, 7.36, 0.8485); // the flap: from, to, and the part of the chord where it begins (its root: 0.72)
    m.paint(kit::HULL);
    sheet(m, f, WING_IS, (3.55, a), (-1.0, 1.0), 26, 84, true);
    sheet(m, f, WING_IS, (a, b), (-c, c), 22, 60, false);
    sheet(m, f, WING_IS, (b, 7.48), (-1.0, 1.0), 2, 60, false);
    m.paint(GRAPHITE);
    sheet(m, f, WING_IS, (7.48, 7.80), (-1.0, 1.0), 12, 60, false);
    end_wall(m, f, (7.48, 7.795), 1.0, 6, false, 0.0);
    m.paint(kit::HULL);
    root_wall(m, f, WING_IS, (3.56, a), 20);
    end_wall(m, f, (b, 7.48), 1.0, 2, false, 0.0);
    m.paint(CAVITY);
    end_wall(m, f, (a, b), c, 22, false, -0.016);
    rib_wall(m, f, a, c, 1.0, true);
    rib_wall(m, f, b, c, 1.0, false);
    // (the gap is 8 mm)
    let (fa, fb, fc) = (a + 0.008, b - 0.008, 0.8535);
    flap.paint(kit::HULL);
    for (w0, w1) in [(-1.0, -fc), (fc, 1.0)] {
        sheet(flap, f, WING_IS, (fa, fb), (w0, w1), 22, 12, false);
    }
    end_wall(flap, f, (fa, fb), fc, 22, true, -0.014);
    end_wall(flap, f, (fa, fb), 1.0, 22, false, 0.0);
    rib_wall(flap, f, fa, fc, 1.0, false);
    rib_wall(flap, f, fb, fc, 1.0, true);
}

fn fin(m: &mut Mesh, rudder: &mut Mesh) {
    let f = &FIN;
    let (a, b, c) = (4.02, 5.02, 0.8307); // (0.69 of the chord)
    let lead = 0.36; // the dark edge: 0.13 of the chord
    for (w0, w1, n, mat) in [(-1.0, -lead, 20, kit::HULL), (-lead, lead, 24, GRAPHITE), (lead, 1.0, 20, kit::HULL)] {
        m.paint(mat);
        sheet(m, f, FIN_IS, (3.53, a), (w0, w1), 22, n, true);
        let (w0, w1) = (f32::max(w0, -c), f32::min(w1, c));
        sheet(m, f, FIN_IS, (a, b), (w0, w1), 20, n, false);
    }
    m.paint(GRAPHITE);
    sheet(m, f, FIN_IS, (b, 5.20), (-1.0, 1.0), 14, 56, false);
    end_wall(m, f, (b, 5.195), 1.0, 8, false, 0.0);
    m.paint(kit::HULL);
    root_wall(m, f, FIN_IS, (3.54, a), 16);
    m.paint(CAVITY);
    end_wall(m, f, (a, b), c, 20, false, -0.010);
    rib_wall(m, f, a, c, 1.0, true);
    rib_wall(m, f, b, c, 1.0, false);
    let (fa, fb, fc) = (a + 0.007, b - 0.007, 0.8355);
    rudder.paint(kit::HULL);
    for (w0, w1) in [(-1.0, -fc), (fc, 1.0)] {
        sheet(rudder, f, FIN_IS, (fa, fb), (w0, w1), 20, 10, false);
    }
    end_wall(rudder, f, (fa, fb), fc, 20, true, -0.010);
    end_wall(rudder, f, (fa, fb), 1.0, 20, false, 0.0);
    rib_wall(rudder, f, fa, fc, 1.0, false);
    rib_wall(rudder, f, fb, fc, 1.0, true);
}

fn mirrored(m: &Mesh) -> Mesh {
    let mut out = m.clone();
    for c in out.v.iter_mut() {
        c.p.x = -c.p.x;
        c.n.x = -c.n.x;
    }
    for t in out.i.chunks_exact_mut(3) {
        t.swap(1, 2);
    }
    out
}

pub fn parts() -> Vec<Part> {
    let mut body = Part::new(Joint::Hull);
    let (sides, flap, rudder) = std::thread::scope(|s| {
        let a = s.spawn(|| {
            let mut m = Mesh::new();
            engine(&mut m);
            m
        });
        let b = s.spawn(|| {
            let (mut m, mut flap) = (Mesh::new(), Mesh::new());
            wing(&mut m, &mut flap);
            (m, flap)
        });
        let c = s.spawn(|| {
            let (mut m, mut rudder) = (Mesh::new(), Mesh::new());
            fin(&mut m, &mut rudder);
            (m, rudder)
        });
        hull(&mut body.solid, &mut body.glass);
        let (a, b, c) = (a.join().expect("an engine"), b.join().expect("a wing"), c.join().expect("a fin"));
        ([a, b.0, c.0], b.1, c.1)
    });
    for side in sides.iter() {
        body.solid.both(|m| m.add(side, Vec3::ZERO, fang::math::Quat::IDENTITY));
    }
    // the lamps at the ends of the wings: red on the left, green on the right
    for (s, mat) in [(-1.0f32, LAMP_RED), (1.0, LAMP_GREEN)] {
        body.solid.paint(mat);
        body.solid.cushion(v3(7.66 * s, 2.532, 6.96), v3(0.030, 0.030, 0.110), 2.6, 7);
    }
    let mut all = vec![body, fan(0), fan(1)];
    for k in 0..2 {
        for (joint, mesh) in [(Joint::Flap(k), &flap), (Joint::Rudder(k), &rudder)] {
            let mut p = Part::new(joint);
            p.solid = if k == 0 { mirrored(mesh) } else { mesh.clone() };
            // told from a point of its hinge, as gear.rs turns it
            let (from, _) = crate::gear::hinge(joint);
            for c in p.solid.v.iter_mut() {
                c.p = c.p - from;
            }
            all.push(p);
        }
    }
    all
}
