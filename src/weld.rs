//! How parts are held together, and how the cutter meets them. Nearly every joint is a seamless weld: a line that lies
//! where the two parts really touch. `fit` finds that line from the shapes themselves, so it is right on every ship.
//! Only huge sections are held by clamps. A shot follows the seam it is aimed at, as far as the blade reaches; what is
//! left of a long seam is kept as a row of cells.
use crate::grid::{part_box, Cells};
use crate::math::*;
use crate::ships::*;
use crate::sim::*;

/// The longest seam a joint can stand for, half of it.
const LONGEST: f32 = 3.0;
/// Room for seams that appear when a plate is cut across one.
pub const SPARE: usize = 96;
/// How much of its worth a piece loses each time it is cut in two: the thin cut itself at first, then more as it turns to scrap.
pub const SCRAP: [f32; 6] = [0.02, 0.06, 0.18, 0.32, 0.45, 0.5];
/// What a shot into something that does not part costs it: bare steel, or machinery and fittings.
pub const GOUGE: [f32; 2] = [0.03, 0.06];
/// What a scorched line across a neighbouring plate costs it.
pub const SCORE: f32 = 0.01;

impl Joint {
    pub fn cell(&self) -> f32 { self.half.x * 2.0 / self.n as f32 }
    fn whole(n: u8) -> u64 { if n >= 64 { !0 } else { (1 << n) - 1 } }
    /// The uncut stretches, each as its two ends along the seam.
    pub fn runs(&self) -> Vec<(f32, f32)> {
        let (mut out, mut from) = (vec![], None);
        for i in 0..=self.n as usize {
            let on = i < self.n as usize && self.left >> i & 1 == 1;
            match (on, from) { (true, None) => from = Some(i), (false, Some(a)) => { out.push((a as f32 * self.cell() - self.half.x, i as f32 * self.cell() - self.half.x)); from = None; } _ => {} }
        }
        out
    }
    /// Where a blade of this half length lands when it is aimed `u` along the seam: its middle, and how far it opens.
    pub fn bite(&self, u: f32, blade: f32) -> (f32, f32) {
        let gap = |r: &(f32, f32)| (r.0 - u).max(u - r.1).max(0.0);
        let Some(r) = self.runs().into_iter().min_by(|a, b| gap(a).total_cmp(&gap(b))) else { return (0.0, self.half.x) };
        let w = ((r.1 - r.0) * 0.5).min(blade);
        // a stretch no longer than the blade is cut from its middle: rounding can put its two limits the wrong way round, which `clamp` does not forgive
        (u.min(r.1 - w).max(r.0 + w), w)
    }
    /// Shots it still takes with this blade.
    pub fn shots(&self, blade: f32) -> usize { self.runs().iter().map(|r| ((r.1 - r.0 - 0.17) / (blade * 2.0)).ceil().max(1.0) as usize).sum() }
    /// Keep only the cells from `a` to `b`, as a joint of its own.
    fn part(&self, a: usize, b: usize) -> Joint {
        let (c, mut j) = (self.cell(), self.clone());
        let mid = X * ((a + b) as f32 * 0.5 * c - self.half.x);
        j.pos += self.rot.rot(mid);
        for o in &mut j.on { o.1 += o.2.rot(mid); }
        j.n = (b - a) as u8;
        j.half.x = c * 0.5 * (b - a) as f32;
        j.left = self.left >> a & Self::whole(j.n);
        j
    }
    /// An unused joint, waiting to be needed.
    pub fn spare() -> Joint { Joint { a: 0, b: 0, pos: ZERO, rot: QI, half: ZERO, heat: 0.0, hot: 0.0, tough: 1.0, alive: false, kind: Kind::Weld, line: Line::None, seal: false, on: [(0, ZERO, QI); 2], left: 0, n: 1, hand: false } }
}

/// Lay every joint of a finished ship along the line where its two parts meet, and choose what holds it.
pub fn fit(ship: &mut Ship) { let mut f = Fit::new(ship); while f.step(ship, usize::MAX) {} }
/// The same work in pieces, so that a page can lay a giant's seams without standing still.
pub struct Fit { near: (Cells, Vec<(V3, V3)>), held: Vec<(usize, usize)>, at: usize }
impl Fit {
pub fn new(ship: &Ship) -> Fit { Fit { near: near_parts(&ship.parts), held: vec![], at: 0 } }
/// Lay this many more. False once the ship is finished.
pub fn step(&mut self, ship: &mut Ship, some: usize) -> bool {
    let Fit { near, held, at } = self;
    if *at > ship.joints.len() { return false; }
    let parts = &ship.parts;
    // engine blocks on their mounts, masts on their feet and the long halves of a spine: one clamp for each pair, and few of them
    let bone = |p: &Part| matches!(p.style, Style::Pylon | Style::Wing | Style::Frame | Style::Beam | Style::Truss);
    let big = |a: &Part, b: &Part| a.style == Style::Engine && a.radius > 1.3 && bone(b) && b.radius > 1.0 || a.style == Style::Spire && b.style == Style::Pylon || a.name == b.name && bone(a) && a.radius.min(b.radius) > 5.0;
    let to = at.saturating_add(some).min(ship.joints.len());
    for j in &mut ship.joints[*at..to] {
        let free = j.line == Line::None && !j.seal;
        match j.kind {
            Kind::Weld | Kind::Bracket => {
                if j.hand { j.half = v(j.half.x, 0.06, 0.05); } else { lay(parts, near, j); }
                let (a, b, pair) = (&parts[j.a], &parts[j.b], (j.a.min(j.b), j.a.max(j.b)));
                j.kind = Kind::Weld;
                if free && j.half.x > 0.15 && held.len() < 8 && !held.contains(&pair) && (big(a, b) || big(b, a)) {
                    held.push(pair);
                    j.kind = Kind::Clamp;
                    j.half = v(j.half.x.min(0.55), 0.16, (j.half.x * 0.5).clamp(0.14, 0.24));
                }
            }
            // a pipe or cable is held right round: the band lies just proud of it
            Kind::Collar | Kind::Plug => {
                let y = j.rot.rot(Y);
                // the thinner of the two is the pipe; the other may be the wall it goes through
                let t = [j.a, j.b].map(|i| { let mut t = 0.03; while t < 0.34 && parts[i].sdf(j.pos + y * t).0 < 0.004 { t += 0.01; } if t > 0.031 { t } else { 0.34 } });
                let t = t[0].min(t[1]);
                let t = t.clamp(0.06, j.half.y.max(0.1)) + 0.012;
                j.half = v(t.min(j.half.x.max(0.1)), t, j.half.z.min(0.09));
            }
            _ => {}
        }
        j.n = if matches!(j.kind, Kind::Weld | Kind::Clamp) { ((j.half.x * 2.0 / 0.1).round() as usize).clamp(1, 48) as u8 } else { 1 };
        j.left = Joint::whole(j.n);
    }
    *at = to;
    if to < ship.joints.len() { return true; }
    // two joints between the same two parts may have grown into one line: then it is one seam
    let mut pairs: std::collections::HashMap<(usize, usize), Vec<usize>> = Default::default();
    for k in 0..ship.joints.len() { let l = pairs.entry((ship.joints[k].a.min(ship.joints[k].b), ship.joints[k].a.max(ship.joints[k].b))).or_default(); let before = l.clone(); l.push(k); for m in before {
        let (p, q) = (&ship.joints[m], &ship.joints[k]);
        if !p.alive || !q.alive || p.kind != Kind::Weld || q.kind != Kind::Weld { continue; }
        let (d, l) = (p.rot.inv(q.pos - p.pos), p.rot.inv(q.rot.rot(X)));
        if l.x.abs() < 0.99 || d.y.abs() > 0.08 || d.z.abs() > 0.08 || d.x.abs() > p.half.x + q.half.x + 0.05 { continue; }
        let (lo, hi) = ((-p.half.x).min(d.x - q.half.x), p.half.x.max(d.x + q.half.x));
        let o = p.on;
        let p = &mut ship.joints[m];
        let mid = X * ((lo + hi) * 0.5);
        p.pos += p.rot.rot(mid);
        for (e, o) in p.on.iter_mut().zip(o) { e.1 = o.1 + o.2.rot(mid); }
        p.half.x = (hi - lo) * 0.5;
        p.n = ((p.half.x * 2.0 / 0.1).round() as usize).clamp(1, 48) as u8;
        p.left = Joint::whole(p.n);
        ship.joints[k] = Joint::spare();
    } }
    ship.joints.extend((0..SPARE.max(ship.parts.len() / 12)).map(|_| Joint::spare()));
    *at = usize::MAX;
    false
}
}
fn near_parts(parts: &[Part]) -> (Cells, Vec<(V3, V3)>) {
    let b: Vec<(V3, V3)> = parts.iter().map(part_box).collect();
    let (lo, hi) = b.iter().fold((v(1e9, 1e9, 1e9), v(-1e9, -1e9, -1e9)), |a, b| (a.0.min(b.0), a.1.max(b.1)));
    let mut c = Cells::new(lo, hi);
    for (i, &b) in b.iter().enumerate() { c.put(i, Some(b)); }
    (c, b)
}
fn lay(parts: &[Part], (cells, boxes): &(Cells, Vec<(V3, V3)>), j: &mut Joint) {
    let (a, b) = (&parts[j.a], &parts[j.b]);
    let (x0, y0, z) = (j.rot.rot(X), j.rot.rot(Y), j.rot.rot(Z));
    let was = (j.pos, j.half);
    // things that could lie over the seam and hide it
    let reach = LONGEST + 0.6;
    let (mut near, r) = (vec![], v(reach, reach, reach) + v(0.2, 0.2, 0.2));
    cells.near(j.pos - r, j.pos + r, &mut near);
    let near: Vec<(&Part, (V3, V3))> = near.into_iter().filter(|&i| i != j.a && i != j.b).map(|i| (&parts[i], boxes[i])).collect();
    // a panel's edge: seen from outside, or from inside along the frame where the outside is covered.
    // any other contact: whichever side of the patch has the longest clear edge
    let tries: &[(f32, V3, V3)] = if j.kind == Kind::Weld { &[(0.0, x0, y0), (0.1, x0, -y0)] } else { &[(0.0, x0, y0), (0.0, y0, x0), (0.0, y0, -x0), (0.0, x0, -y0)] };
    let mut best: Option<(f32, V3, V3, V3)> = None;
    for &(dz, x, y) in tries {
        let o = j.pos + z * dz;
        let gap = |p: V3| (a.sdf(p).0, b.sdf(p).0);
        let g0 = gap(o);
        let (ta, tb) = (g0.0.max(0.0) + 0.04, g0.1.max(0.0) + 0.04);
        let step = 0.02;
        let mut top = 0.0;
        // out to the surface: off the plate, or to the edge of the patch where the two touch
        for i in 1..60 {
            let g = gap(o + y * (i as f32 * step));
            if if j.kind == Kind::Weld { g.0 > 0.0 } else { g.0 > ta || g.1 > tb } { break; }
            top = i as f32 * step;
        }
        let line = o + y * top;
        let meet = |t: f32| { let g = gap(line + x * t - y * 0.02); g.0 < ta + 0.01 && g.1 < tb.max(if j.kind == Kind::Weld { 0.22 } else { 0.0 }) + 0.01 };
        let n = (LONGEST / 0.05) as i32;
        // only a stretch that comes near the middle can be the seam, so look there first and follow it outwards:
        // first how far the two parts meet at all, then what else lies along that
        let grow = |open: &dyn Fn(i32) -> bool| {
            let mut ok = vec![false; (2 * n + 1) as usize];
            for i in -14..=14 { ok[(i + n) as usize] = open(i); }
            for s in [1, -1] { let mut i = 14; while i < n && ok[(s * i + n) as usize] { i += 1; ok[(s * i + n) as usize] = open(s * i); } }
            ok
        };
        let met = grow(&|i| meet(i as f32 * 0.05));
        let (Some(first), Some(last)) = (met.iter().position(|&k| k), met.iter().rposition(|&k| k)) else { continue };
        let (p, q) = [first, last].map(|k| line + x * ((k as i32 - n) as f32 * 0.05) + y * 0.05).into();
        let (lo, hi, r) = (p.min(q), p.max(q), v(0.04, 0.04, 0.04));
        let over: Vec<&Part> = near.iter().filter(|(_, b)| b.0.x < hi.x + r.x && b.1.x > lo.x - r.x && b.0.y < hi.y + r.y && b.1.y > lo.y - r.y && b.0.z < hi.z + r.z && b.1.z > lo.z - r.z).map(|x| x.0).collect();
        let ok = grow(&|i| met[(i + n) as usize] && { let p = line + x * (i as f32 * 0.05) + y * 0.05; !over.iter().any(|q| q.within(p, 0.03)) });
        // contact has to be one piece from the middle outwards; the longest clear stretch of it is the seam
        let (mut runs, mut from) = (vec![], None);
        for i in 0..=ok.len() { match (i < ok.len() && ok[i], from) { (true, None) => from = Some(i), (false, Some(f)) => { runs.push((f as i32 - n, i as i32 - 1 - n)); from = None; } _ => {} } }
        let Some(r) = runs.into_iter().filter(|r| r.0 <= 14 && r.1 >= -14).max_by_key(|r| r.1 - r.0) else { continue };
        let (lo, hi) = (r.0 as f32 * 0.05, r.1 as f32 * 0.05);
        let h = (hi - lo) * 0.5 - 0.02;
        if best.is_none_or(|b| h > b.0 + 0.3) { best = Some((h, line + x * ((lo + hi) * 0.5), x, y)); }
    }
    let deep = 0.06;
    match best {
        Some((h, p, x, y)) if h > 0.06 => { j.pos = p - y * (deep - 0.012); j.half = v(h, deep, 0.05); let x = if x.cross(y).dot(z) < 0.0 { -x } else { x }; j.rot = Q::axes(x, y, z); }
        _ => { j.pos = was.0; j.half = v(was.1.x.min(0.16), deep, 0.05); }
    }
    j.on = [j.a, j.b].map(|i| { let p = &parts[i]; (i, p.rot.inv(j.pos - p.pos), p.rot.conj().mul(j.rot)) });
}

impl Game {
    /// The place on a seam to aim at next: the start of what is left of it.
    pub fn jpos(&self, k: usize) -> V3 {
        let j = &self.joints[k];
        let u = if j.n < 2 || !j.alive { 0.0 } else { j.bite(-j.half.x, self.blade()).0 };
        self.seam_at(k, u)
    }
    /// A point a given way along a seam.
    pub fn seam_at(&self, k: usize, u: f32) -> V3 { let j = &self.joints[k]; self.bodies[self.parts[j.a].body].at(j.pos + j.rot.rot(X * u)) }
    /// The seam the cutter has closed on: which one, the middle of the cut, and half its length.
    pub fn find_focus(&self) -> Option<(usize, f32, f32)> {
        if self.aim.t > LASER_RANGE { return None; }
        let along = |k: usize| self.jrot(k).inv(self.aim.p - self.seam_at(k, 0.0));
        let k = match self.aim.hit {
            // where seams run side by side, the one nearest the middle of the view
            Hit::Joint(k) => {
                let f = self.fwd();
                let miss = |k: usize| {
                    let (c, l, h) = (self.seam_at(k, 0.0) - self.eye, self.jrot(k).rot(X), self.joints[k].half.x);
                    let b = l.dot(f);
                    let u = if 1.0 - b * b < 1e-4 { 0.0 } else { ((c.dot(f) * b - c.dot(l)) / (1.0 - b * b)).clamp(-h, h) };
                    let p = c + l * u;
                    let t = p.dot(f);
                    if t < 0.0 || (t - self.aim.t).abs() > 0.4 { return 9.0; }
                    // and it stays with the one it has rather than flicker between two
                    (p - f * t).len() + (t - self.aim.t).abs() * 0.1 - if self.focus.is_some_and(|f| f.0 == k) { 0.02 } else { 0.0 }
                };
                self.seams_near(self.aim.p, 0.7).into_iter().filter(|&i| i == k || matches!(self.joints[i].kind, Kind::Weld) && self.joints[k].kind == Kind::Weld).map(|i| (miss(i), i)).min_by(|a, b| a.0.total_cmp(&b.0)).filter(|m| m.0 < 0.15).map_or(k, |m| m.1)
            }
            // aiming close to a seam means the seam
            Hit::Part(i) => {
                let reach = 0.16 + 0.012 * self.aim.t;
                // a winch is solid to the ray but drawn as a drum on feet: its seam shows in the gap underneath
                let under = |k: usize| self.parts[i].style == Style::Winch && (self.joints[k].a == i || self.joints[k].b == i);
                let off = |k: usize| {
                    let (l, h) = (along(k), self.joints[k].half.x);
                    let d = v((l.x.abs() - h).max(0.0), l.y, l.z).len();
                    if !under(k) { return d; }
                    let (p, f) = (self.seam_at(k, l.x.clamp(-h, h)) - self.eye, self.fwd());
                    let t = p.dot(f);
                    if t - self.aim.t > 0.6 { d } else { d.min((p - f * t).len()) }
                };
                let (d, k) = self.seams_near(self.aim.p, reach + 0.05).into_iter().map(|k| (off(k), k)).min_by(|a, b| a.0.total_cmp(&b.0))?;
                if d > reach { return None; }
                let p = self.seam_at(k, along(k).x.clamp(-self.joints[k].half.x, self.joints[k].half.x));
                let seen = self.cast(self.eye, (p - self.eye).norm(), LASER_RANGE, false).hit;
                if seen != Hit::Joint(k) && !(under(k) && seen == Hit::Part(i)) { return None; }
                k
            }
            _ => return None,
        };
        let (c, w) = self.joints[k].bite(along(k).x, self.blade());
        Some((k, c, w))
    }
    /// Burn along a seam. It parts when nothing of it is left.
    pub(crate) fn cut_seam(&mut self, k: usize, c: f32, w: f32) {
        let j = &mut self.joints[k];
        let cell = j.cell();
        for i in 0..j.n as usize { let u = (i as f32 + 0.5) * cell - j.half.x; if (u - c).abs() <= w + cell * 0.1 { j.left &= !(1 << i); } }
        // a sliver tears by itself
        for r in j.runs() { if r.1 - r.0 < 0.24 { for i in 0..j.n as usize { let u = (i as f32 + 0.5) * cell - j.half.x; if u > r.0 && u < r.1 { j.left &= !(1 << i); } } } }
        if j.left == 0 { self.cut_joint(k); return; }
        self.place_seam(k);
        self.joints[k].hot = 1.0;
        let at = self.seam_at(k, c);
        self.emit_k("weld", at, w, self.joints[k].kind as u8);
    }
    /// A plate is about to be cut across: a seam the cut crosses becomes two. `far` tells which side a point on the plate is on.
    pub(crate) fn part_seams(&mut self, i: usize, far: impl Fn(V3) -> bool) {
        for k in self.grid.links[i].clone() {
            let j = &self.joints[k];
            if !j.alive || j.n < 2 || j.kind != Kind::Weld || j.a != i && j.b != i { continue; }
            let o = j.on[(j.a != i) as usize];
            let side: Vec<bool> = (0..j.n as usize).map(|c| far(o.1 + o.2.rot(X * ((c as f32 + 0.5) * j.cell() - j.half.x)))).collect();
            let Some(m) = (1..side.len()).find(|&m| side[m] != side[m - 1]) else { continue };
            let Some(s) = (0..self.joints.len()).find(|&s| !self.joints[s].alive && self.joints[s].half.x == 0.0) else { continue };
            let (mut p, mut q) = (j.part(0, m), j.part(m, side.len()));
            p.alive = p.left != 0; q.alive = q.left != 0;
            self.joints[k] = p;
            self.joints[s] = q;
            self.file_seam(s);
            self.place_seam(k);
            for x in [k, s] { if !self.joints[x].alive && self.joints[x].hot > 0.0 { self.warm_seam(x); } }
        }
    }
    /// Metal turned to vapour instead of being sold.
    pub(crate) fn waste(&mut self, i: usize, share: f32) {
        let l = self.parts[i].value * share;
        self.parts[i].value -= l;
        self.parts[i].spoilt += l;
        self.lost += l;
        self.burned += l;
    }
}
