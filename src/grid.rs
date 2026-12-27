//! Finding things without looking at everything: a grid of 4 m cells over the parts and seams that are still fixed, a
//! list of the parts in every body, the seams on every part and the parts of every role. The lists are always in
//! rising order, so walking one gives what walking the whole ship would.
use crate::math::*;
use crate::ships::*;
use crate::sim::*;
use std::cell::Cell;

pub const CELL: f32 = 4.0;
/// On a giant ship, loose pieces further from the player than this hold still until someone comes near or pulls on them.
pub const FAR: f32 = 110.0;
type Span = [i32; 6];
const NOWHERE: Span = [0, 0, 0, -1, -1, -1];

/// Things filed by the cells their boxes touch.
#[derive(Default)]
pub struct Cells { lo: V3, dim: [i32; 3], at: Vec<Vec<u32>>, span: Vec<Span>, seen: Vec<Cell<u32>>, turn: Cell<u32> }
impl Cells {
    pub fn new(lo: V3, hi: V3) -> Cells {
        let d = (hi - lo) * (1.0 / CELL);
        let dim = [d.x, d.y, d.z].map(|x| x.ceil().max(1.0) as i32);
        Cells { lo, dim, at: vec![vec![]; (dim[0] * dim[1] * dim[2]) as usize], ..Default::default() }
    }
    fn cell(&self, p: V3) -> [i32; 3] { [0, 1, 2].map(|k| (((p[k] - self.lo[k]) / CELL).floor() as i32).clamp(0, self.dim[k] - 1)) }
    fn over(&self, s: Span) -> impl Iterator<Item = usize> {
        let d = self.dim;
        (s[2]..=s[5]).flat_map(move |z| (s[1]..=s[4]).flat_map(move |y| (s[0]..=s[3]).map(move |x| (x + d[0] * (y + d[1] * z)) as usize)))
    }
    /// File thing `i` under a box, or take it out with none.
    pub fn put(&mut self, i: usize, b: Option<(V3, V3)>) {
        if self.dim[0] == 0 { return; }
        if self.span.len() <= i { self.span.resize(i + 1, NOWHERE); self.seen.resize(i + 1, Cell::new(0)); }
        let s = b.map_or(NOWHERE, |(lo, hi)| { let (a, b) = (self.cell(lo), self.cell(hi)); [a[0], a[1], a[2], b[0], b[1], b[2]] });
        let was = self.span[i];
        if s == was { return; }
        for c in self.over(was) { self.at[c].retain(|&x| x != i as u32); }
        for c in self.over(s) { self.at[c].push(i as u32); }
        self.span[i] = s;
    }
    fn begin(&self) -> u32 { let t = self.turn.get().wrapping_add(1); self.turn.set(t); if t == 0 { for s in &self.seen { s.set(0); } self.turn.set(1); } self.turn.get() }
    /// Everything whose cells touch a box, in rising order.
    pub fn near(&self, lo: V3, hi: V3, out: &mut Vec<usize>) {
        if self.dim[0] == 0 { return; }
        let (t, a, b, n) = (self.begin(), self.cell(lo), self.cell(hi), out.len());
        for c in self.over([a[0], a[1], a[2], b[0], b[1], b[2]]) { for &i in &self.at[c] { let s = &self.seen[i as usize]; if s.get() != t { s.set(t); out.push(i as usize); } } }
        out[n..].sort_unstable();
    }
    /// Follow a ray from cell to cell. `f` is given each thing once and answers how far the ray still has to go.
    pub fn ray(&self, o: V3, d: V3, max: f32, mut f: impl FnMut(usize) -> f32) {
        if self.dim[0] == 0 { return; }
        let hi = self.lo + v(self.dim[0] as f32, self.dim[1] as f32, self.dim[2] as f32) * CELL;
        // where the ray enters and leaves the grid
        let (mut t0, mut t1) = (0.0f32, max);
        for k in 0..3 {
            if d[k].abs() < 1e-7 { if o[k] < self.lo[k] || o[k] > hi[k] { return; } continue; }
            let (a, b) = ((self.lo[k] - o[k]) / d[k], (hi[k] - o[k]) / d[k]);
            t0 = t0.max(a.min(b)); t1 = t1.min(a.max(b));
        }
        if t0 > t1 { return; }
        let turn = self.begin();
        let mut c = self.cell(o + d * t0);
        let step = [0, 1, 2].map(|k| if d[k] > 0.0 { 1 } else { -1 });
        let gap = [0, 1, 2].map(|k| CELL / d[k].abs().max(1e-9));
        let mut next = [0, 1, 2].map(|k| if d[k].abs() < 1e-7 { 1e30 } else { (self.lo[k] + CELL * (c[k] + (step[k] > 0) as i32) as f32 - o[k]) / d[k] });
        let (mut left, mut at) = (max, t0);
        loop {
            if at > left { return; }
            for &i in &self.at[(c[0] + self.dim[0] * (c[1] + self.dim[1] * c[2])) as usize] { let s = &self.seen[i as usize]; if s.get() != turn { s.set(turn); left = f(i as usize); } }
            let k = if next[0] <= next[1] && next[0] <= next[2] { 0 } else if next[1] <= next[2] { 1 } else { 2 };
            at = next[k];
            next[k] += gap[k];
            c[k] += step[k];
            if c[k] < 0 || c[k] >= self.dim[k] { return; }
        }
    }
}

#[derive(Default)]
pub struct Grid {
    pub parts: Cells, pub seams: Cells,
    /// The live parts of each body, and the seams on each part, cut ones too.
    pub by: Vec<Vec<usize>>, pub links: Vec<Vec<usize>>,
    roles: Vec<Vec<usize>>,
    /// How many seams have been filed.
    seen: usize,
    /// Bodies that drift, those of them that move this step, and parts and cut seams that still glow.
    pub loose: Vec<usize>, pub awake: Vec<usize>, pub warm: Vec<usize>, pub warm_seams: Vec<usize>,
    /// Parts and seams that a cut, a door or a loss has touched since the last picture.
    pub moved: Vec<usize>, pub moved_seams: Vec<usize>,
}
impl Grid {
    pub fn of(&self, r: Role) -> &[usize] { self.roles.get(r as usize).map_or(&[], |v| v) }
    fn add_role(&mut self, i: usize, r: Role) { let r = r as usize; if self.roles.len() <= r { self.roles.resize(r + 1, vec![]); } self.roles[r].push(i); }
}
/// The box around a part, turned as it is.
pub fn part_box(p: &Part) -> (V3, V3) {
    p.prims.iter().fold((v(1e9, 1e9, 1e9), v(-1e9, -1e9, -1e9)), |(lo, hi), q| {
        let (m, r, h) = (p.pos + p.rot.rot(q.pos), p.rot.mul(q.rot), q.half);
        let e = r.rot(X * h.x).abs() + r.rot(Y * h.y).abs() + r.rot(Z * h.z).abs();
        (lo.min(m - e), hi.max(m + e))
    })
}
fn seam_box(j: &Joint) -> (V3, V3) {
    let h = j.half + v(0.06, 0.06, 0.06);
    let e = j.rot.rot(X * h.x).abs() + j.rot.rot(Y * h.y).abs() + j.rot.rot(Z * h.z).abs();
    (j.pos - e, j.pos + e)
}

impl Game {
    /// Parts of one role, gone ones included.
    pub fn of(&self, r: Role) -> &[usize] { self.grid.of(r) }
    pub fn has_live(&self, r: Role) -> bool { self.of(r).iter().any(|&i| self.parts[i].alive) }
    /// Every uncut seam on a part.
    pub fn seams_on(&self, i: usize) -> impl Iterator<Item = usize> + '_ { self.grid.links[i].iter().copied().filter(|&k| self.joints[k].alive) }
    /// File a newly loaded ship.
    pub(crate) fn file_ship(&mut self) {
        let (mut lo, mut hi) = (v(1e9, 1e9, 1e9), v(-1e9, -1e9, -1e9));
        for p in &self.parts { let b = part_box(p); lo = lo.min(b.0); hi = hi.max(b.1); }
        let pad = v(3.0, 3.0, 3.0);
        self.grid = Grid { parts: Cells::new(lo - pad, hi + pad), seams: Cells::new(lo - pad, hi + pad), by: vec![vec![]; self.bodies.len()], loose: (1..self.bodies.len()).collect(), awake: (1..self.bodies.len()).collect(), ..Default::default() };
        for i in 0..self.parts.len() { self.file_part(i); }
        for k in 0..self.joints.len() { self.file_seam(k); }
    }
    /// File everything again if parts or seams were put in or taken out by hand, as a test bench does.
    pub(crate) fn refile(&mut self) {
        let g = &self.grid;
        if !g.links.is_empty() && (g.by.len() != self.bodies.len() || g.links.len() != self.parts.len() || g.seen != self.joints.len()) { self.file_ship(); }
    }
    /// File a part that is new to the ship.
    pub(crate) fn file_part(&mut self, i: usize) {
        let (b, r) = (self.parts[i].body, self.parts[i].role);
        self.grid.links.resize(self.grid.links.len().max(i + 1), vec![]);
        if self.parts[i].alive { self.grid.by[b].push(i); }
        if r != Role::Plain { self.grid.add_role(i, r); }
        self.place(i);
    }
    /// File a seam that is new to the ship. Spare ones are left out until they are used.
    pub(crate) fn file_seam(&mut self, k: usize) {
        self.grid.seen = self.grid.seen.max(k + 1);
        let (a, b, used) = (self.joints[k].a, self.joints[k].b, self.joints[k].half.x > 0.0);
        if !used { return; }
        for i in [a, b] { let l = &mut self.grid.links[i]; if let Err(n) = l.binary_search(&k) { l.insert(n, k); } }
        self.place_seam(k);
    }
    /// A part has moved, changed shape, come loose or gone: put it where it now belongs.
    pub(crate) fn place(&mut self, i: usize) {
        let p = &self.parts[i];
        let at = (p.alive && self.bodies[p.body].fixed).then(|| part_box(p));
        self.grid.parts.put(i, at);
        if self.big { self.grid.moved.push(i); }
    }
    pub(crate) fn place_seam(&mut self, k: usize) {
        let j = &self.joints[k];
        let at = (j.alive && self.bodies[self.parts[j.a].body].fixed).then(|| seam_box(j));
        self.grid.seams.put(k, at);
        if self.big { self.grid.moved_seams.push(k); }
    }
    /// Moving machinery has carried these parts along, with the seams on them.
    pub(crate) fn shifted(&mut self, parts: &[usize]) {
        // while a ship is being loaded nothing is filed yet
        if self.grid.links.is_empty() { return; }
        for &i in parts { self.place(i); for n in 0..self.grid.links[i].len() { let k = self.grid.links[i][n]; self.place_seam(k); } }
    }
    /// Seams torn rather than cut: they glow, and nothing hangs on them any more.
    pub(crate) fn torn(&mut self, seams: impl IntoIterator<Item = usize>, hot: f32) {
        for k in seams { self.joints[k].alive = false; self.joints[k].hot = hot; self.warm_seam(k); self.place_seam(k); }
    }
    /// Seams have been handed from one part to others: sort out which now belongs to which.
    pub(crate) fn relink(&mut self, from: usize, to: &[usize]) {
        let all = std::mem::take(&mut self.grid.links[from]);
        for k in all { let j = &self.joints[k]; let (a, b) = (j.a, j.b); for i in [a, b] { if i == from || to.contains(&i) { let l = &mut self.grid.links[i]; if let Err(n) = l.binary_search(&k) { l.insert(n, k); } } } self.place_seam(k); }
    }
    /// Remember that a part or a cut seam glows, so it is cooled down again.
    pub(crate) fn warm(&mut self, i: usize) { if !self.grid.warm.contains(&i) { self.grid.warm.push(i); } }
    pub(crate) fn warm_seam(&mut self, k: usize) { if !self.grid.warm_seams.contains(&k) { self.grid.warm_seams.push(k); } }
    pub(crate) fn cool(&mut self) {
        let mut l = std::mem::take(&mut self.grid.warm);
        l.retain(|&i| {
            let p = &mut self.parts[i];
            p.glow = (p.glow - DT * 0.3).max(0.0); p.heat = (p.heat - DT * 0.2).max(0.0);
            let mut left = p.glow + p.heat;
            for h in p.hot.iter_mut().chain(&mut p.slant) { *h = (*h - DT * 0.13).max(0.0); left += *h; }
            left > 0.0
        });
        self.grid.warm = l;
        let mut l = std::mem::take(&mut self.grid.warm_seams);
        l.retain(|&k| { let j = &mut self.joints[k]; if !j.alive { j.hot = (j.hot - DT * 0.15).max(0.0); } j.hot > 0.0 });
        self.grid.warm_seams = l;
    }
    /// Parts near a point: fixed ones from the grid, and those of every loose body in reach. In rising order.
    pub fn near(&self, p: V3, r: f32) -> Vec<usize> {
        let (mut out, e) = (vec![], v(r, r, r));
        self.grid.parts.near(p - e, p + e, &mut out);
        let n = out.len();
        for &b in &self.grid.loose { if (self.bodies[b].pos - p).len() < self.bodies[b].radius + r + 0.1 { out.extend(&self.grid.by[b]); } }
        if out.len() > n { out.sort_unstable(); }
        out
    }
    /// Uncut seams near a point, in rising order.
    pub fn seams_near(&self, p: V3, r: f32) -> Vec<usize> {
        let (mut out, e) = (vec![], v(r, r, r));
        self.grid.seams.near(p - e, p + e, &mut out);
        for &b in &self.grid.loose { if (self.bodies[b].pos - p).len() < self.bodies[b].radius + r + 0.5 { for &i in &self.grid.by[b] { out.extend(self.seams_on(i).filter(|&k| self.joints[k].a == i)); } } }
        out.retain(|&k| self.joints[k].alive);
        out.sort_unstable();
        out
    }
    /// Choose which loose bodies move this step.
    pub(crate) fn rouse(&mut self) {
        let mut l = std::mem::take(&mut self.grid.loose);
        l.retain(|&b| self.bodies[b].alive);
        let up = l.iter().copied().filter(|&b| !self.big || (self.bodies[b].pos - self.eye).len() < FAR + self.bodies[b].radius || self.kept_awake(b)).collect();
        self.grid.awake = up;
        self.grid.loose = l;
    }
    /// True if a tether or the hand has hold of a body.
    fn kept_awake(&self, b: usize) -> bool {
        let on = |e: &End| matches!(e, End::Part(i, _) if self.parts[*i].body == b);
        self.tethers.iter().any(|t| on(&t.a) || on(&t.b)) || self.grab.is_some_and(|g| self.parts[g.0].body == b) || self.held(b).is_some()
    }
}
