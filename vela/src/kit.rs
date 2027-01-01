// The tools the ship is made with. All of them add to a Mesh, with the material, the tint and the grain that are set at the time (`paint`, `tint`, `grain`).
//
// Corners are shared within one smooth surface and not between two, so an edge is sharp where two calls meet and soft within one: a box that should look made has a
// bevel (`block`). Triangles go round so that (b - a) x (c - a) points out of the solid, as the normals do.

use fang::math::{self, cos, sin, Quat, Vec3, TWO_PI};

// The materials of SPEC.md 15, by their numbers there; the shader (planet/shaders/ship.frag) has the colours.
pub const HULL: u8 = 1; // warm porcelain
pub const BELLY: u8 = 2; // graphite coating
pub const GRAPHITE: u8 = 3; // satin
pub const CAVITY: u8 = 4; // black
pub const RUBBER: u8 = 5;
pub const ALLOY: u8 = 6; // dark, machined
pub const TITANIUM: u8 = 7; // warm
pub const PANE: u8 = 8; // the cabin's glass: into Part::glass only
pub const ORANGE: u8 = 9;
pub const LENS: u8 = 10;
pub const NICKEL: u8 = 11; // brushed
pub const IVORY: u8 = 12; // solid surface
pub const COMPOSITE: u8 = 13;
pub const HEADLINER: u8 = 14;
pub const MUSHROOM: u8 = 15; // wall panels
pub const OAK: u8 = 16;
pub const OAK_DARK: u8 = 17;
pub const LINEN: u8 = 18;
pub const PILLOW: u8 = 19;
pub const THROW: u8 = 20;
pub const RAMP_GRIP: u8 = 21;
pub const CARGO_FLOOR: u8 = 22;
pub const CERAMIC: u8 = 23;
pub const SOIL: u8 = 24;
pub const LEAF: u8 = 25;
pub const LEAF_UNDER: u8 = 26;
pub const SCREEN: u8 = 27; // instrument glass, dark
pub const RUNNER: u8 = 28;
pub const LEATHER: u8 = 29; // saddle
pub const LEATHER_DARK: u8 = 30;
pub const CARPET: u8 = 31;
pub const LOCKER: u8 = 32;
pub const CASE: u8 = 33;
// what gives light by itself
pub const LAMP: u8 = 34; // warm, the cabin's
pub const LAMP_RED: u8 = 35;
pub const LAMP_GREEN: u8 = 36;
pub const LAMP_WHITE: u8 = 37; // the nose's
pub const DISPLAY_LEFT: u8 = 38; // the three pictures on the instruments; the shader draws them from the place in the ship
pub const DISPLAY_MIDDLE: u8 = 39;
pub const DISPLAY_RIGHT: u8 = 40;
pub const PLANKS: u8 = 41; // an oak floor of boards 0.145 wide that run along z

#[derive(Clone, Copy)]
pub struct Corner {
    pub p: Vec3,
    pub n: Vec3,
    pub mat: u8,
    pub tint: f32, // times the material's colour; 0 to 2
    pub grain: u8, // along which axis wood and brushing run: 0 x, 1 y, 2 z, 3 round the part's own z
}

#[derive(Clone)]
pub struct Mesh {
    pub v: Vec<Corner>,
    pub i: Vec<u32>,
    mat: u8,
    tint: f32,
    grain: u8,
    near: f32,
}

pub fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).max(0.0).min(1.0);
    t * t * (3.0 - 2.0 * t)
}
// x to the power of y, for x >= 0.
pub fn pow(x: f32, y: f32) -> f32 {
    if x <= 1.0e-12 { 0.0 } else { math::exp2(y * math::log2(x)) }
}

// A curve through points (x, value), smooth and never over or under its neighbours (Fritsch and Carlson's way with cubic pieces). The points go up in x.
pub fn curve(points: &[(f32, f32)], x: f32) -> f32 {
    let n = points.len();
    if n == 0 {
        return 0.0;
    }
    if x <= points[0].0 {
        return points[0].1;
    }
    if x >= points[n - 1].0 {
        return points[n - 1].1;
    }
    let mut k = 0;
    while k + 2 < n && x > points[k + 1].0 {
        k += 1;
    }
    let rise = |i: usize| (points[i + 1].1 - points[i].1) / (points[i + 1].0 - points[i].0).max(1.0e-6);
    let lean = |i: usize| {
        if i == 0 {
            return rise(0);
        }
        if i == n - 1 {
            return rise(n - 2);
        }
        let (a, b) = (rise(i - 1), rise(i));
        if a * b <= 0.0 {
            return 0.0;
        }
        let (ha, hb) = (points[i].0 - points[i - 1].0, points[i + 1].0 - points[i].0);
        let (w1, w2) = (2.0 * hb + ha, hb + 2.0 * ha);
        (w1 + w2) / (w1 / a + w2 / b)
    };
    let h = points[k + 1].0 - points[k].0;
    let t = (x - points[k].0) / h;
    let (t2, t3) = (t * t, t * t * t);
    points[k].1 * (2.0 * t3 - 3.0 * t2 + 1.0) + lean(k) * h * (t3 - 2.0 * t2 + t) + points[k + 1].1 * (3.0 * t2 - 2.0 * t3) + lean(k + 1) * h * (t3 - t2)
}

// How far a point of a plane is inside a closed outline (metres, minus outside). The outline is smoothed first if one asks `outline` for it.
pub fn inside_of(outline: &[(f32, f32)], x: f32, y: f32) -> f32 {
    let n = outline.len();
    let (mut near, mut odd) = (f32::MAX, false);
    for i in 0..n {
        let (a, b) = (outline[i], outline[(i + 1) % n]);
        let (ex, ey) = (b.0 - a.0, b.1 - a.1);
        let (px, py) = (x - a.0, y - a.1);
        let t = ((px * ex + py * ey) / (ex * ex + ey * ey).max(1.0e-12)).max(0.0).min(1.0);
        let (dx, dy) = (px - ex * t, py - ey * t);
        near = near.min(dx * dx + dy * dy);
        if (a.1 > y) != (b.1 > y) && x < a.0 + (y - a.1) / (b.1 - a.1) * ex {
            odd = !odd;
        }
    }
    if odd { near.sqrt() } else { -near.sqrt() }
}

// A polygon with round corners: (x, y, radius) of each, `n` steps round a corner.
pub fn cornered(at: &[(f32, f32, f32)], n: usize) -> Vec<(f32, f32)> {
    let mut all = Vec::new();
    for i in 0..at.len() {
        let (a, b, c) = (at[(i + at.len() - 1) % at.len()], at[i], at[(i + 1) % at.len()]);
        let way = |p: (f32, f32, f32)| {
            let (x, y) = (p.0 - b.0, p.1 - b.1);
            let l = (x * x + y * y).sqrt();
            (x / l, y / l)
        };
        let (u, v) = (way(a), way(c));
        let cosine = u.0 * v.0 + u.1 * v.1;
        let half = ((1.0 - cosine) * 0.5).sqrt(); // the sine of half the angle between the sides
        let (along, deep) = (b.2 * (1.0 - half * half).sqrt() / half, b.2 / half);
        let m = (u.0 + v.0, u.1 + v.1);
        let l = (m.0 * m.0 + m.1 * m.1).sqrt();
        let mid = (b.0 + m.0 / l * deep, b.1 + m.1 / l * deep);
        let from = (b.0 + u.0 * along - mid.0, b.1 + u.1 * along - mid.1);
        let to = (b.0 + v.0 * along - mid.0, b.1 + v.1 * along - mid.1);
        let turn = fang::math::atan2(from.0 * to.1 - from.1 * to.0, from.0 * to.0 + from.1 * to.1);
        for k in 0..=n {
            let t = turn * k as f32 / n as f32;
            let (c, s) = (cos(t), sin(t));
            all.push((mid.0 + from.0 * c - from.1 * s, mid.1 + from.0 * s + from.1 * c));
        }
    }
    all
}

// A closed curve through points, `each` pieces between two of them (Catmull and Rom's, centripetal enough for outlines whose points lie evenly).
pub fn outline(points: &[(f32, f32)], each: usize) -> Vec<(f32, f32)> {
    let n = points.len();
    let mut out = Vec::new();
    for i in 0..n {
        let (a, b, c, d) = (points[(i + n - 1) % n], points[i], points[(i + 1) % n], points[(i + 2) % n]);
        for k in 0..each {
            let t = k as f32 / each as f32;
            let one = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
            out.push((one(a.0, b.0, c.0, d.0), one(a.1, b.1, c.1, d.1)));
        }
    }
    out
}

// A rectangle with round corners, from its middle, as an outline that runs counter-clockwise (x to the right, y up).
pub fn round_rect(cx: f32, cy: f32, w: f32, h: f32, r: f32, each: usize) -> Vec<(f32, f32)> {
    let r = r.min(w * 0.5).min(h * 0.5);
    let mut out = Vec::new();
    for (k, (sx, sy)) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)].iter().enumerate() {
        for i in 0..each + 1 {
            let a = (k as f32 + i as f32 / each as f32) * TWO_PI * 0.25;
            out.push((cx + sx * (w * 0.5 - r) + r * cos(a), cy + sy * (h * 0.5 - r) + r * sin(a)));
        }
    }
    out
}

impl Mesh {
    pub fn new() -> Mesh {
        Mesh { v: Vec::new(), i: Vec::new(), mat: HULL, tint: 1.0, grain: 2, near: 0.0 }
    }

    // What the next pieces are made of; the tint goes back to 1.
    pub fn paint(&mut self, mat: u8) -> &mut Mesh {
        self.mat = mat;
        self.tint = 1.0;
        self
    }
    pub fn tint(&mut self, t: f32) -> &mut Mesh {
        self.tint = t;
        self
    }
    pub fn grain(&mut self, axis: u8) -> &mut Mesh {
        self.grain = axis;
        self
    }

    pub fn corner(&mut self, p: Vec3, n: Vec3) -> u32 {
        self.v.push(Corner { p: p, n: n, mat: self.mat, tint: self.tint, grain: self.grain });
        self.v.len() as u32 - 1
    }

    // One flat triangle, counter-clockwise from outside.
    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3) {
        let n = (b - a).cross(c - a);
        if n.length() < 1.0e-9 {
            return;
        }
        let n = n.normalized();
        let k = [self.corner(a, n), self.corner(b, n), self.corner(c, n)];
        self.i.extend_from_slice(&k);
    }
    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3) {
        self.tri(a, b, c);
        self.tri(a, c, d);
    }

    // The next cut surface has finer squares so far round its cuts (and no less than a square's own half), for one that bends there, and for a narrow band between two cuts.
    pub fn near(&mut self, far: f32) -> &mut Mesh {
        self.near = far;
        self
    }

    // A smooth surface: `at(u, v)` for u and v from 0 to 1 in `nu` and `nv` steps; its outside is where (d/du) x (d/dv) points, or the other way with `flip`.
    pub fn surface<F: Fn(f32, f32) -> Vec3>(&mut self, nu: usize, nv: usize, flip: bool, at: F) {
        self.cut_surface(nu, nv, flip, at, |_, _, _| 1.0);
    }

    // The same with pieces cut out: it is there where `keep(u, v, p)` is over 0. The cut runs smoothly through the squares, so give `keep` as a distance in metres
    // (or anything that is close to linear near 0). The material may change from corner to corner: see `surface_of`.
    pub fn cut_surface<F: Fn(f32, f32) -> Vec3, K: Fn(f32, f32, Vec3) -> f32>(&mut self, nu: usize, nv: usize, flip: bool, at: F, keep: K) {
        let mat = self.mat;
        self.surface_of(nu, nv, flip, at, keep, |_, _, _| mat);
    }

    // The same, and `of(u, v, p)` says what it is made of there. Between two materials the edge follows the squares: cut the surface in two for a clean one.
    pub fn surface_of<F: Fn(f32, f32) -> Vec3, K: Fn(f32, f32, Vec3) -> f32, M: Fn(f32, f32, Vec3) -> u8>(&mut self, nu: usize, nv: usize, flip: bool, at: F, keep: K, of: M) {
        let (du, dv) = (1.0 / nu as f32, 1.0 / nv as f32);
        let normal = |u: f32, v: f32| {
            let e = 0.02;
            let (u0, u1, v0, v1) = ((u - e * du).max(0.0), (u + e * du).min(1.0), (v - e * dv).max(0.0), (v + e * dv).min(1.0));
            let mut n = (at(u1, v) - at(u0, v)).cross(at(u, v1) - at(u, v0));
            if n.length() < 1.0e-10 {
                // a pole: a little way in
                let (a, b) = (mix(u, 0.5, 0.02), mix(v, 0.5, 0.02));
                n = (at((a + e * du).min(1.0), b) - at(a - e * du, b)).cross(at(a, (b + e * dv).min(1.0)) - at(a, b - e * dv));
            }
            let n = n.normalized();
            if flip { Vec3::ZERO - n } else { n }
        };
        // A corner of a grid: where in u and v, where in space, how far inside the cut, and its number once it is in the mesh.
        struct Knot(f32, f32, Vec3, f32, u32);
        let mut row: Vec<Knot> = Vec::with_capacity((nu + 1) * (nv + 1));
        for j in 0..nv + 1 {
            for i in 0..nu + 1 {
                let (u, v) = (i as f32 * du, j as f32 * dv);
                let p = at(u, v);
                row.push(Knot(u, v, p, keep(u, v, p), u32::MAX));
            }
        }
        let was = self.mat;
        // one square of a grid, whose corners are `q`, going round
        let square = |mesh: &mut Mesh, row: &mut Vec<Knot>, q: [usize; 4]| {
            // the shorter diagonal
            let halves = if (row[q[0]].2 - row[q[2]].2).length() <= (row[q[1]].2 - row[q[3]].2).length() { [[0, 1, 2], [0, 2, 3]] } else { [[0, 1, 3], [1, 2, 3]] };
            for h in halves.iter() {
                let t = [q[h[0]], q[h[1]], q[h[2]]];
                if t.iter().all(|k| row[*k].3 <= 0.0) {
                    continue;
                }
                let mut shape: Vec<u32> = Vec::with_capacity(4);
                for e in 0..3 {
                    let (a, b) = (t[e], t[(e + 1) % 3]);
                    if row[a].3 > 0.0 {
                        if row[a].4 == u32::MAX {
                            let (u, v, p) = (row[a].0, row[a].1, row[a].2);
                            mesh.mat = of(u, v, p);
                            row[a].4 = mesh.corner(p, normal(u, v));
                        }
                        shape.push(row[a].4);
                    }
                    if (row[a].3 > 0.0) != (row[b].3 > 0.0) {
                        // where between the two the cut runs: found on the surface itself
                        let (ua, va, ub, vb) = (row[a].0, row[a].1, row[b].0, row[b].1);
                        let (mut lo, mut hi, mut f) = (0.0f32, 1.0f32, row[a].3 / (row[a].3 - row[b].3));
                        for _ in 0..6 {
                            let (u, v) = (mix(ua, ub, f), mix(va, vb, f));
                            if (keep(u, v, at(u, v)) > 0.0) == (row[a].3 > 0.0) { lo = f } else { hi = f }
                            f = 0.5 * (lo + hi);
                        }
                        let (u, v) = (mix(ua, ub, f), mix(va, vb, f));
                        let p = at(u, v);
                        mesh.mat = of(u, v, p);
                        shape.push(mesh.corner(p, normal(u, v)));
                    }
                }
                for e in 2..shape.len() {
                    let (a, b, c) = (shape[0], shape[e - 1], shape[e]);
                    let p = |k: u32| mesh.v[k as usize].p;
                    if (p(b) - p(a)).cross(p(c) - p(a)).length() > 1.0e-10 {
                        mesh.i.extend_from_slice(&if flip { [a, c, b] } else { [a, b, c] });
                    }
                }
            }
        };
        const FINE: usize = 4;
        let near = self.near;
        self.near = 0.0;
        let corners = |i: usize, j: usize| {
            let k = j * (nu + 1) + i;
            [k, k + 1, k + nu + 2, k + nu + 1]
        };
        // the squares a cut runs through or near to are made of finer ones, so that it is smooth; along a side that is not finer over there too, they lie on its line
        let fine_at: Vec<bool> = (0..nu * nv).map(|s| {
            let q = corners(s % nu, s / nu);
            let there = q.iter().filter(|k| row[**k].3 > 0.0).count();
            let far = if near > 0.0 { near.max((row[q[0]].2 - row[q[2]].2).length().max((row[q[1]].2 - row[q[3]].2).length()) * 0.6) } else { 0.0 };
            (there > 0 && there < 4) || q.iter().any(|k| row[*k].3.abs() < far)
        }).collect();
        for j in 0..nv {
            for i in 0..nu {
                let q = corners(i, j);
                if !fine_at[j * nu + i] {
                    square(self, &mut row, q);
                } else {
                    // (the sides below, above, at the left and at the right)
                    let other = |there: bool, s: usize| there && !fine_at[s];
                    let s = j * nu + i;
                    let lines = [other(j > 0, s.wrapping_sub(nu)), other(j + 1 < nv, s + nu), other(i > 0, s.wrapping_sub(1)), other(i + 1 < nu, s + 1)];
                    let mut fine: Vec<Knot> = Vec::with_capacity((FINE + 1) * (FINE + 1));
                    for b in 0..FINE + 1 {
                        for a in 0..FINE + 1 {
                            let (fa, fb) = (a as f32 / FINE as f32, b as f32 / FINE as f32);
                            let (u, v) = ((i as f32 + fa) * du, (j as f32 + fb) * dv);
                            let mut p = at(u, v);
                            let d = keep(u, v, p);
                            let line = if b == 0 && lines[0] { Some((q[0], q[1], fa)) } else if b == FINE && lines[1] { Some((q[3], q[2], fa)) } else if a == 0 && lines[2] { Some((q[0], q[3], fb)) } else if a == FINE && lines[3] { Some((q[1], q[2], fb)) } else { None };
                            if let Some((s, e, f)) = line {
                                p = row[s].2.lerp(row[e].2, f);
                            }
                            fine.push(Knot(u, v, p, d, u32::MAX));
                        }
                    }
                    for b in 0..FINE {
                        for a in 0..FINE {
                            let k = b * (FINE + 1) + a;
                            square(self, &mut fine, [k, k + 1, k + FINE + 2, k + FINE + 1]);
                        }
                    }
                }
            }
        }
        self.mat = was;
    }

    // A box with round edges, from its middle; the edges are cut in `steps` pieces (1 is a plain bevel, 2 or 3 looks round).
    pub fn block(&mut self, middle: Vec3, size: Vec3, r: f32, steps: usize) {
        let h = size * 0.5;
        let r = r.min(h.x * 0.999).min(h.y * 0.999).min(h.z * 0.999).max(0.0);
        // each face is a grid whose outer squares bend round
        let n = if r > 0.0 { steps.max(1) } else { 0 };
        // the places across a face: the bend, then the flat middle, then the other bend; each told as (flat part, angle)
        let mut side: Vec<(f32, f32)> = Vec::new();
        for i in 0..n + 1 {
            side.push((-1.0, if n == 0 { 0.0 } else { -0.7854 * (1.0 - i as f32 / n as f32) }));
        }
        for i in 0..n + 1 {
            side.push((1.0, if n == 0 { 0.0 } else { 0.7854 * i as f32 / n as f32 }));
        }
        let axes = [(v3(1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0), v3(0.0, 0.0, 1.0)), (v3(0.0, 1.0, 0.0), v3(0.0, 0.0, 1.0), v3(1.0, 0.0, 0.0)), (v3(0.0, 0.0, 1.0), v3(1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0))];
        for (out, a, b) in axes.iter() {
            for s in [1.0f32, -1.0] {
                let (out, a, b) = (*out * s, *a * s, *b);
                let mut k = Vec::new();
                for (fb, tb) in side.iter() {
                    for (fa, ta) in side.iter() {
                        let d = (out + a * math::tan(*ta) + b * math::tan(*tb)).normalized();
                        let core = a * (fa * (h.dot(a).abs() - r)) + b * (fb * (h.dot(b).abs() - r)) + out * (h.dot(out).abs() - r);
                        k.push(self.corner(middle + core + d * r, d));
                    }
                }
                let w = side.len();
                for j in 0..w - 1 {
                    for i in 0..w - 1 {
                        let q = j * w + i;
                        self.i.extend_from_slice(&[k[q], k[q + 1], k[q + w + 1], k[q], k[q + w + 1], k[q + w]]);
                    }
                }
            }
        }
    }

    // A cushion: a box whose every side swells, `e` from 2 (an egg) to about 8 (a box).
    pub fn cushion(&mut self, middle: Vec3, size: Vec3, e: f32, n: usize) {
        let h = size * 0.5;
        let s = |v: f32, k: f32| if v < 0.0 { -pow(-v, k) } else { pow(v, k) };
        let k = 2.0 / e;
        self.surface(n * 2, n, false, |u, v| {
            let (a, b) = (-u * TWO_PI, (v - 0.5) * TWO_PI * 0.5);
            middle + v3(h.x * s(cos(b), k) * s(cos(a), k), h.y * s(sin(b), k), h.z * s(cos(b), k) * s(sin(a), k))
        });
    }

    // Turned on a lathe: the outline (along the axis, radius) round an axis from `foot`, `axis` a unit vector. Where two points are the same the edge is sharp.
    // It runs so that the outside is on the left of somebody who walks along the outline with the axis on their right: from the foot up for a solid.
    pub fn turned(&mut self, foot: Vec3, axis: Vec3, outline: &[(f32, f32)], sides: usize) {
        let side = if axis.x.abs() > 0.9 { v3(0.0, 1.0, 0.0) } else { v3(1.0, 0.0, 0.0) };
        let b = axis.cross(side).normalized();
        let a = b.cross(axis);
        let n = outline.len();
        let same = |i: usize, j: usize| (outline[i].0 - outline[j].0).abs() + (outline[i].1 - outline[j].1).abs() < 1.0e-6;
        let mut before: Option<u32> = None;
        for i in 0..n {
            // the lean of the outline here, from the neighbours on this side of a sharp edge
            let p = if i > 0 && !same(i - 1, i) { i - 1 } else { i };
            let q = if i + 1 < n && !same(i + 1, i) { i + 1 } else { i };
            let (mut nu, mut nr) = (0.0, 0.0);
            for (x, y) in [(p, i), (i, q)] {
                let (du, dr) = (outline[y].0 - outline[x].0, outline[y].1 - outline[x].1);
                let l = (du * du + dr * dr).sqrt();
                if l > 1.0e-6 {
                    nu -= dr / l;
                    nr += du / l;
                }
            }
            let l = (nu * nu + nr * nr).sqrt().max(1.0e-6);
            let first = self.v.len() as u32;
            for k in 0..sides + 1 {
                let t = k as f32 / sides as f32 * TWO_PI;
                let out = a * cos(t) + b * sin(t);
                self.corner(foot + axis * outline[i].0 + out * outline[i].1, (axis * nu + out * nr) * (1.0 / l));
            }
            if let Some(o) = before.filter(|_| !same(i - 1, i)) {
                for k in 0..sides as u32 {
                    let (p0, p1, q0, q1) = (o + k, o + k + 1, first + k, first + k + 1);
                    if outline[i - 1].1 > 1.0e-6 {
                        self.i.extend_from_slice(&[p0, p1, q1]);
                    }
                    if outline[i].1 > 1.0e-6 {
                        self.i.extend_from_slice(&[p0, q1, q0]);
                    }
                }
            }
            before = Some(first);
        }
    }

    // A round bar from a to b with a small bevel at both ends.
    pub fn bar(&mut self, a: Vec3, b: Vec3, r: f32, sides: usize) {
        let l = (b - a).length();
        if l < 1.0e-5 {
            return;
        }
        let c = (r * 0.18).min(l * 0.3);
        self.turned(a, (b - a) * (1.0 / l), &[(0.0, 0.0), (0.0, r - c), (0.0, r - c), (c, r), (c, r), (l - c, r), (l - c, r), (l, r - c), (l, r - c), (l, 0.0)], sides);
    }

    // A tube along a smooth curve through the points, each with its radius.
    pub fn tube(&mut self, points: &[(Vec3, f32)], each: usize, sides: usize) {
        let n = points.len();
        if n < 2 {
            return;
        }
        let at = |t: f32| {
            let k = (t as usize).min(n - 2);
            let f = t - k as f32;
            let g = |i: i32| points[(k as i32 + i).max(0).min(n as i32 - 1) as usize];
            let (a, b, c, d) = (g(-1).0, g(0).0, g(1).0, g(2).0);
            let p = (b * 2.0 + (c - a) * f + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (f * f) + (b * 3.0 - a - c * 3.0 + d) * (f * f * f)) * 0.5;
            (p, mix(g(0).1, g(1).1, f))
        };
        let steps = (n - 1) * each;
        let mut side = v3(0.31, 0.83, 0.47);
        let mut before = 0u32;
        for i in 0..steps + 1 {
            let t = i as f32 / each as f32;
            let (p, r) = at(t);
            let way = (at((t + 0.05).min(n as f32 - 1.0)).0 - at((t - 0.05).max(0.0)).0).normalized();
            side = (side - way * side.dot(way)).normalized();
            let b = way.cross(side);
            let first = self.v.len() as u32;
            for k in 0..sides + 1 {
                let a = k as f32 / sides as f32 * TWO_PI;
                let out = side * cos(a) + b * sin(a);
                self.corner(p + out * r, out);
            }
            if i > 0 {
                for k in 0..sides as u32 {
                    let (p0, p1, q0, q1) = (before + k, before + k + 1, first + k, first + k + 1);
                    self.i.extend_from_slice(&[p0, p1, q1, p0, q1, q0]);
                }
            }
            before = first;
        }
    }

    // A flat shape: the outline (counter-clockwise) in the plane through `at` of `right` and `up`, filled, facing right x up. It must be one that its middle sees whole.
    pub fn plate(&mut self, at: Vec3, right: Vec3, up: Vec3, outline: &[(f32, f32)]) {
        let n = outline.len();
        let out = right.cross(up).normalized();
        let (mut x, mut y) = (0.0, 0.0);
        for p in outline.iter() {
            x += p.0 / n as f32;
            y += p.1 / n as f32;
        }
        let m = self.corner(at + right * x + up * y, out);
        let first = self.v.len() as u32;
        for p in outline.iter() {
            self.corner(at + right * p.0 + up * p.1, out);
        }
        for k in 0..n as u32 {
            self.i.extend_from_slice(&[m, first + k, first + (k + 1) % n as u32]);
        }
    }

    // The wall that the outline leaves when it is pushed back from the plane by `deep` (against right x up). Facing outwards, or into the hole with `hole`.
    pub fn wall(&mut self, at: Vec3, right: Vec3, up: Vec3, outline: &[(f32, f32)], deep: f32, hole: bool) {
        let n = outline.len();
        let back = right.cross(up).normalized() * -deep;
        let first = self.v.len() as u32;
        for i in 0..n {
            let (p, q) = (outline[(i + n - 1) % n], outline[(i + 1) % n]);
            let way = (right * (q.0 - p.0) + up * (q.1 - p.1)).normalized();
            let mut out = way.cross(right.cross(up)).normalized();
            if hole {
                out = Vec3::ZERO - out;
            }
            let o = at + right * outline[i].0 + up * outline[i].1;
            self.corner(o, out);
            self.corner(o + back, out);
        }
        for k in 0..n as u32 {
            let (a, b) = (first + 2 * k, first + 2 * ((k + 1) % n as u32));
            self.i.extend_from_slice(&if hole { [a, b, b + 1, a, b + 1, a + 1] } else { [a, b + 1, b, a, a + 1, b + 1] });
        }
    }

    // A plate with a thickness, its front edge beveled by r.
    pub fn slab(&mut self, at: Vec3, right: Vec3, up: Vec3, outline: &[(f32, f32)], deep: f32) {
        self.plate(at, right, up, outline);
        self.wall(at, right, up, outline, deep, false);
        let back = right.cross(up).normalized() * -deep;
        let turned: Vec<(f32, f32)> = outline.iter().rev().map(|p| (-p.0, p.1)).rev().collect();
        // (seen from behind right is left)
        let round: Vec<(f32, f32)> = turned.into_iter().rev().collect();
        self.plate(at + back, right * -1.0, up, &round);
    }

    // All of another mesh, turned and moved.
    pub fn add(&mut self, from: &Mesh, at: Vec3, q: Quat) {
        let first = self.v.len() as u32;
        for c in from.v.iter() {
            self.v.push(Corner { p: at + q.rotate(c.p), n: q.rotate(c.n), ..*c });
        }
        self.i.extend(from.i.iter().map(|k| k + first));
    }

    // All that `make` adds, and its mirror image on the other side of x = 0.
    pub fn both<F: FnOnce(&mut Mesh)>(&mut self, make: F) {
        let (v0, i0) = (self.v.len(), self.i.len());
        make(self);
        let (v1, i1) = (self.v.len(), self.i.len());
        for k in v0..v1 {
            let mut c = self.v[k];
            c.p.x = -c.p.x;
            c.n.x = -c.n.x;
            self.v.push(c);
        }
        let by = (v1 - v0) as u32;
        for t in (i0..i1).step_by(3) {
            let (a, b, c) = (self.i[t] + by, self.i[t + 1] + by, self.i[t + 2] + by);
            self.i.extend_from_slice(&[a, c, b]);
        }
    }

    pub fn triangles(&self) -> usize {
        self.i.len() / 3
    }
}
