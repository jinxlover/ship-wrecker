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
/// At most this many charges for cuts into one cage: a whole wrecked shift, not a long bill.
pub const MOST: u32 = 3;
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
    /// Its pin was cut away while it still carried bobbins, so it can roll again.
    pub lost: bool,
    /// Its motor still holds it at speed. The brake or a lost supply trips it out for good.
    pub driven: bool,
    /// The pin is on its way in: the cage rolls on to the next of six holes. `past` is how far it is beyond the last one.
    pub pinning: bool, past: f32,
    /// It has already thrown a bobbin on this trip through the band.
    pub thrown: bool,
    /// Cuts paid for so far, turning and unpinned, and when the last one was.
    paid: [u32; 2], last: f32, wobble: V3,
    /// The shaft of a cage that came off whole while it turned, until it has jammed.
    jam: Option<usize>,
}
impl Rotor {
    pub fn new(name: &'static str, centre: V3, top: f32, load: f32, stop: f32, lo: f32, hi: f32) -> Rotor {
        Rotor { name, centre, top, load, stop, lo, hi, w: 1.0, heat: 0.0, shake: 0.0, on: false, burnt: false, pinned: false, lost: false, driven: true, pinning: false, past: 0.0, thrown: false, paid: [0; 2], last: -9.0, wobble: ZERO, jam: None }
    }
    /// Turning fast enough to do harm. The slow roll on to the next pin hole does not count.
    pub fn fast(&self) -> bool { self.w > CRAWL && !self.pinning }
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
    /// A cage is still on the ship with no pin in.
    pub fn loose_cage(&self) -> bool { (0..self.rotors.len()).any(|r| self.caged(r) && !self.locked(r) && !self.rotors[r].lost) }
    pub fn fitting(&self, r: usize, role: Role) -> Option<usize> { (0..self.parts.len()).find(|&i| { let p = &self.parts[i]; p.alive && p.body == 0 && p.role == role && p.param[3] as usize == r }) }
    fn laden(&self, r: usize) -> bool { (0..self.parts.len()).any(|i| self.parts[i].style == Style::Bobbin && self.rotor_of(i) == Some(r)) }
    /// The lock pin of cage `r` and the stand it is bolted to, while that stand still carries the cage and stands on the bed.
    fn pinned_by(&self, r: usize) -> Option<(usize, usize)> {
        let p = self.fitting(r, Role::Lock)?;
        let s = self.joints.iter().filter(|j| j.alive && (j.a == p || j.b == p)).map(|j| j.a + j.b - p).find(|&s| self.parts[s].name == "Bearing stand")?;
        (self.bears(s) == Some(r) && self.joints.iter().any(|j| j.alive && (j.a == s && self.parts[j.b].name == "Bed rail" || j.b == s && self.parts[j.a].name == "Bed rail"))).then_some((p, s))
    }
    /// Pinned. Once the bobbins are off, the pin may go too: an empty cage has nothing to kick with.
    pub fn locked(&self, r: usize) -> bool { self.rotors[r].pinned }
    pub fn braking(&self, i: usize) -> bool { self.parts[i].role == Role::Brake && self.rotors.get(self.parts[i].param[3] as usize).is_some_and(|r| r.on) }
    /// The cage that turns in this bearing stand.
    fn bears(&self, i: usize) -> Option<usize> {
        let p = &self.parts[i];
        if p.name != "Bearing stand" || !p.alive || p.body != 0 { return None; }
        self.joints.iter().filter(|j| j.alive && (j.a == i || j.b == i)).find_map(|j| self.rotor_of(j.a + j.b - i))
    }
    /// At least one of its stands is still bolted to the bed.
    fn borne(&self, k: usize) -> bool {
        self.joints.iter().any(|j| j.alive && [(j.a, j.b), (j.b, j.a)].iter().any(|&(s, r)| self.parts[r].name == "Bed rail" && self.bears(s) == Some(k)))
    }
    /// The cages that a group of parts belongs to.
    fn cages_in(&self, set: &[usize]) -> Vec<usize> { (0..self.rotors.len()).filter(|&k| set.iter().any(|&i| self.parts[i].spin as usize == k + 1)).collect() }
    /// The speed a group of parts has at the moment it leaves the ship: about its own middle, and as a whole.
    pub fn flung(&self, set: &[usize], com: V3) -> (V3, V3) {
        let whole = set.iter().map(|&i| self.parts[i].mass).sum::<f32>();
        let (mut u, mut t) = (ZERO, ZERO);
        for k in self.cages_in(set) {
            let r = &self.rotors[k];
            let m = set.iter().map(|&i| &self.parts[i]).filter(|p| p.spin as usize == k + 1).map(|p| p.mass).sum::<f32>();
            // stands that come away with a turning cage soak up some of its turning
            let w = Z * (r.top * r.w * m / whole);
            u += w.cross(com - r.centre);
            t += w;
        }
        (u, t)
    }
    /// One mishap for each cage and each second, so quick cuts are not cheaper than slow ones. True if it is a new one.
    fn bill(&mut self, k: usize, turning: bool) -> bool {
        let now = self.time;
        let r = &mut self.rotors[k];
        if now - r.last < 1.0 { return false; }
        r.last = now;
        let n = &mut r.paid[!turning as usize];
        *n += 1;
        if *n > MOST { return true; }
        let (name, cost) = if turning { ("Cut a turning cage", 20) } else { ("Cut a cage with no pin in", 10) };
        match self.slips.iter_mut().find(|s| s.name == name) {
            Some(s) => { s.count += 1; s.last = now; }
            None => self.slips.push(Slip { name, cost, count: 1, last: now }),
        }
        true
    }
    /// Pieces of a cage have just left the ship as body `b`.
    pub fn flew(&mut self, set: &[usize], b: usize) {
        let cages = self.cages_in(set);
        for &i in set { self.parts[i].spin = 0; }
        let at = self.bodies[b].pos;
        for k in cages {
            if self.rotors[k].fast() {
                if self.rotors[k].thrown && self.rotors[k].shake < 0.0 { continue; }
                self.emit("throw", at, self.rotors[k].w);
                self.rotors[k].jam = set.iter().copied().find(|&i| self.parts[i].name == "Cage shaft");
                if self.bill(k, true) { self.say("That was still turning. Brake the cage and pin it first.", 2); }
            } else if !self.locked(k) {
                // every heavy piece that goes leaves the rest out of balance
                let out = (at - self.rotors[k].centre).off(Z).norm();
                self.bodies[b].vel += Z.cross(out) * (self.rotors[k].top.signum() * 2.5);
                if !self.rotors[k].pinning { self.rotors[k].w = (self.rotors[k].w + 0.05).min(CRAWL * 0.9); }
                self.emit("throw", at, 0.3);
                if self.bill(k, false) { self.say("The cage rolled as that came off. Set the lock pin before you cut.", 2); }
            }
        }
    }
    /// What the blade's warning says about a seam: 4 for a cage that turns, 5 for one with no pin in, 6 for what holds the pin of a cage that still has bobbins.
    pub fn cage_risk(&self, k: usize) -> i32 {
        let j = &self.joints[k];
        for r in 0..self.rotors.len() {
            if !self.rotors[r].pinned || !self.caged(r) || !self.laden(r) { continue; }
            let Some((p, s)) = self.pinned_by(r) else { continue };
            if [(j.a, j.b), (j.b, j.a)].iter().any(|&(a, b)| a == s && (b == p || self.parts[b].name == "Bed rail" || self.rotor_of(b).is_some())) { return 6; }
        }
        [j.a, j.b].iter().map(|&i| if let Some(r) = self.rotor_of(i) { let r = &self.rotors[r]; if r.fast() { 4 } else if !r.pinned { 5 } else { 0 } }
            else if self.bears(i).is_some_and(|r| self.rotors[r].fast()) { 4 } else { 0 }).max().unwrap_or(0)
    }
    /// A cut into a turning cage, or into a stand it turns in.
    pub fn nick(&mut self, set: &[usize]) {
        if self.rotors.is_empty() { return; }
        let Some(k) = set.iter().find_map(|&i| self.rotor_of(i).or_else(|| self.bears(i))) else { return };
        if self.rotors[k].fast() && self.bill(k, true) { self.say("That was still turning. Brake the cage and pin it first.", 2); }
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
        let cut: Vec<usize> = self.seams_on(i).collect();
        self.torn(cut, 0.6);
        // a mark for `flew`: this one has been paid for already
        self.rotors[k].shake = -1.0;
        self.nets();
        self.rebuild(0, at);
        self.rotors[k].shake = 0.0;
    }
    pub fn spin(&mut self) {
        for k in 0..self.rotors.len() {
            if let Some(i) = self.rotors[k].jam.take() { self.jam(k, i); }
            if !self.caged(k) { self.rotors[k].on = false; continue; }
            let brake = self.fitting(k, Role::Brake);
            let live = brake.is_some_and(|i| self.powered(i));
            // better tools help a disc shed heat, but never enough to hold the brake on from full speed
            if self.rotors[k].pinned && self.pinned_by(k).is_none() && self.laden(k) {
                self.rotors[k].pinned = false;
                self.rotors[k].lost = true;
                self.say(format!("{} has lost its pin and can roll again. Take the bobbins off before the pin.", self.rotors[k].name), 2);
            }
            let (held, kit) = (self.locked(k), 1.0 + (self.kit() - 1.0) * 0.15);
            if self.rotors[k].fast() && !self.borne(k) { self.drop_cage(k); continue; }
            let motor = (0..self.parts.len()).any(|i| { let p = &self.parts[i]; p.name == "Cage motor" && p.alive && p.body == 0 && p.param[3] as usize == k });
            let at = brake.map_or(self.rotors[k].centre, |i| self.ppos(i));
            let r = &mut self.rotors[k];
            let was = r.w;
            if r.on && !live { r.on = false; self.emit("brake_off", at, 0.5); self.say("The brake lost its power.", 2); }
            let r = &mut self.rotors[k];
            if !motor && live && r.driven { r.driven = false; self.say(format!("{} has lost its motor. It is coasting.", self.rotors[k].name), 1); }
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
                if left <= 0.5 * DT { r.pinning = false; r.pinned = true; self.pin_home(k); }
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
                self.say("The brake burnt out. It stays off until the disc is cold. Switch it off sooner next time.", 2);
            }
            let r = &mut self.rotors[k];
            if r.on && w <= CRAWL * 0.61 { r.on = false; self.emit("brake_off", at, 1.0); self.say(format!("{} is down to a crawl. The brake cannot hold it. Set the lock pin, on the post above the shaft.", self.rotors[k].name), 1); }
            let r = &mut self.rotors[k];
            if r.in_band() && r.shake <= 0.0 && !r.thrown && !self.spin_said[1] { self.spin_said[1] = true; self.say("It shakes in the striped band. Brake straight through.", 1); }
            let r = &mut self.rotors[k];
            if r.in_band() { if !r.thrown { r.shake += DT / BUILD; } else { r.shake = (r.shake - DT * 0.5).max(0.0); } }
            else { r.shake = (r.shake - DT / 2.0).max(0.0); r.thrown = false; }
            if r.shake >= 1.0 { self.throw(k); }
            self.turn(k);
            if self.rotors[k].fast() && self.tethers.iter().any(|t| [t.a, t.b].iter().any(|e| matches!(e, End::Part(i, _) if self.rotor_of(*i) == Some(k)))) {
                let gone: Vec<bool> = self.tethers.iter().map(|t| [t.a, t.b].iter().any(|e| matches!(e, End::Part(i, _) if self.rotor_of(*i) == Some(k)))).collect();
                let mut n = 0;
                self.tethers.retain(|_| { n += 1; !gone[n - 1] });
                self.emit("snap", at, 0.6);
                self.say("The turning cage snapped that tether.", 1);
            }
            // a cage at rest is worth lighting properly again
            if (was > 0.0) != (self.rotors[k].w > 0.0) { self.changed += 1; }
            let r = &self.rotors[k];
            let d = (self.eye - r.centre).len();
            if r.shake > 0.0 && d < 16.0 { self.shake = self.shake.max(r.shake * 0.45 * (1.0 - d / 16.0)); }
        }
    }
    /// A cage let go whole drops on the bed and stops dead, and the bobbins on its open side carry on.
    fn jam(&mut self, k: usize, shaft: usize) {
        let (b, r) = (self.parts[shaft].body, self.rotors[k].clone());
        let c = self.ppos(shaft);
        let go: Vec<usize> = (0..self.parts.len()).filter(|&i| self.parts[i].alive && self.parts[i].body == b && self.parts[i].style == Style::Bobbin && self.ppos(i).y > c.y - 0.3).collect();
        let cut: Vec<usize> = go.iter().flat_map(|&i| self.seams_on(i)).collect();
        self.torn(cut, 0.6);
        self.nets();
        self.rebuild(b, c);
        for i in go {
            let out = (self.ppos(i) - c).off(Z);
            let n = self.parts[i].body;
            self.bodies[n].vel = (Z * (r.top * r.w)).cross(out) * 0.7 + out.norm() * 2.5;
        }
    }
    /// Nothing is left to carry a turning cage. Whatever else it hung on tears.
    fn drop_cage(&mut self, k: usize) {
        let mine: Vec<bool> = (0..self.parts.len()).map(|i| self.rotor_of(i) == Some(k) || self.bears(i) == Some(k)).collect();
        for n in 0..self.joints.len() {
            let j = &self.joints[n];
            if j.alive && mine[j.a] != mine[j.b] { self.torn([n], 0.6); }
        }
        self.nets();
        self.rebuild(0, self.rotors[k].centre);
    }
    fn pin_home(&mut self, k: usize) {
        let Some(i) = self.fitting(k, Role::Lock) else { return };
        let at = self.ppos(i);
        self.parts[i].on = true;
        let s = self.parts[i].slide;
        self.parts[i].pos += s;
        for j in &mut self.joints { for o in &mut j.on { if o.0 == i { o.1 -= s; } } }
        self.shifted(&[i]);
        self.changed += 1;
        self.emit("lock_pin", at, 1.0);
        let left = (0..self.rotors.len()).filter(|&r| !self.locked(r) && self.caged(r)).count();
        let off = !self.parts.iter().any(|p| p.alive && p.role == Role::Breaker && p.on);
        self.say(if off { format!("{} is pinned. It is safe to cut.", self.rotors[k].name) } else if left > 0 { format!("{} is pinned. It is safe to cut once the power is off.", self.rotors[k].name) } else { "The last cage is pinned. Now open the breaker.".into() }, 3);
    }
    /// Move every part of a cage round its axis, with the seams between them.
    fn turn(&mut self, k: usize) {
        let r = &self.rotors[k];
        let c = r.centre;
        let q = Q::axis(Z, r.top * r.w * DT);
        let past = (r.past + r.top.abs() * r.w * DT) % std::f32::consts::FRAC_PI_3;
        // the whole cage jumps about in its bearings as the shake builds
        let a = 0.07 * r.shake.clamp(0.0, 1.0);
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
        let l: Vec<usize> = (0..mine.len()).filter(|&i| mine[i]).collect();
        self.shifted(&l);
    }
    /// What E would do on a brake or a pin.
    pub fn spin_use(&self, i: usize) -> Option<String> {
        let k = self.parts[i].param[3] as usize;
        let r = self.rotors.get(k)?;
        if self.loose(i) || !self.caged(k) || self.locked(k) || r.pinning { return None; }
        match self.parts[i].role {
            Role::Brake if r.burnt => Some("Brake burnt out, still hot".into()),
            Role::Brake if r.on => Some(format!("Brake off: {}", r.name)),
            Role::Brake if r.w <= CRAWL => None,
            Role::Brake if !self.powered(i) => Some(format!("Brake {}: no power", r.name)),
            Role::Brake => Some(format!("Brake {}", r.name)),
            Role::Lock if r.w > CRAWL => Some(format!("Pin {}: too fast", r.name)),
            Role::Lock => Some(format!("Pin {}", r.name)),
            _ => None,
        }
    }
    pub fn spin_press(&mut self, i: usize) {
        let k = self.parts[i].param[3] as usize;
        let (at, live) = (self.ppos(i), self.powered(i));
        let r = &mut self.rotors[k];
        if self.parts[i].role == Role::Lock {
            if r.w > CRAWL { self.emit("deny", at, 1.0); self.say("The pin will not go in while the cage is turning. Brake it first.", 1); return; }
            r.pinning = true; r.on = false; r.driven = false;
            self.emit("click", at, 1.0);
        } else if r.burnt { self.emit("deny", at, 1.0); self.say("That brake burnt out. Wait until the disc is cold.", 1); }
        else if r.on { r.on = false; self.emit("brake_off", at, 1.0); }
        else if !live { self.emit("deny", at, 1.0); let on = self.parts.iter().any(|p| p.alive && p.role == Role::Breaker && p.on); self.say(if on { "This brake has no power. Its cable is gone." } else { "The brakes are magnets. They need the breaker closed." }, 1); }
        else {
            r.on = true; r.driven = false; self.emit("brake_on", at, 1.0);
            if !self.spin_said[0] { self.spin_said[0] = true; self.say("Press E again before the bar reaches the yellow mark. Then let the disc cool.", 0); }
        }
    }
}
