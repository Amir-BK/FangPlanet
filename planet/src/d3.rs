// Three numbers of 64 bits: places on the planet. What goes to the card is f32 and told from the camera (Streamer::draws), so nothing trembles.

use fang::math::Vec3;
use std::ops::{Add, Mul, Neg, Sub};

#[derive(Clone, Copy)]
pub struct D3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl D3 {
    pub const ZERO: D3 = D3 { x: 0.0, y: 0.0, z: 0.0 };
    pub fn new(x: f64, y: f64, z: f64) -> D3 {
        D3 { x: x, y: y, z: z }
    }
    pub fn of(v: Vec3) -> D3 {
        D3 { x: v.x as f64, y: v.y as f64, z: v.z as f64 }
    }
    pub fn small(self) -> Vec3 {
        Vec3::new(self.x as f32, self.y as f32, self.z as f32)
    }
    pub fn dot(self, o: D3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: D3) -> D3 {
        D3 { x: self.y * o.z - self.z * o.y, y: self.z * o.x - self.x * o.z, z: self.x * o.y - self.y * o.x }
    }
    pub fn length(self) -> f64 {
        self.dot(self).sqrt()
    }
    pub fn unit(self) -> D3 {
        let l = self.length();
        if l < 1.0e-30 {
            return D3::new(0.0, 1.0, 0.0);
        }
        self * (1.0 / l)
    }
    // Two directions along the ground at the place `self` (a unit vector): east and north, or any two at the poles.
    pub fn ground(self) -> (D3, D3) {
        let axis = if self.y.abs() > 0.999 { D3::new(1.0, 0.0, 0.0) } else { D3::new(0.0, 1.0, 0.0) };
        let east = axis.cross(self).unit();
        (east, self.cross(east))
    }
}

impl Add for D3 {
    type Output = D3;
    fn add(self, o: D3) -> D3 {
        D3 { x: self.x + o.x, y: self.y + o.y, z: self.z + o.z }
    }
}
impl Sub for D3 {
    type Output = D3;
    fn sub(self, o: D3) -> D3 {
        D3 { x: self.x - o.x, y: self.y - o.y, z: self.z - o.z }
    }
}
impl Mul<f64> for D3 {
    type Output = D3;
    fn mul(self, k: f64) -> D3 {
        D3 { x: self.x * k, y: self.y * k, z: self.z * k }
    }
}
impl Neg for D3 {
    type Output = D3;
    fn neg(self) -> D3 {
        D3 { x: -self.x, y: -self.y, z: -self.z }
    }
}

// 0 below a, 1 above b, smooth between.
pub fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).max(0.0).min(1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
