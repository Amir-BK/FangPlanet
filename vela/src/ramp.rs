// The rear hatch, which swings down and is the upper leaf of the ramp (SPEC.md 10), the lower leaf that slides out of it to the ground, the ramp's lamps and hinge
// motors (8.3), and the two sliding doors between the lounge and the cargo bay (11.7).
//
// A leaf's own frame: x to the right, z along it away from the hinge, y through it from its outer skin (0) to what one walks on. Closed it stands in the transom
// with its outside flush at z = 6.40; down, y is up.

use fang::math::{atan2, Quat, Vec3, HALF_PI};

use crate::form::hatch;
use crate::gear::{cbox, ease, extrude, phase, pin_x, ring, still};
use crate::kit::{v3, Mesh, ALLOY, BELLY, CAVITY, COMPOSITE, GRAPHITE, HULL, LAMP, NICKEL, OAK, ORANGE, RAMP_GRIP, RUBBER};
use crate::{Joint, Part, Pose, State};

pub const HINGE: [f32; 3] = [0.0, 1.150, 6.400];
const UP_THICK: f32 = 0.122;
const HALF: f32 = 1.0425; // of the upper leaf
const LONG: f32 = 2.193; // of the upper leaf
const HEEL: f32 = 0.33; // the sloped end at the hinge, which lies level with the deck when the ramp is down
const TONGUE: f32 = 2.120; // how far the lower leaf's nose reaches when it is in
const LOW_LONG: f32 = 1.820;
const LOW_HALF: f32 = 0.9725;
// the rollers that stand on the ground: their axis and radius, in the lower leaf's frame when it is in
const PAD_Y: f32 = 0.036;
const PAD_Z: f32 = 2.075;
const PAD_R: f32 = 0.018;
const RUN: f32 = 3.16; // how far aft of the hinge the rollers stand

// The slope of the open ramp and where the rollers then are along it, for ground of that height under its end.
fn reach(ground: f32) -> (f32, f32) {
    let drop = HINGE[1] - ground.max(-0.70).min(0.50) - PAD_R;
    let far = (RUN * RUN + drop * drop - PAD_Y * PAD_Y).sqrt();
    (atan2(drop, RUN) + atan2(PAD_Y, far), far)
}

// It swings first, then the lower leaf slides out.
pub fn pose(joint: Joint, s: &State) -> Pose {
    let open = s.ramp.max(0.0).min(1.0);
    let (slope, far) = reach(s.ramp_ground);
    let angle = -HALF_PI + (HALF_PI + slope) * ease(phase(open, 0.0, 0.70));
    let turned = Quat::from_axis_angle(v3(1.0, 0.0, 0.0), angle);
    let slide = if joint == Joint::RampEnd { (far - PAD_Z) * ease(phase(open, 0.62, 1.0)) } else { 0.0 };
    Pose { at: v3(HINGE[0], HINGE[1], HINGE[2]) + turned.rotate(v3(0.0, 0.0, slide)), turned: turned, seen: true }
}

// The cabin's doors slide into the walls.
pub fn door_pose(joint: Joint, s: &State) -> Pose {
    let side = if joint == Joint::DoorLeft { -1.0 } else { 1.0 };
    still(v3(side * (0.4375 + 0.87 * ease(s.door.max(0.0).min(1.0))), 2.2425, 2.20))
}

// ------------------------------------------------------------------ flat pieces

// A convex outline cut down to one side of a line: where a * x + b * z <= c.
fn cut(outline: &[(f32, f32)], a: f32, b: f32, c: f32) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    for i in 0..outline.len() {
        let (p, q) = (outline[i], outline[(i + 1) % outline.len()]);
        let (dp, dq) = (a * p.0 + b * p.1 - c, a * q.0 + b * q.1 - c);
        if dp <= 0.0 {
            out.push(p);
        }
        if (dp <= 0.0) != (dq <= 0.0) {
            let f = dp / (dp - dq);
            out.push((p.0 + (q.0 - p.0) * f, p.1 + (q.1 - p.1) * f));
        }
    }
    out
}

// A plate of a leaf: the outline (x, z) between two depths y.
fn flat(m: &mut Mesh, outline: &[(f32, f32)], y0: f32, y1: f32, bevel: f32) {
    extrude(m, v3(0.0, (y0 + y1) * 0.5, 0.0), v3(1.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), outline, (y1 - y0) * 0.5, bevel);
}
fn rect(x0: f32, x1: f32, z0: f32, z1: f32) -> [(f32, f32); 4] {
    [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]
}
// A bar across a leaf with the side view (z, y), which is convex and counter-clockwise with z to the right.
fn profile(m: &mut Mesh, side_view: &[(f32, f32)], x0: f32, x1: f32, bevel: f32) {
    extrude(m, v3((x0 + x1) * 0.5, 0.0, 0.0), v3(0.0, 0.0, 1.0), v3(0.0, 1.0, 0.0), side_view, (x1 - x0) * 0.5, bevel);
}
fn ribs(m: &mut Mesh, half: f32, y0: f32, y1: f32, z0: f32, z1: f32) {
    let n = ((z1 - z0) / 0.042) as usize;
    for i in 0..n + 1 {
        let z = z0 + i as f32 * 0.042;
        m.block(v3(0.0, (y0 + y1) * 0.5, z + 0.008), v3(2.0 * half, y1 - y0, 0.016), 0.0, 1);
    }
}

// The hatch's outline in the leaf's frame.
fn leaf_outline() -> Vec<(f32, f32)> {
    hatch().iter().map(|p| (p.0 * HALF / 1.05, 0.004 + (p.1 - 1.15) * (LONG - 0.004) / 2.2)).collect()
}

// ------------------------------------------------------------------ the upper leaf

fn upper(m: &mut Mesh) {
    let all = leaf_outline();
    // the outer skin: graphite where it meets the ground's dirt
    m.paint(BELLY);
    flat(m, &cut(&all, 0.0, 1.0, 0.450), 0.0, 0.017, 0.006);
    m.paint(HULL);
    flat(m, &cut(&all, 0.0, -1.0, -0.456), 0.0, 0.017, 0.006);
    // a groove round the panel, and a recessed grip
    m.paint(CAVITY);
    let mut seam: Vec<(Vec3, f32)> = [(-0.90f32, 0.56f32), (-0.30, 0.56), (0.30, 0.56), (0.90, 0.56), (0.93, 0.62), (0.93, 1.30), (0.93, 1.88), (0.86, 1.98), (0.72, 2.03), (0.0, 2.04), (-0.72, 2.03), (-0.86, 1.98), (-0.93, 1.88), (-0.93, 1.30), (-0.93, 0.62)].iter().map(|p| (v3(p.0, 0.001, p.1), 0.0048)).collect();
    let first = seam[0];
    seam.push(first);
    m.tube(&seam, 2, 6);
    flat(m, &rect(-0.16, 0.16, 0.700, 0.775), -0.005, 0.004, 0.002);
    m.paint(NICKEL);
    m.bar(v3(-0.13, -0.008, 0.737), v3(0.13, -0.008, 0.737), 0.007, 8);
    m.paint(ORANGE);
    for s in [-1.0f32, 1.0] {
        flat(m, &rect(s * 0.80 - 0.055, s * 0.80 + 0.055, 0.300, 0.330), -0.005, 0.003, 0.002);
    }
    // the two side beams, with room for the lower leaf between them
    for s in [-1.0f32, 1.0] {
        m.paint(ALLOY).tint(0.85);
        let beam = cut(&cut(&all, -s, 0.0, -0.978), 0.0, -1.0, -0.270);
        flat(m, &beam, 0.012, 0.102, 0.006);
    }
    // what one walks on
    m.paint(COMPOSITE);
    flat(m, &cut(&cut(&all, 0.0, 1.0, 2.080), 0.0, -1.0, -HEEL), 0.100, UP_THICK, 0.005);
    // its lip at the far end, falling to the lower leaf
    m.paint(NICKEL);
    profile(m, &[(2.076, 0.1005), (2.186, 0.1005), (2.186, 0.1100), (2.076, 0.1245)], -0.790, 0.790, 0.0022);
    // the threshold plate: level with the deck when the ramp is down
    m.paint(NICKEL).tint(0.75);
    profile(m, &[(0.006, 0.0165), (HEEL + 0.002, 0.0165), (HEEL + 0.002, UP_THICK + 0.002), (0.006, 0.0245)], -1.034, 1.034, 0.0025);
    let rise = atan2(UP_THICK - 0.020, HEEL - 0.004);
    for i in 0..5 {
        let z = 0.060 + i as f32 * 0.056;
        let mut groove = Mesh::new();
        groove.paint(CAVITY);
        cbox(&mut groove, Vec3::ZERO, v3(1.86, 0.010, 0.014), 0.003);
        let y = 0.022 + (UP_THICK + 0.002 - 0.022) * (z - 0.006) / (HEEL - 0.004);
        m.add(&groove, v3(0.0, y, z), Quat::from_axis_angle(v3(1.0, 0.0, 0.0), -rise));
    }
    // the grip insert, its ribs, and a drain slot each side of it
    m.paint(RAMP_GRIP);
    flat(m, &rect(-0.755, 0.755, 0.372, 2.046), 0.116, 0.1265, 0.002);
    m.paint(RAMP_GRIP).tint(1.22);
    ribs(m, 0.742, 0.1255, 0.1310, 0.392, 2.020);
    m.paint(CAVITY);
    for s in [-1.0f32, 1.0] {
        flat(m, &rect(s * 0.795 - 0.012, s * 0.795 + 0.012, 0.380, 2.030), 0.117, 0.1262, 0.002);
    }
    // curbs
    for s in [-1.0f32, 1.0] {
        m.paint(NICKEL);
        m.block(v3(s * 1.002, 0.130, (0.350 + 1.935) * 0.5), v3(0.056, 0.034, 1.585), 0.012, 2);
        m.paint(RUBBER);
        m.block(v3(s * 1.002, 0.130, 1.950), v3(0.052, 0.030, 0.030), 0.012, 2);
    }
    // three locking hooks a side, sunk in the beams, and the hinge's stubs
    for s in [-1.0f32, 1.0] {
        for z in [0.72f32, 1.33, 1.82] {
            m.paint(CAVITY);
            cbox(m, v3(s * 1.0426, 0.058, z), v3(0.008, 0.052, 0.135), 0.002);
            m.paint(NICKEL);
            cbox(m, v3(s * 1.0458, 0.066, z + 0.018), v3(0.008, 0.017, 0.075), 0.002);
            cbox(m, v3(s * 1.0458, 0.050, z + 0.050), v3(0.008, 0.032, 0.015), 0.002);
        }
        m.paint(NICKEL);
        pin_x(m, v3(s * 1.046, 0.002, 0.002), 0.024, 0.032, 14);
        m.paint(ALLOY);
        pin_x(m, v3(s * 1.028, 0.004, 0.004), 0.033, 0.018, 14);
    }
}

// ------------------------------------------------------------------ the lower leaf, in its place inside the upper one

fn lower(m: &mut Mesh) {
    let tail = TONGUE - LOW_LONG;
    let nose = 1.930;
    m.paint(COMPOSITE);
    flat(m, &rect(-0.920, 0.920, tail, nose), 0.022, 0.088, 0.006);
    for s in [-1.0f32, 1.0] {
        m.paint(NICKEL);
        flat(m, &rect(s * 0.944 - 0.0285, s * 0.944 + 0.0285, tail + 0.004, nose + 0.004), 0.020, 0.096, 0.008);
    }
    m.paint(RAMP_GRIP);
    flat(m, &rect(-0.890, 0.890, tail + 0.030, nose - 0.020), 0.084, 0.0925, 0.002);
    m.paint(RAMP_GRIP).tint(1.22);
    ribs(m, 0.875, 0.0915, 0.0970, tail + 0.055, nose - 0.060);
    // the nose, thinning to its round edge
    m.paint(NICKEL).tint(0.92);
    profile(m, &[(nose, 0.0235), (TONGUE, 0.0460), (TONGUE, 0.0625), (nose, 0.0945)], -0.965, 0.965, 0.004);
    m.paint(NICKEL);
    pin_x(m, v3(0.0, 0.0542, TONGUE), 0.0085, 1.890, 10);
    m.paint(CAVITY);
    profile(m, &[(1.962, 0.0850), (1.992, 0.0800), (1.992, 0.0880), (1.962, 0.0932)], -0.860, 0.860, 0.001);
    // the two rollers, each in its own fork
    for s in [-1.0f32, 1.0] {
        let x = s * 0.70;
        m.paint(RUBBER);
        pin_x(m, v3(x, PAD_Y, PAD_Z), PAD_R, 0.280, 20);
        for e in [-0.152f32, 0.152] {
            m.paint(ALLOY);
            cbox(m, v3(x + e, PAD_Y + 0.006, PAD_Z - 0.008), v3(0.022, 0.030, 0.052), 0.008);
            m.paint(NICKEL);
            pin_x(m, v3(x + e * 1.09, PAD_Y, PAD_Z), 0.007, 0.008, 8);
        }
    }
}

// ------------------------------------------------------------------ a sliding door of the cabin

// The leaf on the side `s` (-1 left), from its middle: oak faces with a pull sunk in each, a composite edge, a black seal where the two meet.
fn cabin_door(m: &mut Mesh, s: f32) {
    let (meet, far) = (-s * 0.4345, s * 0.4375);
    let (x0, x1) = (meet.min(far), meet.max(far));
    let (y0, y1) = (-1.0925f32, 1.0925f32);
    let (t, e, c) = (0.027f32, 0.019f32, 0.008f32); // half its thickness, half its edge, the chamfer
    // the pull: 0.026 by 0.145, 0.014 deep, near where the leaves meet
    let px = meet + s * 0.070;
    let (a0, a1, b0, b1) = (px - 0.013, px + 0.013, -0.130f32, 0.015f32);
    for f in [-1.0f32, 1.0] {
        // seen from that face, x runs the other way on the far one
        let quad = |m: &mut Mesh, a: Vec3, b: Vec3, c: Vec3, d: Vec3| if f > 0.0 { m.quad(a, b, c, d) } else { m.quad(a, d, c, b) };
        let p = |x: f32, y: f32, z: f32| v3(x, y, f * z);
        m.paint(OAK).grain(1);
        let (ix0, ix1, iy0, iy1) = (x0 + c, x1 - c, y0 + c, y1 - c);
        for (l, r, low, high) in [(ix0, a0, iy0, iy1), (a1, ix1, iy0, iy1), (a0, a1, iy0, b0), (a0, a1, b1, iy1)] {
            quad(m, p(l, low, t), p(r, low, t), p(r, high, t), p(l, high, t));
        }
        // the round of the edge
        quad(m, p(x0, y0, e), p(x1, y0, e), p(ix1, iy0, t), p(ix0, iy0, t));
        quad(m, p(x1, y1, e), p(x0, y1, e), p(ix0, iy1, t), p(ix1, iy1, t));
        quad(m, p(x0, y1, e), p(x0, y0, e), p(ix0, iy0, t), p(ix0, iy1, t));
        quad(m, p(x1, y0, e), p(x1, y1, e), p(ix1, iy1, t), p(ix1, iy0, t));
        // the pull's hollow
        let d = t - 0.014;
        m.paint(NICKEL).tint(0.9);
        quad(m, p(a0, b0, d), p(a1, b0, d), p(a1, b1, d), p(a0, b1, d));
        quad(m, p(a0, b0, t), p(a1, b0, t), p(a1, b0, d), p(a0, b0, d));
        quad(m, p(a1, b1, t), p(a0, b1, t), p(a0, b1, d), p(a1, b1, d));
        quad(m, p(a0, b1, t), p(a0, b0, t), p(a0, b0, d), p(a0, b1, d));
        quad(m, p(a1, b0, t), p(a1, b1, t), p(a1, b1, d), p(a1, b0, d));
        // an inlaid line near the foot and the head
        m.paint(NICKEL).tint(0.8);
        for y in [-0.93f32, 0.90] {
            cbox(m, v3((x0 + x1) * 0.5, y, f * t), v3(x1 - x0 - 0.10, 0.007, 0.008), 0.002);
        }
    }
    // the edge all round; the meeting one is the seal
    let q = |x: f32, y: f32, z: f32| v3(x, y, z);
    m.paint(COMPOSITE);
    m.quad(q(x0, y0, -e), q(x1, y0, -e), q(x1, y0, e), q(x0, y0, e));
    m.quad(q(x1, y1, -e), q(x0, y1, -e), q(x0, y1, e), q(x1, y1, e));
    m.paint(if s > 0.0 { RUBBER } else { COMPOSITE });
    m.quad(q(x0, y1, -e), q(x0, y0, -e), q(x0, y0, e), q(x0, y1, e));
    m.paint(if s > 0.0 { COMPOSITE } else { RUBBER });
    m.quad(q(x1, y0, -e), q(x1, y1, -e), q(x1, y1, e), q(x1, y0, e));
}

// ------------------------------------------------------------------ the whole

pub fn parts() -> Vec<Part> {
    let mut up = Part::new(Joint::Ramp);
    upper(&mut up.solid);
    let mut low = Part::new(Joint::RampEnd);
    lower(&mut low.solid);
    let mut left = Part::new(Joint::DoorLeft);
    cabin_door(&mut left.solid, -1.0);
    let mut right = Part::new(Joint::DoorRight);
    cabin_door(&mut right.solid, 1.0);
    vec![up, low, left, right]
}

// The lamps beside the hatch and the hinge's two motors, on the transom.
pub fn fixed(m: &mut Mesh) {
    let z = v3(0.0, 0.0, 1.0);
    // the seal behind the shadow gap: up one side of the opening, over and down the other
    let mut seal = vec![(v3(1.056, 1.24, 6.374), 0.015)];
    seal.extend(hatch().iter().filter(|p| p.1 > 1.22).map(|p| (v3(p.0 * 1.006, p.1 + 0.006, 6.374), 0.015)));
    seal.push((v3(-1.056, 1.24, 6.374), 0.015));
    m.paint(RUBBER);
    m.tube(&seal, 1, 6);
    for s in [-1.0f32, 1.0] {
        // courtesy lamps over the corners
        m.paint(ALLOY);
        ring(m, v3(s * 0.97, 3.31, 6.420), z, 0.016, 0.0275, 0.046, 16);
        m.paint(LAMP);
        m.turned(v3(s * 0.97, 3.31, 6.408), z, &[(0.0, 0.0), (0.0, 0.017), (0.0, 0.017), (0.024, 0.017), (0.030, 0.010), (0.031, 0.0)], 14);
        // footlights
        m.paint(GRAPHITE);
        cbox(m, v3(s * 1.125, 1.270, 6.418), v3(0.100, 0.040, 0.040), 0.010);
        m.paint(LAMP);
        cbox(m, v3(s * 1.125, 1.270, 6.4415), v3(0.080, 0.022, 0.012), 0.002);
        // a hinge motor in its housing at the jamb's foot
        m.paint(GRAPHITE);
        pin_x(m, v3(s * 1.135, HINGE[1], HINGE[2]), 0.052, 0.140, 18);
        cbox(m, v3(s * 1.135, HINGE[1] - 0.060, HINGE[2] - 0.004), v3(0.138, 0.085, 0.088), 0.018);
        m.paint(NICKEL);
        pin_x(m, v3(s * 1.210, HINGE[1], HINGE[2]), 0.030, 0.014, 12);
        m.paint(ALLOY);
        pin_x(m, v3(s * 1.066, HINGE[1], HINGE[2]), 0.044, 0.018, 16);
    }
}
