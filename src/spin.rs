//! Things that turn: cages of bobbins that must be braked, taken through the shaking band and pinned before they are cut.
use crate::math::*;
use crate::ships::*;
use crate::sim::*;

/// Below this share of full speed a magnet brake has nothing to pull on, and the lock pin goes in.
pub const CRAWL: f32 = 0.08;
/// A burnt brake comes back once its disc has cooled to this.
pub const COLD: f32 = 0.15;
/// Cooling of the disc each second: standing still, and what the shaft-driven pump adds at full speed.
pub const COOL: [f32; 2] = [0.02, 0.06];
/// Share of full speed the bearings alone take off each second.
pub const COAST: f32 = 1.0 / 500.0;
/// Seconds in the band before the cage throws a bobbin.
pub const BUILD: f32 = 4.0;
/// A turning wheel hurts from this speed up. It does not give, so the limit is lower than for a hull.
pub const STRIKE: f32 = 3.0;

/// One cage on an axis along z. Its parts carry its number in `Part::spin`.
#[derive(Clone, Debug)]
pub struct Rotor {
    pub name: &'static str, pub centre: V3,
    /// Full speed in radians a second. The sign is the way it turns.
    pub top: f32,
    /// Heat of a full stop, where the disc holds 1, and the seconds one takes.
    pub load: f32, pub stop: f32,
    /// The shaking band, as shares of full speed.
    pub lo: f32, pub hi: f32,
    /// Share of full speed now, heat in the disc, and how far the shake has built.
    pub w: f32, pub heat: f32, pub shake: f32,
    pub on: bool, pub burnt: bool, pub pinned: bool,
    /// Its motor still holds it at speed. The brake or a lost supply trips it out for good.
    pub driven: bool,
    /// The pin is on its way in: the cage rolls on to the next of six holes. `past` is how far it is beyond the last one.
    pub pinning: bool, past: f32,
    /// It has already thrown a bobbin on this trip through the band.
    pub thrown: bool,
    kicked: bool, wobble: V3,
}
impl Rotor {
    pub fn new(name: &'static str, centre: V3, top: f32, load: f32, stop: f32, lo: f32, hi: f32) -> Rotor {
        Rotor { name, centre, top, load, stop, lo, hi, w: 1.0, heat: 0.0, shake: 0.0, on: false, burnt: false, pinned: false, driven: true, pinning: false, past: 0.0, thrown: false, kicked: false, wobble: ZERO }
    }
    pub fn in_band(&self) -> bool { self.w > self.lo && self.w < self.hi }
    /// How far down the brake can pull from here before its disc is full. Cooling on the way is left out, so there is always a little more.
    pub fn reach(&self) -> f32 { (self.w * self.w - (1.0 - self.heat).max(0.0) / self.load).max(0.0).sqrt() }
}

impl Game {
    /// The cage a part turns with, if it is still on the ship.
    pub fn rotor_of(&self, i: usize) -> Option<usize> { let p = &self.parts[i]; if p.spin == 0 || !p.alive || p.body != 0 || !self.bodies[0].alive { None } else { Some(p.spin as usize - 1) } }
    /// Speed of a part's surface at a point, turning included.
    pub fn surface(&self, i: usize, at: V3) -> V3 {
        let b = &self.bodies[self.parts[i].body];
        b.vel_at(at) + self.rotor_of(i).map_or(ZERO, |r| { let r = &self.rotors[r]; (Z * (r.top * r.w)).cross(at - r.centre) })
    }
    /// True while any part of cage `r` is still on the ship.
    pub fn caged(&self, r: usize) -> bool { (0..self.parts.len()).any(|i| self.rotor_of(i) == Some(r)) }
    pub fn fitting(&self, r: usize, role: Role) -> Option<usize> { (0..self.parts.len()).find(|&i| { let p = &self.parts[i]; p.alive && p.body == 0 && p.role == role && p.param[3] as usize == r }) }
    /// Once dropped, the bolt stays in the disc, even if its housing is cut away.
    pub fn held(&self, r: usize) -> bool { self.rotors[r].pinned }
    pub fn braking(&self, i: usize) -> bool { self.parts[i].role == Role::Brake && self.rotors.get(self.parts[i].param[3] as usize).is_some_and(|r| r.on) }
    /// The speed a group of parts has at the moment it leaves the ship: about its own middle, and as a whole.
    pub fn flung(&self, set: &[usize], com: V3) -> (V3, V3) {
        let Some(r) = set.iter().map(|&i| self.parts[i].spin).find(|&s| s > 0).and_then(|s| self.rotors.get(s as usize - 1)) else { return (ZERO, ZERO) };
        let m = |f: fn(&Part) -> bool| set.iter().map(|&i| &self.parts[i]).filter(|p| f(p)).map(|p| p.mass).sum::<f32>();
        // stands that come away with a turning cage soak up some of its turning
        let w = Z * (r.top * r.w * m(|p| p.spin > 0) / m(|_| true));
        (w.cross(com - r.centre), w)
    }
    /// Pieces of a cage have just left the ship as body `b`.
    pub fn flew(&mut self, set: &[usize], b: usize) {
        let Some(k) = set.iter().map(|&i| self.parts[i].spin).find(|&s| s > 0).map(|s| s as usize - 1) else { return };
        for &i in set { self.parts[i].spin = 0; }
        let at = self.bodies[b].pos;
        if self.rotors[k].w > CRAWL {
            if self.rotors[k].thrown && self.rotors[k].shake < 0.0 { return; }
            self.slip("Cut a turning cage", 20);
            self.emit("throw", at, self.rotors[k].w);
            self.say("That was still turning, so it left at speed. Brake the cage and pin it first.", 2);
        } else if !self.held(k) && !self.rotors[k].kicked {
            self.rotors[k].kicked = true;
            self.slip("Cut a cage with no pin in", 10);
            let out = (at - self.rotors[k].centre).off(Z).norm();
            self.bodies[b].vel += Z.cross(out) * (self.rotors[k].top.signum() * 2.5);
            self.emit("throw", at, 0.3);
            self.say("The cage rolled as that came off. Set the lock pin before you cut.", 2);
        }
    }
    /// What the blade's warning says about a seam: 4 for a cage that turns, 5 for one with no pin in.
    pub fn cage_risk(&self, k: usize) -> i32 {
        let j = &self.joints[k];
        [j.a, j.b].iter().filter_map(|&i| self.rotor_of(i)).map(|r| if self.rotors[r].w > CRAWL { 4 } else if !self.held(r) { 5 } else { 0 }).max().unwrap_or(0)
    }
    /// A cut into a turning cage, or into what it turns in.
    pub fn nick(&mut self, set: &[usize]) {
        if let Some(k) = set.iter().find_map(|&i| self.rotor_of(i)) { if self.rotors[k].w > CRAWL { self.slip("Cut a turning cage", 20); } }
    }
    /// Shaken past what the cradles can hold: a bobbin goes. It always leaves from the rising side, so it goes straight up.
    fn throw(&mut self, k: usize) {
        let (c, s) = (self.rotors[k].centre, self.rotors[k].top.signum());
        let mut left = false;
        let mut go = None;
        for i in 0..self.parts.len() {
            if self.rotor_of(i) != Some(k) || self.parts[i].style != Style::Bobbin { continue; }
            left = true;
            if (self.parts[i].pos - c).off(Z).norm().x * s > 0.96 { go = Some(i); break; }
        }
        if !left { self.rotors[k].thrown = true; }
        let Some(i) = go else { return };
        self.rotors[k].thrown = true;
        let at = self.ppos(i);
        self.slip("Let a cage shake a bobbin loose", 20);
        self.emit("throw", at, 1.0);
        self.say(format!("{} shook a bobbin loose. Go through the striped band in one pull.", self.rotors[k].name), 2);
        for j in &mut self.joints { if j.alive && (j.a == i || j.b == i) { j.alive = false; j.hot = 0.6; } }
        // a mark for `flew`: this one has been paid for already
        self.rotors[k].shake = -1.0;
        self.nets();
        self.rebuild(0, at);
        self.rotors[k].shake = 0.0;
    }
    pub fn spin(&mut self) {
        for k in 0..self.rotors.len() {
            if !self.caged(k) { self.rotors[k].on = false; continue; }
            let brake = self.fitting(k, Role::Brake);
            let live = brake.is_some_and(|i| self.powered(i));
            let (held, kit) = (self.held(k), self.kit());
            let at = brake.map_or(self.rotors[k].centre, |i| self.ppos(i));
            let r = &mut self.rotors[k];
            let was = r.w;
            if r.on && !live { r.on = false; self.emit("brake_off", at, 0.5); self.say("The brake lost its power.", 2); }
            let r = &mut self.rotors[k];
            if !live && r.driven { r.driven = false; self.say(format!("{} has lost its motor and its brake. It is coasting.", self.rotors[k].name), 1); }
            let r = &mut self.rotors[k];
            let mut w = if r.driven { r.w } else { (r.w - COAST * DT).max(0.0) };
            if r.on {
                w = (w - DT / r.stop).max(CRAWL * 0.6).min(r.w);
                r.heat += r.load * (was * was - w * w);
            }
            if held { w = 0.0; }
            if r.pinning {
                // roll on to the next hole at half a radian a second
                let hole = std::f32::consts::FRAC_PI_3;
                let left = hole - r.past;
                w = (0.5f32.min(left / DT) / r.top.abs()).max(0.0);
                if left <= 0.5 * DT { r.pinning = false; r.pinned = true; self.pinned(k); }
            }
            let r = &mut self.rotors[k];
            r.w = w;
            r.heat = (r.heat - (COOL[0] + COOL[1] * w) * kit * DT).max(0.0);
            if r.burnt && r.heat < COLD { r.burnt = false; self.emit("valve", at, 0.5); self.say("That brake is cold again.", 0); }
            let r = &mut self.rotors[k];
            if r.heat >= 1.0 && !r.burnt {
                r.burnt = true; r.on = false;
                self.slip("Burnt out a brake", 10);
                self.emit("burnout", at, 1.0);
                self.say("The brake burnt out. It stays off until the disc is cold.", 2);
            }
            let r = &mut self.rotors[k];
            if r.on && w <= CRAWL * 0.61 { r.on = false; self.emit("brake_off", at, 1.0); self.say(format!("{} is down to a crawl. The brake cannot hold it. Set the lock pin.", self.rotors[k].name), 1); }
            let r = &mut self.rotors[k];
            if r.in_band() { if !r.thrown { r.shake += DT / BUILD; } else { r.shake = (r.shake - DT * 0.5).max(0.0); } }
            else { r.shake = (r.shake - DT / 2.0).max(0.0); r.thrown = false; }
            if r.shake >= 1.0 { self.throw(k); }
            self.turn(k);
            if self.rotors[k].w > CRAWL && self.tethers.iter().any(|t| [t.a, t.b].iter().any(|e| matches!(e, End::Part(i, _) if self.rotor_of(*i) == Some(k)))) {
                let gone: Vec<bool> = self.tethers.iter().map(|t| [t.a, t.b].iter().any(|e| matches!(e, End::Part(i, _) if self.rotor_of(*i) == Some(k)))).collect();
                let mut n = 0;
                self.tethers.retain(|_| { n += 1; !gone[n - 1] });
                self.emit("brake_off", at, 0.6);
                self.say("The turning cage snapped that tether.", 1);
            }
            // a cage at rest is worth lighting properly again
            if (was > 0.0) != (self.rotors[k].w > 0.0) { self.changed += 1; }
            let r = &self.rotors[k];
            let d = (self.eye - r.centre).len();
            if r.shake > 0.0 && d < 16.0 { self.shake = self.shake.max(r.shake * 0.45 * (1.0 - d / 16.0)); }
        }
    }
    fn pinned(&mut self, k: usize) {
        let Some(i) = self.fitting(k, Role::Pin) else { return };
        let at = self.ppos(i);
        self.parts[i].on = true;
        let s = self.parts[i].slide;
        self.parts[i].pos += s;
        for j in &mut self.joints { for o in &mut j.on { if o.0 == i { o.1 -= s; } } }
        self.changed += 1;
        self.emit("pin", at, 1.0);
        let left = (0..self.rotors.len()).filter(|&r| !self.held(r) && self.caged(r)).count();
        self.say(if left > 0 { format!("{} is pinned. It is safe to cut once the power is off.", self.rotors[k].name) } else { "Both cages are pinned. Now open the breaker.".into() }, 3);
    }
    /// Move every part of a cage round its axis, with the seams between them.
    fn turn(&mut self, k: usize) {
        let r = &self.rotors[k];
        let c = r.centre;
        let q = Q::axis(Z, r.top * r.w * DT);
        let past = (r.past + r.top.abs() * r.w * DT) % std::f32::consts::FRAC_PI_3;
        // the whole cage jumps about in its bearings as the shake builds
        let a = 0.035 * r.shake.clamp(0.0, 1.0);
        let next = v((self.time * 31.0).sin() * a, (self.time * 27.0).sin() * a, 0.0);
        let off = std::mem::replace(&mut self.rotors[k].wobble, next);
        self.rotors[k].past = past;
        if self.rotors[k].w <= 0.0 && off == ZERO && next == ZERO { return; }
        let mine: Vec<bool> = (0..self.parts.len()).map(|i| self.rotor_of(i) == Some(k)).collect();
        for (i, p) in self.parts.iter_mut().enumerate() { if mine[i] { p.pos = c + next + q.rot(p.pos - c - off); p.rot = q.mul(p.rot).norm(); } }
        for j in &mut self.joints {
            let on = [j.on[0].0, j.on[1].0].map(|i| mine[i]);
            if !on[0] && !on[1] { continue; }
            if !j.alive { continue; }
            if on[0] && on[1] { j.pos = c + next + q.rot(j.pos - c - off); j.rot = q.mul(j.rot).norm(); continue; }
            // a bearing stays where it is and the shaft runs through it
            for (s, turning) in on.into_iter().enumerate() {
                if !turning { continue; }
                let p = &self.parts[j.on[s].0];
                j.on[s].1 = p.rot.inv(j.pos - p.pos);
                j.on[s].2 = p.rot.conj().mul(j.rot);
            }
        }
    }
    /// What E would do on a brake or a pin.
    pub fn spin_use(&self, i: usize) -> Option<String> {
        let k = self.parts[i].param[3] as usize;
        let r = self.rotors.get(k)?;
        if self.loose(i) || !self.caged(k) || self.held(k) || r.pinning { return None; }
        match self.parts[i].role {
            Role::Brake if r.burnt => Some("Brake burnt out, still hot".into()),
            Role::Brake if r.on => Some(format!("Let go: {}", r.name)),
            Role::Brake if r.w <= CRAWL => None,
            Role::Brake if !self.powered(i) => Some(format!("Brake {}: no power", r.name)),
            Role::Brake => Some(format!("Brake {}", r.name)),
            Role::Pin if r.w > CRAWL => Some(format!("Pin {}: too fast", r.name)),
            Role::Pin => Some(format!("Pin {}", r.name)),
            _ => None,
        }
    }
    pub fn spin_press(&mut self, i: usize) {
        let k = self.parts[i].param[3] as usize;
        let (at, live) = (self.ppos(i), self.powered(i));
        let r = &mut self.rotors[k];
        if self.parts[i].role == Role::Pin {
            if r.w > CRAWL { self.emit("deny", at, 1.0); self.say("The pin will not go in while the cage is turning. Brake it first.", 1); return; }
            r.pinning = true; r.on = false; r.driven = false;
            self.emit("click", at, 1.0);
        } else if r.burnt { self.emit("deny", at, 1.0); self.say("That brake burnt out. Wait until the disc is cold.", 1); }
        else if r.on { r.on = false; self.emit("brake_off", at, 1.0); }
        else if !live { self.emit("deny", at, 1.0); self.say("The brakes are magnets. They need the breaker closed.", 1); }
        else { r.on = true; r.driven = false; self.emit("brake_on", at, 1.0); }
    }
}
