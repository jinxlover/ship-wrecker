//! Radiation. A sealed source shines in straight lines. What reaches you falls with the square of distance and with
//! every piece of metal on the line, tested against the same shapes the laser and collision use, wherever they are now.
use crate::math::*;
use crate::ships::*;
use crate::sim::*;

/// Seconds in the open, one metre from the source, that use up the whole dose limit. Four times as long at two metres.
pub const STAY: f32 = 1.1;
/// How fast the motor winds the source along its tube, in metres a second. The hand crank manages a third of it.
pub const WIND: f32 = 1.0;
/// How near the winding gear you have to be to turn it by hand.
pub const CRANK_REACH: f32 = 3.2;
/// How far something has to be from the tube before the source can pass.
pub const CLEAR: f32 = 0.5;
/// What it costs in safety to be done with the source without winding it home.
pub const BARE: u32 = 60;
/// The share of the dose limit that fogs a film box.
pub const FOG: f32 = 0.055;
/// Every twentieth of the dose limit costs this much safety, so the whole limit costs all of it.
pub const TWENTIETH: u32 = 5;

/// What one ship has for the source to run through. The rule is the same for all of them.
pub struct Route {
    /// From where the source starts to its place in the flask.
    pub path: &'static [V3],
    /// Which points of the path it can rest at. The last is home.
    pub stops: &'static [usize],
    /// The point where the tube ends and the flask begins.
    pub port: usize,
    /// How far the tube reaches on into the flask.
    pub inside: f32,
    /// What to say of each part lying on the tube, by name. The last line stands for any other.
    pub jams: &'static [(&'static str, &'static str)],
    /// Said once, when the source can no longer be wound home. None: the usual line, and a cut tube is not looked for.
    pub lost: Option<&'static str>,
    /// Said when the source reaches home.
    pub safe: &'static str,
}
/// The route for a ship, by its place in the list. Ships with no source never ask.
pub fn route(which: usize) -> &'static Route { if which == witness::WHICH { &witness::ROUTE } else { &SHADOW } }
static SHADOW: Route = Route { path: &shadow::PATH, stops: &shadow::STOPS, port: 5, inside: 0.9,
    jams: &[("Broken block", "Stuck. A broken lead block is clamped across the tube ahead of the middle cup."), ("Slipped slab", "Stuck. A slab of the wall has slipped onto the tube."), ("", "Stuck. Torn steel of the customer's keel is lying on the tube.")],
    lost: None,
    safe: "The source is home and the ship is dark. The flask's back is open under its red plug, so keep the plug on." };

/// A point in lit air for the suit's camera to show: where, which way the ray goes, how strong, and whether it is only what a cut would light.
#[derive(Clone, Copy, Debug)]
pub struct Mote { pub p: V3, pub d: V3, pub rate: f32, pub ghost: bool }
#[derive(Clone, Default, Debug)]
pub struct Rad {
    /// The tube the source is sitting in, or the flask once it is home. None if the ship has no source, or it has left.
    pub part: Option<usize>, pub at: V3,
    /// How far along the path from the tip it is, and where it is being wound to.
    pub s: f32, pub goal: Option<f32>, pub home: bool,
    /// Share of the limit taken so far, and how much more each second here.
    pub dose: f32, pub rate: f32, pub motes: Vec<Mote>,
    /// Would cutting the shield under the crosshair light the film?
    pub film: bool,
    /// The shield under the crosshair: 0 none, 1 a cut would light something, 2 other metal still shades what is behind it.
    pub shade: u8,
    /// What has been said once: film fogging, flask open, no way left to wind.
    pub told: [bool; 3],
    pub marks: u32, pub n: u32,
}
/// Length of Honest Shadow's path from the tip to one of its points.
pub fn mile(k: usize) -> f32 { span(&shadow::PATH, k) }
/// Length of a path from its start to one of its points.
fn span(path: &[V3], k: usize) -> f32 { path[..=k].windows(2).map(|w| (w[1] - w[0]).len()).sum() }
/// The point on the path a given length from the tip.
pub fn on_path(path: &[V3], s: f32) -> V3 {
    let mut left = s.max(0.0);
    for w in path.windows(2) { let l = (w[1] - w[0]).len(); if left <= l { return w[0].lerp(w[1], left / l); } left -= l; }
    path[path.len() - 1]
}
/// What one part lets through.
pub fn passes(p: &Part) -> f32 {
    // the flask and its plug are a hand's breadth of lead: closed, it is safe to hug
    if matches!(p.role, Role::Flask | Role::Plug) { return 0.0002; }
    match p.style {
        Style::Lead => 0.01,
        // three fingers of steel
        Style::Keel => 0.1,
        Style::Tank | Style::Engine | Style::Battery | Style::Winch | Style::Pump | Style::Cradle => 0.3,
        Style::Skin | Style::Deck | Style::Bulkhead | Style::Frame | Style::Beam | Style::Pylon | Style::Door | Style::Locker | Style::Console | Style::Holder | Style::Breaker => 0.7,
        _ => 1.0,
    }
}

impl Game {
    pub fn way(&self) -> &'static Route { route(self.which) }
    fn mile(&self, k: usize) -> f32 { span(self.way().path, k) }
    fn stop_at(&self, k: usize) -> f32 { let w = self.way(); self.mile(w.stops[k.min(w.stops.len() - 1)]) }
    pub fn home_at(&self) -> f32 { self.stop_at(usize::MAX) }
    pub fn load_rays(&mut self) {
        self.rad = Rad::default();
        if self.parts.iter().any(|p| p.role == Role::Flask) { self.rad.part = self.tube_at(0.0); if let Some(i) = self.rad.part { self.rad.at = self.local(i, self.way().path[0]); } }
    }
    /// Where the source is, while it is out of its flask.
    pub fn source(&self) -> Option<V3> { self.rad.part.filter(|&i| self.parts[i].alive).map(|i| self.world(i, self.rad.at)) }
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
        let Some(s) = self.source() else { return 0.0 };
        let r2 = (p - s).dot(p - s).max(0.5);
        self.through(s, p, skip) / (STAY * r2)
    }
    /// The tube, still fixed to the ship, that the path runs through at `s`.
    fn tube_at(&self, s: f32) -> Option<usize> {
        let p = on_path(self.way().path, s);
        (0..self.parts.len()).filter(|&i| { let q = &self.parts[i]; q.alive && q.role == Role::GuideTube && !self.loose(i) })
            .map(|i| (i, self.parts[i].sdf(p).0)).filter(|&(_, d)| d < 0.35).min_by(|a, b| a.1.total_cmp(&b.1)).map(|a| a.0)
    }
    fn piece(&self, r: Role) -> Option<usize> { (0..self.parts.len()).find(|&i| self.parts[i].alive && self.parts[i].role == r && !self.loose(i)) }
    /// Something lying on the tube, cut loose or not, somewhere between two places. It has to be hauled clear.
    pub fn jammed(&self, a: f32, b: f32) -> Option<usize> {
        (0..self.parts.len()).filter(|&i| { let p = &self.parts[i]; p.alive && p.role == Role::Jam && p.param[0] > a.min(b) && p.param[0] < a.max(b) && { let b = &self.bodies[p.body]; p.sdf(b.rot.inv(self.bodies[0].at(on_path(self.way().path, p.param[0])) - b.pos)).0 < CLEAR } })
            .min_by(|&i, &j| (self.parts[i].param[0] - a).abs().total_cmp(&(self.parts[j].param[0] - a).abs()))
    }
    /// The next stop inward or outward.
    fn stop(&self, inward: bool) -> Option<f32> {
        let s = self.rad.s;
        if inward { self.way().stops.iter().map(|&k| self.mile(k)).find(|&m| m > s + 0.05) } else { self.way().stops.iter().rev().map(|&k| self.mile(k)).find(|&m| m < s - 0.05) }
    }
    /// Why the source cannot be wound to `goal`, if it cannot.
    pub fn stuck(&self, goal: f32) -> Option<&'static str> {
        let s = self.rad.s;
        if self.rad.part.is_some_and(|i| self.loose(i)) { return Some("The tube holding the source has come off the ship. It cannot be wound."); }
        if self.piece(Role::Winder).is_none() { return Some("The winding gear is gone."); }
        if self.piece(Role::Flask).is_none() { return Some("The flask is gone. There is nowhere to wind the source to."); }
        if let Some(i) = self.jammed(s, goal) {
            if self.loose(i) { return Some("Stuck. What you cut free is still lying on the tube. Haul it clear."); }
            let jams = self.way().jams;
            return jams.iter().find(|j| j.0 == self.parts[i].name).or(jams.last()).map(|j| j.1);
        }
        let n = ((goal - s).abs() / 0.4).ceil() as i32;
        if (0..=n).any(|k| { let m = s + (goal - s) * k as f32 / n as f32; m < self.mile(self.way().port) + self.way().inside && self.tube_at(m).is_none() }) { return Some("The tube is cut. The source cannot pass."); }
        None
    }
    /// Is there no way left to wind the source home, whatever is cleared off the tube?
    pub fn stranded(&self) -> bool {
        let (s, n) = (self.rad.s, 24);
        self.rad.part.is_some_and(|i| self.loose(i)) || self.piece(Role::Winder).is_none() || self.piece(Role::WindIn).is_none() || self.piece(Role::Flask).is_none()
            || (0..=n).any(|k| { let m = s + (self.home_at() - s) * k as f32 / n as f32; m < self.mile(self.way().port) + self.way().inside && self.tube_at(m).is_none() })
    }
    pub fn wind_prompt(&self, inward: bool) -> Option<String> {
        if self.rad.part.is_none() || self.rad.home { return None; }
        if self.rad.goal.is_some() { return Some("Stop the winding gear".into()); }
        let to = self.stop(inward)?;
        Some(if inward { if to >= self.home_at() - 0.01 { "Wind the source home" } else { "Wind the source to the middle cup" } } else if to < 0.1 { "Wind the source out to the tip" } else { "Wind the source to the middle cup" }.into())
    }
    pub fn wind(&mut self, inward: bool, at: V3) {
        if self.rad.goal.take().is_some() { self.say("Winding stopped.", 1); self.emit("click", at, 1.0); return; }
        let Some(to) = self.stop(inward) else { return };
        let motor = self.piece(Role::Winder).is_some_and(|i| self.powered(i));
        if let Some(why) = self.stuck(to) { self.say(why, 2); self.emit(if motor { "deny" } else { "snag" }, at, 1.0); return; }
        self.rad.goal = Some(to);
        self.emit(if motor { "breaker" } else { "latch" }, at, 1.0);
        self.say(if motor { "Winding. The source is bare until it stops." } else { "No power. You are turning the crank by hand. Stay by the gear. It is slow, and every second lights the film." }, 1);
    }
    pub fn rays(&mut self) {
        self.rad.rate = 0.0;
        self.rad.motes.clear();
        self.rad.n = self.rad.n.wrapping_add(1);
        if self.rad.part.is_none() { return; }
        self.wind_on();
        if self.rad.part.is_none() { return; }
        let r = self.dose_at(self.eye, usize::MAX);
        self.rad.rate = r;
        self.rad.dose += r * DT;
        while self.rad.marks < 20 && self.rad.dose * 20.0 >= (self.rad.marks + 1) as f32 {
            self.rad.marks += 1;
            // strong light can take several in one second, and each of them counts
            match self.slips.iter_mut().find(|s| s.cost == TWENTIETH && s.name.starts_with("Took a dose")) { Some(s) => { s.count += 1; } None => self.slip("Took a dose, a twentieth of the limit", TWENTIETH) }
            if self.rad.marks % 5 != 0 && self.rad.marks != 1 || self.rad.marks == 20 { continue; }
            self.say(match self.rad.marks { 1 => "You are taking a dose. It does not come back, and it costs safety.", 5 => "A quarter of your dose limit is gone.", 10 => "Half your dose limit is gone. Get metal between you and the source.", _ => "Three quarters gone. Get out of the light." }, 2);
            let p = self.eye; self.emit("dose", p, 1.0);
        }
        self.tell();
        if self.rad.dose >= 1.0 { self.rad.dose = 1.0; self.suit = 0.0; self.why = "You reached your dose limit and the yard pulled you out. Keep metal between you and the source, or stay further off."; }
        if self.rad.n % 15 == 0 {
            for i in 0..self.parts.len() {
                if !self.parts[i].alive || self.parts[i].role != Role::Film || self.parts[i].content <= 0.0 { continue; }
                let p = self.ppos(i);
                let d = self.dose_at(p, i) * DT * 15.0 / FOG;
                self.parts[i].content -= d;
                if self.parts[i].content < 0.5 && !self.rad.told[0] && !self.rad.home && (self.way().stops.len() > 2 || self.rad.goal.is_none() || self.parts[i].content < 0.2) { self.rad.told[0] = true; self.say(if self.way().stops.len() > 2 { "The film is fogging. Wind the source back to a cup, or get lead in its way." } else { if self.rad.goal.is_none() && self.rad.s > 0.1 { "The film in the store is fogging. Do not stop the source out on the arm." } else { "The film in the store is fogging. Too little metal covers it now." } }, 2); let e = self.eye; self.emit("dose", e, 1.0); }
                if self.parts[i].content > 0.0 { continue; }
                self.parts[i].content = 0.0;
                self.spoil(i, 0.25, "Fogged film");
                self.say("A box of film has fogged. Light from the source is reaching it.", 2);
                let e = self.eye; self.emit("dose", e, 1.0);
            }
        }
        self.sweep();
    }
    /// Take most of the value off a part and give it the name it has earned.
    fn spoil(&mut self, i: usize, keep: f32, name: &'static str) {
        let l = self.parts[i].value * (1.0 - keep);
        self.parts[i].value -= l;
        self.lost += l;
        self.parts[i].name = name;
    }
    fn wind_on(&mut self) {
        let Some(goal) = self.rad.goal else { return };
        if let Some(why) = self.stuck(goal) { self.rad.goal = None; self.say(why, 2); let (e, m) = (self.eye, self.piece(Role::Winder).is_some_and(|i| self.powered(i))); self.emit(if m { "deny" } else { "snag" }, e, 1.0); return; }
        let Some(w) = self.piece(Role::Winder) else { return };
        let at = self.ppos(w);
        let motor = self.powered(w);
        if !motor && (self.eye - at).len() > CRANK_REACH { if self.time % 2.0 < DT { self.say("The crank has stopped. Go back to the winding gear.", 1); self.emit("click", at, 1.0); } return; }
        let step = if motor { WIND } else { WIND / 3.0 } * DT;
        let d = goal - self.rad.s;
        self.rad.s += d.clamp(-step, step);
        if self.time % if motor { 0.5 } else { 1.5 } < DT { self.emit(if motor { "wind" } else { "crank" }, at, 1.0); }
        let s = self.rad.s;
        if s >= self.home_at() - 1e-3 {
            self.rad.home = true; self.rad.goal = None;
            if let Some(i) = self.piece(Role::Flask) { self.rad.part = Some(i); self.rad.at = self.local(i, self.way().path[self.way().path.len() - 1]); }
            self.say(self.way().safe, 3);
            self.emit("done", at, 1.0);
            return;
        }
        if let Some(i) = self.tube_at(s) { self.rad.part = Some(i); self.rad.at = self.local(i, on_path(self.way().path, s)); }
        if d.abs() <= step { self.rad.goal = None; self.say(if s < 0.1 { "The source is at the tip." } else { "The source is in the middle cup." }, 0); self.emit("done", at, 1.0); }
    }
    /// The suit's camera: look for lit air ahead, out to the reach of the laser and a little past it.
    fn sweep(&mut self) {
        let (f, r, u, e) = (self.fwd(), self.right(), self.up(), self.eye);
        let Some(s) = self.source() else { return };
        // aiming at a shield: what would light up if it went?
        let ghost = self.aim.part.filter(|&i| self.aim.t < LASER_RANGE && passes(&self.parts[i]) < 0.2);
        if self.rad.n % 15 == 0 {
            self.rad.film = ghost.is_some_and(|i| (0..self.parts.len()).any(|f| { let q = &self.parts[f]; q.alive && q.role == Role::Film && q.content > 0.0 && { let p = self.ppos(f); let then = self.dose_at(p, i); then > self.dose_at(p, usize::MAX) * 4.0 && then * 300.0 > FOG } }));
        }
        let seen = |p: V3| { let d = p - e; let z = d.dot(f); z > 1.0 && z < 34.0 && d.dot(r).abs() < z && d.dot(u).abs() < z * 0.65 };
        for k in 0..12 {
            // half the looks go wherever the player faces, half close round the source, where there is most to see
            let p = if k % 2 == 0 { let z = 1.2 + 26.0 * self.rng.f().powf(0.8); e + f * z + r * (z * self.rng.r(-0.95, 0.95)) + u * (z * self.rng.r(-0.6, 0.6)) } else { s + self.rng.dir() * self.rng.r(0.6, 9.0) };
            if !seen(p) { continue; }
            let rate = self.dose_at(p, usize::MAX);
            if rate > 0.0012 { self.rad.motes.push(Mote { p, d: (p - s).norm(), rate, ghost: false }); }
        }
        // straight on from the source through the shield, to what lies in its shade
        let Some(i) = ghost else { self.rad.shade = 0; return };
        let mut hits = 0;
        for _ in 0..4 {
            let on = self.aim.p + (r * self.rng.r(-1.1, 1.1)) + u * self.rng.r(-1.1, 1.1);
            let d = (on - s).norm();
            let p = on + d * self.rng.r(0.3, 6.0);
            let (now, then) = (self.dose_at(p, usize::MAX), self.dose_at(p, i));
            if then > now * 4.0 && then > 0.0012 { hits += 1; if seen(p) { self.rad.motes.push(Mote { p, d, rate: then, ghost: true }); } }
        }
        if hits > 0 { self.rad.shade = 1; } else if self.rad.shade == 0 || self.rad.n % 40 == 0 { self.rad.shade = 2; }
    }
    /// A piece has gone into a bay. A bare source inside it is a mishap, and the flask is worth little without its source.
    pub fn banked(&mut self, i: usize) {
        if self.rad.part == Some(i) && self.rad.home {
            self.rad.part = None;
            if !self.plugged() { self.slip("Sent an open flask to the yard", 20); self.say("That flask went out with its back open.", 2); }
        } else if self.rad.part == Some(i) {
            self.rad.part = None; self.rad.goal = None;
            self.slip("Sent a bare source to the yard", BARE);
            self.say("That piece held the source, bare. The flask is worth little without it.", 2);
            self.empty_flask();
        } else if self.parts[i].role == Role::Flask && !self.rad.home { self.empty_flask(); }
    }
    /// Things the player must hear of the moment they happen: the flask opened, or the last way to wind the source gone.
    fn tell(&mut self) {
        if self.rad.home {
            if !self.rad.told[1] && !self.plugged() { self.rad.told[1] = true; self.say("The flask is open and its back is shining. Stay in front of it, and get it to the Vault.", 2); let p = self.eye; self.emit("dose", p, 1.0); }
        } else if !self.rad.told[2] && (self.way().lost.is_some() && self.rad.n % 15 == 7 && self.stranded() || self.piece(Role::WindIn).is_none() || self.piece(Role::Winder).is_none() || self.piece(Role::Flask).is_none() || self.rad.part.is_some_and(|i| self.loose(i))) {
            self.rad.told[2] = true; self.say(self.way().lost.unwrap_or("That was the way to wind the source home. Now it can only go in bare."), 2); let p = self.eye; self.emit("dose", p, 1.0);
        }
    }
    /// Seams under a steel lip: a wide blade beside them does nothing, only a shot aimed straight at one.
    /// The flask's plug always, and the tube's own collars while the source still needs them.
    pub fn guarded(&self, k: usize) -> bool { let j = &self.joints[k]; matches!((self.parts[j.a].role, self.parts[j.b].role), (Role::Plug, Role::Flask) | (Role::Flask, Role::Plug))
        || self.rad.part.is_some() && !self.rad.home && matches!((self.parts[j.a].role, self.parts[j.b].role), (Role::GuideTube, Role::GuideTube) | (Role::GuideTube, Role::Flask) | (Role::Flask, Role::GuideTube)) }
    /// The shift is ending. A source still bare on the ship is somebody else's dose.
    pub fn left_out(&mut self) {
        if self.rad.part.is_none() { return; }
        if self.rad.home { if !self.plugged() { self.slip("Left an open flask aboard", 20); } return; }
        self.slip("Left the source out", BARE);
        let l = self.parts.iter().filter(|p| p.role == Role::Flask && p.name != "Empty flask").map(|p| p.value).sum::<f32>();
        self.lost += l;
    }
    /// Is the lead plug still bolted to the back of the flask?
    pub fn plugged(&self) -> bool { self.joints.iter().any(|j| j.alive && [(j.a, j.b), (j.b, j.a)].iter().any(|&(x, y)| self.parts[x].role == Role::Plug && self.parts[y].role == Role::Flask)) }
    fn empty_flask(&mut self) {
        if let Some(i) = (0..self.parts.len()).find(|&i| self.parts[i].alive && self.parts[i].role == Role::Flask && self.parts[i].name != "Empty flask") { self.spoil(i, 0.1, "Empty flask"); }
    }
}
