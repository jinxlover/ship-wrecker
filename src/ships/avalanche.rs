//! Slow Avalanche, an ore carrier: a blunt rock hold, a conveyor climbing over open cribs of ore, and one long thrower of coil hoops.
//! The rock moves aft all the way: hold, jaw, drag plate, kicker bar, mill, loader wheel, thrower.
use super::*;
use crate::{machines::{Machine, Run, BEAT}, sim::Game};

/// The conveyor climbs 18 degrees from the jaw house to the mill.
const RISE: f32 = 0.314;
const FOOT: V3 = v(0.0, 1.5, -6.4);
/// A point beside the conveyor: across, square to the slope, along the slope from its foot.
fn on(x: f32, h: f32, l: f32) -> V3 { let (s, c) = RISE.sin_cos(); FOOT + v(x, h * c + l * s, l * c - h * s) }
fn slope() -> Q { let (s, c) = RISE.sin_cos(); Q::axes(X, v(0.0, c, -s), v(0.0, s, c)) }
/// Flat pieces filling a wall `hw` by `hh` around one opening (left, right, bottom, top). Lies in x and y, thin in z.
fn holed(hw: f32, hh: f32, th: f32, o: (f32, f32, f32, f32)) -> Vec<Prim> {
    [(-hw, hw, -hh, o.2), (-hw, hw, o.3, hh), (-hw, o.0, o.2, o.3), (o.1, hw, o.2, o.3)].iter().filter(|r| r.1 - r.0 > 0.05 && r.3 - r.2 > 0.05)
        .map(|r| Prim::new(Form::Box, v((r.1 - r.0) * 0.5, (r.3 - r.2) * 0.5, th)).at(v((r.0 + r.1) * 0.5, (r.2 + r.3) * 0.5, 0.0), QI)).collect()
}
fn slab(c: V3, h: V3) -> Prim { Prim::new(Form::Box, h).at(c, QI) }
/// Straight pieces round a many-sided hoop in x and y.
fn hoop(n: usize, r: f32, wide: f32, deep: f32) -> Vec<Prim> {
    (0..n).map(|i| {
        let a = (i as f32 + 0.5) / n as f32 * std::f32::consts::TAU;
        let d = v(a.sin(), a.cos(), 0.0);
        Prim::new(Form::Box, v((r + wide) * (std::f32::consts::PI / n as f32).tan() - 0.01, wide, deep)).at(d * r, Q::axes(v(d.y, -d.x, 0.0), d, Z))
    }).collect()
}

pub fn build(mut b: Builder) -> Ship {
    let (lead, dark, chalk, bare, worn, ore, rock, yellow, green, cream, copper, black, red) = (c(0x66392c), c(0x46281f), c(0xcfc8b4), c(0x74777a), c(0x9a9b98), c(0x8a6426), c(0x4c4844), c(0xb8892c), c(0x3e5446), c(0xb9ad8c), c(0x9a5f3a), c(0x1f2023), c(0xa8281c));
    let named = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });
    let cy = 0.4f32;

    let hold = b.room("rock hold", v(-4.2, -3.9, -21.2), v(4.2, 4.7, -11.8), 0.0);
    let jaws = b.room("jaw house", v(-2.3, -2.3, -11.5), v(2.3, 3.1, -6.45), 0.0);
    let pumps = b.room("pump room", v(-2.6, -2.3, 6.5), v(2.6, 4.1, 9.1), 0.0);
    let bay = b.room("breech bay", v(-2.6, -2.3, 9.3), v(2.6, 4.1, 12.4), 0.0);
    let mill = b.room("mill house", v(-1.8, 4.3, 6.5), v(1.8, 7.7, 10.5), 0.0);
    let cab = b.room("crew cab", v(-0.4, 3.45, -10.8), v(2.2, 7.4, -8.2), 0.0);

    // ---- keel and saddles ----
    let mut keel = vec![];
    for (z0, z1) in [(-13.2f32, -6.5f32), (-6.4, -2.05), (-1.95, 1.75), (1.85, 6.4), (6.5, 13.3)] {
        keel.push(b.bx("Keel box", Style::Beam, Bay::Press, Mat::Paint, dark, v(0.0, -3.1, (z0 + z1) * 0.5), v(0.36, 0.3, (z1 - z0) * 0.5)));
        let n = keel.len();
        if n > 1 { b.join(keel[n - 2], keel[n - 1], v(1.0, -3.0, z0 - 0.05)); }
    }
    // the yard clamps the bow, the middle and the stern, so cutting a keel butt never sends half the ship adrift
    for k in [0, 2, 4] { b.parts[keel[k]].anchor = true; }
    let mut sad = vec![];
    for (z, w, k) in [(-10.6f32, 1.7f32, 0usize), (-7.4, 1.7, 0), (-5.35, 2.2, 1), (5.15, 2.2, 3), (7.4, 1.9, 4), (11.6, 1.9, 4)] {
        let s = b.bx("Saddle", Style::Pylon, Bay::Press, Mat::Paint, dark, v(0.0, -2.6, z), v(w, 0.185, 0.24));
        b.join(s, keel[k], v(1.1, -3.0, z));
        sad.push(s);
    }

    // ---- rock hold: a closed funnel with its point aft ----
    let o8 = round(8);
    let st = [Station(-21.3, 3.7, 3.7, cy), Station(-18.7, 4.4, 4.4, cy), Station(-15.4, 4.4, 4.4, cy), Station(-11.88, 2.3, 2.3, cy)];
    let lid = b.bulkhead("Bow lid", st[0], &o8, 0.0, 0.2, lead, Some((0.0, 1.3, cy - 1.3, cy + 1.3)));
    b.label(lid, "WEAR LIMIT 20 MM");
    let (f1, f2, f3) = (b.ring(st[1], &o8, 0.15, bare), b.ring(st[2], &o8, 0.15, bare), b.ring(st[3], &o8, 0.15, bare));
    let hs = b.loft(&st, &o8, &[lid, f1, f2, f3], &[hold, hold, hold], |s, i| match (s, i) {
        (1, 1) | (1, 5) => named("Rock hold plate", chalk, "SLOW AVALANCHE"),
        (0, _) => skin("Rock hold nose", lead),
        (2, 7) => named("Funnel plate", lead, "TURN AND REFIT"),
        (2, _) => skin("Funnel plate", lead),
        _ => skin("Rock hold plate", lead),
    });
    let s = b.bx("Rock hold saddle", Style::Pylon, Bay::Press, Mat::Paint, dark, v(0.0, -2.7, -12.7), v(0.8, 0.09, 0.3));
    b.join(s, keel[0], v(1.0, -2.95, -12.7));
    b.join(s, hs[2][3].unwrap(), v(1.4, -2.55, -12.7));

    // ---- jaw house ----
    let ob = chamfered(0.75, 0.75);
    let jst = [Station(-11.6, 2.4, 2.8, cy), Station(-6.4, 2.4, 2.8, cy)];
    let jf = b.bulkhead("Throat wall", jst[0], &ob, 0.0, 0.18, bare, Some((0.0, 0.8, cy - 0.8, cy + 0.8)));
    let ja = b.bulkhead("Gallery wall", jst[1], &ob, 0.0, 0.18, bare, Some((0.0, 1.42, 0.02, 3.0)));
    for x in [-1.0f32, 1.0] { b.join(f3, jf, v(x * 3.2, cy, -11.72)); }
    b.join(f3, jf, v(0.0, cy + 3.2, -11.72));
    let js = b.loft(&jst, &ob, &[jf, ja], &[jaws], |_, i| match i { 5 => None, 1 => named("Jaw house side", lead, "PLATE 14"), 3 => skin("Jaw house floor", bare), 7 => skin("Jaw house roof", bare), _ => skin("Jaw house plate", lead) });
    let side = b.part("Side door wall", Style::Bulkhead, Bay::Press, Mat::Paint, lead, holed(2.5, 2.05, 0.07, (-1.2, 0.3, -1.1, 1.1)), v(-2.33, cy, -9.0), Q::axes(Z, Y, -X));
    b.parts[side].rooms = [jaws, NOROOM];
    for (f, z) in [(jf, -11.4f32), (ja, -6.6)] { b.join_as(side, f, v(-3.0, cy + 1.6, z), Kind::Weld, Line::None); }
    for s in [0, 1] { let z = [-10.6, -7.4][s]; b.join(sad[s], js[0][3].unwrap(), v(2.6, -2.6, z)); }
    // four struts carry the hold back to the house
    for (x, y, i) in [(1.0f32, 1.0f32, 0usize), (1.0, -1.0, 2), (-1.0, -1.0, 4), (-1.0, 1.0, 6)] {
        let r = |k: f32, z: f32| v(x * k * 0.707, cy + y * k * 0.707, z);
        let p = b.beam("Bow strut", Style::Beam, Bay::Press, Mat::Paint, dark, r(4.68, -16.4), r(3.24, -11.62), 0.13, 0.13);
        b.join(p, hs[1][i].unwrap(), r(5.0, -16.2));
        b.join(p, jf, r(3.8, -11.4));
    }

    // ---- crew cab on the jaw house roof ----
    let (cx, cz, cw) = (0.9f32, -9.5f32, 1.4f32);
    let base = b.bx("Cab floor", Style::Deck, Bay::Press, Mat::Steel, bare, v(cx, 3.31, cz), v(cw, 0.06, cw));
    b.join(base, js[0][7].unwrap(), v(cx - 2.0, 3.4, cz));
    b.join(base, js[0][7].unwrap(), v(0.9, 3.3, cz + 2.0));
    let wall = |b: &mut Builder, name, tint, at: V3, q: Q, o| { let w = b.part(name, Style::Bulkhead, Bay::Press, Mat::Paint, tint, holed(cw - 0.075, 2.05, 0.06, o), at, q); b.parts[w].rooms = [cab, NOROOM]; w };
    let my = 5.44f32;
    let fore = wall(&mut b, "Cab face", lead, v(cx, my, cz - cw + 0.06), QI, (-0.95, 0.95, 0.45, 1.6));
    let aft = wall(&mut b, "Cab rear", lead, v(cx, my, cz + cw - 0.06), QI, (-0.7, 0.7, -1.9, 0.0));
    let port = b.part("Cab side", Style::Bulkhead, Bay::Press, Mat::Paint, lead, vec![slab(ZERO, v(0.06, 2.05, cw))], v(cx - cw + 0.0, my, cz), QI);
    let star = b.part("Cab side", Style::Bulkhead, Bay::Press, Mat::Paint, lead, vec![slab(ZERO, v(0.06, 2.05, cw))], v(cx + cw, my, cz), QI);
    b.label(star, "SE 0417");
    for (w, x) in [(port, -1.0f32), (star, 1.0)] {
        b.join_as(w, base, v(cx + x * 2.2, 3.4, cz), Kind::Weld, Line::None);
        for (f, z) in [(fore, -1.0f32), (aft, 1.0)] { b.join_as(w, f, v(cx + x * 2.0, my + 1.4, cz + z * 1.9), Kind::Weld, Line::None); }
    }
    let roof = b.bx("Cab roof", Style::Skin, Bay::Press, Mat::Paint, lead, v(cx, 7.57, cz), v(cw + 0.12, 0.07, cw + 0.12));
    b.join_as(roof, port, v(cx - 2.2, 7.4, cz), Kind::Weld, Line::None);
    b.join_as(roof, star, v(cx + 2.2, 7.4, cz), Kind::Weld, Line::None);
    let mid = b.part("Cab upper floor", Style::Deck, Bay::Press, Mat::Steel, bare, holed(cw - 0.08, cw - 0.14, 0.05, (-1.25, 0.15, -0.1, 1.2)), v(cx, 5.42, cz), Q::axes(X, Z, -Y));
    b.join(mid, star, v(cx + 0.8, 5.9, cz));
    b.join(mid, fore, v(cx - 0.8, 5.9, cz - 0.9));
    let win = b.part("Lookout window", Style::Glass, Bay::Vault, Mat::Glass, c(0xbfd9e6), vec![slab(ZERO, v(1.02, 0.05, 0.64))], v(cx, my + 1.02, cz - cw - 0.05), Q::axes(X, -Z, Y));
    b.parts[win].rooms = [cab, NOROOM];
    for x in [-1.0f32, 1.0] { b.join_as(win, fore, v(cx + x * 1.2, my + 1.02, cz - cw - 0.8), Kind::Latch, Line::None); }
    let k = b.bx("Crew bunk", Style::Bunk, Bay::Workshop, Mat::Dark, green, v(cx + 0.9, 3.72, cz - 0.3), v(0.4, 0.34, 0.95));
    b.join(k, base, v(cx + 0.2, 3.6, cz));
    let k = b.bx("Crew bunk", Style::Bunk, Bay::Workshop, Mat::Dark, green, v(cx + 0.9, 4.72, cz - 0.3), v(0.4, 0.28, 0.95));
    b.join(k, star, v(cx + 0.7, 5.3, cz - 0.3));
    let k = b.bx("Crew locker", Style::Locker, Bay::Vault, Mat::Dark, cream, v(cx - 0.95, 4.12, cz - 0.95), v(0.32, 0.74, 0.3));
    b.join(k, base, v(cx - 0.2, 3.7, cz - 0.6));
    let k = b.bx("Cab desk", Style::Console, Bay::Vault, Mat::Dark, cream, v(cx, 5.88, cz - 0.96), v(0.9, 0.4, 0.3));
    b.join(k, mid, v(cx, 5.7, cz - 0.2));
    let k = b.bx("Desk seat", Style::Seat, Bay::Workshop, Mat::Dark, green, v(cx + 0.72, 5.88, cz - 0.1), v(0.3, 0.4, 0.3));
    b.join(k, mid, v(cx + 0.72, 5.6, cz + 0.7));

    // ---- conveyor gallery ----
    let q = slope();
    let ls = [0.3f32, 4.6, 8.6, 13.0];
    let ribs: Vec<usize> = ls.iter().map(|&l| b.part("Gallery rib", Style::Frame, Bay::Press, Mat::Paint, lead,
        vec![slab(v(-1.42, 0.0, 0.0), v(0.11, 1.36, 0.12)), slab(v(1.42, 0.0, 0.0), v(0.11, 1.36, 0.12)), slab(v(0.0, 1.47, 0.0), v(1.53, 0.11, 0.12)), slab(v(0.0, -1.47, 0.0), v(1.53, 0.11, 0.12))], on(0.0, 0.0, l), q)).collect();
    b.join(ribs[0], ja, on(-2.2, 0.2, 0.0));
    b.join(ribs[0], ja, on(2.2, 0.2, 0.0));
    let mut trough = vec![];
    for i in 0..3 {
        let (l0, l1) = ([0.1f32, 4.62, 8.62][i], [4.58f32, 8.58, 13.2][i]);
        let (m, h) = ((l0 + l1) * 0.5, (l1 - l0) * 0.5);
        let mut row = vec![];
        for (name, tint, p, s, x, y) in [("Trough floor", worn, v(0.0, -1.31, 0.0), v(1.18, 0.05, h), 0.7f32, -2.0f32), ("Gallery roof", lead, v(0.0, 1.31, 0.0), v(1.3, 0.05, h), 0.6, 2.2), ("Trough side", bare, v(-1.25, -0.68, 0.0), v(0.05, 0.62, h), -2.2, -0.6), ("Trough side", bare, v(1.25, -0.68, 0.0), v(0.05, 0.62, h), 2.2, -0.6)] {
            let k = b.part(name, Style::Deck, Bay::Press, Mat::Steel, tint, vec![Prim::new(Form::Box, s)], on(p.x, p.y, m), q);
            if name == "Gallery roof" { b.parts[k].style = Style::Skin; b.parts[k].mat = Mat::Paint; if i == 1 { b.label(k, "SKARNHOLT"); } }
            b.join_as(k, ribs[i], on(x, y, ls[i] + 0.3), Kind::Weld, Line::None);
            b.join_as(k, ribs[i + 1], on(x, y, ls[i + 1] - 0.3), Kind::Weld, Line::None);
            row.push(k);
        }
        trough.push(row);
    }
    // legs stand in the gaps between the cribs
    let mut feet = vec![sad[2]];
    let mut legs = vec![];
    for (i, z) in [(1usize, -2.0f32), (2, 1.8)] {
        let foot = b.bx("Gallery foot", Style::Pylon, Bay::Press, Mat::Paint, dark, v(0.0, -2.6, z), v(2.2, 0.185, 0.46));
        b.join(foot, keel[i], v(1.1, -3.0, z - 0.25));
        b.join(foot, keel[i + 1], v(-1.1, -3.0, z + 0.25));
        feet.push(foot);
        for x in [-1.42f32, 1.42] {
            let t = on(x, -1.6, ls[i]);
            let l = b.beam("Gallery leg", Style::Beam, Bay::Press, Mat::Paint, lead, v(x, -2.4, z), v(x, t.y, z), 0.12, 0.12);
            b.join(l, foot, v(x * 1.6, -2.2, z));
            b.join(l, ribs[i], v(x * 1.6, t.y, z));
            if x < 0.0 { legs.push(l); }
        }
    }

    feet.push(sad[3]);

    // ---- three open cribs of set ore ----
    for (i, zc) in [-3.9f32, -0.1, 3.7].into_iter().enumerate() {
        let hz = 1.6f32;
        let fl = b.bx("Crib floor", Style::Deck, Bay::Press, Mat::Steel, bare, v(0.0, -2.35, zc), v(2.25, 0.05, hz));
        for (s, z) in [(feet[i], zc - hz + 0.15), (feet[i + 1], zc + hz - 0.15)] { b.join(fl, s, v(2.6, -2.5, z)); }
        let ends = [-1.0f32, 1.0].map(|s| {
            let e = b.part("Crib end", Style::Frame, Bay::Press, Mat::Paint, lead, vec![slab(v(-2.16, 0.0, 0.0), v(0.1, 1.2, 0.09)), slab(v(2.16, 0.0, 0.0), v(0.1, 1.2, 0.09)), slab(v(0.0, 1.1, 0.0), v(2.05, 0.1, 0.09)), slab(v(0.0, 0.0, 0.0), v(2.05, 0.1, 0.05)), slab(v(0.0, -0.05, 0.0), v(0.1, 1.05, 0.09))], v(0.0, -1.09, zc + s * (hz - 0.09)), QI);
            for x in [-1.0f32, 1.0] { b.join(e, fl, v(x * 1.2, -1.9, zc + s * 2.0)); }
            e
        });
        let mut rail = 0;
        for x in [-1.0f32, 1.0] {
            let mut p = vec![slab(v(0.0, 1.08, 0.0), v(0.07, 0.12, hz - 0.2)), slab(v(0.0, -0.98, 0.0), v(0.07, 0.12, hz - 0.2))];
            for z in [-1.0f32, -0.33, 0.33, 1.0] { p.push(slab(v(0.0, 0.05, z), v(0.06, 0.9, 0.07))); }
            let r = b.part("Crib side", Style::Frame, Bay::Press, Mat::Paint, lead, p, v(x * 2.17, -1.17, zc), QI);
            rail = r;
            for (e, s) in [(ends[0], -1.0f32), (ends[1], 1.0)] { b.join(r, e, v(x * 2.8, -0.3, zc + s * (hz - 0.2))); }
            let k = b.bx("Set ore", Style::Crate, Bay::Vault, Mat::Rust, ore, v(x * 1.02, -1.26, zc), v(0.97, 1.0, 1.34));
            b.join_as(k, r, v(x * 2.4, 0.4, zc - 0.65), Kind::Latch, Line::None);
            b.join_as(k, r, v(x * 2.4, 0.4, zc + 0.65), Kind::Latch, Line::None);
        }
        // the chute turns what the kicker knocks off down into the crib
        let top = on(0.0, 0.0, 2.6 + 4.0 * i as f32).y;
        let (y0, y1) = (0.05f32, top + 1.05);
        let (h, m) = ((y1 - y0) * 0.5, (y1 + y0) * 0.5);
        let low = (top - 1.75 - y0) * 0.5;
        let mut p = vec![slab(v(0.42, 0.0, 0.0), v(0.05, h, 0.8)), slab(v(0.0, 0.0, -0.75), v(0.37, h, 0.05)), slab(v(0.0, 0.0, 0.75), v(0.37, h, 0.05)), slab(v(0.0, h - 0.05, 0.0), v(0.37, 0.05, 0.7))];
        if low > 0.1 { p.push(slab(v(-0.32, y0 + low - m, 0.0), v(0.05, low, 0.7))); }
        let ch = b.part("Ore chute", Style::Pylon, Bay::Press, Mat::Steel, bare, p, v(1.86, m, zc), QI);
        b.label(ch, ["BIN 1", "BIN 2", "BIN 3"][i]);
        for z in [-1.0f32, 1.0] { b.join(ch, trough[i][3], v(2.0, top - 0.2 + z * 0.24, zc + z * 1.2)); }
        b.join(ch, rail, v(2.6, 0.3, zc));
    }

    // ---- stern house: pump room, wheel, breech bay ----
    let sst = [Station(6.4, 2.7, 3.3, 0.9), Station(9.2, 2.7, 3.3, 0.9), Station(12.5, 2.7, 3.3, 0.9)];
    let od = chamfered(0.8, 0.8);
    let s0 = b.bulkhead("Stern house front", sst[0], &od, 0.0, 0.18, lead, None);
    let s1 = b.bulkhead("Wheel wall", sst[1], &od, 0.15, 0.14, bare, Some((0.0, 0.72, cy - 0.72, cy + 0.72)));
    let s2 = b.bulkhead("Stern wall", sst[2], &od, 0.0, 0.18, lead, Some((0.0, 0.85, 2.0, 3.7)));
    b.label(s2, "SE 0417");
    let hatch = b.part("Mill floor", Style::Deck, Bay::Press, Mat::Steel, bare, holed(2.1, 1.33, 0.05, (-1.6, -0.1, -1.0, 0.45)), v(0.0, 4.13, 7.8), Q::axes(X, Z, -Y));
    let ss = b.loft(&sst, &od, &[s0, s1, s2], &[pumps, bay], |s, i| match (s, i) { (0, 5) | (0, 7) => None, (1, 1) | (1, 5) => named("Stern house side", chalk, "SKARNHOLT EXTRACTION"), (_, 3) => skin("Stern house floor", bare), (_, 7) => skin("Stern house roof", bare), (_, 1) | (_, 5) => skin("Stern house side", lead), _ => skin("Stern house plate", lead) });
    for x in [-1.0f32, 1.0] { b.join_as(hatch, s0, v(x * 1.2, 5.0, 6.6), Kind::Weld, Line::None); b.join_as(hatch, s1, v(x * 1.2, 3.4, 8.8), Kind::Weld, Line::None); }
    let pd = b.part("Pump room wall", Style::Bulkhead, Bay::Press, Mat::Paint, lead, holed(1.3, 2.6, 0.07, (-0.75, 0.75, -2.2, 0.0)), v(-2.63, 0.9, 7.8), Q::axes(Z, Y, -X));
    b.parts[pd].rooms = [pumps, NOROOM];
    b.label(pd, "PUMPS");
    for (f, z) in [(s0, 6.5f32), (s1, 9.0)] { b.join_as(pd, f, v(-3.2, 2.6, z), Kind::Weld, Line::None); }
    for (s, k, z) in [(sad[4], 0usize, 7.4f32), (sad[5], 1, 11.6)] { b.join(s, ss[k][3].unwrap(), v(2.6, -2.6, z)); }

    // ---- mill house on its roof ----
    let om: Outline = vec![(0.7, 1.0), (1.0, 0.5), (1.0, -1.0), (-1.0, -1.0), (-1.0, 0.5), (-0.7, 1.0)];
    let mst = [Station(6.4, 1.9, 1.8, 6.03), Station(10.6, 1.9, 1.8, 6.03)];
    let m0 = b.bulkhead("Mill house front", mst[0], &om, 0.0, 0.18, lead, Some((0.0, 1.42, 4.24, 7.3)));
    let m1 = b.bulkhead("Mill house back", mst[1], &om, 0.0, 0.18, lead, None);
    b.label(m1, "TURN AND REFIT");
    let ms = b.loft(&mst, &om, &[m0, m1], &[mill], |_, i| match i { 2 => None, 5 => skin("Mill house roof", dark), 1 | 3 => skin("Mill house side", bare), _ => skin("Mill house plate", lead) });
    for x in [-1.0f32, 1.0] {
        b.join(ribs[3], m0, on(x * 2.2, 0.4, 13.2));
        b.join(m0, s0, v(x * 1.65, 4.2, 5.8));
        b.join(m1, ss[1][7].unwrap(), v(x * 1.2, 4.3, 11.0));
    }
    let _ = &ms;
    let mp = v(0.0, 6.0, 9.2);
    let mut p = vec![Prim::new(Form::Cone(1.05, 1.05), v(1.05, 1.05, 1.1)).at(ZERO, Q::frame(X, Y))];
    p.push(slab(v(0.0, -1.35, 0.0), v(1.0, 0.42, 0.75)));
    let md = b.part("Mill drum", Style::Engine, Bay::Workshop, Mat::Steel, bare, p, mp, QI);
    b.join(md, m1, v(1.6, 5.2, 10.3));
    b.join(md, m1, v(-1.6, 5.2, 10.3));
    // empty bed where the power plant was
    let bed = b.bx("Empty plant bed", Style::Cradle, Bay::Press, Mat::Paint, dark, v(0.0, 4.36, 11.6), v(1.4, 0.12, 0.7));
    b.join(bed, ss[1][7].unwrap(), v(2.0, 4.4, 11.6));
    b.join(bed, ss[1][7].unwrap(), v(-2.0, 4.4, 11.6));
    for x in [-0.8f32, 0.8] {
        let p = b.rod("Capped pipe", Style::Pipe, Bay::Workshop, Mat::Steel, bare, v(x, 4.5, 11.6), v(x, 5.3, 11.6), 0.2, 0.2);
        b.join_as(p, bed, v(x, 4.9, 12.4), Kind::Collar, Line::None);
    }

    // ---- breech and thrower: four rails through three coil hoops ----
    let br = b.part("Breech", Style::Bell, Bay::Workshop, Mat::Steel, worn, vec![Prim::new(Form::Cone(0.95, 0.5), v(0.95, 0.95, 0.45)).at(v(0.0, 0.0, -0.4), QI), Prim::new(Form::Cone(0.5, 0.5), v(0.5, 0.5, 0.42)).at(v(0.0, 0.0, 0.45), QI)], v(0.0, cy, 11.5), QI);
    b.parts[br].style = Style::Engine;
    b.join(br, s2, v(1.2, cy, 12.2));
    b.join(br, s2, v(-1.2, cy, 12.2));
    let bore = b.rod("Bore tube", Style::Engine, Bay::Workshop, Mat::Steel, worn, v(0.0, cy, 12.62), v(0.0, cy, 13.5), 0.52, 0.52);
    b.join(bore, s2, v(0.9, cy, 12.8));
    b.join(bore, s2, v(-0.9, cy, 12.8));
    let mut rails = vec![];
    for (x, y) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)] {
        let r = b.bx("Thrower rail", Style::Truss, Bay::Press, Mat::Steel, worn, v(x * 0.8, cy + y * 0.8, 16.6), v(0.1, 0.1, 3.98));
        b.join(r, s2, v(x * 1.4, cy + y * 1.2, 12.8));
        rails.push(r);
    }
    let square = |r: f32, w: f32, d: f32| vec![slab(v(r, 0.0, 0.0), v(w, r + w, d)), slab(v(-r, 0.0, 0.0), v(w, r + w, d)), slab(v(0.0, r, 0.0), v(r - w, w, d)), slab(v(0.0, -r, 0.0), v(r - w, w, d))];
    let col = b.part("Thrust collar", Style::Frame, Bay::Press, Mat::Paint, lead, square(1.05, 0.14, 0.18), v(0.0, cy, 13.7), QI);
    let end = b.part("Muzzle frame", Style::Frame, Bay::Press, Mat::Paint, chalk, square(1.05, 0.14, 0.14), v(0.0, cy, 20.4), QI);
    for (i, r) in rails.iter().enumerate() {
        let (x, y) = [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)][i];
        b.join(*r, end, v(x * 0.3, cy + y * 0.2, 20.4));
        if i % 2 == 0 { b.join(*r, col, v(x * 0.3, cy + y * 0.2, 13.7)); }
        let p = b.beam("Thrower strut", Style::Beam, Bay::Press, Mat::Paint, dark, v(x * 2.0, 0.9 + y * 2.3, 12.62), v(x * 1.26, cy + y * 1.0, 13.7), 0.09, 0.09);
        b.join(p, s2, v(x * 2.6, 0.9 + y * 2.4, 12.8));
        b.join(p, col, v(x * 2.0, cy + y * 0.9, 13.9));
    }
    let post = b.bx("Thrust post", Style::Pylon, Bay::Press, Mat::Paint, dark, v(0.0, -1.79, 12.85), v(0.3, 0.98, 0.22));
    b.join(post, keel[4], v(0.9, -2.6, 12.85));
    b.join(post, s2, v(0.9, -1.4, 12.8));
    let mut coils = vec![];
    for z in [15.9f32, 17.7, 19.5] {
        let k = b.part("Thrower hoop", Style::Coil, Bay::Workshop, Mat::Copper, copper, hoop(8, 1.42, 0.24, 0.3), v(0.0, cy, z), QI);
        b.role(k, Role::Coil);
        b.join(k, rails[0], v(0.4, cy + 0.4, z - 0.5));
        b.join(k, rails[2], v(-0.4, cy - 0.4, z - 0.5));
        coils.push(k);
    }

    // ---- power ----
    let bk = b.bx("Breaker", Style::Breaker, Bay::Workshop, Mat::Paint, yellow, v(1.55, cy + 0.2, 9.48), v(0.36, 0.52, 0.19));
    b.role(bk, Role::Breaker);
    b.join(bk, s1, v(0.9, cy + 0.2, 9.5));
    for y in [-0.36f32, 1.57] {
        let i = b.bx("Battery bank", Style::Battery, Bay::Workshop, Mat::Dark, green, v(1.6, y, 9.7), v(0.5, 0.42, 0.4));
        b.role(i, Role::Source);
        b.join(i, s1, v(0.8, y, 9.4));
        b.join_as(i, bk, v(1.55, y, 10.6), Kind::Plug, Line::Power);
    }
    let w1 = b.run("Power run", Role::Wire, &[v(1.8, 0.6, 9.74), v(2.2, 1.0, 10.4), v(1.6, 1.7, 11.0), v(1.6, 1.7, 12.9)], 0.08, black);
    b.join_as(w1, bk, v(2.3, 0.4, 10.2), Kind::Plug, Line::Power);
    b.join(w1, s2, v(1.2, 2.2, 12.2));
    let mut last = w1;
    for (i, k) in coils.iter().enumerate() {
        let z = [15.9f32, 17.7, 19.5][i];
        let z0 = if i == 0 { 13.0 } else { z - 1.65 };
        let w = b.run("Power run", Role::Wire, &[v(1.6 - 0.25 * (i > 0) as u8 as f32, 1.7 + 0.05 * (i > 0) as u8 as f32, z0), v(1.35, 1.75, z - 0.35)], 0.08, black);
        if i == 0 { b.join_as(w, last, v(1.9, 2.2, 12.95), Kind::Plug, Line::Power); } else { b.join_as(w, coils[i - 1], v(1.9, 2.2, z0 - 0.1), Kind::Plug, Line::Power); }
        b.join_as(w, *k, v(1.9, 2.2, z - 0.5), Kind::Plug, Line::Power);
        last = w;
    }

    // ---- the line's own steel ----
    let hub = v(0.0, cy, -18.7);
    let boss = b.rod("Sweep hub", Style::Winch, Bay::Workshop, Mat::Steel, bare, hub - Z * 0.35, hub + Z * 0.42, 0.42, 0.42);
    for a in [0.5f32, 2.594, 4.688] {
        let d = v(a.sin(), a.cos(), 0.0);
        let l = b.beam("Spider leg", Style::Beam, Bay::Press, Mat::Steel, bare, hub + d * 0.44, hub + d * 4.0, 0.1, 0.13);
        b.join(l, boss, hub + d * 0.7 - Z * 0.8);
        b.join(l, f1, hub + d * 3.7 - Z * 0.8);
    }
    for (p, r) in [(v(1.35, -1.1, -13.4), v(0.75, 0.6, 0.7)), (v(-2.45, 0.3, -13.7), v(0.6, 0.72, 0.62)), (v(-0.2, 3.1, -13.6), v(0.55, 0.42, 0.6))] {
        let k = b.ball("Raw rock", Style::Ember, Bay::Press, Mat::Rust, rock, p, r);
        b.parts[k].style = Style::Crate;
        let f = if p.y > 1.0 { 7 } else if p.x > 0.0 { 2 } else { 5 };
        b.join_as(k, hs[2][f].unwrap(), p + v(0.0, 0.0, -1.6), Kind::Weld, Line::None);
    }
    let fixed = b.part("Fixed jaw", Style::Pylon, Bay::Workshop, Mat::Steel, worn, vec![slab(ZERO, v(1.1, 0.16, 1.25))], v(0.0, -1.0, -10.0), Q::axis(X, -0.25));
    let bed = b.bx("Jaw bed", Style::Pylon, Bay::Press, Mat::Steel, bare, v(0.0, -1.85, -10.0), v(0.9, 0.4, 0.8));
    b.join(bed, js[0][3].unwrap(), v(1.6, -2.0, -10.0));
    b.join(bed, js[0][3].unwrap(), v(-1.6, -2.0, -10.0));
    b.join(fixed, bed, v(1.5, -1.3, -10.0));
    b.join(fixed, bed, v(-1.5, -1.3, -10.0));

    // ---- the five machines, each drawn at its mark ----
    let sweep = b.part("Sweep arm", Style::Beam, Bay::Workshop, Mat::Paint, yellow, vec![slab(v(0.0, 1.75, 0.0), v(0.17, 2.1, 0.15)), slab(v(0.0, 3.84, 0.9), v(0.55, 0.08, 1.05)), slab(v(0.0, -0.95, 0.0), v(0.3, 0.6, 0.16))], v(0.0, cy, -18.08), Q::axis(Z, std::f32::consts::PI));
    b.join(sweep, boss, v(0.9, cy, -18.2));
    let piv = v(0.0, 2.35, -10.85);
    let mut bearings = vec![];
    for x in [-1.0f32, 1.0] {
        let k = b.bx("Jaw bearing", Style::Pylon, Bay::Press, Mat::Steel, bare, piv + v(x * 1.38, 0.13, 0.0), v(0.2, 0.52, 0.32));
        b.join(k, js[0][7].unwrap(), piv + v(x * 1.4, 0.5, 1.2));
        bearings.push(k);
    }
    let jaw = b.part("Swing jaw", Style::Beam, Bay::Workshop, Mat::Steel, worn, vec![Prim::new(Form::Cone(0.24, 0.24), v(0.24, 0.24, 1.17)).at(ZERO, Q::frame(X, Y)), slab(v(0.0, 0.0, 1.72), v(1.05, 0.15, 1.5)), slab(v(-0.6, 0.3, 1.5), v(0.09, 0.18, 1.2)), slab(v(0.6, 0.3, 1.5), v(0.09, 0.18, 1.2))], piv, Q::axis(X, 0.42));
    for (k, x) in bearings.iter().zip([-1.0f32, 1.0]) { b.join(jaw, *k, piv + v(x * 1.1, -0.2, 0.9)); }
    let motor = b.rod("Line motor", Style::Pump, Bay::Workshop, Mat::Paint, green, v(1.6, -1.82, -9.0), v(1.6, -1.82, -7.6), 0.42, 0.42);
    b.join(motor, js[0][3].unwrap(), v(0.9, -2.0, -8.3));
    let drag = b.part("Drag plate", Style::Beam, Bay::Workshop, Mat::Steel, worn, vec![slab(v(0.0, -0.7, 0.0), v(1.12, 0.46, 0.1)), slab(v(-0.85, -1.1, -0.65), v(0.1, 0.12, 0.55)), slab(v(0.85, -1.1, -0.65), v(0.1, 0.12, 0.55)), slab(v(0.0, -0.75, -0.55), v(0.1, 0.3, 0.45))], on(0.0, 0.0, 1.9), q);
    for x in [-1.0f32, 1.0] { b.join(drag, trough[0][0], on(x * 0.6, -0.7, 1.2)); }
    let mut krails = vec![];
    for (i, l) in [(1usize, 4.6f32), (2, 8.6)] {
        let r = b.bx("Kicker rail", Style::Beam, Bay::Press, Mat::Paint, yellow, on(-3.45, 0.22, l), v(1.9, 0.12, 0.13));
        b.parts[r].rot = q;
        b.join(r, ribs[i], on(-2.2, 0.7, l));
        let z = on(0.0, 0.0, l).z;
        let s = b.beam("Rail strut", Style::Beam, Bay::Press, Mat::Paint, dark, on(-4.9, 0.06, l), v(-1.56, on(0.0, 0.0, l).y - 3.2, z), 0.08, 0.08);
        b.join(s, r, on(-4.6, -0.6, l));
        b.join(s, legs[i - 1], v(-2.2, on(0.0, 0.0, l).y - 3.6, z));
        krails.push(r);
    }
    let mut p = vec![slab(ZERO, v(0.17, 0.2, 4.2))];
    for z in [-4.0f32, 0.0, 4.0] { p.push(slab(v(1.5, 0.0, z), v(1.4, 0.09, 0.1))); p.push(slab(v(2.98, -0.02, z), v(0.09, 0.4, 0.68))); }
    // two cheeks that ride along the ram and carry the bar with them
    for s in [-1.0f32, 1.0] { p.push(slab(v(0.0, 0.44, -1.6 + s * 0.24), v(0.15, 0.32, 0.05))); }
    let kick = b.part("Kicker bar", Style::Beam, Bay::Workshop, Mat::Paint, yellow, p, on(-4.9, 0.56, 6.6), q);
    for (r, l) in krails.iter().zip([4.6f32, 8.6]) { b.join(kick, *r, on(-5.8, 0.4, l)); }
    let ram = b.rod("Kicker ram", Style::Pump, Bay::Workshop, Mat::Steel, bare, on(-1.6, 1.1, 5.0), on(-5.2, 1.1, 5.0), 0.15, 0.15);
    b.join(ram, ribs[1], on(-2.1, 1.5, 4.6));
    let yoke = b.part("Wheel yoke", Style::Beam, Bay::Press, Mat::Paint, dark, vec![slab(ZERO, v(2.52, 0.17, 0.14)), Prim::new(Form::Cone(0.36, 0.36), v(0.36, 0.36, 0.16)).at(v(0.0, 0.0, 0.14), QI)], v(0.0, 1.7, 8.32), QI);
    b.join(yoke, ss[0][1].unwrap(), v(2.2, 2.4, 8.0));
    b.join(yoke, pd, v(-2.2, 2.4, 8.0));
    let wheel = b.bulkhead("Loader wheel", Station(8.8, 2.15, 2.15, 1.7), &round(12), 0.0, 0.3, yellow, Some((0.0, 0.7, 2.3, 3.7)));
    b.parts[wheel].bay = Bay::Workshop;
    b.join(wheel, yoke, v(0.36, 1.7, 8.62));
    let spout = b.bx("Sand spout", Style::Pylon, Bay::Press, Mat::Steel, bare, v(0.0, 3.6, 8.4), v(0.6, 0.46, 0.18));
    b.join(spout, hatch, v(0.9, 3.7, 8.2));

    // ---- pump room gear: a bottle for the line, one for the wheel, a pump, and a pipe to each. The bow has a bottle of its own,
    // off the pump, so that end can be made dead while the rest still runs ----
    let mut bots = vec![];
    for (k, (at, name, tag, on, hint)) in [(v(-2.75, -0.45, -10.75), "Bow bottle", "BOW", side, v(-2.3, 0.4, -10.4)), (v(0.9, -1.47, 6.95), "Line bottle", "LINE", s0, v(0.9, -0.5, 7.0)), (v(1.75, -1.47, 6.95), "Stern bottle", "STERN", s0, v(1.75, -0.5, 7.0))].into_iter().enumerate() {
        let i = b.rod(name, Style::Bottle, Bay::Workshop, Mat::Paint, chalk, at - Y * 0.71, at + Y * 0.72, 0.29, 0.29);
        b.role(i, Role::Bottle);
        b.parts[i].param = [1.0, 0.0, 0.0, k as f32 + 1.0];
        b.label(i, tag);
        b.join(i, on, hint);
        bots.push(i);
    }
    let pump = b.bx("Pressure pump", Style::Pump, Bay::Workshop, Mat::Paint, green, v(1.7, -1.78, 8.35), v(0.42, 0.4, 0.45));
    b.role(pump, Role::Pump);
    b.join(pump, ss[0][3].unwrap(), v(0.9, -1.9, 8.35));
    for (k, pts) in [(1usize, [v(0.9, -1.6, 7.32), v(1.2, -1.6, 7.52), v(1.5, -1.6, 7.86)]), (2, [v(1.75, -1.98, 7.32), v(1.8, -1.98, 7.6), v(1.85, -1.98, 7.86)])] {
        let l = b.run("Pressure pipe", Role::Plain, &pts, 0.07, yellow);
        b.join_as(l, bots[k], pts[0] + v(-0.2, 0.3, 0.1), Kind::Collar, Line::Gas);
        b.join_as(l, pump, pts[pts.len() - 1] + v(0.0, 0.3, 0.0), Kind::Collar, Line::Gas);
    }
    // the pump's lead goes through the wheel wall to the breaker on the far side
    let lead_in = b.run("Pump lead", Role::Wire, &[v(1.85, 0.2, 9.0), v(1.85, -1.1, 8.98), v(1.75, -1.42, 8.6)], 0.07, black);
    b.join_as(lead_in, bk, v(1.85, 0.3, 9.15), Kind::Plug, Line::Power);
    b.join_as(lead_in, pump, v(1.75, -1.3, 8.5), Kind::Plug, Line::Power);

    // ---- handles and pins. z of each points out at the player ----
    let mut ctl = |name: &'static str, tag: &'static str, on: usize, at: V3, out: V3, hint: V3| {
        let up = if out.y.abs() > 0.9 { Z } else { Y };
        let stop = name.ends_with("stop");
        let k = if stop { b.part(name, Style::Stop, Bay::Workshop, Mat::Paint, red, vec![slab(v(0.0, 0.0, -0.08), v(0.22, 0.32, 0.09)), slab(v(0.0, -0.08, 0.09), v(0.2, 0.06, 0.09))], at, Q::frame(out, up)) }
            else { b.part(name, Style::Pin, Bay::Workshop, Mat::Steel, chalk, vec![slab(v(0.0, -0.05, -0.08), v(0.2, 0.22, 0.09)), slab(v(0.0, 0.0, 0.13), v(0.07, 0.07, 0.14))], at, Q::frame(out, up)) };
        b.role(k, if stop { Role::Stop } else { Role::Pin });
        b.label(k, tag);
        b.join(k, on, hint);
        k
    };
    let port = -X;
    let h = [
        ctl("Kicker stop", "KICKER", legs[0], v(-1.42, 0.2, -2.3), -Z, v(-1.42, 0.9, -2.5)),
        ctl("Sweep stop", "SWEEP", lid, v(1.75, cy, -21.59), -Z, v(1.75, cy + 0.7, -21.8)),
        ctl("Jaw stop", "JAW", side, v(-2.57, 0.9, -7.3), port, v(-2.3, 1.7, -7.3)),
        ctl("Plate stop", "PLATE", m0, v(1.62, 5.2, 6.67), Z, v(1.6, 5.9, 6.9)),
        ctl("Wheel stop", "WHEEL", s0, v(-1.6, 0.4, 6.67), Z, v(-1.6, 1.1, 6.9)),
    ];
    let krail = on(-5.35, 0.22, 4.6);
    let p = [
        ctl("Kicker pin", "KICKER", krails[0], krail - X * 0.18, port, krail + v(-0.2, 0.8, 0.0)),
        ctl("Sweep pin", "SWEEP", boss, v(0.0, cy + 0.6, -18.9), Y, v(0.7, cy + 0.6, -19.0)),
        ctl("Jaw pin", "JAW", side, v(-2.57, 2.1, -10.7), port, v(-2.3, 1.2, -10.7)),
        ctl("Plate pin", "PLATE", ja, v(-1.75, 0.6, -6.67), -Z, v(-1.75, 1.2, -6.9)),
        ctl("Wheel pin", "WHEEL", s1, v(-1.2, 0.9, 9.45), Z, v(-1.2, 1.5, 9.7)),
    ];
    use crate::machines::{Path, Plan};
    use std::f32::consts::TAU;
    // The plate climbs a slope. A straight slide is guarded by one upright box, which here would take in half the ship, so it is
    // followed as a very wide arc instead: 16 mm off straight at the middle, and its reach is a row of small boxes.
    let climb = Path::Swing { pivot: b.parts[drag].pos + q.rot(Y) * 800.0, axis: -X, angle: 10.1 / 800.0, arm: 800.0 };
    b.machines = vec![
        Plan { name: "kicker bar", broke: "Cut the kicker bar while it was live", struck: "Hit by the kicker bar", why: "The kicker bar hit you and the suit failed. Stop it and pin it before you go into its reach.",
            movers: vec![kick], holds: vec![krails[0], krails[1], ram], path: Path::Slide(X * 2.75), keys: &[(0.0, 0.0), (7.0, 0.0), (7.45, 1.0), (8.4, 1.0), (10.0, 0.0), (12.0, 0.0)], mark: 0.0, notch: 0.3, slow: 0.5, creep: 0.05, stop: h[0], pin: p[0], bottle: bots[1] },
        Plan { name: "sweep", broke: "Cut the sweep while it was live", struck: "Hit by the sweep", why: "The sweep hit you and the suit failed. Stop it and pin it before you go into its reach.",
            movers: vec![sweep], holds: vec![boss], path: Path::Swing { pivot: v(0.0, cy, -18.08), axis: Z, angle: TAU, arm: 3.85 }, keys: &[(0.0, 0.0), (11.2, 1.0), (12.0, 1.0)], mark: 0.5, notch: 0.6, slow: 1.5, creep: 0.09, stop: h[1], pin: p[1], bottle: bots[0] },
        Plan { name: "swing jaw", broke: "Cut the swing jaw while it was live", struck: "Hit by the swing jaw", why: "The swing jaw hit you and the suit failed. Stop it and pin it before you go into its reach.",
            movers: vec![jaw], holds: vec![bearings[0], bearings[1]], path: Path::Swing { pivot: piv, axis: X, angle: 0.44, arm: 3.2 }, keys: &[(0.0, 0.0), (0.45, 1.0), (2.0, 1.0), (7.0, 0.0), (12.0, 0.0)], mark: 0.0, notch: 0.25, slow: 1.4, creep: 0.05, stop: h[2], pin: p[2], bottle: bots[0] },
        Plan { name: "drag plate", broke: "Cut the drag plate while it was live", struck: "Hit by the drag plate", why: "The drag plate hit you and the suit failed. Stop it and pin it before you go into its reach.",
            movers: vec![drag], holds: vec![trough[0][0], trough[1][0], trough[2][0]], path: climb, keys: &[(0.0, 0.0), (4.0, 1.0), (5.5, 1.0), (9.5, 0.0), (12.0, 0.0)], mark: 0.0, notch: 0.5, slow: 0.8, creep: 0.05, stop: h[3], pin: p[3], bottle: bots[1] },
        Plan { name: "loader wheel", broke: "Cut the loader wheel while it was live", struck: "Hit by the loader wheel", why: "The loader wheel hit you and the suit failed. Stop it and pin it before you go into its reach.",
            movers: vec![wheel], holds: vec![yoke], path: Path::Swing { pivot: v(0.0, 1.7, 8.8), axis: Z, angle: TAU, arm: 1.3 }, keys: &[(0.0, 0.0), (2.5, 0.5), (6.0, 0.5), (8.5, 1.0), (12.0, 1.0)], mark: 0.5, notch: 0.25, slow: 0.5, creep: 0.05, stop: h[4], pin: p[4], bottle: bots[2] },
    ];

    // ---- lights ----
    let (work, dim) = (v(1.0, 0.86, 0.62) * 5.0, v(1.0, 0.62, 0.32) * 4.0);
    let mut l = |p: usize, at: V3, d: V3, col: V3, r: u8| { let (lo, hi) = (b.rooms[r as usize].lo, b.rooms[r as usize].hi); b.lamp(p, at, d, col, lo, hi); };
    l(jf, v(0.0, 2.2, -11.9), v(0.0, -0.4, -1.0), dim, hold);
    l(jf, v(1.6, 2.4, -11.4), v(-0.5, -0.8, 0.5), work, jaws);
    l(s0, v(0.0, 3.6, 6.6), v(0.0, -0.8, 0.5), work, pumps);
    l(s1, v(-1.6, 3.2, 9.4), v(0.3, -0.7, 0.6), dim, bay);
    l(m1, v(0.0, 7.4, 10.4), v(0.0, -0.6, -0.8), work, mill);
    l(aft, v(cx, 7.2, cz + 1.2), v(0.0, -0.8, -0.5), v(1.0, 0.8, 0.55) * 4.0, cab);
    b.finish(AVALANCHE, v(-21.0, 10.0, -27.0))
}

/// Seconds until a creeping machine reaches its mark.
pub fn wait(m: &Machine) -> f32 {
    let (p, step, mut t, mut n) = (&m.plan, 0.1, m.t, 0.0);
    while (p.place(t) - p.mark).abs() * p.path.len() > p.notch && n < 600.0 {
        if let Some(w) = p.keys.windows(2).find(|w| w[0].1 == w[1].1 && (w[0].0..w[1].0).contains(&t)) { t = w[1].0; }
        t = (t + step * (p.creep / p.speed(t).max(1e-3)).min(1.0)) % BEAT;
        n += step;
    }
    n
}
/// These machines go a long way round, so "wait for it" can mean minutes. Say how long, or say that another try is quicker.
pub fn how_long(g: &Game, s: String) -> String {
    if g.which != AVALANCHE || !s.contains("Wait for it") { return s; }
    let Some(m) = g.machines.iter().find(|m| m.run == Run::Creeping && s.contains(&format!("The {} is creeping", m.plan.name))) else { return s };
    let n = wait(m);
    if n > 15.0 { format!("The {} stopped too far from its mark. Let it run, then stop it again", m.plan.name) } else { s.replace("Wait for it", &format!("Wait {:.0} s", n.ceil())) }
}
