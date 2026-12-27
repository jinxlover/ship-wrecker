//! Packs squeezed together by rope. Every tight rope is balanced by the ones across from it, so each cut moves the lean.
//! The rule is worked out from the loads alone: nothing here is random.
use crate::math::*;
use crate::shape::*;
use crate::ships::*;
use crate::sim::*;

/// One rope or rod under load. It counts for as long as every seam and part along it is whole and on the ship.
#[derive(Clone, Debug)]
pub struct Tie {
    /// Tonnes, and the side of the pack it pulls: degrees clockwise from the pack's own top.
    pub load: f32, pub ang: f32,
    pub parts: Vec<usize>, pub seams: Vec<usize>,
    /// Where it runs. Two points are a straight rod, three a rope led over the middle one.
    pub path: Vec<V3>, pub on: bool,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pack { Tight, Off, Open }
/// A rope that has just parted, on its way to rest: its straight line in the part's own frame and which ends still hold.
#[derive(Clone, Copy)]
pub struct Whip { pub part: usize, a: V3, b: V3, fa: bool, fb: bool, rad: f32, out: V3, t: f32 }
/// Eight loads for the load board's needles, four to a number.
pub fn board(t: &[Tie]) -> [f32; 4] { let f = |k: usize| t.iter().skip(k).take(4).enumerate().fold(0.0, |s, (i, t)| s + if t.on { t.load } else { 0.0 } * 16f32.powi(i as i32)); [f(0), f(4), 0.0, 0.0] }
/// Lengths a slack rope is made of.
const CURL: usize = 12;
#[derive(Clone, Debug)]
pub struct Rig {
    pub name: &'static str, pub ties: Vec<Tie>,
    /// Members in the path of the load: freeing one lets the pack go. `stones` are the ones that jump out and crack.
    pub held: Vec<usize>, pub stones: Vec<usize>,
    /// Seams that hold a member in the load path, member by member. Part every one of a group and that member is out.
    pub posts: Vec<Vec<usize>>,
    /// Pipes run through the pack.
    pub lines: Vec<usize>,
    /// Members that tilt with the lean, about `pivot`. A guy can be hooked to any of these or to a stone.
    pub tilt: Vec<usize>, pub pivot: V3, pub arm: V3,
    /// Everything else that is carried along when it leans, and how far it goes at the limit, in radians.
    pub sway: Vec<usize>, pub bend: f32,
    /// The pack's own right and top, seen from the end you work at.
    pub u: V3, pub v: V3,
    /// Tonnes of lean the clamp frame holds by itself, and the share it gains from each tonne still squeezing.
    pub frame: f32, pub share: f32,
    pub cost: u32, pub slip: &'static str, pub state: Pack, pub shown: [f32; 2],
}
impl Rig {
    pub fn pull(t: &Tie) -> [f32; 2] { let a = t.ang.to_radians(); [t.load * a.sin(), t.load * a.cos()] }
    /// The lean and the limit with only some of the ropes on.
    pub fn sum(&self, on: impl Fn(usize) -> bool) -> ([f32; 2], f32) {
        let (mut m, mut f) = ([0.0; 2], 0.0);
        for (i, t) in self.ties.iter().enumerate() { if on(i) { let p = Self::pull(t); m[0] += p[0]; m[1] += p[1]; f += t.load; } }
        (m, if f > 0.0 { self.frame + self.share * f } else { 0.0 })
    }
    /// A guy takes up lean away from its far end, as much as is needed and no more than it can hold.
    pub fn guyed(m: [f32; 2], guy: Option<[f32; 2]>) -> [f32; 2] {
        let Some(g) = guy else { return m };
        let h = (g[0] * g[0] + g[1] * g[1]).sqrt();
        if h < 0.01 { return m; }
        let d = [g[0] / h, g[1] / h];
        let t = (-(m[0] * d[0] + m[1] * d[1])).clamp(0.0, h);
        [m[0] + d[0] * t, m[1] + d[1] * t]
    }
    pub fn holds(m: [f32; 2], limit: f32) -> bool { (m[0] * m[0] + m[1] * m[1]).sqrt() <= limit + 1e-3 }
    pub fn owns(&self, i: usize) -> bool { self.held.contains(&i) || self.tilt.contains(&i) || self.stones.contains(&i) }
}
/// What the shot on the blade's line would do to a pack.
#[derive(Clone, Debug)]
pub struct Look {
    pub rig: usize, pub now: [f32; 2], pub limit: f32, pub next: [f32; 2], pub next_limit: f32,
    pub cuts: Vec<usize>, pub guy: Option<[f32; 2]>, pub bad: bool, pub frees: bool, pub stuck: bool, pub path: bool,
    /// A tether is hooked to the pack and `next` is how it would stand with the far end where the crosshair is.
    pub hook: bool,
}
/// A guy shorter than this holds nothing: it pulls along the pack instead of across it.
pub const GUY_MIN: f32 = 4.0;

fn seg(p: V3, a: V3, b: V3) -> f32 { let d = b - a; let t = ((p - a).dot(d) / d.dot(d).max(1e-6)).clamp(0.0, 1.0); (p - a - d * t).len() }
/// Distance from a point to the flat triangle a rope sweeps when it snaps straight.
fn tri(p: V3, a: V3, b: V3, c: V3) -> f32 {
    let n = (b - a).cross(c - a).norm();
    let inside = [(a, b), (b, c), (c, a)].iter().all(|(s, e)| (*e - *s).cross(p - *s).dot(n) >= 0.0);
    if inside { (p - a).dot(n).abs() } else { seg(p, a, b).min(seg(p, b, c)).min(seg(p, c, a)) }
}

impl Game {
    /// Tonnes a yard tether holds as a guy.
    pub fn guy_hold(&self) -> f32 { [5.0, 6.0, 7.0, 8.0, 9.0][self.save.up[2] as usize] }
    /// The pack a member belongs to while it is still under load.
    fn pack_of(&self, i: usize) -> Option<usize> { self.rigs.iter().position(|r| r.state == Pack::Tight && r.owns(i)) }
    /// A stone from a pack that let go is cracked, and no order takes it.
    pub fn cracked(&self, i: usize) -> bool { self.rigs.iter().any(|r| r.state == Pack::Open && r.stones.contains(&i)) }
    pub fn loaded(&self) -> bool { self.rigs.iter().any(|r| r.state == Pack::Tight) }
    /// What a line from this pack to that end would hold, whichever parts are still fast. It has to reach well clear of the pack.
    pub fn pull_to(&self, r: usize, a: End, b: End, fast: &dyn Fn(End) -> bool) -> Option<[f32; 2]> {
        let g = &self.rigs[r];
        let mine = |e: End| matches!(e, End::Part(i, _) if g.owns(i));
        if !mine(a) || mine(b) || !fast(b) { return None; }
        let d = self.end_pos(b) - self.end_pos(a);
        if d.len() < GUY_MIN { return None; }
        let (d, h) = (d.norm(), self.guy_hold());
        Some([d.dot(g.u) * h, d.dot(g.v) * h])
    }
    pub fn fast(&self, e: End) -> bool { match e { End::Bay(_) => true, End::Part(i, _) => self.parts[i].alive && !self.loose(i) } }
    /// One guy a pack: the last line hooked to it first and then to something else.
    fn guy(&self, r: usize) -> Option<[f32; 2]> { self.guy_if(r, &|e| self.fast(e)) }
    fn guy_if(&self, r: usize, fast: &dyn Fn(End) -> bool) -> Option<[f32; 2]> { self.tethers.iter().rev().find_map(|t| self.pull_to(r, t.a, t.b, fast)) }
    fn guys_of(&self, r: usize) -> impl Fn(&Tether) -> bool + '_ { move |t| matches!(t.a, End::Part(i, _) if self.rigs[r].owns(i)) }
    pub fn has_pack(&self, e: End) -> bool { matches!(e, End::Part(i, _) if self.pack_of(i).is_some()) }
    pub fn has_guy(&self, e: End) -> bool { matches!(e, End::Part(i, _) if self.pack_of(i).is_some_and(|r| self.tethers.iter().any(self.guys_of(r)))) }
    /// A line is about to go on between these ends. Says why not, or makes way for it: a pack has one guy, and a new one takes the old one's place.
    pub fn rig_guy(&mut self, a: End, b: End, same: bool) -> Option<&'static str> {
        let pack = |e: End| if let End::Part(i, _) = e { self.pack_of(i) } else { None };
        let Some(r) = pack(a) else { return if !same { None } else if pack(b).is_some() { Some("Hook the loaded pack first, then what it is tied to.") } else { Some("Both ends are on the same piece.") } };
        if matches!(b, End::Part(i, _) if self.rigs[r].owns(i)) { return Some("Both ends are on the same pack."); }
        let Some(g) = self.pull_to(r, a, b, &|e| self.fast(e)) else { return if same { Some("Too short to hold. Tether to something 4 metres off.") } else { None } };
        let (m, l) = self.rigs[r].sum(|i| self.rigs[r].ties[i].on);
        if !Rig::holds(Rig::guyed(m, Some(g)), l) { return Some("The tether already there is holding this pack shut. The new one pulls the wrong way."); }
        let old: Vec<bool> = self.tethers.iter().map(self.guys_of(r)).collect();
        let mut k = old.into_iter();
        self.tethers.retain(|_| !k.next().unwrap());
        None
    }
    pub fn lean(&self, r: usize) -> ([f32; 2], f32) { let g = &self.rigs[r]; let (m, l) = g.sum(|i| g.ties[i].on); (Rig::guyed(m, self.guy(r)), l) }
    /// True while a guy is all that keeps some pack shut.
    pub fn guy_needed(&self) -> bool { self.rigs.iter().any(|g| g.state == Pack::Tight && { let (m, l) = g.sum(|i| g.ties[i].on); !Rig::holds(m, l) }) }
    /// Stand in the way of a rope that parts and it hits you. Rods shoot out along their own line; a rope led over a spar sweeps the inside of its bend.
    pub fn in_path(&self, t: &Tie) -> bool { self.path_hits(t, self.eye) }
    pub fn path_hits(&self, t: &Tie, eye: V3) -> bool {
        match t.path[..] {
            [a, b] => {
                let d = (b - a).norm();
                if seg(eye, a - d * 6.0, b + d * 6.0) >= 1.2 { return false; }
                // past the end of the rod, anything solid in between is cover
                let (from, way) = if (eye - b).dot(d) > 0.0 { (b, d) } else if (eye - a).dot(d) < 0.0 { (a, -d) } else { return true };
                let far = (eye - from).dot(way);
                far < 0.6 || self.cast(from + way * 0.45, way, far - 0.45, false).part.is_none()
            }
            [a, b, c] => tri(eye, a, b, c) < 2.0,
            _ => false,
        }
    }
    /// The plate or beam the next shot would divide.
    fn splits(&self) -> Option<(usize, Split)> {
        let l = self.line.as_ref()?;
        let Hit::Part(i) = l.aim.hit else { return None };
        if l.aim.t > LASER_RANGE || Self::on_seam(&l.hits) || self.volatile(i) || self.loose(i) { return None; }
        self.split_at(i, l.aim.n, l.aim.p).map(|c| (i, c))
    }
    /// What would still be fast to the yard after a shot. A divided part counts as two: its far half is the last entry.
    fn stays_fast(&self, cut: &[usize], split: &Option<(usize, Split)>) -> Vec<bool> {
        let n = self.parts.len();
        let half = |i: usize, l: V3| match split { Some((k, c)) if *k == i && c.far(l, self.parts[i].prims[0].half) => n, _ => i };
        let mut next: Vec<Vec<usize>> = vec![vec![]; n + 1];
        for (k, j) in self.joints.iter().enumerate() { if j.alive && !cut.contains(&k) { let [a, b] = j.on.map(|o| half(o.0, o.1)); next[a].push(b); next[b].push(a); } }
        let mut seen = vec![false; n + 1];
        let Some(root) = self.parts.iter().position(|p| p.alive && p.anchor) else { return seen };
        let mut q = vec![root];
        seen[root] = true;
        while let Some(i) = q.pop() { for &n in &next[i] { if !seen[n] { seen[n] = true; q.push(n); } } }
        seen
    }
    /// Would this shot bring a member of the pack away from the ship?
    fn frees(&self, r: usize, cut: &[usize], fast: &[bool]) -> bool {
        let g = &self.rigs[r];
        g.posts.iter().any(|p| p.iter().all(|k| cut.contains(k) || !self.joints[*k].alive)) || g.held.iter().any(|&i| self.parts[i].alive && !fast[i])
    }
    /// What a shot would do to the pack on the blade's line, or how the pack being looked at stands.
    pub fn look_rig(&self) -> Option<Look> {
        if self.rigs.is_empty() { return None; }
        let live: Vec<usize> = self.marked.iter().copied().filter(|&k| self.joints[k].alive).collect();
        let tied = |r: &Rig, k: usize| r.state == Pack::Tight && r.ties.iter().any(|t| t.on && t.seams.contains(&k));
        let part = if self.aim.t < LASER_RANGE + 6.0 { self.aim.part } else { None };
        let holds = |r: &Rig, i: usize| r.state == Pack::Tight && (r.held.contains(&i) || r.ties.iter().any(|t| t.on && t.parts.contains(&i)));
        let split = self.splits();
        let fast = self.stays_fast(&live, &split);
        // one shot can reach more than one pack: show the one it would open, or else the one it cuts into
        let mut best: Option<(u8, Look)> = None;
        for (r, g) in self.rigs.iter().enumerate() {
            let tie = live.iter().any(|&k| tied(g, k));
            let near = live.iter().any(|&k| holds(g, self.joints[k].a) || holds(g, self.joints[k].b));
            // a shot well away from a pack can still cut away what carries it
            if g.state != Pack::Tight || !tie && !near && !part.is_some_and(|i| holds(g, i)) && !self.frees(r, &live, &fast) && Rig::holds(self.after(r, &[], &split, &fast).0, self.after(r, &[], &split, &fast).1) { continue; }
            let l = self.look_at_rig(r, &live, &split, &fast);
            let rank = if l.bad { 4 } else if l.path { 3 } else if tie { 2 } else { near as u8 };
            if best.as_ref().is_none_or(|b| rank > b.0) { best = Some((rank, l)); }
        }
        // while a line is being rigged from a pack, show what it would do, unless a shot from here would open something
        if !best.as_ref().is_some_and(|b| b.0 == 4) { if let Some(l) = self.look_guy() { return Some(l); } }
        best.map(|b| b.1)
    }
    /// A tether is hooked to a pack: how the pack would stand with its other end where the crosshair is.
    fn look_guy(&self) -> Option<Look> {
        let Some(a @ End::Part(i, _)) = self.pending else { return None };
        let r = self.pack_of(i)?;
        let g = &self.rigs[r];
        let b = match self.aim.hit { Hit::Bay(k) => Some(End::Bay(k)), Hit::Part(i) if self.aim.t < 24.0 => Some(End::Part(i, self.local(i, self.aim.p))), Hit::Joint(j) if self.aim.t < 24.0 => { let i = self.joints[j].a; Some(End::Part(i, self.local(i, self.aim.p))) } _ => None };
        let new = b.and_then(|b| self.pull_to(r, a, b, &|e| self.fast(e)));
        let (m, limit) = g.sum(|i| g.ties[i].on);
        let (now, next) = (Rig::guyed(m, self.guy(r)), Rig::guyed(m, new.or(self.guy(r))));
        Some(Look { rig: r, now, limit, next, next_limit: limit, cuts: vec![], guy: new, bad: !Rig::holds(next, limit), frees: false, stuck: self.stuck(r, new), path: false, hook: true })
    }
    /// With this guy, does every single cut open the pack?
    fn stuck(&self, r: usize, guy: Option<[f32; 2]>) -> bool {
        let g = &self.rigs[r];
        (0..g.ties.len()).filter(|&i| g.ties[i].on).all(|i| { let (m, l) = g.sum(|k| k != i && g.ties[k].on); l > 0.0 && !Rig::holds(Rig::guyed(m, guy), l) })
    }
    /// The lean and the limit once these ropes are gone and only what is still fast can hold a guy.
    fn after(&self, r: usize, gone: &[usize], split: &Option<(usize, Split)>, fast: &[bool]) -> ([f32; 2], f32) {
        let g = &self.rigs[r];
        let (m, l) = g.sum(|i| g.ties[i].on && !gone.contains(&i));
        let still = |e: End| match e { End::Bay(_) => true, End::Part(i, l) => self.parts[i].alive && fast[match split { Some((k, c)) if *k == i && c.far(l, self.parts[i].prims[0].half) => self.parts.len(), _ => i }] };
        (Rig::guyed(m, self.guy_if(r, &still)), l)
    }
    fn look_at_rig(&self, r: usize, live: &[usize], split: &Option<(usize, Split)>, fast: &[bool]) -> Look {
        let g = &self.rigs[r];
        let cuts: Vec<usize> = (0..g.ties.len()).filter(|&i| g.ties[i].on && g.ties[i].seams.iter().any(|k| live.contains(k))).collect();
        let (now, limit) = self.lean(r);
        let (next, next_limit) = self.after(r, &cuts, split, fast);
        let rest = (0..g.ties.len()).any(|i| g.ties[i].on && !cuts.contains(&i));
        let frees = rest && self.frees(r, live, fast);
        let guy = self.guy(r);
        let bad = frees || rest && !Rig::holds(next, next_limit);
        // when a pack opens, every rope left on it parts as well
        let path = (0..g.ties.len()).any(|i| g.ties[i].on && (bad || cuts.contains(&i)) && self.in_path(&g.ties[i]));
        Look { rig: r, now, limit, next, next_limit, bad, frees, stuck: self.stuck(r, guy), guy, path, cuts, hook: false }
    }

    /// Runs once a step, after the tools, so a whole shot is judged at once.
    pub fn packs(&mut self) {
        self.whip();
        for r in 0..self.rigs.len() {
            self.tilt(r);
            if self.rigs[r].state != Pack::Tight { continue; }
            let gone: Vec<usize> = (0..self.rigs[r].ties.len()).filter(|&i| { let t = &self.rigs[r].ties[i]; t.on && (t.seams.iter().any(|&k| !self.joints[k].alive) || t.parts.iter().any(|&p| !self.parts[p].alive)) }).collect();
            for &i in &gone { self.rigs[r].ties[i].on = false; }
            for &i in &gone { self.part_rope(r, i); }
            let left = self.rigs[r].ties.iter().any(|t| t.on);
            if !left {
                self.rigs[r].state = Pack::Off;
                let (n, at) = (self.rigs[r].name, self.rigs[r].pivot);
                self.say(format!("The load is off the {n}. It comes apart freely now."), 3);
                self.emit("done", at, 1.0);
                self.drop_guys(r);
                continue;
            }
            let freed = self.rigs[r].posts.iter().any(|p| p.iter().all(|&k| !self.joints[k].alive)) || self.rigs[r].held.iter().any(|&i| !self.parts[i].alive || self.loose(i));
            let (m, l) = self.lean(r);
            if freed || !Rig::holds(m, l) { self.open_pack(r); continue; }
            if !gone.is_empty() {
                let k = (m[0] * m[0] + m[1] * m[1]).sqrt() / l;
                let at = self.rigs[r].pivot + self.rigs[r].arm;
                if k > 0.55 { self.emit("strain", at, k); }
            }
        }
    }
    /// A rope has parted: it whips, and what is left of it hangs slack.
    fn part_rope(&mut self, r: usize, i: usize) {
        let t = self.rigs[r].ties[i].clone();
        let at = t.seams.iter().find(|&&k| !self.joints[k].alive).map_or(t.path[t.path.len() / 2], |&k| self.jpos(k));
        self.emit_k("twang", at, t.load, (t.path.len() == 3) as u8);
        if self.in_path(&t) {
            self.slip("Stood in a rope's path", 10);
            self.hit(18.0, "A loaded rope hit you as it parted and the suit failed. Stand clear of its path before you cut it.");
            let away = (self.eye - at).norm();
            self.vel += away * 4.0;
            self.say(if t.path.len() == 3 { "The stay swept you as it snapped straight. Stand outside the wire." } else { "The rod shot out along its line and hit you. Stand off to one side." }, 2);
        }
        if t.path.len() == 3 {
            for &p in &t.parts { self.slacken(p); }
            // the board in the tail house drops that needle
            if let Some(k) = self.parts.iter().position(|p| p.name == "Load board" && p.alive) { self.parts[k].param = board(&self.rigs[r].ties); self.dirty.push(k); self.changed += 1; }
        }
    }
    /// Turn a taut rope into a slack one, still fast wherever a seam holds it. It whips, then settles within a second.
    fn slacken(&mut self, p: usize) {
        if !self.parts[p].alive || self.parts[p].prims.len() > 1 { return; }
        let c = self.parts[p].prims[0];
        let z = c.rot.rot(Z);
        let (a, b) = (c.pos - z * c.half.z, c.pos + z * c.half.z);
        let fast = |e: V3| self.joints.iter().any(|j| j.alive && j.on.iter().any(|o| o.0 == p && (o.1 - e).len() < 1.0));
        // it springs away from the spine, clear of the stone inside the wire
        let mid = self.world(p, c.pos);
        let out = self.parts[p].rot.inv(self.bodies[self.parts[p].body].rot.inv(v(mid.x, mid.y, 0.0)));
        let w = Whip { part: p, a, b, fa: fast(a), fb: fast(b), rad: c.half.x, out, t: 0.0 };
        let w = self.curl(w);
        self.whips.push(w);
    }
    /// Carry on every rope that is still whipping.
    fn whip(&mut self) {
        for w in std::mem::take(&mut self.whips) {
            if !self.parts[w.part].alive || self.parts[w.part].prims.len() != CURL { continue; }
            let t = w.t + DT;
            // a new shape every sixth step is enough to see it swing. Each length has its own turn, so a whole pack letting go is spread out
            let w = Whip { t, ..w };
            let w = if ((t / DT).round() as usize + w.part) % 6 == 0 { self.curl(w) } else { w };
            if t < 1.0 { self.whips.push(w); }
        }
    }
    fn curl(&mut self, w: Whip) -> Whip {
        let (p, a, b, rad) = (w.part, w.a, w.b, w.rad);
        let (len, z) = ((b - a).len(), (b - a).norm());
        // springs past its rest and back
        let k = if w.t > 0.895 { 1.0 } else { 1.0 - 0.7 * (-w.t * 3.5).exp() * (w.t * 9.0).cos() };
        let side = w.out.off(z).norm();
        let (n, turn) = (CURL, k);
        let mut pts = vec![];
        if w.fa && w.fb {
            // both ends hold: it bows out
            for i in 0..=n { let u = i as f32 / n as f32; let h = (u * std::f32::consts::PI).sin(); pts.push(a.lerp(b, u) + side * (h * len * 0.09 * turn) + z.cross(side) * ((u * std::f32::consts::TAU).sin() * len * 0.03 * k)); }
        } else {
            // one end holds: it trails off in a lazy curl
            let (from, dir) = if w.fb { (b, -z) } else { (a, z) };
            let (mut at, mut ang) = (from, 0.0f32);
            pts.push(at);
            for i in 0..n {
                ang += turn * (0.06 + 0.34 * (i as f32 / n as f32).powi(2)) * 1.25;
                at += (dir * ang.cos() + side * ang.sin() + z.cross(side) * (0.25 * k * (i as f32 * 0.8).sin())).norm() * (len / n as f32);
                pts.push(at);
            }
        }
        let mid = pts.iter().fold(ZERO, |s, &q| s + q) * (1.0 / pts.len() as f32);
        let prims: Vec<Prim> = pts.windows(2).map(|w| { let d = w[1] - w[0]; Prim::new(Form::Cone(rad, rad), v(rad, rad, d.len() * 0.5 + rad * 0.5)).at((w[0] + w[1]) * 0.5 - mid, Q::frame(d, Y)) }).collect();
        let part = &mut self.parts[p];
        part.pos += part.rot.rot(mid);
        part.half = prims.iter().fold(ZERO, |a, p| a.max(p.pos.abs() + p.bound()));
        part.radius = prims.iter().map(|p| p.pos.len() + p.radius()).fold(0.0, f32::max);
        part.prims = prims;
        for j in &mut self.joints { for o in &mut j.on { if o.0 == p { o.1 -= mid; } } }
        for t in &mut self.tethers { for e in [&mut t.a, &mut t.b] { if let End::Part(i, l) = e { if *i == p { *l -= mid; } } } }
        if let Some((i, l, _)) = &mut self.grab { if *i == p { *l -= mid; } }
        let bd = self.parts[p].body;
        if !self.bodies[bd].fixed { self.bodies[bd].radius = self.bodies[bd].radius.max(self.parts[p].radius + self.parts[p].pos.len()); }
        self.dirty.push(p);
        self.changed += 1;
        Whip { a: a - mid, b: b - mid, ..w }
    }
    /// The lean went past the limit, or a member under load came away.
    fn open_pack(&mut self, r: usize) {
        self.rigs[r].state = Pack::Open;
        let g = self.rigs[r].clone();
        let (m, _) = g.sum(|i| g.ties[i].on);
        // the side that gapes is the one with no rope left to hold it
        let gape = -(g.u * m[0] + g.v * m[1]).norm();
        let at = g.pivot + g.arm * 0.5;
        self.slip(g.slip, g.cost);
        self.emit("packopen", at, g.cost as f32 / 40.0);
        self.shake = self.shake.max(0.8);
        self.say(format!("The {} opened. The stones left in it are cracked.", g.name), 2);
        for i in 0..g.ties.len() { if g.ties[i].on { self.rigs[r].ties[i].on = false; self.part_rope(r, i); } }
        let mut hot: Vec<usize> = vec![];
        for (k, j) in self.joints.iter_mut().enumerate() {
            if j.alive && (g.ties.iter().any(|t| t.on && t.seams.contains(&k)) || g.stones.contains(&j.a) || g.stones.contains(&j.b)) { j.alive = false; j.hot = 1.0; hot.push(k); }
        }
        for &i in &g.stones { if self.parts[i].alive { let l = self.parts[i].value * 0.5; self.parts[i].value -= l; self.lost += l; self.parts[i].param[0] = 1.0; self.dirty.push(i); } }
        self.changed += 1;
        self.nets();
        self.rebuild(0, at);
        for (n, &i) in g.stones.iter().enumerate() {
            if !self.parts[i].alive || !self.loose(i) { continue; }
            let b = self.parts[i].body;
            let out = (self.ppos(i) - at).off(g.arm.norm()).norm();
            let b = &mut self.bodies[b];
            b.vel = out * 1.3 + gape * (2.2 + 0.25 * (n % 4) as f32);
            b.w = out.cross(g.arm.norm()) * 0.5;
        }
        self.drop_guys(r);
        for &i in &g.lines { if self.parts[i].alive && self.volatile(i) { let p = self.parts[i].prims[0].pos; let p = self.world(i, p); self.say("The pack tore a full fuel line.", 2); self.emit("ignite", p, 1.0); self.ignite(i, p); } }
    }
    /// This pack's own lines to other parts of the ship have done their work. Ones to a bay stay on, ready to pull.
    fn drop_guys(&mut self, r: usize) {
        let g = self.rigs[r].clone();
        self.tethers.retain(|t| !matches!((t.a, t.b), (End::Part(a, _), End::Part(..)) if g.owns(a)));
    }
    /// The pack really leans, a couple of degrees at the limit. The spine bends less, and takes everything aft with it.
    fn tilt(&mut self, r: usize) {
        let g = &self.rigs[r];
        if g.tilt.is_empty() && g.sway.is_empty() || g.state == Pack::Open { return; }
        let (m, l) = if g.state == Pack::Tight { self.lean(r) } else { ([0.0; 2], 1.0) };
        let g = &self.rigs[r];
        let want = [m[0] / l.max(0.1) * g.bend, m[1] / l.max(0.1) * g.bend];
        let d = [(want[0] - g.shown[0]) * (3.0 * DT), (want[1] - g.shown[1]) * (3.0 * DT)];
        let way = g.u * d[0] + g.v * d[1];
        let a = way.len();
        if a < 1e-6 { return; }
        let (axis, pivot, set) = (g.arm.norm().cross(way.norm()).norm(), g.pivot, [&g.tilt[..], &g.sway[..]].concat());
        let q = Q::axis(axis, a);
        self.rigs[r].shown[0] += d[0];
        self.rigs[r].shown[1] += d[1];
        let on: Vec<usize> = set.into_iter().filter(|&i| self.parts[i].alive && !self.loose(i)).collect();
        for &i in &on { let p = &mut self.parts[i]; p.pos = pivot + q.rot(p.pos - pivot); p.rot = q.mul(p.rot).norm(); }
        let mut moved = vec![false; self.parts.len()];
        for &i in &on { moved[i] = true; }
        for j in self.joints.iter_mut().filter(|j| j.alive && moved[j.a] && moved[j.b]) { j.pos = pivot + q.rot(j.pos - pivot); j.rot = q.mul(j.rot).norm(); }
    }
}
