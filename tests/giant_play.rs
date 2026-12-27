//! A scripted player on the first giant, flying, looking, clicking and pressing keys as a person would.
//! It crosses the whole ship by its doors, takes two sections down to the frames, goes home between shifts and comes back.
//! Like the player in play.rs it reads the ship to decide what to do, but only ever calls `key`, `look`, `step` and what the menu calls.
use ship_wrecker::{math::*, ships::*, sim::*};
use std::collections::{BinaryHeap, HashMap, HashSet};

const CELL: f32 = 0.5;
type Cell = (i32, i32, i32);
fn cell(p: V3) -> Cell { ((p.x / CELL).round() as i32, (p.y / CELL).round() as i32, (p.z / CELL).round() as i32) }
fn spot(c: Cell) -> V3 { v(c.0 as f32 * CELL, c.1 as f32 * CELL, c.2 as f32 * CELL) }

struct Bot { g: Game, secs: f32, skip: HashMap<usize, u32>, rng: Rng, said: Vec<String>, doors: usize }
impl Bot {
    fn new(front: u8, kept: String) -> Bot {
        let mut g = Game::new();
        g.giant = true;
        g.kept = kept;
        g.save.ext.open = (1 << SHIPS.len()) - 1;
        g.save.up = [3; 6];
        g.start(4);
        g.set_front(front);
        Bot { g, secs: 0.0, skip: HashMap::new(), rng: Rng(7), said: vec![], doors: 0 }
    }
    fn over(&self) -> bool { self.g.phase != Phase::Play }
    fn step(&mut self) { self.g.step(); self.secs += DT; self.g.ev.clear(); for (m, k) in std::mem::take(&mut self.g.msgs) { if k == 2 && self.said.len() < 60 { self.said.push(format!("{:.0}s {m}", self.secs)); } } }
    fn tap(&mut self, k: u32) { self.g.key(k, true); self.step(); self.g.key(k, false); }
    fn turn(&mut self, p: V3) -> bool {
        let g = &mut self.g;
        let d = (p - g.eye).norm();
        let l = v(d.dot(g.right()), d.dot(g.up()), d.dot(g.fwd()));
        let (x, y) = (l.x.atan2(l.z), -(l.y.atan2((l.x * l.x + l.z * l.z).sqrt())));
        g.look(x.clamp(-0.12, 0.12), y.clamp(-0.12, 0.12));
        x.abs() < 0.01 && y.abs() < 0.01
    }
    fn drive(&mut self, want: V3) {
        let g = &mut self.g;
        let y = &g.bays[g.pull.bay];
        let want = if g.pull.warn > 0.0 && y.gap(g.eye) < 10.5 { y.dir * 5.0 } else { want };
        let e = want - g.vel;
        let k = 0.35;
        let (f, r, u) = (e.dot(g.fwd()), e.dot(g.right()), e.dot(g.up()));
        for (key, on) in [(0, f > k), (1, f < -k), (3, r > k), (2, r < -k), (4, u > k), (5, u < -k)] { g.key(key, on); }
        g.key(6, want.len() < 0.5 && g.vel.len() > 0.15);
    }
    fn hold(&mut self, at: V3) { let d = at - self.g.eye; self.drive(d.limit(1.5) * 1.2); }
    fn rest(&mut self, secs: f32) { let e = self.g.eye; for _ in 0..(secs * 60.0) as i32 { self.hold(e); self.step(); if self.over() { return; } } }
    /// How far a point is from anything that stays put. Doors that open count as open.
    fn room(&self, p: V3, doors: bool) -> f32 {
        let g = &self.g;
        let mut m = 2.0f32;
        for i in g.near(p, 2.0) {
            let q = &g.parts[i];
            let b = &g.bodies[q.body];
            if !q.alive || !b.fixed || !doors && q.role == Role::Door && !q.on { continue; }
            m = m.min(q.sdf(b.rot.inv(p - b.pos)).0);
        }
        m
    }
    fn free(&self, p: V3) -> f32 {
        let g = &self.g;
        for (c, h) in &g.yard { let d = p - *c; if d.x.abs() < h.x + 0.7 && d.y.abs() < h.y + 0.7 && d.z.abs() < h.z + 0.7 { return -1.0; } }
        for b in &g.bays { if b.gap(p) < 8.0 || b.solid(p).0 < 0.7 { return -1.0; } }
        self.room(p, false)
    }
    fn path(&self, to: V3) -> Option<Vec<V3>> {
        let mut seen: HashMap<Cell, f32> = HashMap::new();
        let (a, z) = (cell(self.g.eye), cell(to));
        let est = |c: Cell| (spot(c) - spot(z)).len();
        let mut heap = BinaryHeap::from([(std::cmp::Reverse(0i64), a)]);
        let mut cost: HashMap<Cell, (f32, Cell)> = HashMap::from([(a, (0.0, a))]);
        let mut done = HashSet::new();
        while let Some((_, c)) = heap.pop() {
            if !done.insert(c) { continue; }
            if done.len() > 250_000 { return None; }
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
                let room = *seen.entry(n).or_insert_with(|| self.free(spot(n)));
                if room < 0.47 && n != z && (spot(n) - self.g.eye).len() > 0.9 { continue; }
                let step = (spot(n) - spot(c)).len() * if room < 0.8 { 1.6 } else { 1.0 };
                if cost.get(&n).is_none_or(|o| base + step < o.0 - 1e-4) { cost.insert(n, (base + step, c)); heap.push((std::cmp::Reverse(((base + step + est(n) * 1.3) * 1000.0) as i64), n)); }
            } } }
        }
        None
    }
    fn sight(&self, a: V3, b: V3) -> bool { let d = b - a; let n = (d.len() / 0.25).ceil() as i32; (1..n).all(|k| self.room(a + d * (k as f32 / n as f32), true) > 0.5) }
    /// Fly there by the doors, opening those that are shut.
    fn go(&mut self, to: V3) -> bool {
        let Some(mut way) = self.path(to) else { return false };
        let (mut stuck, mut mark) = (0, (self.secs, self.g.eye));
        let limit = self.secs + 20.0 + way.len() as f32;
        while !way.is_empty() && !self.over() {
            if self.secs > limit || stuck > 8 { return false; }
            if self.secs - mark.0 > 1.5 {
                // something loose is in the way: shove it clear
                if (self.g.eye - mark.1).len() < 0.4 { let p = way[0]; for _ in 0..60 { self.drive(ZERO); let on = self.turn(p); self.step(); if on { break; } } for _ in 0..3 { self.tap(12); self.rest(0.5); } stuck += 1; }
                mark = (self.secs, self.g.eye);
            }
            while way.len() > 1 && self.sight(self.g.eye, way[1]) { way.remove(0); }
            let d = way[0] - self.g.eye;
            if d.len() < if way.len() == 1 { 0.25 } else { 0.45 } { way.remove(0); continue; }
            let ahead = self.g.cast(self.g.eye, d.norm(), d.len().min(3.0), false);
            if let Some(i) = ahead.part { if self.g.parts[i].role == Role::Door && !self.g.parts[i].on && !self.g.loose(i) {
                for _ in 0..90 { self.drive(ZERO); let on = self.turn(ahead.p); self.step(); if on { break; } }
                if self.g.usable().is_some_and(|u| u.0 == i) { self.tap(13); self.doors += 1; }
                self.rest(1.0);
                stuck += 1;
                continue;
            } }
            let top = if way.len() == 1 || self.room(self.g.eye, true) < 1.0 { (d.len() * 9.0).sqrt().min(3.2) } else { (d.len() * 9.0).sqrt().min(6.0) };
            self.drive(d.norm() * top);
            let p = self.g.eye + d;
            if d.len() > 1.0 { self.turn(p); }
            self.step();
        }
        for _ in 0..30 { self.hold(to); self.step(); }
        !self.over()
    }
    fn stand(&mut self, t: V3, want: impl Fn(&Game, &Aim) -> bool, near: f32, far: f32) -> Option<V3> {
        let from = self.g.eye;
        let mut found: Vec<V3> = vec![];
        for _ in 0..500 {
            let d = self.rng.dir();
            let e = t + d * self.rng.r(near, far);
            if want(&self.g, &self.g.cast(e, -d, 20.0, false)) && self.room(e, true) > 0.6 && !self.g.bays.iter().any(|b| b.gap(e) < 12.0) { found.push(e); if found.len() > 7 { break; } }
        }
        found.sort_by(|a, b| (*a - from).len().total_cmp(&(*b - from).len()));
        found.into_iter().take(2).find(|e| self.path(*e).is_some())
    }
    fn look_at(&mut self, stay: V3, t: impl Fn(&Game) -> V3) { for _ in 0..80 { let p = t(&self.g); self.hold(stay); let on = self.turn(p); self.step(); if on || self.over() { break; } } }
    fn switch(&mut self, i: usize) -> bool {
        let t = |g: &Game| g.world(i, g.parts[i].prims[0].pos);
        let c = t(&self.g);
        let Some(e) = self.stand(c, |_, a| a.hit == Hit::Part(i), 1.2, 4.5) else { return false };
        if !self.go(e) { return false; }
        self.look_at(e, t);
        if self.g.usable().is_some_and(|u| u.0 == i) { self.tap(13); return true; }
        false
    }
    /// Shut off and drain everything that could hurt: valves, purge, power, air, feed, coolant.
    fn make_safe(&mut self) {
        for (r, wait) in [(Role::FuelValve, 0.3), (Role::Purge, 4.0), (Role::Breaker, ship_wrecker::systems::DRAIN + 1.0), (Role::Feed, 0.3), (Role::AirValve, 0.3), (Role::Coolant, 13.0)] {
            for i in self.g.of(r).to_vec() {
                if !self.g.parts[i].alive || r == Role::FuelValve && !self.g.parts[i].on { continue; }
                if !(0..4).any(|_| self.switch(i)) { self.said.push(format!("could not work {} at {:?}", self.g.parts[i].name, self.g.ppos(i))); }
                self.rest(wait);
            }
        }
        for _ in 0..80 { if self.g.rooms.iter().all(|r| r.p < 0.03) { break; } self.rest(0.5); }
    }
    fn left(&self, s: u16) -> usize { self.g.parts.iter().filter(|p| p.alive && p.sec == s && self.g.bodies[p.body].fixed).count() }
    /// Shoot the seam that is quickest to reach among those that hold this section together.
    fn cut(&mut self, s: u16) -> bool {
        let e = self.g.eye;
        let mut list: Vec<(f32, usize)> = (0..self.g.joints.len()).filter(|&k| { let j = &self.g.joints[k]; j.alive && (self.g.parts[j.a].sec == s || self.g.parts[j.b].sec == s) && self.g.parts[j.a].role != Role::Ember && self.g.parts[j.b].role != Role::Ember })
            .map(|k| ((self.g.jpos(k) - e).len() + 40.0 * *self.skip.get(&k).unwrap_or(&0) as f32, k)).collect();
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, k) in list.into_iter().take(6) {
            let t = self.g.jpos(k);
            let here = self.g.cast(e, (t - e).norm(), LASER_RANGE - 1.0, false).hit == Hit::Joint(k);
            let to = if here { Some(e) } else { self.stand(t, |_, a| a.hit == Hit::Joint(k), 1.4, 7.0) };
            let ok = match to { Some(p) => here || self.go(p), None => false };
            if !ok { *self.skip.entry(k).or_default() += 1; continue; }
            let to = to.unwrap();
            self.look_at(to, |g| g.jpos(k));
            for _ in 0..150 { if !self.g.joints[k].alive || self.over() { break; } let t = self.g.jpos(k); self.hold(to); self.turn(t); if self.g.marked.contains(&k) { self.g.key(7, true); } self.step(); self.g.key(7, false); }
            if !self.g.joints[k].alive { return true; }
            *self.skip.entry(k).or_default() += 1;
        }
        false
    }
    /// Tether the nearest loose pieces to their bays.
    fn send(&mut self) -> bool {
        if self.g.tethers.len() >= self.g.tether_max() { return false; }
        let g = &self.g;
        let mut seen = HashSet::new();
        let mut list: Vec<(f32, usize)> = (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.loose(i) && (g.ppos(i) - g.eye).len() < 45.0 && g.bodies[g.parts[i].body].sent.is_none() && !g.intake.iter().any(|n| n.body == g.parts[i].body) && !g.tethers.iter().any(|t| matches!(t.a, End::Part(k, _) if g.parts[k].body == g.parts[i].body))).map(|i| ((g.ppos(i) - g.eye).len(), i)).collect();
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        list.retain(|&(_, i)| seen.insert(g.parts[i].body));
        list.into_iter().take(3).any(|(d, i)| self.tie(d, i))
    }
    fn tie(&mut self, d: f32, i: usize) -> bool {
        let same = |g: &Game, a: &Aim| matches!(a.hit, Hit::Part(k) if g.parts[k].body == g.parts[i].body);
        let c = self.g.world(i, self.g.parts[i].prims[0].pos);
        let bay = self.g.parts[i].bay as usize;
        let open = |g: &Game, e: V3| [ZERO, v(0.0, 2.5, 0.0), v(0.0, -2.5, 0.0), v(0.0, 0.0, 2.5)].into_iter().map(|o| g.bays[bay].pos + o).find(|p| g.cast(e, (*p - e).norm(), 130.0, true).hit == Hit::Bay(bay));
        if !(d < 18.0 && same(&self.g, &self.g.cast(self.g.eye, (c - self.g.eye).norm(), 22.0, false))) {
            let Some(e) = self.stand(c, same, 2.0, 13.0) else { return false };
            if !self.go(e) { return false; }
        }
        let stay = self.g.eye;
        self.look_at(stay, |g| g.world(i, g.parts[i].prims[0].pos));
        if !same(&self.g, &self.g.cast(self.g.eye, self.g.fwd(), 23.0, false)) { return false; }
        self.tap(10);
        if self.g.pending.is_none() { return false; }
        let mut aim = open(&self.g, self.g.eye);
        for _ in 0..8 {
            if aim.is_some() || self.over() { break; }
            // out to where the bay can be seen from, over the roof or past the side
            let b = self.g.bays[bay].pos;
            let to = v(b.x.signum() * self.rng.r(16.0, 24.0), self.rng.r(-4.0, 16.0), self.g.eye.z + self.rng.r(-8.0, 8.0));
            self.go(to);
            aim = open(&self.g, self.g.eye);
        }
        let Some(p) = aim else { self.tap(11); return false };
        let stay = self.g.eye;
        self.look_at(stay, |_| p);
        let n = self.g.tethers.len();
        self.g.key(10, true);
        let ok = self.g.tethers.len() > n;
        if !ok && self.said.len() < 60 { self.said.push(format!("no tether on {} from {:?} to {:?}: aim {:?} {:?}", self.g.parts[i].name, self.g.eye, p, self.g.aim.hit, self.g.msgs)); }
        self.step(); self.g.key(10, false);
        if !ok { self.tap(11); }
        ok
    }
    /// Work on one section until this share of it is gone, or the shift has lasted this long.
    fn strip(&mut self, s: u16, share: f32, secs: f32) {
        let (all, end) = (self.g.parts.iter().filter(|p| p.sec == s).count(), self.secs + secs);
        let mut idle = 0;
        while !self.over() && self.secs < end && idle < 25 && self.left(s) as f32 > all as f32 * (1.0 - share) {
            if self.send() || self.cut(s) { idle = 0; continue; }
            idle += 1;
            self.rest(1.0);
            if idle % 8 == 7 { self.tap(11); }
        }
    }
}

/// From the yard to the bow and through every story room to the stern and out by the boat hall, by doors and passages alone, with nothing cut.
#[test] fn the_ship_can_be_crossed() {
    let mut b = Bot::new(3, String::new());
    let whole = b.g.joints.iter().filter(|j| j.alive).count();
    let mut t = 0.0;
    for (name, p) in [("helm", v(0.0, 4.6, -105.0)), ("star globe", v(2.5, 4.6, -97.0)), ("school", v(-8.0, 1.6, -81.0)), ("children", v(-3.5, 4.6, -84.0)), ("young", v(3.5, 4.6, -75.0)), ("cabin", v(-4.0, 4.6, -63.0)), ("long table", v(3.0, 1.8, -30.0)), ("galley", v(-6.6, 4.6, -31.0)), ("grain store", v(-2.5, -1.4, -27.0)), ("ember", v(0.0, 1.0, -20.0)), ("waist", v(0.0, 1.5, 12.0)), ("boat hall", v(0.0, 0.0, 45.0)), ("coats", v(-4.0, 7.5, 87.0)), ("out", v(30.0, 0.0, 45.0))] {
        // the nearest spot in the room that a person fits in
        let mut near: Vec<V3> = (-3..=3).flat_map(|x| (-1..=1).flat_map(move |y| (-3..=3).map(move |z| p + v(x as f32, y as f32, z as f32) * 0.5))).filter(|&q| b.free(spot(cell(q))) > 0.55).map(|q| spot(cell(q))).collect();
        near.sort_by(|x, y| (*x - p).len().total_cmp(&(*y - p).len()));
        let p = *near.first().unwrap_or_else(|| panic!("no room to float in the {name}"));
        assert!(b.go(p), "no way to the {name} from {:?}: {:?}", b.g.eye, b.said);
        assert!((b.g.eye - p).len() < 1.0, "stopped short of the {name}");
        println!("{name}: {:.0} s, {} doors", b.secs - t, b.doors);
        t = b.secs;
    }
    assert_eq!(b.g.joints.iter().filter(|j| j.alive).count(), whole, "something came apart on the way");
    println!("crossed in {:.0} s, suit {:.0}", b.secs, b.g.suit);
    assert!(b.g.suit > 90.0, "flying through it hurts: {:?}", b.said);
}

/// Two sections taken down over three shifts. Each shift ends by going home, and the wreck is as it was left.
#[test] fn two_sections_come_down_over_three_shifts() {
    let (mut kept, mut money) = (String::new(), 0.0);
    let jobs = [(4u8, 0.45, 1500.0), (4, 0.8, 1500.0), (7, 0.8, 2400.0)];
    for (n, (front, share, secs)) in jobs.into_iter().enumerate() {
        let mut b = Bot::new(front, std::mem::take(&mut kept));
        assert!((b.g.paid - money).abs() < 1.0, "shift {n} began with {} paid, not {money}", b.g.paid);
        assert!(b.g.msgs.iter().all(|m| !m.0.contains("could not be read")), "{:?}", b.g.msgs);
        let s = front as u16;
        let (all, was) = (b.g.parts.iter().filter(|p| p.sec == s).count(), b.left(s));
        if n == 0 { b.make_safe(); println!("safe after {:.0} s: {:?}", b.secs, b.said); }
        b.strip(s, share, secs);
        println!("shift {}: {} from {was} to {} of {all} parts in {:.0} s, {}% of the ship, {:.0} of a goal of {:.0}, lost {:.0}, suit {:.0}, {:?} {:?}", n + 1, b.g.sections[front as usize].name, b.left(s), b.secs, b.g.pct(), b.g.shift_paid(), b.g.wreck.goal, b.g.lost, b.g.suit, b.g.phase, b.said);
        assert!(b.left(s) as f32 <= all as f32 * (1.0 - share) + 1.0, "section {front} still has {} parts", b.left(s));
        money = b.g.paid;
        b.g.finish("");
        kept = std::mem::take(&mut b.g.kept);
        assert!(!kept.is_empty(), "the wreck was not kept");
    }
}
