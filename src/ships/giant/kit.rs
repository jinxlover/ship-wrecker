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

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Cell { pub deck: usize, pub lane: usize, pub seg: usize }
/// One doorway: the wall it is in, where its middle is, the way through it and the cells on both sides.
#[derive(Clone, Copy, Debug)]
pub struct Way { pub wall: usize, pub at: V3, pub from: Cell, pub to: Cell, /** A hatch at the foot of the wall, to crawl through. */ pub low: bool }
/// One room, passage or hall: its letter and every cell of it.
#[derive(Clone, Debug)]
pub struct Space { pub kind: u8, pub cells: Vec<Cell> }

/// One length of hull with a shape of its own. Points are kept from the top right, down, and round to the top left.
pub struct Barrel { pub from: usize, pub o: Outline, pub hw: f32, pub hh: f32, pub cy: f32, /** Where a frame may be parted. */ arcs: Vec<usize> }
impl Barrel {
    /// `right` is the right side from the roof's edge to the floor's, in metres. The roof and the floor are cut into `top` and `low` plates. `parts` names the points where frames part.
    pub fn new(from: usize, right: &[(f32, f32)], top: usize, low: usize, parts: &[usize]) -> Barrel {
        let n = right.len() - 1;
        let hw = right.iter().fold(0.0f32, |a, p| a.max(p.0));
        let (hh, cy) = ((right[0].1 - right[n].1) * 0.5, (right[0].1 + right[n].1) * 0.5);
        let mut p = right.to_vec();
        for k in 1..low { p.push((mix(right[n].0, -right[n].0, k as f32 / low as f32), right[n].1)); }
        p.extend(right.iter().rev().map(|q| (-q.0, q.1)));
        for k in 1..top { p.push((mix(-right[0].0, right[0].0, k as f32 / top as f32), right[0].1)); }
        let mut arcs: Vec<usize> = parts.iter().copied().chain(parts.iter().map(|i| n + low + n - i)).collect();
        arcs.sort();
        arcs.dedup();
        Barrel { from, o: p.iter().map(|q| (q.0 / hw, (q.1 - cy) / hh)).collect(), hw, hh, cy, arcs }
    }
    /// Half its width at a height; nothing above the roof or below the floor.
    pub fn wide(&self, y: f32) -> f32 { let u = (y - self.cy) / self.hh; if u.abs() > 1.0 { 0.0 } else { width(&self.o, u.clamp(-0.999, 0.999)) * self.hw } }
    fn at(&self, z: f32, k: f32) -> Station { Station(z, self.hw * k, self.hh * k, self.cy) }
}
/// One frame of a barrel: where it stands, its pieces and which piece each side of the outline is on.
pub struct Ring { pub st: Station, pub on: Vec<Option<usize>> }
/// One side of the outline between two frames, as it is about to be covered.
#[derive(Clone, Copy, Debug)]
pub struct Facet { pub bar: usize, pub seg: i32, pub side: usize, pub mid: V3, pub out: V3 }

pub struct Kit {
    pub b: Builder, pub bars: Vec<Barrel>, pub z0: f32, pub segs: usize, pub floors: Vec<f32>,
    plan: Vec<Vec<Vec<u8>>>, pub names: Vec<(usize, &'static str)>,
    pub rings: Vec<Ring>, pub skins: Vec<usize>, pub tiles: HashMap<(usize, usize, usize), usize>, pub beams: HashMap<(usize, usize, i32), usize>,
    pub walls: HashMap<(usize, usize, usize, bool), usize>, pub ways: Vec<Way>, pub spaces: Vec<Space>,
    /// Passages that lie open along a hall, each with the cell of the hall beside it, and the cells that a story has closed.
    pub galleries: Vec<(Cell, Cell)>, pub closed: Vec<Cell>,
    /// Where a hatch leads through the foot of a wall, whatever else does.
    pub low: Vec<(Cell, Cell)>,
}
use std::collections::HashMap;

impl Kit {
    pub fn new(b: Builder, bars: Vec<Barrel>, z0: f32, floors: &[f32], plan: &[&str], names: &[(usize, &'static str)]) -> Kit {
        let plan: Vec<Vec<Vec<u8>>> = plan.iter().map(|d| d.lines().filter(|l| l.contains('|')).map(|l| l.trim().bytes().filter(|&c| c != b'|').collect()).collect()).collect();
        let segs = plan[0][0].len();
        for (d, p) in plan.iter().enumerate() { assert_eq!(p.len(), 5, "deck {d}"); for (l, r) in p.iter().enumerate() { assert_eq!(r.len(), segs, "deck {d} row {l}"); } }
        Kit { b, bars, z0, segs, floors: floors.to_vec(), plan, names: names.to_vec(), rings: vec![], skins: vec![], tiles: HashMap::new(), beams: HashMap::new(), walls: HashMap::new(), ways: vec![], spaces: vec![], galleries: vec![], closed: vec![], low: vec![] }
    }
    pub fn z(&self, f: usize) -> f32 { self.z0 + f as f32 * SEG }
    /// The letter in a cell; blank outside the plan.
    pub fn at(&self, deck: i32, lane: i32, seg: i32) -> u8 {
        if deck < 0 || lane < 0 || seg < 0 { return b' '; }
        self.plan.get(deck as usize).and_then(|d| d.get(lane as usize)).and_then(|r| r.get(seg as usize)).copied().unwrap_or(b' ')
    }
    pub fn of(&self, c: Cell) -> u8 { self.at(c.deck as i32, c.lane as i32, c.seg as i32) }
    pub fn bar(&self, seg: usize) -> &Barrel { self.bars.iter().rev().find(|b| b.from <= seg).unwrap() }
    /// The larger of the two barrels that meet at a frame.
    fn bar_at(&self, f: usize) -> usize {
        let of = |s: usize| self.bars.iter().rposition(|b| b.from <= s).unwrap();
        let (a, b) = (of(f.saturating_sub(1)), of(f.min(self.segs - 1)));
        if self.bars[a].hw * self.bars[a].hh >= self.bars[b].hw * self.bars[b].hh { a } else { b }
    }
    /// Half the clear width between the frames at a height, in one stretch.
    pub fn clear(&self, y: f32, seg: usize) -> f32 { (self.bar(seg).wide(y) - 0.56).max(0.0) }
    /// Everything built while in one stretch belongs to that section.
    pub fn enter(&mut self, seg: usize) { let n = self.names.iter().rev().find(|n| n.0 <= seg).unwrap_or(&self.names[0]).1; self.b.section(n); }
    fn narrow(&self, deck: usize, seg: usize) -> bool { let y = self.floors[deck]; self.clear(y - TILE, seg).min(self.clear(y, seg)) < 7.6 }
    /// The two sides of a lane on a deck, at the height of its floor.
    pub fn span(&self, deck: usize, lane: usize, seg: usize) -> (f32, f32) {
        let y = self.floors[deck];
        let w = self.clear(y - TILE, seg).min(self.clear(y, seg)) - 0.02;
        // where the hull is narrow the inboard rooms reach all the way to it
        if self.narrow(deck, seg) && matches!(lane, 0 | 1 | 3 | 4) { return match lane { 0 => (-w, -w), 1 => (-w, LINES[1].max(-w)), 3 => (LINES[2].min(w), w), _ => (w, w) }; }
        let (a, b) = (if lane == 0 { -w } else { LINES[lane - 1].max(-w) }, if lane == 4 { w } else { LINES[lane].min(w) });
        (a, b.max(a))
    }
    /// The box of air in a cell, from its floor to the beams above.
    pub fn space(&self, c: Cell) -> (V3, V3) {
        let ((x0, x1), y) = (self.span(c.deck, c.lane, c.seg), self.floors[c.deck]);
        (v(x0 + 0.06, y, self.z(c.seg) + 0.12), v(x1 - 0.06, y + HIGH - TILE - BEAM, self.z(c.seg + 1) - 0.12))
    }
    /// Does this cell have a floor of its own, or is it open to the deck below?
    fn floored(&self, d: i32, l: i32, s: i32) -> bool {
        let c = self.at(d, l, s);
        let under = self.at(d + 1, l, s);
        // a room with nothing above it still gets a ceiling
        if c == b' ' { let w = self.span(d as usize, l as usize, s as usize); return under != b' ' && l < 5 && w.1 - w.0 > 0.8; }
        // a hall is open to itself, a shaft to itself and to any hall it meets
        !((c.is_ascii_uppercase() || c == b'^') && under == c || c == b'^' && under.is_ascii_uppercase() || c.is_ascii_uppercase() && under == b'^')
    }

    // ---- hull ----
    /// A frame in arcs of a few straight pieces each, so that each can go through a bay's mouth. Arcs that `keep` turns down are left out.
    fn frame(&mut self, bar: usize, st: Station, tint: V3, keep: &dyn Fn(V3) -> bool) -> usize {
        let (o, cut) = (self.bars[bar].o.clone(), self.bars[bar].arcs.clone());
        let (n, d, w) = (o.len(), 0.2, 0.15);
        let c0 = v(0.0, st.3, st.0);
        let mut on = vec![None; n];
        let arcs: Vec<Option<usize>> = (0..cut.len()).map(|a| {
            let len = (cut[(a + 1) % cut.len()] + n - cut[a] - 1) % n + 1;
            let ids: Vec<usize> = (0..len).map(|k| (cut[a] + k) % n).collect();
            let mid = ids.iter().fold(ZERO, |m, &i| m + st.p(o[i], 0.0) + st.p(o[(i + 1) % n], 0.0)) * (0.5 / len as f32);
            if !keep(mid) { return None; }
            let prims = ids.iter().map(|&i| {
                let (p, q) = (st.p(o[i], 0.15) - c0, st.p(o[(i + 1) % n], 0.15) - c0);
                let m = (p + q) * 0.5;
                let x = (q - p).norm();
                let y = Z.cross(x);
                let y = if y.dot(m) < 0.0 { -y } else { y };
                Prim::new(Form::Box, v((q - p).len() * 0.5 - 0.005, d, w)).at(m - y * d, Q::axes(y.cross(Z), y, Z))
            }).collect();
            let k = self.b.part("Hull frame", Style::Frame, Bay::Press, Mat::Steel, tint, prims, c0, QI);
            for i in ids { on[i] = Some(k); }
            Some(k)
        }).collect();
        for a in 0..arcs.len() { let e = (a + 1) % arcs.len(); if let (Some(i), Some(j)) = (arcs[a], arcs[e]) { let p = st.p(o[cut[e]], 0.4); self.b.join(i, j, p - (p - c0).norm() * 0.6); } }
        self.rings.push(Ring { st, on });
        self.rings.len() - 1
    }
    /// The piece of a ring nearest to a point.
    pub fn arc(&self, ring: usize, p: V3) -> usize { self.rings[ring].on.iter().flatten().copied().min_by(|&a, &b| self.b.parts[a].sdf(p).0.total_cmp(&self.b.parts[b].sdf(p).0)).unwrap() }
    /// Frames and skin for every barrel, with a flat wall wherever a wide one meets a narrow one. `bow` and `stern` are
    /// the frames beyond the plan, each a distance and a scale. `dress` says what covers each place and how many frames
    /// long its plates may be. The first rings are those of the plan, one for each of its frames.
    pub fn hull(&mut self, bow: &[(f32, f32)], stern: &[(f32, f32)], tint: &dyn Fn(usize) -> V3, keep: &dyn Fn(V3) -> bool, dress: &dyn Fn(Facet) -> Option<(Skin, usize)>) {
        for f in 0..=self.segs { self.enter(f.min(self.segs - 1)); let b = self.bar_at(f); let st = self.bars[b].at(self.z(f), 1.0); self.frame(b, st, tint(b), keep); }
        for b in 0..self.bars.len() {
            let (from, to) = (self.bars[b].from, self.bars.get(b + 1).map_or(self.segs, |x| x.from));
            let mut run: Vec<(i32, usize)> = vec![];
            if b == 0 { self.enter(0); for (k, &(d, s)) in bow.iter().enumerate() { let st = self.bars[b].at(self.z(0) - d, s); run.push((k as i32 - bow.len() as i32, self.frame(b, st, tint(b), keep))); } }
            for f in from..=to {
                // at a step the narrow barrel starts behind the wall that closes the wide one
                let r = if self.bar_at(f) == b { f } else {
                    let e = if f == from { 1.0 } else { -1.0 };
                    self.enter(if f == from { f } else { f - 1 });
                    self.cap(self.bar_at(f), Some(b), f, self.z(f), e, 1.0);
                    let st = self.bars[b].at(self.z(f) + e * 0.47, 1.0);
                    self.frame(b, st, tint(b), keep)
                };
                run.push((f as i32, r));
            }
            if b + 1 == self.bars.len() { self.enter(self.segs - 1); for (k, &(d, s)) in stern.iter().enumerate() { let st = self.bars[b].at(self.z(self.segs) + d, s); run.push(((self.segs + 1 + k) as i32, self.frame(b, st, tint(b), keep))); } }
            self.cover(b, &run, dress);
            if b == 0 { self.enter(0); let r = run[0].1; let (z, k) = (self.rings[r].st.0, bow.first().map_or(1.0, |x| x.1)); self.cap(b, None, r, z, -1.0, k); }
            if b + 1 == self.bars.len() { self.enter(self.segs - 1); let r = run[run.len() - 1].1; let (z, k) = (self.rings[r].st.0, stern.last().map_or(1.0, |x| x.1)); self.cap(b, None, r, z, 1.0, k); }
        }
    }
    fn cover(&mut self, bar: usize, run: &[(i32, usize)], dress: &dyn Fn(Facet) -> Option<(Skin, usize)>) {
        let (o, th) = (self.bars[bar].o.clone(), 0.14);
        let (n, cy) = (o.len(), self.bars[bar].cy);
        for i in 0..n {
            let j = (i + 1) % n;
            let place = |t: &Kit, a: usize| {
                let (p, q) = (t.rings[run[a].1].st, t.rings[run[a + 1].1].st);
                let mid = (p.p(o[i], 0.0) + p.p(o[j], 0.0) + q.p(o[i], 0.0) + q.p(o[j], 0.0)) * 0.25;
                let e = p.p(o[j], 0.0) - p.p(o[i], 0.0);
                Facet { bar, seg: run[a].0, side: i, mid, out: v(-e.y, e.x, 0.0).norm() }
            };
            let mut a = 0;
            while a + 1 < run.len() {
                let Some((d, most)) = dress(place(self, a)) else { a += 1; continue };
                // go on over the next frame while the next place is dressed alike and lies in the same plane
                let mut e = a + 1;
                while e - a < most && e + 1 < run.len() {
                    let same = dress(place(self, e)).is_some_and(|(x, m)| m >= most && x.name == d.name && x.tint == d.tint && x.label == d.label);
                    let (p, q) = (self.rings[run[e].1].st, self.rings[run[e + 1].1].st);
                    if !same || p.1 != q.1 || p.2 != q.2 { break; }
                    e += 1;
                }
                self.enter(run[a].0.clamp(0, self.segs as i32 - 1) as usize);
                let (s0, s1) = (self.rings[run[a].1].st, self.rings[run[e].1].st);
                let p = [s0.p(o[i], 0.0), s0.p(o[j], 0.0), s1.p(o[j], 0.0), s1.p(o[i], 0.0)];
                let mid = (p[0] + p[1] + p[2] + p[3]) * 0.25;
                let k = self.b.panel(d, p, mid - v(0.0, cy, mid.z), th, 0.018);
                self.b.label(k, d.label);
                self.skins.push(k);
                // the mark of her own skin, not that of a boat aboard: people fixed things to it
                self.b.parts[k].param[3] = 1.0;
                let q = self.b.parts[k].rot;
                let (x, y, z) = (q.rot(X), q.rot(Y), q.rot(Z));
                for m in a..=e {
                    let Some(ring) = self.rings[run[m].1].on[i] else { continue };
                    let st = self.rings[run[m].1].st;
                    let (g, f) = (if m == a { 1.0 } else if m == e { -1.0 } else { 0.0 }, (st.p(o[i], 0.0) + st.p(o[j], 0.0)) * 0.5);
                    let w = (st.p(o[j], 0.0) - st.p(o[i], 0.0)).len() * 0.5;
                    self.b.seam(k, ring, f + z * (g * 0.06) - y * (th + 0.005), x, y, z, v((w - 0.12).clamp(0.12, 0.38), 0.15, 0.13), Kind::Weld, Line::None, false);
                }
                a = e;
            }
        }
    }
    /// A flat wall across the end of a barrel, in strips no higher than a deck, open where a narrower barrel goes on.
    fn cap(&mut self, wide: usize, narrow: Option<usize>, ring: usize, z: f32, e: f32, k: f32) {
        let ends = |b: &Barrel, k: f32| b.o.iter().map(|p| b.cy + p.1 * b.hh * k).collect::<Vec<f32>>();
        let mut ys = ends(&self.bars[wide], k);
        if let Some(n) = narrow { let b = &self.bars[n]; ys.extend([b.cy - b.hh + 0.3, b.cy + b.hh - 0.3]); ys.extend(ends(b, 1.0)); }
        ys.sort_by(f32::total_cmp);
        let mut cut: Vec<f32> = vec![];
        for y in ys { if cut.last().is_none_or(|l| y - l > 0.31) { cut.push(y); } }
        let mut i = 1;
        while i < cut.len() { if cut[i] - cut[i - 1] > 4.2 { cut.insert(i, (cut[i] + cut[i - 1]) * 0.5); } else { i += 1; } }
        let (paint, name) = (self.b.parts[self.rings[ring].on.iter().flatten().copied().next().unwrap()].tint * 0.8, if narrow.is_some() { "End wall" } else if e < 0.0 { "Bow plate" } else { "Stern plate" });
        for w in cut.windows(2) {
            let b = &self.bars[wide];
            let out = |y: f32| (b.wide(b.cy + (y - b.cy) / k * 0.9995) * k - 0.02).max(0.0);
            let (o0, o1) = (out(w[0] + 1e-3), out(w[1] - 1e-3));
            let inn = |y: f32| narrow.map_or(0.0, |n| (self.bars[n].wide(y) - 0.3).max(0.0));
            let mid = (w[0] + w[1]) * 0.5;
            let open = narrow.is_some_and(|n| self.bars[n].wide(mid) > 0.4);
            let (i0, i1) = if open { (inn(w[0] + 1e-3), inn(w[1] - 1e-3)) } else { (0.0, 0.0) };
            if (o0 - i0).min(o1 - i1) < 0.25 || o0.min(o1) < 0.3 { continue; }
            let mut pair = vec![];
            for x in [-1.0f32, 1.0] {
                let zf = z + e * 0.30;
                let p = [v(x * i0, w[0], zf), v(x * o0, w[0], zf), v(x * o1, w[1], zf), v(x * i1, w[1], zf)];
                let q = self.b.panel(skin(name, paint).unwrap(), p, Z * e, 0.14, 0.012);
                self.skins.push(q);
                let m = v(x * ((o0 + o1) * 0.5 - 0.3), mid, zf);
                let a = self.arc(ring, m);
                self.b.join(q, a, m + v(x * 0.8, 0.0, e * 0.3));
                pair.push(q);
            }
            if !open { self.b.join_as(pair[1], pair[0], v(0.0, mid, z + e * 0.7), Kind::Weld, Line::None); }
        }
    }
    /// The plate of the hull nearest to a point outside it.
    pub fn plate(&self, p: V3) -> usize { self.skins.iter().copied().min_by(|&a, &b| self.b.parts[a].sdf(p).0.total_cmp(&self.b.parts[b].sdf(p).0)).unwrap() }

    // ---- decks ----
    /// Beams, floors, walls and doorways for the whole plan. 
    pub fn decks(&mut self, paint: &dyn Fn(&Kit, Cell) -> (V3, V3)) {
        let steel = c(0x565c62);
        for d in 0..self.floors.len() {
            let top = self.floors[d];
            let has = |k: &Kit, l: i32, s: i32| s >= 0 && s < k.segs as i32 && k.floored(d as i32, l, s);
            for f in 0..=self.segs {
                self.enter(f.min(self.segs - 1));
                let (z, big) = (self.z(f), self.bar_at(f));
                // a little less where the shoulder lies flat, for the frame is measured across its slope
                let clear = |t: &Kit, y: f32| { let b = &t.bars[big]; let flat = (b.wide(y) - b.wide(y + 0.3)).max(0.0); (b.wide(y) - 0.56 - if flat > 0.5 { 0.3 } else { 0.0 }).max(0.0) };
                for side in [-1i32, 1] {
                    let (i, o) = (2 + side, 2 + side * 2);
                    // a wall across a hall needs a beam at its head as well as one at its foot
                    let cross = |d: i32, l: i32| self.at(d, l, f as i32) != self.at(d, l, f as i32 - 1);
                    let any = |l: i32| has(self, l, f as i32) || has(self, l, f as i32 - 1) || cross(d as i32, l) || cross(d as i32 + 1, l);
                    let inner = any(2) || any(i);
                    let w = clear(self, top - TILE).min(clear(self, top - TILE - BEAM));
                    if w < 1.4 { continue; }
                    let sx = side as f32;
                    let y = top - TILE - BEAM * 0.5;
                    let arc = |k: &Kit, y: f32| k.arc(f, v(sx * w, y, z));
                    let mut out = None;
                    if (inner || any(o)) && w > 6.4 {
                        let k = self.b.bx("Deck beam", Style::Beam, Bay::Press, Mat::Steel, steel, v(sx * (6.0 + w) * 0.5, y, z), v((w - 6.0) * 0.5 - 0.005, BEAM * 0.5, 0.1));
                        let a = arc(self, y);
                        self.b.join(k, a, v(sx * (w - 0.5), y - 0.5, z));
                        self.beams.insert((d, f, side * 2), k);
                        out = Some(k);
                    }
                    if inner {
                        let x1 = if out.is_some() { 6.0 } else { w };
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
                let (x0, x1) = self.span(d, l, s);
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
        // the loft under the roof is one open crawl, so it has no walls
        for d in 1..self.floors.len() { for s in 0..self.segs { for l in 0..5usize {
            let a = Cell { deck: d, lane: l, seg: s };
            for (e, long) in [(Cell { lane: l + 1, ..a }, true), (Cell { seg: s + 1, ..a }, false)] {
                if (e.lane > 4 || e.seg >= self.segs) || self.of(a) == self.of(e) { continue; }
                // no wall where the hull is already the wall, or where a flat end wall closes the step
                let tall = |c: Cell| self.of(c).is_ascii_uppercase();
                // a hall runs out to the hull, and a shaft beside a hall is part of it
                if long && (tall(a) && matches!(self.of(e), b' ' | b'^') || tall(e) && matches!(self.of(a), b' ' | b'^') || matches!((self.of(a), self.of(e)), (b' ', b'^') | (b'^', b' '))) { continue; }
                // a passage along the side of a hall is a gallery, open to it
                if long && (l == 0 && self.of(a) == b'.' && tall(e) || l == 3 && self.of(e) == b'.' && tall(a)) { self.galleries.push(if l == 0 { (a, e) } else { (e, a) }); continue; }
                let (y, blank) = (self.floors[d], self.of(a) == b' ' || self.of(e) == b' ');
                if long && (LINES[l].abs() > self.clear(y, s).min(self.clear(y + 2.0, s)) - 0.05 || LINES[l].abs() > 3.0 && self.narrow(d, s)) { continue; }
                if !long && blank && !std::ptr::eq(self.bar(s), self.bar(s + 1)) { let (p, q) = (self.span(d, l, s), self.span(d, l, s + 1)); if p.0.max(q.0) + 0.7 > p.1.min(q.1) { continue; } }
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
            let mut mine: Vec<(f32, usize, usize)> = edges.iter().enumerate().filter_map(|(k, (a, b, long))| {
                let (x, y) = (which(a), which(b));
                let (me, other) = if x == Some(n) { (a, y?) } else if y == Some(n) { (b, x?) } else { return None };
                let hall = self.spaces[other].kind;
                // a door in the end wall of a passage would let one look from room to room down the ship
                if !long && s.kind == b'^' && !hall.is_ascii_uppercase() && hall != b'.' { return None; }
                let end = if *long { 0.0 } else { 2.0 };
                let far = (me.seg as f32 - mid).abs() * 0.2 + if hall == b'.' { 0.0 } else if hall == b'^' { 3.0 } else { 6.0 } + end + (me.deck as f32) * 0.01;
                Some((far, k, other))
            }).collect();
            mine.sort_by(|a, b| a.0.total_cmp(&b.0));
            // a hall or a shaft opens on every deck it passes, small rooms once, bigger ones twice, to different places
            let want = if tall { 99 } else { 1 + (s.cells.len() > 2 || s.cells[0].lane == 2) as usize };
            let (mut got, mut decks) = (0, std::collections::HashSet::new());
            let mut end = false;
            for (_, k, other) in mine {
                if got >= want { break; }
                // a store in the middle of a passage opens at one end only
                if !tall && !edges[k].2 && s.cells[0].lane == 2 && std::mem::replace(&mut end, true) { continue; }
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
                let (p, q) = (self.span(a.deck, a.lane, a.seg), self.span(a.deck, a.lane, a.seg + 1));
                let (x0, x1) = (p.0.max(q.0), p.1.min(q.1));
                if x1 - x0 < 0.7 { continue; }
                let c = (x0 + x1) * 0.5;
                // the outermost walls lean with the hull
                let w = |y: f32| self.clear(y, a.seg).min(self.clear(y, a.seg + 1)) - 0.03;
                let (l, h) = (if a.lane == 0 || a.lane == 1 && self.narrow(a.deck, a.seg) { [-w(y0 + 0.02), -w(y1)] } else { [x0 + 0.055; 2] }, if a.lane == 4 || a.lane == 3 && self.narrow(a.deck, a.seg) { [w(y0 + 0.02), w(y1)] } else { [x1 - 0.055; 2] });
                (v(c, y0, self.z(a.seg + 1)), QI, l.map(|x| x - c), h.map(|x| x - c))
            };
            let low = self.low.iter().any(|&p| p == (a, e) || p == (e, a));
            let gap = low || open.contains(&k);
            let small = lo[0].abs().min(hi[0]) < 0.9;
            let tint = paint(self, main).0;
            let name = if gap { "Doorway wall" } else { "Cabin wall" };
            let w = self.wall(name, tint, mid + v(0.0, 0.005, 0.0), rot, lo, hi, y1 - y0 - 0.005, (gap && !small).then_some((0.55, 0.1, if low { 1.3 } else { 2.2 })));
            self.walls.insert((a.deck, a.lane, a.seg, long), w);
            if gap && !small { self.ways.push(Way { wall: w, at: mid + v(0.0, if low { 0.7 } else { 1.15 }, 0.0), from: a, to: e, low }); }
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
            // boxes that overlap may still not touch, as with a bent frame: take the point on the line that is on both
            let mid = (a + b) * 0.5;
            let near = |t: f32| { let mut m = mid; m[far] = mix(a[far], b[far], t); for _ in 0..24 { let (d, n) = self.b.parts[i].sdf(m); m -= n * (d * 0.9); let (d, n) = p.sdf(m); m -= n * (d * 0.9); } (self.b.parts[i].sdf(m).0.abs().max(p.sdf(m).0.abs()), m) };
            let Some((off, m)) = [0.5, 0.3, 0.7, 0.12, 0.88, 0.0, 1.0].into_iter().map(near).min_by(|x, y| (x.0 > 0.03).cmp(&(y.0 > 0.03)).then(((x.1 - mid).len()).total_cmp(&(y.1 - mid).len()))) else { continue };
            if off > 0.05 { continue; }
            // steel to stand on counts for more than another wall
            found.push((d[far] * if p.style == Style::Deck { 1.0 } else { 0.5 }, k, m, far, thin));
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
    pub fn door(&mut self, w: Way, name: &'static str, tint: V3, open: bool, side: f32, slide: f32) -> Option<usize> {
        self.enter_of(w.wall);
        let rot = self.b.parts[w.wall].rot;
        let (x, z) = (rot.rot(X), rot.rot(Z) * side);
        let at = w.at + z * 0.115;
        // it hangs from the side of the doorway that has wall enough
        let room = |s: f32| [0.9f32, 1.7].iter().all(|&u| self.b.parts[w.wall].sdf(w.at + x * (s * u) + v(0.0, 0.9, 0.0)).0 < 0.05);
        let slide = if room(slide) { slide } else if room(-slide) { -slide } else { return None };
        let k = self.b.part(name, Style::Door, Bay::Workshop, Mat::Paint, tint, vec![Prim::new(Form::Box, v(0.63, 1.11, 0.055))], at, rot);
        self.b.role(k, Role::Door);
        self.b.parts[k].slide = x * (slide * 1.2);
        self.b.parts[k].on = open;
        self.b.parts[k].open = open as i32 as f32;
        if open { self.b.parts[k].pos += x * (slide * 1.2); }
        let j = self.b.parts[k].pos + x * (slide * 0.3) + v(0.0, 1.11, 0.0) - z * 0.05;
        self.b.seam(k, w.wall, j, x, Y, z, v(0.3, 0.12, 0.12), Kind::Bracket, Line::None, false);
        Some(k)
    }
    /// Something that stands on the floor of a cell. `u` and `w` run from -1 to 1 across the cell and along it; `h` is half its size.
    #[allow(clippy::too_many_arguments)]
    pub fn put(&mut self, cell: Cell, name: &'static str, style: Style, bay: Bay, mat: Mat, tint: V3, u: f32, w: f32, up: f32, h: V3) -> Option<usize> {
        let (t, p) = self.spot(cell, u, w, up, h)?;
        let k = self.b.bx(name, style, bay, mat, tint, p, h);
        // the seam goes on the side that faces the middle of the room
        let mid = self.space(cell);
        let c = (mid.0 + mid.1) * 0.5;
        self.b.parts[k].param = [if p.x > c.x { -1.0 } else { 1.0 }, if p.z > c.z { -1.0 } else { 1.0 }, 0.0, 0.0];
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
    /// Something that hangs from the beam at the after end of a cell, on a rod of length `rod`. `u` runs across the cell.
    pub fn dangle(&mut self, cell: Cell, name: &'static str, bay: Bay, mat: Mat, tint: V3, u: f32, rod: f32, h: V3) -> Option<usize> {
        let side = [-2, -1, 1, 1, 2][cell.lane];
        let d = cell.deck.checked_sub(1)?;
        let &m = self.beams.get(&(d, cell.seg + 1, side))?;
        self.enter(cell.seg);
        let (lo, hi) = self.space(cell);
        let (x, y, z) = (mix(lo.x, hi.x, u * 0.5 + 0.5), self.floors[d] - TILE - BEAM - 0.003, self.z(cell.seg + 1));
        // where a wall stands under the beam it goes on the side of the beam
        let c = if self.walls.contains_key(&(cell.deck, cell.lane, cell.seg, false)) { v(x, y + 0.12, z - 0.103 - h.z) } else { v(x, y - rod - h.y, z) };
        let mut p = vec![Prim::new(Form::Box, h)];
        if rod > 0.0 { p.push(Prim::new(Form::Box, v(0.03, rod * 0.5, 0.03)).at(v(0.0, h.y + rod * 0.5, 0.0), QI)); }
        let k = self.b.part(name, Style::Mast, bay, mat, tint, p, c, QI);
        self.b.join(k, m, v(x + 0.5, y, z));
        Some(k)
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
    /// Words on a wall: a board on the first thing that a line from `from` meets, moved along until it lies flat. Lines are
    /// parted by a line break, and a line that begins with `~` is struck out. `big` is the height of a line in metres.
    pub fn hang(&mut self, name: &'static str, label: &'static str, tint: V3, from: V3, dir: V3, big: f32) -> Option<usize> {
        let wide = label.lines().map(|l| l.chars().count()).max().unwrap_or(0).max(6) as f32;
        let q = self.pin(name, Mat::Wood, tint, from, dir, v(wide * big * 0.27 + 0.07, label.lines().count().max(1) as f32 * big * 0.62 + 0.06, 0.02))?;
        self.b.label(q, label);
        Some(q)
    }
    /// The same for a thing without words, of half size `h` across, up and out from the wall.
    pub fn pin(&mut self, name: &'static str, mat: Mat, tint: V3, from: V3, dir: V3, h: V3) -> Option<usize> {
        let (n, x) = (-dir, Y.cross(-dir));
        let near: Vec<usize> = (0..self.b.parts.len()).filter(|&i| (self.b.parts[i].pos - from).len() < self.b.parts[i].radius + 7.0).collect();
        let first = |p: V3| near.iter().map(|&i| (self.b.parts[i].sdf(p).0, i)).fold((9.0f32, 0), |a, b| if b.0 < a.0 { b } else { a });
        for (o, up) in [0.0f32, 0.62, -0.62, 0.95, -0.95, 1.4, -1.4, 1.9, -1.9, 2.4, -2.4].into_iter().flat_map(|o| [(o, 0.0f32), (o, 0.35)]) {
            let p = from + x * o + Y * up;
            let (mut t, mut k) = (0.0f32, first(p));
            while t < 6.0 && k.0 > 0.004 { t += k.0.max(0.004); k = first(p + dir * t); }
            if t >= 6.0 || t < 0.2 || self.b.parts[k.1].role != Role::Plain || self.b.parts[k.1].name.ends_with("oard") { continue; }
            let at = p + dir * (t - 0.03 - h.z);
            let flat = [(-1.0f32, -1.0f32), (-1.0, 0.0), (-1.0, 1.0), (0.0, -1.0), (0.0, 1.0), (1.0, -1.0), (1.0, 0.0), (1.0, 1.0), (0.5, 0.0), (-0.5, 0.0)].iter().all(|&(a, b)| { let q = at + x * (a * h.x) + Y * (b * h.y); self.b.parts[k.1].sdf(q + dir * (0.03 + h.z)).0.abs() < 0.03 && first(q).0 > 0.015 && first(q + n * 0.12).0 > 0.02 });
            if !flat { continue; }
            let sec = self.b.parts[k.1].sec as usize;
            let sec = self.b.sections[sec].name;
            self.b.section(sec);
            let q = self.b.part(name, Style::Gauge, Bay::Workshop, mat, tint, vec![Prim::new(Form::Box, h)], at, Q::axes(x, Y, n));
            self.b.join(q, k.1, at + Y * (h.y + 0.3) + dir * 0.03);
            return Some(q);
        }
        None
    }
    /// The cells that lead on from each cell, with nothing cut.
    pub fn links(&self) -> HashMap<Cell, Vec<Cell>> {
        let mut next: HashMap<Cell, Vec<Cell>> = HashMap::new();
        let mut link = |a: Cell, b: Cell| { next.entry(a).or_default().push(b); next.entry(b).or_default().push(a); };
        for w in &self.ways { link(w.from, w.to); }
        for g in &self.galleries { link(g.0, g.1); }
        for s in &self.spaces { for (n, a) in s.cells.iter().enumerate() { for b in &s.cells[n + 1..] { if a.deck.abs_diff(b.deck) + a.lane.abs_diff(b.lane) + a.seg.abs_diff(b.seg) == 1 { link(*a, *b); } } } }
        // a shaft stands open to a hall over it or under it
        for s in &self.spaces { for &c in &s.cells { let e = Cell { deck: c.deck + 1, ..c }; let (a, b) = (self.of(c), self.of(e)); if a != b && b != b' ' && (a == b'^' && b.is_ascii_uppercase() || b == b'^' && a.is_ascii_uppercase()) { link(c, e); } } }
        next
    }
    /// How many cells it is from each cell to the nearest of `outs`, by open ways only.
    pub fn way_out(&self, outs: &[Cell]) -> HashMap<Cell, (u32, Cell)> {
        let next = self.links();
        let mut far: HashMap<Cell, (u32, Cell)> = outs.iter().map(|&c| (c, (0, c))).collect();
        let mut row = std::collections::VecDeque::from(outs.to_vec());
        while let Some(c) = row.pop_front() {
            let d = far[&c].0;
            for &e in next.get(&c).into_iter().flatten() { if !far.contains_key(&e) && !self.closed.contains(&e) { far.insert(e, (d + 1, c)); row.push_back(e); } }
        }
        far
    }
    /// Painted on the wall beside every shaft: the deck, the section and the frame, and the way to the chapel, the long table,
    /// the boat hall and out. The label is "section|frame|four ways", read by the wall's model.
    pub fn signs(&mut self, outs: &[Cell], half: usize) {
        let to = |k: u8| self.spaces.iter().filter(|s| s.kind == k).flat_map(|s| s.cells.clone()).collect::<Vec<_>>();
        let far = [self.way_out(&to(b'C')), self.way_out(&to(b'T')), self.way_out(&to(b'H')), self.way_out(outs)];
        for w in self.ways.clone() {
            let (hall, shaft) = if self.of(w.from) == b'.' { (w.from, w.to) } else { (w.to, w.from) };
            // there is no room for it beside a door in an end wall
            if self.of(shaft) != b'^' || self.of(hall) != b'.' || hall.lane == shaft.lane { continue; }
            let name = self.names.iter().rev().find(|n| n.0 <= hall.seg).unwrap().1;
            let ways: String = far.iter().map(|f| Self::turn(f, hall, shaft)).collect();
            let p = &mut self.b.parts[w.wall];
            p.label = word(format!("{name}|{}|{ways}", hall.seg + 1));
            // painted on the side of the passage, which is outboard where the shaft is amidships
            p.param = [hall.deck as f32 + 1.0, (shaft.lane == 2) as i32 as f32, p.param[2] + (hall.seg >= half) as i32 as f32, 7.0];
        }
        // the same on a board wherever the passage stops and goes round something
        let ends: Vec<(Cell, usize)> = self.spaces.iter().filter(|s| s.kind == b'.').flat_map(|s| s.cells.clone()).filter(|c| c.lane == 2).flat_map(|c| [c.seg.wrapping_sub(1), c.seg].map(|s| (c, s))).collect();
        for (c, s) in ends {
            let Some(&w) = self.walls.get(&(c.deck, 2, s, false)) else { continue };
            if self.b.parts[w].name != "Cabin wall" || !far[3].contains_key(&c) || self.closed.contains(&c) { continue; }
            let name = self.names.iter().rev().find(|n| n.0 <= c.seg).unwrap().1;
            let n = if s == c.seg { -Z } else { Z };
            self.enter(c.seg);
            let ways: String = far.iter().map(|f| Self::turn(f, c, c)).collect();
            let at = v(0.0, self.floors[c.deck] + 1.55, self.z(s + 1)) + n * 0.105;
            let q = self.b.part("Way board", Style::Gauge, Bay::Workshop, Mat::Wood, self.b.parts[w].tint, vec![Prim::new(Form::Box, v(0.92, 0.52, 0.02))], at, Q::axes(Y.cross(n), Y, n));
            self.b.join(q, w, at + Y * 0.8 - n * 0.03);
            self.b.parts[q].label = word(format!("{name}|{}|{ways}", c.seg + 1));
            self.b.parts[q].param = [c.deck as f32 + 1.0, 0.0, (c.seg >= half) as i32 as f32, 7.0];
        }
    }
    /// Which way to go from a passage, by a shaft if that is nearer: 1 forward, 2 aft, 3 port, 4 starboard, 5 up, 6 down, 0 here.
    pub fn turn(far: &HashMap<Cell, (u32, Cell)>, hall: Cell, shaft: Cell) -> char {
        let Some(&(_, mut to)) = far.get(&hall) else { return '0' };
        let mut c = hall;
        if to == shaft && far[&shaft].0 > 0 { c = shaft; to = far[&shaft].1; }
        if to.deck < c.deck { '5' } else if to.deck > c.deck { '6' } else if to.seg < c.seg { '1' } else if to.seg > c.seg { '2' } else if to.lane < c.lane { '3' } else if to.lane > c.lane { '4' } else { '0' }
    }
}
/// A label made up while building. Each is kept once, however often the ship is built.
fn word(s: String) -> &'static str {
    thread_local! { static KEPT: std::cell::RefCell<std::collections::HashSet<&'static str>> = std::cell::RefCell::default(); }
    KEPT.with_borrow_mut(|k| { if let Some(&w) = k.get(s.as_str()) { return w; } let w: &'static str = Box::leak(s.into_boxed_str()); k.insert(w); w })
}
fn y_under(top: f32) -> f32 { top - 0.9 }
