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
}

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
    /// True if a line between these two ends would brace a pack.
    pub fn braces(&self, a: End, b: End) -> bool {
        let rig = |e: End| if let End::Part(i, _) = e { self.pack_of(i) } else { None };
        rig(a) != rig(b)
    }
    /// One guy a pack: the first one hooked to it.
    fn guy(&self, r: usize) -> Option<[f32; 2]> {
        let g = &self.rigs[r];
        let mine = |e: End| matches!(e, End::Part(i, _) if g.owns(i));
        self.tethers.iter().find_map(|t| {
            let (a, b) = match (mine(t.a), mine(t.b)) { (true, false) => (t.a, t.b), (false, true) => (t.b, t.a), _ => return None };
            // the far end has to be held fast
            if let End::Part(i, _) = b { if self.loose(i) { return None; } }
            let d = (self.end_pos(b) - self.end_pos(a)).norm();
            let h = self.guy_hold();
            Some([d.dot(g.u) * h, d.dot(g.v) * h])
        })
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
            [a, b, c] => tri(eye, a, b, c) < 1.2,
            _ => false,
        }
    }
    /// Would parting these seams bring a member of the pack away from the ship?
    fn frees(&self, r: usize, cut: &[usize]) -> bool {
        let g = &self.rigs[r];
        if g.posts.iter().any(|p| p.iter().all(|k| cut.contains(k) || !self.joints[*k].alive)) { return true; }
        if !cut.iter().any(|&k| { let j = &self.joints[k]; j.alive && !(self.loose(j.a)) }) { return false; }
        let Some(root) = self.parts.iter().position(|p| p.alive && p.anchor) else { return true };
        let mut next: Vec<Vec<usize>> = vec![vec![]; self.parts.len()];
        for (k, j) in self.joints.iter().enumerate() { if j.alive && !cut.contains(&k) { next[j.a].push(j.b); next[j.b].push(j.a); } }
        let (mut seen, mut q) = (vec![false; self.parts.len()], vec![root]);
        seen[root] = true;
        while let Some(i) = q.pop() { for &n in &next[i] { if !seen[n] { seen[n] = true; q.push(n); } } }
        g.held.iter().any(|&i| self.parts[i].alive && !seen[i])
    }
    /// What a shot would do to the pack on the blade's line, or how the pack being looked at stands.
    pub fn look_rig(&self) -> Option<Look> {
        let live: Vec<usize> = self.marked.iter().copied().filter(|&k| self.joints[k].alive).collect();
        let tied = |r: &Rig, k: usize| r.state == Pack::Tight && r.ties.iter().any(|t| t.on && t.seams.contains(&k));
        let part = if self.aim.t < LASER_RANGE + 6.0 { self.aim.part } else { None };
        let holds = |r: &Rig, i: usize| r.state == Pack::Tight && (r.held.contains(&i) || r.ties.iter().any(|t| t.on && t.parts.contains(&i)));
        // one shot can reach more than one pack: show the one it would open, or else the one it cuts into
        let mut best: Option<(u8, Look)> = None;
        for (r, g) in self.rigs.iter().enumerate() {
            let tie = live.iter().any(|&k| tied(g, k));
            let near = live.iter().any(|&k| holds(g, self.joints[k].a) || holds(g, self.joints[k].b));
            // a shot well away from a pack can still cut away what carries it
            if g.state != Pack::Tight || !tie && !near && !part.is_some_and(|i| holds(g, i)) && !self.frees(r, &live) { continue; }
            let l = self.look_at_rig(r, &live);
            let rank = if l.bad { 4 } else if l.path { 3 } else if tie { 2 } else { near as u8 };
            if best.as_ref().is_none_or(|b| rank > b.0) { best = Some((rank, l)); }
        }
        best.map(|b| b.1)
    }
    fn look_at_rig(&self, r: usize, live: &[usize]) -> Look {
        let g = &self.rigs[r];
        let cuts: Vec<usize> = (0..g.ties.len()).filter(|&i| g.ties[i].on && g.ties[i].seams.iter().any(|k| live.contains(k))).collect();
        let guy = self.guy(r);
        let after = |gone: &[usize]| { let (m, l) = g.sum(|i| g.ties[i].on && !gone.contains(&i)); (Rig::guyed(m, guy), l) };
        let ((now, limit), (next, next_limit)) = (after(&[]), after(&cuts));
        let rest = (0..g.ties.len()).any(|i| g.ties[i].on && !cuts.contains(&i));
        let frees = rest && self.frees(r, live);
        let stuck = (0..g.ties.len()).filter(|&i| g.ties[i].on).all(|i| { let (m, l) = after(&[i]); l > 0.0 && !Rig::holds(m, l) });
        Look { rig: r, now, limit, next, next_limit, bad: frees || rest && !Rig::holds(next, next_limit), frees, stuck, guy, path: cuts.iter().any(|&i| self.in_path(&g.ties[i])), cuts }
    }

    /// Runs once a step, after the tools, so a whole shot is judged at once.
    pub fn packs(&mut self) {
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
        if t.path.len() == 3 { for &p in &t.parts { self.slacken(p); } }
    }
    /// Turn a taut rope into a slack one, still fast wherever a seam holds it.
    fn slacken(&mut self, p: usize) {
        if !self.parts[p].alive { return; }
        let q = &self.parts[p];
        let (c, z) = (q.prims[0], q.prims[0].rot.rot(Z));
        let (len, rad) = (c.half.z * 2.0, c.half.x);
        let (a, b) = (c.pos - z * c.half.z, c.pos + z * c.half.z);
        let fast = |e: V3| self.joints.iter().any(|j| j.alive && j.on.iter().any(|o| o.0 == p && (o.1 - e).len() < 1.0));
        let (fa, fb) = (fast(a), fast(b));
        let side = if z.y.abs() > 0.9 { X } else { Y }.off(z).norm();
        let (n, turn) = (12, if p % 2 == 0 { 1.0f32 } else { -1.0 });
        let mut pts = vec![];
        if fa && fb {
            // both ends hold: it bows out
            for k in 0..=n { let u = k as f32 / n as f32; let w = (u * std::f32::consts::PI).sin(); pts.push(a.lerp(b, u) + side * (w * len * 0.09 * turn) + z.cross(side) * ((u * std::f32::consts::TAU).sin() * len * 0.03)); }
        } else {
            // one end holds: it trails off in a lazy curl
            let (from, dir) = if fb { (b, -z) } else { (a, z) };
            let (mut at, mut ang) = (from, 0.0f32);
            pts.push(at);
            for k in 0..n {
                ang += turn * (0.06 + 0.34 * (k as f32 / n as f32).powi(2)) * 1.25;
                at += (dir * ang.cos() + side * ang.sin() + z.cross(side) * (0.25 * (k as f32 * 0.8).sin())).norm() * (len / n as f32);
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
        let b = self.parts[p].body;
        if !self.bodies[b].fixed { self.bodies[b].radius = self.bodies[b].radius.max(self.parts[p].radius + self.parts[p].pos.len()); }
        self.dirty.push(p);
        self.changed += 1;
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
        for &i in &g.stones { if self.parts[i].alive { let l = self.parts[i].value * 0.5; self.parts[i].value -= l; self.lost += l; } }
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
    /// Lines rigged between two parts of the ship have done their work. Ones to a bay stay on, ready to pull.
    fn drop_guys(&mut self, r: usize) {
        let g = self.rigs[r].clone();
        self.tethers.retain(|t| !matches!((t.a, t.b), (End::Part(a, _), End::Part(b, _)) if g.owns(a) || g.owns(b)));
    }
    /// The pack really leans, a couple of degrees at the limit.
    fn tilt(&mut self, r: usize) {
        let g = &self.rigs[r];
        if g.tilt.is_empty() || g.state == Pack::Open { return; }
        let (m, l) = if g.state == Pack::Tight { self.lean(r) } else { ([0.0; 2], 1.0) };
        let g = &self.rigs[r];
        let want = [m[0] / l.max(0.1) * 0.035, m[1] / l.max(0.1) * 0.035];
        let d = [(want[0] - g.shown[0]) * (3.0 * DT), (want[1] - g.shown[1]) * (3.0 * DT)];
        let way = g.u * d[0] + g.v * d[1];
        let a = way.len();
        if a < 1e-6 { return; }
        let (axis, pivot, set) = (g.arm.norm().cross(way.norm()).norm(), g.pivot, g.tilt.clone());
        let q = Q::axis(axis, a);
        self.rigs[r].shown[0] += d[0];
        self.rigs[r].shown[1] += d[1];
        let on: Vec<usize> = set.into_iter().filter(|&i| self.parts[i].alive && !self.loose(i)).collect();
        for &i in &on { let p = &mut self.parts[i]; p.pos = pivot + q.rot(p.pos - pivot); p.rot = q.mul(p.rot).norm(); }
        for j in self.joints.iter_mut().filter(|j| j.alive && on.contains(&j.a) && on.contains(&j.b)) { j.pos = pivot + q.rot(j.pos - pivot); j.rot = q.mul(j.rot).norm(); }
    }
}
