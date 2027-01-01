// Pictures of the ship without a graphics card, and the checks of its model (tools/vela.sh builds and starts it).
//   vela-look picture OUT.ppm VIEW [W H]   VIEW: front rear side top under lounge aft cockpit seat cargo gear nose, or "ex,ey,ez,tx,ty,tz,fov"
//             [clay]  all of one grey          [state NAME]  flying, parked (default), uneven, open
//   vela-look check                        what would flicker, what is turned inside out, what is not a number, how many triangles
//   vela-look links                        the legs, ramp and doors over all their travel: pins in place, feet on the ground, nothing through the skin

use fang::math::{tan, Quat, Vec3};
use std::collections::HashMap;
use vela::kit::{self, v3, Corner};
use vela::{gear, State};

// A material's colour (sRGB), for these pictures only; the game's shader has its own table (SPEC.md 15).
const COLORS: [u32; 42] = [
    0xFF00FF, 0xE8E4D9, 0x34383B, 0x303438, 0x121518, 0x222426, 0x656967, 0x928A7D, 0x353F43, 0xB65325, 0xDDE4E1, 0xB9B6AC, 0xDED6C5, 0xB8AFA0, 0xD2C5AE, 0x998D7D, 0xBC966C, 0x886545, 0xCABDA5, 0xDDD1B9, 0xA36E53,
    0x424344, 0x77736A, 0xD5CCB7, 0x47392B, 0x556442, 0x818461, 0x171B1B, 0xB5A68D, 0xB38A62, 0x403C37, 0x494642, 0x514E47, 0x8C887E, 0xFFE2B0, 0xFF3020, 0x30FF60, 0xFFFFFF, 0x2A3A3C, 0x2A3A3C, 0x2A3A3C, 0xBC966C,
];

struct Tri {
    c: [Corner; 3],
    glass: bool,
    part: usize,
}

fn state(name: &str) -> State {
    let mut s = State::parked();
    match name {
        "flying" => {
            s.legs = 0.0;
            s.ground = [-0.35; 3];
        }
        "folding" => {
            s.legs = 0.5;
            s.ground = [-0.35; 3];
        }
        "uneven" => {
            s.ground = [0.35, -0.45, 0.20];
            s.lies = [v3(0.10, 1.0, 0.18).normalized(), v3(0.22, 1.0, 0.05).normalized(), v3(-0.15, 1.0, -0.2).normalized()];
            s.ramp = 1.0;
            s.ramp_ground = -0.30;
            s.door = 1.0;
        }
        "open" => {
            s.ramp = 1.0;
            s.door = 1.0;
        }
        _ => {}
    }
    s
}

fn triangles(s: &State) -> Vec<Tri> {
    let mut out = Vec::new();
    for (k, p) in vela::parts().iter().enumerate() {
        let pose = gear::pose(p.joint, s);
        if !pose.seen {
            continue;
        }
        for (m, glass) in [(&p.solid, false), (&p.glass, true)] {
            for t in m.i.chunks_exact(3) {
                let c = |i: usize| {
                    let c = m.v[t[i] as usize];
                    Corner { p: pose.at + pose.turned.rotate(c.p), n: pose.turned.rotate(c.n), ..c }
                };
                out.push(Tri { c: [c(0), c(1), c(2)], glass: glass, part: k });
            }
        }
    }
    out
}

fn linear(c: f32) -> f32 {
    c.powf(2.2)
}

fn picture(all: &[Tri], view: &str, w: usize, h: usize, clay: bool) -> Vec<u8> {
    let list: Vec<f32> = match view {
        "front" => vec![15.8, 5.6, -19.0, 0.0, 2.35, -0.45, 32.0],
        "rear" => vec![-14.5, 5.1, 18.2, 0.0, 2.3, 1.5, 34.0],
        "side" => vec![40.0, 2.6, -0.5, 0.0, 2.6, -0.5, 17.0],
        "top" => vec![0.0, 46.0, -0.49, 0.0, 2.0, -0.5, 26.0],
        "under" => vec![7.0, -3.5, -9.0, 0.0, 1.0, -1.0, 50.0],
        "lounge" => vec![0.0, 2.75, 2.02, 0.0, 2.35, -4.9, 58.0],
        "aft" => vec![0.0, 2.75, -2.7, 0.0, 2.2, 3.0, 62.0],
        "cockpit" => vec![0.0, 2.77, -3.13, 0.0, 2.12, -6.7, 56.0],
        "seat" => vec![0.0, 2.38, -5.91, 0.0, 2.24, -10.0, 65.0],
        "cargo" => vec![0.0, 2.75, 6.2, 0.0, 2.2, 2.0, 66.0],
        "gear" => vec![6.2, 0.9, 5.6, 2.0, 0.75, 2.9, 32.0],
        "nose" => vec![2.6, 0.9, -9.6, 0.0, 0.75, -6.9, 36.0],
        other => other.split(',').map(|s| s.parse().expect("VIEW: a name or seven numbers")).collect(),
    };
    let (eye, to) = (v3(list[0], list[1], list[2]), v3(list[3], list[4], list[5]));
    let f = (to - eye).normalized();
    let r = f.cross(v3(0.0, 1.0, 0.0)).normalized();
    let u = r.cross(f);
    let half = tan(list[6] * 0.5 * 0.0174533);
    const S: usize = 2; // dots a side for one of the picture's
    let (sw, sh) = (w * S, h * S);
    let indoors = eye.x.abs() < 2.2 && eye.y > 1.1 && eye.y < 3.6 && eye.z > -7.5 && eye.z < 6.3;
    let sun = if indoors { v3(0.35, 0.85, 0.30).normalized() } else { v3(0.50, 0.72, -0.48).normalized() };
    let sky = [0.72f32, 0.80, 0.90];
    let mut col = vec![sky; sw * sh];
    let mut deep = vec![f32::MAX; sw * sh];
    for pass in [false, true] {
        for t in all.iter().filter(|t| t.glass == pass) {
            // into the eye's frame, cut at the near plane
            let e = |c: &Corner| {
                let d = c.p - eye;
                (v3(d.dot(r), d.dot(u), d.dot(f)), *c)
            };
            let near = 0.03;
            let v = [e(&t.c[0]), e(&t.c[1]), e(&t.c[2])];
            let mut poly: Vec<(Vec3, Corner)> = Vec::new();
            for k in 0..3 {
                let (a, b) = (v[k], v[(k + 1) % 3]);
                if a.0.z > near {
                    poly.push(a);
                }
                if (a.0.z > near) != (b.0.z > near) {
                    let g = (near - a.0.z) / (b.0.z - a.0.z);
                    poly.push((a.0.lerp(b.0, g), Corner { p: a.1.p.lerp(b.1.p, g), n: a.1.n.lerp(b.1.n, g), ..a.1 }));
                }
            }
            for k in 2..poly.len() {
                let q = [poly[0], poly[k - 1], poly[k]];
                let s = |p: Vec3| ((p.x / (p.z * half) * sh as f32 * 0.5 + sw as f32 * 0.5), (sh as f32 * 0.5 - p.y / (p.z * half) * sh as f32 * 0.5), 1.0 / p.z);
                let (a, b, c) = (s(q[0].0), s(q[1].0), s(q[2].0));
                let area = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
                if area.abs() < 1.0e-6 {
                    continue;
                }
                let back = area > 0.0; // (y runs down)
                let (x0, x1) = (a.0.min(b.0).min(c.0).max(0.0) as usize, (a.0.max(b.0).max(c.0).max(0.0) as usize + 1).min(sw));
                let (y0, y1) = (a.1.min(b.1).min(c.1).max(0.0) as usize, (a.1.max(b.1).max(c.1).max(0.0) as usize + 1).min(sh));
                for y in y0..y1 {
                    for x in x0..x1 {
                        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                        let wb = ((px - a.0) * (c.1 - a.1) - (py - a.1) * (c.0 - a.0)) / area;
                        let wc = ((b.0 - a.0) * (py - a.1) - (b.1 - a.1) * (px - a.0)) / area;
                        let wa = 1.0 - wb - wc;
                        if wa < 0.0 || wb < 0.0 || wc < 0.0 {
                            continue;
                        }
                        let iz = wa * a.2 + wb * b.2 + wc * c.2;
                        let z = 1.0 / iz;
                        let at = y * sw + x;
                        if z >= deep[at] {
                            continue;
                        }
                        let m = |i: f32, j: f32, k: f32| (i * wa * a.2 + j * wb * b.2 + k * wc * c.2) * z;
                        let (n0, n1, n2) = (q[0].1.n, q[1].1.n, q[2].1.n);
                        let n = v3(m(n0.x, n1.x, n2.x), m(n0.y, n1.y, n2.y), m(n0.z, n1.z, n2.z)).normalized();
                        let d = (f + r * ((px - sw as f32 * 0.5) / (sh as f32 * 0.5) * half) + u * ((sh as f32 * 0.5 - py) / (sh as f32 * 0.5) * half)).normalized();
                        let mat = q[0].1.mat as usize;
                        let hex = if clay { 0xB8B8B8 } else { COLORS[mat.min(41)] };
                        let base = [linear((hex >> 16 & 255) as f32 / 255.0), linear((hex >> 8 & 255) as f32 / 255.0), linear((hex & 255) as f32 / 255.0)];
                        let tint = m(q[0].1.tint, q[1].1.tint, q[2].1.tint);
                        let lit = n.dot(sun).max(0.0);
                        let up = 0.5 + 0.5 * n.y;
                        let mirror = d - n * (2.0 * d.dot(n));
                        let edge = 0.04 + 0.96 * (1.0 - n.dot(d).abs()).max(0.0).powi(5);
                        let gloss = (mirror.y * 0.5 + 0.5).max(0.0) * edge * 0.55 + mirror.dot(sun).max(0.0).powi(60) * 0.5;
                        let mut out = [0.0f32; 3];
                        for i in 0..3 {
                            out[i] = base[i] * tint * (lit * if indoors { 0.45 } else { 0.95 } + 0.16 + 0.34 * up) + gloss * if (18..=20).contains(&mat) || mat == 14 { 0.1 } else { 1.0 };
                            if (34..=37).contains(&mat) {
                                out[i] = base[i] * 1.6;
                            }
                        }
                        if back && !pass {
                            out = [0.9, 0.0, 0.9]; // the inside of a solid: a hole, or triangles that go round the wrong way
                        }
                        if pass {
                            for i in 0..3 {
                                col[at][i] = col[at][i] * 0.62 + out[i] * 0.38;
                            }
                        } else {
                            deep[at] = z;
                            col[at] = out;
                        }
                    }
                }
            }
        }
    }
    let mut out = format!("P6\n{} {}\n255\n", w, h).into_bytes();
    for y in 0..h {
        for x in 0..w {
            for i in 0..3 {
                let mut s = 0.0;
                for k in 0..S * S {
                    s += col[(y * S + k / S) * sw + x * S + k % S][i].min(1.0).max(0.0);
                }
                out.push(((s / (S * S) as f32).powf(1.0 / 2.2) * 255.0 + 0.5) as u8);
            }
        }
    }
    out
}

// Two triangles that lie in one plane (within 2.5 mm), look the same way, overlap and look different: they would flicker.
fn flickers(all: &[Tri]) -> Vec<(String, f32)> {
    let flat: Vec<(Vec3, f32)> = all.iter().map(|t| {
        let n = (t.c[1].p - t.c[0].p).cross(t.c[2].p - t.c[0].p);
        (n.normalized(), n.length() * 0.5)
    }).collect();
    let cell = 0.25f32;
    let mut grid: HashMap<(i32, i32, i32), Vec<u32>> = HashMap::new();
    for (k, t) in all.iter().enumerate() {
        if flat[k].1 < 1.0e-6 {
            continue;
        }
        let p = [t.c[0].p, t.c[1].p, t.c[2].p];
        let lo = |f: fn(Vec3) -> f32| (p.iter().map(|v| f(*v)).fold(f32::MAX, f32::min) / cell).floor() as i32;
        let hi = |f: fn(Vec3) -> f32| (p.iter().map(|v| f(*v)).fold(f32::MIN, f32::max) / cell).floor() as i32;
        for x in lo(|v| v.x)..hi(|v| v.x) + 1 {
            for y in lo(|v| v.y)..hi(|v| v.y) + 1 {
                for z in lo(|v| v.z)..hi(|v| v.z) + 1 {
                    grid.entry((x, y, z)).or_default().push(k as u32);
                }
            }
        }
    }
    let mut found: HashMap<(usize, usize, u8, u8, i32, i32, i32), f32> = HashMap::new();
    let mut seen: std::collections::HashSet<(u32, u32)> = Default::default();
    for list in grid.values() {
        for i in 0..list.len() {
            for j in i + 1..list.len() {
                let (a, b) = (list[i] as usize, list[j] as usize);
                let (ta, tb) = (&all[a], &all[b]);
                let (na, nb) = (flat[a].0, flat[b].0);
                if na.dot(nb) < 0.9995 || (ta.c[0].mat == tb.c[0].mat && (ta.c[0].tint - tb.c[0].tint).abs() < 0.02 && ta.part == tb.part) {
                    continue;
                }
                if tb.c.iter().any(|c| (c.p - ta.c[0].p).dot(na).abs() > 0.0025) || !seen.insert((list[i].min(list[j]), list[i].max(list[j]))) {
                    continue;
                }
                // how much they overlap: the one cut by the other's edges
                let side = (ta.c[1].p - ta.c[0].p).normalized();
                let other = na.cross(side);
                let flat2 = |c: &Corner| ((c.p - ta.c[0].p).dot(side), (c.p - ta.c[0].p).dot(other));
                let mut poly: Vec<(f32, f32)> = tb.c.iter().map(flat2).collect();
                let edge: Vec<(f32, f32)> = ta.c.iter().map(flat2).collect();
                for e in 0..3 {
                    let (p, q) = (edge[e], edge[(e + 1) % 3]);
                    let d = |v: (f32, f32)| (q.0 - p.0) * (v.1 - p.1) - (q.1 - p.1) * (v.0 - p.0);
                    let mut next = Vec::new();
                    for k in 0..poly.len() {
                        let (v, w) = (poly[k], poly[(k + 1) % poly.len()]);
                        let (dv, dw) = (d(v), d(w));
                        if dv >= 0.0 {
                            next.push(v);
                        }
                        if (dv >= 0.0) != (dw >= 0.0) {
                            let g = dv / (dv - dw);
                            next.push((v.0 + (w.0 - v.0) * g, v.1 + (w.1 - v.1) * g));
                        }
                    }
                    poly = next;
                }
                let mut area = 0.0;
                for k in 1..poly.len().max(1) - if poly.is_empty() { 0 } else { 1 } {
                    area += ((poly[k].0 - poly[0].0) * (poly[k + 1].1 - poly[0].1) - (poly[k].1 - poly[0].1) * (poly[k + 1].0 - poly[0].0)) * 0.5;
                }
                if area.abs() > 2.0e-5 {
                    let m = (ta.c[0].p + ta.c[1].p + ta.c[2].p) * (10.0 / 3.0);
                    let key = (ta.part.min(tb.part), ta.part.max(tb.part), ta.c[0].mat.min(tb.c[0].mat), ta.c[0].mat.max(tb.c[0].mat), m.x.round() as i32, m.y.round() as i32, m.z.round() as i32);
                    *found.entry(key).or_default() += area.abs();
                }
            }
        }
    }
    let mut out: Vec<(String, f32)> = found.iter().map(|(k, a)| (format!("{:8.1} cm2 at ({:5.1}, {:4.1}, {:5.1})  parts {} and {}, materials {} and {}", a * 1.0e4, k.4 as f32 * 0.1, k.5 as f32 * 0.1, k.6 as f32 * 0.1, k.0, k.1, k.2, k.3), *a)).collect();
    out.sort_by(|a, b| b.1.total_cmp(&a.1));
    out
}

// Every leg at many places of its travel and on ground of many heights and slopes, the ramp likewise: what is pinned stays pinned, what slides stays on its axis
// and in its other half, no foot goes under its ground, what is folded away is inside its bay, and the ramp's end is on the ground.
fn links() -> usize {
    use vela::{form, leg, Joint};
    let parts = vela::parts();
    let pins = gear::pins();
    let slides = gear::slides();
    let mut worst: HashMap<String, f32> = HashMap::new();
    let mut fail = |what: String, by: f32| {
        let w = worst.entry(what).or_insert(0.0);
        *w = w.max(by);
    };
    let lies = [v3(0.0, 1.0, 0.0), v3(0.25, 1.0, 0.3), v3(-0.3, 1.0, -0.35), v3(0.6, 1.0, 0.1), v3(-0.1, 1.0, -0.6)];
    let at = |j: Joint, s: &State, p: Vec3| {
        let q = gear::pose(j, s);
        q.at + q.turned.rotate(p)
    };
    for step in 0..101 {
        for high in 0..13 {
            for (tilt, lie) in lies.iter().enumerate() {
                let mut s = State::parked();
                s.legs = step as f32 / 100.0;
                let g = -0.70 + 0.10 * high as f32;
                s.ground = [g; 3];
                s.lies = [lie.normalized(); 3];
                for (a, pa, b, pb) in pins.iter() {
                    let off = (at(*a, &s, *pa) - at(*b, &s, *pb)).length();
                    if off > 0.001 {
                        fail(format!("pin {:?} - {:?} apart, m", a, b), off);
                    }
                }
                for (a, ra, b, rb, least) in slides.iter() {
                    let (pa, pb) = (gear::pose(*a, &s), gear::pose(*b, &s));
                    let z = pa.turned.rotate(v3(0.0, 0.0, 1.0));
                    let way = z.dot(pb.turned.rotate(v3(0.0, 0.0, 1.0)));
                    let d = pb.at - pa.at;
                    let along = d.dot(z);
                    if (d - z * along).length() > 0.001 || way.abs() < 0.9999 {
                        fail(format!("slide {:?} - {:?} off its axis", a, b), (d - z * along).length());
                    }
                    let (l, r) = if way > 0.0 { (along + rb[0], along + rb[1]) } else { (along - rb[1], along - rb[0]) };
                    let over = r.min(ra[1]) - l.max(ra[0]);
                    if over < *least {
                        fail(format!("slide {:?} - {:?}: short of overlap by, m", a, b), *least - over);
                    }
                }
                for (k, part) in parts.iter().enumerate() {
                    let Joint::Leg(i, piece) = part.joint else { continue };
                    let pose = gear::pose(part.joint, &s);
                    if piece == leg::FOOT && step >= 60 {
                        let n = s.lies[i];
                        let place = v3([0.0, -2.75, 2.75][i], g, [-6.85, 2.85, 2.85][i]);
                        let low = part.solid.v.iter().map(|c| (pose.at + pose.turned.rotate(c.p) - place).dot(n)).fold(f32::MAX, f32::min);
                        if low < -0.005 {
                            fail(format!("foot {} under the ground, m", i), -low);
                        }
                        if step == 100 && low > 0.005 {
                            fail(format!("foot {} above the ground, m", i), low);
                        }
                    }
                    // folded away: inside its bay, above the leaves, under the roof (whatever is seen or not)
                    if step == 0 && tilt == 0 && (piece < leg::DOOR || piece >= leg::ACTUATOR) {
                        let bay = if i == 0 { form::nose_bay() } else { form::main_bay() };
                        let roof = if i == 0 { 1.105 } else { 2.02 };
                        for c in part.solid.v.iter() {
                            let p = pose.at + pose.turned.rotate(c.p);
                            let sec = if i == 0 { form::section(&form::HULL, p.z) } else { form::section(&form::NACELLE, p.z) };
                            let u = (if i == 0 { p.x.abs() } else { p.x.abs() - form::ENGINE_X }).abs() / sec.w;
                            let skin = sec.m - (sec.m - sec.b) * kit::pow(1.0 - kit::pow(u.min(0.999), sec.nl), 1.0 / sec.nl);
                            let inside = kit::inside_of(&bay, if i == 0 { p.x } else { p.x.abs() }, p.z);
                            if inside < -0.001 {
                                fail(format!("folded: part {} {:?} past its bay's outline, m", k, part.joint), -inside);
                            }
                            if p.y < skin + 0.035 {
                                fail(format!("folded: part {} {:?} into the doors, m", k, part.joint), skin + 0.035 - p.y);
                            }
                            if p.y > roof + 0.013 {
                                fail(format!("folded: part {} {:?} through the roof, m", k, part.joint), p.y - roof);
                            }
                        }
                    }
                }
            }
        }
    }
    // in flight with the gear up: nothing of the legs, doors and bays shows through the skin round them
    let mut s = State::parked();
    s.legs = 0.0;
    s.ground = [-0.35; 3];
    for (k, part) in parts.iter().enumerate() {
        let pose = gear::pose(part.joint, &s);
        if !pose.seen || !matches!(part.joint, Joint::Hull | Joint::Leg(..)) {
            continue;
        }
        for c in part.solid.v.iter() {
            let p = pose.at + pose.turned.rotate(c.p);
            let nose = p.x.abs() < 0.9 && p.z > -8.6 && p.z < -5.2 && p.y < 1.6;
            let main = p.x.abs() > 1.9 && p.x.abs() < 3.9 && p.z > 2.0 && p.z < 5.3 && p.y < 2.1;
            if !(nose || main) || (k == 0) {
                continue;
            }
            let sec = if nose { form::section(&form::HULL, p.z) } else { form::section(&form::NACELLE, p.z) };
            let u = (if nose { p.x.abs() } else { p.x.abs() - form::ENGINE_X }).abs() / sec.w;
            let skin = sec.m - (sec.m - sec.b) * kit::pow(1.0 - kit::pow(u.min(0.999), sec.nl), 1.0 / sec.nl);
            if p.y < skin - 0.004 {
                fail(format!("flying: part {} {:?} shows through the skin, m", k, part.joint), skin - p.y);
            }
        }
    }
    // gear down on ground up to 0.40: the nose leg does not run through the side leaves of its bay, which are shut (above that they open)
    for high in 0..23 {
        let mut s = State::parked();
        s.ground = [-0.70 + 0.05 * high as f32; 3];
        for (k, part) in parts.iter().enumerate() {
            let Joint::Leg(0, piece) = part.joint else { continue };
            if piece >= leg::DOOR {
                continue;
            }
            let pose = gear::pose(part.joint, &s);
            for c in part.solid.v.iter() {
                let p = pose.at + pose.turned.rotate(c.p);
                if p.x.abs() > 0.16 && p.x.abs() < 0.44 && p.z > -8.0 && p.z < -5.82 {
                    let sec = form::section(&form::HULL, p.z);
                    let u = p.x.abs() / sec.w;
                    let skin = sec.m - (sec.m - sec.b) * kit::pow(1.0 - kit::pow(u.min(0.999), sec.nl), 1.0 / sec.nl);
                    if p.y > skin + 0.004 && p.y < skin + 0.040 {
                        fail(format!("down: part {} {:?} through a shut leaf at ground {:.2}, x past the slot, m", k, part.joint, s.ground[0]), p.x.abs() - 0.16);
                    }
                }
            }
        }
    }
    // the ramp
    for high in 0..13 {
        let mut s = State::parked();
        s.ramp_ground = -0.70 + 0.10 * high as f32;
        for step in 0..101 {
            s.ramp = step as f32 / 100.0;
            let mut low = f32::MAX;
            for part in parts.iter().filter(|p| p.joint == Joint::Ramp || p.joint == Joint::RampEnd) {
                for c in part.solid.v.iter() {
                    let p = at(part.joint, &s, c.p);
                    if part.joint == Joint::RampEnd {
                        low = low.min(p.y);
                    } else if p.y < s.ramp_ground - 0.005 {
                        fail("ramp: the upper leaf under the ground, m".to_string(), s.ramp_ground - p.y);
                    }
                    if step == 0 && p.z > 6.43 {
                        fail(format!("ramp shut: {:?} stands out of the transom, m", part.joint), p.z - 6.40);
                    }
                }
            }
            if step == 100 && (low - s.ramp_ground).abs() > 0.003 {
                fail("ramp: its end off the ground, m".to_string(), (low - s.ramp_ground).abs());
            }
            if low < s.ramp_ground - 0.005 {
                fail("ramp: the lower leaf under the ground, m".to_string(), s.ramp_ground - low);
            }
        }
    }
    let mut all: Vec<(&String, &f32)> = worst.iter().collect();
    all.sort_by(|a, b| a.0.cmp(b.0));
    for (what, by) in all.iter() {
        println!("  {} ({:.4})", what, by);
    }
    println!("{} pins, {} slides", pins.len(), slides.len());
    all.len()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let after = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let _ = Quat::IDENTITY;
    match args.get(1).map(|s| s.as_str()) {
        Some("picture") if args.len() >= 4 => {
            let size = |k: usize, or: usize| args.get(k).and_then(|s| s.parse().ok()).unwrap_or(or);
            let (w, h) = (size(4, 1280), size(5, 720));
            let all = triangles(&state(&after("state").unwrap_or_default()));
            let bytes = picture(&all, &args[3], w, h, args.iter().any(|a| a == "clay"));
            std::fs::write(&args[2], bytes).expect("write");
        }
        Some("links") => {
            let bad = links();
            println!("{}", if bad == 0 { "PASS".to_string() } else { format!("FAIL: {}", bad) });
            std::process::exit(if bad == 0 { 0 } else { 1 });
        }
        Some("check") => {
            let mut bad = 0;
            let parts = vela::parts();
            let mut sum = 0;
            for (k, p) in parts.iter().enumerate() {
                sum += p.solid.triangles() + p.glass.triangles();
                println!("part {:2} {:?}: {} triangles, {} of glass", k, p.joint, p.solid.triangles(), p.glass.triangles());
                for m in [&p.solid, &p.glass] {
                    let (mut wrong, mut nan, mut area, mut all) = (0, 0, 0.0f32, 0.0f32);
                    for t in m.i.chunks_exact(3) {
                        let c = [m.v[t[0] as usize], m.v[t[1] as usize], m.v[t[2] as usize]];
                        if c.iter().any(|c| !(c.p.length() < 100.0) || !(c.n.length() > 0.9 && c.n.length() < 1.1)) {
                            nan += 1;
                            continue;
                        }
                        let n = (c[1].p - c[0].p).cross(c[2].p - c[0].p);
                        all += n.length();
                        if n.length() > 2.0e-6 && n.dot(c[0].n + c[1].n + c[2].n) < 0.0 {
                            wrong += 1;
                            area += n.length() * 0.5;
                        }
                    }
                    if nan > 0 {
                        println!("  FAIL {} triangles with a place or a normal that is none", nan);
                        bad += 1;
                    }
                    if area > 0.002 * all.max(0.01) && area > 1.0e-4 {
                        println!("  FAIL {} triangles ({:.0} cm2) go round the other way than their normals say", wrong, area * 1.0e4);
                        bad += 1;
                    }
                }
            }
            println!("{} triangles in all", sum);
            let jobs: Vec<_> = ["parked", "flying", "folding", "uneven", "open"].iter().map(|name| (*name, std::thread::spawn(move || flickers(&triangles(&state(name)))))).collect();
            for (name, job) in jobs {
                let found = job.join().expect("check");
                println!("{}: {} places where two faces lie in one plane and would flicker", name, found.len());
                for (s, _) in found.iter().take(if name == "parked" { 40 } else { 12 }) {
                    println!("  {}", s);
                }
                bad += found.len();
            }
            println!("{}", if bad == 0 { "PASS".to_string() } else { format!("FAIL: {}", bad) });
            std::process::exit(if bad == 0 { 0 } else { 1 });
        }
        _ => {
            println!("picture OUT.ppm VIEW [W H] [clay] [state NAME], check, or links; materials {} to {}", kit::HULL, kit::PLANKS);
            std::process::exit(2);
        }
    }
}
