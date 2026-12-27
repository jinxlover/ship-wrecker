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
const SPRING: &str = "Launch spring";
const POST: &str = "Spring post";
const STRAP: &str = "Spring strap";
/// Seconds for a full coil to drain once its supply is off.
pub const DRAIN: f32 = 14.0;
pub const KPA: f32 = 101.0;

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
    fn beep_at_eye(&mut self, n: &'static str) { let p = self.eye; self.emit(n, p, 1.0); }
    /// Parts that have just left the ship as body `b`.
    pub fn detached(&mut self, set: &[usize], b: usize) {
        // a member built in under tension lets go of it all at once
        for &i in set {
            if self.sprung(i) { continue; } // these answer to their foot, see `let_go`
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
                let how = if self.bleed[r as usize] { "Bleed" } else { "Vent" };
                self.say(format!("{part} blew out: the {name} was at {:.0} kPa. {how} it first.", p * KPA), 2);
                if (self.eye - at).len() < 7.0 {
                    self.hit(40.0 * p, "A pressurised room burst on you and the suit failed. Vent rooms before you cut them.");
                    self.vel += (self.eye - at).norm() * (6.0 * p);
                }
                self.shake = self.shake.max(p);
            }
        }
    }

    // ---- launch springs ----
    /// A spring on its own, or a boat with its spring built in.
    fn sprung(&self, i: usize) -> bool { self.parts[i].name == SPRING || self.parts[i].style == Style::Boat }
    /// What the player would call the thing a spring throws.
    fn thrown(&self, i: usize) -> &'static str { if self.parts[i].style == Style::Boat { "boat" } else { "spring" } }
    /// The room a spring's foot stands in.
    fn foot_room(&self, i: usize) -> usize { let p = &self.parts[i]; if p.style == Style::Boat { p.param[2] as usize } else { p.rooms[0] as usize } }
    /// The seam that holds a launch spring cocked, while it holds.
    pub fn foot(&self, i: usize) -> Option<usize> { self.joints.iter().position(|j| j.alive && (j.a == i && self.parts[j.b].name == POST || j.b == i && self.parts[j.a].name == POST)) }
    /// Seams that still hold it, apart from its foot. A bare spring counts its strap as part of itself.
    pub fn clamps(&self, i: usize) -> usize {
        let of = |k: usize| k == i || (self.parts[k].name == STRAP && self.joints.iter().any(|j| j.alive && (j.a == i && j.b == k || j.b == i && j.a == k)));
        self.joints.iter().filter(|j| j.alive && of(j.a) != of(j.b) && self.parts[j.a].name != POST && self.parts[j.b].name != POST).count()
    }
    /// The way a spring throws points away from the bay its load belongs in.
    fn wrong_way(&self, i: usize) -> bool { self.pose(i).1.rot(Z).dot(self.bays[self.parts[i].bay as usize].pos - self.ppos(i)) < 0.0 }
    /// The player floats where this spring would throw its load.
    fn in_path(&self, i: usize) -> bool { let d = self.eye - self.ppos(i); d.len() < 4.0 && d.norm().dot(self.pose(i).1.rot(Z)) > 0.6 }
    pub fn tethered(&self, i: usize) -> bool { self.tethers.iter().any(|t| [t.a, t.b].iter().any(|e| matches!(e, End::Part(k, _) if self.parts[*k].body == self.parts[i].body && (*k == i || self.loose(i))))) }
    /// Parts that have just come apart from the rest as body `b`. A launch spring lets go once its foot is cut, and throws
    /// whatever is on its head along its own line. The heavier the load, the slower it goes.
    pub fn let_go(&mut self, set: &[usize], b: usize) {
        for &i in set {
            if !self.sprung(i) || !self.parts[i].load || self.foot(i).is_some() { continue; }
            self.parts[i].load = false;
            let (at, out, in_path) = (self.ppos(i), self.pose(i).1.rot(Z), self.in_path(i));
            let (boat, r) = (self.parts[i].style == Style::Boat, self.foot_room(i));
            let mut clean = true;
            // the port of a boat's spring can open into another room than its hatch
            if boat && r != self.parts[i].rooms[0] as usize {
                let (p, hole) = (self.rooms[r].p, at - out * 1.5);
                self.leaks.push(Leak { room: r as u8, to: NOROOM, pos: hole, area: 0.1 });
                if p > 0.25 {
                    self.slip("Burst a pressurised room", 20);
                    self.say(format!("The spring left its port open and the {} was at {:.0} kPa. Let it empty first.", self.rooms[r].name, p * KPA), 2);
                    self.emit("burst", hole, p);
                    if (self.eye - hole).len() < 7.0 { self.hit(40.0 * p, "A pressurised room burst on you and the suit failed. Vent rooms before you cut them."); }
                    clean = false;
                }
            }
            if boat && self.rooms[self.parts[i].rooms[0] as usize].p > 0.25 { clean = false; }
            let kick = (700.0 / self.bodies[b].mass).clamp(0.3, 3.0);
            self.bodies[b].vel += out * kick;
            self.emit("launch", at, if boat { 1.0 } else { 0.4 });
            if in_path {
                clean = false;
                self.slip("Stood in front of a launch spring", 10);
                self.hit(10.0, "A launch spring threw its load into you and the suit failed. Stay behind it when you cut the foot or the last clamp.");
                self.vel += out * 3.0;
                self.say(if boat { "The spring threw the boat into you. Stay out of its path." } else { "The spring jumped out into you. Stay out of its path." }, 2);
            }
            if boat && clean && set.len() == 1 { self.credit(LAUNCH); }
        }
    }
    /// What would still hang on the ship if these seams were cut.
    fn held_without(&self, cut: &[usize]) -> Vec<bool> {
        let mut next: Vec<Vec<usize>> = vec![vec![]; self.parts.len()];
        for (k, j) in self.joints.iter().enumerate() { if j.alive && !cut.contains(&k) { next[j.a].push(j.b); next[j.b].push(j.a); } }
        let mut seen = vec![false; self.parts.len()];
        let mut q: Vec<usize> = (0..self.parts.len()).filter(|&i| self.parts[i].anchor && self.parts[i].alive).collect();
        while let Some(i) = q.pop() { if !std::mem::replace(&mut seen[i], true) { q.extend(&next[i]); } }
        seen
    }
    /// The room without a valve that this shot would burst, with the panel it would free.
    pub fn bursts(&self) -> Option<(usize, usize)> {
        if self.marked.is_empty() || (0..self.rooms.len()).all(|r| self.rooms[r].p < 0.25 || !self.bleed[r]) { return None; }
        // a seam just past the tip of the blade counts too: hands drift
        let cut: Vec<usize> = self.fan_of(self.blade()).1.into_iter().chain(self.fan_of(self.blade() * 1.15 + 0.05).1).collect();
        let held = self.held_without(&cut);
        (0..self.parts.len()).filter(|&i| self.parts[i].alive && !held[i] && !self.loose(i) && Self::seals(&self.parts[i])).find_map(|i| self.parts[i].rooms.iter().map(|&r| r as usize).chain(self.sprung(i).then(|| self.foot_room(i))).find(|&r| r < self.rooms.len() && self.rooms[r].p > 0.25 && self.bleed[r]).map(|r| (r, i)))
    }
    /// A line for the player about what they aim at: a room with no valve, or a launch spring. True if it is a warning.
    pub fn note(&self) -> Option<(String, bool)> {
        if self.aim.t > LASER_RANGE { return None; }
        if let Some((r, i)) = self.bursts() { return Some((format!("This frees the {}. The {} is full and will burst", self.parts[i].name.to_lowercase(), self.rooms[r].name), true)); }
        if let Some(r) = self.marked.iter().filter(|&&k| self.joints[k].alive && self.joints[k].seal).flat_map(|&k| [self.joints[k].a, self.joints[k].b]).flat_map(|i| self.parts[i].rooms).map(|r| r as usize).find(|&r| r < self.rooms.len() && self.rooms[r].p > 0.02 && self.bleed[r]) {
            return Some((format!("{:.0} kPa and no valve. One cut lets it out slowly", self.rooms[r].p * KPA), true));
        }
        // the same for its plates, and a word about the door before the air comes out
        if let (Hit::Part(i), false) = (self.aim.hit, self.marked.iter().any(|&k| self.sprung(self.joints[k].a) || self.sprung(self.joints[k].b))) {
            let p = &self.parts[i];
            if let Some(r) = p.rooms.iter().map(|&r| r as usize).find(|&r| r < self.rooms.len() && self.bleed[r] && self.rooms[r].p > 0.02) {
                if p.role == Role::Door && !p.on && self.gap(i) > 0.3 { return Some(("The air inside will push you".to_string(), true)); }
                if p.role != Role::Door && Self::seals(p) && !self.loose(i) && !self.sprung(i) { return Some((format!("{:.0} kPa inside and no valve. Bleed it at one weld", self.rooms[r].p * KPA), true)); }
            }
        }
        let springs: Vec<usize> = (0..self.parts.len()).filter(|&i| self.parts[i].alive && self.parts[i].load && self.sprung(i)).collect();
        if springs.is_empty() || self.marked.iter().any(|&k| self.joints[k].seal && self.parts[self.joints[k].a].rooms.iter().any(|&r| (r as usize) < self.rooms.len() && self.rooms[r as usize].p > 0.02)) { return None; }
        if !self.marked.is_empty() {
            let held = self.held_without(&self.marked);
            for &i in &springs {
                let foot = self.foot(i);
                if foot.is_some_and(|k| !self.marked.contains(&k)) || (foot.is_none() && self.loose(i)) { continue; }
                let what = self.thrown(i);
                if !held[i] { return Some(if self.in_path(i) { (format!("This shot throws the {what} at you. Move aside"), true) } else if self.wrong_way(i) && !self.tethered(i) { (format!("This shot throws the {what} away from its bay. Tether it first"), false) } else { (format!("This shot throws the {what} out"), false) }); }
                if foot.is_some() { let n = self.clamps(i); return Some((format!("Spring foot. {n} clamp{} outside still hold{} the {what}", if n == 1 { "" } else { "s" }, if n == 1 { "s" } else { "" }), false)); }
            }
        }
        let Hit::Part(i) = self.aim.hit else { return None };
        if self.loose(i) {
            // a freed wall can still have a spring through its port
            let threaded = matches!(self.parts[i].name, "Hall wall" | "Cab wall") && springs.iter().any(|&k| {
                let coil = self.world(k, self.parts[k].prims[if self.parts[k].style == Style::Boat { 5 } else { 0 }].pos);
                self.parts[k].body != self.parts[i].body && self.parts[i].sdf_through(coil, self.pose(k).1.rot(Z), self.pose(i))
            });
            return threaded.then(|| ("A launch spring runs through it. Free the spring first".to_string(), false));
        }
        let s = springs.iter().copied().find(|&k| k == i || (self.parts[i].name == STRAP && self.parts[k].name == SPRING))?;
        let (n, what) = (self.clamps(s), self.thrown(s));
        Some(if self.foot(s).is_none() { (format!("Its spring foot is cut. The last clamp throws the {what} out"), true) }
            else if n == 0 && self.wrong_way(s) && !self.tethered(s) { (format!("Tether the {what} to its bay. Then cut the spring foot, in the {}", self.rooms[self.foot_room(s)].name), false) }
            else if n == 0 { (format!("Only its spring holds it. Cut the spring foot, in the {}", self.rooms[self.foot_room(s)].name), false) }
            else { (format!("On a cocked spring. {n} clamp{} left", if n > 1 { "s" } else { "" }), false) })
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
        for r in 0..n { if self.venting[r] { self.rooms[r].p = (self.rooms[r].p * (1.0 - 0.9 * DT * kit) - 0.02 * DT * kit).max(0.0); if self.rooms[r].p < 0.02 { self.rooms[r].p = 0.0; self.venting[r] = false; let m = self.rooms[r].name; self.say(format!("The {m} is empty. Safe to cut."), 3); self.beep_at_eye("done"); } } }
        let full: Vec<bool> = self.rooms.iter().map(|r| r.p >= 0.02).collect();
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
        // nothing else says when a room without a valve has bled out
        for r in 0..n { if full[r] && self.rooms[r].p < 0.02 && self.bleed[r] { let m = self.rooms[r].name; self.say(format!("The {m} is empty. Safe to cut."), 3); self.beep_at_eye("done"); } }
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
    /// About to arc: the coils hum up for a second first.
    pub fn charging(&self) -> bool { let t = self.time % 5.0; t > 2.4 && t <= 3.6 && self.parts.iter().enumerate().any(|(i, p)| p.alive && p.role == Role::Coil && self.powered(i)) }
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
            if t > 3.6 && (p - self.eye).len() < 3.0 + self.parts[i].radius * 0.6 { near = true; }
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
        let name = |r: u8| if r == NOROOM { "Open the outer door".to_string() } else { let r = &self.rooms[r as usize]; format!("Open the door to the {}, {:.0} kPa", r.name, r.p * KPA) };
        let t = match p.role {
            Role::AirValve if p.rooms[0] != NOROOM && self.rooms[p.rooms[0] as usize].p > 0.0 && !self.venting[p.rooms[0] as usize] => format!("Vent the {}", self.rooms[p.rooms[0] as usize].name),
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
            Role::AirValve => { let r = self.parts[i].rooms[0] as usize; self.venting[r] = true; self.parts[i].on = true; self.emit("vent", at, 1.0); let n = self.rooms[r].name; self.say(format!("Venting the {n}."), 0); }
            Role::Door => {
                self.parts[i].on = !on;
                self.emit("door", at, 1.0);
                let r = self.parts[i].rooms;
                let p = |r: u8| if r == NOROOM { 0.0 } else { self.rooms[r as usize].p };
                if !on && (p(r[0]) - p(r[1])).abs() > 0.3 { self.emit("leak", at, (p(r[0]) - p(r[1])).abs()); self.say(if self.held_shut(i) { "The air holds the door. It opens when the air is out." } else { "Air rushes through the door." }, 1); }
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
                self.say(if on { if self.parts.iter().any(|p| p.alive && p.role == Role::Coil && p.content > 0.0) { "Supply off. The coils still hold charge. Wait for them to drain." } else { "Breaker open. That circuit is dead." } } else { "Breaker closed. That circuit is live." }, if on { 3 } else { 1 });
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
    /// The difference in pressure between the two sides of a door.
    fn gap(&self, i: usize) -> f32 { let p = |r: u8| if r == NOROOM { 0.0 } else { self.rooms[r as usize].p }; (p(self.parts[i].rooms[0]) - p(self.parts[i].rooms[1])).abs() }
    /// The door of a room without a valve is a cheap one: it only opens a crack while air still leans on it.
    fn held_shut(&self, i: usize) -> bool { self.parts[i].rooms.iter().any(|&r| (r as usize) < self.bleed.len() && self.bleed[r as usize]) && self.gap(i) > 0.08 }
    fn doors(&mut self) {
        for i in 0..self.parts.len() {
            if self.parts[i].role != Role::Door || !self.parts[i].alive { continue; }
            let crack = self.held_shut(i);
            let p = &mut self.parts[i];
            let want = if p.on && crack { p.open.max(0.07) } else { p.on as i32 as f32 };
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
