//! A scripted player that finishes every ship the way a person would: flying, looking, clicking and pressing keys.
//! It only ever calls `key`, `look` and `step`. It reads the ship to decide what to do, but never moves anything itself.
mod common;
use common::sdf;
use ship_wrecker::{rays::mile, ships::shadow::STOPS, systems::DRAIN, math::*, ships::*, sim::*};
use std::collections::{BinaryHeap, HashMap, HashSet};

const CELL: f32 = 0.5;
type Cell = (i32, i32, i32);
fn cell(p: V3) -> Cell { ((p.x / CELL).round() as i32, (p.y / CELL).round() as i32, (p.z / CELL).round() as i32) }
fn spot(c: Cell) -> V3 { v(c.0 as f32 * CELL, c.1 as f32 * CELL, c.2 as f32 * CELL) }

struct Bot { g: Game, secs: f32, skip: HashMap<usize, u32>, rng: Rng, why: Vec<String> }
impl Bot {
    fn new(s: usize) -> Bot { let mut g = Game::new(); g.save.ext.open = 126; g.save.up = [s.min(4) as u8; 6]; g.start(s); Bot { g, secs: 0.0, skip: HashMap::new(), rng: Rng(std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(99)), why: vec![] } }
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
        let mut light: HashMap<Cell, f32> = HashMap::new();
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
                // the small inspector's walls are thin enough to plan straight through from close by
                if self.g.which == witness::WHICH && room < 0.47 && { let d = spot(n) - self.g.eye; d.len() > 0.01 && self.g.cast(self.g.eye, d.norm(), d.len() + 0.1, false).part.is_some_and(|i| self.g.bodies[self.g.parts[i].body].fixed) } { continue; }
                // near the small inspector's bare source, the way round through the dark is the shorter one
                let lit = if self.g.which == witness::WHICH && self.g.rad.part.is_some() && !self.g.rad.home { *light.entry(n).or_insert_with(|| (self.g.dose_at(spot(n), usize::MAX) * 60.0).min(12.0)) } else { 0.0 };
                let step = (spot(n) - spot(c)).len() * (lit + if room < 0.8 { 2.2 } else { 1.0 });
                if cost.get(&n).is_none_or(|o| base + step < o.0 - 1e-4) { cost.insert(n, (base + step, c)); heap.push((std::cmp::Reverse(((base + step + est(n) * 1.3) * 1000.0) as i64), n)); }
            } } }
        }
        None
    }
    fn sight(&self, a: V3, b: V3) -> bool {
        let d = b - a;
        let n = (d.len() / 0.25).ceil() as i32;
        // round the small inspector the yard's own beams are close enough to be cut into
        let beam = |p: V3| self.g.which == witness::WHICH && self.g.yard.iter().any(|(c, h)| { let d = p - *c; d.x.abs() < h.x + 0.5 && d.y.abs() < h.y + 0.5 && d.z.abs() < h.z + 0.5 });
        (1..n).all(|k| { let p = a + d * (k as f32 / n as f32); sdf_fixed(&self.g, p) > 0.5 && !beam(p) })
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
    /// The long way round to the inside of the hull, or back out, by way of the open space behind the stern door.
    fn travel(&mut self, to: V3) -> bool { self.path(to).is_some() && self.go(to) || self.go(v(0.0, 3.5, 21.0)) && self.go(v(0.0, 0.0, 19.6)) && self.go(to) }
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
    /// Honest Shadow: get the source home. Stand where the least light falls, put it in the whole cup before opening the wall.
    fn home_source(&mut self) {
        // on the small inspector the blade can run on through the tube. None: it does whichever way it is held. Some(true): turn it
        // from the window the tube's far clamps may go, but not its hold on the gate, and never the crank
        let risky = |g: &Game, k: usize, j: usize| { let r = |x: Role| g.parts[g.joints[j].a].role == x || g.parts[g.joints[j].b].role == x; let gate = [g.joints[j].a, g.joints[j].b].iter().any(|&i| g.parts[i].name == "Tube gate"); let near = g.parts[g.joints[k].a].param[0] < 1.0; r(Role::WindIn) || r(Role::Winder) || r(Role::Flask) || r(Role::GuideTube) && (gate || !near) };
        let tube = |b: &Bot, k: usize, e: V3, t: V3| {
            if b.g.which != witness::WHICH { return Some(false); }
            let d = (t - e).norm();
            let r = d.cross(Y).norm();
            let hits = |side: V3| (-40..=40).any(|n| matches!(b.g.cast(e, (d * (t - e).len() + side * (n as f32 * 0.03)).norm(), LASER_RANGE, false).hit, Hit::Joint(j) if j != k && risky(&b.g, k, j)));
            let (flat, tall) = (!hits(r), !hits(r.cross(d)));
            let now = b.g.turned;
            if flat { Some(now) } else if tall { Some(!now) } else { None }
        };
        let shield = |b: &mut Bot, part: usize, inside: bool| {
            for _ in 0..12 {
                let Some(k) = (0..b.g.joints.len()).find(|&k| b.g.joints[k].alive && [b.g.joints[k].a, b.g.joints[k].b].contains(&part)) else { break };
                let t = b.g.jpos(k);
                let mut best: Option<(f32, V3)> = None;
                for _ in 0..1500 {
                    let mut d = b.rng.dir();
                    let mut e = t + d * b.rng.r(1.5, 9.0);
                    if inside { e = v(b.rng.r(-1.0, 1.0), b.rng.r(0.2, 1.3), b.rng.r(-1.3, 0.8)); d = (e - t).norm(); }
                    if b.g.cast(e, -d, 20.0, false).hit != Hit::Joint(k) || sdf_fixed(&b.g, e) < if inside { 0.48 } else { 0.6 } { continue; }
                    let cost = b.g.dose_at(e, usize::MAX) * 5.0 + (e - b.g.eye).len() * 0.002;
                    if tube(b, k, e, t).is_none() { continue; }
                    if best.is_none_or(|x| cost < x.0) { best = Some((cost, e)); }
                }
                let Some((_, e)) = best else { b.why.push("no place to cut a jam from".into()); return };
                if !(if b.g.which == witness::WHICH { b.go(e) } else { b.travel(e) }) { continue; }
                b.look_at(e, |g| g.jpos(k));
                if tube(b, k, b.g.eye, t) == Some(true) { b.tap(14); }
                for _ in 0..90 { if !b.g.joints[k].alive || b.over() { break; } let t = b.g.jpos(k); b.hold(e); b.turn(t); b.g.key(7, true); b.step(); b.g.key(7, false); }
            }
        };
        if self.g.which == witness::WHICH {
            // small enough to do in one go: let the air out, free the stay from the cover of the cabin or a long way off, then crank
            for i in self.all(Role::AirValve) { for _ in 0..4 { if self.switch(i) { break; } } }
            for _ in 0..40 { if self.g.rooms.iter().all(|r| r.p < 0.03) { break; } self.rest(0.5); }
            // the front window comes out from inside, behind the lead, and is pushed away; then the stay's clamps show over the sill
            let win = common::front_window(&self.g);
            shield(self, win, true);
            let e = v(0.0, 0.75, 0.2);
            self.go(e);
            for _ in 0..6 { if (self.g.ppos(win) - self.g.eye).len() > 7.0 || self.over() { break; } self.look_at(e, |g| g.ppos(win)); self.tap(12); for _ in 0..40 { self.hold(e); self.step(); } }
            self.why.push(format!("{:.0}s window out, dose {:.0}%", self.secs, self.g.rad.dose * 100.0));
            let mut jams = self.all(Role::Jam);
            jams.sort_by(|&a, &b| self.g.parts[a].param[0].total_cmp(&self.g.parts[b].param[0]));
            for i in jams { shield(self, i, self.g.parts[i].param[0] < 1.0); self.why.push(format!("{:.0}s {} free {}, dose {:.0}%", self.secs, self.g.parts[i].name, self.g.loose(i), self.g.rad.dose * 100.0));
                // cut loose is not clear: haul it off the tube
                for _ in 0..12 { if self.over() || !self.g.parts[i].alive || self.g.tethers.iter().any(|t| matches!(t.a, End::Part(k, _) if self.g.parts[k].body == self.g.parts[i].body)) { break; } if !self.haul(i) { self.rest(1.0); } }
            }
            for _ in 0..30 { let home = self.g.home_at(); if self.over() || self.g.jammed(self.g.rad.s, home).is_none() { break; } self.rest(0.5); }
            self.why.push(format!("{:.0}s still on the tube: {:?}", self.secs, self.g.jammed(self.g.rad.s, self.g.home_at()).map(|i| (self.g.parts[i].name, self.g.ppos(i)))));
            self.why.push(format!("{:.0}s stay clear: {}, dose {:.0}%", self.secs, self.all(Role::Jam).iter().all(|&i| self.g.loose(i)), self.g.rad.dose * 100.0));
            for _ in 0..6 {
                let Some(i) = self.all(Role::WindIn).first().copied() else { break };
                let t = self.g.ppos(i);
                if self.g.rad.home || self.over() { break; }
                let Some(e) = self.stand(t, |_, a| a.hit == Hit::Part(i), 1.0, 2.4) else { self.why.push("cannot see the crank".into()); continue };
                if !self.go(e) { self.why.push(format!("cannot get to the crank from {:?}", self.g.eye)); continue; }
                self.look_at(e, |g| g.ppos(i));
                if self.g.usable().is_some_and(|u| u.0 == i) { self.tap(13); }
                for _ in 0..80 { if self.g.rad.goal.is_none() || self.over() { break; } self.rest(0.25); }
            }
            self.why.push(format!("{:.0}s source home: {}, dose {:.0}%, film {:.2?}", self.secs, self.g.rad.home, self.g.rad.dose * 100.0, self.all(Role::Film).iter().map(|&i| self.g.parts[i].content).collect::<Vec<_>>()));
            return;
        }
        let mut jams = self.all(Role::Jam);
        jams.sort_by(|&a, &b| self.g.parts[a].param[0].total_cmp(&self.g.parts[b].param[0]));
        for (n, &jam) in jams.iter().enumerate() {
            shield(self, jam, false);
            if self.over() { return; }
            // cut loose is not clear: haul it off the tube
            for _ in 0..12 { if self.g.tethers.iter().any(|t| matches!(t.a, End::Part(k, _) if self.g.parts[k].body == self.g.parts[jam].body)) || !self.g.parts[jam].alive { break; } if !self.send_only(Some(jam)) { self.rest(1.0); } }
            // only go to the handle once nothing is left on this stretch
            let next = [6.0f32, mile(STOPS[2])].into_iter().find(|&m| m > self.g.rad.s + 0.1).unwrap();
            if jams[n + 1..].iter().any(|&j| self.g.parts[j].param[0] < next) { continue; }
            for _ in 0..80 { if self.g.jammed(self.g.rad.s, next).is_none() || self.over() { break; } self.rest(0.5); }
            for i in self.all(Role::WindIn) {
                if !(0..4).any(|n| { if n > 0 { self.travel(v(0.2, 0.3, 5.4)); } self.switch(i) }) { self.why.push(format!("could not reach the handle from {:?}", self.g.eye)); }
                for _ in 0..80 { if self.g.rad.goal.is_none() || self.over() { break; } self.rest(0.25); }
            }
            self.why.push(format!("{:.0}s jam {n} clear, dose {:.0}%, s {:.1}, home {}", self.secs, self.g.rad.dose * 100.0, self.g.rad.s, self.g.rad.home));
        }
    }
    fn make_safe(&mut self) {
        let rad = self.g.rad.part.is_some();
        if rad {
            // both jaw lines run beside the work, so they are emptied first; everything needed is behind the wall
            for (r, wait) in [(Role::FuelValve, 0.2), (Role::Purge, 4.0)] { for i in self.all(r) { for _ in 0..4 { if self.switch(i) { break; } } self.rest(wait); } }
            self.home_source();
            if self.over() { return; }
        }
        for (r, wait) in [(Role::FuelValve, 0.2), (Role::Purge, 4.0), (Role::Breaker, DRAIN + 1.0), (Role::Feed, 0.2), (Role::AirValve, 0.2), (Role::Coolant, 13.0)] {
            if rad && (matches!(r, Role::FuelValve | Role::Purge) || r == Role::AirValve && self.g.which == witness::WHICH) { continue; }
            for i in self.all(r) { let mut ok = false; for _ in 0..4 { if self.switch(i) { ok = true; break; } } if !ok && (r != Role::AirValve || self.g.rooms[self.g.parts[i].rooms[0] as usize].p > 0.05) { self.why.push(format!("could not reach {}", self.g.parts[i].name)); } self.rest(wait); if self.over() { return; } }
        }
        for _ in 0..40 { if self.g.rooms.iter().all(|r| r.p < 0.03) { break; } self.rest(0.5); }
    }
    /// Tether every loose piece in reach, nearest first.
    fn send(&mut self) -> bool { self.send_only(None) }
    fn send_only(&mut self, only: Option<usize>) -> bool {
        if self.g.tethers.len() >= self.g.tether_max() { return false; }
        let used = |g: &Game, b: usize| g.tethers.iter().any(|t| matches!(t.a, End::Part(k, _) if g.parts[k].body == b)) || g.intake.iter().any(|n| n.body == b);
        let mut list: Vec<(f32, usize)> = (0..self.g.parts.len()).filter(|&i| { let g = &self.g; only.is_none_or(|o| o == i) && g.parts[i].alive && g.loose(i) && !used(g, g.parts[i].body) && !g.parts.iter().any(|q| q.alive && q.body == g.parts[i].body && q.bay != g.parts[i].bay) })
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
    /// Tether one piece with the source still out: hook it from the dark, go round through the dark, and fire the other end from there.
    fn haul(&mut self, i: usize) -> bool {
        let c = self.g.world(i, self.g.parts[i].prims[0].pos);
        let bay = self.g.parts[i].bay as usize;
        let hooked = |g: &Game, e: V3| g.cast(e, (c - e).norm(), 18.0, false).part == Some(i);
        let open = |g: &Game, e: V3| [ZERO, v(0.0, 2.5, 0.0), v(0.0, -2.5, 0.0), v(0.0, 0.0, 2.5)].into_iter().map(|o| g.bays[bay].pos + o).find(|p| g.cast(e, (*p - e).norm(), 80.0, true).hit == Hit::Bay(bay));
        for second in [false, true] {
            let mut list: Vec<(f32, V3)> = vec![];
            for n in 0..2500 {
                let e = if n % 3 == 0 && !second { v(self.rng.r(-1.2, 1.2), self.rng.r(0.0, 1.3), self.rng.r(-1.3, 1.2)) } else { let d = self.rng.dir(); let r = self.rng.r(2.0, 15.0); if second { d * r } else { c + d * r } };
                if if second { open(&self.g, e).is_none() } else { !hooked(&self.g, e) } || sdf_fixed(&self.g, e) < 0.6 { continue; }
                list.push((self.g.dose_at(e, usize::MAX) * 5.0 + (e - self.g.eye).len() * 0.003, e));
            }
            list.sort_by(|a, b| a.0.total_cmp(&b.0));
            let Some(e) = list.into_iter().take(6).map(|x| x.1).find(|e| self.path(*e).is_some()) else { return false };
            if !self.go(e) { if second { self.tap(11); } return false; }
            let stay = self.g.eye;
            if second { let Some(p) = open(&self.g, stay) else { self.tap(11); return false }; self.look_at(stay, |_| p); } else { self.look_at(stay, |g| g.world(i, g.parts[i].prims[0].pos)); }
            self.tap(10);
            if !second && self.g.pending.is_none() { return false; }
        }
        true
    }
    /// Pick a seam in reach, fly to it and shoot until it parts.
    fn cut(&mut self) -> bool {
        let e = self.g.eye;
        // the ember's own seams wait until the rest of its hall is open
        let ember = |g: &Game, k: usize| [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Ember);
        let holds = |g: &Game, k: usize| { let cradle = |i: usize| g.joints.iter().any(|j| j.alive && (j.a == i && g.parts[j.b].role == Role::Ember || j.b == i && g.parts[j.a].role == Role::Ember)); cradle(g.joints[k].a) || cradle(g.joints[k].b) };
        let pump = |g: &Game, k: usize| [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Coolant) && g.parts.iter().any(|p| p.alive && p.role == Role::Ember);
        // the flask keeps its plug: cut the plug from the cradle instead
        let plug = |g: &Game, k: usize| { let r = |i: usize| g.parts[i].role; matches!((r(g.joints[k].a), r(g.joints[k].b)), (Role::Plug, Role::Flask) | (Role::Flask, Role::Plug)) };
        let mut list: Vec<(f32, usize)> = (0..self.g.joints.len()).filter(|&k| self.g.joints[k].alive && !plug(&self.g, k)).map(|k| ((self.g.jpos(k) - e).len() + 40.0 * *self.skip.get(&k).unwrap_or(&0) as f32 + if ember(&self.g, k) { 500.0 } else if pump(&self.g, k) || holds(&self.g, k) { 900.0 } else { 0.0 }, k)).collect();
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
            // the marks show the blade would take the flask's plug too: turn the blade, or leave this one for later
            if self.g.which == witness::WHICH {
                let bad = |b: &Bot| b.g.marked.iter().any(|&m| b.g.joints[m].alive && plug(&b.g, m));
                if bad(self) { self.tap(14); for _ in 0..6 { self.hold(to); self.step(); } if bad(self) { *self.skip.entry(k).or_default() += 1; continue; } }
            }
            for _ in 0..90 { if !self.g.joints[k].alive || self.over() { break; } let t = self.g.jpos(k); self.hold(to); self.turn(t); self.g.key(7, true); self.step(); self.g.key(7, false); }
            if !self.g.joints[k].alive { return true; }
            *self.skip.entry(k).or_default() += 1;
        }
        false
    }
    fn play(&mut self) {
        self.make_safe();
        let mut idle = 0;
        while !self.over() && self.secs < 3600.0 && idle < 60 {
           
            if self.send() || self.cut() { idle = 0; continue; }
            idle += 1;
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
    assert!(g.pct() >= 95, "{} reached {}%", SHIPS[s].name, g.pct());
    assert!(sc[0] >= 475 && sc[1] >= 200 && g.save.ext.score[s] as u32 >= OPENS.get(s).copied().unwrap_or(700), "a good, quick shift scores well: {sc:?}");
}
#[test] fn plays_the_mudlark() { finish(0) }
#[test] fn plays_the_paper_heron() { finish(1) }
#[test] fn plays_the_tin_orchard() { finish(2) }
#[test] fn plays_the_quiet_thunder() { finish(3) }
#[test] fn plays_the_winter_assembly() { finish(4) }
#[test] fn plays_the_honest_shadow() { finish(5) }
#[test] fn plays_the_sober_witness() { finish(6) }
