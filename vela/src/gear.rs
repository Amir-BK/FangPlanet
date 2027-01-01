// The legs, the ramp and the doors (SPEC.md 9, 10 and 11.7), and where each moving part is at a moment. This file puts them together and has what the
// others share; the legs and their solvers are in leg.rs, the bays and their doors in bay.rs, the ramp, the cabin's sliding doors and the ramp's lamps in ramp.rs.

use fang::math::{cos, sin, Quat, Vec3, TWO_PI};

use crate::kit::{v3, Mesh};
use crate::{bay, leg, ramp, Joint, Part, Pose, State};

pub const FAN_AT: [f32; 3] = [3.15, 2.49, 2.35]; // (the left one at -x)

// Every rigid piece that moves by itself, and what of the bays, the legs' mounts and the ramp stands still (Joint::Hull).
pub fn parts() -> Vec<Part> {
    let mut all = Vec::new();
    let mut hull = Part::new(Joint::Hull);
    bay::fixed(&mut hull.solid);
    leg::fixed(&mut hull.solid);
    ramp::fixed(&mut hull.solid);
    all.push(hull);
    all.extend(leg::parts());
    all.extend(bay::parts());
    all.extend(ramp::parts());
    all
}

// Where a part is in the ship's frame.
pub fn pose(joint: Joint, s: &State) -> Pose {
    match joint {
        Joint::Hull => still(Vec3::ZERO),
        Joint::Fan(k) => {
            let side = side_of(k);
            Pose { at: v3(side * FAN_AT[0], FAN_AT[1], FAN_AT[2]), turned: Quat::from_axis_angle(v3(0.0, 0.0, 1.0), -side * s.fan), seen: true }
        }
        Joint::Flap(_) | Joint::Rudder(_) => {
            let (at, axis) = hinge(joint);
            Pose { at: at, turned: Quat::from_axis_angle(axis, deflection(joint, s)), seen: true }
        }
        Joint::Ramp | Joint::RampEnd => ramp::pose(joint, s),
        Joint::DoorLeft | Joint::DoorRight => ramp::door_pose(joint, s),
        Joint::Leg(i, piece) => {
            if piece >= leg::ACTUATOR {
                bay::actuator_pose(i, piece - leg::ACTUATOR, s)
            } else if piece >= leg::DOOR {
                bay::door_pose(i, piece - leg::DOOR, s)
            } else {
                leg::pose(i, piece, s)
            }
        }
    }
}

// A point of the hinge of an elevon (SPEC.md 6.4) or a rudder (7.2) and its axis, a unit vector. Their meshes are told from that point, with the ship's axes when
// they are not deflected; 0 is the left one. A positive turn about the axis puts an elevon's trailing edge down and a rudder's to the right.
pub fn hinge(joint: Joint) -> (Vec3, Vec3) {
    match joint {
        // the inboard end of the hinge line, at 0.72 of the chord, and towards the right
        Joint::Flap(k) => {
            let side = side_of(k);
            let (inner, outer) = (v3(side * 4.95, 2.538, 6.022), v3(side * 7.36, 2.538, 7.250));
            (inner, ((outer - inner) * side).normalized())
        }
        // the lower end, at 0.69 of the chord, and upwards
        Joint::Rudder(k) => {
            let side = side_of(k);
            let (low, high) = (v3(side * 3.209, 3.95, 6.156), v3(side * 3.558, 5.05, 7.095));
            (low, (high - low).normalized())
        }
        _ => (Vec3::ZERO, v3(1.0, 0.0, 0.0)),
    }
}

// How far an elevon or a rudder is turned about its axis, radians.
fn deflection(joint: Joint, s: &State) -> f32 {
    let (nose, roll, yaw) = (s.nose.max(-1.0).min(1.0), s.roll.max(-1.0).min(1.0), s.yaw.max(-1.0).min(1.0));
    let degrees = match joint {
        // nose up lifts both trailing edges; a roll to the right lifts the right one and drops the left one
        Joint::Flap(k) => (-12.0 * nose - 16.0 * side_of(k) * roll).max(-21.0).min(21.0),
        _ => 14.0 * yaw,
    };
    degrees * 0.0174533
}

// -1 for the left (0), 1 for the right.
pub fn side_of(k: usize) -> f32 {
    if k == 0 { -1.0 } else { 1.0 }
}

pub fn still(at: Vec3) -> Pose {
    Pose { at: at, turned: Quat::IDENTITY, seen: true }
}

// ------------------------------------------------------------------ time

// Where t is in a stretch from a to b, 0 to 1.
pub fn phase(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).max(0.0).min(1.0)
}
// Slow at both ends (cubic).
pub fn ease(x: f32) -> f32 {
    if x < 0.5 {
        4.0 * x * x * x
    } else {
        let y = 2.0 - 2.0 * x;
        1.0 - y * y * y * 0.5
    }
}

// ------------------------------------------------------------------ frames

// The turn that puts a part's own x, y and z on these (unit, at right angles, right-handed).
pub fn basis(x: Vec3, y: Vec3, z: Vec3) -> Quat {
    let trace = x.x + y.y + z.z;
    let q = if trace > 0.0 {
        let k = (trace + 1.0).sqrt() * 2.0;
        Quat::new((y.z - z.y) / k, (z.x - x.z) / k, (x.y - y.x) / k, 0.25 * k)
    } else if x.x > y.y && x.x > z.z {
        let k = (1.0 + x.x - y.y - z.z).max(0.0).sqrt() * 2.0;
        Quat::new(0.25 * k, (y.x + x.y) / k, (z.x + x.z) / k, (y.z - z.y) / k)
    } else if y.y > z.z {
        let k = (1.0 + y.y - x.x - z.z).max(0.0).sqrt() * 2.0;
        Quat::new((y.x + x.y) / k, 0.25 * k, (z.y + y.z) / k, (z.x - x.z) / k)
    } else {
        let k = (1.0 + z.z - x.x - y.y).max(0.0).sqrt() * 2.0;
        Quat::new((z.x + x.z) / k, (z.y + y.z) / k, 0.25 * k, (x.y - y.x) / k)
    };
    q.normalized()
}

// A piece at `from` whose own z points at `to`; its x stays as near `x` as that allows.
pub fn aim(from: Vec3, to: Vec3, x: Vec3) -> Pose {
    let z = (to - from).normalized();
    let x = (x - z * x.dot(z)).normalized();
    Pose { at: from, turned: basis(x, z.cross(x), z), seen: true }
}

// Where a point of a piece is in the ship's frame.
pub fn place(p: &Pose, local: Vec3) -> Vec3 {
    p.at + p.turned.rotate(local)
}

// ------------------------------------------------------------------ shapes

// The outline round some circles, (u, v, radius): their convex hull, counter-clockwise; `each` points to a full circle.
pub fn hull2(circles: &[(f32, f32, f32)], each: usize) -> Vec<(f32, f32)> {
    let each = fewer(each);
    let mut pts: Vec<(f32, f32)> = Vec::new();
    for c in circles.iter() {
        for i in 0..each {
            let a = (i as f32 + 0.5) / each as f32 * TWO_PI;
            pts.push((c.0 + c.2 * cos(a), c.1 + c.2 * sin(a)));
        }
    }
    convex(pts)
}

// The convex hull of points, counter-clockwise.
pub fn convex(mut pts: Vec<(f32, f32)>) -> Vec<(f32, f32)> {
    pts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let turn = |o: (f32, f32), a: (f32, f32), b: (f32, f32)| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
    let mut out: Vec<(f32, f32)> = Vec::new();
    for half in 0..2 {
        let start = out.len();
        for k in 0..pts.len() {
            let p = if half == 0 { pts[k] } else { pts[pts.len() - 1 - k] };
            while out.len() >= start + 2 && turn(out[out.len() - 2], out[out.len() - 1], p) <= 1.0e-9 {
                out.pop();
            }
            out.push(p);
        }
        out.pop();
    }
    out
}

// A convex outline (counter-clockwise in the plane of u and v through `at`) made `2 * half` thick along u x v, with its edges cut at 45 degrees by `bevel`.
// The wall round it is smooth, so a round end looks round; its two faces are flat.
pub fn extrude(m: &mut Mesh, at: Vec3, u: Vec3, v: Vec3, outline: &[(f32, f32)], half: f32, bevel: f32) {
    let n = outline.len();
    if n < 3 {
        return;
    }
    let w = u.cross(v).normalized();
    let bevel = bevel.min(half * 0.9);
    // each edge's outward direction in the plane
    let edge_out: Vec<(f32, f32)> = (0..n)
        .map(|i| {
            let (a, b) = (outline[i], outline[(i + 1) % n]);
            let (ex, ey) = (b.0 - a.0, b.1 - a.1);
            let l = (ex * ex + ey * ey).sqrt().max(1.0e-9);
            (ey / l, -ex / l)
        })
        .collect();
    let mut inner = Vec::with_capacity(n);
    let mut out_at = Vec::with_capacity(n);
    for i in 0..n {
        let (a, b) = (edge_out[(i + n - 1) % n], edge_out[i]);
        let (x, y) = (a.0 + b.0, a.1 + b.1);
        let l = (x * x + y * y).sqrt().max(1.0e-6);
        let (x, y) = (x / l, y / l);
        let cosine = (x * b.0 + y * b.1).max(0.5);
        inner.push((outline[i].0 - x * bevel / cosine, outline[i].1 - y * bevel / cosine));
        out_at.push((u * x + v * y).normalized());
    }
    let p = |q: (f32, f32), h: f32| at + u * q.0 + v * q.1 + w * h;
    let (mut cu, mut cv) = (0.0, 0.0);
    for q in inner.iter() {
        cu += q.0 / n as f32;
        cv += q.1 / n as f32;
    }
    for i in 0..n {
        let j = (i + 1) % n;
        let (a, b) = (inner[i], inner[j]);
        m.tri(p((cu, cv), half), p(a, half), p(b, half));
        m.tri(p((cu, cv), -half), p(b, -half), p(a, -half));
        if bevel > 1.0e-5 {
            m.quad(p(outline[i], half - bevel), p(outline[j], half - bevel), p(b, half), p(a, half));
            m.quad(p(a, -half), p(b, -half), p(outline[j], -half + bevel), p(outline[i], -half + bevel));
        }
    }
    let first = m.v.len() as u32;
    for i in 0..n {
        m.corner(p(outline[i], -half + bevel), out_at[i]);
        m.corner(p(outline[i], half - bevel), out_at[i]);
    }
    for i in 0..n as u32 {
        let (a, b) = (first + 2 * i, first + 2 * ((i + 1) % n as u32));
        m.i.extend_from_slice(&[a, b, b + 1, a, b + 1, a + 1]);
    }
}

// A ring round an axis: inner and outer radius, its length along the axis about its middle, with small bevels on the outside.
pub fn ring(m: &mut Mesh, middle: Vec3, axis: Vec3, inside: f32, outside: f32, long: f32, sides: usize) {
    let h = long * 0.5;
    let c = (long * 0.25).min((outside - inside) * 0.35).min(0.006);
    let line = [(-h, inside), (-h, outside - c), (-h, outside - c), (-h + c, outside), (-h + c, outside), (h - c, outside), (h - c, outside), (h, outside - c), (h, outside - c), (h, inside), (h, inside), (-h, inside)];
    m.turned(middle, axis, &line, fewer(sides));
}

// The sides that a small round thing really needs: three quarters of what was asked, and never fewer than eight.
fn fewer(sides: usize) -> usize {
    (sides * 3 / 4).max(8).min(sides)
}

// A round pin or drum about x.
pub fn pin_x(m: &mut Mesh, middle: Vec3, r: f32, long: f32, sides: usize) {
    m.bar(middle - v3(long * 0.5, 0.0, 0.0), middle + v3(long * 0.5, 0.0, 0.0), r, fewer(sides));
}

// A box with its edges along the ship's axes (or the part's) cut by `bevel`, in few triangles: its two ends along z are cut all round.
pub fn cbox(m: &mut Mesh, middle: Vec3, size: Vec3, bevel: f32) {
    let (x, y) = (size.x * 0.5, size.y * 0.5);
    let c = bevel.min(x * 0.6).min(y * 0.6);
    let outline = [(-x + c, -y), (x - c, -y), (x, -y + c), (x, y - c), (x - c, y), (-x + c, y), (-x, y - c), (-x, -y + c)];
    extrude(m, middle, v3(1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0), &outline, size.z * 0.5, c);
}

// The wall of a tube round z from one radius: open where something else hides its end. With `inner` under `r`, the end at z1 is closed down to that radius.
pub fn barrel_z(m: &mut Mesh, z0: f32, z1: f32, r: f32, inner: f32, sides: usize) {
    let (z, c) = (v3(0.0, 0.0, 1.0), (r - inner).max(0.0).min(0.006));
    if c > 0.0 {
        m.turned(Vec3::ZERO, z, &[(z0, r), (z1 - c, r), (z1 - c, r), (z1, r - c), (z1, r - c), (z1, inner)], sides);
    } else {
        m.turned(Vec3::ZERO, z, &[(z0, r), (z1, r)], sides);
    }
}

// A hose: a thin tube through the points, with a coupling that closes each end.
pub fn hose(m: &mut Mesh, points: &[Vec3], r: f32) {
    let with: Vec<(Vec3, f32)> = points.iter().map(|p| (*p, r)).collect();
    m.tube(&with, 3, 5);
    let n = points.len();
    for (end, next) in [(points[0], points[1]), (points[n - 1], points[n - 2])] {
        let way = (next - end).normalized();
        m.bar(end - way * 0.005, end + way * 0.017, r * 1.3, 8);
    }
}

// ------------------------------------------------------------------ what holds the pieces together, for the check (vela-look links)

// Pairs of points that are one pin: a point of each of two pieces, in the piece's own frame (Joint::Hull: the ship's). They are at one place in every state.
pub fn pins() -> Vec<(Joint, Vec3, Joint, Vec3)> {
    leg::pins()
}
// Sliding pairs: an outer and an inner piece with one axis, their own z (along it or against it), from where to where along that each reaches from its origin, and how
// much of the two is in one another at least.
pub fn slides() -> Vec<(Joint, [f32; 2], Joint, [f32; 2], f32)> {
    let mut all = leg::slides();
    all.extend(bay::slides());
    all
}
