//! Game rules: bodies, cutting, grapple, tethers, hazards and pay.
use crate::math::*;
use crate::ships::*;

pub const COSTS: [[u32; 4]; 6] = [
    [260, 750, 1900, 4200], // cutter
    [220, 650, 1600, 3600], // grapple
    [240, 700, 1700, 3800], // tethers
    [160, 450, 1100, 2400], // air
    [160, 450, 1100, 2400], // thrusters
    [180, 500, 1250, 2700], // suit
];
pub const LAMPS: [f32; 3] = [0.5, 0.75, 0.95];
pub const LASER_RANGE: f32 = 14.0;
pub const GRAB_RANGE: f32 = 20.0;
const ARMOUR: [f32; 5] = [1.0, 0.8, 0.62, 0.45, 0.3];
const DT: f32 = 1.0 / 60.0;

#[derive(Clone, Debug)]
pub struct Body { pub pos: V3, pub rot: Q, pub vel: V3, pub w: V3, pub mass: f32, pub inertia: f32, pub radius: f32, pub fixed: bool, pub alive: bool }
impl Body {
    pub fn at(&self, l: V3) -> V3 { self.pos + self.rot.rot(l) }
    fn vel_at(&self, p: V3) -> V3 { self.vel + self.w.cross(p - self.pos) }
    fn push(&mut self, imp: V3, at: V3) {
        if self.fixed { return; }
        self.vel += imp * (1.0 / self.mass);
        self.w += (at - self.pos).cross(imp) * (1.0 / self.inertia);
        self.w = self.w.limit(3.0);
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum End { Part(usize, V3), Bay(usize) }
pub struct Tether { pub a: End, pub b: End, pub snag: f32, pub detour: f32, pub tries: u32 }
impl Tether { pub fn new(a: End, b: End) -> Tether { Tether { a, b, snag: 0.0, detour: 0.0, tries: 0 } } }
pub struct BayBox { pub pos: V3, pub dir: V3 }
pub const BAY_HALF: V3 = v(4.2, 4.2, 4.2);
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit { None, Part(usize), Joint(usize), Bay(usize) }
#[derive(Clone, Copy)]
pub struct Aim { pub hit: Hit, pub t: f32, pub n: V3, pub p: V3, pub part: Option<usize> }
/// A cut being drawn across a plate. `burn` is how deep each stretch of the line is, `hot` how much it still glows.
pub struct Slice { pub part: usize, pub axis: usize, pub along: usize, pub at: f32, pub burn: Vec<f32>, pub hot: Vec<f32> }
impl Slice { pub fn done(&self) -> f32 { self.burn.iter().sum::<f32>() / self.burn.len() as f32 } }
/// Half of a cut seam, left behind on the part it was welded to.
pub struct Stub { pub part: usize, pub pos: V3, pub half: V3, pub axis: usize, pub side: f32, pub hot: f32 }
pub struct Bit { pub p: V3, pub v: V3, pub life: f32, pub max: f32, pub size: f32, pub col: V3 }
#[derive(Default, Clone, Copy)]
pub struct Input { pub f: bool, pub b: bool, pub l: bool, pub r: bool, pub up: bool, pub down: bool, pub brake: bool, pub roll_l: bool, pub roll_r: bool, pub laser: bool, pub grab: bool }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase { Menu, Play, Done }

pub struct Save { pub money: u32, pub up: [u8; 6], pub best: [u8; 5] }
pub struct Game {
    pub save: Save, pub phase: Phase, pub which: usize, pub time: f32, acc: f32,
    pub parts: Vec<Part>, pub joints: Vec<Joint>, pub bodies: Vec<Body>, pub bays: [BayBox; 3], pub buoys: [V3; 2],
    pub eye: V3, pub vel: V3, pub view: Q, pub roll: f32, pub input: Input,
    pub air: f32, pub suit: f32, pub hurt: f32, pub shake: f32,
    pub aim: Aim, pub cuts: Vec<Slice>, pub active: Option<usize>, pub stubs: Vec<Stub>, pub nick: Option<(usize, V3)>, pub scan: bool, pub beam: Option<V3>,
    pub grab: Option<(usize, V3, f32)>, pub tethers: Vec<Tether>, pub pending: Option<End>,
    pub pressure: bool, pub fuel: bool, pub power: bool, pub core: f32, pub core_loose: bool, pub quench: f32,
    pub total: f32, pub paid: f32, pub lost: f32, pub fee: u32, pub old_best: u8, pub towed: &'static str,
    pub bits: Vec<Bit>, pub ev: Vec<&'static str>, pub msgs: Vec<(String, u8)>, pub rng: Rng, pub jobs: [u32; 3], pub tut: u8, pub has: [bool; 4],
}

const SPARK: V3 = v(1.6, 1.0, 2.6);
const MOLTEN: V3 = v(2.6, 1.0, 0.2);
const FIRE: V3 = v(3.0, 0.9, 0.25);

impl Game {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Game {
        let bay = || BayBox { pos: ZERO, dir: ZERO };
        let mut g = Game {
            save: Save { money: 0, up: [0; 6], best: [0; 5] }, phase: Phase::Menu, which: 0, time: 0.0, acc: 0.0,
            parts: vec![], joints: vec![], bodies: vec![], bays: [bay(), bay(), bay()], buoys: [ZERO; 2],
            eye: ZERO, vel: ZERO, view: QI, roll: 0.0, input: Input::default(), air: 1.0, suit: 100.0, hurt: 0.0, shake: 0.0,
            aim: Aim { hit: Hit::None, t: 99.0, n: ZERO, p: ZERO, part: None }, cuts: vec![], active: None, stubs: vec![], nick: None, scan: false, beam: None,
            grab: None, tethers: vec![], pending: None, pressure: false, fuel: false, power: false, core: 0.0, core_loose: false, quench: 0.0,
            total: 1.0, paid: 0.0, lost: 0.0, fee: 0, old_best: 0, towed: "", bits: vec![], ev: vec![], msgs: vec![], rng: Rng(0x1234567), jobs: [0; 3], tut: 0, has: [false; 4],
        };
        g.load_ship(0);
        g
    }
    pub fn air_max(&self) -> f32 { [170.0, 220.0, 280.0, 350.0, 440.0][self.save.up[3] as usize] }
    pub fn tether_max(&self) -> usize { [3, 4, 6, 8, 10][self.save.up[2] as usize] }
    fn laser(&self) -> f32 { [1.0, 1.5, 2.2, 3.1, 4.4][self.save.up[0] as usize] }
    fn grip(&self) -> f32 { [1700.0, 2700.0, 4200.0, 6500.0, 10000.0][self.save.up[1] as usize] }
    fn tug(&self) -> f32 { [1000.0, 1500.0, 2300.0, 3500.0, 5200.0][self.save.up[2] as usize] }
    fn armour(&self) -> f32 { ARMOUR[self.save.up[5] as usize] }
    pub fn unlocked(&self, i: usize) -> bool { i == 0 || self.save.best[i - 1] as f32 >= LAMPS[0] * 100.0 }
    pub fn lamps(pc: u8) -> u8 { LAMPS.iter().filter(|&&l| pc as f32 >= l * 100.0).count() as u8 }
    pub fn pct(&self) -> u8 { (self.paid / self.total * 100.0 + 0.01).floor().min(100.0) as u8 }
    pub fn fwd(&self) -> V3 { self.view.rot(v(0.0, 0.0, -1.0)) }
    pub fn right(&self) -> V3 { self.view.rot(v(1.0, 0.0, 0.0)) }
    pub fn up(&self) -> V3 { self.view.rot(v(0.0, 1.0, 0.0)) }
    /// Turn in the player's own frame, so it works the same at any roll.
    pub fn look(&mut self, dx: f32, dy: f32) {
        self.view = self.view.mul(Q::axis(v(0.0, 1.0, 0.0), -dx)).mul(Q::axis(v(1.0, 0.0, 0.0), -dy)).norm();
    }
    fn say(&mut self, s: impl Into<String>, kind: u8) { self.msgs.push((s.into(), kind)); }

    pub fn load_ship(&mut self, i: usize) {
        let s = build(i);
        self.which = i;
        self.bays = [
            BayBox { pos: v(-s.wide - 17.0, 1.0, 0.0), dir: v(1.0, 0.0, 0.0) },
            BayBox { pos: v(s.wide + 17.0, 1.0, 0.0), dir: v(-1.0, 0.0, 0.0) },
            BayBox { pos: v(0.0, -1.0, s.rear + 23.0), dir: v(0.0, 0.0, -1.0) },
        ];
        self.buoys = [v(-s.wide - 3.0, 4.5, s.rear + 4.0), v(s.wide + 3.0, 4.5, -s.rear * 0.5)];
        self.total = s.parts.iter().map(|p| p.value).sum();
        let radius = s.parts.iter().map(|p| p.pos.len() + p.half.len()).fold(0.0, f32::max);
        self.bodies = vec![Body { pos: ZERO, rot: QI, vel: ZERO, w: ZERO, mass: 1e9, inertia: 1e9, radius, fixed: true, alive: true }];
        let has = |r| s.parts.iter().any(|p| p.role == r);
        self.has = [has(Role::AirValve), has(Role::FuelValve), has(Role::Breaker), has(Role::Ember)];
        self.pressure = self.has[0];
        self.fuel = self.has[1];
        self.power = self.has[2];
        self.eye = v(4.5, 2.2, s.rear + 9.0);
        self.parts = s.parts;
        self.joints = s.joints;
        self.vel = ZERO; self.view = QI; self.roll = 0.0; self.look(-0.35, 0.12);
        self.core = 0.0; self.core_loose = false; self.quench = 0.0;
        self.paid = 0.0; self.lost = 0.0; self.fee = 0; self.jobs = [0; 3]; self.towed = "";
        self.grab = None; self.tethers.clear(); self.pending = None; self.cuts.clear(); self.active = None; self.stubs.clear(); self.bits.clear(); self.beam = None; self.scan = false;
        self.aim = Aim { hit: Hit::None, t: 99.0, n: ZERO, p: ZERO, part: None };
        self.input = Input::default(); self.hurt = 0.0; self.shake = 0.0; self.suit = 100.0; self.air = self.air_max();
    }
    pub fn start(&mut self, i: usize) {
        if i > 4 || !self.unlocked(i) { return; }
        self.load_ship(i);
        self.phase = Phase::Play;
        self.tut = if i == 0 { 1 } else { 0 };
        self.old_best = self.save.best[i];
        if i > 0 { self.say(SHIPS[i].warn, 1); }
    }
    pub fn menu(&mut self, i: usize) { self.phase = Phase::Menu; self.load_ship(i.min(4)); }
    pub fn buy(&mut self, i: usize) -> bool {
        if i > 5 { return false; }
        let l = self.save.up[i] as usize;
        if l >= 4 || self.save.money < COSTS[i][l] { return false; }
        self.save.money -= COSTS[i][l];
        self.save.up[i] += 1;
        self.ev.push("buy");
        true
    }
    /// Ends the shift. `why` is empty for a normal finish; otherwise the player was towed home for a fee.
    pub fn finish(&mut self, why: &'static str) {
        if self.phase != Phase::Play { return; }
        self.phase = Phase::Done;
        self.towed = why;
        if !why.is_empty() { self.fee = ((self.paid * 0.15) as u32).min(self.save.money); self.save.money -= self.fee; }
        let pc = self.pct();
        if why.is_empty() && pc >= 75 && self.lost < 0.5 { self.credit(""); }
        if pc > self.save.best[self.which] { self.save.best[self.which] = pc; }
        self.input = Input::default();
        self.beam = None;
        self.grab = None;
        self.ev.push(if why.is_empty() { "win" } else { "fail" });
    }

    // ---- geometry ----
    pub fn ppos(&self, i: usize) -> V3 { self.bodies[self.parts[i].body].at(self.parts[i].pos) }
    pub fn jpos(&self, i: usize) -> V3 { self.bodies[self.parts[self.joints[i].a].body].at(self.joints[i].pos) }
    pub fn end_pos(&self, e: End) -> V3 {
        match e { End::Part(i, l) => self.bodies[self.parts[i].body].at(self.parts[i].pos + l), End::Bay(k) => self.bays[k].pos }
    }
    pub fn cast(&self, o: V3, d: V3, max: f32, bays: bool) -> Aim {
        let mut best = Aim { hit: Hit::None, t: max, n: ZERO, p: o + d * max, part: None };
        for (i, p) in self.parts.iter().enumerate() {
            if !p.alive { continue; }
            let b = &self.bodies[p.body];
            let (lo, ld) = (b.rot.inv(o - b.pos) - p.pos, b.rot.inv(d));
            let tc = -lo.dot(ld);
            if (lo + ld * tc).len() > p.half.len() { continue; }
            let h = match p.shape {
                Shape::Ball => ray_ellipsoid(lo, ld, p.half),
                Shape::Cyl(a) | Shape::Cone(a, _) => { let mut h = p.half * 0.88; h[a] = p.half[a]; ray_box(lo, ld, h) }
                _ => ray_box(lo, ld, p.half),
            };
            if let Some((t, n)) = h {
                if t < best.t { best = Aim { hit: Hit::Part(i), t, n: b.rot.rot(n), p: o + d * t, part: Some(i) }; }
            }
        }
        let mut jt = best.t + 0.12;
        for (i, j) in self.joints.iter().enumerate() {
            if !j.alive { continue; }
            let b = &self.bodies[self.parts[j.a].body];
            if let Some((t, n)) = ray_box(b.rot.inv(o - b.pos) - j.pos, b.rot.inv(d), j.half + v(0.05, 0.05, 0.05)) {
                if t < jt && t < max { jt = t; best.hit = Hit::Joint(i); best.t = t; best.n = b.rot.rot(n); best.p = o + d * t; }
            }
        }
        if bays {
            for (k, b) in self.bays.iter().enumerate() {
                if let Some((t, n)) = ray_box(o - b.pos, d, BAY_HALF) {
                    if t < best.t { best = Aim { hit: Hit::Bay(k), t, n, p: o + d * t, part: None }; }
                }
            }
        }
        best
    }
    pub fn loose(&self, i: usize) -> bool { !self.bodies[self.parts[i].body].fixed }
    /// The long axis a cut would divide, chosen from how the player is facing it.
    pub fn slice_axis(&self, i: usize, n: V3) -> Option<usize> {
        let p = &self.parts[i];
        if p.shape != Shape::Box || p.bay != Bay::Press { return None; }
        let b = &self.bodies[p.body];
        let (ln, lr) = (b.rot.inv(n), b.rot.inv(self.right()));
        let na = (0..3).max_by(|&a, &c| ln[a].abs().total_cmp(&ln[c].abs())).unwrap();
        let mut ax: Vec<usize> = (0..3).filter(|&a| a != na).collect();
        ax.sort_by(|&a, &c| lr[c].abs().total_cmp(&lr[a].abs()));
        ax.into_iter().find(|&a| p.half[a] >= 0.7)
    }

    // ---- breaking things apart ----
    fn rebuild(&mut self, b: usize, from: V3) {
        fn root(g: &mut [usize], mut i: usize) -> usize { while g[i] != i { g[i] = g[g[i]]; i = g[i]; } i }
        let ids: Vec<usize> = (0..self.parts.len()).filter(|&i| self.parts[i].alive && self.parts[i].body == b).collect();
        if ids.is_empty() { self.bodies[b].alive = false; return; }
        let mut grp: Vec<usize> = (0..self.parts.len()).collect();
        for j in self.joints.iter().filter(|j| j.alive) { let (x, y) = (root(&mut grp, j.a), root(&mut grp, j.b)); grp[x] = y; }
        let mut sets: Vec<(usize, Vec<usize>)> = vec![];
        for &i in &ids {
            let r = root(&mut grp, i);
            match sets.iter_mut().find(|s| s.0 == r) { Some(s) => s.1.push(i), None => sets.push((r, vec![i])) }
        }
        let old = self.bodies[b].clone();
        let mut kept = false;
        for (_, set) in sets {
            // the yard clamps hold the keel until nothing else is attached to it
            if old.fixed && set.len() > 1 && set.iter().any(|&i| self.parts[i].anchor) { kept = true; continue; }
            let mass: f32 = set.iter().map(|&i| self.parts[i].mass).sum();
            let com = set.iter().fold(ZERO, |a, &i| a + self.parts[i].pos * self.parts[i].mass) * (1.0 / mass);
            let (mut inertia, mut radius) = (0.0, 0.0f32);
            for &i in &set {
                let p = &self.parts[i];
                let d = p.pos - com;
                inertia += p.mass * (d.dot(d) * 0.67 + p.half.dot(p.half) * 0.25);
                radius = radius.max(d.len() + p.half.len());
            }
            let pos = old.at(com);
            let (vel, w) = if old.fixed { ((pos - from).norm() * 0.14, self.rng.dir() * 0.015) } else { (old.vel_at(pos), old.w) };
            let n = self.bodies.len();
            self.bodies.push(Body { pos, rot: old.rot, vel, w, mass, inertia: inertia.max(1.0), radius, fixed: false, alive: true });
            for j in &mut self.joints { if j.alive && set.contains(&j.a) { j.pos -= com; } }
            for &i in &set { self.parts[i].pos -= com; self.parts[i].body = n; }
        }
        if !kept { self.bodies[b].alive = false; }
    }
    fn drop_part(&mut self, i: usize) {
        self.parts[i].alive = false;
        for j in &mut self.joints { if j.a == i || j.b == i { j.alive = false; } }
        self.tethers.retain(|t| ![t.a, t.b].iter().any(|e| matches!(e, End::Part(k, _) if *k == i)));
        if matches!(self.pending, Some(End::Part(k, _)) if k == i) { self.pending = None; }
        if matches!(self.grab, Some((k, _, _)) if k == i) { self.grab = None; }
        self.cuts.retain(|c| c.part != i);
        self.active = None;
        self.stubs.retain(|c| c.part != i);
    }
    /// Which way a seam's slot runs, and which way its halves part.
    pub fn seam_axes(&self, k: usize) -> (usize, usize) {
        let j = &self.joints[k];
        let (p, q) = (&self.parts[j.a], &self.parts[j.b]);
        let apart = |i: usize| (p.pos[i] - q.pos[i]).abs() / (p.half[i] + q.half[i]);
        let gap = (0..3).max_by(|&a, &b| apart(a).total_cmp(&apart(b))).unwrap();
        let along = (0..3).filter(|&i| i != gap).max_by(|&a, &b| j.half[a].total_cmp(&j.half[b])).unwrap();
        (along, gap)
    }
    pub fn cut_joint(&mut self, k: usize) {
        let (a, b, at) = (self.joints[k].a, self.joints[k].b, self.jpos(k));
        self.joints[k].alive = false;
        let (along, gap) = self.seam_axes(k);
        let (jp, jh) = (self.joints[k].pos, self.joints[k].half);
        let sa = if self.parts[a].pos[gap] >= self.parts[b].pos[gap] { 1.0 } else { -1.0 };
        for (i, side) in [(a, sa), (b, -sa)] {
            let (mut p, mut h) = (jp, jh);
            h[gap] = jh[gap] * 0.5 - 0.012;
            p[gap] += side * jh[gap] * 0.5;
            h[along] *= 0.98;
            self.stubs.push(Stub { part: i, pos: p - self.parts[i].pos, half: h, axis: gap, side: -side, hot: 1.0 });
        }
        self.burst(at, 5, 0.9, MOLTEN);
        self.ev.push("cut");
        self.rebuild(self.parts[a].body, at);
        self.consequences(&[a, b], at);
        if self.tut == 2 { self.tut = 3; }
    }
    fn consequences(&mut self, who: &[usize], at: V3) {
        if self.power && who.iter().any(|&i| self.parts[i].role == Role::Coil) {
            self.say("Shock! The coils are still live.", 2);
            self.ev.push("zap");
            self.hit(28.0);
            self.burst(at, 30, 6.0, v(0.8, 1.4, 3.0));
        }
        if !self.core_loose && who.iter().any(|&i| self.parts[i].role == Role::Ember) {
            self.core_loose = true;
            self.say("The ember is loose and heating up. Get it to the Vault. Press E on it to cool it.", 2);
            self.ev.push("alarm");
        }
        if self.pressure && who.iter().any(|&i| self.parts[i].sealed) {
            self.pressure = false;
            self.say("The cabin burst open. Vent the air first next time.", 2);
            let s: Vec<V3> = (0..self.parts.len()).filter(|&i| self.parts[i].sealed && self.parts[i].alive).map(|i| self.ppos(i)).collect();
            let c = s.iter().fold(ZERO, |a, &p| a + p) * (1.0 / s.len().max(1) as f32);
            self.blast(c, 9.0, 45.0, 4.0, false);
        }
    }
    pub fn cut_part(&mut self, i: usize, axis: usize, at: f32) {
        let h = self.parts[i].half[axis];
        let mut q = self.parts[i].clone();
        let f = (at + h) / (2.0 * h);
        let (da, db) = ((at - h) * 0.5, (at + h) * 0.5);
        let p = &mut self.parts[i];
        p.half[axis] = (at + h) * 0.5 - 0.035;
        p.pos[axis] += da;
        p.mass *= f; p.value *= f; p.hot[axis * 2 + 1] = 1.0; p.burnt[axis * 2 + 1] = true; p.heat = 0.0;
        q.half[axis] = (h - at) * 0.5 - 0.035;
        q.pos[axis] += db;
        q.mass *= 1.0 - f; q.value *= 1.0 - f; q.hot[axis * 2] = 1.0; q.burnt[axis * 2] = true; q.heat = 0.0;
        if q.anchor { if f > 0.5 { q.anchor = false; } else { p.anchor = false; } }
        let line = q.pos[axis] - q.half[axis];
        let n = self.parts.len();
        let body = q.body;
        let mut lp = q.pos;
        lp[axis] = line;
        let wp = self.bodies[body].at(lp);
        self.parts.push(q);
        for j in &mut self.joints {
            if j.alive && j.pos[axis] > line { if j.a == i { j.a = n; } if j.b == i { j.b = n; } }
        }
        let fix = |k: &mut usize, l: &mut V3| if *k == i { if l[axis] > at { *k = n; l[axis] -= db; } else { l[axis] -= da; } };
        for t in &mut self.tethers {
            if let End::Part(k, l) = &mut t.a { fix(k, l); }
            if let End::Part(k, l) = &mut t.b { fix(k, l); }
        }
        if let Some(End::Part(k, l)) = &mut self.pending { fix(k, l); }
        if let Some((k, l, _)) = &mut self.grab { fix(k, l); }
        for c in &mut self.stubs { fix(&mut c.part, &mut c.pos); }
        self.cuts.retain(|c| c.part != i);
        self.active = None;
        self.burst(wp, 6, 0.8, MOLTEN);
        self.ev.push("slice");
        self.rebuild(body, wp);
        self.consequences(&[i], wp);
    }
    pub fn burst(&mut self, p: V3, n: usize, sp: f32, col: V3) {
        for _ in 0..n {
            if self.bits.len() > 500 { return; }
            let d = self.rng.dir();
            let s = self.rng.r(0.2, 1.0);
            let l = self.rng.r(0.3, 1.1);
            let size = self.rng.r(0.02, 0.06);
            self.bits.push(Bit { p, v: d * (s * sp), life: l, max: l, size, col });
        }
    }
    fn hit(&mut self, dmg: f32) {
        self.suit -= dmg * self.armour();
        self.hurt = 1.0;
        self.shake = self.shake.max((dmg / 40.0).min(1.0));
    }
    pub fn blast(&mut self, at: V3, radius: f32, dmg: f32, kick: f32, tear: bool) {
        self.ev.push("boom");
        self.burst(at, 90, 12.0, FIRE);
        self.burst(at, 40, 5.0, v(1.2, 1.0, 0.9));
        let d = (self.eye - at).len();
        if d < radius * 1.3 {
            let f = 1.0 - d / (radius * 1.3);
            self.hit(dmg * (0.3 + 0.7 * f));
            self.vel += (self.eye - at).norm() * (9.0 * f);
        }
        for i in 0..self.parts.len() {
            if !self.parts[i].alive { continue; }
            let d = (self.ppos(i) - at).len();
            if d >= radius { continue; }
            let k = if self.parts[i].bay == Bay::Vault { 0.5 } else { 0.25 } * (1.0 - d / radius);
            let l = self.parts[i].value * k;
            self.parts[i].value -= l;
            self.lost += l;
            self.parts[i].glow = 1.0;
        }
        if tear {
            let hit: Vec<usize> = (0..self.joints.len()).filter(|&k| self.joints[k].alive && (self.jpos(k) - at).len() < radius * 0.55).collect();
            let mut who = vec![];
            for k in hit { who.push(self.joints[k].a); who.push(self.joints[k].b); self.joints[k].alive = false; }
            let mut bs: Vec<usize> = who.iter().map(|&i| self.parts[i].body).collect();
            bs.sort();
            bs.dedup();
            for b in bs { self.rebuild(b, at); }
            who.retain(|&i| self.parts[i].alive);
            self.consequences(&who, at);
        }
        for b in self.bodies.iter_mut().filter(|b| b.alive && !b.fixed) {
            let d = b.pos - at;
            let l = d.len();
            if l < radius { b.vel += d.norm() * (kick * (1.0 - l / radius) * (300.0 / b.mass).min(1.5)); }
        }
        self.shake = 1.0;
    }
    fn explode(&mut self, first: usize) {
        let mut q = vec![first];
        while let Some(i) = q.pop() {
            if !self.parts[i].alive { continue; }
            let (at, body) = (self.ppos(i), self.parts[i].body);
            self.lost += self.parts[i].value;
            self.drop_part(i);
            self.rebuild(body, at);
            self.blast(at, 8.0, 65.0, 7.0, true);
            for k in 0..self.parts.len() {
                if self.parts[k].alive && self.parts[k].role == Role::Fuel && (self.ppos(k) - at).len() < 4.5 { q.push(k); }
            }
        }
    }

    // ---- player actions ----
    pub fn press_tether(&mut self) {
        if self.phase != Phase::Play { return; }
        let a = self.cast(self.eye, self.fwd(), 80.0, true);
        let part = match a.hit { Hit::Joint(j) => Some(self.joints[j].a), Hit::Part(i) => Some(i), _ => None };
        let e = match (a.hit, part) {
            (Hit::Bay(k), _) => End::Bay(k),
            (_, Some(i)) if a.t < 24.0 => { let b = &self.bodies[self.parts[i].body]; End::Part(i, b.rot.inv(a.p - b.pos) - self.parts[i].pos) }
            _ => {
                let had = self.pending.take().is_some();
                self.say(if had { "Tether dropped." } else { "Nothing in tether range." }, 0);
                return;
            }
        };
        match self.pending {
            None => {
                if let End::Bay(_) = e { self.say("Tether a piece first, then the bay.", 0); return; }
                if self.tethers.len() >= self.tether_max() { self.say("All tethers are in use. Press X to release them.", 1); self.ev.push("deny"); return; }
                self.pending = Some(e);
                self.ev.push("click");
            }
            Some(a) => {
                let body = |e: End| if let End::Part(i, _) = e { Some(self.parts[i].body) } else { None };
                let same = body(a) == body(e);
                self.pending = None;
                if same { self.say("Both ends are on the same piece.", 0); return; }
                self.tethers.push(Tether::new(a, e));
                self.ev.push("tether");
                if self.tut == 4 && matches!(e, End::Bay(_)) { self.tut = 5; }
            }
        }
    }
    pub fn press_release(&mut self) {
        if !self.tethers.is_empty() || self.pending.is_some() { self.tethers.clear(); self.pending = None; self.ev.push("click"); }
    }
    pub fn press_push(&mut self) {
        let f = self.fwd();
        let i = match self.grab.take() { Some((i, _, _)) => i, None => match self.aim.part { Some(i) if self.aim.t < 6.0 => i, _ => return } };
        let g = self.grip();
        let b = self.parts[i].body;
        if self.bodies[b].fixed { self.vel -= f * 5.0; } else {
            let m = self.bodies[b].mass;
            self.bodies[b].vel += f * (g * 1.1 / m).min(11.0);
            self.vel -= f * (m / 400.0).min(3.0);
        }
        self.ev.push("push");
        self.input.grab = false;
    }
    /// What E would do right now.
    pub fn usable(&self) -> Option<(usize, &'static str)> {
        let i = self.aim.part?;
        if self.aim.t > 6.0 || !self.parts[i].alive { return None; }
        match self.parts[i].role {
            Role::AirValve if self.pressure => Some((i, "Vent the cabin air")),
            Role::FuelValve if self.fuel => Some((i, "Close the fuel line")),
            Role::Breaker if self.power => Some((i, "Cut power to the coils")),
            Role::Ember if self.core_loose && self.quench <= 0.0 => Some((i, "Cool the ember")),
            _ => None,
        }
    }
    pub fn press_use(&mut self) {
        let Some((i, _)) = self.usable() else { return };
        let p = self.ppos(i);
        match self.parts[i].role {
            Role::AirValve => { self.pressure = false; self.say("Cabin vented. Safe to cut.", 3); self.ev.push("vent"); self.burst(p, 50, 7.0, v(0.8, 1.0, 1.2)); }
            Role::FuelValve => { self.fuel = false; self.say("Fuel line closed. The tanks are safe to cut.", 3); self.ev.push("valve"); }
            Role::Breaker => { self.power = false; self.say("Coils are dead. Safe to cut.", 3); self.ev.push("valve"); }
            Role::Ember => { self.core = (self.core - 0.45).max(0.0); self.quench = 14.0; self.ev.push("vent"); self.burst(p, 40, 5.0, v(0.6, 1.1, 1.4)); }
            _ => {}
        }
    }

    // ---- stepping ----
    pub fn tick(&mut self, dt: f32) {
        self.acc += dt.clamp(0.0, 0.1);
        while self.acc >= DT { self.acc -= DT; self.step(); }
    }
    pub fn step(&mut self) {
        self.time += DT;
        for b in &mut self.bits { b.p += b.v * DT; b.life -= DT; }
        self.bits.retain(|b| b.life > 0.0);
        self.hurt = (self.hurt - DT * 1.5).max(0.0);
        self.shake = (self.shake - DT * 1.6).max(0.0);
        for p in &mut self.parts { p.glow = (p.glow - DT * 0.3).max(0.0); p.heat = (p.heat - DT * 0.4).max(0.0); for h in &mut p.hot { *h = (*h - DT * 0.16).max(0.0); } }
        for c in &mut self.cuts { for h in &mut c.hot { *h = (*h - DT * 0.16).max(0.0); } }
        for c in &mut self.stubs { c.hot = (c.hot - DT * 0.18).max(0.0); }
        if self.phase != Phase::Play { self.physics(); return; }
        self.player();
        self.tools();
        self.physics();
        self.hazards();
        self.deliver();
        if self.suit <= 0.0 { self.suit = 0.0; self.finish("Your suit failed. The yard towed you home."); }
        else if self.air <= 0.0 { self.air = 0.0; self.finish("You ran out of air. The yard towed you home."); }
        else if !self.parts.iter().any(|p| p.alive) { self.finish(""); }
    }
    fn player(&mut self) {
        let (f, r, i) = (self.fwd(), self.right(), self.input);
        let s = |a: bool, b: bool| a as i32 as f32 - b as i32 as f32;
        let dir = (f * s(i.f, i.b) + r * s(i.r, i.l) + self.up() * s(i.up, i.down)).norm();
        self.roll += ((s(i.roll_l, i.roll_r) * 1.5) - self.roll) * (6.0 * DT);
        self.view = self.view.mul(Q::axis(v(0.0, 0.0, 1.0), self.roll * DT)).norm();
        let lv = self.save.up[4] as usize;
        let (acc, top) = ([10.0, 12.0, 14.5, 17.0, 20.0][lv], [7.0, 8.5, 10.0, 12.0, 14.0][lv]);
        let pushing = dir.len() > 0.1;
        if pushing { self.vel += dir * (acc * DT); if self.tut == 1 && self.vel.len() > 3.0 { self.tut = 2; } }
        let drag = if i.brake { 4.0 } else if i.laser && !pushing { 1.6 } else { 0.07 };
        self.vel *= 1.0 - drag * DT;
        let sp = self.vel.len();
        if sp > top { self.vel *= 1.0 - (10.0 * DT * (sp / top - 1.0)).min(0.2); }
        self.eye += self.vel * DT;
        let rad = 0.45;
        for i in 0..self.parts.len() {
            let p = &self.parts[i];
            if !p.alive { continue; }
            let b = &self.bodies[p.body];
            let l = b.rot.inv(self.eye - b.pos) - p.pos;
            if l.len() > p.half.len() + rad { continue; }
            let mut h = p.half;
            if let Shape::Cyl(a) | Shape::Cone(a, _) = p.shape { let k = h[a]; h *= 0.88; h[a] = k; }
            let (n, d) = if p.shape == Shape::Ball {
                let k = v(l.x / h.x, l.y / h.y, l.z / h.z).len().max(0.01);
                (l.norm(), l.len() * (1.0 - 1.0 / k))
            } else {
                let q = v(l.x.clamp(-h.x, h.x), l.y.clamp(-h.y, h.y), l.z.clamp(-h.z, h.z));
                let d = l - q;
                if d.len() > 1e-4 { (d.norm(), d.len()) } else {
                    let a = (0..3).min_by(|&a, &c| (h[a] - l[a].abs()).total_cmp(&(h[c] - l[c].abs()))).unwrap();
                    let mut n = ZERO;
                    n[a] = l[a].signum();
                    (n, -(h[a] - l[a].abs()))
                }
            };
            if d >= rad { continue; }
            let n = b.rot.rot(n);
            let bi = p.body;
            self.eye += n * (rad - d).min(0.2);
            let at = self.eye - n * rad;
            let vn = (self.vel - self.bodies[bi].vel_at(at)).dot(n);
            if vn < 0.0 {
                let heavy = if self.bodies[bi].fixed { 1.0 } else { let m = self.bodies[bi].mass; m / (m + 110.0) };
                self.vel -= n * (vn * 1.15 * heavy);
                self.bodies[bi].push(n * (vn * 110.0 * heavy), at);
                if vn < -8.5 && heavy > 0.5 { self.hit((-vn - 7.0) * 5.0); self.ev.push("bump"); }
            }
        }
        for b in &self.bays {
            let d = self.eye - b.pos;
            if d.x.abs() < 5.0 && d.y.abs() < 5.0 && d.z.abs() < 5.0 { self.vel += b.dir * (45.0 * DT); }
        }
        let d = self.eye.len();
        if d > 75.0 { self.vel -= self.eye * ((d - 75.0) * 0.02 * DT); }
        self.air -= DT;
        if self.buoys.iter().any(|&b| (self.eye - b).len() < 4.5) {
            let m = self.air_max();
            if self.air < m - 2.0 && self.time % 0.5 < DT { self.ev.push("air"); }
            self.air = (self.air + 45.0 * DT).min(m);
            self.suit = (self.suit + 8.0 * DT).min(100.0);
        } else if self.air < 30.0 && self.time % 2.0 < DT { self.ev.push("low"); }
    }
    fn tools(&mut self) {
        self.aim = self.cast(self.eye, self.fwd(), 80.0, true);
        self.beam = None;
        if !self.input.laser { self.active = None; self.nick = None; }
        if self.input.laser && self.grab.is_none() {
            let reach = self.aim.t < LASER_RANGE;
            self.beam = Some(if reach { self.aim.p } else { self.eye + self.fwd() * LASER_RANGE });
            if reach {
                if self.rng.f() < 0.3 { self.burst(self.aim.p, 1, 1.6, SPARK); }
                match self.aim.hit {
                    Hit::Joint(k) => {
                        self.joints[k].heat += DT * self.laser() / (self.joints[k].tough * 0.95);
                        // the beam follows the slot it is opening
                        let (along, _) = self.seam_axes(k);
                        let (mut tip, h) = (self.joints[k].pos, self.joints[k].half);
                        tip[along] += h[along] * (self.joints[k].heat.min(1.0) * 2.0 - 1.0);
                        let b = &self.bodies[self.parts[self.joints[k].a].body];
                        let (o, dir) = (b.rot.inv(self.eye - b.pos), b.rot.inv(b.at(tip) - self.eye).norm());
                        if let Some((t, _)) = ray_box(o - self.joints[k].pos, dir, h) { self.beam = Some(self.eye + b.rot.rot(dir) * t); }
                        if self.joints[k].heat >= 1.0 { self.cut_joint(k); }
                    }
                    Hit::Part(i) if self.parts[i].role == Role::Fuel && self.fuel => {
                        self.parts[i].heat += DT * 1.4;
                        if self.parts[i].heat > 1.0 { self.say("The tank blew. Close the fuel valve first.", 2); self.explode(i); }
                    }
                    Hit::Part(i) => self.burn_plate(i),
                    _ => {}
                }
            }
        }
        self.grapple();
    }
    /// Carve along a line. Only the stretch under the beam gets deeper, so the player has to draw the cut.
    fn burn_plate(&mut self, i: usize) {
        const R: f32 = 0.3;
        if !matches!(self.active, Some(c) if self.cuts[c].part == i) {
            self.active = None;
            let Some(first) = self.slice_axis(i, self.aim.n) else { return };
            let (b, h) = (&self.bodies[self.parts[i].body], self.parts[i].half);
            let here = b.rot.inv(self.aim.p - b.pos) - self.parts[i].pos;
            let from = match self.nick { Some((k, p)) if k == i => p, _ => { self.nick = Some((i, here)); here } };
            let ln = b.rot.inv(self.aim.n);
            let na = (0..3).max_by(|&a, &c| ln[a].abs().total_cmp(&ln[c].abs())).unwrap();
            let (mut axis, mut along) = (first, (0..3).find(|&a| a != na && a != first).unwrap());
            // thin strips need no sweep; otherwise wait until the player has shown a direction
            if h[along] > 0.35 {
                let d = here - from;
                if d[along].abs().max(d[axis].abs()) < 0.16 { return; }
                if d[axis].abs() > d[along].abs() && h[along] >= 0.7 { std::mem::swap(&mut axis, &mut along); }
            }
            let at = from[axis].clamp(0.35 - h[axis], h[axis] - 0.35);
            let old = self.cuts.iter().position(|c| c.part == i && c.axis == axis && c.along == along && (c.at - at).abs() < 0.6);
            self.active = Some(old.unwrap_or_else(|| {
                let n = ((h[along] * 2.0 / 0.12).ceil() as usize).clamp(4, 80);
                self.cuts.push(Slice { part: i, axis, along, at, burn: vec![0.0; n], hot: vec![0.0; n] });
                self.cuts.len() - 1
            }));
        }
        let c = self.active.unwrap();
        let (axis, along, at) = (self.cuts[c].axis, self.cuts[c].along, self.cuts[c].at);
        let (pw, tough, h) = (self.laser(), SHIPS[self.which].tough.sqrt(), self.parts[i].half);
        let b = &self.bodies[self.parts[i].body];
        let mut l = b.rot.inv(self.aim.p - b.pos) - self.parts[i].pos;
        // forgiving of a shaky hand, but not of pointing somewhere else
        if (l[axis] - at).abs() > 1.1 { return; }
        l[axis] = at;
        self.beam = Some(b.at(self.parts[i].pos + l));
        let wide = h[along];
        let rate = DT * pw * (wide / R).max(1.0) / (tough * (0.4 + wide * 0.45));
        let s = &mut self.cuts[c];
        let n = s.burn.len();
        for k in 0..n {
            let x = ((k as f32 + 0.5) / n as f32 * 2.0 - 1.0) * wide;
            if (x - l[along]).abs() < R { s.burn[k] = (s.burn[k] + rate).min(1.0); s.hot[k] = s.hot[k].max(s.burn[k]); }
        }
        if s.done() >= 0.97 {
            self.cut_part(i, axis, at);
            if self.tut == 6 { self.tut = 7; }
        }
    }
    /// Where along `axis` the current aim point would split a plate.
    pub fn slice_at(&self, i: usize, axis: usize) -> f32 {
        let b = &self.bodies[self.parts[i].body];
        let h = self.parts[i].half[axis];
        (b.rot.inv(self.aim.p - b.pos) - self.parts[i].pos)[axis].clamp(-h + 0.35, h - 0.35)
    }
    fn grapple(&mut self) {
        if !self.input.grab { self.grab = None; return; }
        if self.grab.is_none() && self.aim.t < GRAB_RANGE {
            let i = match self.aim.hit { Hit::Part(i) => i, Hit::Joint(k) => self.joints[k].a, _ => return };
            if !self.parts[i].alive { return; }
            let b = &self.bodies[self.parts[i].body];
            let l = b.rot.inv(self.aim.p - b.pos) - self.parts[i].pos;
            self.grab = Some((i, l, self.aim.t.max(2.5)));
            self.ev.push("grab");
            if self.tut == 3 && self.loose(i) { self.tut = 4; }
        }
        let Some((i, l, dist)) = self.grab else { return };
        let bi = self.parts[i].body;
        let p = self.end_pos(End::Part(i, l));
        let to = p - self.eye;
        if to.len() > GRAB_RANGE + 5.0 { self.grab = None; return; }
        if self.bodies[bi].fixed { if to.len() > 2.2 { self.vel += to.norm() * (15.0 * DT); } return; }
        let want = self.eye + self.fwd() * dist;
        let (g, vel) = (self.grip(), self.vel);
        let b = &mut self.bodies[bi];
        let f = (((want - p) * 9.0 - (b.vel_at(p) - vel) * 5.0) * b.mass).limit(g);
        b.push(f * DT, p);
        b.w *= 1.0 - 2.2 * DT;
        let m = b.mass;
        self.vel -= f * (DT / 900.0) * (m / (m + 300.0));
    }
    fn physics(&mut self) {
        let tug = self.tug();
        let mut stuck = false;
        for t in 0..self.tethers.len() {
            let (a, b) = (self.tethers[t].a, self.tethers[t].b);
            let (pa, pb) = (self.end_pos(a), self.end_pos(b));
            let d = pb - pa;
            let (l, n) = (d.len(), d.norm());
            for (e, s, p) in [(a, 1.0, pa), (b, -1.0, pb)] {
                let End::Part(i, _) = e else { continue };
                let bd = &mut self.bodies[self.parts[i].body];
                if bd.fixed || l < 0.8 { continue; }
                let close = bd.vel_at(p).dot(n * s);
                if let End::Bay(_) = b {
                    // caught on something: try going over, out the back, under, then out the front
                    let tw = &mut self.tethers[t];
                    if tw.detour > 0.0 {
                        tw.detour -= DT;
                        let way = [v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0), v(0.0, 0.0, -1.0)][(tw.tries as usize + 3) % 4];
                        if bd.vel.dot(way) < 6.5 { bd.vel += way * ((tug / bd.mass).min(12.0) * DT); }
                        bd.vel -= n * (bd.vel.dot(n) * 1.5 * DT);
                        bd.w *= 1.0 - 0.9 * DT;
                        continue;
                    }
                    tw.snag = if close < 0.7 { tw.snag + DT } else { (tw.snag - DT * 2.0).max(0.0) };
                    if tw.snag > 1.3 {
                        tw.snag = 0.0; tw.detour = 1.6 + 0.45 * tw.tries.min(8) as f32; tw.tries += 1;
                        if tw.tries == 5 { stuck = true; }
                    }
                }
                // steer out sideways drift so pieces fly straight to the bay
                let side = bd.vel - n * bd.vel.dot(n);
                bd.vel -= side * (0.9 * DT);
                if close < 8.0 { let f = tug.min(bd.mass * 12.0); bd.push(n * (s * f * DT), p); }
                bd.w *= 1.0 - 0.9 * DT;
            }
        }
        if stuck { self.say("A tether is snagged. Grab the piece and guide it out.", 1); }
        let bays = [self.bays[0].pos, self.bays[1].pos, self.bays[2].pos];
        for b in self.bodies.iter_mut().filter(|b| b.alive && !b.fixed) {
            for p in bays { let d = p - b.pos; if d.len() < 8.0 { b.vel += d.norm() * (3.0 * DT); } }
            let l = b.pos.len();
            if l > 60.0 { b.vel -= b.pos * ((l - 60.0) * 0.004 * DT); }
            b.vel *= 1.0 - 0.06 * DT;
            b.w *= 1.0 - 0.25 * DT;
            b.vel = b.vel.limit(14.0);
            b.pos += b.vel * DT;
            b.rot = b.rot.spin(b.w, DT);
        }
        self.collide();
    }
    fn collide(&mut self) {
        let mut by: Vec<Vec<usize>> = vec![vec![]; self.bodies.len()];
        for (i, p) in self.parts.iter().enumerate() { if p.alive { by[p.body].push(i); } }
        let live: Vec<usize> = (0..self.bodies.len()).filter(|&b| self.bodies[b].alive).collect();
        for &a in &live {
            for &b in &live {
                if a == b || (self.bodies[a].fixed && self.bodies[b].fixed) { continue; }
                if (self.bodies[a].pos - self.bodies[b].pos).len() > self.bodies[a].radius + self.bodies[b].radius { continue; }
                for &i in &by[a] {
                    let pi = self.ppos(i);
                    let ri = self.parts[i].half.len();
                    if (pi - self.bodies[b].pos).len() > ri + self.bodies[b].radius { continue; }
                    for &k in &by[b] {
                        if (pi - self.ppos(k)).len() < ri + self.parts[k].half.len() { self.touch(a, i, b, k); }
                    }
                }
            }
        }
    }
    /// Push sample points on part `i` (body `a`) out of part `k` (body `b`).
    fn touch(&mut self, a: usize, i: usize, b: usize, k: usize) {
        let is_box = |p: &Part| p.shape == Shape::Box;
        let shrink = if is_box(&self.parts[i]) { 0.88 } else { 0.62 };
        let h = if is_box(&self.parts[k]) { self.parts[k].half } else { self.parts[k].half * 0.85 };
        for s in 0..14usize {
            let sg = |bit: usize| if s & bit == 0 { -shrink } else { shrink };
            let u = if s < 8 { v(sg(1), sg(2), sg(4)) } else { let mut u = ZERO; u[(s - 8) / 2] = if s % 2 == 0 { -0.88 } else { 0.88 }; u };
            let w = self.bodies[a].at(self.parts[i].pos + self.parts[i].half.mulv(u));
            let l = self.bodies[b].rot.inv(w - self.bodies[b].pos) - self.parts[k].pos;
            let pen = v(h.x - l.x.abs(), h.y - l.y.abs(), h.z - l.z.abs());
            if pen.x <= 0.0 || pen.y <= 0.0 || pen.z <= 0.0 { continue; }
            let ax = (0..3).min_by(|&x, &y| pen[x].total_cmp(&pen[y])).unwrap();
            let mut n = ZERO;
            n[ax] = l[ax].signum();
            let n = self.bodies[b].rot.rot(n);
            let (ba, bb) = (&self.bodies[a], &self.bodies[b]);
            let inv = |b: &Body| if b.fixed { 0.0 } else { let r = (w - b.pos).cross(n); 1.0 / b.mass + r.dot(r) / b.inertia };
            let sum = inv(ba) + inv(bb);
            let vn = (ba.vel_at(w) - bb.vel_at(w)).dot(n);
            if vn < 0.0 {
                let j = n * (-vn * 1.15 / sum);
                self.bodies[a].push(j, w);
                self.bodies[b].push(-j, w);
                if vn < -2.5 && (w - self.eye).len() < 25.0 && self.ev.len() < 12 { self.ev.push("clank"); }
            }
            let fix = n * (pen[ax].min(0.25) * 0.2);
            if !self.bodies[a].fixed { self.bodies[a].pos += fix; } else { self.bodies[b].pos -= fix; }
        }
    }
    pub fn arcing(&self) -> bool { self.power && self.time % 5.0 > 3.6 }
    fn hazards(&mut self) {
        self.quench = (self.quench - DT).max(0.0);
        if self.arcing() {
            if self.time % 5.0 < 3.6 + DT * 1.5 { self.ev.push("arc"); }
            let near = self.parts.iter().enumerate().any(|(i, p)| p.alive && p.role == Role::Coil && (self.ppos(i) - self.eye).len() < 4.2);
            if near {
                self.suit -= 20.0 * DT * self.armour();
                self.hurt = self.hurt.max(0.7);
                if self.time % 0.3 < DT { self.ev.push("zap"); }
            }
        }
        if !self.core_loose { return; }
        match (0..self.parts.len()).find(|&i| self.parts[i].alive && self.parts[i].role == Role::Ember) {
            Some(i) => {
                self.core += DT / 60.0;
                if self.time % (2.2 - 1.7 * self.core.min(1.0)) < DT { self.ev.push("alarm"); }
                if self.core >= 1.0 { self.core_loose = false; self.say("The ember burned out.", 2); self.explode(i); }
            }
            None => self.core_loose = false,
        }
    }
    /// Count a delivery (or "" for a clean shift) towards the ship's work orders.
    fn credit(&mut self, name: &str) {
        for k in 0..3 {
            let j = &JOBS[self.which][k];
            if j.part != name || self.jobs[k] >= j.need { continue; }
            self.jobs[k] += 1;
            if self.jobs[k] == j.need { self.save.money += j.pay; self.say(format!("Work order done: {}  +{}", j.text, j.pay), 3); self.ev.push("order"); }
        }
    }
    fn deliver(&mut self) {
        for b in 0..self.bodies.len() {
            if !self.bodies[b].alive || self.bodies[b].fixed { continue; }
            let pos = self.bodies[b].pos;
            let inside = |k: &usize| { let d = pos - self.bays[*k].pos; d.x.abs() < BAY_HALF.x && d.y.abs() < BAY_HALF.y && d.z.abs() < BAY_HALF.z };
            let Some(k) = (0..3).find(inside) else { continue };
            // a stray that drifted into the wrong bay is bounced out; only pieces tethered or carried to it count
            let held = |e: &End| matches!(e, End::Part(i, _) if self.parts[*i].body == b);
            let sent = self.tethers.iter().any(|t| t.b == End::Bay(k) && held(&t.a)) || matches!(self.grab, Some((i, _, _)) if self.parts[i].body == b);
            if !sent && !self.parts.iter().any(|p| p.alive && p.body == b && p.bay as usize == k) {
                self.bodies[b].vel = self.bays[k].dir * 6.0;
                continue;
            }
            let (mut good, mut bad, mut name, mut got) = (0.0, 0.0, "", vec![]);
            for i in 0..self.parts.len() {
                let p = &self.parts[i];
                if !p.alive || p.body != b { continue; }
                if p.bay as usize == k { good += p.value; got.push(p.name); if name.is_empty() { name = p.name; } } else { bad += p.value; }
                self.drop_part(i);
            }
            for n in got { self.credit(n); }
            self.bodies[b].alive = false;
            let before = self.paid.round() as u32;
            self.paid += good;
            self.lost += bad;
            self.save.money += self.paid.round() as u32 - before;
            let bn = ["Press", "Workshop", "Vault"][k];
            if good > 0.0 {
                self.say(format!("{name} to the {bn}  +{}", good.round().max(1.0)), 3);
                self.ev.push("pay");
                if (3..6).contains(&self.tut) { self.tut = 6; }
            }
            if bad > 0.0 { self.say(format!("Wrong bay: {} marks lost in the {bn}", bad.round().max(1.0)), 2); self.ev.push("deny"); }
            self.burst(pos, 40, 6.0, [v(2.6, 0.8, 0.5), v(0.4, 1.8, 2.2), v(2.4, 1.6, 0.4)][k]);
        }
    }
}
