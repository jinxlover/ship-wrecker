//! A scripted player that finishes every ship the way a person would: flying, looking, clicking and pressing keys.
//! It only ever calls `key`, `look` and `step`. It reads the ship to decide what to do, but never moves anything itself.
mod common;
use common::{live_on_line, named, sdf, valve_of};
use ship_wrecker::{systems::DRAIN, math::*, ships::*, sim::*};
use std::collections::{BinaryHeap, HashMap, HashSet};

const CELL: f32 = 0.5;
type Cell = (i32, i32, i32);
fn cell(p: V3) -> Cell { ((p.x / CELL).round() as i32, (p.y / CELL).round() as i32, (p.z / CELL).round() as i32) }
fn spot(c: Cell) -> V3 { v(c.0 as f32 * CELL, c.1 as f32 * CELL, c.2 as f32 * CELL) }

struct Bot { g: Game, secs: f32, skip: HashMap<usize, u32>, rng: Rng, why: Vec<String>, skip_gas: bool, skip_stern: bool, dump: bool, stern: bool }
impl Bot {
    fn new(s: usize) -> Bot { let mut g = Game::new(); g.save.ext.open = 62; g.save.up = [s.min(4) as u8; 6]; g.start(s); Bot { g, secs: 0.0, skip: HashMap::new(), rng: Rng(std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(99)), why: vec![], skip_gas: false, skip_stern: false, dump: false, stern: false } }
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
            let mut m = 9.0f32;
            for q in g.parts.iter().filter(|q| q.alive && !(q.role == Role::Door && !q.on)) { let b = &g.bodies[q.body]; if !b.fixed { continue; } let l = b.rot.inv(p - b.pos); if (l - q.pos).len() - q.radius < m { m = m.min(q.sdf(l).0); } }
            m
        })
    }
    /// Shortest way through open space and doorways, as a list of points.
    fn path(&self, to: V3) -> Option<Vec<V3>> {
        let mut seen = HashMap::new();
        let (a, z) = (cell(self.g.eye), cell(to));
        let est = |c: Cell| (spot(c) - spot(z)).len();
        let mut heap = BinaryHeap::new();
        let mut cost: HashMap<Cell, (f32, Cell)> = HashMap::from([(a, (0.0, a))]);
        heap.push((std::cmp::Reverse((est(a) * 1000.0) as i64), a));
        let mut done = HashSet::new();
        while let Some((_, c)) = heap.pop() {
            if !done.insert(c) { continue; }
            if done.len() > 60000 { return None; }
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
                if room < 0.47 && n != z && (spot(n) - self.g.eye).len() > 0.9 { continue; }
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
    fn stand(&mut self, t: V3, want: impl Fn(&Game, &Aim) -> bool, near: f32, far: f32) -> Option<V3> { self.stand_at(t, |g, a, _| want(g, a), near, far) }
    fn stand_at(&mut self, t: V3, want: impl Fn(&Game, &Aim, V3) -> bool, near: f32, far: f32) -> Option<V3> {
        let from = self.g.eye;
        let mut found: Vec<V3> = vec![];
        for _ in 0..500 {
            let d = self.rng.dir();
            let e = t + d * self.rng.r(near, far);
            let a = self.g.cast(e, -d, 20.0, false);
            if want(&self.g, &a, e) && sdf_fixed(&self.g, e) > 0.6 && !self.g.bays.iter().any(|b| (e - b.pos).len() < 9.0) { found.push(e); if found.len() > 7 { break; } }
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
    fn rest(&mut self, secs: f32) { let e = self.g.eye; for _ in 0..(secs * 60.0) as i32 { self.hold(e); self.step(); if self.over() { return; } } }
    fn all(&self, r: Role) -> Vec<usize> { (0..self.g.parts.len()).filter(|&i| self.g.parts[i].alive && self.g.parts[i].role == r).collect() }
    fn make_safe(&mut self) {
        if !named(&self.g, "Cross valve").is_empty() { self.two_sides(); return; }
        for (r, wait) in [(Role::FuelValve, 0.2), (Role::Purge, 4.0), (Role::Breaker, DRAIN + 1.0), (Role::Feed, 0.2), (Role::AirValve, 0.2), (Role::Coolant, 13.0)] {
            for i in self.all(r) { let mut ok = false; for _ in 0..4 { if self.switch(i) { ok = true; break; } } if !ok { self.why.push(format!("could not reach {}", self.g.parts[i].name)); } self.rest(wait); if self.over() { return; } }
        }
        for _ in 0..40 { if self.g.rooms.iter().all(|r| r.p < 0.03) { break; } self.rest(0.5); }
    }
    /// Cut one clamp with a full gas line near it: stand out of the way of loaded steel, turn the blade off the line, then shoot.
    fn cut_clean(&mut self, k: usize) -> bool {
        for _ in 0..14 {
            if !self.g.joints[k].alive { return true; }
            if self.over() { return false; }
            let t = self.g.jpos(k);
            let shy = |g: &Game, e: V3| [g.joints[k].a, g.joints[k].b].iter().all(|&i| !g.parts[i].load || { let at = g.ppos(i); (e - at).norm().dot(v(at.x, at.y, 0.0).norm()) < 0.5 || (e - at).len() > 4.3 });
            let Some(to) = self.stand_at(t, |g, a, e| a.hit == Hit::Joint(k) && shy(g, e), 1.5, 6.0) else { continue };
            if !self.go(to) { continue; }
            self.look_at(to, |g| g.jpos(k));
            for _ in 0..2 {
                self.rest_on(to, k, 6);
                if self.g.marked.contains(&k) && !live_on_line(&self.g) { self.g.key(7, true); self.step(); self.g.key(7, false); self.rest_on(to, k, 40); break; }
                self.tap(14);
            }
        }
        !self.g.joints[k].alive
    }
    fn rest_on(&mut self, stay: V3, k: usize, n: usize) { for _ in 0..n { let t = self.g.jpos(k); self.hold(stay); self.turn(t); self.step(); } }
    fn free(&mut self, i: usize) {
        for k in 0..self.g.joints.len() { if self.g.joints[k].alive && (self.g.joints[k].a == i || self.g.joints[k].b == i) && !self.cut_clean(k) { self.why.push(format!("{:.0}s no clean cut on {}", self.secs, self.g.parts[i].name)); } }
        self.rest(1.5);
    }
    fn must(&mut self, i: usize) { for _ in 0..6 { if self.over() || self.switch(i) { return; } self.rest(0.5); } self.why.push(format!("{:.0}s could not reach {}", self.secs, self.g.parts[i].name)); }
    /// Borrowed Iron: the front side first, then the two valves behind loaded steel while the hold side is still full.
    fn two_sides(&mut self) {
        let g = &self.g;
        let (v1, v2, v3) = (valve_of(g, "GAS 1"), valve_of(g, "GAS 2"), valve_of(g, "GAS 3"));
        let (cross, ports, arm, brace) = (named(g, "Cross valve")[0], self.all(Role::Purge), named(g, "Jaw arm")[0], named(g, "Stack brace")[0]);
        self.must(v1); self.must(cross); self.must(ports[0]); self.rest(4.0);
        self.free(arm); self.fetch(arm); self.must(v2);
        self.free(brace); self.fetch(brace); self.must(v3);
        self.must(ports[1]); self.rest(4.0);
        self.free(v2); self.free(v3); // small boxed pieces come apart easily only while the ship still holds them
        self.stern = true;
    }
    /// Tether a piece before it drifts out of reach.
    fn fetch(&mut self, i: usize) { for _ in 0..3 { if self.over() || !self.g.parts[i].alive || self.g.tethers.iter().any(|t| matches!(t.a, End::Part(k, _) if self.g.parts[k].body == self.g.parts[i].body)) || !self.send() { return; } } }
    /// The engines' own gas, left until the work reaches the stern.
    fn stern_gas(&mut self) {
        self.stern = false;
        let (stay, v4, port) = (named(&self.g, "Engine stay")[0], valve_of(&self.g, "GAS 4"), *self.all(Role::Purge).last().unwrap());
        self.free(stay); self.fetch(stay); self.must(v4); self.must(port); self.rest(4.0); self.free(v4);
    }
    /// The blade would cut a full line, or a clamp that has to wait.
    fn risky(&self) -> bool { live_on_line(&self.g) || self.g.marked.iter().any(|&k| self.aft(k)) }
    /// A clamp at the stern of Borrowed Iron, or anything whose cutting would set the stern gas loose.
    fn aft(&self, k: usize) -> bool { self.stern && (self.g.jpos(k).z > 3.8 || [self.g.joints[k].a, self.g.joints[k].b].iter().any(|&i| self.g.parts[i].name == "Keel beam")) }
    /// Tether every loose piece in reach, nearest first.
    fn send(&mut self) -> bool {
        if self.g.tethers.len() >= self.g.tether_max() { return false; }
        let used = |g: &Game, b: usize| g.tethers.iter().any(|t| matches!(t.a, End::Part(k, _) if g.parts[k].body == b)) || g.intake.iter().any(|n| n.body == b);
        let mut list: Vec<(f32, usize)> = (0..self.g.parts.len()).filter(|&i| { let g = &self.g; g.parts[i].alive && g.loose(i) && !used(g, g.parts[i].body) && (self.dump || !g.parts.iter().any(|q| q.alive && q.body == g.parts[i].body && q.bay != g.parts[i].bay)) })
            .map(|i| (if self.g.parts[i].role == Role::Ember { 0.0 } else { (self.g.ppos(i) - self.g.eye).len() }, i)).collect();
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (d, i) in list.into_iter().take(4) {
            let same = |g: &Game, a: &Aim| match a.hit { Hit::Part(k) => g.parts[k].body == g.parts[i].body, _ => false };
            let c = self.g.world(i, self.g.parts[i].prims[0].pos);
            let bay = if self.dump { self.best_bay(i) } else { self.g.parts[i].bay as usize };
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
    /// The bay that pays most for a piece whose parts belong in several.
    fn best_bay(&self, i: usize) -> usize {
        let mut pay = [0.0f32; 3];
        for q in self.g.parts.iter().filter(|q| q.alive && q.body == self.g.parts[i].body) { pay[q.bay as usize] += q.value; }
        (0..3).max_by(|&a, &b| pay[a].total_cmp(&pay[b])).unwrap()
    }
    /// Pick a seam in reach, fly to it and shoot until it parts.
    fn cut(&mut self) -> bool {
        let e = self.g.eye;
        // the ember's own seams wait until the rest of its hall is open
        let ember = |g: &Game, k: usize| [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Ember);
        let holds = |g: &Game, k: usize| { let cradle = |i: usize| g.joints.iter().any(|j| j.alive && (j.a == i && g.parts[j.b].role == Role::Ember || j.b == i && g.parts[j.a].role == Role::Ember)); cradle(g.joints[k].a) || cradle(g.joints[k].b) };
        let pump = |g: &Game, k: usize| [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Coolant) && g.parts.iter().any(|p| p.alive && p.role == Role::Ember);
        let mut list: Vec<(f32, usize)> = (0..self.g.joints.len()).filter(|&k| self.g.joints[k].alive && !(self.skip_gas && self.g.joints[k].line == Line::Fuel && (!self.skip_stern || [self.g.joints[k].a, self.g.joints[k].b].iter().any(|&i| self.g.volatile(i)))) && !self.aft(k)).map(|k| ((self.g.jpos(k) - e).len() + 40.0 * *self.skip.get(&k).unwrap_or(&0) as f32 + if ember(&self.g, k) { 500.0 } else if pump(&self.g, k) || holds(&self.g, k) { 900.0 } else { 0.0 }, k)).collect();
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, k) in list.into_iter().take(6) {
            // cool it again right before letting it go
            if ember(&self.g, k) && self.g.soak < 15.0 { for i in self.all(Role::Coolant) { if self.switch(i) { self.rest(12.0); } } }
            let t = self.g.jpos(k);
            let here = self.g.cast(e, (t - e).norm(), LASER_RANGE - 1.0, false).hit == Hit::Joint(k);
            let to = if here { Some(e) } else { self.stand(t, |_, a| a.hit == Hit::Joint(k), 1.2, 6.0) };
            let Some(to) = to else { *self.skip.entry(k).or_default() += 1; continue };
            if !here && !self.go(to) { *self.skip.entry(k).or_default() += 1; continue; }
            self.look_at(to, |g| g.jpos(k));
            let careful = self.skip_gas || self.stern;
            for n in 0..90 { if careful && n % 8 == 7 && self.risky() { self.tap(14); } if !self.g.joints[k].alive || self.over() { break; } let t = self.g.jpos(k); self.hold(to); self.turn(t); if !careful || n % 8 == 7 && !self.risky() { self.g.key(7, true); } self.step(); self.g.key(7, false); }
            if !self.g.joints[k].alive { return true; }
            *self.skip.entry(k).or_default() += 1;
        }
        false
    }
    fn play(&mut self) {
        if !self.skip_gas { self.make_safe(); }
        if self.skip_stern { self.skip_gas = true; self.stern = false; }
        let mut idle = 0;
        while !self.over() && self.secs < 3600.0 && idle < 60 {
            if self.stern && self.g.pct() >= 40 { self.stern_gas(); idle = 0; continue; } // while the stern still sits firm
            if self.send() || self.cut() { idle = 0; continue; }
            if self.stern { self.stern_gas(); idle = 0; continue; }
            idle += 1;
            self.dump |= self.skip_gas && idle > 3; // nothing left but the gas system in one piece: into the bay that pays most for it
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
    let g = &b.g;
    let left: Vec<_> = g.parts.iter().filter(|p| p.alive).map(|p| p.name).collect();
    println!("{}: {}% in {:.0} s of play, {} shots, suit {:.0}, lost {:.0}, {:?}, left {left:?}\n  {:?} {}", SHIPS[s].name, g.pct(), b.secs, g.shot.n, g.suit, g.lost, g.phase, b.why, g.towed);
    let (sc, slips) = (g.score(), g.slips.iter().map(|x| (x.name, x.count)).collect::<Vec<_>>());
    println!("  score {sc:?} = {}, clock {:.0} s of a {:.0} s target, mishaps {slips:?}", sc.iter().sum::<u32>(), g.clock, SHIPS[s].par);
    // the par is twice the fastest of eight shifts, and none of them takes half as long again as this
    assert!(b.secs * 1.2 < SHIPS[s].par && b.secs * 2.6 > SHIPS[s].par, "a par of {} s does not fit a shift of {:.0} s", SHIPS[s].par, b.secs);
    assert!(g.pct() >= 95, "{} reached {}%", SHIPS[s].name, g.pct());
    assert!(sc[0] >= 475 && sc[1] >= 200 && g.save.ext.score[s] as u32 >= OPENS.get(s).copied().unwrap_or(0), "a good, quick shift scores well: {sc:?}");
}
/// Question: what does a player get who never touches a valve, a port or a gas joint, and throws the whole gas system into one bay?
#[test] fn skipping_the_gas_does_not_pay() {
    let mut b = Bot::new(5);
    b.skip_gas = true;
    b.play();
    if !b.over() { b.g.finish(""); }
    let (sc, g) = (b.g.score(), &b.g);
    println!("no gas work: {}% in {:.0} s, score {sc:?} = {}, lost {:.0}, mishaps {:?}, {:?}", g.pct(), b.secs, sc.iter().sum::<u32>(), g.lost, g.slips.iter().map(|x| (x.name, x.count)).collect::<Vec<_>>(), b.why);
    assert!(g.pct() < 90 && sc.iter().sum::<u32>() < 880, "skipping the whole lesson still scored {sc:?} at {}%", g.pct());
}
/// Question: and one who does the front and the hold well, but never touches the gas at the stern?
#[test] fn skipping_only_the_stern_gas_does_not_pay() {
    let mut b = Bot::new(5);
    b.skip_stern = true;
    b.play();
    if !b.over() { b.g.finish(""); }
    let (sc, g) = (b.g.score(), &b.g);
    println!("no stern gas work: {}% in {:.0} s, score {sc:?} = {}, lost {:.0}, mishaps {:?}, {:?}", g.pct(), b.secs, sc.iter().sum::<u32>(), g.lost, g.slips.iter().map(|x| (x.name, x.count)).collect::<Vec<_>>(), b.why);
    assert!(g.lost > 0.0 && sc.iter().sum::<u32>() < 950, "leaving the stern gas alone still scored {sc:?} at {}%", g.pct());
}
#[test] fn plays_the_mudlark() { finish(0) }
#[test] fn plays_the_paper_heron() { finish(1) }
#[test] fn plays_the_tin_orchard() { finish(2) }
#[test] fn plays_the_quiet_thunder() { finish(3) }
#[test] fn plays_the_winter_assembly() { finish(4) }
#[test] fn plays_the_borrowed_iron() { finish(5) }
