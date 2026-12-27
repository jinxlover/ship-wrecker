//! A giant takes several shifts, so what is left of it is kept between them: which parts are gone, how others were cut,
//! what the seams still hold, where loose pieces lie, switches, tanks and the pay so far. Everything is told as the
//! difference from the whole ship, which is always built the same way. A text that is damaged, or that was written for
//! another build of the ship, is not used at all: the ship is whole again.
use crate::math::*;
use crate::shape::*;
use crate::ships::*;
use crate::sim::*;

const VERSION: u8 = 1;
/// A shift on a giant: how many there have been, where the last one stood, and the totals when this one began.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wreck { pub shift: u32, pub front: u8, pub seed: u32, pub paid: f32, pub clock: f32, /** Safety of the shifts before this one, added up. */ pub care: f32, pub goal: f32, pub met: bool }
/// The share of a giant's worth that makes a good shift, and what reaching it adds.
const GOAL: f32 = 0.04;
const EXTRA: f32 = 0.1;
/// A wreck this far gone is finished.
pub const FINISHED: f32 = 0.95;

struct Out(Vec<u8>);
impl Out {
    fn b(&mut self, x: u8) { self.0.push(x); }
    fn n(&mut self, mut x: usize) { while x > 127 { self.0.push(x as u8 | 128); x >>= 7; } self.0.push(x as u8); }
    fn f(&mut self, x: f32) { self.0.extend(x.to_le_bytes()); }
    fn v(&mut self, x: V3) { self.f(x.x); self.f(x.y); self.f(x.z); }
    /// A length on a part, to the millimetre; a turn, to a few hundred-thousandths.
    fn mm(&mut self, x: f32) { self.0.extend(((x * 1000.0).round().clamp(-32767.0, 32767.0) as i16).to_le_bytes()); }
    fn q(&mut self, q: Q) { for x in [q.x, q.y, q.z, q.w] { self.0.extend(((x * 32767.0).round() as i16).to_le_bytes()); } }
    fn bits(&mut self, it: impl Iterator<Item = bool>) { let (mut a, mut k) = (0, 0); for x in it { a |= (x as u8) << k; k += 1; if k == 8 { self.b(a); (a, k) = (0, 0); } } if k > 0 { self.b(a); } }
}
struct In<'a>(&'a [u8], usize);
impl In<'_> {
    fn b(&mut self) -> Option<u8> { self.1 += 1; self.0.get(self.1 - 1).copied() }
    fn n(&mut self) -> Option<usize> { let (mut x, mut s) = (0usize, 0); loop { let b = self.b()?; x |= ((b & 127) as usize) << s; if b < 128 { return Some(x); } s += 7; if s > 28 { return None; } } }
    fn n_to(&mut self, end: usize) -> Option<usize> { self.n().filter(|&x| x < end) }
    fn f(&mut self) -> Option<f32> { let x = f32::from_le_bytes([self.b()?, self.b()?, self.b()?, self.b()?]); x.is_finite().then_some(x) }
    fn v(&mut self) -> Option<V3> { Some(v(self.f()?, self.f()?, self.f()?)) }
    fn i(&mut self) -> Option<i16> { Some(i16::from_le_bytes([self.b()?, self.b()?])) }
    fn mm(&mut self) -> Option<f32> { Some(self.i()? as f32 * 0.001) }
    fn q(&mut self) -> Option<Q> { let mut f = || Some(self.i()? as f32 / 32767.0); let q = Q { x: f()?, y: f()?, z: f()?, w: f()? }; (q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w > 0.5).then(|| q.norm()) }
    fn bits(&mut self, n: usize) -> Option<Vec<bool>> { let mut o = Vec::with_capacity(n); while o.len() < n { let b = self.b()?; for k in 0..8 { if o.len() < n { o.push(b >> k & 1 == 1); } } } Some(o) }
}
const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
fn to_text(b: &[u8]) -> String {
    let mut s = String::with_capacity(b.len() * 4 / 3 + 4);
    for c in b.chunks(3) { let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32; for k in 0..=c.len() { s.push(ABC[(n >> (18 - 6 * k) & 63) as usize] as char); } }
    s
}
fn from_text(s: &str) -> Option<Vec<u8>> {
    let mut o = Vec::with_capacity(s.len());
    for c in s.trim().as_bytes().chunks(4) {
        if c.len() < 2 { return None; }
        let mut n = 0u32;
        for k in 0..4 { n = n << 6 | c.get(k).map_or(Some(0), |x| ABC.iter().position(|y| y == x))? as u32; }
        for k in 0..c.len() - 1 { o.push((n >> (16 - 8 * k)) as u8); }
    }
    Some(o)
}
fn sum(b: impl Iterator<Item = u8>) -> u32 { b.fold(0x811c_9dc5, |h, x| (h ^ x as u32).wrapping_mul(0x0100_0193)) }
/// A mark that changes whenever the whole ship is built differently.
fn mark(s: &Ship) -> u32 {
    let n = |x: f32| ((x * 100.0).round() as i32).to_le_bytes();
    sum(s.parts.iter().flat_map(|p| p.name.bytes().chain(n(p.pos.x)).chain(n(p.pos.y)).chain(n(p.pos.z)).chain(n(p.half.x)).chain(n(p.value)).collect::<Vec<u8>>()).chain(s.joints.iter().flat_map(|j| [j.a as u8, j.b as u8, j.n])))
}
/// Where a piece would be if the ship were still whole.
fn home(p: &Part, whole: &[Part]) -> V3 { let w = &whole[p.src]; w.pos + p.rot.rot(p.tex) + p.slide * (p.open - w.open) }

pub fn save(g: &Game) -> String {
    let whole = build_big(g.which, g.story());
    let (n, m) = (whole.parts.len(), whole.joints.len());
    let mut o = Out(vec![VERSION, capital(g.which).unwrap_or(0) as u8]);
    o.0.extend(mark(&whole).to_le_bytes());
    let w = &g.wreck;
    o.n(w.shift as usize); o.b(w.front); o.n((w.seed & 0xff_ffff) as usize);
    for x in [g.paid, g.lost, g.burned, g.clock, w.care + g.safety() as f32, g.coolant, g.quench] { o.f(x); }
    o.f(if g.core_loose { 1.0 } else { 0.0 });
    for j in g.jobs { o.n(j as usize); }
    // a room that has been opened is empty by the next shift
    for (i, r) in g.rooms.iter().enumerate() { o.f(if g.venting.get(i) == Some(&true) || g.leaks.iter().any(|l| l.room as usize == i) { 0.0 } else { r.p }); }
    o.bits(g.parts[..n].iter().map(|p| p.alive));
    // pieces that cuts have made, and the plates they were made from
    let cut: Vec<usize> = (0..g.parts.len()).filter(|&i| i >= n || g.parts[i].prims != whole.parts[i].prims).collect();
    o.n(cut.len());
    for i in cut {
        let p = &g.parts[i];
        o.n(i); o.n(p.src); o.b(p.alive as u8 | (p.anchor as u8) << 1 | ((p.name == "Burst pipe") as u8) << 2); o.b(p.cuts);
        o.b(p.burnt.iter().enumerate().fold(0, |a, (k, &b)| a | (b as u8) << k));
        o.v(p.tex);
        if !p.alive { continue; }
        for x in [p.mass, p.spoilt] { o.f(x); }
        o.n(p.prims.len());
        for q in &p.prims {
            match q.form { Form::Box => o.b(0), Form::Plate(e) => { o.b(1); for x in e { o.f(x); } } Form::Cone(a, b) => { o.b(2); o.f(a); o.f(b); } Form::Ball => o.b(3) }
            o.v(q.pos); o.q(q.rot); o.v(q.half);
            o.n(q.clips().count());
            for c in q.clips() { for x in c { o.f(x); } }
        }
    }
    // switches, contents and worth, where they differ
    let set: Vec<usize> = (0..g.parts.len()).filter(|&i| { let (p, w) = (&g.parts[i], &whole.parts[g.parts[i].src]); p.alive && (i >= n || p.on != w.on || p.load != w.load || (p.content - w.content).abs() > 1e-3 || (p.kpa - w.kpa).abs() > 0.5 || p.open != w.open || (p.value - w.value).abs() > 0.01) }).collect();
    o.n(set.len());
    for i in set { let p = &g.parts[i]; o.n(i); o.b(p.on as u8 | (p.load as u8) << 1); for x in [p.content, p.kpa, p.open, p.value] { o.f(x); } }
    // seams: which still hold, then those that were handed to a new piece or are partly cut
    o.bits(g.joints[..m].iter().map(|j| j.alive));
    let odd: Vec<usize> = (0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; j.half.x > 0.0 && (k >= m || { let w = &whole.joints[k]; j.on[0].0 != w.on[0].0 || j.on[1].0 != w.on[1].0 || j.alive && j.left != w.left || (j.half.x - w.half.x).abs() > 1e-3 || j.on.iter().zip(&w.on).any(|(a, b)| (a.1 - b.1).len() > 2e-3) }) }).collect();
    o.n(odd.len());
    for k in odd {
        let j = &g.joints[k];
        o.n(k); o.b(j.kind as u8 | (j.seal as u8) << 4 | (j.alive as u8) << 5); o.b(j.line as u8);
        for x in [j.half.x, j.half.y, j.half.z] { o.mm(x); }
        o.f(j.tough); o.b(j.n); o.0.extend(&j.left.to_le_bytes()[..6]);
        for s in &j.on { o.n(s.0); for x in [s.1.x, s.1.y, s.1.z] { o.mm(x); } o.q(s.2); }
    }
    // loose pieces lie where they were left
    let free: Vec<usize> = (1..g.bodies.len()).filter(|&b| g.bodies[b].alive && !g.grid.by[b].is_empty()).collect();
    o.n(free.len());
    for b in free { o.v(g.bodies[b].pos); o.q(g.bodies[b].rot); o.n(g.grid.by[b].len()); let mut last = 0; for &i in &g.grid.by[b] { o.n(i - last); last = i; } }
    let s = sum(o.0.iter().copied());
    o.0.extend(s.to_le_bytes());
    to_text(&o.0)
}

/// Turn a whole ship, already in the yard, into the wreck the text tells of. Nothing is changed if the text is no good.
pub fn load(g: &mut Game, text: &str) -> bool {
    let whole = build_big(g.which, g.story());
    let Some(w) = from_text(text).and_then(|b| read(&b, g, &whole)) else { return false };
    w.put(g, &whole);
    true
}
fn seed_of(text: &str, which: usize) -> Option<u32> {
    let b = from_text(text)?;
    if b.len() < 12 || b[0] != VERSION || Some(b[1] as usize) != capital(which) { return None; }
    let mut r = In(&b, 6);
    (r.n()?, r.b()?);
    Some(r.n()? as u32)
}
struct Loose { pos: V3, rot: Q, parts: Vec<usize> }
struct Read { wreck: Wreck, nums: [f32; 8], jobs: [u32; 3], rooms: Vec<f32>, parts: Vec<Part>, joints: Vec<Joint>, free: Vec<Loose> }

fn read(b: &[u8], g: &Game, whole: &Ship) -> Option<Read> {
    let (n, m) = (whole.parts.len(), whole.joints.len());
    if b.len() < 12 || b[0] != VERSION || Some(b[1] as usize) != capital(g.which) { return None; }
    let (b, tail) = b.split_at(b.len() - 4);
    if sum(b.iter().copied()).to_le_bytes() != tail || b[2..6] != mark(whole).to_le_bytes() { return None; }
    let mut r = In(b, 6);
    let (shift, front, seed) = (r.n()? as u32, r.b()?, r.n()? as u32);
    let mut nums = [0.0; 8];
    for x in &mut nums { *x = r.f()?; }
    let mut jobs = [0; 3];
    for x in &mut jobs { *x = r.n()? as u32; }
    let rooms = (0..whole.rooms.len()).map(|_| r.f()).collect::<Option<Vec<_>>>()?;
    let mut parts = whole.parts.clone();
    for (p, a) in parts.iter_mut().zip(r.bits(n)?) { p.alive = a; }
    for _ in 0..r.n()? {
        let (i, src, f, cuts, burnt, tex) = (r.n_to(parts.len() + 1)?, r.n_to(n)?, r.b()?, r.b()?, r.b()?, r.v()?);
        let mut p = whole.parts[src].clone();
        if i < n && src != i { return None; }
        (p.src, p.alive, p.anchor, p.cuts, p.tex) = (src, f & 1 == 1, f & 2 == 2, cuts, tex);
        if f & 4 == 4 { (p.name, p.role, p.value, p.content, p.kpa, p.on) = ("Burst pipe", Role::Plain, 0.0, 0.0, 0.0, false); }
        p.burnt = std::array::from_fn(|k| burnt >> k & 1 == 1);
        if p.alive {
            (p.mass, p.spoilt) = (r.f()?, r.f()?);
            let count = r.n().filter(|&x| x > 0 && x < 64)?;
            p.prims.clear();
            for _ in 0..count {
                let form = match r.b()? { 0 => Form::Box, 1 => Form::Plate([r.f()?, r.f()?, r.f()?, r.f()?]), 2 => Form::Cone(r.f()?, r.f()?), 3 => Form::Ball, _ => return None };
                let mut q = Prim { pos: r.v()?, rot: r.q()?, half: r.v()?, form, clip: [[0.0; 3]; 4] };
                for k in 0..r.n_to(5)? { q.clip[k] = [r.f()?, r.f()?, r.f()?]; }
                p.prims.push(q);
            }
            if p.prims.len() == 1 && p.prims[0].pos == ZERO { p.half = p.prims[0].bound(); p.radius = p.prims[0].radius(); }
        }
        if i < parts.len() { parts[i] = p; } else { parts.push(p); }
    }
    for _ in 0..r.n()? {
        let i = r.n_to(parts.len())?;
        let f = r.b()?;
        let p = &mut parts[i];
        (p.on, p.load, p.content, p.kpa, p.open, p.value) = (f & 1 == 1, f & 2 == 2, r.f()?, r.f()?, r.f()?, r.f()?);
    }
    let mut joints = whole.joints.clone();
    for (j, a) in joints.iter_mut().zip(r.bits(m)?) { j.alive = a; }
    for _ in 0..r.n()? {
        let (k, f, line) = (r.n_to(joints.len() + 1)?, r.b()?, r.b()?);
        let mut j = joints.get(k).cloned().unwrap_or_else(Joint::spare);
        j.kind = [Kind::Weld, Kind::Bracket, Kind::Collar, Kind::Plug, Kind::Latch, Kind::Clamp].into_iter().find(|&x| x as u8 == f & 15)?;
        j.line = [Line::None, Line::Fuel, Line::Power, Line::Coolant, Line::Cold].into_iter().find(|&x| x as u8 == line)?;
        (j.seal, j.alive) = (f & 16 == 16, f & 32 == 32);
        j.half = v(r.mm()?, r.mm()?, r.mm()?);
        (j.tough, j.n) = (r.f()?, r.b()?.max(1));
        j.left = (0..6).try_fold(0u64, |a, k| Some(a | (r.b()? as u64) << (8 * k)))?;
        for s in 0..2 { j.on[s] = (r.n_to(parts.len())?, v(r.mm()?, r.mm()?, r.mm()?), r.q()?); }
        (j.a, j.b) = (j.on[0].0, j.on[1].0);
        if k < joints.len() { joints[k] = j; } else { joints.push(j); }
    }
    let mut free = vec![];
    let mut taken = vec![false; parts.len()];
    for _ in 0..r.n()? {
        let (pos, rot) = (r.v()?, r.q()?);
        let (mut ids, mut last) = (vec![], 0);
        for _ in 0..r.n_to(parts.len() + 1)? { last += r.n()?; if last >= parts.len() || !parts[last].alive || std::mem::replace(&mut taken[last], true) { return None; } ids.push(last); }
        if ids.is_empty() { return None; }
        free.push(Loose { pos, rot, parts: ids });
    }
    // a seam that still holds must hold two parts that are still there
    if r.1 != b.len() || joints.iter().any(|j| j.alive && (!parts[j.a].alive || !parts[j.b].alive)) { return None; }
    Some(Read { wreck: Wreck { shift, front, seed, ..Default::default() }, nums, jobs, rooms, parts, joints, free })
}
impl Read {
    fn put(self, g: &mut Game, whole: &Ship) {
        let [paid, lost, burned, clock, care, coolant, quench, loose] = self.nums;
        (g.paid, g.lost, g.burned, g.clock, g.coolant, g.quench, g.core_loose, g.jobs) = (paid, lost, burned, clock, coolant, quench, loose > 0.5, self.jobs);
        g.wreck = Wreck { paid, clock, care, ..self.wreck };
        for (r, p) in g.rooms.iter_mut().zip(self.rooms) { r.p = p; }
        g.parts = self.parts;
        g.joints = self.joints;
        for p in &mut g.parts { p.pos = home(p, &whole.parts); p.body = 0; }
        for j in &mut g.joints { if j.half.x > 0.0 { let (i, at, turn) = j.on[0]; let p = &g.parts[i]; j.pos = p.pos + p.rot.rot(at); j.rot = p.rot.mul(turn); } }
        // a work light stays with the piece it hangs on
        for l in &mut g.lamps { let i = (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.parts[i].src == l.part).min_by(|&a, &b| g.parts[a].sdf(l.pos).0.total_cmp(&g.parts[b].sdf(l.pos).0)); if let Some(i) = i { l.at = g.parts[i].rot.inv(l.pos - g.parts[i].pos); l.part = i; } }
        for f in self.free {
            let mass: f32 = f.parts.iter().map(|&i| g.parts[i].mass).sum();
            let com = f.parts.iter().fold(ZERO, |a, &i| a + g.parts[i].pos * g.parts[i].mass) * (1.0 / mass);
            let (n, mut inertia, mut radius) = (g.bodies.len(), 1.0f32, 0.0f32);
            for &i in &f.parts { let p = &mut g.parts[i]; p.pos -= com; p.body = n; inertia += p.mass * (p.pos.dot(p.pos) * 0.67 + p.half.dot(p.half) * 0.25); radius = radius.max(p.pos.len() + p.radius); }
            for j in g.joints.iter_mut().filter(|j| j.alive) { if g.parts[j.a].body == n { j.pos -= com; } }
            g.bodies.push(Body { pos: f.pos, rot: f.rot, vel: ZERO, w: ZERO, mass, inertia, radius, fixed: false, alive: true, sent: None });
        }
        g.file_ship();
        g.nets();
    }
}

impl Game {
    /// Which of its stories the wreck tells.
    pub fn story(&self) -> u8 { (self.wreck.seed % STORIES as u32) as u8 }
    /// The seed of the wreck being kept, or else the one drawn for the next whole ship.
    pub(crate) fn pick(&mut self) { self.wreck.seed = seed_of(&self.kept, self.which).unwrap_or(self.fate) & 0xff_ffff; }
    /// Begin a shift on a giant, on the wreck as it was left if there is one.
    pub(crate) fn begin_wreck(&mut self) {
        self.wreck = Wreck { front: 3, seed: self.wreck.seed, ..Default::default() };
        let text = std::mem::take(&mut self.kept);
        if !text.is_empty() && !load(self, &text) { self.say("The record of this wreck could not be read. The ship is whole again.", 1); } else { self.kept = text; }
        if let Some(k) = self.beside { self.wreck.front = k; }
        self.stand();
        self.build_yard();
        let left = self.total - self.paid - self.lost;
        self.wreck.goal = (self.total * GOAL).min(left * 0.5).max(1.0);
    }
    /// Set the bays and the player beside the section the shift works on.
    pub(crate) fn stand(&mut self) {
        let n = self.sections.len().max(1);
        self.wreck.front = self.wreck.front.min(n as u8 - 1);
        let Some(s) = self.sections.get(self.wreck.front as usize) else { return };
        let (z, wide) = ((s.lo.z + s.hi.z) * 0.5, s.hi.x.max(12.0));
        let far = wide + 48.0;
        self.bays = [(-far, 0.0, 1.0), (far, -26.0, -1.0), (far, 26.0, -1.0)].map(|(x, dz, d)| BayBox { pos: v(x, 1.0, z + dz), dir: v(d, 0.0, 0.0), size: 1.8 });
        // off the sunny side and astern of the section, looking forward along the hull, so that it runs away ahead in full light
        let side = s.hi.x.clamp(8.0, 14.5);
        let fore = s.lo.z - self.sections[0].lo.z > 30.0;
        self.eye = if fore { v(side + 23.0, 8.0, s.hi.z + 24.0) } else { v(side + 17.0, 7.0, s.lo.z - 12.0) };
        let aim = if fore { v(9.0, 1.0, s.lo.z - 40.0) } else { v(6.0, 0.0, s.hi.z + 40.0) };
        self.view = QI;
        let d = (aim - self.eye).norm();
        self.look(d.x.atan2(-d.z), -d.y.asin());
    }
    /// Choose where the next shift stands.
    pub fn set_front(&mut self, k: u8) { if self.big && self.phase != Phase::Done { self.wreck.front = k; self.beside = Some(k); self.stand(); self.build_yard(); } }
    /// What this shift has earned so far.
    pub fn shift_paid(&self) -> f32 { self.paid - self.wreck.paid }
    /// Reaching the shift's goal adds a little on top, once.
    pub(crate) fn shift_goal(&mut self) {
        if self.wreck.met || self.shift_paid() < self.wreck.goal { return; }
        self.wreck.met = true;
        let extra = (self.wreck.goal * EXTRA).round() as u32;
        self.save.money += extra;
        self.say(format!("Shift goal reached  +{extra}. Stay as long as you like, or leave: the wreck will wait."), 3);
    }
    pub fn wrecked(&self) -> bool { self.paid + self.lost >= self.total * FINISHED }
    /// The shift is over: keep the wreck, or let it go when little is left of it. True when it is finished.
    pub(crate) fn end_wreck(&mut self, release: bool) -> bool {
        if release || self.wrecked() { self.kept.clear(); self.fate = self.wreck.seed.wrapping_mul(5).wrapping_add(7919) & 0xff_ffff; return true; }
        self.kept = self.record();
        false
    }
    /// The wreck as the next shift will find it.
    pub fn record(&mut self) -> String { self.wreck.shift += 1; let s = save(self); self.wreck.shift -= 1; s }
}
