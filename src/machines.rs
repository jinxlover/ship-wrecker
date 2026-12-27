//! Machines still running: old plant that repeats one cycle, driven by gas pressure that outlasts the shift.
//!
//! The safe order is the real one: stop it, pin it, bleed the pressure behind it. A stop is not a lock, because the
//! valve leaks and the machine creeps on. All machines share one beat and never drift out of step with each other.
use crate::math::*;
use crate::ships::*;
use crate::sim::*;

/// Seconds in one beat.
pub const BEAT: f32 = 12.0;
/// A pin is driven by hand, so it needs the player close.
pub const PIN_RANGE: f32 = 2.6;
/// Below this a bottle can no longer move anything.
pub const EMPTY: f32 = 0.02;

/// How a mover travels, from where it was built (0) to the far end of its path (1).
#[derive(Clone, Copy, Debug)]
pub enum Path { Slide(V3), Swing { pivot: V3, axis: V3, angle: f32, arm: f32 } }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Run {
    Running,
    /// The handle has been pulled; it runs on while it loses speed.
    Slowing,
    /// Stopped, but leaking past the valve.
    Creeping,
    Pinned,
    /// Broken by a careless cut. It will never move again.
    Wrecked,
}
/// What the author of a ship says about a machine.
#[derive(Clone)]
pub struct Plan {
    pub name: &'static str,
    /// Mishaps: cut while live, and struck by it.
    pub broke: &'static str, pub struck: &'static str, pub why: &'static str,
    pub movers: Vec<usize>,
    /// Fixed parts that hold or drive it. Cutting one while the machine is live tears it out.
    pub holds: Vec<usize>,
    pub path: Path,
    /// Second in the beat and place on the path. Stretches of under half a second are slammed, the rest are eased.
    pub keys: &'static [(f32, f32)],
    /// Where on the path the pin fits, and how far either side it still goes in, in metres.
    pub mark: f32, pub notch: f32,
    /// Seconds it takes to stop, and how fast it leaks onward, in metres a second.
    pub slow: f32, pub creep: f32,
    pub stop: usize, pub pin: usize, pub bottle: usize,
    /// Where the bottle is, for one that stands apart from the rest. Said after its number.
    pub apart: &'static str,
}
pub struct Machine {
    pub plan: Plan, pub run: Run,
    /// Its own place in the beat, and its speed: 1 is normal.
    pub t: f32, pub rate: f32,
    /// Everything it sweeps through, as boxes.
    pub reach: Vec<(V3, V3)>,
    /// Seconds it is behind the beat after being started again. It makes this up slowly while it runs.
    pub lag: f32,
    base: Vec<(V3, Q)>, seams: Vec<usize>, calm: f32, knocked: bool, batted: Vec<usize>, torn: bool,
}

impl Path {
    /// Length in metres, measured at the far end of an arm.
    pub fn len(&self) -> f32 { match self { Path::Slide(d) => d.len(), Path::Swing { angle, arm, .. } => (angle * arm).abs() } }
    pub fn at(&self, p: V3, q: Q, s: f32) -> (V3, Q) {
        match *self {
            Path::Slide(d) => (p + d * s, q),
            Path::Swing { pivot, axis, angle, .. } => { let r = Q::axis(axis, angle * s); (pivot + r.rot(p - pivot), r.mul(q).norm()) }
        }
    }
}
impl Plan {
    /// Place on the path at a second of the beat.
    pub fn place(&self, t: f32) -> f32 {
        let t = t.rem_euclid(BEAT);
        let k = self.keys.partition_point(|k| k.0 <= t).clamp(1, self.keys.len() - 1);
        let (a, b) = (self.keys[k - 1], self.keys[k]);
        let u = ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
        mix(a.1, b.1, if b.0 - a.0 < 0.5 { u * u } else { u * u * (3.0 - 2.0 * u) })
    }
    /// If it rests at this second, the second it next moves.
    fn rest(&self, t: f32) -> Option<f32> {
        let k = self.keys.partition_point(|k| k.0 <= t).clamp(1, self.keys.len() - 1);
        (self.keys[k - 1].1 == self.keys[k].1).then(|| self.keys[k].0)
    }
    /// Metres a second at normal speed.
    pub fn speed(&self, t: f32) -> f32 { (self.place(t + 0.01) - self.place(t)).abs() * 100.0 * self.path.len() }
}
impl Machine {
    pub fn place(&self) -> f32 { self.plan.place(self.t) }
    /// The pointer is in the notch.
    pub fn lined_up(&self) -> bool { (self.place() - self.plan.mark).abs() * self.plan.path.len() <= self.plan.notch }
    pub fn moving(&self) -> bool { matches!(self.run, Run::Running | Run::Slowing) }
    /// Seconds until a running machine next moves. 0 while it is moving.
    pub fn due(&self) -> f32 {
        let mut n = 0.0;
        while let (Some(t), true) = (self.plan.rest((self.t + n) % BEAT), n < BEAT) { n += (t - (self.t + n) % BEAT).max(1e-3); }
        n
    }
    /// The stroke it is in or makes next: seconds until it starts, and its top speed in metres a second.
    fn stroke(&self) -> (f32, f32) {
        let n = self.due();
        let from = self.t + n + 0.01;
        let top = (0..80).map(|k| from + k as f32 * 0.05).take_while(|&t| self.plan.rest(t % BEAT).is_none()).map(|t| self.plan.speed(t)).fold(0.0, f32::max);
        (n, top)
    }
    /// Seconds of creeping until the pin fits.
    fn wait(&self) -> f32 { ((self.place() - self.plan.mark).abs() * self.plan.path.len() - self.plan.notch).max(0.0) / self.plan.creep }
    /// A creeping machine that is still on its way to the notch.
    fn coming(&self) -> bool { let d = |t: f32| (self.plan.place(t) - self.plan.mark).abs(); d(self.t + 0.02) < d(self.t) }
    pub fn owns(&self, i: usize) -> bool { let p = &self.plan; p.movers.contains(&i) || p.holds.contains(&i) || i == p.stop || i == p.pin }
    pub fn in_reach(&self, p: V3, pad: f32) -> bool { self.reach.iter().any(|(c, h)| { let d = (p - *c).abs() - *h; d.x < pad && d.y < pad && d.z < pad }) }
}

impl Game {
    pub fn load_machines(&mut self, plans: Vec<Plan>) {
        self.fling = None;
        self.machines = plans.into_iter().map(|plan| {
            let base: Vec<(V3, Q)> = plan.movers.iter().map(|&i| (self.parts[i].pos, self.parts[i].rot)).collect();
            let seams = (0..self.joints.len()).filter(|&k| plan.movers.contains(&self.joints[k].a) || plan.movers.contains(&self.joints[k].b)).collect();
            let mut reach = vec![];
            // a slide sweeps one long box; a swing is followed in short steps
            let n = if matches!(plan.path, Path::Slide(_)) { 1 } else { 12 };
            for (&i, &(bp, bq)) in plan.movers.iter().zip(&base) {
                for q in &self.parts[i].prims {
                    let ends: Vec<(V3, V3)> = (0..=n).map(|k| {
                        let (p, r) = plan.path.at(bp, bq, k as f32 / n as f32);
                        let r2 = r.mul(q.rot);
                        let h = r2.rot(X).abs() * q.half.x + r2.rot(Y).abs() * q.half.y + r2.rot(Z).abs() * q.half.z;
                        let c = p + r.rot(q.pos);
                        (c - h, c + h)
                    }).collect();
                    for w in ends.windows(2) { let (lo, hi) = (w[0].0.min(w[1].0), w[0].1.max(w[1].1)); reach.push(((lo + hi) * 0.5, (hi - lo) * 0.5)); }
                }
            }
            Machine { plan, run: Run::Running, t: self.time % BEAT, rate: 1.0, reach, lag: 0.0, base, seams, calm: 0.0, knocked: false, batted: vec![], torn: false }
        }).collect();
        for m in 0..self.machines.len() { self.set_place(m); }
    }
    /// Pressure left in the bottle behind a machine.
    pub fn pressure(&self, m: usize) -> f32 { let p = &self.parts[self.machines[m].plan.bottle]; if p.alive { p.content } else { 0.0 } }
    /// Safe to work on: pinned with nothing behind it, or already broken.
    pub fn dead(&self, m: usize) -> bool { match self.machines[m].run { Run::Wrecked => true, Run::Pinned => self.pressure(m) <= EMPTY, _ => false } }
    /// The machine whose live reach a point is in.
    pub fn reached(&self, p: V3, pad: f32) -> Option<usize> { (0..self.machines.len()).find(|&m| !matches!(self.machines[m].run, Run::Pinned | Run::Wrecked) && self.machines[m].in_reach(p, pad)) }
    /// Part of a machine that was torn loose. No work order pays for it.
    pub fn ruined(&self, i: usize) -> bool { self.machine_of(i).is_some_and(|m| self.machines[m].torn) }
    /// The machine a part belongs to.
    pub fn machine_of(&self, i: usize) -> Option<usize> { self.machines.iter().position(|m| m.owns(i)) }

    /// Everything the pressure of a bottle reaches. Pumps have a check valve, so it stops there.
    fn piped(&self, bottle: usize) -> Vec<usize> {
        let mut seen = vec![bottle];
        let mut k = 0;
        while k < seen.len() {
            let i = seen[k];
            k += 1;
            if self.parts[i].role == Role::Pump { continue; }
            for j in self.joints.iter().filter(|j| j.alive && j.line == Line::Gas && (j.a == i || j.b == i)) {
                let o = if j.a == i { j.b } else { j.a };
                if self.parts[o].alive && !seen.contains(&o) { seen.push(o); }
            }
        }
        seen
    }
    /// The bottle still holding pressure behind a part.
    pub fn charged(&self, i: usize) -> Option<usize> {
        if self.machines.is_empty() || self.parts[i].role == Role::Pump { return None; }
        (0..self.parts.len()).find(|&b| self.parts[b].role == Role::Bottle && self.parts[b].alive && self.parts[b].content > EMPTY && self.piped(b).contains(&i))
    }
    pub fn filling(&self, bottle: usize) -> bool { self.piped(bottle).iter().any(|&i| self.parts[i].role == Role::Pump && self.powered(i) && !self.loose(i)) }

    /// Move a machine's parts, and the seams that ride on it, to its place in the beat.
    fn set_place(&mut self, m: usize) {
        let mc = &self.machines[m];
        let s = mc.place();
        for (&i, &(bp, bq)) in mc.plan.movers.iter().zip(&mc.base) {
            if self.parts[i].alive && self.bodies[self.parts[i].body].fixed { let (p, q) = mc.plan.path.at(bp, bq, s); self.parts[i].pos = p; self.parts[i].rot = q; }
        }
        for &k in &mc.seams {
            let j = &mut self.joints[k];
            if !j.alive { continue; }
            let a = !mc.plan.movers.contains(&j.a) as usize;
            let (i, lp, lq) = j.on[a];
            let p = &self.parts[i];
            j.pos = p.pos + p.rot.rot(lp);
            j.rot = p.rot.mul(lq);
            // the other half slides along whatever carries it
            let o = j.on[1 - a].0;
            if !mc.plan.movers.contains(&o) { let f = &self.parts[o]; j.on[1 - a] = (o, f.rot.inv(j.pos - f.pos), f.rot.conj().mul(j.rot)); }
        }
    }
    pub fn run_machines(&mut self) {
        if self.machines.is_empty() { return; }
        let play = self.phase == Phase::Play;
        let beat = self.time % BEAT;
        for m in 0..self.machines.len() {
            if self.machines[m].run == Run::Wrecked { continue; }
            // something else pulled it off the ship
            let gone = |i: usize| !self.parts[i].alive || self.loose(i);
            let p = &self.machines[m].plan;
            // the valve is part of the handle, so a handle or pin that leaves on its plate takes the machine with it
            if p.movers.iter().any(|&i| gone(i)) || !self.dead(m) && (gone(p.stop) || gone(p.pin)) { if !play {} else if self.dead(m) { self.machines[m].run = Run::Wrecked; } else { self.tear(m); } continue; }
            let mc = &mut self.machines[m];
            mc.calm = (mc.calm - DT).max(0.0);
            let was = mc.t;
            let p = &mc.plan;
            match mc.run {
                Run::Running if mc.lag == 0.0 => mc.t = beat,
                Run::Running => {
                    mc.rate = (mc.rate + DT / p.slow).min(1.0);
                    mc.t = (mc.t + DT * mc.rate * (1.0 + 0.25 * mc.lag.signum())) % BEAT;
                    mc.lag = (beat - mc.t + BEAT * 1.5).rem_euclid(BEAT) - BEAT * 0.5;
                    if mc.lag.abs() < DT * 0.5 { mc.lag = 0.0; mc.t = beat; }
                }
                Run::Slowing => {
                    mc.rate = (mc.rate - DT / p.slow).max(0.0);
                    mc.t = (mc.t + DT * mc.rate) % BEAT;
                    if mc.rate <= 0.0 { mc.run = Run::Creeping; }
                }
                Run::Creeping => {
                    if let Some(t) = p.rest(mc.t) { mc.t = t % BEAT; }
                    mc.t = (mc.t + DT * (p.creep / p.speed(mc.t).max(1e-3)).min(1.0)) % BEAT;
                }
                _ => {}
            }
            if mc.t == was { continue; }
            let (a, b, len, at) = (p.place(was), p.place(mc.t), p.path.len(), p.movers[0]);
            let moved = (b - a).abs() * len;
            // each move is announced just before it starts, and heard when it ends
            // and only in a shift: behind the menu they run silent, like every other ship
            let cue = if play && mc.run == Run::Running { p.keys.windows(2).find_map(|w| {
                if w[0].1 == w[1].1 { return None; }
                let hit = |t: f32| (mc.t - t).rem_euclid(BEAT) < (mc.t - was).rem_euclid(BEAT).min(0.1);
                // a blow is announced earlier than a slow move, so two machines about to start together are heard apart
                if hit(w[0].0 - if w[1].0 - w[0].0 < 0.5 { 1.3 } else { 0.8 }) { Some(("hiss", 1.0)) } else if hit(w[0].0) && w[1].0 - w[0].0 > 0.5 { Some(("ram", w[1].0 - w[0].0)) } else if hit(w[1].0) { Some(if w[1].0 - w[0].0 < 0.5 { ("slam", len) } else { ("seat", 1.0) }) } else { None }
            }) } else { None };
            let big = mc.plan.creep * 12.0;
            self.set_place(m);
            if let Some((n, k)) = cue { let at = self.ppos(at); self.emit_k(n, at, k * if n == "ram" { 1.0 } else { big }, m as u8); }
            if play && moved > 0.0 { self.strike(m, a, b); }
        }
        if !play { return; }
        for b in 0..self.parts.len() {
            if self.parts[b].role != Role::Bottle || !self.parts[b].alive || self.parts[b].content <= 0.0 { continue; }
            if self.loose(b) && self.parts[b].content > EMPTY { let at = self.ppos(b); self.burst(b, at); continue; }
            let (fill, open, kit) = (self.filling(b), self.parts[b].on, self.kit());
            let p = &mut self.parts[b];
            let was = p.content;
            if open { p.content = if fill { (p.content - 0.2 * DT * kit).max(0.5) } else { (p.content - 0.24 * DT * kit).max(0.0) }; } else if fill { p.content = (p.content + 0.1 * DT).min(1.0); }
            if (was * 20.0) as i32 != (p.content * 20.0) as i32 { p.param[0] = p.content; self.dirty.push(b); }
            if was > EMPTY && self.parts[b].content <= EMPTY { self.bled(b); }
        }
    }
    /// The bottle has just emptied: every machine on it knocks once against its pin and is dead.
    fn bled(&mut self, b: usize) {
        let mut names = vec![];
        for m in 0..self.machines.len() {
            if self.machines[m].plan.bottle != b || self.machines[m].run != Run::Pinned || self.machines[m].knocked { continue; }
            self.machines[m].knocked = true;
            names.push(self.machines[m].plan.name);
            let (h, at) = (self.machines[m].plan.stop, self.ppos(self.machines[m].plan.movers[0]));
            self.parts[h].label = "DEAD";
            self.dirty.push(h);
            self.emit("knock", at, 1.0);
        }
        if !names.is_empty() { let s = names.join(" and the "); let at = self.eye; self.emit("done", at, 1.0); self.say(format!("Bottle empty. The {s} {} dead. Safe to cut.", if names.len() > 1 { "are" } else { "is" }), 3); }
    }

    // ---- what a machine hits ----
    fn strike(&mut self, m: usize, a: f32, b: f32) {
        const RAD: f32 = 0.42;
        let mc = &self.machines[m];
        let (path, name) = (mc.plan.path, mc.plan.name);
        let movers = mc.plan.movers.clone();
        // velocity of the machine where it meets a point
        let vel = |p: V3| match path { Path::Slide(d) => d * ((b - a) / DT), Path::Swing { pivot, axis, angle, .. } => axis.cross(p - pivot) * (angle * (b - a) / DT) };
        for &i in &movers {
            let p = &self.parts[i];
            if (self.eye - p.pos).len() > p.radius + RAD { continue; }
            let (d, n) = p.sdf(self.eye);
            if d >= RAD { continue; }
            let go = vel(self.eye);
            let sp = go.len();
            self.eye += n * (RAD - d).min(0.25);
            if sp > 0.8 && go.dot(n) > 0.0 {
                // slower than the speed at which a wall would hurt, so one mistake is paid for once
                self.vel = go.limit(6.0) + n * 1.5;
                if self.machines[m].calm <= 0.0 {
                    let (s, why) = (self.machines[m].plan.struck, self.machines[m].plan.why);
                    self.slip(s, 10);
                    // thrown out of one machine into the next: that second blow is a glancing one
                    let again = self.machines.iter().any(|q| q.calm > 0.0);
                    self.hit(if again { 15.0 } else { (9.0 + sp * 5.0).clamp(15.0, 45.0) }, why);
                    self.say(format!("The {name} hit you. Stop it and pin it before you go into its reach."), 2);
                    let at = self.eye; self.emit("struck", at, 1.0);
                    // one hit a beat: a drawer that comes back may push, but not hurt again
                    self.machines[m].calm = BEAT;
                }
            }
            // caught against something solid: thrown out sideways
            let other = |g: &Game, e: V3, all: bool| g.parts.iter().enumerate().filter(|(k, q)| q.alive && g.bodies[q.body].fixed && (all || !movers.contains(k)) && (e - q.pos).len() < q.radius + 0.6).map(|(_, q)| q.sdf(e).0).fold(9.0f32, f32::min);
            if self.fling.is_none() && other(self, self.eye, false) < 0.25 {
                let ax = if go.len() > 1e-3 { go.norm() } else { n };
                let u = if ax.y.abs() > 0.8 { X } else { Y }.off(ax).norm();
                let w = ax.cross(u);
                let way = (1..=20).flat_map(|k| (0..8).map(move |q| (k as f32 * 0.2, q as f32 * std::f32::consts::FRAC_PI_4))).map(|(r, t)| self.eye + (u * t.cos() + w * t.sin()) * r)
                    .find(|&e| other(self, e, true) > 0.45 && !self.machines[m].in_reach(e, 0.1));
                if let Some(e) = way { self.fling = Some((e, 24)); }
            }
        }
        if (b - a).abs() * path.len() / DT < 0.8 { return; }
        // salvage left lying in the way
        let mut pts = vec![];
        for k in 0..self.parts.len() {
            if !self.parts[k].alive || !self.loose(k) || self.intake.iter().any(|n| n.body == self.parts[k].body) { continue; }
            let c = self.ppos(k);
            for &i in &movers {
                if (c - self.parts[i].pos).len() > self.parts[i].radius + self.parts[k].radius { continue; }
                let (kp, kq) = self.pose(k);
                let touch = self.parts[k].prims.iter().any(|q| { q.samples(&mut pts); pts.iter().any(|l| self.parts[i].sdf(kp + kq.rot(q.pos + q.rot.rot(*l))).0 < 0.0) });
                if !touch { continue; }
                let go = vel(c);
                let body = self.parts[k].body;
                self.bodies[body].vel = go.limit(6.0);
                let src = self.parts[k].src;
                if !self.machines[m].batted.contains(&src) {
                    self.machines[m].batted.push(src);
                    self.slip("Left salvage in a machine's reach", 5);
                    self.say(format!("The {name} batted a loose piece and damaged it."), 2);
                    self.emit("clank", c, 60.0);
                    let ids: Vec<usize> = (0..self.parts.len()).filter(|&q| self.parts[q].alive && self.parts[q].body == body).collect();
                    self.spoil(&ids, 0.75);
                }
                break;
            }
        }
    }
    fn spoil(&mut self, ids: &[usize], keep: f32) { for &i in ids { let l = self.parts[i].value * (1.0 - keep); self.parts[i].value -= l; self.lost += l; } }

    // ---- cutting ----
    /// A seam has just parted.
    pub fn machine_seam(&mut self, k: usize, at: V3) {
        if self.machines.is_empty() { return; }
        let (a, b) = (self.joints[k].a, self.joints[k].b);
        if self.joints[k].line == Line::Gas {
            for i in [a, b] { if let Some(c) = self.charged(i) { self.burst(c, at); } }
        }
        self.machine_hurt(&[a, b]);
    }
    /// A part has been cut in two; the new half belongs to the same machine.
    pub fn machine_split(&mut self, i: usize, n: usize) {
        for m in &mut self.machines { if m.plan.holds.contains(&i) { m.plan.holds.push(n); } }
        self.machine_hurt(&[i]);
    }
    fn machine_hurt(&mut self, ids: &[usize]) { for m in 0..self.machines.len() { if !self.dead(m) && ids.iter().any(|&i| self.machines[m].owns(i)) { self.tear(m); } } }
    fn wreck(&mut self, m: usize) {
        let mc = &mut self.machines[m];
        mc.run = Run::Wrecked;
        mc.torn = true;
        let (name, h, movers) = (mc.plan.broke, mc.plan.stop, [&mc.plan.movers[..], &mc.plan.holds[..]].concat());
        self.slip(name, 20);
        // it wrenches what holds it as well
        self.spoil(&movers, 0.4);
        self.parts[h].label = "BROKEN";
        self.dirty.push(h);
    }
    /// Cut loose while still under pressure: it tears itself out of the ship.
    fn tear(&mut self, m: usize) {
        self.wreck(m);
        let mc = &self.machines[m];
        let (name, movers, seams, path) = (mc.plan.name, mc.plan.movers.clone(), mc.seams.clone(), mc.plan.path);
        let at = self.ppos(movers[0]);
        let go = match path { Path::Slide(d) => d.norm(), Path::Swing { axis, angle, pivot, .. } => (axis.cross(at - pivot) * angle).norm() };
        for k in seams {
            let j = &mut self.joints[k];
            if !j.alive || (movers.contains(&j.a) && movers.contains(&j.b)) { continue; }
            j.alive = false; j.hot = 1.0;
        }
        self.nets();
        self.rebuild(0, at);
        for &i in &movers { let b = self.parts[i].body; if !self.bodies[b].fixed { self.bodies[b].vel = go * 3.5; self.bodies[b].w = self.rng.dir() * 0.6; } }
        self.emit("tear", at, 1.0);
        self.shake = self.shake.max(0.8);
        self.say(format!("The {name} was still live and tore itself loose. Stop it, pin it and bleed its bottle before you cut."), 2);
        let near = movers.iter().any(|&i| self.parts[i].alive && (self.ppos(i) - self.eye).len() < self.parts[i].radius + 2.5);
        if near { self.hit(25.0, "A live machine tore loose beside you and the suit failed. Stop, pin and bleed it before you cut."); }
    }
    /// Pressure let out the wrong way. Every machine behind it that is not pinned is ruined where it stands.
    fn burst(&mut self, b: usize, at: V3) {
        self.parts[b].content = 0.0;
        self.parts[b].param[0] = 0.0;
        self.dirty.push(b);
        self.slip("Cut a pressure line", 20);
        self.emit("burst", at, 1.0);
        self.say("That line was under pressure. Pin its machines and bleed the bottle first.", 2);
        if (self.eye - at).len() < 7.0 { self.hit(25.0, "A pressure line burst beside you and the suit failed. Bleed the bottle before you cut its pipes."); self.vel += (self.eye - at).norm() * 5.0; }
        for m in 0..self.machines.len() {
            if self.machines[m].plan.bottle == b && !matches!(self.machines[m].run, Run::Pinned | Run::Wrecked) { self.wreck(m); }
        }
        self.bled(b);
    }

    // ---- controls ----
    pub fn machine_use(&self, i: usize) -> Option<String> {
        match self.parts[i].role {
            Role::Stop => { let m = self.machines.iter().find(|m| m.plan.stop == i)?; let n = m.plan.name; match m.run { Run::Running => Some(format!("Stop the {n}")), Run::Creeping => Some(format!("Let the {n} run again")), _ => None } }
            Role::Pin => {
                let m = self.machines.iter().find(|m| m.plan.pin == i)?;
                if m.run != Run::Creeping || !m.lined_up() { return None; }
                Some(if self.aim.t > PIN_RANGE { "Get closer to drive the pin".into() } else { format!("Drive the {} pin", m.plan.name) })
            }
            Role::Bottle if self.parts[i].content > EMPTY && !self.parts[i].on && self.pinned(i) => Some(format!("Bleed bottle {}", self.parts[i].label)),
            _ => None,
        }
    }
    /// How a live machine stands and what it needs next, in words. Empty once it is dead.
    pub fn standing(&self, m: usize) -> String {
        if self.dead(m) { return String::new(); }
        let mc = &self.machines[m];
        let (n, b) = (mc.plan.name, self.parts[mc.plan.bottle].label);
        match mc.run {
            Run::Running => format!("The {n} is running. Stop it, pin it, then bleed bottle {b}"),
            Run::Slowing => format!("The {n} is stopping"),
            Run::Creeping if mc.lined_up() => format!("The {n} is on its mark. Drive its pin"),
            Run::Creeping if mc.coming() => match mc.wait().ceil() { s if s <= 15.0 => format!("The {n} creeps to its mark in {s:.0} s. Wait for it"), s => format!("The {n} is {s:.0} s from its mark. Let it run, then stop it nearer") },
            Run::Creeping => format!("The {n} has crept off its mark. Let it run, then stop it again"),
            _ => format!("The {n} is pinned, still under pressure. Bleed bottle {b}{}", mc.plan.apart),
        }
    }
    /// What the display says about a part of a machine or a bottle.
    pub fn machine_note(&self, i: usize) -> String {
        let p = &self.parts[i];
        if p.role == Role::Bottle && p.content > EMPTY {
            return if !self.pinned(i) { format!("Valve locked. Pin the {} first", self.unpinned(i)) }
                else if !p.on { "Its machines are pinned. Bleed it".into() }
                else if self.filling(i) { "The pump fills it as fast as it empties. Open the breaker".into() } else { "Emptying".into() };
        }
        self.machine_of(i).map_or(String::new(), |m| self.standing(m))
    }
    /// What cutting these seams would do to a live machine: name the machine, or say 5 for a charged bottle.
    pub fn machine_risk(&self, seams: &[usize]) -> Option<(u8, String)> {
        if self.machines.is_empty() || seams.is_empty() { return None; }
        let ends = || seams.iter().filter(|&&k| self.joints[k].alive).flat_map(|&k| [self.joints[k].a, self.joints[k].b]);
        if let Some(m) = (0..self.machines.len()).find(|&m| !self.dead(m) && ends().any(|i| self.machines[m].owns(i))) { return Some((4, self.standing(m))); }
        let gas = "Line under pressure. Pin its machines, then bleed the bottle";
        if seams.iter().any(|&k| { let j = &self.joints[k]; j.alive && j.line == Line::Gas && (self.charged(j.a).is_some() || self.charged(j.b).is_some()) }) { return Some((5, gas.into())); }
        // the last clamp of whatever a machine, its handle or its bottle stands on
        fn root(g: &mut [usize], mut i: usize) -> usize { while g[i] != i { g[i] = g[g[i]]; i = g[i]; } i }
        let mut grp: Vec<usize> = (0..self.parts.len()).collect();
        for (k, j) in self.joints.iter().enumerate() { if j.alive && !seams.contains(&k) { let (x, y) = (root(&mut grp, j.a), root(&mut grp, j.b)); grp[x] = y; } }
        let held: Vec<usize> = (0..self.parts.len()).filter(|&i| self.parts[i].anchor && self.parts[i].alive && !self.loose(i)).map(|i| root(&mut grp, i)).collect();
        let mut frees = |i: usize| self.parts[i].alive && !self.loose(i) && !held.contains(&root(&mut grp, i));
        for m in 0..self.machines.len() {
            if self.dead(m) { continue; }
            let p = &self.machines[m].plan;
            if frees(p.stop) || frees(p.pin) || p.movers.iter().any(|&i| frees(i)) { return Some((4, format!("This frees a live machine. {}", self.standing(m)))); }
        }
        (0..self.parts.len()).any(|b| self.parts[b].role == Role::Bottle && self.parts[b].content > EMPTY && frees(b)).then(|| (5, gas.into()))
    }
    /// Splitting a plate that carries a live handle or pin may take it off with one half.
    pub fn carries(&self, i: usize) -> Option<usize> {
        (0..self.machines.len()).find(|&m| !self.dead(m) && self.joints.iter().any(|j| { let p = &self.machines[m].plan; j.alive && [(j.a, j.b), (j.b, j.a)].iter().any(|&(x, y)| x == i && (y == p.stop || y == p.pin)) }))
    }
    /// Whose reach the player floats in, and how long they have. Where reaches overlap it names the one to fear:
    /// the hardest stroke of those that come within a few seconds, or else the next to move.
    pub fn machine_near(&self) -> String {
        let fear = |mc: &Machine| { let (n, top) = if mc.run == Run::Running { mc.stroke() } else { (BEAT, 0.0) }; if n < 3.5 { 100.0 + top } else { -n } };
        let Some(mc) = self.machines.iter().filter(|mc| !matches!(mc.run, Run::Pinned | Run::Wrecked) && mc.in_reach(self.eye, 0.5)).max_by(|a, b| fear(a).total_cmp(&fear(b))) else { return String::new() };
        format!("In reach of the {}. {}", mc.plan.name, if mc.run != Run::Running { "Not pinned".into() } else { match mc.due() { d if d > 0.0 => format!("Moves in {:.0}\u{a0}s", d.ceil()), _ => "Moving now".into() } })
    }
    pub fn machine_press(&mut self, i: usize) {
        let at = self.ppos(i);
        match self.parts[i].role {
            Role::Stop => {
                let Some(m) = self.machines.iter().position(|m| m.plan.stop == i) else { return };
                let n = self.machines[m].plan.name;
                self.emit("lever", at, 1.0);
                if self.machines[m].run == Run::Running {
                    self.machines[m].run = Run::Slowing;
                    self.parts[i].on = true;
                    self.say(format!("The {n} is stopping. It will creep, so pin it while the mark lines up."), 0);
                } else {
                    let beat = self.time % BEAT;
                    let mc = &mut self.machines[m];
                    mc.run = Run::Running;
                    mc.lag = (beat - mc.t + BEAT * 1.5).rem_euclid(BEAT) - BEAT * 0.5;
                    self.parts[i].on = false;
                    self.emit_k("hiss", at, 1.0, m as u8);
                    self.say(format!("The {n} is running again."), 1);
                }
            }
            Role::Pin => {
                let Some(m) = self.machines.iter().position(|m| m.plan.pin == i) else { return };
                if self.aim.t > PIN_RANGE || self.machines[m].run != Run::Creeping || !self.machines[m].lined_up() { return; }
                let mc = &self.machines[m];
                let (n, b) = (mc.plan.name, mc.plan.bottle);
                self.machines[m].run = Run::Pinned;
                self.parts[i].on = true;
                self.emit("pin", at, 1.0);
                let h = self.machines[m].plan.stop;
                self.parts[h].label = "PINNED";
                self.dirty.push(h);
                let all = self.pinned(b);
                self.say(if self.pressure(m) <= EMPTY { format!("The {n} is pinned and dead. Safe to cut.") } else if all { format!("The {n} is pinned. Bleed its bottle next.") } else { format!("The {n} is pinned. Its bottle drives another machine; pin that too.") }, 3);
            }
            Role::Bottle => {
                if !self.pinned(i) { return; }
                self.parts[i].on = true;
                self.emit("vent", at, 1.0);
                if self.filling(i) { self.say("The pump fills it as fast as it empties. Open the breaker.", 1); } else { self.say("Bleeding the bottle.", 0); }
            }
            _ => {}
        }
    }
    fn unpinned(&self, bottle: usize) -> String { self.machines.iter().filter(|m| m.plan.bottle == bottle && !matches!(m.run, Run::Pinned | Run::Wrecked)).map(|m| m.plan.name).collect::<Vec<_>>().join(" and the ") }
    /// Every machine on a bottle is held.
    fn pinned(&self, bottle: usize) -> bool { self.machines.iter().filter(|m| m.plan.bottle == bottle).all(|m| matches!(m.run, Run::Pinned | Run::Wrecked)) }
    /// Levers swing and pins slide home as they are used. The model is redrawn from `param[1]`.
    pub fn machine_controls(&mut self) {
        // the flags on the console: 0 run, 1 stop, 2 pin, 3 dead, 4 broken, five to a digit
        if let Some(i) = self.parts.iter().position(|p| p.alive && p.name == "Hammer console") {
            let code = (0..self.machines.len()).rev().fold(0.0, |a, m| a * 5.0 + match self.machines[m].run { Run::Running => 0.0, Run::Slowing | Run::Creeping => 1.0, Run::Wrecked => 4.0, Run::Pinned => if self.dead(m) { 3.0 } else { 2.0 } });
            if self.parts[i].param[1] != code { self.parts[i].param[1] = code; self.dirty.push(i); }
        }
        for m in 0..self.machines.len() {
            for i in [self.machines[m].plan.stop, self.machines[m].plan.pin] {
                let p = &mut self.parts[i];
                let want = p.on as i32 as f32;
                if p.alive && p.open != want { p.open += (want - p.open).clamp(-5.0 * DT, 5.0 * DT); p.param[1] = p.open; self.dirty.push(i); }
            }
        }
    }
    /// Counts for the display: machines not pinned, and bottles still holding pressure.
    pub fn machine_count(&self) -> [usize; 2] {
        [self.machines.iter().filter(|m| !matches!(m.run, Run::Pinned | Run::Wrecked)).count(), self.parts.iter().filter(|p| p.alive && p.role == Role::Bottle && p.content > EMPTY).count()]
    }
    /// The bottles still to bleed, by number, once few enough are left to name.
    pub fn to_bleed(&self) -> String {
        let left: Vec<usize> = (0..self.parts.len()).filter(|&i| { let p = &self.parts[i]; p.alive && p.role == Role::Bottle && p.content > EMPTY }).collect();
        let name = |i: usize| format!("{}{}", self.parts[i].label, self.machines.iter().find(|m| m.plan.bottle == i).map_or("", |m| m.plan.apart));
        if left.len() > 2 { return String::new(); }
        format!("{} {}", if left.len() == 1 { "bottle" } else { "bottles" }, left.iter().map(|&i| name(i)).collect::<Vec<_>>().join(" and "))
    }
    /// The machines still to pin, by name.
    pub fn to_pin(&self) -> String { self.machines.iter().filter(|m| !matches!(m.run, Run::Pinned | Run::Wrecked)).map(|m| m.plan.name).collect::<Vec<_>>().join(", ") }
    /// How a part's machine stands: 0 none or dead, 1 running, 2 stopped but not pinned, 3 pinned but still under pressure.
    pub fn machine_state(&self, i: usize) -> u8 {
        match self.machine_of(i) { Some(m) if !self.dead(m) => match self.machines[m].run { Run::Pinned => 3, Run::Creeping | Run::Slowing => 2, _ => 1 }, _ => 0 }
    }
}
