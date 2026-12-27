//! What makes a ship dangerous: air in rooms, fuel in lines, power in cables and the ember.
use crate::math::*;
use crate::ships::*;
use crate::sim::*;

/// A hole in a room. `to` is the room on the other side, or NOROOM for space.
#[derive(Clone, Copy, Debug)]
pub struct Leak { pub room: u8, pub to: u8, pub pos: V3, pub area: f32 }
/// Fuel burning along a line, or cooking a tank. `a` and `b` are the ends of its path in the part's frame.
#[derive(Clone, Copy, Debug)]
pub struct Fire { pub part: usize, pub a: V3, pub b: V3, pub t: f32, pub dur: f32 }
/// A cut cable end that arcs for as long as it has power.
#[derive(Clone, Copy, Debug)]
pub struct Arc { pub part: usize, pub at: V3 }
/// What was live just before a seam was cut.
pub struct Before { powered: bool, coil: f32, fuel: Vec<usize> }

/// How fast air leaves through a hole of one square metre, in cubic metres a second.
const FLOW: f32 = 57.0;
const SEAM_HOLE: f32 = 0.05;
/// Seconds for a full coil to drain once its supply is off.
pub const DRAIN: f32 = 14.0;
pub const KPA: f32 = 101.0;

/// "the plant room", but "cell 2".
fn the(room: &str) -> String { if numbered(room) { room.into() } else { format!("the {room}") } }
fn numbered(room: &str) -> bool { room.ends_with(|c: char| c.is_ascii_digit()) }

impl Game {
    /// Work out which parts have power and which have fuel behind them.
    pub fn nets(&mut self) {
        let n = self.parts.len();
        self.live = vec![false; n];
        self.fed = vec![false; n];
        for (line, src, gate) in [(Line::Power, Role::Source, Role::Breaker), (Line::Fuel, Role::Tank, Role::FuelValve)] {
            let mut q: Vec<usize> = (0..n).filter(|&i| self.parts[i].alive && self.parts[i].role == src && (line == Line::Power || self.parts[i].content > 0.0)).collect();
            let mut seen = vec![false; n];
            for &i in &q { seen[i] = true; }
            while let Some(i) = q.pop() {
                if self.parts[i].role == gate && !self.parts[i].on { continue; }
                for j in self.joints.iter().filter(|j| j.alive && j.line == line) {
                    let k = if j.a == i { j.b } else if j.b == i { j.a } else { continue };
                    if !seen[k] && self.parts[k].alive { seen[k] = true; q.push(k); }
                }
            }
            if line == Line::Power { self.live = seen; } else { self.fed = seen; }
        }
    }
    fn links(&self, i: usize, line: Line) -> Vec<(usize, usize)> {
        (0..self.joints.len()).filter(|&k| self.joints[k].alive && self.joints[k].line == line).filter_map(|k| {
            let j = &self.joints[k];
            if j.a == i { Some((k, j.b)) } else if j.b == i { Some((k, j.a)) } else { None }
        }).collect()
    }
    /// True if a beam on this part would set fuel alight.
    pub fn volatile(&self, i: usize) -> bool {
        let p = &self.parts[i];
        match p.role {
            Role::FuelLine => p.content > 0.05,
            Role::Tank => p.content > 0.0 && self.links(i, Line::Fuel).iter().any(|&(_, k)| self.parts[k].role != Role::FuelValve || self.parts[k].on),
            _ => false,
        }
    }
    /// Charge held in a coil, from 0 to 1. Opening the breaker stops the supply; the coil then drains by itself.
    pub fn charge(&self, i: usize) -> f32 { let p = &self.parts[i]; if p.alive && p.role == Role::Coil { p.content } else { 0.0 } }
    pub fn powered(&self, i: usize) -> bool { self.live.get(i).copied().unwrap_or(false) && (self.parts[i].role != Role::Breaker || self.parts[i].on) }
    /// Air pressure around the player, from 0 to 1.
    pub fn atmos(&self) -> f32 { self.room_at(self.eye).map_or(0.0, |r| self.rooms[r].p) }
    pub fn room_at(&self, p: V3) -> Option<usize> { if !self.bodies[0].alive { return None; } self.rooms.iter().position(|r| r.has(p)) }
    pub fn seals(p: &Part) -> bool { p.rooms[0] != NOROOM && p.role != Role::AirValve }

    // ---- what cutting sets off ----
    pub fn cut_state(&self, k: usize) -> Before {
        let j = &self.joints[k];
        let coil = [j.a, j.b].iter().map(|&i| self.charge(i)).fold(0.0, f32::max);
        let line = j.line == Line::Power && self.powered(j.a) && self.powered(j.b);
        Before {
            powered: line, coil: if coil > 0.05 { coil } else { 0.0 },
            fuel: if j.line == Line::Fuel { [j.a, j.b].into_iter().filter(|&i| self.volatile(i) || (self.parts[i].role == Role::FuelValve && self.parts[i].on && self.fed[i])).collect() } else { vec![] },
        }
    }
    pub fn seam_cut(&mut self, k: usize, at: V3, was: Before) {
        let (a, b, line, kind) = (self.joints[k].a, self.joints[k].b, self.joints[k].line, self.joints[k].kind);
        if was.coil > 0.0 && !was.powered {
            // the breaker may be open, but the coil has not emptied yet
            self.slip("Cut a charged coil", 20);
            self.emit("zap", at, was.coil);
            if (self.eye - at).len() < 7.0 && self.shocked <= 0.0 { self.shocked = 0.4; self.hit(8.0 + 18.0 * was.coil, "A charged coil shocked you and the suit failed. Open the breaker and wait for the coils to drain."); }
            self.say("That coil still held charge. Open the breaker, then wait for it to drain.", 2);
        }
        if was.powered {
            self.slip("Cut live power", 20);
            self.emit("zap", at, 1.0);
            if (self.eye - at).len() < 7.0 {
                // one shot can part several live seams, but it is one shock
                if self.shocked <= 0.0 { self.shocked = 0.4; self.hit(26.0, "A live cable shocked you and the suit failed. Open the breaker before you cut power."); }
                self.say("Shock! That run was still live. Open the breaker first.", 2);
            } else { self.say("That run was live. The cut end is arcing.", 2); }
            if line == Line::Power { for i in [a, b] { if self.parts[i].alive && self.powered(i) { let l = self.local(i, at); self.arcs.push(Arc { part: i, at: l }); } } }
        }
        if !was.fuel.is_empty() {
            self.slip("Cut a full fuel line", 20);
            self.say("Fuel alight! It is burning towards the tank. Shut a valve in its path or cut the line ahead of it.", 2);
            self.emit("ignite", at, 1.0);
            for i in was.fuel { self.ignite(i, at); }
        }
        let ember = [a, b].into_iter().find(|&i| self.parts[i].role == Role::Ember);
        if let Some(e) = ember {
            if kind == Kind::Latch && self.feed_open() {
                self.slip("Cut a latch with the ember feed open", 15);
                self.core = (self.core + 0.22).min(0.9);
                self.hit(12.0, "The ember surged while its feed was open and the suit failed. Shut the feed first.");
                self.say("The feed is still open and the ember surged. Shut the feed, then cool it again.", 2);
                self.emit("surge", at, 1.0);
            }
            if !self.latched(e) { self.free_ember(); }
        }
        // a cut seal lets air out slowly at first
        if self.joints[k].seal {
            if let Some(r) = self.behind(a, b).filter(|&r| self.rooms[r as usize].p > 0.04) {
                if !self.leaks.iter().any(|l| l.room == r) {
                    self.say(format!("Air is leaking from {}. Let it empty before you free the panel.", the(self.rooms[r as usize].name)), 1);
                }
                self.leaks.push(Leak { room: r, to: NOROOM, pos: at, area: SEAM_HOLE });
                self.emit("leak", at, self.rooms[r as usize].p);
            }
        }
    }
    /// The room a clamp between two parts holds shut: the one both of them wall in, or the fullest one if they share none.
    pub fn behind(&self, a: usize, b: usize) -> Option<u8> {
        let of = |i: usize| self.parts[i].rooms.into_iter().filter(move |&r| r != NOROOM && Self::seals(&self.parts[i]));
        let full = |x: &u8, y: &u8| self.rooms[*x as usize].p.total_cmp(&self.rooms[*y as usize].p);
        of(a).filter(|&r| of(b).any(|q| q == r)).max_by(full).or_else(|| [a, b].into_iter().filter_map(|i| of(i).next()).max_by(full))
    }
    pub fn plate_cut(&mut self, i: usize, at: V3, len: f32) {
        let p = &self.parts[i];
        let (r, to) = (p.rooms[0], p.rooms[1]);
        if self.loose(i) || !Self::seals(p) || self.rooms[r as usize].p < 0.04 { return; }
        self.leaks.push(Leak { room: r, to, pos: at, area: 0.04 * len });
        self.emit("leak", at, self.rooms[r as usize].p);
    }
    /// The ember only starts to heat once nothing holds it in its cradle, even if the cradle itself has come away.
    fn latched(&self, i: usize) -> bool { self.joints.iter().any(|j| j.alive && (j.a == i || j.b == i)) }
    fn free_ember(&mut self) {
        if self.core_loose { return; }
        self.core_loose = true;
        self.say(if self.soak > 0.0 { "The ember is out and cold. Get it to the Vault before it heats up." } else { "The ember is out and hot. Move fast. Press E on it to cool it." }, 2);
        self.beep_at_eye("alarm");
    }
    fn beep_at_eye(&mut self, n: &'static str) { let p = self.eye; self.emit(n, p, 1.0); }
    /// Parts that have just left the ship as body `b`.
    pub fn detached(&mut self, set: &[usize], b: usize) {
        // a member built in under tension lets go of it all at once
        for &i in set {
            if !std::mem::take(&mut self.parts[i].load) || set.len() > 4 { continue; }
            let at = self.ppos(i);
            let out = v(at.x, at.y, 0.0).norm();
            let kick = (700.0 / self.bodies[b].mass).clamp(0.9, 3.0);
            self.bodies[b].vel += out * kick;
            self.emit("clank", at, 60.0);
            let d = self.eye - at;
            if d.len() < 4.0 && d.norm().dot(out) > 0.6 {
                self.slip("Stood in front of a loaded beam", 10);
                self.hit(10.0, "A loaded beam sprang into you and the suit failed. Stand to one side when you free one.");
                self.vel += out * 3.0;
                self.say("That beam was under load. Stand to one side when you free one.", 2);
            }
        }
        // a room bursts once, however many of its plates leave in one piece
        let (mut burst, mut costly) = (vec![], 0);
        for &i in set {
            if self.parts[i].role == Role::Ember && !self.latched(i) { self.free_ember(); }
            if !Self::seals(&self.parts[i]) { continue; }
            let (r, to) = (self.parts[i].rooms[0], self.parts[i].rooms[1]);
            let p = self.rooms[r as usize].p.max(if to == NOROOM { 0.0 } else { self.rooms[to as usize].p });
            let h = self.parts[i].half;
            let area = (h.x * h.y).max(h.y * h.z).max(h.x * h.z) * 3.0;
            let at = self.ppos(i);
            self.leaks.push(Leak { room: r, to, pos: at, area: area.min(6.0) });
            if p < 0.06 { continue; }
            // the fuller side of a wall is the one that bursts
            let r = if self.rooms[r as usize].p < p { to } else { r };
            // the panel leaves in a hurry
            let out = (at - self.rooms[r as usize].mid()).norm();
            let m = self.bodies[b].mass;
            // a room that leaves whole pushes on all its own walls at once, so it goes nowhere
            if self.parts.iter().enumerate().any(|(k, q)| q.alive && Self::seals(q) && q.rooms.contains(&r) && !set.contains(&k)) { self.bodies[b].vel += out * (p * area * 900.0 / m).min(9.0); }
            if burst.contains(&r) { continue; }
            burst.push(r);
            self.emit("burst", at, p);
            if p > 0.25 {
                costly += 1;
                self.slip("Burst a pressurised room", 20);
                let (name, part) = (the(self.rooms[r as usize].name), self.parts[i].name);
                self.say(format!("{part} blew out: {name} was at {:.0} kPa. Vent it first.", p * KPA), 2);
                if (self.eye - at).len() < 7.0 {
                    self.hit(40.0 * p, "A pressurised room burst on you and the suit failed. Vent rooms before you cut them.");
                    self.vel += (self.eye - at).norm() * (6.0 * p);
                }
                self.shake = self.shake.max(p);
            }
        }
        // several rooms at once is several mistakes
        if costly > 1 { if let Some(s) = self.slips.iter_mut().find(|s| s.name == "Burst a pressurised room") { s.count += costly - 1; } }
    }

    // ---- fuel ----
    fn ignite(&mut self, i: usize, at: V3) {
        if self.fires.iter().any(|f| f.part == i) || !self.parts[i].alive { return; }
        if self.parts[i].role == Role::FuelValve {
            if !self.parts[i].on { self.say("The valve held. The fire is out.", 3); self.emit("valve", at, 1.0); return; }
            for (k, n) in self.links(i, Line::Fuel) { if self.volatile(n) { let p = self.jpos(k); self.ignite(n, p); } }
            return;
        }
        let a = self.local(i, at);
        let ends: Vec<V3> = self.links(i, Line::Fuel).iter().map(|&(k, _)| { let p = self.jpos(k); self.local(i, p) }).collect();
        let b = ends.into_iter().max_by(|x, y| (*x - a).len().total_cmp(&(*y - a).len())).filter(|x| (*x - a).len() > 0.3).unwrap_or(-a);
        let tank = self.parts[i].role == Role::Tank;
        if tank { self.say("The tank is cooking. Get clear!", 2); }
        self.fires.push(Fire { part: i, a, b: if tank { a } else { b }, t: 0.0, dur: if tank { 3.0 } else { ((b - a).len() / 1.6).max(1.4) } });
    }
    /// The player held the beam on a tank or a full line for too long.
    pub fn overheat(&mut self, i: usize) {
        if self.parts[i].role == Role::Tank {
            self.say("The tank blew. Close its valve before you cut near it.", 2);
            self.explode(i, "A fuel tank blew up next to you. Close its valve before you cut near it.");
        } else {
            let p = self.aim.p;
            self.say("You burned through a full fuel line. Close the valve and purge first.", 2);
            self.slip("Cut a full fuel line", 20);
            self.emit("ignite", p, 1.0);
            self.ignite(i, p);
        }
    }
    pub fn fire_pos(&self, f: &Fire) -> V3 { self.world(f.part, f.a.lerp(f.b, (f.t / f.dur).min(1.0))) }
    fn fuel(&mut self) {
        if self.purge > 0.0 {
            let kit = self.kit();
            self.purge -= DT * kit;
            if let Some(port) = (0..self.parts.len()).find(|&i| self.parts[i].alive && self.parts[i].role == Role::Purge) {
                let (mut q, mut seen) = (vec![port], vec![port]);
                while let Some(i) = q.pop() {
                    if self.parts[i].role == Role::FuelValve && !self.parts[i].on || self.parts[i].role == Role::Tank { continue; }
                    if !self.fed[i] || self.parts[i].role == Role::FuelLine { self.parts[i].content = (self.parts[i].content - 0.42 * DT * kit).max(0.0); }
                    for (_, k) in self.links(i, Line::Fuel) { if !seen.contains(&k) { seen.push(k); q.push(k); } }
                }
                if self.purge <= 0.0 { let p = self.ppos(port); self.emit("done", p, 1.0); self.say("Lines purged. Safe to cut.", 3); }
            }
        } else {
            for i in 0..self.parts.len() {
                let p = &mut self.parts[i];
                if p.alive && p.role == Role::FuelLine && self.fed[i] && p.open < 0.5 { p.content = (p.content + 0.5 * DT).min(1.0); }
            }
        }
        for k in (0..self.fires.len()).rev() {
            let Some(f) = self.fires.get(k).copied() else { continue };
            let at = self.fire_pos(&f);
            if (self.eye - at).len() < 1.7 {
                self.slip("Flew into burning fuel", 10);
                self.suit -= 16.0 * DT * self.armour();
                self.hurt = self.hurt.max(0.6);
                self.why = "Burning fuel destroyed your suit. Close the valves and purge the lines before you cut them.";
            }
            if self.time % 0.5 < DT { self.emit("alarm", at, 0.8); }
            self.fires[k].t += DT;
            if self.fires[k].t < f.dur { continue; }
            let i = f.part;
            if self.parts[i].role == Role::Tank {
                self.fires.remove(k);
                self.explode(i, "A fuel tank blew up next to you. Shut a valve to stop a line fire.");
                self.fires.retain(|f| self.parts[f.part].alive);
                break;
            }
            let next = self.links(i, Line::Fuel);
            self.parts[i].content = 0.0;
            self.parts[i].open = 1.0;
            self.parts[i].glow = 1.0;
            self.fires.remove(k);
            for (j, n) in next {
                let p = self.jpos(j);
                if (self.local(i, p) - f.a).len() < 0.35 { continue; }
                if self.volatile(n) || self.parts[n].role == Role::FuelValve { self.ignite(n, p); }
            }
        }
    }

    // ---- air ----
    fn air_flow(&mut self) {
        let n = self.rooms.len();
        if n == 0 { return; }
        let gone = !self.bodies[0].alive;
        let mut push: Vec<(V3, f32, u8, u8)> = vec![];
        let kit = self.kit();
        for r in 0..n { if self.venting[r] { self.rooms[r].p = (self.rooms[r].p * (1.0 - 0.9 * DT * kit) - 0.02 * DT * kit).max(0.0); if self.rooms[r].p < 0.02 { self.rooms[r].p = 0.0; self.venting[r] = false; let m = self.rooms[r].name; let coil = |f: &dyn Fn(usize) -> bool| self.parts.iter().enumerate().any(|(i, p)| p.alive && p.role == Role::Coil && f(i)); let t = if coil(&|i| self.powered(i)) { "The power is still live." } else if coil(&|i| self.charge(i) > 0.0) { "The coils still hold charge." } else { "Safe to cut." }; self.say(format!("{} is empty. {t}", { let n = the(m); n[..1].to_uppercase() + &n[1..] }), 3); self.beep_at_eye("done"); } } }
        let mut holes: Vec<Leak> = self.leaks.clone();
        for i in 0..self.parts.len() {
            let p = &self.parts[i];
            if p.alive && p.role == Role::Door && p.open > 0.05 && !self.loose(i) { holes.push(Leak { room: p.rooms[0], to: p.rooms[1], pos: self.ppos(i) - p.slide * p.open, area: 1.8 * p.open }); }
        }
        for l in &holes {
            if l.room == NOROOM { continue; }
            let r = l.room as usize;
            let (pa, va) = (self.rooms[r].p, self.rooms[r].vol());
            let (pb, vb) = if l.to == NOROOM { (0.0, 1e9) } else { (self.rooms[l.to as usize].p, self.rooms[l.to as usize].vol()) };
            let d = pa - pb;
            if d.abs() < 0.002 { continue; }
            let moved = (d.abs() * l.area * FLOW * DT).min(d.abs() / (1.0 / va + 1.0 / vb)) * d.signum();
            self.rooms[r].p = (pa - moved / va).max(0.0);
            if l.to != NOROOM { self.rooms[l.to as usize].p = (pb + moved / vb).max(0.0); }
            push.push(if d > 0.0 { (l.pos, d * l.area, l.room, l.to) } else { (l.pos, -d * l.area, l.to, l.room) });
        }
        if gone { for r in &mut self.rooms { r.p = 0.0; } }
        for r in &mut self.rooms { if r.p < 0.004 { r.p = 0.0; } }
        // moving air drags people and loose things with it
        let here = self.room_at(self.eye).map_or(NOROOM, |r| r as u8);
        for (at, f, from, to) in push {
            let pull = |p: V3, room: u8| -> V3 {
                let d = at - p;
                let s = if room == from { 1.0 } else if room == to { -0.6 } else { return ZERO };
                d.norm() * (s * (f.min(3.0) * 26.0 / (d.dot(d) * 0.35 + 1.0)).min(15.0))
            };
            self.vel += pull(self.eye, here) * DT;
            for k in 1..self.bodies.len() {
                if !self.bodies[k].alive { continue; }
                let p = self.bodies[k].pos;
                let room = self.room_at(p).map_or(NOROOM, |r| r as u8);
                if room == NOROOM && (p - at).len() > 5.0 { continue; }
                let m = (150.0 / self.bodies[k].mass).min(1.0);
                self.bodies[k].vel += pull(p, room) * (m * DT);
            }
        }
    }

    // ---- power ----
    /// How far coil `i` is through its five seconds. Coils on one ship may fire in turn.
    pub fn beat(&self, i: usize) -> f32 { (self.time + self.parts[i].param[3]) % 5.0 }
    /// Beats of the live coils the player should watch: every one with a clear line and in reach, else the nearest with a clear line.
    fn watched(&self) -> Vec<f32> {
        let mut seen: Vec<(f32, f32)> = (0..self.parts.len()).filter(|&i| self.parts[i].alive && self.parts[i].role == Role::Coil && self.powered(i) && !self.walled(self.ppos(i)))
            .map(|i| ((self.ppos(i) - self.eye).len() - self.reach(i), self.beat(i))).collect();
        seen.sort_by(|a, b| a.0.total_cmp(&b.0));
        let close = seen.iter().filter(|c| c.0 < 0.5).count();
        seen.truncate(close.max(1));
        seen.into_iter().map(|c| c.1).collect()
    }
    /// How far coil `i` can strike.
    fn reach(&self, i: usize) -> f32 { 3.0 + self.parts[i].radius * 0.6 }
    pub fn arcing(&self) -> bool { self.watched().iter().any(|&t| t > 3.6) }
    /// About to arc: the coils hum up for a second first.
    pub fn charging(&self) -> bool { self.watched().iter().any(|&t| t > 2.4 && t <= 3.6) }
    /// Steel between a coil and the player takes the strike: hull skin, a wall or a shut door.
    pub fn walled(&self, from: V3) -> bool {
        let d = self.eye - from;
        let (l, n) = (d.len(), d.norm());
        (0..self.parts.len()).any(|i| {
            let p = &self.parts[i];
            if !p.alive || !(p.rooms[0] != NOROOM && p.role != Role::AirValve || p.style == Style::Bulkhead) { return false; }
            let (pp, pq) = self.pose(i);
            let (o, r) = (pq.inv(from - pp), pq.inv(n));
            p.prims.iter().any(|q| q.ray(q.rot.inv(o - q.pos), q.rot.inv(r)).is_some_and(|h| h.0 < l))
        })
    }
    /// Coils that fire in turn: what a door says about the ones behind it.
    fn coils_in(&self, room: u8) -> &'static str {
        if !self.takes_turns() { return ""; }
        let live = (0..self.parts.len()).filter(|&i| self.parts[i].alive && self.parts[i].role == Role::Coil && self.powered(i) && self.room_at(self.ppos(i)) == Some(room as usize));
        live.map(|i| self.beat(i)).next().map_or("", |t| if t > 3.6 { ", coils firing" } else if t > 2.4 { ", coils charging" } else { ", coils quiet" })
    }
    fn takes_turns(&self) -> bool { self.parts.iter().any(|p| p.role == Role::Coil && p.param[3] > 0.0) }
    /// The windows of shut doors onto live coils that fire in turn: where, which way they face the player, and which coil is behind.
    pub fn panes(&self) -> Vec<(V3, V3, usize)> {
        if !self.takes_turns() { return vec![]; }
        let mut out = vec![];
        for (r, room) in self.rooms.iter().enumerate() {
            let Some(c) = (0..self.parts.len()).find(|&i| self.parts[i].alive && self.parts[i].role == Role::Coil && self.powered(i) && self.room_at(self.ppos(i)) == Some(r)) else { continue };
            for (i, p) in self.parts.iter().enumerate() {
                if !p.alive || p.role != Role::Door || p.open > 0.3 || !p.rooms.contains(&(r as u8)) { continue; }
                let (at, q) = self.pose(i);
                let n = q.rot(Z);
                out.push((at + q.rot(Y * (p.half.y * 0.42)), if n.dot(at - (room.lo + room.hi) * 0.5) > 0.0 { n } else { -n }, c));
            }
        }
        out
    }
    /// Breakers still feeding a live circuit.
    pub fn supplies(&self) -> usize { (0..self.parts.len()).filter(|&i| self.parts[i].alive && self.parts[i].role == Role::Breaker && self.powered(i)).count() }
    fn electric(&mut self) {
        self.shocked = (self.shocked - DT).max(0.0);
        let (mut near, mut coil) = (false, false);
        let (was, mut now) = (self.parts.iter().map(|p| if p.alive && p.role == Role::Coil { p.content } else { 0.0 }).fold(0.0, f32::max), 0.0f32);
        for i in 0..self.parts.len() {
            if self.parts[i].alive && self.parts[i].role == Role::Coil {
                let on = self.powered(i);
                let rate = DT / DRAIN * self.kit();
                let p = &mut self.parts[i];
                p.content = if on { 1.0 } else { (p.content - rate).max(0.0) };
                now = now.max(p.content);
            }
            if !(self.parts[i].alive && self.parts[i].role == Role::Coil && self.powered(i)) { continue; }
            let (p, t) = (self.ppos(i), self.beat(i));
            if t > 2.4 && t < 2.4 + DT * 1.5 { let m = if self.walled(p) { 0.4 } else { 1.0 }; self.emit("charge", p, m); }
            if t > 3.6 && t < 3.6 + DT * 1.5 { let m = if self.walled(p) { 0.4 } else { 1.0 }; self.emit("arc", p, m); }
            if t > 3.6 && (p - self.eye).len() < self.reach(i) && !self.walled(p) { near = true; coil = true; }
        }
        if was > 0.0 && now <= 0.0 { self.say(if self.rooms.iter().any(|r| r.p > 0.02) { "Coils drained. Some rooms still hold air." } else { "Coils drained. Safe to cut." }, 3); let p = self.eye; self.emit("done", p, 1.0); }
        self.arcs.retain(|a| self.parts[a.part].alive && self.live.get(a.part).copied().unwrap_or(false));
        for a in self.arcs.clone() {
            let p = self.world(a.part, a.at);
            if self.time % 0.7 < DT { self.emit("spark", p, 1.0); }
            if (p - self.eye).len() < 1.5 { near = true; }
        }
        if near {
            self.slip(if coil { "Struck by a coil" } else { "Flew into an arc" }, 10);
            self.suit -= 20.0 * DT * self.armour();
            self.hurt = self.hurt.max(0.7);
            self.why = if coil { "The coils struck you too often. Keep steel between you and them until they stop." } else { "Arcing power destroyed your suit. Open the breaker first." };
            if self.time % 0.3 < DT { let p = self.eye; self.emit("zap", p, 0.6); }
        }
    }

    // ---- the ember ----
    pub fn feed_open(&self) -> bool { self.parts.iter().any(|p| p.alive && p.role == Role::Feed && p.on) }
    fn ember(&mut self) {
        self.quench = (self.quench - DT).max(0.0);
        self.coolant = (self.coolant - DT).max(0.0);
        self.soak = (self.soak - DT * if self.core_loose { 1.0 } else { 0.25 }).max(0.0);
        let Some(i) = (0..self.parts.len()).find(|&i| self.parts[i].role == Role::Ember) else { return };
        if !self.parts[i].alive { self.core_loose = false; return; }
        if !self.core_loose {
            let feed = self.feed_open();
            let want = match (feed, self.coolant > 0.0) { (true, false) => 0.45, (true, true) => 0.35, (false, false) => 0.25, (false, true) => 0.0 };
            self.core += (want - self.core).clamp(-0.06, 0.02) * DT * if self.coolant > 0.0 { 2.2 } else { 1.0 };
            if self.coolant > 0.0 && !feed { self.soak = (self.soak + DT * 4.0).min(45.0); }
            return;
        }
        self.core += DT / if self.soak > 0.0 { 120.0 } else { 60.0 };
        if self.time % (2.2 - 1.7 * self.core.min(1.0)) < DT { let p = self.ppos(i); self.emit("alarm", p, 0.4 + self.core * 0.6); }
        if self.core >= 1.0 {
            self.core_loose = false;
            self.say("The ember burned out.", 2);
            self.explode(i, "The ember burned out beside you. Cool it before you release it.");
        }
    }

    // ---- switches ----
    /// What E would do right now.
    pub fn usable(&self) -> Option<(usize, String)> {
        let i = self.aim.part?;
        let p = &self.parts[i];
        if self.aim.t > 6.0 || !p.alive { return None; }
        let name = |far: u8| if far == NOROOM { "Open the outer door".to_string() } else { let r = &self.rooms[far as usize]; format!("Open the door to {}, {:.0} kPa{}", the(r.name), r.p * KPA, self.coils_in(far)) };
        let t = match p.role {
            Role::AirValve if p.rooms[0] != NOROOM && self.rooms[p.rooms[0] as usize].p > 0.0 && !self.venting[p.rooms[0] as usize] => format!("Vent {}", the(self.rooms[p.rooms[0] as usize].name)),
            Role::Door if !self.loose(i) => if p.on { "Close the door".into() } else {
                // name the side the player is not on
                let near = self.room_at(self.eye).map_or(NOROOM, |r| r as u8);
                let far = if p.rooms[0] == near { p.rooms[1] } else { p.rooms[0] };
                if p.rooms == [NOROOM; 2] { "Open the door".into() } else { name(far) }
            },
            Role::FuelValve => if p.on { "Close the fuel valve".into() } else { "Open the fuel valve".into() },
            Role::Purge if self.purge <= 0.0 && self.parts.iter().any(|q| q.alive && q.role == Role::FuelLine && q.content > 0.05) => "Purge the fuel lines".into(),
            Role::Breaker => if p.on { "Open the breaker".into() } else { "Close the breaker".into() },
            Role::Feed => if p.on { "Shut the ember feed".into() } else { "Open the ember feed".into() },
            Role::Coolant if self.coolant <= 0.0 && !self.core_loose => "Run the coolant pump".into(),
            Role::Ember if self.core_loose && self.quench <= 0.0 => "Cool the ember".into(),
            _ => return None,
        };
        Some((i, t))
    }
    pub fn press_use(&mut self) {
        if self.phase != Phase::Play { return; }
        let Some((i, _)) = self.usable() else { return };
        let at = self.ppos(i);
        let on = self.parts[i].on;
        match self.parts[i].role {
            Role::AirValve => { let r = self.parts[i].rooms[0] as usize; self.venting[r] = true; self.parts[i].on = true; self.emit("vent", at, 1.0); let n = the(self.rooms[r].name); self.say(format!("Venting {n}."), 0); }
            Role::Door => {
                self.parts[i].on = !on;
                self.emit("door", at, 1.0);
                let r = self.parts[i].rooms;
                let p = |r: u8| if r == NOROOM { 0.0 } else { self.rooms[r as usize].p };
                if !on && (p(r[0]) - p(r[1])).abs() > 0.3 { self.emit("leak", at, (p(r[0]) - p(r[1])).abs()); self.say("Air rushes through the door.", 1); }
            }
            Role::FuelValve => {
                self.parts[i].on = !on;
                self.nets();
                self.emit("valve", at, 1.0);
                let open = self.parts.iter().filter(|p| p.alive && p.role == Role::FuelValve && p.on).count();
                self.say(if on { if open == 0 { "Every tank is shut off. Purge the lines next.".to_string() } else { format!("Valve closed. {open} still open.") } } else { "Valve open. The line is filling.".to_string() }, if on { 3 } else { 1 });
            }
            Role::Purge => {
                if self.fed[i] { self.say("A tank still feeds this line. Close every red valve first.", 2); self.emit("deny", at, 1.0); }
                else { self.purge = 2.8; self.emit("vent", at, 1.0); self.say("Purging the lines.", 0); }
            }
            Role::Breaker => {
                self.parts[i].on = !on;
                self.nets();
                self.emit("breaker", at, 1.0);
                let fed = (0..self.parts.len()).any(|i| self.parts[i].role != Role::Breaker && self.live[i] && self.parts[i].alive && matches!(self.parts[i].role, Role::Wire | Role::Coil)) && self.supplies() > 0;
                self.say(if on && fed { "Breaker open, but another supply still feeds the line. Find the other breaker." } else if on { if self.parts.iter().any(|p| p.alive && p.role == Role::Coil && p.content > 0.0) { "Supply off. The coils still hold charge. Wait for them to drain." } else { "Breaker open. That circuit is dead." } } else { "Breaker closed. That circuit is live." }, if on && !fed { 3 } else { 1 });
            }
            Role::Feed => {
                self.parts[i].on = !on;
                self.emit("valve", at, 1.0);
                self.say(if on { "Ember feed shut. Run the coolant next." } else { "Ember feed open." }, if on { 3 } else { 1 });
            }
            Role::Coolant => {
                self.coolant = 12.0;
                self.emit("vent", at, 1.0);
                self.say(if self.feed_open() { "Coolant is running, but the feed keeps heating the ember. Shut the feed." } else { "Coolant is running. Wait for the ember to go dark, then cut its latches." }, if self.feed_open() { 1 } else { 0 });
            }
            Role::Ember => { self.core = (self.core - 0.45).max(0.0); self.quench = 14.0; self.emit("vent", at, 0.7); }
            _ => {}
        }
    }
    fn doors(&mut self) {
        for i in 0..self.parts.len() {
            if self.parts[i].role != Role::Door || !self.parts[i].alive { continue; }
            let p = &mut self.parts[i];
            let want = p.on as i32 as f32;
            let step = (want - p.open).clamp(-1.6 * DT, 1.6 * DT);
            p.open += step;
            let s = p.slide * step;
            p.pos += s;
            if step != 0.0 { self.changed += 1; for j in &mut self.joints { for o in &mut j.on { if o.0 == i { o.1 -= s; } } } }
        }
    }
    pub fn systems(&mut self) {
        self.doors();
        self.air_flow();
        self.fuel();
        self.electric();
        self.ember();
    }
    /// The ember procedure, for the display: feed shut, cooled, latches left, out.
    pub fn procedure(&self) -> Option<[u32; 4]> {
        let i = (0..self.parts.len()).find(|&i| self.parts[i].alive && self.parts[i].role == Role::Ember)?;
        let left = self.joints.iter().filter(|j| j.alive && j.kind == Kind::Latch && (j.a == i || j.b == i)).count() as u32;
        Some([!self.feed_open() as u32, (self.soak > 20.0 || self.core < 0.12) as u32, left, self.core_loose as u32])
    }
}
