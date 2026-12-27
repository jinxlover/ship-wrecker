//! Acid: it comes out of the hole, the way the hole faces, drifts until it lands, and eats what it lands on.
use crate::math::*;
use crate::ships::*;
use crate::sim::*;
use crate::systems::KPA;

/// A ball of acid. Once it has landed, `on` is the part it sits on and `p` is where, in that part's frame.
#[derive(Clone, Copy, Debug)]
pub struct Bead { pub p: V3, pub v: V3, pub r: f32, pub on: Option<usize>, pub t: f32, from: [usize; 2], bit: bool, spill: u32 }
/// Acid still coming out of a hole in part `part`.
#[derive(Clone, Copy, Debug)]
struct Spill { part: usize, at: V3, dir: V3, left: u32, speed: f32, wait: f32, other: usize, id: u32 }
#[derive(Clone, Debug, Default)]
pub struct Acid {
    pub beads: Vec<Bead>, spills: Vec<Spill>,
    /// How far the air has pushed along each run, in pipes. Nothing while it is not blowing.
    pub blow: [Option<f32>; 2],
    /// Soda still hanging where a drum burst, and for how long.
    pub clouds: Vec<(V3, f32)>,
    /// Seconds of burning left on the suit.
    pub burn: f32,
    /// Spills so far, and the last one that has been charged for landing on something good.
    count: u32, blamed: Vec<u32>,
    /// Set while acid, not the player, is taking something apart.
    eating: bool,
}

/// Beads the last crew left adrift, clear of any seam, for each ship that carries acid.
fn left_hanging(ship: usize) -> &'static [(f32, f32, f32, f32)] {
    if is_washer(ship) { &[(-4.9, 1.65, 0.6, 0.18), (-4.2, -0.5, 0.5, 0.14), (-6.0, -1.7, 1.9, 0.2), (-7.9, 0.4, -0.6, 0.16)] } else { &[(-0.6, 1.3, -11.2, 0.2), (0.9, 1.6, -9.9, 0.13), (0.3, -1.4, -8.0, 0.17), (-1.6, 1.2, -4.4, 0.14), (1.4, -1.5, -3.2, 0.2), (0.1, 1.35, -0.6, 0.15)] }
}
/// What the two runs are called aboard, by the levers that blow them.
pub fn runs(ship: usize) -> [&'static str; 2] { if is_washer(ship) { ["feed", "spent"] } else { ["top", "bottom"] } }
/// Where to look for the lever of each run.
pub fn lever_at(ship: usize) -> [&'static str; 2] { if is_washer(ship) { ["opposite the hood, by the acid tanks", "inside the hood"] } else { ["above the cab"; 2] } }
/// The last bead goes dead straight and the ones before it a little wide, the same every time, so it can be learned.
fn fan(dir: V3, n: u32) -> V3 {
    let side = dir.cross(v(0.31, 0.77, 0.55)).norm();
    let (a, wide) = (n as f32 * 2.4, if n == 0 { 0.0 } else { 0.1 });
    (dir + side * (a.sin() * wide) + dir.cross(side) * (a.cos() * wide)).norm()
}
impl Acid { pub fn spilling(&self) -> bool { !self.spills.is_empty() } }
pub const RADIUS: f32 = 0.13;
/// Beads in a dead leg, and in each full pipe.
pub const LEG: u32 = 3;
const PIPE: u32 = 4;
const LEG_SPEED: f32 = 1.8;
/// How far a dead leg's spout reaches from the middle of its joint.
pub const SPOUT: f32 = 0.5;
/// How long a bead eats, when a seam under it lets go, and the share of a good part's worth that one bead spoils.
pub const EATS: f32 = 8.0;
pub const SEAM_GOES: f32 = 5.0;
pub const SPOILS: f32 = 0.25;
/// Air a blow takes from the pump room, as a share of full pressure.
pub const BLOW: f32 = 0.347;
pub const SODA_REACH: f32 = 2.5;
pub const SODA_HANGS: f32 = 30.0;
/// Seconds before a dead leg's seal goes that it starts to spit.
pub const SPITS: f32 = 20.0;
const SUIT_BURN: f32 = 4.0;

impl Game {
    pub fn acid_start(&mut self) {
        self.acid = Acid::default();
        // what the last crew left hanging in the throat
        if self.parts.iter().any(|p| p.role == Role::Trap) {
            for &(x, y, z, r) in left_hanging(self.which) {
                self.acid.beads.push(Bead { p: v(x, y, z), v: ZERO, r, on: None, t: 0.0, from: [usize::MAX; 2], bit: false, spill: 0 });
            }
        }
    }
    /// True if cutting into this part lets acid out.
    pub fn wet(&self, i: usize) -> bool { let p = &self.parts[i]; matches!(p.role, Role::Acid | Role::Trap) && p.content > 0.05 }
    /// True if acid spoils it. Press steel is melted down anyway, so there it only takes the clamps; acid pipes are lined.
    pub fn spoils(&self, i: usize) -> bool { let p = &self.parts[i]; p.bay != Bay::Press && !matches!(p.role, Role::Acid | Role::Trap) }
    /// Full pipes in a run, and dead legs that still hold acid.
    pub fn wet_pipes(&self, run: usize) -> usize { (0..self.parts.len()).filter(|&i| self.parts[i].alive && self.parts[i].role == Role::Acid && self.parts[i].param[0] as usize == run && self.wet(i)).count() }
    pub fn dead_legs(&self) -> usize { (0..self.parts.len()).filter(|&i| self.parts[i].alive && self.parts[i].role == Role::Trap && self.wet(i)).count() }
    /// The part acid from a slot would land on, and how far off it is.
    pub fn lands(&self, k: usize) -> Option<(usize, f32)> { self.lands_wide(k, 0) }
    /// Everything the beads of a dead leg would land on: they fan out a little.
    pub fn lands_all(&self, k: usize) -> Vec<usize> { let mut l: Vec<usize> = (0..LEG).filter_map(|n| self.lands_wide(k, n)).map(|x| x.0).collect(); l.dedup(); l }
    fn lands_wide(&self, k: usize, n: u32) -> Option<(usize, f32)> {
        let ((at, d), j) = (self.slot(k), &self.joints[k]);
        let d = fan(d, n);
        (3..1200).map(|n| n as f32 * 0.03).find_map(|t| {
            let p = at + d * t;
            self.parts.iter().enumerate().find(|(i, q)| { if !q.alive || t < 0.6 && (*i == j.a || *i == j.b) { return false; } let l = self.local(*i, p); l.len() < q.radius + RADIUS && q.sdf_local(l).0 < RADIUS }).map(|(i, _)| (i, t))
        })
    }
    /// Where a joint's slot is, and the way it faces. Read from the part, so it holds after the joint has parted.
    pub fn slot(&self, k: usize) -> (V3, V3) { let o = self.joints[k].on[0]; let d = self.pose(o.0).1.mul(o.2).rot(Y); (self.world(o.0, o.1) + d * if self.parts[self.joints[k].a].role == Role::Trap { SPOUT } else { 0.2 }, d) }
    /// The time a dead leg's seal has left, if this joint is one and still holds acid.
    pub fn seal(&self, k: usize) -> Option<f32> { let j = &self.joints[k]; [j.a, j.b].into_iter().find(|&i| self.parts[i].role == Role::Trap && self.wet(i)).map(|i| self.parts[i].param[2]) }
    /// An order for a clean part, and no clean part left to send.
    pub fn job_spoiled(&self, i: usize) -> bool { let j = &JOBS[self.which][i]; j.text.ends_with("clean") && self.jobs[i] < j.need && !self.parts.iter().any(|p| p.alive && p.name == j.part && p.eaten < 0.02) }
    /// The next seal to go.
    pub fn next_seal(&self) -> Option<f32> { self.parts.iter().filter(|p| p.alive && p.role == Role::Trap && p.content > 0.05).map(|p| p.param[2]).reduce(f32::min) }
    /// The acid has been eating the seals since the pumps stopped. One by one they let go, whatever is in front of them.
    pub fn seals_age(&mut self) {
        for i in 0..self.parts.len() {
            if !self.parts[i].alive || self.parts[i].role != Role::Trap || !self.wet(i) { continue; }
            let was = self.parts[i].param[2];
            let now = was - DT;
            self.parts[i].param[2] = now;
            let Some(k) = self.joints.iter().position(|j| j.line == Line::Acid && (j.a == i || j.b == i)) else { continue };
            let at = self.slot(k).0;
            if was > SPITS && now <= SPITS { let faces = self.lands(k).map_or(String::new(), |(i, _)| format!(" at the {}", self.parts[i].name.to_lowercase())); self.say(format!("A dead leg is spitting{faces}. Its seal is about to go."), 1); }
            if now < SPITS && (was / 2.5).floor() != (now / 2.5).floor() { self.emit("spit", at, 1.0 - now / SPITS); }
            if now <= 0.0 {
                self.slip_each("A dead leg let go by itself", 10);
                self.say("A dead leg let go by itself.", 2);
                self.parts[i].content = 0.0;
                let dir = self.slot(k).1;
                self.spill(i, i, at, dir, LEG, LEG_SPEED);
            }
        }
    }
    /// How close a point is to the path of any acid that could come out of a slot, or that already hangs loose.
    pub fn acid_near(&self, p: V3) -> f32 {
        let mut m = 99.0f32;
        for b in self.acid.beads.iter().filter(|b| b.on.is_none()) { let d = p - b.p; let u = b.v.norm(); m = m.min((d - u * d.dot(u).max(0.0)).len()); }
        for (k, j) in self.joints.iter().enumerate() {
            if !j.alive || j.line != Line::Acid || !(self.wet(j.a) || self.wet(j.b)) { continue; }
            let (at, u) = self.slot(k);
            let d = p - at;
            let along = d.dot(u).max(0.0);
            m = m.min((d - u * along).len() - along * 0.1); // the beads fan out
        }
        m
    }
    /// Where the lever for a full pipe is.
    pub fn acid_hint(&self, k: usize) -> &'static str {
        let j = &self.joints[k];
        [j.a, j.b].into_iter().find(|&i| self.parts[i].role == Role::Acid && self.wet(i)).map_or("", |i| lever_at(self.which)[self.parts[i].param[0] as usize])
    }
    /// True if air from the pump room still reaches this part through the air main: cock, main, levers, flask, joint by joint.
    fn on_air(&self, i: usize) -> bool {
        let line = |k: usize| self.parts[k].alive && (matches!(self.parts[k].role, Role::Lever | Role::Flask) || self.parts[k].name.starts_with("Air main"));
        let mut seen = vec![i];
        let mut n = 0;
        while n < seen.len() {
            let k = seen[n];
            n += 1;
            for j in self.joints.iter().filter(|j| j.alive && (j.a == k || j.b == k)) {
                let o = if j.a == k { j.b } else { j.a };
                if self.parts[k].name == "Air main cock" && self.parts[o].rooms[0] == 0 { return true; }
                if line(o) && !seen.contains(&o) { seen.push(o); }
            }
        }
        false
    }
    /// Full pipes that a lever's air can still get to.
    pub fn blowable(&self, run: usize) -> usize { self.piped(run).into_iter().filter(|&i| self.wet(i)).count() }
    fn pump_room(&self) -> f32 { self.rooms.first().map_or(0.0, |r| r.p) }
    /// Everything still piped to a run's lever.
    pub fn piped(&self, run: usize) -> Vec<usize> {
        let mut seen: Vec<usize> = (0..self.parts.len()).filter(|&i| self.parts[i].alive && self.parts[i].role == Role::Lever && self.parts[i].param[0] as usize == run).collect();
        let mut k = 0;
        while k < seen.len() {
            let i = seen[k];
            k += 1;
            for j in self.joints.iter().filter(|j| j.alive && j.line == Line::Acid && (j.a == i || j.b == i)) {
                let n = if j.a == i { j.b } else { j.a };
                if self.parts[n].role == Role::Acid && !seen.contains(&n) { seen.push(n); }
            }
        }
        seen
    }
    fn leaky(&self) -> bool { self.leaks.iter().any(|l| l.room == 0 || l.to == 0) }
    fn lever(&self, run: usize) -> Option<usize> { (0..self.parts.len()).find(|&i| self.parts[i].alive && self.parts[i].role == Role::Lever && self.parts[i].param[0] as usize == run) }

    // ---- letting it out ----
    fn spill(&mut self, part: usize, other: usize, at: V3, dir: V3, left: u32, speed: f32) {
        self.acid.count += 1;
        let s = Spill { id: self.acid.count, part, at: self.local(part, at), dir: self.pose(part).1.inv(dir), left, speed, wait: 0.0, other };
        self.acid.spills.push(s);
        self.emit("spray", at, left as f32 / 12.0);
    }
    /// A joint on an acid line has just parted.
    pub fn acid_cut(&mut self, k: usize) {
        let (a, b) = (self.joints[k].a, self.joints[k].b);
        let (at, dir) = self.slot(k);
        let (mut left, mut pipe) = (0, false);
        for i in [a, b] {
            if !self.wet(i) { continue; }
            left += if self.parts[i].role == Role::Trap { LEG } else { pipe = true; PIPE };
            self.parts[i].content = 0.0;
        }
        if left == 0 { return; }
        if pipe {
            // an open lever keeps feeding the hole
            let run = [a, b].into_iter().find(|&i| self.parts[i].role == Role::Acid).map_or(0, |i| self.parts[i].param[0] as usize);
            if self.lever(run).is_some_and(|l| self.parts[l].on) && { let p = self.piped(run); p.contains(&a) || p.contains(&b) } { left += 6; }
            if !self.acid.eating { self.slip_each("Cut a full acid pipe", 20); }
            if !self.msgs.iter().any(|m| m.0.starts_with("Acid is loose")) { self.say("Acid is loose. That pipe was still full. Blow it clear first.", 2); }
        }
        let from = if self.parts[a].role == Role::Trap { b } else { a };
        self.spill(from, if from == a { b } else { a }, at, dir, left, if pipe { 2.5 } else { LEG_SPEED });
    }
    /// A shot straight into something holding acid or soda. True if it was dealt with here.
    pub fn acid_shot(&mut self, i: usize, at: V3) -> bool {
        let role = self.parts[i].role;
        if role == Role::Soda && self.parts[i].content > 0.0 { self.soda(i); return true; }
        if role != Role::Vat && !self.wet(i) || self.parts[i].content <= 0.0 { return false; }
        self.parts[i].heat += 0.6;
        if self.parts[i].heat <= 1.0 { self.emit("alarm", at, 1.0); self.say("That holds acid. Another shot will open it.", 2); return true; }
        self.parts[i].heat = 0.0;
        // a dead leg is thick, lined steel: a shot only breaks its seal, and the acid still leaves by the spout
        if let Some(k) = self.joints.iter().position(|j| role == Role::Trap && j.line == Line::Acid && (j.a == i || j.b == i)) {
            let (p, d) = self.slot(k);
            self.parts[i].content = 0.0;
            self.spill(i, i, p, d, LEG, LEG_SPEED);
            self.say("Its seal is broken. The acid leaves by the spout.", 1);
            return true;
        }
        let out = (self.eye - at).norm();
        if role == Role::Vat {
            self.slip("Pierced an acid drum", 30);
            let l = self.parts[i].value * 0.4;
            self.parts[i].value -= l; self.lost += l;
            self.say("The drum is open. The acid is coming at you.", 2);
        } else {
            self.slip_each("Cut a full acid pipe", 20);
            self.say("The pipe is open. The acid is coming at you.", 2);
        }
        self.parts[i].content = 0.0;
        self.spill(i, i, at + out * 0.2, out, if role == Role::Vat { 12 } else { PIPE }, 2.5);
        true
    }
    /// Burst a soda drum: every loose bead in reach turns to dry salt, and so does what comes near while the dust still hangs.
    /// Soda is there to be used, so the empty drum is still worth its steel.
    pub fn soda(&mut self, i: usize) {
        if !self.parts[i].alive || self.parts[i].content <= 0.0 { return; }
        let at = self.ppos(i);
        self.parts[i].content = 0.0;
        self.parts[i].name = "Empty soda drum";
        self.acid.clouds.push((at, SODA_HANGS));
        self.emit("soda", at, 1.0);
        let near: Vec<bool> = self.acid.beads.iter().map(|b| (self.bead_pos(b) - at).len() < SODA_REACH).collect();
        let n = near.iter().filter(|&&x| x).count();
        let mut k = 0;
        self.acid.beads.retain(|_| { k += 1; !near[k - 1] });
        if (self.eye - at).len() < SODA_REACH { self.acid.burn = 0.0; }
        self.say(if n > 0 { "Soda killed the acid around it." } else { "The soda hangs here for half a minute. No acid gets through it." }, if n > 0 { 3 } else { 1 });
    }
    pub fn bead_pos(&self, b: &Bead) -> V3 { b.on.map_or(b.p, |i| self.world(i, b.p)) }

    // ---- levers ----
    pub fn acid_use(&self, i: usize) -> Option<String> {
        let p = &self.parts[i];
        let name = |run: f32| runs(self.which)[run as usize];
        let kpa = self.pump_room() * KPA;
        match p.role {
            Role::Lever => {
                let run = p.param[0];
                let left = self.blowable(run as usize);
                if self.acid.blow[run as usize].is_some() || left == 0 && !p.on { return None; }
                if left == 0 { return Some(format!("Shut off the {} pipes. The line is cut, there is nothing left to blow", name(run))); }
                if !self.on_air(i) { return p.on.then(|| format!("Shut off the {} pipes. The air main is cut, so nothing blows them", name(run))); }
                if self.pump_room() < BLOW { return p.on.then(|| format!("Shut off the {} pipes. {kpa:.0} kPa is too little to blow them", name(run))); }
                Some(format!("Blow the {} pipes clear{}. Uses {:.0} of {kpa:.0} kPa", name(run), if left < self.wet_pipes(run as usize) { " as far as the cut" } else { "" }, BLOW * KPA))
            }
            Role::Flask if p.content > 0.0 && self.pump_room() < 0.9 => Some(if self.leaky() { "The pump room leaks. This air would be lost" } else if !self.on_air(i) { "The air main is cut. This air goes nowhere" } else if p.content < 1.0 { return Some(format!("Let {:.0} kPa into the pump room, once", p.content * KPA)) } else { "Refill the pump room, once" }.into()),
            _ => None,
        }
    }
    pub fn acid_press(&mut self, i: usize) {
        let at = self.ppos(i);
        if self.parts[i].role == Role::Flask {
            if self.leaky() || !self.on_air(i) { self.emit("deny", at, 1.0); return; }
            let part = self.parts[i].content;
            self.parts[i].content = 0.0;
            self.rooms[0].p = (self.rooms[0].p + part).min(1.0);
            self.venting[0] = false;
            self.emit("air", at, 1.0);
            self.say(if part < 1.0 { "The flask is empty. The pump room has its air." } else { "The pump room is full again. The flask is empty." }, 0);
            return;
        }
        let run = self.parts[i].param[0] as usize;
        self.parts[i].on = false;
        self.emit("valve", at, 1.0);
        if self.blowable(run) == 0 || !self.on_air(i) { self.say("Shut. No more acid comes from the drum.", 0); return; }
        if self.pump_room() < BLOW { self.say("Shut. The pipes are still full of acid. The spare flask can refill the pump room.", 1); return; }
        self.rooms[0].p -= BLOW;
        self.acid.blow[run] = Some(0.0);
        self.emit("blow", at, 1.0);
        self.say(format!("Air is pushing the acid out of the {} pipes.", runs(self.which)[run]), 0);
    }
    fn blowing(&mut self) {
        for run in 0..2 {
            let Some(front) = self.acid.blow[run] else { continue };
            let last = self.parts.iter().filter(|p| p.role == Role::Acid && p.param[0] as usize == run).map(|p| p.param[1]).fold(0.0, f32::max);
            let next = front + DT * 2.8 * self.kit();
            self.acid.blow[run] = Some(next);
            let piped = self.piped(run);
            // any joint missing from the line is a way out
            let hole = (0..self.joints.len()).find(|&k| { let j = &self.joints[k]; !j.alive && j.line == Line::Acid && j.on.iter().any(|o| piped.contains(&o.0) && self.parts[o.0].alive) });
            for &i in &piped {
                if self.parts[i].role != Role::Acid || self.parts[i].param[1] > next { continue; }
                let was = self.parts[i].content;
                self.parts[i].content = (was - DT * 1.6 * self.kit()).max(0.0);
                if let (Some(k), true) = (hole, was > 0.5 && self.parts[i].content <= 0.5) {
                    let j = &self.joints[k];
                    let o = if piped.contains(&j.on[0].0) { j.on[0] } else { j.on[1] };
                    let (at, dir) = (self.world(o.0, o.1), self.pose(o.0).1.mul(o.2).rot(Y));
                    self.spill(o.0, o.0, at + dir * 0.2, dir, 2, 4.0);
                }
            }
            if next > last + 2.0 {
                self.acid.blow[run] = None;
                let left = self.wet_pipes(run);
                let p = self.eye;
                if left == 0 { self.emit("done", p, 1.0); self.say(format!("The {} pipes are clear. The dead legs still hold acid.", runs(self.which)[run]), 3); }
                else { self.say("The line is open, so the air went out of the hole. The pipes past it are still full.", 2); }
            }
        }
    }

    // ---- beads ----
    pub fn acid_step(&mut self) {
        self.blowing();
        self.acid.clouds.retain_mut(|c| { c.1 -= DT; c.1 > 0.0 });
        for k in (0..self.acid.spills.len()).rev() {
            let mut s = self.acid.spills[k];
            s.wait -= DT;
            if !self.parts[s.part].alive || s.left == 0 { self.acid.spills.swap_remove(k); continue; }
            if s.wait <= 0.0 {
                s.wait = 0.55 / s.speed;
                s.left -= 1;
                let (at, dir) = (self.world(s.part, s.at), self.pose(s.part).1.rot(s.dir));
                let d = fan(dir, s.left);
                let vel = self.bodies[self.parts[s.part].body].vel + d * s.speed;
                if self.acid.beads.len() < 90 { self.acid.beads.push(Bead { p: at + d * 0.1, v: vel, r: RADIUS, on: None, t: 0.0, from: [s.part, s.other], bit: false, spill: s.id }); }
            }
            self.acid.spills[k] = s;
        }
        let mut beads = std::mem::take(&mut self.acid.beads);
        let (mut seams, mut burst): (Vec<usize>, Vec<usize>) = (vec![], vec![]);
        beads.retain_mut(|b| {
            b.t += DT;
            let Some(i) = b.on else {
                b.p += b.v * DT;
                if (b.p - self.eye).len() < 0.42 + b.r { self.splash(); return false; }
                if self.acid.clouds.iter().any(|c| (c.0 - b.p).len() < SODA_REACH) { return false; }
                if b.v == ZERO { return true; }
                if b.t > 40.0 || self.bays.iter().any(|y| { let d = b.p - y.pos; d.x.abs() < 5.0 && d.y.abs() < 5.0 && d.z.abs() < 5.0 }) { return false; }
                for i in 0..self.parts.len() {
                    if !self.parts[i].alive || b.t < 0.5 && b.from.contains(&i) { continue; }
                    let (pp, pq) = self.pose(i);
                    let d = b.p - pp;
                    let reach = self.parts[i].radius + b.r;
                    if d.dot(d) > reach * reach { continue; }
                    let l = pq.inv(d);
                    let (gap, n) = self.parts[i].sdf_local(l);
                    if gap > b.r { continue; }
                    if self.parts[i].role == Role::Soda && self.parts[i].content > 0.0 { burst.push(i); return false; }
                    b.on = Some(i);
                    b.p = l - n * (gap - b.r * 0.35);
                    b.t = 0.0;
                    self.emit("acid", self.world(i, l), 1.0);
                    if self.spoils(i) && !self.acid.blamed.contains(&b.spill) {
                        self.acid.blamed.push(b.spill);
                        self.slip_each("Let acid onto a good part", 20);
                        self.say(format!("Acid is eating the {}.", self.parts[i].name.to_lowercase()), 2);
                    }
                    break;
                }
                return true;
            };
            if !self.parts[i].alive || b.t > EATS { return false; }
            let loss = if self.spoils(i) { self.parts[i].value * SPOILS * DT / EATS } else { 0.0 };
            let p = &mut self.parts[i];
            p.value -= loss;
            p.eaten = (p.eaten + DT / EATS * 0.45).min(1.0);
            self.lost += loss;
            if b.t > SEAM_GOES && !b.bit {
                b.bit = true;
                let at = self.world(i, b.p);
                seams.extend((0..self.joints.len()).filter(|&k| self.joints[k].alive && (self.joints[k].a == i || self.joints[k].b == i) && (self.jpos(k) - at).len() < 0.45));
                self.plate_cut(i, at, 0.7);
            }
            true
        });
        beads.append(&mut self.acid.beads);
        self.acid.beads = beads;
        self.acid.eating = true;
        for k in seams {
            if !self.joints[k].alive { continue; }
            let n = self.parts[self.joints[k].a].name;
            self.cut_joint(k);
            self.say(format!("Acid ate through a clamp on the {}.", n.to_lowercase()), 2);
        }
        self.acid.eating = false;
        for i in burst { self.soda(i); }
        if self.acid.burn > 0.0 {
            self.acid.burn -= DT;
            self.suit -= 12.0 / SUIT_BURN * DT * self.armour();
            self.hurt = self.hurt.max(0.35);
            self.why = "Acid ate through your suit. Stay out of the way of the spout when you open a pipe.";
        }
    }
    fn splash(&mut self) {
        if self.acid.burn <= 0.0 { self.slip("Splashed with acid", 10); self.say("Acid on your suit. It burns until it is spent.", 2); }
        self.acid.burn = (self.acid.burn + SUIT_BURN).min(12.0);
        let p = self.eye;
        self.emit("splash", p, 1.0);
    }
}
