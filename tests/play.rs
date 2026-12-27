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

#[derive(Clone, Copy, PartialEq, Debug)]
enum Way { Kept, Emptied, Open, Wall, Back }
struct Bot { g: Game, secs: f32, skip: HashMap<usize, u32>, rng: Rng, why: Vec<String>, pace: f32 }
impl Bot {
    fn new(s: usize) -> Bot { let mut g = Game::new(); g.save.ext.open = 62; g.save.up = [s.min(4) as u8; 6]; g.start(s); Bot { g, pace: 6.6, secs: 0.0, skip: HashMap::new(), rng: Rng(std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(99)), why: vec![] } }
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
    /// Fly through these points without stopping, turning towards `look`, and press E on `press` as soon as it is in reach.
    fn dash(&mut self, pts: &[V3], look: V3, press: usize) -> bool {
        let t = self.secs;
        let mut k = 0;
        while k < pts.len() && self.secs - t < 12.0 && !self.over() {
            let d = pts[k] - self.g.eye;
            if d.len() < if k + 1 == pts.len() { 0.4 } else { 0.55 } { k += 1; continue; }
            self.drive(d.norm() * (d.len() * 13.0).sqrt().clamp(1.5, self.pace));
            self.turn(look);
            if self.g.parts[press].on == (self.g.parts[press].role == Role::Breaker) && self.g.usable().is_some_and(|u| u.0 == press) { self.tap(13); } else { self.step(); }
        }
        k == pts.len()
    }
    /// Ordinary Rain: the breaker is behind a live drum. Shut the outside door, open the hatch, wait for an arc to end, then go.
    fn cross_the_drum(&mut self, way: Way) {
        let named = |g: &Game, n: &str| (0..g.parts.len()).find(|&i| g.parts[i].name == n).unwrap();
        let (cab, hatch, far) = (named(&self.g, "Cab door"), named(&self.g, "Drum hatch"), named(&self.g, "Pump room hatch"));
        let mid = self.g.rooms[1].mid().z;
        let (hz, fz) = (self.g.ppos(hatch).z, self.g.ppos(far).z);
        let wait = v(1.0, -0.2, hz - 0.95);
        for _ in 0..4 { if self.go(wait) || self.over() { break; } }
        let shut = |b: &mut Bot| {
            let i = cab;
            b.look_at(wait, |g| g.ppos(i));
            if b.g.parts[i].on && b.g.usable().is_some_and(|u| u.0 == i) { b.tap(13); }
        };
        if way == Way::Kept { shut(self); }
        self.look_at(wait, |g| g.ppos(hatch));
        if self.g.usable().is_some_and(|u| u.0 == hatch) { self.tap(13); }
        if way == Way::Emptied {
            // let the whole drum blow out through the cab, then shut the door too late
            let out = v(6.0, -0.6, hz - 1.0);
            self.go(out);
            for _ in 0..200 { if self.g.rooms[1].p < 0.02 || self.over() { break; } self.rest(0.2); }
            for _ in 0..4 { if self.go(wait) || self.over() { break; } }
            shut(self);
        }
        let line = v(0.0, 0.0, hz - 0.7);
        for _ in 0..600 { self.hold(line); self.turn(v(0.0, 0.0, mid)); self.step(); if (way == Way::Open || (self.g.rooms[0].p - self.g.rooms[1].p).abs() < 0.03 && (self.g.eye - line).len() < 0.4) && self.g.time % 5.0 < 0.05 || self.over() { break; } }
        let (t, was) = (self.secs, self.g.suit);
        self.dash(&[v(0.5, 0.0, mid - 2.5), v(3.2, 0.0, mid - 0.6), v(3.2, 0.0, mid + 0.45), v(0.1, 0.0, fz - 1.2), v(0.0, 0.0, fz + 0.75)], v(0.0, 0.0, fz), far);
        self.why.push(format!("{way:?}: crossed in {:.1} s, suit -{:.0}", self.secs - t, was - self.g.suit));
    }
    /// The second drum: its breaker is behind a closed wall. Vent, go round to the stern, take the back plate off and press it from outside the arcs.
    fn open_the_back(&mut self, brk: usize) -> bool {
        for i in self.all(Role::Door) { if self.g.parts[i].rooms[1] == NOROOM && !self.g.parts[i].on { for _ in 0..4 { if self.switch(i) { break; } } } }
        let mid = self.g.rooms[3].mid();
        let at = v(mid.x, mid.y, mid.z + 3.0);
        let g = &self.g;
        let plate = (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.parts[i].name == "Drum plate" && g.parts[i].rooms[0] == 3).min_by(|&a, &b| (g.ppos(a) - at).len().total_cmp(&(g.ppos(b) - at).len())).unwrap();
        let ks: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].alive && (g.joints[k].a == plate || g.joints[k].b == plate)).collect();
        for k in ks { for _ in 0..4 { if !self.g.joints[k].alive || self.shoot(k) || self.over() { break; } } }
        for _ in 0..12 { if !self.g.parts[plate].alive || self.over() { break; } if !self.send() { self.rest(1.0); } }
        let look = self.g.ppos(brk);
        for z in [4.4, 3.9, 5.0] {
            let e = v(look.x, look.y, look.z + z);
            if !self.go(e) { continue; }
            self.look_at(e, |g| g.ppos(brk));
            if self.g.usable().is_some_and(|u| u.0 == brk) { self.tap(13); break; }
        }
        let off = !self.g.parts[brk].on;
        self.why.push(format!("second breaker off at {:.0} s: {off}, suit {:.0}", self.secs, self.g.suit));
        if off { self.rest(DRAIN * 0.5 + 1.0); }
        off
    }
    /// The other way: cut clamps on the pump room until it is empty, take a side plate off and reach in.
    fn through_the_wall(&mut self, back: bool) {
        let g = &self.g;
        let sheets: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].rooms[0] >= 2 && g.parts[i].rooms[0] != NOROOM && g.parts[i].style == Style::Skin).collect();
        // the pump room's left side, or the plate of the second drum that slopes up towards the front
        let side = *sheets.iter().filter(|&&i| if back { g.parts[i].name == "Drum plate" && g.parts[i].pos.y > 1.0 && g.parts[i].pos.z < g.rooms[3].mid().z - 1.0 } else { g.parts[i].rooms[0] == 2 }).min_by(|&&a, &&b| g.parts[a].pos.x.total_cmp(&g.parts[b].pos.x)).unwrap();
        let of = |g: &Game, i: usize| (0..g.joints.len()).filter(|&k| g.joints[k].alive && g.joints[k].seal && (g.joints[k].a == i || g.joints[k].b == i)).collect::<Vec<_>>();
        let mut list: Vec<usize> = sheets.iter().filter_map(|&i| of(g, i).first().copied()).collect();
        let from = g.eye;
        list.sort_by(|&a, &b| (g.jpos(a) - from).len().total_cmp(&(g.jpos(b) - from).len()));
        for k in list { if self.g.rooms[2].p > 0.4 { self.shoot(k); } }
        for _ in 0..200 { if self.g.rooms[2].p < 0.24 { break; } self.rest(0.2); }
        for k in of(&self.g, side) { for _ in 0..3 { if self.shoot(k) { break; } } }
        self.rest(1.0);
    }
    fn shoot(&mut self, k: usize) -> bool {
        let t = self.g.jpos(k);
        let e = self.g.eye;
        let here = self.g.cast(e, (t - e).norm(), LASER_RANGE - 1.0, false).hit == Hit::Joint(k);
        let Some(to) = (if here { Some(e) } else { self.stand(t, |_, a| a.hit == Hit::Joint(k), 2.0, 9.0) }) else { return false };
        if !here && !self.go(to) { return false; }
        self.look_at(to, |g| g.jpos(k));
        for _ in 0..60 { if !self.g.joints[k].alive { break; } self.hold(to); self.turn(t); self.g.key(7, true); self.step(); self.g.key(7, false); }
        !self.g.joints[k].alive
    }
    fn make_safe(&mut self) {
        if self.g.which == 5 { self.cross_the_drum(Way::Kept); }
        for (r, wait) in [(Role::FuelValve, 0.2), (Role::Purge, 4.0), (Role::Breaker, DRAIN + 1.0), (Role::Feed, 0.2), (Role::AirValve, 0.2), (Role::Coolant, 13.0)] {
            for i in self.all(r) { if self.g.parts[i].name == "Heater breaker" { continue; } let mut ok = r == Role::Breaker && !self.g.parts[i].on; for _ in 0..4 { if ok || self.switch(i) { ok = true; break; } } if !ok { self.why.push(format!("could not reach {}", self.g.parts[i].name)); } self.rest(wait); if self.over() { return; } }
        }
        for _ in 0..40 { if self.g.rooms.iter().all(|r| r.p < 0.03) { break; } self.rest(0.5); }
        if let Some(i) = self.all(Role::Breaker).into_iter().find(|&i| self.g.parts[i].name == "Heater breaker") { self.open_the_back(i); }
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
        let mut list: Vec<(f32, usize)> = (0..self.g.joints.len()).filter(|&k| self.g.joints[k].alive).map(|k| ((self.g.jpos(k) - e).len() + 40.0 * *self.skip.get(&k).unwrap_or(&0) as f32 + if ember(&self.g, k) { 500.0 } else if pump(&self.g, k) || holds(&self.g, k) { 900.0 } else { 0.0 }, k)).collect();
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
    assert!(sc[0] >= 475 && sc[1] >= 200 && g.save.ext.score[s] as u32 >= OPENS.get(s).copied().unwrap_or(0), "a good, quick shift scores well: {sc:?}");
}
#[test] fn plays_the_mudlark() { finish(0) }
#[test] fn plays_the_paper_heron() { finish(1) }
#[test] fn plays_the_tin_orchard() { finish(2) }
#[test] fn plays_the_quiet_thunder() { finish(3) }
#[test] fn plays_the_winter_assembly() { finish(4) }
#[test] fn plays_the_ordinary_rain() { finish(5) }

/// The five ways to Ordinary Rain's breaker, timed. Going through the drum with its air left in must be the quickest and must not hurt.
#[test] fn the_right_way_to_the_breaker_is_the_quick_one() {
    let lv: u8 = std::env::var("LEVEL").ok().and_then(|s| s.parse().ok()).unwrap_or(4);
    let pace: f32 = std::env::var("PACE").ok().and_then(|s| s.parse().ok()).unwrap_or(6.6);
    let time = |way: Way, seed: u32| {
        let mut b = Bot::new(5);
        b.g.save.up = [lv; 6];
        b.rng = Rng(seed);
        b.pace = pace;
        if way == Way::Wall || way == Way::Back { b.through_the_wall(way == Way::Back); } else { b.cross_the_drum(way); }
        let i = b.all(Role::Breaker)[0];
        let mut ok = false;
        for _ in 0..4 { if b.switch(i) { ok = true; break; } }
        println!("  {way:?}: breaker {} after {:.0} s, suit {:.0}, safety {}, {:?}", if ok { "off" } else { "NOT REACHED" }, b.secs, b.g.suit, b.g.safety(), b.why.first());
        (ok, b.secs, b.g.suit, b.g.safety())
    };
    let r: Vec<_> = [Way::Kept, Way::Emptied, Way::Open, Way::Wall, Way::Back].into_iter().map(|w| std::thread::scope(|sc| { let time = &time; let h: Vec<_> = [3u32, 21, 99].into_iter().map(|s| sc.spawn(move || time(w, s))).collect(); h.into_iter().map(|h| h.join().unwrap()).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap() })).collect();
    assert!(r[0].0 && r[0].2 > 99.0 && r[0].3 == 100, "the proper way hurts: {:?}", r[0]);
    // every other way must cost twice the time or safety points, and leaving the door open must hurt
    assert!(r[1..].iter().all(|x| !x.0 || x.1 > r[0].1 * 2.0 || x.3 < 100), "a shortcut is nearly as good as the proper way: {r:?}");
    assert!(r[2].1 > r[0].1 * 1.5 && r[2].2 < 95.0, "leaving the cab door open is harmless: {:?}", r[2]);
}
