//! Convex pieces that parts are made of. The same pieces drive collision, the laser and the visible model.
use crate::math::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Form {
    Box,
    /// A flat plate, thin along y. Its two z ends are parallel; the x sides may slant.
    /// The numbers are the x of the left and right side at -z, then at +z.
    Plate([f32; 4]),
    /// Along z, with a radius at -z and one at +z.
    Cone(f32, f32),
    Ball,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Prim {
    pub pos: V3, pub rot: Q, pub half: V3, pub form: Form,
    /// Slanted cuts through a plate, each a line [x, z, d] across its face: what lies past it is gone. Unused ones are zero.
    pub clip: [[f32; 3]; 4],
}

impl Prim {
    pub fn new(form: Form, half: V3) -> Prim { Prim { pos: ZERO, rot: QI, half, form, clip: [[0.0; 3]; 4] } }
    pub fn clips(&self) -> impl Iterator<Item = [f32; 3]> + '_ { self.clip.iter().copied().filter(|c| c[0] != 0.0 || c[1] != 0.0) }
    pub fn clipped(&self) -> bool { self.clips().next().is_some() }
    /// Corners of a plate as (x, z), going round, with every cut taken off.
    pub fn outline(&self) -> Vec<(f32, f32)> {
        let h = self.half;
        let e = if let Form::Plate(e) = self.form { e } else { [-h.x, h.x, -h.x, h.x] };
        let mut p = vec![(e[0], -h.z), (e[1], -h.z), (e[3], h.z), (e[2], h.z)];
        for c in self.clips() {
            let far = |q: &(f32, f32)| q.0 * c[0] + q.1 * c[1] - c[2];
            let mut o = vec![];
            for i in 0..p.len() {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                let (x, y) = (far(&a), far(&b));
                if x <= 0.0 { o.push(a); }
                if (x < 0.0 && y > 0.0) || (x > 0.0 && y < 0.0) { let t = x / (x - y); o.push((mix(a.0, b.0, t), mix(a.1, b.1, t))); }
            }
            p = o;
        }
        p
    }
    pub fn area(p: &[(f32, f32)]) -> f32 { (0..p.len()).map(|i| { let (a, b) = (p[i], p[(i + 1) % p.len()]); a.0 * b.1 - b.0 * a.1 }).sum::<f32>().abs() * 0.5 }
    pub fn at(mut self, p: V3, q: Q) -> Prim { self.pos = p; self.rot = q; self }
    pub fn volume(&self) -> f32 {
        let h = self.half;
        if self.clipped() { return Self::area(&self.outline()) * 2.0 * h.y; }
        match self.form {
            Form::Box => 8.0 * h.x * h.y * h.z,
            Form::Plate(e) => (e[1] - e[0] + e[3] - e[2]) * 0.5 * 4.0 * h.y * h.z,
            Form::Cone(a, b) => std::f32::consts::PI * (a * a + a * b + b * b) / 3.0 * 2.0 * h.z,
            Form::Ball => 4.19 * h.x * h.y * h.z,
        }
    }
    fn sides(e: &[f32; 4], z: f32, hz: f32) -> (f32, f32) {
        let t = (z / hz * 0.5 + 0.5).clamp(0.0, 1.0);
        (mix(e[0], e[2], t), mix(e[1], e[3], t))
    }
    /// Signed distance and outward direction, for a point in this piece's own frame.
    pub fn sdf(&self, l: V3) -> (f32, V3) {
        let h = self.half;
        match self.form {
            Form::Box => box_sdf(l, h),
            Form::Plate(e) => {
                let (a, b) = Self::sides(&e, l.z, h.z);
                let m = (a + b) * 0.5;
                let mut r = box_sdf(v(l.x - m, l.y, l.z), v((b - a) * 0.5, h.y, h.z));
                for c in self.clips() { let s = l.x * c[0] + l.z * c[1] - c[2]; if s > r.0 { r = (s, v(c[0], 0.0, c[1])); } }
                r
            }
            Form::Ball => {
                let k = v(l.x / h.x, l.y / h.y, l.z / h.z).len().max(0.01);
                let n = v(l.x / (h.x * h.x), l.y / (h.y * h.y), l.z / (h.z * h.z)).norm();
                (l.len() * (1.0 - 1.0 / k), if n == ZERO { v(0.0, 1.0, 0.0) } else { n })
            }
            Form::Cone(r0, r1) => {
                let r = (l.x * l.x + l.y * l.y).sqrt();
                let out = if r > 1e-4 { v(l.x / r, l.y / r, 0.0) } else { v(1.0, 0.0, 0.0) };
                let slope = r1 - r0;
                let k = 1.0 / (4.0 * h.z * h.z + slope * slope).sqrt();
                let (nr, nz) = (2.0 * h.z * k, -slope * k);
                let ds = (r - r0) * nr + (l.z + h.z) * nz;
                let dz = l.z.abs() - h.z;
                let cap = v(0.0, 0.0, l.z.signum());
                let side = out * nr + v(0.0, 0.0, nz);
                if ds <= 0.0 && dz <= 0.0 { return if ds > dz { (ds, side) } else { (dz, cap) }; }
                let rim = if l.z > 0.0 { r1 } else { r0 };
                if dz > 0.0 && r <= rim { return (dz, cap); }
                if dz <= 0.0 { return (ds, side); }
                let d = out * (r - rim) + cap * dz;
                (d.len(), d.norm())
            }
        }
    }
    /// Distance along a ray and the face hit, for a ray in this piece's own frame that starts outside it.
    pub fn ray(&self, o: V3, d: V3) -> Option<(f32, V3)> {
        let h = self.half;
        match self.form {
            Form::Box => ray_box(o, d, h),
            Form::Ball => ray_ellipsoid(o, d, h),
            Form::Plate(e) => {
                let (mut t0, mut t1, mut n) = (-1e9f32, 1e9f32, ZERO);
                let mut clip = |pn: V3, c: f32| -> bool {
                    let (dn, on) = (d.dot(pn), c - o.dot(pn));
                    if dn.abs() < 1e-7 { return on >= 0.0; }
                    let t = on / dn;
                    if dn < 0.0 { if t > t0 { t0 = t; n = pn; } } else { t1 = t1.min(t); }
                    true
                };
                let (sl, sr) = ((e[2] - e[0]) / (2.0 * h.z), (e[3] - e[1]) / (2.0 * h.z));
                let (nl, nr) = (v(-1.0, 0.0, sl).norm(), v(1.0, 0.0, -sr).norm());
                let ok = clip(v(0.0, 1.0, 0.0), h.y) && clip(v(0.0, -1.0, 0.0), h.y) && clip(v(0.0, 0.0, 1.0), h.z) && clip(v(0.0, 0.0, -1.0), h.z)
                    && clip(nl, nl.dot(v(e[0], 0.0, -h.z))) && clip(nr, nr.dot(v(e[1], 0.0, -h.z)))
                    && self.clips().all(|c| clip(v(c[0], 0.0, c[1]), c[2]));
                if !ok || t0 > t1 || t0 < 0.0 { None } else { Some((t0, n)) }
            }
            Form::Cone(r0, r1) => {
                let mut best: Option<(f32, V3)> = None;
                let mut take = |t: f32, n: V3| if t >= 0.0 && best.is_none_or(|b| t < b.0) { best = Some((t, n)); };
                for s in [-1.0f32, 1.0] {
                    if d.z * s >= 0.0 { continue; }
                    let t = (s * h.z - o.z) / d.z;
                    let p = o + d * t;
                    let r = if s > 0.0 { r1 } else { r0 };
                    if p.x * p.x + p.y * p.y <= r * r { take(t, v(0.0, 0.0, s)); }
                }
                let k = (r1 - r0) / (2.0 * h.z);
                let m = (r0 + r1) * 0.5 + k * o.z;
                let (a, b, c) = (d.x * d.x + d.y * d.y - k * k * d.z * d.z, o.x * d.x + o.y * d.y - m * k * d.z, o.x * o.x + o.y * o.y - m * m);
                let q = b * b - a * c;
                if q >= 0.0 && a.abs() > 1e-9 {
                    let q = q.sqrt();
                    for t in [(-b - q) / a, (-b + q) / a] {
                        let p = o + d * t;
                        if p.z.abs() > h.z || m + k * d.z * t < 0.0 { continue; }
                        let n = v(p.x, p.y, 0.0).norm() + v(0.0, 0.0, -k);
                        if n.dot(d) < 0.0 { take(t, n.norm()); }
                    }
                }
                best
            }
        }
    }
    /// Points just under the surface, used to test this piece against others.
    pub fn samples(&self, out: &mut Vec<V3>) {
        out.clear();
        let h = self.half;
        if self.clipped() {
            let p = self.outline();
            for i in 0..p.len() {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                for y in [-0.9, 0.9] { out.push(v(a.0 * 0.94, y * h.y, a.1 * 0.94)); }
                out.push(v((a.0 + b.0) * 0.47, 0.0, (a.1 + b.1) * 0.47));
            }
            for y in [-0.9, 0.9] { out.push(v(0.0, y * h.y, 0.0)); }
            return;
        }
        match self.form {
            Form::Box | Form::Plate(_) => {
                let e = if let Form::Plate(e) = self.form { e } else { [-h.x, h.x, -h.x, h.x] };
                for s in 0..8usize {
                    let z = if s & 4 == 0 { -0.94 } else { 0.94 } * h.z;
                    let (a, b) = Self::sides(&e, z, h.z);
                    let m = (a + b) * 0.5;
                    let w = (b - a) * 0.47;
                    out.push(v(if s & 1 == 0 { m - w } else { m + w }, if s & 2 == 0 { -0.9 } else { 0.9 } * h.y, z));
                }
                let (a, b) = Self::sides(&e, 0.0, h.z);
                for (x, y, z) in [((a + b) * 0.5, h.y * 0.9, 0.0), ((a + b) * 0.5, -h.y * 0.9, 0.0), (a * 0.94, 0.0, 0.0), (b * 0.94, 0.0, 0.0), ((e[0] + e[1]) * 0.5, 0.0, -h.z * 0.94), ((e[2] + e[3]) * 0.5, 0.0, h.z * 0.94)] { out.push(v(x, y, z)); }
            }
            Form::Ball => for s in 0..14usize {
                let g = |b: usize| if s & b == 0 { -0.55 } else { 0.55 };
                let u = if s < 8 { v(g(1), g(2), g(4)) } else { let mut u = ZERO; u[(s - 8) / 2] = if s % 2 == 0 { -0.95 } else { 0.95 }; u };
                out.push(h.mulv(u));
            },
            Form::Cone(r0, r1) => for s in 0..12usize {
                let a = s as f32 * std::f32::consts::FRAC_PI_3 * 1.5;
                let t = [0.03, 0.5, 0.97][s / 4];
                let r = mix(r0, r1, t) * 0.95;
                out.push(v(a.cos() * r, a.sin() * r, (t * 2.0 - 1.0) * h.z));
            },
        }
    }
    /// Farthest reach from this piece's centre.
    pub fn radius(&self) -> f32 {
        if self.clipped() { return self.outline().iter().fold(0.0f32, |a, p| a.max(v(p.0, self.half.y, p.1).len())); }
        match self.form {
            Form::Ball => self.half.x.max(self.half.y).max(self.half.z),
            Form::Plate(e) => { let x = e.iter().fold(0.0f32, |a, b| a.max(b.abs())); v(x, self.half.y, self.half.z).len() }
            Form::Cone(a, b) => (a.max(b).powi(2) + self.half.z.powi(2)).sqrt(),
            _ => self.half.len(),
        }
    }
    /// Half size of the box around this piece, in the frame it sits in.
    pub fn bound(&self) -> V3 {
        let mut o = ZERO;
        let mut c = vec![];
        let h = self.half;
        for s in 0..8 { let g = |b: i32| if s & b == 0 { -1.0 } else { 1.0 }; c.push(v(g(1) * h.x, g(2) * h.y, g(4) * h.z)); }
        for p in c { o = o.max(self.rot.rot(p).abs()); }
        o
    }
}

fn box_sdf(l: V3, h: V3) -> (f32, V3) {
    let q = l.abs() - h;
    if q.x <= 0.0 && q.y <= 0.0 && q.z <= 0.0 {
        let a = if q.x >= q.y && q.x >= q.z { 0 } else if q.y >= q.z { 1 } else { 2 };
        let mut n = ZERO;
        n[a] = if l[a] < 0.0 { -1.0 } else { 1.0 };
        return (q[a], n);
    }
    let d = q.max(ZERO);
    let n = v(d.x * l.x.signum(), d.y * l.y.signum(), d.z * l.z.signum());
    (n.len(), n.norm())
}
