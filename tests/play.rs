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

struct Bot { g: Game, secs: f32, skip: HashMap<usize, u32>, rng: Rng, why: Vec<String>, care: Care, legs: Vec<u32> }
/// How the player treats acid: by the book, blowing the pipes but opening dead legs without looking, cutting everything wet,
/// sending wet pipes off whole, leaving every dead leg until the end, or never opening one.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Care { Book, NoLook, Wet, Whole, Last, Never }
impl Bot {
    fn new(s: usize) -> Bot { let mut g = Game::new(); g.save.ext.open = (1 << N) - 1; g.save.up = [s.min(4) as u8; 6]; g.start(s); Bot { g, secs: 0.0, skip: HashMap::new(), rng: Rng(std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(99)), why: vec![], care: Care::Book, legs: vec![] } }
    fn over(&self) -> bool { self.g.phase != Phase::Play }
    fn step(&mut self) { self.g.step(); self.secs += DT; self.g.ev.clear(); if self.g.which == 5 { for _ in self.legs.len()..14usize.saturating_sub(self.g.dead_legs()) { self.legs.push(self.secs as u32); } } for (m, k) in std::mem::take(&mut self.g.msgs) { if k == 2 { self.why.push(format!("{:.0}s {m}", self.secs)); } } }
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
            if g.acid.beads.iter().any(|b| b.on.is_none() && b.v == ZERO && (b.p - p).len() < 0.95) { return -1.0; }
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
    /// Out of the way of every slot that still has acid behind it.
    fn dry(&self, e: V3) -> bool { matches!(self.care, Care::NoLook | Care::Wet) || self.g.acid_near(e) > 1.0 }
    /// Somewhere to float with a clear view of a point.
    fn stand(&mut self, t: V3, want: impl Fn(&Game, &Aim) -> bool, near: f32, far: f32) -> Option<V3> {
        let from = self.g.eye;
        let mut found: Vec<V3> = vec![];
        for _ in 0..500 {
            let d = self.rng.dir();
            let e = t + d * self.rng.r(near, far);
            let a = self.g.cast(e, -d, 20.0, false);
            if want(&self.g, &a) && sdf_fixed(&self.g, e) > 0.6 && self.dry(e) && !self.g.bays.iter().any(|b| (e - b.pos).len() < 9.0) { found.push(e); if found.len() > 7 { break; } }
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
        for (r, wait) in [(Role::Lever, 7.0), (Role::FuelValve, 0.2), (Role::Purge, 4.0), (Role::Breaker, DRAIN + 1.0), (Role::Feed, 0.2), (Role::AirValve, 0.2), (Role::Coolant, 13.0)] {
            if r == Role::Lever && matches!(self.care, Care::Wet | Care::Whole) { continue; }
            for i in self.all(r) { let mut ok = false; for _ in 0..4 { if self.switch(i) { ok = true; break; } } if !ok { self.why.push(format!("could not reach {} {}", self.g.parts[i].name, self.g.parts[i].label)); } self.rest(wait); if self.over() { return; } }
        }
        for _ in 0..40 { if self.g.rooms.iter().all(|r| r.p < 0.03) { break; } self.rest(0.5); }
    }
    /// Tether every loose piece in reach, nearest first.
    fn send(&mut self) -> bool {
        if self.g.tethers.len() >= self.g.tether_max() { return false; }
        let used = |g: &Game, b: usize| g.tethers.iter().any(|t| matches!(t.a, End::Part(k, _) if g.parts[k].body == b)) || g.intake.iter().any(|n| n.body == b);
        let mut list: Vec<(f32, usize)> = (0..self.g.parts.len()).filter(|&i| { let g = &self.g; g.parts[i].alive && g.loose(i) && !used(g, g.parts[i].body) && !(0..g.parts.len()).any(|q| g.parts[q].alive && g.parts[q].body == g.parts[i].body && g.wet(q) && self.care != Care::Whole) && !g.parts.iter().any(|q| q.alive && q.body == g.parts[i].body && q.bay != g.parts[i].bay) })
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
        // a dead leg waits while its slot points at something worth more than sheet
        let leg = |g: &Game, k: usize| [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Trap && g.wet(i)) && g.lands_all(k).into_iter().any(|i| g.spoils(i) || g.parts[i].load);
        // what the spouts point at goes first, soonest seal first
        let faced: Vec<(usize, f32)> = if self.g.which >= 5 { (0..self.g.joints.len()).filter(|&k| self.g.joints[k].alive).filter_map(|k| self.g.seal(k).map(|t| (k, t))).flat_map(|(k, t)| self.g.lands_all(k).into_iter().map(move |i| (i, t))).filter(|x| self.g.spoils(x.0) || self.g.parts[x.0].load).collect() } else { vec![] };
        let now = |i: usize| faced.iter().filter(|x| x.0 == i).map(|x| if self.g.which == 6 { -(140.0 - x.1 * 0.13).max(30.0) } else if x.1 < 300.0 { x.1 * 0.3 - 140.0 } else { 0.0 }).fold(0.0, f32::min);
        let any = |g: &Game, k: usize| g.seal(k).is_some();
        let order = |g: &Game, k: usize| match self.care {
            _ if g.which < 5 => 0.0,
            Care::Book if leg(g, k) => 300.0,
            // clear of everything, so open it; the less time its seal has, the sooner
            Care::Book if any(g, k) => -30.0 + (g.seal(k).unwrap_or(300.0) - 300.0).min(0.0) * 0.4,
            Care::Book => now(g.joints[k].a).min(now(g.joints[k].b)),
            Care::Last | Care::Never if any(g, k) => 3000.0,
            _ => 0.0,
        };
        let care = self.care;
        let keep = |g: &Game, k: usize| g.joints[k].line == Line::Acid && match care { Care::Whole => true, Care::Never => any(g, k), _ => false };
        let mut list: Vec<(f32, usize)> = (0..self.g.joints.len()).filter(|&k| self.g.joints[k].alive && !keep(&self.g, k)).map(|k| ((self.g.jpos(k) - e).len() + 40.0 * *self.skip.get(&k).unwrap_or(&0) as f32 + if ember(&self.g, k) { 500.0 } else if pump(&self.g, k) || holds(&self.g, k) { 900.0 } else { order(&self.g, k) }, k)).collect();
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, k) in list.into_iter().take(6) {
            // cool it again right before letting it go
            if ember(&self.g, k) && self.g.soak < 15.0 { for i in self.all(Role::Coolant) { if self.switch(i) { self.rest(12.0); } } }
            let t = self.g.jpos(k);
            let here = self.g.cast(e, (t - e).norm(), LASER_RANGE - 1.0, false).hit == Hit::Joint(k) && self.dry(e);
            let to = if here { Some(e) } else { self.stand(t, |_, a| a.hit == Hit::Joint(k), 1.2, 6.0) };
            let Some(to) = to else { *self.skip.entry(k).or_default() += 1; continue };
            if !here && !self.go(to) { *self.skip.entry(k).or_default() += 1; continue; }
            self.look_at(to, |g| g.jpos(k));
            let mut steady = 0;
            for _ in 0..90 { if !self.g.joints[k].alive || self.over() { break; } let t = self.g.jpos(k); self.hold(to); steady = if self.turn(t) { steady + 1 } else { 0 }; let slipped = self.g.marked.iter().any(|&m| self.g.joints[m].alive && keep(&self.g, m)) || matches!(self.g.aim.hit, Hit::Part(i) if matches!(self.g.parts[i].role, Role::Vat | Role::Soda)) // round acid, look at what the blade will cross before firing
                || self.care == Care::Book && self.g.which >= 5 && steady < 5
                || self.care == Care::Book && !leg(&self.g, k) && self.g.marked.iter().any(|&m| self.g.joints[m].alive && leg(&self.g, m)); self.g.key(7, !slipped); self.step(); self.g.key(7, false); }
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
    println!("  score {sc:?} = {}, clock {:.0} s of a {:.0} s target, mishaps {slips:?}, dead legs emptied at {:?}", sc.iter().sum::<u32>(), g.clock, SHIPS[s].par, b.legs);
    assert!(g.pct() >= 95, "{} reached {}%", SHIPS[s].name, g.pct());
    assert!(sc[0] >= 475 && sc[1] >= 200 && g.save.ext.score[s] as u32 >= OPENS.get(s).copied().unwrap_or(0), "a good, quick shift scores well: {sc:?}");
}
#[test] fn plays_the_mudlark() { finish(0) }
#[test] fn plays_the_paper_heron() { finish(1) }
#[test] fn plays_the_tin_orchard() { finish(2) }
#[test] fn plays_the_quiet_thunder() { finish(3) }
#[test] fn plays_the_winter_assembly() { finish(4) }
#[test] fn plays_the_iron_laundry() { finish(5) }
/// The rule has to be worth learning: the same player scores clearly worse for not looking, and worse again for not blowing the pipes.
fn careless(care: Care) -> u32 {
    let mut b = Bot::new(5);
    b.care = care;
    b.play();
    if !b.over() { b.g.finish(""); }
    let sc = b.g.score();
    println!("{care:?}: {}% in {:.0} s, suit {:.0}, {:?} {sc:?} = {}, mishaps {:?}", b.g.pct(), b.secs, b.g.suit, b.g.phase, sc.iter().sum::<u32>(), b.g.slips.iter().map(|x| (x.name, x.count)).collect::<Vec<_>>());
    sc.iter().sum()
}
// careful shifts score 801 to 968 over eight seeds; every one of these scored 639 to 737 over three
#[test] fn opening_dead_legs_without_looking_costs() { let s = careless(Care::NoLook); assert!(s < 760, "{s}"); }
#[test] fn leaving_the_dead_legs_until_last_costs() { let s = careless(Care::Last); assert!(s < 760, "{s}"); }
#[test] fn never_opening_a_dead_leg_costs() { let s = careless(Care::Never); assert!(s < 760, "{s}"); }
#[test] fn cutting_the_iron_laundry_wet_costs_more() { let s = careless(Care::Wet); assert!(s < 700, "{s}"); }
#[test] fn plays_the_cloud_ladle() { finish(6) }
/// The same on the Cloud Ladle, as the mean of four players each: by the book has to beat every short cut by 70 or more.
fn ladle(care: Care) -> (u32, Vec<(&'static str, u32)>) {
    let one = |seed: u32| {
        let mut b = Bot::new(6);
        (b.care, b.rng) = (care, Rng(seed));
        b.play();
        if !b.over() { b.g.finish(""); }
        let (g, sc) = (&b.g, b.g.score());
        println!("LADLE {care:?} {seed}: {}% in {:.0} s, suit {:.0}, lost {:.0}, {sc:?} = {}, mishaps {:?}, left {}", g.pct(), b.secs, g.suit, g.lost, sc.iter().sum::<u32>(), g.slips.iter().map(|x| (x.name, x.count)).collect::<Vec<_>>(), g.parts.iter().filter(|p| p.alive).count());
        (sc.iter().sum::<u32>(), g.slips.iter().map(|x| (x.name, x.cost * x.count)).collect::<Vec<_>>())
    };
    let all = std::thread::scope(|t| [1, 2, 3, 5].map(|s| t.spawn(move || one(s))).map(|h| h.join().unwrap()));
    (all.iter().map(|x| x.0).sum::<u32>() / 4, all.into_iter().flat_map(|x| x.1).collect())
}
#[test] fn ladle_by_the_book_pays() { let (s, _) = ladle(Care::Book); println!("MEAN book {s}"); assert!(s >= 900, "{s}"); }
/// Each short cut has to cost about as much as it does today, and be fined for the thing it is named after.
fn short_cut(care: Care, most: u32, fined: &str) { let (s, slips) = ladle(care); let n: u32 = slips.iter().filter(|x| x.0 == fined).map(|x| x.1).sum(); println!("MEAN {care:?} {s}, fines {n}"); assert!(s < most && n >= 50, "{care:?}: mean {s}, {n} points in fines for {fined:?}"); }
#[test] fn ladle_never_opening_legs_costs() { short_cut(Care::Never, 740, "A dead leg let go by itself") }
#[test] fn ladle_leaving_legs_last_costs() { short_cut(Care::Last, 740, "A dead leg let go by itself") }
#[test] fn ladle_not_looking_costs() { short_cut(Care::NoLook, 720, "Let acid onto a good part") }
#[test] fn ladle_sent_off_wet_costs() { short_cut(Care::Whole, 690, "Sent acid to a bay") }
#[test] fn ladle_cut_wet_costs() { short_cut(Care::Wet, 690, "Cut a full acid pipe") }
