//! The three bays: great round mouths that draw loose pieces in.
//!
//! `BayBox::pos` is the middle of the mouth and `dir` points out of it, towards the ship. A piece is taken the moment
//! its centre crosses the mouth. The pull never acts on anything the yard still holds, so work at the ship is not disturbed.
use crate::math::*;
use crate::sim::*;

pub const BAY_NAMES: [&str; 3] = ["Press", "Workshop", "Vault"];
/// A bay of size 1: radius of the opening, radius of the steel round it, how far the steel stands out in front of the mouth and how deep it goes.
/// Everything else about a bay follows from `BayBox::size`, one number for the shift: twice the size is twice the mouth and twice the reach.
const MOUTH: f32 = 9.5;
const COLLAR: f32 = 12.6;
const LIP: f32 = 0.9;
const DEEP: f32 = 6.5;
/// How far from the mouth a loose piece starts to be drawn, and how far the player is.
const REACH: f32 = 22.0;
const TOW: f32 = 18.0;
/// The mouth stands this much further from the ship than it reaches, so nothing still on the ship is ever drawn.
const CLEAR: f32 = 5.0;
/// Damage, before armour, for going through a mouth in a suit.
pub const SWALLOW: f32 = 60.0;

/// What the bays are doing to the player: how strong the pull is from 0 to 1, which bay it is, and whether to say so.
#[derive(Clone, Copy, Debug)]
pub struct Pull { pub level: f32, pub bay: usize, pub warn: f32, safe: f32, said: f32 }
impl Default for Pull { fn default() -> Pull { Pull { level: 0.0, bay: 0, warn: 0.0, safe: 0.0, said: -9.0 } } }

impl BayBox {
    pub fn mouth(&self) -> f32 { MOUTH * self.size }
    pub fn collar(&self) -> f32 { COLLAR * self.size }
    pub fn deep(&self) -> f32 { DEEP * self.size }
    pub fn reach(&self) -> f32 { REACH * self.size }
    pub fn tow_reach(&self) -> f32 { TOW * self.size }
    /// How hard a loose piece is drawn, in metres per second each second: a hint at the edge, hard close up.
    pub fn draw(&self, gap: f32) -> f32 { let u = (1.0 - gap / self.reach()).max(0.0); 0.35 * (u * 10.0).min(1.0) + 8.5 * u * u * u }
    /// The same for the player. However big the bay is, it stays below what the first thrusters can give until the last step before the mouth.
    pub fn tow(&self, gap: f32) -> f32 { let u = (1.0 - gap / self.tow_reach()).max(0.0); 0.12 * (u * 8.0).min(1.0) + 5.2 * u.powf(2.2) + 5.0 * (1.0 - gap / 1.5).max(0.0) }
    /// How far in front of the mouth a point is, and how far to the side of its middle.
    pub fn place(&self, p: V3) -> (f32, V3) { let d = p - self.pos; let s = d.dot(self.dir); (s, d - self.dir * s) }
    /// Distance from the opening itself.
    pub fn gap(&self, p: V3) -> f32 { let (s, o) = self.place(p); let r = (o.len() - self.mouth()).max(0.0); (s * s + r * r).sqrt() }
    /// How much of the pull reaches a point: all of it in front, none beside or behind the steel.
    fn front(&self, p: V3) -> f32 { let (s, o) = self.place(p); ((s + 1.0 - 0.6 * (o.len() - self.mouth()).max(0.0)) * 0.5).clamp(0.0, 1.0) }
    /// The way a point is drawn: through the opening, a little towards its middle.
    fn way(&self, p: V3) -> V3 { let (_, o) = self.place(p); (self.pos - self.dir * 1.5 + o.limit(self.mouth() * 0.5) - p).norm() }
    /// Is the line from `p` along `d` going to cross the mouth from the front?
    pub fn ahead(&self, p: V3, d: V3, wide: f32) -> bool {
        let (s, o) = self.place(p);
        let f = -d.dot(self.dir);
        s > 0.0 && f > 1e-3 && (o + d.off(self.dir) * (s / f)).len() < wide
    }
    /// Distance to the steel, and the way out of it: a thick ring, closed behind.
    pub fn solid(&self, p: V3) -> (f32, V3) {
        let (s, o) = self.place(p);
        let (r, side) = (o.len(), o.norm());
        let mut best = (f32::MAX, ZERO);
        for (r0, r1, s0, s1) in [(self.mouth(), self.collar(), -self.deep(), LIP * self.size), (-self.collar(), self.collar(), -self.deep(), -1.6 * self.size)] {
            let (cr, cs, hr, hs) = ((r0 + r1) * 0.5, (s0 + s1) * 0.5, (r1 - r0) * 0.5, (s1 - s0) * 0.5);
            let (x, y) = (r - cr, s - cs);
            let (ax, ay) = (x.abs() - hr, y.abs() - hs);
            let (ux, uy) = (side * x.signum(), self.dir * y.signum());
            let (d, n) = if ax > 0.0 && ay > 0.0 { let l = (ax * ax + ay * ay).sqrt(); (l, (ux * ax + uy * ay) * (1.0 / l)) } else if ax > ay { (ax, ux) } else { (ay, uy) };
            if d < best.0 { best = (d, n); }
        }
        best
    }
    /// Where a tether pulls a piece to: into the mouth, or first round to the front of it.
    pub fn lead(&self, p: V3) -> V3 { let (s, o) = self.place(p); if s < 3.0 && o.len() > self.mouth() - 1.0 { self.pos + self.dir * (9.0 * self.size) + o.norm() * if s < LIP * self.size + 1.0 { self.collar() + 3.0 } else { 0.0 } } else { self.pos - self.dir * 1.2 } }
    /// Where a line of sight meets the bay.
    pub fn ray(&self, o: V3, d: V3) -> Option<(f32, V3)> {
        let deep = self.dir.abs();
        ray_box(o - (self.pos + self.dir * ((LIP - DEEP) * 0.5 * self.size)), d, (v(1.0, 1.0, 1.0) - deep) * self.collar() + deep * ((LIP + DEEP) * 0.5 * self.size))
    }
}

/// Share of a mixed load that is paid. What does not belong spoils as much of the good metal as its own share.
pub fn keeps(good: f32, bad: f32) -> f32 { if bad <= 0.0 { 1.0 } else { good / (good + bad) } }

/// Three bays round a ship: how far it reaches aft and to the sides, where the shift starts, how big it is and its biggest piece.
pub fn places(rear: f32, wide: f32, start: V3, ship: f32, piece: f32) -> [BayBox; 3] {
    let size = (ship / 45.0).max(piece / 8.0).clamp(1.0, 3.0);
    let stand = REACH * size + CLEAR;
    [
        BayBox { pos: v(-wide - stand, 1.0, 0.0), dir: v(1.0, 0.0, 0.0), size },
        BayBox { pos: v(wide + stand, 1.0, 0.0), dir: v(-1.0, 0.0, 0.0), size },
        // the vault also stays clear of where the shift starts
        BayBox { pos: v(0.0, 0.0, (rear + stand).max(start.z + TOW * size + 1.0)), dir: v(0.0, 0.0, -1.0), size },
    ]
}

impl Game {
    /// Would this bay pay for every part of the piece?
    pub fn belongs(&self, b: usize, k: usize) -> bool { !self.grid.by[b].iter().any(|&i| self.parts[i].bay as usize != k || self.wet(i)) }
    /// What a bay would pay for a piece sent whole, and what would be lost by it. The bay itself counts the same way.
    pub fn worth(&self, b: usize, k: usize) -> (f32, f32) {
        let foul = self.hot_load(b);
        let (mut good, mut bad, mut wet) = (0.0, 0.0, 0.0);
        for q in std::iter::once(b).chain(self.riders(b)) { for &i in &self.grid.by[q] {
            let p = &self.parts[i];
            if !p.alive { continue; }
            if self.wet(i) { wet += p.value; } else if p.bay as usize == k && !foul { good += p.value; } else { bad += p.value; }
        } }
        let paid = good * keeps(good, bad);
        (paid, good + bad + wet - paid)
    }
    /// The bay to mark for the whole piece this part belongs to: the one that pays most for the whole of it.
    pub fn best_bay(&self, i: usize) -> usize {
        let b = self.parts[i].body;
        // the same answer whichever end is hooked, so it never starts from the part's own bay
        (0..3).fold(0, |m, k| if self.worth(b, k).0 > self.worth(b, m).0 { k } else { m })
    }
    /// Does the piece hold a part that some other bay pays for?
    pub fn mixed(&self, b: usize, k: usize) -> bool { self.parts.iter().any(|p| p.alive && p.body == b && p.bay as usize != k) }
    /// The bay a freed piece has been thrown at or carried to, if any. A throw counts when the player was looking at the bay and meant it:
    /// a slow shove to clear a lump out of the way does not send it anywhere.
    fn aimed(&self, b: usize) -> Option<usize> {
        let (b, f) = (&self.bodies[b], self.fwd());
        (0..3).find(|&k| { let y = &self.bays[k]; let s = y.place(b.pos).0; s > -1.0 && y.gap(b.pos) < 7.0 * y.size && b.vel.dot(y.dir) < 2.0 || b.vel.len() > 2.0 && y.ahead(b.pos, b.vel, y.mouth() + 1.0) && y.ahead(self.eye, f, y.collar()) })
    }
    /// The player let go of a piece, shoved it or dropped its tether: note which bay it was sent to, if any.
    pub fn let_go(&mut self, b: usize) { if !self.bodies[b].fixed { self.bodies[b].sent = self.aimed(b); } }
    pub fn bays_step(&mut self) {
        let held = self.grab.map(|g| self.parts[g.0].body);
        if let Some(b) = held { self.bodies[b].sent = None; }
        // once a tethered piece is on its way and well inside the pull, the bay has it and the tether is free again
        for t in (0..self.tethers.len()).rev() {
            let (End::Part(i, _), End::Bay(k)) = (self.tethers[t].a, self.tethers[t].b) else { continue };
            let b = self.parts[i].body;
            if self.bodies[b].fixed { continue; }
            self.bodies[b].sent = Some(k);
            let (y, bd) = (&self.bays[k], &self.bodies[b]);
            if y.gap(bd.pos) < 15.0 * y.size && y.front(bd.pos) > 0.9 && bd.vel.dot(y.way(bd.pos)) > 1.5 { self.tethers.remove(t); }
        }
        for b in self.grid.loose.clone() {
            if !self.bodies[b].alive { continue; }
            let pos = self.bodies[b].pos;
            // nothing is left lying behind a bay where nobody would look for it: it drifts out and round to the front
            for y in &self.bays {
                let (s, o) = y.place(pos);
                if s > 2.0 || s < -40.0 * y.size || o.len() > 26.0 * y.size { continue; }
                let out = if o.len() > 0.5 { o.norm() } else { v(0.0, 1.0, 0.0) };
                let way = (y.dir + out * if o.len() < y.collar() + 3.0 { 2.0 } else { 0.0 }).norm();
                let bd = &mut self.bodies[b];
                if bd.vel.dot(way) < 2.5 { bd.vel += way * (1.2 * DT); }
            }
            let Some(k) = (0..3).find(|&k| self.bays[k].gap(pos) < self.bays[k].reach()) else { continue };
            let (gap, w, size, a0) = (self.bays[k].gap(pos), self.bays[k].front(pos), self.bays[k].size, self.bays[k].draw(self.bays[k].gap(pos)));
            // the steel round the mouth turns a piece aside
            let (d, n) = self.bays[k].solid(pos);
            let bd = &mut self.bodies[b];
            let r = (bd.radius * 0.4).min(1.2);
            if d < r { bd.pos += n * ((r - d) * 0.1); let vn = bd.vel.dot(n); if vn < 0.0 { bd.vel -= n * (vn * 1.2); } }
            if w <= 0.0 { continue; }
            let mine = Some(b) == held;
            if self.belongs(b, k) || self.bodies[b].sent == Some(k) {
                let way = self.bays[k].way(pos);
                let turn = if gap < 15.0 * size && !mine { self.long_way(b) } else { None };
                let dir = self.bays[k].dir;
                let bd = &mut self.bodies[b];
                // the heavier it is the slower it comes, and a piece in the player's grip is only tugged at
                let (slow, top) = (1.0 / (1.0 + bd.mass / 2500.0), 4.5 + 9.0 / (1.0 + bd.mass / 900.0));
                let a = a0 * w * slow * if mine { 0.3 } else { 1.0 };
                if bd.vel.dot(way) < top { bd.vel += way * (a * DT); }
                if mine { continue; }
                let near = (1.0 - gap / (12.0 * size)).max(0.0);
                bd.vel -= bd.vel.off(way) * (1.6 * near * DT);
                // long pieces turn end on, so they go in clean
                if let Some(l) = turn { let t = if l.dot(dir) > 0.0 { dir } else { -dir }; bd.w += l.cross(t) * (5.0 * near * DT); bd.w *= 1.0 - 2.4 * near * DT; }
            } else if !mine && gap < 13.0 * size {
                // it belongs elsewhere and nobody sent it: the mouth breathes it back out
                let dir = self.bays[k].dir;
                let bd = &mut self.bodies[b];
                bd.vel += dir * ((3.0 * (1.0 - gap / (13.0 * size)) + 0.9 * (-bd.vel.dot(dir)).max(0.0)) * w * DT);
            }
        }
    }
    /// Is there anything about this piece that would do harm on its way or in a bay? Such a piece stays the player's to deal with:
    /// liquid in a pipe, charges, metal that has not set, an open magnet, a hot source outside its cask, and glass that is bending. A cage that still turns is fixed to the yard, so nothing is reeled in
    /// at all, and a full bottle or a running machine is wrecked the moment it comes loose, so neither can be among the last pieces.
    pub fn risky(&self, b: usize) -> bool {
        use crate::ships::Role;
        (0..self.parts.len()).any(|i| {
            let p = &self.parts[i];
            p.alive && p.body == b && (self.wet(i) || p.role == Role::Charge || self.liquid(i) > 0.0 || self.pulls(i) || self.strain.iter().any(|s| s.0 == i))
        }) || self.hot_load(b) || self.parts.iter().any(|p| p.alive && p.body == b && crate::hot::heat(p) > 0.0) && !self.parts.iter().any(|p| p.alive && p.body == b && p.style == crate::ships::Style::Cask)
    }
    /// The end of a ship: once nothing is fixed to the yard any more and only a few pieces are left adrift, the bays reel them in by themselves.
    /// Chasing the last scraps through empty space is no work worth having. A load for two bays still waits to be cut apart.
    pub fn last_few(&mut self) {
        let left: Vec<usize> = (0..self.parts.len()).filter(|&i| self.parts[i].alive).collect();
        if left.len() > self.parts.len() / 12 || left.iter().any(|&i| self.bodies[self.parts[i].body].fixed || self.held(self.parts[i].body).is_some()) { return; }
        for i in left {
            let (b, k) = (self.parts[i].body, self.parts[i].bay as usize);
            let led = self.grab.is_some_and(|g| self.parts[g.0].body == b) || self.tethers.iter().any(|t| matches!(t.a, End::Part(q, _) if self.parts[q].body == b));
            // it comes to rest instead of tumbling off, so the last cut can be aimed. A piece the player holds or tethers is theirs to move
            if self.mixed(b, k) { if led { continue; } let bd = &mut self.bodies[b]; bd.vel *= 1.0 - 0.8 * DT; bd.w *= 1.0 - DT; continue; }
            if self.risky(b) || self.bodies[b].sent == Some(k) && self.bodies[b].vel.len() > 3.0 || led || self.intake.iter().any(|n| n.body == b) { continue; }
            let at = self.bodies[b].pos;
            self.tethers.push(Tether::new(End::Part(i, self.local(i, at)), End::Bay(k)));
            self.bodies[b].sent = Some(k);
            if !self.reeled { self.reeled = true; self.emit("tether", at, 1.0); self.say("The bays reel in the last loose pieces.", 3); }
        }
    }
    /// The longest way through a piece, or nothing if it is about as long as it is wide.
    fn long_way(&self, b: usize) -> Option<V3> {
        let bd = &self.bodies[b];
        let on: Vec<&crate::ships::Part> = self.grid.by[b].iter().map(|&i| &self.parts[i]).collect();
        let big = on.iter().max_by(|a, b| a.radius.total_cmp(&b.radius))?;
        let ax = [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)].map(|a| big.rot.rot(a));
        let ex = ax.map(|a| on.iter().map(|p| { let l = p.rot.inv(a); p.pos.dot(a).abs() + l.x.abs() * p.half.x + l.y.abs() * p.half.y + l.z.abs() * p.half.z }).fold(0.0, f32::max));
        let m = (0..3).max_by(|&a, &b| ex[a].total_cmp(&ex[b]))?;
        (ex[m] > 1.6 && ex[m] > ex[(m + 1) % 3].min(ex[(m + 2) % 3]) * 1.3).then(|| bd.rot.rot(ax[m]))
    }
    /// The steel round each mouth, the pull on the player, and what happens to a player who goes in.
    pub fn bays_player(&mut self) {
        let rad = 0.42;
        for k in 0..3 {
            let (d, n) = self.bays[k].solid(self.eye);
            if d >= rad { continue; }
            self.eye += n * (rad - d).min(0.2);
            let vn = self.vel.dot(n);
            if vn < 0.0 {
                self.vel -= n * (vn * 1.12) + self.vel.off(n) * 0.04;
                if vn < -1.2 { let at = self.eye - n * rad; self.emit_k("bump", at, -vn, 1); }
                if vn < -8.5 { self.slip("Hit something at speed", 5); self.hit((-vn - 7.0) * 5.0, "You hit the yard frame too fast and the suit failed."); }
            }
        }
        self.pull.safe = (self.pull.safe - DT).max(0.0);
        self.pull.warn = (self.pull.warn - DT).max(0.0);
        let k = (0..3).min_by(|&a, &b| self.bays[a].gap(self.eye).total_cmp(&self.bays[b].gap(self.eye))).unwrap_or(0);
        let b = &self.bays[k];
        let (gap, w, far, size, pull) = (b.gap(self.eye), b.front(self.eye), b.tow_reach(), b.size, b.tow(b.gap(self.eye)));
        let (s, o) = b.place(self.eye);
        let (dir, way) = (b.dir, b.way(self.eye));
        // said early: well before the pull is strong, and at any distance to someone about to fly in
        let close = -self.vel.dot(dir);
        let soon = close > 1.0 && s < close * 2.3 && s < 36.0 * size && b.ahead(self.eye, self.vel, b.mouth() + 1.5);
        // being drawn in counts as well as flying in: someone who has let go of the keys must hear of it while a tap still saves them
        let near = w > 0.3 && (gap < 10.0 * size || gap < far && (close > 0.3 && self.pushing.dot(dir) < -0.3 || close > 0.8));
        if self.pull.safe <= 0.0 {
            if near || soon {
                if self.pull.warn <= 0.0 && self.time > self.pull.said + 2.5 { self.pull.said = self.time; let at = self.eye; self.emit_k("pull", at, 1.0, k as u8); }
                self.pull.warn = 0.6; self.pull.bay = k;
            }
            if gap < far && w > 0.0 { self.pull.bay = k; self.vel += way * (pull * w * DT); }
        }
        let want = if self.pull.safe > 0.0 { 0.0 } else { ((1.0 - gap / far).max(0.0) * w).max(if soon { 0.55 } else { 0.0 }) };
        self.pull.level += (want - self.pull.level) * (6.0 * DT);
        if s < 0.35 && s > -1.6 * size && o.len() < self.bays[k].mouth() && self.pull.safe <= 0.0 {
            self.pull.safe = 1.6; self.pull.warn = 0.0;
            self.grab = None;
            self.eye += dir * (0.7 - s);
            self.vel = dir * 13.0 + self.vel.off(dir) * 0.2;
            self.slip_each("Went into a bay", 15);
            self.say(format!("You went into the {}. It threw you back out.", BAY_NAMES[k]), 2);
            let at = self.eye - dir;
            self.emit_k("swallow", at, 1.0, k as u8);
            self.shake = 1.0;
            self.hit(SWALLOW, ["You went into the Press with the suit already badly damaged.", "You went into the Workshop with the suit already badly damaged.", "You went into the Vault with the suit already badly damaged."][k]);
        }
    }
}
