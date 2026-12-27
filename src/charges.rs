//! Charges left on a ship: what heat, sparks and knocks do to them, and how they are taken out.
//!
//! A charge is a part with `Role::Charge`. `on` is its lead, `content` is 1 while it is live, `open` is 1 once it has
//! been warmed by a cut, and `param[3]` is how far sparks have heated it. The box that fired them is gone, so nothing sets
//! them off on purpose. Each is taken out in two presses: its lead off, then the charge itself.
use crate::math::*;
use crate::ships::*;
use crate::sim::*;
use crate::systems::Arc;

/// A cut this close to a charge heats it. The first is a warning, the second sets it off.
pub const HEAT: f32 = 1.0;
/// A loose charge that touches something at this speed goes off.
pub const KNOCK: f32 = 3.0;
/// The grapple never swings a charge faster than this, measured from the player.
pub const CARRY: f32 = 2.2;
/// A tether pulls a charge no faster than that until it is this far from everything.
const CLEAR: f32 = 1.5;
/// One charge sets off another this close, if nothing stands between them.
const NEAR: f32 = 3.0;
/// Seconds a charge stands sparks from a live cut cable.
pub const SPARKS: f32 = 6.0;

impl Game {
    pub fn charge_ids(&self) -> Vec<usize> { (0..self.parts.len()).filter(|&i| self.parts[i].alive && self.parts[i].role == Role::Charge && self.parts[i].content > 0.0).collect() }
    /// The plug between a charge and its cable, on or off.
    fn lead(&self, i: usize) -> Option<usize> { (0..self.joints.len()).find(|&k| { let j = &self.joints[k]; j.line == Line::Lead && (j.a == i || j.b == i) }) }
    /// Held in its place by something other than its lead.
    pub fn fitted(&self, i: usize) -> bool { self.joints.iter().any(|j| j.alive && j.line != Line::Lead && (j.a == i || j.b == i)) }
    /// The near side of a charge seen from `from`: a ray to its middle would stop on its own case.
    fn face(&self, k: usize, from: V3) -> V3 { let p = self.ppos(k); let d = from - p; p + d.norm() * (self.parts[k].radius + 0.1).min(d.len()) }
    /// Nothing solid between a charge and a point, ignoring the first half metre at the charge. A cable stops nothing.
    fn sees(&self, i: usize, to: V3) -> bool {
        let at = self.ppos(i);
        let (d, l) = ((to - at).norm(), (to - at).len());
        let mut t = 0.6;
        for _ in 0..8 {
            if t > l - 0.05 { return true; }
            let a = self.cast(at + d * t, d, l - t, false);
            let soft = match a.hit { Hit::None => return true, Hit::Joint(k) => self.joints[k].kind == Kind::Plug, Hit::Part(k) => k == i || self.parts[k].style == Style::Wire, _ => true };
            if !soft { return false; }
            t += a.t + 0.2;
        }
        false
    }

    // ---- taking one out ----
    pub fn charge_use(&self, i: usize) -> Option<&'static str> {
        if self.parts[i].content <= 0.0 || !self.fitted(i) { return None; }
        Some(if self.parts[i].on { "Pull the lead off" } else { "Pull the charge out" })
    }
    pub fn press_charge(&mut self, i: usize) {
        let at = self.ppos(i);
        if self.parts[i].on {
            self.parts[i].on = false;
            self.dirty.push(i);
            if let Some(k) = self.lead(i) { self.joints[k].alive = false; }
            self.emit("lead", at, 0.0);
            self.say("Lead off. Press E again to pull the charge out.", 3);
            return;
        }
        for j in &mut self.joints { if j.a == i || j.b == i { j.alive = false; } }
        let b = self.parts[i].body;
        self.emit("draw", at, 1.0);
        self.rebuild(b, at);
        let b = self.parts[i].body;
        (self.bodies[b].vel, self.bodies[b].w) = (ZERO, ZERO);
        self.say("The charge is loose. Carry it slowly, then tether it to the Vault.", 1);
    }

    /// How fast a tether may pull this body: a charge on its own is eased past anything it could knock against.
    pub fn ease(&self, b: usize) -> f32 {
        let Some(i) = self.charge_ids().into_iter().find(|&i| self.parts[i].body == b && !self.fitted(i)) else { return f32::MAX };
        let (at, r) = (self.ppos(i), self.parts[i].radius + CLEAR);
        let close = |q: &Part| q.alive && q.body != b && { let l = at - self.bodies[q.body].at(q.pos); l.dot(l) < (q.radius + r) * (q.radius + r) && q.sdf(self.bodies[q.body].rot.inv(at - self.bodies[q.body].pos)).0 < r };
        if self.parts.iter().any(close) { CARRY } else { f32::MAX }
    }

    // ---- heat, knocks and sparks ----
    /// Live charges that a shot landing on these places heats: where it lands, and on which part.
    pub fn near_charges(&self, hits: &[(V3, usize)]) -> Vec<usize> {
        self.charge_ids().into_iter().filter(|&i| {
            let (c, body) = (self.ppos(i), self.parts[i].body);
            // heat travels through steel, not across a gap to something that is no longer joined to it
            hits.iter().any(|&(p, k)| { let d = (p - c).len(); d < HEAT && (self.parts[k].body == body || d < 0.6) })
        }).collect()
    }
    /// The charge that the next shot would heat, a warm one before a cold one.
    pub fn near_charge(&self) -> Option<usize> {
        if self.charge_ids().is_empty() { return None; }
        let v = self.near_charges(&self.burns());
        v.iter().copied().find(|&i| self.parts[i].open > 0.5).or(v.first().copied())
    }
    pub fn cook(&mut self, who: Vec<usize>) {
        for i in who {
            if self.phase != Phase::Play || !self.parts[i].alive { continue; }
            if self.parts[i].open > 0.5 { self.say("That second shot set off the charge.", 2); self.set_off(i); continue; }
            self.parts[i].open = 1.0;
            let at = self.ppos(i);
            self.emit("cook", at, 1.0);
            self.say("That shot warmed a charge. The next one this close sets it off.", 2);
        }
    }
    /// Seconds count here: sparks near a charge, chains, and loose charges on the move.
    pub fn charges(&mut self) {
        for k in std::mem::take(&mut self.knocks) { if self.parts[k].alive { self.say("A loose charge was knocked and went off.", 2); self.set_off(k); } }
        let ids = self.charge_ids();
        if ids.is_empty() { self.chain.clear(); return; }
        for &i in &ids {
            let p = self.ppos(i);
            // a warmed case goes on glowing and smoking
            if self.parts[i].open > 0.5 {
                for h in &mut self.parts[i].hot { *h = h.max(0.8); }
                if (self.time + i as f32 * 0.37) % 0.4 < DT { self.emit("cook", p, 0.1); }
            }
            if self.arcs.iter().any(|a: &Arc| (self.world(a.part, a.at) - p).len() < NEAR) {
                if self.parts[i].param[3] == 0.0 { self.say("Sparks beside a charge! It goes in 6 seconds. Get away from it.", 2); }
                self.parts[i].param[3] += DT / SPARKS;
                if self.time % 0.5 < DT { self.emit("cook", p, 0.6); }
                if self.parts[i].param[3] > 1.0 { self.say("Sparks from the cut cable set off a charge.", 2); self.set_off(i); continue; }
            }
            if !self.loose(i) { continue; }
            let v = self.bodies[self.parts[i].body].vel;
            if v.len() > KNOCK {
                if self.time % 0.25 < DT { self.emit("tick", p, v.len()); }
                // the yard's own steel counts as something to hit
                let r = self.parts[i].radius;
                if self.yard.iter().any(|(c, h)| { let (d, n) = crate::shape::Prim::new(crate::shape::Form::Box, *h).sdf(p - *c); d < r && v.dot(n) < -KNOCK }) {
                    let alone = self.parts.iter().filter(|q| q.alive && q.body == self.parts[i].body).count() == 1;
                    self.say(if alone { "The charge hit the yard and went off. Slower, and into the Vault." } else { "There was still a charge on that piece. It hit the yard and went off." }, 2);
                    self.set_off(i);
                }
            }
        }
        for c in &mut self.chain { c.1 -= DT; }
        let due: Vec<usize> = self.chain.iter().filter(|c| c.1 <= 0.0).map(|c| c.0).collect();
        self.chain.retain(|c| c.1 > 0.0);
        for i in due { if self.parts[i].alive { self.set_off(i); } }
    }
    pub fn set_off(&mut self, i: usize) {
        if !self.parts[i].alive || self.parts[i].content <= 0.0 { return; }
        let (at, body) = (self.ppos(i), self.parts[i].body);
        self.parts[i].content = 0.0;
        self.slip_each("Set off a charge", 20);
        for k in self.charge_ids() { if (self.ppos(k) - at).len() < NEAR && self.sees(i, self.face(k, at)) && !self.chain.iter().any(|c| c.0 == k) { self.chain.push((k, 0.18)); self.say("That set off another charge beside it.", 2); } }
        self.lost += self.parts[i].value;
        self.drop_part(i);
        self.nets();
        self.rebuild(body, at);
        self.blast(at, 6.0, 55.0, 6.0, true, "A charge went off near you and the suit failed. Take its lead off, pull it out, and carry it slowly.");
    }

    // ---- with sprung steel, and in a bay ----
    /// A thin charge cable cannot hold a sprung member: the lead tears off when nothing else is left.
    pub fn tear_leads(&mut self, b: usize) {
        if !self.joints.iter().any(|j| j.alive && j.line == Line::Lead) { return; }
        for i in 0..self.parts.len() {
            if !self.parts[i].alive || !self.parts[i].load || self.parts[i].body != b { continue; }
            let (mut set, mut n) = (vec![i], 0);
            while n < set.len() && set.len() < 5 {
                for j in self.joints.iter().filter(|j| j.alive && j.line != Line::Lead) { let o = if j.a == set[n] { j.b } else if j.b == set[n] { j.a } else { continue }; if !set.contains(&o) { set.push(o); } }
                n += 1;
            }
            if set.len() > 4 || set.iter().any(|&p| self.parts[p].anchor) { continue; }
            let mut torn = false;
            for j in self.joints.iter_mut().filter(|j| j.alive && j.line == Line::Lead) { if set.contains(&j.a) != set.contains(&j.b) { j.alive = false; torn = true; } }
            if torn { let at = self.ppos(i); self.emit("lead", at, 0.0); }
        }
    }
    /// Sprung steel that has just let go with a charge still on it.
    pub fn sprung_charges(&mut self, set: &[usize]) {
        for &c in set {
            if self.parts[c].role != Role::Charge || self.parts[c].content <= 0.0 || self.chain.iter().any(|x| x.0 == c) { continue; }
            self.chain.push((c, 0.5));
            let p = self.ppos(c);
            self.emit("cook", p, 1.0);
            self.say("It sprang with its charge still on.", 2);
        }
    }
    /// A piece reached a bay with a charge still in it, or a charge went to the wrong one. Returns true if it went off there.
    pub fn live_load(&mut self, b: usize, bay: usize) -> bool {
        let who: Vec<usize> = self.charge_ids().into_iter().filter(|&i| self.parts[i].body == b && (self.fitted(i) || self.parts[i].bay as usize != bay)).collect();
        if who.is_empty() { return false; }
        for _ in &who { self.slip_each("Sent a live charge into a bay", 30); }
        self.say(if who.iter().any(|&i| self.fitted(i)) { "There was still a charge in that piece. It went off in the bay." } else { "Charges go to the Vault. That one went off in the wrong bay." }, 2);
        let at = self.bodies[b].pos;
        for i in 0..self.parts.len() { if self.parts[i].alive && self.parts[i].body == b { self.lost += self.parts[i].value; self.drop_part(i); } }
        self.bodies[b].alive = false;
        self.blast(at, 5.0, 40.0, 4.0, false, "A charge went off in a bay beside you. Never send in a piece with a charge still in it.");
        true
    }
}
