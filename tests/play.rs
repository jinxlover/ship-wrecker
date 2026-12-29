//! A scripted player that finishes every ship the way a person would: flying, looking, clicking and pressing keys.
//! It only ever calls `key`, `look` and `step`. It reads the ship to decide what to do, but never moves anything itself.
mod common;
use common::{brake_wants, on_a_tank, pours, sdf};
use ship_wrecker::{charges::HEAT, machines::Run, melt::*, systems::DRAIN, math::*, ships::*, sim::*};
use std::collections::{BinaryHeap, HashMap, HashSet};

/// Anything that slides out of a doorway at the press of a key.
fn opens_up(p: &Part) -> bool { p.role == Role::Door || p.role == Role::Cover && p.hinge == 0 && p.slide != ZERO }
/// The red words a player would see: a bad bounce, or live power anywhere on the blade.
fn warned(g: &Game) -> bool { g.shown.as_ref().is_some_and(|w| w.bad) || g.marked.iter().any(|&k| hot_seam(g, k)) }
fn hot_seam(g: &Game, k: usize) -> bool { let j = &g.joints[k]; j.alive && j.line == Line::Power && g.powered(j.a) && g.powered(j.b) }
const CELL: f32 = 0.5;
type Cell = (i32, i32, i32);
fn cell(p: V3) -> Cell { ((p.x / CELL).round() as i32, (p.y / CELL).round() as i32, (p.z / CELL).round() as i32) }
fn spot(c: Cell) -> V3 { v(c.0 as f32 * CELL, c.1 as f32 * CELL, c.2 as f32 * CELL) }

struct Bot { g: Game, secs: f32, skip: HashMap<usize, u32>, rng: Rng, why: Vec<String>, slow: bool, /** Lets the metal freeze instead of pouring it. */ lazy: bool, missed: u32, again: f32 }
impl Bot {
    fn new(s: usize) -> Bot { Bot::seeded(s, 99) }
    fn seeded(s: usize, seed: u32) -> Bot { let mut g = Game::new(); g.start(s); Bot { g, secs: 0.0, skip: HashMap::new(), rng: Rng(std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(seed)), why: vec![], slow: false, lazy: false, missed: 0, again: 0.0 } }
    fn over(&self) -> bool { self.g.phase != Phase::Play }
    fn step(&mut self) { self.g.step(); self.secs += DT; self.g.ev.clear(); for (m, k) in std::mem::take(&mut self.g.msgs) { if k == 2 { self.why.push(format!("{:.0}s {m}", self.secs)); } } }
    fn tap(&mut self, k: u32) { self.g.key(k, true); self.step(); self.g.key(k, false); }
    fn stop(&mut self) { for k in 0..9 { self.g.key(k, false); } }
    /// Turn no faster than a brisk hand on a mouse. True once on target.
    fn turn(&mut self, p: V3) -> bool {
        let g = &mut self.g;
        let d = (p - g.eye).norm();
        let l = v(d.dot(g.right()), d.dot(g.up()), d.dot(g.fwd()));
        let (x, y) = (l.x.atan2(l.z), -(l.y.atan2((l.x * l.x + l.z * l.z).sqrt())));
        g.look(x.clamp(-0.12, 0.12), y.clamp(-0.12, 0.12));
        x.abs() < 0.01 && y.abs() < 0.01
    }
    /// Press the movement keys that bring the velocity towards what is wanted.
    fn drive(&mut self, want: V3) {
        let g = &mut self.g;
        // told that a bay is pulling: get out first, whatever else was going on
        let y = &g.bays[g.pull.bay];
        let want = if g.pull.warn > 0.0 && y.gap(g.eye) < 10.5 { y.dir * 5.0 } else { want };
        let e = want - g.vel;
        let k = 0.35;
        let (f, r, u) = (e.dot(g.fwd()), e.dot(g.right()), e.dot(g.up()));
        for (key, on) in [(0, f > k), (1, f < -k), (3, r > k), (2, r < -k), (4, u > k), (5, u < -k)] { g.key(key, on); }
        g.key(6, want.len() < 0.5 && g.vel.len() > 0.15);
    }
    fn hold(&mut self, at: V3) { let d = at - self.g.eye; self.drive(d.limit(1.5) * 1.2); }
    fn clear(&self, p: V3, seen: &mut HashMap<Cell, f32>) -> f32 {
        *seen.entry(cell(p)).or_insert_with(|| {
            let g = &self.g;
            for (c, h) in &g.yard { let d = p - *c; if d.x.abs() < h.x + 0.7 && d.y.abs() < h.y + 0.7 && d.z.abs() < h.z + 0.7 { return -1.0; } }
            for b in &g.bays { if b.gap(p) < 8.0 || b.solid(p).0 < 0.7 { return -1.0; } }
            if swept(g, p) { return -1.0; }
            // nobody flies through a machine that can still strike; one that is stopped and only creeping is just steel in the way
            if g.machines.iter().any(|m| !matches!(m.run, Run::Pinned | Run::Wrecked | Run::Creeping) && m.in_reach(p, 0.5)) { return -1.0; }
            let mut m = 9.0f32;
            for q in g.parts.iter().filter(|q| q.alive && !(opens_up(q) && !q.on)) { let b = &g.bodies[q.body]; if !b.fixed { continue; } let l = b.rot.inv(p - b.pos); if (l - q.pos).len() - q.radius < m { m = m.min(q.sdf(l).0); } }
            m
        })
    }
    /// Shortest way through open space and doorways, as a list of points.
    fn path(&self, to: V3) -> Option<Vec<V3>> {
        let mut seen = HashMap::new();
        let (a, z) = (cell(self.g.eye), cell(to));
        let est = |c: Cell| (spot(c) - spot(z)).len();
        // a place shut in on all sides is found out quickly from the far end
        if !self.g.machines.is_empty() {
            let (mut open, mut k) = (vec![z], 0);
            let mut met = HashSet::from([z]);
            while k < open.len() && open.len() < 8000 && !met.contains(&a) {
                let c = open[k]; k += 1;
                for x in -1..=1 { for y in -1..=1 { for w in -1..=1 { let n = (c.0 + x, c.1 + y, c.2 + w); if !met.contains(&n) && (self.clear(spot(n), &mut seen) >= 0.47 || (spot(n) - self.g.eye).len() <= 0.9) { met.insert(n); open.push(n); } } } }
            }
            if k >= open.len() && !met.contains(&a) { return None; }
        }
        let mut heap = BinaryHeap::new();
        let mut cost: HashMap<Cell, (f32, Cell)> = HashMap::from([(a, (0.0, a))]);
        heap.push((std::cmp::Reverse((est(a) * 1000.0) as i64), a));
        let mut done = HashSet::new();
        while let Some((_, c)) = heap.pop() {
            if !done.insert(c) { continue; }
            if done.len() > if self.g.machines.is_empty() { 60000 } else { 200000 } { return None; }
            if c == z {
                let (mut way, mut c) = (vec![to], c);
                while c != a { way.push(spot(c)); c = cost[&c].1; }
                way.reverse();
                return Some(way);
            }
            let base = cost[&c].0;
            for x in -1..=1 { for y in -1..=1 { for w in -1..=1 {
                let n = (c.0 + x, c.1 + y, c.2 + w);
                if n == c || done.contains(&n) { continue; }
                let room = self.clear(spot(n), &mut seen);
                // close quarters at the start are fine, but not a step through a thin wall or a post
                if room < 0.47 && n != z && (room < 0.2 || (spot(n) - self.g.eye).len() > 0.9) { continue; }
                let step = (spot(n) - spot(c)).len() * if room < 0.8 { 2.2 } else { 1.0 };
                if cost.get(&n).is_none_or(|o| base + step < o.0 - 1e-4) { cost.insert(n, (base + step, c)); heap.push((std::cmp::Reverse(((base + step + est(n) * 1.3) * 1000.0) as i64), n)); }
            } } }
        }
        None
    }
    /// Would a live coil's arc reach here? With a little to spare.
    fn arc_reach(&self, e: V3) -> bool { !self.g.machines.is_empty() && (0..self.g.parts.len()).any(|i| self.g.parts[i].alive && self.g.parts[i].role == Role::Coil && self.g.powered(i) && (self.g.ppos(i) - e).len() < 3.4 + self.g.parts[i].radius * 0.6) }
    fn sight(&self, a: V3, b: V3) -> bool {
        let d = b - a;
        let n = (d.len() / 0.25).ceil() as i32;
        (1..n).all(|k| sdf_fixed(&self.g, a + d * (k as f32 / n as f32)) > 0.5)
    }
    /// Fly there, opening doors on the way.
    fn go(&mut self, to: V3) -> bool {
        let Some(mut way) = self.path(to) else { return false };
        let mut stuck = 0;
        let mut limit = self.secs + if self.slow { 30.0 + 2.0 * way.len() as f32 } else { 14.0 + way.len() as f32 };
        let mut mark = (self.secs, self.g.eye);
        while !way.is_empty() && !self.over() {
            if self.secs > limit { self.stop(); return false; }
            // something loose is in the way: shove it clear
            if self.secs - mark.0 > 1.5 {
                if (self.g.eye - mark.1).len() < 0.4 {
                    let p = way[0];
                    for _ in 0..60 { self.drive(ZERO); let on = self.turn(p); self.step(); if on { break; } }
                    for _ in 0..if self.slow { 0 } else { 3 } { self.tap(12); let e = self.g.eye; for _ in 0..30 { self.hold(e); self.step(); } }
                    limit += 2.0;
                    stuck += 1;
                    if stuck > 8 { return false; }
                    // shoving did nothing twice, so it is no loose piece: back off to a clear spot and look for another way
                    if stuck % 3 == 2 && !self.slow {
                        let from = self.g.eye;
                        let spots: Vec<V3> = (0..40).map(|_| from + self.rng.dir() * self.rng.r(0.8, 1.8)).collect();
                        let spot = spots.into_iter().find(|&p| self.clear(p, &mut HashMap::new()) > 0.6 && self.g.cast(from, (p - from).norm(), (p - from).len() + 0.4, false).part.is_none());
                        if let Some(p) = spot { for _ in 0..60 { self.hold(p); self.step(); } if let Some(w) = self.path(to) { way = w; } }
                    }
                    if way.is_empty() { break; }
                }
                mark = (self.secs, self.g.eye);
            }
            // cut corners where there is room
            while way.len() > 1 && self.sight(self.g.eye, way[1]) { way.remove(0); }
            let d = way[0] - self.g.eye;
            if d.len() < if way.len() == 1 { 0.2 } else { 0.45 } { way.remove(0); continue; }
            // the coils arc for a moment in every five seconds: wait outside, and go in on the quiet part
            if self.g.time % 5.0 > 0.6 && !self.arc_reach(self.g.eye) && self.arc_reach(self.g.eye + d.limit(1.0)) {
                let e = self.g.eye;
                self.hold(e); self.step();
                mark = (self.secs, e); limit += 1.0 / 60.0;
                continue;
            }
            // a closed door ahead is opened, not rammed
            let ahead = self.g.cast(self.g.eye, d.norm(), d.len().min(3.0), false);
            if let Some(i) = ahead.part { if opens_up(&self.g.parts[i]) && !self.g.parts[i].on && !self.g.loose(i) {
                for _ in 0..90 { let p = ahead.p; self.drive(ZERO); let on = self.turn(p); self.step(); if on { break; } }
                if self.g.usable().is_some_and(|u| u.0 == i) { self.tap(13); }
                let e = self.g.eye;
                for _ in 0..60 { self.hold(e); self.step(); }
                stuck += 1; if stuck > 6 { return false; }
                continue;
            } }
            let top = if way.len() == 1 || sdf_fixed(&self.g, self.g.eye) < 1.0 { (d.len() * 9.0).sqrt().min(if d.len() > 7.0 && sdf_fixed(&self.g, self.g.eye) > 1.0 { 6.0 } else { 3.2 }) } else { (d.len() * 9.0).sqrt().min(6.0) };
            let top = if self.slow { top.min(0.75) } else { top };
            self.drive(d.norm() * top);
            let p = self.g.eye + d;
            if d.len() > 1.0 { self.turn(p); }
            self.step();
        }
        for _ in 0..40 { self.hold(to); self.step(); }
        !self.over()
    }
    /// Somewhere to float with a clear view of a point.
    fn stand(&mut self, t: V3, want: impl Fn(&Game, &Aim) -> bool, near: f32, far: f32) -> Option<V3> {
        let from = self.g.eye;
        let mut found: Vec<V3> = vec![];
        for _ in 0..500 {
            let d = self.rng.dir();
            let e = t + d * self.rng.r(near, far);
            let a = self.g.cast(e, -d, 20.0, false);
            if want(&self.g, &a) && sdf_fixed(&self.g, e) > 0.6 && self.g.reached(e, 0.5).is_none() && !self.arc_reach(e) && !self.g.bays.iter().any(|b| b.gap(e) < 12.0) { found.push(e); if found.len() > 7 { break; } }
        }
        // with bare sources about, a dark spot is worth a longer flight
        let bare = self.g.hot().next().is_some();
        let cost = |e: &V3| (*e - from).len() + if bare { self.g.dose_at(*e, usize::MAX) * 1500.0 } else { 0.0 };
        found.sort_by(|a, b| cost(a).total_cmp(&cost(b)));
        found.into_iter().take(3).find(|e| self.path(*e).is_some())
    }
    fn look_at(&mut self, stay: V3, t: impl Fn(&Game) -> V3) { for _ in 0..80 { let p = t(&self.g); self.hold(stay); let on = self.turn(p); self.step(); if on || self.over() { break; } } }
    fn switch(&mut self, i: usize) -> bool {
        let t = self.g.world(i, self.g.parts[i].prims[0].pos);
        // never by looking through a turning wheel
        let from = |g: &Game, a: &Aim| { let e = t + (a.p - t).norm() * ((a.p - t).len() + a.t); (0..16).all(|n| !swept(g, t + (e - t) * (n as f32 / 16.0))) };
        let Some(e) = self.stand(t, |g, a| a.hit == Hit::Part(i) && from(g, a), 1.2, 4.5) else { return false };
        if !self.go(e) { return false; }
        self.look_at(e, |g| g.world(i, g.parts[i].prims[0].pos));
        if self.g.usable().is_some_and(|u| u.0 == i) { self.tap(13); return true; }
        false
    }
    fn rest(&mut self, secs: f32) { let e = self.g.eye; for _ in 0..(secs * 60.0) as i32 { self.hold(e); self.step(); if self.over() { return; } } }
    fn all(&self, r: Role) -> Vec<usize> { (0..self.g.parts.len()).filter(|&i| self.g.parts[i].alive && self.g.parts[i].role == r).collect() }
    /// Cut one seam with no fuel seam under the blade, turning it if need be, from a spot `ok` accepts.
    fn cut_clean(&mut self, k: usize, ok: impl Fn(V3) -> bool) -> bool {
        for _ in 0..12 {
            let t = self.g.jpos(k);
            let from = self.g.eye;
            let mut found: Vec<V3> = (0..500).map(|_| { let d = self.rng.dir(); (d, t + d * self.rng.r(1.4, 4.0)) })
                .filter(|(d, e)| ok(*e) && self.g.cast(*e, -*d, 20.0, false).hit == Hit::Joint(k) && sdf_fixed(&self.g, *e) > 0.6).map(|x| x.1).collect();
            // square to the seam, not from the bow or stern where everything beside the ship lines up
            let far = |e: V3| (e - from).len() + (e - t).norm().z.abs() * 6.0;
            found.sort_by(|a, b| far(*a).total_cmp(&far(*b)));
            let Some(to) = found.into_iter().take(3).find(|e| self.path(*e).is_some()) else { continue };
            if !self.go(to) { continue; }
            for _ in 0..2 {
                self.look_at(to, |g| g.jpos(k));
                for _ in 0..8 { let t = self.g.jpos(k); self.hold(to); self.turn(t); self.step(); }
                // heed the words under the crosshair: move if they say the part would hit
                if self.g.springing() < 2 && self.g.marked.contains(&k) && !self.g.marked.iter().any(|&m| self.g.joints[m].line == Line::Fuel) {
                    for _ in 0..240 { if !self.g.joints[k].alive || self.over() { break; } let t = self.g.jpos(k); self.hold(to); self.turn(t); if self.g.marked.contains(&k) && self.g.near_charge().is_none() { self.g.key(7, true); } self.step(); self.g.key(7, false); }
                    if !self.g.joints[k].alive { return true; }
                }
                self.tap(14);
            }
        }
        false
    }
    /// The Quick Linnet's second fuel valve is under a sprung cover: side latch, then the top latch from the far side.
    fn open_bay(&mut self) {
        for (a, b, far) in [("Pump cover", "Side rail", false), ("Pump cover", "Pump cover", true)] {
            let k = common::seam_of(&self.g, a, b).into_iter().find(|&k| far || self.g.jpos(k).x > 0.0);
            if let Some(k) = k { if !self.cut_clean(k, |e| !far || e.x < 0.0) { self.why.push(format!("could not free {a}")); } }
        }
        self.rest(1.0);
    }
    /// Lean Almanac: with the power off, free the hot source from as far away as it can be seen, then send it off first.
    fn heat_source(&mut self) {
        let hot = |g: &Game| g.hot().find(|h| g.parts[h.0].role == Role::Source).map(|h| h.0);
        for _ in 0..12 {
            let Some(i) = hot(&self.g) else { return };
            let Some(k) = (0..self.g.joints.len()).find(|&k| self.g.joints[k].alive && [self.g.joints[k].a, self.g.joints[k].b].contains(&i)) else { break };
            let t = self.g.jpos(k);
            let mut best: Option<(f32, V3)> = None;
            for _ in 0..1500 {
                let d = self.rng.dir();
                let e = t + d * self.rng.r(6.0, 12.5);
                if self.g.cast(e, -d, 20.0, false).hit != Hit::Joint(k) || sdf_fixed(&self.g, e) < 0.6 || self.g.bays.iter().any(|b| (e - b.pos).len() < 9.0) { continue; }
                let cost = self.g.dose_at(e, usize::MAX) * 1000.0 + (e - self.g.eye).len();
                if best.is_none_or(|x| cost < x.0) { best = Some((cost, e)); }
            }
            let Some((_, e)) = best else { self.why.push("no place to free the hot source from".into()); return };
            if !self.go(e) { continue; }
            self.look_at(e, |g| g.jpos(k));
            for _ in 0..120 { if !self.g.joints[k].alive || self.over() { break; } let t = self.g.jpos(k); self.hold(e); self.turn(t); self.g.key(7, true); self.step(); self.g.key(7, false); }
            if self.over() { return; }
        }
        self.why.push(format!("{:.0}s hot source loose, dose {:.0}%", self.secs, self.g.rad.dose * 100.0));
        // tether it from far out, from somewhere that also sees the Vault, then get behind something until it has gone
        for _ in 0..4 {
            let Some(i) = hot(&self.g) else { break };
            let c = self.g.ppos(i);
            let vault = self.g.bays[2].pos;
            let mut spots: Vec<(f32, V3)> = vec![];
            for _ in 0..1500 {
                let e = c + self.rng.dir() * self.rng.r(10.0, 21.0);
                if self.g.cast(e, (c - e).norm(), 23.0, false).hit != Hit::Part(i) || self.g.cast(e, (vault - e).norm(), 80.0, true).hit != Hit::Bay(2) || sdf_fixed(&self.g, e) < 0.6 || self.g.bays.iter().any(|b| (e - b.pos).len() < 9.0) { continue; }
                spots.push((self.g.dose_at(e, usize::MAX) * 1000.0 + (e - self.g.eye).len(), e));
            }
            spots.sort_by(|a, b| a.0.total_cmp(&b.0));
            let Some(&(_, e)) = spots.first() else { self.why.push("no place to tether the hot source from".into()); break };
            if !self.go(e) { continue; }
            for _ in 0..3 { self.look_at(e, |g| g.ppos(i)); if self.g.aim.part == Some(i) { break; } }
            if self.g.aim.part != Some(i) { continue; }
            self.tap(10);
            if !matches!(self.g.pending, Some(End::Part(k, _)) if k == i) { self.tap(11); continue; }
            self.look_at(e, |_| vault);
            self.tap(10);
            if !self.g.tethers.iter().any(|t| matches!(t.b, End::Bay(2))) { self.tap(11); continue; }
            let mut dark: Option<(f32, V3)> = None;
            for _ in 0..400 { let p = self.g.eye + self.rng.dir() * self.rng.r(2.0, 16.0); let k = self.g.dose_at(p, usize::MAX) * 1000.0 + (p - self.g.eye).len(); if sdf_fixed(&self.g, p) > 0.8 && dark.is_none_or(|d| k < d.0) { dark = Some((k, p)); } }
            if let Some((_, p)) = dark { self.go(p); }
            for _ in 0..100 { if hot(&self.g).is_none() || self.g.tethers.is_empty() || self.over() { break; } self.rest(0.25); }
            break;
        }
        self.why.push(format!("{:.0}s hot source away: {}, dose {:.0}%", self.secs, hot(&self.g).is_none(), self.g.rad.dose * 100.0));
    }
    /// Stop one machine as it comes to its mark, then drive its pin before it creeps away.
    fn pin(&mut self, m: usize) {
        let (stop, pin, mark, slow) = { let p = &self.g.machines[m].plan; (p.stop, p.pin, p.mark, p.slow) };
        let tp = self.g.world(pin, self.g.parts[pin].prims[0].pos);
        let ts = self.g.world(stop, self.g.parts[stop].prims[0].pos);
        // of a few places to drive the pin from, the one nearest the handle
        let mut spots: Vec<V3> = (0..6000).filter_map(|_| {
            let d = self.rng.dir();
            let e = tp + d * self.rng.r(1.2, 2.3);
            (self.g.cast(e, -d, 20.0, false).hit == Hit::Part(pin) && sdf_fixed(&self.g, e) > 0.55 && self.g.reached(e, 0.5).is_none()).then_some(e)
        }).collect();
        spots.sort_by(|a, b| (*a - ts).len().total_cmp(&(*b - ts).len()));
        let from = spots.iter().step_by((spots.len() / 12).max(1)).copied().find(|e| self.path(*e).is_some());
        let Some(by) = from else { return };
        if self.g.machines[m].run == Run::Creeping && !self.g.machines[m].lined_up() { if !self.switch(stop) { return; } }
        if self.g.machines[m].run != Run::Creeping {
            // the place at the handle that is closest to the pin
            let mut best: Option<V3> = None;
            for _ in 0..3 { if let Some(e) = self.stand(ts, |_, a| a.hit == Hit::Part(stop), 1.2, 4.5) { if best.is_none_or(|b| (e - by).len() < (b - by).len()) { best = Some(e); } } }
            let Some(e) = best else { return };
            if !self.go(e) { return; }
            for _ in 0..1800 {
                self.hold(e); let on = self.turn(ts); self.step(); if self.over() { return; }
                let q = &self.g.machines[m];
                // watch the mark come round and allow for the time it takes to stop
                let near = |t: f32| (q.plan.place(t) - mark).abs() * q.plan.path.len();
                if on && q.run == Run::Running && near(q.t + slow * 0.5) < 0.12 { self.tap(13); break; }
            }
        }
        // the ore carrier's wheel is a doorway: once it has stopped, straight through its pocket is the short way to the pin
        if m == 4 && self.g.eye.z < 8.6 && self.go(v(0.0, 0.4, 7.9)) {
            for _ in 0..120 { if self.g.machines[m].run == Run::Creeping { break; } self.hold(v(0.0, 0.4, 7.9)); self.step(); }
            let (out, until) = (v(0.0, 0.4, 9.95), self.secs + 5.0);
            while (out - self.g.eye).len() > 0.2 && self.secs < until && !self.over() { let d = out - self.g.eye; self.drive(d.norm() * (d.len() * 2.0).min(2.0)); self.turn(out); self.step(); }
        }
        if !self.go(by) { return; }
        self.look_at(by, |_| tp);
        for _ in 0..300 { if self.g.machines[m].run == Run::Creeping { break; } self.hold(by); self.turn(tp); self.step(); }
        // an arm stopped early creeps on to its mark by itself
        for _ in 0..240 { if self.g.machines[m].lined_up() { break; } self.hold(by); self.turn(tp); self.step(); }
        self.tap(13);
        if std::env::var("TALK").is_ok() { let q = &self.g.machines[m]; println!("    {:?} place {:.2} off {:.2} m, {:?}", q.run, q.place(), (q.place() - mark) * q.plan.path.len(), self.g.aim.t); }
    }
    /// One cage at a time, and never away from one that is coasting towards its band.
    fn cages(&mut self) {
        let fit = |g: &Game, r: Role, k: usize| (0..g.parts.len()).find(|&i| g.parts[i].alive && g.parts[i].role == r && g.parts[i].param[3] as usize == k).unwrap();
        while !self.over() && self.secs < 400.0 {
            let g = &self.g;
            let Some(k) = (0..g.rotors.len()).find(|&k| !g.locked(k)) else { return };
            let n = k..k + 1;
            let act = n.clone().find(|&k| g.rotors[k].on && !brake_wants(&g.rotors[k], 0.62)).map(|k| fit(g, Role::Brake, k))
                .or_else(|| if n.clone().any(|k| g.rotors[k].on) { None } else { n.clone().find(|&k| !g.locked(k) && !g.rotors[k].pinning && brake_wants(&g.rotors[k], 0.62)).map(|k| fit(g, Role::Brake, k))
                    .or_else(|| n.clone().find(|&k| !g.locked(k) && !g.rotors[k].pinning && g.rotors[k].w <= ship_wrecker::spin::CRAWL).map(|k| fit(g, Role::Lock, k))) });
            match act {
                Some(i) if self.g.usable().is_some_and(|u| u.0 == i) => { self.tap(13); }
                Some(i) if { let e = self.g.eye; (self.g.world(i, self.g.parts[i].prims[0].pos) - e).len() < 5.0 && { self.look_at(e, |g| g.world(i, g.parts[i].prims[0].pos)); self.g.usable().is_some_and(|u| u.0 == i) } } => { self.tap(13); }
                Some(i) => { if !self.switch(i) { self.why.push(format!("{:.0}s could not reach {} from {:?}, using {:?}", self.secs, self.g.parts[i].name, self.g.eye, self.g.usable())); self.rest(0.3); } }
                None => self.rest(0.05),
            }
        }
    }
    /// Bow to stern, one machine opening the way to the next. The supply is beyond the last of them, then the bottles.
    fn machines(&mut self) {
        for m in 0..self.g.machines.len() {
            let (mut n, from) = (0, self.secs);
            while self.g.machines[m].run != Run::Pinned && n < 6 && !self.over() { self.pin(m); n += 1; }
            if self.g.machines[m].run != Run::Pinned { self.why.push(format!("never pinned the {}", self.g.machines[m].plan.name)); }
            if std::env::var("TALK").is_ok() { println!("  {} in {:.0} s, {n} tries, at {:.0} s", self.g.machines[m].plan.name, self.secs - from, self.secs); }
        }
        for i in self.all(Role::Breaker) { for _ in 0..4 { if self.switch(i) { break; } } }
        for i in self.all(Role::Bottle) { let mut n = 0; while !self.g.parts[i].on && n < 5 && !self.over() { self.switch(i); n += 1; } if !self.g.parts[i].on { self.why.push(format!("never bled the {}: {:?}", self.g.parts[i].name, self.g.msgs.last())); } }
        self.rest(1.0);
        while (self.all(Role::Coil).iter().any(|&i| self.g.charge(i) > 0.05 && !self.g.powered(i)) || self.all(Role::Bottle).iter().any(|&i| self.g.parts[i].on && self.g.parts[i].content > 0.0 && !self.g.filling(i))) && !self.over() { self.rest(0.5); }
    }
    /// Drain every full vessel into the moulds, clearing the way where something stands in the line.
    fn fire(&mut self, i: usize, p: V3) -> bool {
        let good = |g: &Game, a: &Aim| a.hit == Hit::Part(i) && matches!(g.lands(i, a.p, a.n).0, Lands::Mould(_));
        let (n, e) = (self.g.streams.len(), self.g.eye);
        let here = good(&self.g, &self.g.cast(e, (p - e).norm(), 12.0, false)) && (p - e).len() < 9.0;
        let Some(to) = (if here { Some(e) } else { self.stand(p, |g, a| good(g, a), 1.4, 9.0) }) else { return false };
        if !here && !self.go(to) { return false; }
        self.look_at(to, |_| p);
        for _ in 0..90 { if self.g.streams.len() > n || self.over() { break; } self.hold(to); let on = self.turn(p); let ok = on && good(&self.g, &self.g.aim); self.g.key(7, ok); self.step(); self.g.key(7, false); }
        let done = self.g.streams.len() > n;
        done
    }
    fn full(&self, name: &str) -> bool { self.g.melts.iter().any(|m| m.kind == Hold::Vessel && m.liquid() > 0.5 && self.g.parts[m.part].alive && self.g.parts[m.part].name == name) }
    /// Drain the furnace and the pot into the moulds, clearing the way where something stands in the line.
    fn pour(&mut self) {
        let mut bad: HashMap<usize, u32> = HashMap::new();
        for _ in 0..80 {
            if self.over() || !self.full("Furnace") && !self.full("Holding pot") { return; }
            let list: Vec<_> = pours(&self.g).into_iter().filter(|x| self.g.parts[x.0].name != "Hot top").collect();
            // clear shots first, then whatever is in the way that carries no power, then the rest
            let next = list.iter().filter_map(|x| if let Lands::Mould(m) = x.3 { Some((x.0, x.1, m)) } else { None }).min_by(|a, b| { let k = |x: &(usize, V3, usize)| (x.1 - self.g.eye).len() + 30.0 * *bad.get(&x.2).unwrap_or(&0) as f32; k(a).total_cmp(&k(b)) });
            if let Some((i, p, m)) = next { if !self.fire(i, p) { *bad.entry(m).or_default() += 1; } continue; }
            let mut way: Vec<usize> = list.iter().filter_map(|x| if let Lands::Part(i) = x.3 { Some(i) } else { None }).collect();
            way.sort_by_key(|&i| (self.g.powered(i), *bad.get(&i).unwrap_or(&0)));
            if std::env::var("TRACE").is_ok() { println!("{:.0}s way {:?} bad {bad:?}", self.secs, way.iter().map(|&i| (self.g.parts[i].name, self.g.powered(i), self.g.loose(i))).collect::<Vec<_>>()); }
            let Some(&i) = way.first() else { self.rest(0.5); continue };
            if self.g.powered(i) { self.open("Furnace breaker"); }
            if self.g.loose(i) { if !self.send() { self.rest(0.5); } *bad.entry(i).or_default() += 1; continue; }
            let seams: Vec<usize> = (0..self.g.joints.len()).filter(|&k| self.g.joints[k].alive && (self.g.joints[k].a == i || self.g.joints[k].b == i)).collect();
            if !self.cut_of(|k| seams.contains(&k)) { *bad.entry(i).or_default() += 1; self.rest(0.2); }
        }
        self.why.push("metal left in a vessel".into());
    }
    fn open(&mut self, name: &str) { for b in self.all(Role::Breaker) { if self.g.parts[b].on && self.g.parts[b].name == name { for _ in 0..4 { if self.switch(b) { break; } } } } }
    /// The hot top: straight up as soon as the way is clear, then dead, bare and out of both sides.
    fn hot(&mut self) -> bool {
        if self.lazy || !self.full("Hot top") || !self.g.streams.is_empty() { return false; }
        let list: Vec<_> = pours(&self.g).into_iter().filter(|x| self.g.parts[x.0].name == "Hot top").collect();
        if let Some((i, p)) = list.iter().find_map(|x| match x.3 { Lands::Mould(m) if !common::drift(&self.g, x.1, x.2, m) => Some((x.0, x.1)), _ => None }) { if self.missed < 6 || self.g.time > self.again { if self.fire(i, p) { self.missed = 0; while !self.g.streams.is_empty() && !self.over() { self.rest(0.5); } return true; } self.missed += 1; self.again = self.g.time + 8.0; } }
        if list.iter().any(|x| x.2.y > 0.5) { return false; }
        if self.all(Role::Breaker).iter().any(|&b| self.g.parts[b].on && self.g.parts[b].name == "Hot top breaker") { self.open("Hot top breaker"); return true; }
        let w: Vec<usize> = (0..self.g.parts.len()).filter(|&i| self.g.parts[i].alive && self.g.parts[i].name == "Hot top winding").collect();
        let seams: Vec<usize> = (0..self.g.joints.len()).filter(|&k| self.g.joints[k].alive && (w.contains(&self.g.joints[k].a) || w.contains(&self.g.joints[k].b))).collect();
        self.cut_of(|k| seams.contains(&k))
    }
    fn needed(&self, cut: &[usize]) -> bool { !self.lazy && common::needed(&self.g, cut) }
    fn make_safe(&mut self) {
        if !self.lazy { self.pour(); if self.over() { return; } }
        if !self.g.machines.is_empty() { self.machines(); if self.over() { return; } }
        self.cages();
        if self.g.which == LINNET {
            for i in self.all(Role::FuelValve) { if self.g.parts[i].name == "Tank valve" { self.switch(i); } }
            self.open_bay();
        }
        if self.g.which == SHADE {
            // the way in is the bow door: work the switches inside first
            self.go(v(0.0, -2.0, -13.5));
            for (r, n, want) in [(Role::Breaker, 0.0, false), (Role::ColdVent, 2.0, true)] { for i in self.all(r) { if self.g.parts[i].param[0] != n { continue; } for _ in 0..4 { if self.switch(i) { break; } } if self.g.parts[i].on != want { self.why.push(format!("could not work {}", self.g.parts[i].name)); } } }
            self.go(v(0.0, -2.0, -13.5));
            self.go(v(-9.0, 0.0, 0.0));
        }
        for (r, wait) in [(Role::FuelValve, 0.2), (Role::Purge, 4.0), (Role::Breaker, DRAIN + 1.0), (Role::Feed, 0.2), (Role::AirValve, 0.2), (Role::Coolant, 13.0)] {
            // a valve between two lines stays open, so the purge gets through
            for i in self.all(r).into_iter().filter(|&i| (r != Role::FuelValve || on_a_tank(&self.g, i)) && (r != Role::Breaker || self.g.machines.is_empty())).collect::<Vec<_>>() { if r == Role::FuelValve && !self.g.parts[i].on || r == Role::Breaker && self.g.in_the_way(i).is_some() { continue; } if !self.g.melts.is_empty() && (r == Role::AirValve && self.g.rooms[self.g.parts[i].rooms[0] as usize].p <= 0.0 || r == Role::Breaker && (!self.g.parts[i].on || !self.lazy && self.full("Hot top") && self.g.parts[i].name == "Hot top breaker")) { continue; } let mut ok = false; for _ in 0..4 { if self.switch(i) { ok = true; break; } self.rest(1.0); } if !ok && (r != Role::AirValve || self.g.rooms[self.g.parts[i].rooms[0] as usize].p > 0.05) { self.why.push(format!("could not reach {}", self.g.parts[i].name)); } self.rest(wait); if self.over() { return; } }
        }
        for (r, want) in [(Role::TankValve, false), (Role::ColdVent, true), (Role::ColdValve, true)] {
            for i in self.all(r) { if self.g.parts[i].on == want { continue; } let mut ok = false; for _ in 0..4 { if self.switch(i) { ok = true; break; } } if !ok { self.why.push(format!("could not reach {}", self.g.parts[i].name)); } if self.over() { return; } }
        }
        if self.g.hot().next().is_some() { self.heat_source(); if self.over() { return; } }
        for _ in 0..40 { if self.g.rooms.iter().all(|r| r.p < 0.03) { break; } self.rest(0.5); }
        self.close_magnets();
    }
    /// Tether every loose piece in reach, nearest first.
    fn send(&mut self) -> bool {
        if self.g.tethers.len() >= TETHERS { return false; }
        let used = |g: &Game, b: usize| g.tethers.iter().any(|t| matches!(t.a, End::Part(k, _) if g.parts[k].body == b)) || g.intake.iter().any(|n| n.body == b) || (0..3).any(|k| (g.bodies[b].sent == Some(k) || g.belongs(b, k)) && g.bays[k].gap(g.bodies[b].pos) < 18.0 && g.bays[k].place(g.bodies[b].pos).0 > 3.0);
        // what already flies fast is on its way to a bay: nobody chases that
        let mut list: Vec<(f32, usize)> = (0..self.g.parts.len()).filter(|&i| { let g = &self.g; g.parts[i].alive && g.bodies[g.parts[i].body].vel.len() < 6.0 && !(g.parts[i].role == Role::Keeper && g.last_keeper(i).is_some()) && g.loose(i) && g.held(g.parts[i].body).is_none() && !(0..g.parts.len()).any(|q| g.wet(q) && g.parts[q].body == g.parts[i].body) && !used(g, g.parts[i].body) && !g.parts.iter().any(|q| q.alive && q.body == g.parts[i].body && q.bay != g.parts[i].bay) && !g.hot_load(g.parts[i].body) && !(g.parts[i].role == Role::Charge && self.adrift(i)) && !g.charge_ids().iter().any(|&c| g.fitted(c) && g.parts[c].body == g.parts[i].body) })
            .map(|i| (if matches!(self.g.parts[i].role, Role::Ember | Role::ColdTank | Role::Charge) || ship_wrecker::hot::heat(&self.g.parts[i]) > 0.0 { 0.0 } else { (self.g.ppos(i) - self.g.eye).len() }, i)).collect();
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        list.into_iter().take(4).any(|(d, i)| self.tie(d, i))
    }
    fn tie(&mut self, d: f32, i: usize) -> bool {
        let same = |g: &Game, a: &Aim| match a.hit { Hit::Part(k) => g.parts[k].body == g.parts[i].body, _ => false };
        let c = self.g.world(i, self.g.parts[i].prims[0].pos);
        let bay = self.g.parts[i].bay as usize;
        let open = |g: &Game, e: V3| [ZERO, v(0.0, 2.5, 0.0), v(0.0, -2.5, 0.0), v(0.0, 0.0, 2.5)].into_iter().map(|o| g.bays[bay].pos + o).find(|p| g.cast(e, (*p - e).norm(), 80.0, true).hit == Hit::Bay(bay));
        let here = d < 18.0 && (c - self.g.eye).len() < 18.0 && same(&self.g, &self.g.cast(self.g.eye, (c - self.g.eye).norm(), 22.0, false)) && (!self.g.mixed(self.g.parts[i].body, bay) || open(&self.g, self.g.eye).is_some());
        if !here {
            let e = self.stand(c, |g, a| same(g, a) && open(g, a.p - (a.p - c).norm() * 0.0).is_some() || same(g, a), 2.0, 13.0);
            let Some(e) = e else { return false };
            if !self.go(e) { return false; }
        }
        let stay = self.g.eye;
        self.look_at(stay, |g| g.world(i, g.parts[i].prims[0].pos));
        if !same(&self.g, &self.g.cast(self.g.eye, self.g.fwd(), 23.0, false)) { return false; }
        self.tap(10);
        if self.g.pending.is_none() { return false; }
        // a second press on the same piece sends it to its own bay; a mixed load needs the bay itself
        let b = self.g.parts[i].body;
        if same(&self.g, &self.g.cast(self.g.eye, self.g.fwd(), 23.0, false)) && !self.g.mixed(b, bay) { self.tap(10); return true; }
        // find somewhere the bay can be seen from
        let mut aim = open(&self.g, self.g.eye);
        for _ in 0..12 {
            if aim.is_some() || self.over() { break; }
            let mut to = self.g.eye;
            for _ in 0..9 { to = self.g.eye.norm() * (self.g.bodies[0].radius + 3.0) + self.rng.dir() * 5.0; if self.g.bays.iter().all(|b| b.gap(to) > 15.0) { break; } }
            self.go(to);
            aim = open(&self.g, self.g.eye);
        }
        let Some(p) = aim else { self.tap(11); return false };
        let stay = self.g.eye;
        self.look_at(stay, |_| p);
        // a piece that drifted in between is not a bay
        if !self.g.hinges.is_empty() && !matches!(self.g.aim.hit, Hit::Bay(k) if k == bay) { self.tap(11); return false; }
        self.tap(10);
        true
    }
    /// Stand by a piece, look at it and take it with the grapple.
    fn take(&mut self, i: usize, e: V3) -> bool {
        self.look_at(e, |g| g.ppos(i));
        self.g.key(8, true);
        self.step();
        matches!(self.g.grab, Some((k, _, _)) if self.g.parts[k].body == self.g.parts[i].body)
    }
    /// Fly along points with a piece in the grapple, looking the way it goes.
    fn haul(&mut self, i: usize, way: &[V3], look: impl Fn(V3) -> V3, top: f32) -> bool {
        for (n, &p) in way.iter().enumerate() {
            let end = self.secs + 25.0;
            while (p - self.g.eye).len() > if n + 1 == way.len() { 0.35 } else { 1.0 } {
                if self.over() || self.secs > end || self.g.grab.is_none() { return false; }
                let d = p - self.g.eye;
                self.drive(d.norm() * (d.len() * 1.5).min(top));
                let at = look(self.g.eye);
                self.turn(at);
                self.step();
            }
        }
        let _ = i;
        true
    }
    /// The nearest free keeper, cut off its rack and carried to the poles.
    fn carry(&mut self, m: usize) -> bool {
        let (at, n) = self.g.poles(m);
        let mut free: Vec<usize> = self.all(Role::Keeper).into_iter().filter(|&i| self.g.held(self.g.parts[i].body).is_none_or(|h| !h.seat)).collect();
        free.sort_by(|&a, &b| (self.g.ppos(a) - at).len().total_cmp(&(self.g.ppos(b) - at).len()));
        let Some(&i) = free.first() else { return false };
        while let Some(k) = (0..self.g.joints.len()).find(|&k| self.g.joints[k].alive && (self.g.joints[k].a == i || self.g.joints[k].b == i)) {
            let t = self.g.jpos(k);
            let Some(e) = self.stand(t, |_, a| a.hit == Hit::Joint(k), 2.0, 6.0) else { return false };
            if !self.go(e) { return false; }
            self.look_at(e, |g| g.jpos(k));
            for _ in 0..120 { if !self.g.joints[k].alive || self.over() { break; } let t = self.g.jpos(k); self.hold(e); self.turn(t); self.g.key(7, true); self.step(); self.g.key(7, false); }
        }
        self.rest(0.6);
        if self.g.closed(m) { return true; }
        let c = self.g.ppos(i);
        let Some(e) = self.stand(c, |g, a| matches!(a.hit, Hit::Part(k) if g.parts[k].body == g.parts[i].body), 2.6, 4.0) else { return false };
        if !self.go(e) || !self.take(i, e) { self.g.key(8, false); return false; }
        // out from the hull, along above everything, then down to the poles from behind and above
        let side = if c.x >= 0.0 { 1.0 } else { -1.0 };
        let x = at.x + n.x;
        let way = if n.y > 0.5 && (c - at).len() > 7.0 && c.y > at.y + 3.0 { vec![at + n * 6.0] } else if n.y > 0.5 { vec![v(side * 9.0, 4.0, c.z), at + v(side * 5.0, 7.0, 0.0), at + n * 6.0] } else { vec![v(side * 9.0, 4.0, c.z), v(side * 9.0, 7.0, -2.0), at + v((x - at.x) * 0.5, 6.0, 5.0)] };
        if !self.haul(i, &way, |e| e + v(0.0, -0.1, -1.0) * 5.0, 4.5) { self.g.key(8, false); return false; }
        // over the poles: stop, look down and let the bar stop swinging before it goes any closer
        if n.y > 0.5 { let stay = at + n * 6.8; for _ in 0..110 { if self.g.grab.is_none() || self.over() { break; } self.hold(stay); self.turn(at); self.step(); } }
        let end = self.secs + 20.0;
        while !self.g.closed(m) && self.secs < end && !self.over() && self.g.grab.is_some() {
            let to = at + n * 0.3;
            let d = (self.g.eye - to).norm();
            let want = to + d * (self.g.grab.unwrap().2);
            self.drive((want - self.g.eye).limit(1.1));
            self.turn(to);
            self.step();
        }
        self.g.key(8, false);
        self.rest(0.3);
        self.g.closed(m)
    }
    /// Tether what lies across the poles, then drag it sideways until the field lets go.
    fn unblock(&mut self, m: usize) {
        let (at, n) = self.g.poles(m);
        let list: Vec<usize> = self.g.mag.holds.iter().filter(|h| h.magnet == m && !h.seat).filter_map(|h| (0..self.g.parts.len()).find(|&i| self.g.parts[i].alive && self.g.parts[i].body == h.body)).collect();
        for i in list {
            if !self.g.blocked(m) { return; }
            if !self.go(at + n * 5.0 + v(0.0, 3.5, 0.0)) { continue; }
            let d = (self.g.ppos(i) - self.g.eye).len();
            let tied = self.g.tethers.iter().any(|t| matches!(t.a, End::Part(k, _) if self.g.parts[k].body == self.g.parts[i].body));
            if !tied && self.g.parts[i].role != Role::Keeper && !self.tie(d, i) { self.why.push(format!("{:.0}s no tether on {}", self.secs, self.g.parts[i].name)); }
            let e = at + n * 3.0 + v(0.0, 3.0, 0.0);
            if !self.go(e) || !self.take(i, e) { self.g.key(8, false); continue; }
            for _ in 0..240 { let (up, back) = if n.y > 0.5 { (v(0.0, 1.0, 9.0), v(0.0, 0.6, 2.0)) } else { (v(0.0, 9.0, 1.0), v(0.0, 2.0, 0.6)) }; let aim = at + up; self.drive(back); self.turn(aim); self.step(); if self.over() { return; } }
            self.g.key(8, false);
            self.rest(1.0);
        }
    }
    /// What a magnet lets go of flies to the next open one, unless a tether has it first.
    fn tie_catch(&mut self, m: usize) {
// the display says when closing this one throws something at another
        let list: Vec<usize> = self.g.mag.holds.iter().filter(|h| h.magnet == m && !h.seat).filter_map(|h| (0..self.g.parts.len()).find(|&i| self.g.parts[i].alive && self.g.parts[i].body == h.body)).collect();
        for i in list {
            if self.g.threat(i).is_none() || self.g.tethers.len() >= TETHERS || self.g.tethers.iter().any(|t| matches!(t.a, End::Part(k, _) if self.g.parts[k].body == self.g.parts[i].body)) { continue; }
            let d = (self.g.ppos(i) - self.g.eye).len();
            self.tie(d, i);
        }
    }
    fn close_magnets(&mut self) {
        let mut order: Vec<usize> = self.g.magnets().into_iter().filter(|&m| !self.g.shielded(m)).collect();
        // from one end to the other, so that no catch is let go between two open magnets
        order.sort_by_key(|&m| ["HOLD", "PORT", "MIDDLE", "STARBOARD"].iter().position(|l| *l == self.g.parts[m].label));
        for m in order {
            for _ in 0..4 {
                if self.g.closed(m) || self.over() { break; }
                self.tie_catch(m);
                if self.g.blocked(m) { self.unblock(m); }
                // the display says something still lies there: no use bringing a keeper yet
                if self.g.blocked(m) { self.rest(1.0); continue; }
                if !self.carry(m) { self.why.push(format!("{:.0}s carry failed: blocked {}, keepers {}, eye {:?} grab {}", self.secs, self.g.blocked(m), self.all(Role::Keeper).into_iter().filter(|&i| self.g.held(self.g.parts[i].body).is_none()).count(), self.g.eye, self.g.grab.is_some())); }
            }
            if !self.g.closed(m) { self.why.push(format!("{:.0}s {} left open", self.secs, self.g.magnet_name(m))); }
        }
    }
    /// Open the first breaker that nothing is in the way of any more.
    fn breaker(&mut self) -> bool {
        let Some(i) = self.all(Role::Breaker).into_iter().find(|&i| self.g.parts[i].on && self.g.in_the_way(i).is_none()) else { return false };
        if !self.switch(i) { return false; }
        self.rest(DRAIN + 1.0);
        true
    }
    /// Pick a seam in reach, fly to it and shoot until it parts.
    fn cut(&mut self) -> bool { self.cut_of(|_| true) }
    fn cut_of(&mut self, want: impl Fn(usize) -> bool) -> bool {
        let e = self.g.eye;
        // the ember's own seams wait until the rest of its hall is open
        let ember = |g: &Game, k: usize| [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Ember);
        let holds = |g: &Game, k: usize| { let cradle = |i: usize| g.joints.iter().any(|j| j.alive && (j.a == i && g.parts[j.b].role == Role::Ember || j.b == i && g.parts[j.a].role == Role::Ember)); cradle(g.joints[k].a) || cradle(g.joints[k].b) };
        let pump = |g: &Game, k: usize| [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Coolant) && g.parts.iter().any(|p| p.alive && p.role == Role::Ember);
        // sunlight dries the cold pipes: open the low strip first, leave wet pipes alone, and wait when the vents fall behind
        let wet = |n: &[&str]| (0..self.g.parts.len()).any(|i| self.g.wet(i) && n.contains(&self.g.parts[i].name));
        // gas has to push past any full pipe between it and a vent, so the low strip comes off from the bow back
        // the deck lines first, then the tanks while the shade still covers them, then the rest, which lights the pipes that are left
        let drying = wet(&["Front line", "Middle line", "Aft line", "Tank spur"]);
        if self.g.cold_alarm() > 700.0 { self.rest(3.0); return true; }
        let shade = |g: &Game, k: usize| { let j = &g.joints[k]; let n = [g.parts[j.a].name, g.parts[j.b].name]; if !drying { if n.iter().any(|n| ["Nitrogen tank", "Tank valve", "Tank spur"].contains(n)) { -60.0 } else if n.iter().any(|n| n.starts_with("Shade") || n.ends_with("shade panel")) && !self.all(Role::ColdTank).is_empty() { 60.0 } else { 0.0 } } else if n.contains(&"Low shade panel") { 8.0 * g.jpos(k).z - 120.0 } else if n.iter().any(|n| n.starts_with("Shade") || n.ends_with("shade panel")) { 300.0 } else { 0.0 } };
        // a core in its own cask goes to the Vault in it
        let kept = |g: &Game, k: usize| { let (a, b) = (&g.parts[g.joints[k].a], &g.parts[g.joints[k].b]); ship_wrecker::hot::heat(a) > 0.0 && b.style == Style::Cask };
        let hurry = |g: &Game, k: usize| if g.strain.iter().any(|s| s.0 == g.joints[k].a || s.0 == g.joints[k].b) { -200.0 } else { 0.0 };
        let mut list: Vec<(f32, usize)> = (0..self.g.joints.len()).filter(|&k| { let j = &self.g.joints[k]; j.alive && !self.waits(k) && !self.g.wide_end(k) && self.g.machine_risk(&[k]).is_none() && !kept(&self.g, k) && !(j.line == Line::Cold && (self.g.wet(j.a) || self.g.wet(j.b))) }).map(|k| (hurry(&self.g, k) + shade(&self.g, k) + self.order(k) + (self.g.jpos(k) - e).len() + 40.0 * *self.skip.get(&k).unwrap_or(&0) as f32 + if self.g.cage_risk(k) == 6 { 600.0 } else if ember(&self.g, k) { 500.0 } else if pump(&self.g, k) || holds(&self.g, k) { 900.0 } else { 0.0 }, k)).collect();
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        // what sits beside a charge, or would let sprung steel go with one on it, waits until that charge is out
        let live = self.g.charge_ids();
        let hot = |g: &Game, k: usize| live.iter().any(|&i| (0..=20).any(|u| (g.ppos(i) - g.seam_at(k, g.joints[k].half.x * (u as f32 / 10.0 - 1.0))).len() < if g.parts[i].body == g.parts[g.joints[k].a].body { HEAT + 0.04 } else { 0.7 }) || g.fitted(i) && g.parts[g.joints[k].a].load | g.parts[g.joints[k].b].load && g.joints.iter().any(|j| j.alive && (j.a == i || j.b == i) && [g.joints[k].a, g.joints[k].b].iter().any(|&q| q == j.a || q == j.b)));
        list.retain(|&(_, k)| !hot(&self.g, k) && want(k));
        // nothing still liquid, nothing that holds up a mould or keeps the hot top warm while there is metal to pour
        if !self.g.melts.is_empty() { let top = self.full("Hot top") && !self.lazy; list = list.into_iter().filter(|&(_, k)| { let (g, j) = (&self.g, &self.g.joints[k]); !g.wet_seam(k) && !(top && j.line == Line::Power && g.powered(j.a) && g.powered(j.b)) && !self.needed(&[k]) }).take(12).collect(); }
        for (_, k) in list.into_iter().take(if self.g.melts.is_empty() { 6 } else { 12 }) {
            // a live one waits for its breaker, and that for whatever is in the way
            if !self.g.hinges.is_empty() && hot_seam(&self.g, k) {
                if self.breaker() { return true; }
                *self.skip.entry(k).or_default() += 1;
                continue;
            }
            // cool it again right before letting it go
            if ember(&self.g, k) && self.g.soak < 15.0 { for i in self.all(Role::Coolant) { if self.switch(i) { self.rest(12.0); } } }
            // the last loose lump is easily nudged round: keep some distance, and look again from elsewhere if the seam is out of sight on arrival
            let few = self.g.parts.iter().filter(|p| p.alive).count() < 8;
            let t = self.g.jpos(k);
            let here = self.g.cast(e, (t - e).norm(), LASER_RANGE - 1.0, false).hit == Hit::Joint(k);
            let to = if here { Some(e) } else { self.stand(t, |_, a| a.hit == Hit::Joint(k), if few { 3.0 } else { 1.2 }, 6.0) };
            let Some(mut to) = to else { *self.skip.entry(k).or_default() += 1; continue };
            if !here && !self.go(to) { *self.skip.entry(k).or_default() += 1; continue; }
            self.look_at(to, |g| g.jpos(k));
            for _ in 0..3 {
                if !few || self.g.aim.hit == Hit::Joint(k) || self.over() { break; }
                let t = self.g.jpos(k);
                let Some(e) = self.stand(t, |_, a| a.hit == Hit::Joint(k), 3.0, 6.0) else { break };
                if !self.go(e) { break; }
                to = e;
                self.look_at(to, |g| g.jpos(k));
            }
            if self.g.springing() == 2 && !self.g.icy { *self.skip.entry(k).or_default() += 1; if self.cut_clean(k, |_| true) { return true; } continue; }
            // read the line under the crosshair, and try from somewhere else if it is a bad one
            if !self.g.hinges.is_empty() {
                for _ in 0..5 { let t = self.g.jpos(k); self.hold(to); self.turn(t); self.step(); }
                if warned(&self.g) { *self.skip.entry(k).or_default() += 1; let to = to + self.rng.dir() * 2.5; self.go(to); return true; }
            }
            for _ in 0..240 { if !self.g.joints[k].alive || self.over() { break; } let t = self.g.jpos(k); self.hold(to); self.turn(t);
                // never let the blade cross a wet pipe: turn it, and if that does not help, wait for the pipe to dry
                let bad = |g: &Game| g.marked.iter().any(|&m| { let j = &g.joints[m]; j.alive && j.line == Line::Cold && (g.wet(j.a) || g.wet(j.b)) });
                // the marks are read again every few steps, so let them settle on this aim first
                if self.g.icy { for _ in 0..4 { self.hold(to); self.turn(t); self.step(); } if !self.g.joints[k].alive { break; } }
                if bad(&self.g) { self.tap(14); for _ in 0..5 { self.step(); } if bad(&self.g) { break; } }
                // fire once the blade has closed on this seam
                if self.g.marked.contains(&k) && (live.is_empty() || self.g.near_charge().is_none()) && (self.g.hinges.is_empty() || !warned(&self.g)) { self.g.key(7, true); } self.step(); self.g.key(7, false); }
            if !self.g.joints[k].alive { return true; }
            *self.skip.entry(k).or_default() += 1;
        }
        false
    }
    /// Take out every charge that can be reached: lead off, draw it, carry it to open space, then tether it to its bay.
    fn unload(&mut self) -> bool {
        for i in self.g.charge_ids() {
            // drawn, but still where a tether would drag it into something
            if !self.g.fitted(i) { if self.adrift(i) { self.bring(i); return true; } continue; }
            if self.under(i) { continue; }
            // out of reach: look again once more of the ship is off
            if (self.secs as u32) < *self.skip.get(&(100_000 + i)).unwrap_or(&0) { continue; }
            if !(!self.g.parts[i].on || self.switch(i)) { let at = self.secs as u32 + 25; self.skip.insert(100_000 + i, at); continue; }
            self.rest(0.1);
            if !self.switch(i) { continue; }
            println!("  charge drawn at {:.0} s, {}%", self.secs, self.g.pct());
            self.bring(i);
            return true;
        }
        false
    }
    /// Is the straight line from here to the middle of its bay open for a loose piece?
    fn runway(&self, i: usize, from: V3) -> bool {
        let to = self.g.bays[self.g.parts[i].bay as usize].pos;
        let (d, r) = (to - from, self.g.parts[i].radius + 0.45);
        let (l, u) = (d.len(), d.norm());
        // only what stands near the line matters
        let near = |c: V3, big: f32| { let t = (c - from).dot(u).clamp(0.0, l); (from + u * t - c).len() < big };
        let parts: Vec<(usize, &Part)> = self.g.parts.iter().enumerate().filter(|(q, x)| *q != i && x.alive && near(self.g.ppos(*q), x.radius + r)).collect();
        let yard: Vec<&(V3, V3)> = self.g.yard.iter().filter(|(c, h)| near(*c, h.len() + r)).collect();
        (0..(l / 0.4) as i32).all(|k| { let p = from + u * (k as f32 * 0.4);
            parts.iter().all(|(_, x)| { let b = &self.g.bodies[x.body]; x.sdf(b.rot.inv(p - b.pos)).0 > r }) && yard.iter().all(|(c, h)| { let e = p - *c; e.x.abs() > h.x + r || e.y.abs() > h.y + r || e.z.abs() > h.z + r }) })
    }
    /// Loose, on no tether, and with something in the way of its bay.
    fn adrift(&self, i: usize) -> bool {
        let g = &self.g;
        g.parts[i].alive && g.loose(i) && *self.skip.get(&(200_000 + i)).unwrap_or(&0) < 16 && !g.tethers.iter().any(|t| matches!(t.a, End::Part(k, _) if g.parts[k].body == g.parts[i].body)) && !g.intake.iter().any(|n| n.body == g.parts[i].body) && !self.runway(i, g.ppos(i))
    }
    /// Is sprung steel still fixed within arm's reach of it? Then that comes off first.
    fn under(&self, i: usize) -> bool { let p = self.g.ppos(i); self.g.parts.iter().any(|q| q.alive && q.name == "Roof slab" && self.g.bodies[q.body].fixed && q.sdf(p).0 < 1.0) }
    fn bring(&mut self, i: usize) {
        *self.skip.entry(200_000 + i).or_default() += 1;
        let c = self.g.ppos(i);
        let same = |a: &Aim| a.hit == Hit::Part(i);
        if (c - self.g.eye).len() > 6.0 || !same(&self.g.cast(self.g.eye, (c - self.g.eye).norm(), 8.0, false)) {
            let Some(e) = self.stand(c, |_, a| same(a), 1.5, 4.5) else { return };
            if !self.go(e) { return; }
        }
        for _ in 0..4 {
            if !self.g.parts[i].alive || self.over() { return; }
            if self.runway(i, self.g.ppos(i)) { break; }
            // somewhere in the open, with the charge held ahead
            let at = self.g.ppos(i);
            let mut to = vec![];
            for _ in 0..600 { let e = at + self.rng.dir() * self.rng.r(1.0, 10.0); if sdf_fixed(&self.g, e) > 2.2 && self.runway(i, e) { to.push(e); if to.len() > 5 { break; } } }
            to.sort_by(|a, b| ((*a - at).len() + (*a - self.g.eye).len()).total_cmp(&((*b - at).len() + (*b - self.g.eye).len())));
            let Some(to) = to.into_iter().find(|e| self.path(*e).is_some()) else { break };
            let stay = self.g.eye;
            self.look_at(stay, |g| g.ppos(i));
            self.g.key(8, true);
            self.step();
            if self.g.grab.is_none() { self.g.key(8, false); continue; }
            self.slow = true;
            self.go(to);
            self.slow = false;
            self.g.key(8, false);
            self.step();
        }
    }
    /// With charges still fitted: what covers one comes off early, and what carries one stays put until it is drawn.
    fn order(&self, k: usize) -> f32 {
        let g = &self.g;
        let live = g.charge_ids();
        if live.is_empty() { return 0.0; }
        let j = &g.joints[k];
        if [j.a, j.b].iter().any(|&q| g.parts[q].name == "Roof slab") { return -200.0; }
        // then the plates that say what is behind them, and nothing that lets half a hull float off with a charge in it
        if g.pct() > 12 && [j.a, j.b].iter().any(|&q| g.parts[q].label == "CHARGE INSIDE") { return -100.0; }
        // the after drum stands in front of the second of those
        if g.pct() > 12 && g.jpos(k).z > 0.0 && [j.a, j.b].iter().any(|&q| ["Drum tie", "Drum wall", "Gun cradle", "Gun ring"].contains(&g.parts[q].name)) { return -60.0; }
        if [j.a, j.b].iter().any(|&q| g.parts[q].name == "Clamp lug") { return 600.0; }
        let near = |i: usize| g.joints.iter().any(|x| x.alive && (x.a == i || x.b == i) && [j.a, j.b].iter().any(|&q| q != i && (q == x.a || q == x.b) && !g.parts[q].anchor));
        if live.iter().any(|&i| g.fitted(i) && near(i)) { 400.0 } else { 0.0 }
    }
    /// "Have a keeper ready": a keeper cut off its rack beside an open magnet flies at it, so one comes off first and waits out of reach.
    fn ready(&mut self, m: usize) {
        let at = self.g.poles(m).0;
        for _ in 0..3 {
            let mut free: Vec<usize> = self.all(Role::Keeper).into_iter().filter(|&i| self.g.held(self.g.parts[i].body).is_none_or(|h| !h.seat)).collect();
            free.sort_by(|&a, &b| (self.g.ppos(a) - at).len().total_cmp(&(self.g.ppos(b) - at).len()));
            let Some(&i) = free.first() else { return };
            if self.g.loose(i) && (self.g.ppos(i) - at).len() > 8.5 { return; }
            while let Some(k) = (0..self.g.joints.len()).find(|&k| self.g.joints[k].alive && (self.g.joints[k].a == i || self.g.joints[k].b == i)) {
                let t = self.g.jpos(k);
                let Some(e) = self.stand(t, |_, a| a.hit == Hit::Joint(k), 2.0, 6.0) else { return };
                if !self.go(e) { return; }
                self.look_at(e, |g| g.jpos(k));
                for _ in 0..120 { if !self.g.joints[k].alive || self.over() { break; } let t = self.g.jpos(k); self.hold(e); self.turn(t); self.g.key(7, true); self.step(); self.g.key(7, false); }
            }
            let c = self.g.ppos(i);
            let side = if c.x >= 0.0 { 1.0 } else { -1.0 };
            let Some(e) = self.stand(c, |g, a| matches!(a.hit, Hit::Part(k) if g.parts[k].body == g.parts[i].body), 2.6, 4.0) else { continue };
            if self.go(e) && self.take(i, e) { self.haul(i, &[v(c.x * 0.5, 7.0, c.z - 1.0), v(side * 9.0, 7.0, c.z), at + v(side * 7.0, 9.0, 0.0)], |e| e + v(side, 0.3, 0.0) * 5.0, 3.0); let stay = self.g.eye; for _ in 0..90 { self.hold(stay); self.step(); } }
            self.g.key(8, false);
        }
    }
    /// Its keeper hangs inside the machine room. Take off whatever is over it, one panel at a time, and send that away. True once there is sky above.
    fn uncover(&mut self) -> bool {
        for _ in 0..8 {
            let Some(i) = self.all(Role::Keeper).into_iter().find(|&i| self.g.held(self.g.parts[i].body).is_none_or(|h| !h.seat)) else { return true };
            let c = self.g.ppos(i);
            let over = [ZERO, v(-1.1, 0.0, 0.0), v(1.1, 0.0, 0.0), v(0.0, 0.0, -0.3)].into_iter().find_map(|o| { let a = self.g.cast(c + o + v(0.0, 0.5, 0.0), v(0.0, 1.0, 0.0), 12.0, false); a.part.filter(|&p| p != i) });
            let Some(p) = over else { return true };
            for k in (0..self.g.joints.len()).filter(|&k| { let j = &self.g.joints[k]; j.alive && (j.a == p || j.b == p) }).collect::<Vec<_>>() {
                let t = self.g.jpos(k);
                let Some(e) = self.stand(t, |_, a| a.hit == Hit::Joint(k), 1.5, 6.0) else { continue };
                if !self.go(e) { continue; }
                self.look_at(e, |g| g.jpos(k));
                for _ in 0..160 { if !self.g.joints[k].alive || self.over() { break; } let t = self.g.jpos(k); self.hold(e); self.turn(t); self.g.key(7, true); self.step(); self.g.key(7, false); }
            }
            if self.g.loose(p) { let d = (self.g.ppos(p) - self.g.eye).len(); self.tie(d, p); self.rest(2.0); }
        }
        false
    }
    /// The engine magnet, once most of the ship is gone: cut its shield, tether that, slide it off and lay the last keeper.
    fn engine(&mut self) {
        let Some(m) = self.g.magnets().into_iter().find(|&m| self.g.shielded(m)) else { return };
        if !self.uncover() { return; }
        self.ready(m);
        for k in (0..self.g.joints.len()).filter(|&k| { let j = &self.g.joints[k]; j.alive && [j.a, j.b].iter().any(|&i| self.g.parts[i].role == Role::Shield) }).collect::<Vec<_>>() {
            let t = self.g.jpos(k);
            let Some(e) = self.stand(t, |_, a| a.hit == Hit::Joint(k), 1.5, 6.0) else { continue };
            if !self.go(e) { continue; }
            self.look_at(e, |g| g.jpos(k));
            for _ in 0..160 { if !self.g.joints[k].alive || self.over() { break; } let t = self.g.jpos(k); self.hold(e); self.turn(t); self.g.key(7, true); self.step(); self.g.key(7, false); }
        }
        if self.g.shielded(m) { return; }
        self.rest(0.5);
        self.close_magnets();
        println!("  last magnet closed at {:.0} s, {}% salvaged", self.secs, self.g.pct());
    }
    fn burn(&mut self, m: usize) {
        let t = self.g.poles(m).0;
        let Some(e) = self.stand(t, |_, a| a.hit == Hit::Part(m), 2.5, 9.0) else { return };
        if !self.go(e) { return; }
        let end = self.secs + 9.0;
        while self.g.pulls(m) && self.secs < end && !self.over() { let t = self.g.poles(m).0; self.hold(e); self.turn(t); self.g.key(7, true); self.step(); self.g.key(7, false); }
    }
    /// Seams that wait: the shield, the keeper it needs, and what the engine magnet hangs on.
    fn waits(&self, k: usize) -> bool {
        let j = &self.g.joints[k];
        let Some(m) = self.g.magnets().into_iter().find(|&m| self.g.parts[m].label == "ENGINE" && self.g.parts[m].content > 0.0 && !self.g.mag.holds.iter().any(|h| h.seat && h.magnet == m)) else { return false };
        // and the stern stays bolted to the ship: a live magnet adrift is nobody's friend
        [j.a, j.b].iter().any(|&i| i == m || self.g.parts[i].role == Role::Keeper) || !self.g.loose(m) && self.g.cluster(self.g.leaves(k)).contains(&m)
    }
    fn play(&mut self) {
        self.make_safe();
        let (mut idle, mut tries) = (0, 0);
        let mut slack = self.secs;
        while !self.over() && self.secs < 3600.0 && idle < 60 {
            // a tank that is loose but still here after a minute has a snagged tether: let go and send it again
            if !self.all(Role::ColdTank).iter().any(|&i| self.g.loose(i)) { slack = self.secs; } else if self.secs > slack + 60.0 { self.tap(11); slack = self.secs; }
           
            if self.g.which == HARROW && self.g.joints.iter().filter(|j| j.alive).count() < 100 { self.engine(); }
            // an open magnet comes first; when nothing else works, heat does
            if let Some(m) = self.g.magnets().into_iter().find(|&m| self.g.pulls(m)) {
                tries += 1;
                if tries < 8 { self.close_magnets(); } else { self.burn(m); }
            }
            if self.hot() || self.unload() || self.send() || self.cut() { idle = 0; continue; }
            idle += 1;
            if !self.g.hinges.is_empty() { self.breaker(); }
            if idle == 3 { self.engine(); }
            // a stream can shove the player right up to a bay, where no route starts: back off first
            if idle == 3 && !self.g.melts.is_empty() { for _ in 0..180 { let e = self.g.eye; let b = self.g.bays.iter().map(|b| b.pos).min_by(|a, b| (*a - e).len().total_cmp(&(*b - e).len())).unwrap(); self.drive((e - b).norm() * 3.0); self.step(); } }
            // tethers in flight: wait a little, then free any that never arrive
            self.rest(1.5);
            if idle % 12 == 11 { self.tap(11); }
        }
    }
}
/// Inside the space a turning cage sweeps.
fn swept(g: &Game, p: V3) -> bool {
    (0..g.rotors.len()).any(|k| g.rotors[k].w > 0.0 && g.caged(k) && (p.x * p.x + p.y * p.y).sqrt() < 4.1 && {
        let z: Vec<f32> = (0..g.parts.len()).filter(|&i| g.rotor_of(i) == Some(k) && g.parts[i].name == "Wheel spider").map(|i| g.parts[i].pos.z).collect();
        !z.is_empty() && p.z > z.iter().fold(99.0, |a: f32, &b| a.min(b)) - 0.65 && p.z < z.iter().fold(-99.0, |a: f32, &b| a.max(b)) + 0.8
    })
}
fn sdf_fixed(g: &Game, p: V3) -> f32 { let _ = sdf; if swept(g, p) { return -1.0; } let mut m = 9.0f32; for q in g.parts.iter().filter(|q| q.alive) { let b = &g.bodies[q.body]; if !b.fixed { continue; } let l = b.rot.inv(p - b.pos); if (l - q.pos).len() - q.radius < m { m = m.min(q.sdf(l).0); } } m }

/// The pars are double the fastest of seeds 1, 2, 3, 5, 8, 13, 21 and 99. Each test below plays the seed that was fastest, so it also shows
/// that the par comes from a real shift. Set SEED to try another player; a slower one may miss the score asked for here.
fn finish(s: usize, seed: u32) {
    let mut b = Bot::seeded(s, seed);
    b.play();
    let g = &b.g;
    let left: Vec<_> = g.parts.iter().filter(|p| p.alive).map(|p| p.name).collect();
    println!("{}: {}% in {:.0} s of play, {} shots, suit {:.0}, lost {:.0} and burned {:.0}, {:?}, left {left:?}\n  {:?} {}", SHIPS[s].name, g.pct(), b.secs, g.shot.n, g.suit, g.lost - g.burned, g.burned, g.phase, b.why, g.towed);
    if g.rad.dose > 0.0 { println!("  dose {:.0}%", g.rad.dose * 100.0); }
    let (sc, slips) = (g.score(), g.slips.iter().map(|x| (x.name, x.count)).collect::<Vec<_>>());
    println!("  score {sc:?} = {}, clock {:.0} s of a {:.0} s target, mishaps {slips:?}", sc.iter().sum::<u32>(), g.clock, SHIPS[s].par);
    // par is double the fastest of eight, so it can never be more than double this one.
    assert!(SHIPS[s].par <= g.clock * 2.0 + 5.0, "the par of {} s is a gift: this shift took {:.0} s", SHIPS[s].par, g.clock);
    if std::env::var("SEED").is_err() { assert!(SHIPS[s].par >= g.clock * 2.0 - 10.0, "nobody did {} in half its par: {:.0} s", SHIPS[s].name, g.clock); }
    assert!(g.pct() >= 95, "{} reached {}%", SHIPS[s].name, g.pct());
    assert!(sc[0] >= 475 && sc[1] >= 200, "a good, quick shift scores well: {sc:?}");
}
/// Blowing the Quick Linnet's tanks from out of range opens the bay, but must pay worse than doing the job.
#[test] fn blowing_the_skiff_open_pays_worse() {
    let mut b = Bot::new(LINNET);
    let k = common::seam_of(&b.g, "Feed line", "Feed line")[0];
    let t = b.g.jpos(k);
    let e = b.stand(t, |_, a| a.hit == Hit::Joint(k), 11.0, 12.8).expect("no far view of the collar");
    b.go(e);
    b.look_at(e, |g| g.jpos(k));
    for _ in 0..90 { if !b.g.joints[k].alive { break; } let t = b.g.jpos(k); b.hold(e); b.turn(t); b.g.key(7, true); b.step(); b.g.key(7, false); }
    b.rest(9.0);
    assert!(b.all(Role::Tank).is_empty(), "the tanks did not go");
    b.play();
    let (g, sc) = (&b.g, b.g.score());
    println!("blown open: {}% in {:.0} s, score {sc:?}", g.pct(), b.secs);
    assert!(sc.iter().sum::<u32>() < 700, "a cheat scored {sc:?}");
}
#[test] fn plays_the_mudlark() { finish(0, 3) }
#[test] fn plays_the_paper_heron() { finish(1, 5) }
#[test] fn plays_the_tin_orchard() { finish(2, 21) }
#[test] fn plays_the_quiet_thunder() { finish(3, 3) }
#[test] fn plays_the_winter_assembly() { finish(4, 21) }
#[test] fn plays_the_quick_linnet() { finish(LINNET, 3) }
#[test] fn plays_the_slow_burdock() { finish(BURDOCK, 99) }
#[test] fn plays_the_borrowed_shade() { finish(SHADE, 2) }
#[test] fn plays_the_lean_almanac() { finish(ALMANAC, 21) }
#[test] fn plays_the_patient_harrow() { finish(HARROW, 13) }
#[test] fn plays_the_grave_courtesy() { finish(COURTESY, 5) }
#[test] fn plays_the_slow_avalanche() { finish(AVALANCHE, 21) }
#[test] fn plays_the_unrung_bell() { finish(UNRUNG, 3) }
/// Skipping the new job on Unrung Bell must not pay: open the breaker, let every drop freeze, cut the rest as usual.
#[test] fn ignoring_the_metal_does_not_pay() {
    let mut b = Bot::new(UNRUNG);
    b.lazy = true;
    b.play();
    let sc = b.g.score();
    println!("lazy: {}% {sc:?} in {:.0} s, {:?}", b.g.pct(), b.secs, b.g.slips.iter().map(|x| (x.name, x.count)).collect::<Vec<_>>());
    // a careful shift scores 890 to 1000
    assert!(sc.iter().sum::<u32>() < 750 && sc[2] < 100, "{sc:?}");
}
#[test] fn plays_the_evening_ropewalk() { finish(ROPEWALK, 3) }
#[test] fn plays_the_careful_noon() { finish(CAREFUL, 99) }
