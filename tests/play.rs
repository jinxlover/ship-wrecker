//! A scripted player that finishes every ship the way a person would: flying, looking, clicking and pressing keys.
//! It only ever calls `key`, `look` and `step`. It reads the ship to decide what to do, but never moves anything itself.
mod common;
use common::sdf;
use ship_wrecker::{systems::DRAIN, math::*, ships::*, sim::*};
use std::collections::{BinaryHeap, HashMap, HashSet};

const CELL: f32 = 0.5;
type Cell = (i32, i32, i32);
fn cell(p: V3) -> Cell { ((p.x / CELL).round() as i32, (p.y / CELL).round() as i32, (p.z / CELL).round() as i32) }
fn spot(c: Cell) -> V3 { v(c.0 as f32 * CELL, c.1 as f32 * CELL, c.2 as f32 * CELL) }

/// Parts and seams share one list of things to leave for later; parts start here.
const WAIT: usize = 1 << 20;
struct Bot { trace: usize, keep: Vec<usize>, hold: bool, tenth: f32, g: Game, secs: f32, skip: HashMap<usize, u32>, rng: Rng, why: Vec<String>, /** Boxed in: cut what can be seen from here. */ jam: bool, /** A shot may be tethered now. */ tow: bool, /** When to look at the shots again. */ later: f32, /** Nothing else is left to do: cut what a shot hangs on after all. */ last: bool }
impl Bot {
    fn new(s: usize) -> Bot { let mut g = Game::new(); g.save.ext.open = !0; g.save.up = [s.min(4) as u8; 6]; g.start(s); Bot { trace: 0, keep: vec![], hold: false, tenth: 0.0, g, secs: 0.0, skip: HashMap::new(), rng: Rng(std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(99)), why: vec![], jam: false, tow: false, later: 0.0, last: false } }
    fn over(&self) -> bool { self.g.phase != Phase::Play }
    fn step(&mut self) { let was = if std::env::var("TRACE").is_ok() && self.hold { self.g.parts.iter().filter(|p| p.alive && p.name == "Firing line").count() } else { 0 }; let mk: Vec<usize> = self.g.fan().1; self.g.step(); if was > 0 { let n = self.g.parts.iter().filter(|p| p.alive && p.name == "Firing line").count(); let o: Vec<_> = mk.iter().filter(|&&k| !self.g.joints[k].alive).map(|&k| { let j = &self.g.joints[k]; (self.g.parts[j.a].name, self.g.parts[j.b].name, format!("{:?}", j.line)) }).collect(); if n != was || o.iter().any(|x| x.0 == "Firing line" || x.1 == "Firing line") { println!("  LINE {:.0} s {was}->{n} {o:?}", self.secs); } let all: Vec<usize> = (0..self.g.joints.len()).collect(); let t = self.g.orphans(&all); if t != self.trace { println!("  REACH {:.0} s {} -> {t}, cut {:?}", self.secs, self.trace, mk.iter().map(|&k| { let j = &self.g.joints[k]; (self.g.parts[j.a].name, self.g.parts[j.b].name, j.alive) }).collect::<Vec<_>>()); self.trace = t; } } self.secs += DT; if self.tenth == 0.0 && self.g.pct() >= 10 { self.tenth = self.secs; } self.g.ev.clear(); for (m, k) in std::mem::take(&mut self.g.msgs) { if k == 2 { self.why.push(format!("{:.0}s {m}", self.secs)); } } }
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
    /// Shortest way through open space and doorways, as a list of points. Tried from both ends, because a room with one door is quick to leave and slow to find.
    fn path(&self, to: V3) -> Option<Vec<V3>> {
        let mut seen = HashMap::new();
        for most in [3000, 12000, 60000] {
            for back in [false, true] { match self.search(to, back, most, &mut seen) { Ok(way) => return Some(way), Err(true) => return None, _ => {} } }
        }
        None
    }
    /// `Err(true)` means there is no way at all, `Err(false)` that it gave up looking.
    fn search(&self, to: V3, back: bool, most: usize, seen: &mut HashMap<Cell, f32>) -> Result<Vec<V3>, bool> {
        let (eye, end) = (cell(self.g.eye), cell(to));
        let (a, z) = if back { (end, eye) } else { (eye, end) };
        let est = |c: Cell| (spot(c) - spot(z)).len();
        let mut heap = BinaryHeap::new();
        let mut cost: HashMap<Cell, (f32, Cell)> = HashMap::from([(a, (0.0, a))]);
        heap.push((std::cmp::Reverse((est(a) * 1000.0) as i64), a));
        let mut done = HashSet::new();
        while let Some((_, c)) = heap.pop() {
            if !done.insert(c) { continue; }
            if done.len() > most { return Err(false); }
            if c == z {
                let (mut way, mut c) = (vec![], c);
                while c != a { way.push(spot(c)); c = cost[&c].1; }
                if back { if !way.is_empty() { way.remove(0); } way.push(to); } else { way.insert(0, to); way.reverse(); }
                return Ok(way);
            }
            let base = cost[&c].0;
            for x in -1..=1 { for y in -1..=1 { for w in -1..=1 {
                let n = (c.0 + x, c.1 + y, c.2 + w);
                if n == c || done.contains(&n) { continue; }
                let room = self.clear(spot(n), seen);
                if room < 0.47 && n != z && (spot(n) - self.g.eye).len() > 0.9 { continue; }
                let step = (spot(n) - spot(c)).len() * if room < 0.8 { 2.2 } else { 1.0 };
                if cost.get(&n).is_none_or(|o| base + step < o.0 - 1e-4) { cost.insert(n, (base + step, c)); heap.push((std::cmp::Reverse(((base + step + est(n) * 1.3) * 1000.0) as i64), n)); }
            } } }
        }
        Err(true)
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
                    if stuck > 8 { self.jam = true; return false; }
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
        self.jam = false;
        !self.over()
    }
    /// Somewhere to float with a clear view of a point.
    fn stand(&mut self, t: V3, want: impl Fn(&Game, &Aim) -> bool, near: f32, far: f32) -> Option<V3> {
        let from = self.g.eye;
        let mut found: Vec<V3> = vec![];
        for n in 0..2500 {
            let d = self.rng.dir();
            let e = t + d * self.rng.r(near, far);
            let a = self.g.cast(e, -d, 20.0, false);
            if want(&self.g, &a) && sdf_fixed(&self.g, e) > if n < 500 { 0.6 } else { 0.5 } && !self.g.bays.iter().any(|b| (e - b.pos).len() < 9.0) { found.push(e); if found.len() > 7 { break; } }
            if n >= 500 && !found.is_empty() { break; }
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
        for (r, wait) in [(Role::FuelValve, 0.2), (Role::Purge, 4.0), (Role::Breaker, DRAIN + 1.0), (Role::Feed, 0.2), (Role::AirValve, 0.2), (Role::Coolant, 13.0)] {
            for i in self.all(r) { if r == Role::AirValve && self.g.rooms[self.g.parts[i].rooms[0] as usize].p < 0.02 { continue; } let mut ok = false; for _ in 0..4 { if self.switch(i) { ok = true; break; } } if !ok { self.why.push(format!("could not reach {}", self.g.parts[i].name)); } self.rest(wait); if self.over() { return; } }
        }
        for _ in 0..40 { if self.g.rooms.iter().all(|r| r.p < 0.03) { break; } self.rest(0.5); }
    }
    /// Leads off the shots, then fire the box and get out of sight of every bolt on the line.
    fn fire_line(&mut self) {
        for i in self.g.charge_ids() { if self.g.is_shot(i) && self.g.parts[i].on { let ok = (0..12).any(|_| self.switch(i)); if !ok { self.why.push(format!("could not reach {}", self.g.parts[i].name)); } } }
        // where there are several boxes the shorter line goes last
        let mut boxes = self.all(Role::Firing);
        boxes.sort_by_key(|&b| std::cmp::Reverse(self.g.on_box(b).len()));
        for b in boxes { for _ in 0..4 {
            let on = self.g.on_box(b);
            if on.is_empty() || self.over() { break; }
            if on.iter().any(|&i| self.g.is_shot(i)) || !self.switch(b) { continue; }
            let from = self.g.eye;
            let mut spots: Vec<V3> = (0..4000).map(|_| from + self.rng.dir() * self.rng.r(0.5, 14.0)).filter(|&e| sdf_fixed(&self.g, e) > 0.6 && on.iter().all(|&i| !self.g.exposed(i, e))).collect();
            spots.sort_by(|a, b| (*a - from).len().total_cmp(&(*b - from).len()));
            if let Some(e) = spots.into_iter().take(12).find(|&e| self.path(e).is_some_and(|w| w.len() < 40)) { self.go(e); }
            while self.g.horn > 0.0 && !self.over() { self.rest(0.2); }
        } }
    }
    /// Is there an open run from here to the Vault, wide enough for a shot, and not across its mouth?
    fn run_in(&self, a: V3) -> bool {
        let (g, bay) = (&self.g, self.g.bays[2].pos);
        let d = (bay - a).norm();
        let s = d.cross(Y).norm() * 0.4;
        let u = s.cross(d).norm() * 0.4;
        (g.which != 6 || d.dot(g.bays[2].dir) < -0.75) && [ZERO, s, -s, u, -u].iter().all(|&o| g.cast(a + d * 0.6 + o, d, 90.0, true).hit == Hit::Bay(2))
    }
    /// Draw a shot once there is a clear way from it to the Vault, or carry it by hand to where there is one, then see it all the way there.
    fn clear_shots(&mut self, anyway: bool) -> bool {
        // a shot with no way out yet is left alone for a while
        if self.secs < self.later && !anyway { return false; }
        let from = self.secs;
        for i in self.g.charge_ids() {
            if !self.g.is_shot(i) || self.g.parts[i].on { continue; }
            let at = self.g.ppos(i);
            let clear = self.run_in(at);
            if !clear && self.g.which != 6 { if !anyway || !self.g.seated(i) { continue; } } else if !clear {
                let free = |g: &Game, d: V3, n: f32| { let s = d.cross(v(0.3, 0.9, 0.2)).norm() * 0.45; let u = s.cross(d).norm() * 0.45; [ZERO, s, -s, u, -u].iter().all(|&o| g.cast(at + d * 0.5 + o, d, n, true).t >= n - 0.01) };
                let ways: Vec<V3> = (0..160).map(|_| self.rng.dir()).collect();
                let way = ways.iter().copied().find(|&u| free(&self.g, u, 8.0) && self.run_in(at + u * 4.5)).or_else(|| ways.iter().copied().filter(|_| !self.g.seated(i)).find(|&u| free(&self.g, u, 6.0)));
                if let Some(u) = way {
                    let e = (0..200).map(|_| at + (u + self.rng.dir() * 0.4).norm() * self.rng.r(2.4, 3.8)).find(|&e| self.g.cast(e, (at - e).norm(), 9.0, false).hit == Hit::Part(i) && sdf_fixed(&self.g, e) > 0.6);
                    if let Some(e) = e { if self.go(e) {
                        self.look_at(e, |g| g.ppos(i));
                        if self.g.seated(i) { if self.g.usable().is_some_and(|x| x.0 == i) { self.tap(13); } else { continue; } }
                        self.haul(i, u * 4.5);
                        if !self.run_in(self.g.ppos(i)) { return true; }
                    } else { continue; } } else { continue; }
                } else if !anyway || !self.g.seated(i) && !self.last { continue; }
            }
            for _ in 0..40 { if self.g.tethers.is_empty() { break; } self.rest(0.5); }
            if self.g.seated(i) && !self.switch(i) { continue; }
            self.tow = true;
            for _ in 0..5 { if self.g.parts[i].alive && self.send() { break; } }
            self.tow = false;
            for _ in 0..60 { if !self.g.parts[i].alive || self.g.tethers.is_empty() { break; } self.rest(0.5); }
            return true;
        }
        if self.secs - from > 5.0 { self.later = self.secs + 90.0; }
        false
    }
    /// Tether every loose piece in reach, nearest first.
    fn send(&mut self) -> bool {
        if self.g.tethers.len() >= self.g.tether_max() { return false; }
        let used = |g: &Game, b: usize| g.tethers.iter().any(|t| matches!(t.a, End::Part(k, _) if g.parts[k].body == b)) || g.intake.iter().any(|n| n.body == b);
        let mut list: Vec<(f32, usize)> = (0..self.g.parts.len()).filter(|&i| { let g = &self.g; g.parts[i].alive && g.loose(i) && !g.too_wide(g.parts[i].body) && (g.which != 6 || self.tow || g.parts[i].role != Role::Charge) && !used(g, g.parts[i].body) && !g.parts.iter().any(|q| q.alive && q.body == g.parts[i].body && q.bay != g.parts[i].bay) })
            .map(|i| (if matches!(self.g.parts[i].role, Role::Ember | Role::Charge) { 0.0 } else { (self.g.ppos(i) - self.g.eye).len() }, i)).collect();
        // a piece no bay could be seen from waits while other things are cut
        list.retain(|&(_, i)| { let n = self.skip.entry(WAIT + i).or_default(); if *n > 0 { *n = n.saturating_sub(1); } *n == 0 });
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        let from = self.secs;
        for (d, i) in list.into_iter().take(4) {
            if self.g.which == 6 && self.secs - from > 30.0 { return false; }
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
            for _ in 0..5 {
                if aim.is_some() || self.over() || self.g.which == 6 && self.secs - from > 45.0 { break; }
                let to = self.g.eye.norm() * (self.g.bodies[0].radius + 3.0) + self.rng.dir() * 5.0;
                self.go(to);
                aim = open(&self.g, self.g.eye);
            }
            let Some(p) = aim else { self.tap(11); *self.skip.entry(WAIT + i).or_default() += 2; return false };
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
        self.keep = if self.hold { self.needed() } else { vec![] };
        // the ember's own seams wait until the rest of its hall is open
        let ember = |g: &Game, k: usize| [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Ember);
        let holds = |g: &Game, k: usize| { let cradle = |i: usize| g.joints.iter().any(|j| j.alive && (j.a == i && g.parts[j.b].role == Role::Ember || j.b == i && g.parts[j.a].role == Role::Ember)); cradle(g.joints[k].a) || cradle(g.joints[k].b) };
        let pump = |g: &Game, k: usize| [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Coolant) && g.parts.iter().any(|p| p.alive && p.role == Role::Ember);
        // nothing is cut close to a charge, or while one is being carried out
        let near = |g: &Game, k: usize| g.charge_ids().iter().any(|&i| (g.ppos(i) - g.jpos(k)).len() < 1.5);
        // what a shot is fixed to stays on the ship until the shot is out
        let g = &self.g;
        let mounts: Vec<usize> = g.charge_ids().into_iter().filter(|&i| g.is_shot(i) && g.seated(i)).map(|i| g.parts[i].param[1] as usize).collect();
        let keep = |k: usize| g.which == 6 && !mounts.is_empty() && [g.joints[k].a, g.joints[k].b].iter().any(|&i| mounts.contains(&i) || g.parts[i].name == "Saddle");
        let mut list: Vec<(f32, usize)> = if g.which == 6 { (0..self.g.joints.len()).filter(|&k| self.g.joints[k].alive && !near(&self.g, k) && (self.last || !keep(k))).map(|k| ((self.g.jpos(k) - e).len() + 40.0 * *self.skip.get(&k).unwrap_or(&0) as f32 + if ember(&self.g, k) { 500.0 } else if pump(&self.g, k) || holds(&self.g, k) { 900.0 } else { 0.0 }, k)).collect() } else { (0..self.g.joints.len()).filter(|&k| { let j = &self.g.joints[k]; j.alive && !self.keep.contains(&k) && (!self.hold || *self.skip.get(&k).unwrap_or(&0) < 3) }).map(|k| ((self.g.jpos(k) - e).len() + 40.0 * *self.skip.get(&k).unwrap_or(&0) as f32 + if ember(&self.g, k) { 500.0 } else if pump(&self.g, k) || holds(&self.g, k) { 900.0 } else { 0.0 }, k)).collect() };
        if self.jam { for x in &mut list { let t = self.g.jpos(x.1); if self.g.cast(e, (t - e).norm(), LASER_RANGE - 1.0, false).hit == Hit::Joint(x.1) { x.0 -= 2000.0; } } self.jam = false; }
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
            if !self.cool(to, k) { *self.skip.entry(k).or_default() += 1; continue; }
            for _ in 0..90 { if !self.g.joints[k].alive || self.over() { break; } let t = self.g.jpos(k); self.hold(to); self.turn(t); if self.risky(k) { break; } self.g.key(7, true); self.step(); self.g.key(7, false); }
            if !self.g.joints[k].alive { return true; }
            *self.skip.entry(k).or_default() += 1;
        }
        false
    }
    /// This shot would warm a charge, or cut the firing line on the way to another seam.
    fn risky(&self, k: usize) -> bool { let (hits, seams) = self.g.fan(); !self.g.charge_ids().is_empty() && (self.hold && { let near: Vec<usize> = (0..self.g.joints.len()).filter(|&j| self.g.joints[j].alive && (seams.contains(&j) || hits.iter().any(|h| (h.0.p - self.g.jpos(j)).len() < 0.45))).collect(); self.g.orphans(&near) > 0 } || self.g.near_charge(&hits).is_some() || seams.iter().any(|&j| j != k && self.g.joints[j].line == Line::Firing)) }
    /// Would this shot warm a charge? Try the blade the other way round before giving up on it.
    fn cool(&mut self, stay: V3, k: usize) -> bool {
        if self.g.charge_ids().is_empty() { return true; }
        for n in 0..8 {
            for _ in 0..6 { let t = self.g.jpos(k); self.hold(stay); self.turn(t); self.step(); }
            if !self.risky(k) { return true; }
            self.tap(14);
            if n % 2 == 1 { self.g.key(16, true); for _ in 0..16 { self.hold(stay); self.step(); } self.g.key(16, false); }
        }
        false
    }
    fn must(&mut self, i: usize) { for _ in 0..5 { if self.switch(i) { return; } } let g = &self.g; self.why.push(format!("could not reach {} at {:?}, use {:?}, {} clear spots", g.parts[i].name, g.ppos(i), g.charge_use(i), { let (mut r, t) = (Rng(5), g.ppos(i)); (0..2000).filter(|_| { let d = r.dir(); g.cast(t + d * 3.0, -d, 9.0, false).hit == Hit::Part(i) }).count() })); }
    /// Seams to leave alone until the keel is fired: the saddles, and any that would leave a charge with no box to fire it.
    fn needed(&self) -> Vec<usize> {
        let g = &self.g;
        (0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; j.alive && ([j.a, j.b].iter().any(|&i| g.parts[i].name == "Keel saddle") || g.orphans(&[k]) > 0) }).collect()
    }
    /// The last firing, from a hull that is mostly gone: the floors are up, so the keel bolts can be reached.
    fn keel(&mut self) {
        println!("  keel at {:.0} s, {} seams left of {}", self.secs, self.g.joints.iter().filter(|j| j.alive).count(), self.g.joints.len());
        self.hold = false;
        for _ in 0..3 {
            for i in self.g.charge_ids() { if !self.g.is_shot(i) && !self.g.parts[i].on { self.must(i); } }
            for i in 0..self.g.parts.len() { if self.g.parts[i].alive && self.g.parts[i].name == "Firing line" && self.g.splice(i).is_some() { self.must(i); } }
            // not with a lead still off: clear what is in the way of it first
            if self.g.charge_ids().iter().any(|&i| !self.g.is_shot(i) && !self.g.parts[i].on && self.g.seated(i)) { self.skip.clear(); self.hold = true; for _ in 0..12 { while self.send() {} if !self.cut() { break; } } self.hold = false; self.rest(3.0); for i in self.g.charge_ids() { if !self.g.is_shot(i) && !self.g.parts[i].on { self.must(i); } } }
            let last = self.all(Role::Firing).len().saturating_sub(1);
            self.fire(last);
        }
        // any shot that would not come before, now that the hull is out of the way
        for i in self.g.charge_ids() { if self.g.is_shot(i) && self.g.seated(i) { if self.g.parts[i].on { self.must(i); } self.draw(i, v(3.3, -0.8, 0.0), v(5.5, -2.0, 0.0)); } }
        println!("  keel done at {:.0} s, charges left {}", self.secs, self.g.charge_ids().len());
    }
    /// Cut a named part free and send it in.
    fn take(&mut self, i: usize) {
        for _ in 0..12 {
            if self.over() || !self.g.parts[i].alive { return; }
            let mine: Vec<usize> = (0..self.g.joints.len()).filter(|&k| { let j = &self.g.joints[k]; j.alive && (j.a == i || j.b == i) }).collect();
            if mine.is_empty() { break; }
            for k in mine {
                let t = self.g.jpos(k);
                let Some(to) = self.stand(t, |_, a| a.hit == Hit::Joint(k), 1.2, 6.0) else { continue };
                if !self.go(to) { continue; }
                self.look_at(to, |g| g.jpos(k));
                if !self.cool(to, k) { continue; }
                for _ in 0..90 { if !self.g.joints[k].alive || self.over() { break; } let t = self.g.jpos(k); self.hold(to); self.turn(t); if self.risky(k) { break; } self.g.key(7, true); self.step(); self.g.key(7, false); }
            }
        }
        if !self.g.loose(i) { self.why.push(format!("could not free {} {:?}", self.g.parts[i].name, (0..self.g.joints.len()).filter(|&k| { let j = &self.g.joints[k]; j.alive && (j.a == i || j.b == i) }).map(|k| (self.g.jpos(k), self.g.parts[self.g.joints[k].a].name, self.g.parts[self.g.joints[k].b].name)).collect::<Vec<_>>())); }
        for _ in 0..6 { if !self.send() { break; } }
    }
    /// Pick cover first, press the box, then get there before the horn stops.
    fn fire(&mut self, k: usize) { let Some(&b) = self.all(Role::Firing).get(k) else { self.why.push("no box left".into()); return }; for _ in 0..5 { if self.g.on_box(b).is_empty() || self.over() || self.press(b) { return; } } self.why.push("cannot use the box".into()); }
    fn press(&mut self, b: usize) -> bool {
        let at = self.g.ppos(b);
        let Some(e) = self.stand(at, |_, a| a.hit == Hit::Part(b), 1.5, 4.0) else { return false };
        if !self.go(e) { return false; }
        let on = self.g.on_box(b);
        let mut spots: Vec<V3> = (0..6000).map(|_| self.g.eye + self.rng.dir() * self.rng.r(0.0, 13.0)).filter(|&p| sdf_fixed(&self.g, p) > 0.7 && { let mut q = Rng(7); (0..14).all(|k| { let o = q.dir() * (0.03 * k as f32); on.iter().all(|&i| !self.g.exposed(i, p + o)) }) }).collect();
        spots.sort_by(|a, b| (*a - e).len().total_cmp(&(*b - e).len()));
        let long = |p: V3| self.path(p).map(|w| w.iter().fold((0.0, e), |(l, a), &b| (l + (b - a).len(), b)).0);
        let Some((hide, _)) = spots.into_iter().step_by(3).take(24).filter_map(|p| long(p).map(|l| (p, l))).min_by(|a, b| a.1.total_cmp(&b.1)) else { self.why.push("nowhere to hide".into()); return false };
        self.look_at(e, |g| g.ppos(b));
        if !self.g.usable().is_some_and(|u| u.0 == b) { return false; }
        self.tap(13);
        let t0 = self.secs;
        self.go(hide);
        println!("  cover {:.1} m away, there after {:.1} s, horn {:.1}", (hide - e).len(), self.secs - t0, self.g.horn);
        if self.g.charge_state().2 > 0 { self.why.push("caught in the open".into()); }
        while self.g.horn > 0.0 { self.hold(hide); self.step(); }
        self.rest(0.5);
        true
    }
    /// Draw a shot, carry it slowly by `way`, then hand it to a tether. `from` is where to float, seen from the shot.
    fn draw(&mut self, i: usize, from: V3, way: V3) { for n in 0..10 { if self.over() || !self.g.parts[i].alive || self.pull(i, from, way, 0.35 + 0.1 * n as f32) { return; } } self.why.push("cannot draw a shot".into()); }
    fn pull(&mut self, i: usize, from: V3, way: V3, wide: f32) -> bool {
        let c = self.g.ppos(i);
        let mut r = self.rng.0;
        let e = (0..300).map(|_| { let mut q = Rng(r); let d = q.dir(); r = q.0; c + (from.norm() + d * wide).norm() * from.len() * self.rng.r(0.7, 1.2) }).find(|&e| self.g.cast(e, (c - e).norm(), 9.0, false).hit == Hit::Part(i) && sdf_fixed(&self.g, e) > 0.6);
        self.rng.0 = r;
        let Some(e) = e else { return false };
        if !self.go(e) { return false; }
        self.look_at(e, |g| g.ppos(i));
        if !self.g.usable().is_some_and(|u| u.0 == i) { return false; }
        self.tap(13);
        self.haul(i, way);
        for _ in 0..4 { if self.send() { break; } }
        true
    }
    /// Take hold of what is in front and fly it slowly by `way`.
    fn haul(&mut self, i: usize, way: V3) {
        self.g.key(8, true);
        let off = self.g.ppos(i) - self.g.eye;
        let end = self.g.ppos(i) + way;
        for _ in 0..900 {
            if self.over() || !self.g.parts[i].alive { break; }
            let d = end - self.g.ppos(i);
            if d.len() < 0.4 { break; }
            self.drive(d.limit(1.1));
            let p = self.g.eye + off;
            self.turn(p);
            self.step();
        }
        for _ in 0..40 { let e = self.g.eye; self.hold(e); self.step(); }
        self.g.key(8, false);
        self.step();
    }
    /// The Slate Cricket's own job, in the order the yard would want it done.
    fn charges(&mut self) {
        let named = |g: &Game, n: &str| (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.parts[i].name == n).collect::<Vec<_>>();
        let (shots, bolts): (Vec<usize>, Vec<usize>) = self.g.charge_ids().into_iter().partition(|&i| self.g.is_shot(i));
        let tail = |g: &Game, i: usize| g.parts[g.parts[i].param[1] as usize].name == "Tail foot";
        // the collars on the keel are under the floors, and wait for the last firing
        let bolts: Vec<usize> = bolts.into_iter().filter(|&i| self.g.parts[self.g.parts[i].param[1] as usize].name != "Keel saddle").collect();
        for &i in bolts.iter().filter(|&&i| !self.g.parts[i].on && !tail(&self.g, i)).collect::<Vec<_>>() { self.must(i); }
        self.must(shots[3]);
        for &i in &shots[..3] { self.must(i); }
        self.fire(0);
        self.draw(shots[3], v(-3.0, -1.6, -1.6), v(-2.0, -2.0, 0.0));
        for i in named(&self.g, "Collar shroud") {
            self.take(i);
            // it can lie where it was, on top of the bolts: pull it out by hand
            for _ in 0..5 {
                self.rest(2.0);
                if self.over() || !self.g.parts[i].alive || (self.g.ppos(i).x.abs() > 4.0) { break; }
                self.tap(11);
                let (t, x) = (self.g.world(i, self.g.parts[i].prims[0].pos), self.g.world(i, self.g.parts[i].prims[0].pos).x.signum());
                let Some(e) = self.stand(t, |_, a| a.hit == Hit::Part(i), 2.0, 5.0) else { continue };
                if !self.go(e) { continue; }
                self.look_at(e, |g| g.world(i, g.parts[i].prims[0].pos));
                self.haul(i, v(x * 5.0, 0.0, 0.0));
                self.send();
            }
        }
        for _ in 0..3 {
            for &i in &bolts { if self.g.parts[i].alive && !self.g.parts[i].on { self.must(i); } }
            // join up any line a cut has parted
            for i in named(&self.g, "Firing line") { if self.g.splice(i).is_some() { self.must(i); } }
            self.fire(1);
        }
        // the wall beside the breeches comes off, then the rack behind it, and the shots come out sideways
        let side = named(&self.g, "Underside plate").into_iter().filter(|&i| self.g.parts[i].pos.x > 0.0).max_by(|&a, &b| self.g.parts[a].pos.z.total_cmp(&self.g.parts[b].pos.z)).unwrap();
        for i in (0..self.g.joints.len()).filter(|&k| self.g.joints[k].alive && self.g.joints[k].b == side).map(|k| self.g.joints[k].a).collect::<Vec<_>>() { if self.g.parts[i].name != "Leg yoke" { self.take(i); } }
        self.take(side);
        let rack = named(&self.g, "Core rack").into_iter().find(|&i| self.g.parts[i].pos.x > 0.0).unwrap();
        self.take(rack);
        for k in [2, 1, 0] { self.draw(shots[k], v(3.3, -0.8, 0.0), v(5.5, -2.0, 0.0)); }
        println!("  charges gone by {:.0} s, left {:?}", self.secs, self.g.charge_ids().iter().map(|&i| self.g.ppos(i).z).collect::<Vec<_>>());
    }
    fn play(&mut self) {
        self.make_safe();
        if self.g.which == 6 { self.fire_line(); } else if !self.all(Role::Charge).is_empty() { self.charges(); self.hold = true; }
        let (mut idle, mut said) = (0, 0.0);
        while !self.over() && self.secs < 3600.0 && idle < 60 {
            if std::env::var("TRACE").is_ok() && self.secs - said > 60.0 { said = self.secs; let g = &self.g; println!("{:.0} s: {}% idle {idle}, {} parts, {} charges, suit {:.0}, {} tethers, {:?}", self.secs, g.pct(), g.parts.iter().filter(|p| p.alive).count(), g.charge_ids().len(), g.suit, g.tethers.len(), self.why.last()); }
            // a line parted by accident gets joined again before anything else is cut away from it
            if self.hold { for i in 0..self.g.parts.len() { if self.g.parts[i].alive && self.g.parts[i].name == "Firing line" && self.g.splice(i).is_some_and(|k| self.g.mends(k)) { self.must(i); } } }
            else if let Some(i) = self.all(Role::Plain).into_iter().find(|&i| self.g.parts[i].style == Style::Wire && self.g.splice(i).is_some()) { self.switch(i); }
            self.last = idle > 12;
            if !self.hold && self.clear_shots(idle > 4) || self.send() || self.cut() { idle = 0; continue; }
            idle += 1;
            if self.hold && idle > 3 { self.keel(); idle = 0; continue; }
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
    println!("{}: {}% in {:.0} s of play, first tenth by {:.0} s, {} shots, suit {:.0}, lost {:.0}, {:?}, left {left:?}\n  {:?} {}", SHIPS[s].name, g.pct(), b.secs, b.tenth, g.shot.n, g.suit, g.lost, g.phase, b.why, g.towed);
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
#[test] fn plays_the_folded_parish() { finish(6) }
#[test] fn plays_the_slate_cricket() { finish(5) }
