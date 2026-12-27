//! Folded Parish, a colony lander still packed: a heat shield, three buildings stacked behind it on their backs, a drop frame and the cradle it rides in.
//! Angles go round the ship like a clock face seen from the stern: 0 is starboard, 90 is up, 270 is the carry beam.
use super::*;
use std::f32::consts::TAU;

const PINK: u32 = 0xd98a80;
const CREAM: u32 = 0xe2d5b4;
const PETROL: u32 = 0x1f4a54;
const ZINC: u32 = 0x8d949a;
const CHAR: u32 = 0x4a3a31;

fn ray(a: f32) -> V3 { let t = a.to_radians(); v(t.cos(), t.sin(), 0.0) }
fn at(a: f32, r: f32, z: f32) -> V3 { ray(a) * r + Z * z }
/// Furniture stands on floors that face the stern: local up is +z. `yaw` turns its front, 0 facing down towards the beam.
fn stand(yaw: f32) -> Q { Q::axis(Z, yaw.to_radians()).mul(Q::axes(X, Z, -Y)) }
/// A box lying against a wall at angle `a`: x along the wall, y out, z along the ship.
fn wall(a: f32) -> Q { Q::axes(-ray(a + 90.0), ray(a), Z) }
/// Floor or roof across a building, whole or as the half above or below y = 0, with a square way through the middle.
#[allow(clippy::too_many_arguments)]
fn across(b: &mut Builder, name: &'static str, st: Station, o: &Outline, inset: f32, th: f32, tint: V3, hole: f32, side: f32) -> usize {
    let i = b.bulkhead(name, st, o, inset, th, tint, (hole > 0.0).then_some((0.0, hole, -hole, hole)));
    if side != 0.0 {
        let hh = st.2 - inset;
        let (mut prims, q) = (vec![], Q::axes(X, -Z, Y));
        let mut ys: Vec<f32> = o.iter().map(|p| p.1 * hh).filter(|y| y * side > 0.05).chain([side * 0.012, side * hole]).collect();
        ys.sort_by(f32::total_cmp);
        ys.dedup_by(|a, b| (*a - *b).abs() < 0.02);
        for y in ys.windows(2) {
            let (y0, y1) = (y[0], y[1]);
            let (w0, w1) = (width(o, y0 / hh + 1e-4) * hh, width(o, y1 / hh - 1e-4) * hh);
            let m = (y0 + y1) * 0.5;
            let mut strip = |a0: f32, b0: f32, a1: f32, b1: f32| {
                let c = (a0 + b0 + a1 + b1) * 0.25;
                let e = [a0 - c, b0 - c, a1 - c, b1 - c];
                prims.push(Prim::new(Form::Plate(e), v(e.iter().fold(0.0f32, |a, b| a.max(b.abs())), th * 0.5, (y1 - y0) * 0.5)).at(v(c, m, 0.0), q));
            };
            if m.abs() < hole { strip(-w0, -hole, -w1, -hole); strip(hole, w0, hole, w1); } else { strip(-w0, w0, -w1, w1); }
        }
        b.parts.pop();
        return b.part(name, Style::Bulkhead, Bay::Press, Mat::Paint, tint, prims, v(0.0, st.3, st.0), QI);
    }
    i
}

pub fn build(mut b: Builder) -> Ship {
    let (pink, cream, petrol, zinc, char, dark, steel, blue, board, orange) = (c(PINK), c(CREAM), c(PETROL), c(ZINC), c(CHAR), c(0x2c2f33), c(0xa3a9ae), c(0x2f6fb0), c(0xb9ad92), c(0xc46a2b));
    let own = Style::Parish;
    let (oct, twelve) = (round(8), round(12));
    // broad sides and a roof side, tapering underneath
    let house: Outline = vec![(0.55, 1.0), (1.0, 0.55), (1.0, -0.31), (0.55, -1.0), (-0.55, -1.0), (-1.0, -0.31), (-1.0, 0.55), (-0.55, 1.0)];
    let works = b.room("works", v(-3.7, -3.7, -10.18), v(3.7, 3.7, -6.62), 1.0);
    let bunks = b.room("bunk hall", v(-3.1, -0.98, -4.18), v(3.1, 3.1, -0.82), 1.0);
    let plant = b.room("plant room", v(-3.0, -3.1, -4.18), v(3.0, -1.12, -0.82), 1.0);
    let hall = b.room("landing hall", v(-2.1, -2.1, 1.62), v(2.1, 2.1, 4.38), 1.0);

    // ---- carry beam, in three lengths ----
    let by = -5.6f32;
    let bh = 0.28f32;
    let kb = |b: &mut Builder, z0: f32, z1: f32| b.bx("Carry beam", Style::Beam, Bay::Press, Mat::Paint, zinc, v(0.0, by, (z0 + z1) * 0.5), v(0.26, bh, (z1 - z0) * 0.5));
    let beam = [kb(&mut b, -10.7, -3.42), kb(&mut b, -3.38, 4.0), kb(&mut b, 4.04, 10.6)];
    b.parts[beam[1]].anchor = true;
    for k in 0..2 { for x in [-1.0f32, 1.0] { b.join(beam[k], beam[k + 1], v(x, by, [-3.4, 4.02][k])); } }
    // a saddle is one cut plate with a foot: the same drawing at every station, only the height changes
    let saddle = |b: &mut Builder, z: f32, top: f32, w: f32, on: usize, bm: usize, out: f32| {
        let (y0, y1) = (by + bh, top);
        let hy = (y1 - y0) * 0.5;
        let q = Q::axes(X, -Z, Y);
        let s = b.part("Saddle", own, Bay::Press, Mat::Steel, zinc, vec![
            Prim::new(Form::Plate([-0.24, 0.24, -w, w]), v(w, 0.045, hy)).at(ZERO, q),
            Prim::new(Form::Box, v(0.3, 0.05, 0.22)).at(v(0.0, -hy + 0.05, out * 0.16), QI),
            Prim::new(Form::Box, v(0.05, hy - 0.1, 0.09)).at(v(0.0, 0.0, out * 0.13), QI),
        ], v(0.0, (y0 + y1) * 0.5, z), QI);
        b.join(s, beam[bm], v(0.7, y0 + 0.3, z + out * 0.3));
        // the drop frame only rests on its saddles, so it can back away when its bolts go
        if on != usize::MAX { for x in [-1.0f32, 1.0] { b.join(s, on, v(x * w * 0.75, y1 - 0.2, z + out * 0.8)); } }
        s
    };

    // ---- works: eight walls, floor and roof in halves ----
    let ws = [Station(-10.45, 4.2, 4.2, 0.0), Station(-6.35, 4.2, 4.2, 0.0)];
    let wf = [b.ring(ws[0], &oct, 0.15, zinc), b.ring(ws[1], &oct, 0.15, zinc)];
    let half = |b: &mut Builder, name, z: f32, hole: f32| [1.0f32, -1.0].map(|s| across(b, name, Station(z, 4.2, 4.2, 0.0), &oct, 0.17, 0.14, zinc, hole, s));
    let wfl = half(&mut b, "Works floor", -10.25, 0.0);
    let wrf = half(&mut b, "Works roof", -6.55, 0.65);
    for (h, f, z) in [(wfl, wf[0], -11.2f32), (wrf, wf[1], -5.6)] {
        for (k, s) in [1.0f32, -1.0].into_iter().enumerate() {
            b.parts[h[k]].rooms = [works, NOROOM];
            for a in [28.0f32, 152.0] { let j = b.join(h[k], f, at(a * s, 3.5, z)); b.joints[j].seal = true; }
        }
        // the two halves are strapped across the split
        for x in [-2.4f32, 2.4] { let j = b.join(h[0], h[1], v(x, 0.0, z)); b.joints[j].seal = true; }
    }
    let wsk = b.loft(&ws, &oct, &wf, &[works], |_, i| Some(Skin { label: if i == 1 { "RAMP" } else { "" }, ..skin(if i == 1 { "Loading ramp" } else { "Works wall" }, if i == 1 { pink } else { zinc }).unwrap() }));
    let ww = |a: i32| wsk[0][match a { 45 => 0, 0 => 1, 315 => 2, 270 => 3, 225 => 4, 180 => 5, 135 => 6, _ => 7 }].unwrap();
    saddle(&mut b, -10.53, -4.05, 1.3, wf[0], 0, -1.0);
    saddle(&mut b, -6.27, -4.05, 1.3, wf[1], 0, 1.0);

    // ---- homes ----
    let hs = [Station(-4.45, 3.3, 3.3, 0.0), Station(-0.55, 3.3, 3.3, 0.0)];
    let hf = [b.ring(hs[0], &house, 0.15, zinc), b.ring(hs[1], &house, 0.15, zinc)];
    let way = (0.0f32, 0.65f32, -0.65f32, 0.65f32);
    let hfl = across(&mut b, "Homes floor", Station(-4.25, 3.3, 3.3, 0.0), &house, 0.17, 0.14, zinc, 0.65, 0.0);
    let hrf = across(&mut b, "Homes roof", Station(-0.75, 3.3, 3.3, 0.0), &house, 0.17, 0.14, zinc, 0.65, 0.0);
    for (p, f, z) in [(hfl, hf[0], -5.4f32), (hrf, hf[1], 0.4)] {
        b.parts[p].rooms = [bunks, plant];
        for d in [v(2.6, 1.2, z), v(-2.6, 1.2, z), v(1.3, -2.7, z), v(-1.3, -2.7, z)] { let j = b.join(p, f, d); b.joints[j].seal = true; }
    }
    let hsk = b.loft(&hs, &house, &hf, &[bunks], |_, _| skin("Homes wall", zinc));
    let hw = |a: i32| hsk[0][match a { 45 => 0, 0 => 1, 315 => 2, 270 => 3, 225 => 4, 180 => 5, 135 => 6, _ => 7 }].unwrap();
    for a in [315, 270, 225] { b.parts[hw(a)].rooms = [plant, NOROOM]; }
    saddle(&mut b, -4.53, -3.15, 1.0, hf[0], 0, -1.0);
    saddle(&mut b, -0.47, -3.15, 1.0, hf[1], 1, 1.0);
    // the partition stands along the ship, with a doorway to the plant room
    let (py, dx, dz0, dz1) = (-1.05f32, 1.55f32, -3.98f32, -2.18f32);
    let (z0, z1, xw) = (-4.17f32, -0.83f32, 3.1f32);
    let slab = |x0: f32, x1: f32, a: f32, b: f32| Prim::new(Form::Box, v((x1 - x0) * 0.5, 0.06, (b - a) * 0.5)).at(v((x0 + x1) * 0.5, 0.0, (a + b) * 0.5 + 2.5), QI);
    let wallp = b.part("Partition", own, Bay::Press, Mat::Paint, zinc, vec![slab(-xw, dx - 0.65, z0, z1), slab(dx + 0.65, xw, z0, z1), slab(dx - 0.65, dx + 0.65, dz1, z1), slab(dx - 0.65, dx + 0.65, z0, dz0)], v(0.0, py, -2.5), QI);
    b.parts[wallp].rooms = [bunks, plant];
    for (p, z) in [(hfl, z0), (hrf, z1)] { for x in [-2.3f32, 0.0] { b.join(wallp, p, v(x, py + 0.7, z)); } }

    // ---- landing hall ----
    let ls = [Station(1.35, 2.45, 2.45, 0.0), Station(4.65, 2.1, 2.1, 0.0)];
    let lf = [b.ring(ls[0], &twelve, 0.15, zinc), b.ring(ls[1], &twelve, 0.15, zinc)];
    let lfl = across(&mut b, "Hall floor", Station(1.55, 2.43, 2.43, 0.0), &twelve, 0.17, 0.14, zinc, 0.65, 0.0);
    let lrf = across(&mut b, "Hall roof", Station(4.45, 2.12, 2.12, 0.0), &twelve, 0.17, 0.14, cream, 0.65, 0.0);
    for (p, f, z, r) in [(lfl, lf[0], 0.6f32, 1.9f32), (lrf, lf[1], 5.3, 1.55)] {
        b.parts[p].rooms = [hall, NOROOM];
        for a in [0.0f32, 120.0, 240.0] { let j = b.join(p, f, at(a, r, z)); b.joints[j].seal = true; }
    }
    // facet 0 is at 60 degrees and they run clockwise
    let clock = |i: usize| (60 + 360 - 30 * i as i32) % 360;
    let lsk = b.loft(&ls, &twelve, &lf, &[hall], |_, i| match clock(i) {
        0 | 30 | 60 | 120 | 150 | 180 => glazed("Hall window"),
        90 | 210 | 330 => skin("Hall wall", pink),
        _ => skin("Hall wall", zinc),
    });
    let lw = |a: i32| lsk[0][((60 + 360 - a) % 360 / 30) as usize].unwrap();
    saddle(&mut b, 1.27, -2.3, 0.62, lf[0], 1, -1.0);
    saddle(&mut b, 4.73, -1.95, 0.55, lf[1], 2, 1.0);

    // ---- trunks and hatches: a sleeve in the gap, a sliding hatch in the room behind it ----
    let trunk = |b: &mut Builder, z0: f32, z1: f32, fore: usize, aft: usize, rooms: [u8; 2]| {
        let (h, r, t) = ((z1 - z0) * 0.5, 0.71f32, 0.05f32);
        let i = b.part("Trunk", own, Bay::Workshop, Mat::Paint, cream, vec![
            Prim::new(Form::Box, v(r + t, t, h)).at(v(0.0, r, 0.0), QI), Prim::new(Form::Box, v(r + t, t, h)).at(v(0.0, -r, 0.0), QI),
            Prim::new(Form::Box, v(t, r - t, h)).at(v(r, 0.0, 0.0), QI), Prim::new(Form::Box, v(t, r - t, h)).at(v(-r, 0.0, 0.0), QI),
        ], v(0.0, 0.0, (z0 + z1) * 0.5), QI);
        b.parts[i].rooms = rooms;
        for y in [-1.0f32, 1.0] { for (p, z) in [(fore, z0 + 0.35), (aft, z1 - 0.35)] { if p != usize::MAX { let j = b.join(i, p, v(0.0, y * 1.3, z)); b.joints[j].seal = true; } } }
        i
    };
    let tb = trunk(&mut b, -6.47, -4.33, usize::MAX, hfl, [works, NOROOM]);
    for (k, y) in [(0usize, 1.0f32), (1, -1.0)] { let j = b.join(tb, wrf[k], v(0.0, y * 1.3, -6.1)); b.joints[j].seal = true; }
    let tc = trunk(&mut b, -0.67, 1.47, hrf, lfl, [bunks, NOROOM]);
    let hatch = |b: &mut Builder, name: &'static str, on: usize, rooms: [u8; 2], label: &'static str| { let h = b.door(name, on, way, 1.0, 1.0, rooms, cream); b.label(h, label); h };
    hatch(&mut b, "Homes hatch", hfl, [works, bunks], "BUNK HALL/WORKS");
    hatch(&mut b, "Hall hatch", lfl, [bunks, hall], "LANDING HALL/BUNK HALL");
    // the roof hatch slides up, clear of the bolts either side
    let hz = b.parts[lrf].pos.z + 0.07 + 0.065;
    let rh = b.bx("Roof hatch", Style::Door, Bay::Workshop, Mat::Paint, cream, v(0.0, 0.0, hz), v(0.73, 0.71, 0.055));
    b.role(rh, Role::Door);
    b.parts[rh].slide = v(0.0, 1.4, 0.0);
    b.parts[rh].rooms = [hall, NOROOM];
    b.label(rh, "OUTSIDE/LANDING HALL");
    b.join(rh, lrf, v(0.0, -1.0, hz + 0.6));
    // plant room door slides along the partition
    let pd = b.part("Plant room door", Style::Door, Bay::Workshop, Mat::Paint, cream, vec![Prim::new(Form::Box, v(0.73, 0.96, 0.055))], v(dx, py + 0.125, (dz0 + dz1) * 0.5), Q::axes(-X, Z, Y));
    b.role(pd, Role::Door);
    b.parts[pd].slide = v(-1.4, 0.0, 0.0);
    b.parts[pd].rooms = [bunks, plant];
    b.label(pd, "PLANT ROOM");
    b.join(pd, wallp, v(dx + 0.3, py + 0.5, dz1 + 0.4));

    // ---- heat shield ----
    let sz = |r: f32| -14.7 + (r - 3.0) * (2.4 / 5.2); // front face
    let nf = v(0.419, 0.0, -0.908); // its outward direction, radial and along
    let hub = {
        let (n, r) = (12usize, 3.3f32);
        let mut p = vec![];
        for i in 0..n {
            let a = (i as f32 + 0.5) / n as f32 * 360.0;
            let h = r * (TAU / n as f32 * 0.5).tan();
            p.push(Prim::new(Form::Box, v(h, 0.08, 0.98)).at(ray(a) * r - Z * 0.05, wall(a)));
            p.push(Prim::new(Form::Box, v(h * 0.94, 0.2, 0.07)).at(ray(a) * (r - 0.12) + Z * 1.0, wall(a)));
        }
        b.part("Shield hub", own, Bay::Press, Mat::Steel, zinc, p, v(0.0, 0.0, -13.22), QI)
    };
    let cap = b.ball("Shield cap", own, Bay::Press, Mat::Dark, char, v(0.0, 0.0, -14.12), v(3.12, 3.12, 1.0));
    for i in [hub, wf[0], wf[1], hf[0]] { b.role(i, Role::Wide); }
    for a in [90.0f32, 210.0, 330.0] { b.join(cap, hub, at(a, 2.7, -13.4)); }
    let mut ribs = vec![];
    let mut rims = vec![];
    for k in 0..6 {
        let a = k as f32 * 60.0;
        let back = |r: f32, d: f32| ray(a) * r + Z * (sz(r) + 0.33 + d);
        let rib = b.beam("Shield rib", Style::Beam, Bay::Press, Mat::Paint, zinc, back(3.44, 0.2), back(7.72, 0.2), 0.12, 0.17);
        b.join(rib, hub, at(a + 6.0, 3.7, -12.7));
        let (r, z) = (7.9f32, sz(7.9) + 0.33 + 0.2);
        let c0 = at(a, r, z);
        let p = (-1..=1).map(|i| { let q = a + i as f32 * 20.0; Prim::new(Form::Box, v(r * 10f32.to_radians().tan() - 0.03, 0.14, 0.17)).at(at(q, r, z) - c0, Q::axis(Z, (q).to_radians()).mul(Q::axes(-Y, X, Z))) }).collect();
        let rim = b.part("Shield rim", Style::Frame, Bay::Press, Mat::Steel, zinc, p, c0, QI);
        b.join(rib, rim, at(a + 4.0, 7.2, z + 0.7));
        ribs.push(rib);
        rims.push(rim);
    }
    for i in 0..18 {
        let a = i as f32 * 20.0;
        let q = |r: f32, s: f32| { let h = r * 10f32.to_radians().tan(); ray(a) * r + ray(a + 90.0) * (h * s) + Z * sz(r) };
        let s = Skin { name: "Shield tile", label: "", style: own, mat: Mat::Dark, bay: Bay::Press, tint: char };
        let t = b.panel(s, [q(3.16, -1.0), q(3.16, 1.0), q(8.2, 1.0), q(8.2, -1.0)], ray(a) * nf.x + Z * nf.z, 0.3, 0.02);
        let rim = rims[((i + 1) / 3) % 6];
        let off = if i % 3 == 0 { 5.0 } else { 0.0 };
        b.join(t, hub, at(a + off, 3.9, -13.6));
        b.join(t, rim, at(a + off, 7.4, sz(7.4) + 0.9));
    }

    // the shield only rests on the cradle: its bolts are all that holds it, and when they go the whole dish backs away
    let foot = v(0.0, -5.5, -10.82);
    let (p0, p1) = (v(0.0, -5.3, -10.9), v(0.0, -3.62, -12.85));
    let d = p1 - p0;
    let stay = b.part("Shield stay", own, Bay::Press, Mat::Steel, zinc, vec![
        Prim::new(Form::Box, v(0.24, 0.36, 0.11)),
        Prim::new(Form::Box, v(0.12, 0.14, d.len() * 0.5)).at((p0 + p1) * 0.5 - foot, Q::frame(d, Y)),
        Prim::new(Form::Box, v(0.42, 0.09, 0.3)).at(v(0.0, -3.5, -12.85) - foot, QI),
    ], foot, QI);
    b.join(stay, beam[0], v(0.0, -6.4, -10.75));

    // ---- drop frame ----
    let fs = [Station(6.53, 2.15, 2.15, 0.0), Station(10.2, 2.15, 2.15, 0.0)];
    let ff = [b.ring(fs[0], &twelve, 0.15, zinc), b.ring(fs[1], &twelve, 0.15, zinc)];
    saddle(&mut b, 6.61, -2.2, 0.5, usize::MAX, 2, 1.0);
    saddle(&mut b, 10.28, -2.2, 0.5, usize::MAX, 2, 1.0);
    b.role(ff[0], Role::Wide);
    for a in [45.0f32, 135.0, 225.0, 315.0] {
        let s = b.beam("Frame strut", Style::Beam, Bay::Press, Mat::Paint, zinc, at(a, 1.88, 6.67), at(a, 1.88, 10.06), 0.13, 0.13);
        for (f, z) in [(ff[0], 6.9f32), (ff[1], 9.8)] { b.join(s, f, at(a - 12.0, 1.4, z)); }
        let m = b.part("Engine mount", Style::Pylon, Bay::Press, Mat::Paint, zinc, vec![Prim::new(Form::Box, v(0.2, 0.31, 0.5))], at(a, 2.36, 8.4), wall(a));
        b.join(m, s, at(a + 20.0, 2.3, 7.6));
        let e = b.rod("Drop engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, at(a, 3.24, 7.0), at(a, 3.24, 10.4), 0.56, 0.56);
        b.join(e, m, at(a + 14.0, 2.8, 8.4));
        let n = b.bell("Drop engine bell", at(a, 3.24, 10.42), at(a, 3.24, 12.5), 0.34, 0.86);
        b.join(n, e, at(a, 4.0, 10.8));
    }
    for (a, s) in [(0.0f32, 1.0f32), (180.0, -1.0)] {
        let t = b.rod("Empty tank", Style::Tank, Bay::Workshop, Mat::Steel, cream, at(a, 3.05, 6.3), at(a, 3.05, 10.1), 0.72, 0.72);
        b.label(t, "EMPTY");
        for (f, z) in [(ff[0], 6.53f32), (ff[1], 9.9)] {
            let m = b.bx("Tank strap", own, Bay::Press, Mat::Steel, zinc, v(s * 2.17, 0.0, if z < 8.0 { z } else { 10.13 }), v(0.18, 0.5, 0.09));
            b.join(m, f, v(s * 2.1, 0.8, z + if z < 8.0 { 0.6 } else { 0.8 }));
            b.join(m, t, v(s * 2.5, 0.9, z + if z < 8.0 { 0.6 } else { -0.6 }));
        }
    }

    // ---- legs, each folded flat on its own wall ----
    for a in [45i32, 135, 225, 315] {
        let af = a as f32;
        let q = wall(af);
        // hip at the floor end, knee at the roof end, shin folded back over the thigh
        let l = b.part("Works leg", own, Bay::Press, Mat::Steel, zinc, vec![
            Prim::new(Form::Box, v(0.3, 0.14, 0.24)).at(v(0.0, -0.18, -1.5), QI),
            Prim::new(Form::Box, v(0.16, 0.15, 1.72)),
            Prim::new(Form::Box, v(0.12, 0.12, 1.5)).at(v(0.0, 0.29, 0.1), QI),
        ], at(af, 4.53, -8.35), q);
        b.join(l, ww(a), at(af + 6.0, 4.7, -9.9));
        b.join(l, ww(a), at(af - 6.0, 4.7, -9.8));
        let f = b.part("Foot plate", own, Bay::Press, Mat::Steel, zinc, vec![Prim::new(Form::Cone(0.62, 0.62), v(0.62, 0.62, 0.06))], at(af, 4.985, -9.5), Q::frame(ray(af), Z));
        b.join(f, l, at(af + 5.0, 5.0, -8.6));
        let r = b.rod("Leg strut", own, Bay::Press, Mat::Steel, steel, at(af + 2.6, 4.5, -7.1), at(af + 10.0, 4.33, -9.2), 0.08, 0.08);
        b.join(r, ww(a), at(af + 11.5, 4.6, -9.1));
        b.join(r, l, at(af + 4.0, 4.7, -7.2));
    }
    for (a, on) in [(45.0f32, hf[0]), (135.0, hf[0]), (225.0, hf[0]), (315.0, hf[0])] {
        let p = if a < 180.0 { v(a.to_radians().cos().signum() * 2.28, 2.28, 0.0) } else { v(a.to_radians().cos().signum() * 2.38, -1.98, 0.0) };
        let s = b.part("Stub foot", own, Bay::Press, Mat::Steel, zinc, vec![Prim::new(Form::Cone(0.13, 0.13), v(0.13, 0.13, 0.3)), Prim::new(Form::Cone(0.42, 0.42), v(0.42, 0.42, 0.05)).at(v(0.0, 0.0, -0.35), QI)], p + Z * (-4.89), QI);
        b.join(s, on, p * 1.25 - Z * 4.9);
    }
    for a in [90i32, 210, 330] {
        let af = a as f32;
        let tilt = |r: f32, z: f32| at(af, r + 2.45 - (z - 1.35) * 0.106, z);
        let l = b.part("Hall leg", own, Bay::Press, Mat::Steel, zinc, vec![
            Prim::new(Form::Box, v(0.2, 0.12, 0.2)).at(v(0.0, -0.13, -1.15), QI),
            Prim::new(Form::Box, v(0.12, 0.11, 1.4)),
            Prim::new(Form::Box, v(0.09, 0.09, 1.2)).at(v(0.0, 0.21, 0.08), QI),
        ], tilt(0.27, 3.0), { let z = (tilt(0.27, 4.0) - tilt(0.27, 2.0)).norm(); let y = ray(af).off(z).norm(); Q::axes(y.cross(z), y, z) });
        b.join(l, lw(a), tilt(0.4, 1.9) + ray(af + 90.0) * 0.6);
        b.join(l, lw(a), tilt(0.4, 1.9) - ray(af + 90.0) * 0.6);
        let f = b.part("Foot plate", own, Bay::Press, Mat::Steel, zinc, vec![Prim::new(Form::Cone(0.4, 0.4), v(0.4, 0.4, 0.05))], tilt(0.605, 2.0), Q::frame(ray(af), Z));
        b.join(f, l, tilt(0.7, 2.7) + ray(af + 90.0) * 0.3);
    }

    // ---- cover panels: gloss over plain walls, on the sides a buyer would photograph ----
    let cover = |b: &mut Builder, on: usize, a: f32, r: f32, z: f32, hw: f32, hz: f32, tint: V3, label: &'static str| {
        let i = b.part("Cover panel", own, Bay::Press, Mat::Paint, tint, vec![Prim::new(Form::Box, v(hw, 0.035, hz))], at(a, r + 0.115, z), wall(a));
        b.label(i, label);
        for s in [-1.0f32, 1.0] { b.join(i, on, at(a, r + 0.5, z + s * (hz + 0.3))); }
        i
    };
    let k = b.part("Cover panel", own, Bay::Press, Mat::Paint, pink, vec![Prim::new(Form::Box, v(1.4, 0.035, 1.15))], at(90.0, 4.315, -8.95), wall(90.0));
    b.label(k, "KINDACRE");
    for s in [-1.0f32, 1.0] { b.join(k, ww(90), v(s * 1.7, 4.7, -9.6)); }
    cover(&mut b, ww(180), 180.0, 4.2, -8.7, 1.55, 1.4, cream, "PLOT 1");
    cover(&mut b, hw(90), 90.0, 3.3, -2.5, 1.55, 1.55, cream, "KINDACRE");
    // the broad side of the homes is not centred on the axis
    let (p, h) = (v(3.415, 0.4, -2.5), v(1.2, 0.035, 1.55));
    let k = b.part("Cover panel", own, Bay::Press, Mat::Paint, pink, vec![Prim::new(Form::Box, h)], p, wall(0.0));
    b.label(k, "PLOT 2");
    for s in [-1.0f32, 1.0] { b.join(k, hw(0), v(3.8, 0.4, -2.5 + s * 1.85)); }

    let k = b.part("Cover panel", own, Bay::Press, Mat::Paint, pink, vec![Prim::new(Form::Box, v(0.38, 0.035, 1.55))], v(-3.415, 1.2, -2.5), wall(180.0));
    b.label(k, "KINDACRE");
    for s in [-1.0f32, 1.0] { b.join(k, hw(180), v(-3.8, 1.2, -2.5 + s * 1.85)); }

    // ---- release bolts: a charge between two walls in every waist, sixteen in all ----
    let main = c(0xd8a21c);
    let bolt = |b: &mut Builder, a: f32, r: f32, z0: f32, z1: f32, fore: usize, aft: usize| {
        let h = (z1 - z0) * 0.5;
        let i = b.part("Release bolt", own, Bay::Vault, Mat::Steel, steel, vec![Prim::new(Form::Cone(0.13, 0.13), v(0.13, 0.13, h)), Prim::new(Form::Cone(0.24, 0.24), v(0.24, 0.24, 0.3))], at(a, r, (z0 + z1) * 0.5), Q::axes(-ray(a + 90.0), ray(a), Z));
        b.role(i, Role::Charge);
        b.parts[i].param = [0.0, fore as f32, aft as f32, 0.0];
        b.parts[i].on = true;
        b.parts[i].value = 0.0;
        for (p, z) in [(fore, z0 + 0.4), (aft, z1 - 0.4)] { let k = b.join(i, p, at(a, r + 0.7, z)); b.joints[k].half = v(0.2, 0.15, 0.14); }
        i
    };
    let bolts: [Vec<usize>; 4] = [
        [18.0f32, 90.0, 162.0, 234.0, 306.0].iter().map(|&a| bolt(&mut b, a, 3.2, -12.15, -10.32, hub, wfl[(a > 180.0) as usize])).collect(),
        [270.0f32, 0.0, 90.0, 180.0].iter().map(|&a| bolt(&mut b, a, 2.4, -6.48, -4.33, wrf[if a == 270.0 { 1 } else { 0 }], hfl)).collect(),
        [315.0f32, 45.0, 135.0, 225.0].iter().map(|&a| bolt(&mut b, a, 1.8, -0.68, 1.47, hrf, lfl)).collect(),
        [270.0f32, 30.0, 150.0].iter().map(|&a| bolt(&mut b, a, 1.87, 4.78, 6.4, lf[1], ff[0])).collect(),
    ];
    // the shield is the side that leaves when its own bolts go
    for &k in &bolts[0] { let p = b.parts[k].param; b.parts[k].param = [0.0, p[2], p[1], 0.0]; }
    // the bolts are what keep each sleeve from being pushed apart by the air in it
    for (t, w) in [(tb, 1usize), (tc, 2)] { b.role(t, Role::Sleeve); b.parts[t].param = [bolts[w][0] as f32, bolts[w].len() as f32, 0.0, 0.0]; }
    // ---- the firing line: one run along the beam, a riser into every waist, a lead to each shot ----
    // it runs down the port side of the beam, and its plugs stay a blade's width from every clamp on the other side
    let lx = -0.33f32;
    let line = |b: &mut Builder, name: &'static str, p: &[V3]| { let i = b.run(name, Role::Plain, p, 0.065, main); (b.parts[i].style, b.parts[i].mat) = (Style::Wire, Mat::Rubber); i };
    let plug = |b: &mut Builder, a: usize, c: usize, h: V3| { let k = b.join_as(a, c, h, Kind::Plug, Line::Firing); b.joints[k].half = v(0.14, 0.12, 0.11); k };
    let fb = b.bx("Firing box", own, Bay::Workshop, Mat::Paint, c(0xb8901f), v(0.0, by + bh + 0.26, 8.0), v(0.34, 0.27, 0.17));
    b.role(fb, Role::Firing);
    b.join(fb, beam[2], v(0.7, by + bh, 8.0));
    // from the beam box to the two waists of the landing hall
    let runs = [
        line(&mut b, "Firing cable", &[v(-0.38, -5.0, 8.0), v(-0.5, -5.2, 7.7), v(lx, -5.6, 7.4), v(lx, -5.6, 2.58)]),
        line(&mut b, "Firing cable", &[v(lx, -5.6, 2.42), v(lx, -5.6, 0.3)]),
    ];
    plug(&mut b, runs[0], fb, v(-0.7, -4.5, 8.0));
    plug(&mut b, runs[0], runs[1], v(-0.9, -5.6, 2.5));
    // the second box stands in the hall: out through the wall, under the hall and down to the beam, for the works
    let fh = b.part("Firing box", own, Bay::Workshop, Mat::Paint, c(0xb8901f), vec![Prim::new(Form::Box, v(0.34, 0.27, 0.17))], v(0.0, -1.85, 3.45), Q::axes(X, -Z, Y));
    b.role(fh, Role::Firing);
    b.join(fh, lw(270), v(0.0, -1.7, 3.9));
    let far = [
        line(&mut b, "Firing cable", &[v(-0.41, -1.75, 3.6), v(-0.42, -2.55, 3.6), v(-0.62, -2.47, 3.4), v(-0.72, -2.72, 0.95), v(-0.9, -4.9, 0.1), v(lx, -5.6, -0.3), v(lx, -5.6, -1.72)]),
        line(&mut b, "Firing cable", &[v(lx, -5.6, -1.88), v(lx, -5.6, -5.7)]),
    ];
    plug(&mut b, far[0], fh, v(-0.8, -1.2, 3.5));
    plug(&mut b, far[0], far[1], v(-0.9, -5.6, -1.8));
    b.join(far[0], lw(270), v(-0.6, -2.9, 2.6));
    for (i, k, z) in [(runs[0], 2usize, 6.4f32), (runs[1], 1, 1.2), (far[1], 0, -4.4)] { b.join(i, beam[k], v(-0.7, -6.1, z)); }
    let riser = |b: &mut Builder, w: usize, on: usize, z: f32, pts: &[(f32, f32)], first: V3| {
        let mut p = vec![v(lx, -5.52, first.z), first];
        p.extend(pts.iter().map(|&(a, r)| at(a, r, z)));
        let i = line(b, "Bolt lead", &p);
        plug(b, i, on, v(lx - 0.6, -5.3, first.z));
        for &k in &bolts[w] { let q = b.parts[k].pos; let k2 = plug(b, i, k, v(q.x, q.y, 0.0) * 1.3 + Z * z); let _ = k2; }
        i
    };
    // the third is on the works floor under the seed bank, with a conduit out through the floor to the shield
    let bs = b.part("Firing box", own, Bay::Workshop, Mat::Paint, c(0xb8901f), vec![Prim::new(Form::Box, v(0.34, 0.27, 0.115)), Prim::new(Form::Cone(0.065, 0.065), v(0.065, 0.065, 0.22)).at(v(-0.25, 0.0, -0.3), QI)], v(0.0, 3.06, -10.06), QI);
    b.role(bs, Role::Firing);
    b.join(bs, wfl[0], v(0.8, 3.06, -9.9));
    let mut p = vec![v(-0.25, 3.06, -10.62), v(-0.32, 3.3, -11.0)];
    p.extend([90.0f32, 162.0, 234.0, 306.0, 18.0].iter().map(|&a| at(a, 3.5, -11.25)));
    let la = line(&mut b, "Bolt lead", &p);
    plug(&mut b, la, bs, v(-1.2, 3.6, -10.62));
    for &k in &bolts[0] { let q = b.parts[k].pos; plug(&mut b, la, k, v(q.x, q.y, 0.0) * 1.3 - Z * 11.25); }
    let lb = riser(&mut b, 1, far[1], -5.4, &[(270.0, 2.7), (0.0, 2.7), (90.0, 2.7), (180.0, 2.7)], v(lx, -4.6, -5.4));
    let lc = riser(&mut b, 2, runs[1], 0.4, &[(315.0, 2.1), (45.0, 2.1), (135.0, 2.1), (225.0, 2.1)], v(lx, -4.6, 0.4));
    let ld = riser(&mut b, 3, runs[0], 5.6, &[(270.0, 2.17), (330.0, 2.4), (30.0, 2.17), (90.0, 2.4), (150.0, 2.17)], v(lx, -4.6, 5.6));

    // ---- parachute packs, and the shot that throws each one ----
    let tn = v(0.838, -0.546, 0.0); // out of the tapered side of the homes
    let tq = Q::axes(v(-tn.y, tn.x, 0.0), tn, Z);
    let pack = |b: &mut Builder, on: usize, p: V3, n: V3, h: V3| { let k = b.part("Parachute pack", own, Bay::Vault, Mat::Paint, orange, vec![Prim::new(Form::Box, h)], p + n * h.y, Q::axes(n.cross(Z), n, Z)); for s in [-1.0f32, 1.0] { b.join(k, on, p + n * 0.4 + n.cross(Z) * (s * (h.x + 0.4))); } k };
    pack(&mut b, ww(90), v(0.0, 4.2, -7.1), Y, v(0.95, 0.3, 0.42));
    pack(&mut b, hw(315), tn * 3.32 + v(-0.22, -0.34, -3.2), tn, v(0.8, 0.28, 0.5));
    pack(&mut b, lw(300), at(300.0, 2.36, 2.3), ray(300.0), v(0.42, 0.22, 0.5));
    let shot = |b: &mut Builder, on: usize, p: V3, q: Q, hint: V3| {
        let i = b.part("Parachute shot", own, Bay::Vault, Mat::Paint, orange, vec![Prim::new(Form::Cone(0.15, 0.15), v(0.15, 0.15, 0.34)), Prim::new(Form::Box, v(0.2, 0.2, 0.07)).at(v(0.0, 0.0, 0.2), QI)], p, q);
        b.role(i, Role::Charge);
        b.parts[i].param = [1.0, on as f32, i as f32, 0.0];
        b.parts[i].on = true;
        b.parts[i].value *= 9.8;
        b.join_as(i, on, hint, Kind::Collar, Line::None);
        i
    };
    let s1 = shot(&mut b, ww(90), v(0.0, 3.84, -7.9), QI, v(0.6, 3.6, -7.9));
    let sp = tn * 3.32 + v(-0.31, -0.48, -1.95) - tn * 0.36;
    let s2 = shot(&mut b, hw(315), sp, tq, sp - tn * 0.3 + v(tn.y, -tn.x, 0.0) * 0.5);
    let s3 = shot(&mut b, lw(300), at(300.0, 2.42, 3.55), wall(300.0), at(290.0, 2.8, 3.5));
    // each line comes through the wall as a stub, so the plug can only be reached from the room the shot is in
    for (s, on, out, p) in [
        (s1, lb, vec![v(0.35, 2.35, -5.4), v(0.35, 3.1, -6.3), v(0.3, 3.25, -6.75)], vec![v(0.3, 3.3, -6.9), v(0.05, 3.62, -7.48)]),
        (s2, lc, vec![v(1.485, -1.485, 0.4), v(1.85, -2.05, -0.4), sp + Z * 1.02], vec![sp + Z * 0.88, sp + Z * 0.42]),
    ] {
        let c = b.parts[on].pos;
        for w in out.windows(2) { let d = w[1] - w[0]; b.parts[on].prims.push(Prim::new(Form::Cone(0.065, 0.065), v(0.065, 0.065, d.len() * 0.5 + 0.039)).at((w[0] + w[1]) * 0.5 - c, Q::frame(d, Y))); }
        b.parts[on].radius = b.parts[on].prims.iter().map(|p| p.pos.len() + p.radius()).fold(0.0, f32::max);
        let i = line(&mut b, "Shot lead", &p);
        let q = b.parts[s].pos;
        plug(&mut b, i, on, (out[2] + p[0]) * 0.5 - v(q.x, q.y, 0.0).norm() * 0.6);
        plug(&mut b, i, s, p[1] - v(q.x, q.y, 0.0).norm() * 0.6);
    }
    let i = line(&mut b, "Shot lead", &[v(0.94, -1.76, 5.48), at(300.0, 2.55, 4.9), at(300.0, 2.46, 3.97)]);
    plug(&mut b, i, ld, v(0.94, -1.76, 5.48) + ray(300.0) * 0.6);
    plug(&mut b, i, s3, at(300.0, 3.06, 3.97));

    // ---- air valves ----
    let valve = |b: &mut Builder, on: usize, p: V3, n: V3, r: u8| {
        let i = b.rod("Air valve", Style::Valve, Bay::Workshop, Mat::Paint, blue, p, p + n * 0.36, 0.22, 0.22);
        b.role(i, Role::AirValve);
        b.parts[i].rooms = [r, NOROOM];
        b.join(i, on, p + n * 0.35 + n.cross(Z).norm() * 0.7);
    };
    valve(&mut b, ww(180), v(-4.2, 0.0, -6.86), -X, works);
    valve(&mut b, hw(180), v(-3.3, 0.4, -2.5), -X, bunks);
    valve(&mut b, lw(240), at(240.0, 2.28, 3.0), ray(240.0), hall);
    valve(&mut b, wallp, v(-0.75, py + 0.06, -2.3), Y, plant);

    // ---- landing hall ----
    let fz = 1.62f32;
    for a in [58.0f32, 90.0, 122.0, 238.0, 270.0, 302.0] {
        let s = b.part("Drop seat", Style::Seat, Bay::Workshop, Mat::Dark, petrol, vec![Prim::new(Form::Box, v(0.3, 0.5, 0.32))], at(a, 1.62, fz + 0.5), stand(a + 90.0).mul(Q::axis(Y, std::f32::consts::PI)));
        b.join(s, lfl, at(a, 2.03, fz + 0.2));
    }
    let k = b.part("Drop desk", Style::Console, Bay::Vault, Mat::Dark, petrol, vec![Prim::new(Form::Box, v(0.62, 0.5, 0.3))], v(-1.62, 0.0, fz + 0.5), stand(90.0));
    b.join(k, lfl, v(-1.0, 0.3, fz + 0.3));
    for a in [28.0f32, 332.0] {
        let k = b.rod("Grab pole", own, Bay::Press, Mat::Steel, steel, at(a, 1.6, fz), at(a, 1.6, 4.38), 0.05, 0.05);
        b.join(k, lfl, at(a, 1.1, fz + 0.2));
        b.join(k, lrf, at(a, 1.1, 4.2));
    }

    // ---- bunk hall ----
    let fz = -4.18f32;
    for (p, yaw) in [(v(-0.98, 2.68, 0.0), 0.0f32), (v(0.98, 2.68, 0.0), 0.0), (v(-2.66, 0.45, 0.0), 90.0), (v(2.66, 0.62, 0.0), 270.0)] {
        let deck = |y: f32| Prim::new(Form::Box, v(0.92, 0.1, 0.4)).at(v(0.0, y, 0.0), QI);
        let post = |x: f32, z: f32| Prim::new(Form::Box, v(0.035, 1.3, 0.035)).at(v(x * 0.92, 0.0, z * 0.38), QI);
        let q = stand(yaw);
        let k = b.part("Cot tower", own, Bay::Workshop, Mat::Dark, petrol, vec![deck(-0.95), deck(-0.1), deck(0.75), post(-1.0, -1.0), post(1.0, -1.0), post(-1.0, 1.0), post(1.0, 1.0)], p + Z * (fz + 1.3), q);
        for x in [-0.85f32, 0.85] { b.join(k, hfl, p + Z * (fz + 0.15) + q.rot(v(x, 0.0, 0.9))); }
    }
    let t = b.part("Mess table", Style::Table, Bay::Workshop, Mat::Wood, board, vec![Prim::new(Form::Box, v(0.6, 0.36, 0.4))], v(-1.35, 0.95, fz + 0.36), stand(90.0));
    b.join(t, hfl, v(-0.6, 0.95, fz + 0.3));
    let k = b.part("Galley stove", own, Bay::Workshop, Mat::Steel, steel, vec![Prim::new(Form::Box, v(0.42, 0.5, 0.3))], v(-1.62, -0.66, fz + 0.5), stand(180.0));
    b.join(k, hfl, v(-1.6, 0.1, fz + 0.3));
    let k = b.part("Kit locker", Style::Locker, Bay::Workshop, Mat::Paint, cream, vec![Prim::new(Form::Box, v(0.36, 0.95, 0.24))], v(2.77, -0.72, fz + 0.95), stand(180.0));
    b.join(k, hfl, v(2.7, -0.1, fz + 0.3));

    // ---- plant room ----
    let w = b.rod("Water column", own, Bay::Workshop, Mat::Steel, steel, v(-1.98, -1.82, fz), v(-1.98, -1.82, -1.1), 0.52, 0.52);
    b.join(w, hfl, v(-1.2, -1.6, fz + 0.3));
    let ap = b.part("Air plant", Style::Battery, Bay::Workshop, Mat::Dark, zinc, vec![Prim::new(Form::Box, v(0.55, 1.05, 0.34))], v(-0.55, -2.72, fz + 1.05), stand(180.0));
    b.join(ap, hfl, v(-0.5, -1.9, fz + 0.3));
    let pm = b.part("Water pump", Style::Pump, Bay::Workshop, Mat::Paint, petrol, vec![Prim::new(Form::Box, v(0.34, 0.36, 0.42))], v(0.75, -2.66, fz + 0.36), stand(180.0));
    b.join(pm, hfl, v(0.75, -1.8, fz + 0.3));
    let pipe = |b: &mut Builder, p: &[V3], a: usize, c: usize, ha: V3, hc: V3| { let i = b.run("Water pipe", Role::Plain, p, 0.07, steel); b.join_as(i, a, ha, Kind::Collar, Line::None); b.join_as(i, c, hc, Kind::Collar, Line::None); };
    pipe(&mut b, &[v(-1.42, -1.82, -1.5), v(-0.55, -1.75, -1.5), v(-0.55, -2.4, -1.96)], w, ap, v(-1.2, -1.3, -1.3), v(-0.2, -2.0, -1.7));
    pipe(&mut b, &[v(0.08, -2.6, -3.4), v(0.35, -2.4, -3.2), v(0.75, -2.4, -3.36)], ap, pm, v(0.2, -2.2, -3.7), v(1.0, -2.0, -3.1));
    // the drain runs down to the outer wall, close by the shot
    pipe(&mut b, &[v(0.98, -2.5, -3.36), v(1.25, -2.72, -2.5), v(1.7, -2.6, -1.5)], pm, hw(315), v(1.3, -2.2, -3.2), v(1.75, -2.2, -1.35));

    // ---- works ----
    let fz = -10.18f32;
    let sb = b.part("Seed bank", own, Bay::Vault, Mat::Paint, cream, vec![Prim::new(Form::Box, v(1.05, 0.68, 0.72)).at(v(0.0, 0.12, 0.0), QI),
        // it stands on a hollow plinth, closed all round
        Prim::new(Form::Box, v(0.04, 0.12, 0.72)).at(v(-1.01, -0.68, 0.0), QI), Prim::new(Form::Box, v(0.04, 0.12, 0.72)).at(v(1.01, -0.68, 0.0), QI),
        Prim::new(Form::Box, v(0.97, 0.12, 0.04)).at(v(0.0, -0.68, -0.68), QI), Prim::new(Form::Box, v(0.97, 0.12, 0.04)).at(v(0.0, -0.68, 0.68), QI),
    ], v(0.0, 3.06, fz + 0.8), stand(0.0));
    b.label(sb, "SEED BANK");
    b.parts[sb].value *= 5.0;
    // bolted to the floor and strapped to the wall, right under the shot
    for x in [-1.0f32, 1.0] { b.join(sb, wfl[0], v(x * 0.6, 1.8, fz + 0.3)); b.join(sb, ww(90), v(x * 0.75, 3.8, -8.2)); }
    let pl = b.part("Plough", own, Bay::Workshop, Mat::Paint, pink, vec![
        Prim::new(Form::Box, v(0.95, 0.09, 0.12)).at(v(0.0, 0.42, 0.0), QI), Prim::new(Form::Box, v(0.09, 0.09, 0.7)).at(v(0.0, 0.42, -0.2), QI),
        Prim::new(Form::Box, v(0.05, 0.36, 0.2)).at(v(-0.7, -0.15, 0.1), Q::axis(Y, 0.5)), Prim::new(Form::Box, v(0.05, 0.36, 0.2)).at(v(0.0, -0.15, 0.1), Q::axis(Y, 0.5)), Prim::new(Form::Box, v(0.05, 0.36, 0.2)).at(v(0.7, -0.15, 0.1), Q::axis(Y, 0.5)),
    ], v(-2.5, 0.75, fz + 0.52), stand(90.0));
    b.join(pl, wfl[0], v(-1.8, 0.6, fz + 0.2));
    for (i, x) in [-1.25f32, -0.3, 0.65].into_iter().enumerate() {
        let k = b.rod("Fence roll", own, Bay::Workshop, Mat::Steel, steel, v(x, -3.2 + 0.1 * (i == 1) as i32 as f32, fz), v(x, -3.2 + 0.1 * (i == 1) as i32 as f32, fz + 1.5), 0.42, 0.42);
        b.join(k, wfl[1], v(x, -2.5, fz + 0.25));
    }
    let k = b.part("Work bench", own, Bay::Workshop, Mat::Wood, board, vec![Prim::new(Form::Box, v(1.0, 0.45, 0.36))], v(3.3, 0.0, fz + 0.45), stand(270.0));
    b.join(k, wfl[0], v(2.6, 0.45, fz + 0.3));
    let k = b.part("Post rack", own, Bay::Press, Mat::Steel, zinc, vec![Prim::new(Form::Box, v(0.75, 1.1, 0.3))], v(-2.55, -1.75, fz + 1.1), stand(135.0));
    b.join(k, wfl[1], v(-1.9, -1.2, fz + 0.3));
    let k = b.rod("Cable drum", Style::Winch, Bay::Workshop, Mat::Steel, steel, v(2.05, -2.35, fz + 0.5), v(2.6, -1.8, fz + 0.5), 0.5, 0.5);
    b.join(k, wfl[1], v(1.8, -1.6, fz + 0.3));
    let g = b.bx("Lifting beam", Style::Beam, Bay::Press, Mat::Paint, c(0xb8901f), v(0.0, -1.1, -6.78), v(2.7, 0.12, 0.15));
    for x in [-1.6f32, 1.6] { b.join(g, wrf[1], v(x, -0.5, -6.8)); }
    let h = b.part("Chain hoist", own, Bay::Workshop, Mat::Steel, steel, vec![Prim::new(Form::Box, v(0.24, 0.16, 0.2)), Prim::new(Form::Cone(0.03, 0.03), v(0.03, 0.03, 0.5)).at(v(0.0, 0.0, -0.65), QI), Prim::new(Form::Box, v(0.08, 0.05, 0.12)).at(v(0.0, 0.0, -1.2), QI)], v(-1.0, -1.1, -7.14), QI);
    b.join(h, g, v(-0.5, -1.45, -7.0));

    // ---- lights ----
    let (cool, warm) = (v(0.86, 0.94, 1.0) * 8.0, v(1.0, 0.82, 0.6) * 5.0);
    let mut l = |p: usize, at: V3, d: V3, col: V3, r: u8, g: f32| { let (lo, hi) = (b.rooms[r as usize].lo - v(g, g, 0.05), b.rooms[r as usize].hi + v(g, g, 0.05)); b.lamp(p, at, d, col, lo, hi); };
    l(wrf[0], v(-1.8, 1.9, -7.05), v(0.2, -0.1, -1.0), cool, works, 0.35);
    l(wrf[1], v(1.8, -1.9, -7.05), v(-0.1, 0.2, -1.0), cool, works, 0.35);
    l(hrf, v(1.7, 1.7, -1.2), v(-0.2, 0.0, -1.0), warm, bunks, 0.0);
    l(hrf, v(-1.9, 0.6, -1.2), v(0.2, 0.1, -1.0), warm, bunks, 0.0);
    l(hrf, v(0.0, -2.0, -1.2), v(0.0, 0.0, -1.0), cool, plant, 0.0);
    l(lrf, v(1.25, 0.9, 4.32), v(-0.3, -0.2, -1.0), warm, hall, 0.1);
    let _ = (dark, ribs);
    b.finish(6, v(-13.0, -7.0, 19.0))
}
