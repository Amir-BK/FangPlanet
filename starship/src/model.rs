// model - procedural geometry for the SOLARIS-IX light planetary & orbital explorer.
// Dimensions (metres, landing gear extended, pads at y = 0.0):
//   Length:   19.0 m  (nose z = -10.0, thruster shrouds z = +9.0)
//   Wingspan: 16.4 m  (x = -8.2 to +8.2)
//   Height:    5.2 m  (belly keel y = 0.90, interior deck y = 1.15, ceiling y = 3.55, V-tails y = 5.20)
//
// Materials use worldlib::mats values for fangvk's richer look:
//   MAT_CARPAINT (23) -> pearl titanium, brushed chrome, solar gold clearcoat
//   MAT_ENAMEL (17)   -> satin obsidian carbon composite
//   MAT_CARGLASS (24) -> routed by fangvk to P_GLASS (see-through Fresnel sapphire glass)
//   MAT_INDOOR | MAT_ENAMEL / MAT_CARPAINT -> cabin walls, deck, furniture
//   MAT_LAMP | MAT_LIT (61) -> blooming cyan engines/MFDs/strips, emerald/red nav strobes, warm cabin strips
//
// Every exterior face is wound CCW outward and every interior face CCW inward using oriented helpers.
// Smooth lofted cylinders/spheres are stored in their own dedicated Batches so flat and smooth vertices never mix.

use fang::batch::{Batch, GRAIN_NONE};
use fang::color::Color;
use fang::math::{cos, sin, Mat4, Vec3, PI, TWO_PI};
use worldlib::mats::{MAT_CARGLASS, MAT_CARPAINT, MAT_ENAMEL, MAT_INDOOR, MAT_LAMP, MAT_LIT, MAT_WOOD};

use crate::interior::{DECK_Y, RAMP_Z0, RAMP_Z1};

// Palette -------------------------------------------------------------------------------------------------------------
// Tuned for fangvk's HDR richer-look clearcoat + bloom so facets, chrome sheen & gold stripes stay crisp and never blow out.
pub const PEARL: Color = Color { r: 186, g: 196, b: 212 };      // pearlescent titanium white hull
pub const PEARL_COOL: Color = Color { r: 138, g: 152, b: 172 }; // sculpted slate-silver secondary hull panels
pub const CHROME: Color = Color { r: 158, g: 170, b: 188 };     // gleaming brushed chrome trim & leading edges
pub const CHROME_DARK: Color = Color { r: 86, g: 96, b: 112 };  // dark titanium cowls & mechanical trim
pub const GOLD: Color = Color { r: 222, g: 152, b: 36 };        // rich solar gold aerospace stripes & collars
pub const CARBON: Color = Color { r: 22, g: 26, b: 34 };        // deep obsidian carbon heat-shield, mullions, nozzles
pub const CARBON_MID: Color = Color { r: 42, g: 48, b: 58 };
pub const GLASS_TINT: Color = Color { r: 95, g: 165, b: 215 };  // tinted sapphire canopy & panoramic windows

// Interior palette — luxury star-yacht (walnut, teak, champagne gold, quilted cream leather, navy plush, marble)
pub const CABIN_WALL: Color = Color { r: 168, g: 178, b: 192 };
pub const CABIN_UPPER: Color = Color { r: 188, g: 196, b: 208 };
pub const CABIN_SLATE: Color = Color { r: 40, g: 46, b: 56 };
pub const CABIN_DECK: Color = Color { r: 48, g: 54, b: 64 };
pub const CABIN_RAIL: Color = Color { r: 120, g: 132, b: 148 };
pub const UPHOLSTERY: Color = Color { r: 34, g: 40, b: 50 };
pub const BUNK_CREAM: Color = Color { r: 188, g: 178, b: 162 };
pub const CRATE_GOLD: Color = Color { r: 168, g: 124, b: 48 };
pub const CRATE_BLUE: Color = Color { r: 92, g: 116, b: 142 };
pub const WALNUT: Color = Color { r: 96, g: 58, b: 36 };
pub const TEAK_DECK: Color = Color { r: 132, g: 88, b: 52 };
pub const CHAMPAGNE: Color = Color { r: 218, g: 184, b: 118 };
pub const CREAM_LEATHER: Color = Color { r: 212, g: 202, b: 184 };
pub const NAVY_PLUSH: Color = Color { r: 30, g: 44, b: 72 };
pub const BURGUNDY: Color = Color { r: 126, g: 36, b: 44 };
pub const MARBLE: Color = Color { r: 216, g: 214, b: 208 };
pub const LEAF_JADE: Color = Color { r: 52, g: 138, b: 66 };
pub const LEAF_BRIGHT: Color = Color { r: 82, g: 168, b: 78 };

// Emissives (MAT_LAMP | MAT_LIT — never combine with MAT_INDOOR so night_scene.glsl always blooms them)
// Note night_scene.glsl rules:
//   tint.r > tint.g * 2.2 || tint.b > tint.r  -> always glows strongly (red, blue/cyan, green-blue)
//   otherwise                                 -> glows proportional to day.horizon.w (warm amber/gold)
pub const GLOW_CYAN: Color = Color { r: 65, g: 215, b: 255 };
pub const GLOW_CORE: Color = Color { r: 135, g: 228, b: 255 };
pub const GLOW_EMERALD: Color = Color { r: 40, g: 235, b: 150 };
pub const GLOW_RED: Color = Color { r: 255, g: 50, b: 35 };
pub const GLOW_WARM: Color = Color { r: 255, g: 210, b: 140 };
pub const GLOW_AMBER: Color = Color { r: 255, g: 165, b: 72 };

pub const MAT_EMIT: u8 = MAT_LAMP | MAT_LIT;
pub const MAT_IN_WALL: u8 = MAT_INDOOR | MAT_ENAMEL;
pub const MAT_IN_GLOSS: u8 = MAT_INDOOR | MAT_CARPAINT;
pub const MAT_IN_WOOD: u8 = MAT_INDOOR | MAT_WOOD;

// Dynamic animation state driving gear, ramp, bulkhead door, thrusters, and hologram.
#[derive(Clone, Copy)]
pub struct AnimState {
    pub gear: f32,       // 0 retracted, 1 extended (pads at y = 0.0)
    pub ramp: f32,       // 0 sealed vertical, 1 lowered to y = 0.0 at z = 9.62
    pub door: f32,       // 0 closed bulkhead between CargoBay and HabLounge, 1 open
    pub flame: f32,      // 0..2.5 aft ion thruster output
    pub vtol_flame: f32, // 0..1.5 belly hover thruster output
    pub time: f32,       // seconds (hologram spin, plasma flicker, nav strobes)
}

impl AnimState {
    pub fn parked() -> AnimState {
        AnimState { gear: 1.0, ramp: 1.0, door: 0.0, flame: 0.18, vtol_flame: 0.0, time: 0.0 }
    }
    pub fn flying() -> AnimState {
        AnimState { gear: 0.0, ramp: 0.0, door: 0.0, flame: 1.4, vtol_flame: 0.0, time: 0.0 }
    }
}

// A light anchor in ship-local metres for feeding fangvk's day.lamp array.
#[derive(Clone, Copy)]
pub struct ShipLight {
    pub pos: Vec3,
    pub w: f32, // night_scene.glsl encoding: < -1.5 warm room/porch lamp, 2..3.5 red, 4..5.5 blue/cyan
}

// Static geometry separated into flat sculpted hull+interior and smooth lofted pods/nozzles.
pub struct ShipStatic {
    pub hull: Batch,
    pub smooth: Batch,
    pub glass: Batch,
    pub bounds_min: Vec3,
    pub bounds_max: Vec3,
}

// Geometry helpers ----------------------------------------------------------------------------------------------------

fn set_mat(b: &mut Batch, mat: u8) {
    b.mat = mat;
    b.grain = GRAIN_NONE;
}

fn tri_oriented(b: &mut Batch, p0: Vec3, p1: Vec3, p2: Vec3, dir: Vec3, c: Color) {
    let n = (p1 - p0).cross(p2 - p0);
    if n.length_sq() < 1.0e-10 {
        return;
    }
    if n.dot(dir) >= 0.0 {
        b.add_tri_pts(p0, p1, p2, c);
    } else {
        b.add_tri_pts(p0, p2, p1, c);
    }
}

fn quad_oriented(b: &mut Batch, p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, dir: Vec3, c: Color) {
    tri_oriented(b, p0, p1, p2, dir, c);
    tri_oriented(b, p0, p2, p3, dir, c);
}

// Both front and back faces for thin glass panes (with 2 cm offset so both directions have clean depth & normals).
fn glass_double(b: &mut Batch, p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, outward: Vec3, c: Color) {
    let n = outward.normalized();
    quad_oriented(b, p0, p1, p2, p3, n, c);
    let d = -n * 0.025;
    quad_oriented(b, p0 + d, p1 + d, p2 + d, p3 + d, -n, c);
}

// Axis-aligned box in local space (min -> max), all 6 faces oriented outward.
fn add_box(b: &mut Batch, lo: Vec3, hi: Vec3, c: Color) {
    let c000 = Vec3::new(lo.x, lo.y, lo.z);
    let c100 = Vec3::new(hi.x, lo.y, lo.z);
    let c110 = Vec3::new(hi.x, hi.y, lo.z);
    let c010 = Vec3::new(lo.x, hi.y, lo.z);
    let c001 = Vec3::new(lo.x, lo.y, hi.z);
    let c101 = Vec3::new(hi.x, lo.y, hi.z);
    let c111 = Vec3::new(hi.x, hi.y, hi.z);
    let c011 = Vec3::new(lo.x, hi.y, hi.z);
    quad_oriented(b, c000, c010, c110, c100, Vec3::new(0.0, 0.0, -1.0), c); // -Z
    quad_oriented(b, c001, c101, c111, c011, Vec3::new(0.0, 0.0, 1.0), c);  // +Z
    quad_oriented(b, c000, c001, c011, c010, Vec3::new(-1.0, 0.0, 0.0), c); // -X
    quad_oriented(b, c100, c110, c111, c101, Vec3::new(1.0, 0.0, 0.0), c);  // +X
    quad_oriented(b, c010, c011, c111, c110, Vec3::new(0.0, 1.0, 0.0), c);  // +Y
    quad_oriented(b, c000, c100, c101, c001, Vec3::new(0.0, -1.0, 0.0), c); // -Y
}

// Transformed box (for struts, rotated frames, mullions, etc.).
fn add_box_xform(b: &mut Batch, lo: Vec3, hi: Vec3, m: &Mat4, c: Color) {
    let t = |x: f32, y: f32, z: f32| m.transform_point(Vec3::new(x, y, z));
    let c000 = t(lo.x, lo.y, lo.z);
    let c100 = t(hi.x, lo.y, lo.z);
    let c110 = t(hi.x, hi.y, lo.z);
    let c010 = t(lo.x, hi.y, lo.z);
    let c001 = t(lo.x, lo.y, hi.z);
    let c101 = t(hi.x, lo.y, hi.z);
    let c111 = t(hi.x, hi.y, hi.z);
    let c011 = t(lo.x, hi.y, hi.z);
    let d = |v: Vec3| m.transform_dir(v);
    quad_oriented(b, c000, c010, c110, c100, d(Vec3::new(0.0, 0.0, -1.0)), c);
    quad_oriented(b, c001, c101, c111, c011, d(Vec3::new(0.0, 0.0, 1.0)), c);
    quad_oriented(b, c000, c001, c011, c010, d(Vec3::new(-1.0, 0.0, 0.0)), c);
    quad_oriented(b, c100, c110, c111, c101, d(Vec3::new(1.0, 0.0, 0.0)), c);
    quad_oriented(b, c010, c011, c111, c110, d(Vec3::new(0.0, 1.0, 0.0)), c);
    quad_oriented(b, c000, c100, c101, c001, d(Vec3::new(0.0, -1.0, 0.0)), c);
}

// Tapered 8-vertex hexahedron between two rectangular cross-sections (facing any axis).
fn add_prism(b: &mut Batch, a: [Vec3; 4], e: [Vec3; 4], center: Vec3, c: Color) {
    let mid = |p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3| (p0 + p1 + p2 + p3) * 0.25;
    quad_oriented(b, a[0], a[1], a[2], a[3], mid(a[0], a[1], a[2], a[3]) - center, c);
    quad_oriented(b, e[0], e[1], e[2], e[3], mid(e[0], e[1], e[2], e[3]) - center, c);
    for i in 0..4 {
        let j = (i + 1) % 4;
        let out = mid(a[i], a[j], e[j], e[i]) - center;
        quad_oriented(b, a[i], a[j], e[j], e[i], out, c);
    }
}

// Beam between two 3D points with rectangular half-section `rx` x `ry`.
fn add_strut(b: &mut Batch, p0: Vec3, p1: Vec3, rx: f32, ry: f32, c: Color) {
    let axis = p1 - p0;
    let len = axis.length();
    if len < 1.0e-4 {
        return;
    }
    let dir = axis * (1.0 / len);
    let up = if dir.y.abs() > 0.9 { Vec3::new(0.0, 0.0, 1.0) } else { Vec3::new(0.0, 1.0, 0.0) };
    let side = dir.cross(up).normalized();
    let ortho = side.cross(dir).normalized();
    let a = [
        p0 - side * rx - ortho * ry,
        p0 + side * rx - ortho * ry,
        p0 + side * rx + ortho * ry,
        p0 - side * rx + ortho * ry,
    ];
    let e = [
        p1 - side * rx - ortho * ry,
        p1 + side * rx - ortho * ry,
        p1 + side * rx + ortho * ry,
        p1 - side * rx + ortho * ry,
    ];
    add_prism(b, a, e, (p0 + p1) * 0.5, c);
}

// Smooth revolved surface around `axis` from `origin`. Every vertex gets a smooth normal and smooth color.
struct RingSpec {
    along: f32,
    radius: f32,
    color: Color,
}

fn add_smooth_revolved(b: &mut Batch, origin: Vec3, axis: Vec3, u: Vec3, v: Vec3, rings: &[RingSpec], sides: usize, closed_start: bool, closed_end: bool, scale_v: f32) {
    let ax = axis.normalized();
    let mut ring_starts: Vec<(usize, bool)> = Vec::new();
    for i in 0..rings.len() {
        let r = &rings[i];
        let prev = &rings[if i > 0 { i - 1 } else { 0 }];
        let next = &rings[if i + 1 < rings.len() { i + 1 } else { rings.len() - 1 }];
        let da = next.along - prev.along;
        let dr = next.radius - prev.radius;
        let start = b.positions.len();
        let point = r.radius <= 0.0005;
        let count = if point { 1 } else { sides };
        for k in 0..count {
            let ang = (k as f32) * TWO_PI / (sides as f32);
            let ca = cos(ang);
            let sa = sin(ang);
            let radial = u * ca + v * (sa * scale_v);
            let p = origin + ax * r.along + radial * r.radius;
            let n = if point {
                if i == 0 { -ax } else { ax }
            } else {
                let rad_n = (u * ca + v * (sa / scale_v)).normalized();
                (rad_n * da - ax * dr).normalized()
            };
            b.positions.push(p);
            b.smooth_normals.push(n);
            b.smooth_colors.push(r.color);
        }
        ring_starts.push((start, point));
    }
    let add_smooth_tri = |b: &mut Batch, i0: usize, i1: usize, i2: usize, c: Color, want: Vec3| {
        let p0 = b.positions[i0];
        let p1 = b.positions[i1];
        let p2 = b.positions[i2];
        let n = (p1 - p0).cross(p2 - p0);
        if n.dot(want) >= 0.0 {
            b.add_tri(i0 as u32, i1 as u32, i2 as u32, c);
        } else {
            b.add_tri(i0 as u32, i2 as u32, i1 as u32, c);
        }
    };
    for i in 0..(rings.len() - 1) {
        let (s0, p0) = ring_starts[i];
        let (s1, p1) = ring_starts[i + 1];
        let c = rings[i].color.mix(rings[i + 1].color, 0.5);
        for k in 0..sides {
            let kn = (k + 1) % sides;
            let mid_ang = ((k as f32) + 0.5) * TWO_PI / (sides as f32);
            let out = u * cos(mid_ang) + v * sin(mid_ang);
            if !p0 && !p1 {
                add_smooth_tri(b, s0 + k, s0 + kn, s1 + kn, c, out);
                add_smooth_tri(b, s0 + k, s1 + kn, s1 + k, c, out);
            } else if p0 && !p1 {
                add_smooth_tri(b, s0, s1 + kn, s1 + k, c, out - ax * 0.25);
            } else if !p0 && p1 {
                add_smooth_tri(b, s0 + k, s0 + kn, s1, c, out + ax * 0.25);
            }
        }
    }
    if closed_start && !ring_starts[0].1 {
        let s0 = ring_starts[0].0;
        let center_idx = b.positions.len();
        b.positions.push(origin + ax * rings[0].along);
        b.smooth_normals.push(-ax);
        b.smooth_colors.push(rings[0].color);
        for k in 0..sides {
            let kn = (k + 1) % sides;
            add_smooth_tri(b, center_idx, s0 + kn, s0 + k, rings[0].color, -ax);
        }
    }
    let last = rings.len() - 1;
    if closed_end && !ring_starts[last].1 {
        let sl = ring_starts[last].0;
        let center_idx = b.positions.len();
        b.positions.push(origin + ax * rings[last].along);
        b.smooth_normals.push(ax);
        b.smooth_colors.push(rings[last].color);
        for k in 0..sides {
            let kn = (k + 1) % sides;
            add_smooth_tri(b, center_idx, sl + k, sl + kn, rings[last].color, ax);
        }
    }
}

// Flat-shaded disc facing along `normal` (for thruster plasma cores, indicator lenses).
fn add_disc(b: &mut Batch, center: Vec3, normal: Vec3, radius: f32, sides: usize, c: Color) {
    let n = normal.normalized();
    let up = if n.y.abs() > 0.9 { Vec3::new(0.0, 0.0, 1.0) } else { Vec3::new(0.0, 1.0, 0.0) };
    let u = n.cross(up).normalized();
    let v = n.cross(u).normalized();
    for k in 0..sides {
        let a0 = (k as f32) * TWO_PI / (sides as f32);
        let a1 = ((k + 1) as f32) * TWO_PI / (sides as f32);
        let p1 = center + (u * cos(a0) + v * sin(a0)) * radius;
        let p2 = center + (u * cos(a1) + v * sin(a1)) * radius;
        tri_oriented(b, center, p1, p2, n, c);
    }
}

// Flat-shaded glowing annulus / ring facing `normal`.
fn add_ring(b: &mut Batch, center: Vec3, normal: Vec3, r_in: f32, r_out: f32, sides: usize, c: Color) {
    let n = normal.normalized();
    let up = if n.y.abs() > 0.9 { Vec3::new(0.0, 0.0, 1.0) } else { Vec3::new(0.0, 1.0, 0.0) };
    let u = n.cross(up).normalized();
    let v = n.cross(u).normalized();
    for k in 0..sides {
        let a0 = (k as f32) * TWO_PI / (sides as f32);
        let a1 = ((k + 1) as f32) * TWO_PI / (sides as f32);
        let d0 = u * cos(a0) + v * sin(a0);
        let d1 = u * cos(a1) + v * sin(a1);
        quad_oriented(b, center + d0 * r_in, center + d0 * r_out, center + d1 * r_out, center + d1 * r_in, n, c);
    }
}

// Flat-shaded cylinder with outward normals (for dynamic struts, pistons, holo rings).
fn add_cyl(b: &mut Batch, p0: Vec3, p1: Vec3, r0: f32, r1: f32, sides: usize, c: Color) {
    let axis = p1 - p0;
    let len = axis.length();
    if len < 1.0e-4 {
        return;
    }
    let ax = axis * (1.0 / len);
    let up = if ax.y.abs() > 0.9 { Vec3::new(0.0, 0.0, 1.0) } else { Vec3::new(0.0, 1.0, 0.0) };
    let u = ax.cross(up).normalized();
    let v = ax.cross(u).normalized();
    for k in 0..sides {
        let a0 = (k as f32) * TWO_PI / (sides as f32);
        let a1 = ((k + 1) as f32) * TWO_PI / (sides as f32);
        let d0 = u * cos(a0) + v * sin(a0);
        let d1 = u * cos(a1) + v * sin(a1);
        let out = (d0 + d1) * 0.5;
        quad_oriented(b, p0 + d0 * r0, p0 + d1 * r0, p1 + d1 * r1, p1 + d0 * r1, out, c);
    }
    add_disc(b, p0, -ax, r0, sides, c);
    add_disc(b, p1, ax, r1, sides, c);
}

// Lofted faceted fuselage ring: half-width `hw`, chine width `cw`, bottom `yb`, chine `yc`, roof `yt`, roof half-width `rw`.
#[derive(Clone, Copy)]
struct FuselageSec {
    z: f32,
    yb: f32,
    yc: f32,
    yt: f32,
    bw: f32, // bottom flat half-width
    cw: f32, // chine max half-width
    rw: f32, // roof half-width
}

// Exterior sculpted shell section ring points (8 points, starboard to port, starting bottom center-right):
// 0: bottom-starboard, 1: chine-low-starboard, 2: chine-top-starboard, 3: roof-starboard,
// 4: roof-port, 5: chine-top-port, 6: chine-low-port, 7: bottom-port.
fn sec_pts(s: FuselageSec) -> [Vec3; 8] {
    [
        Vec3::new(s.bw, s.yb, s.z),
        Vec3::new(s.cw, s.yc - 0.14, s.z),
        Vec3::new(s.cw * 0.94, s.yc + 0.55, s.z),
        Vec3::new(s.rw, s.yt, s.z),
        Vec3::new(-s.rw, s.yt, s.z),
        Vec3::new(-s.cw * 0.94, s.yc + 0.55, s.z),
        Vec3::new(-s.cw, s.yc - 0.14, s.z),
        Vec3::new(-s.bw, s.yb, s.z),
    ]
}

// Static ship builder -------------------------------------------------------------------------------------------------

pub fn build_static() -> ShipStatic {
    let mut hull = Batch::new();
    let mut smooth = Batch::new();
    let mut glass = Batch::new();
    set_mat(&mut glass, MAT_CARGLASS);

    build_exterior_hull(&mut hull, &mut glass);
    build_wings_and_tails(&mut hull);
    build_nacelles(&mut hull, &mut smooth);
    build_vtol_pods(&mut hull);
    build_interior_cargo_bay(&mut hull);
    build_interior_hab_lounge(&mut hull, &mut glass);
    build_interior_cockpit(&mut hull, &mut glass);

    hull.finish();
    smooth.finish();
    glass.finish();

    let mut lo = Vec3::new(1.0e9, 1.0e9, 1.0e9);
    let mut hi = Vec3::new(-1.0e9, -1.0e9, -1.0e9);
    for b in [&hull, &smooth, &glass] {
        for p in b.positions.iter() {
            lo = Vec3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
            hi = Vec3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
        }
    }
    ShipStatic { hull: hull, smooth: smooth, glass: glass, bounds_min: lo, bounds_max: hi }
}

fn build_exterior_hull(h: &mut Batch, g: &mut Batch) {
    // 1. Sculpted nose beak (z = -10.35 to -7.8): sleek streamlined dart profile, zero upward ridge.
    let s_tip = FuselageSec { z: -10.25, yb: 1.48, yc: 1.62, yt: 1.72, bw: 0.14, cw: 0.34, rw: 0.16 };
    let s_n1  = FuselageSec { z: -9.15,  yb: 1.20, yc: 1.56, yt: 1.98, bw: 0.56, cw: 1.14, rw: 0.52 };
    let s_n2  = FuselageSec { z: -7.80,  yb: 0.96, yc: 1.52, yt: 2.22, bw: 1.02, cw: 1.88, rw: 0.88 };
    let secs = [s_tip, s_n1, s_n2];
    let center = Vec3::new(0.0, 1.65, -8.8);
    for i in 0..2 {
        let a = sec_pts(secs[i]);
        let b = sec_pts(secs[i + 1]);
        for k in 0..8 {
            let kn = (k + 1) % 8;
            let mat = if k == 0 || k == 6 || k == 7 { MAT_ENAMEL } else { MAT_CARPAINT };
            let col = if k == 7 {
                CARBON
            } else if k == 0 || k == 6 {
                CARBON_MID
            } else if k == 1 || k == 5 {
                CHROME
            } else if k == 3 {
                PEARL
            } else {
                PEARL_COOL
            };
            set_mat(h, mat);
            let mid = (a[k] + a[kn] + b[kn] + b[k]) * 0.25;
            quad_oriented(h, a[k], a[kn], b[kn], b[k], mid - center, col);
        }
    }
    // Clean forward nose cone apex closing every ring segment smoothly
    let tip = sec_pts(s_tip);
    let apex = Vec3::new(0.0, 1.58, -10.50);
    for k in 0..8 {
        let kn = (k + 1) % 8;
        let is_bot = k == 7 || k == 0;
        set_mat(h, if is_bot { MAT_ENAMEL } else { MAT_CARPAINT });
        tri_oriented(h, apex, tip[k], tip[kn], Vec3::new(0.0, 0.0, -1.0), if is_bot { CARBON } else { CHROME });
    }
    // Flush solar gold nose crest racing stripe
    set_mat(h, MAT_CARPAINT);
    quad_oriented(
        h,
        Vec3::new(-0.08, 1.735, -10.20),
        Vec3::new(0.08, 1.735, -10.20),
        Vec3::new(0.20, 2.238, -7.80),
        Vec3::new(-0.20, 2.238, -7.80),
        Vec3::new(0.0, 1.0, -0.25),
        GOLD,
    );
    // Forward sleek chrome canard aero fins on nose flanks
    for sx in [-1.0f32, 1.0] {
        let c_root_le = Vec3::new(sx * 1.10, 1.48, -9.10);
        let c_root_te = Vec3::new(sx * 1.76, 1.46, -7.90);
        let c_tip_le  = Vec3::new(sx * 2.28, 1.42, -8.05);
        let c_tip_te  = Vec3::new(sx * 2.38, 1.42, -7.55);
        set_mat(h, MAT_CARPAINT);
        quad_oriented(h, c_root_le + Vec3::new(0.0, 0.05, 0.0), c_tip_le + Vec3::new(0.0, 0.03, 0.0), c_tip_te + Vec3::new(0.0, 0.03, 0.0), c_root_te + Vec3::new(0.0, 0.05, 0.0), Vec3::new(0.0, 1.0, 0.0), CHROME);
        set_mat(h, MAT_ENAMEL);
        quad_oriented(h, c_root_le - Vec3::new(0.0, 0.04, 0.0), c_root_te - Vec3::new(0.0, 0.04, 0.0), c_tip_te - Vec3::new(0.0, 0.02, 0.0), c_tip_le - Vec3::new(0.0, 0.02, 0.0), Vec3::new(0.0, -1.0, 0.0), CARBON);
    }
    // Nose tip beacon & dual landing floodlight lenses
    set_mat(h, MAT_EMIT);
    add_disc(h, Vec3::new(0.0, 1.58, -10.52), Vec3::new(0.0, 0.0, -1.0), 0.065, 10, GLOW_CYAN);
    for sx in [-0.62f32, 0.62] {
        add_box(h, Vec3::new(sx - 0.16, 1.04, -8.35), Vec3::new(sx + 0.16, 1.15, -8.20), GLOW_WARM);
    }

    // 2. Belly floor & lower side sponsons across the whole walkable hull (z = -7.8 to +6.4).
    // Leaves crisp open space above the lower sill for panoramic canopy & side windows.
    set_mat(h, MAT_ENAMEL);
    // Continuous flat obsidian keel bottom plate (y = 0.90)
    quad_oriented(
        h,
        Vec3::new(-1.02, 0.96, -7.8),
        Vec3::new(1.02, 0.96, -7.8),
        Vec3::new(1.70, 0.90, -3.0),
        Vec3::new(-1.70, 0.90, -3.0),
        Vec3::new(0.0, -1.0, 0.0),
        CARBON,
    );
    quad_oriented(
        h,
        Vec3::new(-1.70, 0.90, -3.0),
        Vec3::new(1.70, 0.90, -3.0),
        Vec3::new(1.70, 0.90, 2.2),
        Vec3::new(-1.70, 0.90, 2.2),
        Vec3::new(0.0, -1.0, 0.0),
        CARBON,
    );
    quad_oriented(
        h,
        Vec3::new(-1.70, 0.90, 2.2),
        Vec3::new(1.70, 0.90, 2.2),
        Vec3::new(1.50, 0.90, 6.4),
        Vec3::new(-1.50, 0.90, 6.4),
        Vec3::new(0.0, -1.0, 0.0),
        CARBON,
    );

    // Lower hull side chines (starboard & port): connects belly edge to window sill (y = 1.96..2.22).
    // Cockpit section (z = -7.8 to -3.0)
    for sx in [-1.0f32, 1.0] {
        let out = Vec3::new(sx, 0.0, 0.0);
        set_mat(h, MAT_ENAMEL);
        quad_oriented(
            h,
            Vec3::new(sx * 1.02, 0.96, -7.8),
            Vec3::new(sx * 1.88, 1.44, -7.8),
            Vec3::new(sx * 2.48, 1.46, -3.0),
            Vec3::new(sx * 1.70, 0.90, -3.0),
            Vec3::new(sx, -0.5, 0.0),
            CARBON_MID,
        );
        // Sculpted pearl upper sill fairing
        set_mat(h, MAT_CARPAINT);
        quad_oriented(
            h,
            Vec3::new(sx * 1.88, 1.44, -7.8),
            Vec3::new(sx * 1.78, 2.18, -7.8),
            Vec3::new(sx * 2.18, 1.98, -3.0),
            Vec3::new(sx * 2.48, 1.46, -3.0),
            out + Vec3::new(0.0, 0.25, 0.0),
            PEARL,
        );
        // Solar gold chine stripe along the cockpit & forward hull
        quad_oriented(
            h,
            Vec3::new(sx * 1.90, 1.56, -7.75),
            Vec3::new(sx * 1.88, 1.72, -7.75),
            Vec3::new(sx * 2.42, 1.74, -3.0),
            Vec3::new(sx * 2.46, 1.58, -3.0),
            out,
            GOLD,
        );
        // Midship Hab hull lower chine (z = -3.0 to +2.2) — rises to y = 1.96 below panoramic window
        set_mat(h, MAT_ENAMEL);
        quad_oriented(
            h,
            Vec3::new(sx * 1.70, 0.90, -3.0),
            Vec3::new(sx * 2.48, 1.46, -3.0),
            Vec3::new(sx * 2.48, 1.46, 2.2),
            Vec3::new(sx * 1.70, 0.90, 2.2),
            Vec3::new(sx, -0.5, 0.0),
            CARBON_MID,
        );
        set_mat(h, MAT_CARPAINT);
        quad_oriented(
            h,
            Vec3::new(sx * 2.48, 1.46, -3.0),
            Vec3::new(sx * 2.18, 1.98, -3.0),
            Vec3::new(sx * 2.18, 1.98, 2.2),
            Vec3::new(sx * 2.48, 1.46, 2.2),
            out + Vec3::new(0.0, 0.25, 0.0),
            PEARL,
        );
        // Hab window pillars (fore z = -3.0..-2.2, aft z = +1.4..+2.2)
        quad_oriented(
            h,
            Vec3::new(sx * 2.18, 1.98, -3.0),
            Vec3::new(sx * 1.92, 3.22, -3.0),
            Vec3::new(sx * 1.92, 3.22, -2.2),
            Vec3::new(sx * 2.18, 1.98, -2.2),
            out + Vec3::new(0.0, 0.2, 0.0),
            PEARL,
        );
        quad_oriented(
            h,
            Vec3::new(sx * 2.18, 1.98, 1.4),
            Vec3::new(sx * 1.92, 3.22, 1.4),
            Vec3::new(sx * 1.92, 3.22, 2.2),
            Vec3::new(sx * 2.18, 1.98, 2.2),
            out + Vec3::new(0.0, 0.2, 0.0),
            PEARL,
        );
        // Upper window lintel rail (y = 3.04..3.22)
        quad_oriented(
            h,
            Vec3::new(sx * 1.96, 3.04, -2.2),
            Vec3::new(sx * 1.92, 3.22, -2.2),
            Vec3::new(sx * 1.92, 3.22, 1.4),
            Vec3::new(sx * 1.96, 3.04, 1.4),
            out,
            CHROME,
        );
        // Panoramic midship Hab side window glass (z = -2.2..+1.4, y = 1.98..3.04)
        glass_double(
            g,
            Vec3::new(sx * 2.15, 1.98, -2.2),
            Vec3::new(sx * 1.94, 3.04, -2.2),
            Vec3::new(sx * 1.94, 3.04, 1.4),
            Vec3::new(sx * 2.15, 1.98, 1.4),
            out + Vec3::new(0.0, 0.12, 0.0),
            GLASS_TINT,
        );
        // Midship window vertical mullions
        set_mat(h, MAT_ENAMEL);
        for zm in [-1.0f32, 0.2] {
            add_strut(h, Vec3::new(sx * 2.16, 1.98, zm), Vec3::new(sx * 1.95, 3.04, zm), 0.035, 0.04, CARBON);
        }
        // Gold horizontal stripe continuing through Hab & Cargo Bay
        set_mat(h, MAT_CARPAINT);
        quad_oriented(
            h,
            Vec3::new(sx * 2.46, 1.58, -3.0),
            Vec3::new(sx * 2.42, 1.74, -3.0),
            Vec3::new(sx * 2.42, 1.74, 2.2),
            Vec3::new(sx * 2.46, 1.58, 2.2),
            out,
            GOLD,
        );
        // Exterior hab upper shoulder fairing (y = 3.22..3.76)
        quad_oriented(
            h,
            Vec3::new(sx * 1.92, 3.22, -3.0),
            Vec3::new(sx * 1.18, 3.76, -3.0),
            Vec3::new(sx * 1.18, 3.76, 2.2),
            Vec3::new(sx * 1.92, 3.22, 2.2),
            out + Vec3::new(0.0, 0.75, 0.0),
            PEARL_COOL,
        );
        // Aft Cargo Bay solid sculpted side walls (z = +2.2 to +6.4)
        set_mat(h, MAT_ENAMEL);
        quad_oriented(
            h,
            Vec3::new(sx * 1.70, 0.90, 2.2),
            Vec3::new(sx * 2.48, 1.46, 2.2),
            Vec3::new(sx * 2.16, 1.44, 6.4),
            Vec3::new(sx * 1.50, 0.90, 6.4),
            Vec3::new(sx, -0.5, 0.0),
            CARBON_MID,
        );
        set_mat(h, MAT_CARPAINT);
        quad_oriented(
            h,
            Vec3::new(sx * 2.48, 1.46, 2.2),
            Vec3::new(sx * 1.92, 3.22, 2.2),
            Vec3::new(sx * 1.82, 3.12, 6.4),
            Vec3::new(sx * 2.16, 1.44, 6.4),
            out + Vec3::new(0.0, 0.25, 0.0),
            PEARL,
        );
        // Aft gold stripe & chrome vent ribs
        quad_oriented(
            h,
            Vec3::new(sx * 2.42, 1.58, 2.2),
            Vec3::new(sx * 2.38, 1.76, 2.2),
            Vec3::new(sx * 2.08, 1.76, 6.38),
            Vec3::new(sx * 2.12, 1.58, 6.38),
            out,
            GOLD,
        );
        quad_oriented(
            h,
            Vec3::new(sx * 1.92, 3.22, 2.2),
            Vec3::new(sx * 1.18, 3.76, 2.2),
            Vec3::new(sx * 1.10, 3.60, 6.4),
            Vec3::new(sx * 1.82, 3.12, 6.4),
            out + Vec3::new(0.0, 0.75, 0.0),
            PEARL_COOL,
        );
        // Subtle glowing cyan side contour strip
        set_mat(h, MAT_EMIT);
        add_strut(h, Vec3::new(sx * 2.48, 1.50, -3.0), Vec3::new(sx * 2.48, 1.50, 2.1), 0.018, 0.018, GLOW_CYAN);
    }

    // 3. Dorsal roof deck & skylight (z = -3.0 to +6.4)
    set_mat(h, MAT_CARPAINT);
    for sx in [-1.0f32, 1.0] {
        // Flanking strips beside dorsal skylight (x = 0.65..1.18, z = -3.0..+2.2)
        quad_oriented(
            h,
            Vec3::new(sx * 0.65, 3.80, -3.0),
            Vec3::new(sx * 1.18, 3.76, -3.0),
            Vec3::new(sx * 1.18, 3.76, 2.2),
            Vec3::new(sx * 0.65, 3.80, 2.2),
            Vec3::new(0.0, 1.0, 0.0),
            PEARL,
        );
        // Chrome dorsal roof spine trim
        quad_oriented(
            h,
            Vec3::new(sx * 0.62, 3.83, -3.0),
            Vec3::new(sx * 0.78, 3.82, -3.0),
            Vec3::new(sx * 0.78, 3.82, 2.2),
            Vec3::new(sx * 0.62, 3.83, 2.2),
            Vec3::new(0.0, 1.0, 0.0),
            CHROME,
        );
    }
    // Fore & aft roof caps framing the skylight (z = -3.0..-2.5 and +1.6..+2.2)
    quad_oriented(h, Vec3::new(-0.65, 3.80, -3.0), Vec3::new(0.65, 3.80, -3.0), Vec3::new(0.65, 3.80, -2.5), Vec3::new(-0.65, 3.80, -2.5), Vec3::new(0.0, 1.0, 0.0), PEARL);
    quad_oriented(h, Vec3::new(-0.65, 3.80, 1.6), Vec3::new(0.65, 3.80, 1.6), Vec3::new(0.65, 3.80, 2.2), Vec3::new(-0.65, 3.80, 2.2), Vec3::new(0.0, 1.0, 0.0), PEARL);
    // Dorsal skylight glass (z = -2.5..+1.6, x = -0.65..+0.65)
    glass_double(
        g,
        Vec3::new(-0.65, 3.79, -2.5),
        Vec3::new(0.65, 3.79, -2.5),
        Vec3::new(0.65, 3.79, 1.6),
        Vec3::new(-0.65, 3.79, 1.6),
        Vec3::new(0.0, 1.0, 0.0),
        GLASS_TINT,
    );
    // Skylight cross ribs
    set_mat(h, MAT_ENAMEL);
    for zr in [-1.15f32, 0.25] {
        add_strut(h, Vec3::new(-0.66, 3.79, zr), Vec3::new(0.66, 3.79, zr), 0.045, 0.045, CARBON);
    }
    // Aft solid roof + sculpted dorsal spine fin running back to stern
    set_mat(h, MAT_CARPAINT);
    quad_oriented(h, Vec3::new(-1.18, 3.76, 2.2), Vec3::new(1.18, 3.76, 2.2), Vec3::new(1.10, 3.60, 6.4), Vec3::new(-1.10, 3.60, 6.4), Vec3::new(0.0, 1.0, 0.0), PEARL);
    // Dorsal spine ridge (y peak = 4.25)
    add_prism(
        h,
        [Vec3::new(-0.34, 3.74, 2.1), Vec3::new(0.34, 3.74, 2.1), Vec3::new(0.14, 4.25, 2.8), Vec3::new(-0.14, 4.25, 2.8)],
        [Vec3::new(-0.28, 3.58, 6.4), Vec3::new(0.28, 3.58, 6.4), Vec3::new(0.09, 4.02, 6.6), Vec3::new(-0.09, 4.02, 6.6)],
        Vec3::new(0.0, 3.75, 4.4),
        CHROME,
    );
    // Solar gold stripe on dorsal spine
    add_box(h, Vec3::new(-0.06, 4.04, 2.85), Vec3::new(0.06, 4.26, 6.50), GOLD);
    // Red anti-collision beacon on spine
    set_mat(h, MAT_EMIT);
    add_box(h, Vec3::new(-0.06, 4.26, 3.30), Vec3::new(0.06, 4.35, 3.52), GLOW_RED);

    // 4. Panoramic 270-degree Cockpit Canopy (z = -7.8 to -3.0)
    // Arch frame stations
    let c_bow  = (Vec3::new(-1.74, 2.18, -7.8), Vec3::new(-1.15, 2.66, -7.1), Vec3::new(0.0, 2.74, -7.05), Vec3::new(1.15, 2.66, -7.1), Vec3::new(1.74, 2.18, -7.8));
    let c_mid  = (Vec3::new(-2.06, 2.08, -5.4), Vec3::new(-1.42, 3.16, -5.4), Vec3::new(0.0, 3.42, -5.4),  Vec3::new(1.42, 3.16, -5.4), Vec3::new(2.06, 2.08, -5.4));
    let c_aft  = (Vec3::new(-2.18, 1.98, -3.0), Vec3::new(-1.92, 3.22, -3.0), Vec3::new(-0.65, 3.80, -3.0), Vec3::new(0.65, 3.80, -3.0), Vec3::new(1.92, 3.22, -3.0));
    let c_aft_r = Vec3::new(2.18, 1.98, -3.0);

    // Front sloping windshield panes (nose deck to bow arch)
    let n0 = Vec3::new(-0.88, 2.22, -7.8);
    let n1 = Vec3::new(0.88, 2.22, -7.8);
    glass_double(g, n0, n1, c_bow.3, c_bow.1, Vec3::new(0.0, 0.85, -0.55), GLASS_TINT);
    glass_double(g, Vec3::new(-1.74, 2.18, -7.8), n0, c_bow.1, c_bow.0, Vec3::new(-0.6, 0.7, -0.4), GLASS_TINT);
    glass_double(g, n1, Vec3::new(1.74, 2.18, -7.8), c_bow.4, c_bow.3, Vec3::new(0.6, 0.7, -0.4), GLASS_TINT);

    // Canopy mid panes (bow -> mid)
    glass_double(g, c_bow.0, c_bow.1, c_mid.1, c_mid.0, Vec3::new(-0.82, 0.55, -0.2), GLASS_TINT);
    glass_double(g, c_bow.1, c_bow.2, c_mid.2, c_mid.1, Vec3::new(-0.30, 0.90, -0.3), GLASS_TINT);
    glass_double(g, c_bow.2, c_bow.3, c_mid.3, c_mid.2, Vec3::new(0.30, 0.90, -0.3), GLASS_TINT);
    glass_double(g, c_bow.3, c_bow.4, c_mid.4, c_mid.3, Vec3::new(0.82, 0.55, -0.2), GLASS_TINT);

    // Canopy aft panes (mid -> aft arch)
    glass_double(g, c_mid.0, c_mid.1, c_aft.1, c_aft.0, Vec3::new(-0.92, 0.35, 0.0), GLASS_TINT);
    glass_double(g, c_mid.1, c_mid.2, c_aft.2, c_mid.1, Vec3::new(-0.45, 0.88, -0.15), GLASS_TINT);
    glass_double(g, c_mid.2, c_mid.3, c_aft.3, c_mid.2, Vec3::new(0.45, 0.88, -0.15), GLASS_TINT);
    glass_double(g, c_mid.2, c_aft.3, c_aft.2, c_mid.2, Vec3::new(0.0, 0.98, -0.18), GLASS_TINT);
    glass_double(g, c_mid.3, c_mid.4, c_aft_r, c_aft.4, Vec3::new(0.92, 0.35, 0.0), GLASS_TINT);

    // Sleek carbon canopy mullions framing the panoramic glass
    set_mat(h, MAT_ENAMEL);
    add_strut(h, c_bow.0, c_bow.1, 0.045, 0.045, CARBON);
    add_strut(h, c_bow.1, c_bow.2, 0.045, 0.045, CARBON);
    add_strut(h, c_bow.2, c_bow.3, 0.045, 0.045, CARBON);
    add_strut(h, c_bow.3, c_bow.4, 0.045, 0.045, CARBON);
    add_strut(h, c_mid.0, c_mid.1, 0.055, 0.055, CARBON);
    add_strut(h, c_mid.1, c_mid.2, 0.055, 0.055, CARBON);
    add_strut(h, c_mid.2, c_mid.3, 0.055, 0.055, CARBON);
    add_strut(h, c_mid.3, c_mid.4, 0.055, 0.055, CARBON);
    // Longitudinal canopy ribs
    add_strut(h, n0, c_bow.1, 0.042, 0.042, CARBON);
    add_strut(h, n1, c_bow.3, 0.042, 0.042, CARBON);
    add_strut(h, c_bow.1, c_mid.1, 0.048, 0.048, CARBON);
    add_strut(h, c_bow.3, c_mid.3, 0.048, 0.048, CARBON);
    add_strut(h, c_mid.1, c_aft.1, 0.055, 0.055, CARBON);
    add_strut(h, c_mid.3, c_aft.4, 0.055, 0.055, CARBON);
    add_strut(h, c_mid.1, c_aft.2, 0.05, 0.05, CARBON);
    add_strut(h, c_mid.3, c_aft.3, 0.05, 0.05, CARBON);
    // Lower side sills of canopy
    add_strut(h, c_bow.0, c_mid.0, 0.055, 0.055, CHROME);
    add_strut(h, c_mid.0, c_aft.0, 0.055, 0.055, CHROME);
    add_strut(h, c_bow.4, c_mid.4, 0.055, 0.055, CHROME);
    add_strut(h, c_mid.4, c_aft_r, 0.055, 0.055, CHROME);

    // 5. Rear hull bulkhead frame around open boarding hatch (z = +6.4, opening x in [-1.20, 1.20], y in [1.15, 3.35])
    set_mat(h, MAT_CARPAINT);
    // Left stern cheek & right stern cheek
    for sx in [-1.0f32, 1.0] {
        let lo_x = if sx < 0.0 { -1.82 } else { 1.20 };
        let hi_x = if sx < 0.0 { -1.20 } else { 1.82 };
        add_box(h, Vec3::new(lo_x, 0.90, 6.26), Vec3::new(hi_x, 3.60, 6.62), PEARL_COOL);
        // Sculpted aft chrome bumper fairing
        add_box(h, Vec3::new(if sx < 0.0 { -2.14 } else { 1.24 }, 1.22, 6.32), Vec3::new(if sx < 0.0 { -1.24 } else { 2.14 }, 2.95, 6.72), CHROME_DARK);
        // Vertical glowing red airlock hatch beacons flanking doorway
        set_mat(h, MAT_EMIT);
        add_box(h, Vec3::new(sx * 1.24 - 0.03, 1.35, 6.72), Vec3::new(sx * 1.24 + 0.03, 3.15, 6.77), GLOW_CYAN);
        add_box(h, Vec3::new(sx * 1.34 - 0.04, 2.85, 6.72), Vec3::new(sx * 1.34 + 0.04, 3.05, 6.78), GLOW_RED);
        set_mat(h, MAT_CARPAINT);
    }
    // Lower sill under ramp hinge (y = 0.90..1.15) & upper lintel over hatch (y = 3.35..3.64)
    add_box(h, Vec3::new(-1.26, 0.90, 6.24), Vec3::new(1.26, DECK_Y, 6.64), CARBON);
    add_box(h, Vec3::new(-1.26, 3.35, 6.24), Vec3::new(1.26, 3.66, 6.68), PEARL);
    set_mat(h, MAT_EMIT);
    add_box(h, Vec3::new(-1.12, 3.31, 6.64), Vec3::new(1.12, 3.38, 6.70), GLOW_WARM);
}

fn build_wings_and_tails(h: &mut Batch) {
    // Cranked swept gull-wings (root x = +-2.20, elbow x = +-4.90, tip x = +-8.00, upturned winglet to +-8.20)
    for sx in [-1.0f32, 1.0] {
        // Inner wing section (anhedral droop from hull to nacelle mount)
        let r0 = Vec3::new(sx * 2.18, 1.62, -1.80); // root LE
        let r1 = Vec3::new(sx * 2.18, 1.72, 4.10);  // root TE
        let r2 = Vec3::new(sx * 4.85, 1.38, 1.55);  // elbow LE
        let r3 = Vec3::new(sx * 4.85, 1.44, 5.20);  // elbow TE
        let rt = 0.24f32;
        let et = 0.16f32;
        let top_n = Vec3::new(0.0, 1.0, 0.0);
        let bot_n = Vec3::new(0.0, -1.0, 0.0);
        set_mat(h, MAT_CARPAINT);
        quad_oriented(h, r0 + Vec3::new(0.0, rt, 0.0), r2 + Vec3::new(0.0, et, 0.0), r3 + Vec3::new(0.0, et, 0.0), r1 + Vec3::new(0.0, rt, 0.0), top_n, PEARL);
        set_mat(h, MAT_ENAMEL);
        quad_oriented(h, r0 - Vec3::new(0.0, rt * 0.5, 0.0), r1 - Vec3::new(0.0, rt * 0.5, 0.0), r3 - Vec3::new(0.0, et * 0.5, 0.0), r2 - Vec3::new(0.0, et * 0.5, 0.0), bot_n, CARBON);
        // Leading & trailing edge closures
        set_mat(h, MAT_CARPAINT);
        quad_oriented(h, r0 - Vec3::new(0.0, rt * 0.5, 0.0), r2 - Vec3::new(0.0, et * 0.5, 0.0), r2 + Vec3::new(0.0, et, 0.0), r0 + Vec3::new(0.0, rt, 0.0), Vec3::new(sx * 0.5, 0.0, -1.0), CHROME);
        quad_oriented(h, r1 + Vec3::new(0.0, rt, 0.0), r3 + Vec3::new(0.0, et, 0.0), r3 - Vec3::new(0.0, et * 0.5, 0.0), r1 - Vec3::new(0.0, rt * 0.5, 0.0), Vec3::new(0.0, 0.0, 1.0), CHROME_DARK);

        // Solar gold racing stripe on inner wing upper surface
        let gs0 = r0.lerp(r1, 0.48) + Vec3::new(0.0, rt + 0.015, 0.0);
        let gs1 = r0.lerp(r1, 0.62) + Vec3::new(0.0, rt + 0.015, 0.0);
        let gs2 = r2.lerp(r3, 0.45) + Vec3::new(0.0, et + 0.015, 0.0);
        let gs3 = r2.lerp(r3, 0.62) + Vec3::new(0.0, et + 0.015, 0.0);
        quad_oriented(h, gs0, gs2, gs3, gs1, top_n, GOLD);

        // Outer swept wing panel (slight dihedral lift out to x = +-8.00)
        let t0 = Vec3::new(sx * 7.95, 1.88, 3.85);
        let t1 = Vec3::new(sx * 7.95, 1.92, 5.75);
        let tt = 0.09f32;
        set_mat(h, MAT_CARPAINT);
        quad_oriented(h, r2 + Vec3::new(0.0, et, 0.0), t0 + Vec3::new(0.0, tt, 0.0), t1 + Vec3::new(0.0, tt, 0.0), r3 + Vec3::new(0.0, et, 0.0), top_n, PEARL);
        set_mat(h, MAT_ENAMEL);
        quad_oriented(h, r2 - Vec3::new(0.0, et * 0.5, 0.0), r3 - Vec3::new(0.0, et * 0.5, 0.0), t1 - Vec3::new(0.0, tt * 0.5, 0.0), t0 - Vec3::new(0.0, tt * 0.5, 0.0), bot_n, CARBON);
        set_mat(h, MAT_CARPAINT);
        quad_oriented(h, r2 - Vec3::new(0.0, et * 0.5, 0.0), t0 - Vec3::new(0.0, tt * 0.5, 0.0), t0 + Vec3::new(0.0, tt, 0.0), r2 + Vec3::new(0.0, et, 0.0), Vec3::new(sx * 0.45, 0.0, -1.0), CHROME);
        quad_oriented(h, r3 + Vec3::new(0.0, et, 0.0), t1 + Vec3::new(0.0, tt, 0.0), t1 - Vec3::new(0.0, tt * 0.5, 0.0), r3 - Vec3::new(0.0, et * 0.5, 0.0), Vec3::new(0.0, 0.0, 1.0), CHROME_DARK);
        // Outer gold tip stripe
        quad_oriented(
            h,
            r2.lerp(r3, 0.45) + Vec3::new(0.0, et + 0.015, 0.0),
            t0.lerp(t1, 0.40) + Vec3::new(0.0, tt + 0.015, 0.0),
            t0.lerp(t1, 0.65) + Vec3::new(0.0, tt + 0.015, 0.0),
            r2.lerp(r3, 0.62) + Vec3::new(0.0, et + 0.015, 0.0),
            top_n,
            GOLD,
        );

        // Glowing cyan leading-edge aerospace energy accent strips
        set_mat(h, MAT_EMIT);
        add_strut(h, r0 + Vec3::new(0.0, 0.03, -0.05), r2 + Vec3::new(0.0, 0.03, -0.05), 0.025, 0.025, GLOW_CYAN);
        add_strut(h, r2 + Vec3::new(0.0, 0.02, -0.05), t0 + Vec3::new(0.0, 0.02, -0.05), 0.022, 0.022, GLOW_CYAN);

        // Upturned canted winglet (x = +-7.95 to +-8.20, up to y = 3.05)
        let wl_top_le = Vec3::new(sx * 8.20, 3.02, 4.70);
        let wl_top_te = Vec3::new(sx * 8.20, 3.02, 5.95);
        set_mat(h, MAT_CARPAINT);
        add_prism(
            h,
            [t0 + Vec3::new(sx * -0.06, 0.0, 0.0), t1 + Vec3::new(sx * -0.06, 0.0, 0.0), wl_top_te + Vec3::new(sx * -0.04, 0.0, 0.0), wl_top_le + Vec3::new(sx * -0.04, 0.0, 0.0)],
            [t0 + Vec3::new(sx * 0.06, 0.0, 0.0), t1 + Vec3::new(sx * 0.06, 0.0, 0.0), wl_top_te + Vec3::new(sx * 0.04, 0.0, 0.0), wl_top_le + Vec3::new(sx * 0.04, 0.0, 0.0)],
            Vec3::new(sx * 8.05, 2.4, 5.2),
            PEARL,
        );
        // Wingtip nav strobe: red port (-X), emerald starboard (+X)
        set_mat(h, MAT_EMIT);
        let nav_col = if sx < 0.0 { GLOW_RED } else { GLOW_EMERALD };
        add_box(h, wl_top_le + Vec3::new(-0.07, -0.08, -0.08), wl_top_le + Vec3::new(0.07, 0.08, 0.14), nav_col);

        // Twin canted V-tail fins rising above the nacelles (swept back, carbon ruddervators, gold leading stripe)
        let vb0 = Vec3::new(sx * 3.12, 2.65, 3.20);
        let vb1 = Vec3::new(sx * 3.12, 2.65, 6.75);
        let vt0 = Vec3::new(sx * 4.88, 5.10, 6.15);
        let vt1 = Vec3::new(sx * 4.88, 5.10, 7.80);
        let half_th = Vec3::new(0.09, 0.0, 0.0);
        set_mat(h, MAT_CARPAINT);
        add_prism(
            h,
            [vb0 - half_th, vb1 - half_th, vt1 - half_th * 0.52, vt0 - half_th * 0.52],
            [vb0 + half_th, vb1 + half_th, vt1 + half_th * 0.52, vt0 + half_th * 0.52],
            Vec3::new(sx * 4.0, 3.9, 6.0),
            PEARL_COOL,
        );
        // Dark carbon trailing control surface (ruddervator) for sleek contrast
        let rb0 = vb0.lerp(vb1, 0.72);
        let rt0 = vt0.lerp(vt1, 0.66);
        set_mat(h, MAT_ENAMEL);
        add_prism(
            h,
            [rb0 - half_th * 0.85, vb1 - half_th * 0.75, vt1 - half_th * 0.48, rt0 - half_th * 0.50],
            [rb0 + half_th * 0.85, vb1 + half_th * 0.75, vt1 + half_th * 0.48, rt0 + half_th * 0.50],
            Vec3::new(sx * 4.0, 3.9, 6.8),
            CARBON_MID,
        );
        // Gold V-tail leading-edge accent
        set_mat(h, MAT_CARPAINT);
        add_strut(h, vb0 + Vec3::new(0.0, 0.0, -0.05), vt0 + Vec3::new(0.0, 0.0, -0.05), 0.055, 0.085, GOLD);
        // Tail strobe at apex
        set_mat(h, MAT_EMIT);
        add_box(h, vt1 + Vec3::new(-0.05, -0.06, -0.06), vt1 + Vec3::new(0.05, 0.06, 0.08), GLOW_WARM);
    }
}

fn build_nacelles(h: &mut Batch, sm: &mut Batch) {
    // Twin massive sleek aft ion engine nacelles mounted at x = +-3.15, y = 1.92, z = +1.70..+8.95
    set_mat(sm, MAT_CARPAINT);
    let ax = Vec3::new(0.0, 0.0, 1.0);
    let u = Vec3::new(1.0, 0.0, 0.0);
    let v = Vec3::new(0.0, 1.0, 0.0);
    for sx in [-1.0f32, 1.0] {
        let origin = Vec3::new(sx * 3.15, 1.92, 0.0);
        let pod = [
            RingSpec { along: 1.65, radius: 0.36, color: CARBON },
            RingSpec { along: 1.80, radius: 0.64, color: CHROME },
            RingSpec { along: 2.35, radius: 0.88, color: PEARL },
            RingSpec { along: 3.60, radius: 1.00, color: PEARL },
            RingSpec { along: 5.80, radius: 0.98, color: PEARL_COOL },
            RingSpec { along: 6.75, radius: 0.94, color: GOLD },
            RingSpec { along: 7.20, radius: 0.92, color: GOLD },
            RingSpec { along: 7.30, radius: 0.90, color: CHROME_DARK },
            RingSpec { along: 8.55, radius: 0.78, color: CARBON },
            RingSpec { along: 8.95, radius: 0.72, color: CARBON_MID },
            RingSpec { along: 8.85, radius: 0.60, color: CARBON },
            RingSpec { along: 8.20, radius: 0.56, color: CARBON },
        ];
        add_smooth_revolved(sm, origin, ax, u, v, &pod, 24, false, false, 0.94);

        // Intake glowing cyan compressor ring (visible from front!)
        set_mat(h, MAT_EMIT);
        add_disc(h, origin + Vec3::new(0.0, 0.0, 2.02), Vec3::new(0.0, 0.0, -1.0), 0.42, 18, GLOW_CYAN);

        // Aft thruster plasma core disc & glowing concentric inner ring
        add_disc(h, origin + Vec3::new(0.0, 0.0, 8.32), Vec3::new(0.0, 0.0, 1.0), 0.52, 20, GLOW_CORE);
        add_ring(h, origin + Vec3::new(0.0, 0.0, 8.78), Vec3::new(0.0, 0.0, 1.0), 0.56, 0.66, 20, GLOW_CYAN);

        // Nacelle pylon joining hull & nacelle cleanly
        set_mat(h, MAT_CARPAINT);
        add_box(
            h,
            Vec3::new(if sx < 0.0 { -2.75 } else { 1.95 }, 1.72, 2.60),
            Vec3::new(if sx < 0.0 { -1.95 } else { 2.75 }, 2.28, 6.20),
            CHROME_DARK,
        );

        // Gold cooling radiator vanes along outer flank
        set_mat(h, MAT_CARPAINT);
        for k in 0..3 {
            let yk = 1.66 + (k as f32) * 0.26;
            add_box(
                h,
                Vec3::new(sx * 4.02 - 0.14, yk - 0.03, 3.80),
                Vec3::new(sx * 4.02 + 0.14, yk + 0.03, 6.45),
                GOLD,
            );
        }
    }
}

fn build_vtol_pods(h: &mut Batch) {
    // 4 belly VTOL hover thruster housings with cyan plasma emitter discs
    let pods = [
        Vec3::new(-1.85, 1.05, -4.40),
        Vec3::new(1.85, 1.05, -4.40),
        Vec3::new(-3.25, 1.12, 3.05),
        Vec3::new(3.25, 1.12, 3.05),
    ];
    for p in pods.iter() {
        set_mat(h, MAT_ENAMEL);
        add_cyl(h, *p + Vec3::new(0.0, 0.28, 0.0), *p + Vec3::new(0.0, -0.06, 0.0), 0.44, 0.36, 12, CARBON);
        set_mat(h, MAT_CARPAINT);
        add_ring(h, *p + Vec3::new(0.0, -0.065, 0.0), Vec3::new(0.0, -1.0, 0.0), 0.28, 0.37, 12, GOLD);
        set_mat(h, MAT_EMIT);
        add_disc(h, *p + Vec3::new(0.0, -0.055, 0.0), Vec3::new(0.0, -1.0, 0.0), 0.27, 12, GLOW_CYAN);
    }
}

// Detailed screen widget helper in local frame `m` (front faces +Z):
// Dark carbon recessed backing, brushed champagne-gold bezel frame, and multi-element glowing UI (`mode` 0=attitude, 1=bars, 2=orbital).
fn add_screen_ui(h: &mut Batch, m: &Mat4, hw: f32, hh: f32, mode: u32) {
    // Bezel & dark glass backing
    set_mat(h, MAT_IN_GLOSS);
    let f = 0.022f32;
    add_box_xform(h, Vec3::new(-hw - f, -hh - f, -0.015), Vec3::new(hw + f, hh + f, 0.008), m, CHAMPAGNE);
    set_mat(h, MAT_IN_WALL);
    add_box_xform(h, Vec3::new(-hw, -hh, -0.008), Vec3::new(hw, hh, 0.014), m, CARBON);
    // Glowing UI elements sitting slightly proud of backing
    set_mat(h, MAT_EMIT);
    let z0 = 0.015f32;
    let z1 = 0.022f32;
    // Top thin header strip
    add_box_xform(h, Vec3::new(-hw * 0.88, hh * 0.72, z0), Vec3::new(hw * 0.88, hh * 0.86, z1), m, GLOW_CYAN);
    if mode == 0 {
        // Artificial horizon + pitch ticks + vertical speed/alt tapes + center reticle
        add_box_xform(h, Vec3::new(-hw * 0.56, -0.008, z0), Vec3::new(-hw * 0.14, 0.008, z1), m, GLOW_CORE);
        add_box_xform(h, Vec3::new(hw * 0.14, -0.008, z0), Vec3::new(hw * 0.56, 0.008, z1), m, GLOW_CORE);
        // Pitch ladder
        for k in [-2i32, -1, 1, 2] {
            let yk = (k as f32) * hh * 0.24;
            let w_k = if k.abs() == 1 { hw * 0.24 } else { hw * 0.34 };
            add_box_xform(h, Vec3::new(-w_k, yk - 0.006, z0), Vec3::new(w_k, yk + 0.006, z1), m, GLOW_CYAN);
        }
        // Center flight-path diamond
        add_box_xform(h, Vec3::new(-0.024, -0.024, z0), Vec3::new(0.024, 0.024, z1), m, GLOW_EMERALD);
        // Left speed tape & right altitude tape
        add_box_xform(h, Vec3::new(-hw * 0.86, -hh * 0.62, z0), Vec3::new(-hw * 0.70, hh * 0.56, z1), m, GLOW_EMERALD);
        add_box_xform(h, Vec3::new(hw * 0.70, -hh * 0.62, z0), Vec3::new(hw * 0.86, hh * 0.38, z1), m, GLOW_AMBER);
    } else if mode == 1 {
        // 5 vertical telemetry/reactor bar gauges with varied heights & colors
        let heights = [0.78f32, 0.92, 0.64, 0.84, 0.52];
        let cols = [GLOW_EMERALD, GLOW_CYAN, GLOW_EMERALD, GLOW_AMBER, GLOW_CYAN];
        for i in 0..5 {
            let x_c = -hw * 0.68 + (i as f32) * (hw * 0.34);
            let bw = hw * 0.11;
            let top_y = -hh * 0.74 + hh * 1.28 * heights[i];
            add_box_xform(h, Vec3::new(x_c - bw, -hh * 0.74, z0), Vec3::new(x_c + bw, top_y, z1), m, cols[i]);
        }
        // Lower status pips
        for i in 0..4 {
            let px = -hw * 0.65 + (i as f32) * hw * 0.43;
            add_box_xform(h, Vec3::new(px - 0.015, -hh * 0.90, z0), Vec3::new(px + 0.015, -hh * 0.82, z1), m, if i == 3 { GLOW_AMBER } else { GLOW_CORE });
        }
    } else {
        // Orbital navigation radar: concentric rings + glowing planet core + side readout bars
        let o = m.transform_point(Vec3::new(-hw * 0.22, -hh * 0.08, z1));
        let n = m.transform_dir(Vec3::new(0.0, 0.0, 1.0)).normalized();
        let rad = hh.min(hw) * 0.52;
        add_disc(h, o, n, rad * 0.34, 14, GLOW_CYAN);
        add_ring(h, o, n, rad * 0.58, rad * 0.68, 18, GLOW_CORE);
        add_ring(h, o, n, rad * 0.86, rad * 0.96, 20, GLOW_EMERALD);
        // Side readout bars
        for k in 0..4 {
            let yk = hh * 0.32 - (k as f32) * hh * 0.28;
            let len_k = [0.76f32, 0.58, 0.84, 0.46][k];
            add_box_xform(h, Vec3::new(hw * 0.36, yk - 0.012, z0), Vec3::new(hw * (0.36 + 0.50 * len_k), yk + 0.012, z1), m, if k == 2 { GLOW_AMBER } else { GLOW_CYAN });
        }
    }
}

// Walkable 3-room interior --------------------------------------------------------------------------------------------

fn build_interior_cargo_bay(h: &mut Batch) {
    // Room 1: Aft Airlock & Expedition Cargo Bay (z = +2.2 to +6.4, x = -1.65 to +1.65, y = 1.15 to 3.46)
    let y0 = DECK_Y;
    let y1 = 3.46;
    let z0 = 2.20;
    let z1 = 6.38;
    let hw = 1.65;

    // Deck floor, brushed champagne edge rails, recessed gold tie-down rings, amber hazard threshold
    set_mat(h, MAT_IN_WALL);
    quad_oriented(h, Vec3::new(-hw, y0, z0), Vec3::new(hw, y0, z0), Vec3::new(hw, y0, z1), Vec3::new(-hw, y0, z1), Vec3::new(0.0, 1.0, 0.0), CABIN_DECK);
    set_mat(h, MAT_IN_GLOSS);
    for sx in [-0.72f32, 0.72] {
        add_box(h, Vec3::new(sx - 0.05, y0, z0 + 0.06), Vec3::new(sx + 0.05, y0 + 0.02, z1 - 0.06), CHAMPAGNE);
    }
    // Luxury navy runner leading from ramp into cabin
    set_mat(h, MAT_IN_WALL);
    add_box(h, Vec3::new(-0.56, y0, z0 + 0.12), Vec3::new(0.56, y0 + 0.012, z1 - 0.34), NAVY_PLUSH);
    // Floor magnetic tie-down anchor rings
    set_mat(h, MAT_IN_GLOSS);
    for zt in [3.2f32, 4.4, 5.6] {
        for sx in [-0.96f32, 0.96] {
            add_ring(h, Vec3::new(sx, y0 + 0.014, zt), Vec3::new(0.0, 1.0, 0.0), 0.045, 0.085, 8, GOLD);
        }
    }
    // Amber hazard chevron threshold at the boarding ramp edge
    for i in 0..7 {
        let x0 = -1.05 + (i as f32) * 0.30;
        let c = if i % 2 == 0 { GOLD } else { CARBON };
        set_mat(h, if i % 2 == 0 { MAT_IN_GLOSS } else { MAT_IN_WALL });
        add_box(h, Vec3::new(x0, y0, 6.12), Vec3::new(x0 + 0.26, y0 + 0.016, 6.34), c);
    }
    // Recessed glowing cyan walkway guide strips
    set_mat(h, MAT_EMIT);
    for sx in [-0.82f32, 0.82] {
        add_box(h, Vec3::new(sx - 0.02, y0 + 0.005, z0 + 0.2), Vec3::new(sx + 0.02, y0 + 0.025, z1 - 0.28), GLOW_CYAN);
    }

    // Side walls (inward facing normals!) with wood wainscot inlays & sculpted champagne-gold ribs
    for sx in [-1.0f32, 1.0] {
        let in_n = Vec3::new(-sx, 0.0, 0.0);
        set_mat(h, MAT_IN_WALL);
        quad_oriented(h, Vec3::new(sx * hw, y0, z0), Vec3::new(sx * hw, y0, z1), Vec3::new(sx * hw, 1.85, z1), Vec3::new(sx * hw, 1.85, z0), in_n, CABIN_SLATE);
        quad_oriented(h, Vec3::new(sx * hw, 1.85, z0), Vec3::new(sx * hw, 1.85, z1), Vec3::new(sx * hw, y1, z1), Vec3::new(sx * hw, y1, z0), in_n, CABIN_WALL);
        // Sculpted structural ribs with champagne-gold facing trim
        for zr in [3.1f32, 4.3, 5.5] {
            set_mat(h, MAT_IN_WALL);
            add_box(h, Vec3::new(sx * (hw - 0.09), y0, zr - 0.07), Vec3::new(sx * hw, y1, zr + 0.07), CABIN_SLATE);
            set_mat(h, MAT_IN_GLOSS);
            add_box(h, Vec3::new(sx * (hw - 0.105), y0 + 0.04, zr - 0.025), Vec3::new(sx * (hw - 0.088), y1 - 0.04, zr + 0.025), CHAMPAGNE);
        }
        // Subtle walnut beltline trim rail
        set_mat(h, MAT_IN_WOOD);
        add_box(h, Vec3::new(sx * (hw - 0.04), 1.82, z0 + 0.05), Vec3::new(sx * hw, 1.94, z1 - 0.05), WALNUT);
    }

    // Ceiling with arched structural coffer ribs (tucked cleanly inside outer shoulder fairing), champagne trim & warm light bars
    set_mat(h, MAT_IN_WALL);
    quad_oriented(h, Vec3::new(-hw, y1, z0), Vec3::new(hw, y1, z0), Vec3::new(hw, y1, z1), Vec3::new(-hw, y1, z1), Vec3::new(0.0, -1.0, 0.0), CABIN_UPPER);
    for zr in [3.1f32, 4.3, 5.5] {
        set_mat(h, MAT_IN_WALL);
        add_box(h, Vec3::new(-1.32, y1 - 0.08, zr - 0.06), Vec3::new(1.32, y1, zr + 0.06), CABIN_SLATE);
        set_mat(h, MAT_IN_GLOSS);
        add_box(h, Vec3::new(-1.26, y1 - 0.095, zr - 0.02), Vec3::new(1.26, y1 - 0.078, zr + 0.02), CHAMPAGNE);
    }
    set_mat(h, MAT_EMIT);
    for zl in [3.7f32, 4.9, 5.95] {
        add_box(h, Vec3::new(-0.68, y1 - 0.04, zl - 0.07), Vec3::new(0.68, y1, zl + 0.07), GLOW_WARM);
    }

    // Inner aft hatch wall flanking the ramp opening (x = +-1.20..+-1.65)
    set_mat(h, MAT_IN_WALL);
    for sx in [-1.0f32, 1.0] {
        let lo_x = if sx < 0.0 { -hw } else { 1.20 };
        let hi_x = if sx < 0.0 { -1.20 } else { hw };
        quad_oriented(h, Vec3::new(lo_x, y0, z1), Vec3::new(hi_x, y0, z1), Vec3::new(hi_x, y1, z1), Vec3::new(lo_x, y1, z1), Vec3::new(0.0, 0.0, -1.0), CABIN_SLATE);
    }
    // Bulkhead divider wall at z = 2.20 (door opening x in [-1.00, +1.00], y in [1.15, 3.30])
    build_bulkhead_wall(h, 2.20, hw, y0, y1, 1.00, 3.30, true);

    // Port prop: Luxury EVA Suit Alcove (walnut backplate, champagne cornice, O2 cylinders w/ gauges, gold-visor helmet, boots)
    set_mat(h, MAT_IN_WOOD);
    add_box(h, Vec3::new(-1.645, y0, 3.24), Vec3::new(-1.58, y0 + 2.12, 5.36), WALNUT);
    set_mat(h, MAT_IN_GLOSS);
    add_box(h, Vec3::new(-1.64, y0, 3.20), Vec3::new(-1.08, y0 + 2.15, 3.32), CHROME_DARK);
    add_box(h, Vec3::new(-1.64, y0, 5.28), Vec3::new(-1.08, y0 + 2.15, 5.40), CHROME_DARK);
    add_box(h, Vec3::new(-1.64, y0 + 2.02, 3.20), Vec3::new(-1.06, y0 + 2.16, 5.40), CHROME_DARK);
    add_box(h, Vec3::new(-1.09, y0 + 2.04, 3.22), Vec3::new(-1.05, y0 + 2.10, 5.38), CHAMPAGNE); // cornice strip
    set_mat(h, MAT_IN_WALL);
    add_box(h, Vec3::new(-1.64, y0, 3.20), Vec3::new(-1.08, y0 + 0.16, 5.40), CABIN_SLATE);
    // Two pressurized white/gold O2 cylinders with chrome regulator collars & emerald gauges
    for zo in [3.74f32, 4.18] {
        set_mat(h, MAT_IN_GLOSS);
        add_cyl(h, Vec3::new(-1.38, y0 + 0.16, zo), Vec3::new(-1.38, y0 + 1.32, zo), 0.13, 0.13, 14, PEARL);
        add_cyl(h, Vec3::new(-1.38, y0 + 1.32, zo), Vec3::new(-1.38, y0 + 1.44, zo), 0.13, 0.055, 14, CHAMPAGNE);
        add_cyl(h, Vec3::new(-1.38, y0 + 1.44, zo), Vec3::new(-1.38, y0 + 1.54, zo), 0.045, 0.045, 10, CHROME);
        // Valve band & tiny glowing pressure gauge dial
        add_cyl(h, Vec3::new(-1.38, y0 + 1.05, zo), Vec3::new(-1.38, y0 + 1.11, zo), 0.136, 0.136, 14, CHROME_DARK);
        set_mat(h, MAT_EMIT);
        add_disc(h, Vec3::new(-1.245, y0 + 1.24, zo), Vec3::new(1.0, 0.0, 0.0), 0.032, 10, GLOW_EMERALD);
    }
    // Connecting chrome manifold pipe between tanks
    set_mat(h, MAT_IN_GLOSS);
    add_cyl(h, Vec3::new(-1.38, y0 + 1.50, 3.74), Vec3::new(-1.38, y0 + 1.50, 4.18), 0.022, 0.022, 8, CHROME);
    // EVA helmet shelf + sculpted helmet with shiny curved gold visor
    add_box(h, Vec3::new(-1.60, y0 + 1.30, 4.54), Vec3::new(-1.12, y0 + 1.37, 5.24), CHROME);
    add_box(h, Vec3::new(-1.50, y0 + 1.37, 4.70), Vec3::new(-1.20, y0 + 1.67, 5.04), PEARL);
    add_box(h, Vec3::new(-1.52, y0 + 1.64, 4.74), Vec3::new(-1.18, y0 + 1.71, 5.00), CHAMPAGNE); // crown crest
    add_box(h, Vec3::new(-1.21, y0 + 1.43, 4.73), Vec3::new(-1.175, y0 + 1.61, 5.01), GOLD); // shiny gold visor
    add_box(h, Vec3::new(-1.51, y0 + 1.37, 4.68), Vec3::new(-1.19, y0 + 1.42, 5.06), CHROME_DARK); // neck ring
    // Folded EVA pack & magnetic boots on lower shelf
    set_mat(h, MAT_IN_WALL);
    add_box(h, Vec3::new(-1.56, y0 + 0.16, 4.62), Vec3::new(-1.34, y0 + 0.62, 5.14), UPHOLSTERY);
    for zb in [4.70f32, 4.96] {
        add_box(h, Vec3::new(-1.30, y0 + 0.16, zb), Vec3::new(-1.14, y0 + 0.34, zb + 0.16), CARBON);
        set_mat(h, MAT_IN_GLOSS);
        add_box(h, Vec3::new(-1.29, y0 + 0.31, zb + 0.01), Vec3::new(-1.15, y0 + 0.35, zb + 0.15), CHAMPAGNE);
        set_mat(h, MAT_IN_WALL);
    }
    // Locker glowing cyan status strip
    set_mat(h, MAT_EMIT);
    add_box(h, Vec3::new(-1.10, y0 + 1.94, 3.40), Vec3::new(-1.06, y0 + 1.99, 5.20), GLOW_CYAN);

    // Starboard prop: Expedition Supply Crates with clasps/handles/LEDs
    let add_crate = |h: &mut Batch, lo: Vec3, hi: Vec3, body_c: Color| {
        set_mat(h, MAT_IN_GLOSS);
        add_box(h, lo, hi, body_c);
        set_mat(h, MAT_IN_WALL);
        add_box(h, Vec3::new(lo.x - 0.015, hi.y - 0.08, lo.z - 0.015), Vec3::new(hi.x + 0.015, hi.y + 0.015, hi.z + 0.015), CABIN_SLATE);
        // Champagne latch clasps
        set_mat(h, MAT_IN_GLOSS);
        for f in [0.28f32, 0.72] {
            let zc = lo.z + (hi.z - lo.z) * f;
            add_box(h, Vec3::new(lo.x - 0.024, hi.y - 0.14, zc - 0.035), Vec3::new(lo.x + 0.01, hi.y - 0.03, zc + 0.035), CHAMPAGNE);
        }
        // Tiny green locked LED
        set_mat(h, MAT_EMIT);
        add_box(h, Vec3::new(lo.x - 0.026, lo.y + 0.14, lo.z + 0.08), Vec3::new(lo.x - 0.012, lo.y + 0.18, lo.z + 0.16), GLOW_EMERALD);
    };
    add_crate(h, Vec3::new(1.04, y0, 3.25), Vec3::new(1.62, y0 + 0.60, 4.10), CRATE_GOLD);
    add_crate(h, Vec3::new(1.06, y0, 4.28), Vec3::new(1.62, y0 + 0.48, 5.20), CRATE_BLUE);
    add_crate(h, Vec3::new(1.08, y0 + 0.48, 4.38), Vec3::new(1.60, y0 + 0.86, 5.08), CRATE_GOLD);

    // Refined multi-panel Engineering Diagnostic Station cleanly centered between z=3.1 and z=4.3 ribs (no rib bisection!)
    let eng_m = Mat4::translation(Vec3::new(1.59, y0 + 1.48, 3.70)).mul(&Mat4::rotation_y(-PI * 0.5));
    add_screen_ui(h, &eng_m, 0.44, 0.30, 1);
    // Secondary compact orbital status readout between z=4.3 and z=5.5 ribs
    let eng_m2 = Mat4::translation(Vec3::new(1.59, y0 + 1.48, 4.90)).mul(&Mat4::rotation_y(-PI * 0.5));
    add_screen_ui(h, &eng_m2, 0.40, 0.28, 2);
    // Wall tool-rail below screen with a handheld scanner prop
    set_mat(h, MAT_IN_GLOSS);
    add_box(h, Vec3::new(1.57, y0 + 1.00, 3.30), Vec3::new(1.64, y0 + 1.05, 4.12), CHAMPAGNE);
    set_mat(h, MAT_IN_WALL);
    add_box(h, Vec3::new(1.52, y0 + 0.90, 3.55), Vec3::new(1.60, y0 + 1.04, 3.75), CARBON);
    set_mat(h, MAT_EMIT);
    add_box(h, Vec3::new(1.51, y0 + 0.96, 3.59), Vec3::new(1.525, y0 + 1.01, 3.71), GLOW_CYAN);
}

fn build_interior_hab_lounge(h: &mut Batch, g: &mut Batch) {
    // Room 2: Midship Habitation & Science Lounge (z = -3.0 to +2.2, x = -1.85 to +1.85, y = 1.15 to 3.56)
    let y0 = DECK_Y;
    let y1 = 3.56;
    let z0 = -3.00;
    let z1 = 2.16;
    let hw = 1.85;

    // Warm inlaid teak hardwood floor + champagne edge rails + plush navy carpet runner with gold border!
    set_mat(h, MAT_IN_WOOD);
    quad_oriented(h, Vec3::new(-hw, y0, z0), Vec3::new(hw, y0, z0), Vec3::new(hw, y0, z1), Vec3::new(-hw, y0, z1), Vec3::new(0.0, 1.0, 0.0), TEAK_DECK);
    set_mat(h, MAT_IN_GLOSS);
    add_box(h, Vec3::new(-0.59, y0, z0 + 0.14), Vec3::new(0.59, y0 + 0.009, z1 - 0.14), CHAMPAGNE);
    set_mat(h, MAT_IN_WALL);
    add_box(h, Vec3::new(-0.54, y0, z0 + 0.19), Vec3::new(0.54, y0 + 0.015, z1 - 0.19), NAVY_PLUSH);
    set_mat(h, MAT_IN_GLOSS);
    for sx in [-0.74f32, 0.74] {
        add_box(h, Vec3::new(sx - 0.045, y0, z0 + 0.05), Vec3::new(sx + 0.045, y0 + 0.02, z1 - 0.05), CHAMPAGNE);
    }
    set_mat(h, MAT_EMIT);
    for sx in [-0.82f32, 0.82] {
        add_box(h, Vec3::new(sx - 0.018, y0 + 0.005, z0 + 0.10), Vec3::new(sx + 0.018, y0 + 0.024, z1 - 0.10), GLOW_CYAN);
    }

    // Side walls with panoramic windows, fluted walnut wood paneling & champagne-gold trim
    for sx in [-1.0f32, 1.0] {
        let in_n = Vec3::new(-sx, 0.0, 0.0);
        set_mat(h, MAT_IN_WALL);
        quad_oriented(h, Vec3::new(sx * hw, y0, z0), Vec3::new(sx * hw, y0, z1), Vec3::new(sx * hw, 1.98, z1), Vec3::new(sx * hw, 1.98, z0), in_n, CABIN_SLATE);
        // Sill ledge with champagne inlay strip
        set_mat(h, MAT_IN_GLOSS);
        add_box(h, Vec3::new(sx * (hw - 0.06) - 0.08, 1.94, -2.24), Vec3::new(sx * (hw + 0.12) + 0.08, 2.00, 1.44), MARBLE);
        add_box(h, Vec3::new(sx * (hw - 0.145) - 0.01, 1.96, -2.22), Vec3::new(sx * (hw - 0.145) + 0.01, 2.005, 1.42), CHAMPAGNE);
        // Fore & aft solid wall pillars with rich walnut panels
        set_mat(h, MAT_IN_WALL);
        quad_oriented(h, Vec3::new(sx * hw, 1.98, z0), Vec3::new(sx * hw, 1.98, -2.2), Vec3::new(sx * hw, y1, -2.2), Vec3::new(sx * hw, y1, z0), in_n, CABIN_WALL);
        quad_oriented(h, Vec3::new(sx * hw, 1.98, 1.4), Vec3::new(sx * hw, 1.98, z1), Vec3::new(sx * hw, y1, z1), Vec3::new(sx * hw, y1, 1.4), in_n, CABIN_WALL);
        // Fluted walnut inset slats on aft pillars
        set_mat(h, MAT_IN_WOOD);
        add_box(h, Vec3::new(sx * (hw - 0.03), 1.98, 1.46), Vec3::new(sx * hw, 3.46, 2.10), WALNUT);
        set_mat(h, MAT_IN_GLOSS);
        add_box(h, Vec3::new(sx * (hw - 0.038), 1.98, 1.44), Vec3::new(sx * (hw - 0.02), 3.46, 1.47), CHAMPAGNE);
        // Upper lintel above window
        set_mat(h, MAT_IN_WALL);
        quad_oriented(h, Vec3::new(sx * hw, 3.04, -2.2), Vec3::new(sx * hw, 3.04, 1.4), Vec3::new(sx * hw, y1, 1.4), Vec3::new(sx * hw, y1, -2.2), in_n, CABIN_UPPER);
        // Soft warm under-sill cove strip
        set_mat(h, MAT_EMIT);
        add_box(h, Vec3::new(sx * (hw - 0.05) - 0.015, 1.88, -2.10), Vec3::new(sx * (hw - 0.05) + 0.015, 1.93, 1.30), GLOW_WARM);
    }

    // Ceiling flanking dorsal skylight + champagne-gold coffer cross-ribs
    set_mat(h, MAT_IN_WALL);
    for sx in [-1.0f32, 1.0] {
        let lo_x = if sx < 0.0 { -hw } else { 0.65 };
        let hi_x = if sx < 0.0 { -0.65 } else { hw };
        quad_oriented(h, Vec3::new(lo_x, y1, z0), Vec3::new(hi_x, y1, z0), Vec3::new(hi_x, y1, z1), Vec3::new(lo_x, y1, z1), Vec3::new(0.0, -1.0, 0.0), CABIN_UPPER);
        set_mat(h, MAT_IN_GLOSS);
        add_box(h, Vec3::new(sx * 0.65 - 0.03, y1 - 0.05, -2.52), Vec3::new(sx * 0.65 + 0.03, y1, 1.62), CHAMPAGNE);
        set_mat(h, MAT_EMIT);
        add_box(h, Vec3::new(sx * 0.85 - 0.04, y1 - 0.035, -2.4), Vec3::new(sx * 0.85 + 0.04, y1, 1.5), GLOW_WARM);
        set_mat(h, MAT_IN_WALL);
    }
    // Fore & aft ceiling headers + walnut & gold cross-beams (trimmed to +-1.42 so they stay 100% inside hull fairing!)
    quad_oriented(h, Vec3::new(-0.65, y1, z0), Vec3::new(0.65, y1, z0), Vec3::new(0.65, y1, -2.5), Vec3::new(-0.65, y1, -2.5), Vec3::new(0.0, -1.0, 0.0), CABIN_UPPER);
    quad_oriented(h, Vec3::new(-0.65, y1, 1.6), Vec3::new(0.65, y1, 1.6), Vec3::new(0.65, y1, z1), Vec3::new(-0.65, y1, z1), Vec3::new(0.0, -1.0, 0.0), CABIN_UPPER);
    for zr in [-2.2f32, -0.45, 1.4] {
        set_mat(h, MAT_IN_WOOD);
        add_box(h, Vec3::new(-1.42, y1 - 0.075, zr - 0.06), Vec3::new(-0.66, y1, zr + 0.06), WALNUT);
        add_box(h, Vec3::new(0.66, y1 - 0.075, zr - 0.06), Vec3::new(1.42, y1, zr + 0.06), WALNUT);
        set_mat(h, MAT_IN_GLOSS);
        add_box(h, Vec3::new(-1.38, y1 - 0.088, zr - 0.018), Vec3::new(-0.66, y1 - 0.07, zr + 0.018), CHAMPAGNE);
        add_box(h, Vec3::new(0.66, y1 - 0.088, zr - 0.018), Vec3::new(1.38, y1 - 0.07, zr + 0.018), CHAMPAGNE);
    }

    // Forward bulkhead archway into Cockpit (z = -3.00, open x in [-1.15, +1.15], y in [1.15, 3.30])
    build_bulkhead_wall(h, -3.00, hw, y0, y1, 1.15, 3.30, false);

    // Port centerpiece: Luxury Navigation Holo-Table (marble bezel, champagne collar, 4 touch pads)
    set_mat(h, MAT_IN_WALL);
    add_cyl(h, Vec3::new(-1.20, y0, -0.40), Vec3::new(-1.20, y0 + 0.14, -0.40), 0.56, 0.52, 18, CARBON);
    set_mat(h, MAT_IN_GLOSS);
    add_cyl(h, Vec3::new(-1.20, y0 + 0.14, -0.40), Vec3::new(-1.20, y0 + 0.19, -0.40), 0.54, 0.50, 18, CHAMPAGNE);
    add_cyl(h, Vec3::new(-1.20, y0 + 0.19, -0.40), Vec3::new(-1.20, y0 + 0.72, -0.40), 0.34, 0.28, 16, CHROME_DARK);
    add_cyl(h, Vec3::new(-1.20, y0 + 0.72, -0.40), Vec3::new(-1.20, y0 + 0.84, -0.40), 0.46, 0.62, 18, MARBLE);
    add_ring(h, Vec3::new(-1.20, y0 + 0.846, -0.40), Vec3::new(0.0, 1.0, 0.0), 0.50, 0.62, 22, CHAMPAGNE);
    set_mat(h, MAT_EMIT);
    add_ring(h, Vec3::new(-1.20, y0 + 0.848, -0.40), Vec3::new(0.0, 1.0, 0.0), 0.36, 0.46, 22, GLOW_CYAN);
    add_disc(h, Vec3::new(-1.20, y0 + 0.846, -0.40), Vec3::new(0.0, 1.0, 0.0), 0.18, 16, GLOW_CORE);
    // 4 angled glowing touch-control pads around holo rim
    for k in 0..4 {
        let a = (k as f32) * PI * 0.5 + PI * 0.25;
        let px = -1.20 + cos(a) * 0.56;
        let pz = -0.40 + sin(a) * 0.56;
        set_mat(h, MAT_EMIT);
        add_box(h, Vec3::new(px - 0.045, y0 + 0.848, pz - 0.045), Vec3::new(px + 0.045, y0 + 0.862, pz + 0.045), GLOW_AMBER);
    }

    // Port-forward luxury Bonsai Terrarium (marble & gold pedestal, walnut trunk, jade foliage, grow-light halo!)
    let bp = Vec3::new(-1.50, y0, -2.30);
    set_mat(h, MAT_IN_GLOSS);
    add_cyl(h, bp, bp + Vec3::new(0.0, 0.72, 0.0), 0.24, 0.27, 14, MARBLE);
    add_cyl(h, bp + Vec3::new(0.0, 0.70, 0.0), bp + Vec3::new(0.0, 0.77, 0.0), 0.285, 0.285, 14, CHAMPAGNE);
    set_mat(h, MAT_IN_WALL);
    add_disc(h, bp + Vec3::new(0.0, 0.772, 0.0), Vec3::new(0.0, 1.0, 0.0), 0.24, 12, CARBON);
    // Twisting walnut bonsai trunk & two branches
    set_mat(h, MAT_IN_WOOD);
    let b0 = bp + Vec3::new(0.0, 0.76, 0.0);
    let b1 = bp + Vec3::new(0.06, 1.06, 0.04);
    let b2 = bp + Vec3::new(-0.08, 1.32, -0.04);
    add_cyl(h, b0, b1, 0.052, 0.036, 8, WALNUT);
    add_cyl(h, b1, b2, 0.036, 0.022, 8, WALNUT);
    add_cyl(h, b1, bp + Vec3::new(0.20, 1.24, 0.08), 0.026, 0.015, 7, WALNUT);
    // Layered faceted jade foliage clouds
    set_mat(h, MAT_IN_WALL);
    add_holo_sphere(h, b2 + Vec3::new(0.0, 0.08, 0.0), 0.16, 6, 9, LEAF_JADE);
    add_holo_sphere(h, bp + Vec3::new(0.22, 1.28, 0.09), 0.12, 6, 8, LEAF_BRIGHT);
    add_holo_sphere(h, bp + Vec3::new(-0.14, 1.22, 0.10), 0.10, 5, 8, LEAF_BRIGHT);
    // Delicate brass grow-light halo suspended over bonsai
    set_mat(h, MAT_IN_GLOSS);
    add_cyl(h, bp + Vec3::new(-0.22, 0.77, 0.0), bp + Vec3::new(-0.22, 1.62, 0.0), 0.012, 0.012, 6, CHAMPAGNE);
    add_ring(h, bp + Vec3::new(0.0, 1.62, 0.0), Vec3::new(0.0, -1.0, 0.0), 0.19, 0.23, 18, CHAMPAGNE);
    set_mat(h, MAT_EMIT);
    add_ring(h, bp + Vec3::new(0.0, 1.615, 0.0), Vec3::new(0.0, -1.0, 0.0), 0.20, 0.22, 18, GLOW_WARM);

    // Port-aft framed Star-Chart Plaque on walnut pillar (x = -1.79, z = 1.78, faces +X)
    let plaque_m = Mat4::translation(Vec3::new(-1.79, y0 + 1.48, 1.78)).mul(&Mat4::rotation_y(PI * 0.5));
    add_screen_ui(h, &plaque_m, 0.26, 0.36, 2);

    // Starboard alcove: Captain's Luxury Sleeper Suite (x = +0.92..+1.82, z = -0.15..+1.80)
    // Recessed warm under-bed cove light
    set_mat(h, MAT_EMIT);
    add_box(h, Vec3::new(0.95, y0 + 0.04, 0.02), Vec3::new(0.99, y0 + 0.09, 1.64), GLOW_AMBER);
    // Walnut bedframe & padded leather headboard
    set_mat(h, MAT_IN_WOOD);
    add_box(h, Vec3::new(0.92, y0 + 0.06, -0.15), Vec3::new(1.83, y0 + 0.44, 1.80), WALNUT);
    add_box(h, Vec3::new(0.92, y0 + 0.44, 1.68), Vec3::new(1.83, y0 + 1.24, 1.82), WALNUT);
    set_mat(h, MAT_IN_WALL);
    add_box(h, Vec3::new(0.98, y0 + 0.58, 1.63), Vec3::new(1.76, y0 + 1.12, 1.68), CREAM_LEATHER);
    // Quilted cream mattress + folded burgundy duvet throw across foot of bed
    add_box(h, Vec3::new(0.92, y0 + 0.44, -0.13), Vec3::new(1.82, y0 + 0.62, 1.68), CREAM_LEATHER);
    add_box(h, Vec3::new(0.90, y0 + 0.48, -0.15), Vec3::new(1.83, y0 + 0.66, 0.56), BURGUNDY);
    set_mat(h, MAT_IN_GLOSS);
    add_box(h, Vec3::new(0.90, y0 + 0.64, 0.52), Vec3::new(1.82, y0 + 0.67, 0.58), CHAMPAGNE); // piped trim
    // Two plush layered pillows (cream & navy)
    set_mat(h, MAT_IN_WALL);
    add_box(h, Vec3::new(0.98, y0 + 0.62, 1.32), Vec3::new(1.76, y0 + 0.77, 1.65), CREAM_LEATHER);
    add_box(h, Vec3::new(1.06, y0 + 0.62, 1.16), Vec3::new(1.66, y0 + 0.74, 1.36), NAVY_PLUSH);
    // Dual brass reading sconces beside headboard
    for xs in [1.14f32, 1.60] {
        set_mat(h, MAT_IN_GLOSS);
        add_box(h, Vec3::new(xs - 0.04, y0 + 1.16, 1.56), Vec3::new(xs + 0.04, y0 + 1.32, 1.66), CHAMPAGNE);
        set_mat(h, MAT_EMIT);
        add_box(h, Vec3::new(xs - 0.03, y0 + 1.14, 1.55), Vec3::new(xs + 0.03, y0 + 1.18, 1.62), GLOW_WARM);
    }
    // Overhead walnut storage locker above bunk with champagne handle strip (tucked cleanly under sloping shoulder fairing!)
    set_mat(h, MAT_IN_WOOD);
    add_box(h, Vec3::new(1.22, 3.04, 0.08), Vec3::new(1.66, 3.30, 1.72), WALNUT);
    set_mat(h, MAT_IN_GLOSS);
    add_box(h, Vec3::new(1.20, 3.08, 0.14), Vec3::new(1.23, 3.12, 1.66), CHAMPAGNE);

    // Starboard forward: Executive Galley & Espresso Bar (walnut cabinets, marble countertop, espresso machine, mugs, backlit glass wine cabinet!)
    set_mat(h, MAT_EMIT);
    add_box(h, Vec3::new(0.98, y0 + 0.03, -2.38), Vec3::new(1.02, y0 + 0.08, -0.46), GLOW_AMBER); // toe-kick cove glow
    set_mat(h, MAT_IN_WOOD);
    add_box(h, Vec3::new(0.98, y0 + 0.06, -2.45), Vec3::new(1.83, y0 + 0.89, -0.40), WALNUT);
    // Champagne drawer pulls
    set_mat(h, MAT_IN_GLOSS);
    for zd in [-2.05f32, -1.42, -0.80] {
        add_box(h, Vec3::new(0.955, y0 + 0.72, zd - 0.16), Vec3::new(0.98, y0 + 0.75, zd + 0.16), CHAMPAGNE);
        add_box(h, Vec3::new(0.955, y0 + 0.42, zd - 0.16), Vec3::new(0.98, y0 + 0.45, zd + 0.16), CHAMPAGNE);
    }
    // Polished marble countertop with gold lip
    add_box(h, Vec3::new(0.93, y0 + 0.89, -2.48), Vec3::new(1.83, y0 + 0.96, -0.37), MARBLE);
    add_box(h, Vec3::new(0.92, y0 + 0.89, -2.48), Vec3::new(0.94, y0 + 0.92, -0.37), CHAMPAGNE);
    // Sculpted chrome & obsidian espresso machine (z = -0.96..-0.54)
    set_mat(h, MAT_IN_WALL);
    add_box(h, Vec3::new(1.28, y0 + 0.96, -0.96), Vec3::new(1.74, y0 + 1.32, -0.54), CARBON);
    set_mat(h, MAT_IN_GLOSS);
    add_box(h, Vec3::new(1.24, y0 + 0.96, -0.94), Vec3::new(1.30, y0 + 1.28, -0.56), CHROME);
    add_box(h, Vec3::new(1.18, y0 + 1.12, -0.78), Vec3::new(1.28, y0 + 1.16, -0.72), CHAMPAGNE); // portafilter
    set_mat(h, MAT_EMIT);
    add_box(h, Vec3::new(1.23, y0 + 1.24, -0.84), Vec3::new(1.25, y0 + 1.28, -0.66), GLOW_EMERALD);
    // Two ceramic espresso mugs with gold rims
    for (mx, mz) in [(1.12f32, -1.16f32), (1.22, -1.32)] {
        set_mat(h, MAT_IN_GLOSS);
        add_cyl(h, Vec3::new(mx, y0 + 0.96, mz), Vec3::new(mx, y0 + 1.05, mz), 0.036, 0.040, 10, PEARL);
        add_ring(h, Vec3::new(mx, y0 + 1.051, mz), Vec3::new(0.0, 1.0, 0.0), 0.032, 0.041, 10, CHAMPAGNE);
    }
    // Backlit glass-front wine & specimen display cabinet on upper wall (z = -2.38..-1.38)
    set_mat(h, MAT_IN_WOOD);
    add_box(h, Vec3::new(1.48, y0 + 1.18, -2.38), Vec3::new(1.83, y0 + 1.84, -2.32), WALNUT);
    add_box(h, Vec3::new(1.48, y0 + 1.18, -1.44), Vec3::new(1.83, y0 + 1.84, -1.38), WALNUT);
    add_box(h, Vec3::new(1.48, y0 + 1.18, -2.38), Vec3::new(1.83, y0 + 1.24, -1.38), WALNUT);
    add_box(h, Vec3::new(1.48, y0 + 1.78, -2.38), Vec3::new(1.83, y0 + 1.84, -1.38), WALNUT);
    set_mat(h, MAT_EMIT);
    add_box(h, Vec3::new(1.52, y0 + 1.74, -2.30), Vec3::new(1.76, y0 + 1.78, -1.46), GLOW_WARM);
    // Decanters & bottles inside display cabinet
    let bottle_specs = [(-2.14f32, 0.30f32, GOLD), (-1.94, 0.36, LEAF_BRIGHT), (-1.74, 0.28, BURGUNDY), (-1.56, 0.34, CHAMPAGNE)];
    for (bz, bh, bc) in bottle_specs.iter() {
        set_mat(h, MAT_IN_GLOSS);
        add_cyl(h, Vec3::new(1.64, y0 + 1.24, *bz), Vec3::new(1.64, y0 + 1.24 + *bh * 0.65, *bz), 0.044, 0.044, 8, *bc);
        add_cyl(h, Vec3::new(1.64, y0 + 1.24 + *bh * 0.65, *bz), Vec3::new(1.64, y0 + 1.24 + *bh, *bz), 0.044, 0.018, 8, *bc);
    }
    // See-through glass cabinet front pane
    glass_double(
        g,
        Vec3::new(1.48, y0 + 1.24, -2.32),
        Vec3::new(1.48, y0 + 1.24, -1.44),
        Vec3::new(1.48, y0 + 1.78, -1.44),
        Vec3::new(1.48, y0 + 1.78, -2.32),
        Vec3::new(-1.0, 0.0, 0.0),
        GLASS_TINT,
    );
}

fn build_bulkhead_wall(h: &mut Batch, z: f32, hw: f32, y0: f32, y1: f32, door_hw: f32, door_top: f32, pocket_frame: bool) {
    let th = 0.14f32;
    set_mat(h, MAT_IN_WALL);
    add_box(h, Vec3::new(-hw, y0, z - th), Vec3::new(-door_hw, y1, z + th), CABIN_WALL);
    add_box(h, Vec3::new(door_hw, y0, z - th), Vec3::new(hw, y1, z + th), CABIN_WALL);
    add_box(h, Vec3::new(-door_hw, door_top, z - th), Vec3::new(door_hw, y1, z + th), CABIN_WALL);
    // Rich walnut architectural side inlays on bulkhead
    set_mat(h, MAT_IN_WOOD);
    for sx in [-1.0f32, 1.0] {
        let x0 = if sx < 0.0 { -hw + 0.08 } else { door_hw + 0.18 };
        let x1 = if sx < 0.0 { -door_hw - 0.18 } else { hw - 0.08 };
        if x1 > x0 + 0.08 {
            add_box(h, Vec3::new(x0, y0 + 0.16, z - th - 0.02), Vec3::new(x1, y1 - 0.16, z + th + 0.02), WALNUT);
        }
    }
    // Chamfered metallic & champagne doorframe
    set_mat(h, MAT_IN_GLOSS);
    add_box(h, Vec3::new(-door_hw - 0.08, y0, z - th - 0.04), Vec3::new(-door_hw, door_top, z + th + 0.04), CHROME_DARK);
    add_box(h, Vec3::new(door_hw, y0, z - th - 0.04), Vec3::new(door_hw + 0.08, door_top, z + th + 0.04), CHROME_DARK);
    add_box(h, Vec3::new(-door_hw - 0.08, door_top, z - th - 0.04), Vec3::new(door_hw + 0.08, door_top + 0.08, z + th + 0.04), CHAMPAGNE);
    // Threshold glowing cyan strip
    set_mat(h, MAT_EMIT);
    add_box(h, Vec3::new(-door_hw + 0.05, y0 + 0.005, z - 0.06), Vec3::new(door_hw - 0.05, y0 + 0.025, z + 0.06), GLOW_CYAN);
    if pocket_frame {
        // Illuminated door-control keypads on doorframe pillars
        for sx in [-1.0f32, 1.0] {
            set_mat(h, MAT_IN_WALL);
            add_box(h, Vec3::new(sx * (door_hw + 0.15) - 0.045, y0 + 1.10, z - th - 0.045), Vec3::new(sx * (door_hw + 0.15) + 0.045, y0 + 1.38, z + th + 0.045), CARBON);
            set_mat(h, MAT_EMIT);
            add_box(h, Vec3::new(sx * (door_hw + 0.15) - 0.025, y0 + 1.16, z - th - 0.055), Vec3::new(sx * (door_hw + 0.15) + 0.025, y0 + 1.32, z - th - 0.04), GLOW_AMBER);
            add_box(h, Vec3::new(sx * (door_hw + 0.15) - 0.025, y0 + 1.16, z + th + 0.04), Vec3::new(sx * (door_hw + 0.15) + 0.025, y0 + 1.32, z + th + 0.055), GLOW_AMBER);
        }
    }
}

fn build_interior_cockpit(h: &mut Batch, g: &mut Batch) {
    // Room 3: Forward Panoramic Bridge / Cockpit (z = -7.8 to -3.0)
    let y0 = DECK_Y;
    // Tapered interior deck floor
    set_mat(h, MAT_IN_WALL);
    quad_oriented(
        h,
        Vec3::new(-1.02, y0, -7.8),
        Vec3::new(1.02, y0, -7.8),
        Vec3::new(1.85, y0, -3.0),
        Vec3::new(-1.85, y0, -3.0),
        Vec3::new(0.0, 1.0, 0.0),
        CABIN_DECK,
    );
    // Plush navy bridge carpet runner with champagne-gold border inlay
    set_mat(h, MAT_IN_GLOSS);
    add_box(h, Vec3::new(-0.50, y0, -5.36), Vec3::new(0.50, y0 + 0.009, -3.04), CHAMPAGNE);
    set_mat(h, MAT_IN_WALL);
    add_box(h, Vec3::new(-0.45, y0, -5.32), Vec3::new(0.45, y0 + 0.015, -3.08), NAVY_PLUSH);
    set_mat(h, MAT_EMIT);
    for sx in [-0.55f32, 0.55] {
        add_box(h, Vec3::new(sx - 0.018, y0 + 0.005, -5.20), Vec3::new(sx + 0.018, y0 + 0.024, -3.08), GLOW_CYAN);
    }

    // Solid interior cockpit lower tub walls + walnut/champagne inner sill coaming rails
    for sx in [-1.0f32, 1.0] {
        let in_n = Vec3::new(-sx, 0.12, 0.0);
        set_mat(h, MAT_IN_WALL);
        quad_oriented(
            h,
            Vec3::new(sx * 1.02, y0, -7.80),
            Vec3::new(sx * 1.85, y0, -3.00),
            Vec3::new(sx * 2.18, 2.00, -3.00),
            Vec3::new(sx * 1.74, 2.18, -7.80),
            in_n,
            CABIN_SLATE,
        );
        // Walnut & champagne sill rail along cockpit window edge
        set_mat(h, MAT_IN_WOOD);
        add_strut(h, Vec3::new(sx * 1.70, 2.14, -7.70), Vec3::new(sx * 2.10, 1.96, -3.05), 0.055, 0.045, WALNUT);
        set_mat(h, MAT_IN_GLOSS);
        add_strut(h, Vec3::new(sx * 1.66, 2.16, -7.70), Vec3::new(sx * 2.06, 1.98, -3.05), 0.02, 0.02, CHAMPAGNE);
    }
    set_mat(h, MAT_IN_WALL);
    quad_oriented(
        h,
        Vec3::new(-1.02, y0, -7.80),
        Vec3::new(1.02, y0, -7.80),
        Vec3::new(1.74, 2.18, -7.80),
        Vec3::new(-1.74, 2.18, -7.80),
        Vec3::new(0.0, 0.0, 1.0),
        CARBON,
    );

    // Wrap-around luxury flight dashboard console (z = -7.65 to -6.70)
    set_mat(h, MAT_IN_WALL);
    add_box(h, Vec3::new(-1.02, y0, -7.68), Vec3::new(1.02, y0 + 0.86, -6.72), CARBON);
    set_mat(h, MAT_IN_WOOD);
    add_box(h, Vec3::new(-1.06, y0 + 0.84, -7.68), Vec3::new(1.06, y0 + 0.90, -6.68), WALNUT);
    set_mat(h, MAT_IN_GLOSS);
    add_box(h, Vec3::new(-1.12, y0 + 0.90, -7.70), Vec3::new(1.12, y0 + 0.96, -6.67), CARBON_MID);
    add_box(h, Vec3::new(-1.10, y0 + 0.955, -6.70), Vec3::new(1.10, y0 + 0.975, -6.66), CHAMPAGNE);
    // Footwell chrome rudder pedals
    for sx in [-0.18f32, 0.18] {
        set_mat(h, MAT_IN_GLOSS);
        add_box(h, Vec3::new(sx - 0.07, y0 + 0.08, -6.70), Vec3::new(sx + 0.07, y0 + 0.22, -6.66), CHROME);
    }

    // Side console wings with multi-color backlit switch banks
    for sx in [-1.0f32, 1.0] {
        let m = Mat4::translation(Vec3::new(sx * 1.18, y0, -6.28)).mul(&Mat4::rotation_y(sx * 0.42));
        set_mat(h, MAT_IN_WALL);
        add_box_xform(h, Vec3::new(-0.28, 0.0, -0.58), Vec3::new(0.28, 0.72, 0.58), &m, CARBON_MID);
        set_mat(h, MAT_IN_WOOD);
        add_box_xform(h, Vec3::new(-0.26, 0.68, -0.56), Vec3::new(0.26, 0.73, 0.56), &m, WALNUT);
        // Backlit tactical switch rows
        for r in 0..3 {
            for c in 0..4 {
                let sw_c = match (r + c) % 4 { 0 => GLOW_CYAN, 1 => GLOW_AMBER, 2 => GLOW_EMERALD, _ => GLOW_RED };
                set_mat(h, MAT_EMIT);
                let xk = -0.15 + (c as f32) * 0.10;
                let zk = -0.34 + (r as f32) * 0.26;
                add_box_xform(h, Vec3::new(xk - 0.03, 0.73, zk - 0.045), Vec3::new(xk + 0.03, 0.752, zk + 0.045), &m, sw_c);
            }
        }
    }

    // 3 rich multi-element glowing MFDs (port=bars, center=attitude horizon, starboard=orbital nav)
    let mfd_xs = [-0.66f32, 0.0, 0.66];
    let mfd_modes = [1u32, 0, 2];
    for i in 0..3 {
        let tilt = Mat4::translation(Vec3::new(mfd_xs[i], y0 + 0.79, -6.66)).mul(&Mat4::rotation_x(-0.26));
        add_screen_ui(h, &tilt, 0.24, 0.145, mfd_modes[i]);
    }
    // Small glareshield warning indicator pips
    let pips = [(-0.34f32, GLOW_EMERALD), (-0.26, GLOW_CYAN), (0.26, GLOW_AMBER), (0.34, GLOW_RED)];
    for (px, pc) in pips.iter() {
        set_mat(h, MAT_EMIT);
        add_box(h, Vec3::new(*px - 0.02, y0 + 0.962, -6.71), Vec3::new(*px + 0.02, y0 + 0.985, -6.68), *pc);
    }

    // Glass HUD combiner plate angled above center MFD
    glass_double(
        g,
        Vec3::new(-0.24, y0 + 0.98, -6.92),
        Vec3::new(0.24, y0 + 0.98, -6.92),
        Vec3::new(0.22, y0 + 1.24, -6.82),
        Vec3::new(-0.22, y0 + 1.24, -6.82),
        Vec3::new(0.0, 0.35, 0.94),
        GLASS_TINT,
    );
    set_mat(h, MAT_EMIT);
    add_strut(h, Vec3::new(-0.24, y0 + 0.98, -6.91), Vec3::new(0.24, y0 + 0.98, -6.91), 0.012, 0.012, GLOW_CYAN);
    add_strut(h, Vec3::new(-0.22, y0 + 1.24, -6.81), Vec3::new(0.22, y0 + 1.24, -6.81), 0.012, 0.012, GLOW_CYAN);

    // Overhead cockpit breaker/switch console tucked tightly under mid-canopy arch (slim silhouette, clear gas-giant view!)
    set_mat(h, MAT_IN_WALL);
    add_box(h, Vec3::new(-0.56, 3.22, -5.50), Vec3::new(0.56, 3.34, -5.24), CARBON);
    set_mat(h, MAT_IN_GLOSS);
    add_box(h, Vec3::new(-0.58, 3.21, -5.52), Vec3::new(0.58, 3.235, -5.22), CHAMPAGNE);
    for i in 0..7 {
        let bx = -0.42 + (i as f32) * 0.14;
        let bc = match i % 3 { 0 => GLOW_AMBER, 1 => GLOW_CYAN, _ => GLOW_EMERALD };
        set_mat(h, MAT_EMIT);
        add_box(h, Vec3::new(bx - 0.025, 3.204, -5.42), Vec3::new(bx + 0.025, 3.22, -5.32), bc);
    }

    // Central Executive Pilot Chair (pedestal at x = 0.0, z = -5.75)
    build_pilot_chair(h, Vec3::new(0.0, y0, -5.75), 0.0, true);
    // Two Executive Co-Pilot Jump Seats angled inward (x = +-1.12, z = -4.25)
    build_pilot_chair(h, Vec3::new(-1.12, y0, -4.25), -0.35, false);
    build_pilot_chair(h, Vec3::new(1.12, y0, -4.25), 0.35, false);
}

fn build_pilot_chair(h: &mut Batch, base: Vec3, yaw: f32, has_hotas: bool) {
    let m = Mat4::translation(base).mul(&Mat4::rotation_y(yaw));
    // Sculpted chrome pedestal with champagne ring base
    set_mat(h, MAT_IN_GLOSS);
    add_box_xform(h, Vec3::new(-0.22, 0.0, -0.22), Vec3::new(0.22, 0.07, 0.22), &m, CHAMPAGNE);
    add_box_xform(h, Vec3::new(-0.18, 0.07, -0.18), Vec3::new(0.18, 0.11, 0.18), &m, CHROME_DARK);
    add_box_xform(h, Vec3::new(-0.075, 0.11, -0.075), Vec3::new(0.075, 0.42, 0.075), &m, CHROME);
    // Two-tone executive seat: charcoal bolsters + quilted cream leather center cushion & backrest inlay
    set_mat(h, MAT_IN_WALL);
    add_box_xform(h, Vec3::new(-0.30, 0.42, -0.27), Vec3::new(0.30, 0.54, 0.27), &m, UPHOLSTERY);
    add_box_xform(h, Vec3::new(-0.20, 0.51, -0.24), Vec3::new(0.20, 0.56, 0.18), &m, CREAM_LEATHER);
    add_box_xform(h, Vec3::new(-0.28, 0.54, 0.16), Vec3::new(0.28, 1.24, 0.28), &m, UPHOLSTERY);
    add_box_xform(h, Vec3::new(-0.19, 0.60, 0.135), Vec3::new(0.19, 1.12, 0.175), &m, CREAM_LEATHER);
    // Brushed champagne shoulder collar & winged side trim
    set_mat(h, MAT_IN_GLOSS);
    add_box_xform(h, Vec3::new(-0.30, 1.12, 0.13), Vec3::new(0.30, 1.26, 0.30), &m, CHAMPAGNE);
    add_box_xform(h, Vec3::new(-0.36, 0.62, -0.20), Vec3::new(-0.27, 0.70, 0.22), &m, CHROME_DARK);
    add_box_xform(h, Vec3::new(0.27, 0.62, -0.20), Vec3::new(0.36, 0.70, 0.22), &m, CHROME_DARK);
    add_box_xform(h, Vec3::new(-0.365, 0.695, -0.18), Vec3::new(-0.275, 0.715, 0.18), &m, CHAMPAGNE);
    add_box_xform(h, Vec3::new(0.275, 0.695, -0.18), Vec3::new(0.365, 0.715, 0.18), &m, CHAMPAGNE);
    if has_hotas {
        // Detailed left dual-lever throttle & right flight stick + wrist telemetry glow
        set_mat(h, MAT_ENAMEL);
        add_box_xform(h, Vec3::new(-0.35, 0.71, -0.22), Vec3::new(-0.27, 0.78, -0.06), &m, CARBON);
        add_box_xform(h, Vec3::new(-0.34, 0.78, -0.19), Vec3::new(-0.28, 0.86, -0.13), &m, CHROME_DARK);
        add_box_xform(h, Vec3::new(0.28, 0.71, -0.20), Vec3::new(0.33, 0.91, -0.14), &m, CARBON);
        set_mat(h, MAT_EMIT);
        add_box_xform(h, Vec3::new(0.285, 0.89, -0.19), Vec3::new(0.325, 0.925, -0.15), &m, GLOW_CYAN);
        add_box_xform(h, Vec3::new(-0.35, 0.77, -0.10), Vec3::new(-0.27, 0.79, -0.04), &m, GLOW_AMBER);
    }
}

// Dynamic animated solid parts ----------------------------------------------------------------------------------------

pub fn build_dynamic(state: &AnimState, out: &mut Batch) {
    out.positions.clear();
    out.indices.clear();
    out.colors.clear();
    out.normals.clear();
    out.mats.clear();
    out.grains.clear();
    out.smooth_colors.clear();
    out.smooth_normals.clear();
    out.corner_colors.clear();

    build_landing_gear(state.gear, out);
    build_ramp(state.ramp, out);
    build_bulkhead_door(state.door, out);
}

fn build_landing_gear(gear: f32, b: &mut Batch) {
    let g = gear.max(0.0).min(1.0);
    if g <= 0.02 {
        return;
    }
    // Three struts: nose (0.0, -6.8), main port (-2.85, +2.85), main starboard (+2.85, +2.85)
    let legs = [
        (Vec3::new(0.0, 0.98, -6.85), 0.36f32, 0.28f32),
        (Vec3::new(-2.75, 1.05, 2.85), 0.44, 0.36),
        (Vec3::new(2.75, 1.05, 2.85), 0.44, 0.36),
    ];
    for (mount, pw, pd) in legs.iter() {
        let foot_y = mount.y * (1.0 - g);
        let pad_top = foot_y + 0.14;
        let pad_base = Vec3::new(mount.x, foot_y, mount.z);
        // Upper dark housing collar
        set_mat(b, MAT_ENAMEL);
        add_cyl(b, *mount, Vec3::new(mount.x, mount.y - (mount.y - pad_top) * 0.45, mount.z), 0.12, 0.10, 10, CARBON);
        // Telescoping polished chrome oleo piston
        set_mat(b, MAT_CARPAINT);
        add_cyl(b, Vec3::new(mount.x, mount.y - (mount.y - pad_top) * 0.40, mount.z), Vec3::new(mount.x, pad_top, mount.z), 0.075, 0.065, 10, CHROME);
        // Folding drag brace
        add_strut(b, *mount + Vec3::new(0.0, 0.02, 0.58 * g), Vec3::new(mount.x, pad_top + 0.24 * g, mount.z), 0.04, 0.04, CHROME_DARK);
        // Articulated dark titanium landing pad (flush with y = 0.0 when g = 1.0)
        set_mat(b, MAT_ENAMEL);
        add_box(b, pad_base + Vec3::new(-*pw, 0.0, -*pd), pad_base + Vec3::new(*pw, 0.11, *pd), CARBON);
        set_mat(b, MAT_CARPAINT);
        add_box(b, pad_base + Vec3::new(-*pw * 0.72, 0.11, -*pd * 0.72), pad_base + Vec3::new(*pw * 0.72, 0.17, *pd * 0.72), CHROME_DARK);
    }
}

fn build_ramp(ramp: f32, b: &mut Batch) {
    let r = ramp.max(0.0).min(1.0);
    // Telescoping hydraulic boarding ramp:
    //   r = 0.0 -> vertical sealed flush INSIDE the 2.20 m hatch (y = 1.15..3.35, zero roof poke-through!)
    //   r = 1.0 -> rotated down and telescoped out to 3.42 m flush with ground at (z = 9.62, y = 0.0).
    let run = RAMP_Z1 - RAMP_Z0;
    let full_len = (run * run + DECK_Y * DECK_Y).sqrt();
    let sealed_len = 2.18f32;
    let ramp_len = sealed_len + (full_len - sealed_len) * r;
    let open_ang = (DECK_Y / run).atan();
    let ang = -PI * 0.5 + (PI * 0.5 + open_ang) * r;
    let hinge = Vec3::new(0.0, DECK_Y, RAMP_Z0);
    let m = Mat4::translation(hinge).mul(&Mat4::rotation_x(ang));

    // Main ramp slab (local Z goes 0..ramp_len, X is -1.18..+1.18, thickness 0.12)
    set_mat(b, MAT_CARPAINT);
    add_box_xform(b, Vec3::new(-1.18, -0.11, 0.0), Vec3::new(1.18, 0.0, ramp_len), &m, CHROME_DARK);
    set_mat(b, MAT_IN_WALL);
    add_box_xform(b, Vec3::new(-1.10, -0.01, 0.02), Vec3::new(1.10, 0.02, ramp_len - 0.04), &m, CABIN_DECK);
    // Anti-slip metallic deck tread ribs
    set_mat(b, MAT_IN_GLOSS);
    let ribs = 6 + (2.0 * r) as usize;
    for k in 1..ribs {
        let zk = ramp_len * (k as f32) / (ribs as f32);
        add_box_xform(b, Vec3::new(-0.96, 0.02, zk - 0.03), Vec3::new(0.96, 0.045, zk + 0.03), &m, CABIN_RAIL);
    }
    // Glowing cyan boarding edge rails
    set_mat(b, MAT_EMIT);
    for sx in [-1.06f32, 1.06] {
        add_box_xform(b, Vec3::new(sx - 0.03, 0.02, 0.08), Vec3::new(sx + 0.03, 0.06, ramp_len - 0.08), &m, GLOW_CYAN);
    }
    // Solar gold exterior chevron trim visible when ramp is sealed flush
    set_mat(b, MAT_CARPAINT);
    add_box_xform(b, Vec3::new(-0.92, -0.125, 0.55), Vec3::new(0.92, -0.11, 0.90), &m, GOLD);
    add_box_xform(b, Vec3::new(-0.62, -0.125, 1.25), Vec3::new(0.62, -0.11, 1.50), &m, CHROME);

    // Hydraulic actuator rams cleanly anchored to hatch frame pillars & outer ramp rails
    if r > 0.18 {
        for sx in [-1.14f32, 1.14] {
            let p_top = Vec3::new(sx, 2.72, RAMP_Z0 - 0.02);
            let p_tip = m.transform_point(Vec3::new(sx, 0.02, ramp_len * 0.44));
            set_mat(b, MAT_CARPAINT);
            add_cyl(b, p_top, p_top.lerp(p_tip, 0.55), 0.042, 0.042, 8, CARBON);
            add_cyl(b, p_top.lerp(p_tip, 0.50), p_tip, 0.026, 0.026, 8, CHROME);
        }
    }
}

fn build_bulkhead_door(door: f32, b: &mut Batch) {
    let d = door.max(0.0).min(1.0);
    let slide = d * 0.90;
    let y0 = DECK_Y + 0.01;
    let y1 = 3.29;
    let z = 2.20;
    for sx in [-1.0f32, 1.0] {
        let inner_x = sx * slide;
        let outer_x = sx * (0.99 + slide * 0.04); // tucks into wall pocket
        let lo_x = inner_x.min(outer_x);
        let hi_x = inner_x.max(outer_x);
        set_mat(b, MAT_IN_GLOSS);
        add_box(b, Vec3::new(lo_x, y0, z - 0.045), Vec3::new(hi_x, y1, z + 0.045), CABIN_UPPER);
        // Walnut center inlay panel framed with champagne-gold vertical reveals
        set_mat(b, MAT_IN_WOOD);
        add_box(b, Vec3::new(lo_x + 0.08, y0 + 0.28, z - 0.054), Vec3::new(hi_x - 0.08, y1 - 0.34, z + 0.054), WALNUT);
        set_mat(b, MAT_IN_GLOSS);
        add_box(b, Vec3::new(lo_x + 0.06, y0 + 0.24, z - 0.058), Vec3::new(hi_x - 0.06, y0 + 0.28, z + 0.058), CHAMPAGNE);
        add_box(b, Vec3::new(lo_x + 0.06, y1 - 0.34, z - 0.058), Vec3::new(hi_x - 0.06, y1 - 0.30, z + 0.058), CHAMPAGNE);
        // Glowing cyan/emerald lock indicator strip on inner edge
        set_mat(b, MAT_EMIT);
        let col = if d > 0.65 { GLOW_EMERALD } else { GLOW_CYAN };
        let ex = if sx < 0.0 { hi_x - 0.05 } else { lo_x + 0.01 };
        add_box(b, Vec3::new(ex, y0 + 0.25, z - 0.06), Vec3::new(ex + 0.04, y1 - 0.25, z + 0.06), col);
    }
}

// Translucent blended dynamic meshes (plasma plumes, VTOL jets, rotating holo-table miniature planet system) --------

pub fn build_blended(state: &AnimState, out: &mut Batch) {
    out.positions.clear();
    out.indices.clear();
    out.colors.clear();
    out.normals.clear();
    out.mats.clear();
    out.grains.clear();
    out.smooth_colors.clear();
    out.smooth_normals.clear();
    out.corner_colors.clear();

    set_mat(out, MAT_EMIT);
    let t = state.time;

    // 1. Twin aft ion engine plasma plumes (tight glowing core at idle, layered diamond jet in flight!)
    if state.flame > 0.03 {
        let f = state.flame.min(2.6);
        for sx in [-1.0f32, 1.0] {
            let flicker = 0.90 + 0.10 * sin(t * 53.0 + sx * 1.9) * sin(t * 31.0);
            let len = if f < 0.35 { (0.45 + 1.4 * f) * flicker } else { (0.9 + 3.2 * f) * flicker };
            let r_core = if f < 0.35 { 0.36 } else { 0.46 };
            let noz = Vec3::new(sx * 3.15, 1.92, 8.70);
            add_cyl(out, noz, noz + Vec3::new(0.0, 0.0, len * 0.35), r_core, r_core * 0.62, 12, GLOW_CORE);
            add_cyl(out, noz + Vec3::new(0.0, 0.0, len * 0.25), noz + Vec3::new(0.0, 0.0, len), r_core * 0.68, 0.03, 12, GLOW_CYAN);
            if f > 0.8 {
                // Mach shock diamond inside afterburner plume
                add_cyl(out, noz + Vec3::new(0.0, 0.0, len * 0.38), noz + Vec3::new(0.0, 0.0, len * 0.62), 0.16, 0.04, 10, GLOW_CORE);
            }
        }
    }

    // 2. Four belly VTOL hover thruster cones
    if state.vtol_flame > 0.03 {
        let vf = state.vtol_flame.min(1.5);
        let pods = [
            Vec3::new(-1.85, 0.98, -4.40),
            Vec3::new(1.85, 0.98, -4.40),
            Vec3::new(-3.25, 1.05, 3.05),
            Vec3::new(3.25, 1.05, 3.05),
        ];
        for (i, p) in pods.iter().enumerate() {
            let fl = 0.85 + 0.15 * sin(t * 47.0 + i as f32);
            let len = (0.75 + 1.45 * vf) * fl;
            add_cyl(out, *p, *p + Vec3::new(0.0, -len, 0.0), 0.26, 0.05, 10, GLOW_CYAN);
        }
    }

    // 3. Rotating holographic miniature Tiny Planet + ringed Gas Giant + Second Moon + projector cone!
    let emitter = Vec3::new(-1.20, DECK_Y + 0.85, -0.40);
    let holo = Vec3::new(-1.20, DECK_Y + 1.26 + 0.025 * sin(t * 2.2), -0.40);
    // Delicate translucent cyan projector cone rising from emitter disc
    add_cyl(out, emitter, holo + Vec3::new(0.0, -0.08, 0.0), 0.12, 0.24, 16, GLOW_CYAN);
    // Central Tiny Planet + equatorial grid ring
    add_holo_sphere(out, holo, 0.145, 10, 14, GLOW_CYAN);
    add_ring(out, holo, Vec3::new(0.08, 1.0, 0.04), 0.19, 0.205, 22, GLOW_CORE);
    // Outer orbital path ring
    add_ring(out, holo, Vec3::new(0.08, 1.0, 0.04), 0.32, 0.338, 26, GLOW_CORE);
    // Orbiting miniature ringed Gas Giant
    let ang = t * 0.55;
    let giant = holo + Vec3::new(cos(ang) * 0.33, 0.04 * sin(ang), sin(ang) * 0.33);
    add_holo_sphere(out, giant, 0.070, 7, 10, GLOW_EMERALD);
    add_ring(out, giant, Vec3::new(0.28, 0.92, 0.22), 0.092, 0.134, 16, GLOW_AMBER);
    // Orbiting Second Moon around the Gas Giant
    let m_ang = t * 1.85;
    let moon = giant + Vec3::new(cos(m_ang) * 0.13, 0.025 * sin(m_ang * 1.3), sin(m_ang) * 0.13);
    add_holo_sphere(out, moon, 0.026, 5, 7, GLOW_CORE);
}

fn add_holo_sphere(b: &mut Batch, center: Vec3, radius: f32, stacks: usize, slices: usize, c: Color) {
    for i in 0..stacks {
        let p0 = (i as f32) * PI / (stacks as f32) - PI * 0.5;
        let p1 = ((i + 1) as f32) * PI / (stacks as f32) - PI * 0.5;
        let (y0, r0) = (sin(p0) * radius, cos(p0) * radius);
        let (y1, r1) = (sin(p1) * radius, cos(p1) * radius);
        for k in 0..slices {
            let a0 = (k as f32) * TWO_PI / (slices as f32);
            let a1 = ((k + 1) as f32) * TWO_PI / (slices as f32);
            let v00 = center + Vec3::new(cos(a0) * r0, y0, sin(a0) * r0);
            let v01 = center + Vec3::new(cos(a1) * r0, y0, sin(a1) * r0);
            let v11 = center + Vec3::new(cos(a1) * r1, y1, sin(a1) * r1);
            let v10 = center + Vec3::new(cos(a0) * r1, y1, sin(a0) * r1);
            let out = ((v00 + v01 + v11 + v10) * 0.25) - center;
            quad_oriented(b, v00, v01, v11, v10, out, c);
        }
    }
}

// Dynamic light anchors (ship-local metres) ---------------------------------------------------------------------------

pub fn ship_lights(state: &AnimState) -> Vec<ShipLight> {
    let mut lights = Vec::with_capacity(9);
    // 3 warm interior cabin ceiling lights (w < -1.5 illuminates MAT_INDOOR rooms and player inside!)
    lights.push(ShipLight { pos: Vec3::new(0.0, 3.18, 4.30), w: -2.90 });  // Cargo Bay
    lights.push(ShipLight { pos: Vec3::new(0.0, 3.25, -0.35), w: -3.05 }); // Hab Lounge
    lights.push(ShipLight { pos: Vec3::new(0.0, 3.05, -5.25), w: -2.85 }); // Cockpit
    // Cyan holo-table + cockpit accent glow
    lights.push(ShipLight { pos: Vec3::new(-1.20, 2.30, -0.40), w: 4.35 });
    // Twin aft ion engine cyan spill lights
    let eng_w = 4.0 + (0.32 + 0.52 * state.flame.min(2.0)).min(1.42);
    lights.push(ShipLight { pos: Vec3::new(-3.15, 1.92, 9.55), w: eng_w });
    lights.push(ShipLight { pos: Vec3::new(3.15, 1.92, 9.55), w: eng_w });
    // Rear ramp touchdown floodlight when ramp is open
    if state.ramp > 0.3 {
        lights.push(ShipLight { pos: Vec3::new(0.0, 2.40, 7.60), w: -2.80 });
    }
    // Wingtip nav lights (red port, cyan-green starboard)
    lights.push(ShipLight { pos: Vec3::new(-8.20, 3.05, 4.80), w: 2.55 });
    lights.push(ShipLight { pos: Vec3::new(8.20, 3.05, 4.80), w: 4.45 });
    lights
}
