//! What makes the long passages of the Vigil those of a ship that must hold its air: round doors in thick rings, painted
//! pipes overhead and stores wherever a net will hang.
use super::kit::*;
use super::vigil::Ink;
use super::super::*;
use crate::grid::part_box;

/// The hole in a ring: half its width, half its height, and how high its middle is over the floor.
pub const HOLE: (f32, f32, f32) = (0.74, 0.92, 1.24);
const TALL: f32 = 2.38;

/// Is the place free, but for the walls, floors and beams that it may touch?
pub(super) fn free(t: &Kit, at: V3, h: V3) -> bool {
    t.b.parts.iter().all(|p| {
        if (p.pos - at).len() > 9.0 || matches!(p.style, Style::Bulkhead | Style::Deck | Style::Beam | Style::Frame | Style::Skin) && p.name != "Barrier" { return true; }
        let (a, b) = part_box(p);
        a.x >= at.x + h.x || b.x <= at.x - h.x || a.y >= at.y + h.y || b.y <= at.y - h.y || a.z >= at.z + h.z || b.z <= at.z - h.z
    })
}
pub(super) fn fit(t: &mut Kit, k: &Ink) {
    let runs: Vec<Cell> = t.spaces.iter().filter(|s| s.kind == b'.').flat_map(|s| s.cells.clone()).filter(|c| c.lane == 2).collect();
    let is = |t: &Kit, c: Cell, z: i32| t.at(c.deck as i32, 2, c.seg as i32 + z) == b'.';
    for c in runs {
        t.enter(c.seg);
        let (lo, hi) = t.space(c);
        let y = lo.y;
        // pipes under the beams, on the side away from the lamps' chain
        let s = if c.deck % 2 == 0 { 1.0f32 } else { -1.0 };
        if let Some(&m) = c.deck.checked_sub(1).and_then(|d| t.beams.get(&(d, c.seg + 1, 1 * s as i32))) {
            let h = v(0.42, 0.11, SEG * 0.5 - 0.02);
            let at = v(s * 0.72, hi.y - 0.115, t.z(c.seg) + SEG * 0.5);
            if !free(t, at, h) { continue; }
            let q = t.b.bx("Overhead pipes", Style::Battery, Bay::Workshop, Mat::Copper, k.patina, at, h);
            t.b.join(q, m, v(s * 0.72, hi.y - 0.4, t.z(c.seg + 1) - 0.3));
        }
        // a net of stores on the wall behind each door
        let f = c.seg + c.deck;
        if let Some(&w) = t.walls.get(&(c.deck, if s > 0.0 { 1 } else { 2 }, c.seg, true)) { if f % 2 == 0 && !t.ways.iter().any(|x| x.low && (x.from == c || x.to == c)) {
            let at = v(-s * (1.3 - 0.05 - 0.17), y + 1.0, t.z(c.seg) + 5.0);
            if free(t, at, v(0.16, 0.55, 0.66)) {
            let q = t.b.bx("Stores net", Style::Crate, Bay::Vault, Mat::Wood, k.cloth, at, v(0.13, 0.5, 0.62));
            // a winter's food: worth clearly more than the wall it hangs on
            t.b.parts[q].value = 3.2;
            t.b.join(q, w, v(-s * 1.0, y + 0.45, t.z(c.seg) + 5.0));
            }
        } }
        if !is(t, c, -1) || f % 2 != 0 { continue; }
        ring(t, k, c, s, y);
    }
}
/// A ring across the passage at the fore end of a cell, and its door, swung back against the wall.
fn ring(t: &mut Kit, k: &Ink, c: Cell, s: f32, y: f32) {
    let (z, w) = (t.z(c.seg), 1.23f32);
    let Some(&f) = t.tiles.get(&(c.deck, c.seg, 2)) else { return };
    let (a, b, m) = HOLE;
    // a little further along where something hangs in the way
    let Some(zc) = [0.19f32, 0.55, 0.95, 1.4].iter().map(|d| z + d).find(|&q| free(t, v(0.0, y + 1.2, q), v(w, 1.1, 0.08)) && !t.ways.iter().any(|x| (x.at - v(x.at.x, y + 1.15, q)).len() < 0.75 && x.at.x.abs() < 1.5)) else { return };
    let bx = |x0: f32, x1: f32, y0: f32, y1: f32| Prim::new(Form::Box, v((x1 - x0) * 0.5, (y1 - y0) * 0.5, 0.07)).at(v((x0 + x1) * 0.5, (y0 + y1) * 0.5 - TALL * 0.5, 0.0), QI);
    let mut p = vec![bx(-w, -a, 0.0, TALL), bx(a, w, 0.0, TALL), bx(-a, a, 0.0, m - b), bx(-a, a, m + b, TALL)];
    // the corners in two steps each, so that a tool or a line meets something close to round
    for x in [-1.0f32, 1.0] { for u in [-1.0f32, 1.0] { for (i, j) in [(0.30f32, 0.12f32), (0.12, 0.34)] {
        let (x0, x1) = (a - i, a);
        let (y0, y1) = (b - j, b);
        let (l, r) = if x > 0.0 { (x0, x1) } else { (-x1, -x0) };
        let (d, e) = if u > 0.0 { (m + y0, m + y1) } else { (m - y1, m - y0) };
        p.push(bx(l, r, d, e));
    } } }
    let q = t.b.part("Ring bulkhead", Style::Bulkhead, Bay::Press, Mat::Paint, k.ivory, p, v(0.0, y + TALL * 0.5 + 0.004, zc), QI);
    for x in [-1.0f32, 1.0] { t.b.join_as(q, f, v(x * 0.95, y + 0.05, zc + 0.35), Kind::Weld, Line::None); }
    // the door hangs on the side without pipes
    let x = -s * (w - 0.05);
    if !free(t, v(x, y + m, zc + 0.17 + a + 0.08), v(0.07, b + 0.05, a + 0.08)) { return; }
    let d = t.b.part("Round door", Style::Door, Bay::Workshop, Mat::Paint, k.ochre, vec![Prim::new(Form::Box, v(0.05, b * 0.72, a + 0.08)), Prim::new(Form::Box, v(0.05, b + 0.05, a * 0.62))], v(x, y + m, zc + 0.17 + a + 0.08), QI);
    t.b.join_as(d, q, v(x + s * 0.2, y + m + 0.5, zc + 0.12), Kind::Bracket, Line::None);
}
