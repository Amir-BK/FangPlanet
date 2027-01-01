// The cargo bay's fittings (SPEC.md 14): the suit locker, the rack with its cases, the load rails and tie-downs in the floor.

use fang::math::{cos, sin, Vec3, TWO_PI};

use crate::galley::{band, level};
use crate::kit::*;
use crate::shape::*;

// A grip let into a face that looks along -x or +x: a dark slot in a thin metal frame.
fn grip(m: &mut Mesh, at: Vec3, way: f32, wide: f32, high: f32) {
    m.paint(CAVITY);
    chamfer(m, at + v3(way * 0.0015, 0.0, 0.0), v3(0.006, high, wide), 0.0028);
    let rim = round_rect(at.z, at.y, wide + 0.006, high + 0.006, (wide.min(high)) * 0.5, 2);
    let line: Vec<Vec3> = rim.iter().map(|p| v3(at.x + way * 0.0045, p.1, p.0)).collect();
    m.paint(NICKEL).grain(1);
    cord(m, &line, 0.0045, 4, true);
}

fn locker(m: &mut Mesh) {
    m.paint(GRAPHITE).grain(2);
    chamfer(m, v3(-1.408, 1.207, 4.3), v3(0.464, 0.118, 2.105), 0.015);
    m.paint(COMPOSITE).grain(1);
    m.block(v3(-1.381, 2.245, 4.3), v3(0.538, 1.986, 2.2), 0.05, 2);
    m.paint(IVORY).grain(2);
    m.block(v3(-1.364, 3.262, 4.3), v3(0.565, 0.05, 2.18), 0.021, 2);
    m.paint(GRAPHITE).grain(1);
    chamfer(m, v3(-1.112, 2.229, 4.3), v3(0.012, 1.967, 2.184), 0.003);
    for (k, z) in [3.481f32, 4.027, 4.573, 5.119].iter().enumerate() {
        m.paint(LOCKER).grain(1).tint(if k % 2 == 0 { 1.0 } else { 0.97 });
        chamfer(m, v3(-1.094, 2.229, *z), v3(0.028, 1.955, 0.54), 0.012);
        let near = if k % 2 == 0 { 0.225 } else { -0.225 };
        grip(m, v3(-1.08, 2.03, z + near), 1.0, 0.028, 0.176);
    }
}

// A transport case: a body and a lid with a seal between, guarded corners, two bands round it, latches and a grip towards the aisle.
fn case(m: &mut Mesh, mid: Vec3, size: Vec3, shade: f32) {
    let h = size * 0.5;
    let (low, high) = (mid.y - h.y, mid.y + h.y);
    let seam = high - 0.114;
    m.paint(CASE).tint(shade).grain(2);
    m.block(v3(mid.x, (low + seam) * 0.5, mid.z), v3(size.x, seam - low, size.z), 0.04, 1);
    m.block(v3(mid.x, (seam + 0.008 + high) * 0.5, mid.z), v3(size.x, high - seam - 0.008, size.z), 0.04, 1);
    m.paint(RUBBER);
    chamfer(m, v3(mid.x, seam + 0.004, mid.z), v3(size.x - 0.024, 0.05, size.z - 0.024), 0.006);
    m.paint(GRAPHITE).grain(1);
    // (towards the aisle: the others lie against the wall, out of sight)
    for sz in [-1.0f32, 1.0] {
        for y in [low + 0.045, high - 0.045] {
            chamfer(m, v3(mid.x - (h.x - 0.022), y, mid.z + sz * (h.z - 0.022)), v3(0.055, 0.095, 0.055), 0.018);
        }
    }
    // the bands, each round the case in one piece
    let outline = round_rect(mid.x, mid.y, size.x, size.y, 0.042, 2);
    let n = outward(&outline, true);
    let up = vec![AFT; outline.len()];
    let side: Vec<Vec3> = n.iter().map(|p| v3(p.0, p.1, 0.0)).collect();
    m.paint(RUBBER);
    for dz in [-0.25f32, 0.25] {
        let path: Vec<Vec3> = outline.iter().map(|p| v3(p.0, p.1, mid.z + dz)).collect();
        sweep(m, &path, &side, &up, &[(-0.003, -0.021), (0.004, -0.019), (0.0062, -0.012), (0.0062, 0.012), (0.004, 0.019), (-0.003, 0.021)], true, |p| v3(p.x - mid.x, p.y - mid.y, 0.0));
    }
    let face = mid.x - h.x;
    for dz in [-0.14f32, 0.14] {
        m.paint(NICKEL).grain(1);
        chamfer(m, v3(face - 0.004, seam + 0.004, mid.z + dz), v3(0.018, 0.058, 0.042), 0.006);
        m.paint(GRAPHITE);
        chamfer(m, v3(face - 0.014, seam - 0.006, mid.z + dz), v3(0.006, 0.022, 0.026), 0.002);
    }
    grip(m, v3(face, seam - 0.1, mid.z), -1.0, 0.18, 0.055);
}

fn rack(m: &mut Mesh) {
    m.paint(ALLOY).grain(2);
    chamfer(m, v3(1.335, 1.193, 4.225), v3(0.63, 0.086, 1.95), 0.012);
    chamfer(m, v3(1.335, 1.947, 4.225), v3(0.63, 0.064, 1.95), 0.012);
    m.paint(RUBBER);
    chamfer(m, v3(1.335, 1.984, 4.225), v3(0.592, 0.012, 1.89), 0.004);
    m.paint(ALLOY).grain(1);
    for z in [3.29f32, 5.16] {
        chamfer(m, v3(1.61, 1.975, z), v3(0.052, 1.61, 0.055), 0.012);
    }
    m.grain(2);
    chamfer(m, v3(1.611, 2.495, 4.225), v3(0.045, 0.06, 1.85), 0.012);
    for z in [3.755f32, 4.695] {
        // the lower cases on their feet, the upper ones strapped down
        case(m, v3(1.335, 1.573, z), v3(0.565, 0.65, 0.885), 0.95);
        case(m, v3(1.335, 2.272, z), v3(0.545, 0.545, 0.84), 1.12);
        m.paint(RUBBER);
        for sz in [-1.0f32, 1.0] {
            puck(m, v3(1.125, 1.233, z + sz * 0.37), UP, 0.022, 0.019, 0.004, 8);
            puck(m, v3(1.135, 1.988, z + sz * 0.35), UP, 0.022, 0.012, 0.003, 8);
        }
        let over = [v3(1.052, 2.43, z), v3(1.056, 2.52, z), v3(1.09, 2.552, z), v3(1.335, 2.553, z), v3(1.58, 2.552, z), v3(1.615, 2.52, z), v3(1.612, 2.49, z)];
        let across = [FORE; 7];
        let up = [LEFT, v3(-0.7, 0.7, 0.0), UP, UP, UP, v3(0.7, 0.7, 0.0), RIGHT];
        m.paint(CAVITY);
        sweep(m, &over, &across, &up, &[(-0.024, -0.004), (-0.022, 0.004), (0.022, 0.004), (0.024, -0.004)], false, |p| v3(p.x - 1.335, p.y - 2.3, 0.0));
        m.paint(NICKEL).grain(2);
        chamfer(m, v3(1.2, 2.56, z), v3(0.05, 0.012, 0.062), 0.004);
    }
}

fn floor(m: &mut Mesh) {
    for s in [-1.0f32, 1.0] {
        let x = s * 0.91;
        m.paint(ALLOY).grain(2);
        chamfer(m, v3(x, 1.1497, 4.3), v3(0.045, 0.0116, 4.0), 0.004);
        // the slots along the rail
        m.paint(CAVITY);
        for i in 0..31 {
            let z = 2.4 + i as f32 * 0.127;
            if [2.72f32, 3.84, 4.96, 6.02].iter().all(|t| (t - z).abs() > 0.08) {
                let slot = [v3(x - 0.007, 1.1598, z - 0.022), v3(x + 0.007, 1.1598, z - 0.022), v3(x + 0.007, 1.1598, z + 0.022), v3(x - 0.007, 1.1598, z + 0.022)];
                quad(m, slot[0], slot[1], slot[2], slot[3], UP);
            }
        }
        for z in [2.72f32, 3.84, 4.96, 6.02] {
            let plate = round_rect(x, z, 0.06, 0.085, 0.018, 2);
            m.paint(NICKEL).grain(2);
            level(m, &plate, 1.161);
            band(m, &plate, &[(0.0, 1.161), (0.004, 1.159), (0.005, 1.153)], |_| UP);
            let ring: Vec<Vec3> = (0..14).map(|i| {
                let a = i as f32 / 14.0 * TWO_PI;
                v3(x + 0.022 * cos(a), 1.1655, z + 0.026 * sin(a))
            }).collect();
            m.paint(ALLOY);
            cord(m, &ring, 0.0052, 4, true);
            chamfer(m, v3(x, 1.164, z - 0.026), v3(0.03, 0.012, 0.014), 0.004);
        }
    }
}

pub fn build(m: &mut Mesh) {
    locker(m);
    rack(m);
    floor(m);
}
