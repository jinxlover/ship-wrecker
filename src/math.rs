use std::ops::*;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct V3 { pub x: f32, pub y: f32, pub z: f32 }
pub const fn v(x: f32, y: f32, z: f32) -> V3 { V3 { x, y, z } }
pub const ZERO: V3 = v(0.0, 0.0, 0.0);

impl Add for V3 { type Output = V3; fn add(self, o: V3) -> V3 { v(self.x + o.x, self.y + o.y, self.z + o.z) } }
impl Sub for V3 { type Output = V3; fn sub(self, o: V3) -> V3 { v(self.x - o.x, self.y - o.y, self.z - o.z) } }
impl Mul<f32> for V3 { type Output = V3; fn mul(self, s: f32) -> V3 { v(self.x * s, self.y * s, self.z * s) } }
impl Neg for V3 { type Output = V3; fn neg(self) -> V3 { self * -1.0 } }
impl AddAssign for V3 { fn add_assign(&mut self, o: V3) { *self = *self + o } }
impl SubAssign for V3 { fn sub_assign(&mut self, o: V3) { *self = *self - o } }
impl MulAssign<f32> for V3 { fn mul_assign(&mut self, s: f32) { *self = *self * s } }
impl Index<usize> for V3 { type Output = f32; fn index(&self, i: usize) -> &f32 { match i { 0 => &self.x, 1 => &self.y, _ => &self.z } } }
impl IndexMut<usize> for V3 { fn index_mut(&mut self, i: usize) -> &mut f32 { match i { 0 => &mut self.x, 1 => &mut self.y, _ => &mut self.z } } }
impl V3 {
    pub fn dot(self, o: V3) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
    pub fn cross(self, o: V3) -> V3 { v(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x) }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn norm(self) -> V3 { let l = self.len(); if l > 1e-6 { self * (1.0 / l) } else { ZERO } }
    pub fn limit(self, m: f32) -> V3 { let l = self.len(); if l > m { self * (m / l) } else { self } }
    pub fn mulv(self, o: V3) -> V3 { v(self.x * o.x, self.y * o.y, self.z * o.z) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Q { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
pub const QI: Q = Q { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
impl Q {
    pub fn axis(a: V3, t: f32) -> Q { let s = (t * 0.5).sin(); Q { x: a.x * s, y: a.y * s, z: a.z * s, w: (t * 0.5).cos() } }
    /// Rotation that takes +z onto `d`.
    pub fn look(d: V3) -> Q {
        let z = v(0.0, 0.0, 1.0);
        let c = z.cross(d);
        let w = 1.0 + z.dot(d);
        if w < 1e-4 { return Q { x: 1.0, y: 0.0, z: 0.0, w: 0.0 }; }
        Q { x: c.x, y: c.y, z: c.z, w }.norm()
    }
    pub fn mul(self, b: Q) -> Q {
        let a = self;
        Q {
            w: a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z,
            x: a.w * b.x + a.x * b.w + a.y * b.z - a.z * b.y,
            y: a.w * b.y - a.x * b.z + a.y * b.w + a.z * b.x,
            z: a.w * b.z + a.x * b.y - a.y * b.x + a.z * b.w,
        }
    }
    pub fn norm(self) -> Q { let l = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt(); Q { x: self.x / l, y: self.y / l, z: self.z / l, w: self.w / l } }
    pub fn rot(self, p: V3) -> V3 { let u = v(self.x, self.y, self.z); let t = u.cross(p) * 2.0; p + t * self.w + u.cross(t) }
    pub fn inv(self, p: V3) -> V3 { Q { x: -self.x, y: -self.y, z: -self.z, w: self.w }.rot(p) }
    pub fn spin(self, w: V3, dt: f32) -> Q {
        let l = w.len();
        if l < 1e-5 { self } else { Q::axis(w * (1.0 / l), l * dt).mul(self).norm() }
    }
}

#[derive(Clone)]
pub struct Rng(pub u32);
impl Rng {
    pub fn f(&mut self) -> f32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5; (self.0 >> 8) as f32 / 16777216.0 }
    pub fn r(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
    pub fn dir(&mut self) -> V3 { loop { let p = v(self.r(-1.0, 1.0), self.r(-1.0, 1.0), self.r(-1.0, 1.0)); let l = p.len(); if l > 0.1 && l < 1.0 { return p * (1.0 / l); } } }
}

/// Ray against a box centred at the origin. Returns distance and face normal.
pub fn ray_box(o: V3, d: V3, h: V3) -> Option<(f32, V3)> {
    let (mut t0, mut t1, mut n) = (-1e9f32, 1e9f32, ZERO);
    for i in 0..3 {
        if d[i].abs() < 1e-7 { if o[i].abs() > h[i] { return None; } continue; }
        let s = if d[i] > 0.0 { 1.0 } else { -1.0 };
        let a = (-h[i] * s - o[i]) / d[i];
        let b = (h[i] * s - o[i]) / d[i];
        if a > t0 { t0 = a; n = ZERO; n[i] = -s; }
        t1 = t1.min(b);
    }
    if t0 > t1 || t0 < 0.0 { None } else { Some((t0, n)) }
}
pub fn ray_ellipsoid(o: V3, d: V3, h: V3) -> Option<(f32, V3)> {
    let i = v(1.0 / h.x, 1.0 / h.y, 1.0 / h.z);
    let (o2, d2) = (o.mulv(i), d.mulv(i));
    let (a, b, c) = (d2.dot(d2), o2.dot(d2), o2.dot(o2) - 1.0);
    let q = b * b - a * c;
    if q < 0.0 { return None; }
    let t = (-b - q.sqrt()) / a;
    if t < 0.0 { None } else { Some((t, (o2 + d2 * t).mulv(i).norm())) }
}

impl Q {
    pub fn conj(self) -> Q { Q { x: -self.x, y: -self.y, z: -self.z, w: self.w } }
    /// Rotation whose local axes are `x`, `y`, `z` (right-handed and unit length).
    pub fn axes(x: V3, y: V3, z: V3) -> Q {
        let t = x.x + y.y + z.z;
        let q = if t > 0.0 {
            let s = (t + 1.0).sqrt() * 2.0;
            Q { w: s * 0.25, x: (y.z - z.y) / s, y: (z.x - x.z) / s, z: (x.y - y.x) / s }
        } else if x.x > y.y && x.x > z.z {
            let s = (1.0 + x.x - y.y - z.z).sqrt() * 2.0;
            Q { w: (y.z - z.y) / s, x: s * 0.25, y: (y.x + x.y) / s, z: (z.x + x.z) / s }
        } else if y.y > z.z {
            let s = (1.0 + y.y - x.x - z.z).sqrt() * 2.0;
            Q { w: (z.x - x.z) / s, x: (y.x + x.y) / s, y: s * 0.25, z: (z.y + y.z) / s }
        } else {
            let s = (1.0 + z.z - x.x - y.y).sqrt() * 2.0;
            Q { w: (x.y - y.x) / s, x: (z.x + x.z) / s, y: (z.y + y.z) / s, z: s * 0.25 }
        };
        q.norm()
    }
    /// Local z along `z`, local y as close to `up` as it can be.
    pub fn frame(z: V3, up: V3) -> Q {
        let z = z.norm();
        let mut x = up.cross(z);
        if x.len() < 1e-3 { x = v(1.0, 0.0, 0.0).cross(z); }
        if x.len() < 1e-3 { x = v(0.0, 0.0, 1.0).cross(z); }
        let x = x.norm();
        Q::axes(x, z.cross(x), z)
    }
}
impl V3 {
    pub fn abs(self) -> V3 { v(self.x.abs(), self.y.abs(), self.z.abs()) }
    pub fn max(self, o: V3) -> V3 { v(self.x.max(o.x), self.y.max(o.y), self.z.max(o.z)) }
    pub fn min(self, o: V3) -> V3 { v(self.x.min(o.x), self.y.min(o.y), self.z.min(o.z)) }
    pub fn lerp(self, o: V3, t: f32) -> V3 { self + (o - self) * t }
    /// The part of this vector at right angles to the unit vector `n`.
    pub fn off(self, n: V3) -> V3 { self - n * self.dot(n) }
    /// Index of the axis with the largest size.
    pub fn main(self) -> usize { let a = self.abs(); if a.x >= a.y && a.x >= a.z { 0 } else if a.y >= a.z { 1 } else { 2 } }
}
pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
