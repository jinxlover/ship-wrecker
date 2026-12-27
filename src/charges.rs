//! Charges left on the ship: one firing line, the box that fires it, and what heat, sparks and knocks do.
//!
//! A charge is a part with `Role::Charge`. `on` is its lead, `content` is 1 while it is live, `open` is 1 once it has
//! been warmed by a cut. `param` is: 0 for a release bolt or 1 for a survey shot, then the two parts the bolt holds together, then how far sparks have heated it.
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
/// How far a bolt throws its pieces. Nothing slows them down out here, so this is past the edge of the yard.
pub const THROW: f32 = 300.0;
/// Half the width of a player in a suit, for cover.
const BODY: f32 = 0.38;
/// One charge sets off another this close, if nothing stands between them.
const NEAR: f32 = 3.0;
/// Seconds a charge stands sparks from a live cut cable.
pub const SPARKS: f32 = 6.0;

pub fn count(n: usize, s: &str) -> String { format!("{n} {s}{}", if n == 1 { "" } else { "s" }) }

impl Game {
    pub fn charge_ids(&self) -> Vec<usize> { (0..self.parts.len()).filter(|&i| self.parts[i].alive && self.parts[i].role == Role::Charge && self.parts[i].content > 0.0).collect() }
    pub fn is_shot(&self, i: usize) -> bool { self.parts[i].param[0] > 0.5 }
    /// Slate Cricket's shots have a name of their own. On other ships a charge that can be drawn is just a charge.
    fn word(&self, i: usize, shot: &'static str, other: &'static str) -> &'static str { if self.parts[i].name == "Survey shot" { shot } else { other } }
    /// Charges that would go if the box were fired now.
    pub fn on_line(&self) -> Vec<usize> { self.charge_ids().into_iter().filter(|&i| self.wired.get(i).copied().unwrap_or(false)).collect() }
    /// Charges that would go if this box were fired now.
    pub fn on_box(&self, b: usize) -> Vec<usize> { self.on_line().into_iter().filter(|&i| self.boxed[i] == b).collect() }
    /// Follow each firing line out from its box.
    pub fn wire_up(&mut self) {
        let n = self.parts.len();
        let mut seen = vec![false; n];
        let mut from = vec![usize::MAX; n];
        for b in (0..n).filter(|&i| self.parts[i].alive && self.parts[i].role == Role::Firing) {
            seen[b] = true;
            from[b] = b;
            let mut q = vec![b];
            while let Some(i) = q.pop() {
                if self.parts[i].role == Role::Charge { continue; }
                for j in self.joints.iter().filter(|j| j.alive && j.line == Line::Firing) {
                    let k = if j.a == i { j.b } else if j.b == i { j.a } else { continue };
                    if !seen[k] && self.parts[k].alive { seen[k] = true; from[k] = b; q.push(k); }
                }
            }
        }
        self.wired = seen;
        self.boxed = from;
    }
    /// How many charges would drop off their line if these seams were cut.
    pub fn orphans(&self, cut: &[usize]) -> usize {
        // a box that is cut off its post, or a run cut off its box, counts the same as a cut in the line
        let on = self.on_line();
        if on.is_empty() || !cut.iter().any(|&k| { let j = &self.joints[k]; j.alive && (j.line == Line::Firing || [j.a, j.b].iter().any(|&i| self.parts[i].role == Role::Firing)) }) { return 0; }
        let mut seen: Vec<usize> = (0..self.parts.len()).filter(|&b| self.parts[b].alive && self.parts[b].role == Role::Firing && !cut.iter().any(|&k| { let j = &self.joints[k]; j.line != Line::Firing && (j.a == b || j.b == b) })).collect();
        let mut at = 0;
        while at < seen.len() {
            let i = seen[at];
            at += 1;
            if self.parts[i].role == Role::Charge { continue; }
            for (k, j) in self.joints.iter().enumerate() {
                if !j.alive || j.line != Line::Firing || cut.contains(&k) { continue; }
                let n = if j.a == i { j.b } else if j.b == i { j.a } else { continue };
                if !seen.contains(&n) { seen.push(n); }
            }
        }
        on.iter().filter(|i| !seen.contains(i)).count()
    }
    /// A cut end of the firing line that can be joined up again: both sides still there and still on the ship.
    pub fn splice(&self, i: usize) -> Option<usize> {
        if self.loose(i) { return None; }
        self.joints.iter().position(|j| !j.alive && j.line == Line::Firing && (j.a == i || j.b == i) && [j.a, j.b].iter().all(|&p| self.parts[p].alive && self.parts[p].role != Role::Charge && self.parts[p].body == self.parts[i].body))
    }
    pub fn press_splice(&mut self, i: usize) {
        let Some(k) = self.splice(i) else { return };
        (self.joints[k].alive, self.joints[k].heat, self.joints[k].hot) = (true, 0.0, 0.0);
        self.nets();
        let at = self.jpos(k);
        self.emit("lead", at, 1.0);
        let n = self.on_line().len();
        self.say(format!("Line joined. {} on it.", count(n, "charge")), 3);
    }
    /// Said once when a cut takes charges off their line.
    pub fn line_cut(&mut self, k: usize) {
        if self.joints[k].line != Line::Firing || self.charge_ids().is_empty() { return; }
        self.joints[k].alive = true;
        self.wire_up();
        let n = self.orphans(&[k]);
        self.joints[k].alive = false;
        self.wire_up();
        if n > 0 && ![self.joints[k].a, self.joints[k].b].iter().any(|&i| self.parts[i].role == Role::Charge) { self.say(format!("Firing line cut. {} off it. Press E on a cut end to join it.", count(n, "charge")), 2); }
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
    /// Charges on a line, charges left, bolts about to fire that can see the player, and shots about to fire.
    pub fn charge_state(&self) -> (usize, usize, usize, usize) {
        let all = self.charge_ids();
        let on: Vec<usize> = all.iter().copied().filter(|&i| self.wired[i]).collect();
        let (mut sees, mut shots) = (0, 0);
        if self.horn > 0.0 { for i in self.on_box(self.horn_at) { if self.is_shot(i) { shots += 1; } else if self.exposed(i, self.eye) { sees += 1; } } }
        (on.len(), all.len(), sees, shots)
    }

    // ---- switches ----
    /// The box counts what is on its line, bolts and shots apart.
    pub fn box_use(&self, b: usize) -> Option<String> {
        if self.horn > 0.0 { return Some("Stop the horn".into()); }
        let on = self.on_box(b);
        let shots = on.iter().filter(|&&i| self.is_shot(i)).count();
        let n = count;
        match (on.len() - shots, shots) { (0, 0) => if self.charge_ids().is_empty() { None } else { Some("Nothing on this line".into()) }, (b, 0) => Some(format!("Fire the line: {}", n(b, "bolt"))), (0, s) => Some(format!("Fire the line: {}", n(s, "shot"))), (b, s) => Some(format!("Fire the line: {}, {}", n(b, "bolt"), n(s, "shot"))) }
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
            self.say(if on && !self.wired[i] { "Lead on, but the line is cut before it gets here." } else if on { "Lead on. It goes with the line now." } else if self.is_shot(i) { self.word(i, "Lead off. Press E again to draw the shot.", "Lead off. Press E again to draw the charge.") } else { "Lead off. It stays when the line is fired." }, if on && !self.wired[i] { 2 } else if on { 1 } else { 3 });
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
        if self.on_box(i).is_empty() {
            let off = self.charge_ids().into_iter().filter(|&k| !self.is_shot(k) && !self.parts[k].on).count();
            self.emit("deny", at, 1.0);
            self.say(if off > 0 { format!("Nothing on this line. {} with the lead off.", count(off, "bolt")) } else { "Nothing on this line.".into() }, 1);
            return;
        }
        (self.horn, self.horn_at) = (HORN, i);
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
        self.quiet = (self.quiet - DT).max(0.0);
        if self.horn > 0.0 {
            let was = self.horn;
            self.horn -= DT;
            let b = self.horn_at;
            if !self.parts[b].alive || self.loose(b) { self.horn = 0.0; self.say("The firing box came off. Nothing fired.", 1); return; }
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
                if self.parts[i].param[3] == 0.0 { self.say("Sparks beside a charge! It goes in 6 seconds. Get away from it.", 2); }
                self.parts[i].param[3] += DT / SPARKS;
                if self.time % 0.5 < DT { self.emit("cook", p, 0.6); }
                if self.parts[i].param[3] > 1.0 { self.say("Sparks from the cut cable set off a charge.", 2); self.set_off(i, false); continue; }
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
        let on = self.on_box(self.horn_at);
        let seen: Vec<usize> = on.iter().copied().filter(|&i| !self.is_shot(i) && self.exposed(i, self.eye)).collect();
        let left = self.charge_ids().len() - on.len();
        let roots: Vec<usize> = on.iter().filter(|&&i| !self.is_shot(i)).map(|&i| self.parts[i].param[2] as usize).collect();
        let shots = on.len() - roots.len();
        if shots > 0 { self.quiet = 2.0; }
        for &i in &on { self.set_off(i, true); }
        self.tear_plugs(&roots);
        if !seen.is_empty() && self.phase == Phase::Play {
            self.slip_each("Stood in sight of a bolt", 15, seen.len() as u32);
            self.hit((12.0 + 6.0 * seen.len() as f32).min(40.0), "Pieces of a release bolt tore the suit open. Get steel between you and the bolts before the horn stops.");
            self.say(format!("{} could see you, and so the pieces hit you.", count(seen.len(), "bolt")), 2);
        }
        if shots > 0 { self.say(format!("{} went off with the line. Pull their leads first.", count(shots, "survey shot")), 2); }
        if left == 0 { self.say(format!("{} gone. No charges left.", on.len()), 3); }
        else {
            let s = self.charge_ids().into_iter().filter(|&i| self.is_shot(i)).count();
            let b = left.saturating_sub(s);
            self.say(match (b, s) { (0, s) => format!("{} gone. Still on board: {} to draw.", on.len(), count(s, "shot")), (b, 0) => format!("{} gone. Still on board: {}.", on.len(), count(b, "bolt")), (b, s) => format!("{} gone. Still on board: {}, and {} to draw.", on.len(), count(b, "bolt"), count(s, "shot")) }, 1);
        }
    }
    /// `meant` is true when the box fired it.
    pub fn set_off(&mut self, i: usize, meant: bool) {
        if !self.parts[i].alive || self.parts[i].content <= 0.0 { return; }
        let (at, body, shot) = (self.ppos(i), self.parts[i].body, self.is_shot(i));
        self.parts[i].content = 0.0;
        if !meant { self.slip_each("Set off a charge", 20, 1); } else if shot { self.slip_each("Fired a survey shot in the yard", 20, 1); }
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
    fn slip_each(&mut self, name: &'static str, cost: u32, n: u32) {
        let now = self.time;
        match self.slips.iter_mut().find(|s| s.name == name) { Some(s) => { s.count += n; s.last = now; } None => self.slips.push(Slip { name, cost, count: n, last: now }) }
    }
    /// A piece let go by its bolts pulls its cables out of their plugs: a plug is not made to hold a leg or a tail.
    fn tear_plugs(&mut self, roots: &[usize]) {
        let Some(keel) = (0..self.parts.len()).find(|&i| self.parts[i].alive && self.parts[i].anchor && !self.loose(i)) else { return };
        let mut held = vec![false; self.parts.len()];
        let mut q = vec![keel];
        held[keel] = true;
        while let Some(i) = q.pop() { for j in self.joints.iter().filter(|j| j.alive && j.kind != Kind::Plug) { let k = if j.a == i { j.b } else if j.b == i { j.a } else { continue }; if !held[k] { held[k] = true; q.push(k); } } }
        let mut free = vec![false; self.parts.len()];
        for &r in roots {
            if held[r] || free[r] || !self.parts[r].alive || self.loose(r) { continue; }
            free[r] = true;
            let mut q = vec![r];
            while let Some(i) = q.pop() { for j in self.joints.iter().filter(|j| j.alive && j.kind != Kind::Plug) { let k = if j.a == i { j.b } else if j.b == i { j.a } else { continue }; if !free[k] { free[k] = true; q.push(k); } } }
        }
        let torn: Vec<usize> = (0..self.joints.len()).filter(|&k| { let j = &self.joints[k]; j.alive && j.kind == Kind::Plug && free[j.a] != free[j.b] }).collect();
        if torn.is_empty() { return; }
        let at = self.jpos(torn[0]);
        for &k in &torn { self.joints[k].alive = false; }
        self.emit("lead", at, 0.0);
        self.nets();
        self.rebuild(self.parts[keel].body, at);
    }
    /// A piece reached a bay with a charge still in it. Returns true if it went off there.
    pub fn live_load(&mut self, b: usize, bay: usize) -> bool {
        let who: Vec<usize> = self.charge_ids().into_iter().filter(|&i| self.parts[i].body == b && (self.seated(i) || !self.is_shot(i) || self.parts[i].bay as usize != bay)).collect();
        if who.is_empty() { return false; }
        self.slip_each("Sent a live charge into a bay", 30, who.len() as u32);
        self.say("There was still a charge in that piece. It went off in the rollers.", 2);
        let at = self.bodies[b].pos;
        for i in 0..self.parts.len() { if self.parts[i].alive && self.parts[i].body == b { self.lost += self.parts[i].value; self.drop_part(i); } }
        self.bodies[b].alive = false;
        self.blast(at, 5.0, 40.0, 4.0, false, "A charge went off in a bay beside you. Never send in a piece with a charge still in it.");
        true
    }
}
