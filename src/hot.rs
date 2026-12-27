//! Ships that carry several bare sources at once. Each is a part of its own that shines wherever it goes, by the
//! same rule as `rays.rs`: strength over distance squared, times what gets through everything on the straight line.
//! A part's strength is kept in `param[3]`; the source of the Honest Shadow is 1.
use crate::math::*;
use crate::rays::STAY;
use crate::ships::*;
use crate::sim::*;

/// What a source costs when it arrives with other metal still on it.
pub const FOUL: u32 = 40;

/// How fast the housing's spring sends the heat source off, in metres a second.
pub const SPRING: f32 = 0.7;

impl Game {
    /// The bare sources aboard or adrift: which part, and how strong.
    pub fn hot(&self) -> impl Iterator<Item = (usize, f32)> + '_ { self.parts.iter().enumerate().filter(|(_, p)| p.alive && p.param[3] > 0.0).map(|(i, p)| (i, p.param[3])) }
    /// Is anything shining at all?
    pub fn lit(&self) -> bool { self.rad.part.is_some() || self.hot().next().is_some() }
    /// Dose per second at a point from the sources that are parts, as a share of the limit.
    pub fn hot_dose(&self, p: V3, skip: usize) -> f32 {
        self.hot().map(|(i, k)| { let s = self.ppos(i); let r2 = (p - s).dot(p - s).max(0.5); let open = k / (STAY * r2); if open < 1e-5 { 0.0 } else { open * self.through(s, p, skip) } }).sum()
    }
    /// The source that lights a point the most: where it is and what it is called.
    pub fn brightest(&self, p: V3) -> (Option<V3>, &'static str) {
        let all = self.source().map(|s| (s, 1.0, "source")).into_iter().chain(self.hot().map(|(i, k)| (self.ppos(i), k, if self.parts[i].name == "Hot core" { "hot core" } else { "heat source" })));
        let best = all.map(|(s, k, n)| (s, k * self.through(s, p, usize::MAX) / (p - s).dot(p - s).max(0.5), n)).max_by(|a, b| a.1.total_cmp(&b.1));
        best.map_or((None, ""), |b| (Some(b.0), b.2))
    }
    /// The way the strongest light at a point is travelling.
    pub fn ray_from(&self, p: V3) -> V3 { self.brightest(p).0.map_or(ZERO, |s| (p - s).norm()) }
    /// A source still fixed to something other than its own cask. The yard will not touch it, so the whole piece is lost.
    pub fn hot_load(&self, body: usize) -> bool {
        let mine = || self.parts.iter().filter(move |p| p.alive && p.body == body);
        mine().any(|p| p.param[3] > 0.0) && mine().any(|p| p.param[3] <= 0.0 && p.style != Style::Cask)
    }
    /// A source lies on rails in its housing or cask (`param[2]` names it). Once nothing holds it, it can only slide
    /// straight out along its own length, whatever pulls at it, and it is free as soon as it is clear. The heat source has a
    /// spring behind it as well, so it goes by itself.
    pub fn rails(&mut self) {
        for i in 0..self.parts.len() {
            let p = &self.parts[i];
            if !p.alive || p.param[3] <= 0.0 || p.param[2] <= 0.0 || self.joints.iter().any(|j| j.alive && (j.a == i || j.b == i)) { continue; }
            let (h, b) = (p.param[2] as usize, p.body);
            let hb = self.parts[h].body;
            if !self.parts[h].alive || hb == b { continue; }
            let ((hp, _), (ip, iq)) = (self.pose(h), self.pose(i));
            let at = iq.inv(ip - hp);
            if at.z > self.parts[i].half.z * 2.0 + 0.05 || at.z < -0.4 || v(at.x, at.y, 0.0).len() > 0.2 { continue; }
            let (axis, base, w) = (iq.rot(Z), self.bodies[hb].vel_at(ip), self.bodies[hb].w);
            let along = (self.bodies[b].vel - base).dot(axis).max(if self.parts[i].role == Role::Source { SPRING } else { 0.0 });
            self.bodies[b].vel = base + axis * along;
            self.bodies[b].w = w;
        }
    }
    /// Coils cut off from the supply that still hold charge.
    pub fn draining(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.parts.len()).filter(|&i| { let p = &self.parts[i]; p.alive && p.role == Role::Coil && p.content > 0.02 && !self.powered(i) })
    }
    pub fn foul_load(&mut self, lost: f32) {
        self.slip("Sent a source in with metal on it", FOUL);
        self.say(format!("Cut a source free before you send it. {} marks lost", lost.round().max(1.0)), 2);
        let p = self.eye;
        self.emit("deny", p, 1.0);
    }
}
