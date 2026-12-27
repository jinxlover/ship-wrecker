//! Game rules: bodies, cutting, grapple, tethers and pay. Air, fuel, power and the ember are in `systems.rs`.
use crate::grid::Grid;
use crate::{bays::{self, *}, charges::*, magnets::*, math::*};
use crate::rays::*;
use crate::shape::*;
use crate::melt::{Melt, Stream};
use crate::ships::*;
use crate::systems::*;

pub const COSTS: [[u32; 4]; 6] = [
    [260, 750, 1900, 4200], // cutter
    [220, 650, 1600, 3600], // grapple
    [240, 700, 1700, 3800], // tethers
    [160, 450, 1100, 2400], // service kit
    [160, 450, 1100, 2400], // thrusters
    [180, 500, 1250, 2700], // suit
];
/// The score that opens the next ship, by place in `ORDER`. Everything delivered with no speed or safety is 500, so later ships ask for clean, quick work.
pub const OPENS: [u32; SHIPS.len() - 1] = [500, 500, 550, 550, 600, 600, 650, 650, 700, 700, 700, 700, 700, 700];
/// The score on this ship that opens the next one, or nothing for the last ship.
pub fn opens(ship: usize) -> Option<u32> { OPENS.get(place(ship)).copied() }
/// The score on the last ship of `ORDER` that opens the capital ships.
pub const OPENS_CAPITALS: u32 = 700;
/// What a perfect shift is worth: salvage, speed, safety.
pub const POINTS: [f32; 3] = [500.0, 250.0, 250.0];
pub const LASER_RANGE: f32 = 14.0;
/// Half the width of the cutter's blade, and the seconds between shots, for each upgrade level.
pub const BLADE: [f32; 5] = [0.6, 0.8, 1.05, 1.35, 1.7];
pub const RELOAD: [f32; 5] = [0.7, 0.58, 0.47, 0.37, 0.28];
pub const GRAB_RANGE: f32 = 20.0;
const ARMOUR: [f32; 5] = [1.0, 0.8, 0.62, 0.45, 0.3];
pub const DT: f32 = 1.0 / 60.0;

#[derive(Clone, Debug)]
pub struct Body { pub pos: V3, pub rot: Q, pub vel: V3, pub w: V3, pub mass: f32, pub inertia: f32, pub radius: f32, pub fixed: bool, pub alive: bool,
    /// The bay the player has sent this piece to, by tether, by throwing it or by carrying it there.
    pub sent: Option<usize> }
impl Body {
    pub fn at(&self, l: V3) -> V3 { self.pos + self.rot.rot(l) }
    pub fn vel_at(&self, p: V3) -> V3 { self.vel + self.w.cross(p - self.pos) }
    pub fn push(&mut self, imp: V3, at: V3) {
        if self.fixed { return; }
        self.vel += imp * (1.0 / self.mass);
        self.w += (at - self.pos).cross(imp) * (1.0 / self.inertia);
        self.w = self.w.limit(3.0);
    }
}
/// The end of a tether. Offsets are in the part's own frame.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum End { Part(usize, V3), Bay(usize) }
pub struct Tether { pub a: End, pub b: End, pub snag: f32, pub detour: f32, pub tries: u32, pub free: bool }
impl Tether { pub fn new(a: End, b: End) -> Tether { Tether { a, b, snag: 0.0, detour: 0.0, tries: 0, free: false } } }
/// A bay: the middle of its mouth, the way it faces, and how big it is. Its rules are in `bays.rs`.
pub struct BayBox { pub pos: V3, pub dir: V3, pub size: f32 }
/// A piece the bay machinery is pulling in. It is already paid for.
pub struct Intake { pub body: usize, pub bay: usize, pub t: f32, pub dur: f32 }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit { None, Part(usize), Joint(usize), Bay(usize) }
#[derive(Clone, Copy, Debug)]
pub struct Aim { pub hit: Hit, pub t: f32, pub n: V3, pub p: V3, pub part: Option<usize> }
const NOAIM: Aim = Aim { hit: Hit::None, t: 99.0, n: ZERO, p: ZERO, part: None };
/// A scar the blade left on a plate it crossed but did not split. `burn` is how deep each stretch is, `hot` how much it glows.
pub struct Slice { pub part: usize, pub line: [f32; 3], pub lo: f32, pub hi: f32, pub hot: f32 }
/// A cut through a plate or beam. A leaning cut has a different place at each end.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Split { pub axis: usize, pub along: usize, pub at: f32, pub end: f32, pub line: Option<[f32; 3]> }
/// The last shot: where the blade met something, end to end, and how long ago.
#[derive(Clone, Default, Debug)]
pub struct Shot { pub n: u32, pub age: f32, pub line: Vec<V3>, pub on: bool }
/// Something the page should hear or see: a name, a place, how big it was and what it was made of.
#[derive(Clone, Copy, Debug)]
pub struct Ev { pub name: &'static str, pub p: V3, pub m: f32, pub k: u8 }
#[derive(Default, Clone, Copy)]
pub struct Input { pub f: bool, pub b: bool, pub l: bool, pub r: bool, pub up: bool, pub down: bool, pub brake: bool, pub roll_l: bool, pub roll_r: bool, pub laser: bool, pub grab: bool }
/// Room for parts and halves of seams in the picture: the size of the ship's batch in `web/src/engine.js`.
pub const MOST_DRAWN: usize = 2400;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase { Menu, Play, Done }

#[derive(Clone)] pub struct Save { pub money: u32, pub up: [u8; 6], pub best: [u8; SHIPS.len()], pub ext: Ext, pub caps: [Cap; CAPITALS.len()] }
/// What is kept of each capital ship: the best score, the best salvage in percent, and the work orders done.
#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub struct Cap { pub score: u16, pub best: u8, pub orders: u8 }
/// Progress added since the first version. Kept under its own key, so an old save still loads and an old build still reads the rest.
#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub struct Ext { pub shifts: u32, pub earned: u32, pub orders: [u8; SHIPS.len()], pub taught: u8, pub score: [u16; SHIPS.len()],
    /// One bit for each ship that is open. Once open, a ship stays open.
    pub open: u32 }
/// Something done unsafely: what it was, the safety it costs each time, and how often.
pub struct Slip { pub name: &'static str, pub cost: u32, pub count: u32, pub last: f32 }

pub struct Game {
    pub save: Save, pub phase: Phase, pub which: usize, pub time: f32, acc: f32,
    pub parts: Vec<Part>, pub joints: Vec<Joint>, pub bodies: Vec<Body>, pub bays: [BayBox; 3], pub pull: Pull, pub rear: f32, pub yard: Vec<(V3, V3)>,
    pub rooms: Vec<Room>, pub lamps: Vec<Lamp>, pub sections: Vec<Section>, pub leaks: Vec<Leak>, pub venting: Vec<bool>,
    pub fires: Vec<Fire>, pub live: Vec<bool>, pub fed: Vec<bool>, pub arcs: Vec<Arc>, pub shocked: f32, pub purge: f32,
    /// Cold pipes whose pressure is climbing, whether this ship carries cold liquid at all, and when it last said so.
    pub climbing: Vec<usize>, pub gas: Vec<(V3, V3, f32)>, pub icy: bool, pub cold_tick: u32, pub cold_said: f32, pub cold_warned: f32, pub cold_told: Vec<(String, bool)>, pub cold_hurt: (f32, f32), pub draining: Option<usize>,
    pub blown: bool, pub drip: Vec<usize>, pub dry: Vec<usize>, pub core: f32, pub core_loose: bool, pub quench: f32, pub coolant: f32, pub soak: f32,
    /** No room on this ship ever held air. */ pub airless: bool, pub chain: Vec<(usize, f32)>, pub knocks: Vec<usize>, pub hot_charge: Option<usize>,
    pub eye: V3, pub vel: V3, pub view: Q, pub roll: f32, pub thrust: f32, pub pushing: V3, pub input: Input,
    pub suit: f32, pub hurt: f32, pub shake: f32, pub why: &'static str,
    pub aim: Aim, pub cuts: Vec<Slice>, pub shot: Shot, pub reload: f32, pub turned: bool, pub marked: Vec<usize>, pub scan: bool, pub tool: f32,
    pub grab: Option<(usize, V3, f32)>, pub tethers: Vec<Tether>, pub pending: Option<End>, pub intake: Vec<Intake>,
    pub total: f32, pub paid: f32, pub lost: f32, pub burned: f32, pub focus: Option<(usize, f32, f32)>,
    /// Stays that carry their arm alone, and the seconds they still hold.
    pub reeled: bool, pub strain: Vec<(usize, f32)>, pub fee: u32, pub old_open: u32, pub old_score: u16, pub clock: f32, pub slips: Vec<Slip>, pub towed: &'static str,
    pub ev: Vec<Ev>, pub msgs: Vec<(String, u8)>, pub rng: Rng, pub jobs: [u32; 3], pub tut: u8, pub has: [bool; 4], pub dirty: Vec<usize>, pub changed: u32, pub rad: Rad, frame: u32, scratch: Vec<V3>,
    /// Where everything is, and whether this is a giant ship, where far things may rest.
    pub grid: Grid, pub big: bool,
    /// The page lets capital ships be flown before they are earned.
    pub early: bool, pub loads: u32,
    /// The shift on a giant, and the record of its wreck between shifts. See `wreck.rs`.
    pub wreck: crate::wreck::Wreck, pub kept: String, /** A number from the page that picks the story of the next whole giant. */ pub fate: u32, pub beside: Option<u8>, pub mag: Magnets,
    pub melts: Vec<Melt>, /** The blade as last looked at, the second seam it would cut off a mirror, the parts that turn together, whether polish has been announced, and the warning on display. See `mirrors.rs`. */ pub rays: Vec<crate::mirrors::Ray>, pub echo: Option<(usize, f32, f32)>, pub hinges: Vec<crate::mirrors::Hinge>, pub glinted: bool, pub threat: (Option<String>, f32), pub shown: Option<crate::mirrors::Shown>, pub denied: f32, pub streams: Vec<Stream>, pub upright: bool,
    /// Metal wasted so far, by mishap; and whether this press of the trigger has already tapped something.
    pub wasted: Vec<(&'static str, f32)>, pub tapped: bool,
    pub rotors: Vec<crate::spin::Rotor>, /** Said once a shift: how to let a brake off, and what the striped band is. */ pub spin_said: [bool; 2],
    pub machines: Vec<crate::machines::Machine>, /** Being thrown clear of a machine: where to, and steps left. */ pub fling: Option<(V3, u32)>, /** Seconds the blade has rested on the same seam. */ pub steady: f32,
}

impl Game {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Game {
        let bay = || BayBox { pos: ZERO, dir: ZERO, size: 1.0 };
        let mut g = Game {
            save: Save { money: 0, up: [0; 6], best: [0; SHIPS.len()], ext: Ext::default(), caps: Default::default() }, phase: Phase::Menu, which: 0, time: 0.0, acc: 0.0,
            parts: vec![], joints: vec![], bodies: vec![], bays: [bay(), bay(), bay()], pull: Pull::default(), rear: 0.0, yard: vec![],
            rooms: vec![], lamps: vec![], sections: vec![], leaks: vec![], venting: vec![], fires: vec![], live: vec![], fed: vec![], arcs: vec![], shocked: 0.0, purge: 0.0,
            blown: false, drip: vec![], dry: vec![],
            climbing: vec![], gas: vec![], icy: false, cold_tick: 0, cold_said: 0.0, cold_warned: 0.0, cold_told: vec![], cold_hurt: (0.0, 0.0), draining: None,
            core: 0.0, core_loose: false, quench: 0.0, coolant: 0.0, soak: 0.0,
            airless: false, chain: vec![], knocks: vec![], hot_charge: None,
            eye: ZERO, vel: ZERO, view: QI, roll: 0.0, thrust: 0.0, pushing: ZERO, input: Input::default(), suit: 100.0, hurt: 0.0, shake: 0.0, why: "",
            aim: NOAIM, cuts: vec![], shot: Shot::default(), reload: 0.0, turned: false, marked: vec![], scan: false, tool: 0.0,
            grab: None, tethers: vec![], pending: None, intake: vec![],
            total: 1.0, paid: 0.0, lost: 0.0, burned: 0.0, reeled: false, focus: None, strain: vec![], fee: 0, old_open: 0, old_score: 0, clock: 0.0, slips: vec![], towed: "", ev: vec![], msgs: vec![], rng: Rng(0x1234567), jobs: [0; 3], tut: 0, has: [false; 4], dirty: vec![], changed: 0, rad: Rad::default(), frame: 0, scratch: vec![], grid: Grid::default(), big: false, early: false, loads: 0, wreck: Default::default(), kept: String::new(), fate: 0, beside: None, mag: Magnets::default(), rays: vec![], echo: None, hinges: vec![], glinted: false, threat: (None, 0.0), shown: None, denied: -9.0, melts: vec![], streams: vec![], upright: false, wasted: vec![], tapped: false, rotors: vec![], spin_said: [false; 2], machines: vec![], fling: None, steady: 0.0,
        };
        g.load_ship(0);
        g
    }
    /// How much faster rooms vent, lines purge and coils drain.
    pub fn kit(&self) -> f32 { [1.0, 1.3, 1.7, 2.2, 3.0][self.save.up[3] as usize] }
    pub fn tether_max(&self) -> usize { [3, 4, 6, 8, 10][self.save.up[2] as usize] }
    pub fn blade(&self) -> f32 { BLADE[self.save.up[0] as usize] }
    /// The way the blade lies across the view.
    pub fn edge(&self) -> V3 { if self.turned { self.up() } else { self.right() } }
    pub fn grip(&self) -> f32 { [1700.0, 2700.0, 4200.0, 6500.0, 10000.0][self.save.up[1] as usize] }
    pub fn tug(&self) -> f32 { [1000.0, 1500.0, 2300.0, 3500.0, 5200.0][self.save.up[2] as usize] }
    pub fn armour(&self) -> f32 { ARMOUR[self.save.up[5] as usize] }
    /// Open every ship a kept score has earned, and every ship that stands before an open one: a ship put into the order later never locks anyone out of it.
    pub fn open_ships(&mut self) {
        let e = &mut self.save.ext;
        let last = (0..ORDER.len()).rev().find(|&k| e.open >> ORDER[k] & 1 == 1 || k > 0 && e.score[ORDER[k - 1]] as u32 >= OPENS[k - 1]).unwrap_or(0);
        for &s in &ORDER[1..=last] { e.open |= 1 << s; }
    }
    pub fn unlocked(&self, i: usize) -> bool {
        if let Some(k) = capital(i) { return self.early || self.save.caps[k].score > 0 || self.save.ext.score[ORDER[ORDER.len() - 1]] as u32 >= OPENS_CAPITALS; }
        i == 0 || i < SHIPS.len() && self.save.ext.open >> i & 1 == 1
    }
    /// One bit for every ship that is open, capital ships too.
    pub fn all_open(&self) -> u32 { (0..SHIPS.len() + CAPITALS.len()).fold(0, |o, i| o | (self.unlocked(i) as u32) << i) }
    pub fn best_score(&self, i: usize) -> u16 { capital(i).map_or_else(|| self.save.ext.score[i], |k| self.save.caps[k].score) }
    pub fn pct(&self) -> u8 { (self.paid / self.total * 100.0 + 0.01).floor().min(100.0) as u8 }
    /// Points for salvage, speed and safety. Speed is full at half of par, two thirds at par and gone at twice par.
    /// Both bonuses grow with the salvage, so rushing out with an empty hold earns nothing. A lost shift scores nothing.
    pub fn score(&self) -> [u32; 3] {
        let part = (self.paid / self.total).clamp(0.0, 1.0);
        let par = self.par();
        let speed = ((par * 2.0 - self.clock) / (par * 1.5)).clamp(0.0, 1.0);
        let k = if self.towed.is_empty() || self.big { [1.0, speed, if self.big { (self.wreck.care + self.safety() as f32) / (self.wreck.shift + 1) as f32 } else { self.safety() as f32 } / 100.0] } else { [0.0; 3] };
        [0, 1, 2].map(|i| (POINTS[i] * part * k[i]).round() as u32)
    }
    pub fn par(&self) -> f32 { info(self.which).par }
    /// Safety left, in percent, after every mishap this shift.
    pub fn safety(&self) -> u32 { 100u32.saturating_sub(self.slips.iter().map(|s| s.cost * s.count).sum()) }
    /// Mark a mishap. Repeats within a second are the same one.
    pub fn slip(&mut self, name: &'static str, cost: u32) {
        let now = self.time;
        match self.slips.iter_mut().find(|s| s.name == name) {
            Some(s) => { if now - s.last > 1.0 { s.count += 1; } s.last = now; }
            None => self.slips.push(Slip { name, cost, count: 1, last: now }),
        }
    }
    /// The same, but two in one second count as two.
    pub fn slip_each(&mut self, name: &'static str, cost: u32) { if let Some(s) = self.slips.iter_mut().find(|s| s.name == name) { s.last = -9.0; } self.slip(name, cost); }
    pub fn fwd(&self) -> V3 { self.view.rot(v(0.0, 0.0, -1.0)) }
    pub fn right(&self) -> V3 { self.view.rot(v(1.0, 0.0, 0.0)) }
    pub fn up(&self) -> V3 { self.view.rot(v(0.0, 1.0, 0.0)) }
    /// Turn in the player's own frame, so it works the same at any roll.
    pub fn look(&mut self, dx: f32, dy: f32) {
        self.view = self.view.mul(Q::axis(v(0.0, 1.0, 0.0), -dx)).mul(Q::axis(v(1.0, 0.0, 0.0), -dy)).norm();
    }
    /// One shot can bring up the same message several times: it is said once.
    pub fn say(&mut self, s: impl Into<String>, kind: u8) { let s = s.into(); if !self.msgs.iter().any(|m| m.0 == s) { self.msgs.push((s, kind)); } }
    pub fn emit(&mut self, name: &'static str, p: V3, m: f32) { self.emit_k(name, p, m, 0); }
    pub fn emit_k(&mut self, name: &'static str, p: V3, m: f32, k: u8) { if self.ev.len() < 40 { self.ev.push(Ev { name, p, m, k }); } }
    fn beep(&mut self, name: &'static str) { let p = self.eye; self.emit(name, p, 1.0); }

    /// Do a little of the work of building a giant ahead of time. True while there is more.
    pub fn prepare(&mut self, i: usize) -> bool { if capital(i).is_none() || self.phase == Phase::Play { return false; } self.which = i; self.pick(); prepare_big(i, self.story()) }
    pub fn load_ship(&mut self, i: usize) {
        self.big = capital(i).is_some();
        let s = if self.big { self.which = i; self.pick(); build_big(i, self.story()) } else { build(i) };
        self.take_ship(i, s);
        if self.big { self.begin_wreck(); }
    }
    /// Put a finished ship in the yard.
    pub fn take_ship(&mut self, i: usize, s: Ship) {
        self.which = i;
        self.bays = bays::places(s.rear, s.wide, s.start, s.parts.iter().map(|p| p.pos.len() + p.radius).fold(0.0, f32::max), s.parts.iter().map(|p| p.radius).fold(0.0, f32::max));
        self.rear = s.rear;
        self.pull = Pull::default();
        self.total = s.parts.iter().map(|p| p.value).sum();
        let radius = s.parts.iter().map(|p| p.pos.len() + p.radius).fold(0.0, f32::max);
        self.bodies = vec![Body { pos: ZERO, rot: QI, vel: ZERO, w: ZERO, mass: 1e9, inertia: 1e9, radius, fixed: true, alive: true, sent: None }];
        let has = |r| s.parts.iter().any(|p| p.role == r);
        self.has = [s.rooms.iter().any(|r| r.p > 0.0), has(Role::Tank), has(Role::Source), has(Role::Ember)];
        self.icy = has(Role::ColdLine);
        self.climbing.clear(); self.gas.clear(); self.cold_tick = 0; self.cold_said = 0.0; self.cold_warned = 0.0; self.cold_told.clear(); self.cold_hurt = (0.0, 0.0); self.draining = None;
        self.eye = s.start;
        self.parts = s.parts;
        self.joints = s.joints;
        self.rooms = s.rooms;
        self.lamps = s.lamps;
        self.sections = s.sections;
        self.venting = vec![false; self.rooms.len()];
        self.leaks.clear(); self.fires.clear(); self.arcs.clear(); self.shocked = 0.0; self.purge = 0.0;
        self.airless = self.rooms.iter().all(|r| r.p <= 0.02);
        self.chain.clear(); self.knocks.clear(); self.hot_charge = None;
        self.vel = ZERO; self.view = QI; self.roll = 0.0; self.thrust = 0.0; self.pushing = ZERO;
        // face the middle of the ship
        let d = (v(0.0, 0.5, 0.0) - self.eye).norm();
        self.look(d.x.atan2(-d.z), -d.y.asin());
        self.core = 0.45; self.core_loose = false; self.quench = 0.0; self.coolant = 0.0; self.soak = 0.0;
        self.paid = 0.0; self.lost = 0.0; self.burned = 0.0; self.reeled = false; self.focus = None; self.strain.clear(); self.fee = 0; self.clock = 0.0; self.slips.clear(); self.jobs = [0; 3]; self.towed = ""; self.why = "";
        self.grab = None; self.tethers.clear(); self.pending = None; self.intake.clear(); self.cuts.clear(); self.marked.clear(); self.drip.clear(); self.dry.clear(); self.reload = 0.0; self.shot.age = 99.0; self.scan = false; self.tool = 0.0;
        self.aim = NOAIM; self.dirty.clear(); self.changed += 1;
        self.input = Input::default(); self.hurt = 0.0; self.shake = 0.0; self.suit = 100.0;
        self.loads += 1;
        self.grid = Default::default();
        self.load_machines(s.machines);
        self.rotors = s.rotors; self.spin_said = [false; 2];
        self.melts = s.melts; self.hinges = s.hinges; self.rays.clear(); self.echo = None; self.glinted = false; self.threat = (None, 0.0); self.shown = None; self.denied = -9.0; self.streams.clear(); self.wasted.clear(); self.tapped = false; self.upright = s.upright;
        self.magnet_catch();
        self.file_ship();
        self.build_yard();
        self.nets();
        self.load_rays();
    }
    /// The yard's own steel, as boxes the player cannot fly through: the two main beams, a post under each bay and the keel clamps.
    pub(crate) fn build_yard(&mut self) {
        self.yard.clear();
        let low = self.parts.iter().map(|p| p.pos.y - p.radius).fold(0.0, f32::min);
        let y = (low - 4.0).min(-1.8 - self.bays[0].collar());
        let (x, z) = (self.bays[1].pos.x + 1.6, self.bays[2].pos.z + 1.6);
        self.yard.push((v(0.0, y, 0.0), v(x + 1.9, 0.6, 0.6)));
        // a ship held at several frames has a post under each, and the long beam reaches the first of them
        let held: Vec<(usize, f32)> = if self.parts.iter().filter(|p| p.anchor).count() < 2 { vec![] } else { (0..self.parts.len()).filter(|&i| self.parts[i].anchor).map(|i| { let p = &self.parts[i]; (i, p.pos.z + if p.half.z > 1.0 { p.half.z * 0.85 } else { 0.0 }) }).collect() };
        let low = held.iter().map(|h| h.1 - 0.9).fold(0.0, f32::min);
        self.yard.push((v(0.0, y, (z + 1.9 + low) * 0.5), v(0.6, 0.6, (z + 1.9 - low) * 0.5)));
        for b in &self.bays {
            let c = b.pos - b.dir * (2.9 * b.size);
            let top = b.pos.y - b.collar() + 0.5;
            self.yard.push((v(c.x, (top + y) * 0.5, c.z), v(0.6, (top - y) * 0.5, 0.6)));
        }
        // clamps reach up to the keel wherever it hangs over the long beam
        for &(i, z) in &held {
            let mut t = y + 0.7;
            for _ in 0..60 { t += self.parts[i].sdf(v(0.0, t, z)).0.max(0.0); }
            self.yard.push((v(0.0, (t + y) * 0.5, z), v(0.3, (t - y) * 0.5, 0.3)));
        }
        for k in 0..if held.is_empty() { 2 } else { 0 } {
            let z = [0.0, self.rear * 0.45][k];
            let hit = self.cast(v(0.0, y + 0.7, z), v(0.0, 1.0, 0.0), 60.0, false);
            if let Hit::Part(_) = hit.hit { let t = y + 0.7 + hit.t - 0.06; self.yard.push((v(0.0, (t + y) * 0.5, z), v(0.3, (t - y) * 0.5, 0.3))); }
        }
        // a ship with a lug on its roof is held from above as well, by an arm that comes up its left side
        if let Some(p) = self.parts.iter().find(|p| p.name == "Clamp lug") {
            let (x, z, foot) = (-6.0, p.pos.z, p.pos.y + p.half.y);
            let top = foot + 1.4;
            self.yard.push((v(x, (top + y) * 0.5, 0.0), v(0.35, (top - y) * 0.5, 0.35)));
            self.yard.push((v(x, top, z * 0.5), v(0.35, 0.35, z.abs() * 0.5 + 0.35)));
            self.yard.push((v(x * 0.5, top, z), v(-x * 0.5, 0.35, 0.35)));
            self.yard.push((v(0.0, (foot + top) * 0.5, z), v(0.3, (top - foot) * 0.5, 0.3)));
        }
    }
    pub fn start(&mut self, i: usize) {
        if !self.unlocked(i) { return; }
        self.load_ship(i);
        self.phase = Phase::Play;
        self.tut = if i == 0 { 1 } else { 0 };
        self.old_open = self.all_open();
        self.old_score = self.best_score(i);
        if i > 0 { self.say(info(i).warn, 1); }
    }
    pub fn menu(&mut self, i: usize) { self.phase = Phase::Menu; self.load_ship(i.min(SHIPS.len() + CAPITALS.len() - 1)); }
    pub fn buy(&mut self, i: usize) -> bool {
        if i > 5 { return false; }
        let l = self.save.up[i] as usize;
        if l >= 4 || self.save.money < COSTS[i][l] { return false; }
        self.save.money -= COSTS[i][l];
        self.save.up[i] += 1;
        self.beep("buy");
        true
    }
    /// Ends the shift. `why` is empty for a normal finish; otherwise the shift was lost, for a fee.
    pub fn finish(&mut self, why: &'static str) { self.end(why, false) }
    /// The same, and a giant that is not finished is given up as it is: its score counts and the next shift gets a whole one.
    pub fn release(&mut self) { self.end("", true) }
    fn end(&mut self, why: &'static str, release: bool) {
        if self.phase != Phase::Play { return; }
        let done = !self.big || self.end_wreck(release);
        self.phase = Phase::Done;
        self.towed = why;
        if why.is_empty() { self.left_out(); }
        if !why.is_empty() { self.fee = ((if self.big { self.shift_paid() } else { self.paid } * 0.15) as u32).min(self.save.money); self.save.money -= self.fee; }
        let pc = self.pct();
        if done && why.is_empty() && pc >= 75 && self.lost - self.burned < 0.5 && self.burned < self.total * 0.02 { self.credit(""); }
        if done {
            let sc = self.score().iter().sum::<u32>() as u16;
            let (best, score) = match capital(self.which) { Some(k) => { let c = &mut self.save.caps[k]; (&mut c.best, &mut c.score) } None => (&mut self.save.best[self.which], &mut self.save.ext.score[self.which]) };
            *best = pc.max(*best);
            *score = sc.max(*score);
            self.open_ships();
        }
        self.save.ext.shifts += 1;
        self.save.ext.earned = self.save.ext.earned.saturating_add(if self.big { self.shift_paid() } else { self.paid }.round() as u32);
        self.input = Input::default();
        self.grab = None;
        self.beep(if why.is_empty() { "win" } else { "fail" });
    }

    // ---- geometry ----
    /// Where part `i` sits in the world, and how it is turned.
    pub fn pose(&self, i: usize) -> (V3, Q) { let p = &self.parts[i]; let b = &self.bodies[p.body]; (b.at(p.pos), b.rot.mul(p.rot)) }
    pub fn ppos(&self, i: usize) -> V3 { self.pose(i).0 }
    pub fn local(&self, i: usize, w: V3) -> V3 { let (p, q) = self.pose(i); q.inv(w - p) }
    pub fn world(&self, i: usize, l: V3) -> V3 { let (p, q) = self.pose(i); p + q.rot(l) }
    pub fn jrot(&self, i: usize) -> Q { self.bodies[self.parts[self.joints[i].a].body].rot.mul(self.joints[i].rot) }
    pub fn end_pos(&self, e: End) -> V3 { match e { End::Part(i, l) => self.world(i, l), End::Bay(k) => self.bays[k].pos - self.bays[k].dir * 1.2 } }
    pub fn cast(&self, o: V3, d: V3, max: f32, bays: bool) -> Aim { self.cast_past(o, d, max, bays, usize::MAX) }
    /// Cast a ray that ignores one body.
    fn cast_past(&self, o: V3, d: V3, max: f32, bays: bool, skip: usize) -> Aim {
        let mut best = Aim { hit: Hit::None, t: max, n: ZERO, p: o + d * max, part: None };
        // of two things met at the same distance, the one that comes first in the ship counts
        let part = |i: usize, best: &mut Aim| {
            let p = &self.parts[i];
            if !p.alive || p.body == skip { return; }
            let (pp, pq) = self.pose(i);
            let r = pp - o;
            let tc = r.dot(d).max(0.0);
            if (r - d * tc).dot(r - d * tc) > p.radius * p.radius || tc - p.radius > best.t { return; }
            let (lo, ld) = (pq.inv(o - pp), pq.inv(d));
            for q in &p.prims {
                if let Some((t, n)) = q.ray(q.rot.inv(lo - q.pos), q.rot.inv(ld)) {
                    if t < best.t || t == best.t && best.part.is_some_and(|k| i < k) { *best = Aim { hit: Hit::Part(i), t, n: pq.rot(q.rot.rot(n)), p: o + d * t, part: Some(i) }; }
                }
            }
        };
        let drift: Vec<usize> = self.grid.loose.iter().copied().filter(|&b| {
            let (b, r) = (&self.bodies[b], self.bodies[b].pos - o);
            let (tc, l) = (r.dot(d).max(0.0), b.radius + 0.5);
            b.alive && (r - d * tc).dot(r - d * tc) < l * l && tc - l < max
        }).collect();
        self.grid.parts.ray(o, d, max, |i| { part(i, &mut best); best.t + 0.01 });
        for &b in &drift { for &i in &self.grid.by[b] { part(i, &mut best); } }
        // a seam just under a surface still counts, but nothing shows through polish
        let skin = best.t;
        let mut jt = best.t + if best.part.is_some_and(|i| self.gloss(i, best.p).is_some()) { 0.0 } else { 0.12 };
        let mut on = usize::MAX;
        let far = best.t + 0.13;
        let mut seam = |i: usize| {
            let j = &self.joints[i];
            if j.alive {
                let q = self.jrot(i);
                if let Some((t, n)) = ray_box(q.inv(o - self.seam_at(i, 0.0)), q.inv(d), j.half + v(0.05, 0.05, 0.05)) {
                    // a clip on the face of a mirror is not reached through whatever is behind it
                    if t > skin && [j.a, j.b].iter().any(|&i| self.parts[i].role == Role::Mirror) { return jt + 0.01; }
                    if (t < jt || t == jt && i < on) && t < max { jt = t; on = i; best.hit = Hit::Joint(i); best.t = t; best.n = q.rot(n); best.p = o + d * t; }
                }
            }
            jt + 0.01
        };
        self.grid.seams.ray(o, d, far, &mut seam);
        for &b in &drift { for &i in &self.grid.by[b] { for &k in &self.grid.links[i] { if self.joints[k].a == i { seam(k); } } } }
        if bays {
            for (k, b) in self.bays.iter().enumerate() {
                if let Some((t, n)) = b.ray(o, d) {
                    if t < best.t { best = Aim { hit: Hit::Bay(k), t, n, p: o + d * t, part: None }; }
                }
            }
        }
        best
    }
    pub fn loose(&self, i: usize) -> bool { !self.bodies[self.parts[i].body].fixed }
    /// Half sizes along each axis a plate or beam can be divided on, or nothing if it cannot be cut across.
    pub(crate) fn spans(&self, i: usize) -> Option<V3> {
        let p = &self.parts[i];
        if p.bay != Bay::Press || p.prims.len() != 1 { return None; }
        match p.prims[0].form {
            Form::Box => Some(p.prims[0].half),
            Form::Plate(e) => Some(v((e[1] - e[0] + e[3] - e[2]) * 0.25, 0.0, p.prims[0].half.z)),
            _ => None,
        }
    }
    /// How a shot landing at `at` would divide this part: the axis it divides, the axis the cut runs along, where, and for
    /// plates how far the cut leans from one end to the other. Nothing if the strip on either side would be too narrow.
    pub fn split_at(&self, i: usize, n: V3, at: V3) -> Option<Split> { self.split_on(i, n, at, self.fwd().cross(self.edge())) }
    /// The same for a blade lying in any plane, given as its normal.
    pub fn split_on(&self, i: usize, n: V3, at: V3, plane: V3) -> Option<Split> {
        self.spans(i)?;
        // the picture has room for so many pieces and seams, and no more
        if self.parts.len() + self.joints.len() * 2 >= MOST_DRAWN { return None; }
        let g = self.parts[i].prims[0];
        let straight = if g.clipped() { None } else { self.split_straight(i, n, at, plane) };
        let plate = matches!(g.form, Form::Plate(_)) || (g.half.y < 0.2 && g.half.x > 0.35 && g.half.z > 0.35);
        if !plate { return straight; }
        // the line where the blade passes through the plate
        let (b, l) = (self.pose(i).1.inv(plane), self.local(i, at));
        let k = (b.x * b.x + b.z * b.z).sqrt();
        if k < 0.15 { return straight; }
        let (x, z) = (b.x / k, b.z / k);
        if let Some(s) = straight {
            let d = if s.axis == 0 { v(s.end - s.at, 0.0, 2.0 * g.half.z).norm() } else { v(1.0, 0.0, 0.0) };
            if (d.z * x - d.x * z).abs() > 0.9976 { return straight; }
        }
        if g.clips().count() >= 4 { return straight; }
        let p = g.outline();
        let (lo, hi) = p.iter().map(|p| p.0 * x + p.1 * z).fold((1e9f32, -1e9f32), |a, d| (a.0.min(d), a.1.max(d)));
        if hi - lo < 0.5 { return straight; }
        let d = (l.x * x + l.z * z).clamp(lo + 0.18, hi - 0.18);
        let side = |c: [f32; 3]| { let mut q = g; let k = q.clips().count(); q.clip[k] = c; Prim::area(&q.outline()) };
        if side([x, z, d]).min(side([-x, -z, -d])) < 0.08 { return straight; }
        let axis = if x.abs() > z.abs() { 0 } else { 2 };
        Some(Split { axis, along: 2 - axis, at: 0.0, end: 0.0, line: Some([x, z, d]) })
    }
    /// The half of a plate on the near side of a line, with the middle of what is left as its own centre.
    fn slant(g: &Prim, heat: [f32; 4], c: [f32; 3]) -> (Prim, V3, [f32; 4]) {
        let mut q = *g;
        if q.form == Form::Box { q.form = Form::Plate([-q.half.x, q.half.x, -q.half.x, q.half.x]); }
        let k = q.clips().count();
        q.clip[k] = c;
        let p = q.outline();
        let (z0, z1) = p.iter().fold((1e9f32, -1e9f32), |a, p| (a.0.min(p.1), a.1.max(p.1)));
        let mid = v(p.iter().map(|p| p.0).sum::<f32>() / p.len() as f32, 0.0, (z0 + z1) * 0.5);
        let ((l0, r0), (l1, r1)) = (Self::edges(&q, z0), Self::edges(&q, z1));
        let e = [l0 - mid.x, r0 - mid.x, l1 - mid.x, r1 - mid.x];
        let (old, was) = (q.clip, { let mut h = heat; h[k] = 1.0; h });
        let mut hot = [0.0; 4];
        q.clip = [[0.0; 3]; 4];
        let mut n = 0;
        for (o, h) in old.iter().zip(was) {
            // forget lines that no longer touch the piece
            if (o[0] == 0.0 && o[1] == 0.0) || p.iter().filter(|p| (p.0 * o[0] + p.1 * o[1] - o[2]).abs() < 2e-3).count() < 2 { continue; }
            q.clip[n] = [o[0], o[1], o[2] - o[0] * mid.x - o[1] * mid.z];
            hot[n] = h;
            n += 1;
        }
        q.form = Form::Plate(e);
        q.half = v(e.iter().fold(0.0f32, |a, b| a.max(b.abs())), g.half.y, (z1 - z0) * 0.5);
        (q, mid, hot)
    }
    fn split_straight(&self, i: usize, n: V3, at: V3, plane: V3) -> Option<Split> {
        const SIDE: f32 = 0.16;
        let h = self.spans(i)?;
        let q = self.pose(i).1;
        // where the flat of the blade meets the face
        let line = q.inv(n.cross(plane)).norm();
        let (na, l) = (q.inv(n).main(), self.local(i, at));
        let g = self.parts[i].prims[0];
        if let (Form::Plate(_), 1) = (g.form, na) {
            // a line that leaves through both ends of the plate can be followed exactly
            if line.z.abs() > 0.05 {
                let x = |z: f32| l.x + line.x / line.z * (z - l.z);
                let ((l0, r0), (l1, r1)) = (Self::edges(&g, -h.z), Self::edges(&g, h.z));
                let (m0, m1) = (x(-h.z), x(h.z));
                let fits = |m: f32, a: f32, b: f32| m > a - 0.3 && m < b + 0.3 && b - a > SIDE * 3.0;
                if fits(m0, l0, r0) && fits(m1, l1, r1) { return Some(Split { axis: 0, along: 2, at: m0.clamp(l0 + SIDE, r0 - SIDE), end: m1.clamp(l1 + SIDE, r1 - SIDE), line: None }); }
            }
        }
        let (a, b) = ((na + 1) % 3, (na + 2) % 3);
        let (along, axis) = if line[a].abs() > line[b].abs() { (a, b) } else { (b, a) };
        if h[axis] < SIDE * 2.0 { return None; }
        if let (Form::Plate(_), 0) = (g.form, axis) {
            let ((l0, r0), (l1, r1)) = (Self::edges(&g, -h.z), Self::edges(&g, h.z));
            if (r0 - l0).min(r1 - l1) < SIDE * 3.0 { return None; }
            let u = (Self::unit(&g, 0, l) * 0.5 + 0.5).clamp(0.0, 1.0);
            return Some(Split { axis, along, at: mix(l0, r0, u).clamp(l0 + SIDE, r0 - SIDE), end: mix(l1, r1, u).clamp(l1 + SIDE, r1 - SIDE), line: None });
        }
        let x = l[axis].clamp(SIDE - h[axis], h[axis] - SIDE);
        Some(Split { axis, along, at: x, end: x, line: None })
    }
    /// Left and right edge of a plate at height `z`; a box is a plate with straight sides.
    fn edges(p: &Prim, z: f32) -> (f32, f32) {
        match p.form { Form::Plate(e) => { let t = (z / p.half.z * 0.5 + 0.5).clamp(0.0, 1.0); (mix(e[0], e[2], t), mix(e[1], e[3], t)) } _ => (-p.half.x, p.half.x) }
    }
    /// Turn a point on a plate into how far it is along `a` from -1 to 1, following slanted sides.
    fn unit(p: &Prim, a: usize, l: V3) -> f32 {
        if a == 0 { let (x0, x1) = Self::edges(p, l.z); ((l.x - x0) / (x1 - x0)) * 2.0 - 1.0 } else { l[a] / p.half[a] }
    }

    // ---- breaking things apart ----
    pub fn rebuild(&mut self, b: usize, from: V3) {
        fn root(g: &mut [usize], mut i: usize) -> usize { while g[i] != i { g[i] = g[g[i]]; i = g[i]; } i }
        self.changed += 1;
        if self.bodies[b].fixed { self.tear_leads(b); }
        let ids = self.grid.by[b].clone();
        if ids.is_empty() { self.bodies[b].alive = false; return; }
        let mut grp: Vec<usize> = (0..self.parts.len()).collect();
        for &i in &ids { for k in self.seams_on(i) { let j = &self.joints[k]; if j.a == i { let (x, y) = (root(&mut grp, j.a), root(&mut grp, j.b)); grp[x] = y; } } }
        let mut sets: Vec<(usize, Vec<usize>)> = vec![];
        let mut which = vec![usize::MAX; self.parts.len()];
        for &i in &ids {
            let r = root(&mut grp, i);
            if which[r] == usize::MAX { which[r] = sets.len(); sets.push((r, vec![])); }
            sets[which[r]].1.push(i);
        }
        let old = self.bodies[b].clone();
        if !old.fixed && sets.len() == 1 && (self.bodies[b].mass - ids.iter().map(|&i| self.parts[i].mass).sum::<f32>()).abs() < 0.01 { return; }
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
                radius = radius.max(d.len() + p.radius);
            }
            let pos = old.at(com);
            // a cut pushes a piece off a little, unless an open magnet has it already
            let push = if set.iter().any(|&i| self.taker(i).is_some()) { 0.0 } else { 0.14 };
            let (vel, w) = if old.fixed { let (u, t) = self.flung(&set, com); ((pos - from).norm() * push + u, self.rng.dir() * 0.015 + t) } else { (old.vel_at(pos), old.w) };
            let n = self.bodies.len();
            self.bodies.push(Body { pos, rot: old.rot, vel, w, mass, inertia: inertia.max(1.0), radius, fixed: false, alive: true, sent: old.sent });
            for &i in &set { self.parts[i].pos -= com; self.parts[i].body = n; }
            self.grid.by[b].retain(|&i| self.parts[i].body == b);
            for &i in &set {
                self.place(i);
                for x in 0..self.grid.links[i].len() { let k = self.grid.links[i][x]; let j = &mut self.joints[k]; if j.alive && j.a == i { j.pos -= com; self.place_seam(k); } }
            }
            self.grid.by.push(set.clone());
            self.grid.loose.push(n);
            self.grid.awake.push(n);
            self.detached(&set, n, if old.fixed { None } else { Some(old.pos) });
            if old.fixed { self.flew(&set, n); }
        }
        if !kept { self.bodies[b].alive = false; }
    }
    pub fn drop_part(&mut self, i: usize) {
        self.parts[i].alive = false;
        let b = self.parts[i].body;
        self.grid.by[b].retain(|&k| k != i);
        self.place(i);
        for x in 0..self.grid.links[i].len() { let k = self.grid.links[i][x]; self.joints[k].alive = false; self.place_seam(k); if self.joints[k].hot > 0.0 { self.warm_seam(k); } }
        self.tethers.retain(|t| ![t.a, t.b].iter().any(|e| matches!(e, End::Part(k, _) if *k == i)));
        if matches!(self.pending, Some(End::Part(k, _)) if k == i) { self.pending = None; }
        if matches!(self.grab, Some((k, _, _)) if k == i) { self.grab = None; }
        self.cuts.retain(|c| c.part != i);
        self.fires.retain(|f| f.part != i);
        self.changed += 1;
    }
    pub fn cut_joint(&mut self, k: usize) {
        let (a, b, at) = (self.joints[k].a, self.joints[k].b, self.jpos(k));
        let before = self.cut_state(k);
        self.nick(&[a, b]);
        self.joints[k].alive = false;
        self.joints[k].left = 0;
        self.joints[k].hot = 1.0;
        self.warm_seam(k);
        self.place_seam(k);
        self.emit_k("cut", at, 1.0, self.joints[k].kind as u8);
        self.nets();
        self.rebuild(self.parts[a].body, at);
        self.seam_cut(k, at, before);
        self.machine_seam(k, at);
        let _ = (a, b);
        if self.tut == 2 { self.tut = 3; }
    }
    pub fn cut_part(&mut self, i: usize, cut: Split) {
        let (axis, at) = (cut.axis, if cut.axis == 0 { (cut.at + cut.end) * 0.5 } else { cut.at });
        const KERF: f32 = 0.02;
        self.nick(&[i]);
        let mut q = self.parts[i].clone();
        let g = self.parts[i].prims[0];
        let h = g.half;
        // each half gets its own outline and a new centre
        let mut slants = [q.slant; 2];
        let (pa, ca, pb, cb) = if let Some([x, z, d]) = cut.line {
            let (a, b) = (Self::slant(&g, q.slant, [x, z, d - KERF]), Self::slant(&g, q.slant, [-x, -z, -d - KERF]));
            slants = [a.2, b.2];
            (a.0, a.1, b.0, b.1)
        } else if axis == 0 {
            let ((l0, r0), (l1, r1)) = (Self::edges(&g, -h.z), Self::edges(&g, h.z));
            let (m0, m1) = (cut.at, cut.end);
            let make = |a0: f32, b0: f32, a1: f32, b1: f32| {
                let c0 = (a0 + b0 + a1 + b1) * 0.25;
                let e = [a0 - c0, b0 - c0, a1 - c0, b1 - c0];
                let hx = e.iter().fold(0.0f32, |a, b| a.max(b.abs()));
                (Prim { form: if g.form == Form::Box { Form::Box } else { Form::Plate(e) }, half: v(hx, h.y, h.z), ..g }, v(c0, 0.0, 0.0))
            };
            let (x, y) = (make(l0, m0 - KERF, l1, m1 - KERF), make(m0 + KERF, r0, m1 + KERF, r1));
            (x.0, x.1, y.0, y.1)
        } else {
            let (d0, d1) = ((at + h[axis]) * 0.5, (h[axis] - at) * 0.5);
            let (mut s0, mut s1) = (ZERO, ZERO);
            s0[axis] = at - d0; s1[axis] = at + d1;
            let (mut x, mut y) = (g, g);
            x.half[axis] = d0 - KERF; y.half[axis] = d1 - KERF;
            if let (Form::Plate(e), 2) = (g.form, axis) {
                let (l, r) = Self::edges(&g, at);
                for (p, s, mut f) in [(&mut x, &mut s0, [e[0], e[1], l, r]), (&mut y, &mut s1, [l, r, e[2], e[3]])] {
                    let c0 = f.iter().sum::<f32>() * 0.25;
                    for k in &mut f { *k -= c0; }
                    s.x = c0;
                    p.half.x = f.iter().fold(0.0f32, |a, b| a.max(b.abs()));
                    p.form = Form::Plate(f);
                }
            }
            (x, s0, y, s1)
        };
        let f = pa.volume() / (pa.volume() + pb.volume());
        let rot = q.rot;
        let p = &mut self.parts[i];
        p.prims[0] = pa; p.pos += rot.rot(ca); p.tex += ca; p.half = pa.bound(); p.radius = pa.radius();
        p.mass *= f; p.value *= f; p.spoilt *= f; p.heat = 0.0; p.cuts = p.cuts.saturating_add(1); p.slant = slants[0];
        q.prims[0] = pb; q.pos += rot.rot(cb); q.tex += cb; q.half = pb.bound(); q.radius = pb.radius();
        q.cuts = p.cuts; q.spoilt *= 1.0 - f; q.mass *= 1.0 - f; q.value *= 1.0 - f; q.heat = 0.0; q.slant = slants[1];
        if cut.line.is_none() {
            p.hot[axis * 2 + 1] = 1.0; p.burnt[axis * 2 + 1] = true;
            q.hot[axis * 2] = 1.0; q.burnt[axis * 2] = true;
        } else {
            // an end that the cut took off is no longer a face
            for (p, c) in [(&mut *p, ca), (&mut q, cb)] {
                let hz = p.prims[0].half.z;
                for (k, gone) in [(4, c.z - hz > -h.z + 1e-3), (5, c.z + hz < h.z - 1e-3)] { if gone { p.hot[k] = 0.0; p.burnt[k] = false; } }
            }
        }
        if q.anchor { if f > 0.5 { q.anchor = false; } else { p.anchor = false; } }
        let n = self.parts.len();
        let body = q.body;
        let mut lp = ZERO;
        if let Some([x, z, d]) = cut.line { lp = v(x * d, 0.0, z * d); } else { lp[axis] = at; }
        let wp = self.bodies[body].at(self.parts[i].pos + rot.rot(lp - ca));
        // everything fixed to the old plate goes with the half it sits on
        let far = |l: V3| if let Some([x, z, d]) = cut.line { l.x * x + l.z * z > d } else if axis == 0 { l.x > mix(cut.at, cut.end, (l.z / h.z * 0.5 + 0.5).clamp(0.0, 1.0)) } else { l[axis] > at };
        self.part_seams(i, far);
        let fix = |k: &mut usize, l: &mut V3| if *k == i { if far(*l) { *k = n; *l -= cb; } else { *l -= ca; } };
        self.parts.push(q);
        self.file_part(n);
        for x in 0..self.grid.links[i].len() {
            let j = &mut self.joints[self.grid.links[i][x]];
            for (s, o) in j.on.iter_mut().enumerate() {
                let was = o.0;
                fix(&mut o.0, &mut o.1);
                if was != o.0 { if s == 0 { j.a = o.0; } else { j.b = o.0; } }
            }
        }
        for t in &mut self.tethers {
            if let End::Part(k, l) = &mut t.a { fix(k, l); }
            if let End::Part(k, l) = &mut t.b { fix(k, l); }
        }
        if let Some(End::Part(k, l)) = &mut self.pending { fix(k, l); }
        if let Some((k, l, _)) = &mut self.grab { fix(k, l); }
        for l in &mut self.lamps { fix(&mut l.part, &mut l.at); }
        self.cuts.retain(|c| c.part != i);
        self.dirty.push(i);
        self.dirty.push(n);
        self.place(i);
        self.relink(i, &[n]);
        self.warm(i);
        self.warm(n);
        self.emit_k("slice", wp, self.parts[i].mass.min(self.parts[n].mass), self.parts[i].mat as u8);
        self.nets();
        let len = h[if axis == 0 { 2 } else { 0 }] * 2.0;
        self.plate_cut(i, wp, len);
        self.machine_split(i, n);
        self.rebuild(body, wp);
    }
    pub fn hit(&mut self, dmg: f32, why: &'static str) {
        self.suit -= dmg * self.armour();
        self.hurt = 1.0;
        self.why = why;
        self.shake = self.shake.max((dmg / 40.0).min(1.0));
        if dmg > 3.0 { self.beep("hurt"); }
    }
    pub fn blast(&mut self, at: V3, radius: f32, dmg: f32, kick: f32, tear: bool, why: &'static str) {
        self.emit("boom", at, radius / 8.0);
        let d = (self.eye - at).len();
        if d < radius * 1.3 {
            let f = 1.0 - d / (radius * 1.3);
            self.hit(dmg * (0.3 + 0.7 * f), why);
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
            self.warm(i);
        }
        if tear {
            let hit: Vec<usize> = (0..self.joints.len()).filter(|&k| self.joints[k].alive && (self.jpos(k) - at).len() < radius * 0.55).collect();
            let mut who = vec![];
            for k in hit { who.push(self.joints[k].a); who.push(self.joints[k].b); self.joints[k].alive = false; self.joints[k].hot = 1.0; self.warm_seam(k); self.place_seam(k); }
            let mut bs: Vec<usize> = who.iter().map(|&i| self.parts[i].body).collect();
            bs.sort();
            bs.dedup();
            self.nets();
            for b in bs { self.rebuild(b, at); }
        }
        for b in self.bodies.iter_mut().filter(|b| b.alive && !b.fixed) {
            let d = b.pos - at;
            let l = d.len();
            if l < radius { b.vel += d.norm() * (kick * (1.0 - l / radius) * (300.0 / b.mass).min(1.5)); }
        }
        self.shake = 1.0;
    }
    pub fn explode(&mut self, i: usize, why: &'static str) {
        if !self.parts[i].alive { return; }
        if self.parts[i].role == Role::Ember { self.slip("Let the ember burn out", 40); } else { self.slip("Blew up a fuel tank", 30); }
        let (at, body, was) = (self.ppos(i), self.parts[i].body, std::mem::replace(&mut self.blown, true));
        self.lost += self.parts[i].value;
        self.drop_part(i);
        self.nets();
        self.rebuild(body, at);
        self.blast(at, 8.0, 65.0, 7.0, true, why);
        for k in self.of(Role::Tank).to_vec() {
            if self.parts[k].alive && (self.ppos(k) - at).len() < 4.5 { self.explode(k, why); }
        }
        self.blown = was;
    }

    // ---- player actions ----
    /// Every control goes through here, from the page and from the scripted player alike.
    pub fn key(&mut self, k: u32, d: bool) {
        let i = &mut self.input;
        match k { 0 => i.f = d, 1 => i.b = d, 2 => i.l = d, 3 => i.r = d, 4 => i.up = d, 5 => i.down = d, 6 => i.brake = d, 7 => i.laser = d, 8 => i.grab = d, 16 => i.roll_l = d, 17 => i.roll_r = d, _ => {} }
        if !d || self.phase != Phase::Play { return; }
        match k { 10 => self.press_tether(), 11 => self.press_release(), 12 => self.press_push(), 13 => self.press_use(), 14 => { self.turned = !self.turned; self.beep("click"); } 15 => self.scan = !self.scan, _ => {} }
    }
    /// How far off a bay can be picked out. On a giant the bays stand further out, and must be in reach from over the far side of the hull.
    fn bay_reach(&self) -> f32 { if self.big { 130.0 } else { 80.0 } }
    pub fn press_tether(&mut self) {
        if self.phase != Phase::Play { return; }
        let a = self.cast(self.eye, self.fwd(), self.bay_reach(), true);
        let part = match a.hit { Hit::Joint(j) => Some(self.joints[j].a), Hit::Part(i) => Some(i), _ => None };
        let e = match (a.hit, part) {
            (Hit::Bay(k), _) => End::Bay(k),
            // a seated keeper leaves with its magnet
            (_, Some(i)) if a.t < 24.0 => { let i = self.held(self.parts[i].body).filter(|h| h.seat).map_or(i, |h| h.magnet); End::Part(i, self.local(i, a.p)) }
            _ => {
                let had = self.pending.take().is_some();
                self.say(if had { "Tether dropped." } else { "Nothing in tether range." }, 0);
                return;
            }
        };
        match self.pending {
            None => {
                if let End::Bay(_) = e { self.say("Tether a piece first, then the bay.", 0); return; }
                if self.tethers.len() >= self.tether_max() { self.say("All tethers are in use. Press G to release them.", 1); self.beep("deny"); return; }
                self.pending = Some(e);
                self.beep("click");
            }
            Some(a) => {
                let body = |e: End| if let End::Part(i, _) = e { Some(self.parts[i].body) } else { None };
                let same = body(a) == body(e);
                self.pending = None;
                // the same piece twice: send it to the bay that pays for it, if all of it belongs there
                let e = if let (true, End::Part(i, _)) = (same, a) {
                    let (b, k) = (self.parts[i].body, self.parts[i].bay as usize);
                    if !self.bodies[b].fixed && self.mixed(b, k) { self.say("This piece holds parts for more than one bay. Cut them apart first, or aim at a bay to send it all there.", 1); self.beep("deny"); return; }
                    End::Bay(k)
                } else { e };
                if let Some(m) = body(a).and_then(|b| self.held(b)).filter(|h| !h.seat).map(|h| h.magnet) { let n = self.magnet_name(m); self.say(format!("The {n} has it. It leaves when the field closes."), 0); }
                if let (End::Part(i, _), End::Bay(_)) = (a, e) { if let Some(m) = self.last_keeper(i) { let n = self.magnet_name(m); self.say(format!("No keeper to spare. The {n} still needs one."), 2); self.beep("deny"); } }
                self.tethers.push(Tether::new(a, e));
                let p = self.end_pos(a);
                self.emit("tether", p, 1.0);
                if self.tut == 4 && matches!(e, End::Bay(_)) { self.tut = 5; }
            }
        }
    }
    pub fn press_release(&mut self) {
        if !self.tethers.is_empty() || self.pending.is_some() { let had: Vec<usize> = self.tethers.iter().filter_map(|t| if let (End::Part(i, _), End::Bay(_)) = (t.a, t.b) { Some(self.parts[i].body) } else { None }).collect(); self.tethers.clear(); for b in had { self.let_go(b); } self.pending = None; self.beep("click"); }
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
        self.let_go(b);
        self.beep("push");
        self.input.grab = false;
    }

    // ---- stepping ----
    pub fn tick(&mut self, dt: f32) {
        self.acc += dt.clamp(0.0, 0.1);
        while self.acc >= DT { self.acc -= DT; self.step(); }
    }
    pub fn step(&mut self) {
        self.refile();
        self.time += DT;
        self.hurt = (self.hurt - DT * 1.5).max(0.0);
        self.shake = (self.shake - DT * 1.6).max(0.0);
        self.cool();
        for c in &mut self.cuts { c.hot = (c.hot - DT * 0.16).max(0.0); }
        self.rouse();
        self.feed_bays();
        self.run_machines();
        if self.phase != Phase::Play { self.physics(); return; }
        self.clock += DT;
        if self.big { self.shift_goal(); }
        self.player();
        self.tools();
        self.bays_step();
        self.last_few();
        self.physics();
        self.rails();
        self.systems();
        self.deliver();
        if self.suit <= 0.0 { self.suit = 0.0; let w = self.why; self.finish(w); }
        else if self.grid.by.iter().all(|b| b.iter().all(|&i| !self.parts[i].alive)) { self.finish(""); }
    }
    fn player(&mut self) {
        let (f, r, i) = (self.fwd(), self.right(), self.input);
        let s = |a: bool, b: bool| a as i32 as f32 - b as i32 as f32;
        let dir = (f * s(i.f, i.b) + r * s(i.r, i.l) + self.up() * s(i.up, i.down)).norm();
        self.roll += ((s(i.roll_l, i.roll_r) * 1.5) - self.roll) * (6.0 * DT);
        self.view = self.view.mul(Q::axis(v(0.0, 0.0, 1.0), self.roll * DT)).norm();
        let lv = self.save.up[4] as usize;
        let (acc, top) = ([10.0, 12.0, 14.5, 17.0, 20.0][lv], [7.0, 8.5, 10.0, 12.0, 14.0][lv]);
        let go = dir.len() > 0.1;
        // thrusters take a moment to reach full push, and push harder against the way you are drifting
        self.thrust += (go as i32 as f32 - self.thrust) * (if go { 9.0 } else { 14.0 } * DT);
        self.pushing = dir * self.thrust;
        if go {
            let against = 1.0 + 0.5 * (-self.vel.norm().dot(dir)).max(0.0) * (self.vel.len() / 3.0).min(1.0);
            self.vel += dir * (acc * DT * (0.55 + 0.5 * self.thrust) * against);
            if self.tut == 1 && self.vel.len() > 3.0 { self.tut = 2; }
        }
        // the brake bites harder as you slow, so it settles instead of creeping
        let sp = self.vel.len();
        let drag = if i.brake { 4.0 + 3.0 * (1.0 - sp / 2.0).max(0.0) } else if i.laser && !go { 1.6 } else { 0.07 };
        self.vel *= 1.0 - drag * DT;
        if sp > top { self.vel *= 1.0 - (10.0 * DT * (sp / top - 1.0)).min(0.2); }
        if let Some((to, left)) = self.fling {
            // thrown out from under a machine: nothing else touches the player on the way
            let d = to - self.eye;
            self.eye += d.limit(0.25);
            self.vel = d.norm() * 3.0;
            self.fling = if left > 0 && d.len() > 0.05 { Some((to, left - 1)) } else { None };
            return;
        }
        self.eye += self.vel * DT;
        let rad = 0.42;
        for i in self.near(self.eye, rad + 0.8) {
            let p = &self.parts[i];
            let (pp, pq) = self.pose(i);
            let d = self.eye - pp;
            if d.dot(d) > (p.radius + rad) * (p.radius + rad) { continue; }
            let l = pq.inv(d);
            for k in 0..self.parts[i].prims.len() {
                let q = &self.parts[i].prims[k];
                let l = q.rot.inv(l - q.pos);
                let (d, n) = q.sdf(l);
                if d >= rad { continue; }
                let n = pq.rot(q.rot.rot(n));
                let bi = self.parts[i].body;
                self.eye += n * (rad - d).min(0.2);
                let at = self.eye - n * rad;
                let rel = self.vel - self.surface(i, at);
                let vn = rel.dot(n);
                if vn < 0.0 {
                    let heavy = if self.bodies[bi].fixed { 1.0 } else { let m = self.bodies[bi].mass; m / (m + 110.0) };
                    // a soft bounce, and a little scrape along the surface
                    self.vel -= n * (vn * 1.12 * heavy) + rel.off(n) * (0.04 * heavy);
                    self.bodies[bi].push(n * (vn * 110.0 * heavy), at);
                    if vn < -1.2 { let m = self.parts[i].mat as u8; self.emit_k("bump", at, -vn, m); }
                    if self.rotor_of(i).is_some() && self.surface(i, at).dot(n) > crate::spin::STRIKE { if self.hurt < 0.6 { self.slip("Hit by a turning cage", 5); self.hit((-vn - 1.0) * 4.0, "A turning cage struck you and the suit failed. Stay clear until it is pinned."); self.say("The cage hit you. Stay clear until it is pinned.", 2); } }
                    else if vn < -8.5 && heavy > 0.5 && !self.slips.iter().any(|s| s.name == "Hit by a turning cage" && self.time - s.last < 1.0) { self.slip("Hit something at speed", 5); self.hit((-vn - 7.0) * 5.0, "You hit the hull too fast and the suit failed."); }
                }
                break;
            }
        }
        for k in 0..self.yard.len() {
            let (c, h) = self.yard[k];
            let (d, n) = (Prim::new(Form::Box, h)).sdf(self.eye - c);
            if d >= rad { continue; }
            self.eye += n * (rad - d).min(0.2);
            let vn = self.vel.dot(n);
            if vn < 0.0 {
                self.vel -= n * (vn * 1.12) + self.vel.off(n) * 0.04;
                if vn < -1.2 { let at = self.eye - n * rad; self.emit_k("bump", at, -vn, 1); }
                if vn < -8.5 { self.slip("Hit something at speed", 5); self.hit((-vn - 7.0) * 5.0, "You hit the yard frame too fast and the suit failed."); }
            }
        }
        self.bays_player();
        let d = self.eye.len();
        let edge = 75.0f32.max(self.bodies[0].radius + 45.0);
        if d > edge { self.vel -= self.eye * ((d - edge) * 0.02 * DT); }
    }
    fn tools(&mut self) {
        self.aim = self.cast(self.eye, self.fwd(), self.bay_reach(), true);
        self.reload = (self.reload - DT).max(0.0);
        self.shot.age += DT;
        self.tool = (self.tool - DT * 0.3).max(0.0);
        // what a shot would sever, refreshed often enough to feel live
        self.frame = self.frame.wrapping_add(1);
        let was = self.focus.map(|f| f.0);
        // on a full vessel the shot goes into the vessel, so it cuts nothing
        let full = matches!(self.aim.hit, Hit::Part(i) if self.parts[i].role == Role::Vessel && self.liquid(i) > 0.0);
        self.focus = if full { None } else { self.find_focus() };
        self.marked = self.focus.iter().map(|f| f.0).collect();
        if self.glassy() { self.look_along(); } else if !self.rays.is_empty() { self.rays.clear(); self.echo = None; self.shown = None; self.threat = (None, 0.0); }
        if self.frame % 4 == 0 { self.hot_charge = self.near_charge(); }
        if let Some(f) = self.focus { if was != Some(f.0) && self.grab.is_none() { let at = self.seam_at(f.0, f.1); self.emit("focus", at, f.2); } }
        self.steady = if self.focus.is_some() && self.focus.map(|f| f.0) == was { self.steady + DT } else { 0.0 };
        if !self.input.laser { self.tapped = false; }
        // one press lets out one tap, however fast the cutter reloads
        if self.input.laser && !(full && self.tapped) && self.grab.is_none() && self.reload <= 0.0 && self.warned() {
            if !self.unread() { self.fire(); } else if self.time - self.denied > 0.5 { self.denied = self.time; self.beep("wait"); }
        }
        self.grapple();
    }
    /// The seams of a running machine or a turning cage slide past the blade. A cut that would tear one loose waits until its warning has stood for a quarter of a second.
    fn warned(&self) -> bool { self.machines.is_empty() && self.rotors.is_empty() || self.steady >= 0.25 || self.machine_risk(&self.marked).is_none() && self.marked.iter().all(|&k| self.cage_risk(k) == 0) }
    /// Follow the blade out from the eye: every place it lands.
    fn fan(&self) -> Vec<(Aim, f32)> {
        let (half, edge, f) = (self.blade(), self.edge(), self.fwd());
        let far = if self.aim.t < LASER_RANGE { self.aim.t.max(0.6) } else { 7.0 };
        let n = (half / 0.055).ceil() as i32;
        (-n..=n).map(|k| { let x = half * k as f32 / n as f32; (self.cast(self.eye, (f * far + edge * x).norm(), LASER_RANGE, true), x) }).collect()
    }
    /// Where the next shot would burn, and which part it burns there.
    pub fn burns(&self) -> Vec<(V3, usize)> {
        if let Some((k, c, w)) = self.focus { let j = &self.joints[k]; return (-6..=6).flat_map(|i| { let p = self.seam_at(k, c + w * i as f32 / 6.0); [(p, j.a), (p, j.b)] }).collect(); }
        self.fan().iter().filter_map(|(a, _)| if let Hit::Part(i) = a.hit { Some((a.p, i)) } else { None }).collect()
    }
    /// One shot. Aimed at a seam, the blade closes on it and burns along it. Anywhere else it cuts whatever plate is
    /// under the crosshair in two, and what it burns away is lost.
    /// Leave a line across a part where these points of a blade in this plane fell on it.
    pub(crate) fn score_line(&mut self, i: usize, p: V3, plane: V3, pts: &[V3]) {
        if self.spans(i).is_none() { return; }
        let k = self.pose(i).1.inv(plane);
        let w = (k.x * k.x + k.z * k.z).sqrt();
        if w < 0.3 { return; }
        let (x, z, l) = (k.x / w, k.z / w, self.local(i, p));
        let (mut lo, mut hi) = (1e9f32, -1e9f32);
        for b in pts { let l = self.local(i, *b); let u = l.z * x - l.x * z; lo = lo.min(u); hi = hi.max(u); }
        let mine: Vec<usize> = (0..self.cuts.len()).filter(|&c| self.cuts[c].part == i).collect();
        if mine.len() > 1 { self.cuts.remove(mine[0]); }
        self.cuts.push(Slice { part: i, line: [x, z, l.x * x + l.z * z], lo: lo - 0.03, hi: hi + 0.03, hot: 0.9 });
    }
    fn fire(&mut self) {
        self.reload = RELOAD[self.save.up[0] as usize];
        self.tool = (self.tool + 0.34).min(1.0);
        self.shake = self.shake.max(0.22);
        let from = self.eye + self.fwd() * 0.6;
        self.emit("shot", from, self.focus.is_some() as i32 as f32);
        if self.on_glass() { self.fire_glass(); return; }
        let cooked = if self.charge_ids().is_empty() { vec![] } else { self.near_charges(&self.burns()) };
        if let Some((k, c, w)) = self.focus {
            self.shot = Shot { n: self.shot.n + 1, age: 0.0, line: (-6..=6).map(|i| self.seam_at(k, c + w * i as f32 / 6.0)).collect(), on: true };
            self.cut_seam(k, c, w);
            self.cook(cooked);
            return;
        }
        let hits = self.fan();
        self.shot = Shot { n: self.shot.n + 1, age: 0.0, line: hits.iter().filter(|(a, _)| !matches!(a.hit, Hit::None | Hit::Bay(_))).map(|(a, _)| a.p).collect(), on: false };
        let centre = self.aim;
        if let Hit::Part(i) = centre.hit { if centre.t < LASER_RANGE && self.tap(i, centre.p, centre.n) { self.tapped = true; return; } }
        let mut split = None;
        let mut seen: Vec<usize> = vec![];
        let was = self.burned;
        for (a, _) in &hits {
            let Hit::Part(i) = a.hit else { continue };
            if seen.contains(&i) { continue; }
            seen.push(i);
            if self.parts[i].role == Role::Magnet { if centre.hit == Hit::Part(i) { self.sear(i, a.p); } continue; }
            if self.volatile(i) { if centre.hit == Hit::Part(i) { self.scorch(i, a.p); } continue; }
            if centre.hit == Hit::Part(i) {
                split = self.split_at(i, centre.n, centre.p).map(|c| (i, c));
                if split.is_some() { continue; }
                self.waste(i, crate::weld::GOUGE[(self.parts[i].bay != Bay::Press) as usize]);
            } else if self.spans(i).is_some() { self.waste(i, crate::weld::SCORE); }
            // whatever does not part is only scored, along the same line
            let pts: Vec<V3> = hits.iter().filter(|(b, _)| b.hit == Hit::Part(i)).map(|(b, _)| b.p).collect();
            self.score_line(i, a.p, self.fwd().cross(self.edge()), &pts);
        }
        if let Some((i, cut)) = split {
            self.waste(i, crate::weld::SCRAP[(self.parts[i].cuts as usize).min(5)]);
            self.cut_part(i, cut);
            if self.tut == 6 { self.tut = 7; }
        }
        let l = self.burned - was;
        if l >= 0.5 { let n = l.round(); self.say(format!("Burned away {n} mark{} of metal", if n == 1.0 { "" } else { "s" }), 1); }
        self.cook(cooked);
    }
    /// A shot into something holding fuel. The first is a warning; another before it cools sets it off.
    fn scorch(&mut self, i: usize, p: V3) {
        self.parts[i].heat += 0.6;
        self.warm(i);
        if self.parts[i].heat > 1.0 { self.overheat(i); } else { self.emit("alarm", p, 1.0); if !self.msgs.iter().any(|m| m.0.starts_with("Fuel alight")) { self.say("That holds fuel. Another shot will set it off.", 2); } }
    }
    fn grapple(&mut self) {
        if !self.input.grab { if let Some((i, _, _)) = self.grab.take() { self.let_go(self.parts[i].body); } return; }
        if self.grab.is_none() && self.aim.t < GRAB_RANGE {
            let i = match self.aim.hit { Hit::Part(i) => i, Hit::Joint(k) => self.joints[k].a, _ => return };
            if !self.parts[i].alive { return; }
            self.grab = Some((i, self.local(i, self.aim.p), self.aim.t.max(2.5)));
            let p = self.aim.p;
            self.emit_k("grab", p, self.bodies[self.parts[i].body].mass.min(5000.0), self.parts[i].mat as u8);
            if self.tut == 3 && self.loose(i) { self.tut = 4; }
        }
        let Some((i, l, dist)) = self.grab else { return };
        let mut bi = self.parts[i].body;
        let p = self.end_pos(End::Part(i, l));
        let to = p - self.eye;
        if to.len() > GRAB_RANGE + 5.0 { self.grab = None; self.let_go(bi); return; }
        if let Some(h) = self.held(bi) {
            // a seated keeper moves with its magnet; anything else has to be slid off
            if h.seat { bi = self.parts[h.magnet].body; } else { let want = self.eye + self.fwd() * dist; if self.magnet_drag(bi, p, want) { return; } }
        }
        if self.bodies[bi].fixed { if to.len() > 2.2 { self.vel += to.norm() * (15.0 * DT); } return; }
        let want = self.eye + self.fwd() * dist;
        let (g, vel) = (self.grip(), self.vel);
        let soft = self.parts[i].role == Role::Charge;
        let b = &mut self.bodies[bi];
        let f = (((want - p) * 9.0 - (b.vel_at(p) - vel) * 5.0) * b.mass).limit(g);
        b.push(f * DT, p);
        b.w *= 1.0 - 2.2 * DT;
        // the grapple handles a charge gently; the way you fly is up to you
        if soft { b.vel = vel + (b.vel - vel).limit(CARRY); }
        let m = b.mass;
        self.vel -= f * (DT / 900.0) * (m / (m + 300.0));
    }
    fn physics(&mut self) {
        self.magnet_pull();
        let (tug, up) = (self.tug(), self.upright);
        let mut stuck = false;
        for t in 0..self.tethers.len() {
            let (a, b) = (self.tethers[t].a, self.tethers[t].b);
            let pa = self.end_pos(a);
            let pb = if let End::Bay(k) = b { self.bays[k].lead(pa) } else { self.end_pos(b) };
            let d = pb - pa;
            let (l, n) = (d.len(), d.norm());
            // two loose pieces pull on each other equally: the light one sets how hard
            let least = [a, b].iter().filter_map(|e| if let End::Part(i, _) = e { Some(&self.bodies[self.parts[*i].body]) } else { None }).filter(|b| !b.fixed).map(|b| b.mass).fold(9e9, f32::min);
            for (e, s, p) in [(a, 1.0, pa), (b, -1.0, pb)] {
                let End::Part(i, _) = e else { continue };
                // the moment a piece comes loose: if the hull stands between it and its bay, move clear of the hull first
                let k = self.parts[i].body;
                if self.held(k).is_some() { self.tethers[t].snag = 0.0; continue; }
                if !self.tethers[t].free && !self.bodies[k].fixed {
                    self.tethers[t].free = true;
                    if matches!(b, End::Bay(_)) {
                        let a = self.cast_past(self.bodies[k].pos, n, 5.0, false, k);
                        if a.part.is_some_and(|q| self.bodies[self.parts[q].body].fixed) { self.tethers[t].detour = 2.5; }
                    }
                }
                let bd = &mut self.bodies[self.parts[i].body];
                if bd.fixed || l < 0.8 { continue; }
                let close = bd.vel_at(p).dot(n * s);
                if let End::Bay(_) = b {
                    // a whole boat gathers way slowly, which is not the same as being caught
                    let slack = if self.big { 0.7f32.min(0.5 * tug / bd.mass) } else { 0.7 };
                    // caught on something: try going over, out the back, under, then out the front
                    let tw = &mut self.tethers[t];
                    if tw.detour > 0.0 {
                        tw.detour -= DT;
                        // first straight off the hull, then around it
                        let off = if up { v(bd.pos.x, 0.0, bd.pos.z) } else { v(bd.pos.x, bd.pos.y, 0.0) }.norm();
                        let round = [v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0), v(0.0, 0.0, -1.0)];
                        // a ship standing on its engines is passed sideways, on the side nearer the bay
                        let side = Y.cross(if off == ZERO { n } else { off });
                        let side = if side.dot(n) < 0.0 { -side } else { side };
                        let round = if up { [-side, Y, -Y, side] } else { round }[(tw.tries as usize + 3) % 4];
                        let way = if tw.detour > 1.6 + 0.45 * tw.tries.min(8) as f32 { off } else { round };
                        if bd.vel.dot(way) < 6.5 { bd.vel += way * ((tug / bd.mass).min(12.0) * DT); }
                        bd.vel -= n * (bd.vel.dot(n) * 1.5 * DT);
                        bd.w *= 1.0 - 0.9 * DT;
                        continue;
                    }
                    tw.snag = if self.mag.pull.get(self.parts[i].body).is_some_and(|&a| a > 1.5) { 0.0 } else if close < slack { tw.snag + DT } else { (tw.snag - DT * 2.0).max(0.0) };
                    // a heavy load takes a while to get going, and that is no snag
                    if tw.snag > 1.3 + 1.2 * bd.mass / tug {
                        tw.snag = 0.0; tw.tries += 1; tw.detour = 2.5 + 0.45 * tw.tries.min(8) as f32;
                        if tw.tries == 5 { stuck = true; }
                    }
                }
                // steel is led round open magnets, not past their poles
                let iron = self.mag.pull.get(k).is_some_and(|&a| a > 0.0) && matches!(b, End::Bay(_));
                let lead = if iron { let bd = &self.bodies[k]; self.skirt(bd.pos, n * s, bd.mass, 1.0) } else { n * s };
                let bd = &mut self.bodies[k];
                // steer out sideways drift so pieces fly straight to the bay
                let side = bd.vel.off(lead);
                bd.vel -= side * (0.9 * DT);
                if close < if matches!(b, End::Bay(_)) { 11.0 } else { 8.0 } { let f = tug.min(least * 12.0); bd.push(lead * (f * DT), p); }
                bd.w *= 1.0 - 0.9 * DT;
            }
        }
        if stuck { self.say("A tether is snagged. Grab the piece and guide it out.", 1); }
        let edge = 60.0f32.max(self.bodies[0].radius + 32.0);
        // thin rods vanish against the dark, so on the skiff nothing drifts more than about 14 m
        let slow = if self.tight() { 0.22 } else { 0.06 };
        for &b in &self.grid.awake {
            let b = &mut self.bodies[b];
            if !b.alive { continue; }
            let l = b.pos.len();
            if l > edge { b.vel -= b.pos * ((l - edge) * 0.004 * DT); }
            b.vel *= 1.0 - slow * DT;
            b.w *= 1.0 - 0.25 * DT;
            b.vel = b.vel.limit(14.0);
            b.pos += b.vel * DT;
            b.rot = b.rot.spin(b.w, DT);
        }
        self.collide();
        self.magnet_hold();
    }
    fn collide(&mut self) {
        let mut live: Vec<usize> = vec![];
        if self.bodies[0].alive { live.push(0); }
        live.extend(self.grid.awake.iter().filter(|&&b| self.bodies[b].alive));
        // the parts of one body within reach of a ball: from the grid for the ship itself
        let around = |g: &Game, b: usize, p: V3, r: f32| -> Vec<usize> { if b > 0 { return g.grid.by[b].clone(); } let (mut o, r) = (vec![], r + 0.6); g.grid.parts.near(p - v(r, r, r), p + v(r, r, r), &mut o); o };
        for &a in &live {
            for &b in &live {
                if a == b || self.together(a, b) || (self.bodies[a].fixed && self.bodies[b].fixed) { continue; }
                if (self.bodies[a].pos - self.bodies[b].pos).len() > self.bodies[a].radius + self.bodies[b].radius { continue; }
                for i in around(self, a, self.bodies[b].pos, self.bodies[b].radius) {
                    if !self.parts[i].alive { continue; }
                    let pi = self.ppos(i);
                    let ri = self.parts[i].radius;
                    if (pi - self.bodies[b].pos).len() > ri + self.bodies[b].radius { continue; }
                    for k in around(self, b, pi, ri) {
                        if self.parts[k].alive && (pi - self.ppos(k)).len() < ri + self.parts[k].radius { self.touch(a, i, b, k); }
                    }
                }
            }
        }
    }
    /// Push sample points on part `i` (body `a`) out of part `k` (body `b`).
    fn touch(&mut self, a: usize, i: usize, b: usize, k: usize) {
        let mut pts = std::mem::take(&mut self.scratch);
        for x in 0..self.parts[i].prims.len() {
            let (pa, qa) = self.pose(i);
            let (pk, qk) = self.pose(k);
            let px = self.parts[i].prims[x];
            let c = pa + qa.rot(px.pos);
            // most pieces of a wheel or a cage are nowhere near the other part
            let far = self.parts[k].radius;
            let (l, rx) = (qk.inv(c - pk), px.radius());
            if l.len() >= far + rx { continue; }
            let near: Vec<usize> = (0..self.parts[k].prims.len()).filter(|&y| { let q = &self.parts[k].prims[y]; let d = l - q.pos; d.dot(d) < (q.radius() + rx).powi(2) }).collect();
            if near.is_empty() { continue; }
            px.samples(&mut pts);
            for s in &pts {
                let (pa, qa) = self.pose(i);
                let w = pa + qa.rot(px.pos + px.rot.rot(*s));
                if (w - self.ppos(k)).len() > far { continue; }
                for &y in &near {
                    let (pk, qk) = self.pose(k);
                    let q = self.parts[k].prims[y];
                    let (d, n) = q.sdf(q.rot.inv(qk.inv(w - pk) - q.pos));
                    if d >= 0.0 { continue; }
                    let n = qk.rot(q.rot.rot(n));
                    let (ba, bb) = (&self.bodies[a], &self.bodies[b]);
                    let inv = |b: &Body| if b.fixed { 0.0 } else { let r = (w - b.pos).cross(n); 1.0 / b.mass + r.dot(r) / b.inertia };
                    let sum = inv(ba) + inv(bb);
                    let rel = self.surface(i, w) - self.surface(k, w);
                    let vn = rel.dot(n);
                    if vn < -KNOCK { for (q, w) in [(i, a), (k, b)] { if self.parts[q].role == Role::Charge && self.bodies[w].vel.len() > KNOCK * 0.6 { self.knocks.push(q); } } }
                    if self.touchy(i, k) { self.mag.hits.push((i, k, rel.len(), w)); }
                    if vn < 0.0 {
                        let j = n * (-vn * 1.15 / sum);
                        let slip = rel.off(n);
                        let j = j - slip.norm() * (slip.len() / sum).min(0.12 * j.len());
                        self.bodies[a].push(j, w);
                        self.bodies[b].push(-j, w);
                        if vn < -0.8 && (w - self.eye).len() < 40.0 {
                            let m = if self.bodies[a].fixed { self.bodies[b].mass } else if self.bodies[b].fixed { self.bodies[a].mass } else { self.bodies[a].mass.min(self.bodies[b].mass) };
                            let mat = self.parts[i].mat as u8;
                            if !self.ev.iter().any(|e| e.name == "clank" && (e.p - w).len() < 3.0) { self.emit_k("clank", w, -vn * m.sqrt(), mat); }
                        }
                    }
                    let fix = n * ((-d).min(0.25) * 0.2);
                    if !self.bodies[a].fixed { self.bodies[a].pos += fix; } else { self.bodies[b].pos -= fix; }
                }
            }
        }
        self.scratch = pts;
    }
    /// Count a delivery (or "" for a clean shift) towards the ship's work orders.
    fn credit(&mut self, name: &str) {
        for k in 0..3 {
            let j = &jobs(self.which)[k];
            if j.part != name || self.jobs[k] >= j.need { continue; }
            self.jobs[k] += 1;
            if self.jobs[k] == j.need {
                self.save.money += j.pay;
                match capital(self.which) { Some(c) => self.save.caps[c].orders |= 1 << k, None => self.save.ext.orders[self.which] |= 1 << k }
                self.say(format!("Work order done: {}  +{}", j.text, j.pay), 3);
                self.beep("order");
            }
        }
    }
    fn deliver(&mut self) {
        for b in self.grid.loose.clone() {
            if !self.bodies[b].alive || self.bodies[b].fixed || self.held(b).is_some() { continue; }
            let pos = self.bodies[b].pos;
            let inside = |k: &usize| { let (s, o) = self.bays[*k].place(pos); s < 0.3 && s > -self.bays[*k].deep() && o.len() < self.bays[*k].collar() };
            let Some(k) = (0..3).find(inside) else { continue };
            // a stray that drifted into the wrong bay is bounced out; only pieces the player sent or carried there count
            let sent = self.bodies[b].sent == Some(k) || matches!(self.grab, Some((i, _, _)) if self.parts[i].body == b);
            if !sent && !self.belongs(b, k) {
                self.bodies[b].vel = self.bays[k].dir * 6.0;
                continue;
            }
            if self.live_load(b, k) { continue; }
            // on a giant most big pieces are mixed: the bay that pays most for one is not a mistake, only a loss the player was told of
            let told = self.big && self.grid.by[b].first().is_some_and(|&i| self.best_bay(i) == k);
            let (mut good, mut bad, mut wet, mut name, mut got) = (0.0, 0.0, 0.0, "", vec![]);
            let foul = self.hot_load(b);
            let hot = self.hot().count();
            let riders = self.riders(b);
            for &q in riders.iter().chain([&b]) { self.sell_liquid(q); }
            let mut load = self.grid.by[b].clone();
            for &r in &riders { load.extend(&self.grid.by[r]); }
            load.sort_unstable();
            for i in load {
                if !self.parts[i].alive { continue; }
                self.mag.bare = false;
                if self.parts[i].body == b { self.sent_open(i); }
                let p = &self.parts[i];
                if p.role == Role::ColdTank && p.content < 0.75 && p.bay as usize == k { good += p.value; name = p.name; let t = format!("This tank is only {:.0}% full. It does not count for the work order.", p.content * 100.0); self.drop_part(i); self.say(t, 1); continue; }
                if self.wet(i) { wet += p.value; } else if p.bay as usize == k && !foul { good += p.value; if !self.mag.bare && !self.cracked(i) { got.push(p.name); } if name.is_empty() { name = p.name; } } else { bad += p.value; }
                self.drop_part(i);
            }
            for n in got { self.credit(n); }
            self.bodies[b].alive = false;
            let r = self.bodies[b].radius;
            for r in riders { self.bodies[r].alive = false; self.intake.push(Intake { body: r, bay: k, t: 0.0, dur: 1.2 + self.bodies[b].radius * 0.32 }); }
            self.intake.push(Intake { body: b, bay: k, t: 0.0, dur: 0.6 + (r + 1.0) / (5.0 + r * 0.35) });
            // the wrong parts in a load spoil the rest of it by as much as their share
            let spoilt = good * (1.0 - bays::keeps(good, bad));
            good -= spoilt; bad += spoilt;
            let before = self.paid.round() as u32;
            self.paid += good;
            self.lost += bad;
            self.save.money += self.paid.round() as u32 - before;
            let bn = BAY_NAMES[k];
            let m = self.bodies[b].mass;
            self.emit_k("intake", pos, m, k as u8);
            let far = (pos - self.eye).len();
            if m > 250.0 && far < 60.0 { self.shake = self.shake.max((m / 1800.0).min(0.7) * (1.0 - far / 60.0)); }
            if good > 0.0 {
                self.say(format!("{name} to the {bn}  +{}", good.round().max(1.0)), 3);
                self.beep("pay");
                if (3..6).contains(&self.tut) { self.tut = 6; }
            }
            if wet > 0.0 { self.lost += wet; self.slip_each("Sent a pipe with liquid in it", 15); self.say(format!("The {bn} pays nothing for a pipe with liquid in it: {} marks lost", wet.round().max(1.0)), 2); self.beep("deny"); }
            if foul { self.foul_load(bad); } else if bad > 0.0 && told { self.say(format!("Mixed load: {} marks lost in the {bn}", bad.round().max(1.0)), 1); } else if bad > 0.0 { self.slip("Sent parts to the wrong bay", 10); self.say(format!("Wrong bay: {} marks lost in the {bn}", bad.round().max(1.0)), 2); self.beep("deny"); }
            if self.hot().count() < hot { self.count_down(); }
        }
    }
    /// Move delivered pieces through the bay machinery. The page hides whatever has passed the rollers.
    fn feed_bays(&mut self) {
        for n in &mut self.intake {
            n.t += DT;
            let (bay, b) = (&self.bays[n.bay], &mut self.bodies[n.body]);
            let speed = 5.0 + b.radius * 0.35;
            let side = (bay.pos - b.pos).off(bay.dir);
            b.vel = b.vel * 0.9 + (side * 2.0 - bay.dir * speed) * 0.1;
            b.w *= 0.96;
            b.pos += b.vel * DT;
            b.rot = b.rot.spin(b.w, DT);
        }
        self.intake.retain(|n| n.t < n.dur);
    }
}
