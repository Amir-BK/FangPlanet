// The water of the sea and the lakes as a skin of its own over the bed: as level as water is, on the corners of the ground's own triangles, so that how deep it is
// comes out right at every dot and the shore is where the two meet. A corner also says how long a wave takes from there to the beach and from where it comes;
// waves.glsl raises it, sea.frag gives it its looks.

use fangvk::mesh::Vertex;

use crate::d3::D3;
use crate::ground::{Planet, Site};
use crate::shape::Shape;
use crate::waters::DRY;

const DEEP: [f64; 2] = [64.0, 400.0]; // metres: depths are told up to this, on fine squares and on coarse ones, where a side may go down a hundred metres from one corner to the next (sea.vert has the same)
const LATE: f64 = 256.0; // seconds
pub const CLIMBS: f64 = 1.3; // so far up a beach the water may come

#[derive(Clone, Copy)]
struct Corner {
    at: D3,
    deep: f64,
    time: f64,
    told: [f64; 4],
}

fn half(a: &Corner, b: &Corner) -> Corner {
    let m = |x: f64, y: f64| (x + y) * 0.5;
    Corner { at: (a.at + b.at) * 0.5, deep: m(a.deep, b.deep), time: m(a.time, b.time), told: [m(a.told[0], b.told[0]), m(a.told[1], b.told[1]), m(a.told[2], b.told[2]), m(a.told[3], b.told[3])] }
}

fn vertex(c: &Corner, middle: D3, deepest: f64) -> Vertex {
    let w = |v: f64| ((v.max(-1.0).min(1.0) * 32767.0) as i16).to_le_bytes();
    let (a, b) = (w(c.deep / deepest), w(c.time / LATE));
    let byte = |v: f64| (v.max(0.0).min(1.0) * 255.0 + 0.5) as u8;
    let p = (c.at - middle).small();
    Vertex { pos: [p.x, p.y, p.z], normal: [a[0] as i8, a[1] as i8, b[0] as i8, b[1] as i8], color: [byte(c.told[0]), byte(c.told[1]), byte(c.told[2]), byte(c.told[3])] }
}

// `sites`: of the square's corners and one more all round, `side` in a row; `apart`: metres between them. `fine`: each square of the skin in four.
pub fn build(planet: &Planet, sites: &[Site], bed: &[D3], side: usize, apart: f64, radius: f64, middle: D3, fine: bool, out: &mut Shape) {
    let waters = match planet.waters {
        Some(w) => w,
        None => return,
    };
    let wide = side - 2;
    let quads = wide - 1;
    let deepest = DEEP[if apart < 6.5 { 0 } else { 1 }];
    for lake in [false, true] {
        // the level of the water at a corner: its own, or on land beyond the water's reach that of the corner beside it, for the skin goes on into the bank
        // (where the land beyond lies lower than the water a sill holds it back, and there it ends)
        let still = |i: usize, j: usize| {
            let own = |x: usize, y: usize| { let s = &sites[y * side + x]; if s.still > DRY && s.lake == lake { Some(s.still) } else { None } };
            if let Some(h) = own(i + 1, j + 1) {
                return Some(h);
            }
            let mut beside: Option<f64> = None;
            for y in j..j + 3 {
                for x in i..i + 3 {
                    beside = match (own(x, y), beside) { (Some(a), Some(b)) => Some(a.max(b)), (a, b) => a.or(b) };
                }
            }
            beside.filter(|h| sites[(j + 1) * side + i + 1].height > *h)
        };
        let level: Vec<Option<f64>> = (0..wide * wide).map(|k| still(k % wide, k / wide)).collect();
        let climbs = if lake { 0.3 } else { CLIMBS };
        let deep = |i: usize, j: usize| level[j * wide + i].unwrap_or(DRY) - sites[(j + 1) * side + i + 1].height;
        let used = |i: usize, j: usize| {
            let all = [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)];
            all.iter().all(|c| level[c.1 * wide + c.0].is_some()) && all.iter().any(|c| deep(c.0, c.1) > -climbs)
        };
        let mut corners: Vec<Option<Corner>> = vec![None; wide * wide];
        for j in 0..quads {
            for i in 0..quads {
                if !used(i, j) {
                    continue;
                }
                for (x, y) in [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)] {
                    if corners[y * wide + x].is_none() {
                        let k = (y + 1) * side + x + 1;
                        let (s, d) = (&sites[k], bed[k].unit());
                        let still = level[y * wide + x].unwrap_or(s.still);
                        let deep = still - s.height;
                        let (e, n) = d.ground();
                        let shore = waters.shore(d);
                        let near = !lake && apart < 20.0;
                        let way = if near { shore.away } else { D3::ZERO };
                        // (the first number: a lake up to 0.45, the sea from 0.55 on, and in each how open it is)
                        let kind = if lake { 0.45 * shore.open } else { 0.55 + 0.45 * shore.open };
                        corners[y * wide + x] = Some(Corner { at: d * (radius + still), deep: deep, time: if lake { LATE } else { shore.time }, told: [kind, 0.5 + 0.5 * way.dot(e), 0.5 + 0.5 * way.dot(n), s.warmth] });
                    }
                }
            }
        }
        // the corners of the skin, and in which of them it is
        let times = if fine { 2 } else { 1 };
        let many = quads * times + 1;
        let mut index = vec![u32::MAX; many * many];
        let of = |x: usize, y: usize| corners[y * wide + x];
        for j in 0..quads {
            for i in 0..quads {
                let (a, b, c, d) = match (used(i, j), of(i, j), of(i + 1, j), of(i, j + 1), of(i + 1, j + 1)) {
                    (true, Some(a), Some(b), Some(c), Some(d)) => (a, b, c, d),
                    _ => continue,
                };
                let mut put = |x: usize, y: usize, v: Corner| {
                    let k = (j * times + y) * many + i * times + x;
                    if index[k] == u32::MAX {
                        index[k] = out.verts.len() as u32;
                        out.verts.push(vertex(&v, middle, deepest));
                    }
                    index[k]
                };
                // the same triangles as the ground has (patch.rs): a, b, d and a, d, c
                if fine {
                    let m = half(&a, &d);
                    let (ab, bd, ac, cd) = (half(&a, &b), half(&b, &d), half(&a, &c), half(&c, &d));
                    let (a, b, c, d, m) = (put(0, 0, a), put(2, 0, b), put(0, 2, c), put(2, 2, d), put(1, 1, m));
                    let (ab, bd, ac, cd) = (put(1, 0, ab), put(2, 1, bd), put(0, 1, ac), put(1, 2, cd));
                    out.index.extend_from_slice(&[a, ab, m, ab, b, bd, ab, bd, m, m, bd, d, a, m, ac, ac, m, cd, ac, cd, c, m, d, cd]);
                } else {
                    let (a, b, c, d) = (put(0, 0, a), put(1, 0, b), put(0, 1, c), put(1, 1, d));
                    out.index.extend_from_slice(&[a, b, d, a, d, c]);
                }
            }
        }
        // out at sea a skirt round the edge, straight down: the waves of a neighbour on another level are not quite these
        for s in 0..4 {
            for k in 1..wide {
                let at = |k: usize| match s { 0 => (k, 0), 1 => (k, wide - 1), 2 => (0, k), _ => (wide - 1, k) };
                let (p, q) = (at(k - 1), at(k));
                if let (Some(a), Some(b)) = (of(p.0, p.1), of(q.0, q.1)) {
                    let n = match s { 0 => (k - 1, 0), 1 => (k - 1, wide - 2), 2 => (0, k - 1), _ => (wide - 2, k - 1) };
                    if a.deep < 8.0 || b.deep < 8.0 || !used(n.0, n.1) {
                        continue;
                    }
                    let first = out.verts.len() as u32;
                    for c in [a, b] {
                        let low = Corner { at: c.at - c.at.unit() * (0.6 + 0.02 * apart), ..c };
                        out.verts.push(vertex(&c, middle, deepest));
                        out.verts.push(vertex(&low, middle, deepest));
                    }
                    out.index.extend_from_slice(&[first, first + 1, first + 3, first, first + 3, first + 2]);
                }
            }
        }
    }
}
