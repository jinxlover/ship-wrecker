//! Charges left on the ship: one firing line, the box that fires it, and what heat, sparks and knocks do.
//!
//! A charge is a part with `Role::Charge`. `on` is its lead, `content` is 1 while it is live, `open` is 1 once it has
//! been warmed by a cut. `param` is: 0 for a release bolt or 1 for a survey shot, then the two parts the bolt holds together.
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
/// Seconds of horn before the line fires.
pub const HORN: f32 = 5.0;
/// How far a bolt throws its pieces.
pub const THROW: f32 = 40.0;
/// Half the width of a player in a suit, for cover.
const BODY: f32 = 0.38;
/// One charge sets off another this close, if nothing stands between them.
const NEAR: f32 = 3.0;

impl Game {
    pub fn charge_ids(&self) -> Vec<usize> { (0..self.parts.len()).filter(|&i| self.parts[i].alive && self.parts[i].role == Role::Charge && self.parts[i].content > 0.0).collect() }
    pub fn is_shot(&self, i: usize) -> bool { self.parts[i].param[0] > 0.5 }
    /// Slate Cricket's shots have a name of their own. On other ships a charge that can be drawn is just a charge.
    fn word(&self, i: usize, shot: &'static str, other: &'static str) -> &'static str { if self.parts[i].name == "Survey shot" { shot } else { other } }
    /// Charges that would go if the box were fired now.
    pub fn on_line(&self) -> Vec<usize> { self.charge_ids().into_iter().filter(|&i| self.wired.get(i).copied().unwrap_or(false)).collect() }
    /// Follow the firing line out from the box.
    pub fn wire_up(&mut self) {
        let n = self.parts.len();
        let mut seen = vec![false; n];
        let mut q: Vec<usize> = (0..n).filter(|&i| self.parts[i].alive && self.parts[i].role == Role::Firing).collect();
        for &i in &q { seen[i] = true; }
        while let Some(i) = q.pop() {
            if self.parts[i].role == Role::Charge { continue; }
            for j in self.joints.iter().filter(|j| j.alive && j.line == Line::Firing) {
                let k = if j.a == i { j.b } else if j.b == i { j.a } else { continue };
                if !seen[k] && self.parts[k].alive { seen[k] = true; q.push(k); }
            }
        }
        self.wired = seen;
    }
    /// The plug between a charge and the line, on or off.
    fn lead(&self, i: usize) -> Option<usize> { (0..self.joints.len()).find(|&k| { let j = &self.joints[k]; j.line == Line::Firing && (j.a == i || j.b == i) }) }
    /// Held in its breech or collar by something other than its lead.
    pub fn seated(&self, i: usize) -> bool { self.joints.iter().any(|j| j.alive && j.line != Line::Firing && (j.a == i || j.b == i)) }
    /// Nothing solid between a charge and a point, ignoring the first half metre at the charge. A cable stops nothing.
    pub fn sees(&self, i: usize, to: V3) -> bool {
        let at = self.ppos(i);
        let d = (to - at).norm();
        let l = (to - at).len();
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
    /// Can pieces of this charge reach a player here? All of the player has to be covered, not only the eyes.
    pub fn exposed(&self, i: usize, e: V3) -> bool {
        let d = e - self.ppos(i);
        if d.len() > THROW { return false; }
        let x = d.cross(Y).norm();
        let y = x.cross(d).norm();
        [ZERO, x * BODY, x * -BODY, y * BODY, y * -BODY].iter().any(|&o| self.sees(i, e + o))
    }
    /// Charges on the line, charges left, and how many on the line can see the player.
    pub fn charge_state(&self) -> (usize, usize, usize) {
        let all = self.charge_ids();
        let on: Vec<usize> = all.iter().copied().filter(|&i| self.wired[i]).collect();
        let sees = if self.horn > 0.0 { on.iter().filter(|&&i| !self.is_shot(i) && self.exposed(i, self.eye)).count() } else { 0 };
        (on.len(), all.len(), sees)
    }

    // ---- switches ----
    /// The box counts what is on its line, bolts and shots apart.
    pub fn box_use(&self) -> Option<String> {
        if self.horn > 0.0 { return Some("Stop the horn".into()); }
        let on = self.on_line();
        let shots = on.iter().filter(|&&i| self.is_shot(i)).count();
        let n = |k: usize, s: &str| format!("{k} {s}{}", if k == 1 { "" } else { "s" });
        match (on.len() - shots, shots) { (0, 0) => None, (b, 0) => Some(format!("Fire the line: {}", n(b, "bolt"))), (0, s) => Some(format!("Fire the line: {}", n(s, "shot"))), (b, s) => Some(format!("Fire the line: {}, {}", n(b, "bolt"), n(s, "shot"))) }
    }
    pub fn charge_use(&self, i: usize) -> Option<&'static str> {
        if self.parts[i].content <= 0.0 || !self.seated(i) { return None; }
        if self.parts[i].on { return Some("Pull the lead off"); }
        if self.is_shot(i) { return Some(self.word(i, "Draw the survey shot", "Draw the charge")); }
        let k = self.lead(i)?;
        let j = &self.joints[k];
        (self.parts[j.a].alive && self.parts[j.b].alive && self.parts[j.a].body == self.parts[j.b].body).then_some("Push the lead on")
    }
    pub fn press_charge(&mut self, i: usize) {
        let at = self.ppos(i);
        if self.parts[i].on || !self.is_shot(i) {
            let on = !self.parts[i].on;
            self.parts[i].on = on;
            self.dirty.push(i);
            if let Some(k) = self.lead(i) { self.joints[k].alive = on; }
            self.emit("lead", at, on as i32 as f32);
            self.nets();
            self.say(if on { "Lead on. It goes with the line now." } else if self.is_shot(i) { self.word(i, "Lead off. Press E again to draw the shot.", "Lead off. Press E again to draw the charge.") } else { "Lead off. It stays when the line is fired." }, if on { 1 } else { 3 });
        } else {
            for j in &mut self.joints { if j.a == i || j.b == i { j.alive = false; } }
            let b = self.parts[i].body;
            self.emit("draw", at, 1.0);
            self.rebuild(b, at);
            let b = self.parts[i].body;
            self.bodies[b].vel = ZERO;
            self.bodies[b].w = ZERO;
            let m = self.word(i, "The shot is loose. Carry it softly and let it touch nothing.", "The charge is loose. Carry it slowly into the open, then tether it."); self.say(m, 1);
        }
    }
    pub fn press_box(&mut self, i: usize) {
        let at = self.ppos(i);
        if self.horn > 0.0 { self.horn = 0.0; self.emit("lead", at, 0.0); self.say("Horn stopped. Nothing fired.", 0); return; }
        self.horn = HORN;
        self.emit("horn", at, 1.0);
        self.say("Horn is going. Get behind something.", 2);
    }

    // ---- heat, knocks and sparks ----
    /// Live charges that this shot lands too close to, wherever along the blade.
    pub fn near_charges(&self, hits: &[(Aim, f32)]) -> Vec<usize> {
        self.charge_ids().into_iter().filter(|&i| {
            let c = self.ppos(i);
            let body = self.parts[i].body;
            hits.iter().any(|(a, _)| {
                if (a.p - c).len() > HEAT { return false; }
                // heat travels through steel, not across a gap to something that is no longer joined to it
                let k = match a.hit { Hit::Part(k) => k, Hit::Joint(k) => self.joints[k].a, _ => return false };
                self.parts[k].body == body || (a.p - c).len() < 0.6
            })
        }).collect()
    }
    pub fn near_charge(&self, hits: &[(Aim, f32)]) -> Option<usize> { let v = self.near_charges(hits); v.iter().copied().find(|&i| self.parts[i].open > 0.5).or(v.first().copied()) }
    pub fn cook(&mut self, who: Vec<usize>) {
        for i in who {
            if self.phase != Phase::Play || !self.parts[i].alive { continue; }
            if self.parts[i].open > 0.5 { self.set_off(i, false); continue; }
            self.parts[i].open = 1.0;
            let at = self.ppos(i);
            self.emit("cook", at, 1.0);
            self.say("That cut warmed a charge. The next one this close sets it off.", 2);
        }
    }
    /// Seconds count here: the horn, sparks near a charge, chains, and loose charges on the move.
    pub fn charges(&mut self) {
        if self.horn > 0.0 {
            let was = self.horn;
            self.horn -= DT;
            let Some(b) = (0..self.parts.len()).find(|&i| self.parts[i].alive && self.parts[i].role == Role::Firing && !self.loose(i)) else { self.horn = 0.0; return };
            if was.ceil() != self.horn.ceil() && self.horn > 0.0 { let p = self.ppos(b); self.emit("horn", p, 1.0 - self.horn / HORN); }
            if self.horn <= 0.0 { self.horn = 0.0; self.fire_line(); }
        }
        for k in std::mem::take(&mut self.knocks) { if self.parts[k].alive { self.say("A loose charge was knocked and went off.", 2); self.set_off(k, false); } }
        let ids = self.charge_ids();
        if ids.is_empty() { self.chain.clear(); return; }
        for &i in &ids {
            let p = self.ppos(i);
            // a warmed collar goes on smoking
            if self.parts[i].open > 0.5 && (self.time + i as f32 * 0.37) % 0.6 < DT { self.emit("cook", p, 0.1); }
            if self.arcs.iter().any(|a: &Arc| (self.world(a.part, a.at) - p).len() < NEAR) {
                self.parts[i].heat += DT * 0.7;
                if self.time % 0.5 < DT { self.emit("cook", p, 0.6); }
                if self.parts[i].heat > 1.0 { self.say("Sparks from the cut cable set off a charge.", 2); self.set_off(i, false); continue; }
            }
            if !self.loose(i) { continue; }
            let v = self.bodies[self.parts[i].body].vel;
            if v.len() > KNOCK {
                if self.time % 0.25 < DT { self.emit("tick", p, v.len()); }
                // the yard's own steel counts as something to hit
                let r = self.parts[i].radius;
                if self.yard.iter().any(|(c, h)| { let (d, n) = crate::shape::Prim::new(crate::shape::Form::Box, *h).sdf(p - *c); d < r && v.dot(n) < -KNOCK }) { self.set_off(i, false); }
            }
        }
        for c in &mut self.chain { c.1 -= DT; }
        let due: Vec<usize> = self.chain.iter().filter(|c| c.1 <= 0.0).map(|c| c.0).collect();
        self.chain.retain(|c| c.1 > 0.0);
        for i in due { if self.parts[i].alive { self.set_off(i, false); } }
    }

    // ---- going off ----
    fn fire_line(&mut self) {
        let on = self.on_line();
        let seen: Vec<usize> = on.iter().copied().filter(|&i| !self.is_shot(i) && self.exposed(i, self.eye)).collect();
        let left = self.charge_ids().len() - on.len();
        for &i in &on { self.set_off(i, true); }
        if !seen.is_empty() && self.phase == Phase::Play {
            self.slip("Stood in sight of a bolt", 15);
            self.hit((12.0 + 6.0 * seen.len() as f32).min(40.0), "Pieces of a release bolt tore the suit open. Get steel between you and the bolts before the horn stops.");
            self.say("A bolt could see you, and so its pieces hit you.", 2);
        } else if left == 0 { self.say(format!("{} gone. No charges left.", on.len()), 3); }
        else { self.say(format!("{} gone. {left} still on the ship.", on.len()), 1); }
    }
    /// `meant` is true when the box fired it.
    pub fn set_off(&mut self, i: usize, meant: bool) {
        if !self.parts[i].alive || self.parts[i].content <= 0.0 { return; }
        let (at, body, shot) = (self.ppos(i), self.parts[i].body, self.is_shot(i));
        self.parts[i].content = 0.0;
        if !meant { self.slip_each("Set off a charge", 20); } else if shot { self.slip_each("Fired a survey shot in the yard", 20); }
        for k in self.charge_ids() { if (self.ppos(k) - at).len() < NEAR && self.sees(i, self.ppos(k)) && !(meant && self.wired[k]) && !self.chain.iter().any(|c| c.0 == k) { self.chain.push((k, 0.18)); } }
        let near = !meant && !shot && self.exposed(i, self.eye);
        let (yoke, root) = (self.parts[i].param[1] as usize, self.parts[i].param[2] as usize);
        if shot { self.lost += self.parts[i].value; }
        self.drop_part(i);
        if shot {
            self.nets();
            self.rebuild(body, at);
            let why = self.word(i, "A survey shot went off near you and the suit failed. Take the shots off the line and carry them softly.", "A charge went off near you and the suit failed. Take its lead off, draw it, and carry it softly.");
            self.blast(at, 6.0, 55.0, 6.0, true, why);
            return;
        }
        // the collar lets go: every clamp between the two parts it held
        let mut hold = vec![];
        for j in &mut self.joints { if j.alive && ((j.a == yoke && j.b == root) || (j.a == root && j.b == yoke)) { j.alive = false; j.hot = 1.0; } }
        for k in [yoke, root] { self.parts[k].glow = self.parts[k].glow.max(0.7); }
        self.emit("bolt", at, 1.0);
        self.shake = self.shake.max((1.0 - (self.eye - at).len() / 30.0).max(0.0));
        // springs in a leg that comes away whole are still loaded afterwards
        for (k, p) in self.parts.iter().enumerate() { if p.alive && p.body == body && p.load { hold.push(k); } }
        self.nets();
        self.rebuild(body, at);
        for k in hold { self.parts[k].load = true; }
        if self.parts[root].alive && self.loose(root) {
            let b = self.parts[root].body;
            let out = (self.ppos(root) - self.ppos(yoke)).norm();
            if self.parts[yoke].body != b { self.bodies[b].vel += out * 0.7; }
        }
        if near { self.hit(24.0, "A release bolt went off in sight of you and the suit failed. Fire it from the box, from behind steel."); }
    }
    /// Like `slip`, but charges that go together each count.
    fn slip_each(&mut self, name: &'static str, cost: u32) {
        let t = self.time;
        self.time += 10.0;
        self.slip(name, cost);
        self.time = t;
    }
    /// A piece reached a bay with a charge still in it. Returns true if it went off there.
    pub fn live_load(&mut self, b: usize, bay: usize) -> bool {
        let who: Vec<usize> = self.charge_ids().into_iter().filter(|&i| self.parts[i].body == b && (self.seated(i) || !self.is_shot(i) || self.parts[i].bay as usize != bay)).collect();
        if who.is_empty() { return false; }
        for _ in &who { self.slip_each("Sent a live charge into a bay", 30); }
        self.say("There was still a charge in that piece. It went off in the rollers.", 2);
        let at = self.bodies[b].pos;
        for i in 0..self.parts.len() { if self.parts[i].alive && self.parts[i].body == b { self.lost += self.parts[i].value; self.drop_part(i); } }
        self.bodies[b].alive = false;
        self.blast(at, 5.0, 40.0, 4.0, false, "A charge went off in a bay beside you. Never send in a piece with a charge still in it.");
        true
    }
}
