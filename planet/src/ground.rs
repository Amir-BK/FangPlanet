// The ground of the planet: a pure function of the seed and a direction from the middle, so that any part of it can be made at any time, by any thread,
// in any fineness, and always comes out the same. Only the rivers and lakes are found once for the whole planet (waters.rs) and kept.
//
// The order is the planet's history:
//   1. continents, hills, ranges and tablelands
//   2. old craters: broad, shallow, their floors filled
//   3. erosion: gullies that run down whatever slope there is by then, so they cut the ranges and the walls of the old craters
//   4. young craters: deep, sharp, with a rim and rays, over all that is there
//   5. dunes, and the small roughness
//   6. rivers and lakes, in the valleys that there are by then (waters.rs)
// What grows follows from latitude, height and a noise of its own for moisture.

use fang::math;

use crate::d3::{mix, smooth, D3};
use crate::waters::{Waters, DRY};
use crate::worn::Worn;

pub const RADIUS: f64 = 6000.0; // metres; the sea stands at this height
pub const HIGHEST: f64 = 560.0; // nothing stands higher (Planet::check looks)
pub const LOWEST: f64 = -260.0;
const SLANT: f64 = 130.0; // how steep the beaches are: metres of height for 1 of the noise that the continents are made of

// What is known of one place.
#[derive(Clone, Copy)]
pub struct Site {
    pub over: f64, // metres above the nearest water, be it a river, a lake or the sea; below 0 under water
    pub stream: f64, // metres beyond the edge of a river, below 0 in it; 1000 where there is none
    pub still: f64, // the level of the sea or the lake that reaches here, metres above the sea, or waters.rs DRY
    pub lake: bool, // whether it is a lake
    pub raised: f64, // metres by which the steps of a tableland raise it
    pub dunes: f64, // how high the sand is heaped up, 0 to 1
    pub height: f64, // metres above the sea; under water the sea bed
    pub dry: f64,    // 1 desert
    pub wood: f64,   // 1 thick forest
    pub barren: f64, // 1 bare stone that has kept its craters
    pub fresh: f64,  // 1 bright stone thrown out by a young crater
    pub warmth: f64, // 0 snow lies, 1 the equator
    pub wheat: f64,  // 1 a field of it, or what has run wild of one
    pub hollow: f64, // 1 deep in a gully or a valley, -1 out on a ridge
}

#[derive(Clone, Copy)]
pub struct Crater {
    pub at: D3, // a unit vector
    pub radius: f64, // metres, to the rim
    pub old: bool,
}

#[derive(Clone, Copy)]
pub struct Planet {
    pub seed: u32,
    pub worn: Option<&'static Worn>, // none while it is being worn down
    pub waters: Option<&'static Waters>, // none while they are being found
}

pub fn hash(x: i32, y: i32, z: i32, s: u32) -> u32 {
    let mut h = s ^ (x as u32).wrapping_mul(0x8da6b343) ^ (y as u32).wrapping_mul(0xd8163841) ^ (z as u32).wrapping_mul(0xcb1ab31f);
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a2d39);
    h ^ (h >> 15)
}

// A number from 0 to 1 out of a hash, and the next hash.
pub fn part(h: u32) -> f64 {
    (h >> 8) as f64 / 16777216.0
}
pub fn next(h: u32) -> u32 {
    let h = (h ^ (h >> 16)).wrapping_mul(0x45d9f3b).wrapping_add(0x9e3779b9);
    (h ^ (h >> 15)).wrapping_mul(0x2c1b3c6d)
}

// A hash for whoever scatters things over a face of the cube.
pub fn cell_hash(face: u32, x: i32, y: i32, seed: u32) -> u32 {
    next(hash(x, y, face as i32, seed ^ 0x5bd1e995))
}

fn slope_at(h: u32, x: f64, y: f64, z: f64) -> f64 {
    // the twelve edges of a cube, as Perlin's improved noise has them
    let h = h & 15;
    let u = if h < 8 { x } else { y };
    let v = if h < 4 { y } else if h == 12 || h == 14 { x } else { z };
    (if h & 1 == 0 { u } else { -u }) + (if h & 2 == 0 { v } else { -v })
}

// Gradient noise, about -1 to 1, 0 on average.
pub fn noise(p: D3, s: u32) -> f64 {
    let (fx, fy, fz) = (p.x.floor(), p.y.floor(), p.z.floor());
    let (ix, iy, iz) = (fx as i32, fy as i32, fz as i32);
    let (x, y, z) = (p.x - fx, p.y - fy, p.z - fz);
    let ease = |t: f64| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (u, v, w) = (ease(x), ease(y), ease(z));
    let mut c = [0.0f64; 8];
    for i in 0..8 {
        let (a, b, d) = ((i & 1) as i32, ((i >> 1) & 1) as i32, ((i >> 2) & 1) as i32);
        let h = hash(ix.wrapping_add(a), iy.wrapping_add(b), iz.wrapping_add(d), s);
        c[i] = slope_at(h >> 7, x - a as f64, y - b as f64, z - d as f64);
    }
    let low = mix(mix(c[0], c[1], u), mix(c[2], c[3], u), v);
    let high = mix(mix(c[4], c[5], u), mix(c[6], c[7], u), v);
    mix(low, high, w)
}

// Several octaves, each twice as fine and half as strong. The sum is not scaled by how many there are: one more changes nothing of the rest.
pub fn octaves(p: D3, n: u32, s: u32) -> f64 {
    let mut sum = 0.0;
    let mut k = 1.0;
    let mut a = 0.5;
    for i in 0..n {
        sum += a * noise(p * k, s.wrapping_add(i.wrapping_mul(0x3c6ef372)));
        k *= 2.03;
        a *= 0.5;
    }
    sum * 1.6
}

// Sharp crests: where the noise passes through 0. A lower octave that is in a valley takes the finer ones away there.
fn crests(p: D3, n: u32, s: u32) -> f64 {
    let mut sum = 0.0;
    let mut k = 1.0;
    let mut a = 0.55;
    let mut keep = 1.0;
    for i in 0..n {
        // (round on top, over some ten metres: a crest as sharp as a knife is finer than the corners of the ground, and stands up from them in teeth)
        let x = noise(p * k, s.wrapping_add(i.wrapping_mul(0x1b873593))) * 1.5;
        let blunt = 0.030 * (1.0 + 0.9 * i as f64);
        let r = 1.0 - ((x * x + blunt * blunt).sqrt() - blunt).min(1.0);
        let r = r * r;
        sum += a * r * keep;
        keep = (r * 1.6).min(1.0);
        k *= 2.07;
        a *= 0.5;
    }
    sum
}

// One size of craters: a lattice of cells, a crater in some of them. A cell is 1 / `often` of the planet's radius wide.
#[derive(Clone, Copy)]
struct Kind {
    often: f64,
    least: f64, // radii, in cells
    most: f64,
    chance: f64,        // of a cell's having one, anywhere
    chance_barren: f64, // and where the ground is barren
    salt: u32,
}

const REACH: f64 = 2.2; // radii: what a crater throws out lies as far as this. most * REACH is under 0.75 cells, so 27 cells are enough to look at
const OLD: [Kind; 2] = [
    Kind { often: 3.1, least: 0.22, most: 0.34, chance: 0.5, chance_barren: 0.8, salt: 11 },
    Kind { often: 8.0, least: 0.18, most: 0.33, chance: 0.2, chance_barren: 0.6, salt: 12 },
];
const YOUNG: [Kind; 4] = [
    Kind { often: 4.3, least: 0.20, most: 0.33, chance: 0.10, chance_barren: 0.35, salt: 21 },
    Kind { often: 11.0, least: 0.16, most: 0.33, chance: 0.05, chance_barren: 0.45, salt: 22 },
    Kind { often: 31.0, least: 0.14, most: 0.33, chance: 0.015, chance_barren: 0.55, salt: 23 },
    Kind { often: 90.0, least: 0.14, most: 0.32, chance: 0.0, chance_barren: 0.6, salt: 24 },
];

impl Planet {
    // With its rivers and lakes, which are kept for as long as the program runs: every thread reads them.
    pub fn new(seed: u32) -> Planet {
        let young = Planet { seed: seed, worn: None, waters: None };
        let bare = Planet { worn: Some(Box::leak(Box::new(Worn::wear(&young)))), ..young };
        Planet { waters: Some(Box::leak(Box::new(Waters::find(&bare)))), ..bare }
    }

    fn salt(&self, k: u32) -> u32 {
        self.seed.wrapping_mul(0x9e3779b1) ^ k.wrapping_mul(0x85ebca6b)
    }

    // A place moved about a little, so that no border follows the lattice of a noise.
    fn stirred(&self, d: D3) -> D3 {
        let p = d * 1.9;
        d + D3::new(noise(p, self.salt(1)), noise(p, self.salt(2)), noise(p, self.salt(3))) * 0.22
    }

    fn barren(&self, q: D3) -> f64 {
        smooth(0.16, 0.36, noise(q * 1.55 + D3::new(7.3, 1.1, 4.7), self.salt(5)))
    }

    // How dry it is by nature: 0 rain, 1 none. Two belts beside the equator, broken by a noise.
    fn dryness(&self, d: D3, q: D3) -> f64 {
        let belt = 1.0 - ((d.y.abs() - 0.36) / 0.36).abs().min(1.0);
        smooth(0.42, 0.62, belt * 0.55 + 0.5 * noise(q * 1.7 + D3::new(3.1, 9.2, 0.4), self.salt(6)) + 0.16)
    }

    // The crater of a cell, if it has one.
    fn crater_of(&self, k: &Kind, x: i32, y: i32, z: i32) -> Option<(D3, f64, u32)> {
        let h = hash(x, y, z, self.salt(k.salt));
        let (h1, h2) = (next(h), next(next(h)));
        let p = D3::new(x as f64 + part(h), y as f64 + part(h1), z as f64 + part(h2));
        // only what is close to the surface: that leaves about one cell in two of those the surface goes through
        if (p.length() - k.often).abs() > 0.25 {
            return None;
        }
        let at = p.unit();
        let h3 = next(h2);
        let h4 = next(h3);
        let chance = mix(k.chance, k.chance_barren, self.barren(self.stirred(at)));
        if part(h3) >= chance {
            return None;
        }
        // small ones are more common than large ones
        let t = part(h4);
        Some((at, mix(k.least, k.most, t * t) / k.often * RADIUS, h4))
    }

    // Goes over the craters of a kind that reach the place d: calls `each` with the distance from the middle (metres), the crater, and its hash.
    fn near<F: FnMut(f64, &D3, f64, u32)>(&self, k: &Kind, d: D3, mut each: F) {
        let p = d * k.often;
        let (cx, cy, cz) = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
        for i in 0..27 {
            let (x, y, z) = (cx + i % 3 - 1, cy + (i / 3) % 3 - 1, cz + i / 9 - 1);
            // the nearest point of the cell to the sphere's surface: most cells are passed over without a hash
            let mid = D3::new(x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5).length();
            if (mid - k.often).abs() > 1.12 {
                continue;
            }
            if let Some((at, r, h)) = self.crater_of(k, x, y, z) {
                let far = (d - at).length() * RADIUS;
                if far < r * REACH {
                    each(far, &at, r, h);
                }
            }
        }
    }

    // The larger craters of the whole planet.
    pub fn craters(&self) -> Vec<Crater> {
        let mut out = Vec::new();
        for (k, old) in [(&OLD[0], true), (&YOUNG[0], false), (&YOUNG[1], false)] {
            let n = k.often as i32 + 2;
            for x in -n..n {
                for y in -n..n {
                    for z in -n..n {
                        if let Some((at, r, _)) = self.crater_of(k, x, y, z) {
                            out.push(Crater { at: at, radius: r, old: old });
                        }
                    }
                }
            }
        }
        out
    }

    // Steps 1 and 2: the land before the gullies. (height, how dry, how barren, by how much the steps of a tableland raise it)
    pub fn old_land(&self, d: D3) -> (f64, f64, f64, f64) {
        let q = self.stirred(d);
        let land = octaves(q * 1.45, 5, self.salt(7)) + 0.10;
        let barren = self.barren(q);
        let dry = self.dryness(d, q) * (1.0 - barren);
        // a shelf under water, a beach, and a rise behind it
        // (the beach goes through the water's edge with one slope: level there, it would be a flat of ponds)
        let soft = |x: f64, top: f64| top * x / (top + x);
        let mut h = if land < 0.0 { -soft(-land * SLANT, 16.0) - 28.0 * smooth(0.03, 0.14, -land) - 190.0 * smooth(0.08, 0.6, -land) } else { soft(land * SLANT, 9.0) + 58.0 * smooth(0.03, 0.5, land) };
        let inland = smooth(0.0, 0.12, land);
        // rolling hills, low on the plains and lowest in the desert
        let hilly = smooth(-0.25, 0.35, noise(q * 2.7 + D3::new(1.7, 6.1, 2.2), self.salt(8)));
        h += inland * octaves(d * 11.0, 4, self.salt(9)) * mix(20.0, 62.0, hilly) * mix(1.0, 0.45, dry);
        // ranges
        // (only their mass, with foothills round it: the ridges and the valleys are worn.rs's)
        let range = noise(q * 1.85 + D3::new(4.4, 0.3, 8.8), self.salt(10)) + 0.10 * hilly + 0.10 * noise(d * 9.0, self.salt(26));
        let range = (0.22 * smooth(-0.16, 0.16, range) + 0.78 * smooth(0.02, 0.44, range)) * smooth(0.02, 0.24, land);
        if range > 0.0 {
            h += range * mix(1.0, 0.55, barren) * 430.0 * (0.35 + 0.80 * crests(q * 3.7, 2, self.salt(13)));
        }
        // tablelands: in the desert what rises does so in steps
        let mut raised = 0.0;
        if dry > 0.0 && inland > 0.0 {
            let step = 46.0;
            let k = (h / step).floor();
            let f = h / step - k;
            let stepped = (k + smooth(0.36, 0.62, f)) * step;
            raised = (stepped - h) * dry * smooth(18.0, 60.0, h) * 0.9;
            h += raised;
        }
        // the old craters: shallow, with a floor that has been filled up and a rim that has come down
        for k in OLD.iter() {
            self.near(k, d, |far, _, r, hh| {
                let x = far / r * (1.0 + 0.10 * noise(d * (RADIUS / r * 1.7), hh));
                let depth = 0.21 * r.min(420.0);
                let bowl = -depth * (1.0 - smooth(0.55, 1.02, x));
                let rim = 0.40 * depth * (smooth(0.55, 1.0, x) * (1.0 - smooth(1.0, 1.9, x)));
                h += (bowl + rim) * smooth(-0.12, 0.05, land);
            });
        }
        (h, dry, barren, raised)
    }

    // And what wind and water have made of it in a long time (worn.rs).
    fn worn_land(&self, d: D3) -> (f64, f64, f64, f64) {
        let mut l = self.old_land(d);
        if let Some(w) = self.worn {
            l.0 += w.at(d);
        }
        l
    }

    // Step 3: how much the water has cut away. In every cell of a lattice lies a wave whose crests run down the slope; the waves of neighbouring cells
    // are blended. The slope that a coarser set of gullies makes bends the next finer one, so they branch. What lies between two gullies rises by as much as they cut: a top,
    // where nothing runs yet, stays as high as the land round it, and is no needle.
    // `sx` and `sy` is the slope along `e` and `n`, metres a metre.
    fn gullies(&self, d: D3, e: D3, n: D3, sx: f64, sy: f64, soft: f64) -> f64 {
        let (mut sx, mut sy) = (sx, sy);
        let mut cut = 0.0;
        let mut often = 92.0;
        let mut deep = 8.0 * soft;
        for i in 0..3u32 {
            let steep = (sx * sx + sy * sy).sqrt();
            let bite = smooth(0.05, 0.55, steep);
            if bite <= 0.0 {
                break;
            }
            let side = (e * (-sy) + n * sx) * (1.0 / steep);
            let p = d * often;
            let (cx, cy, cz) = (p.x.floor(), p.y.floor(), p.z.floor());
            let (mut all, mut wave, mut lean) = (0.0f64, 0.0f64, 0.0f64);
            for c in 0..27 {
                let (x, y, z) = (cx + (c % 3 - 1) as f64, cy + ((c / 3) % 3 - 1) as f64, cz + (c / 9 - 1) as f64);
                let h = hash(x as i32, y as i32, z as i32, self.salt(30 + i));
                let v = p - D3::new(x + 0.15 + 0.7 * part(h), y + 0.15 + 0.7 * part(next(h)), z + 0.15 + 0.7 * part(h.wrapping_mul(0x9e3779b1)));
                let far = v.dot(v);
                if far >= 1.3225 {
                    continue; // the reach of a cell, 1.15 squared: no further than the 27 cells go
                }
                let w = 1.0 - far / 1.3225;
                let w = w * w;
                let turn = (v.dot(side) * 1.35 + part(h ^ 0x5555)) as f32;
                all += w;
                wave += w * math::cos(turn * math::TWO_PI) as f64;
                lean += w * math::sin(turn * math::TWO_PI) as f64;
            }
            if all > 1.0e-6 {
                let (wave, lean) = (wave / all, lean / all);
                let a = deep * bite;
                cut -= a * 0.5 * wave;
                // the slope of what was cut, across the gully
                let g = -a * 0.5 * lean * 6.283 * 1.35 * often / RADIUS * 0.7;
                let (ex, ny) = (side.dot(e), side.dot(n));
                sx += g * ex;
                sy += g * ny;
            }
            often *= 2.15;
            deep *= 0.44;
        }
        cut
    }

    pub fn site(&self, d: D3) -> Site {
        self.site_for(d, 0.0)
    }

    // The same for corners that stand `apart` from each other, metres.
    pub fn site_for(&self, d: D3, apart: f64) -> Site {
        let mut s = self.bare(d);
        if let Some(w) = self.waters {
            let l = w.shape(d, s.height, apart);
            s.height = l.height.max(LOWEST).min(HIGHEST);
            s.over = l.over;
            s.stream = l.stream;
            s.still = l.still;
            s.lake = l.lake;
            s.wheat *= smooth(1.5, 3.5, l.over);
        }
        s
    }

    // What one stands on: the ground, or the water over it.
    pub fn floor(&self, d: D3) -> f64 {
        let s = self.site(d);
        s.height - s.over.min(0.0)
    }

    // The land before there is water on it.
    pub fn bare(&self, d: D3) -> Site {
        let (h0, dry, barren, raised) = self.worn_land(d);
        let (e, n) = d.ground();
        let mut h = h0;
        let mut steep = 1.0;
        if h0 > -12.0 {
            let step = 9.0;
            let hx = self.worn_land((d + e * (step / RADIUS)).unit()).0;
            let hy = self.worn_land((d + n * (step / RADIUS)).unit()).0;
            steep = ((hx - h0) * (hx - h0) + (hy - h0) * (hy - h0)).sqrt() / step;
            let soft = smooth(-12.0, 14.0, h0) * mix(1.0, 0.55, dry);
            h -= self.gullies(d, e, n, (hx - h0) / step, (hy - h0) / step, soft);
        }
        // steep ground is broken: crags and ledges, blocks some tens of metres wide and smaller
        let broken = smooth(0.42, 0.95, steep) * smooth(6.0, 24.0, h0) * mix(1.0, 0.35, dry);
        if broken > 0.0 {
            let w = d + D3::new(noise(d * 60.0, self.salt(27)), noise(d * 60.0, self.salt(28)), noise(d * 60.0, self.salt(29))) * (16.0 / RADIUS);
            let crag = |often: f64, k: u32| { let x = noise(w * often, self.salt(k)) * 1.5; 0.45 - (x * x + 0.006).sqrt().min(1.0) };
            h += broken * (15.0 * crag(66.0, 40) + 7.5 * crag(151.0, 41) + 3.6 * crag(340.0, 42));
        }
        // step 4
        let mut fresh = 0.0f64;
        for k in YOUNG.iter() {
            if k.often > 50.0 && barren <= 0.0 {
                continue;
            }
            self.near(k, d, |far, at, r, hh| {
                let x = far / r * (1.0 + 0.07 * noise(d * (RADIUS / r * 1.9), hh) + 0.03 * noise(d * (RADIUS / r * 6.0), hh ^ 77));
                let depth = (0.44 * r).min(34.0 + 0.17 * r);
                let rim = 0.24 * depth;
                let mut dh = if x < 1.0 {
                    // a bowl; large ones have a flat floor, terraces on the wall and a peak in the middle
                    let bowl = (x * x - 1.0) * (depth + rim) * 1.12 + rim;
                    let flat = -depth;
                    let mut b = bowl.max(flat + 0.12 * depth * x);
                    if r > 230.0 {
                        b += 0.42 * depth * (1.0 - smooth(0.0, 0.24, x + 0.10 * noise(d * (RADIUS / r * 7.0), hh ^ 5)));
                        let t = b / depth * 4.0;
                        b = mix(b, (t.floor() + smooth(0.2, 0.7, t - t.floor())) * depth * 0.25, 0.5 * smooth(0.5, 0.7, x) * (1.0 - smooth(0.88, 0.97, x)));
                    }
                    b
                } else {
                    rim / (x * x * x) * (1.0 - smooth(1.3, REACH, x))
                };
                // what lies about outside: hummocks close to the rim
                let out = smooth(0.9, 1.1, x) * (1.0 - smooth(1.2, REACH, x));
                dh += out * 0.05 * r.min(120.0) * noise(d * (RADIUS / r * 5.0), hh ^ 9);
                h += dh;
                // rays: bright and dark by the bearing alone
                let bearing = (d - *at).unit();
                let ray = smooth(-0.10, 0.35, noise(bearing * 5.0, hh ^ 3));
                let f = if x < 1.05 { 0.8 } else { (1.0 - smooth(1.0, REACH, x)) * mix(0.25, 1.0, ray) };
                fresh = fresh.max(f);
            });
        }
        // step 5
        let mut dunes = 0.0;
        let above = smooth(2.0, 14.0, h);
        if dry > 0.0 && above > 0.0 && fresh < 1.0 {
            // dunes: long waves across the wind with a gentle and a steep side, on level ground
            let w = d * 1.0 + D3::new(noise(d * 9.0, self.salt(14)), noise(d * 9.0, self.salt(15)), noise(d * 9.0, self.salt(16))) * 0.034 + D3::new(0.0, noise(d * 31.0, self.salt(23)) * 0.006, 0.0);
            // (an axis close to the planet's own: the waves of another would lie flat where it comes out of the ground, in the middle of a desert)
            let along = (w.x * 0.25 + w.y * 0.95 + w.z * 0.19) * 66.0;
            let t = along - along.floor();
            // (the crest stays an edge: the wind blows the sand up to it, and there it falls over)
            let shape = if t < 0.70 { let k = t / 0.70; k * (0.35 + 0.65 * k) } else { let k = (1.0 - t) / 0.30; k * (0.55 + 0.45 * k) };
            let sandy = smooth(0.5, 0.95, dry) * above * (1.0 - fresh) * smooth(-0.30, 0.05, noise(d * 6.5, self.salt(17)));
            dunes = sandy;
            h += sandy * shape * (15.0 + 9.0 * noise(d * 27.0, self.salt(18)));
        }
        h += (0.9 + 1.4 * barren) * octaves(d * 210.0, 3, self.salt(19)) * mix(0.10, 1.0, smooth(0.8, 7.0, h));

        let cold = d.y.abs() + 0.10 * noise(d * 5.0, self.salt(20));
        let warmth = (1.12 - 1.25 * cold * cold - h.max(0.0) / 900.0).max(0.0).min(1.0);
        // woods where there is rain, in patches with clearings; none on bare stone, in the desert, in the snow or by the water
        let q = self.stirred(d);
        let rain = noise(q * 2.4 + D3::new(5.5, 2.5, 7.5), self.salt(21)) + 0.45 * noise(d * 13.0, self.salt(22));
        let wood = smooth(-0.04, 0.12, rain) * (1.0 - smooth(0.0, 0.35, dry)) * (1.0 - smooth(0.0, 0.3, barren)) * (1.0 - smooth(0.05, 0.35, fresh)) * smooth(0.17, 0.27, warmth) * smooth(3.0, 9.0, h);
        // wheat on the gentle plains, in fields some hundred metres wide
        let open = (1.0 - smooth(0.02, 0.20, wood)) * (1.0 - smooth(0.0, 0.12, dry)) * (1.0 - smooth(0.0, 0.08, barren)) * (1.0 - smooth(0.0, 0.10, fresh)) * smooth(0.40, 0.48, warmth) * smooth(5.0, 9.0, h) * smooth(0.24, 0.13, steep);
        let wheat = if open > 0.0 { open * smooth(0.02, 0.07, noise(d * 17.0, self.salt(24)) + 0.12 * noise(d * 90.0, self.salt(25))) } else { 0.0 };
        Site { hollow: self.worn.map(|w| w.hollow(d)).unwrap_or(0.0), wheat: wheat, height: h.max(LOWEST).min(HIGHEST), over: h, stream: 1000.0, still: DRY, lake: false, raised: raised, dunes: dunes, dry: dry, wood: wood, barren: barren, fresh: fresh, warmth: warmth }
    }

    pub fn height(&self, d: D3) -> f64 {
        self.site(d).height
    }

    // Places spread evenly over the planet: the i-th of n.
    pub fn spread(i: usize, n: usize) -> D3 {
        let y = 1.0 - 2.0 * (i as f64 + 0.5) / n as f64;
        let r = (1.0 - y * y).max(0.0).sqrt();
        let turn = i as f64 * 0.38196601125010515;
        let a = ((turn - turn.floor()) as f32) * math::TWO_PI;
        D3::new(r * math::cos(a) as f64, y, r * math::sin(a) as f64)
    }

    // How much of everything there is, in numbers: what the thresholds above were set by.
    pub fn check(&self) -> Result<(), String> {
        let n = 40000;
        let mut heights: Vec<f64> = Vec::new();
        let mut steep: Vec<f64> = Vec::new();
        let (mut desert, mut wood, mut barren, mut snow, mut grass, mut fresh) = (0, 0, 0, 0, 0, 0);
        for i in 0..n {
            let d = Planet::spread(i, n);
            let s = self.site(d);
            if s.height <= 0.0 {
                continue;
            }
            heights.push(s.height);
            let t = self.height((d + d.ground().0 * (6.0 / RADIUS)).unit());
            steep.push((t - s.height).abs() / 6.0);
            fresh += (s.fresh > 0.3) as i32;
            if s.warmth < 0.2 {
                snow += 1;
            } else if s.barren > 0.5 {
                barren += 1;
            } else if s.dry > 0.5 {
                desert += 1;
            } else if s.wood > 0.5 {
                wood += 1;
            } else {
                grass += 1;
            }
        }
        let land = heights.len();
        heights.sort_by(|a, b| a.partial_cmp(b).unwrap());
        steep.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let of = |k: i32| k as f64 * 100.0 / land as f64;
        let q = |v: &Vec<f64>, p: f64| v[((v.len() - 1) as f64 * p) as usize];
        println!("seed {}: {:.0} % land; of the land: grass {:.0} %, forest {:.0} %, desert {:.0} %, bare stone {:.0} %, snow {:.0} %; under a young crater {:.0} %", self.seed, land as f64 * 100.0 / n as f64, of(grass), of(wood), of(desert), of(barren), of(snow), of(fresh));
        println!("height of the land, metres: half of it under {:.0}, nine tenths under {:.0}, the highest {:.0}", q(&heights, 0.5), q(&heights, 0.9), q(&heights, 1.0));
        println!("slope, metres a metre: half under {:.2}, nine tenths under {:.2}", q(&steep, 0.5), q(&steep, 0.9));
        let c = self.craters();
        println!("craters over about 100 m: {} old, {} young", c.iter().filter(|x| x.old).count(), c.iter().filter(|x| !x.old).count());
        for (name, k) in [("grass", grass), ("forest", wood), ("desert", desert), ("bare stone", barren), ("snow", snow)] {
            if of(k) < 3.0 {
                return Err(format!("seed {} has hardly any {}", self.seed, name));
            }
        }
        if q(&heights, 1.0) >= HIGHEST {
            return Err("the highest mountain is cut off: raise HIGHEST".to_string());
        }
        Ok(())
    }
}
