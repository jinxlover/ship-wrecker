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
pub struct Before { powered: bool, coil: f32, fuel: Vec<usize>, cold: Option<(f32, Option<usize>)> }

/// How fast air leaves through a hole of one square metre, in cubic metres a second.
const FLOW: f32 = 57.0;
const SEAM_HOLE: f32 = 0.05;
/// Seconds for a full coil to drain once its supply is off.
pub const DRAIN: f32 = 14.0;
pub const KPA: f32 = 101.0;

/// How far a coil throws an arc.
pub fn arc_reach(p: &Part) -> f32 { 3.0 + p.radius * 0.6 }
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
    pub fn links(&self, i: usize, line: Line) -> Vec<(usize, usize)> {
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
            cold: self.cold_before(k),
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
                self.say(if self.loose_cage() { "Shock! That run is live. Pin the cages, then open the breaker, then cut it." } else { "Shock! That run was still live. Open the breaker first." }, 2);
            } else { self.say("That run was live. The cut end is arcing.", 2); }
            if line == Line::Power { for i in [a, b] { if self.parts[i].alive && self.powered(i) { let l = self.local(i, at); self.arcs.push(Arc { part: i, at: l }); } } }
        }
        self.flood(k, at);
        if let Some(c) = was.cold { self.cold_cut(at, c); }
        if !was.fuel.is_empty() {
            self.slip("Cut a full fuel line", 20);
            self.msgs.retain(|m| !m.0.starts_with("That holds fuel"));
            self.emit("ignite", at, 1.0);
            for i in was.fuel { self.ignite(i, at); }
            if self.fire_near() { self.say("Fuel alight next to a tank! Get clear.", 2); } else { self.say("Fuel alight! Shut a valve in its path before it reaches a tank.", 2); }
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
            for i in [a, b] {
                let r = self.parts[i].rooms[0];
                if r != NOROOM && Self::seals(&self.parts[i]) && self.rooms[r as usize].p > 0.04 {
                    if !self.leaks.iter().any(|l| l.room == r) {
                        self.say(format!("Air is leaking from the {}. Let it empty before you free the panel.", self.rooms[r as usize].name), 1);
                    }
                    self.leaks.push(Leak { room: r, to: NOROOM, pos: at, area: SEAM_HOLE });
                    self.emit("leak", at, self.rooms[r as usize].p);
                    break;
                }
            }
        }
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
    pub(crate) fn beep_at_eye(&mut self, n: &'static str) { let p = self.eye; self.emit(n, p, 1.0); }
    /// A racing frame is tight all through: a big piece of it stays under load until it is taken apart. On the older ships a big piece goes slack.
    pub fn tight(&self) -> bool { self.which == LINNET }
    /// Which way a loaded part springs: away from the ship's middle line, or from the middle of the loose piece it leaves.
    fn way(&self, i: usize, from: Option<V3>) -> V3 { let at = self.ppos(i); from.map_or(if self.upright { v(at.x, 0.0, at.z) } else { v(at.x, at.y, 0.0) }, |c| at - c).norm() }
    /// True if a loaded part would hit the player on its way out.
    fn in_path(&self, i: usize, from: Option<V3>) -> bool {
        let (d, out) = (self.eye - self.ppos(i), self.way(i, from));
        if d.len() < 4.0 && d.norm().dot(out) > 0.6 { return true; }
        // a jointed member reaches past its own middle: all along its outer side counts
        let q = &self.bodies[self.parts[i].body];
        let gap = |e: V3| self.parts[i].sdf(q.rot.inv(e - q.pos)).0;
        self.parts[i].prims.len() > 2 && gap(self.eye) < 1.8 && gap(self.eye - out * 0.5) < gap(self.eye) - 0.3
    }
    /// What the seams under the blade would let go of: 0 nothing loaded, 1 a loaded part, 2 one that would hit the player.
    pub fn springing(&self) -> u8 { self.springs(&self.marked) }
    /// The same for any set of seams cut at once.
    pub fn springs(&self, cut: &[usize]) -> u8 {
        let mut worst = 0;
        for i in cut.iter().filter(|&&k| self.joints[k].alive).flat_map(|&k| [self.joints[k].a, self.joints[k].b]) {
            let b = self.parts[i].body;
            if self.loose(i) && !self.tight() { continue; }
            let (mut q, mut set) = (vec![i], vec![i]);
            while let Some(x) = q.pop() {
                if set.len() > 4 { break; }
                for (k, j) in self.joints.iter().enumerate() {
                    if !j.alive || j.line == Line::Lead || cut.contains(&k) { continue; }
                    let o = if j.a == x { j.b } else if j.b == x { j.a } else { continue };
                    if !set.contains(&o) { set.push(o); q.push(o); }
                }
            }
            if set.len() > 4 || set.len() > 1 && set.iter().any(|&x| self.parts[x].anchor) { continue; }
            let from = if self.loose(i) { Some(self.bodies[b].pos) } else { None };
            for x in set { if self.parts[x].load { worst = worst.max(if self.in_path(x, from) { 2 } else { 1 }); } }
        }
        worst
    }
    /// A valve that stands between a tank and its lines, open.
    pub fn tank_valve_open(&self, i: usize) -> bool {
        let p = &self.parts[i];
        p.alive && p.role == Role::FuelValve && p.on && self.fed[i] && self.links(i, Line::Fuel).iter().any(|&(_, k)| self.parts[k].role == Role::Tank)
    }
    /// Everything on the port's side of the tanks.
    fn on_port(&self, port: usize) -> Vec<usize> {
        let mut seen = vec![port];
        let mut n = 0;
        while n < seen.len() { for (_, k) in self.links(seen[n], Line::Fuel) { if self.parts[k].role != Role::Tank && !seen.contains(&k) { seen.push(k); } } n += 1; }
        seen
    }
    /// A port that came away with full lines still on it can purge those.
    fn port_reaches_fuel(&self, port: usize) -> bool { self.on_port(port).iter().any(|&i| { let p = &self.parts[i]; p.alive && p.role == Role::FuelLine && p.content > 0.05 }) }
    /// Fuel left after a purge: behind a shut valve, or no longer joined to the port at all.
    fn purged(&mut self, port: usize) {
        let left = |g: &Self, i: usize| { let p = &g.parts[i]; p.alive && p.role == Role::FuelLine && p.content > 0.05 && !g.loose(i) };
        let seen = self.on_port(port);
        if !self.parts.iter().any(|p| p.alive && p.role == Role::FuelLine && p.content > 0.05) { self.say("Lines purged. Safe to cut.", 3); }
        else if seen.iter().any(|&i| left(self, i)) { self.say("Purged as far as a shut valve. Fuel is trapped behind it. Open it, then purge again.", 2); }
        else { self.say("This port no longer reaches every line. Wait for the cut lines to empty.", 1); }
    }
    /// Parts that just came away as body `b`; `from` is the middle of the loose piece they left, or nothing if they left the ship itself.
    pub fn detached(&mut self, set: &[usize], b: usize, from: Option<V3>) {
        if from.is_some() && !self.tight() { return; }
        // two sprung parts that hold only each other tear the latch between them, and each goes its own way
        let torn: Vec<usize> = (0..self.joints.len()).filter(|&k| { let j = &self.joints[k]; j.alive && j.kind == Kind::Latch && set.contains(&j.a) && self.parts[j.a].load && self.parts[j.b].load }).collect();
        if !torn.is_empty() && set.len() <= 4 {
            let at = self.jpos(torn[0]);
            for k in torn { self.joints[k].alive = false; self.joints[k].hot = 1.0; self.emit_k("cut", at, 1.0, Kind::Latch as u8); }
            // part them first, then let both spring the way the whole piece would have
            let tight: Vec<usize> = set.iter().copied().filter(|&i| std::mem::take(&mut self.parts[i].load)).collect();
            self.rebuild(b, at);
            for i in tight { self.parts[i].load = true; }
            let mut bodies: Vec<usize> = set.iter().map(|&i| self.parts[i].body).collect();
            bodies.sort_unstable();
            bodies.dedup();
            for n in bodies { let part: Vec<usize> = set.iter().copied().filter(|&i| self.parts[i].body == n).collect(); self.detached(&part, n, from); }
            return;
        }
        // a member built in under tension lets go of it all at once; several on one piece never throw it faster than one could
        let was = self.bodies[b].vel;
        let (mut free, mut most) = (vec![], 3.0);
        for &i in set {
            if set.len() > 4 && self.tight() || !std::mem::take(&mut self.parts[i].load) || set.len() > 4 { continue; }
            free.push(i);
            let (at, out) = (self.ppos(i), self.way(i, from));
            let kick = (700.0 / self.bodies[b].mass).clamp(0.9, 3.0);
            // the ties of the Grave Courtesy were pulled up to hold two hulls on a gun drum
            let kick = if self.parts[i].name == "Drum tie" { most = 5.0; 5.0 } else { kick };
            self.bodies[b].vel += out * kick;
            self.sprung_charges(set);
            if self.parts[i].name == "Drum tie" { self.emit("groan", at, 1.0); }
            // which kind of part lets go: a sheet, a rod, or a heavy member, which clanks as well
            if self.tight() { let rod = self.parts[i].name == "Stay"; self.emit_k("spring", at, 60.0, rod as u8); } else { self.emit_k("clank", at, 60.0, self.parts[i].mat as u8); self.emit_k("spring", at, 1.0, 2); }
            // a blast that frees it is its own mishap
            if self.in_path(i, from) && !self.blown {
                // two that let go in the same second are one mishap, and hurt once
                let count = |g: &Game| g.slips.iter().find(|s| s.name == "Stood in front of a loaded part").map_or(0, |s| s.count);
                let was = count(self);
                self.slip("Stood in front of a loaded part", 10);
                if count(self) == was { continue; }
                self.hit(10.0, "A loaded part sprang into you and the suit failed. Stand to one side when you free one.");
                self.vel += out * 3.0;
                self.say("That part was under load. Stand to one side when you free one.", 2);
            }
        }
        for i in free { self.unpaired(i); }
        let gain = self.bodies[b].vel - was;
        if gain.len() > most { self.bodies[b].vel = was + gain * (most / gain.len()); }
        if from.is_some() { return; }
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
            // the panel leaves in a hurry
            let out = (at - self.rooms[r as usize].mid()).norm();
            let m = self.bodies[b].mass;
            self.bodies[b].vel += out * (p * area * 900.0 / m).min(9.0);
            self.emit("burst", at, p);
            if p > 0.25 {
                self.slip("Burst a pressurised room", 20);
                let (name, part) = (self.rooms[r as usize].name, self.parts[i].name);
                self.say(format!("{part} blew out: the {name} was at {:.0} kPa. Vent it first.", p * KPA), 2);
                if (self.eye - at).len() < 7.0 {
                    self.hit(40.0 * p, "A pressurised room burst on you and the suit failed. Vent rooms before you cut them.");
                    self.vel += (self.eye - at).norm() * (6.0 * p);
                }
                self.shake = self.shake.max(p);
            }
        }
    }

    // ---- fuel ----
    /// How far and how long a fire that starts at `at` burns inside a line.
    fn burn(&self, i: usize, at: V3) -> (V3, V3, f32) {
        let a = self.local(i, at);
        let ends = self.links(i, Line::Fuel).into_iter().map(|(k, _)| self.local(i, self.jpos(k)));
        let b = ends.max_by(|x, y| (*x - a).len().total_cmp(&(*y - a).len())).filter(|x| (*x - a).len() > 0.3).unwrap_or(-a);
        (a, b, ((b - a).len() / 1.6).max(1.4))
    }
    /// True if a fire will reach a tank before anyone could shut a valve: under two seconds.
    pub fn fire_near(&self) -> bool {
        let mut q: Vec<(usize, V3, f32)> = self.fires.iter().map(|f| (f.part, f.a, f.dur - f.t)).collect();
        let mut seen: Vec<usize> = q.iter().map(|x| x.0).collect();
        while let Some((i, a, left)) = q.pop() {
            if self.parts[i].role == Role::Tank { return true; }
            if left > 2.0 { continue; }
            let valve = self.parts[i].role == Role::FuelValve;
            for (k, n) in self.links(i, Line::Fuel) {
                let p = self.jpos(k);
                if seen.contains(&n) || !valve && (self.local(i, p) - a).len() < 0.35 { continue; }
                let open = self.parts[n].role == Role::FuelValve && self.parts[n].on;
                if !open && !self.volatile(n) { continue; }
                seen.push(n);
                if self.parts[n].role == Role::Tank { return true; }
                let (a, _, t) = self.burn(n, p);
                q.push((n, a, left + if open { 0.0 } else { t }));
            }
        }
        false
    }
    fn ignite(&mut self, i: usize, at: V3) {
        if self.fires.iter().any(|f| f.part == i) || !self.parts[i].alive { return; }
        if self.parts[i].role == Role::FuelValve {
            if !self.parts[i].on { self.say("The valve held. The fire is out.", 3); self.emit("valve", at, 1.0); return; }
            for (k, n) in self.links(i, Line::Fuel) { if self.volatile(n) { let p = self.jpos(k); self.ignite(n, p); } }
            return;
        }
        let (a, b, dur) = self.burn(i, at);
        let tank = self.parts[i].role == Role::Tank;
        if tank { self.say("The tank is cooking. Get clear!", 2); }
        self.fires.push(Fire { part: i, a, b: if tank { a } else { b }, t: 0.0, dur: if tank { 3.0 } else { dur } });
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
    /// A line that is shut off from the tanks and cut off from every purge port empties itself through its open end.
    fn drain_cut_lines(&mut self) {
        let mut q: Vec<usize> = (0..self.parts.len()).filter(|&i| self.parts[i].alive && self.parts[i].role == Role::Purge).collect();
        if q.is_empty() && !self.has[1] { return; }
        let mut seen = vec![false; self.parts.len()];
        for &i in &q { seen[i] = true; }
        while let Some(i) = q.pop() {
            for (_, k) in self.links(i, Line::Fuel) { if !seen[k] { seen[k] = true; if self.parts[k].role != Role::Tank { q.push(k); } } }
        }
        let was = std::mem::take(&mut self.drip);
        // a line that is fed again, back on a port or gone from the yard is not a line that ran dry
        let kept = |g: &Self, i: usize| i < g.parts.len() && g.parts[i].alive && g.parts[i].role == Role::FuelLine && !seen[i] && !g.fed[i];
        for i in 0..self.parts.len() {
            let p = &mut self.parts[i];
            if p.alive && p.role == Role::FuelLine && !seen[i] && !self.fed[i] && p.content > 0.0 { p.content = (p.content - 0.1 * DT).max(0.0); if p.content > 0.05 { self.drip.push(i); } }
        }
        self.dry.extend(was.into_iter().filter(|i| !self.drip.contains(i)));
        let dry: Vec<usize> = std::mem::take(&mut self.dry).into_iter().filter(|&i| kept(self, i) && self.parts[i].content <= 0.05).collect();
        if !dry.is_empty() && (!self.drip.is_empty() || !self.fires.is_empty()) { self.dry = dry; } else if !dry.is_empty() { self.beep_at_eye("done"); self.say("The cut lines are empty.", 3); }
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
                if self.purge <= 0.0 {
                    let p = self.ppos(port);
                    self.emit("done", p, 1.0);
                    self.purged(port);
                }
            }
        } else {
            for i in 0..self.parts.len() {
                let p = &mut self.parts[i];
                if p.alive && p.role == Role::FuelLine && self.fed[i] && p.open < 0.5 { p.content = (p.content + 0.5 * DT).min(1.0); }
            }
        }
        self.drain_cut_lines();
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
        for r in 0..n { if self.venting[r] { self.rooms[r].p = (self.rooms[r].p * (1.0 - 0.9 * DT * kit) - 0.02 * DT * kit).max(0.0); if self.rooms[r].p < 0.02 { self.rooms[r].p = 0.0; self.venting[r] = false; let m = self.rooms[r].name; self.say(format!("The {m} is empty. Safe to cut."), 3); self.beep_at_eye("done"); } } }
        let mut holes: Vec<Leak> = self.leaks.clone();
        for i in 0..self.parts.len() {
            let p = &self.parts[i];
            if p.alive && p.role == Role::Door && p.open > 0.05 && !self.loose(i) { holes.push(Leak { room: p.rooms[0], to: p.rooms[1], pos: self.ppos(i) - p.slide * p.open, area: 1.8 * p.open }); }
        }
        let was: Vec<f32> = self.rooms.iter().map(|r| r.p).collect();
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
        // the last trace counts as empty, but not in a room that is filling: in a big one each step brings less than that
        for (r, w) in self.rooms.iter_mut().zip(was) { if r.p < 0.004 && r.p <= w { r.p = 0.0; } }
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
    pub fn arcing(&self) -> bool { self.time % 5.0 > 3.6 && self.parts.iter().enumerate().any(|(i, p)| p.alive && p.role == Role::Coil && self.powered(i)) }
    /// About to arc: words, a glow and a louder hum two seconds ahead, enough to read them and back off. The rising note runs for the last 1.2 s.
    pub fn charging(&self) -> bool { let t = self.time % 5.0; t > 1.5 && t <= 3.6 && self.parts.iter().enumerate().any(|(i, p)| p.alive && p.role == Role::Coil && self.powered(i)) }
    fn electric(&mut self) {
        self.shocked = (self.shocked - DT).max(0.0);
        let t = self.time % 5.0;
        let mut near = false;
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
            let p = self.ppos(i);
            if t > 2.4 && t < 2.4 + DT * 1.5 { self.emit("charge", p, 1.0); }
            if t > 3.6 && t < 3.6 + DT * 1.5 { self.emit("arc", p, 1.0); }
            // a coil inside a room strikes only what is in that room with it: its walls are earthed
            if t > 3.6 && (p - self.eye).len() < arc_reach(&self.parts[i]) && self.room_at(p).is_none_or(|r| self.room_at(self.eye) == Some(r)) { near = true; }
        }
        if was > 0.0 && now <= 0.0 { self.say("Coils drained. Safe to cut.", 3); let p = self.eye; self.emit("done", p, 1.0); }
        self.arcs.retain(|a| self.parts[a.part].alive && self.live.get(a.part).copied().unwrap_or(false));
        for a in self.arcs.clone() {
            let p = self.world(a.part, a.at);
            if self.time % 0.7 < DT { self.emit("spark", p, 1.0); }
            if (p - self.eye).len() < 1.5 { near = true; }
        }
        if near {
            self.slip("Flew into an arc", 10);
            self.suit -= 20.0 * DT * self.armour();
            self.hurt = self.hurt.max(0.7);
            self.why = "Arcing power destroyed your suit. Open the breaker first.";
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
        let name = |r: u8| if r == NOROOM { "Open the outer door".to_string() } else { let r = &self.rooms[r as usize]; if self.airless { format!("Open the door to the {}", r.name) } else { format!("Open the door to the {}, {:.0} kPa", r.name, r.p * KPA) } };
        let t = match p.role {
            Role::AirValve if p.rooms[0] != NOROOM && self.rooms[p.rooms[0] as usize].p > 0.0 && !self.venting[p.rooms[0] as usize] => format!("Vent the {}", self.rooms[p.rooms[0] as usize].name),
            Role::Door if !self.loose(i) => if p.on { "Close the door".into() } else {
                // name the side the player is not on
                let near = self.room_at(self.eye).map_or(NOROOM, |r| r as u8);
                let far = if p.rooms[0] == near { p.rooms[1] } else { p.rooms[0] };
                if p.rooms == [NOROOM; 2] { "Open the door".into() } else { name(far) }
            },
            Role::Cover if !self.loose(i) && (p.hinge == 0 || self.hand(i).is_some()) => if self.covering(i) { "Open the cover".into() } else { "Close the cover".into() },
            _ if self.hand(i).is_some() => { let h = &self.hinges[p.hinge as usize - 1]; if h.drive.is_none() { "Turn the mirror".into() } else if h.want { "Swing the mirror open".into() } else { match h.foul.filter(|f| self.parts[f.0].alive && !self.loose(f.0)) { Some(f) => format!("Fold the mirror in. The {} is in its way", self.parts[f.0].name.to_lowercase()), None => "Fold the mirror in".into() } } }
            Role::FuelValve => if p.on { format!("Close the {}", p.name.to_lowercase()) } else { format!("Open the {}", p.name.to_lowercase()) },
            Role::Purge if (!self.loose(i) || self.port_reaches_fuel(i)) && self.purge <= 0.0 && self.parts.iter().any(|q| q.alive && q.role == Role::FuelLine && q.content > 0.05) => if self.fed[i] { "Purge, once every red valve is shut".into() } else { "Purge the fuel lines".into() },
            // its cable is the same piece on one ship: only the box has the switch
            Role::Breaker if (self.aim.p - self.ppos(i)).len() < 1.2 => match self.in_the_way(i) {
                Some((w, f)) if p.on => format!("Open the {}. The {} is in the {w}'s way", p.name.to_lowercase(), f.to_lowercase()),
                _ => format!("{} the {}", if p.on { "Open" } else { "Close" }, if self.melts.is_empty() && self.hinges.is_empty() { "breaker".into() } else { p.name.to_lowercase() }),
            },
            Role::Feed => if p.on { "Shut the ember feed".into() } else { "Open the ember feed".into() },
            Role::Coolant if self.coolant <= 0.0 && !self.core_loose => "Run the coolant pump".into(),
            Role::Charge => return self.charge_use(i).map(|t| (i, t.into())),
            Role::Ember if self.core_loose && self.quench <= 0.0 => "Cool the ember".into(),
            Role::Stop | Role::Pin | Role::Bottle => self.machine_use(i)?,
            Role::Brake | Role::Lock => self.spin_use(i)?,
            Role::TankValve | Role::ColdValve | Role::ColdVent => return self.cold_use(i).map(|t| (i, t)),
            _ => return None,
        };
        Some((i, t))
    }
    pub fn press_use(&mut self) {
        if self.phase != Phase::Play { return; }
        let Some((i, _)) = self.usable() else { return };
        let at = self.ppos(i);
        let on = self.parts[i].on;
        if let Some(h) = self.hand(i) { self.hinges[h].want = !self.hinges[h].want; self.emit("door", at, 1.0); return; }
        match self.parts[i].role {
            Role::Cover => { self.parts[i].on = !on; self.emit("door", at, 1.0); }
            Role::AirValve => { let r = self.parts[i].rooms[0] as usize; self.venting[r] = true; self.parts[i].on = true; self.emit("vent", at, 1.0); let n = self.rooms[r].name; self.say(format!("Venting the {n}."), 0); }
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
                let open = (0..self.parts.len()).filter(|&k| self.tank_valve_open(k)).count();
                self.say(if on { if open == 0 { "Every tank is shut off. Purge the lines next.".to_string() } else { format!("Valve closed. {open} still open on {}.", if open == 1 { "a tank" } else { "tanks" }) } } else { if self.fed[i] { "Valve open. The line is filling." } else { "Valve open. No tank feeds it." }.to_string() }, if on { 3 } else { 1 });
            }
            Role::Purge => {
                if self.fed[i] { self.say("A tank still feeds this line. Close every red valve on a tank first.", 2); self.emit("deny", at, 1.0); }
                else { self.purge = 2.8; self.emit("vent", at, 1.0); self.say("Purging the lines.", 0); }
            }
            Role::Stop | Role::Pin | Role::Bottle => self.machine_press(i),
            Role::Brake | Role::Lock => self.spin_press(i),
            Role::Breaker => {
                let hot = |g: &Game| (0..g.melts.len()).filter(|&k| g.melts[k].kind == crate::melt::Hold::Vessel && g.melts[k].liquid() > 0.0 && g.heated(k)).count();
                let was = hot(self);
                self.parts[i].on = !on;
                self.nets();
                let cools = hot(self) < was;
                self.emit("breaker", at, 1.0);
                if !self.hinges.is_empty() { let n = self.parts[i].name; self.say(if on { format!("{n} open. That circuit is dead.") } else { format!("{n} closed. That circuit is live.") }, if on { 3 } else { 1 }); return; }
                self.say(if on { if self.loose_cage() { "Breaker open, but the cages are not pinned and the brakes need power. Close it again." } else if self.parts.iter().any(|p| p.alive && p.role == Role::Coil && p.content > 0.0) { "Supply off. The coils still hold charge. Wait for them to drain." } else if cools { "Breaker open. The metal it kept hot is now setting." } else { "Breaker open. That circuit is dead." } } else { "Breaker closed. That circuit is live." }, if on && self.loose_cage() { 2 } else if on { 3 } else { 1 });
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
            Role::TankValve | Role::ColdValve | Role::ColdVent => self.cold_press(i),
            Role::Charge => self.press_charge(i),
            Role::Ember => { self.core = (self.core - 0.45).max(0.0); self.quench = 14.0; self.emit("vent", at, 0.7); }
            _ => {}
        }
    }
    fn doors(&mut self) {
        for i in 0..self.parts.len() {
            if self.parts[i].role != Role::Door && (self.parts[i].role != Role::Cover || self.parts[i].hinge > 0) || !self.parts[i].alive { continue; }
            let p = &mut self.parts[i];
            let want = p.on as i32 as f32;
            let step = (want - p.open).clamp(-1.6 * DT, 1.6 * DT);
            p.open += step;
            let s = p.slide * step;
            p.pos += s;
            let s = p.rot.inv(s);
            if step != 0.0 { self.changed += 1; for j in &mut self.joints { for o in &mut j.on { if o.0 == i { o.1 -= s; } } } }
        }
    }
    pub fn systems(&mut self) {
        self.doors();
        self.turn_hinges();
        self.air_flow();
        self.fuel();
        self.electric();
        self.ember();
        self.charges();
        self.machine_controls();
        self.spin();
        self.metal();
        self.cold();
        self.rays();
        self.pairs();
    }
    /// The ember procedure, for the display: feed shut, cooled, latches left, out.
    pub fn procedure(&self) -> Option<[u32; 4]> {
        let i = (0..self.parts.len()).find(|&i| self.parts[i].alive && self.parts[i].role == Role::Ember)?;
        let left = self.joints.iter().filter(|j| j.alive && j.kind == Kind::Latch && (j.a == i || j.b == i)).count() as u32;
        Some([!self.feed_open() as u32, (self.soak > 20.0 || self.core < 0.12) as u32, left, self.core_loose as u32])
    }
}
