//! What the page needs to draw a frame, as flat numbers. The layout is mirrored in `web/src/world.js`.
//!
//! Entities: two halves for each seam first, then the parts. Each is TEXELS groups of four floats:
//!  0 rotation | 1 position, visible | 2 pattern offset, seed | 3 half size, bay it is being fed into or -1
//!  4 heat of cut faces -x +x -y +y | 5 heat -z +z, glow, laser heat | 6 burnt faces (bits), lit, aimed at, bay
//!  7 scorch rows (or -1), progress, state | 8 plate edges | 9 contents, role, open, spare
//! For a seam: 8 which cells are still whole (low 24, next 24), how many cells, unused | 9 -, kind, line, 1 for a weld |
//!  10 the stretch the next shot takes: middle and half length along the seam, both 0 to 1 of its length
//!  10-13 slanted cuts: line x, z, distance, heat (7.z says how many)
use crate::math::*;
use crate::shape::*;
use crate::ships::*;
use crate::sim::*;

pub const TEXELS: usize = 14;
pub const CUTW: usize = 4;
pub const CUTROWS: usize = 24;

/// On a giant, `touched` lists the entities written since the page last looked, with the top bit set on those that are not
/// on the fixed ship; `whole` says that everything was. Ordinary ships write everything every time.
#[derive(Default)]
pub struct Frame { pub ents: Vec<f32>, pub cuts: Vec<f32>, pub lamps: Vec<f32>, pub touched: Vec<u32>, pub whole: bool, last: Vec<usize>, mark: Vec<bool>, was: (u32, bool) }
/// What every row of one frame needs to know.
struct Look<'a> { g: &'a Game, play: bool, arcing: bool, rows: Vec<(usize, [f32; 2])>, aimed: Option<usize> }

impl Look<'_> {
    fn feeding(&self, b: usize) -> Option<f32> { self.g.intake.iter().find(|n| n.body == b).map(|n| n.bay as f32) }
    fn seam(&self, i: usize, s: usize) -> [[f32; 4]; TEXELS] {
        let g = self.g;
        let j = &g.joints[i];
        let on = self.play && g.marked.contains(&i);
        let of = self.play && g.aim.t < 30.0 && g.aim.part.is_some_and(|p| j.a == p || j.b == p);
        let bite = g.focus.filter(|f| on && f.0 == i).map_or([0.0; 4], |f| [f.1 / j.half.x * 0.5 + 0.5, f.2 / j.half.x * 0.5, 0.0, 0.0]);
        let o = &j.on[s];
        let p = &g.parts[o.0];
        let f = self.feeding(p.body);
        let seen = (p.alive || f.is_some()) && j.half.x > 0.0 && j.kind != Kind::Grip;
        // the seams of a stay that is about to tear beat faster and faster
        let beat = g.strain.iter().find(|t| t.0 == j.a || t.0 == j.b).map(|t| 0.35 + 0.35 * (g.time * (6.0 + 12.0 * (1.0 - t.1 / crate::pairs::HOLD))).sin());
        let (pp, pq) = g.pose(o.0);
        let (w, q) = (pp + pq.rot(o.1), pq.mul(o.2));
        // a mould shows its clamps before there is a casting for them to hold
        let wait = g.unborn(j.a) || g.unborn(j.b);
        [[q.x, q.y, q.z, q.w], [w.x, w.y, w.z, seen as i32 as f32], [0.0, 0.0, 0.0, (i as f32 * 3.7 + s as f32) % 10.0], [j.half.x, j.half.y, j.half.z, f.unwrap_or(-1.0)],
            [j.hot, 0.0, 0.0, 0.0], [0.0, 0.0, p.glow, 0.0], [0.0, (j.alive && !wait) as i32 as f32, if on { 1.0 } else if let Some(b) = beat { b } else if of { 0.3 } else { 0.0 }, if g.scan { p.bay as i32 as f32 } else { -1.0 }],
            [-1.0, -1.0, if j.alive || wait { j.heat.min(1.0) } else { 1.0 }, (j.alive || wait) as i32 as f32], [(j.left & 0xff_ffff) as f32, (j.left >> 24 & 0xff_ffff) as f32, j.n as f32, 0.0], [0.0, j.kind as i32 as f32, j.line as i32 as f32, (j.kind == Kind::Weld) as i32 as f32], bite, [0.0; 4], [0.0; 4], [0.0; 4]]
    }
    fn part(&self, i: usize) -> [[f32; 4]; TEXELS] {
        let g = self.g;
        let p = &g.parts[i];
        let f = self.feeding(p.body);
        // a part that blew up is gone; one being fed to a bay is still on show
        let seen = p.alive || f.is_some();
        let (mut w, q) = g.pose(i);
        // glass that hangs by one clip bends away from its plate about that clip
        let mut q = q;
        if let (Some(t), Some(k)) = (g.strain.iter().find(|t| t.0 == i), g.hangs_by(i)) {
            let (at, l) = (g.seam_at(k, 0.0), g.local(i, g.seam_at(k, 0.0)));
            q = q.mul(Q::axis(X, -0.1 * (1.0 - t.1 / crate::mirrors::HANG).max(0.0).sqrt()));
            w = at - q.rot(l);
        }
        // an overloaded stay shivers
        if let Some(t) = g.strain.iter().find(|t| t.0 == i) { w = w + q.rot(v((g.time * 97.0).sin(), (g.time * 83.0).cos(), 0.0)) * (0.004 + 0.012 * (1.0 - t.1 / crate::pairs::HOLD)); }
        let burnt = p.burnt.iter().enumerate().fold(0, |a, (k, &b)| a | ((b as u32) << k)) as f32;
        let lit = match p.role {
            Role::AirValve => (p.rooms[0] != NOROOM && g.rooms[p.rooms[0] as usize].p > 0.0) as i32 as f32,
            Role::FuelValve | Role::Breaker | Role::Feed => p.on as i32 as f32,
            Role::Coil => if g.powered(i) { if self.arcing { 3.0 } else { 0.4 + 0.6 * ((g.time % 5.0 - 2.4) / 1.2).clamp(0.0, 1.0) } } else { 0.35 * p.content },
            Role::Wire | Role::Source => g.powered(i) as i32 as f32,
            Role::Ember => 0.25 + g.core * 1.6,
            Role::Coolant => (g.coolant > 0.0) as i32 as f32,
            Role::TankValve | Role::ColdValve | Role::ColdVent => p.on as i32 as f32,
            Role::ColdLine => (p.kpa / crate::cold::BURST).min(1.0),
            Role::Purge => (g.purge > 0.0) as i32 as f32,
            Role::Magnet => g.pulls(i) as i32 as f32,
            // disc heat, with 2 added while the magnets are on
            Role::Brake => g.rotors.get(p.param[3] as usize).map_or(0.0, |r| r.heat.min(1.0) + if r.on { 2.0 } else { 0.0 }),
            // green once it is in, and blinking while the cage waits for it
            Role::Lock => if p.on { 1.0 } else if g.rotors.get(p.param[3] as usize).is_some_and(|r| !r.pinned && !r.lost && r.w <= crate::spin::CRAWL) { (g.time * 5.0).sin().max(0.0) } else { 0.0 },
            _ if p.style == Style::Drum && p.name == "Brake disc" => g.rotor_of(i).map_or(0.0, |k| (g.rotors[k].heat - 0.15).max(0.0) * 14.0),
            Role::Pin => g.machines.iter().any(|m| m.plan.pin == i && m.run == crate::machines::Run::Creeping && m.lined_up()) as i32 as f32,
            Role::Stop => g.machines.iter().position(|m| m.plan.stop == i).is_some_and(|m| !g.dead(m)) as i32 as f32,
            Role::Bottle => (p.content > crate::machines::EMPTY) as i32 as f32,
            Role::Pump => g.powered(i) as i32 as f32,
            // a drained vessel is black inside, a frozen one is plain copper, and one nearly empty glows low
            Role::Vessel => g.melt_in(i).map_or(-1.0, |k| (1.0 - g.melts[k].set) * (0.4 + 0.6 * g.melts[k].amount / g.melts[k].cap)),
            Role::Casting => g.melt_in(i).map_or(0.0, |k| 1.0 - g.melts[k].set),
            _ => 0.0,
        };
        let e = match p.prims[0].form { Form::Plate(e) if p.prims.len() == 1 => e, _ => [-p.half.x, p.half.x, -p.half.x, p.half.x] };
        let one = p.prims[0];
        let c = |k: usize| [one.clip[k][0], one.clip[k][1], one.clip[k][2], p.slant[k]];
        let rows = self.rows.iter().find(|r| r.0 == i).map_or([-1.0; 2], |r| r.1);
        [[q.x, q.y, q.z, q.w], [w.x, w.y, w.z, seen as i32 as f32], [p.tex.x, p.tex.y, p.tex.z, (p.src as f32 * 7.13) % 10.0], [p.half.x, p.half.y, p.half.z, f.unwrap_or(-1.0)],
            [p.hot[0], p.hot[1], p.hot[2], p.hot[3]], [p.hot[4], p.hot[5], p.glow, p.heat], [burnt, lit, (self.aimed == Some(i)) as i32 as f32, if g.scan { p.bay as i32 as f32 } else { -1.0 }],
            [rows[0], rows[1], one.clips().count() as f32, 0.0], e, [p.content, p.role as i32 as f32, p.open, 0.0], c(0), c(1), c(2), c(3)]
    }
}
impl Frame {
    pub fn draw(&mut self, g: &Game) {
        self.cuts.clear();
        self.cuts.resize(CUTW * CUTROWS * 2, 0.0);
        let mut rows: Vec<(usize, [f32; 2])> = vec![];
        for (r, c) in g.cuts.iter().rev().take(CUTROWS).enumerate() {
            let k = rows.iter().position(|x| x.0 == c.part).unwrap_or_else(|| { rows.push((c.part, [-1.0; 2])); rows.len() - 1 });
            let s = &mut rows[k].1;
            if s[0] < 0.0 { s[0] = r as f32 } else if s[1] < 0.0 { s[1] = r as f32 } else { continue }
            let o = r * CUTW * 2;
            self.cuts[o..o + 6].copy_from_slice(&[c.line[0], c.line[1], c.line[2], c.hot, c.lo, c.hi]);
        }
        let play = g.phase == Phase::Play;
        let look = Look { g, play, arcing: g.arcing(), rows, aimed: if play && g.aim.t < 30.0 { g.aim.part } else { None } };
        let (nj, all) = (g.joints.len() * 2, g.joints.len() * 2 + g.parts.len());
        if self.touched.len() > all * 2 { self.whole = true; }
        let new = !g.big || self.was != (g.loads, g.scan) || self.ents.is_empty();
        self.was = (g.loads, g.scan);
        if new {
            let e = &mut self.ents;
            e.clear();
            for i in 0..nj { for t in look.seam(i / 2, i % 2) { e.extend_from_slice(&t); } }
            for i in 0..g.parts.len() { for t in look.part(i) { e.extend_from_slice(&t); } }
            self.last.clear();
            self.touched.clear();
            self.whole = true;
        }
        // after a whole frame too, so that what was lit or aimed at then is written once more
        if g.big { self.some(&look, nj, all); }
        self.lamps.clear();
        // with every breaker open, ships with a power plant fall back to dim red lamps
        let dark = g.has[2] && !g.of(Role::Breaker).iter().any(|&i| g.parts[i].alive && g.powered(i));
        for l in &g.lamps {
            if g.big && (l.pos - g.eye).len() > 90.0 { continue; }
            let p = &g.parts[l.part];
            let on = p.alive && g.bodies[p.body].fixed;
            let w = g.world(l.part, l.at);
            let c = if dark { v(0.9, 0.08, 0.03) } else { l.col };
            self.lamps.extend_from_slice(&[w.x, w.y, w.z, on as i32 as f32, l.dir.x, l.dir.y, l.dir.z, 0.0, c.x, c.y, c.z, l.reach, l.lo.x, l.lo.y, l.lo.z, l.soft, l.hi.x, l.hi.y, l.hi.z, l.fill]);
        }
    }
    /// Write only what can have changed: things that move, glow, are lit, are aimed at or were touched by a cut, and
    /// whatever was written last time, so that it settles.
    fn some(&mut self, look: &Look, nj: usize, all: usize) {
        let g = look.g;
        self.ents.resize(all * TEXELS * 4, 0.0);
        self.mark.clear();
        self.mark.resize(all, false);
        let mut now: Vec<usize> = vec![];
        let mark = &mut self.mark;
        let mut seam = |k: usize, now: &mut Vec<usize>| for e in [k * 2, k * 2 + 1] { if !mark[e] { mark[e] = true; now.push(e); } };
        let mut parts: Vec<usize> = vec![];
        let mut done = vec![false; g.parts.len()];
        let mut part = |i: usize| if !done[i] { done[i] = true; parts.push(i); };
        for &b in &g.grid.awake { for &i in &g.grid.by[b] { part(i); } }
        for &i in g.grid.moved.iter().chain(&g.grid.warm) { part(i); }
        for r in LIT { for &i in g.of(r) { part(i); } }
        if !g.intake.is_empty() { for (i, p) in g.parts.iter().enumerate() { if g.intake.iter().any(|n| n.body == p.body) { part(i); } } }
        for r in &look.rows { part(r.0); }
        for t in &g.strain { part(t.0); }
        if let Some(i) = look.aimed { part(i); }
        for &i in &parts { now.push(nj + i); for &k in &g.grid.links[i] { seam(k, &mut now); } }
        for &k in g.marked.iter().chain(&g.grid.moved_seams).chain(&g.grid.warm_seams) { seam(k, &mut now); }
        for &i in &parts { self.mark[nj + i] = true; }
        let fresh = now.len();
        for e in std::mem::take(&mut self.last) { if e < all && !self.mark[e] { now.push(e); } }
        for &e in &now {
            let (row, body) = if e < nj { (look.seam(e / 2, e % 2), g.parts[g.joints[e / 2].on[e % 2].0].body) } else { (look.part(e - nj), g.parts[e - nj].body) };
            for (k, t) in row.iter().enumerate() { self.ents[(e * TEXELS + k) * 4..][..4].copy_from_slice(t); }
            self.touched.push(e as u32 | if g.bodies[body].fixed { 0 } else { 1 << 31 });
        }
        now.truncate(fresh);
        self.last = now;
    }
}
/// Roles whose look follows a switch, a pressure or a charge.
const LIT: [Role; 19] = [Role::AirValve, Role::FuelValve, Role::Breaker, Role::Feed, Role::Coil, Role::Wire, Role::Source, Role::Ember, Role::Coolant, Role::FuelLine, Role::Tank, Role::Purge, Role::Door, Role::Magnet, Role::TankValve, Role::ColdValve, Role::ColdVent, Role::ColdLine, Role::ColdTank];
