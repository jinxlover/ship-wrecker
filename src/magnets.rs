//! Magnets that never switch off. They pull loose steel, hold what lands on them and crack if it lands hard.
//! A keeper, a thick steel bar across both poles, closes the field. Only a ship that carries magnets pays for any of this.
use crate::math::*;
use crate::ships::*;
use crate::sim::*;

/// How far a field reaches from the poles, in metres, and how hard it pulls right at them.
pub const REACH: f32 = 8.0;
pub const PULL: f32 = 7.0;
/// Steel this heavy, landing this fast, cracks a magnet.
pub const SLAM_KG: f32 = 30.0;
pub const SLAM: f32 = 4.8;
/// A keeper has ground faces. It has to come in slower than this.
pub const SOFT: f32 = 3.0;
/// How far a gripped piece has to be dragged along the face before it lets go.
pub const SLIDE: f32 = 1.2;
/// How fast a dragged piece creeps along the face, in m/s.
const SLIDING: f32 = 1.6;
const STRUCK: f32 = 3.5;
/// Seconds before another shot heats the same magnet further.
const SOAK: f32 = 1.2;
/// How fast steel drifts off a magnet that has just been closed, in m/s. Slow enough to stay where it was let go.
const LETGO: f32 = 0.18;

/// A piece held on a magnet. `seat` marks a keeper across the poles.
#[derive(Clone, Debug)]
pub struct Hold { pub body: usize, pub magnet: usize, pub seat: bool, at: V3, rot: Q, from: V3, was: Q, t: f32, slid: f32, face: Option<V3>, hit: f32 }
#[derive(Default)]
pub struct Magnets {
    pub holds: Vec<Hold>,
    /// Contacts seen by the collision step: two parts, how fast they met and where.
    pub hits: Vec<(usize, usize, f32, V3)>,
    /// Pieces just slid off, and how long until the magnet can take them again.
    numb: Vec<(usize, f32)>,
    /// How hard each body is being pulled right now.
    pub pull: Vec<f32>,
    /// Field at the player, from 0 to 1.
    pub field: f32,
    /// The magnet just delivered was dead or open, so it does not count for the work order.
    pub(crate) bare: bool,
    hurt: f32, told: f32,
    /// Magnets hit, by which body, and how long since they last touched: one crash is one mishap, however long the pieces grind.
    rung: Vec<(usize, usize, f32)>,
    /// When each magnet was last heated. A held trigger still takes a few seconds to ruin one.
    hot: Vec<(usize, f32)>,
    seen: Option<(usize, u32, f32, Option<Fate>)>,
    sent: Option<(usize, u32, f32, Option<(usize, Fate)>)>,
}

/// Where a loose piece ends up: on which magnet, whether that cracks it, and whether the player is standing in the way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fate { pub magnet: usize, pub hard: bool, pub seat: bool, pub way: bool }

/// Bare metal is steel. Paint, bronze, glass and rubber are not.
pub fn steel(p: &Part) -> bool { matches!(p.mat, Mat::Steel | Mat::Rust) }
/// Aluminium and bronze slow down in a field. Titanium (dark) and the rest hardly notice.
fn conducts(p: &Part) -> bool { matches!(p.mat, Mat::Paint | Mat::Copper | Mat::Foil) }
/// Speed at the poles of steel let go this far from them.
pub fn landing(d: f32) -> f32 { let k = |d: f32| (1.0 - d / REACH).clamp(0.0, 1.0).powi(3); (2.0 * PULL * REACH / 3.0 * (1.0 - k(d))).sqrt() }

impl Game {
    pub fn magnets(&self) -> Vec<usize> { (0..self.parts.len()).filter(|&i| self.parts[i].alive && self.parts[i].role == Role::Magnet).collect() }
    /// A keeper lies across the poles.
    pub fn closed(&self, m: usize) -> bool { self.mag.holds.iter().any(|h| h.seat && h.magnet == m) || self.shielded(m) }
    /// Its keeper still hangs right over it.
    pub fn hung(&self, m: usize) -> bool { let at = self.poles(m).0; self.joints.iter().any(|j| j.alive && [j.a, j.b].iter().any(|&i| self.parts[i].role == Role::Keeper && (self.ppos(i) - at).len() < 3.0)) }
    /// Its own shield is still bolted across it.
    pub fn shielded(&self, m: usize) -> bool { self.joints.iter().any(|j| j.alive && (j.a == m && self.parts[j.b].role == Role::Shield || j.b == m && self.parts[j.a].role == Role::Shield)) }
    /// Open and still magnetic.
    pub fn pulls(&self, m: usize) -> bool { let p = &self.parts[m]; p.alive && p.role == Role::Magnet && p.content > 0.0 && !self.closed(m) }
    /// The middle of the poles, and the way they face.
    pub fn poles(&self, m: usize) -> (V3, V3) { let (p, q) = self.pose(m); let n = q.rot(Z); (p + n * self.parts[m].half.z, n) }
    pub fn held(&self, b: usize) -> Option<&Hold> { self.mag.holds.iter().find(|h| h.body == b) }
    /// Two bodies that sit on the same magnet, or a piece and the magnet it sits on, do not push each other about.
    pub(crate) fn together(&self, a: usize, b: usize) -> bool {
        if self.mag.holds.is_empty() { return false; }
        let on = |x: usize| self.held(x).map(|h| h.magnet);
        match (on(a), on(b)) { (Some(x), Some(y)) => x == y, (Some(x), None) => self.parts[x].body == b, (None, Some(y)) => self.parts[y].body == a, _ => false }
    }
    /// Contacts worth telling the magnets about: a magnet or a held piece is one side of it.
    pub(crate) fn touchy(&self, i: usize, k: usize) -> bool {
        let m = |x: usize| self.parts[x].role == Role::Magnet || self.held(self.parts[x].body).is_some();
        (m(i) || m(k)) && !self.mag.hits.iter().any(|h| h.0 == i && h.1 == k)
    }
    /// Nearest steel on a body to a point: how far, and where.
    fn near_steel(&self, b: usize, p: V3) -> Option<(f32, V3)> {
        let bd = &self.bodies[b];
        let l = bd.rot.inv(p - bd.pos);
        let mut best: Option<(f32, V3)> = None;
        for q in self.parts.iter().filter(|q| q.alive && q.body == b && steel(q)) {
            if best.is_some_and(|x| (l - q.pos).len() - q.radius > x.0) { continue; }
            let (d, n) = q.sdf(l);
            if best.is_none_or(|x| d < x.0) { best = Some((d, bd.at(l - n * d))); }
        }
        best
    }
    /// The open magnet that would take a piece of steel at `p` first, and how far its poles are.
    pub fn taker(&self, i: usize) -> Option<(usize, f32)> {
        if !steel(&self.parts[i]) { return None; }
        let (pp, pq) = self.pose(i);
        self.magnets().into_iter().filter(|&m| m != i && self.pulls(m)).filter_map(|m| {
            let o = self.poles(m).0;
            let mut q = self.parts[i].clone();
            (q.pos, q.rot) = (ZERO, QI);
            let d = q.sdf(pq.inv(o - pp)).0.max(0.0);
            (d < REACH).then_some((m, d))
        }).min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// The way a taut line at `p` is drawn aside by the open magnets, in metres.
    pub fn bend(&self, p: V3) -> V3 {
        let mut b = ZERO;
        for m in self.magnets() { if self.pulls(m) { let d = self.poles(m).0 - p; let k = (1.0 - d.len() / REACH).max(0.0); b += d.norm() * (k * k * 1.6).min(d.len() * 0.5); } }
        b
    }
    /// What comes away with part `i` when its own seams go: the part, and whatever hangs on the hull only through it.
    pub fn cluster(&self, i: usize) -> Vec<usize> {
        let b = self.parts[i].body;
        let mine = |k: usize| self.parts[k].alive && self.parts[k].body == b;
        if !self.bodies[b].fixed { return (0..self.parts.len()).filter(|&k| mine(k)).collect(); }
        let mut stays: Vec<bool> = (0..self.parts.len()).map(|k| mine(k) && self.parts[k].anchor && k != i).collect();
        let mut todo: Vec<usize> = (0..stays.len()).filter(|&k| stays[k]).collect();
        while let Some(k) = todo.pop() {
            for j in self.joints.iter().filter(|j| j.alive && (j.a == k || j.b == k)) { let o = if j.a == k { j.b } else { j.a }; if o != i && !stays[o] { stays[o] = true; todo.push(o); } }
        }
        let mut set = vec![i];
        let mut n = 0;
        while n < set.len() { let k = set[n]; for j in self.joints.iter().filter(|j| j.alive && (j.a == k || j.b == k)) { let o = if j.a == k { j.b } else { j.a }; if !stays[o] && !set.contains(&o) { set.push(o); } } n += 1; }
        set
    }
    /// Which side of a seam comes away. If one hangs on the ship only through the other, that one. If neither does, the lighter.
    pub fn leaves(&self, k: usize) -> usize {
        let (a, b) = (self.joints[k].a, self.joints[k].b);
        let light = if self.parts[a].anchor || !self.parts[b].anchor && self.parts[b].mass < self.parts[a].mass { b } else { a };
        if self.magnets().is_empty() { return light; }
        match (self.cluster(a).contains(&b), self.cluster(b).contains(&a)) { (true, false) => b, (false, true) => a, _ => light }
    }
    /// Where part `i` would go if it came loose now. A piece already on a magnet is flown as if that magnet had just been closed.
    /// The answer is kept for half a second, since the display asks every frame.
    pub fn threat(&mut self, i: usize) -> Option<Fate> {
        if let Some((k, c, t, f)) = self.mag.seen { if k == i && c == self.changed && (self.time - t).abs() < 0.5 { return f; } }
        let f = self.fate(i);
        self.mag.seen = Some((i, self.changed, self.time, f));
        f
    }
    /// The worst thing closing this magnet would do to what is on it.
    pub fn sends(&mut self, m: usize) -> Option<(usize, Fate)> {
        if let Some((k, c, t, f)) = self.mag.sent { if k == m && c == self.changed && (self.time - t).abs() < 0.5 { return f; } }
        let on: Vec<usize> = self.mag.holds.iter().filter(|h| h.magnet == m && !h.seat).filter_map(|h| self.parts.iter().position(|p| p.alive && p.body == h.body)).collect();
        let f = on.into_iter().filter_map(|i| self.fate(i).map(|f| (i, f))).max_by_key(|f| f.1.hard);
        self.mag.sent = Some((m, self.changed, self.time, f));
        f
    }
    /// Fly the piece, turned as it is now, against the real shapes around it.
    pub fn fate(&self, i: usize) -> Option<Fate> {
        let p = &self.parts[i];
        let body = p.body;
        if !p.alive || p.anchor || self.magnets().is_empty() { return None; }
        let on = self.held(body).cloned();
        if on.as_ref().is_some_and(|h| h.seat) { return None; }
        let set = self.cluster(i);
        if set.iter().any(|&k| self.parts[k].anchor || self.parts[k].role == Role::Magnet) { return None; }
        let shut = on.as_ref().map(|h| h.magnet);
        let open: Vec<usize> = self.magnets().into_iter().filter(|&m| Some(m) != shut && (self.pulls(m) || p.role == Role::Shield && self.shielded(m))).collect();
        let (mut mass, mut iron, mut c) = (0.0, 0.0, ZERO);
        for &k in &set { let q = &self.parts[k]; mass += q.mass; c += self.ppos(k) * q.mass; if steel(q) { iron += q.mass; } }
        if iron <= 0.0 || open.is_empty() { return None; }
        c = c * (1.0 / mass);
        let radius = set.iter().map(|&k| (self.ppos(k) - c).len() + self.parts[k].radius).fold(0.0, f32::max);
        if !open.iter().any(|&m| (self.poles(m).0 - c).len() < REACH + radius) { return None; }
        let keeper = p.role == Role::Keeper && set.len() == 1;
        // sample points of the piece, and everything it could meet
        let mut pts: Vec<V3> = vec![];
        let mut tmp = vec![];
        for &k in &set { let (kp, kq) = self.pose(k); for q in &self.parts[k].prims { q.samples(&mut tmp); pts.extend(tmp.iter().map(|&s| kp + kq.rot(q.pos + q.rot.rot(s)))); } }
        let near: Vec<(usize, V3, f32)> = (0..self.parts.len()).filter(|&k| self.parts[k].alive && !set.contains(&k)).map(|k| (k, self.ppos(k), self.parts[k].radius)).filter(|o| (o.1 - c).len() < o.2 + radius + REACH + 1.0).collect();
        let tow = self.tethers.iter().find_map(|t| match (t.a, t.b) { (End::Part(k, _), End::Bay(b)) if set.contains(&k) => Some(self.bays[b].pos), _ => None });
        let (mut off, mut vel, mut way) = (ZERO, ZERO, false);
        if let Some(h) = &on { let (o, n) = self.poles(h.magnet); vel = (n + (c - o).norm() * 0.6).norm() * LETGO; } else if !self.bodies[body].fixed { vel = self.bodies[body].vel; }
        let mut last = ZERO;
        // small steps when it flies, longer ones while it drifts: up to half a minute ahead
        for n in 0..300 {
            let dt = if vel.len() < 1.2 { 0.1 } else { 1.0 / 30.0 };
            // it has come to rest against something
            if n % 20 == 19 { if (off - last).len() < 0.2 { return None; } last = off; }
            let mut acc = ZERO;
            for &m in &open {
                let o = self.poles(m).0;
                let (mut d, mut at) = (f32::MAX, c);
                for &k in set.iter().filter(|&&k| steel(&self.parts[k])) {
                    let kb = &self.bodies[self.parts[k].body];
                    let (e, n) = self.parts[k].sdf(kb.rot.inv(o - off - kb.pos));
                    if e < d { d = e; at = o - kb.rot.rot(n) * e; }
                }
                let k = 1.0 - d.max(0.0) / REACH;
                if k > 0.0 { acc += (o - at).norm() * (PULL * self.parts[m].content * k * k * iron / mass); }
            }
            if let Some(b) = tow { let n = (b - c - off).norm(); if vel.dot(n) < 8.0 { acc += self.skirt(c + off, n, mass, iron / mass) * (self.tug() / mass).min(12.0); } }
            vel += acc * dt;
            vel *= 1.0 - 0.06 * dt;
            off += vel * dt;
            let speed = vel.len();
            if speed > STRUCK && (c + off - self.eye).len() < radius * 0.7 + 1.0 { way = true; }
            if keeper {
                for &m in &open {
                    let (mp, mq) = self.pose(m);
                    let (h, l) = (self.parts[m].half, mq.inv(c + off - mp));
                    if l.z >= h.z - 0.1 && (l - v(0.0, 0.0, h.z + p.half.y + 0.01)).len() < 1.0 && !self.blocked(m) { return Some(Fate { magnet: m, hard: speed >= SOFT, seat: true, way }); }
                }
            }
            for &(k, kc, kr) in &near {
                if (kc - c - off).len() > kr + radius { continue; }
                let kb = &self.bodies[self.parts[k].body];
                let mut hit: Option<(f32, V3)> = None;
                for &s in &pts {
                    let w = s + off;
                    if (w - kc).len() > kr { continue; }
                    let (d, n) = self.parts[k].sdf(kb.rot.inv(w - kb.pos));
                    if d < 0.0 && hit.is_none_or(|h| d < h.0) { hit = Some((d, kb.rot.rot(n))); }
                }
                let Some((d, n)) = hit else { continue };
                let m = if open.contains(&k) { Some(k) } else { self.held(self.parts[k].body).filter(|h| open.contains(&h.magnet) && steel(&self.parts[k])).map(|h| h.magnet) };
                if let Some(m) = m { return Some(Fate { magnet: m, hard: mass >= SLAM_KG && speed >= SLAM, seat: false, way }); }
                off += n * (-d).min(0.1);
                let into = vel.dot(n);
                if into < 0.0 { vel -= n * (into * 1.15); }
            }
        }
        None
    }
    /// The way a tether leads steel: towards its bay, but round an open magnet and not across its face.
    pub(crate) fn skirt(&self, p: V3, n: V3, mass: f32, iron: f32) -> V3 {
        if iron <= 0.2 { return n; }
        let mut w = n;
        for m in self.magnets() {
            if !self.pulls(m) { continue; }
            let o = self.poles(m).0;
            let d = p - o;
            let k = 1.0 - d.len() / REACH;
            // no use steering away once past it, or when the tether is too weak to matter
            if k <= 0.0 || self.tug() / mass < 1.0 { continue; }
            let side = d.off(n);
            w += (if side.len() > 0.2 { side.norm() } else { self.poles(m).1 }) * (2.2 * k) + d.norm() * k;
        }
        w.norm()
    }
    /// Heavy steel on its way past the player to a magnet.
    pub fn incoming(&self) -> bool {
        (1..self.bodies.len()).any(|b| {
            let bd = &self.bodies[b];
            if !bd.alive || self.mag.pull.get(b).copied().unwrap_or(0.0) < 0.3 || self.held(b).is_some() || matches!(self.grab, Some((g, _, _)) if self.parts[g].body == b) { return false; }
            let (d, w) = (self.eye - bd.pos, bd.vel - self.vel);
            let t = d.dot(w) / w.dot(w).max(0.01);
            w.len() > 1.5 && t > 0.0 && t < 3.0 && (d - w * t).len() < bd.radius + 1.2
        })
    }
    /// Before bodies move: every open magnet pulls every loose piece of steel, and brakes other metal.
    pub(crate) fn magnet_pull(&mut self) {
        self.mag.field = 0.0;
        self.mag.pull.clear();
        self.mag.pull.resize(self.bodies.len(), 0.0);
        let all = self.magnets();
        if all.is_empty() && self.mag.holds.is_empty() { return; }
        for n in &mut self.mag.numb { n.1 -= DT; }
        self.mag.numb.retain(|n| n.1 > 0.0);
        for r in &mut self.mag.rung { r.2 -= DT; }
        self.mag.rung.retain(|r| r.2 > 0.0);
        for h in &mut self.mag.hot { h.1 -= DT; }
        self.mag.hot.retain(|h| h.1 > 0.0);
        self.mag.hurt = (self.mag.hurt - DT).max(0.0);
        self.mag.told = (self.mag.told - DT).max(0.0);
        let open: Vec<(usize, V3, f32, usize)> = all.into_iter().filter(|&m| self.pulls(m)).map(|m| (m, self.poles(m).0, self.parts[m].content, self.parts[m].body)).collect();
        for b in 1..self.bodies.len() {
            if !self.bodies[b].alive || self.held(b).is_some() { continue; }
            let c = self.bodies[b].pos;
            if !open.iter().any(|o| o.3 != b && (o.1 - c).len() < REACH + self.bodies[b].radius) && !open.iter().any(|o| o.3 == b) { continue; }
            let (mut iron, mut soft, mut all) = (0.0, 0.0, 0.0f32);
            for p in self.parts.iter().filter(|p| p.alive && p.body == b) { all += p.mass; if steel(p) { iron += p.mass; } else if conducts(p) { soft += p.mass; } }
            let (iron, soft) = (iron / all.max(1.0), soft / all.max(1.0));
            let weak = if self.mag.numb.iter().any(|n| n.0 == b) { 0.4 } else { 1.0 };
            for &(_, o, s, mb) in &open {
                if mb == b { continue; }
                if iron > 0.0 {
                    let Some((d, at)) = self.near_steel(b, o) else { continue };
                    let k = 1.0 - d.max(0.0) / REACH;
                    if k <= 0.0 { continue; }
                    let a = PULL * s * k * k * iron * weak;
                    let way = (o - at).norm();
                    // on a magnet that is loose too, both feel the same pull
                    let f = way * (a * if self.bodies[mb].fixed { self.bodies[b].mass } else { self.bodies[b].mass.min(self.bodies[mb].mass) } * DT);
                    let c = self.bodies[b].pos;
                    self.bodies[b].push(f * 0.75, c);
                    self.bodies[b].push(f * 0.25, at);
                    self.bodies[b].w *= 1.0 - 0.8 * k * DT;
                    self.mag.pull[b] = self.mag.pull[b].max(a);
                    if !self.bodies[mb].fixed { self.bodies[mb].push(-f, o); }
                }
                let k = 1.0 - (o - c).len() / REACH;
                if soft > 0.0 && k > 0.0 { let g = 1.0 - 1.5 * s * k * k * soft * DT; self.bodies[b].vel *= g; self.bodies[b].w *= g; }
            }
            // an open magnet cut free goes to the nearest steel by itself, or to another magnet
            for &(m, o, s, _) in open.iter().filter(|x| x.3 == b) {
                let mut near: Option<(f32, V3, usize)> = self.near_steel(0, o).filter(|_| self.bodies[0].alive).map(|n| (n.0, n.1, 0));
                for x in open.iter().filter(|x| x.3 != b) { let d = (x.1 - o).len(); if near.is_none_or(|n| d < n.0) { near = Some((d, x.1, x.3)); } }
                let Some((d, at, to)) = near else { continue };
                let k = 1.0 - d.max(0.0) / REACH;
                if k <= 0.0 { continue; }
                let share = (3.0 * self.parts[m].mass / self.bodies[b].mass).min(1.0);
                let both = !self.bodies[to].fixed;
                let m = if both { self.bodies[b].mass.min(self.bodies[to].mass) * 0.5 } else { self.bodies[b].mass };
                let f = (at - o).norm() * (PULL * s * k * k * share * m * DT);
                self.bodies[b].push(f, o);
                // pull and be pulled: two loose magnets meet in the middle, they do not fly off together
                if both { self.bodies[to].push(-f, at); }
                self.bodies[b].w *= 1.0 - 0.8 * k * DT;
                self.mag.pull[b] = self.mag.pull[b].max(PULL * k * k * share);
            }
        }
        for &(_, o, s, _) in &open {
            let d = o - self.eye;
            let k = (1.0 - d.len() / REACH).max(0.0) * s;
            self.mag.field = self.mag.field.max(k);
            // the player's own tools are steel
            if k > 0.5 && self.phase == Phase::Play { self.vel += d.norm() * (2.0 * (k - 0.5) * DT); }
        }
    }

    /// After bodies have moved and met: what lands sticks, keepers seat, and closed or dead magnets let go.
    pub(crate) fn magnet_hold(&mut self) {
        let hits = std::mem::take(&mut self.mag.hits);
        if self.mag.holds.is_empty() && !self.parts.iter().any(|p| p.role == Role::Magnet && p.alive) { return; }
        self.seat_keepers();
        for (i, k, v, at) in hits {
            for (i, k) in [(i, k), (k, i)] {
                let b = self.parts[i].body;
                if !self.parts[i].alive || !self.parts[k].alive || !steel(&self.parts[i]) || self.held(b).is_some() { continue; }
                // a magnet, or something already on one
                let kb = self.parts[k].body;
                let m = if self.pulls(k) { Some(k) } else { self.held(kb).filter(|h| !h.seat && self.pulls(h.magnet)).map(|h| h.magnet).filter(|_| steel(&self.parts[k])) };
                let Some(m) = m else { continue };
                if self.parts[m].body == b { continue; }
                if self.bodies[b].fixed || self.parts.iter().any(|p| p.alive && p.body == b && p.role == Role::Magnet) {
                    // a loose magnet has thrown itself at steel, or at another magnet
                    if v >= SLAM { self.slam(m, i, v, at); }
                    // and there it stays, until something stronger pulls it off or a keeper goes on
                    let mb = self.parts[m].body;
                    if !self.bodies[mb].fixed {
                        let u = if self.bodies[b].fixed { ZERO } else { self.shared(b, mb) };
                        for x in [b, mb] { if !self.bodies[x].fixed { (self.bodies[x].vel, self.bodies[x].w) = (u, ZERO); } }
                    }
                    continue;
                }
                if self.mag.numb.iter().any(|n| n.0 == b) { continue; }
                if v >= SLAM && self.bodies[b].mass >= SLAM_KG { self.slam(m, i, v, at); } else if v > 0.6 { self.emit("grip", at, v * self.bodies[b].mass.sqrt()); }
                self.catch(b, m);
                break;
            }
        }
        self.mag.holds.retain(|h| self.bodies[h.body].alive && self.parts[h.magnet].alive && self.parts.iter().any(|p| p.alive && p.body == h.body));
        // the field closed or died: everything it gripped comes away
        let mut free = vec![];
        for h in &self.mag.holds { if !h.seat && !self.pulls(h.magnet) { free.push((h.body, h.magnet)); } }
        for &(b, m) in &free {
            let (o, n) = self.poles(m);
            let out = (n + (self.bodies[b].pos - o).norm() * 0.6).norm();
            let mb = self.parts[m].body;
            self.bodies[b].vel = self.bodies[mb].vel_at(o) + out * LETGO;
            self.bodies[b].w = self.rng.dir() * 0.05;
        }
        if !free.is_empty() { self.changed += 1; }
        self.mag.holds.retain(|h| !free.iter().any(|f| f.0 == h.body));
        for x in 0..self.mag.holds.len() {
            let h = &mut self.mag.holds[x];
            let landed = h.seat && h.t < 1.0 && h.t + DT * 2.5 >= 1.0;
            h.t = (h.t + DT * 2.5).min(1.0);
            let h = self.mag.holds[x].clone();
            let (p, q) = self.pose(h.magnet);
            let u = h.t * h.t * (3.0 - 2.0 * h.t);
            let (at, r) = (h.from.lerp(h.at, u), if h.t >= 1.0 { h.rot } else { mixq(h.was, h.rot, u) });
            let mv = self.bodies[self.parts[h.magnet].body].vel_at(p);
            let b = &mut self.bodies[h.body];
            (b.pos, b.rot, b.vel, b.w) = (p + q.rot(at), q.mul(r).norm(), mv, ZERO);
            if landed { self.seated(h.magnet, h.hit); }
        }
        self.strike();
    }
    /// The bar has come down on the poles: say so then, not while it is still on its way.
    fn seated(&mut self, m: usize, v: f32) {
        let all = self.magnets();
        let at = self.poles(m).0;
        if v < SOFT { self.emit("seat", at, v); }
        let what = if all.iter().any(|&m| self.pulls(m)) { format!("The {} is closed.", self.magnet_name(m)) } else if let Some(&m) = all.iter().find(|&&m| self.shielded(m)) { format!("Only the {} is left, shut in by its shield.", self.magnet_name(m)) } else { "Every magnet is closed.".to_string() };
        self.say(format!("Keeper on. {what}"), 3);
    }
    /// The speed two bodies go on at once they stick.
    fn shared(&self, a: usize, b: usize) -> V3 { let (a, b) = (&self.bodies[a], &self.bodies[b]); (a.vel * a.mass + b.vel * b.mass) * (1.0 / (a.mass + b.mass)) }
    /// Fix a body to a magnet where it is.
    fn catch(&mut self, b: usize, m: usize) {
        let mb = self.parts[m].body;
        if !self.bodies[mb].fixed { self.bodies[mb].vel = self.shared(b, mb); }
        let (p, q) = self.pose(m);
        let bd = &self.bodies[b];
        let (at, rot) = (q.inv(bd.pos - p), q.conj().mul(bd.rot).norm());
        self.mag.holds.push(Hold { body: b, magnet: m, seat: false, at, rot, from: at, was: rot, t: 1.0, slid: 0.0, face: None, hit: 0.0 });
    }
    fn slam(&mut self, m: usize, i: usize, v: f32, at: V3) {
        let b = self.parts[i].body;
        if let Some(r) = self.mag.rung.iter_mut().find(|r| r.0 == m && r.1 == b) { r.2 = 3.0; return; }
        let fresh = !self.mag.rung.iter().any(|r| r.0 == m && r.2 > 2.0);
        self.mag.rung.push((m, b, 3.0));
        if !fresh { return; }
        self.slip("Slammed steel into a magnet", 15);
        for (k, f) in [(m, 0.2), (i, 0.5)] { if self.bodies[self.parts[k].body].fixed && k == i { continue; } let l = self.parts[k].value * f; self.parts[k].value -= l; self.lost += l; }
        self.parts[m].open = 1.0;
        self.emit("slam", at, v);
        self.say(format!("{} slammed into a magnet and cracked it.", self.parts[i].name), 2);
        let d = (self.eye - at).len();
        self.shake = self.shake.max((1.0 - d / 25.0).clamp(0.1, 0.7));
    }
    /// Is there steel lying where a keeper has to go?
    pub fn blocked(&self, m: usize) -> bool {
        let (h, (p, q)) = (self.parts[m].half, self.pose(m));
        self.mag.holds.iter().filter(|x| x.magnet == m && !x.seat).any(|x| {
            let b = &self.bodies[x.body];
            self.parts.iter().filter(|c| c.alive && c.body == x.body).any(|c| (-4..=4).any(|k| (-1..=1).any(|j| {
                let w = p + q.rot(v(h.x * k as f32 * 0.23, h.y * j as f32 * 0.72, h.z + 0.14));
                c.sdf(b.rot.inv(w - b.pos)).0 < 0.06
            })))
        })
    }
    fn seat_keepers(&mut self) {
        for i in 0..self.parts.len() {
            if self.parts[i].role != Role::Keeper || !self.parts[i].alive { continue; }
            let b = self.parts[i].body;
            if self.bodies[b].fixed || !self.bodies[b].alive || self.held(b).is_some_and(|h| h.seat) { continue; }
            // one gripped on the wrong face seats too, once it is dragged round to the front
            let on = self.held(b).cloned();
            for m in self.magnets() {
                if on.as_ref().is_some_and(|h| h.magnet != m || h.slid <= 0.0) { continue; }
                if !self.pulls(m) || self.parts[m].body == b { continue; }
                let (p, q) = self.pose(m);
                let (h, k) = (self.parts[m].half, self.parts[i].half);
                let l = q.inv(self.ppos(i) - p);
                let seat = v(0.0, 0.0, h.z + k.y + 0.01);
                let off = (l - seat).len();
                // close enough, or one end of the bar already touches the poles
                if l.z < h.z - 0.1 || off > 1.6 { continue; }
                if off > 1.0 && self.near_steel(b, p + q.rot(v(l.x.clamp(-h.x, h.x), l.y.clamp(-h.y, h.y), h.z))).is_none_or(|n| n.0 > 0.35) { continue; }
                self.mag.holds.retain(|h| h.body != b);
                if self.blocked(m) {
                    if let Some(h) = &on { self.mag.holds.push(h.clone()); }
                    if self.mag.told <= 0.0 { self.mag.told = 4.0; self.say("Something lies across the poles. Slide it off first.", 1); self.beep_at_eye("deny"); }
                    continue;
                }
                let speed = (self.bodies[b].vel - self.bodies[self.parts[m].body].vel_at(p)).len();
                let at = self.poles(m).0;
                if speed >= SOFT { self.slam(m, i, speed, at); }
                // the bar lies along the magnet, whichever way round is nearer
                let pr = self.parts[i].rot;
                let now = q.conj().mul(self.bodies[b].rot).norm();
                let want = [1.0f32, -1.0].into_iter().flat_map(|a| [1.0f32, -1.0].map(|c| { let z = X * a; let y = Z * c; Q::axes(y.cross(z), y, z) })).map(|w| w.mul(pr.conj()).norm()).max_by(|a, b| dotq(*a, now).abs().total_cmp(&dotq(*b, now).abs())).unwrap();
                let off = want.rot(self.parts[i].pos);
                self.mag.holds.push(Hold { body: b, magnet: m, seat: true, at: seat - off, rot: want, from: q.inv(self.bodies[b].pos - p), was: now, t: 0.0, slid: 0.0, face: None, hit: speed.min(SOFT) });
                if matches!(self.grab, Some((g, _, _)) if self.parts[g].body == b) { self.grab = None; self.input.grab = false; }
                self.changed += 1;
                break;
            }
        }
    }
    /// A keeper that some magnet still needs: there are no more left than magnets without one. Gives that magnet.
    pub fn last_keeper(&self, i: usize) -> Option<usize> {
        if self.parts[i].role != Role::Keeper || self.held(self.parts[i].body).is_some_and(|h| h.seat) { return None; }
        let left = self.parts.iter().filter(|p| p.alive && p.role == Role::Keeper && !self.held(p.body).is_some_and(|h| h.seat)).count();
        let need: Vec<usize> = self.magnets().into_iter().filter(|&m| self.parts[m].content > 0.0 && !self.mag.holds.iter().any(|h| h.seat && h.magnet == m)).collect();
        if left <= need.len() { need.last().copied() } else { None }
    }
    /// The open magnet nearest to a loose body.
    pub(crate) fn puller(&self, b: usize) -> Option<usize> {
        let c = self.bodies[b].pos;
        self.magnets().into_iter().filter(|&m| self.pulls(m) && self.parts[m].body != b).min_by(|&x, &y| (self.poles(x).0 - c).len().total_cmp(&(self.poles(y).0 - c).len()))
    }
    pub fn magnet_name(&self, m: usize) -> &'static str { match self.parts[m].label { "PORT" => "port magnet", "STARBOARD" => "starboard magnet", "MIDDLE" => "middle magnet", "STOCK" => "stock magnet", "LONG ARM" => "long arm magnet", "SHORT ARM" => "short arm magnet", "PORTAL" => "portal magnet", "HALL" => "hall magnet", "ENGINE" => "engine magnet", _ => "hold magnet" } }
    /// Drag a gripped piece sideways and it comes off. Straight off, it never will. True while the magnet still has it.
    pub(crate) fn magnet_drag(&mut self, b: usize, p: V3, want: V3) -> bool {
        let Some(h) = self.held(b).cloned() else { return false };
        let (mp, mq) = self.pose(h.magnet);
        let c = self.bodies[b].pos;
        let mut q = self.parts[h.magnet].clone();
        (q.pos, q.rot) = (ZERO, QI);
        // the face it was gripped on stays the face, also once it hangs over the edge
        let n = mq.rot(h.face.unwrap_or_else(|| q.sdf(mq.inv(c - mp)).1));
        if let Some(x) = self.mag.holds.iter_mut().find(|x| x.body == b) { x.face = Some(mq.inv(n)); }
        let d = want - p;
        let side = d.off(n);
        if side.len() < 0.4 {
            if d.dot(n) > 1.5 && self.mag.told <= 0.0 { self.mag.told = 5.0; self.say("The magnet has it. Drag it sideways to slide it off.", 1); }
            return true;
        }
        if self.bodies[b].mass * PULL * 0.35 > self.grip() {
            if self.mag.told <= 0.0 { self.mag.told = 5.0; self.say("Too heavy to slide. Close the magnet, or cut the piece smaller.", 1); self.beep_at_eye("deny"); }
            return true;
        }
        // it creeps along the face, and lets go once it has come far enough
        let go = side.limit(SLIDING) * DT;
        let x = self.mag.holds.iter_mut().find(|x| x.body == b).unwrap();
        let was = (x.slid / 0.4) as u32;
        x.at += mq.inv(go);
        x.slid += go.len();
        let far = x.slid;
        if (far / 0.4) as u32 != was { self.emit("slide", p, 6.0); self.changed += 1; }
        if far < SLIDE { return true; }
        self.bodies[b].vel = side.norm() * SLIDING;
        self.mag.holds.retain(|x| x.body != b);
        self.mag.numb.push((b, 1.5));
        self.emit("slide", p, self.bodies[b].mass.sqrt());
        self.changed += 1;
        false
    }
    /// Pulled steel that meets the player on its way.
    fn strike(&mut self) {
        if self.phase != Phase::Play || self.mag.hurt > 0.0 { return; }
        let mine = self.grab.map(|g| self.parts[g.0].body);
        for b in 1..self.bodies.len() {
            if self.mag.pull.get(b).copied().unwrap_or(0.0) < 0.3 || !self.bodies[b].alive || Some(b) == mine || self.held(b).is_some() { continue; }
            let bd = &self.bodies[b];
            if (bd.pos - self.eye).len() > bd.radius + 1.0 { continue; }
            let rel = bd.vel_at(self.eye) - self.vel;
            if rel.len() < STRUCK || rel.dot(self.eye - bd.pos) < 0.0 { continue; }
            let l = bd.rot.inv(self.eye - bd.pos);
            if !self.parts.iter().any(|p| p.alive && p.body == b && p.sdf(l).0 < 0.6) { continue; }
            self.mag.hurt = 1.0;
            self.vel += rel * 0.5;
            let m = bd.mass;
            self.slip("Stood in the way of pulled steel", 15);
            self.hit(((rel.len() - 1.5) * 7.0 * (m / 120.0).clamp(0.3, 1.0)).min(25.0), "Pulled steel hit you and the suit failed. Never stand between loose steel and an open magnet.");
            self.say("Pulled steel hit you. Keep out from between loose steel and an open magnet.", 2);
            return;
        }
    }
    /// A shot into a magnet. Enough of them in a row end its field for good.
    pub fn sear(&mut self, m: usize, at: V3) {
        if self.parts[m].content <= 0.0 || self.mag.hot.iter().any(|h| h.0 == m) { return; }
        self.mag.hot.push((m, SOAK));
        self.parts[m].heat += 0.53;
        if self.parts[m].heat <= 1.0 {
            self.emit("alarm", at, 0.8);
            if self.mag.told <= 0.0 { self.mag.told = 1.0; self.say(if self.parts[m].heat < 0.6 { "Heat kills a magnet for good, and most of its pay with it." } else { "Stop. One more shot and this magnet is dead." }, 1); }
            return;
        }
        self.parts[m].content = 0.0;
        self.parts[m].on = false;
        let l = self.parts[m].value * 0.8;
        self.parts[m].value -= l;
        self.lost += l;
        self.slip("Burned out a magnet", 20);
        self.emit("done", at, 1.0);
        self.say(format!("The {} is dead. {} marks lost.", self.magnet_name(m), l.round()), 2);
    }
    /// A magnet on its way into a bay with its poles bare. Pays half.
    pub(crate) fn sent_open(&mut self, m: usize) {
        self.mag.bare = self.parts[m].role == Role::Magnet && self.parts[m].content <= 0.0;
        if !self.pulls(m) { return; }
        let l = self.parts[m].value * 0.5;
        self.parts[m].value -= l;
        self.lost += l;
        self.mag.bare = true;
        self.slip("Sent an open magnet to a bay", 15);
        let at = self.ppos(m);
        self.emit("slam", at, 5.0);
        self.say("The magnet went in open and snapped on to the gate. Half its pay is gone.", 2);
    }
    /// Keepers that travel with a body because they sit on its magnets.
    pub(crate) fn riders(&self, b: usize) -> Vec<usize> { self.mag.holds.iter().filter(|h| h.seat && self.parts[h.magnet].body == b).map(|h| h.body).collect() }
    /// At the start of a shift, whatever was built on to a magnet with a grip is held by its field alone.
    pub(crate) fn magnet_catch(&mut self) {
        self.mag = Magnets::default();
        for k in 0..self.joints.len() {
            if self.joints[k].kind != Kind::Grip { continue; }
            self.joints[k].alive = false;
            let (a, m) = (self.joints[k].a, self.joints[k].b);
            // a bale and what is tied to it move as one
            let mut set = vec![a];
            let mut n = 0;
            while n < set.len() { for j in self.joints.iter().filter(|j| j.alive && j.kind != Kind::Grip) { for (x, y) in [(j.a, j.b), (j.b, j.a)] { if x == set[n] && !set.contains(&y) { set.push(y); } } } n += 1; }
            let mass: f32 = set.iter().map(|&i| self.parts[i].mass).sum();
            let com = set.iter().fold(ZERO, |s, &i| s + self.parts[i].pos * self.parts[i].mass) * (1.0 / mass);
            let (mut inertia, mut radius) = (0.0, 0.0f32);
            for &i in &set { let p = &self.parts[i]; let d = p.pos - com; inertia += p.mass * (d.dot(d) * 0.67 + p.half.dot(p.half) * 0.25); radius = radius.max(d.len() + p.radius); }
            let b = self.bodies.len();
            self.bodies.push(Body { pos: com, rot: QI, vel: ZERO, w: ZERO, mass, inertia: inertia.max(1.0), radius, fixed: false, alive: true });
            for j in &mut self.joints { if j.alive && set.contains(&j.a) { j.pos -= com; } }
            for &i in &set { self.parts[i].pos -= com; self.parts[i].body = b; }
            self.catch(b, m);
        }
    }
}
fn dotq(a: Q, b: Q) -> f32 { a.x * b.x + a.y * b.y + a.z * b.z + a.w * b.w }
fn mixq(a: Q, b: Q, t: f32) -> Q {
    let s = if dotq(a, b) < 0.0 { -1.0 } else { 1.0 };
    let f = |x: f32, y: f32| x * (1.0 - t) + y * s * t;
    Q { x: f(a.x, b.x), y: f(a.y, b.y), z: f(a.z, b.z), w: f(a.w, b.w) }.norm()
}
