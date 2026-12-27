//! A scripted player that finishes every ship the way a person would: flying, looking, clicking and pressing keys.
//! It only ever calls `key`, `look` and `step`. It reads the ship to decide what to do, but never moves anything itself.
mod common;
use common::sdf;
use ship_wrecker::{machines::Run, systems::DRAIN, math::*, ships::*, sim::*};
use std::collections::{BinaryHeap, HashMap, HashSet};

const CELL: f32 = 0.5;
type Cell = (i32, i32, i32);
fn cell(p: V3) -> Cell { ((p.x / CELL).round() as i32, (p.y / CELL).round() as i32, (p.z / CELL).round() as i32) }
fn spot(c: Cell) -> V3 { v(c.0 as f32 * CELL, c.1 as f32 * CELL, c.2 as f32 * CELL) }

struct Bot { talk: bool, sprung: (usize, f32, u32), seen: HashSet<usize>, last: String, g: Game, secs: f32, skip: HashMap<usize, u32>, rng: Rng, why: Vec<String> }
impl Bot {
    fn new(s: usize) -> Bot { let mut g = Game::new(); g.save.ext.open = (1 << SHIPS.len()) - 2; g.save.up = [s.min(4) as u8; 6]; g.start(s); Bot { sprung: (0, 0.0, 0), talk: std::env::var("TALK").is_ok(), seen: HashSet::new(), last: String::new(), g, secs: 0.0, skip: HashMap::new(), rng: Rng(std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(99)), why: vec![] } }
    fn over(&self) -> bool { self.g.phase != Phase::Play }
    /// TALK=1 also names every large lump that comes adrift.
    fn lumps(&mut self) {
        let g = &self.g;
        let n = g.parts.iter().filter(|p| p.load).count();
        if n != self.sprung.0 { self.sprung = (n, self.secs, g.pct() as u32); }
        for (b, q) in g.bodies.iter().enumerate().filter(|(_, q)| q.alive && !q.fixed) { let n = g.parts.iter().filter(|p| p.alive && p.body == b).count(); if n >= 20 && self.seen.insert(b) { let mut l: Vec<_> = g.parts.iter().filter(|p| p.alive && p.body == b).map(|p| p.name).collect(); l.sort(); l.dedup(); println!("    ADRIFT {:.0} s: {n} parts, {:.0} kg, by {}, {l:?}", self.secs, q.mass, self.last); } }
    }
    fn step(&mut self) { self.g.step(); self.secs += DT; if self.talk { self.lumps(); } self.g.ev.clear(); for (m, k) in std::mem::take(&mut self.g.msgs) { if k == 2 { self.why.push(format!("{:.0}s {m}", self.secs)); } } }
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
            for b in &g.bays { let d = p - b.pos; if d.x.abs() < 5.6 && d.y.abs() < 5.6 && d.z.abs() < 5.6 { return -1.0; } }
            // nobody flies through a machine that can still move
            if g.reached(p, 0.5).is_some() { return -1.0; }
            let mut m = 9.0f32;
            for q in g.parts.iter().filter(|q| q.alive && !(q.role == Role::Door && !q.on)) { let b = &g.bodies[q.body]; if !b.fixed { continue; } let l = b.rot.inv(p - b.pos); if (l - q.pos).len() - q.radius < m { m = m.min(q.sdf(l).0); } }
            m
        })
    }
    /// Close by with nothing in between: a tight spot the player is already in, not one on the far side of a wall.
    fn beside(&self, p: V3) -> bool { let d = p - self.g.eye; d.len() <= 0.9 && (self.g.which != 6 || d.len() < 1e-3 || self.g.cast(self.g.eye, d.norm(), d.len(), false).part.is_none()) }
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
                for x in -1..=1 { for y in -1..=1 { for w in -1..=1 { let n = (c.0 + x, c.1 + y, c.2 + w); if !met.contains(&n) && (self.clear(spot(n), &mut seen) >= 0.47 || self.beside(spot(n))) { met.insert(n); open.push(n); } } } }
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
                if room < 0.47 && n != z && !self.beside(spot(n)) { continue; }
                let step = (spot(n) - spot(c)).len() * if room < 0.8 { 2.2 } else { 1.0 };
                if cost.get(&n).is_none_or(|o| base + step < o.0 - 1e-4) { cost.insert(n, (base + step, c)); heap.push((std::cmp::Reverse(((base + step + est(n) * 1.3) * 1000.0) as i64), n)); }
            } } }
        }
        None
    }
    fn sight(&self, a: V3, b: V3) -> bool {
        let d = b - a;
        let n = (d.len() / 0.25).ceil() as i32;
        (1..n).all(|k| sdf_fixed(&self.g, a + d * (k as f32 / n as f32)) > 0.5)
    }
    /// Fly there, opening doors on the way.
    fn go(&mut self, to: V3) -> bool {
        let Some(mut way) = self.path(to) else { return false };
        let mut stuck = 0;
        let mut limit = self.secs + 14.0 + way.len() as f32;
        let mut mark = (self.secs, self.g.eye);
        while !way.is_empty() && !self.over() {
            if self.secs > limit { self.stop(); return false; }
            // something loose is in the way: shove it clear
            if self.secs - mark.0 > 1.5 {
                if (self.g.eye - mark.1).len() < 0.4 {
                    let p = way[0];
                    for _ in 0..60 { self.drive(ZERO); let on = self.turn(p); self.step(); if on { break; } }
                    for _ in 0..3 { self.tap(12); let e = self.g.eye; for _ in 0..30 { self.hold(e); self.step(); } }
                    limit += 2.0;
                    stuck += 1;
                    if stuck > 8 { return false; }
                }
                mark = (self.secs, self.g.eye);
            }
            // cut corners where there is room
            while way.len() > 1 && self.sight(self.g.eye, way[1]) { way.remove(0); }
            let d = way[0] - self.g.eye;
            if d.len() < if way.len() == 1 { 0.2 } else { 0.45 } { way.remove(0); continue; }
            // a closed door ahead is opened, not rammed
            let ahead = self.g.cast(self.g.eye, d.norm(), d.len().min(3.0), false);
            if let Some(i) = ahead.part { if self.g.parts[i].role == Role::Door && !self.g.parts[i].on && !self.g.loose(i) {
                for _ in 0..90 { let p = ahead.p; self.drive(ZERO); let on = self.turn(p); self.step(); if on { break; } }
                if self.g.usable().is_some_and(|u| u.0 == i) { self.tap(13); }
                let e = self.g.eye;
                for _ in 0..60 { self.hold(e); self.step(); }
                stuck += 1; if stuck > 6 { return false; }
                continue;
            } }
            let top = if way.len() == 1 || sdf_fixed(&self.g, self.g.eye) < 1.0 { (d.len() * 9.0).sqrt().min(3.2) } else { (d.len() * 9.0).sqrt().min(6.0) };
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
            if want(&self.g, &a) && sdf_fixed(&self.g, e) > 0.6 && self.g.reached(e, 0.5).is_none() && !self.g.bays.iter().any(|b| (e - b.pos).len() < 9.0) { found.push(e); if found.len() > 7 { break; } }
        }
        found.sort_by(|a, b| (*a - from).len().total_cmp(&(*b - from).len()));
        found.into_iter().take(3).find(|e| self.path(*e).is_some())
    }
    fn look_at(&mut self, stay: V3, t: impl Fn(&Game) -> V3) { for _ in 0..80 { let p = t(&self.g); self.hold(stay); let on = self.turn(p); self.step(); if on || self.over() { break; } } }
    fn switch(&mut self, i: usize) -> bool {
        let t = self.g.world(i, self.g.parts[i].prims[0].pos);
        let Some(e) = self.stand(t, |_, a| a.hit == Hit::Part(i), 1.2, 4.5) else { return false };
        if !self.go(e) { return false; }
        self.look_at(e, |g| g.world(i, g.parts[i].prims[0].pos));
        if self.g.usable().is_some_and(|u| u.0 == i) { self.tap(13); return true; }
        false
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
        if !self.go(by) { return; }
        self.look_at(by, |_| tp);
        for _ in 0..300 { if self.g.machines[m].run == Run::Creeping { break; } self.hold(by); self.turn(tp); self.step(); }
        // an arm stopped early creeps on to its mark by itself
        for _ in 0..240 { if self.g.machines[m].lined_up() { break; } self.hold(by); self.turn(tp); self.step(); }
        self.tap(13);
        if std::env::var("TALK").is_ok() { let q = &self.g.machines[m]; println!("    {:?} place {:.2} off {:.2} m, {:?}", q.run, q.place(), (q.place() - mark) * q.plan.path.len(), self.g.aim.t); }
    }
    fn rest(&mut self, secs: f32) { let e = self.g.eye; for _ in 0..(secs * 60.0) as i32 { self.hold(e); self.step(); if self.over() { return; } } }
    fn all(&self, r: Role) -> Vec<usize> { (0..self.g.parts.len()).filter(|&i| self.g.parts[i].alive && self.g.parts[i].role == r).collect() }
    /// Fly straight through a list of places without stopping to plan. For timed runs past a machine.
    fn dash(&mut self, way: &[V3]) {
        for (k, &p) in way.iter().enumerate() {
            let last = k + 1 == way.len();
            for _ in 0..480 {
                let d = p - self.g.eye;
                if d.len() < if last { 0.12 } else { 0.35 } || self.over() { break; }
                self.drive(d.norm() * if last { (d.len() * 8.0).sqrt().min(3.0) } else { 3.0 });
                self.turn(p + d); self.step();
                if std::env::var("TRACE").is_ok() && (self.secs * 60.0) as i32 % 15 == 0 { println!("    {:.1}s beat {:.1} at {:.2?} v {:.1} arms {:.2?} suit {:.0}", self.secs, self.g.time % 12.0, self.g.eye, self.g.vel.len(), [3, 4].map(|m| self.g.parts[self.g.machines[m].plan.movers[0]].pos.z), self.g.suit); }
            }
        }
        let e = way[way.len() - 1]; for _ in 0..20 { self.hold(e); self.step(); }
    }
    /// Wait here until the beat stands between two seconds.
    fn beat(&mut self, from: f32, to: f32) { let e = self.g.eye; for _ in 0..900 { let t = self.g.time % ship_wrecker::machines::BEAT; if t >= from && t <= to || self.over() { break; } self.hold(e); self.step(); } }
    /// From here, aim at a control and use it once the beat stands between two seconds.
    fn press(&mut self, e: V3, i: usize, from: f32, to: f32) -> bool {
        for _ in 0..1000 {
            let t = self.g.world(i, self.g.parts[i].prims[0].pos);
            self.hold(e); self.turn(t); self.step();
            if self.over() { return false; }
            let b = self.g.time % ship_wrecker::machines::BEAT;
            if b >= from && b <= to && self.g.usable().is_some_and(|u| u.0 == i) { self.tap(13); return true; }
        }
        false
    }
    /// The Plain Walnut: hold the gate up, follow the second arm down the aisle, then lock out both arms from the alcoves behind the racks.
    fn strongroom(&mut self) {
        for _ in 0..6 { if self.g.machines[1].run == Run::Pinned { break; } self.pin(1); }
        for (m, e, a, z) in [(4usize, v(1.15, -1.2, 3.4), 5.1, 6.4), (3, v(-1.1, 1.2, 3.4), 11.1, 11.9)] {
            if self.over() { return; }
            // through the gate, wait in the pocket behind it, then follow the second arm down the starboard side
            if m == 4 { self.go(v(0.35, -2.25, -4.9)); self.dash(&[v(0.35, -2.25, -3.1), v(0.6, -2.3, -3.08)]); let l = v(0.6, -2.3, 0.0); self.look_at(v(0.6, -2.3, -3.08), |_| l); self.beat(2.6, 2.9); self.dash(&[v(0.68, -2.3, 2.4), v(0.8, -2.0, 3.1), e]); }
            else { self.beat(3.2, 3.6); self.dash(&[v(0.9, 0.9, 3.1), v(-0.9, 1.2, 3.1), e]); }
            for _ in 0..4 {
                if self.g.machines[m].run == Run::Pinned || self.over() { break; }
                let (st, pn) = (self.g.machines[m].plan.stop, self.g.machines[m].plan.pin);
                if !self.press(e, st, a, z) { continue; }
                for _ in 0..200 { if self.g.machines[m].run == Run::Creeping { break; } self.hold(e); self.step(); }
                self.press(e, pn, 0.0, 12.0);
            }
            if self.g.machines[m].run != Run::Pinned { self.why.push(format!("never pinned the {}: {:?}", self.g.machines[m].plan.name, self.g.usable())); }
        }
        let e = v(-1.15, -0.3, 3.5);
        self.dash(&[v(-1.15, 0.6, 3.5), e]);
        for i in self.all(Role::Breaker) { if !self.press(e, i, 0.0, 12.0) { self.why.push("could not reach the breaker".into()); } }
        let bottles = self.all(Role::Bottle);
        for (k, ms) in [(0usize, vec![]), (1, vec![2usize, 0])] {
            for m in ms { for _ in 0..6 { if self.g.machines[m].run == Run::Pinned { break; } self.pin(m); } if self.g.machines[m].run != Run::Pinned { self.why.push(format!("never pinned the {}", self.g.machines[m].plan.name)); } }
            let i = bottles[k];
            if k == 0 { let e = v(-1.15, -1.9, 3.5); self.dash(&[e]); self.press(e, i, 0.0, 12.0); }
            for _ in 0..5 { if self.g.parts[i].on || self.over() { break; } self.switch(i); }
            if !self.g.parts[i].on { self.why.push(format!("never bled the {}", self.g.parts[i].name)); }
        }
        self.rest(4.0);
    }
    /// Nothing but its own ship can be seen from around it: something has to come off first.
    fn buried(&mut self, i: usize) -> bool {
        let t = self.g.world(i, self.g.parts[i].prims[0].pos);
        self.stand(t, |_, a| a.hit == Hit::Part(i), 1.2, 4.5).is_none()
    }
    /// A bottle that was out of reach at the start is bled as soon as the way to it is open.
    fn bleed(&mut self) -> bool {
        for i in self.all(Role::Bottle) {
            if self.g.parts[i].on || self.g.parts[i].content <= 0.02 || self.g.machine_use(i).is_none() || self.buried(i) { continue; }
            if self.switch(i) { if std::env::var("TALK").is_ok() { println!("  {} bled at {:.0} s, {}% done", self.g.parts[i].name, self.secs, self.g.pct()); } self.rest(6.0); return true; }
        }
        false
    }
    fn make_safe(&mut self) {
        // bow to stern, one machine opening the way to the next
        if self.g.which == 6 { self.strongroom(); }
        else if !self.g.machines.is_empty() {
            for m in [0, 1, 2, 3, 4] {
                // the supply is in the same room as the gate handle
                if m == 3 { for i in self.all(Role::Breaker) { for _ in 0..4 { if self.switch(i) { break; } } } }
                let (mut n, from) = (0, self.secs); while self.g.machines[m].run != Run::Pinned && n < 6 && !self.over() { self.pin(m); n += 1; } if self.g.machines[m].run != Run::Pinned { self.why.push(format!("never pinned the {}", self.g.machines[m].plan.name)); }
                if std::env::var("TALK").is_ok() { println!("  {} in {:.0} s, {n} tries, at {:.0} s", self.g.machines[m].plan.name, self.secs - from, self.secs); }
            }
            for i in self.all(Role::Bottle) { if !self.g.joints.iter().any(|j| j.alive && j.line == Line::Gas && (j.a == i || j.b == i)) || self.buried(i) { continue; } let mut n = 0; while !self.g.parts[i].on && n < 5 && !self.over() { self.switch(i); n += 1; } if !self.g.parts[i].on { self.why.push(format!("never bled the {}: {:?}", self.g.parts[i].name, self.g.msgs.last())); } }
            self.rest(1.0);
        }
        for (r, wait) in [(Role::FuelValve, 0.2), (Role::Purge, 4.0), (Role::Breaker, DRAIN + 1.0), (Role::Feed, 0.2), (Role::AirValve, 0.2), (Role::Coolant, 13.0)] {
            if r == Role::Breaker && !self.g.machines.is_empty() { continue; }
            for i in self.all(r) { let mut ok = false; for _ in 0..4 { if self.switch(i) { ok = true; break; } } if !ok { self.why.push(format!("could not reach {}", self.g.parts[i].name)); } self.rest(wait); if self.over() { return; } }
        }
        for _ in 0..40 { if self.g.rooms.iter().all(|r| r.p < 0.03) { break; } self.rest(0.5); }
    }
    /// Tether every loose piece in reach, nearest first.
    fn send(&mut self) -> bool {
        if self.g.tethers.len() >= self.g.tether_max() { return false; }
        let used = |g: &Game, b: usize| g.tethers.iter().any(|t| matches!(t.a, End::Part(k, _) if g.parts[k].body == b)) || g.intake.iter().any(|n| n.body == b);
        let mut list: Vec<(f32, usize)> = (0..self.g.parts.len()).filter(|&i| { let g = &self.g; g.parts[i].alive && g.loose(i) && !used(g, g.parts[i].body) && !g.parts.iter().any(|q| q.alive && q.body == g.parts[i].body && q.bay != g.parts[i].bay) })
            .map(|i| (if self.g.parts[i].role == Role::Ember { 0.0 } else { (self.g.ppos(i) - self.g.eye).len() }, i)).collect();
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (d, i) in list.into_iter().take(4) {
            let same = |g: &Game, a: &Aim| match a.hit { Hit::Part(k) => g.parts[k].body == g.parts[i].body, _ => false };
            let c = self.g.world(i, self.g.parts[i].prims[0].pos);
            let bay = self.g.parts[i].bay as usize;
            let open = |g: &Game, e: V3| [ZERO, v(0.0, 2.5, 0.0), v(0.0, -2.5, 0.0), v(0.0, 0.0, 2.5)].into_iter().map(|o| g.bays[bay].pos + o).find(|p| g.cast(e, (*p - e).norm(), 80.0, true).hit == Hit::Bay(bay));
            let here = d < 18.0 && (c - self.g.eye).len() < 18.0 && same(&self.g, &self.g.cast(self.g.eye, (c - self.g.eye).norm(), 22.0, false)) && open(&self.g, self.g.eye).is_some();
            if !here {
                let e = self.stand(c, |g, a| same(g, a) && open(g, a.p - (a.p - c).norm() * 0.0).is_some() || same(g, a), 2.0, 13.0);
                let Some(e) = e else { continue };
                if !self.go(e) { continue; }
            }
            let stay = self.g.eye;
            self.look_at(stay, |g| g.world(i, g.parts[i].prims[0].pos));
            if !same(&self.g, &self.g.cast(self.g.eye, self.g.fwd(), 23.0, false)) { continue; }
            self.tap(10);
            if self.g.pending.is_none() { continue; }
            // find somewhere the bay can be seen from
            let mut aim = open(&self.g, self.g.eye);
            for _ in 0..12 {
                if aim.is_some() || self.over() { break; }
                let to = self.g.eye.norm() * (self.g.bodies[0].radius + 3.0) + self.rng.dir() * 5.0;
                self.go(to);
                aim = open(&self.g, self.g.eye);
            }
            let Some(p) = aim else { self.tap(11); continue };
            let stay = self.g.eye;
            self.look_at(stay, |_| p);
            self.tap(10);
            return true;
        }
        false
    }
    /// Pick a seam in reach, fly to it and shoot until it parts.
    fn cut(&mut self) -> bool {
        let e = self.g.eye;
        // the ember's own seams wait until the rest of its hall is open
        let ember = |g: &Game, k: usize| [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Ember);
        let holds = |g: &Game, k: usize| { let cradle = |i: usize| g.joints.iter().any(|j| j.alive && (j.a == i && g.parts[j.b].role == Role::Ember || j.b == i && g.parts[j.a].role == Role::Ember)); cradle(g.joints[k].a) || cradle(g.joints[k].b) };
        let pump = |g: &Game, k: usize| [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Coolant) && g.parts.iter().any(|p| p.alive && p.role == Role::Ember);
        let hot = (0..self.g.machines.len()).any(|m| !self.g.dead(m)) || self.all(Role::Bottle).iter().any(|&i| self.g.parts[i].content > 0.02);
        let mut still = 0;
        let mut list: Vec<(f32, usize)> = (0..self.g.joints.len()).filter(|&k| self.g.joints[k].alive && !(hot && self.g.machine_risk(&[k]).is_some())).map(|k| ((self.g.jpos(k) - e).len() + 40.0 * *self.skip.get(&k).unwrap_or(&0) as f32 + if ember(&self.g, k) { 500.0 } else if pump(&self.g, k) || holds(&self.g, k) { 900.0 } else { 0.0 }, k)).collect();
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, k) in list.into_iter().take(6) {
            // cool it again right before letting it go
            if ember(&self.g, k) && self.g.soak < 15.0 { for i in self.all(Role::Coolant) { if self.switch(i) { self.rest(12.0); } } }
            let t = self.g.jpos(k);
            let here = self.g.cast(e, (t - e).norm(), LASER_RANGE - 1.0, false).hit == Hit::Joint(k);
            let to = if here { Some(e) } else { self.stand(t, |_, a| a.hit == Hit::Joint(k), 1.2, 6.0) };
            let Some(to) = to else { *self.skip.entry(k).or_default() += 1; continue };
            if !here && !self.go(to) { *self.skip.entry(k).or_default() += 1; continue; }
            if self.talk { let j = &self.g.joints[k]; self.last = format!("{} / {}", self.g.parts[j.a].name, self.g.parts[j.b].name); }
            self.look_at(to, |g| g.jpos(k));
            for _ in 0..90 { if !self.g.joints[k].alive || self.over() { break; } let t = self.g.jpos(k); self.hold(to); let on = self.turn(t); let aimed = self.g.cast(self.g.eye, self.g.fwd(), 20.0, false).part; if hot && (self.g.machine_risk(&self.g.marked).is_some() || aimed.is_some_and(|i| self.g.machine_state(i) > 0 || self.g.carries(i).is_some())) { if on { self.tap(14); } still = 0; self.step(); continue; } still = if on { still + 1 } else { 0 }; if hot && still < 6 { self.step(); continue; } self.g.key(7, true); self.step(); self.g.key(7, false); }
            if !self.g.joints[k].alive { return true; }
            *self.skip.entry(k).or_default() += 1;
        }
        false
    }
    fn play(&mut self) {
        // MODE=reckless never touches a handle, a pin or a valve: what does skipping the job cost?
        if std::env::var("MODE").as_deref() != Ok("reckless") { self.make_safe(); }
        let mut idle = 0;
        let talk = self.talk;
        let (mut spent, mut mark) = ([0.0f32; 3], self.secs);
        if talk { println!("  made safe at {:.0} s", self.secs); }
        while !self.over() && self.secs < 3600.0 && idle < 60 {
            // TALK=1 shows where a shift goes: a line every two minutes, and any one step that took over 20 s
            let (t0, sent) = (self.secs, self.send());
            let t1 = self.secs;
            let done = sent || self.bleed() || self.cut();
            spent[0] += t1 - t0; spent[1] += self.secs - t1;
            if talk && self.secs - t0 > 20.0 { println!("    {:.0} s: {:.0} s sending, {:.0} s cutting, {}", self.secs, t1 - t0, self.secs - t1, if done { "done" } else { "for nothing" }); }
            if talk && self.secs - mark > 120.0 { mark = self.secs; println!("  {:.0} s: {}%, {} parts left, {} loose, sending {:.0} cutting {:.0} waiting {:.0}", self.secs, self.g.pct(), self.g.parts.iter().filter(|p| p.alive).count(), (0..self.g.parts.len()).filter(|&i| self.g.parts[i].alive && self.g.loose(i)).count(), spent[0], spent[1], spent[2]); }
            if done { idle = 0; continue; }
            idle += 1;
            spent[2] += 1.5;
            // tethers in flight: wait a little, then free any that never arrive
            self.rest(1.5);
            if idle % 12 == 11 { self.tap(11); }
        }
    }
}
fn sdf_fixed(g: &Game, p: V3) -> f32 { let _ = sdf; let mut m = 9.0f32; for q in g.parts.iter().filter(|q| q.alive) { let b = &g.bodies[q.body]; if !b.fixed { continue; } let l = b.rot.inv(p - b.pos); if (l - q.pos).len() - q.radius < m { m = m.min(q.sdf(l).0); } } m }

/// Set SEED to try another player. The pars come from the fastest of seeds 1, 2, 3, 5, 8, 13, 21 and 99.
fn finish(s: usize) {
    let mut b = Bot::new(s);
    b.play();
    if b.talk { println!("  last loaded part let go at {:.0} s, {}% paid; {:.0} of {:.0} marks lost", b.sprung.1, b.sprung.2, b.g.lost, b.g.total); }
    let g = &b.g;
    let left: Vec<_> = g.parts.iter().filter(|p| p.alive).map(|p| p.name).collect();
    println!("{}: {}% in {:.0} s of play, {} shots, suit {:.0}, lost {:.0}, {:?}, left {left:?}\n  {:?} {}", SHIPS[s].name, g.pct(), b.secs, g.shot.n, g.suit, g.lost, g.phase, b.why, g.towed);
    let (sc, slips) = (g.score(), g.slips.iter().map(|x| (x.name, x.count)).collect::<Vec<_>>());
    println!("  score {sc:?} = {}, clock {:.0} s of a {:.0} s target, mishaps {slips:?}", sc.iter().sum::<u32>(), g.clock, SHIPS[s].par);
    assert!(g.pct() >= 95, "{} reached {}%", SHIPS[s].name, g.pct());
    assert!(sc[0] >= 475 && sc[1] >= 200 && g.save.ext.score[s] as u32 >= OPENS.get(s).copied().unwrap_or(0), "a good, quick shift scores well: {sc:?}");
}
#[test] fn plays_the_mudlark() { finish(0) }
#[test] fn plays_the_paper_heron() { finish(1) }
#[test] fn plays_the_tin_orchard() { finish(2) }
#[test] fn plays_the_quiet_thunder() { finish(3) }
#[test] fn plays_the_winter_assembly() { finish(4) }
#[test] fn plays_the_patient_hammer() { finish(5) }
#[test] fn plays_the_plain_walnut() { finish(6) }
