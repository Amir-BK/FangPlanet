// The cloud tops of the gas giant: one map of the whole ball, colour and height, made at the start by a few threads. shaders/giants.glsl reads it at every distance,
// so that the bands one sees from the planet are the very clouds one comes down to.

use fang::math;

use crate::clouds::hands;

const N: usize = 1024; // steps along an edge of the cube: 95 m in the middle of a face
const COARSE: usize = 256; // and for from afar
pub const AXIS: [f32; 3] = [0.3015, 0.9045, 0.3015];

type V = [f32; 3];

fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn times(a: V, k: V) -> V {
    [a[0] * k[0], a[1] * k[1], a[2] * k[2]]
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: V) -> V {
    let l = dot(a, a).sqrt().max(1.0e-9);
    [a[0] / l, a[1] / l, a[2] / l]
}
fn step(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).max(0.0).min(1.0);
    t * t * (3.0 - 2.0 * t)
}
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn mix3(a: V, b: V, t: f32) -> V {
    [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)]
}

// The noise of air.glsl.
fn dice(x: i32, y: i32, z: i32) -> f32 {
    let m = |v: i32| (v as u32).wrapping_mul(1664525).wrapping_add(1013904223);
    let (mut a, mut b, mut c) = (m(x), m(y), m(z));
    a = a.wrapping_add(b.wrapping_mul(c));
    b = b.wrapping_add(c.wrapping_mul(a));
    c = c.wrapping_add(a.wrapping_mul(b));
    a ^= a >> 16;
    b ^= b >> 16;
    c ^= c >> 16;
    a = a.wrapping_add(b.wrapping_mul(c));
    a as f32 * (1.0 / 4294967295.0)
}

fn noise(p: V) -> f32 {
    let (fx, fy, fz) = (p[0].floor(), p[1].floor(), p[2].floor());
    let (x, y, z) = (fx as i32, fy as i32, fz as i32);
    let s = |f: f32| f * f * (3.0 - 2.0 * f);
    let (u, v, w) = (s(p[0] - fx), s(p[1] - fy), s(p[2] - fz));
    let row = |j: i32, k: i32| mix(dice(x, y + j, z + k), dice(x + 1, y + j, z + k), u);
    mix(mix(row(0, 0), row(1, 0), v), mix(row(0, 1), row(1, 1), v), w)
}

fn fbm(p: V, n: usize) -> f32 {
    let (mut s, mut a, mut p) = (0.0, 0.5, p);
    for _ in 0..n {
        s += a * noise(p);
        p = [(p[1] * -0.80 + p[2] * -0.60) * 2.03, (p[0] * 0.80 + p[1] * 0.36 + p[2] * -0.48) * 2.03, (p[0] * 0.60 + p[1] * -0.48 + p[2] * 0.64) * 2.03];
        a *= 0.5;
    }
    s / (1.0 - a * 2.0)
}

// The colour of the clouds (linear) and how high they stand, at a place told along the giant's own axis (y).
fn bands(q: V) -> (V, f32) {
    let lat = q[1];
    let k = [5.0, 14.0, 5.0];
    // swirls: the place is pushed about by noise, twice, the second time by what the first has made
    let base = times(q, k);
    let w = [fbm(base, 4) - 0.5, fbm(add(base, [17.0; 3]), 4) - 0.5, fbm(add(base, [41.0; 3]), 4) - 0.5];
    let second = add(times(q, [11.0, 34.0, 11.0]), times(w, [5.0; 3]));
    let v = [fbm(second, 4) - 0.5, fbm(add(second, [9.0; 3]), 4) - 0.5, 0.0];
    let mut y = lat + w[0] * 0.050 + v[0] * 0.026;
    // the great storm: an oval that the bands go round
    let eye = unit([0.52, -0.30, 0.80]);
    let beside = unit(cross([0.0, 1.0, 0.0], eye));
    let o = [dot(add(q, [-eye[0], -eye[1], -eye[2]]), beside) / 0.21, (q[1] - eye[1]) / 0.105];
    let inside = if dot(q, eye) > 0.0 { let (a, b) = (o[0] + v[0] * 0.35, o[1] + v[1] * 0.35); (a * a + b * b).sqrt() } else { 9.0 };
    let whirl = step(1.35, 0.55, inside);
    y += 0.055 * math::exp2(-inside * inside * 0.8 * 1.4427) * o[1] / (o[1].abs() + 0.25);
    let (wide, thin, hair) = (noise([y * 8.0, 3.0, 7.0]), noise([y * 27.0, 11.0, 5.0]), noise([y * 92.0 + v[1] * 5.0, 1.0, 2.0]));
    let k = wide * 0.62 + thin * 0.28 + hair * 0.10;
    let mut col = mix3([0.36, 0.165, 0.075], [0.66, 0.42, 0.235], step(0.26, 0.46, k));
    col = mix3(col, [0.86, 0.74, 0.56], step(0.44, 0.62, k));
    col = mix3(col, [0.90, 0.87, 0.80], step(0.62, 0.78, k));
    col = mix3(col, [0.36, 0.44, 0.50], 0.55 * step(0.72, 0.95, (lat + w[0] * 0.1).abs())); // the poles are blue and grey
    let storm = mix3([0.62, 0.22, 0.10], [0.88, 0.62, 0.42], step(0.3, 0.7, noise([inside * 5.0 + v[1] * 4.0, 5.0, 1.0])));
    col = mix3(col, storm, whirl * 0.85);
    let f = fbm(add(times(q, [60.0, 130.0, 60.0]), times(v, [9.0; 3])), 5) - 0.5;
    let high = 0.5 + v[0] * 1.1 + 0.25 * (k - 0.5) + 0.3 * whirl + f * 0.20;
    let c = 1.0 + f * 0.5;
    ([col[0] * c, col[1] * c, col[2] * c], high)
}

fn packed(c: [f32; 4]) -> u32 {
    let b = |v: f32| (v.max(0.0).min(1.0) * 255.0 + 0.5) as u32;
    b(c[0]) | b(c[1]) << 8 | b(c[2]) << 16 | b(c[3]) << 24
}

// The map, the fine one and after it the coarse. A word: the roots of red, green and blue, and the height.
pub fn map() -> Vec<u32> {
    let e = unit(cross(AXIS, [1.0, 0.0, 0.0]));
    let s = cross(AXIS, e);
    let w = N + 1;
    let threads = hands();
    let work: Vec<_> = (0..threads).map(|t| std::thread::spawn(move || {
        let mut out = Vec::new();
        for r in (t..6 * w).step_by(threads) {
            let (face, j) = (r / w, r % w);
            out.push((r, (0..w).map(|i| {
                let (u, v) = (2.0 * i as f32 / N as f32 - 1.0, 2.0 * j as f32 / N as f32 - 1.0);
                let n = unit(match face {
                    0 => [1.0, v, u],
                    1 => [-1.0, v, u],
                    2 => [u, 1.0, v],
                    3 => [u, -1.0, v],
                    4 => [u, v, 1.0],
                    _ => [u, v, -1.0],
                });
                let (c, h) = bands([dot(n, e), dot(n, AXIS), dot(n, s)]);
                [c[0].max(0.0).sqrt(), c[1].max(0.0).sqrt(), c[2].max(0.0).sqrt(), h]
            }).collect::<Vec<[f32; 4]>>()));
        }
        out
    })).collect();
    let mut fine = vec![[0.0f32; 4]; 6 * w * w];
    for h in work {
        for (r, row) in h.join().unwrap_or_default() {
            fine[r * w..(r + 1) * w].copy_from_slice(&row);
        }
    }
    let mut out: Vec<u32> = fine.iter().map(|c| packed(*c)).collect();
    // each corner of the coarse one is the mean of what lies round it
    let k = N / COARSE;
    for face in 0..6 {
        for j in 0..COARSE + 1 {
            for i in 0..COARSE + 1 {
                let (mut sum, mut many) = ([0.0f32; 4], 0.0f32);
                for y in (j * k).max(k / 2) - k / 2..(j * k + k / 2).min(N) + 1 {
                    for x in (i * k).max(k / 2) - k / 2..(i * k + k / 2).min(N) + 1 {
                        for b in 0..4 {
                            sum[b] += fine[(face * w + y) * w + x][b];
                        }
                        many += 1.0;
                    }
                }
                out.push(packed([sum[0] / many, sum[1] / many, sum[2] / many, sum[3] / many]));
            }
        }
    }
    out
}
