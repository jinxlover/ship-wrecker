//! Polished faces throw the player's own cutter back. A mirror is any part with `Role::Mirror`: the +y face of its
//! first piece is polished, everything else on it is plain. `param[0]` is the radius it is ground to along z, in metres, or
//! 0 for flat glass; `param[1]` is the radius along x where that differs.
//!
//! Aimed at a seam, the cutter closes on that seam and cuts nothing else, as on every ship. Aimed at polish it bounces, and
//! cuts the first seam its bounced part lands on, nearest the middle of the blade.
//!
//! Curved glass is held bent between two clips. Freed at its wide end first, it hangs by the narrow end, bends and creaks,
//! and cracks after `HANG` seconds unless the other clip is cut too. Freed at the narrow end first it comes to no harm.
//!
//! Cut glass cracks: the back and edge of a mirror and any `Role::Lens` lose half their value to the first cut that
//! lands on them. `param[2]` is 1 once cracked.
//!
//! Also here: hinges, which turn a group of parts together. A hinge with a drive stays open while the drive has power
//! and springs shut without it; any other is moved by hand. `Role::Cover` is a cover on a hinge or on a `slide`.
use crate::math::*;
use crate::ships::*;
use crate::sim::*;

/// The most times one ray is followed off a mirror.
pub const BOUNCES: usize = 4;
/// How close to the eye a returning ray has to pass to hit the suit.
pub const SUIT: f32 = 0.42;
pub const BITE: f32 = 16.0;
/// How long a warning about glass or a bounce has to have been up, in seconds, before the cutter will fire through it.
pub const READ: f32 = 0.25;
/// How long curved glass hangs by its narrow end before it cracks, in seconds.
pub const HANG: f32 = 6.0;

/// One ray of the blade: where it ends, and the mirrors it touched on the way.
#[derive(Clone, Debug)]
pub struct Ray {
    pub aim: Aim,
    /// How far across the blade it left, in metres.
    pub x: f32,
    /// The flat of the blade where the ray lands, as a normal. A mirror turns it over with the ray.
    pub plane: V3,
    /// Each mirror touched, and where.
    pub via: Vec<(usize, V3)>,
    /// It came back through the player.
    pub back: bool,
}
/// Part of the blade that goes round a corner together, for the display.
#[derive(Clone, Debug)]
pub struct Bounce { pub path: Vec<V3>, pub land: Vec<V3>, pub bad: bool }

/// What the player is told about the blade: worked out once, and kept. The cutter waits on exactly these words, so the
/// display must show them as they are and never ask again after things have moved.
#[derive(Clone, Debug)]
pub struct Shown { pub word: String, pub bad: bool, pub paths: Vec<Bounce>, pub cracks: Vec<V3> }

/// Parts that turn together about a line. `Part::hinge` holds the number of its hinge, counted from one.
#[derive(Clone, Debug)]
pub struct Hinge {
    /// What the player calls the thing it moves, as in "The shell lost power".
    pub what: &'static str,
    pub pivot: V3, pub axis: V3,
    /// Radians from where it was built to its other stop, and seconds to get there.
    pub angle: f32, pub secs: f32,
    /// 0 as built, 1 at the other stop.
    pub at: f32, pub want: bool,
    /// The hinge that carries this one.
    pub on: Option<usize>,
    /// The part that holds it where it was built for as long as it has power.
    pub drive: Option<usize>,
    pub held: bool,
    /// A part it runs into, and how far round (0 to 1) it is when it does. The glass it carries cracks.
    pub foul: Option<(usize, f32)>,
}

impl Builder {
    /// A line that parts can turn about: how far in degrees, and how long it takes.
    #[allow(clippy::too_many_arguments)]
    pub fn hinge(&mut self, what: &'static str, pivot: V3, axis: V3, degrees: f32, secs: f32, on: Option<usize>, drive: Option<usize>) -> usize {
        self.hinges.push(Hinge { what, pivot, axis: axis.norm(), angle: degrees.to_radians(), secs, at: 0.0, want: false, on, drive, held: true, foul: None });
        self.hinges.len() - 1
    }
    pub fn carry(&mut self, h: usize, parts: &[usize]) { for &i in parts { self.parts[i].hinge = h as u8 + 1; } }
    /// Polish the +y face of a part's first piece. The radii are along its z and x, or 0 for flat.
    pub fn polish(&mut self, i: usize, along: f32, across: f32) { self.parts[i].role = Role::Mirror; self.parts[i].param = [along, across, 0.0, 0.0]; }
}

impl Game {
    /// The way the glass faces at a point on it, or nothing if that point is not polished.
    pub fn gloss(&self, i: usize, p: V3) -> Option<V3> {
        let m = &self.parts[i];
        if m.role != Role::Mirror { return None; }
        let (q, l) = (m.prims[0], self.local(i, p));
        let l = q.rot.inv(l - q.pos);
        if (l.y - q.half.y).abs() > 2e-3 || l.x.abs() > q.half.x + 1e-3 || l.z.abs() > q.half.z + 1e-3 { return None; }
        let k = |r: f32| if r > 0.0 { 1.0 / r } else { 0.0 };
        let (kz, kx) = (k(m.param[0]), k(if m.param[1] > 0.0 { m.param[1] } else { m.param[0] }));
        Some(self.pose(i).1.rot(q.rot.rot(v(-l.x * kx, 1.0, -l.z * kz).norm())))
    }
    /// The glass a cut would crack by landing here.
    pub fn brittle(&self, a: &Aim) -> Option<usize> {
        let Hit::Part(i) = a.hit else { return None };
        let m = &self.parts[i];
        if !matches!(m.role, Role::Mirror | Role::Lens) || m.param[2] > 0.0 { return None; }
        let (q, l) = (m.prims[0], self.local(i, a.p));
        (q.sdf(q.rot.inv(l - q.pos)).0 < 5e-3 && self.gloss(i, a.p).is_none()).then_some(i)
    }
    pub fn cracked(&self, i: usize) -> bool { let p = &self.parts[i]; matches!(p.role, Role::Mirror | Role::Lens) && p.param[2] > 0.0 }
    pub fn crack(&mut self, i: usize) {
        if self.parts[i].param[2] > 0.0 { return; }
        self.parts[i].param[2] = 1.0;
        self.parts[i].value *= 0.5;
        self.lost += self.parts[i].value;
        self.dirty.push(i);
        let at = self.ppos(i);
        self.emit("glass", at, 1.0);
        // every pane is a mishap of its own, however quickly they go
        let (name, cost) = if self.parts[i].role == Role::Mirror { ("Cracked a mirror", 6) } else { ("Cracked a lens", 3) };
        if let Some(s) = self.slips.iter_mut().find(|s| s.name == name) { s.last = -9.0; }
        self.slip(name, cost);
    }
    /// Crack whatever glass this shot landed on.
    pub fn shatter(&mut self, hits: &[Ray]) {
        let mut hurt: Vec<usize> = hits.iter().filter_map(|r| self.brittle(&r.aim)).collect();
        hurt.dedup();
        for i in hurt { if self.parts[i].alive && self.parts[i].param[2] == 0.0 { self.crack(i); let n = self.parts[i].name; self.say(format!("{n} cracked. It is worth half."), 2); } }
    }
    /// Follow a ray of the cutter from the eye. All its legs share one reach.
    pub fn beam(&self, d: V3, x: f32, plane: V3) -> Ray {
        let mut r = Ray { aim: self.cast(self.eye, d, LASER_RANGE, true), x, plane, via: vec![], back: false };
        let (mut d, mut left) = (d, LASER_RANGE);
        while r.via.len() < BOUNCES {
            let Hit::Part(i) = r.aim.hit else { break };
            let Some(n) = self.gloss(i, r.aim.p) else { break };
            left -= r.aim.t;
            if left < 0.05 { break; }
            let turn = |a: V3| a - n * (2.0 * a.dot(n));
            d = turn(d);
            r.plane = turn(r.plane);
            let from = r.aim.p + r.aim.n * 0.004;
            r.via.push((i, r.aim.p));
            r.aim = self.cast(from, d, left, true);
            let t = (self.eye - from).dot(d).clamp(0.0, r.aim.t);
            if (from + d * t - self.eye).len() < SUIT {
                r.back = true;
                r.aim = Aim { hit: Hit::None, t, n: -d, p: from + d * t, part: None };
                break;
            }
        }
        r
    }
    /// The bounced parts of the blade, one for each set of mirrors it goes by. The first is the one the words speak of.
    pub fn bounces(&self) -> Vec<Bounce> {
        let mut out: Vec<((u8, f32), Bounce)> = vec![];
        let way = |r: &Ray| r.via.iter().map(|v| v.0).collect::<Vec<_>>();
        let mut k = 0;
        while k < self.rays.len() {
            let mut e = k + 1;
            while e < self.rays.len() && way(&self.rays[e]) == way(&self.rays[k]) { e += 1; }
            if !self.rays[k].via.is_empty() {
                // drawn along the ray that the words speak for, so the line ends where they say
                let lead = self.telling(self.rays[k..e].iter()).unwrap();
                let path = lead.via.iter().map(|v| v.1).chain([lead.aim.p]).collect();
                let bad = self.rays[k..e].iter().any(|r| r.back || self.brittle(&r.aim).is_some() || match r.aim.hit { Hit::Part(i) => self.volatile(i), Hit::Joint(j) => self.takes(j) && self.sting(j).is_some(), _ => false });
                out.push((self.weight(lead), Bounce { path, bad, land: self.rays[k..e].iter().filter(|r| !matches!(r.aim.hit, Hit::None | Hit::Bay(_))).map(|r| r.aim.p + r.aim.n * 0.02).collect() }));
            }
            k = e;
        }
        out.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        out.into_iter().map(|o| o.1).collect()
    }
    /// Would the next shot cut this seam?
    fn takes(&self, k: usize) -> bool { self.joints[k].alive && self.marked.contains(&k) }
    /// Every ray of the blade as it lies now. Closed on a seam it is that seam and nothing beside it.
    pub fn trace(&self) -> Vec<Ray> {
        if let Some((k, c, w)) = self.focus {
            let plane = (self.seam_at(k, c) - self.eye).norm().cross(self.jrot(k).rot(X)).norm();
            return (-6..=6).map(|i| { let x = w * i as f32 / 6.0; let p = self.seam_at(k, c + x); Ray { aim: Aim { hit: Hit::Joint(k), p, t: (p - self.eye).len(), ..self.aim }, x, plane, via: vec![], back: false } }).collect();
        }
        let (half, edge, f) = (BLADE, self.edge(), self.fwd());
        let far = if self.aim.t < LASER_RANGE { self.aim.t.max(0.6) } else { 7.0 };
        let n = (half / 0.055).ceil() as i32;
        (-n..=n).map(|i| { let x = half * i as f32 / n as f32; self.beam((f * far + edge * x).norm(), x, f.cross(edge)) }).collect()
    }
    /// The seam the bounced part of the blade would cut: which one, the middle of the cut, and half its length.
    fn second(&self) -> Option<(usize, f32, f32)> {
        let (_, k, p) = self.rays.iter().filter(|r| !r.via.is_empty()).filter_map(|r| match r.aim.hit { Hit::Joint(k) if self.joints[k].alive => Some((r.x.abs(), k, r.aim.p)), _ => None }).min_by(|a, b| a.0.total_cmp(&b.0))?;
        let (c, w) = self.joints[k].bite(self.jrot(k).inv(p - self.seam_at(k, 0.0)).x, BLADE);
        Some((k, c, w))
    }
    /// Look along the blade and keep what it would do for the display. Only ships with glass need this.
    pub fn look_along(&mut self) {
        self.rays = self.trace();
        self.echo = self.second();
        self.marked = self.focus.iter().chain(&self.echo).map(|f| f.0).collect();
        self.heed();
        self.glint();
    }
    /// Does this shot touch polish or bare glass anywhere?
    pub fn on_glass(&self) -> bool { self.focus.is_none() && (self.aim.part.is_some_and(|i| matches!(self.parts[i].role, Role::Mirror | Role::Lens)) || self.rays.iter().any(|r| !r.via.is_empty() || self.brittle(&r.aim).is_some())) }
    /// Fire at glass, doing exactly what the display showed.
    pub fn fire_glass(&mut self) {
        let hits = self.rays.clone();
        let line = hits.iter().filter(|r| !matches!(r.aim.hit, Hit::None | Hit::Bay(_))).map(|r| r.aim.p).collect();
        self.shot = Shot { n: self.shot.n + 1, age: 0.0, line, on: false };
        let mut rung = vec![];
        for (i, p) in hits.iter().flat_map(|r| r.via.iter().copied()) { if !rung.contains(&i) { rung.push(i); self.emit("ring", p, 1.0); } }
        let back = hits.iter().any(|r| r.back);
        self.shatter(&hits);
        let two = self.echo;
        // where the middle of the blade lands
        let mid = hits.iter().min_by(|a, b| a.x.abs().total_cmp(&b.x.abs())).cloned();
        if let Some(m) = mid.filter(|m| !matches!(m.aim.hit, Hit::Joint(_))) { self.burn_plates(&hits, &m); }
        if let Some((k, c, w)) = two { if self.joints[k].alive { self.cut_seam(k, c, w); } }
        if back {
            self.slip("Hit yourself off a mirror", 15);
            self.hit(BITE, "Your own cut came back off a mirror and the suit failed. Follow the dashed line before you fire.");
            self.say("That cut came back at you. Step aside or turn the blade.", 2);
        }
    }
    /// Split the plate under the middle of the blade and score the ones beside it, each in the flat of the ray that landed there.
    fn burn_plates(&mut self, hits: &[Ray], mid: &Ray) {
        let mut split = None;
        let mut seen: Vec<(usize, usize)> = vec![];
        let was = self.burned;
        for r in hits {
            let Hit::Part(i) = r.aim.hit else { continue };
            let key = (i, r.via.len());
            if seen.contains(&key) || matches!(self.parts[i].role, Role::Mirror | Role::Lens) { continue; }
            seen.push(key);
            if mid.aim.hit == Hit::Part(i) && mid.via.len() == key.1 {
                split = self.split_on(i, mid.aim.n, mid.aim.p, mid.plane).map(|c| (i, c));
                if split.is_some() { continue; }
                self.waste(i, crate::weld::GOUGE[(self.parts[i].bay != Bay::Press) as usize]);
            } else if self.spans(i).is_some() { self.waste(i, crate::weld::SCORE); }
            let pts: Vec<V3> = hits.iter().filter(|b| b.aim.hit == Hit::Part(i) && b.via.len() == key.1).map(|b| b.aim.p).collect();
            self.score_line(i, r.aim.p, r.plane, &pts);
        }
        if let Some((i, cut)) = split {
            self.waste(i, crate::weld::SCRAP[(self.parts[i].cuts as usize).min(5)]);
            self.cut_part(i, cut);
        }
        let l = self.burned - was;
        if l >= 0.5 { self.say(format!("Burned away {} mark{} of metal", l.round(), if l.round() == 1.0 { "" } else { "s" }), 1); }
    }
    /// How much a bounced ray matters to the player, the least first: harm, then a seam it would part, then where it is on the blade.
    fn weight(&self, r: &Ray) -> (u8, f32) {
        let w = match r.aim.hit {
            Hit::Part(i) if self.volatile(i) => 0,
            Hit::Joint(k) if self.takes(k) && self.sting(k).is_some() => 1,
            _ if r.back => 2,
            _ if self.brittle(&r.aim).is_some() => 3,
            Hit::Joint(k) if self.takes(k) => 4,
            Hit::None => 6,
            _ => 5,
        };
        (w, r.x.abs())
    }
    fn telling<'a>(&self, rays: impl Iterator<Item = &'a Ray>) -> Option<&'a Ray> { rays.min_by(|a, b| self.weight(a).partial_cmp(&self.weight(b)).unwrap()) }
    /// Where this cut would crack glass, one spot for each pane.
    pub fn cracks(&self) -> Vec<V3> {
        let mut seen: Vec<usize> = vec![];
        self.rays.iter().filter_map(|r| { let i = self.brittle(&r.aim)?; if seen.contains(&i) { return None; } seen.push(i); Some(r.aim.p + r.aim.n * 0.03) }).collect()
    }
    /// What parting this seam would do to the player.
    fn sting(&self, k: usize) -> Option<String> {
        let j = &self.joints[k];
        if !j.alive { return None; }
        if j.line == Line::Fuel && (self.volatile(j.a) || self.volatile(j.b)) { return Some("Fuel on this line. Shut the valves and purge".into()); }
        if j.line == Line::Power && self.powered(j.a) && self.powered(j.b) { return Some(format!("Live power on this line. Open the {}", self.fuse(k))); }
        (self.charge(j.a).max(self.charge(j.b)) > 0.05).then(|| "Charged coil. Open the breaker, then let it drain".into())
    }
    /// The breaker that feeds this seam, by name where the ship has more than one.
    pub fn fuse(&self, k: usize) -> String {
        let plain = "breaker".to_string();
        if self.parts.iter().filter(|p| p.role == Role::Breaker).count() < 2 { return plain; }
        let (mut seen, mut next) = (vec![self.joints[k].a], vec![self.joints[k].a]);
        while let Some(i) = next.pop() {
            if self.parts[i].role == Role::Breaker { return self.parts[i].name.to_lowercase(); }
            for (_, j) in self.links(i, Line::Power) { if !seen.contains(&j) { seen.push(j); next.push(j); } }
        }
        plain
    }
    /// What would fold into what if this seam took the power away.
    fn trips(&self, k: usize) -> Option<(&'static str, &'static str)> {
        if self.joints[k].line != Line::Power || !self.joints[k].alive { return None; }
        self.hinges.iter().enumerate().find_map(|(h, i)| {
            let f = i.foul?.0;
            if !self.driven(h) || !self.parts[f].alive || self.loose(f) || !(0..self.parts.len()).any(|i| self.carried(h, i)) { return None; }
            let (mut seen, mut next) = (vec![i.drive?], vec![i.drive?]);
            while let Some(p) = next.pop() {
                if self.parts[p].role == Role::Source { return None; }
                for (j, q) in self.links(p, Line::Power) { if j != k && !seen.contains(&q) && (self.parts[q].role != Role::Breaker || self.parts[q].on) { seen.push(q); next.push(q); } }
            }
            Some((i.what, self.parts[f].name))
        })
    }
    /// What a mirror or bare glass on the line would make of this cut, and whether it is bad. The costliest harm speaks,
    /// also when it is a plain live seam beside the glass.
    pub fn bounce_word(&self) -> Option<(String, bool)> {
        if self.marked.iter().any(|&k| self.wide_end(k)) { return Some(("Narrow end first, or the glass bends and cracks".into(), true)); }
        if let Some((w, f)) = self.marked.iter().find_map(|&k| self.trips(k)) { return Some((format!("Live power. The {w} would fold into the {}", f.to_lowercase()), true)); }
        let b: Vec<&Ray> = self.rays.iter().filter(|r| !r.via.is_empty()).collect();
        let crack = self.rays.iter().find_map(|r| self.brittle(&r.aim)).map(|i| (format!("Cracks {}", self.parts[i].name), true));
        if b.is_empty() && crack.is_none() { return None; }
        let r = self.telling(b.iter().copied());
        let w = r.map_or(9, |r| self.weight(r).0);
        let part = |i: usize| self.parts[i].name;
        let seam = |k: usize| format!("{} / {}", part(self.joints[k].a), part(self.joints[k].b));
        if let (0, Some(Hit::Part(i))) = (w, r.map(|r| r.aim.hit)) { return Some((format!("Bounces onto fuel: {}", part(i)), true)); }
        let straight = |r: &&Ray| r.via.is_empty();
        if let Some(w) = self.rays.iter().filter(straight).find_map(|r| match r.aim.hit { Hit::Joint(k) if self.takes(k) => self.sting(k), _ => None }) { return Some((w, true)); }
        if let (1, Some(Hit::Joint(k))) = (w, r.map(|r| r.aim.hit)) { let w = self.sting(k)?; return Some((if w.starts_with("Live") { "Bounces onto live power".into() } else { format!("Bounce: {}", w.to_lowercase()) }, true)); }
        if w == 2 { return Some(("Comes back at you".into(), true)); }
        if crack.is_some() { return crack; }
        let r = r?;
        let mid = &self.rays[self.rays.len() / 2];
        let how = if mid.via.is_empty() && mid.aim.hit != Hit::None { "Part of it bounces" } else { "Bounces" };
        Some((match r.aim.hit {
            Hit::Joint(k) => format!("{how} to {}", seam(k)),
            Hit::Part(i) => format!("{how} to {}", part(i)),
            Hit::Bay(_) => format!("{how} into a bay"),
            Hit::None => {
                let d = (r.aim.p - r.via.last()?.1).norm();
                if self.cast(r.aim.p, d, 80.0, true).hit == Hit::None { format!("{how} off into space") } else { format!("{how} out of reach") }
            }
        }, false))
    }
    /// Keep count of how long the same warning has been up.
    pub fn heed(&mut self) {
        self.shown = self.bounce_word().map(|(word, bad)| Shown { word, bad, paths: self.bounces(), cracks: self.cracks() });
        let w = self.shown.as_ref().filter(|w| w.bad).map(|w| w.word.clone());
        if w.is_some() && w == self.threat.0 { self.threat.1 += DT; } else { self.threat = (w, 0.0); }
    }
    /// True while a warning is too new to have been read. The cutter waits for it, so a flick past glass never costs any.
    pub fn unread(&self) -> bool { self.threat.0.is_some() && self.threat.1 < READ }
    /// True if anything on this ship can bounce or crack, so that the display has to keep up with every step.
    pub fn glassy(&self) -> bool { self.parts.iter().any(|p| p.alive && matches!(p.role, Role::Mirror | Role::Lens)) }
    /// The first polish of a shift is announced, whichever mirror it is.
    pub fn glint(&mut self) {
        if !self.glinted && self.rays.iter().any(|r| !r.via.is_empty()) { self.glinted = true; self.say("Polished. Your cut will bounce. Follow the dashed line.", 1); }
    }

    // ---- glass that hangs ----
    /// The clip left at the narrow end (-z) and the one at the wide end of a pane of curved glass.
    fn clips(&self, i: usize) -> [Option<usize>; 2] {
        let mut out = [None; 2];
        for (k, _) in self.joints.iter().enumerate().filter(|(_, j)| j.alive && (j.a == i || j.b == i)) { out[(self.local(i, self.seam_at(k, 0.0)).z > 0.0) as usize] = Some(k); }
        out
    }
    fn bent(&self, i: usize) -> bool { let p = &self.parts[i]; p.alive && p.role == Role::Mirror && p.param[0] > 0.0 && p.param[2] == 0.0 }
    /// Would cutting this seam leave curved glass hanging by its narrow end?
    pub fn wide_end(&self, k: usize) -> bool {
        let j = &self.joints[k];
        j.alive && [j.a, j.b].iter().any(|&i| self.bent(i) && matches!(self.clips(i), [Some(_), Some(w)] if w == k))
    }
    /// The clip a bending pane hangs by.
    pub fn hangs_by(&self, i: usize) -> Option<usize> { if !self.bent(i) { return None; } match self.clips(i) { [Some(n), None] => Some(n), _ => None } }
    /// Glass that hangs by its narrow end bends, creaks and at last cracks. It is kept with the overloaded stays, so it is shown the same way.
    pub fn hang(&mut self) {
        for i in 0..self.parts.len() {
            if self.parts[i].role != Role::Mirror || self.parts[i].param[0] <= 0.0 { continue; }
            let n = self.strain.iter().position(|s| s.0 == i);
            if self.hangs_by(i).is_none() { if let Some(n) = n { self.strain.swap_remove(n); } continue; }
            let at = self.ppos(i);
            let Some(n) = n else {
                self.strain.push((i, HANG));
                self.emit("creak", at, 1.0);
                self.say(format!("Shell mirror {} is bending on one clip. Cut it free before it cracks.", self.parts[i].label), 1);
                continue;
            };
            let was = self.strain[n].1;
            let t = was - DT;
            self.strain[n].1 = t;
            let every = 0.3 + 0.12 * t.max(0.0);
            if (t / every).floor() != (was / every).floor() { self.emit("creak", at, 1.0 - 0.6 * t / HANG); }
            if t > 0.0 { continue; }
            self.strain.swap_remove(n);
            self.crack(i);
            self.say(format!("Shell mirror {} cracked. It is worth half. Cut the narrow end first.", self.parts[i].label), 2);
        }
    }

    // ---- hinges ----
    fn carried(&self, h: usize, i: usize) -> bool { let k = self.parts[i].hinge as usize; k > 0 && (k - 1 == h || self.hinges[k - 1].on == Some(h)) && self.parts[i].alive && !self.loose(i) }
    /// What the leaves held open through this breaker would run into if it were opened now.
    pub fn in_the_way(&self, brk: usize) -> Option<(&'static str, &'static str)> {
        self.hinges.iter().enumerate().find_map(|(h, k)| {
            let f = k.foul?.0;
            if !self.driven(h) || !self.parts[f].alive || self.loose(f) || !(0..self.parts.len()).any(|i| self.carried(h, i)) { return None; }
            let (mut seen, mut next) = (vec![brk], vec![brk]);
            while let Some(i) = next.pop() { for (_, j) in self.links(i, Line::Power) { if !seen.contains(&j) { seen.push(j); next.push(j); } } }
            seen.contains(&k.drive?).then_some((k.what, self.parts[f].name))
        })
    }
    fn driven(&self, h: usize) -> bool { self.hinges[h].drive.is_some_and(|d| self.parts[d].alive && !self.loose(d) && self.powered(d)) }
    /// The hinge a press of E on this part would move.
    pub fn hand(&self, i: usize) -> Option<usize> {
        let h = (self.parts[i].hinge as usize).checked_sub(1)?;
        (!self.loose(i) && !self.driven(h)).then_some(h)
    }
    /// True while a cover is shut. All of them are built shut.
    pub fn covering(&self, i: usize) -> bool { let p = &self.parts[i]; if p.hinge > 0 { !self.hinges[p.hinge as usize - 1].want } else { !p.on } }
    pub fn turn_hinges(&mut self) {
        self.hang();
        for h in 0..self.hinges.len() {
            if self.hinges[h].drive.is_some() {
                let on = self.driven(h);
                if on != self.hinges[h].held {
                    self.hinges[h].held = on;
                    self.hinges[h].want = !on;
                    if (0..self.parts.len()).any(|i| self.carried(h, i)) {
                        let p = self.hinges[h].pivot;
                        let secs = self.hinges[h].secs;
                        self.emit("swing", p, secs);
                        let w = self.hinges[h].what;
                        let t = if on { format!("The {w} has power. It is opening.") } else { format!("The {w} lost power. It is folding shut.") };
                        if !self.msgs.iter().any(|m| m.0 == t) { self.say(t, 1); }
                    }
                }
            }
            let k = &self.hinges[h];
            let blocked = k.foul.filter(|f| self.parts[f.0].alive && !self.loose(f.0));
            let end = if k.want { blocked.map_or(1.0, |f| f.1) } else { 0.0 };
            let step = (end - k.at).clamp(-DT / k.secs, DT / k.secs);
            if step == 0.0 { continue; }
            if let (true, Some(f)) = (k.want && k.at + step >= end, blocked) {
                let glass: Vec<usize> = (0..self.parts.len()).filter(|&i| self.carried(h, i) && matches!(self.parts[i].role, Role::Mirror | Role::Lens) && self.parts[i].param[2] == 0.0).collect();
                if !glass.is_empty() { self.slip("Folded mirrors into something", 20); let t = format!("The {} folded into the {}. Glass cracked.", self.hinges[h].what, self.parts[f.0].name.to_lowercase()); if !self.msgs.iter().any(|m| m.0 == t) { self.say(t, 2); } }
                for i in glass { self.crack(i); }
            }
            self.hinges[h].at += step;
            if self.hinges[h].drive.is_some() && self.hinges[h].at == end && (0..self.parts.len()).any(|i| self.carried(h, i)) { let p = self.hinges[h].pivot; self.emit("stop", p, 1.0); }
            let k = self.hinges[h].clone();
            // a hinge riding on another turns about wherever that one has carried its line
            let (piv, axis) = match k.on { Some(u) => { let u = &self.hinges[u]; let q = Q::axis(u.axis, u.angle * u.at); (u.pivot + q.rot(k.pivot - u.pivot), q.rot(k.axis)) } None => (k.pivot, k.axis) };
            let q = Q::axis(axis, k.angle * step);
            let mine: Vec<bool> = (0..self.parts.len()).map(|i| self.carried(h, i)).collect();
            if !mine.contains(&true) { continue; }
            self.changed += 1;
            for (_, p) in self.parts.iter_mut().enumerate().filter(|(i, _)| mine[*i]) { p.pos = piv + q.rot(p.pos - piv); p.rot = q.mul(p.rot).norm(); }
            for j in self.joints.iter_mut().filter(|j| j.alive && (mine[j.a] || mine[j.b])) {
                if mine[j.a] && mine[j.b] { j.pos = piv + q.rot(j.pos - piv); j.rot = q.mul(j.rot).norm(); continue; }
                // the seam on the hinge line stays put, and the moving half slides round under it
                for o in j.on.iter_mut().filter(|o| mine[o.0]) { let p = &self.parts[o.0]; *o = (o.0, p.rot.inv(j.pos - p.pos), p.rot.conj().mul(j.rot)); }
            }
            let l: Vec<usize> = (0..mine.len()).filter(|&i| mine[i]).collect();
            self.shifted(&l);
        }
    }
}
