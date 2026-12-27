//! STAND-IN. Machines still running: stop, pin, bleed.
//!
//! The rule belongs to the ship Patient Hammer and is written down in its design file. That code was not on any branch when this
//! was needed, so this is the smallest version that plays the same way. When the real one lands, this file goes.
//!
//! Every machine repeats one 12 second beat. Pull its handle and it runs on a little, halts, then creeps off its mark.
//! Drive its pin while it is still on the mark. With the breaker open and every machine on a bottle pinned, bleed the bottle. Then it is dead.
use crate::math::*;
use crate::ships::*;
use crate::sim::*;

pub const BEAT: f32 = 12.0;
/// How a machine moves, in the ship's frame, as its place goes from 0 to 1.
#[derive(Clone, Copy, Debug)]
pub enum Path { Slide(V3), Turn(V3, f32) }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State { Run, Halt, Wait, Pinned, Dead, Torn }
#[derive(Clone, Debug)]
pub struct Machine {
    pub name: &'static str, pub part: usize, pub handle: usize, pub pin: usize, pub bottle: usize,
    /// Parts that carry it. Cut one while the machine is not dead and it tears out.
    pub holds: Vec<usize>,
    pub path: Path,
    /// Second of the beat, and the place it is in then.
    pub keys: &'static [(f32, f32)],
    /// Goes round and round: place 1 is place 0 again.
    pub round: bool,
    /// Place of the mark, how far off it the pin still goes in, seconds it runs on for, and seconds it takes to creep out of the notch.
    pub mark: f32, pub notch: f32, pub coast: f32, pub creep: f32,
    pub state: State, pub at: f32, pub speed: f32,
    t: f32, since: f32, hit: f32, way: f32, home: (V3, Q), grip: (V3, V3),
    /// Mishap names, so each machine is counted by itself.
    pub struck: &'static str, pub torn: &'static str,
}
impl Machine {
    #[allow(clippy::too_many_arguments)]
    pub fn new(name: &'static str, part: usize, handle: usize, pin: usize, bottle: usize, holds: Vec<usize>, path: Path, keys: &'static [(f32, f32)], round: bool, [mark, notch, coast, creep]: [f32; 4], struck: &'static str, torn: &'static str) -> Machine {
        Machine { name, part, handle, pin, bottle, holds, path, keys, round, mark, notch, coast, creep, state: State::Run, at: mark, speed: 0.0, t: 0.0, since: 0.0, hit: 0.0, way: 0.0, home: (ZERO, QI), grip: (ZERO, ZERO), struck, torn }
    }
    pub fn place(&self, t: f32) -> f32 {
        let t = t.rem_euclid(BEAT);
        for w in self.keys.windows(2) { if t <= w[1].0 { let k = (t - w[0].0) / (w[1].0 - w[0].0); return mix(w[0].1, w[1].1, if self.keys.len() > 2 { k * k * (3.0 - 2.0 * k) } else { k }); } }
        self.keys[self.keys.len() - 1].1
    }
    /// Where it would halt if its handle were pulled at this moment.
    pub fn lands(&self, clock: f32) -> f32 { self.place(clock + self.coast * 0.5) }
    /// How far it stands off its mark, with a sign.
    pub fn off(&self) -> f32 { let d = self.at - self.mark; if self.round { (d + 0.5).rem_euclid(1.0) - 0.5 } else { d } }
    pub fn marked(&self) -> bool { self.off().abs() <= self.notch }
    pub fn moving(&self) -> bool { matches!(self.state, State::Run | State::Halt | State::Wait) }
    /// Where the machine stands at a place, given where it stands on its mark.
    pub fn pose(&self, home: (V3, Q), at: f32) -> (V3, Q) {
        match self.path { Path::Slide(d) => (home.0 + d * (at - self.mark), home.1), Path::Turn(a, r) => (home.0, Q::axis(a, r * (at - self.mark)).mul(home.1)) }
    }
}

impl Game {
    /// Called when a ship is loaded: remember where everything stands at its mark, then set the line going.
    pub fn machines_ready(&mut self) {
        let clock = self.time;
        for m in &mut self.machines {
            m.home = (self.parts[m.part].pos, self.parts[m.part].rot);
            m.grip = (self.parts[m.handle].pos, self.parts[m.pin].pos);
            m.t = clock;
            m.at = m.place(clock);
        }
        for m in 0..self.machines.len() { let b = self.machines[m].bottle; self.parts[b].content = 1.0; self.pose_machine(m); }
    }
    fn pose_machine(&mut self, k: usize) {
        let m = &self.machines[k];
        let (p, q) = m.pose(m.home, m.at);
        let (i, h, n, g) = (m.part, m.handle, m.pin, m.grip);
        // the handle stands out when pulled, and the pin goes home when driven
        let out = |g: V3, r: Q, d: f32| g + r.rot(Z) * d;
        let (pulled, driven) = (m.state != State::Run && m.state != State::Wait, matches!(m.state, State::Pinned | State::Dead));
        self.parts[i].pos = p;
        self.parts[i].rot = q;
        if self.bodies[self.parts[h].body].fixed { self.parts[h].pos = out(g.0, self.parts[h].rot, if pulled { 0.12 } else { 0.0 }); }
        if self.bodies[self.parts[n].body].fixed { self.parts[n].pos = out(g.1, self.parts[n].rot, if driven { -0.12 } else { 0.0 }); }
    }
    /// Cutting this part now would let a machine go, or burst a bottle.
    pub fn machine_risk(&self, i: usize) -> bool {
        self.machines.iter().any(|m| !matches!(m.state, State::Dead | State::Torn) && (i == m.part || i == m.handle || i == m.pin || m.holds.contains(&i)) || (i == m.bottle && self.parts[i].alive && self.parts[i].content > 0.0))
    }
    pub fn pumping(&self) -> bool { self.parts.iter().enumerate().any(|(i, p)| p.alive && p.role == Role::Breaker && self.powered(i)) }
    pub fn machines(&mut self) {
        let clock = self.time;
        for k in 0..self.machines.len() {
            let m = &mut self.machines[k];
            m.hit = (m.hit - DT).max(0.0);
            if !m.moving() { m.speed = 0.0; continue; }
            let was = m.at;
            m.since += DT;
            match m.state {
                State::Run => { m.t = clock; m.at = m.place(clock); }
                State::Halt => {
                    let run = 1.0 - m.since / m.coast;
                    if run > 0.0 { m.t += DT * run; m.at = m.place(m.t); }
                    else {
                        // the shut valve leaks, so it goes on the way it was going to go, and back again from the end of its run
                        if m.way == 0.0 { m.way = (1..240).map(|i| m.place(m.t + i as f32 * 0.05) - m.place(m.t)).find(|d| d.abs() > 0.01).unwrap_or(1.0).signum(); }
                        m.at += m.way * m.notch / m.creep * DT;
                        if m.round { m.at = m.at.rem_euclid(1.0); }
                        else if !(0.0..=1.0).contains(&m.at) { m.at = m.at.clamp(0.0, 1.0); m.way = -m.way; }
                    }
                }
                // it picks up again only when the beat comes round to where it stands
                _ => { let d = m.place(clock) - m.at; let d = if m.round { (d + 0.5).rem_euclid(1.0) - 0.5 } else { d }; if d.abs() < 0.02 { m.state = State::Run; } }
            }
            let d = m.at - was;
            m.speed = (if m.round { (d + 0.5).rem_euclid(1.0) - 0.5 } else { d }) / DT;
            let (part, start) = (m.part, m.state == State::Run && m.speed.abs() > 0.02 && ((was - m.place(clock - DT * 2.0)).abs() < 1e-5));
            self.pose_machine(k);
            if start { let p = self.ppos(part); self.emit_k("machine", p, 1.0, k as u8); }
            // a hiss of air a second before anything that was still starts to move
            let m = &self.machines[k];
            if m.state == State::Run && (m.place(clock) - m.place(clock + 0.9)).abs() < 1e-5 && (m.place(clock) - m.place(clock + 0.9 + DT * 3.0)).abs() >= 1e-5 && (m.place(clock) - m.place(clock + 0.9 + DT * 2.0)).abs() < 1e-5 { let p = self.ppos(m.part); self.emit_k("hiss", p, 1.0, k as u8); }
            if self.machines[k].speed != 0.0 { self.strike(k); }
        }
    }
    /// How fast the skin of machine `k` moves at a point.
    fn sweeping(&self, k: usize, w: V3) -> V3 {
        let m = &self.machines[k];
        match m.path { Path::Slide(d) => d * m.speed, Path::Turn(a, r) => (a * (r * m.speed)).cross(w - self.ppos(m.part)) }
    }
    fn strike(&mut self, k: usize) {
        let part = self.machines[k].part;
        let (d, n) = self.parts[part].sdf(self.eye);
        let go = self.sweeping(k, self.eye - n * d);
        if d < 0.47 && go.dot(n) > 0.35 {
            // creeping only pushes
            self.vel += n * (go.dot(n) - self.vel.dot(n)).max(0.0);
            self.eye += n * (0.44 - d).clamp(0.0, 0.2);
            if self.machines[k].hit <= 0.0 {
                self.machines[k].hit = 1.5;
                let s = go.len();
                self.slip(self.machines[k].struck, 10);
                self.hit((10.0 + s * 7.0).clamp(15.0, 45.0), "A running machine crushed your suit. Stay out of its reach until it is pinned.");
                self.vel += go.norm() * (s * 0.6 + 1.5);
                let at = self.eye;
                self.emit("clank", at, 60.0);
                self.say(format!("The {} hit you.", self.machines[k].name), 2);
            }
        }
        for i in 0..self.parts.len() {
            if !self.parts[i].alive || self.bodies[self.parts[i].body].fixed || self.intake.iter().any(|x| x.body == self.parts[i].body) { continue; }
            let p = self.ppos(i);
            let (d, n) = self.parts[part].sdf(p);
            if d > self.parts[i].half.x.min(self.parts[i].half.y).min(self.parts[i].half.z) + 0.1 { continue; }
            let go = self.sweeping(k, p);
            let b = self.parts[i].body;
            if go.len() < 0.4 || self.bodies[b].vel.dot(go.norm()) > go.len() { continue; }
            self.bodies[b].vel = go * 1.2 + n * 0.8;
            if self.machines[k].hit > 0.0 { continue; }
            self.machines[k].hit = 1.5;
            self.lost += self.parts[i].value * 0.25;
            self.parts[i].value *= 0.75;
            self.slip("Left salvage in a machine's reach", 5);
            self.emit("clank", p, 90.0);
            self.say(format!("The {} struck loose salvage. It lost value.", self.machines[k].name), 2);
        }
    }
    /// What E would do to a handle, a pin or a bottle.
    pub fn machine_use(&self, i: usize) -> Option<String> {
        for m in &self.machines {
            if m.state == State::Torn { continue; }
            if i == m.handle { return match m.state { State::Run | State::Wait => Some(format!("Stop the {}", m.name)), State::Halt => Some(format!("Let the {} run again", m.name)), _ => None }; }
            if i == m.pin { return match m.state { State::Run | State::Wait => Some(format!("Pin the {}. Stop it first", m.name)), State::Halt if m.marked() => Some(format!("Pin the {}", m.name)), State::Halt => Some(format!("The {} is off its mark", m.name)), _ => None }; }
        }
        if self.machines.iter().any(|m| m.bottle == i) && self.parts[i].content >= 1.0 {
            let on: Vec<_> = self.machines.iter().filter(|m| m.bottle == i && m.state != State::Torn).collect();
            return Some(format!("Bleed the bottle, {} of {} pinned", on.iter().filter(|m| m.state == State::Pinned).count(), on.len()));
        }
        None
    }
    pub fn press_machine(&mut self, i: usize) -> bool {
        if self.machine_use(i).is_none() { return false; }
        let at = self.ppos(i);
        for k in 0..self.machines.len() {
            let m = &mut self.machines[k];
            let name = m.name;
            if i == m.handle {
                m.since = 0.0;
                m.way = 0.0;
                let stop = m.state != State::Halt;
                m.state = if stop { State::Halt } else { State::Wait };
                if stop { m.t = self.time; }
                self.emit("valve", at, 1.0);
                self.say(if stop { format!("The {name} is stopping. It will creep, so pin it soon.") } else { format!("The {name} runs again when the beat comes round.") }, 1);
                self.pose_machine(k);
                return true;
            }
            if i == m.pin {
                if m.state == State::Halt && m.marked() && m.since > m.coast {
                    m.state = State::Pinned;
                    m.at = m.mark;
                    m.speed = 0.0;
                    self.emit("pin", at, 1.0);
                    self.say(format!("Pinned the {name}."), 3);
                    self.pose_machine(k);
                } else {
                    let why = if m.state != State::Halt { format!("Stop the {name} first.") } else if m.since <= m.coast { format!("The {name} is still running on.") } else { format!("The {name} is off its mark. Let it run and stop it again.") };
                    self.emit("deny", at, 1.0);
                    self.say(why, 1);
                }
                return true;
            }
        }
        if self.machines.iter().any(|m| m.bottle == i && !matches!(m.state, State::Pinned | State::Torn)) { self.emit("deny", at, 1.0); self.say("Pin every machine on this bottle first.", 1); }
        else if self.pumping() { self.emit("deny", at, 1.0); self.say("The pump fills it as fast as it empties. Open the breaker first.", 1); }
        else {
            self.parts[i].content = 0.0;
            self.emit("vent", at, 1.0);
            let mut names = vec![];
            for k in 0..self.machines.len() { if self.machines[k].bottle == i && self.machines[k].state == State::Pinned { self.machines[k].state = State::Dead; names.push(self.machines[k].name); let p = self.ppos(self.machines[k].part); self.emit("knock", p, 1.0); } }
            self.say(format!("Bottle empty. Dead: {}. Safe to cut.", names.join(", ")), 3);
        }
        true
    }
    /// A cut touched these parts. Anything still holding a live machine lets it go.
    pub fn machine_cut(&mut self, cut: &[usize]) {
        for k in 0..self.machines.len() {
            let m = &self.machines[k];
            if matches!(m.state, State::Dead | State::Torn) { continue; }
            if cut.iter().any(|i| *i == m.part || *i == m.handle || *i == m.pin || m.holds.contains(i)) { self.tear(k); }
        }
        for &i in cut {
            if self.parts[i].content <= 0.0 || !self.machines.iter().any(|m| m.bottle == i) { continue; }
            self.parts[i].content = 0.0;
            let at = self.ppos(i);
            self.slip("Burst a full bottle", 20);
            self.emit("burst", at, 1.0);
            self.say("That bottle was full. Bleed it before you cut it.", 2);
            if (self.eye - at).len() < 7.0 { self.hit(25.0, "A full pressure bottle burst and the suit failed. Bleed it before you cut."); self.vel += (self.eye - at).norm() * 5.0; }
            for k in 0..self.machines.len() { if self.machines[k].bottle == i && !matches!(self.machines[k].state, State::Dead | State::Torn) { self.tear(k); } }
        }
    }
    fn tear(&mut self, k: usize) {
        let m = &mut self.machines[k];
        m.state = State::Torn;
        let (part, name, slip, speed) = (m.part, m.name, m.torn, m.speed);
        let at = self.ppos(part);
        let go = match self.machines[k].path { Path::Slide(d) => d.norm() * (if speed < 0.0 { -1.0 } else { 1.0 }), Path::Turn(..) => (at - v(0.0, 0.0, at.z)).norm() };
        self.slip(slip, 20);
        self.lost += self.parts[part].value * 0.6;
        self.parts[part].value *= 0.4;
        while let Some(j) = (0..self.joints.len()).find(|&j| self.joints[j].alive && (self.joints[j].a == part || self.joints[j].b == part)) { self.cut_joint(j); }
        let b = self.parts[part].body;
        if !self.bodies[b].fixed { self.bodies[b].vel += (go + Y * 0.4) * 3.0; let w = self.rng.dir() * 0.8; self.bodies[b].w += w; }
        self.emit("burst", at, 1.0);
        self.shake = self.shake.max(0.6);
        self.say(format!("The {name} tore out. Pin and bleed a machine before you cut what holds it."), 2);
        if self.parts[part].sdf(self.bodies[b].rot.inv(self.eye - self.bodies[b].pos)).0 < 2.0 { self.hit(25.0, "A machine tore loose into you and the suit failed. Pin and bleed it before you cut."); }
    }
}
