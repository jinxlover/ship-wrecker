//! Liquid nitrogen in pipes. Sunlight boils it. With a way out that empties the pipe; with no way out it bursts it.
//!
//! Closed valves divide the pipes into sections. What a section does depends on three things: whether the sun is on
//! it, whether a tank feeds it, and whether gas can leave through a vent or an open end. An open end freezes over in
//! the shade, so it empties nothing by itself: it is one more way out, like a vent, for when the sun arrives.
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
/// Metres of lit pipe one vent or open end can keep up with, and kPa a second for each metre past that.
const VENT: f32 = 3.2;
const CROWD: f32 = 28.0;
/// Share of the ways out that is left behind each full pipe between here and the nearest one: gas has to push past it.
const CHOKE: f32 = 0.3;
/// How far a burst shoves and dents things, in metres.
const REACH: f32 = 3.5;
/// Seconds for fully lit pipe to boil dry.
const BOIL: f32 = 16.0;
/// Pressure at which a tank's own relief lifts and its load starts to go.
const RELIEF: f32 = 500.0;
/// Share of a tank lost each second for each metre of lit pipe it feeds.
const FEED_LOSS: f32 = 0.004;
/// Seconds of full sun a tank's lagging soaks up before it starts to boil, and seconds to boil away after that.
const LAG: f32 = 80.0;
const TANK_BOIL: f32 = 150.0;
/// Share of a pipe's liquid that is lost when it is cut wet. The rest freezes at the cut and stays.
const SPILL: f32 = 0.3;
/// The most suit that bursts and jets can take together within two seconds.
const WORST: f32 = 45.0;
/// What is left of a tank's price when it is empty.
const SHELL: f32 = 0.25;

/// Pipes joined through open valves, and the ways gas can get out of them.
#[derive(Default, Clone, Debug)]
pub struct Section { pub pipes: Vec<usize>, pub tanks: Vec<usize>, pub vents: Vec<usize>, pub ends: Vec<usize> }
impl Section {
    pub fn shut_in(&self) -> bool { self.tanks.is_empty() && self.vents.is_empty() && self.ends.is_empty() }
}

impl Game {
    /// The pipe in a set that will let go first: the longest one with the sun on it. Every warning names this one.
    fn weak(&self, s: &Section) -> Option<usize> { s.pipes.iter().copied().filter(|&i| self.wet(i)).max_by(|&a, &b| { let k = |i: usize| self.run_len(i) + if self.parts[i].sun > 0.05 { 100.0 } else { 0.0 }; k(a).total_cmp(&k(b)) }) }
    /// What to call a pipe. The three short ones go by the number of their tank.
    fn pipe_name(&self, i: usize) -> String { let p = &self.parts[i]; if p.name == "Tank spur" { format!("tank {} spur", p.param[0]) } else { p.name.to_lowercase() } }
    /// The full pipes that gas from each pipe in a set must push past on its way to each way out.
    fn paths(&self, s: &Section) -> Vec<Vec<(usize, usize, Option<usize>)>> {
        let starts = s.vents.iter().copied().map(|v| (v, None)).chain(s.ends.iter().map(|&k| { let j = &self.joints[k]; let i = if s.pipes.contains(&j.a) || self.parts[j.a].role == Role::ColdValve && self.parts[j.a].on { j.a } else { j.b }; (i, None) }));
        starts.map(|(from, by): (usize, Option<usize>)| {
            let mut best = vec![(from, 0usize, by)];
            let mut at = 0;
            // pipes run in a row with short branches, so the first way found to a pipe is the only one
            while at < best.len() {
                let (i, n, by) = best[at];
                at += 1;
                let (n, by) = if self.wet(i) { (n + 1, by.or(Some(i))) } else { (n, by) };
                for j in self.joints.iter().filter(|j| j.alive && j.line == Line::Cold && (j.a == i || j.b == i)) {
                    let k = if j.a == i { j.b } else { j.a };
                    if best.iter().any(|b| b.0 == k) || !(self.parts[k].role == Role::ColdLine || self.parts[k].role == Role::ColdValve && self.parts[k].on) { continue; }
                    best.push((k, n, by));
                }
            }
            best
        }).collect()
    }
    /// Metres of lit pipe the ways out can carry for one pipe, and the full pipe to dry first: the one next to the nearest of them.
    fn way_out(&self, i: usize, paths: &[Vec<(usize, usize, Option<usize>)>]) -> (f32, Option<usize>) {
        let to = || paths.iter().filter_map(|p| p.iter().find(|x| x.0 == i));
        // of two ways as good as each other, name the one that can be reached without opening the hull
        let near = to().min_by_key(|x| (x.1, x.2.is_some_and(|k| self.parts[k].param[1] > 0.5)));
        (near.map_or(0.0, |x| VENT * paths.len() as f32 * CHOKE.powi(x.1 as i32)), near.and_then(|x| x.2))
    }
    /// A full pipe in the shade that holds back the gas of one in the sun.
    fn plug(&self, i: usize, s: &Section) -> Option<usize> { self.way_out(i, &self.paths(s)).1.filter(|&k| self.parts[k].sun < 0.03) }
    /// What would help a line whose pressure is climbing: only things that can still be done.
    fn remedy(&self, s: &Section) -> String {
        let (mut help, mut best) = ("Shade it".to_string(), 0u8);
        for j in self.joints.iter().filter(|j| j.alive && j.line == Line::Cold) {
            for (a, n) in [(j.a, j.b), (j.b, j.a)] {
                if self.parts[n].on || !(s.pipes.contains(&a) || (self.parts[a].role == Role::ColdValve && self.parts[a].on && self.joints.iter().any(|q| q.alive && q.line == Line::Cold && (q.a == a && s.pipes.contains(&q.b) || q.b == a && s.pipes.contains(&q.a))))) { continue; }
                match self.parts[n].role {
                    Role::ColdVent => return if self.parts[n].param[0] < 1.5 { "Open the bow vent or shade it" } else { "Open the stern vent or shade it" }.into(),
                    // name the valve that leads to a way out. The one to the loading line leads nowhere until that line is cut open
                    Role::ColdValve => {
                        let on = self.joints.iter().filter(|q| q.alive && q.line == Line::Cold && (q.a == n || q.b == n)).map(|q| if q.a == n { q.b } else { q.a }).any(|k| self.parts[k].role == Role::ColdLine && !s.pipes.contains(&k) && { let f = self.section(k); f.tanks.is_empty() && !f.shut_in() });
                        if !(on || best == 0 && (self.parts[n].param[0] < 2.5 || self.parts[a].name == "Loading line")) || best > on as u8 { continue; }
                        if let Some(t) = self.cold_use(n) { help = format!("{t} or shade it"); best = 1 + on as u8; }
                    }
                    _ => {}
                }
            }
        }
        if help == "Shade it" { if let Some(k) = self.weak(s).and_then(|i| self.plug(i, s)) { help = format!("Shade it, and dry the {} first", self.pipe_name(k)); } }
        help
    }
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
    /// True if something solid other than pipework stands between two points.
    fn walled(&self, from: V3, to: V3) -> bool {
        let (d, far) = ((to - from).norm(), (to - from).len() - 0.35);
        self.parts.iter().any(|p| {
            if !p.alive || matches!(p.role, Role::ColdLine | Role::ColdValve | Role::ColdVent | Role::TankValve) { return false; }
            let b = &self.bodies[p.body];
            let pq = b.rot.mul(p.rot);
            let (lo, ld) = (pq.inv(from - b.at(p.pos)), pq.inv(d));
            p.prims.iter().any(|q| q.ray(q.rot.inv(lo - q.pos), q.rot.inv(ld)).is_some_and(|h| h.0 < far))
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
        if gone > 0.0 { self.draining = Some(i); }
    }
    /// The line closest to bursting: its name, its pressure and what would help.
    pub fn cold_worst(&self) -> Option<(String, f32, String)> {
        let i = self.climbing.iter().copied().filter(|&i| self.wet(i)).max_by(|&a, &b| self.parts[a].kpa.total_cmp(&self.parts[b].kpa))?;
        let s = self.section(i);
        Some((self.pipe_name(self.weak(&s)?), self.parts[i].kpa, self.remedy(&s)))
    }
    fn warn_cold(&mut self, s: String, kind: u8) { if self.time > self.cold_said { self.cold_said = self.time + 25.0; self.say(s, kind); } }
    /// Liquid let loose at a point: a jet of gas that shoves, hurts by pressure, and fills a closed room.
    fn flash(&mut self, at: V3, kpa: f32, inside: Option<usize>) {
        self.emit("flash", at, (kpa / BURST).clamp(0.15, 1.0));
        let d = (self.eye - at).len();
        // steel in between takes it instead
        let behind = d > 0.6 && self.walled(self.eye, at);
        if d < 6.0 && !behind {
            let f = 1.0 - d / 6.0;
            let hard = ((kpa - REST) / (BURST - REST)).clamp(0.0, 1.0);
            // several lines can let go together: the suit takes only so much of it
            if self.time > self.cold_hurt.0 { self.cold_hurt = (self.time + 2.0, 0.0); }
            let dmg = ((12.0 + 33.0 * hard) * (0.35 + 0.65 * f)).min(WORST - self.cold_hurt.1);
            self.cold_hurt.1 += dmg;
            self.hit(dmg, "A cold pipe let go beside you and the suit failed. Dry the pipes in the sun, with a vent open, before you cut them.");
            self.vel += (self.eye - at).norm() * (2.0 + 6.0 * hard) * f;
        }
        // a room with a hole in it does not fill
        if let Some(r) = inside.filter(|&r| !self.leaks.iter().any(|l| l.room as usize == r)) {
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
        // an open tank valve holds the same liquid as the pipe behind it
        let behind = |i: usize| if self.parts[i].role == Role::TankValve && self.parts[i].on { self.joints.iter().filter(|q| q.alive && q.line == Line::Cold).find_map(|q| if q.a == i && self.wet(q.b) { Some(q.b) } else if q.b == i && self.wet(q.a) { Some(q.a) } else { None }) } else { None };
        let i = [j.a, j.b].into_iter().chain([j.a, j.b].into_iter().filter_map(behind)).filter(|&i| self.wet(i)).max_by(|&a, &b| self.parts[a].kpa.total_cmp(&self.parts[b].kpa))?;
        Some((self.parts[i].kpa, [j.a, j.b].into_iter().find_map(|i| self.spill_room(i))))
    }
    /// The state of the full pipe at a seam, for the words under the crosshair.
    pub fn cold_seam(&self, k: usize) -> Option<String> { let j = &self.joints[k]; [j.a, j.b].into_iter().filter(|&i| self.wet(i)).max_by(|&a, &b| self.parts[a].kpa.total_cmp(&self.parts[b].kpa)).and_then(|i| self.cold_note(i)) }
    pub fn cold_cut(&mut self, at: V3, was: (f32, Option<usize>)) {
        self.slip_each("Cut a pipe with liquid in it", 15);
        // the cold shock splits the pipe that was cut, and part of the line goes overboard
        let near = (0..self.parts.len()).filter(|&i| self.wet(i)).map(|i| ({ let b = &self.bodies[self.parts[i].body]; self.parts[i].sdf(b.rot.inv(at - b.pos)).0 }, i)).min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, i)) = near.filter(|n| n.0 < 1.5) {
            let half = self.parts[i].value * 0.5;
            self.parts[i].value -= half;
            self.lost += half;
            self.parts[i].content *= 1.0 - SPILL;
        }
        self.flash(at, was.0, was.1);
        self.say("That pipe still held liquid. It split and lost half its price. Dry a pipe before you cut it.", 2);
    }
    fn burst(&mut self, i: usize) {
        // it lets go where the sun is
        let q = self.parts[i].prims.iter().max_by(|a, b| a.half.z.total_cmp(&b.half.z)).copied().unwrap();
        let at = self.world(i, q.pos);
        let (body, room, name) = (self.parts[i].body, self.spill_room(i), self.pipe_name(i));
        self.slip_each("Burst a pipe", 20);
        self.lost += self.parts[i].value;
        let at = self.tear(i).unwrap_or(at);
        self.nets();
        self.rebuild(body, at);
        self.say(format!("The {name} burst. The sun was on it and its gas could not get out fast enough."), 2);
        // a hard shove and dented steel around it, but no fire: nothing here burns
        for k in 0..self.parts.len() {
            let d = (self.ppos(k) - at).len();
            if !self.parts[k].alive || d >= REACH { continue; }
            let l = self.parts[k].value * if self.parts[k].bay == Bay::Vault { 0.5 } else { 0.25 } * (1.0 - d / REACH);
            self.parts[k].value -= l;
            self.lost += l;
        }
        for b in self.bodies.iter_mut().filter(|b| b.alive && !b.fixed) {
            let (d, l) = ((b.pos - at).norm(), (b.pos - at).len());
            if l < REACH { b.vel += d * (4.0 * (1.0 - l / REACH) * (300.0 / b.mass).min(1.5)); }
        }
        self.shake = 1.0;
        self.flash(at, BURST, room);
    }
    /// Tear a pipe in two where it is held least. The ends come out of their collars and the stubs stay in their clamps.
    /// Pipes with a bend in them are too short for that and go to pieces.
    fn tear(&mut self, i: usize) -> Option<V3> {
        const GAP: f32 = 0.24;
        let (g, one) = (self.parts[i].prims[0], self.parts[i].prims.len() == 1);
        let (u, h) = (g.rot.rot(Z), g.half.z);
        let mut held: Vec<f32> = self.joints.iter().filter(|j| j.alive && j.line != Line::Cold).flat_map(|j| j.on).filter(|o| o.0 == i).map(|o| (o.1 - g.pos).dot(u).clamp(-h, h)).collect();
        held.extend([0.4 - h, h - 0.4]);
        held.sort_by(f32::total_cmp);
        let (wide, mid) = held.windows(2).map(|w| (w[1] - w[0], (w[0] + w[1]) * 0.5)).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
        if !one || wide < GAP * 2.0 { self.drop_part(i); return None; }
        for k in self.grid.links[i].clone() { if self.joints[k].line == Line::Cold { self.joints[k].alive = false; if self.joints[k].hot > 0.0 { self.warm_seam(k); } } }
        let at = self.world(i, g.pos + u * mid);
        let n = self.parts.len();
        let mut shift = [ZERO; 2];
        for (s, (z0, z1)) in [(-h, mid - GAP), (mid + GAP, h)].into_iter().enumerate() {
            let mut p = self.parts[i].clone();
            shift[s] = g.pos + u * ((z0 + z1) * 0.5);
            p.prims[0].half.z = (z1 - z0) * 0.5;
            p.prims[0].pos = ZERO;
            p.pos += p.rot.rot(shift[s]);
            p.half = p.prims[0].bound();
            p.radius = p.prims[0].radius();
            p.mass *= (z1 - z0) / (h * 2.0);
            (p.name, p.role, p.value, p.content, p.kpa, p.on) = ("Burst pipe", Role::Plain, 0.0, 0.0, 0.0, false);
            p.burnt[5 - s] = true;
            self.parts.push(p);
            self.dirty.push(n + s);
        }
        let fix = |k: &mut usize, l: &mut V3| if *k == i { let s = ((*l - g.pos).dot(u) > mid) as usize; *l -= shift[s]; *k = n + s; };
        for j in self.joints.iter_mut().filter(|j| j.alive) { for s in 0..2 { fix(&mut j.on[s].0, &mut j.on[s].1); } (j.a, j.b) = (j.on[0].0, j.on[1].0); }
        for t in &mut self.tethers { for e in [&mut t.a, &mut t.b] { if let End::Part(k, l) = e { fix(k, l); } } }
        if let Some(End::Part(k, l)) = &mut self.pending { fix(k, l); }
        if let Some((k, l, _)) = &mut self.grab { fix(k, l); }
        self.file_part(n);
        self.file_part(n + 1);
        self.relink(i, &[n, n + 1]);
        self.drop_part(i);
        Some(at)
    }
    /// Where collars weep gas because the pressure behind them is past half way to a burst: place, and how close, from 0 to 1.
    pub fn weeping(&self) -> Vec<(V3, f32)> {
        self.climbing.iter().copied().filter(|&i| self.wet(i) && self.parts[i].kpa > BURST * 0.5).flat_map(|i| {
            let g = self.parts[i].prims.iter().max_by(|a, b| a.half.z.total_cmp(&b.half.z)).copied().unwrap();
            let f = (self.parts[i].kpa / BURST * 2.0 - 1.0).clamp(0.0, 1.0);
            [-1.0f32, 1.0].map(|s| (self.world(i, g.pos + g.rot.rot(Z * (s * (g.half.z - 0.12)))), f))
        }).collect()
    }
    pub fn cold(&mut self) {
        self.climbing.clear();
        self.gas.clear();
        self.draining = None;
        if !self.icy { return; }
        self.cold_tick = self.cold_tick.wrapping_add(1);
        let slot = self.cold_tick as usize % 15;
        for i in (0..self.parts.len()).filter(|i| i % 15 == slot) {
            if self.parts[i].alive && matches!(self.parts[i].role, Role::ColdLine | Role::ColdTank) { self.parts[i].sun = self.sun_on(i); }
        }
        let mut done = vec![false; self.parts.len()];
        let mut hot = vec![];
        for from in 0..self.parts.len() {
            if done[from] || !self.parts[from].alive || self.parts[from].role != Role::ColdLine { continue; }
            let s = self.section(from);
            for &i in &s.pipes { done[i] = true; }
            if let Some(shut) = self.boil(&s) { hot.push((shut, s)); }
        }
        // a pipe on its way to a burst is named before anything else is said: once, again if the way to help it changes, and once more past half way
        if hot.is_empty() { if self.time > self.cold_warned { self.cold_told.clear(); } } else { self.cold_warned = self.time + 20.0; }
        hot.sort_by_key(|h| !h.0);
        for (shut, s) in &hot {
            let Some(i) = self.weak(s) else { continue };
            let (n, help) = (self.pipe_name(i), self.remedy(s));
            let help = if help.contains("stern vent") { "Open the stern vent in the pump room, or shade it".into() } else { help };
            let half = self.parts[i].kpa > BURST * 0.5;
            let t = if *shut { format!("Sun is on the {n} and it is shut in. {help}.") } else if self.plug(i, s).is_some() { format!("The {n} is boiling behind a full pipe. {help}.") } else { format!("Too much pipe in the sun for the ways out. {help}.") };
            if self.cold_told.iter().any(|q| q.0 == t && (q.1 || !half)) { continue; }
            self.cold_told.retain(|q| q.0 != t);
            self.cold_told.push((t.clone(), half));
            self.cold_said = self.cold_said.max(self.time + 5.0);
            self.say(t, 1);
        }
        for i in 0..self.parts.len() {
            if !self.parts[i].alive || self.parts[i].role != Role::ColdTank || self.parts[i].content <= 0.0 { continue; }
            // a tank keeps the heat its lagging has soaked up in `kpa`, from 0 to 1
            let sun = self.parts[i].sun;
            let soak = self.parts[i].kpa;
            self.parts[i].kpa = (soak + if sun > 0.05 { (0.3 + 0.7 * sun) * DT / LAG } else { -DT / 60.0 }).clamp(0.0, 1.0);
            if soak < 0.5 && self.parts[i].kpa >= 0.5 { let n = self.parts[i].param[0]; self.say(format!("Tank {n} is warming in the sun. Shade it or send it to the Vault soon."), 1); }
            if self.parts[i].kpa >= 1.0 {
                if soak < 1.0 { let n = self.parts[i].param[0]; self.say(format!("Tank {n} is boiling away in the sun. Shade it or send it to the Vault."), 1); let p = self.ppos(i); self.emit("alarm", p, 0.7); }
                self.drain_tank(i, sun * DT / TANK_BOIL);
                if sun > 0.05 && !self.loose(i) { let at = self.world(i, Y * (self.parts[i].half.y + 0.3)); self.gas.push((at, Y, 0.3 + 0.5 * sun)); }
            }
        }
    }
    /// One step for one set of joined pipes. They share one pressure, but each dries only by the light that reaches it.
    /// Says whether the pressure is climbing, and if so whether the set is shut in.
    fn boil(&mut self, s: &Section) -> Option<bool> {
        let fed = !s.tanks.is_empty();
        if fed { for &i in &s.pipes { let p = &mut self.parts[i]; p.content = (p.content + 0.5 * DT).min(1.0); } }
        let wet: Vec<usize> = s.pipes.iter().copied().filter(|&i| self.wet(i)).collect();
        if wet.is_empty() { for &i in &s.pipes { self.parts[i].kpa = 0.0; } return None; }
        let len: f32 = wet.iter().map(|&i| self.run_len(i)).sum();
        let lit: f32 = wet.iter().map(|&i| self.run_len(i) * self.parts[i].sun).sum();
        let mut kpa = wet.iter().map(|&i| self.parts[i].kpa).fold(0.0, f32::max);
        let ways = s.vents.len() + s.ends.len();
        let ease = |k: f32, to: f32, rate: f32| if k > to { (k - rate * DT).max(to) } else { (k + rate * DT).min(to) };
        let hottest = |g: &Game| g.weak(s).unwrap_or(wet[0]);
        let (mut up, mut dried) = (false, None);
        if fed && !s.ends.is_empty() {
            // the tank pushes, so this end cannot freeze over
            for &t in &s.tanks { self.drain_tank(t, DT / 45.0); }
            let at = self.jpos(s.ends[0]);
            let d = (at - self.ppos(hottest(self))).norm();
            self.gas.push((at, d, 1.0));
            let n = self.parts[s.tanks[0]].param[0];
            self.warn_cold(format!("Tank {n} is running out through an open pipe. Shut its valve."), 2);
            kpa = ease(kpa, 0.0, 900.0);
        } else if fed {
            // gas backs up into the tank first; its relief opens a few seconds later and the load starts to go
            if lit > 0.05 {
                let n = self.parts[s.tanks[0]].param[0];
                self.warn_cold(format!("Sun is on a pipe that tank {n} feeds. Shut tank valve {n} or its load boils away."), 1);
                kpa = ease(kpa, RELIEF, (RELIEF - REST) / 10.0);
                if kpa >= RELIEF { for &t in &s.tanks { self.drain_tank(t, lit * FEED_LOSS * DT / s.tanks.len() as f32); } }
            } else { kpa = ease(kpa, REST, 100.0); }
        } else {
            if ways > 0 {
                for &i in &wet {
                    let p = &mut self.parts[i];
                    if p.sun < 0.03 { continue; }
                    // steel carries some heat along a pipe that is only partly lit
                    p.content -= (0.25 + 0.75 * p.sun) / BOIL * DT;
                    if p.content < 0.02 { p.content = 0.0; p.kpa = 0.0; if self.run_len(i) > 1.0 { dried = Some(i); } }
                }
                // each pipe has only what is left of a way out behind the full pipes in between
                let used: f32 = if lit > 0.0 { let p = self.paths(s); wet.iter().filter(|&&i| self.parts[i].sun > 0.0).map(|&i| self.run_len(i) * self.parts[i].sun / self.way_out(i, &p).0.max(0.02)).sum() } else { 0.0 };
                let over = lit * (1.0 - 1.0 / used.max(1.0));
                if over > 0.0 { kpa += over * CROWD * DT; up = true; } else { kpa = ease(kpa, if s.vents.is_empty() { 0.0 } else { 120.0 } + 60.0 * lit, 150.0); }
                if lit > 0.05 {
                    let k = (lit / VENT / ways as f32).clamp(0.2, 1.0);
                    for &e in &s.ends { let at = self.jpos(e); let d = (at - self.ppos(hottest(self))).norm(); self.gas.push((at, d, k)); }
                    for &v in &s.vents { for (at, d) in self.vent_mouth(v) { self.gas.push((at, d, k)); } }
                }
            } else if lit > 0.05 { kpa += CLIMB * (lit / len / 0.4).min(1.0) * DT; up = true; } else { kpa = ease(kpa, REST, 30.0); }
        }
        for &i in &s.pipes { let w = self.wet(i); self.parts[i].kpa = if w { kpa } else { 0.0 }; }
        if let Some(i) = dried {
            let (n, at) = (self.pipe_name(i), self.ppos(i));
            let left = wet.iter().any(|&k| self.wet(k) && self.parts[k].sun < 0.03 && self.run_len(k) > 1.0);
            self.say(format!("The {n} is dry. Safe to cut.{}", if left { " Pipe still in the shade is not." } else { "" }), 3);
            self.emit("done", at, 1.0);
        }
        if !up { return None; }
        let i = hottest(self);
        let still: Vec<usize> = wet.iter().copied().filter(|&k| self.wet(k)).collect();
        self.climbing.extend(still);
        if self.climbing.is_empty() { return None; }
        let at = self.ppos(i);
        let k = kpa / BURST;
        if k > 0.35 && self.time % (2.4 - 1.8 * k) < DT { self.emit("creak", at, k); }
        if k > 0.72 && self.time % 0.7 < DT { self.emit("alarm", at, k); }
        if kpa >= BURST { self.burst(i); return None; }
        (s.shut_in() || kpa > 700.0).then_some(s.shut_in())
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
            Role::ColdTank => if p.content <= 0.0 { "Empty".into() } else if p.kpa >= 1.0 && p.sun > 0.05 { format!("{}% full, boiling away in the sun", pc(p.content)) } else if p.kpa > 0.2 && p.sun > 0.05 { format!("{}% full, warming in the sun", pc(p.content)) } else { format!("{}% full", pc(p.content)) },
            Role::ColdLine if p.content <= 0.0 => "Dry, safe to cut".into(),
            Role::ColdLine => {
                let s = self.section(i);
                let lit = if s.shut_in() { s.pipes.iter().any(|&k| self.wet(k) && self.parts[k].sun > 0.02) } else { p.sun > 0.02 };
                let off = || format!("Boiling off{}, {}% left, {:.0} kPa", self.plug(i, &s).map_or(String::new(), |k| format!(" past the full {}", self.pipe_name(k))), pc(p.content), p.kpa);
                if !s.tanks.is_empty() { format!("Full, fed by tank {}. Shut its valve", self.parts[s.tanks[0]].param[0]) }
                else if !s.vents.is_empty() { if lit { off() } else { format!("{}% full, vent open. Needs sun", pc(p.content)) } }
                else if !s.ends.is_empty() { if lit { off() } else { format!("{}% full, end frozen over. Needs sun", pc(p.content)) } }
                else if lit { format!("Shut in, in the sun, {:.0} kPa. Open a way out", p.kpa) }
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
        let next: Vec<usize> = self.joints.iter().filter(|j| j.alive && j.line == Line::Cold && (j.a == i || j.b == i)).map(|j| if j.a == i { j.b } else { j.a }).filter(|&k| self.parts[k].role == Role::ColdLine).collect();
        // a tank fills any dry pipe it is opened to
        let refill = on && next.iter().any(|&k| { let s = self.section(k); !s.tanks.is_empty() && s.pipes.iter().any(|&q| !self.wet(q)) });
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
            (_, true) if refill => ("Open. The tank is filling a dry pipe. It is not safe to cut now.".into(), 1),
            (Role::TankValve, true) => (format!("Tank {n} is open to the pipes."), 1),
            (_, true) if fed => ("Open, but a tank still feeds this pipe. It will not dry.".into(), 1),
            (Role::ColdVent, true) => ("Vent open. Sunlight can dry the pipes now, the one nearest the vent first.".into(), 3),
            (_, true) => (if shut { "Open. Both pipes are still shut in.".into() } else { "Open. The two lines are joined.".to_string() }, if shut { 1 } else { 3 }),
            (_, false) => (if shut { "Shut. A pipe with liquid in it now has no way out.".into() } else { "Shut.".to_string() }, if shut { 1 } else { 0 }),
        };
        self.say(t, k);
    }
}
