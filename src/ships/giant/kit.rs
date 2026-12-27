//! What every giant is made with: a long hull on heavy frames, and decks laid out from a plan drawn in letters.
//!
//! A plan has one block of five rows for each deck, port to starboard, with one letter for each stretch of `SEG` metres.
//! Letters that touch are one room. A capital letter is a hall, open to the same letter on the deck below. `.` is a
//! passage, `^` a shaft between decks and a space is hull with nothing in it. Walls, doorways, floors and beams follow
//! from that, so a room can be moved by moving a letter, and everything stays the size of a person.
use super::super::*;
use crate::grid::part_box;

pub const SEG: f32 = 6.0;
/// Where the walls between the five lanes stand.
pub const LINES: [f32; 4] = [-6.0, -1.3, 1.3, 6.0];
/// Floor to floor.
pub const HIGH: f32 = 3.0;
const TILE: f32 = 0.1;
const BEAM: f32 = 0.24;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cell { pub deck: usize, pub lane: usize, pub seg: usize }
/// One doorway: the wall it is in, where its middle is, the way through it and the cells on both sides.
#[derive(Clone, Copy, Debug)]
pub struct Way { pub wall: usize, pub at: V3, pub from: Cell, pub to: Cell }
/// One room, passage or hall: its letter and every cell of it.
#[derive(Clone, Debug)]
pub struct Space { pub kind: u8, pub cells: Vec<Cell> }

pub struct Kit {
    pub b: Builder, pub o: Outline, pub hw: f32, pub hh: f32, pub z0: f32, pub segs: usize, pub floors: Vec<f32>,
    plan: Vec<Vec<Vec<u8>>>, pub names: Vec<(usize, &'static str)>,
    pub arcs: Vec<Vec<usize>>, pub tiles: HashMap<(usize, usize, usize), usize>, pub beams: HashMap<(usize, usize, i32), usize>,
    pub walls: HashMap<(usize, usize, usize, bool), usize>, pub ways: Vec<Way>, pub spaces: Vec<Space>,
}
use std::collections::HashMap;

impl Kit {
    pub fn new(b: Builder, o: Outline, hw: f32, hh: f32, z0: f32, floors: &[f32], plan: &[&str], names: &[(usize, &'static str)]) -> Kit {
        let plan: Vec<Vec<Vec<u8>>> = plan.iter().map(|d| d.lines().filter(|l| l.contains('|')).map(|l| l.trim().bytes().filter(|&c| c != b'|').collect()).collect()).collect();
        let segs = plan[0][0].len();
        for (d, p) in plan.iter().enumerate() { assert_eq!(p.len(), 5, "deck {d}"); for (l, r) in p.iter().enumerate() { assert_eq!(r.len(), segs, "deck {d} row {l}"); } }
        Kit { b, o, hw, hh, z0, segs, floors: floors.to_vec(), plan, names: names.to_vec(), arcs: vec![], tiles: HashMap::new(), beams: HashMap::new(), walls: HashMap::new(), ways: vec![], spaces: vec![] }
    }
    pub fn z(&self, f: usize) -> f32 { self.z0 + f as f32 * SEG }
    /// The letter in a cell; blank outside the plan.
    pub fn at(&self, deck: i32, lane: i32, seg: i32) -> u8 {
        if deck < 0 || lane < 0 || seg < 0 { return b' '; }
        self.plan.get(deck as usize).and_then(|d| d.get(lane as usize)).and_then(|r| r.get(seg as usize)).copied().unwrap_or(b' ')
    }
    pub fn of(&self, c: Cell) -> u8 { self.at(c.deck as i32, c.lane as i32, c.seg as i32) }
    /// Half the clear width between the frames at a height.
    pub fn clear(&self, y: f32) -> f32 { width(&self.o, (y / self.hh).clamp(-0.999, 0.999)) * self.hw - 0.56 }
    /// Everything built while in one stretch belongs to that section.
    pub fn enter(&mut self, seg: usize) { let n = self.names.iter().rev().find(|n| n.0 <= seg).unwrap_or(&self.names[0]).1; self.b.section(n); }
    /// The two sides of a lane on a deck, at the height of its floor.
    pub fn span(&self, deck: usize, lane: usize) -> (f32, f32) {
        let y = self.floors[deck];
        let w = self.clear(y - TILE).min(self.clear(y)) - 0.02;
        (if lane == 0 { -w } else { LINES[lane - 1] }, if lane == 4 { w } else { LINES[lane] })
    }
    /// The box of air in a cell, from its floor to the beams above.
    pub fn space(&self, c: Cell) -> (V3, V3) {
        let ((x0, x1), y) = (self.span(c.deck, c.lane), self.floors[c.deck]);
        (v(x0 + 0.06, y, self.z(c.seg) + 0.12), v(x1 - 0.06, y + HIGH - TILE - BEAM, self.z(c.seg + 1) - 0.12))
    }
    /// Does this cell have a floor of its own, or is it open to the deck below?
    fn floored(&self, d: i32, l: i32, s: i32) -> bool {
        let c = self.at(d, l, s);
        let under = self.at(d + 1, l, s);
        // a room with nothing above it still gets a ceiling
        if c == b' ' { return under != b' ' && l < 5 && self.span(d as usize, l as usize).1 - self.span(d as usize, l as usize).0 > 0.8; }
        // a hall is open to itself, a shaft to itself and to any hall it meets
        !((c.is_ascii_uppercase() || c == b'^') && under == c || c == b'^' && under.is_ascii_uppercase() || c.is_ascii_uppercase() && under == b'^')
    }

    // ---- hull ----
    /// A frame in arcs of a few straight pieces each, so that each can go through a bay's mouth.
    pub fn frame(&mut self, st: Station, per: usize, tint: V3) -> Vec<usize> {
        let (n, d, w) = (self.o.len(), 0.2, 0.15);
        let c0 = v(0.0, st.3, st.0);
        let arcs: Vec<usize> = (0..n / per).map(|a| {
            let prims = (a * per..(a + 1) * per).map(|i| {
                let (p, q) = (st.p(self.o[i], 0.15) - c0, st.p(self.o[(i + 1) % n], 0.15) - c0);
                let m = (p + q) * 0.5;
                let x = (q - p).norm();
                let y = Z.cross(x);
                let y = if y.dot(m) < 0.0 { -y } else { y };
                Prim::new(Form::Box, v((q - p).len() * 0.5 - 0.005, d, w)).at(m - y * d, Q::axes(y.cross(Z), y, Z))
            }).collect();
            self.b.part("Hull frame", Style::Frame, Bay::Press, Mat::Steel, tint, prims, c0, QI)
        }).collect();
        for a in 0..arcs.len() { let p = st.p(self.o[((a + 1) * per) % n], 0.4); self.b.join(arcs[a], arcs[(a + 1) % arcs.len()], p - (p - c0).norm() * 0.6); }
        arcs
    }
    /// Skin over the frames, one plate for each side of the outline between two frames.
    pub fn hull(&mut self, st: &[Station], per: usize, tint: V3, mut dress: impl FnMut(usize, usize) -> Option<Skin>) -> Vec<Vec<Option<usize>>> {
        let first = st.iter().position(|s| (s.0 - self.z0).abs() < 0.01).unwrap_or(0);
        for (k, s) in st.iter().enumerate() { self.enter(k.saturating_sub(first)); let a = self.frame(*s, per, tint); self.arcs.push(a); }
        let (n, th) = (self.o.len(), 0.14);
        (0..st.len() - 1).map(|s| {
            self.enter(s.saturating_sub(first));
            (0..n).map(|i| {
                let d = dress(s, i)?;
                let j = (i + 1) % n;
                let p = [st[s].p(self.o[i], 0.0), st[s].p(self.o[j], 0.0), st[s + 1].p(self.o[j], 0.0), st[s + 1].p(self.o[i], 0.0)];
                let mid = (p[0] + p[1] + p[2] + p[3]) * 0.25;
                let k = self.b.panel(d, p, mid - v(0.0, (st[s].3 + st[s + 1].3) * 0.5, mid.z), th, 0.018);
                self.b.label(k, d.label);
                let q = self.b.parts[k].rot;
                let (x, y, z) = (q.rot(X), q.rot(Y), q.rot(Z));
                for (f, e, g) in [(s, 0, -1.0f32), (s + 1, 3, 1.0)] {
                    let m = if e == 0 { (p[0] + p[1]) * 0.5 } else { (p[3] + p[2]) * 0.5 };
                    let w = if e == 0 { (p[1] - p[0]).len() } else { (p[2] - p[3]).len() } * 0.5;
                    self.b.seam(k, self.arcs[f][i / per], m - z * (g * 0.05) - y * (th * 0.5), x, y, z, v((w - 0.12).clamp(0.12, 0.38), 0.15, 0.13), Kind::Weld, Line::None, false);
                }
                Some(k)
            }).collect()
        }).collect()
    }

    // ---- decks ----
    /// Beams, floors, walls and doorways for the whole plan. `first` is the frame at the start of the plan.
    pub fn decks(&mut self, first: usize, paint: &dyn Fn(&Kit, Cell) -> (V3, V3)) {
        let steel = c(0x565c62);
        for d in 0..self.floors.len() {
            let top = self.floors[d];
            let has = |k: &Kit, l: i32, s: i32| s >= 0 && s < k.segs as i32 && k.floored(d as i32, l, s);
            for f in 0..=self.segs {
                self.enter(f.min(self.segs - 1));
                let z = self.z(f);
                for side in [-1i32, 1] {
                    let (i, o) = (2 + side, 2 + side * 2);
                    // a wall across a hall needs a beam at its head as well as one at its foot
                    let cross = |d: i32, l: i32| self.at(d, l, f as i32) != self.at(d, l, f as i32 - 1);
                    let any = |l: i32| has(self, l, f as i32) || has(self, l, f as i32 - 1) || cross(d as i32, l) || cross(d as i32 + 1, l);
                    let inner = any(2) || any(i);
                    let w = self.clear(top - TILE).min(self.clear(top - TILE - BEAM));
                    let sx = side as f32;
                    let y = top - TILE - BEAM * 0.5;
                    let arc = |k: &Kit, y: f32| { let mut best = (1e9, 0); for (a, &p) in k.arcs[first + f].iter().enumerate() { let e = k.b.parts[p].sdf(v(sx * w, y, z)).0; if e < best.0 { best = (e, a); } } k.arcs[first + f][best.1] };
                    let mut out = None;
                    if (inner || any(o)) && w > 6.4 {
                        let k = self.b.bx("Deck beam", Style::Beam, Bay::Press, Mat::Steel, steel, v(sx * (6.0 + w) * 0.5, y, z), v((w - 6.0) * 0.5 - 0.005, BEAM * 0.5, 0.1));
                        let a = arc(self, y);
                        self.b.join(k, a, v(sx * (w - 0.5), y - 0.5, z));
                        self.beams.insert((d, f, side * 2), k);
                        out = Some(k);
                    }
                    if inner {
                        let x1 = if out.is_some() { 6.0 } else { w.min(6.0) };
                        let k = self.b.bx("Deck beam", Style::Beam, Bay::Press, Mat::Steel, steel, v(sx * x1 * 0.5, y, z), v(x1 * 0.5 - 0.005, BEAM * 0.5, 0.1));
                        match out { Some(o) => { self.b.join(k, o, v(sx * 6.0, y - 0.6, z)); } None => { let a = arc(self, y); self.b.join(k, a, v(sx * (w - 0.5), y - 0.5, z)); } }
                        self.beams.insert((d, f, side), k);
                    }
                }
                if let (Some(&a), Some(&e)) = (self.beams.get(&(d, f, -1)), self.beams.get(&(d, f, 1))) { self.b.join(a, e, v(0.0, y_under(top), z)); }
            }
            for s in 0..self.segs { for l in 0..5 {
                if !self.floored(d as i32, l as i32, s as i32) { continue; }
                self.enter(s);
                let (x0, x1) = self.span(d, l);
                if x1 - x0 < 0.6 { continue; }
                let cell = Cell { deck: d, lane: l, seg: s };
                let bare = self.of(cell) == b' ';
                let (name, mat) = if bare { ("Ceiling plate", Mat::Steel) } else if self.of(cell) == b'.' { ("Passage floor", Mat::Steel) } else { ("Deck plate", Mat::Steel) };
                let k = self.b.bx(name, Style::Deck, Bay::Press, mat, if bare { steel } else { paint(self, cell).1 }, v((x0 + x1) * 0.5, top - TILE * 0.5, self.z(s) + SEG * 0.5), v((x1 - x0) * 0.5 - 0.01, TILE * 0.5, SEG * 0.5 - 0.01));
                let side = [-2, -1, 1, 1, 2][l];
                for (f, e) in [(s, 1.0f32), (s + 1, -1.0)] {
                    let Some(&m) = self.beams.get(&(d, f, side)) else { continue };
                    self.b.join(k, m, v((x0 + x1) * 0.5 + if l == 2 { 0.5 } else { 0.0 }, y_under(top), self.z(f) + e * 0.6));
                }
                self.tiles.insert((d, s, l), k);
            } }
        }
        self.survey();
        self.partitions(paint);
    }
    /// Find the rooms: cells of one letter that touch, on one deck or through a hall's open floors.
    fn survey(&mut self) {
        let mut seen: HashMap<(usize, usize, usize), usize> = HashMap::new();
        for d in 0..self.floors.len() { for s in 0..self.segs { for l in 0..5 {
            let c = Cell { deck: d, lane: l, seg: s };
            let kind = self.of(c);
            if kind == b' ' || seen.contains_key(&(d, l, s)) { continue; }
            let id = self.spaces.len();
            let mut cells = vec![];
            let mut todo = vec![c];
            seen.insert((d, l, s), id);
            while let Some(c) = todo.pop() {
                cells.push(c);
                let tall = kind.is_ascii_uppercase() || kind == b'^';
                for (dd, dl, ds) in [(0, 0, 1), (0, 0, -1), (0, 1, 0), (0, -1, 0), (1, 0, 0), (-1, 0, 0)] {
                    if dd != 0 && !tall { continue; }
                    let (a, b, e) = (c.deck as i32 + dd, c.lane as i32 + dl, c.seg as i32 + ds);
                    if self.at(a, b, e) != kind || seen.contains_key(&(a as usize, b as usize, e as usize)) { continue; }
                    seen.insert((a as usize, b as usize, e as usize), id);
                    todo.push(Cell { deck: a as usize, lane: b as usize, seg: e as usize });
                }
            }
            cells.sort_by_key(|c| (c.deck, c.seg, c.lane));
            self.spaces.push(Space { kind, cells });
        } } }
    }
    fn partitions(&mut self, paint: &dyn Fn(&Kit, Cell) -> (V3, V3)) {
        let mut id = HashMap::new();
        for (n, s) in self.spaces.iter().enumerate() { for c in &s.cells { id.insert((c.deck, c.lane, c.seg), n); } }
        // every place where two rooms share a wall
        let mut edges: Vec<(Cell, Cell, bool)> = vec![];
        // the lowest space under the roof is one open crawl, so it has no walls
        for d in 1..self.floors.len() { for s in 0..self.segs { for l in 0..5usize {
            let a = Cell { deck: d, lane: l, seg: s };
            for (e, long) in [(Cell { lane: l + 1, ..a }, true), (Cell { seg: s + 1, ..a }, false)] {
                if (e.lane > 4 || e.seg >= self.segs) || self.of(a) == self.of(e) { continue; }
                edges.push((a, e, long));
            }
        } } }
        // doorways: every room gets one to a passage, and a big one more; rooms away from a passage open to a neighbour
        let mut open: std::collections::HashSet<usize> = Default::default();
        let mut linked: std::collections::HashSet<(usize, usize)> = Default::default();
        let which = |c: &Cell| id.get(&(c.deck, c.lane, c.seg)).copied();
        for (n, s) in self.spaces.iter().enumerate() {
            if s.kind == b'.' { continue; }
            let mid = s.cells.iter().map(|c| c.seg as f32).sum::<f32>() / s.cells.len() as f32;
            let tall = s.kind.is_ascii_uppercase() || s.kind == b'^';
            let mut mine: Vec<(f32, usize, usize)> = edges.iter().enumerate().filter_map(|(k, (a, b, _))| {
                let (x, y) = (which(a), which(b));
                let (me, other) = if x == Some(n) { (a, y?) } else if y == Some(n) { (b, x?) } else { return None };
                let hall = self.spaces[other].kind;
                let far = (me.seg as f32 - mid).abs() * 0.2 + if hall == b'.' { 0.0 } else if hall == b'^' { 3.0 } else { 6.0 } + (me.deck as f32) * 0.01;
                Some((far, k, other))
            }).collect();
            mine.sort_by(|a, b| a.0.total_cmp(&b.0));
            // a hall or a shaft opens on every deck it passes, small rooms once, bigger ones twice, to different places
            let want = if tall { 99 } else { 1 + (s.cells.len() > 2) as usize };
            let (mut got, mut decks) = (0, std::collections::HashSet::new());
            for (_, k, other) in mine {
                if got >= want { break; }
                let pair = (n.min(other), n.max(other));
                let deck = edges[k].0.deck;
                if tall { if !decks.insert((deck, other)) { continue; } } else if linked.contains(&pair) { got += 1; continue; }
                linked.insert(pair);
                open.insert(k);
                got += 1;
            }
        }
        for (k, (a, e, long)) in edges.iter().enumerate() {
            let (a, e, long) = (*a, *e, *long);
            // the wall takes the colour of whichever side is a room
            let main = if matches!(self.of(a), b'.' | b' ') { e } else { a };
            if self.of(main) == b' ' { continue; }
            self.enter(a.seg);
            let y0 = self.floors[a.deck];
            let y1 = y0 + HIGH - TILE - if long { 0.0 } else { BEAM } - 0.01;
            let (mid, rot, lo, hi) = if long {
                (v(LINES[a.lane], y0, self.z(a.seg) + SEG * 0.5), Q::axes(Z, Y, -X), [-SEG * 0.5 + 0.115; 2], [SEG * 0.5 - 0.115; 2])
            } else {
                let (x0, x1) = self.span(a.deck, a.lane);
                if x1 - x0 < 0.7 { continue; }
                let c = (x0 + x1) * 0.5;
                // the outermost walls lean with the hull
                let w = |y: f32| self.clear(y) - 0.03;
                let (l, h) = (if a.lane == 0 { [-w(y0 + 0.02), -w(y1)] } else { [x0 + 0.055; 2] }, if a.lane == 4 { [w(y0 + 0.02), w(y1)] } else { [x1 - 0.055; 2] });
                (v(c, y0, self.z(a.seg + 1)), QI, l.map(|x| x - c), h.map(|x| x - c))
            };
            let gap = open.contains(&k);
            let small = lo[0].abs().min(hi[0]) < 0.9;
            let tint = paint(self, main).0;
            let name = if gap { "Doorway wall" } else { "Cabin wall" };
            let w = self.wall(name, tint, mid + v(0.0, 0.005, 0.0), rot, lo, hi, y1 - y0 - 0.005, (gap && !small).then_some((0.55, 0.1, 2.2)));
            self.walls.insert((a.deck, a.lane, a.seg, long), w);
            if gap && !small { self.ways.push(Way { wall: w, at: mid + v(0.0, 1.15, 0.0), from: a, to: e }); }
        }
        let walls: Vec<usize> = { let mut w: Vec<usize> = self.walls.values().copied().collect(); w.sort(); w };
        for w in walls { self.enter_of(w); self.tie(w, 2); }
    }
    fn enter_of(&mut self, part: usize) { let s = self.b.parts[part].sec as usize; let n = self.b.sections[s].name; self.b.section(n); }
    /// A wall standing on `at`, from `lo` to `hi` along its own x, given at the foot and at the head. A doorway has a half width, a sill and a head.
    #[allow(clippy::too_many_arguments)]
    pub fn wall(&mut self, name: &'static str, tint: V3, at: V3, rot: Q, lo: [f32; 2], hi: [f32; 2], high: f32, door: Option<(f32, f32, f32)>) -> usize {
        let q = Q::axes(X, -Z, Y);
        let mut ys = vec![0.0, high];
        if let Some(d) = door { ys.insert(1, d.1); ys.insert(2, d.2.min(high - 0.1)); }
        let mut prims = vec![];
        for (n, y) in ys.windows(2).enumerate() {
            let e = |s: [f32; 2], y: f32| mix(s[0], s[1], y / high);
            let mut strip = |a0: f32, b0: f32, a1: f32, b1: f32| {
                let c = (a0 + b0 + a1 + b1) * 0.25;
                let e = [a0 - c, b0 - c, a1 - c, b1 - c];
                prims.push(Prim::new(Form::Plate(e), v(e.iter().fold(0.0f32, |a, b| a.max(b.abs())), 0.05, (y[1] - y[0]) * 0.5)).at(v(c, (y[0] + y[1]) * 0.5, 0.0), q));
            };
            let (l0, l1, h0, h1) = (e(lo, y[0]), e(lo, y[1]), e(hi, y[0]), e(hi, y[1]));
            match door { Some(d) if n == 1 => { strip(l0, -d.0, l1, -d.0); strip(d.0, h0, d.0, h1); } _ => strip(l0, h0, l1, h1) }
        }
        self.b.part(name, Style::Bulkhead, Bay::Press, Mat::Paint, tint, prims, at, rot)
    }
    /// Join a part to what it touches: the longest contact first, then one well away from it, up to `most`.
    pub fn tie(&mut self, i: usize, most: usize) -> usize {
        let (lo, hi) = part_box(&self.b.parts[i]);
        let e = v(0.03, 0.03, 0.03);
        let (mut found, me) = (vec![], self.b.parts[i].pos);
        for (k, p) in self.b.parts.iter().enumerate() {
            if k == i || (p.pos - me).len() > p.radius + self.b.parts[i].radius + 0.1 || !matches!(p.style, Style::Deck | Style::Beam | Style::Bulkhead | Style::Frame) { continue; }
            let q = part_box(p);
            let (a, b) = (lo.max(q.0 - e), hi.min(q.1 + e));
            let d = b - a;
            if d.x < 0.0 || d.y < 0.0 || d.z < 0.0 { continue; }
            let (mut far, mut thin) = (0, 0);
            for n in 1..3 { if d[n] > d[far] { far = n; } if d[n] < d[thin] { thin = n; } }
            if d[far] < 0.4 || far == thin { continue; }
            // steel to stand on counts for more than another wall
            found.push((d[far] * if p.style == Style::Deck { 1.0 } else { 0.5 }, k, (a + b) * 0.5, far, thin));
        }
        found.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut done: Vec<V3> = vec![];
        for (_, k, at, far, thin) in found {
            if done.len() >= most { break; }
            if done.iter().any(|d| (*d - at).len() < 1.5) { continue; }
            let ax = [X, Y, Z];
            self.b.seam(i, k, at, ax[far], ax[3 - far - thin], ax[thin], v(0.34, 0.17, 0.16), Kind::Bracket, Line::None, false);
            done.push(at);
        }
        done.len()
    }
    /// A sliding door in a doorway, on the side the way leads to. It opens along the wall.
    pub fn door(&mut self, w: Way, name: &'static str, tint: V3, open: bool, side: f32, slide: f32) -> usize {
        self.enter_of(w.wall);
        let rot = self.b.parts[w.wall].rot;
        let (x, z) = (rot.rot(X), rot.rot(Z) * side);
        let at = w.at + z * 0.115;
        let k = self.b.part(name, Style::Door, Bay::Workshop, Mat::Paint, tint, vec![Prim::new(Form::Box, v(0.63, 1.11, 0.055))], at, rot);
        self.b.role(k, Role::Door);
        self.b.parts[k].slide = x * (slide * 1.2);
        self.b.parts[k].on = open;
        self.b.parts[k].open = open as i32 as f32;
        if open { self.b.parts[k].pos += x * (slide * 1.2); }
        let j = self.b.parts[k].pos + x * (slide * 0.3) + v(0.0, 1.11, 0.0) - z * 0.05;
        self.b.seam(k, w.wall, j, x, Y, z, v(0.3, 0.12, 0.12), Kind::Bracket, Line::None, false);
        k
    }
    /// Something that stands on the floor of a cell. `u` and `w` run from -1 to 1 across the cell and along it; `h` is half its size.
    #[allow(clippy::too_many_arguments)]
    pub fn put(&mut self, cell: Cell, name: &'static str, style: Style, bay: Bay, mat: Mat, tint: V3, u: f32, w: f32, up: f32, h: V3) -> Option<usize> {
        let (t, p) = self.spot(cell, u, w, up, h)?;
        let k = self.b.bx(name, style, bay, mat, tint, p, h);
        // the seam goes on the side that faces the middle of the room
        let mid = self.space(cell);
        let c = (mid.0 + mid.1) * 0.5;
        let hint = if h.x < h.z { v(p.x + if p.x > c.x { -h.x - 0.5 } else { h.x + 0.5 }, self.floors[cell.deck] + 0.3, p.z) } else { v(p.x, self.floors[cell.deck] + 0.3, p.z + if p.z > c.z { -h.z - 0.5 } else { h.z + 0.5 }) };
        if up < 0.02 { self.b.join(k, t, hint); }
        Some(k)
    }
    pub fn spot(&mut self, cell: Cell, u: f32, w: f32, up: f32, h: V3) -> Option<(usize, V3)> {
        let t = *self.tiles.get(&(cell.deck, cell.seg, cell.lane))?;
        self.enter(cell.seg);
        let (lo, hi) = self.space(cell);
        let (c, e) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
        let g = 0.06;
        if e.x < h.x + g || e.z < h.z + g { return None; }
        Some((t, v(c.x + u * (e.x - h.x - g), lo.y + h.y + up + 0.002, c.z + w * (e.z - h.z - g))))
    }
    /// Bring a finished small ship aboard as cargo, turned about the upright axis and moved to `at`.
    pub fn stow(&mut self, s: Ship, at: V3, turn: Q) -> (usize, usize) {
        let first = self.b.parts.len();
        let sec = self.b.sec;
        for mut p in s.parts { p.pos = at + turn.rot(p.pos); p.rot = turn.mul(p.rot); p.anchor = false; p.rooms = [NOROOM; 2]; p.src += first; p.sec = sec; self.b.parts.push(p); }
        for mut j in s.joints { if j.half.x == 0.0 { continue; } j.a += first; j.b += first; j.pos = at + turn.rot(j.pos); j.rot = turn.mul(j.rot); j.seal = false; for o in &mut j.on { o.0 += first; } self.b.joints.push(j); }
        for l in s.lamps { let p = l.part + first; self.b.lamps.push(Lamp { pos: at + turn.rot(l.pos), dir: turn.rot(l.dir), part: p, lo: at + v(-9.0, -5.0, -9.0), hi: at + v(9.0, 6.0, 9.0), ..l }); }
        (first, self.b.parts.len())
    }
}
fn y_under(top: f32) -> f32 { top - 0.9 }
