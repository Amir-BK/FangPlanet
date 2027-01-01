// The three legs (SPEC.md 9.1 to 9.6): their rigid pieces, and where each is. A main leg is an upper link from a trunnion, a trailing arm aft from the knee to the
// foot, an oleo of three stages from a second eye down to the arm and a drag brace; the three eyes sit on a carriage that takes the leg aft and up into the engine. The
// nose leg is one raked oleo with a brace, which swings forward into the belly. Every oleo wears two pairs of torque links.
//
// Nothing that is metal changes its length: the knee is where two circles meet, the oleos and braces slide into themselves, the torque links fold.

use fang::math::{atan2, cos, sin, Quat, Vec3, PI, TWO_PI};

use crate::gear::{aim, barrel_z, cbox, ease, extrude, hose, hull2, phase, pin_x, place, ring, side_of, still};
use crate::kit::{curve, mix, pow, v3, Mesh, ALLOY, CAVITY, GRAPHITE, LENS, NICKEL, ORANGE, RUBBER};
use crate::{Joint, Part, Pose, State};

// The pieces of a leg: Joint::Leg(leg, piece). The nose leg has no carriage, upper link or arm; only it has a collar.
pub const CARRIAGE: usize = 0;
pub const UPPER: usize = 1;
pub const ARM: usize = 2;
pub const FOOT: usize = 3;
pub const BARREL: usize = 4;
pub const SLEEVE: usize = 5;
pub const PISTON: usize = 6;
pub const SCISSOR: usize = 7; // 7 and 8 the links of the first pair, 9 and 10 of the second
pub const BRACE: usize = 11;
pub const ROD: usize = 12; // what slides in the brace
pub const COLLAR: usize = 13;
pub const RAILS: usize = 13; // (a main leg has no collar: the lower ends of its carriage's rails)
pub const PIECES: usize = 14;
pub const DOOR: usize = 14; // bay.rs: the leaves of a bay
pub const ACTUATOR: usize = 20; // and what pushes them, two pieces each

// ------------------------------------------------------------------ measures

pub const MAIN_X: f32 = 2.75;
// (y, z) with the gear down
const U: (f32, f32) = (1.260, 2.850); // the upper trunnion
const A: (f32, f32) = (1.310, 3.350); // the oleo's upper eye
const B: (f32, f32) = (1.300, 3.700); // the brace's anchor
const UPPER_LONG: f32 = 0.990;
const ARM_LONG: f32 = 0.940;
const OLEO_ON_ARM: f32 = 0.73;
const BRACE_ON_UPPER: f32 = 0.55;
const BRACE_OUT: f32 = 0.155; // outboard of the leg
const STOW: (f32, f32) = (0.60, 1.06); // how far the carriage goes up and aft
const FOLDED: f32 = 0.61; // the foot under the trunnion when the oleo is in
const FOLDED_AT_END: f32 = 0.24;
const FOOT_ROLL_STOWED: f32 = 0.42; // radians: the shoe lies along the engine's underside

pub const NOSE_TOP: [f32; 3] = [0.0, 1.015, -6.120];
const NOSE_FOOT_Z: f32 = -6.850;
pub const NOSE_ANCHOR: [f32; 3] = [0.0, 1.035, -7.750];
const NOSE_STOWED: (f32, f32) = (0.960, -6.934);
const NOSE_FOLDED: f32 = 0.816;
const BRACE_ON_NOSE: f32 = 0.62;

const OLEO_LEAST: f32 = 0.80; // eye to eye with the stages in
const SCISSOR_OUT: f32 = 0.095; // the torque links' outer pins from the strut's axis
const FORK_OUT: f32 = 0.142; // the nose leg's lowest pin, which has the foot's fork to pass
const LINK_MAIN: f32 = 0.320;
const LINK_NOSE: f32 = 0.300;
// where the torque links are pinned, along each stage's own z
const C1: f32 = 0.600; // on the barrel
const D1: f32 = 0.710; // on the sleeve
const C2: f32 = 0.695; // on the sleeve
const D2: f32 = 0.805; // on the piston

// What the oleo has at its stages: radii.
struct Oleo {
    barrel: f32,
    sleeve: f32,
    inner: f32,
}
const MAIN_OLEO: Oleo = Oleo { barrel: 0.085, sleeve: 0.067, inner: 0.048 };
const NOSE_OLEO: Oleo = Oleo { barrel: 0.082, sleeve: 0.064, inner: 0.045 };

// The foot: z (aft), half-width, bottom, top, from the swivel.
const SHOE: [[f32; 4]; 8] = [
    [-0.640, 0.000, -0.075, -0.060],
    [-0.590, 0.170, -0.110, -0.035],
    [-0.480, 0.285, -0.145, -0.010],
    [-0.250, 0.330, -0.150, 0.005],
    [0.180, 0.330, -0.150, 0.005],
    [0.400, 0.290, -0.147, -0.012],
    [0.535, 0.190, -0.125, -0.040],
    [0.600, 0.000, -0.100, -0.067],
];
const RAIL_FIXED: f32 = 0.36; // from where up (along the carriage's way) its rails stand still
const RAIL_RUN: f32 = 0.48; // how far their lower ends go up into these
const SOLE: f32 = -0.150; // the wear pad's underside

// How the foot of a leg is scaled: across and along.
fn foot_size(leg: usize) -> (f32, f32) {
    if leg == 0 { (0.82, 0.88) } else { (1.0, 1.0) }
}

fn shoe_at(column: usize, z: f32) -> f32 {
    let mut points = [(0.0f32, 0.0f32); 8];
    for (k, row) in SHOE.iter().enumerate() {
        points[k] = (row[0], row[column]);
    }
    curve(&points, z)
}

// The wear pad's outline, (x, -z), counter-clockwise, for the main foot.
fn pad_outline() -> Vec<(f32, f32)> {
    let zs = [0.500, 0.455, 0.390, 0.280, 0.150, -0.050, -0.250, -0.370, -0.450, -0.505, -0.535];
    let half = |z: f32| (shoe_at(1, z) * 0.83).min(0.275) * if z == 0.500 { 0.72 } else if z == -0.535 { 0.66 } else { 1.0 };
    let mut out: Vec<(f32, f32)> = zs.iter().map(|z| (half(*z), -*z)).collect();
    out.extend(zs.iter().rev().map(|z| (-half(*z), -*z)));
    out
}

// Points of a foot's underside, from the swivel: none of them may be under the ground.
pub fn contacts(leg: usize) -> Vec<Vec3> {
    let (sx, sz) = foot_size(leg);
    let mut out = Vec::new();
    for p in pad_outline().iter() {
        out.push(v3(p.0 * sx, SOLE + 0.008, -p.1 * sz));
        out.push(v3(p.0 * 0.955 * sx, SOLE, -p.1 * 0.975 * sz));
    }
    for z in [-0.59f32, -0.48, 0.40, 0.535] {
        out.push(v3(0.0, shoe_at(2, z).max(SOLE + 0.012), z * sz));
    }
    out
}

// The turn that lays a foot on ground that faces `n`: pitch and roll, within what the ball allows (22 and 18 degrees).
fn tilt_of(n: Vec3) -> (f32, f32) {
    let pitch = atan2(n.z, n.y).max(-0.384).min(0.384);
    let roll = atan2(-n.x, (n.y * n.y + n.z * n.z).sqrt()).max(-0.314).min(0.314);
    (pitch, roll)
}
fn tilted(pitch: f32, roll: f32) -> Quat {
    Quat::from_axis_angle(v3(1.0, 0.0, 0.0), pitch).mul(Quat::from_axis_angle(v3(0.0, 0.0, 1.0), roll))
}

// What the ground under a leg is, and how high its swivel stands over it: 0.15, and more where the sole of the turned foot would dig in.
struct Ground {
    high: f32,
    turn: (f32, f32),
    swivel: f32,
}

fn ground_under(leg: usize, s: &State, x: f32, z: f32, level: f32) -> Ground {
    let high = s.ground[leg].max(-0.70).min(0.50);
    let mut n = s.lies[leg].normalized();
    if !(n.y > 0.3) {
        n = v3(0.0, 1.0, 0.0);
    }
    // (the foot centres itself before it is drawn up)
    let turn = tilt_of(n.lerp(v3(0.0, 1.0, 0.0), level).normalized());
    let q = tilted(turn.0, turn.1);
    let swivel = v3(x, high + 0.15, z);
    let mut dug = 0.0f32;
    for c in contacts(leg).iter() {
        let p = swivel + q.rotate(*c) - v3(x, high, z);
        dug = dug.max(-n.dot(p) / n.y);
    }
    Ground { high: high, turn: turn, swivel: swivel.y + dug }
}

// ------------------------------------------------------------------ solving

// The stages of an oleo from the eye at `from` to the eye or fork at `to`, and its two pairs of torque links.
fn oleo(out: &mut [Pose; PIECES], from: Vec3, to: Vec3, leg: usize) {
    let link = if leg == 0 { LINK_NOSE } else { LINK_MAIN };
    let barrel = aim(from, to, v3(1.0, 0.0, 0.0));
    let along = barrel.turned.rotate(v3(0.0, 0.0, 1.0));
    let travel = ((to - from).length() - OLEO_LEAST).max(-0.08).min(0.955);
    let step = travel * 0.5;
    out[BARREL] = barrel;
    out[SLEEVE] = Pose { at: from + along * step, ..barrel };
    out[PISTON] = Pose { at: from + along * travel, ..barrel };
    for (k, (side, a, pa, b, pb)) in torque_pins(leg).iter().enumerate() {
        let (c, d) = (place(&out[*a], *pa), place(&out[*b], *pb));
        let out_of = barrel.turned.rotate(*side);
        let span = d - c;
        let half = span.length() * 0.5;
        let way = span.normalized();
        let n = (out_of - way * out_of.dot(way)).normalized();
        let elbow = (c + d) * 0.5 + n * (link * link - half * half).max(0.0).sqrt();
        let axis = along.cross(out_of).normalized();
        out[SCISSOR + 2 * k] = aim(c, elbow, axis);
        out[SCISSOR + 2 * k + 1] = aim(d, elbow, axis);
    }
}

// A leg's two pairs of torque links: which way (in the oleo's own frame, whose -y is up and forward) they stand off, and the pin of each link on its stage.
fn torque_pins(leg: usize) -> [(Vec3, usize, Vec3, usize, Vec3); 2] {
    let (first, second) = scissor_sides(leg);
    let on = |side: Vec3, out: f32, z: f32| side * out + v3(0.0, 0.0, z);
    let low = if leg == 0 { FORK_OUT } else { SCISSOR_OUT };
    [(first, BARREL, on(first, SCISSOR_OUT, C1), SLEEVE, on(first, SCISSOR_OUT, D1)), (second, SLEEVE, on(second, SCISSOR_OUT, C2), PISTON, on(second, low, D2))]
}

// The directions in which they stand off.
fn scissor_sides(leg: usize) -> (Vec3, Vec3) {
    if leg == 0 {
        (v3(1.0, 0.0, 0.0), v3(-1.0, 0.0, 0.0))
    } else {
        let s = side_of(leg - 1);
        (v3(s, 0.0, 0.0), v3(-s, -0.45, 0.0).normalized())
    }
}

// Every piece of a main leg (1 left, 2 right).
fn main_leg(leg: usize, s: &State) -> [Pose; PIECES] {
    let side = side_of(leg - 1);
    let x = side * MAIN_X;
    let t = 1.0 - s.legs.max(0.0).min(1.0);
    let (centre, fold, travel) = (ease(phase(t, 0.12, 0.25)), ease(phase(t, 0.20, 0.48)), ease(phase(t, 0.40, 0.82)));
    let ground = ground_under(leg, s, x, U.1, centre);

    let slid = v3(0.0, STOW.0 * travel, STOW.1 * travel);
    let u = v3(x, U.0, U.1) + slid;
    // the foot stays under the trunnion; how far under says how the leg is bent
    let down = (U.0 - ground.swivel).max(0.06);
    let d = mix(mix(down, down.min(FOLDED), fold), FOLDED_AT_END, travel);
    let f = v3(x, u.y - d, u.z);
    let a = (UPPER_LONG * UPPER_LONG - ARM_LONG * ARM_LONG + d * d) / (2.0 * d);
    let b = (UPPER_LONG * UPPER_LONG - a * a).max(0.0).sqrt();
    let k = v3(x, u.y - a, u.z - b);

    let mut out = [still(Vec3::ZERO); PIECES];
    let right = v3(1.0, 0.0, 0.0);
    out[CARRIAGE] = still(u);
    out[UPPER] = aim(u, k, right);
    out[ARM] = aim(k, f, right);
    let turn = tilted(mix(ground.turn.0, 0.0, travel), mix(ground.turn.1, -side * FOOT_ROLL_STOWED, travel));
    out[FOOT] = Pose { at: f, turned: turn, seen: true };
    let eye = v3(x, A.0, A.1) + slid;
    oleo(&mut out, eye, k.lerp(f, OLEO_ON_ARM), leg);
    let anchor = v3(x + side * BRACE_OUT, B.0, B.1) + slid;
    let knee_side = u.lerp(k, BRACE_ON_UPPER) + v3(side * BRACE_OUT, 0.0, 0.0);
    out[BRACE] = aim(anchor, knee_side, right);
    out[ROD] = aim(knee_side, anchor, right);
    // pushed up by the shoes that ride them, as far as they go
    let way = v3(0.0, STOW.0, STOW.1).normalized();
    out[RAILS] = still(v3(x, U.0 + 0.070, U.1) + way * (slid.length().min(RAIL_RUN)));
    out
}

fn nose_leg(s: &State) -> [Pose; PIECES] {
    let t = 1.0 - s.legs.max(0.0).min(1.0);
    let (centre, fold, travel) = (ease(phase(t, 0.12, 0.25)), ease(phase(t, 0.20, 0.48)), ease(phase(t, 0.40, 0.82)));
    let top = v3(NOSE_TOP[0], NOSE_TOP[1], NOSE_TOP[2]);
    let ground = ground_under(0, s, 0.0, NOSE_FOOT_Z, centre);

    let (dy, dz) = (top.y - ground.swivel, top.z - NOSE_FOOT_Z);
    let down = (dy * dy + dz * dz).sqrt();
    let long = mix(mix(down, down.min(NOSE_FOLDED), fold), NOSE_FOLDED, travel);
    // from the vertical, forwards
    let stowed = atan2(top.z - NOSE_STOWED.1, top.y - NOSE_STOWED.0);
    let lean = mix(atan2(dz, dy), stowed, travel);
    let f = top + v3(0.0, -cos(lean), -sin(lean)) * long;

    let mut out = [still(Vec3::ZERO); PIECES];
    let right = v3(1.0, 0.0, 0.0);
    let turn = tilted(mix(ground.turn.0, 0.0, travel), mix(ground.turn.1, 0.0, travel));
    out[FOOT] = Pose { at: f, turned: turn, seen: true };
    oleo(&mut out, top, f, 0);
    let anchor = v3(NOSE_ANCHOR[0], NOSE_ANCHOR[1], NOSE_ANCHOR[2]);
    let q = top.lerp(f, BRACE_ON_NOSE);
    out[BRACE] = aim(anchor, q, right);
    out[ROD] = aim(q, anchor, right);
    out[COLLAR] = Pose { at: q, ..out[BARREL] };
    out
}

// Behind closed doors nothing of a leg is drawn.
pub fn put_away(s: &State) -> bool {
    1.0 - s.legs.max(0.0).min(1.0) >= 0.999
}

pub fn pose(leg: usize, piece: usize, s: &State) -> Pose {
    let all = if leg == 0 { nose_leg(s) } else { main_leg(leg, s) };
    let mut p = all[piece.min(PIECES - 1)];
    p.seen = !put_away(s);
    p
}

// ------------------------------------------------------------------ the foot

// A point of the shoe: `t` round its section (0 at +x, a quarter at the top), at z.
fn shoe_point(t: f32, z: f32, sx: f32) -> Vec3 {
    let (hw, low, top) = (shoe_at(1, z), shoe_at(2, z).max(SOLE + 0.012), shoe_at(3, z));
    let (mid, half) = ((low + top) * 0.5, (top - low) * 0.5);
    let (c, s) = (cos(t * TWO_PI), sin(t * TWO_PI));
    let round = |v: f32| if v < 0.0 { -pow(-v, 2.0 / 3.0) } else { pow(v, 2.0 / 3.0) };
    v3(hw * round(c) * sx, mid + half * round(s), z)
}
// The height of the shoe's top at a place.
fn shoe_top(x: f32, z: f32) -> f32 {
    let (hw, low, top) = (shoe_at(1, z), shoe_at(2, z).max(SOLE + 0.012), shoe_at(3, z));
    let r = (x / hw.max(1.0e-4)).abs().min(1.0);
    (low + top) * 0.5 + (top - low) * 0.5 * pow(1.0 - r * r * r, 1.0 / 3.0)
}

fn foot(m: &mut Mesh, leg: usize) {
    let (sx, sz) = foot_size(leg);
    // the shoe
    m.paint(GRAPHITE);
    m.surface(28, 16, false, |u, v| {
        let w = mix(v, 0.5 - 0.5 * cos(v * PI), 0.6);
        let mut p = shoe_point(u, mix(-0.64, 0.60, w), sx);
        p.z *= sz;
        p
    });
    // a rubbing strip round its widest
    m.paint(RUBBER);
    let mut round = Vec::new();
    let zs = [-0.625, -0.57, -0.46, -0.30, -0.08, 0.14, 0.32, 0.46, 0.55, 0.585];
    for z in zs.iter() {
        round.push(v3(shoe_at(1, *z) * 0.995 * sx, (shoe_at(2, *z).max(SOLE + 0.012) + shoe_at(3, *z)) * 0.5, *z * sz));
    }
    for z in zs.iter().rev() {
        round.push(v3(-shoe_at(1, *z) * 0.995 * sx, (shoe_at(2, *z).max(SOLE + 0.012) + shoe_at(3, *z)) * 0.5, *z * sz));
    }
    let first = round[0];
    round.push(first);
    let loop_: Vec<(Vec3, f32)> = round.iter().map(|p| (*p, 0.009)).collect();
    m.tube(&loop_, 2, 6);
    // the wear pad, which is what touches
    m.paint(RUBBER).tint(0.85);
    let pad: Vec<(f32, f32)> = pad_outline().iter().map(|p| (p.0 * sx, p.1 * sz)).collect();
    extrude(m, v3(0.0, SOLE + 0.018, 0.0), v3(1.0, 0.0, 0.0), v3(0.0, 0.0, -1.0), &pad, 0.018, 0.008);
    // the swivel's socket, a dish on the shoe, and the ball in it
    m.paint(ALLOY);
    m.turned(v3(0.0, -0.040, 0.0), v3(0.0, 1.0, 0.0), &[(0.0, 0.0), (0.0, 0.128), (0.0, 0.128), (0.066, 0.124), (0.066, 0.124), (0.092, 0.106), (0.092, 0.106), (0.092, 0.092), (0.092, 0.092), (0.058, 0.080), (0.058, 0.080), (0.058, 0.0)], 16);
    m.paint(NICKEL);
    let mut ball = Vec::new();
    for i in 0..9 {
        let a = (i as f32 / 8.0 - 0.5) * PI;
        ball.push((0.079 * (1.0 + sin(a)), 0.079 * cos(a).max(0.0)));
    }
    m.turned(v3(0.0, -0.079, 0.0), v3(0.0, 1.0, 0.0), &ball, 14);
    // the cheeks that hold the pin
    for x in [-0.141f32, 0.141] {
        m.paint(ALLOY).tint(1.08);
        extrude(m, v3(x, 0.0, 0.0), v3(0.0, 0.0, 1.0), v3(0.0, 1.0, 0.0), &hull2(&[(-0.135, -0.020, 0.028), (0.135, -0.020, 0.028), (0.0, 0.062, 0.052)], 12), 0.016, 0.005);
        m.paint(NICKEL);
        pin_x(m, v3(x + 0.021 * x.signum(), 0.0, 0.0), 0.034, 0.014, 12);
        pin_x(m, v3(x + 0.030 * x.signum(), 0.0, 0.0), 0.014, 0.012, 6);
    }
    // bolts, and a small orange mark on the toe
    m.paint(NICKEL).tint(0.9);
    for (x, z) in [(0.19f32, -0.30f32), (0.22, -0.10), (0.22, 0.12), (0.17, 0.31)] {
        for side in [-1.0f32, 1.0] {
            let y = shoe_top(x, z);
            m.turned(v3(side * x * sx, y - 0.008, z * sz), v3(0.0, 1.0, 0.0), &[(0.0, 0.019), (0.013, 0.019), (0.013, 0.019), (0.018, 0.012), (0.018, 0.012), (0.018, 0.0)], 8);
        }
    }
    m.paint(ORANGE);
    let y = shoe_top(0.0, -0.37);
    cbox(m, v3(0.0, y - 0.004, -0.37 * sz), v3(0.15 * sx, 0.016, 0.034), 0.005);
}

// ------------------------------------------------------------------ the oleo

// A lug for a torque link: out from the strut to the pin at `at`, which lies `side` of the strut, and the pin along the hinge.
fn lug(m: &mut Mesh, side: Vec3, at: Vec3, from: f32) {
    let z = at.z;
    let axis = v3(0.0, 0.0, 1.0).cross(side).normalized();
    m.paint(ALLOY);
    m.bar(side * from + v3(0.0, 0.0, z), at + side * 0.012, 0.0275, 14);
    m.paint(NICKEL);
    m.bar(at - axis * 0.031, at + axis * 0.031, 0.016, 10);
}

fn barrel(m: &mut Mesh, leg: usize, o: &Oleo) {
    let z = v3(0.0, 0.0, 1.0);
    let x = v3(1.0, 0.0, 0.0);
    // the upper eye
    m.paint(ALLOY);
    ring(m, Vec3::ZERO, x, 0.022, 0.071, 0.096, 18);
    m.bar(v3(0.0, 0.0, 0.035), v3(0.0, 0.0, 0.10), 0.048, 16);
    m.paint(GRAPHITE);
    ring(m, v3(0.0, 0.0, 0.102), z, 0.02, o.barrel + 0.010, 0.048, 20);
    // the outer tube, with two bands
    m.paint(ALLOY);
    barrel_z(m, 0.110, 0.700, o.barrel, o.sleeve, 20);
    m.paint(ALLOY).tint(1.15);
    if leg != 0 {
        ring(m, v3(0.0, 0.0, 0.215), z, o.barrel - 0.012, o.barrel + 0.007, 0.030, 20);
    }
    ring(m, v3(0.0, 0.0, 0.640), z, o.barrel - 0.012, o.barrel + 0.007, 0.034, 20);
    m.paint(RUBBER);
    ring(m, v3(0.0, 0.0, 0.709), z, o.sleeve - 0.002, o.barrel - 0.008, 0.022, 20);
    let first = torque_pins(leg)[0];
    lug(m, first.0, first.2, o.barrel - 0.022);
    // the hose down its back
    m.paint(RUBBER);
    let y = o.barrel + 0.012;
    hose(m, &[v3(0.0, 0.030, 0.020), v3(0.0, y + 0.012, 0.13), v3(0.0, y, 0.30), v3(0.0, y, 0.52), v3(0.020, y + 0.008, 0.64), v3(0.045, y - 0.030, 0.69)], 0.0095);
    m.paint(NICKEL).tint(0.85);
    cbox(m, v3(0.0, o.barrel + 0.006, 0.31), v3(0.040, 0.030, 0.030), 0.006);
    if leg != 0 {
        cbox(m, v3(0.0, o.barrel + 0.006, 0.52), v3(0.040, 0.030, 0.030), 0.006);
    }
    if leg == 0 {
        // the steering collar and its two small rams
        m.paint(GRAPHITE);
        ring(m, v3(0.0, 0.0, 0.185), z, o.barrel - 0.004, o.barrel + 0.016, 0.095, 20);
        for s in [-1.0f32, 1.0] {
            m.paint(ALLOY);
            m.bar(v3(s * 0.102, 0.0, 0.16), v3(s * 0.102, 0.0, 0.34), 0.019, 10);
            m.paint(NICKEL);
            m.bar(v3(s * 0.102, 0.0, 0.33), v3(s * 0.092, 0.0, 0.405), 0.010, 8);
        }
    }
}

fn sleeve(m: &mut Mesh, leg: usize, o: &Oleo) {
    let z = v3(0.0, 0.0, 1.0);
    m.paint(NICKEL).tint(0.92);
    barrel_z(m, 0.080, 0.720, o.sleeve, o.inner, 18);
    m.paint(ALLOY);
    ring(m, v3(0.0, 0.0, 0.690), z, o.sleeve - 0.010, o.sleeve + 0.005, 0.036, 18);
    m.paint(RUBBER);
    ring(m, v3(0.0, 0.0, 0.729), z, o.inner - 0.002, o.inner + 0.010, 0.016, 18);
    let [first, second] = torque_pins(leg);
    lug(m, first.0, first.4, o.sleeve);
    lug(m, second.0, second.2, o.sleeve);
}

fn piston(m: &mut Mesh, leg: usize, o: &Oleo) {
    let x = v3(1.0, 0.0, 0.0);
    m.paint(NICKEL).tint(1.1);
    barrel_z(m, 0.100, 0.765, o.inner, o.inner, 16);
    let second = torque_pins(leg)[1];
    lug(m, second.0, second.4, o.inner - 0.01);
    if leg == 0 {
        // the fork round the foot's ball
        m.paint(ALLOY);
        cbox(m, v3(0.0, 0.0, 0.748), v3(0.226, 0.080, 0.044), 0.012);
        for s in [-1.0f32, 1.0] {
            extrude(m, v3(s * 0.097, 0.0, 0.0), v3(0.0, 0.0, 1.0), v3(0.0, 1.0, 0.0), &hull2(&[(0.748, 0.0, 0.041), (0.800, 0.0, 0.047)], 16), 0.015, 0.005);
        }
        m.paint(NICKEL);
        m.bar(v3(-0.125, 0.0, 0.800), v3(0.125, 0.0, 0.800), 0.019, 10);
    } else {
        m.paint(ALLOY);
        ring(m, v3(0.0, 0.0, 0.800), x, 0.020, 0.060, 0.094, 18);
    }
}

// One of a torque link pair, from its pin along z to the elbow. `clevis`: two plates with the other link between them.
fn torque_link(m: &mut Mesh, long: f32, clevis: bool) {
    let shape = hull2(&[(0.0, 0.0, 0.0205), (long * 0.45, 0.0, 0.0185), (long, 0.0, 0.0205)], 14);
    let (u, v) = (v3(0.0, 0.0, 1.0), v3(0.0, 1.0, 0.0));
    m.paint(ALLOY).tint(if clevis { 1.05 } else { 0.9 });
    if clevis {
        for x in [-0.0195f32, 0.0195] {
            extrude(m, v3(x, 0.0, 0.0), u, v, &shape, 0.0055, 0.002);
        }
        m.paint(NICKEL);
        pin_x(m, v3(0.0, 0.0, long), 0.017, 0.062, 10);
    } else {
        extrude(m, Vec3::ZERO, u, v, &shape, 0.0115, 0.003);
    }
}

// ------------------------------------------------------------------ braces

// The outer half of a telescopic brace, `long` from its anchor, `w` by `h`, with or without the lock collar at its mouth.
fn brace_outer(m: &mut Mesh, long: f32, w: f32, h: f32, collar: bool) {
    m.paint(ALLOY);
    ring(m, Vec3::ZERO, v3(1.0, 0.0, 0.0), 0.016, 0.043, w * 0.9, 16);
    cbox(m, v3(0.0, 0.0, (0.024 + long) * 0.5), v3(w, h, long - 0.036), 0.014);
    if collar {
        m.paint(GRAPHITE);
        cbox(m, v3(0.0, 0.0, long - 0.036), v3(w + 0.036, h + 0.046, 0.072), 0.016);
        m.paint(NICKEL);
        pin_x(m, v3(0.0, 0.0, long - 0.036), 0.017, w + 0.062, 10);
        m.paint(ORANGE);
        cbox(m, v3(0.0, (h + 0.046) * 0.5, long - 0.036), v3(0.026, 0.012, 0.034), 0.004);
    } else {
        m.paint(GRAPHITE);
        cbox(m, v3(0.0, 0.0, long - 0.030), v3(w + 0.016, h + 0.018, 0.060), 0.012);
    }
}
fn brace_rod(m: &mut Mesh, long: f32, w: f32, h: f32) {
    m.paint(NICKEL).tint(0.9);
    ring(m, Vec3::ZERO, v3(1.0, 0.0, 0.0), 0.016, 0.038, w * 1.15, 16);
    cbox(m, v3(0.0, 0.0, (0.025 + long) * 0.5), v3(w, h, long - 0.025), 0.010);
}

// ------------------------------------------------------------------ a main leg's own pieces

// The carriage, from the trunnion: it carries the leg's three pins and rides on two rails.
fn carriage(m: &mut Mesh, side: f32) {
    let (a, b) = (v3(0.0, A.0 - U.0, A.1 - U.1), v3(0.0, B.0 - U.0, B.1 - U.1));
    let (u, v) = (v3(0.0, 0.0, 1.0), v3(0.0, 1.0, 0.0));
    // the trunnion drum
    m.paint(ALLOY);
    pin_x(m, Vec3::ZERO, 0.068, 0.268, 20);
    for s in [-1.0f32, 1.0] {
        m.paint(ALLOY).tint(0.9);
        pin_x(m, v3(s * 0.1575, 0.0, 0.0), 0.105, 0.047, 22);
        m.paint(NICKEL);
        pin_x(m, v3(s * 0.184, 0.0, 0.0), 0.050, 0.016, 14);
    }
    // the beam along the top, and the saddle over the drum
    m.paint(GRAPHITE);
    cbox(m, v3(0.0, 0.110, 0.405), v3(0.088, 0.070, 0.930), 0.018);
    cbox(m, v3(0.0, 0.088, 0.0), v3(0.330, 0.056, 0.125), 0.018);
    m.paint(CAVITY);
    for z in [0.18f32, 0.31, 0.68] {
        cbox(m, v3(0.0, 0.142, z), v3(0.044, 0.016, 0.085), 0.006);
    }
    // the oleo's eye hangs in two lugs
    m.paint(ALLOY);
    cbox(m, v3(0.0, 0.105, a.z), v3(0.155, 0.046, 0.125), 0.014);
    for x in [-0.064f32, 0.064] {
        extrude(m, v3(x, 0.0, 0.0), u, v, &hull2(&[(a.z, a.y, 0.037), (a.z - 0.050, 0.108, 0.028), (a.z + 0.050, 0.108, 0.028)], 16), 0.012, 0.004);
    }
    m.paint(NICKEL);
    pin_x(m, a, 0.021, 0.172, 12);
    // the brace's anchor, out to the side
    m.paint(ALLOY);
    cbox(m, v3(side * 0.088, 0.108, b.z), v3(0.254, 0.050, 0.095), 0.016);
    for x in [0.108f32, 0.202] {
        extrude(m, v3(side * x, 0.0, 0.0), u, v, &hull2(&[(b.z, b.y, 0.036), (b.z, 0.108, 0.042)], 16), 0.012, 0.004);
    }
    m.paint(NICKEL);
    pin_x(m, v3(side * 0.100, b.y, b.z), 0.019, 0.262, 12);
    // the shoes that ride the rails
    let way = v3(0.0, STOW.0, STOW.1).normalized();
    for s in [-1.0f32, 1.0] {
        m.paint(GRAPHITE);
        let at = v3(s * 0.215, 0.070, 0.0);
        m.bar(at - way * 0.085, at + way * 0.085, 0.034, 12);
        cbox(m, v3(s * 0.186, 0.052, 0.0), v3(0.050, 0.050, 0.070), 0.012);
    }
    m.paint(RUBBER);
    hose(m, &[v3(-side * 0.062, 0.140, 0.62), v3(-side * 0.066, 0.150, 0.30), v3(-side * 0.075, 0.125, 0.07), v3(-side * 0.055, 0.070, -0.08), v3(-side * 0.035, -0.020, -0.105)], 0.010);
}

// The upper link, from the trunnion to the knee: two cheeks.
fn upper_link(m: &mut Mesh, side: f32) {
    let (u, v) = (v3(0.0, 0.0, 1.0), v3(0.0, 1.0, 0.0));
    let long = UPPER_LONG;
    for s in [-1.0f32, 1.0] {
        m.paint(GRAPHITE);
        extrude(m, v3(s * 0.1025, 0.0, 0.0), u, v, &hull2(&[(0.0, 0.0, 0.0625), (0.30, 0.0, 0.066), (long, 0.0, 0.0480)], 20), 0.026, 0.012);
        // a long hollow in each face
        m.paint(CAVITY);
        extrude(m, v3(s * 0.1285, 0.0, 0.0), u, v, &hull2(&[(0.20, 0.0, 0.026), (0.44, 0.0, 0.026)], 14), 0.004, 0.002);
        extrude(m, v3(s * 0.1285, 0.0, 0.0), u, v, &hull2(&[(0.66, 0.0, 0.020), (0.84, 0.0, 0.017)], 14), 0.004, 0.002);
        // the knee's bearing
        m.paint(ALLOY);
        ring(m, v3(s * 0.1500, 0.0, long), v3(1.0, 0.0, 0.0), 0.030, 0.083, 0.042, 22);
        m.paint(NICKEL);
        pin_x(m, v3(s * 0.174, 0.0, long), 0.022, 0.016, 10);
    }
    m.paint(ALLOY);
    pin_x(m, v3(0.0, 0.0, 0.285), 0.033, 0.170, 14);
    cbox(m, v3(0.0, 0.0, 0.80), v3(0.160, 0.040, 0.070), 0.012);
    m.paint(NICKEL);
    pin_x(m, v3(0.0, 0.0, long), 0.037, 0.316, 14);
    // the pin that the brace takes hold of, reaching out past one cheek
    let q = long * BRACE_ON_UPPER;
    pin_x(m, v3(side * 0.040, 0.0, q), 0.019, 0.322, 12);
    m.paint(ALLOY);
    ring(m, v3(side * 0.205, 0.0, q), v3(1.0, 0.0, 0.0), 0.012, 0.032, 0.014, 12);
    m.paint(RUBBER);
    hose(m, &[v3(-side * 0.035, -0.020, 0.06), v3(-side * 0.060, 0.062, 0.18), v3(-side * 0.064, 0.060, 0.55), v3(-side * 0.052, 0.058, 0.84), v3(-side * 0.030, 0.108, 0.96), v3(-side * 0.020, 0.052, 1.06)], 0.010);
}

// The trailing arm, from the knee to the foot: two plates and the webs between them, then a wider fork round the foot's ball.
fn arm(m: &mut Mesh, side: f32) {
    let (u, v) = (v3(0.0, 0.0, 1.0), v3(0.0, 1.0, 0.0));
    let long = ARM_LONG;
    for s in [-1.0f32, 1.0] {
        m.paint(ALLOY);
        extrude(m, v3(s * 0.062, 0.0, 0.0), u, v, &hull2(&[(0.0, 0.0, 0.070), (0.36, 0.0, 0.069), (0.80, 0.0, 0.053)], 20), 0.012, 0.007);
        extrude(m, v3(s * 0.097, 0.0, 0.0), u, v, &hull2(&[(0.775, 0.0, 0.050), (long, 0.0, 0.049)], 18), 0.016, 0.007);
    }
    m.paint(GRAPHITE);
    cbox(m, v3(0.0, -0.004, 0.275), v3(0.108, 0.092, 0.365), 0.018);
    cbox(m, v3(0.0, 0.0, 0.790), v3(0.212, 0.066, 0.050), 0.016);
    // the knee's inner eye
    m.paint(ALLOY);
    pin_x(m, Vec3::ZERO, 0.052, 0.150, 16);
    // where the oleo takes hold, and the foot's pin
    let p = long * OLEO_ON_ARM;
    m.paint(NICKEL);
    pin_x(m, v3(0.0, 0.0, p), 0.021, 0.174, 12);
    for s in [-1.0f32, 1.0] {
        m.paint(ALLOY).tint(1.12);
        ring(m, v3(s * 0.083, 0.0, p), v3(1.0, 0.0, 0.0), 0.014, 0.036, 0.018, 16);
    }
    m.paint(NICKEL);
    pin_x(m, v3(0.0, 0.0, long), 0.029, 0.250, 14);
    m.paint(RUBBER);
    hose(m, &[v3(-side * 0.022, 0.048, 0.02), v3(-side * 0.030, 0.062, 0.16), v3(-side * 0.032, 0.058, 0.44), v3(-side * 0.050, 0.060, 0.62), v3(-side * 0.084, 0.040, 0.78), v3(-side * 0.118, 0.010, 0.86)], 0.010);
}

// ------------------------------------------------------------------ the whole

pub fn parts() -> Vec<Part> {
    let mut all = Vec::new();
    for leg in 0..3 {
        let o = if leg == 0 { &NOSE_OLEO } else { &MAIN_OLEO };
        let side = if leg == 0 { 0.0 } else { side_of(leg - 1) };
        let mut add = |piece: usize, make: &dyn Fn(&mut Mesh)| {
            let mut p = Part::new(Joint::Leg(leg, piece));
            make(&mut p.solid);
            all.push(p);
        };
        if leg != 0 {
            add(CARRIAGE, &|m| carriage(m, side));
            add(UPPER, &|m| upper_link(m, side));
            add(ARM, &|m| arm(m, side));
            add(RAILS, &|m| {
                let way = v3(0.0, STOW.0, STOW.1).normalized();
                for s in [-1.0f32, 1.0] {
                    let off = v3(s * 0.215, 0.0, 0.0);
                    m.paint(NICKEL);
                    m.bar(off - way * 0.115, off + way * (RAIL_FIXED + 0.14), 0.015, 12);
                }
            });
        }
        add(FOOT, &|m| foot(m, leg));
        add(BARREL, &|m| barrel(m, leg, o));
        add(SLEEVE, &|m| sleeve(m, leg, o));
        add(PISTON, &|m| piston(m, leg, o));
        let link = if leg == 0 { LINK_NOSE } else { LINK_MAIN };
        for k in 0..4 {
            add(SCISSOR + k, &|m| torque_link(m, link, k % 2 == 0));
        }
        if leg == 0 {
            add(BRACE, &|m| brace_outer(m, 0.850, 0.068, 0.052, false));
            add(ROD, &|m| brace_rod(m, 0.800, 0.050, 0.036));
            add(COLLAR, &|m| {
                m.paint(GRAPHITE);
                ring(m, Vec3::ZERO, v3(0.0, 0.0, 1.0), 0.052, 0.097, 0.062, 22);
                for s in [-1.0f32, 1.0] {
                    m.paint(ALLOY);
                    pin_x(m, v3(s * 0.100, 0.0, 0.0), 0.032, 0.022, 14);
                    m.paint(NICKEL);
                    pin_x(m, v3(s * 0.114, 0.0, 0.0), 0.017, 0.016, 10);
                }
            });
        } else {
            add(BRACE, &|m| brace_outer(m, 0.810, 0.060, 0.072, true));
            add(ROD, &|m| brace_rod(m, 0.760, 0.044, 0.054));
        }
    }
    all
}

// What of the legs' mounts does not move: the carriages' rails, the nose leg's trunnion and anchor, and a lamp over each main leg.
pub fn fixed(m: &mut Mesh) {
    for side in [-1.0f32, 1.0] {
        let x = side * MAIN_X;
        let way = v3(0.0, STOW.0, STOW.1).normalized();
        let from = v3(x, U.0 + 0.070, U.1);
        let to = from + v3(0.0, STOW.0, STOW.1) + way * 0.10;
        for s in [-1.0f32, 1.0] {
            let off = v3(s * 0.215, 0.0, 0.0);
            // (the rails' lower ends are pieces of the leg's own: they come down with it, and go up into these before the doors shut)
            m.paint(NICKEL).tint(0.85);
            m.bar(from + off + way * RAIL_FIXED, to + off + way * 0.01, 0.019, 12);
            m.paint(GRAPHITE);
            for p in [from + way * (RAIL_FIXED + 0.05), to - way * 0.03] {
                cbox(m, v3(p.x + s * 0.215, (p.y + 2.025) * 0.5, p.z), v3(0.044, (2.025 - p.y).max(0.05), 0.050), 0.010);
            }
        }
        // the inspection lamp
        m.paint(ALLOY);
        ring(m, v3(x, 2.006, 3.05), v3(0.0, 1.0, 0.0), 0.022, 0.034, 0.032, 16);
        m.paint(LENS);
        m.turned(v3(x, 1.986, 3.05), v3(0.0, 1.0, 0.0), &[(0.0, 0.0), (0.004, 0.018), (0.012, 0.024), (0.028, 0.024), (0.028, 0.0)], 16);
    }
    // the nose leg's trunnion between two brackets, and its brace's anchor
    let top = v3(NOSE_TOP[0], NOSE_TOP[1], NOSE_TOP[2]);
    m.paint(ALLOY);
    pin_x(m, top, 0.086, 0.310, 22);
    for s in [-1.0f32, 1.0] {
        m.paint(GRAPHITE);
        cbox(m, v3(s * 0.178, 1.045, top.z), v3(0.044, 0.130, 0.150), 0.014);
        m.paint(NICKEL);
        pin_x(m, v3(s * 0.205, top.y, top.z), 0.040, 0.014, 14);
    }
    let at = v3(NOSE_ANCHOR[0], NOSE_ANCHOR[1], NOSE_ANCHOR[2]);
    for s in [-1.0f32, 1.0] {
        m.paint(ALLOY);
        extrude(m, v3(s * 0.052, 0.0, 0.0), v3(0.0, 0.0, 1.0), v3(0.0, 1.0, 0.0), &hull2(&[(at.z, at.y, 0.032), (at.z - 0.05, 1.085, 0.024), (at.z + 0.05, 1.085, 0.024)], 14), 0.012, 0.004);
    }
    m.paint(NICKEL);
    pin_x(m, at, 0.018, 0.150, 12);
}

// ------------------------------------------------------------------ for the check

pub fn pins() -> Vec<(Joint, Vec3, Joint, Vec3)> {
    let mut all = Vec::new();
    for leg in 0..3 {
        let j = |piece: usize| Joint::Leg(leg, piece);
        let link = if leg == 0 { LINK_NOSE } else { LINK_MAIN };
        // the torque links: each on its stage, and the two of a pair at the elbow
        for (k, (_, a, pa, b, pb)) in torque_pins(leg).iter().enumerate() {
            all.push((j(*a), *pa, j(SCISSOR + 2 * k), Vec3::ZERO));
            all.push((j(*b), *pb, j(SCISSOR + 2 * k + 1), Vec3::ZERO));
            all.push((j(SCISSOR + 2 * k), v3(0.0, 0.0, link), j(SCISSOR + 2 * k + 1), v3(0.0, 0.0, link)));
        }
        if leg == 0 {
            let top = v3(NOSE_TOP[0], NOSE_TOP[1], NOSE_TOP[2]);
            let anchor = v3(NOSE_ANCHOR[0], NOSE_ANCHOR[1], NOSE_ANCHOR[2]);
            all.push((Joint::Hull, top, j(BARREL), Vec3::ZERO));
            all.push((j(PISTON), v3(0.0, 0.0, OLEO_LEAST), j(FOOT), Vec3::ZERO));
            all.push((Joint::Hull, anchor, j(BRACE), Vec3::ZERO));
            all.push((j(COLLAR), Vec3::ZERO, j(ROD), Vec3::ZERO));
        } else {
            let side = side_of(leg - 1);
            let q = UPPER_LONG * BRACE_ON_UPPER;
            all.push((j(CARRIAGE), Vec3::ZERO, j(UPPER), Vec3::ZERO));
            all.push((j(UPPER), v3(0.0, 0.0, UPPER_LONG), j(ARM), Vec3::ZERO));
            all.push((j(ARM), v3(0.0, 0.0, ARM_LONG), j(FOOT), Vec3::ZERO));
            all.push((j(CARRIAGE), v3(0.0, A.0 - U.0, A.1 - U.1), j(BARREL), Vec3::ZERO));
            all.push((j(ARM), v3(0.0, 0.0, ARM_LONG * OLEO_ON_ARM), j(PISTON), v3(0.0, 0.0, OLEO_LEAST)));
            all.push((j(CARRIAGE), v3(side * BRACE_OUT, B.0 - U.0, B.1 - U.1), j(BRACE), Vec3::ZERO));
            all.push((j(UPPER), v3(side * BRACE_OUT, 0.0, q), j(ROD), Vec3::ZERO));
        }
    }
    all
}

pub fn slides() -> Vec<(Joint, [f32; 2], Joint, [f32; 2], f32)> {
    let mut all = Vec::new();
    for leg in 0..3 {
        let j = |piece: usize| Joint::Leg(leg, piece);
        all.push((j(BARREL), [0.118, 0.700], j(SLEEVE), [0.080, 0.720], 0.10));
        all.push((j(SLEEVE), [0.080, 0.720], j(PISTON), [0.100, 0.765], 0.10));
        let (outer, inner) = if leg == 0 { (0.850, 0.800) } else { (0.810, 0.760) };
        all.push((j(BRACE), [0.030, outer], j(ROD), [0.025, inner], 0.10));
    }
    all
}
