// What the cabin's modelling takes beyond kit: lattices of points whose normals come from their neighbours, profiles swept along a path, rounded pads that can be
// bent, flat fills. A lattice is turned so that its normals agree with an `out` that says roughly which way each place should look.

use fang::math::{self, cos, sin, Vec3, TWO_PI};

use crate::kit::{v3, Mesh};

pub const UP: Vec3 = Vec3 { x: 0.0, y: 1.0, z: 0.0 };
pub const DOWN: Vec3 = Vec3 { x: 0.0, y: -1.0, z: 0.0 };
pub const AFT: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 1.0 };
pub const FORE: Vec3 = Vec3 { x: 0.0, y: 0.0, z: -1.0 };
pub const RIGHT: Vec3 = Vec3 { x: 1.0, y: 0.0, z: 0.0 };
pub const LEFT: Vec3 = Vec3 { x: -1.0, y: 0.0, z: 0.0 };

// A number from 0 to 1 that looks like chance and is the same every time.
pub fn chance(k: u32) -> f32 {
    let a = k.wrapping_mul(2654435761).wrapping_add(1013904223);
    let b = (a ^ (a >> 15)).wrapping_mul(2246822519);
    ((b >> 8) & 0xFFFF) as f32 / 65535.0
}

// A smooth hump: 1 at 0, nearly 0 at 2 widths.
pub fn hump(d: f32, width: f32) -> f32 {
    let t = d / width;
    math::exp2(-t * t)
}

// A grid of points, `nu` by `nv` squares, smooth except where two neighbouring points are one and the same (a crease). `wrap`: u goes round and comes back.
// `skip(i, j)` leaves a square out. Returns where its corners start in the mesh.
pub fn holed<F, O, S>(m: &mut Mesh, nu: usize, nv: usize, wrap: bool, at: F, out: O, skip: S) -> usize
where
    F: Fn(usize, usize) -> Vec3,
    O: Fn(Vec3) -> Vec3,
    S: Fn(usize, usize) -> bool,
{
    let wide = if wrap { nu } else { nu + 1 };
    let mut p: Vec<Vec3> = Vec::with_capacity(wide * (nv + 1));
    for j in 0..nv + 1 {
        for i in 0..wide {
            p.push(at(i, j));
        }
    }
    let get = |i: usize, j: usize| p[j * wide + i];
    let near = |a: Vec3, b: Vec3| (a - b).length() < 1.0e-5;
    // the neighbour to one side, unless it is the same point or the one beyond the edge
    let step_u = |i: usize, j: usize, by: i32| {
        let k = i as i32 + by;
        let k = if wrap { ((k + wide as i32) % wide as i32) as usize } else { k.max(0).min(nu as i32) as usize };
        if near(get(k, j), get(i, j)) { i } else { k }
    };
    let step_v = |i: usize, j: usize, by: i32| {
        let k = (j as i32 + by).max(0).min(nv as i32) as usize;
        if near(get(i, k), get(i, j)) { j } else { k }
    };
    let normal = |i: usize, j: usize| {
        let du = |j: usize| get(step_u(i, j, 1), j) - get(step_u(i, j, -1), j);
        let dv = |i: usize| get(i, step_v(i, j, 1)) - get(i, step_v(i, j, -1));
        let mut n = du(j).cross(dv(i));
        if n.length() < 1.0e-9 {
            // a pole or a fold: from the row or the column beside it
            let jj = if j == 0 { 1 } else { j - 1 };
            let ii = if i == 0 { 1 } else { i - 1 };
            n = du(jj).cross(dv(i));
            if n.length() < 1.0e-9 {
                n = du(j).cross(dv(ii));
            }
        }
        n.normalized()
    };
    let mut normals: Vec<Vec3> = Vec::with_capacity(wide * (nv + 1));
    let mut agree = 0.0f32;
    for j in 0..nv + 1 {
        for i in 0..wide {
            let n = normal(i, j);
            agree += n.dot(out(get(i, j)));
            normals.push(n);
        }
    }
    let flip = agree < 0.0;
    let first = m.v.len();
    for j in 0..nv + 1 {
        for i in 0..wide {
            let n = normals[j * wide + i];
            let mut n = if flip { -n } else { n };
            if n.length() < 0.5 {
                n = out(get(i, j)).normalized();
            }
            m.corner(get(i, j), n);
        }
    }
    for j in 0..nv {
        for i in 0..nu {
            if skip(i, j) {
                continue;
            }
            let i1 = (i + 1) % wide;
            let q = [j * wide + i, j * wide + i1, (j + 1) * wide + i1, (j + 1) * wide + i];
            // the shorter diagonal
            let halves = if (p[q[0]] - p[q[2]]).length() <= (p[q[1]] - p[q[3]]).length() + 1.0e-6 { [[0, 1, 2], [0, 2, 3]] } else { [[0, 1, 3], [1, 2, 3]] };
            for h in halves.iter() {
                let (a, b, c) = (q[h[0]], q[h[1]], q[h[2]]);
                if (p[b] - p[a]).cross(p[c] - p[a]).length() < 1.0e-9 {
                    continue;
                }
                let (a, b, c) = ((first + a) as u32, (first + b) as u32, (first + c) as u32);
                m.i.extend_from_slice(&if flip { [a, c, b] } else { [a, b, c] });
            }
        }
    }
    first
}

pub fn lattice<F: Fn(usize, usize) -> Vec3, O: Fn(Vec3) -> Vec3>(m: &mut Mesh, nu: usize, nv: usize, wrap: bool, at: F, out: O) -> usize {
    holed(m, nu, nv, wrap, at, out, |_, _| false)
}

// A profile carried along a path: at each point of the path the profile's (a, b) are metres along `across` and `up` of that point. `closed`: the path comes back.
pub fn sweep<O: Fn(Vec3) -> Vec3>(m: &mut Mesh, path: &[Vec3], across: &[Vec3], up: &[Vec3], profile: &[(f32, f32)], closed: bool, out: O) {
    let n = path.len();
    let nu = if closed { n } else { n - 1 };
    lattice(m, nu, profile.len() - 1, closed, |i, j| path[i] + across[i] * profile[j].0 + up[i] * profile[j].1, out);
}

// The same along a straight run from a to b.
pub fn run<O: Fn(Vec3) -> Vec3>(m: &mut Mesh, a: Vec3, b: Vec3, across: Vec3, up: Vec3, profile: &[(f32, f32)], out: O) {
    sweep(m, &[a, b], &[across, across], &[up, up], profile, false, out);
}

// For an outline in a plane that runs counter-clockwise: which way is outwards at each of its points.
pub fn outward(pts: &[(f32, f32)], closed: bool) -> Vec<(f32, f32)> {
    let n = pts.len();
    let mut all = Vec::with_capacity(n);
    for i in 0..n {
        let a = if i > 0 { pts[i - 1] } else if closed { pts[n - 1] } else { pts[i] };
        let b = if i + 1 < n { pts[i + 1] } else if closed { pts[0] } else { pts[i] };
        let (tx, ty) = (b.0 - a.0, b.1 - a.1);
        let l = (tx * tx + ty * ty).sqrt().max(1.0e-9);
        all.push((ty / l, -tx / l));
    }
    all
}

// An outline with no two points further apart than `step`, and none twice.
pub fn resample(pts: &[(f32, f32)], step: f32, closed: bool) -> Vec<(f32, f32)> {
    let n = pts.len();
    let mut out: Vec<(f32, f32)> = Vec::new();
    let last = if closed { n } else { n - 1 };
    for i in 0..last {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        let l = ((b.0 - a.0) * (b.0 - a.0) + (b.1 - a.1) * (b.1 - a.1)).sqrt();
        if l < 1.0e-5 {
            continue;
        }
        let k = (l / step) as usize + 1;
        for s in 0..k {
            let t = s as f32 / k as f32;
            out.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
        }
    }
    if !closed {
        out.push(pts[n - 1]);
    }
    out
}

// A closed outline without the points that change next to nothing: none is left out that is more than `off` from the line, and no gap grows beyond `far`.
pub fn thin(pts: &[(f32, f32)], off: f32, far: f32) -> Vec<(f32, f32)> {
    let n = pts.len();
    let mut out = vec![pts[0]];
    let mut from = 0;
    for i in 1..n {
        let (a, c) = (pts[from], pts[(i + 1) % n]);
        let (ex, ey) = (c.0 - a.0, c.1 - a.1);
        let l = (ex * ex + ey * ey).sqrt().max(1.0e-6);
        let mut most = 0.0f32;
        for k in from + 1..i + 1 {
            most = most.max(((pts[k].0 - a.0) * ey - (pts[k].1 - a.1) * ex).abs() / l);
        }
        if most > off || l > far {
            out.push(pts[i]);
            from = i;
        }
    }
    out
}

// A point on the smooth curve through `pts` at t from 0 to pts.len() - 1.
pub fn spline(pts: &[(f32, f32)], t: f32) -> (f32, f32) {
    let n = pts.len();
    let k = (t.max(0.0) as usize).min(n - 2);
    let f = t - k as f32;
    let g = |i: i32| pts[(k as i32 + i).max(0).min(n as i32 - 1) as usize];
    let (a, b, c, d) = (g(-1), g(0), g(1), g(2));
    let one = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (c - a) * f + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f + (3.0 * b - a - 3.0 * c + d) * f * f * f);
    (one(a.0, b.0, c.0, d.0), one(a.1, b.1, c.1, d.1))
}

// A flat triangle or four-cornered piece that faces `way`, whichever way round it is given.
pub fn tri(m: &mut Mesh, a: Vec3, b: Vec3, c: Vec3, way: Vec3) {
    if (b - a).cross(c - a).dot(way) >= 0.0 { m.tri(a, b, c) } else { m.tri(a, c, b) }
}
pub fn quad(m: &mut Mesh, a: Vec3, b: Vec3, c: Vec3, d: Vec3, way: Vec3) {
    tri(m, a, b, c, way);
    tri(m, a, c, d, way);
}

// A flat shape that its middle sees whole.
pub fn fill(m: &mut Mesh, pts: &[Vec3], way: Vec3) {
    let n = pts.len();
    let mut mid = Vec3::ZERO;
    for p in pts.iter() {
        mid = mid + *p * (1.0 / n as f32);
    }
    for i in 0..n {
        tri(m, mid, pts[i], pts[(i + 1) % n], way);
    }
}

// Where the ray from c towards p leaves the outline.
fn leaves(outline: &[(f32, f32)], c: (f32, f32), p: (f32, f32)) -> (f32, f32) {
    let (dx, dy) = (p.0 - c.0, p.1 - c.1);
    let n = outline.len();
    let mut best = f32::MAX;
    for i in 0..n {
        let (a, b) = (outline[i], outline[(i + 1) % n]);
        let (ex, ey) = (b.0 - a.0, b.1 - a.1);
        let den = dx * ey - dy * ex;
        if den.abs() < 1.0e-9 {
            continue;
        }
        let s = ((a.0 - c.0) * ey - (a.1 - c.1) * ex) / den;
        let t = ((a.0 - c.0) * dy - (a.1 - c.1) * dx) / den;
        if s > 0.0 && t >= -1.0e-4 && t <= 1.0001 && s < best {
            best = s;
        }
    }
    if best == f32::MAX { p } else { (c.0 + dx * best, c.1 + dy * best) }
}

// The flat ring between two closed outlines of a plane across the ship at z, both seen whole from c; it faces `way`.
pub fn ring(m: &mut Mesh, inner: &[(f32, f32)], outer: &[(f32, f32)], c: (f32, f32), z: f32, way: Vec3) {
    // (close enough together that the chords between the rays do not cut the outer outline's corners)
    let inner = resample(inner, 0.09, true);
    let n = inner.len();
    let mut far = Vec::with_capacity(n);
    for p in inner.iter() {
        far.push(leaves(outer, c, *p));
    }
    for i in 0..n {
        let k = (i + 1) % n;
        let (a, b) = (v3(inner[i].0, inner[i].1, z), v3(inner[k].0, inner[k].1, z));
        let (d, e) = (v3(far[i].0, far[i].1, z), v3(far[k].0, far[k].1, z));
        tri(m, a, b, e, way);
        tri(m, a, e, d, way);
    }
}

// The places across one side of a pad: the bend, the flat cut in `cells`, the other bend; each told as (flat part from -1 to 1, angle).
fn across(bend: usize, cells: usize) -> Vec<(f32, f32, f32)> {
    let mut side = Vec::new();
    for i in 0..bend + 1 {
        side.push((-1.0, -0.7854 * (1.0 - i as f32 / bend as f32), 0.0));
    }
    for i in 1..cells {
        side.push((-1.0 + 2.0 * i as f32 / cells as f32, 0.0, 0.0));
    }
    for i in 0..bend + 1 {
        side.push((1.0, 0.7854 * i as f32 / bend as f32, 0.0));
    }
    side
}

// A box with round edges whose flat sides are cut in `cells` (for x, y, z), each point then moved by `bend_to` (from and to places relative to the middle).
pub fn pad<D: Fn(Vec3) -> Vec3>(m: &mut Mesh, mid: Vec3, size: Vec3, r: f32, steps: usize, cells: [usize; 3], bend_to: D) {
    let h = size * 0.5;
    let r = r.min(h.x * 0.999).min(h.y * 0.999).min(h.z * 0.999);
    let axes = [(0usize, 1usize, 2usize), (1, 2, 0), (2, 0, 1)];
    let unit = [RIGHT, UP, AFT];
    let half = [h.x, h.y, h.z];
    for (o, a, b) in axes.iter() {
        for s in [1.0f32, -1.0] {
            let (out, ea, eb) = (unit[*o] * s, unit[*a] * s, unit[*b]);
            let (la, lb) = (across(steps, cells[*a].max(1)), across(steps, cells[*b].max(1)));
            let mut k = Vec::with_capacity(la.len() * lb.len());
            for (fb, tb, _) in lb.iter() {
                for (fa, ta, _) in la.iter() {
                    let d = (out + ea * math::tan(*ta) + eb * math::tan(*tb)).normalized();
                    let core = ea * (fa * (half[*a] - r)) + eb * (fb * (half[*b] - r)) + out * (half[*o] - r);
                    let p = core + d * r;
                    let mut t1 = if d.x.abs() < 0.9 { RIGHT } else { UP };
                    t1 = (t1 - d * t1.dot(d)).normalized();
                    let t2 = d.cross(t1);
                    let e = 0.002;
                    let mut n = (bend_to(p + t1 * e) - bend_to(p - t1 * e)).cross(bend_to(p + t2 * e) - bend_to(p - t2 * e)).normalized();
                    if n.length() < 0.5 {
                        n = d;
                    }
                    k.push(m.corner(mid + bend_to(p), n));
                }
            }
            let w = la.len();
            for j in 0..lb.len() - 1 {
                for i in 0..w - 1 {
                    let q = j * w + i;
                    m.i.extend_from_slice(&[k[q], k[q + 1], k[q + w + 1], k[q], k[q + w + 1], k[q + w]]);
                }
            }
        }
    }
}

// A thin round cord through the points, open or closed: welts, seams, rails.
pub fn cord(m: &mut Mesh, pts: &[Vec3], r: f32, sides: usize, closed: bool) {
    let n = pts.len();
    if n < 2 {
        return;
    }
    let nu = if closed { n } else { n - 1 };
    let mut side: Vec<Vec3> = Vec::with_capacity(n);
    let mut way: Vec<Vec3> = Vec::with_capacity(n);
    let mut s = v3(0.31, 0.83, 0.47);
    for i in 0..n {
        let a = if i > 0 { pts[i - 1] } else if closed { pts[n - 1] } else { pts[0] };
        let b = if i + 1 < n { pts[i + 1] } else if closed { pts[0] } else { pts[n - 1] };
        let t = (b - a).normalized();
        s = (s - t * s.dot(t)).normalized();
        side.push(s);
        way.push(t);
    }
    let mut first = Vec::with_capacity(n);
    for i in 0..n {
        let b = way[i].cross(side[i]);
        first.push(m.v.len() as u32);
        for k in 0..sides {
            let a = k as f32 / sides as f32 * TWO_PI;
            let o = side[i] * cos(a) + b * sin(a);
            m.corner(pts[i] + o * r, o);
        }
    }
    for i in 0..nu {
        let (p, q) = (first[i], first[(i + 1) % n]);
        for k in 0..sides as u32 {
            let k1 = (k + 1) % sides as u32;
            m.i.extend_from_slice(&[p + k, p + k1, q + k1, p + k, q + k1, q + k]);
        }
    }
    if !closed {
        for (i, dir) in [(0, -way[0]), (n - 1, way[n - 1])] {
            let b = way[i].cross(side[i]);
            let mut end = Vec::with_capacity(sides);
            for k in 0..sides {
                let a = k as f32 / sides as f32 * TWO_PI;
                end.push(pts[i] + (side[i] * cos(a) + b * sin(a)) * r);
            }
            fill(m, &end, dir);
        }
    }
}

// A short round thing: from `foot` along `axis`, `h` long, its edges eased by `c`.
pub fn puck(m: &mut Mesh, foot: Vec3, axis: Vec3, r: f32, h: f32, c: f32, sides: usize) {
    let c = c.min(h * 0.45).min(r * 0.45);
    m.turned(foot, axis, &[(0.0, 0.0), (0.0, r - c), (0.0, r - c), (c, r), (h - c, r), (h, r - c), (h, r - c), (h, 0.0)], sides);
}

// A flat ring or washer on a plane with the normal `axis`: an outer and an inner radius, standing `h` high.
pub fn washer(m: &mut Mesh, foot: Vec3, axis: Vec3, r_in: f32, r_out: f32, h: f32, sides: usize) {
    let c = (h * 0.4).min((r_out - r_in) * 0.4);
    m.turned(foot, axis, &[(0.0, r_out - c), (c, r_out), (h - c, r_out), (h, r_out - c), (h, r_out - c), (h, r_in + c), (h, r_in + c), (h - c, r_in), (0.0, r_in)], sides);
}

// A box with its edges taken off and shaded as if they were round: the cheap block (44 triangles) for corners too small to tell apart.
pub fn chamfer(m: &mut Mesh, mid: Vec3, size: Vec3, r: f32) {
    let h = [size.x * 0.5, size.y * 0.5, size.z * 0.5];
    let r = r.min(h[0] * 0.999).min(h[1] * 0.999).min(h[2] * 0.999);
    // each of the eight corners (a bit an axis) has a point on each of the three faces it touches
    let mut at = [v3(0.0, 0.0, 0.0); 24];
    let mut k = [0u32; 24];
    for c in 0..8 {
        for face in 0..3 {
            let sign = |a: usize| if c >> a & 1 == 1 { 1.0f32 } else { -1.0 };
            let place = |a: usize| sign(a) * if a == face { h[a] } else { h[a] - r };
            let lean = |a: usize| if a == face { sign(a) } else { 0.0 };
            at[c * 3 + face] = v3(place(0), place(1), place(2));
            k[c * 3 + face] = m.corner(mid + at[c * 3 + face], v3(lean(0), lean(1), lean(2)));
        }
    }
    let mut tri = |a: usize, b: usize, c: usize| {
        let out = (at[b] - at[a]).cross(at[c] - at[a]).dot(at[a] + at[b] + at[c]) >= 0.0;
        m.i.extend_from_slice(&if out { [k[a], k[b], k[c]] } else { [k[a], k[c], k[b]] });
    };
    for a in 0..3 {
        let (u, v) = ((a + 1) % 3, (a + 2) % 3);
        for side in 0..4 {
            let (su, sv) = (side & 1, side >> 1);
            // the edge that runs along this axis
            let c0 = su << u | sv << v;
            let c1 = c0 | 1 << a;
            tri(c0 * 3 + u, c1 * 3 + u, c1 * 3 + v);
            tri(c0 * 3 + u, c1 * 3 + v, c0 * 3 + v);
        }
        // the two faces across this axis
        for side in 0..2 {
            let c = [side << a, side << a | 1 << u, side << a | 1 << u | 1 << v, side << a | 1 << v];
            tri(c[0] * 3 + a, c[1] * 3 + a, c[2] * 3 + a);
            tri(c[0] * 3 + a, c[2] * 3 + a, c[3] * 3 + a);
        }
    }
    for c in 0..8 {
        tri(c * 3, c * 3 + 1, c * 3 + 2);
    }
}
