//! Molten metal: vessels that hold it, streams that carry it and castings that set.
//!
//! Two rules. Metal leaves by the hole you cut, straight out from it. Off the heat, metal sets from the outside in,
//! and thick pieces take longest. The second is Chvorinov's rule: a constant times (volume / surface) squared.
use crate::math::*;
use crate::ships::*;
use crate::sim::*;

/// What one tap lets out before the hole freezes shut.
pub const TAP: f32 = 25.0;
/// Units a second through a shot hole, and through an open seam.
const FLOW: [f32; 2] = [4.2, 16.0];
/// How fast the front of a stream travels, and how far it is worth following.
const SPEED: f32 = 7.0;
pub const REACH: f32 = 14.0;
/// Seconds for metal one metre thick by volume over surface, squared. Set so that a full furnace takes four and a half minutes.
const CHVORINOV: f32 = 12000.0;
/// Seconds of heat that melt a nearly frozen vessel all the way back.
const REMELT: f32 = 25.0;
/// Share of the metal's worth lost when it freezes to the lining.
const FROZEN: f32 = 0.8;

/// Seconds to set, from the volume and surface of the metal.
pub fn set_time(volume: f32, surface: f32) -> f32 { CHVORINOV * (volume / surface).powi(2) }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hold { Vessel, Mould }
/// Metal somewhere on the ship. For a mould, `part` is the mould and `pig` the casting that forms in it.
#[derive(Clone, Debug)]
pub struct Melt {
    pub kind: Hold, pub part: usize, pub pig: usize,
    pub amount: f32, pub cap: f32,
    /// From 0, all liquid, to 1, solid.
    pub set: f32, pub time: f32,
    /// Windings that keep this vessel hot.
    pub heat: Vec<usize>,
    /// Which way a mould opens, in its own frame, and the full depth of its casting.
    pub face: V3, pub deep: f32,
    /// Marks for each unit of metal.
    pub worth: f32,
    /// A mould's lining takes one pour.
    pub spent: bool,
    /// The player has been told that this mould came away empty.
    told: bool,
}
impl Melt {
    pub fn vessel(part: usize, amount: f32, volume: f32, surface: f32, heat: Vec<usize>) -> Melt { Melt { kind: Hold::Vessel, part, pig: usize::MAX, amount, cap: amount, set: 0.0, time: set_time(volume, surface), heat, face: ZERO, deep: 0.0, worth: 0.0, spent: false, told: false } }
    pub fn mould(part: usize, pig: usize, size: V3) -> Melt { let (v, s) = (size.x * size.y * size.z, 2.0 * (size.x * size.y + size.y * size.z + size.z * size.x)); Melt { kind: Hold::Mould, pig, amount: 0.0, cap: TAP, face: Z, deep: size.z, ..Melt::vessel(part, 0.0, v, s, vec![]) } }
    /// The part the metal is in.
    pub fn body(&self) -> usize { if self.kind == Hold::Vessel { self.part } else { self.pig } }
    /// A mould still takes metal while the first pour is fresh.
    pub fn open(&self) -> bool { !self.spent || self.set < 0.3 }
    /// Units that would run out of a hole. A vessel pours until it is frozen; a casting only from the middle.
    pub fn liquid(&self) -> f32 { if self.set >= 1.0 { 0.0 } else if self.kind == Hold::Vessel { self.amount } else { self.amount * (1.0 - self.set) } }
}
/// Metal running out of a hole. The hole is in the part's own frame.
#[derive(Clone, Copy, Debug)]
pub struct Stream { pub melt: usize, pub at: V3, pub dir: V3, pub left: f32, pub flood: bool, pub t: f32, pub len: f32, pub id: u32, hurt: bool, pub drip: f32, said: bool }
/// Where metal leaving a hole would land.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lands { Mould(usize), Filling(usize), Spent(usize), Part(usize), Player, Space }

impl Game {
    pub fn melt_in(&self, i: usize) -> Option<usize> { self.melts.iter().position(|m| m.body() == i && m.amount > 0.0) }
    /// Units of liquid metal in a part.
    pub fn liquid(&self, i: usize) -> f32 { if !self.parts[i].alive { return 0.0; } self.melt_in(i).map_or(0.0, |k| self.melts[k].liquid()) }
    /// A casting that has not been poured yet.
    pub fn unborn(&self, i: usize) -> bool { !self.parts[i].alive && self.melts.iter().any(|m| m.kind == Hold::Mould && m.pig == i && !m.spent) }
    /// Taps a vessel still holds, less what is already on its way out.
    pub fn taps(&self, k: usize) -> f32 { ((self.melts[k].amount - self.streams.iter().filter(|s| s.melt == k).map(|s| s.left).sum::<f32>()) / TAP - 0.05).ceil().max(0.0) }
    /// Is this vessel's winding still on it and live?
    pub fn heated(&self, k: usize) -> bool { let m = &self.melts[k]; !self.loose(m.part) && m.heat.iter().any(|&h| self.parts[h].alive && !self.loose(h) && (self.powered(h) || self.flame(h))) }
    /// True if cutting this seam would open a hole into liquid metal.
    pub fn wet_seam(&self, k: usize) -> bool { let j = &self.joints[k]; self.liquid(j.a) > 0.3 || self.liquid(j.b) > 0.3 }

    /// Follow a jet from a hole, ignoring the part it leaves.
    fn follow(&self, from: usize, o: V3, d: V3) -> (f32, Option<usize>) {
        let mut best = (REACH, None);
        for (i, p) in self.parts.iter().enumerate() {
            if !p.alive || i == from { continue; }
            let (pp, pq) = self.pose(i);
            let r = pp - o;
            let tc = r.dot(d).max(0.0);
            if (r - d * tc).dot(r - d * tc) > p.radius * p.radius || tc - p.radius > best.0 { continue; }
            let (lo, ld) = (pq.inv(o - pp), pq.inv(d));
            for q in &p.prims { if let Some((t, _)) = q.ray(q.rot.inv(lo - q.pos), q.rot.inv(ld)) { if t < best.0 { best = (t, Some(i)); } } }
        }
        best
    }
    /// How close the player is to a jet of this length.
    fn beside(&self, o: V3, d: V3, len: f32) -> bool { let r = self.eye - o; let t = r.dot(d).clamp(0.0, len); (r - d * t).len() < 0.6 }
    /// Where metal would go from a hole at `p` facing `n`, and how far that is.
    pub fn lands(&self, from: usize, p: V3, n: V3) -> (Lands, f32) {
        let (t, hit) = self.follow(from, p + n * 0.03, n);
        if self.beside(p, n, t) { return (Lands::Player, t); }
        let Some(i) = hit else { return (Lands::Space, t) };
        match self.melts.iter().find(|m| m.kind == Hold::Mould && (m.part == i || m.pig == i)) {
            Some(m) if self.steady(m.part) && self.pose(m.part).1.rot(m.face).dot(n) < -0.85 => (if self.pouring(m.part) { Lands::Filling(m.part) } else if !m.open() || m.cap - m.amount < 1.0 { Lands::Spent(m.part) } else { Lands::Mould(m.part) }, t),
            _ => (Lands::Part(i), t),
        }
    }
    /// Is a stream already on its way into this mould?
    fn pouring(&self, mould: usize) -> bool { self.streams.iter().any(|s| { let (o, d) = self.jet(s); matches!(self.follow(self.melts[s.melt].body(), o + d * 0.03, d).1, Some(i) if self.melts.iter().any(|m| m.part == mould && (i == m.part || i == m.pig))) }) }
    /// What the line under the crosshair says about a full vessel.
    pub fn outlook(&self, i: usize, p: V3, n: V3) -> (String, bool) {
        let name = |i: usize| self.parts[i].name.to_lowercase();
        match self.lands(i, p, n).0 {
            Lands::Mould(k) => (format!("Runs into the {}", name(k)), true),
            Lands::Filling(k) => (format!("Already filling the {}", name(k)), false),
            Lands::Spent(k) => (if self.burns() { format!("That {} is full", name(k)) } else { format!("Will hit a used {}", name(k)) }, false),
            Lands::Part(k) => (self.fuel_ahead(k).unwrap_or_else(|| format!("Will hit the {}", name(k))), false),
            Lands::Player => ("Will hit you. Move aside".into(), false),
            Lands::Space => ("Will spill into open space".into(), false),
        }
    }
    pub fn jet(&self, s: &Stream) -> (V3, V3) { let i = self.melts[s.melt].body(); (self.world(i, s.at), self.pose(i).1.rot(s.dir)) }

    /// A shot into a vessel: a small hole that freezes shut after one tap. True if there was metal to let out.
    pub fn tap(&mut self, i: usize, p: V3, n: V3) -> bool {
        let Some(k) = self.melt_in(i) else { return false };
        if self.melts[k].kind != Hold::Vessel || self.melts[k].liquid() <= 0.0 { return false; }
        // what is already on its way out is spoken for
        let spare = self.melts[k].amount - self.streams.iter().filter(|s| s.melt == k).map(|s| s.left).sum::<f32>();
        if spare < 0.5 { return true; }
        let (at, dir) = (self.local(i, p), self.pose(i).1.inv(n));
        self.streams.push(Stream { melt: k, at, dir, left: spare.min(TAP), flood: false, t: 0.0, len: 0.0, id: (self.time / DT) as u32, hurt: false, drip: 0.0, said: false });
        // the hole stays: open while it runs, a plug of dark copper after
        self.parts[i].holes.push([at, dir]);
        self.dirty.push(i);
        self.emit("pierce", p, 1.0);
        true
    }
    /// A seam cut on something still liquid is a big hole, and it does not freeze shut.
    pub fn flood(&mut self, k: usize, at: V3) {
        for i in [self.joints[k].a, self.joints[k].b] {
            if self.liquid(i) < 0.3 { continue; }
            let m = self.melt_in(i).unwrap();
            if self.streams.iter().any(|s| s.melt == m && s.flood) { continue; }
            let out = self.jrot(k).rot(Y);
            self.streams.retain(|s| s.melt != m);
            let s = Stream { melt: m, at: self.local(i, at), dir: self.pose(i).1.inv(out), left: self.melts[m].liquid(), flood: true, t: 0.0, len: 0.0, id: (self.time / DT) as u32, hurt: false, drip: 0.0, said: true };
            self.streams.push(s);
            self.emit("pierce", at, 2.0);
            // it bursts out all round the seam, not only straight ahead
            if (self.eye - at).len() < 5.0 {
                self.hit(8.0 + 0.2 * self.melts[m].liquid(), "Molten metal burst from a seam you cut. Drain a vessel first, and leave a casting to set.");
                self.emit("sizzle", at, 1.0);
            }
            if self.melts[m].kind == Hold::Vessel {
                self.slip(match self.parts[i].name { "Furnace" => "Cut a full furnace loose", "Hot top" => "Cut a full hot top loose", _ => "Cut a full pot loose" }, 20);
                self.say(format!("The {} was still full. Shoot its side to drain it before you cut a seam.", self.parts[i].name.to_lowercase()), 2);
            } else {
                self.slip("Cut a casting before it set", 15);
                self.say("That casting was still liquid inside. Leave it until no cracks glow.", 2);
            }
        }
    }
    /// Wasted metal is charged by the tap, not by how often or how fast it was wasted.
    fn waste(&mut self, name: &'static str, cost: u32, units: f32) {
        let k = self.waste.iter().position(|w| w.0 == name).unwrap_or_else(|| { self.waste.push((name, 0.0)); self.waste.len() - 1 });
        self.waste[k].1 += units;
        let n = (self.waste[k].1 / TAP - 0.02).ceil().max(1.0) as u32;
        match self.slips.iter_mut().find(|s| s.name == name) { Some(s) => s.count = n, None => self.slips.push(Slip { name, cost, count: n, last: self.time }) }
    }
    /// A bay takes solid pieces only. Anything still liquid runs out on its floor and is not paid for.
    pub fn sell_liquid(&mut self, body: usize) {
        for k in 0..self.melts.len() {
            let i = self.melts[k].body();
            if !self.parts[i].alive || self.parts[i].body != body || self.liquid(i) < 0.3 { continue; }
            let (units, amount) = (self.liquid(i), self.melts[k].amount);
            let l = if self.melts[k].kind == Hold::Vessel { self.melts[k].worth * amount } else { self.parts[i].value * units / amount };
            self.parts[i].value -= l;
            self.lost += l;
            self.melts[k].amount = 0.0;
            self.waste("Sent liquid metal to a bay", 15, units);
            self.say(format!("The {} was still liquid inside. The bay pays for solid metal only.", self.parts[i].name.to_lowercase()), 2);
        }
    }
    /// The metal reaches an empty mould and a casting starts to form.
    fn fill(&mut self, k: usize, units: f32, worth: f32) {
        let (mould, pig, first) = (self.melts[k].part, self.melts[k].pig, !self.melts[k].spent);
        if first {
            // the casting joins the mould wherever that is by now
            let (mp, mq, body) = (self.parts[mould].pos, self.parts[mould].rot, self.parts[mould].body);
            let p = &mut self.parts[pig];
            p.alive = true; p.body = body; p.pos = mp; p.rot = mq;
            for j in &mut self.joints {
                if j.a != pig && j.b != pig { continue; }
                j.alive = true;
                let (_, l, q) = j.on[(j.a != pig) as usize];
                j.pos = mp + mq.rot(l);
                j.rot = mq.mul(q);
            }
            self.melts[k].spent = true;
            self.changed += 1;
        }
        let was = self.melts[k].amount / TAP;
        let m = &mut self.melts[k];
        // fresh metal warms what is already there
        m.set *= m.amount / (m.amount + units);
        m.amount += units;
        let now = (m.amount / TAP).min(1.0);
        let deep = m.deep;
        self.parts[pig].value += worth;
        // it rises from the back of the mould, a tenth at a time
        if first || (now * 10.0).floor() > (was * 10.0).floor() {
            let f = ((now * 10.0).floor() / 10.0).clamp(0.1, 1.0);
            let p = &mut self.parts[pig];
            p.prims[0].half.z = deep * 0.5 * f;
            p.prims[0].pos.z = -deep * 0.5 * (1.0 - f);
            p.half = p.prims[0].pos.abs() + p.prims[0].bound();
            p.radius = p.prims[0].pos.len() + p.prims[0].radius();
            p.param[0] = f;
            self.dirty.push(pig);
        }
    }
    fn spill(&mut self, s: &mut Stream, units: f32, worth: f32, at: V3, hit: Option<usize>) {
        s.drip += units;
        if self.dripping(s) { if let Some(i) = hit { self.scald(i, at); } return; }
        self.lost += worth;
        // a casting that bleeds has been charged for already
        if self.melts[s.melt].kind == Hold::Vessel { self.waste("Spilled metal", 15, units); }
        if let Some(i) = hit {
            self.scald(i, at);
            // whatever stands in a stream is spoilt a little at a time, 15 percent for a whole tap
            let l = self.parts[i].value * 0.15 * units / TAP;
            self.parts[i].value -= l; self.lost += l;
            self.parts[i].glow = 1.0;
            // an uneven patter, and no two streams in step
            let n = (s.t * 8.0) as u32;
            if n != ((s.t - DT) * 8.0) as u32 && n.wrapping_add(s.id).wrapping_mul(0x9E37_79B1) >> 16 & 7 < 3 { self.emit("spatter", at, 1.0); }
        }
    }
    pub fn metal(&mut self) {
        for k in 0..self.streams.len() {
            let mut s = self.streams[k];
            let i = self.melts[s.melt].body();
            if !self.parts[i].alive || self.melts[s.melt].set >= 1.0 || self.melts[s.melt].amount <= 0.0 { self.streams[k].left = 0.0; continue; }
            let (o, d) = self.jet(&s);
            s.t += DT;
            let (far, hit) = self.follow(i, o + d * 0.03, d);
            s.len = (s.t * SPEED).min(far + 0.03);
            let units = (FLOW[s.flood as usize] * DT).min(s.left).min(self.melts[s.melt].amount);
            s.left -= units;
            let m = &mut self.melts[s.melt];
            // a casting is worth what it weighs; a vessel's metal has its own price
            let worth = if m.kind == Hold::Vessel { m.worth * units } else { self.parts[i].value * units / m.amount.max(0.01) };
            m.amount -= units;
            self.parts[i].value -= worth;
            if s.left <= 0.0 && m.kind != Hold::Vessel { m.set = 1.0; }
            if self.beside(o, d, s.len) {
                self.slip("Stood in the metal", 10);
                if !s.hurt { s.hurt = true; self.say("Molten metal hit you. It comes straight out of the hole, so stand to one side.", 2); self.emit("sizzle", o + d, 1.0); }
                self.hit_soft(24.0 * DT, "Molten metal burned through your suit. Stand to one side of the hole, not in front of it.");
                self.vel += d * (7.0 * DT);
            }
            let end = o + d * s.len;
            let mould = hit.and_then(|h| self.melts.iter().position(|m| m.kind == Hold::Mould && (m.part == h || m.pig == h) && self.steady(m.part) && self.pose(m.part).1.rot(m.face).dot(d) < -0.85));
            match mould {
                // a mould takes one pour, for as long as that pour lasts
                Some(q) if self.melts[q].amount + units <= self.melts[q].cap + 0.01 && self.melts[q].open() => self.fill(q, units, worth),
                _ => {
                    if !s.said && self.melts[s.melt].kind == Hold::Vessel { s.said = true; self.say("Metal spilled and lost. Aim the hole at an empty mould.", 2); }
                    self.spill(&mut s, units, worth, end, hit)
                }
            }
            self.streams[k] = s;
            if s.left <= 0.0 && !s.flood { self.emit("plug", o, 1.0); }
        }
        self.streams.retain(|s| s.left > 0.0);
        // a vessel that floats free takes its metal with it, and has no heat any more
        for k in 0..self.melts.len() {
            let i = self.melts[k].part;
            if self.melts[k].kind != Hold::Vessel || self.melts[k].spent || self.liquid(i.min(self.parts.len() - 1)) < 0.5 || !self.loose(i) { continue; }
            self.melts[k].spent = true;
            if self.burns() { self.slip("Cut a full furnace loose", 20); }
            let who = if self.parts[i].label.is_empty() { format!("The {}", self.parts[i].name.to_lowercase()) } else { self.title(i) };
            self.say(format!("{who} is loose and still full. It has no heat now. Drain it before it sets."), 2);
        }
        // a mould cut away before it was used, while there is still metal to put in it
        if self.melts.iter().any(|m| m.kind == Hold::Vessel && self.liquid(m.part) > 0.5) {
            let gone: Vec<usize> = (0..self.melts.len()).filter(|&k| { let m = &self.melts[k]; m.kind == Hold::Mould && !m.spent && !m.told && self.parts[m.part].alive && self.loose(m.part) }).collect();
            if let Some(&k) = gone.first() { self.say(format!("That {} was still empty. Keep the rest up until the metal is out.", self.parts[self.melts[k].part].name.to_lowercase()), 2); }
            for k in gone { self.melts[k].told = true; }
        }
        for k in 0..self.melts.len() {
            // the last skin of metal on the lining does not count
            if self.melts[k].kind == Hold::Vessel && self.melts[k].amount < 0.5 { self.melts[k].amount = 0.0; }
            if self.melts[k].amount <= 0.0 || self.melts[k].set >= 1.0 { continue; }
            let hot = self.melts[k].kind == Hold::Vessel && self.heated(k);
            let m = &mut self.melts[k];
            m.set = if hot { (m.set - DT / REMELT).max(0.0) } else { m.set + DT / m.time };
            if m.set < 1.0 { continue; }
            m.set = 1.0;
            let (kind, i, l) = (m.kind, m.body(), m.worth * m.amount * FROZEN);
            if !self.parts[i].alive { continue; }
            let at = self.ppos(i);
            self.emit("set", at, 1.0);
            if kind == Hold::Vessel {
                self.parts[i].value -= l;
                self.lost += l;
                let units = self.melts[k].amount;
                self.waste("Let metal freeze in a furnace", 10, units);
                let who = if self.parts[i].label.is_empty() { format!("The {}", self.parts[i].name.to_lowercase()) } else { self.title(i) };
                self.say(format!("{who} froze solid. It is safe to cut, but most of the metal is ruined."), 2);
            }
        }
    }
    /// Damage a little at a time, without a jolt for each step.
    fn hit_soft(&mut self, dmg: f32, why: &'static str) { self.suit -= dmg * self.armour(); self.hurt = self.hurt.max(0.7); self.why = why; }
}
