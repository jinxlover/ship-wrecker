//! Liquid nitrogen in pipes. Sunlight boils it. With a way out that empties the pipe; with no way out it bursts it.
//!
//! Closed valves divide the pipes into sections. What a section does depends on three things: whether the sun is on
//! it, whether a tank feeds it, and whether gas can leave through a vent or an open end.
use crate::light::SUN;
use crate::math::*;
use crate::ships::*;
use crate::sim::*;
use crate::systems::KPA;

/// Pressure of a full pipe that is shut in and shaded, and the pressure that bursts it, in kPa.
pub const REST: f32 = 300.0;
pub const BURST: f32 = 2000.0;
/// kPa a second in a shut-in section, once 40% of it is lit.
const CLIMB: f32 = 68.0;
/// Metres of lit pipe one vent can keep up with, and kPa a second for each metre past that.
const VENT: f32 = 4.5;
const CROWD: f32 = 16.0;
/// Seconds for fully lit pipe to boil dry.
const BOIL: f32 = 10.0;
/// Share of a tank lost each second for each metre of lit pipe it feeds.
const FEED_LOSS: f32 = 0.004;
/// Seconds of full sun a tank's lagging soaks up before it starts to boil, and seconds to boil away after that.
const LAG: f32 = 90.0;
const TANK_BOIL: f32 = 150.0;
/// What is left of a tank's price when it is empty.
const SHELL: f32 = 0.25;

/// Pipes joined through open valves, and the ways gas can get out of them.
#[derive(Default, Clone, Debug)]
pub struct Section { pub pipes: Vec<usize>, pub tanks: Vec<usize>, pub vents: Vec<usize>, pub ends: Vec<usize> }
impl Section {
    pub fn shut_in(&self) -> bool { self.tanks.is_empty() && self.vents.is_empty() && self.ends.is_empty() }
}

impl Game {
    pub fn wet(&self, i: usize) -> bool { let p = &self.parts[i]; p.alive && p.role == Role::ColdLine && p.content > 0.0 }
    /// Length of a pipe in metres.
    fn run_len(&self, i: usize) -> f32 { self.parts[i].prims.iter().map(|q| q.half.z * 2.0).sum() }
    /// Everything a pipe is open to.
    pub fn section(&self, from: usize) -> Section {
        let mut s = Section::default();
        let (mut q, mut seen) = (vec![from], vec![from]);
        while let Some(i) = q.pop() {
            if self.parts[i].role == Role::ColdLine { s.pipes.push(i); }
            for (k, j) in self.joints.iter().enumerate() {
                if j.line != Line::Cold { continue; }
                let n = if j.a == i { j.b } else if j.b == i { j.a } else { continue };
                if !j.alive { s.ends.push(k); continue; }
                if seen.contains(&n) { continue; }
                let p = &self.parts[n];
                match p.role {
                    Role::ColdLine => {}
                    Role::ColdValve if p.on => {}
                    Role::ColdVent if p.on => { seen.push(n); s.vents.push(n); continue; }
                    Role::TankValve if p.on => {
                        seen.push(n);
                        // the tank has a check valve of its own, so taking its valve off does not empty it
                        if let Some(t) = self.tank_of(n) { if self.parts[t].content > 0.0 { s.tanks.push(t); } } else { s.ends.push(k); }
                        continue;
                    }
                    _ => continue,
                }
                seen.push(n);
                q.push(n);
            }
        }
        s
    }
    pub fn tank_of(&self, valve: usize) -> Option<usize> {
        self.joints.iter().filter(|j| j.alive).find_map(|j| { let n = if j.a == valve { j.b } else if j.b == valve { j.a } else { return None }; (self.parts[n].role == Role::ColdTank).then_some(n) })
    }
    /// True if nothing solid stands between a point and the sun. Uses the same pieces the laser hits; glass lets light through.
    pub fn sunlit(&self, o: V3, skip: usize) -> bool {
        !self.parts.iter().enumerate().any(|(i, p)| {
            if !p.alive || i == skip || p.mat == Mat::Glass { return false; }
            let b = &self.bodies[p.body];
            let pp = b.at(p.pos);
            let r = pp - o;
            let tc = r.dot(SUN).max(0.0);
            let off = r - SUN * tc;
            if off.dot(off) > p.radius * p.radius { return false; }
            let pq = b.rot.mul(p.rot);
            let (lo, ld) = (pq.inv(o - pp), pq.inv(SUN));
            p.prims.iter().any(|q| q.ray(q.rot.inv(lo - q.pos), q.rot.inv(ld)).is_some())
        })
    }
    /// How much of a pipe or tank the sun is on, from 0 to 1.
    pub fn sun_on(&self, i: usize) -> f32 {
        let (mut lit, mut all) = (0.0, 0.0);
        let mut test = |p: V3, w: f32| { all += w; if self.sunlit(p, i) { lit += w; } };
        if self.parts[i].role == Role::ColdTank {
            let (c, r) = (self.ppos(i), self.parts[i].half.x + 0.03);
            let side = SUN.cross(Y).norm();
            let up = side.cross(SUN);
            test(c + SUN * r, 1.0);
            for k in 0..8 { let a = k as f32 * std::f32::consts::FRAC_PI_4; test(c + (SUN * 0.6 + (side * a.cos() + up * a.sin()) * 0.8) * r, 1.0); }
        } else {
            for q in &self.parts[i].prims {
                let n = (q.half.z * 2.0 / 0.5).ceil().max(1.0) as usize;
                for k in 0..n {
                    let z = ((k as f32 + 0.5) / n as f32 * 2.0 - 1.0) * q.half.z;
                    test(self.world(i, q.pos + q.rot.rot(v(0.0, 0.0, z))) + SUN * (q.half.x + 0.02), q.half.z * 2.0 / n as f32);
                }
            }
        }
        if all > 0.0 { lit / all } else { 0.0 }
    }
    /// The highest pressure in any pipe that is climbing, for the display.
    pub fn cold_alarm(&self) -> f32 { if self.climbing.is_empty() { 0.0 } else { self.climbing.iter().filter(|&&i| self.wet(i)).map(|&i| self.parts[i].kpa).fold(0.0, f32::max) } }
    /// The pipe closest to bursting and how close it is, for its sound.
    pub fn simmer(&self) -> Option<(V3, f32)> { self.climbing.iter().copied().filter(|&i| self.wet(i)).max_by(|&a, &b| (self.parts[a].kpa * (0.1 + self.parts[a].sun)).total_cmp(&(self.parts[b].kpa * (0.1 + self.parts[b].sun)))).map(|i| (self.ppos(i), self.parts[i].kpa / BURST)) }
    /// Marks lost from a tank as its load boils away or runs out.
    fn drain_tank(&mut self, i: usize, share: f32) {
        let p = &mut self.parts[i];
        let was = p.content;
        p.content = (was - share).max(0.0);
        let full = p.value / (SHELL + (1.0 - SHELL) * was);
        let gone = full * (1.0 - SHELL) * (was - p.content);
        p.value -= gone;
        self.lost += gone;
    }
    fn warn_cold(&mut self, s: String, kind: u8) { if self.time > self.cold_said { self.cold_said = self.time + 6.0; self.say(s, kind); } }
    /// Liquid let loose at a point: a jet of gas that shoves, hurts by pressure, and fills a closed room.
    fn flash(&mut self, at: V3, kpa: f32, inside: Option<usize>) {
        self.emit("flash", at, (kpa / BURST).clamp(0.15, 1.0));
        let d = (self.eye - at).len();
        if d < 6.0 {
            let f = 1.0 - d / 6.0;
            let hard = ((kpa - REST) / (BURST - REST)).clamp(0.0, 1.0);
            self.hit((12.0 + 33.0 * hard) * (0.35 + 0.65 * f), "A cold pipe let go beside you and the suit failed. Dry the pipes in the sun, with a vent open, before you cut them.");
            self.vel += (self.eye - at).norm() * (2.0 + 6.0 * hard) * f;
        }
        if let Some(r) = inside {
            let p = self.rooms[r].p;
            self.rooms[r].p = (p + 0.6).min(p.max(2.0));
            let (n, k) = (self.rooms[r].name, self.rooms[r].p * KPA);
            self.say(format!("The {n} is filling with gas: {k:.0} kPa. Vent it."), 2);
        }
    }
    /// The room a spill at this pipe would fill, if it lies in one.
    fn spill_room(&self, i: usize) -> Option<usize> { if self.parts[i].param[1] > 0.5 && !self.loose(i) { self.room_at(self.ppos(i)) } else { None } }
    /// What the pipes on either side of a seam hold, taken just before it is cut.
    pub fn cold_before(&self, k: usize) -> Option<(f32, Option<usize>)> {
        let j = &self.joints[k];
        if j.line != Line::Cold { return None; }
        let i = [j.a, j.b].into_iter().filter(|&i| self.wet(i)).max_by(|&a, &b| self.parts[a].kpa.total_cmp(&self.parts[b].kpa))?;
        Some((self.parts[i].kpa, [j.a, j.b].into_iter().find_map(|i| self.spill_room(i))))
    }
    pub fn cold_cut(&mut self, at: V3, was: (f32, Option<usize>)) {
        self.slip("Cut a pipe with liquid in it", 15);
        self.flash(at, was.0, was.1);
        self.say("That pipe still held liquid. It flashed to gas. Dry a pipe before you cut it.", 2);
    }
    fn burst(&mut self, i: usize) {
        // it lets go where the sun is
        let q = self.parts[i].prims.iter().max_by(|a, b| a.half.z.total_cmp(&b.half.z)).copied().unwrap();
        let at = self.world(i, q.pos);
        let (body, room, name) = (self.parts[i].body, self.spill_room(i), self.parts[i].name.to_lowercase());
        self.slip("Burst a pipe", 20);
        self.lost += self.parts[i].value;
        self.drop_part(i);
        self.nets();
        self.rebuild(body, at);
        self.say(format!("The {name} burst. Liquid was shut in it with the sun on it."), 2);
        self.blast(at, 3.5, 0.0, 4.0, false, "");
        self.flash(at, BURST, room);
    }
    pub fn cold(&mut self) {
        self.climbing.clear();
        self.gas.clear();
        if !self.icy { return; }
        self.cold_tick = self.cold_tick.wrapping_add(1);
        let slot = self.cold_tick as usize % 15;
        for i in (0..self.parts.len()).filter(|i| i % 15 == slot) {
            if self.parts[i].alive && matches!(self.parts[i].role, Role::ColdLine | Role::ColdTank) { self.parts[i].sun = self.sun_on(i); }
        }
        let mut done = vec![false; self.parts.len()];
        for from in 0..self.parts.len() {
            if done[from] || !self.parts[from].alive || self.parts[from].role != Role::ColdLine { continue; }
            let s = self.section(from);
            for &i in &s.pipes { done[i] = true; }
            self.boil(&s);
        }
        for i in 0..self.parts.len() {
            if !self.parts[i].alive || self.parts[i].role != Role::ColdTank || self.parts[i].content <= 0.0 { continue; }
            // a tank keeps the heat its lagging has soaked up in `kpa`, from 0 to 1
            let sun = self.parts[i].sun;
            let soak = self.parts[i].kpa;
            self.parts[i].kpa = (soak + if sun > 0.05 { sun * DT / LAG } else { -DT / 60.0 }).clamp(0.0, 1.0);
            if self.parts[i].kpa >= 1.0 {
                if soak < 1.0 { let n = self.parts[i].param[0]; self.say(format!("Tank {n} is boiling away in the sun. Shade it or send it to the Vault."), 1); let p = self.ppos(i); self.emit("alarm", p, 0.7); }
                self.drain_tank(i, sun * DT / TANK_BOIL);
                if sun > 0.05 && !self.loose(i) { let at = self.world(i, Y * (self.parts[i].half.y + 0.3)); self.gas.push((at, Y, 0.3 + 0.5 * sun)); }
            }
        }
    }
    fn boil(&mut self, s: &Section) {
        let len: f32 = s.pipes.iter().map(|&i| self.run_len(i)).sum();
        let lit: f32 = s.pipes.iter().map(|&i| self.run_len(i) * self.parts[i].sun).sum();
        let mut content = s.pipes.iter().map(|&i| self.run_len(i) * self.parts[i].content).sum::<f32>() / len;
        let mut kpa = s.pipes.iter().filter(|&&i| self.wet(i)).map(|&i| self.parts[i].kpa).fold(0.0, f32::max);
        let was = content;
        let near = |g: &Game| s.pipes.iter().copied().max_by(|&a, &b| (g.run_len(a) * (0.1 + g.parts[a].sun)).total_cmp(&(g.run_len(b) * (0.1 + g.parts[b].sun)))).unwrap();
        let ease = |k: f32, to: f32, rate: f32| if k > to { (k - rate * DT).max(to) } else { (k + rate * DT).min(to) };
        let mut up = false;
        if !s.ends.is_empty() {
            for &t in &s.tanks { self.drain_tank(t, DT / 45.0); }
            if s.tanks.is_empty() { content = (content - 0.5 * DT).max(0.0); } else {
                content = 1.0;
                let at = self.jpos(s.ends[0]);
                let d = (at - self.ppos(near(self))).norm();
                self.gas.push((at, d, 1.0));
                let n = self.parts[s.tanks[0]].param[0];
                self.warn_cold(format!("Tank {n} is running out through an open pipe. Shut its valve."), 2);
            }
            kpa = ease(kpa, 0.0, 900.0);
        } else if !s.tanks.is_empty() {
            content = (content + 0.5 * DT).min(1.0);
            kpa = ease(kpa, REST, 400.0);
            if lit > 0.05 {
                for &t in &s.tanks { self.drain_tank(t, lit * FEED_LOSS * DT / s.tanks.len() as f32); }
                let n = self.parts[s.tanks[0]].param[0];
                self.warn_cold(format!("Tank {n} is boiling away through a sunlit pipe. Shut its valve."), 1);
            }
        } else if content > 0.0 && !s.vents.is_empty() {
            content -= lit / len / BOIL * DT;
            let over = lit - VENT * s.vents.len() as f32 * self.kit();
            if over > 0.0 { kpa += over * CROWD * DT; up = true; } else { kpa = ease(kpa, 120.0 + 60.0 * lit, 150.0); }
            if lit > 0.05 { for &v in &s.vents { let p = self.vent_mouth(v); for (at, d) in p { self.gas.push((at, d, (lit / VENT).clamp(0.2, 1.0))); } } }
        } else if content > 0.0 {
            if lit > 0.05 { kpa += CLIMB * (lit / len / 0.4).min(1.0) * DT; up = true; } else { kpa = ease(kpa, REST, 30.0); }
        }
        if content < 0.02 {
            content = 0.0;
            kpa = 0.0;
            if was > 0.0 && s.ends.is_empty() {
                let i = near(self);
                let n = if s.pipes.len() > 6 { "pipes are".to_string() } else { format!("{} is", self.parts[i].name.to_lowercase()) };
                let at = self.ppos(i);
                self.say(format!("The {n} dry. Safe to cut."), 3);
                self.emit("done", at, 1.0);
            }
        }
        for &i in &s.pipes { let p = &mut self.parts[i]; p.content = content; p.kpa = kpa; }
        if !up { return; }
        self.climbing.extend(&s.pipes);
        let i = near(self);
        let at = self.ppos(i);
        if s.shut_in() && kpa < REST + 200.0 { let n = self.parts[i].name.to_lowercase(); self.warn_cold(format!("Sun is on the {n} and it is shut in. Open a way out, or shade it."), 1); }
        if !s.shut_in() && kpa > 700.0 { self.warn_cold("Too much pipe in the sun for the vents. Open another, or shade some of it.".into(), 1); }
        let k = kpa / BURST;
        if k > 0.35 && self.time % (2.4 - 1.8 * k) < DT { self.emit("creak", at, k); }
        if k > 0.72 && self.time % 0.7 < DT { self.emit("alarm", at, k); }
        if kpa >= BURST { self.burst(i); }
    }
    /// Where gas from a vent valve leaves the ship: the top of the mast, or the engine nozzles, or the bare valve.
    fn vent_mouth(&self, i: usize) -> Vec<(V3, V3)> {
        let bow = self.parts[i].param[0] < 1.5;
        let joined = self.joints.iter().any(|j| j.alive && j.line == Line::Cold && (j.a == i || j.b == i) && self.parts[if j.a == i { j.b } else { j.a }].role == Role::Plain);
        if joined && bow { if let Some(m) = (0..self.parts.len()).find(|&k| self.parts[k].alive && self.parts[k].name == "Vent mast" && !self.loose(k)) { let q = self.parts[m].prims.last().unwrap(); return vec![(self.world(m, q.pos + v(0.0, q.half.z, 0.0)), Y)]; } }
        if joined && !bow { let b: Vec<(V3, V3)> = (0..self.parts.len()).filter(|&k| self.parts[k].alive && self.parts[k].name == "Engine bell" && !self.loose(k)).map(|k| (self.world(k, v(0.0, 0.0, self.parts[k].half.z)), Z)).collect(); if !b.is_empty() { return b; } }
        vec![(self.ppos(i), (self.eye - self.ppos(i)).norm())]
    }
    /// A line of words for a cold part under the crosshair.
    pub fn cold_note(&self, i: usize) -> Option<String> {
        let p = &self.parts[i];
        let pc = |x: f32| (x * 100.0).ceil() as u32;
        Some(match p.role {
            Role::ColdTank => if p.content <= 0.0 { "Empty".into() } else if p.kpa >= 1.0 && p.sun > 0.05 { format!("{}% full, boiling away in the sun", pc(p.content)) } else { format!("{}% full", pc(p.content)) },
            Role::ColdLine if p.content <= 0.0 => "Dry, safe to cut".into(),
            Role::ColdLine => {
                let s = self.section(i);
                let lit = s.pipes.iter().any(|&k| self.parts[k].sun > 0.02);
                if !s.ends.is_empty() { "Emptying through the cut".into() }
                else if !s.tanks.is_empty() { format!("Full, fed by tank {}", self.parts[s.tanks[0]].param[0]) }
                else if !s.vents.is_empty() { if lit { format!("Boiling off, {}% left, {:.0} kPa", pc(p.content), p.kpa) } else { "Full, vent open, in the shade".into() } }
                else if lit { format!("Shut in, in the sun, {:.0} kPa", p.kpa) }
                else { format!("Shut in, in the shade, {:.0} kPa", p.kpa) }
            }
            _ => return None,
        })
    }
    /// What E would do to a cold valve.
    pub fn cold_use(&self, i: usize) -> Option<String> {
        let p = &self.parts[i];
        if self.loose(i) { return None; }
        let n = p.param[0] as u32;
        let verb = if p.on { "Shut" } else { "Open" };
        Some(match (p.role, n) {
            (Role::TankValve, _) => format!("{verb} tank valve {n}"),
            (Role::ColdVent, 1) => format!("{verb} the bow vent"),
            (Role::ColdVent, _) => format!("{verb} the stern vent, through the engines"),
            (Role::ColdValve, 1) => format!("{verb} the valve between the front and middle lines"),
            (Role::ColdValve, 2) => format!("{verb} the valve between the middle and aft lines"),
            (Role::ColdValve, _) => format!("{verb} the valve between the front and loading lines"),
            _ => return None,
        })
    }
    pub fn cold_press(&mut self, i: usize) {
        let on = !self.parts[i].on;
        self.parts[i].on = on;
        self.dirty.push(i);
        let at = self.ppos(i);
        self.emit("valve", at, 1.0);
        let n = self.parts[i].param[0] as u32;
        // look at the pipes on either side, now that the valve has moved
        let side: Vec<Section> = self.joints.iter().filter(|j| j.alive && j.line == Line::Cold && (j.a == i || j.b == i)).map(|j| if j.a == i { j.b } else { j.a }).filter(|&k| self.wet(k)).map(|k| self.section(k)).collect();
        let shut = side.iter().any(|s| s.shut_in());
        let fed = side.iter().any(|s| !s.tanks.is_empty() && !s.vents.is_empty());
        let (t, k) = match (self.parts[i].role, on) {
            (Role::TankValve, false) => (if shut { format!("Tank {n} is shut. Its pipe is shut in and needs a way out.") } else { format!("Tank {n} is shut.") }, if shut { 1 } else { 3 }),
            (Role::TankValve, true) => (format!("Tank {n} is open to the pipes."), 1),
            (_, true) if fed => ("Open, but a tank still feeds this pipe. It will not dry.".into(), 1),
            (Role::ColdVent, true) => ("Vent open. Sunlight will dry the pipes it serves.".into(), 3),
            (_, true) => (if shut { "Open. Both pipes are still shut in.".into() } else { "Open. The two lines are joined.".to_string() }, if shut { 1 } else { 3 }),
            (_, false) => (if shut { "Shut. A pipe with liquid in it now has no way out.".into() } else { "Shut.".to_string() }, if shut { 1 } else { 0 }),
        };
        self.say(t, k);
    }
}
