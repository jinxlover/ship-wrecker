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

struct Bot { g: Game, secs: f32, skip: HashMap<usize, u32>, rng: Rng, why: Vec<String> }
impl Bot {
    fn new(s: usize) -> Bot { let mut g = Game::new(); g.save.ext.open = ((1u16 << SHIPS.len()) - 2) as u8; g.save.up = [std::env::var("TOOLS").ok().and_then(|s| s.parse().ok()).unwrap_or(s.min(4) as u8); 6]; g.start(s); Bot { g, secs: 0.0, skip: HashMap::new(), rng: Rng(std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(99)), why: vec![] } }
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
            if self.live(p) { return -1.0; }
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
                // close by, a tight spot is fine but a plate is not
                if room < 0.2 && n != z && self.g.which == LINTEL { continue; }
                let step = (spot(n) - spot(c)).len() * if room < 0.8 { 2.2 } else { 1.0 };
                if cost.get(&n).is_none_or(|o| base + step < o.0 - 1e-4) { cost.insert(n, (base + step, c)); heap.push((std::cmp::Reverse(((base + step + est(n) * 1.3) * 1000.0) as i64), n)); }
            } } }
        }
        None
    }
    fn sight(&self, a: V3, b: V3) -> bool {
        let d = b - a;
        let n = (d.len() / 0.25).ceil() as i32;
        (1..n).all(|k| { let p = a + d * (k as f32 / n as f32); sdf_fixed(&self.g, p) > 0.5 && !self.live(p) })
    }
    /// Within reach of a live coil's arc. Asked on Standing Lintel, whose live arms are on the way to other work.
    fn live(&self, p: V3) -> bool {
        let g = &self.g;
        g.which == LINTEL && (0..g.parts.len()).any(|i| g.parts[i].role == Role::Coil && g.parts[i].alive && g.powered(i) && (g.ppos(i) - p).len() < 3.4 + g.parts[i].radius * 0.6)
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
            for i in self.all(r) { let mut ok = false; for _ in 0..4 { if self.switch(i) { ok = true; break; } } if !ok { self.why.push(format!("could not reach {}", self.g.parts[i].name)); } self.rest(wait); if self.over() { return; } }
        }
        for _ in 0..40 { if self.g.rooms.iter().all(|r| r.p < 0.03) { break; } self.rest(0.5); }
        self.close_magnets();
    }
    /// Tether every loose piece in reach, nearest first.
    fn send(&mut self) -> bool {
        if self.g.tethers.len() >= self.g.tether_max() { return false; }
        let used = |g: &Game, b: usize| g.tethers.iter().any(|t| matches!(t.a, End::Part(k, _) if g.parts[k].body == b)) || g.intake.iter().any(|n| n.body == b);
        let mut list: Vec<(f32, usize)> = (0..self.g.parts.len()).filter(|&i| { let g = &self.g; g.parts[i].alive && !(g.parts[i].role == Role::Keeper && g.last_keeper(i).is_some()) && g.loose(i) && g.held(g.parts[i].body).is_none() && !used(g, g.parts[i].body) && !g.parts.iter().any(|q| q.alive && q.body == g.parts[i].body && q.bay != g.parts[i].bay) })
            .map(|i| (if self.g.parts[i].role == Role::Ember { 0.0 } else { (self.g.ppos(i) - self.g.eye).len() }, i)).collect();
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        list.into_iter().take(4).any(|(d, i)| self.tie(d, i))
    }
    fn tie(&mut self, d: f32, i: usize) -> bool {
        let same = |g: &Game, a: &Aim| match a.hit { Hit::Part(k) => g.parts[k].body == g.parts[i].body, _ => false };
        let c = self.g.world(i, self.g.parts[i].prims[0].pos);
        let bay = self.g.parts[i].bay as usize;
        let open = |g: &Game, e: V3| [ZERO, v(0.0, 2.5, 0.0), v(0.0, -2.5, 0.0), v(0.0, 0.0, 2.5)].into_iter().map(|o| g.bays[bay].pos + o).find(|p| g.cast(e, (*p - e).norm(), 80.0, true).hit == Hit::Bay(bay));
        let here = d < 18.0 && (c - self.g.eye).len() < 18.0 && same(&self.g, &self.g.cast(self.g.eye, (c - self.g.eye).norm(), 22.0, false)) && open(&self.g, self.g.eye).is_some();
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
        // find somewhere the bay can be seen from
        let mut aim = open(&self.g, self.g.eye);
        for _ in 0..12 {
            if aim.is_some() || self.over() { break; }
            let to = self.g.eye.norm() * (self.g.bodies[0].radius + 3.0) + self.rng.dir() * 5.0;
            self.go(to);
            aim = open(&self.g, self.g.eye);
        }
        let Some(p) = aim else { self.tap(11); return false };
        let stay = self.g.eye;
        self.look_at(stay, |_| p);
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
        let mut way = if n.y > 0.5 && (c - at).len() > 7.0 && c.y > at.y + 3.0 { vec![at + n * 6.0] } else if n.y > 0.5 { vec![v(side * 9.0, 4.0, c.z), at + v(side * 5.0, 7.0, 0.0), at + n * 6.0] } else { vec![v(side * 9.0, 4.0, c.z), v(side * 9.0, 7.0, -2.0), at + v((x - at.x) * 0.5, 6.0, 5.0)] };
        if self.g.which == LINTEL { way = lintel_way(side, c, at, n); }
        let ahead = if self.g.which == LINTEL && (at.z > -1.0 && at.y < 0.0) { v(0.0, -0.3, 1.0) } else { v(0.0, -0.1, -1.0) };
        if !self.haul(i, &way, |e| e + ahead * 5.0, if self.g.which == LINTEL { 3.5 } else { 4.5 }) { self.g.key(8, false); return false; }
        // swing the bar round gently, or it arrives faster than the magnet can stand
        if self.g.which == LINTEL {
            let (e, f) = (self.g.eye, self.g.fwd());
            let ticks = if n.y < 0.0 { 240 } else { 110 };
            for t in 0..ticks { if self.over() { return false; } let d = (at + n * 0.3 - self.g.eye).norm(); let k = t as f32 / (ticks - 10) as f32; let p = self.g.eye + (f * (1.0 - k).max(0.0) + d * k.min(1.0)).norm() * 5.0; self.hold(e); self.turn(p); self.step(); }
        }
        // over the poles: stop, look down and let the bar stop swinging before it goes any closer
        if n.y > 0.5 && self.g.which != LINTEL { let stay = at + n * 6.8; for _ in 0..110 { if self.g.grab.is_none() || self.over() { break; } self.hold(stay); self.turn(at); self.step(); } }
        let end = self.secs + 20.0;
        let line = (self.g.eye - at).norm();
        while !self.g.closed(m) && self.secs < end && !self.over() && self.g.grab.is_some() {
            let to = at + n * 0.3;
            let d = (self.g.eye - to).norm();
            let want = to + d * (self.g.grab.unwrap().2);
            // the field hurries it along, so hang back as soon as it goes faster than a walk
            let want = if self.g.which == LINTEL { let d = line; let kv = self.g.bodies[self.g.parts[i].body].vel; self.g.ppos(i) + d * (self.g.grab.unwrap().2 + ((-kv.dot(d) - 0.7) * 3.0).clamp(-0.6, 2.5)) } else { want };
            self.drive((want - self.g.eye).limit(if self.g.which == LINTEL { 2.5 } else { 1.1 }));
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
            let hall = self.g.which == LINTEL && self.g.parts[m].label == "HALL";
            if !self.g.blocked(m) && !hall { return; }
            if hall {
                // under a roof: from the mouth of the hall, drag it forward and out, and only then let a tether have it
                let e = at + v(0.0, 2.2, -3.6);
                if !self.go(e) || !self.take(i, e) { self.g.key(8, false); continue; }
                let d = (self.g.ppos(i) - self.g.eye).norm();
                for _ in 0..260 { self.drive(v(0.0, 0.25, -1.8)); let p = self.g.eye + d * 5.0; self.turn(p); self.step(); if self.over() { return; } }
                // stop it before letting go, or it sails off
                let e = self.g.eye;
                for _ in 0..150 { self.hold(e); let p = self.g.eye + d * 5.0; self.turn(p); self.step(); if self.over() { return; } }
                self.g.key(8, false);
                if self.g.parts[i].role == Role::Keeper { self.rest(0.5); continue; }
                let d = (self.g.ppos(i) - self.g.eye).len();
                self.tie(d, i);
                self.rest(2.0);
                continue;
            }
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
            if self.g.threat(i).is_none() || self.g.tethers.len() >= self.g.tether_max() || self.g.tethers.iter().any(|t| matches!(t.a, End::Part(k, _) if self.g.parts[k].body == self.g.parts[i].body)) { continue; }
            let d = (self.g.ppos(i) - self.g.eye).len();
            self.tie(d, i);
        }
    }
    /// Standing Lintel: the stock magnet first, because the second breaker is behind what it holds. The shutter goes on a
    /// tether before that, or it flies at the portal. Then the short arm, so that nothing
    /// the portal lets go of lands on it.
    fn lintel(&mut self) {
        let find = |g: &Game, l: &str| g.magnets().into_iter().find(|&m| g.parts[m].label == l);
        for l in ["STOCK", "SHORT ARM", "PORTAL", "LONG ARM", "HALL"] {
            let Some(m) = find(&self.g, l) else { continue };
            if self.g.shielded(m) { continue; }
            for _ in 0..4 {
                if self.g.closed(m) || self.over() { break; }
                self.tie_catch(m);
                if self.g.blocked(m) || l == "HALL" { self.unblock(m); }
                if !self.carry(m) { self.rest(2.0); self.why.push(format!("{:.0}s carry to {l} failed: blocked {}, on it {:?}, eye {:?} grab {}", self.secs, self.g.blocked(m), self.g.mag.holds.iter().filter(|h| h.magnet == m).map(|h| self.g.parts.iter().find(|p| p.body == h.body).map_or("", |p| p.name)).collect::<Vec<_>>(), self.g.eye, self.g.grab.is_some())); }
            }
            if !self.g.closed(m) { self.why.push(format!("{:.0}s {l} left open", self.secs)); }
            for _ in 0..6 { if self.all(Role::Breaker).into_iter().any(|i| self.g.parts[i].on) && l == "STOCK" { self.send(); self.rest(2.0); for i in self.all(Role::Breaker) { if self.g.parts[i].on && self.switch(i) { self.rest(DRAIN + 1.0); } } } }
        }
    }
    fn close_magnets(&mut self) {
        if self.g.which == LINTEL { return self.lintel(); }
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
    /// Pick a seam in reach, fly to it and shoot until it parts.
    fn cut(&mut self) -> bool {
        let e = self.g.eye;
        // the ember's own seams wait until the rest of its hall is open
        let ember = |g: &Game, k: usize| [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Ember);
        let holds = |g: &Game, k: usize| { let cradle = |i: usize| g.joints.iter().any(|j| j.alive && (j.a == i && g.parts[j.b].role == Role::Ember || j.b == i && g.parts[j.a].role == Role::Ember)); cradle(g.joints[k].a) || cradle(g.joints[k].b) };
        let pump = |g: &Game, k: usize| [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Coolant) && g.parts.iter().any(|p| p.alive && p.role == Role::Ember);
        // over the hall magnet: this steel goes before its cover does
        let hung = |g: &Game, k: usize| g.which == LINTEL && [g.joints[k].a, g.joints[k].b].iter().any(|&i| OVERHEAD.contains(&g.parts[i].name));
        let mut list: Vec<(f32, usize)> = (0..self.g.joints.len()).filter(|&k| self.g.joints[k].alive && !self.waits(k)).map(|k| ((self.g.jpos(k) - e).len() + 40.0 * *self.skip.get(&k).unwrap_or(&0) as f32 + if hung(&self.g, k) && self.g.joints.iter().filter(|j| j.alive).count() < 330 { -30.0 } else if ember(&self.g, k) { 500.0 } else if pump(&self.g, k) || holds(&self.g, k) { 900.0 } else { 0.0 }, k)).collect();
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
            for _ in 0..90 { if !self.g.joints[k].alive || self.over() { break; } let t = self.g.jpos(k); self.hold(to); self.turn(t); self.g.key(7, true); self.step(); self.g.key(7, false); }
            if !self.g.joints[k].alive { return true; }
            *self.skip.entry(k).or_default() += 1;
        }
        false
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
        if self.g.which == 5 && !self.uncover() { return; }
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
    /// Nothing steel adrift where the hall magnet could take it.
    fn quiet(&self) -> bool {
        let Some(m) = self.g.magnets().into_iter().find(|&m| self.g.shielded(m)) else { return true };
        let (at, own) = (self.g.poles(m).0, self.g.parts[m].body);
        !(0..self.g.parts.len()).any(|i| { let p = &self.g.parts[i]; p.alive && p.body != own && !self.g.bodies[p.body].fixed && matches!(p.mat, Mat::Steel | Mat::Rust) && (self.g.ppos(i) - at).len() < 14.0 })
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
        let Some(m) = self.g.magnets().into_iter().find(|&m| ["ENGINE", "HALL"].contains(&self.g.parts[m].label) && self.g.parts[m].content > 0.0 && !self.g.mag.holds.iter().any(|h| h.seat && h.magnet == m)) else { return false };
        // and the stern stays bolted to the ship: a live magnet adrift is nobody's friend
        [j.a, j.b].iter().any(|&i| i == m || self.g.parts[i].role == Role::Keeper) || self.g.which == 5 && !self.g.loose(m) && self.g.cluster(self.g.leaves(k)).contains(&m)
    }
    fn play(&mut self) {
        self.make_safe();
        let (mut idle, mut tries) = (0, 0);
        while !self.over() && self.secs < 3600.0 && idle < 60 {
           
            if self.g.which == 5 && self.g.joints.iter().filter(|j| j.alive).count() < 100 { self.engine(); }
            if self.g.which == LINTEL && (!self.g.parts.iter().any(|p| p.alive && OVERHEAD.contains(&p.name)) && self.quiet() || self.g.parts.iter().filter(|p| p.alive).count() < 40) { self.engine(); }
            // an open magnet comes first; when nothing else works, heat does
            if let Some(m) = self.g.magnets().into_iter().find(|&m| self.g.pulls(m)) {
                tries += 1;
                if tries < if self.g.which == LINTEL { 3 } else { 8 } { self.close_magnets(); } else { self.burn(m); }
            }
            if self.send() || self.cut() { idle = 0; continue; }
            idle += 1;
            if idle == 3 && self.g.which == 5 { self.engine(); }
            // tethers in flight: wait a little, then free any that never arrive
            self.rest(1.5);
            if idle % 12 == 11 { self.tap(11); }
            // shoved up against a bay by something large: fly up and out from behind it
            if idle % 12 == 6 && self.g.which == LINTEL { for _ in 0..150 { self.drive(v(0.0, 3.5, -1.5)); self.step(); if self.over() { return; } } }
        }
    }
}
const LINTEL: usize = 6;
/// Steel in the hall that the hall magnet would take. It goes first, while the hull still holds the rest.
const OVERHEAD: [&str; 5] = ["Hoist rail", "Hoist trolley", "Plate stack", "Unfinished section", "Assembly jig"];
/// Round the ship with a keeper: out past the engines, over the top or round the front, then in to face the poles.
fn lintel_way(side: f32, c: V3, at: V3, n: V3) -> Vec<V3> {
    // the one in the hall, from ahead
    if at.z > -1.0 && at.y < 0.0 && c.x.abs() < 4.5 && c.z < 1.0 { return vec![at + v(0.0, 3.0, -9.0), at + v(0.0, 3.1, -4.2)]; }
    if at.z > -1.0 && at.y < 0.0 { return vec![v(side * 10.5, 4.0, c.z), v(side * 10.5, 5.0, -13.0), at + v(0.0, 4.0, -9.0), at + v(0.0, 3.1, -4.2)]; }
    if n.y < 0.0 { return vec![v(side * 10.5, 2.0, c.z), v(side * 11.0, 4.0, -13.0), v(0.0, 3.0, -15.0), at + v(0.0, -4.0, -7.5)]; }
    if n.z < -0.5 { return vec![v(side * 10.5, 4.0, c.z), v(side * 10.5, 8.5, -7.0), at + v(-0.3, 5.0, -6.5)]; }
    vec![v(side * 10.5, 4.0, c.z), v(side * 10.5, 13.0, -2.0), v(at.x, 13.0, -9.0), at + v(0.0, 8.5, -2.5)]
}
fn sdf_fixed(g: &Game, p: V3) -> f32 { let _ = sdf; let mut m = 9.0f32; for q in g.parts.iter().filter(|q| q.alive) { let b = &g.bodies[q.body]; if !b.fixed { continue; } let l = b.rot.inv(p - b.pos); if (l - q.pos).len() - q.radius < m { m = m.min(q.sdf(l).0); } } m }

/// Set SEED to try another player, and TOOLS (0 to 4) for one with worse tools. The pars come from the fastest of seeds 1, 2, 3, 5, 8, 13, 21 and 99.
fn finish(s: usize) {
    let mut b = Bot::new(s);
    b.play();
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
#[test] fn plays_the_patient_harrow() { finish(5) }
#[test] fn plays_the_standing_lintel() { finish(SHIPS.iter().position(|s| s.name == "Standing Lintel").unwrap()) }

/// Only the first part of the shift, so that it can be asked often: can someone with the first tools make every open magnet safe?
#[test] fn makes_the_standing_lintel_safe_with_the_first_tools() {
    let mut b = Bot::new(LINTEL);
    b.g.save.up = [std::env::var("TOOLS").ok().and_then(|s| s.parse().ok()).unwrap_or(0); 6];
    b.make_safe();
    let open: Vec<_> = b.g.magnets().into_iter().filter(|&m| !b.g.closed(m)).map(|m| b.g.parts[m].label).collect();
    println!("STAGE {:.0} s, open {open:?}, {:?} {:?}", b.secs, b.g.slips.iter().map(|s| (s.name, s.count)).collect::<Vec<_>>(), b.why);
    assert!(open.is_empty() && !b.g.slips.iter().any(|s| s.name == "Slammed steel into a magnet"));
}
