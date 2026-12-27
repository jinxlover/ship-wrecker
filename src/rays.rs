//! Radiation. A sealed source shines in straight lines. What reaches you falls with the square of distance and with
//! every piece of metal on the line, tested against the same shapes the laser and collision use, wherever they are now.
use crate::math::*;
use crate::ships::*;
use crate::sim::*;

/// Seconds in the open, one metre from the source, that use up the whole dose limit. Four times as long at two metres.
pub const STAY: f32 = 1.1;
/// What it costs in safety to leave a bare source on the ship.
pub const BARE: u32 = 60;
/// Every twentieth of the dose limit costs this much safety, so the whole limit costs all of it.
pub const TWENTIETH: u32 = 5;

/// A point in lit air for the suit's camera to show: where, which way the ray goes, how strong, and whether it is only what a cut would light.
#[derive(Clone, Copy, Debug)]
pub struct Mote { pub p: V3, pub d: V3, pub rate: f32, pub ghost: bool }
#[derive(Clone, Default, Debug)]
pub struct Rad {
    /// Share of the limit taken so far, and how much more each second here.
    pub dose: f32, pub rate: f32, pub motes: Vec<Mote>,
    /// The shield under the crosshair: 0 none, 1 a cut would light something, 2 other metal still shades what is behind it.
    pub shade: u8,
    pub marks: u32, pub n: u32,
}
/// What one part lets through.
pub fn passes(p: &Part) -> f32 {
    match p.style {
        Style::Lead | Style::Cask => 0.01,
        Style::Tank | Style::Engine | Style::Battery | Style::Winch | Style::Pump | Style::Cradle | Style::Oven => 0.3,
        Style::Skin | Style::Deck | Style::Bulkhead | Style::Frame | Style::Beam | Style::Pylon | Style::Door | Style::Locker | Style::Console | Style::Breaker => 0.7,
        _ => 1.0,
    }
}

impl Game {
    pub fn load_rays(&mut self) {
        self.rad = Rad::default();
    }
    /// The share of the source's rays that gets from `a` to `to`. `skip` leaves out one part, to see what taking it away would do.
    pub fn through(&self, a: V3, to: V3, skip: usize) -> f32 {
        let (d, l) = ((to - a).norm(), (to - a).len());
        let mut k = 1.0;
        for (i, p) in self.parts.iter().enumerate() {
            if !p.alive || i == skip { continue; }
            let f = passes(p);
            if f >= 1.0 { continue; }
            let b = &self.bodies[p.body];
            let pp = if b.fixed { p.pos } else { b.at(p.pos) };
            let r = pp - a;
            let tc = r.dot(d).clamp(0.0, l);
            let off = r - d * tc;
            if off.dot(off) > p.radius * p.radius { continue; }
            let pq = if b.fixed { p.rot } else { b.rot.mul(p.rot) };
            let (lo, ld) = (pq.inv(a - pp), pq.inv(d));
            if p.prims.iter().any(|q| q.ray(q.rot.inv(lo - q.pos), q.rot.inv(ld)).is_some_and(|(t, _)| t < l)) { k *= f; }
        }
        k
    }
    /// Dose per second at a point, as a share of the limit.
    pub fn dose_at(&self, p: V3, skip: usize) -> f32 {
        self.hot_dose(p, skip)
    }
    pub fn rays(&mut self) {
        self.rad.rate = 0.0;
        self.rad.motes.clear();
        self.rad.n = self.rad.n.wrapping_add(1);
        if !self.lit() { return; }
        let r = self.dose_at(self.eye, usize::MAX);
        self.rad.rate = r;
        self.rad.dose += r * DT;
        while self.rad.marks < 20 && self.rad.dose * 20.0 >= (self.rad.marks + 1) as f32 {
            self.rad.marks += 1;
            // strong light can take several in one second, and each of them counts
            match self.slips.iter_mut().find(|s| s.cost == TWENTIETH && s.name.starts_with("Took a dose")) { Some(s) => { s.count += 1; } None => self.slip("Took a dose, a twentieth of the limit", TWENTIETH) }
            if self.rad.marks % 5 != 0 && self.rad.marks != 1 { continue; }
            self.say(match self.rad.marks { 1 => "You are taking a dose. It does not come back, and it costs safety.", 5 => "A quarter of your dose limit is gone.", 10 => "Half your dose limit is gone. Get metal between you and the source.", _ => "Three quarters gone. Get out of the light." }, 2);
            let p = self.eye; self.emit("dose", p, 1.0);
        }
        if self.rad.dose >= 1.0 { self.rad.dose = 1.0; self.suit = 0.0; self.why = "You reached your dose limit and the yard pulled you out. Keep metal between you and the source, or stay further off."; }
        self.sweep();
    }
    /// The suit's camera: look for lit air ahead, out to the reach of the laser and a little past it.
    fn sweep(&mut self) {
        let (f, r, u, e) = (self.fwd(), self.right(), self.up(), self.eye);
        // aiming at a shield: what would light up if it went?
        let ghost = self.aim.part.filter(|&i| self.aim.t < LASER_RANGE && passes(&self.parts[i]) < 0.2 && !(self.loose(i) && self.hot().next().is_some()));
        let around: Vec<V3> = self.hot().map(|(i, _)| self.ppos(i)).collect();
        if around.is_empty() { self.rad.shade = 0; return; }
        let seen = |p: V3| { let d = p - e; let z = d.dot(f); z > 1.0 && z < 34.0 && d.dot(r).abs() < z && d.dot(u).abs() < z * 0.65 };
        for k in 0..12 {
            // half the looks go wherever the player faces, half close round the source, where there is most to see
            let p = if k % 2 == 0 { let z = 1.2 + 26.0 * self.rng.f().powf(0.8); e + f * z + r * (z * self.rng.r(-0.95, 0.95)) + u * (z * self.rng.r(-0.6, 0.6)) } else { around[k / 2 % around.len()] + self.rng.dir() * self.rng.r(0.6, 9.0) };
            if !seen(p) { continue; }
            let rate = self.dose_at(p, usize::MAX);
            if rate > 0.0012 { self.rad.motes.push(Mote { p, d: self.ray_from(p), rate, ghost: false }); }
        }
        // straight on from the source through the shield, to what lies in its shade
        let Some(i) = ghost else { self.rad.shade = 0; return };
        let mut hits = 0;
        for k in 0..4 {
            let s = around[(self.rad.n as usize + k) % around.len()];
            let on = self.aim.p + (r * self.rng.r(-1.1, 1.1)) + u * self.rng.r(-1.1, 1.1);
            let d = (on - s).norm();
            let p = on + d * self.rng.r(0.3, 6.0);
            let (now, then) = (self.dose_at(p, usize::MAX), self.dose_at(p, i));
            if then > now * 4.0 && then > 0.0012 { hits += 1; if seen(p) { self.rad.motes.push(Mote { p, d, rate: then, ghost: true }); } }
        }
        if hits > 0 { self.rad.shade = 1; } else if self.rad.shade == 0 || self.rad.n % 40 == 0 { self.rad.shade = 2; }
    }
    /// The shift is ending. A source still bare on the ship is somebody else's dose.
    pub fn left_out(&mut self) {
        if self.hot().next().is_some() { self.slip("Left a hot source on the ship", BARE); }
    }
}
