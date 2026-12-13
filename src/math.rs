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

#[derive(Clone, Copy, Debug)]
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
