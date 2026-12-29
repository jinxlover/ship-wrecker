//! A coarse light volume around the ship: how much sky each spot can see, from which way, and how much
//! sunlight bounces there. It is redone a little at a time whenever the ship changes, so rooms are dark
//! until they are opened and daylight then creeps in. On a giant the volume is a window that follows the player, and a
//! second, much coarser one covers the whole ship for whatever lies beyond the window.
use crate::math::*;
use crate::sim::*;

pub const SUN: V3 = v(0.6963, 0.5312, 0.4826);
const RAYS: usize = 32;
const RANGE: f32 = 2.0;

pub struct Volume {
    pub dim: [usize; 3], pub lo: V3, pub cell: f32,
    solid: Vec<u8>, tint: Vec<[f32; 3]>, sun: Vec<u8>, bounce: Vec<[f32; 3]>, next: Vec<[f32; 3]>,
    /// rgb: square root of bounced light over RANGE. a: 255 where the cell is open.
    pub a: Vec<u8>,
    /// rgb: the average way the sky lies. a: how much of the sky is in view. Both scaled by a.a.
    pub b: Vec<u8>,
    wa: Vec<u8>, wb: Vec<u8>,
    pub version: u32, seen: u32, slice: usize, pass: u32, half: bool, dirs: Vec<V3>, hung: bool, left: u8,
}
/// Cells of the window on a giant, and how big they are; the size of a cell of the coarse volume.
const WINDOW: [usize; 3] = [56, 36, 56];
const FINE: f32 = 0.72;
const COARSE: f32 = 3.0;
impl Default for Volume { fn default() -> Self { Volume { dim: [1; 3], lo: ZERO, cell: 1.0, solid: vec![], tint: vec![], sun: vec![], bounce: vec![], next: vec![], a: vec![0; 4], b: vec![0; 4], wa: vec![], wb: vec![], version: 0, seen: 0, slice: 0, pass: 0, half: false, dirs: vec![], hung: false, left: 0 } } }

impl Volume {
    fn at(&self, i: [i32; 3]) -> Option<usize> {
        if (0..3).any(|k| i[k] < 0 || i[k] >= self.dim[k] as i32) { None } else { Some(i[0] as usize + self.dim[0] * (i[1] as usize + self.dim[1] * i[2] as usize)) }
    }
    /// Size the grid for a newly loaded ship and light it fully.
    pub fn reset(&mut self, g: &Game) { self.set(g, None) }
    /// The coarse volume of a giant.
    pub fn reset_far(&mut self, g: &Game) { self.set(g, Some(COARSE)) }
    fn set(&mut self, g: &Game, coarse: Option<f32>) {
        let (mut lo, mut hi) = (v(1e9, 1e9, 1e9), v(-1e9, -1e9, -1e9));
        for p in &g.parts { let (c, _) = (p.pos, 0); for q in &p.prims { let m = c + p.rot.rot(q.pos); let r = p.rot.mul(q.rot); let mut e = ZERO; for a in 0..3 { let mut u = ZERO; u[a] = q.half[a]; e += r.rot(u).abs(); } lo = lo.min(m - e); hi = hi.max(m + e); } }
        lo = lo - v(1.5, 1.5, 1.5);
        hi += v(1.5, 1.5, 1.5);
        let d = hi - lo;
        self.cell = (d.x * d.y * d.z / 44000.0).cbrt().max(0.34);
        self.lo = lo;
        if let Some(c) = coarse { self.cell = c; }
        self.dim = [0, 1, 2].map(|k| (d[k] / self.cell).ceil() as usize);
        self.hung = g.big && coarse.is_none();
        if self.hung { self.cell = FINE; self.dim = WINDOW; self.lo = self.home(g.eye); }
        let n = self.dim[0] * self.dim[1] * self.dim[2];
        self.dirs = (0..RAYS).map(|i| { let y = 1.0 - (i as f32 + 0.5) / RAYS as f32 * 2.0; let r = (1.0 - y * y).sqrt(); let a = i as f32 * 2.399963; v(a.cos() * r, y, a.sin() * r) }).collect();
        self.bounce = vec![[0.0; 3]; n];
        self.next = vec![[0.0; 3]; n];
        self.a = vec![0; n * 4]; self.b = vec![0; n * 4]; self.wa = vec![0; n * 4]; self.wb = vec![0; n * 4];
        self.begin(g);
        self.half = false;
        self.left = 2;
        // a giant's page does this a slice at a time behind its loading screen
        if !g.big { while self.work() {} }
    }
    /// One slice of the first full lighting. False when there is nothing left of it.
    pub fn work(&mut self) -> bool {
        if self.left == 0 { return false; }
        if self.sweep() { self.left -= 1; if self.left == 0 { self.half = true; self.pass = 0; } }
        self.left > 0
    }
    /// Where the window's corner belongs for a player at `eye`: it moves in steps of whole cells.
    fn home(&self, eye: V3) -> V3 {
        let step = self.cell * 8.0;
        let f = |x: f32, n: usize| ((x - n as f32 * self.cell * 0.5) / step).round() * step;
        v(f(eye.x, self.dim[0]), f(eye.y, self.dim[1]), f(eye.z, self.dim[2]))
    }
    /// Move the window if the player has come well away from its middle. What it already knew moves with it; what comes
    /// into view starts from the coarse volume.
    pub fn follow(&mut self, g: &Game, far: &Volume) {
        if !self.hung { return; }
        let to = self.home(g.eye);
        let off = (g.eye - (self.lo + v(self.dim[0] as f32, self.dim[1] as f32, self.dim[2] as f32) * (self.cell * 0.5))).abs();
        if off.x.max(off.y).max(off.z) < self.cell * 6.0 || (to - self.lo).len() < 0.01 { return; }
        let d = [0, 1, 2].map(|k| ((to[k] - self.lo[k]) / self.cell).round() as i32);
        let (oa, ob, bo) = (std::mem::take(&mut self.a), std::mem::take(&mut self.b), std::mem::take(&mut self.bounce));
        let n = bo.len();
        (self.a, self.b, self.bounce) = (vec![0; n * 4], vec![0; n * 4], vec![[0.0; 3]; n]);
        for z in 0..self.dim[2] { for y in 0..self.dim[1] { for x in 0..self.dim[0] {
            let k = x + self.dim[0] * (y + self.dim[1] * z);
            if let Some(q) = self.at([x as i32 + d[0], y as i32 + d[1], z as i32 + d[2]]) {
                self.a[k * 4..k * 4 + 4].copy_from_slice(&oa[q * 4..q * 4 + 4]);
                self.b[k * 4..k * 4 + 4].copy_from_slice(&ob[q * 4..q * 4 + 4]);
                self.bounce[k] = bo[q];
            } else {
                self.from_far(k, to + v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5) * self.cell, far);
            }
        } } }
        self.lo = to;
        self.version += 1;
        // start over from here with whatever the ship looks like now
        self.begin(g);
        self.wa.copy_from_slice(&self.a);
        self.wb.copy_from_slice(&self.b);
        self.pass = 4;
    }
    fn from_far(&mut self, k: usize, p: V3, far: &Volume) {
        let w = (p - far.lo) * (1.0 / far.cell);
        match far.at([w.x.floor() as i32, w.y.floor() as i32, w.z.floor() as i32]) {
            Some(q) => { self.a[k * 4..k * 4 + 4].copy_from_slice(&far.a[q * 4..q * 4 + 4]); self.b[k * 4..k * 4 + 4].copy_from_slice(&far.b[q * 4..q * 4 + 4]); self.bounce[k] = far.bounce[q]; }
            None => { self.a[k * 4 + 3] = 255; self.b[k * 4..k * 4 + 4].copy_from_slice(&[128, 128, 128, 255]); }
        }
    }
    /// One slice of a giant's first lighting: the whole ship first, then the window from that. `near` is false in the
    /// menu, which looks from far off and needs no more. False when all is done.
    pub fn first(&mut self, far: &mut Volume, near: bool) -> bool {
        if far.work() { return true; }
        if self.left == 2 {
            for z in 0..self.dim[2] { for y in 0..self.dim[1] { for x in 0..self.dim[0] {
                self.from_far(x + self.dim[0] * (y + self.dim[1] * z), self.lo + v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5) * self.cell, far);
            } } }
            self.version += 1;
            self.left = near as u8;
            if !near { self.half = true; self.pass = 4; self.wa.copy_from_slice(&self.a); self.wb.copy_from_slice(&self.b); }
        }
        self.work()
    }
    fn begin(&mut self, g: &Game) {
        let n = self.dim[0] * self.dim[1] * self.dim[2];
        self.seen = g.changed;
        self.slice = 0;
        self.solid = vec![0; n];
        self.tint = vec![[0.0; 3]; n];
        let c = self.cell;
        let top = self.lo + v(self.dim[0] as f32, self.dim[1] as f32, self.dim[2] as f32) * c;
        let all: Vec<usize> = if self.hung { let (mut l, m) = (vec![], (self.lo + top) * 0.5); g.grid.parts.near(self.lo, top, &mut l); l.extend(g.grid.loose.iter().filter(|&&b| g.bodies[b].alive && (g.bodies[b].pos - m).len() < g.bodies[b].radius + 36.0).flat_map(|&b| g.grid.by[b].iter().copied())); l } else { (0..g.parts.len()).collect() };
        for i in all {
            let p = &g.parts[i];
            if !p.alive { continue; }
            let glass = p.mat == crate::ships::Mat::Glass;
            if glass { continue; }
            let (pp, pq) = g.pose(i);
            for q in &p.prims {
                let (m, r) = (pp + pq.rot(q.pos), pq.mul(q.rot));
                let mut e = ZERO;
                for a in 0..3 { let mut u = ZERO; u[a] = q.half[a]; e += r.rot(u).abs(); }
                // skip slim things: they hardly block light and would only thicken the grid
                if [q.half.x, q.half.y, q.half.z].iter().filter(|&&h| h > c * 0.45).count() < 2 { continue; }
                let (a, b) = (m - e - self.lo, m + e - self.lo);
                let f = |x: f32| (x / c - 0.5).ceil() as i32;
                let across = |k: usize| f(a[k] - c * 0.5).max(0)..=f(b[k] + c * 0.5).min(self.dim[k] as i32 - 1);
                for z in across(2) { for y in across(1) { for x in across(0) {
                    let Some(k) = self.at([x, y, z]) else { continue };
                    let w = self.lo + v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5) * c;
                    if q.sdf(r.inv(w - m)).0 < c * 0.5 { self.solid[k] = 1; self.tint[k] = [p.tint.x, p.tint.y, p.tint.z].map(|t| 0.06 + t * 0.7); }
                } } }
            }
        }
        // which open cells the sun reaches
        self.sun = vec![0; n];
        for z in 0..self.dim[2] { for y in 0..self.dim[1] { for x in 0..self.dim[0] {
            let k = x + self.dim[0] * (y + self.dim[1] * z);
            if self.solid[k] == 0 && self.march([x, y, z], SUN).is_none() { self.sun[k] = 1; }
        } } }
    }
    /// Walk from a cell until something solid. Returns the open cell before it, the solid cell and the axis crossed.
    fn march(&self, from: [usize; 3], d: V3) -> Option<(usize, usize, usize)> {
        let mut i = from.map(|x| x as i32);
        let step = [0, 1, 2].map(|k| if d[k] > 0.0 { 1i32 } else { -1 });
        let inv = [0, 1, 2].map(|k| 1.0 / d[k].abs().max(1e-6));
        let mut t = inv.map(|x| x * 0.5);
        let mut last = self.at(i)?;
        loop {
            let a = if t[0] <= t[1] && t[0] <= t[2] { 0 } else if t[1] <= t[2] { 1 } else { 2 };
            t[a] += inv[a];
            i[a] += step[a];
            let k = self.at(i)?;
            if self.solid[k] != 0 { return Some((last, k, a)); }
            last = k;
        }
    }
    /// Light one slice of the grid. True when the last one is done.
    fn sweep(&mut self) -> bool {
        let z = self.slice;
        for y in 0..self.dim[1] { for x in 0..self.dim[0] {
            let k = x + self.dim[0] * (y + self.dim[1] * z);
            if self.solid[k] != 0 { self.next[k] = [0.0; 3]; for c in 0..4 { self.wa[k * 4 + c] = 0; self.wb[k * 4 + c] = 0; } continue; }
            let (mut sky, mut bent, mut b, mut n) = (0.0, ZERO, [0.0f32; 3], 0.0);
            for (i, &d) in self.dirs.iter().enumerate() {
                // half the rays each pass, averaged with the pass before
                if self.half && (i as u32 + self.pass) % 2 == 0 { continue; }
                n += 1.0;
                match self.march([x, y, z], d) {
                    None => { sky += 1.0; bent += d; }
                    Some((o, s, a)) => {
                        let lit = if self.sun[o] != 0 && d[a] * SUN[a] < 0.0 { 5.0 * SUN[a].abs() * 0.32 } else { 0.0 };
                        for c in 0..3 { b[c] += self.tint[s][c] * (lit + self.bounce[o][c]); }
                    }
                }
            }
            sky /= n;
            self.next[k] = b.map(|x| x / n);
            if self.half && self.pass < 3 && self.wa[k * 4 + 3] != 0 {
                for c in 0..3 { self.next[k][c] = (self.next[k][c] + self.bounce[k][c]) * 0.5; }
                sky = (sky + self.wb[k * 4 + 3] as f32 / 255.0) * 0.5;
            }
            let e = |x: f32| (x.clamp(0.0, 1.0) * 255.0) as u8;
            for c in 0..3 { self.wa[k * 4 + c] = e((self.next[k][c] / RANGE).sqrt()); }
            self.wa[k * 4 + 3] = 255;
            let m = bent.norm();
            for c in 0..3 { self.wb[k * 4 + c] = e(m[c] * 0.5 + 0.5); }
            self.wb[k * 4 + 3] = e(sky);
        } }
        self.slice += 1;
        if self.slice < self.dim[2] { return false; }
        self.slice = 0;
        std::mem::swap(&mut self.bounce, &mut self.next);
        self.a.copy_from_slice(&self.wa);
        self.b.copy_from_slice(&self.wb);
        self.version += 1;
        true
    }
    /// Keep the volume up to date, a few slices per frame.
    pub fn tick(&mut self, g: &Game, slices: usize) {
        if self.dirs.is_empty() || self.left > 0 { return; }
        if self.slice == 0 && self.pass == 0 {
            if self.seen == g.changed { return; }
            self.begin(g);
            self.pass = 4;
            return;
        }
        for _ in 0..slices { if self.sweep() { self.pass = self.pass.saturating_sub(1); break; } }
    }
}
