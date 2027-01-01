// The hull's sections (SPEC.md 3): what its skin is at every place. The windows, the trim and the cabin measure by it too.

use fang::math::{cos, sin, Vec3, TWO_PI};

use crate::kit::{curve, pow, v3};

// z, half-width, belly, height of the widest point, crown, how square the upper and the lower half are.
pub const HULL: [[f32; 7]; 26] = [
    [-10.00, 0.000, 1.400, 1.400, 1.400, 2.00, 2.00],
    [-9.94, 0.360, 1.250, 1.410, 1.490, 2.00, 2.00],
    [-9.78, 0.630, 1.100, 1.420, 1.570, 2.05, 2.05],
    [-9.48, 0.880, 0.940, 1.470, 1.730, 2.10, 2.15],
    [-9.05, 1.130, 0.810, 1.550, 2.030, 2.22, 2.34],
    [-8.60, 1.310, 0.740, 1.660, 2.490, 2.40, 2.55],
    [-8.10, 1.480, 0.710, 1.800, 3.060, 2.72, 2.85],
    [-7.50, 1.660, 0.700, 1.960, 3.670, 3.30, 3.15],
    [-7.00, 1.780, 0.700, 2.080, 3.840, 3.40, 3.22],
    [-6.50, 1.890, 0.700, 2.160, 3.930, 3.45, 3.30],
    [-5.75, 2.020, 0.710, 2.230, 4.010, 3.52, 3.45],
    [-4.60, 2.170, 0.720, 2.290, 4.080, 3.62, 3.55],
    [-3.90, 2.240, 0.730, 2.300, 4.100, 3.68, 3.65],
    [-3.00, 2.310, 0.740, 2.310, 4.110, 3.75, 3.73],
    [-1.80, 2.340, 0.750, 2.320, 4.100, 3.78, 3.80],
    [0.00, 2.340, 0.760, 2.330, 4.060, 3.80, 3.84],
    [1.75, 2.310, 0.770, 2.340, 4.000, 3.88, 3.92],
    [2.20, 2.290, 0.770, 2.340, 3.980, 3.92, 3.98],
    [3.20, 2.230, 0.780, 2.330, 3.940, 3.97, 4.00],
    [4.50, 2.170, 0.790, 2.310, 3.900, 4.00, 4.00],
    [5.40, 2.120, 0.800, 2.300, 3.860, 4.10, 4.08],
    [6.12, 2.070, 0.820, 2.290, 3.820, 4.20, 4.13],
    [6.32, 2.030, 0.850, 2.290, 3.780, 4.24, 4.20],
    [6.40, 1.960, 0.910, 2.290, 3.720, 4.32, 4.32],
    [6.41, 1.960, 0.910, 2.290, 3.720, 4.32, 4.32],
    [6.42, 1.960, 0.910, 2.290, 3.720, 4.32, 4.32],
];

#[derive(Clone, Copy)]
pub struct Section {
    pub w: f32,
    pub b: f32,
    pub m: f32,
    pub c: f32,
    pub nu: f32,
    pub nl: f32,
}

// The section of a loft (a table like HULL) at z.
pub fn section(table: &[[f32; 7]], z: f32) -> Section {
    let k = |j: usize| {
        // only the neighbours matter
        let mut i = 0;
        while i + 2 < table.len() && z > table[i + 1][0] {
            i += 1;
        }
        let from = if i > 0 { i - 1 } else { 0 };
        let to = (i + 3).min(table.len());
        let mut near = [(0.0f32, 0.0f32); 4];
        for (n, row) in table[from..to].iter().enumerate() {
            near[n] = (row[0], row[j]);
        }
        curve(&near[..to - from], z)
    };
    Section { w: k(1), b: k(2), m: k(3), c: k(4), nu: k(5), nl: k(6) }
}

impl Section {
    // The place on the skin at an angle from the right over the crown.
    pub fn at(&self, a: f32, z: f32) -> Vec3 {
        let (c, s) = (cos(a), sin(a));
        let (n, h) = if s >= 0.0 { (self.nu, self.c - self.m) } else { (self.nl, self.m - self.b) };
        let p = |v: f32| if v < 0.0 { -pow(-v, 2.0 / n) } else { pow(v, 2.0 / n) };
        v3(self.w * p(c), self.m + h * p(s), z)
    }

    // How wide the skin is at a height (half of it).
    pub fn half(&self, y: f32) -> f32 {
        let (n, h) = if y >= self.m { (self.nu, self.c - self.m) } else { (self.nl, self.m - self.b) };
        let t = ((y - self.m) / h.max(1.0e-5)).abs().min(1.0);
        self.w * pow(1.0 - pow(t, n), 1.0 / n)
    }

    // The place on the skin that is the part `t` (0 to 1) of the way round, counted from the keel on the right side up over the crown and down the left: even steps.
    pub fn round(&self, t: f32, z: f32) -> Vec3 {
        // (the angle moves slowly where the section turns its corners)
        let a = t * TWO_PI - TWO_PI * 0.25;
        let q = 4.0 * a;
        self.at(a - 0.10 * (self.nu.min(4.0) - 2.0) * sin(q) * -0.5, z)
    }
}

// The hull's own half-width at a height: for whatever is mounted on it.
pub fn hull_half(y: f32, z: f32) -> f32 {
    section(&HULL, z).half(y)
}
// The crown at a distance from the middle line.
pub fn hull_top(x: f32, z: f32) -> f32 {
    let s = section(&HULL, z);
    let t = (x / s.w.max(1.0e-5)).abs().min(1.0);
    s.m + (s.c - s.m) * pow(1.0 - pow(t, s.nu), 1.0 / s.nu)
}

// The engines' sections round x = 3.15 (SPEC.md 5.1); u = |x| - 3.15.
pub const ENGINE_X: f32 = 3.15;
pub const NACELLE: [[f32; 7]; 18] = [
    [1.750, 0.795, 1.695, 2.490, 3.285, 2.00, 2.00],
    [1.795, 0.870, 1.605, 2.490, 3.375, 2.00, 2.00],
    [1.900, 0.945, 1.490, 2.490, 3.495, 2.05, 2.05],
    [2.100, 0.982, 1.390, 2.495, 3.605, 2.12, 2.10],
    [2.400, 1.000, 1.305, 2.500, 3.705, 2.20, 2.20],
    [2.850, 1.000, 1.245, 2.510, 3.760, 2.30, 2.33],
    [3.400, 0.995, 1.225, 2.520, 3.790, 2.40, 2.43],
    [4.000, 0.992, 1.245, 2.525, 3.785, 2.46, 2.44],
    [4.750, 0.988, 1.290, 2.520, 3.755, 2.44, 2.40],
    [5.500, 0.985, 1.345, 2.510, 3.700, 2.36, 2.32],
    [6.200, 0.980, 1.395, 2.500, 3.645, 2.28, 2.25],
    [6.850, 0.973, 1.440, 2.485, 3.570, 2.20, 2.18],
    [7.350, 0.960, 1.490, 2.475, 3.485, 2.12, 2.10],
    [7.850, 0.935, 1.530, 2.465, 3.415, 2.06, 2.06],
    [8.250, 0.910, 1.555, 2.460, 3.365, 2.00, 2.00],
    [8.500, 0.895, 1.565, 2.460, 3.355, 2.00, 2.00],
    [8.650, 0.875, 1.585, 2.460, 3.335, 2.00, 2.00],
    [8.950, 0.815, 1.645, 2.460, 3.275, 2.00, 2.00],
];

// The openings. Each is a closed outline; `kit::inside_of(&outline, a, b)` says how far a place is inside it, in metres. Whatever meets there (skin, glass, frame, the
// cabin's reveal) is made from the same outline, so that it fits.

// The windshield from the side: (z, y). Ahead of the brow it goes on over the crown to the other side, so its outline lies over the skin there.
pub fn windshield() -> Vec<(f32, f32)> {
    let low = [(-9.48, 1.730), (-9.30, 1.685), (-9.05, 1.655), (-8.60, 1.665), (-8.10, 1.700), (-7.80, 1.735), (-7.55, 1.755), (-7.00, 1.795), (-6.50, 1.835), (-5.75, 1.880), (-4.60, 1.940), (-3.90, 1.980)];
    let mut out: Vec<(f32, f32)> = Vec::new();
    for i in 0..56 {
        let z = -9.48 + i as f32 / 56.0 * 5.58;
        out.push((z, curve(&low, z)));
    }
    let back = [(-3.90, 1.980), (-3.78, 2.000), (-3.65, 2.135), (-3.28, 3.170), (-3.26, 3.315), (-3.36, 3.420), (-3.53, 3.440)];
    // along the back edge, rounded
    for i in 0..back.len() - 1 {
        for k in 0..6 {
            let t = k as f32 / 6.0;
            let g = |i: i32| back[i.max(0).min(back.len() as i32 - 1) as usize];
            let (a, b, c, d) = (g(i as i32 - 1), g(i as i32), g(i as i32 + 1), g(i as i32 + 2));
            let one = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
            out.push((one(a.0, b.0, c.0, d.0), one(a.1, b.1, c.1, d.1)));
        }
    }
    // the brow, forward, and up over the crown
    let brow = [(-7.55, 3.540), (-7.00, 3.500), (-6.50, 3.475), (-5.75, 3.455), (-4.60, 3.440), (-3.90, 3.435), (-3.53, 3.440)];
    for i in 0..40 {
        let z = -3.53 - i as f32 / 40.0 * 3.95;
        out.push((z, curve(&brow, z)));
    }
    out.extend_from_slice(&[(-7.48, 3.536), (-7.56, 3.545), (-7.63, 3.575), (-7.69, 3.64), (-7.73, 3.74), (-7.76, 3.90), (-7.90, 4.20), (-9.20, 4.20), (-9.60, 3.00), (-9.58, 1.95), (-9.54, 1.80)]);
    out
}

// The pane over the pilot's head, from above: (x, z), both sides.
pub fn skylight() -> Vec<(f32, f32)> {
    let half = [(0.0, -7.30), (0.28, -7.18), (0.43, -6.90), (0.49, -6.30), (0.50, -5.50), (0.45, -5.12), (0.32, -4.99), (0.0, -4.94)];
    let mut all: Vec<(f32, f32)> = half.to_vec();
    for p in half[1..7].iter().rev() {
        all.push((-p.0, p.1));
    }
    crate::kit::outline(&all, 6)
}

// The lounge's windows from the side: (z, y), the same on both.
pub fn lounge_window() -> Vec<(f32, f32)> {
    // four straight sides and round corners: (z, y, radius)
    crate::kit::cornered(&[(-3.036, 2.022, 0.13), (1.695, 2.112, 0.22), (1.745, 3.236, 0.28), (-2.580, 3.312, 0.26)], 8)
}

// The cargo hatch in the transom at z = 6.40, from behind: (x, y). The corners have a radius of 0.245 above and 0.055 below.
pub fn hatch() -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    for (cx, cy, r, from) in [(1.05 - 0.245, 3.35 - 0.245, 0.245, 0.0f32), (-1.05 + 0.245, 3.35 - 0.245, 0.245, 1.0), (-1.05 + 0.055, 1.15 + 0.055, 0.055, 2.0), (1.05 - 0.055, 1.15 + 0.055, 0.055, 3.0)] {
        for i in 0..9 {
            let a = (from + i as f32 / 8.0) * TWO_PI * 0.25;
            out.push((cx + r * cos(a), cy + r * sin(a)));
        }
    }
    out
}

// The bays of the legs, from below: (x, z). The nose's in the belly, and the right one in the engine's underside (the left is its mirror image).
pub fn nose_bay() -> Vec<(f32, f32)> {
    crate::kit::round_rect(0.0, -6.91, 0.88, 2.18, 0.07, 5)
}
pub fn main_bay() -> Vec<(f32, f32)> {
    crate::kit::round_rect(2.75, 3.67, 0.94, 2.50, 0.07, 5)
}
