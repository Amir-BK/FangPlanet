// One square of the planet as triangles. The planet is a cube blown up to a ball; each of its six faces is halved again and again (stream.rs), and every
// square on whatever level has the same number of corners, so one that is half as wide shows twice as much.

use fang::color::Color;
use fang::math::{self, Vec3};
use fangvk::mesh::Vertex;

use crate::d3::{mix, smooth, D3};
use crate::fields::{self, Sward};
use crate::globe::Globe;
use crate::ground::{cell_hash, next, noise, part, Site};
use crate::rivers;
use crate::rocks::{self, Rock};
use crate::sea;
use crate::shape::{corner, ring, Shape, PLAIN};
use crate::waters::DRY;
use crate::woods::{self, Plant, Tree};
use worldlib::eztree::{self, FAR, FAR_SHADE, VARIANTS};
use worldlib::groundcover as cover;

pub const QUADS: usize = 32; // along a side
const SIDE: usize = QUADS + 3; // corners along a side, with one more all round for the slopes at the edge
pub const DEEPEST: u32 = 7; // the finest level: a square of about 74 m, a corner every 2.3 m
const TREES: i32 = 13; // places for a tree along a side of a finest square, 5.7 m apart
const TUFTS: i32 = 84; // and for a plant, 0.9 m
const FIRST_TREES: u32 = 4; // from this level on squares have trees: seen from about 3 km

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Key {
    pub face: u32,
    pub level: u32,
    pub x: u32,
    pub y: u32,
}

// What a thread hands over.
pub struct Patch {
    pub middle: D3,  // from the planet's middle, metres: the corners are told from here
    pub reach: f64,  // no corner is further from there
    pub top: f64,    // the highest corner's height
    pub ground: Shape,
    pub things: Shape,
    pub shades: Shape,
    pub water: Shape, // of the rivers
    pub sea: Shape,   // and of the sea and the lakes
    pub trees: Vec<Tree>, // of the finest levels: the real ones
    pub plants: Vec<Plant>,
    pub swards: Vec<Sward>,
    pub rocks: Vec<Rock>,
}

// A step along a face, -1 to 1, bent so that the squares of the ball are about the same size everywhere. Exactly -1 and 1 at the ends, where faces meet.
fn bend(u: f64) -> f64 {
    let s = u * u;
    u * (0.7853981634 + s * (0.1614910 + s * 0.0531108366))
}

// The direction of a place on a face; u and v from -1 to 1.
pub fn direction(face: u32, u: f64, v: f64) -> D3 {
    let (a, b) = (bend(u), bend(v));
    let p = match face {
        0 => D3::new(1.0, b, -a),
        1 => D3::new(-1.0, b, a),
        2 => D3::new(a, 1.0, -b),
        3 => D3::new(a, -1.0, b),
        4 => D3::new(a, b, 1.0),
        _ => D3::new(-a, b, -1.0),
    };
    p.unit()
}

impl Key {
    // The width of a square of this level on a body of a radius, metres.
    pub fn wide(&self, radius: f64) -> f64 {
        radius * 1.5708 / (1u32 << self.level) as f64
    }

    // A place in the square, s and t from 0 to 1.
    pub fn place(&self, s: f64, t: f64) -> D3 {
        let n = (1u32 << self.level) as f64;
        direction(self.face, (self.x as f64 + s) / n * 2.0 - 1.0, (self.y as f64 + t) / n * 2.0 - 1.0)
    }
}

fn byte(v: f64) -> u8 {
    (v.max(0.0).min(1.0) * 255.0 + 0.5) as u8
}

// A unit vector in two numbers of 16 bits: the faces of an octahedron, unfolded.
pub fn folded(n: D3) -> [i8; 4] {
    let l = n.x.abs() + n.y.abs() + n.z.abs();
    let (mut a, mut b) = (n.x / l, n.y / l);
    if n.z < 0.0 {
        let (c, d) = (a, b);
        a = (1.0 - d.abs()) * if c < 0.0 { -1.0 } else { 1.0 };
        b = (1.0 - c.abs()) * if d < 0.0 { -1.0 } else { 1.0 };
    }
    let w = |v: f64| ((v.max(-1.0).min(1.0) * 32767.0) as i16).to_le_bytes();
    let (p, q) = (w(a), w(b));
    [p[0] as i8, p[1] as i8, q[0] as i8, q[1] as i8]
}

// The normal by the cliffs of a tableland: as steep as the corners beside it say, but turned the way the land falls without its steps. Those are finer than the squares, and the
// corners beside one meet them on one axis and miss them on the other.
fn on_steps(n: D3, sites: &[Site], bed: &[D3], k: usize) -> D3 {
    let round = [k + 1, k - 1, k + SIDE, k - SIDE];
    let uneven = round.iter().map(|i| (sites[*i].raised - sites[k].raised).abs()).fold(0.0, f64::max);
    if uneven < 0.3 {
        return n;
    }
    let up = bed[k].unit();
    let low = |i: usize| bed[i] - bed[i].unit() * sites[i].raised;
    let plain = (low(round[0]) - low(round[1])).cross(low(round[2]) - low(round[3]));
    let plain = if plain.dot(up) < 0.0 { -plain } else { plain };
    let (side, own) = (plain - up * plain.dot(up), n - up * n.dot(up));
    if side.length() < 1.0e-6 {
        return n;
    }
    let turned = up * n.dot(up) + side.unit() * own.length();
    (n + (turned - n) * smooth(0.3, 2.5, uneven)).unit()
}

pub fn build(globe: &Globe, key: Key) -> Patch {
    let radius = globe.radius();
    let across = key.wide(radius);
    let step = 1.0 / QUADS as f64;
    let mut sites: Vec<Site> = Vec::with_capacity(SIDE * SIDE);
    let mut bed: Vec<D3> = Vec::with_capacity(SIDE * SIDE); // the ground, under the sea too
    for j in 0..SIDE {
        for i in 0..SIDE {
            let d = key.place((i as f64 - 1.0) * step, (j as f64 - 1.0) * step);
            let s = globe.site_for(d, across * step);
            sites.push(s);
            bed.push(d * (radius + s.height));
        }
    }
    let middle = key.place(0.5, 0.5) * (radius + sites[SIDE * (SIDE / 2) + SIDE / 2].height);
    let mut ground = Shape::new();
    let mut reach = 0.0f64;
    let mut top = 0.0f64;
    let wide = QUADS + 1;
    let mut faces: Vec<D3> = Vec::with_capacity(wide * wide);
    for j in 0..wide {
        for i in 0..wide {
            let k = (j + 1) * SIDE + i + 1;
            let s = &sites[k];
            let n = (bed[k + 1] - bed[k - 1]).cross(bed[k + SIDE] - bed[k - SIDE]).unit();
            let n = if n.dot(bed[k]) < 0.0 { -n } else { n };
            let n = on_steps(n, &sites, &bed, k);
            // (the water is a mesh of its own: sea.rs and rivers.rs)
            let p = bed[k];
            faces.push(p);
            let p = p - middle;
            reach = reach.max(p.length());
            top = top.max(s.height);
            ground.verts.push(Vertex { pos: [p.x as f32, p.y as f32, p.z as f32], normal: folded(n), color: told(s) });
        }
    }
    for j in 0..QUADS {
        for i in 0..QUADS {
            let a = (j * wide + i) as u32;
            let (b, c, d) = (a + 1, a + wide as u32, a + wide as u32 + 1);
            ground.index.extend_from_slice(&[a, b, d, a, d, c]);
        }
    }
    // A skirt round the edge, straight down: a neighbour on another level has its corners elsewhere, and between the two one would see through.
    let deep = across / QUADS as f64 * 1.2 + 1.0;
    for side in 0..4 {
        for k in 0..wide {
            let at = match side {
                0 => k,
                1 => (wide - 1) * wide + k,
                2 => k * wide,
                _ => k * wide + wide - 1,
            };
            let mut v = ground.verts[at];
            let p = faces[at] - faces[at].unit() * deep - middle;
            v.pos = [p.x as f32, p.y as f32, p.z as f32];
            ground.verts.push(v);
            if k > 0 {
                let low = ground.verts.len() as u32 - 1;
                let before = match side {
                    0 | 1 => at - 1,
                    _ => at - wide,
                } as u32;
                ground.index.extend_from_slice(&[before, at as u32, low, before, low, low - 1]);
            }
        }
    }
    let mut p = Patch { middle: middle, reach: reach + 17.0, top: top, ground: ground, things: Shape::new(), shades: Shape::new(), water: Shape::new(), sea: Shape::new(), trees: Vec::new(), plants: Vec::new(), swards: Vec::new(), rocks: Vec::new() };
    if let Globe::Planet(planet) = globe {
        let Patch { ground, water, sea, .. } = &mut p;
        rivers::build(planet, key, middle, across * step, ground, water);
        sea::build(planet, &sites, &bed, SIDE, across * step, radius, middle, key.level == DEEPEST, sea);
    }
    if key.level >= FIRST_TREES {
        plant(globe, key, &sites, &faces, &mut p);
    }
    p
}

// What ground.frag is told of a corner: how high over the nearest water (127.5 is the shore, and close to it the steps are fine), desert to forest (127.5 between), wheat to bare stone (likewise), ridge to hollow (up to 0.55, 0.3 between) or fresh stone (from 0.6).
pub fn told(s: &Site) -> [u8; 4] {
    // (a river's bed is told as its bank: river.frag draws that itself. What lies under the sea or a lake is a bed wherever it is.)
    let over = if s.stream < 500.0 { s.over.max(0.9) } else { s.over };
    // (on both sides of the waterline the same measure, or the line would jump from corner to corner)
    let over = if s.still > s.height { s.height - s.still } else if s.still > DRY { mix(s.height - s.still, over, smooth(1.0, 3.0, s.height - s.still)) } else { over };
    let (far, sign) = (over.abs(), if over < 0.0 { -1.0 } else { 1.0 });
    let t = if far < 3.2 { far / 6.4 } else { 0.5 + 0.5 * math::log2((far / 3.2) as f32) as f64 / 3.321928 };
    [byte(0.5 + 0.5 * sign * t.min(1.0)), byte(0.5 + 0.5 * (s.wood - s.dry)), byte(0.5 + 0.5 * (s.barren - s.wheat)), byte(if s.fresh > 0.02 { 0.6 + 0.4 * s.fresh } else { 0.3 + 0.25 * s.hollow })]
}

// ---- what stands on the ground ------------------------------------------------------------------------------------------

fn shade(c: Color, k: f64) -> Color {
    c.scaled(k as f32)
}

const CACTUS: Color = Color { r: 88, g: 116, b: 66 };

// Which tree grows at a place: spruces where it is cold, pines and birches further down, oaks and hazels where it is warm, alders by the water.
fn species(s: &Site, r: f64) -> usize {
    let pick = |of: &[usize]| of[((r * of.len() as f64) as usize).min(of.len() - 1)];
    if s.over < 5.0 && s.warmth > 0.35 {
        pick(&[eztree::ALDER, eztree::ALDER, eztree::HAZEL, eztree::BIRCH])
    } else if s.warmth < 0.36 {
        pick(&[eztree::SPRUCE, eztree::SPRUCE, eztree::TIMBER, eztree::TIMBER, eztree::BIRCH])
    } else if s.warmth < 0.58 {
        pick(&[eztree::SPRUCE, eztree::PINE, eztree::PINE, eztree::BIRCH, eztree::BIRCH, eztree::ASPEN, eztree::OAK])
    } else {
        pick(&[eztree::OAK, eztree::OAK, eztree::OAK, eztree::HAZEL, eztree::ASPEN, eztree::PINE])
    }
}

// Trees, cacti and plants, and the stones (rocks.rs). Their places are cells of a lattice over the whole face, so squares of any level agree where a tree stands and which. The two
// finest levels list FangWorld's branching trees (woods.rs); the coarser ones have the outline of its crown in their mesh, and the coarsest
// that has trees draws every fourth place with a wider one.
fn plant(globe: &Globe, key: Key, sites: &[Site], faces: &[D3], out: &mut Patch) {
    let (seed, across) = (globe.seed(), key.wide(globe.radius()));
    let alive = matches!(globe, Globe::Planet(_));
    let finer = DEEPEST - key.level;
    let stride = if key.level == FIRST_TREES { 2 } else { 1 };
    let many = TREES << finer;
    let wide = QUADS + 1;
    let middle = out.middle;
    // the ground at a place of the square, on the triangles that are drawn
    let on = |s: f64, t: f64| {
        let (x, y) = (s * QUADS as f64, t * QUADS as f64);
        let (i, j) = ((x as usize).min(QUADS - 1), (y as usize).min(QUADS - 1));
        let (x, y) = (x - i as f64, y - j as f64);
        let a = j * wide + i;
        let (p, q, r, w) = (faces[a], faces[a + 1], faces[a + wide], faces[a + wide + 1]);
        let at = if x > y { p + (q - p) * x + (w - q) * y } else { p + (r - p) * y + (w - r) * x };
        (at, (j + 1) * SIDE + i + 1)
    };
    let Patch { things, shades, trees, plants, swards, rocks, .. } = out;
    // the shade on the ground, for what is seen from close enough
    let mut shaded = |k: usize, foot: Vec3, high: f32, wide: f32| {
        // (a thick wood is dark below anyway, and there the shades would add up to black)
        if key.level < DEEPEST - 1 || sites[k].wood > 0.8 {
            return;
        }
        let a = (k / SIDE - 1) * (QUADS + 1) + k % SIDE - 1;
        let n = (faces[a + 1] - faces[a]).cross(faces[a + (QUADS + 1)] - faces[a]).unit();
        let n = (if n.dot(faces[a]) < 0.0 { -n } else { n }).small();
        // it is flat: where the ground bends away from under it there is none, rather than one that hangs in the air
        let (i, j) = ((a % (QUADS + 1)) as i32, (a / (QUADS + 1)) as i32);
        let far = ((high as f64 * 0.8).max(wide as f64) / (across / QUADS as f64) + 0.5).max(1.0).min(QUADS as f64 / 2.0) as i32;
        let mut off = 0.0f64;
        for (x, y) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)] {
            for k in [far, (far + 1) / 2] {
                let (x, y) = ((i + x * k).max(0).min(QUADS as i32) as usize, (j + y * k).max(0).min(QUADS as i32) as usize);
                off = off.max((faces[a] - faces[y * (QUADS + 1) + x]).dot(D3::of(n)));
            }
        }
        let fits = smooth(1.5, 0.5, off) as f32;
        if fits < 0.05 {
            return;
        }
        let n = n * fits; // (its length says how dark)
        let part = |v: f32| (v.max(0.0).min(1.0) * 255.0) as u8;
        let s = shades.verts.len() as u32;
        for i in 0..11u32 {
            let bearing = Color::rgb((i * 255 / 10) as u8, part(high / 32.0), part(wide / 8.0));
            shades.verts.push(corner(foot, n, bearing, if i == 10 { 0 } else { 255 }));
            if i < 10 {
                shades.index.extend_from_slice(&[s + 10, s + i, s + (i + 1) % 10]);
            }
        }
    };
    let steep = |k: usize| {
        let h = sites[k].height;
        ((sites[k + 1].height - h).abs() + (sites[k + SIDE].height - h).abs()) / (across / QUADS as f64)
    };
    // the stones, and the shade under the larger of them; for those the ground at a place, its normal, and the corner whose site it has
    let stood = |s: f64, t: f64| {
        let (at, k) = on(s, t);
        let a = (k / SIDE - 1) * wide + k % SIDE - 1;
        let n = (faces[a + 1] - faces[a]).cross(faces[a + wide] - faces[a]).unit();
        (at, if n.dot(faces[a]) < 0.0 { -n } else { n }, k)
    };
    rocks::scatter(globe, key, sites, middle, &stood, rocks);
    for r in rocks.iter() {
        if r.size >= 0.45 {
            let foot = r.foot - (D3::of(r.foot) + middle).unit().small() * 0.04;
            shaded(r.corner as usize, foot, r.high(), r.size * 0.56);
        }
    }
    let mut j = 0;
    while j < many {
        let mut i = 0;
        while i < many {
            let (gx, gy) = (key.x as i32 * many + i, key.y as i32 * many + j);
            i += stride;
            let h = cell_hash(key.face, gx, gy, seed);
            let (h1, h2, h3) = (next(h), next(next(h)), next(next(next(h))));
            let place = |a: i32, r: f64| ((a as f64 + 0.15 + 0.7 * r) / many as f64).min(0.9999);
            let (at, k) = on(place(i - stride, part(h)), place(j, part(h1)));
            let s = &sites[k];
            if s.over < 0.7 {
                continue;
            }
            let up = at.unit();
            let slope = steep(k);
            let foot = (at - middle - up * 0.25).small();
            let (e, n) = up.ground();
            let turn = part(h3) as f32 * 6.2832;
            let (c, z) = (fang::math::cos(turn), fang::math::sin(turn));
            let (e, n) = (e.small(), n.small());
            let (a, b, up) = (e * c + n * z, n * c - e * z, up.small());
            let (r, q) = (part(h2), part(h3 ^ 0x3333));
            let mut wood = s.wood * s.wood * 0.95;
            // a tree here and there on the plains
            if s.wood < 0.5 && alive {
                wood = wood.max(0.012 * smooth(0.40, 0.10, s.dry) * (1.0 - s.barren) * smooth(0.2, 0.3, s.warmth) * smooth(2.0, 7.0, s.over));
            }
            if r < wood * (1.0 - smooth(0.55, 0.9, slope)) {
                let which = species(s, part(h1 ^ 0x1234));
                let tall = (8.0 + 6.0 * q) as f32 * (if which == eztree::HAZEL { 0.55 } else { 1.0 }) * (if s.wood < 0.5 { 0.85 } else { 1.0 });
                let color = woods::crown(which, part(h ^ 0x7777)).scaled(0.90 + 0.10 * part(h2 ^ 0x5151) as f32);
                let far = &FAR[which];
                let girth = far.iter().fold(0.0f32, |m, r| m.max(r[1]));
                shaded(k, foot, tall, tall * girth);
                if key.level >= DEEPEST - 1 {
                    trees.push(Tree { foot: foot, tall: tall, turn: (h3 >> 13) as u8, species: which as u8, variant: ((h2 >> 5) % VARIANTS as u32) as u8, leaf: color });
                    continue;
                }
                let more = if stride > 1 { 1.8 } else { 1.18 };
                let lit = |k: usize| color.scaled(FAR_SHADE[which][k] * 0.94);
                let size = (tall * (if stride > 1 { 1.1 } else { 1.0 }), tall * more);
                if key.level == DEEPEST - 2 {
                    out_trunk(things, foot, up, a, b, tall, far[0][0], woods::hex(woods::BARK[which]), h);
                    let rings = [ring(far[0][0] - 0.05, 0.0, lit(0)), ring(far[0][0], far[0][1], lit(0)), ring(far[1][0], far[1][1], lit(1)), ring(far[2][0], far[2][1], lit(2)), ring(far[3][0], far[3][1], lit(3)), ring(1.0, 0.0, lit(3))];
                    things.turned(foot, up, a, b, size, &rings, 5, 0.22, h, false, PLAIN);
                } else {
                    things.turned(foot, up, a, b, size, &[ring(far[0][0] * 0.8, far[0][1] * 0.8, lit(0)), ring(far[2][0], far[1][1].max(far[2][1]), lit(2)), ring(1.0, 0.0, lit(3))], 4, 0.2, h, false, PLAIN);
                }
                continue;
            }
            if key.level < DEEPEST - 1 || s.over < 1.2 {
                continue;
            }
            if r > 0.988 && s.dry > 0.6 && slope < 0.3 && s.fresh < 0.4 {
                let tall = (2.2 + 2.6 * q) as f32;
                shaded(k, foot, tall, 0.55);
                cactus(things, foot, up, a, b, tall, h);
            }
        }
        j += stride;
    }
    // (nothing grows on the moon)
    if key.level < DEEPEST || !alive {
        return;
    }
    {
        sward(key, sites, middle, &on, &steep, seed, swards);
    }
    for j in 0..TUFTS {
        for i in 0..TUFTS {
            let h = cell_hash(key.face, key.x as i32 * TUFTS + i, key.y as i32 * TUFTS + j, seed ^ 0xabcdef);
            let (h1, h2) = (next(h), next(next(h)));
            let (at, k) = on((i as f64 + part(h)) / TUFTS as f64, (j as f64 + part(h1)) / TUFTS as f64);
            let s = &sites[k];
            if s.over < -0.15 || s.fresh > 0.6 || steep(k) > 0.8 {
                continue;
            }
            let green = (1.0 - s.dry) * (1.0 - s.barren) * (1.0 - s.fresh) * smooth(0.2, 0.3, s.warmth);
            let (r, q) = (part(h2), part(h2 ^ 0x5e5e));
            let bloom = noise(at * 0.03, seed ^ 0x99); // flowers stand together
            let fresh_water = s.height > 0.6;
            let (kind, size, color) = if s.over < 0.45 {
                if !fresh_water || r > 0.55 || s.warmth < 0.3 || bloom < -0.15 {
                    continue;
                }
                (cover::REED, 1.3 + 0.7 * q, Color::rgb(112, 124, 70))
            } else if s.dry > 0.55 || green < 0.25 {
                // the desert and bare stone: a dry tuft here and there (the pebbles are rocks.rs's)
                if r < 0.05 * (1.0 - s.barren) * (1.0 - s.fresh) * smooth(0.2, 0.3, s.warmth) {
                    (cover::DRY, 0.45 + 0.35 * q, Color::rgb(168, 146, 92))
                } else {
                    continue;
                }
            } else if r > green {
                continue;
            } else if s.wood > 0.55 {
                let q2 = part(h1 ^ 0x9999);
                if q2 < 0.22 { (cover::FERN, 0.55 + 0.45 * q, Color::rgb(76, 98, 46)) }
                else if q2 < 0.235 { (cover::SHRUB, 1.2 + 0.7 * q, Color::rgb(82, 96, 52)) }
                else { continue }
            } else {
                // (the grass itself is fields.rs's: here what looks out of it)
                let q2 = part(h1 ^ 0x9999);
                let flowers = 0.32 * smooth(0.05, 0.35, bloom) * if s.wheat > 0.5 { 0.25 } else { 1.0 };
                if q2 < flowers {
                    let which = noise(at * 0.021, seed ^ 0x77);
                    (if which < -0.12 { cover::FLOWER_VIOLET } else if which < 0.12 { cover::FLOWER_WHITE } else { cover::FLOWER_YELLOW }, 0.30 + 0.12 * q, Color::rgb(98, 116, 56))
                } else {
                    continue
                }
            };
            // (a flower looks out of the grass, whose blades hide that it does not reach down)
            let lift = if kind == cover::FLOWER_VIOLET || kind == cover::FLOWER_WHITE || kind == cover::FLOWER_YELLOW { (meadow(s, at, seed) * (0.72 + 0.22 * r) - size).max(0.0) } else { 0.0 };
            plants.push(Plant { foot: (at - middle + at.unit() * lift).small(), size: size as f32, kind: kind as u8, turn: (h >> 11) as u8, rank: (h1 >> 13) as u8, color: color.scaled(0.86 + 0.28 * part(h1 ^ 0x2468) as f32) });
        }
    }
}

// How high the grass or the wheat stands at a place, metres: to the knee, to the hips in the hollows, short in the woods and where it is dry or cold.
fn meadow(s: &Site, at: D3, seed: u32) -> f64 {
    let rolls = noise(at * 0.035, seed ^ 0x3131) + 0.5 * noise(at * 0.11, seed ^ 0x3232);
    if s.wheat > 0.5 {
        return 1.02 + 0.10 * rolls;
    }
    (0.80 + 0.42 * rolls) * mix(1.0, 0.45, smooth(0.3, 0.7, s.wood)) * mix(1.0, 0.55, smooth(0.05, 0.5, s.dry)) * mix(0.5, 1.0, smooth(0.22, 0.42, s.warmth))
}

// The patches of blades of a finest square.
fn sward<O: Fn(f64, f64) -> (D3, usize), T: Fn(usize) -> f64>(key: Key, sites: &[Site], middle: D3, on: &O, steep: &T, seed: u32, out: &mut Vec<Sward>) {
    let step = 1.0 / fields::SIDE as f64;
    for j in 0..fields::SIDE {
        for i in 0..fields::SIDE {
            let h = cell_hash(key.face, key.x as i32 * fields::SIDE + i, key.y as i32 * fields::SIDE + j, seed ^ 0x77e1);
            let (h1, h2) = (next(h), next(next(h)));
            // (off their rows a little: from above one would see those)
            let (s, t) = ((i as f64 + 0.22 + 0.56 * part(h1 ^ 0x1717)) * step, (j as f64 + 0.22 + 0.56 * part(h2 ^ 0x2929)) * step);
            let (at, k) = on(s, t);
            let here = &sites[k];
            // (by the sea a strip of sand)
            let sandy = here.still > DRY && !here.lake;
            let over = if sandy { here.over - 1.5 - 1.6 * noise(at * 0.05, seed ^ 0x5a5a) } else { here.over };
            if over < 0.30 || steep(k) > 1.0 {
                continue;
            }
            let much = (1.0 - smooth(0.25, 0.60, here.dry)) * (1.0 - smooth(0.1, 0.5, here.barren)) * (1.0 - smooth(0.05, 0.35, here.fresh)) * smooth(0.2, 0.3, here.warmth) * mix(1.0, 0.30, smooth(0.45, 0.75, here.wood)) * smooth(0.2, 1.4, over) * smooth(1.0, 0.6, steep(k));
            if much < 0.04 {
                continue;
            }
            // the patch lies along the square's own lines, or across them: a quarter turn, two, three
            let up = at.unit();
            let (e, n) = up.ground();
            let along = on(s + 0.2 * step, t).0 - on(s - 0.2 * step, t).0;
            let turn = fang::math::atan2(along.dot(n) as f32, along.dot(e) as f32) / fang::math::TWO_PI + 1.0;
            let turn = (((turn - turn.floor()) * 256.0) as u32 + 64 * (h >> 14 & 3)) as u8;
            let a = turn as f32 * (fang::math::TWO_PI / 256.0);
            let (c, z) = (fang::math::cos(a) as f64, fang::math::sin(a) as f64);
            // how the ground rises along the two, from a corner of the mesh to the next
            let (p, q) = (on((s + step).min(1.0), t).0 - on((s - step).max(0.0), t).0, on(s, (t + step).min(1.0)).0 - on(s, (t - step).max(0.0)).0);
            let g = p.cross(q).unit();
            let g = if g.dot(up) < 0.0 { -g } else { g };
            let rise = |d: D3| -g.dot(d) / g.dot(up).max(0.2);
            let told = |v: f64| (128.0 + (v / fields::LEAN as f64).max(-1.0).min(1.0) * 127.0) as u8;
            let wheat = here.wheat > 0.5 + 0.12 * (part(h1) - 0.5);
            let kind = if wheat { fields::WHEAT } else { fields::GRASS };
            out.push(Sward {
                foot: (at - middle).small(), tall: (meadow(here, at, seed) * (0.92 + 0.16 * part(h2))) as f32, lean: [told(rise(e * c + n * z)), told(rise(n * c - e * z))], kind: kind as u8, turn: turn,
                rank: (h1 >> 13) as u8, much: (much * if wheat { 170.0 } else { 255.0 }) as u8, color: fields::tone(kind, at, here.dry),
            });
        }
    }
}

fn out_trunk(out: &mut Shape, foot: Vec3, up: Vec3, a: Vec3, b: Vec3, tall: f32, to: f32, c: Color, h: u32) {
    out.turned(foot, up, a, b, (tall, tall), &[ring(0.0, 0.016, shade(c, 0.8)), ring(to, 0.011, c)], 3, 0.0, h, false, PLAIN);
}

fn cactus(out: &mut Shape, foot: Vec3, up: Vec3, a: Vec3, b: Vec3, tall: f32, h: u32) {
    let (low, high) = (shade(CACTUS, 0.75), shade(CACTUS, 1.15));
    out.turned(foot, up, a, b, (tall, 0.30), &[ring(0.0, 0.8, low), ring(0.5, 1.0, CACTUS), ring(0.93, 0.9, high), ring(1.0, 0.0, high)], 7, 0.05, h, false, PLAIN);
    for k in 0..2 {
        if (h >> (9 + k)) & 1 == 0 {
            continue;
        }
        let way = if k == 0 { a } else { -a };
        let at = foot + up * (tall * (0.38 + 0.14 * k as f32));
        let elbow = way * 0.75;
        out.turned(at, (elbow + up * 0.1).normalized(), b, up, (0.8, 0.20), &[ring(0.0, 1.0, CACTUS), ring(1.0, 1.0, CACTUS)], 6, 0.0, h, false, PLAIN);
        out.turned(at + elbow - up * 0.05, up, a, b, (tall * 0.36, 0.21), &[ring(0.0, 1.0, CACTUS), ring(0.9, 0.95, high), ring(1.0, 0.0, high)], 6, 0.04, h, false, PLAIN);
    }
}
