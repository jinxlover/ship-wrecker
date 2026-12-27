//! A scripted player that finishes every ship the way a person would: flying, looking, clicking and pressing keys.
//! It only ever calls `key`, `look` and `step`. It reads the ship to decide what to do, but never moves anything itself.
mod common;
use common::{pours, sdf};
use ship_wrecker::{melt::*, systems::DRAIN, math::*, ships::*, sim::*};
use std::collections::{BinaryHeap, HashMap, HashSet};

const CELL: f32 = 0.5;
type Cell = (i32, i32, i32);
fn cell(p: V3) -> Cell { ((p.x / CELL).round() as i32, (p.y / CELL).round() as i32, (p.z / CELL).round() as i32) }
fn spot(c: Cell) -> V3 { v(c.0 as f32 * CELL, c.1 as f32 * CELL, c.2 as f32 * CELL) }

struct Bot { g: Game, secs: f32, skip: HashMap<usize, u32>, rng: Rng, why: Vec<String>, lazy: bool, cold: bool, taps: Vec<f32>, missed: u32, again: f32, pause: f32, last: f32, roam: bool, hold: bool }
impl Bot {
    fn new(s: usize) -> Bot { let mut g = Game::new(); g.save.ext.open = 126; g.save.up = [s.min(4) as u8; 6]; g.start(s); Bot { g, secs: 0.0, skip: HashMap::new(), rng: Rng(std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(99)), why: vec![], lazy: false, cold: false, taps: vec![], missed: 0, again: 0.0, last: 0.0, roam: false, hold: false, pause: std::env::var("SLOW").ok().and_then(|s| s.parse().ok()).unwrap_or(0.0) } }
    fn over(&self) -> bool { self.g.phase != Phase::Play }
    fn step(&mut self) {
        self.g.step();
        self.secs += DT; self.g.ev.clear(); for (m, k) in std::mem::take(&mut self.g.msgs) { if k == 2 { self.why.push(format!("{:.0}s {m}", self.secs)); } } }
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
            // metal in flight, on the ship where the player works among the pours
            if common::burners(g) && g.streams.iter().any(|s| { let (o, d) = g.jet(s); let r = p - o; (r - d * r.dot(d).clamp(0.0, 14.0)).len() < 1.1 }) { return -1.0; }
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
    fn stand(&mut self, t: V3, want: impl Fn(&Game, &Aim) -> bool, near: f32, far: f32) -> Option<V3> {
        let from = self.g.eye;
        let mut found: Vec<V3> = vec![];
        for _ in 0..500 {
            let d = self.rng.dir();
            let e = t + d * self.rng.r(near, far);
            let a = self.g.cast(e, -d, 20.0, false);
            if want(&self.g, &a) && sdf_fixed(&self.g, e) > 0.6 && !self.g.bays.iter().any(|b| (e - b.pos).len() < 9.0) { found.push(e); if found.len() > 7 { break; } }
        }
        found.sort_by(|a, b| (*a - from).len().total_cmp(&(*b - from).len()));
        // the nearest place gave no clean line last time: try another
        if self.roam && !found.is_empty() { let n = self.rng.r(0.0, found.len() as f32) as usize % found.len(); found.rotate_left(n); }
        found.into_iter().take(3).find(|e| self.path(*e).is_some())
    }
    fn look_at(&mut self, stay: V3, t: impl Fn(&Game) -> V3) { for _ in 0..80 { let p = t(&self.g); self.hold(stay); let on = self.turn(p); self.step(); if on || self.over() { break; } } }
    fn switch(&mut self, i: usize) -> bool {
        self.think();
        let t = self.g.world(i, self.g.parts[i].prims[0].pos);
        let Some(e) = self.stand(t, |_, a| a.hit == Hit::Part(i), 1.2, 4.5) else { return false };
        if !self.go(e) { if std::env::var("TRACE").is_ok() { println!("SWITCH no way {} {:?} from {:?}", self.g.parts[i].name, e, self.g.eye); } return false; }
        self.look_at(e, |g| g.world(i, g.parts[i].prims[0].pos));
        if self.g.usable().is_some_and(|u| u.0 == i) { self.tap(13); return true; }
        false
    }
    /// SLOW seconds of thought before each act, for a player who is new to it.
    fn think(&mut self) { if self.pause > 0.0 { self.rest(self.pause); } }
    fn rest(&mut self, secs: f32) { let e = self.g.eye; for _ in 0..(secs * 60.0) as i32 { self.hold(e); self.step(); if self.over() { return; } } }
    fn all(&self, r: Role) -> Vec<usize> { (0..self.g.parts.len()).filter(|&i| self.g.parts[i].alive && self.g.parts[i].role == r).collect() }
    /// Drain every full vessel into the moulds, clearing the way where something stands in the line.
    fn fire(&mut self, i: usize, p: V3) -> bool {
        self.think();
        let good = |g: &Game, a: &Aim| a.hit == Hit::Part(i) && matches!(g.lands(i, a.p, a.n).0, Lands::Mould(_));
        let (n, e) = (self.g.streams.len(), self.g.eye);
        // among many pours, stand well to the side of the one about to start
        let oil = common::burners(&self.g);
        let side = |g: &Game, e: V3| !oil || { let a = g.cast(e, (p - e).norm(), 12.0, false); let r = e - a.p; (r - a.n * r.dot(a.n).max(0.0)).len() > 1.1 };
        let here = good(&self.g, &self.g.cast(e, (p - e).norm(), 12.0, false)) && (p - e).len() < 9.0 && side(&self.g, e);
        let Some(to) = (if here { Some(e) } else { (0..5).find_map(|_| self.stand(p, |g, a| good(g, a), 1.4, 9.0).filter(|&e| side(&self.g, e))) }) else { return false };
        if !here && !self.go(to) { return false; }
        self.look_at(to, |_| p);
        // a part just cut free may still swing through the line: wait for it to go by
        if oil { for _ in 0..24 { let a = self.g.cast(to, (p - to).norm(), 12.0, false); if !matches!(self.g.lands(i, a.p, a.n).0, Lands::Mould(m) if common::drift(&self.g, a.p, a.n, m)) || self.over() { break; } self.rest(0.5); } self.look_at(to, |_| p); }
        for _ in 0..90 { if self.g.streams.len() > n || self.over() { break; } self.hold(to); let on = self.turn(p); let ok = on && good(&self.g, &self.g.aim); self.g.key(7, ok); self.step(); self.g.key(7, false); }
        let done = self.g.streams.len() > n;
        if done { self.taps.push(self.secs); }
        done
    }
    fn full(&self, name: &str) -> bool { self.g.melts.iter().any(|m| m.kind == Hold::Vessel && m.liquid() > 0.5 && self.g.parts[m.part].alive && self.g.parts[m.part].name == name) }
    /// Drain the furnace and the pot into the moulds, clearing the way where something stands in the line.
    fn pour(&mut self) {
        let mut bad: HashMap<usize, u32> = HashMap::new();
        for _ in 0..80 {
            if self.over() || !self.full("Furnace") && !self.full("Holding pot") { return; }
            let oil = common::burners(&self.g);
            let list: Vec<_> = pours(&self.g).into_iter().filter(|x| self.g.parts[x.0].name != "Hot top").collect();
            // clear shots first, then whatever is in the way that carries no power, then the rest
            let next = list.iter().filter_map(|x| if let Lands::Mould(m) = x.3 { Some((x.0, x.1, m)) } else { None }).min_by(|a, b| { let k = |x: &(usize, V3, usize)| (x.1 - self.g.eye).len() + 30.0 * *bad.get(&x.2).unwrap_or(&0) as f32; k(a).total_cmp(&k(b)) });
            if let Some((i, p, m)) = next { if !self.fire(i, p) { *bad.entry(m).or_default() += 1; } continue; }
            let mut way: Vec<usize> = list.iter().filter_map(|x| if let Lands::Part(i) = x.3 { Some(i) } else { None }).collect();
            way.sort_by_key(|&i| (self.g.powered(i), *bad.get(&i).unwrap_or(&0)));
            // on a ship with burners, take the pipe whose flame costs least
            // furnaces 4 and 5 and the way through the burner room wait: both stay hot for as long as they burn
            if self.hold { way.retain(|&i| self.g.liquid(i) < 0.5 && self.g.parts[i].name != "Firebrick wall" && !(self.g.parts[i].role == Role::FuelLine && ["", "4", "5"].contains(&common::supply(&self.g, i)))); if way.is_empty() { return; } }
            if oil { way.retain(|&i| self.g.liquid(i) < 0.5); way.sort_by_key(|&i| (common::cost(&self.g, i) + 20.0 * *bad.get(&i).unwrap_or(&0) as f32) as i32); }
            if std::env::var("TRACE").is_ok() { println!("{:.0}s way {:?} bad {bad:?}", self.secs, way.iter().map(|&i| (self.g.parts[i].name, self.g.powered(i), self.g.loose(i))).collect::<Vec<_>>()); }
            let Some(&i) = way.first() else { self.rest(0.5); continue };
            if self.g.powered(i) { self.open("Furnace breaker"); }
            if self.g.loose(i) { if !self.send() { self.rest(0.5); } *bad.entry(i).or_default() += 1; continue; }
            if oil && self.g.volatile(i) { if !self.empty(i) { *bad.entry(i).or_default() += 1; } continue; }
            let seams: Vec<usize> = (0..self.g.joints.len()).filter(|&k| self.g.joints[k].alive && (self.g.joints[k].a == i || self.g.joints[k].b == i)).collect();
            if !self.cut_of(|k| seams.contains(&k)) { *bad.entry(i).or_default() += 1; self.rest(0.2); }
        }
        self.why.push("metal left in a vessel".into());
    }
    /// Shut the valve behind a fuel pipe and wait for its flame to burn it dry.
    fn empty(&mut self, i: usize) -> bool {
        for k in common::valves(&self.g, common::supply(&self.g, i)) { for _ in 0..4 { if !self.g.parts[k].on || self.switch(k) { break; } } }
        for _ in 0..12 { if !self.g.volatile(i) || self.over() { break; } self.rest(0.5); }
        if self.g.volatile(i) { for k in self.all(Role::Purge) { if self.g.net(k).contains(&i) && self.switch(k) { self.rest(4.0); } } }
        !self.g.volatile(i)
    }
    fn late(&self, k: usize) -> Option<usize> { let j = &self.g.joints[k]; if j.line != Line::Fuel || !common::full_fuel(&self.g, k) { return None; } [j.a, j.b].into_iter().find(|&i| common::cold_line(&self.g.parts[i]) && self.g.parts[i].role == Role::FuelLine && self.g.volatile(i)) }
    /// Shut every fuel valve.
    fn all_out(&mut self) { for l in ["", "1", "2", "3", "4", "5"] { for k in common::valves(&self.g, l) { for _ in 0..4 { if !self.g.parts[k].on || self.switch(k) { break; } } } } }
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
        // the shortcut on a ship with burners: put every flame out first, then see what can be saved
        if self.cold || self.lazy && common::burners(&self.g) { self.all_out(); }
        self.hold = common::burners(&self.g) && !self.lazy && !self.cold;
        if !self.lazy { self.pour(); }
        if self.hold { return; }
        self.shut_down();
    }
    /// While two furnaces are still lit: the beams that carry them and the valves on the full header wait, and the brick wall comes off once half the ship is apart.
    fn wait_for(&self, k: usize) -> f32 {
        let on = |names: &[&str]| [self.g.joints[k].a, self.g.joints[k].b].iter().any(|&i| names.contains(&self.g.parts[i].name));
        let half = self.g.joints.iter().filter(|j| j.alive).count() * 2 < self.g.joints.len();
        if on(&["Firebrick wall"]) { if half { -60.0 } else { 200.0 } } else if on(&["Keel beam", "Cross beam", "Sill beam", "Kerb beam", "Furnace cradle", "Burner valve 1", "Burner valve 2", "Burner valve 3", "Room bearer", "Burner room wall", "Thrust beam"]) { 300.0 } else { 0.0 }
    }
    /// The end of the melt: the wall is open, so put the last flames out and pour what is left, against the clock.
    fn last_pour(&mut self) -> bool {
        if !self.hold || self.g.joints.iter().any(|j| j.alive && [j.a, j.b].iter().any(|&i| self.g.parts[i].name == "Firebrick wall")) { return false; }
        // let the wall itself drift clear first
        if pours(&self.g).iter().any(|x| matches!(x.3, Lands::Part(i) if self.g.parts[i].name == "Firebrick wall")) { return self.send(); }
        self.hold = false;
        self.pour();
        self.shut_down();
        true
    }
    fn shut_down(&mut self) {
        for (r, wait) in [(Role::FuelValve, 0.2), (Role::Purge, 4.0), (Role::Breaker, DRAIN + 1.0), (Role::Feed, 0.2), (Role::AirValve, 0.2), (Role::Coolant, 13.0)] {
            for i in self.all(r) { let foundry = !self.g.melts.is_empty(); if common::burners(&self.g) && (r == Role::FuelValve && (!self.g.parts[i].on || common::cold_line(&self.g.parts[i])) || r == Role::Purge && !self.g.net(i).iter().any(|&k| self.g.volatile(k) && !common::cold_line(&self.g.parts[k])) || r == Role::Purge && !self.g.parts.iter().any(|p| p.alive && p.role == Role::FuelLine && p.content > 0.05)) { continue; } if foundry && r == Role::AirValve && self.g.rooms[self.g.parts[i].rooms[0] as usize].p <= 0.0 { continue; } if foundry && r == Role::Breaker && (!self.g.parts[i].on || !self.lazy && self.full("Hot top") && self.g.parts[i].name == "Hot top breaker") { continue; } let mut ok = false; for _ in 0..4 { if self.switch(i) { ok = true; break; } } if !ok { self.why.push(format!("could not reach {}", self.g.parts[i].name)); } self.rest(wait); if self.over() { return; } }
        }
        for _ in 0..40 { if self.g.rooms.iter().all(|r| r.p < 0.03) { break; } self.rest(0.5); }
    }
    /// Tether every loose piece in reach, nearest first.
    fn send(&mut self) -> bool {
        if self.g.tethers.len() >= self.g.tether_max() { return false; }
        self.think();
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
    fn cut(&mut self) -> bool { self.cut_of(|_| true) }
    fn cut_of(&mut self, want: impl Fn(usize) -> bool) -> bool {
        self.think();
        let e = self.g.eye;
        // the ember's own seams wait until the rest of its hall is open
        let ember = |g: &Game, k: usize| [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Ember);
        let holds = |g: &Game, k: usize| { let cradle = |i: usize| g.joints.iter().any(|j| j.alive && (j.a == i && g.parts[j.b].role == Role::Ember || j.b == i && g.parts[j.a].role == Role::Ember)); cradle(g.joints[k].a) || cradle(g.joints[k].b) };
        let pump = |g: &Game, k: usize| [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Coolant) && g.parts.iter().any(|p| p.alive && p.role == Role::Ember);
        let mut list: Vec<(f32, usize)> = (0..self.g.joints.len()).filter(|&k| self.g.joints[k].alive && want(k) && !self.g.wet_seam(k) && !(common::burners(&self.g) && common::full_fuel(&self.g, k) && self.late(k).is_none()) && !(self.g.powered(self.g.joints[k].a) && self.g.powered(self.g.joints[k].b) && self.g.joints[k].line == Line::Power && self.full("Hot top") && !self.lazy)).map(|k| ((self.g.jpos(k) - e).len() + 40.0 * *self.skip.get(&k).unwrap_or(&0) as f32 + if ember(&self.g, k) { 500.0 } else if pump(&self.g, k) || holds(&self.g, k) { 900.0 } else if self.hold { self.wait_for(k) } else { 0.0 }, k)).collect();
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        // seams that hold up a mould do not use up a place in the list
        let list: Vec<usize> = list.into_iter().map(|x| x.1).filter(|&k| !self.needed(&[k])).take(if self.g.melts.is_empty() { 6 } else { 12 }).collect();
        for k in list {
            if self.needed(&[k]) { continue; }
            // the engines' and the satellite's own pipes are dealt with when their turn comes
            if let Some(i) = self.late(k) { if self.empty(i) { return true; } *self.skip.entry(k).or_default() += 1; continue; }
            // cool it again right before letting it go
            if ember(&self.g, k) && self.g.soak < 15.0 { for i in self.all(Role::Coolant) { if self.switch(i) { self.rest(12.0); } } }
            let t = self.g.jpos(k);
            let here = self.g.cast(e, (t - e).norm(), LASER_RANGE - 1.0, false).hit == Hit::Joint(k) && (self.g.melts.is_empty() || !self.skip.contains_key(&k));
            self.roam = !self.g.melts.is_empty() && self.skip.contains_key(&k);
            let to = if here { Some(e) } else { self.stand(t, |_, a| a.hit == Hit::Joint(k), 1.2, 6.0) };
            self.roam = false;
            let Some(to) = to else { *self.skip.entry(k).or_default() += 1; continue };
            if !here && !self.go(to) { *self.skip.entry(k).or_default() += 1; continue; }
            self.look_at(to, |g| g.jpos(k));
            // something still liquid on the blade's line: turn the blade, or come back later
            let wet = |g: &Game| g.fan().1.iter().any(|&m| g.joints[m].alive && (g.wet_seam(m) || common::burners(g) && common::full_fuel(g, m) || g.powered(g.joints[m].a) && g.powered(g.joints[m].b) || !want(m) && [g.joints[m].a, g.joints[m].b].iter().any(|&i| g.parts[i].role == Role::Mould || g.parts[i].name == "Mould hanger") && g.melts.iter().any(|q| q.kind == Hold::Vessel && q.liquid() > 0.5)));
            if !self.g.melts.is_empty() {
                self.rest(0.1);
                if wet(&self.g) || self.needed(&self.g.fan().1) { self.tap(14); self.rest(0.1); }
                if wet(&self.g) || self.needed(&self.g.fan().1) { if std::env::var("TRACE").is_ok() { let g = &self.g; println!("HELD {:?} by {:?}", (g.parts[g.joints[k].a].name, g.parts[g.joints[k].b].name), g.fan().1.iter().map(|&m| (g.parts[g.joints[m].a].name, g.parts[g.joints[m].b].name, g.wet_seam(m), g.powered(g.joints[m].a), common::needed(g, &[m]))).collect::<Vec<_>>()); } *self.skip.entry(k).or_default() += 1; continue; }
            }
            // near a full vessel, wait until everything the blade has touched for a moment is safe to lose
            let mut seen: Vec<Vec<usize>> = vec![];
            for _ in 0..if self.g.melts.is_empty() { 90 } else { 150 } {
                if !self.g.joints[k].alive || self.over() { break; }
                let t = self.g.jpos(k);
                self.hold(to); self.turn(t);
                // a full tank under the crosshair: the display says so, and a second shot would set it off
                let tank = common::burners(&self.g) && matches!(self.g.aim.hit, Hit::Part(i) if self.g.volatile(i));
                let ok = !tank && self.g.melts.is_empty() || !tank && {
                    seen.push(self.g.fan().1);
                    if seen.len() > 8 { seen.remove(0); }
                    let all: Vec<usize> = seen.concat();
                    // a shot that misses the clamp splits the beam instead, and a mould may hang from that
                    let on = matches!(self.g.aim.hit, Hit::Joint(_)) || self.lazy || self.g.melts.iter().all(|m| m.kind != Hold::Vessel || m.liquid() < 0.5);
                    seen.len() > 5 && (common::burners(&self.g) || on && self.g.vel.len() < 0.4) && !wet(&self.g) && !self.needed(&all) && !(common::burners(&self.g) && all.iter().any(|&m| self.g.joints[m].alive && (self.g.wet_seam(m) || common::full_fuel(&self.g, m))))
                };
                self.g.key(7, ok); self.step(); self.g.key(7, false);
            }
            if !self.g.joints[k].alive { return true; }
            *self.skip.entry(k).or_default() += 1;
        }
        false
    }
    fn play(&mut self) {
        self.make_safe();
        let mut idle = 0;
        while !self.over() && self.secs < 3600.0 && idle < 60 {
            if std::env::var("TRACE").is_ok() && self.secs as u32 / 60 != (self.secs - self.last) as u32 / 60 { let g = &self.g; println!("{:.0}s {}% shots {} seams {} loose {} tethers {} idle {idle}", self.secs, g.pct(), g.shot.n, g.joints.iter().filter(|j| j.alive).count(), (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.loose(i)).count(), g.tethers.len()); }
            let t0 = self.secs;
            let did = self.last_pour() || self.hot() || self.send() || self.cut();
            self.last = self.secs - t0;
            if did { idle = 0; continue; }
            idle += 1;
            // a stream can shove the player right up to a bay, where no route starts: back off first
            if idle == 3 && !self.g.melts.is_empty() { for _ in 0..180 { let e = self.g.eye; let b = self.g.bays.iter().map(|b| b.pos).min_by(|a, b| (*a - e).len().total_cmp(&(*b - e).len())).unwrap(); self.drive((e - b).norm() * 3.0); self.step(); } }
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
    if !b.taps.is_empty() { println!("  taps at {:?} s", b.taps.iter().map(|t| t.round()).collect::<Vec<_>>()); }
    println!("  score {sc:?} = {}, clock {:.0} s of a {:.0} s target, mishaps {slips:?}", sc.iter().sum::<u32>(), g.clock, SHIPS[s].par);
    assert!(g.pct() >= 95, "{} reached {}%", SHIPS[s].name, g.pct());
    assert!(sc[0] >= 475 && sc[1] >= 200 && g.save.ext.score[s] as u32 >= OPENS.get(s).copied().unwrap_or(0), "a good, quick shift scores well: {sc:?}");
}
#[test] fn plays_the_mudlark() { finish(0) }
#[test] fn plays_the_paper_heron() { finish(1) }
#[test] fn plays_the_tin_orchard() { finish(2) }
#[test] fn plays_the_quiet_thunder() { finish(3) }
#[test] fn plays_the_winter_assembly() { finish(4) }
#[test] fn plays_the_unrung_bell() { finish(5) }
#[test] fn plays_the_crooked_kettle() { finish(6) }
/// Two ways to skip the work on Crooked Kettle: put every flame out and walk away, or put them all out and then hurry.
#[test] fn putting_every_flame_out_first_does_not_pay() {
    // the same seed and the same second and a half of thought before each act, so the order is all that differs
    let play = |cold: bool, lazy: bool| { let mut b = Bot::new(6); (b.cold, b.lazy, b.pause) = (cold, lazy, 1.5); b.play(); let sc = b.g.score(); println!("cold {cold} lazy {lazy}: {}% {sc:?} = {} in {:.0} s, {:?}", b.g.pct(), sc.iter().sum::<u32>(), b.secs, b.g.slips.iter().map(|x| (x.name, x.count)).collect::<Vec<_>>()); sc };
    let r: Vec<_> = std::thread::scope(|s| [(false, false), (true, false), (false, true)].map(|(c, l)| s.spawn(move || play(c, l))).map(|t| t.join().unwrap()).into_iter().collect());
    let sum = |k: usize| r[k].iter().sum::<u32>();
    assert!(sum(2) < 750 && r[2][2] < 100, "{r:?}");
    assert!(sum(0) >= sum(1) + 60, "right order {} against all out first {}", sum(0), sum(1));
}
/// Skipping the new job on Unrung Bell must not pay: open the breaker, let every drop freeze, cut the rest as usual.
#[test] fn ignoring_the_metal_does_not_pay() {
    let mut b = Bot::new(5);
    b.lazy = true;
    b.play();
    let sc = b.g.score();
    println!("lazy: {}% {sc:?} in {:.0} s, {:?}", b.g.pct(), b.secs, b.g.slips.iter().map(|x| (x.name, x.count)).collect::<Vec<_>>());
    // a careful shift scores 890 to 1000
    assert!(sc.iter().sum::<u32>() < 750 && sc[2] < 100, "{sc:?}");
}
/// A player who thinks for a second and a half before each act: the right order keeps nearly all the metal, and putting every flame out first loses near half.
#[test] fn putting_every_flame_out_first_loses_metal() {
    let run = |cold: bool, seed: u32| {
        let mut b = Bot::new(6);
        (b.cold, b.pause, b.rng) = (cold, 1.5, Rng(seed));
        if cold { b.all_out(); }
        b.pour();
        for _ in 0..400 { if b.over() || !b.g.streams.is_empty() || b.g.melts.iter().any(|m| m.kind == Hold::Vessel && m.liquid() > 0.5) { b.rest(0.5); } }
        (b.g.melts.iter().filter(|m| m.kind == Hold::Mould && m.amount > 20.0).count(), b.g.lost.round(), b.taps.last().map(|t| t.round()), b.g.slips.iter().map(|x| (x.name, x.count)).collect::<Vec<_>>())
    };
    let four = |cold: bool| { let all: Vec<_> = std::thread::scope(|s| [1u32, 2, 3, 5].map(|k| s.spawn(move || run(cold, k))).map(|t| t.join().unwrap()).into_iter().collect()); println!("cold {cold}: {all:?}"); all.iter().map(|x| x.0).sum::<usize>() };
    let (right, cold) = (four(false), four(true));
    assert!(right >= 44 && cold <= 32, "{right} and {cold} of 48");
}
