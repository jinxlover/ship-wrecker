//! Crooked Kettle, a scrap smelter. A funnel at the bow swallows dead satellites, a belt climbs out of it to a gallery,
//! five small furnaces stand under the gallery to port and pour across an open alley into racks to starboard.
use super::*;
use crate::melt::Melt;

/// Furnace rows from the bow, the gaps between them, and middle to flat side for each shell.
const ROW: [f32; 5] = [-4.4, -1.6, 1.2, 4.0, 6.8];
const GAP: [f32; 6] = [-5.8, -3.0, -0.2, 2.6, 5.4, 8.2];
const FX: f32 = -3.3;

/// Heights of the lower and upper mould in each rack.
const LOW: f32 = -0.14;
const HIGH: f32 = 0.74;

/// Four crossed boxes that make an eight-sided drum standing on y. `r` is from the middle to a flat side.
fn drum(r: f32, hy: f32) -> Vec<Prim> {
    let w = r * (std::f32::consts::PI / 8.0).tan();
    (0..4).map(|i| Prim::new(Form::Box, v(w, hy, r)).at(ZERO, Q::axis(Y, i as f32 * std::f32::consts::FRAC_PI_4))).collect()
}
/// An ingot mould open towards `face`, and the ingot that will form in it.
fn mould(b: &mut Builder, mouth: V3, face: V3, metal: &'static str, glow: V3, tint: V3) -> usize {
    let size = v(0.7, 0.5, 0.18);
    let (h, t, q) = (size * 0.5, 0.05, Q::frame(face, Y));
    let mid = mouth - face * h.z;
    let mut p = vec![block(v(h.x + 2.0 * t, h.y + 2.0 * t, t), v(0.0, 0.0, -h.z - t))];
    for s in [-1.0f32, 1.0] { p.push(block(v(t, h.y + 2.0 * t, h.z), v(s * (h.x + t), 0.0, 0.0))); p.push(block(v(h.x, t, h.z), v(0.0, s * (h.y + t), 0.0))); }
    let m = b.part("Ingot mould", Style::Mould, Bay::Press, Mat::Dark, tint, p, mid, q);
    b.role(m, Role::Mould);
    b.label(m, metal);
    let i = b.part("Ingot", Style::Casting, Bay::Vault, Mat::Steel, glow, vec![Prim::new(Form::Box, h)], mid, q);
    b.role(i, Role::Casting);
    b.label(i, metal);
    b.parts[i].value *= INGOT;
    let along = q.rot(X);
    for s in [-1.0f32, 1.0] { b.seam(i, m, mouth + Y * (s * h.y), along, face, Y, v(0.2, 0.09, 0.1), Kind::Bracket, Line::None, false); }
    b.melts.push(Melt::mould(m, i, size));
    m
}
/// A valve with a handwheel on a stem, clear of the pipe collars at both ends. The wheel is what the player looks at.
fn wheel(b: &mut Builder, name: &'static str, tint: V3, at: V3, h: V3) -> usize {
    b.part(name, Style::Wheel, Bay::Workshop, Mat::Paint, tint, vec![block(v(0.19, 0.05, 0.19), v(0.0, 0.46, 0.0)), block(v(0.045, 0.2, 0.045), v(0.0, 0.26, 0.0)), block(h, ZERO)], at, QI)
}
/// Work out the size of a part again after a piece was added to it.
fn refit(b: &mut Builder, i: usize) {
    let p = &mut b.parts[i];
    p.half = p.prims.iter().fold(ZERO, |a, q| a.max(q.pos.abs() + q.bound()));
    p.radius = p.prims.iter().map(|q| q.pos.len() + q.radius()).fold(0.0, f32::max);
}
/// How much dearer an ingot is than a crate of its size: puts the metal at a quarter of the ship.
const INGOT: f32 = 13.5;

/// Move everything made since `from` (parts, joints, lamps), so a room can be built round x = 0 and then put in its place.
fn shift(b: &mut Builder, from: [usize; 3], d: V3) {
    for p in &mut b.parts[from[0]..] { p.pos += d; }
    for j in &mut b.joints[from[1]..] { j.pos += d; }
    for l in &mut b.lamps[from[2]..] { l.pos += d; l.lo += d; l.hi += d; }
}
fn mark(b: &Builder) -> [usize; 3] { [b.parts.len(), b.joints.len(), b.lamps.len()] }
/// A square bar between two points, as a piece of a part whose middle is `m`.
fn bar(p: V3, q: V3, w: f32, h: f32, m: V3) -> Prim { Prim::new(Form::Box, v(w, h, (q - p).len() * 0.5)).at((p + q) * 0.5 - m, Q::frame(q - p, Y)) }
fn block(half: V3, at: V3) -> Prim { Prim::new(Form::Box, half).at(at, QI) }

pub fn build(mut b: Builder) -> Ship {
    let (orange, dull, soot, iron, grey, white, steel, ink, red) = (c(0xc9531a), c(0xa8441a), c(0x2b2826), c(0x45403c), c(0x9a9a92), c(0xcfccc0), c(0x8b9197), c(0x1d1c1c), c(0xa8301f));
    let beam = |b: &mut Builder, name, tint, p: V3, h: V3| b.bx(name, Style::Beam, Bay::Press, Mat::Paint, tint, p, h);

    // ---- keel and cross beams ----
    let ky = -2.71f32;
    let keel: Vec<usize> = [(-13.4f32, -1.2f32), (-1.2, 8.8), (8.8, 13.6)].iter().map(|&(p, q)| beam(&mut b, "Keel beam", soot, v(0.0, ky, (p + q) * 0.5), v(0.28, 0.24, (q - p) * 0.5 - 0.01))).collect();
    b.parts[keel[1]].anchor = true;
    for (i, z) in [(0usize, -1.2f32), (1, 8.8)] { for x in [-1.0f32, 1.0] { b.join_as(keel[i], keel[i + 1], v(x * 0.8, ky, z), Kind::Weld, Line::None); } }
    let on = |z: f32| keel[(z > -1.2) as usize + (z > 8.8) as usize];
    let cross = |b: &mut Builder, name, z: f32, x0: f32, x1: f32, y: f32, hy: f32| {
        let i = beam(b, name, iron, v((x0 + x1) * 0.5, y, z), v((x1 - x0) * 0.5, hy, 0.15));
        for s in [-1.0f32, 1.0] { b.join(i, on(z), v(0.7 * s, -2.42, z + 0.5 * s)); }
        i
    };
    let fore: Vec<usize> = [-13.1f32, -10.8].iter().map(|&z| cross(&mut b, "Fore beam", z, -5.2, 4.3, -2.3, 0.15)).collect();
    let mid: Vec<usize> = [-9.2f32, -7.4].iter().map(|&z| cross(&mut b, "Cross beam", z, -4.2, 2.2, -2.3, 0.15)).collect();
    let row: Vec<usize> = ROW.iter().map(|&z| cross(&mut b, "Cross beam", z, -5.1, 4.5, -2.3, 0.15)).collect();
    let bear: Vec<usize> = [10.2f32, 12.3].iter().map(|&z| cross(&mut b, "Room bearer", z, -4.2, 0.95, -2.24, 0.22)).collect();
    // two sills and a kerb run the length of the works, on top of the cross beams
    let sill = |b: &mut Builder, name, x: f32| -> [usize; 2] {
        [(-5.95f32, 1.2f32, 0usize), (1.2, 8.35, 2)].map(|(p, q, k)| {
            let i = beam(b, name, soot, v(x, -2.03, (p + q) * 0.5), v(0.12, 0.12, (q - p) * 0.5 - 0.01));
            for r in [k, k + 1, k + 2] { let z = ROW[r] + if r == 2 { if k == 0 { -0.08 } else { 0.08 } } else { 0.0 }; b.join(i, row[r], v(x + 0.5 * x.signum(), -2.1, z)); }
            i
        })
    };
    let port = sill(&mut b, "Sill beam", -4.75);
    let kerb = sill(&mut b, "Kerb beam", -1.85);
    let star = sill(&mut b, "Sill beam", 3.1);
    let half = |z: f32| (z > 1.2) as usize;

    // ---- posts, portals and the gallery ----
    let mut portal = vec![];
    let mut brackets = vec![];
    let mut posts = vec![];
    let mut racks = vec![];
    for (n, z) in GAP.into_iter().enumerate() {
        let tall = n % 2 == 0;
        let top = if tall { 3.58 } else { 3.3 };
        // the bracket under the belt is part of the post
        let py = (top - 1.9) * 0.5;
        let p = b.part("Gallery post", Style::Frame, Bay::Press, Mat::Paint, iron, vec![block(v(0.12, (top + 1.9) * 0.5, 0.12), ZERO), block(v(0.92, 0.09, 0.09), v(1.05, 2.85 - py, 0.0))], v(-4.75, py, z), QI);
        b.join(p, port[half(z)], v(-5.2, -1.9, z));
        let rt = if tall { 3.58 } else { 1.6 };
        let r = beam(&mut b, "Rack post", iron, v(3.1, (rt - 1.9) * 0.5, z), v(0.12, (rt + 1.9) * 0.5, 0.12));
        b.join(r, star[half(z)], v(3.6, -1.9, z));
        if tall {
            let t = beam(&mut b, "Portal beam", orange, v(-0.82, 3.75, z), v(4.1, 0.16, 0.15));
            b.join(t, p, v(-5.0, 3.5, z + 0.3));
            b.join(t, r, v(3.4, 3.5, z + 0.3));
            portal.push(t);
        }
        posts.push(p); racks.push(r); brackets.push(p);
    }
    // sheet parts have their two painted faces on local y: stand them on edge
    let on_edge = Q::axis(Z, std::f32::consts::FRAC_PI_2);
    let mut belts = vec![];
    for (n, z) in ROW.into_iter().enumerate() {
        let t = b.bx("Gallery belt", Style::Belt, Bay::Workshop, Mat::Rubber, soot, v(FX, 3.08, z), v(0.48, 0.13, 1.38));
        for e in [n, n + 1] { b.join(t, brackets[e], v(FX - 0.6, 2.7, GAP[e] + 0.15 * (z - GAP[e]).signum())); }
        let u = b.bx("Cover belt", Style::Belt, Bay::Workshop, Mat::Rubber, soot, v(FX, 3.49, z), v(0.44, 0.07, 1.36));
        let s = b.part("Gallery side", Style::Wing, Bay::Press, Mat::Paint, if n % 2 == 0 { orange } else { white }, vec![Prim::new(Form::Box, v(0.32, 0.045, 1.36))], v(-2.77, 3.28, z), on_edge);
        b.join(s, t, v(-2.6, 2.9, z - 0.6));
        b.join(s, u, v(-2.6, 3.8, z + 0.6));
        belts.push(t);
    }

    // ---- racks ----
    let mut shelf = vec![];
    for (n, z) in ROW.into_iter().enumerate() {
        let s = b.bx("Rack shelf", Style::Beam, Bay::Press, Mat::Paint, dull, v(2.88, 0.3, z), v(0.1, 0.16, 1.38));
        for e in [n, n + 1] { b.join(s, racks[e], v(3.0, 0.7, GAP[e] + 0.3 * (z - GAP[e]).signum())); }
        shelf.push(s);
        if n % 2 == 0 {
            let k = b.bx("Ingot stack", Style::Crate, Bay::Vault, Mat::Steel, steel, v(3.9, -1.72, z), v(0.45, 0.42, 0.6));
            for e in [-0.4f32, 0.4] { b.join(k, row[n], v(3.9 + e, -1.9, z + 1.0 * e.signum())); }
        }
    }
    // hoist rail, trolley
    let rail: Vec<usize> = [(-6.0f32, -0.2f32), (-0.2, 8.0)].iter().map(|&(p, q)| b.bx("Hoist rail", Style::Beam, Bay::Press, Mat::Paint, white, v(0.6, 3.44, (p + q) * 0.5), v(0.1, 0.14, (q - p) * 0.5 - 0.01))).collect();
    for (r, t, z) in [(rail[0], portal[0], -5.8f32), (rail[0], portal[1], -0.32), (rail[1], portal[1], -0.08), (rail[1], portal[2], 5.4)] { b.join(r, t, v(1.1, 3.5, z)); }

    // ---- hopper ----
    let rim = [(-16.0f32, 3.05f32, 3.0f32, 0.4f32, -3.35f32), (-13.4, 2.075, 2.05, 0.45, -3.325), (-10.8, 1.1, 1.1, 0.5, -3.3)];
    let names = ["Hopper lip", "Hopper ring", "Hopper throat"];
    let frames: Vec<usize> = rim.iter().zip(names).map(|(&(z, hx, hy, y, x), name)| {
        let t = 0.12;
        let p = vec![block(v(hx, t, t), v(0.0, hy - t, 0.0)), block(v(hx, t, t), v(0.0, t - hy, 0.0)), block(v(t, hy - 2.0 * t, t), v(hx - t, 0.0, 0.0)), block(v(t, hy - 2.0 * t, t), v(t - hx, 0.0, 0.0))];
        b.part(name, Style::Frame, Bay::Press, Mat::Steel, if name == "Hopper lip" { white } else { iron }, p, v(x, y, z), QI)
    }).collect();
    let mut plates = vec![];
    for s in 0..2 {
        let (g, h) = (rim[s], rim[s + 1]);
        for (k, (ax, ay)) in [(0.0f32, 1.0f32), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0)].into_iter().enumerate() {
            // the four walls of the funnel, laid over the frames
            let at = |r: (f32, f32, f32, f32, f32), e: f32| if ax == 0.0 { v(r.4 + e * r.1, r.3 + ay * r.2, r.0) } else { v(r.4 + ax * r.1, r.3 + e * r.2, r.0) };
            let p = [at(g, -1.0), at(g, 1.0), at(h, 1.0), at(h, -1.0)];
            let out = v(ax, ay, 0.0);
            let lab = match (s, k) { (0, 1) => "KEEP CLEAR", (0, 3) => "VARROW CITY CLEANSING", (0, 0) => "VC 31", _ => "" };
            let i = b.panel(Skin { label: lab, ..skin("Hopper plate", if (s + k) % 2 == 0 { orange } else if s == 0 { dull } else { orange }).unwrap() }, p.map(|q| q + out * 0.15), out, 0.14, 0.02);
            b.parts[i].label = lab;
            let q = b.parts[i].rot;
            let (x, y, z) = (q.rot(X), q.rot(Y), q.rot(Z));
            for (f, w, m) in [(s, g, -1.0f32), (s + 1, h, 1.0)] {
                let e = if ax == 0.0 { w.1 } else { w.2 };
                let mp = v(w.4 + ax * w.1, w.3 + ay * w.2, w.0) + out * 0.08 - z * (z.z * m * 0.2);
                b.seam(i, frames[f], mp, x, y, z, v((e * 0.35).clamp(0.12, 0.42), 0.15, 0.13), Kind::Weld, Line::None, false);
            }
            plates.push(i);
        }
    }
    let strut = |b: &mut Builder, z: f32, x: f32, y1: f32, f: usize, t: usize| {
        let i = beam(b, "Hopper strut", soot, v(x, (y1 - 2.14) * 0.5, z), v(0.13, (y1 + 2.14) * 0.5, 0.13));
        b.join(i, f, v(x, -2.1, z - 0.5)); b.join(i, t, v(x + 0.4, y1, z - 0.2));
    };
    for x in [-4.6f32, -2.05] { strut(&mut b, -13.22, x, -1.76, fore[0], plates[2]); }
    for x in [-3.95f32, -2.65] { strut(&mut b, -10.78, x, -0.76, fore[1], frames[2]); }
    for y in [0.0f32, 1.0] {
        let r = b.rod("Breaker roller", Style::Roller, Bay::Workshop, Mat::Steel, steel, v(-4.42, y, -11.75), v(-2.18, y, -11.75), 0.36, 0.36);
        b.join(r, plates[5], v(-1.9, y, -11.75 - 0.2)); b.join(r, plates[7], v(-4.8, y, -11.75 - 0.2));
    }
    // a satellite, half eaten, held by the feed arms
    let sat = b.part("Dead satellite", Style::Sat, Bay::Vault, Mat::Foil, c(0xc9a052), vec![Prim::new(Form::Box, v(0.72, 0.72, 0.95))], v(FX + 0.15, 0.55, -14.1), Q::axis(Z, 0.35).mul(Q::axis(X, 0.18)));
    let q = b.parts[sat].rot;
    for (s, l, name) in [(-1.0f32, 0.62f32, "Solar wing"), (1.0, 0.46, "Solar wing")] {
        let w = b.part(name, Style::Solar, Bay::Vault, Mat::Glass, c(0x22355c), vec![Prim::new(Form::Box, v(l, 0.03, 0.55))], v(FX + 0.15, 0.55, -14.1) + q.rot(v(s * (0.8 + l), 0.1, -0.2)), q.mul(Q::axis(Z, s * 0.2)));
        b.join(w, sat, v(FX + 0.15, 0.55, -14.1) + q.rot(v(s * 0.8, 0.7, -0.3)));
    }
    for (y, k, s) in [(0.9f32, 1usize, 1.0f32), (0.1, 3, -1.0)] {
        let a = b.beam("Feed arm", Style::Beam, Bay::Press, Mat::Paint, orange, v(FX + s * 1.95, y + 0.3, -13.72), v(FX + 0.15 + s * 0.86, y, -13.66), 0.09, 0.09);
        // a flat pad pushes on the satellite's frame
        let (p, r) = (b.parts[a].pos, b.parts[a].rot);
        b.parts[a].prims.push(Prim::new(Form::Box, v(0.05, 0.2, 0.2)).at(r.inv(v(FX + 0.15 + s * 0.84, y, -13.66) - p), r.conj().mul(q)));
        refit(&mut b, a);
        b.join(a, plates[k], v(FX + s * 2.0, y + 0.9, -13.85)); b.join(a, sat, v(FX + 0.15 + s * 0.9, y + 0.5, -13.6));
    }

    // ---- ramp ----
    let (ra, rb) = (v(FX, 0.2, -10.56), v(FX, 3.0, -5.96));
    let (rl, rq) = ((rb - ra).len() * 0.5, Q::frame(rb - ra, Y));
    let up = rq.rot(Y);
    let ramp = b.part("Ramp belt", Style::Belt, Bay::Workshop, Mat::Rubber, soot, vec![Prim::new(Form::Box, v(0.48, 0.12, rl)), Prim::new(Form::Box, v(1.02, 0.06, 0.06)).at(rq.inv(v(FX, 0.2, -10.62) - (ra + rb) * 0.5), rq.conj())], (ra + rb) * 0.5, rq);
    let lid = b.part("Cover belt", Style::Belt, Bay::Workshop, Mat::Rubber, soot, vec![Prim::new(Form::Box, v(0.44, 0.07, rl - 0.2))], (ra + rb) * 0.5 + up * 0.45, rq);
    for x in [-0.95f32, 0.95] { b.join(ramp, frames[2], v(FX + x, 0.5, -10.5)); }
    b.join(ramp, brackets[0], v(FX - 0.3, 2.7, -5.95));
    for s in [-1.0f32, 1.0] {
        let r = b.part("Ramp side", Style::Wing, Bay::Press, Mat::Paint, orange, vec![Prim::new(Form::Box, v(0.34, 0.045, rl - 0.25))], (ra + rb) * 0.5 + up * 0.22 + X * (s * 0.53), rq.mul(on_edge));
        b.join(r, ramp, (ra + rb) * 0.5 + rq.rot(v(s * 0.8, -0.3, -1.4))); b.join(r, lid, (ra + rb) * 0.5 + rq.rot(v(s * 0.7, 0.8, 1.4)));
    }

    // ---- cab, beside the mouth ----
    // boxes off a road: four flat sides and square corners
    let o: Outline = vec![(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)];
    {
        let m = mark(&b);
        let at = v(2.7, 0.0, 0.0);
        let r = b.room("cab", v(1.3, -1.8, -15.7), v(4.1, 1.2, -12.5), 0.0);
        let st = [Station(-15.8, 1.5, 1.6, -0.3), Station(-14.1, 1.5, 1.6, -0.3), Station(-12.4, 1.5, 1.6, -0.3)];
        let f0 = b.ring(st[0], &o, 0.15, soot);
        let f1 = b.ring(st[1], &o, 0.15, soot);
        let way = (0.1f32, 0.55f32, -1.65f32, 0.55f32);
        let f2 = b.bulkhead("Cab back wall", st[2], &o, 0.15, 0.16, grey, Some(way));
        b.loft(&st, &o, &[f0, f1, f2], &[NOROOM, NOROOM], |s, i| match (s, i) {
            (0, 0) | (0, 2) => glazed("Side window"),
            (1, 0) => Some(Skin { label: "VC 31", ..skin("Cab side", white).unwrap() }),
            (1, 2) => skin("Cab side", white),
            (_, 3) => skin("Cab roof", orange),
            _ => skin("Cab belly", grey),
        });
        for (name, y0, y1) in [("Windscreen", -0.55f32, 1.22f32), ("Cab nose", -1.82, -0.59)] {
            let s = if name == "Windscreen" { glazed(name).unwrap() } else { skin(name, orange).unwrap() };
            let i = b.panel(s, [v(-1.36, y0, -15.95), v(1.36, y0, -15.95), v(1.36, y1, -15.95), v(-1.36, y1, -15.95)], -Z, 0.1, 0.01);
            if name == "Cab nose" { b.label(i, "VC 31"); }
            for x in [-1.0f32, 1.0] { b.join_as(i, f0, v(x * 1.5, (y0 + y1) * 0.5, -16.2), Kind::Weld, Line::None); }
        }
        let floor = b.bx("Cab floor", Style::Deck, Bay::Press, Mat::Rubber, ink, v(0.0, -1.68, -14.1), v(1.2, 0.05, 1.5));
        b.join(floor, f1, v(1.0, -1.3, -14.1)); b.join(floor, f1, v(-1.0, -1.3, -14.1));
        let d = b.door("Cab door", f2, way, 1.0, 1.0, [NOROOM; 2], orange);
        b.label(d, "KEEP CLEAR");
        let h = b.bx("Helm", Style::Console, Bay::Workshop, Mat::Dark, ink, v(0.0, -1.2, -15.2), v(1.0, 0.42, 0.28));
        b.join(h, floor, v(0.3, -1.4, -14.7));
        for x in [-0.6f32, 0.6] { let s = b.bx("Cab seat", Style::Seat, Bay::Workshop, Mat::Rubber, orange, v(x, -1.13, -14.2), v(0.3, 0.5, 0.32)); b.join(s, floor, v(x * 0.2, -1.4, -14.2)); }
        let l = b.bx("Glove locker", Style::Locker, Bay::Workshop, Mat::Paint, grey, v(-1.0, -1.0, -13.1), v(0.26, 0.62, 0.36));
        b.join(l, floor, v(-0.5, -1.4, -13.1));
        // the mirror on its stalk looks back down the works
        let mr = b.part("Side mirror", Style::Mirror, Bay::Workshop, Mat::Steel, ink, vec![block(v(0.04, 0.3, 0.2), v(0.42, 0.1, -0.2)), bar(v(0.0, 0.0, 0.0), v(0.42, 0.0, -0.2), 0.03, 0.03, ZERO)], v(1.56, 0.7, -15.6), QI);
        b.join(mr, f0, v(1.7, 1.0, -15.7));
        b.lamp(f2, v(0.0, 1.05, -12.8), v(0.0, -1.0, -0.6), v(1.0, 0.86, 0.66) * 4.0, v(-1.4, -1.8, -15.7), v(1.4, 1.2, -12.5));
        shift(&mut b, m, at);
        let _ = r;
        let bearer = beam(&mut b, "Cab bearer", soot, v(2.7, -2.03, -13.2), v(0.4, 0.12, 2.6));
        for (k, z) in [(0usize, -13.1f32), (1, -10.8)] { for x in [-0.6f32, 0.6] { b.join(bearer, fore[k], v(2.7 + x, -2.1, z)); } }
        for (f, z) in [(f0, -15.72f32), (f1, -14.1), (f2, -12.4)] { b.join(bearer, f, v(3.4, -1.95, z)); }
        // bales of crushed satellite wait behind the cab
        for (k, (x, y)) in [(3.35f32, -1.44f32), (2.3, -1.44), (2.85, -0.52)].into_iter().enumerate() {
            let c0 = b.bx("Scrap bale", Style::Bale, Bay::Vault, Mat::Steel, [steel, c(0x8f8468), grey][k], v(x, y, -11.2), v(0.48, 0.44, 0.55));
            if k < 2 { b.join(c0, bearer, v(x + if k == 0 { 0.3 } else { -0.3 }, -1.8, -10.4)); } else { let p = b.parts.len(); for e in [2usize, 3] { b.join(c0, p - e, v(x, y - 0.4, -10.4)); } }
        }
    }

    // ---- picking room, leaning on the ramp ----
    {
        let m = mark(&b);
        b.room("picking room", v(-2.3, -0.3, -9.7), v(1.7, 2.3, -6.1), 0.0);
        let st = [Station(-9.8, 2.1, 1.4, 1.0), Station(-7.9, 2.1, 1.4, 1.0), Station(-6.0, 2.1, 1.4, 1.0)];
        let way = (0.5f32, 0.6f32, -0.2f32, 1.9f32);
        let f0 = b.bulkhead("Picking room wall", st[0], &o, 0.15, 0.16, white, Some(way));
        let f1 = b.ring(st[1], &o, 0.15, soot);
        let f2 = b.bulkhead("Picking room wall", st[2], &o, 0.15, 0.16, white, Some(way));
        // facet 2 is the side to the belt: open
        b.loft(&st, &o, &[f0, f1, f2], &[NOROOM, NOROOM], |s, i| match (s, i) {
            (_, 2) => None,
            (0, 0) => Some(Skin { label: "CLEANSING", ..skin("Room side", orange).unwrap() }),
            (1, 0) => glazed("Room window"),
            (_, 3) => skin("Room roof", if s == 0 { orange } else { white }),
            _ => skin("Room belly", grey),
        });
        let floor = b.bx("Rubber floor", Style::Deck, Bay::Press, Mat::Rubber, ink, v(0.0, -0.18, -7.9), v(1.85, 0.05, 1.72));
        b.join(floor, f1, v(1.5, 0.2, -7.9)); b.join(floor, f1, v(-1.5, 0.2, -7.9));
        for (w, s) in [(f0, -1.0f32), (f2, 1.0)] { b.door("Strip curtain", w, way, s, 1.0, [NOROOM; 2], orange); }
        let bench = {
            let mut p = vec![block(v(0.32, 0.04, 1.3), v(0.0, 0.38, 0.0)), block(v(0.26, 0.03, 1.2), v(0.0, -0.2, 0.0))];
            for x in [-0.26f32, 0.26] { for z in [-1.2f32, 0.0, 1.2] { p.push(block(v(0.04, 0.38, 0.04), v(x, -0.04, z))); } }
            b.part("Sorting bench", Style::Cradle, Bay::Workshop, Mat::Steel, steel, p, v(-1.5, 0.3, -7.9), QI)
        };
        b.join(bench, floor, v(-1.1, -0.1, -7.4)); b.join(bench, floor, v(-1.1, -0.1, -8.4));
        for (k, n) in ["ALUMINIUM", "COPPER", "STEEL", "NICKEL", "REJECT"].into_iter().enumerate() {
            let i = b.bx("Sorting bin", Style::Crate, Bay::Vault, Mat::Paint, [grey, c(0x9a5f3a), iron, white, dull][k], v(1.45, 0.15, -9.28 + 0.69 * k as f32), v(0.3, 0.27, 0.3));
            b.label(i, n); b.join(i, floor, v(1.0, -0.1, -9.28 + 0.69 * k as f32));
        }
        for z in [-8.6f32, -7.2] { let s = b.part("Picker stool", Style::Seat, Bay::Workshop, Mat::Rubber, orange, vec![Prim::new(Form::Box, v(0.24, 0.32, 0.24))], v(-0.75, 0.2, z), Q::axis(Y, std::f32::consts::FRAC_PI_2)); b.join(s, floor, v(-0.35, -0.1, z)); }
        b.lamp(f1, v(0.0, 2.15, -7.9), v(-0.2, -1.0, 0.0), v(0.95, 0.97, 1.0) * 11.0, v(-2.1, -0.35, -9.7), v(2.0, 2.35, -6.1));
        shift(&mut b, m, v(-0.3, 0.0, 0.0));
        for (k, z) in [(0usize, -9.2f32), (1, -7.4)] {
            for x in [-1.9f32, 1.3] {
                let l = beam(&mut b, "Room leg", soot, v(x, -1.29, z), v(0.12, 0.85, 0.12));
                b.join(l, mid[k], v(x + 0.4 * x.signum(), -2.1, z));
                let belly = b.parts.iter().enumerate().position(|(_, p)| p.name == "Room belly").unwrap() + 0;
                let t = (belly..b.parts.len()).filter(|&i| b.parts[i].name == "Room belly").nth(k).unwrap();
                b.join(l, t, v(x + 0.4 * x.signum(), -0.5, z));
            }
        }
    }

    // ---- burner room ----
    let front;
    let back;
    {
        let m = mark(&b);
        b.room("burner room", v(-4.3, -1.9, 9.7), v(1.0, 1.5, 12.9), 0.0);
        let st = [Station(9.6, 2.75, 1.8, -0.2), Station(11.3, 2.75, 1.8, -0.2), Station(13.0, 2.75, 1.8, -0.2)];
        let way = (1.55f32, 0.6f32, -1.2f32, 0.95f32);
        let f0 = b.bulkhead("Firebrick wall", st[0], &o, 0.15, 0.16, c(0x8a6a50), Some(way));
        let f1 = b.ring(st[1], &o, 0.15, soot);
        let f2 = b.bulkhead("Burner room wall", st[2], &o, 0.15, 0.16, grey, None);
        let sk = b.loft(&st, &o, &[f0, f1, f2], &[NOROOM, NOROOM], |s, i| match (s, i) {
            (0, 0) => Some(Skin { label: "NO FLAME", ..skin("Room side", white).unwrap() }),
            (0, 2) => Some(Skin { label: "VC 31", ..skin("Room side", white).unwrap() }),
            (_, 0) | (_, 2) => skin("Room side", orange),
            (_, 3) => skin("Room roof", dull),
            _ => skin("Room belly", grey),
        });
        let floor = b.bx("Steel floor", Style::Deck, Bay::Press, Mat::Steel, iron, v(0.0, -1.78, 11.3), v(2.45, 0.05, 1.5));
        b.join(floor, f1, v(2.2, -1.4, 11.3)); b.join(floor, f1, v(-2.2, -1.4, 11.3));
        let d = b.door("Burner room door", f0, way, -1.0, -1.0, [NOROOM; 2], orange);
        b.label(d, "KEEP CLEAR");
        let p = b.bx("Fuel pump", Style::Pump, Bay::Workshop, Mat::Paint, dull, v(-1.5, -1.05, 11.9), v(0.55, 0.62, 0.8));
        b.join(p, floor, v(-0.7, -1.5, 11.9));
        let g = b.part("Gauge board", Style::Console, Bay::Workshop, Mat::Dark, ink, vec![Prim::new(Form::Box, v(0.8, 0.5, 0.3))], v(0.6, -1.15, 12.45), Q::axis(Y, std::f32::consts::PI));
        b.join(g, floor, v(0.6, -1.5, 11.9));
        let l = b.bx("Tool board", Style::Locker, Bay::Workshop, Mat::Paint, grey, v(2.15, -0.75, 11.9), v(0.28, 0.9, 0.6));
        b.join(l, floor, v(1.6, -1.5, 11.9));
        for z in [10.12f32, 10.76] { let k = b.crate_("Lining bricks", c(0xa9774f), v(-2.05, -1.42, z), v(0.36, 0.3, 0.3)); b.join(k, floor, v(-1.5, -1.6, z)); }
        b.lamp(f1, v(0.0, 1.35, 11.3), v(0.0, -1.0, 0.0), v(1.0, 0.76, 0.48) * 10.0, v(-2.65, -1.95, 9.7), v(2.65, 1.55, 12.9));
        shift(&mut b, m, v(-1.65, 0.0, 0.0));
        for (k, z) in [(0usize, 10.2f32), (1, 12.3)] { for x in [-3.4f32, 0.3] { b.join(bear[k], sk[k][1].unwrap(), v(x, -1.9, z + 0.5 * (z - 11.3).signum())); } }
        front = f0; back = f2;
        // tank cradle on the roof
        for (k, z) in [(0usize, 11.0f32), (1, 12.2)] {
            let s = b.bx("Tank saddle", Style::Frame, Bay::Press, Mat::Paint, iron, v(-1.65, 1.75, z), v(2.4, 0.13, 0.12));
            for x in [-3.6f32, 0.3] { b.join(s, sk[k][3].unwrap(), v(x, 1.7, z + 0.4)); }
            let hoop = b.part("Tank hoop", Style::Frame, Bay::Press, Mat::Paint, orange, vec![block(v(0.08, 1.0, 0.08), v(-2.42, 0.0, 0.0)), block(v(0.08, 1.0, 0.08), v(2.42, 0.0, 0.0)), block(v(2.5, 0.08, 0.08), v(0.0, 1.08, 0.0))], v(-1.65, 2.62, z), QI);
            for x in [-1.0f32, 1.0] { b.join(hoop, s, v(-1.65 + x * 2.6, 1.8, z + 0.3)); }
        }
    }
    let saddles: Vec<usize> = (0..b.parts.len()).filter(|&i| b.parts[i].name == "Tank saddle").collect();
    let mut tanks = vec![];
    for (name, x, y, r, z0, z1, tint) in [("Fuel tank", -3.1f32, 2.68f32, 0.8f32, 10.4f32, 12.85f32, orange), ("Fuel tank", -1.25, 2.5, 0.62, 10.55, 12.75, white), ("Engine tank", 0.1, 2.38, 0.5, 10.6, 12.6, dull)] {
        let t = b.rod(name, Style::Tank, Bay::Workshop, Mat::Paint, tint, v(x, y, z0), v(x, y, z1), r, r);
        for (k, z) in [(0usize, 11.0f32), (1, 12.2)] { b.join(t, saddles[k], v(x + 0.3, 1.9, z + 0.4)); }
        b.label(t, "FUEL");
        tanks.push(t);
    }

    // ---- stern ----
    let ty = -2.2f32;
    let tb = beam(&mut b, "Thrust beam", soot, v(-0.2, ty, 13.35), v(4.3, 0.26, 0.24));
    for s in [-1.0f32, 1.0] { b.join_as(tb, keel[2], v(0.6 * s, -2.46, 13.35 + 0.4 * s), Kind::Weld, Line::None); }
    // the room stands on the thrust beam as well, so its back wall and the mould on it do not hang on the front
    for x in [-3.9f32, 0.5] { b.join(back, tb, v(x, -1.7, 13.12)); }
    let pl = b.part("Thrust plate", Style::Wing, Bay::Press, Mat::Paint, orange, vec![Prim::new(Form::Box, v(1.15, 0.08, 1.75))], v(-2.6, -0.62, 13.62), Q::axis(X, std::f32::consts::FRAC_PI_2));
    b.label(pl, "31");
    for x in [-3.3f32, -1.9] { b.join_as(pl, tb, v(x, -1.6, 13.4), Kind::Weld, Line::None); }
    let s = b.part("Thrust strut", Style::Frame, Bay::Press, Mat::Paint, iron, vec![block(v(0.12, 0.12, 0.22), v(-0.9, 0.0, 0.0)), block(v(0.12, 0.12, 0.22), v(0.9, 0.0, 0.0)), block(v(0.8, 0.1, 0.1), ZERO)], v(-2.6, 0.6, 13.3), QI);
    b.join(s, back, v(-3.0, 0.8, 13.1)); b.join(s, pl, v(-2.2, 0.8, 13.5));
    let big = b.rod("Main engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(-2.6, -0.2, 13.74), v(-2.6, -0.2, 16.6), 1.1, 1.1);
    for x in [-1.0f32, 1.0] { b.join(big, pl, v(-2.6 + x * 0.95, -0.2, 13.9)); }
    let bell = b.bell("Engine bell", v(-2.6, -0.2, 16.62), v(-2.6, -0.2, 18.5), 0.66, 1.3);
    b.join(bell, big, v(-2.6, 1.0, 16.6));
    let py = b.bx("Engine pylon", Style::Pylon, Bay::Press, Mat::Paint, white, v(3.4, -1.46, 13.45), v(0.16, 0.45, 0.32));
    b.join(py, tb, v(3.9, -1.9, 13.3));
    let small = b.rod("Trim engine", Style::Engine, Bay::Workshop, Mat::Steel, c(0x5d6e5c), v(3.4, -0.5, 13.1), v(3.4, -0.5, 14.9), 0.48, 0.48);
    b.join(small, py, v(3.8, -1.0, 13.45));
    let bell = b.bell("Engine bell", v(3.4, -0.5, 14.92), v(3.4, -0.5, 16.0), 0.28, 0.6);
    b.join(bell, small, v(3.4, 0.2, 14.9));

    // ---- furnaces ----
    // middle to flat, and the bath inside: across, deep, taps
    let shell = [(0.82f32, 0.42f32, 1.38f32, 3.0f32), (0.74, 0.36, 1.26, 2.0), (0.70, 0.35, 1.34, 2.0), (0.66, 0.34, 1.40, 2.0), (0.80, 0.44, 1.25, 3.0)];
    let metal = ["ALUMINIUM", "COPPER", "ALUMINIUM", "STEEL", "NICKEL"];
    let glow = [c(0xb9bdc2), c(0xa8623c), c(0xb9bdc2), c(0x8f959b), c(0xbdb7a4)];
    let digit = ["1", "2", "3", "4", "5"];
    let (cy, hy) = (0.3f32, 0.95f32);
    let mut fur = vec![];
    let mut cradle = vec![];
    let mut burner = vec![];
    for (n, z) in ROW.into_iter().enumerate() {
        let r = shell[n].0;
        let up = r + 0.075;
        let k = b.part("Furnace cradle", Style::Cradle, Bay::Press, Mat::Dark, soot, vec![block(v(0.55, 0.07, up + 0.06), v(0.0, 0.0, 0.0)), block(v(0.34, 0.84, 0.06), v(0.0, 0.91, up)), block(v(0.34, 0.84, 0.06), v(0.0, 0.91, -up))], v(FX, -2.07, z), QI);
        for x in [-1.0f32, 1.0] { b.join(k, row[n], v(FX + x * 0.4, -2.0, z + 0.45 * x)); }
        let f = b.part("Furnace", Style::Crucible, Bay::Workshop, Mat::Dark, if n % 2 == 0 { orange } else { dull }, drum(r, hy), v(FX, cy, z), QI);
        b.label(f, digit[n]);
        b.role(f, Role::Vessel);
        for s in [-1.0f32, 1.0] { b.join(f, k, v(FX, 0.1, z + s * (r + 0.5))); }
        let l = b.part("Furnace lid", Style::Lid, Bay::Press, Mat::Dark, soot, vec![Prim::new(Form::Cone(r + 0.08, r * 0.7), v(r + 0.08, r + 0.08, 0.13))], v(FX, 1.39, z), Q::frame(Y, Z));
        for s in [-1.0f32, 1.0] { b.join(l, f, v(FX - 0.35, 1.3, z + s * (r + 0.6))); }
        let h = b.rod("Charge chute", Style::Pylon, Bay::Press, Mat::Steel, steel, v(FX, 1.54, z), v(FX, 2.94, z), 0.3, 0.38);
        b.join(h, l, v(FX + 0.8, 1.6, z)); b.join(h, belts[n], v(FX + 0.8, 2.8, z + 0.3));
        // out of the back, up past the gallery, and a T across the top
        let top = [4.7f32, 5.5, 5.0, 5.8, 5.2][n];
        let lean = [0.0f32, 0.25, -0.1, 0.3, 0.1][n];
        let (p0, p1, p2) = (v(FX - r - 0.02, 0.85, z), v(-5.3, 1.05, z), v(-5.3 - lean, top, z));
        let m = (p0 + p2) * 0.5;
        let tube = |p: V3, q: V3, r: f32| Prim::new(Form::Cone(r, r), v(r, r, (q - p).len() * 0.5)).at((p + q) * 0.5 - m, Q::frame(q - p, Y));
        let fl = b.part("Flue", Style::Flue, Bay::Press, Mat::Rust, iron, vec![tube(p0, p1, 0.2), tube(p1, p2, 0.22), tube(p2 - X * 0.75, p2 + X * 0.75, 0.24), bar(v(-5.2, 3.05, z), v(FX - 0.5, 3.05, z), 0.05, 0.05, m)], m, QI);
        b.join_as(fl, f, v(p0.x, 1.3, z + 0.2), Kind::Collar, Line::None);
        b.join(fl, belts[n], v(FX - 0.6, 2.7, z + 0.2));
        // burner: a cup under the furnace on its own foot, with a stub towards the alley
        let bn = b.part(["Burner 1", "Burner 2", "Burner 3", "Burner 4", "Burner 5"][n], Style::Burner, Bay::Workshop, Mat::Steel, steel, vec![Prim::new(Form::Cone(0.22, 0.42), v(0.42, 0.42, 0.2)).at(v(0.0, 0.2, 0.0), Q::frame(Y, Z)), block(v(0.1, 0.38, 0.1), v(0.0, -0.36, 0.0)), Prim::new(Form::Cone(0.08, 0.08), v(0.08, 0.08, 0.3)).at(v(0.42, 0.1, 0.0), Q::frame(X, Y))], v(FX, -1.24, z), QI);
        b.role(bn, Role::FuelLine);
        b.parts[bn].content = 1.0;
        for x in [-0.5f32, 0.5] { b.join(bn, k, v(FX + x, -1.8, z)); }
        fur.push(f); cradle.push(k); burner.push(bn);
        let (_, d, deep, taps) = shell[n];
        let (vol, sur) = (std::f32::consts::PI * d * d * 0.25 * deep, std::f32::consts::PI * d * (d * 0.5 + deep));
        b.melts.push(Melt::vessel(f, taps * crate::melt::TAP, vol, sur, vec![bn]));
    }
    // moulds: two in each rack, one under the ramp, one inside the burner room, behind its brick wall
    let sand = c(0x8a7352);
    for (n, z) in ROW.into_iter().enumerate() {
        for y in [LOW, HIGH] { let m = mould(&mut b, v(2.4, y, z), -X, metal[n], glow[n], sand); b.join(m, shelf[n], v(2.8, if y < 0.3 { 0.1 } else { 0.5 }, z + 0.3)); }
    }
    let ahead = mould(&mut b, v(FX, 0.3, -7.2), Z, metal[0], glow[0], sand);
    let s = beam(&mut b, "Mould stand", iron, v(FX, -1.1, -7.4), v(0.13, 1.04, 0.13));
    b.join(s, mid[1], v(FX + 0.4, -2.1, -7.4)); b.join(s, ahead, v(FX + 0.4, -0.06, -7.4));
    let astern = mould(&mut b, v(FX, 0.3, 12.64), -Z, metal[4], glow[4], sand);
    for y in [-0.5f32, 1.1] { b.join(astern, back, v(FX, y, 12.8)); }
    // the belt motor hangs under the ramp, in line with furnace 1
    let mt = b.part("Belt motor", Style::Motor, Bay::Press, Mat::Paint, dull, vec![block(v(0.46, 0.42, 0.3), ZERO), block(v(0.05, 1.0, 0.09), v(0.41, 1.35, 0.0)), block(v(0.05, 1.0, 0.09), v(-0.41, 1.35, 0.0))], v(FX, 0.3, -6.35), QI);
    for x in [-1.0f32, 1.0] { b.join(mt, ramp, v(FX + x * 0.9, 2.5, -6.5)); }
    // the reject bin hangs from the hoist on a yoke wide enough to pour through
    let tr = b.bx("Hoist trolley", Style::Winch, Bay::Workshop, Mat::Paint, orange, v(0.6, 3.18, ROW[0]), v(0.22, 0.11, 0.24));
    b.join(tr, rail[0], v(1.1, 3.3, ROW[0]));
    let (bh, by) = (v(0.42, 0.4, 0.5), LOW);
    let mut p = vec![block(v(bh.x, 0.04, bh.z), v(0.0, -bh.y, 0.0))];
    for s in [-1.0f32, 1.0] {
        p.push(block(v(0.04, bh.y, bh.z), v(s * bh.x, 0.0, 0.0)));
        p.push(block(v(bh.x, bh.y, 0.04), v(0.0, 0.0, s * bh.z)));
        p.push(bar(v(0.0, 0.2, s * 0.57), v(0.0, 2.2, s * 0.57), 0.04, 0.04, ZERO));
        p.push(bar(v(0.0, 2.2, s * 0.57), v(0.0, 3.14, s * 0.06), 0.04, 0.04, ZERO));
    }
    let bin = b.part("Reject bin", Style::Bin, Bay::Press, Mat::Paint, white, p, v(0.6, by, ROW[0]), QI);
    b.label(bin, "REJECT");
    b.join_as(bin, tr, v(0.9, 3.0, ROW[0]), Kind::Latch, Line::None);

    // ---- fuel ----
    let brass = c(0xa9873f);
    let fuel = |b: &mut Builder, name, pts: &[V3], r: f32| b.run(name, Role::FuelLine, pts, r, brass);
    // both tanks into one riser, down the outside of the burner room to a header along its foot
    let (rz, hz, hyy) = (8.72f32, 9.3f32, -1.75f32);
    let riser = fuel(&mut b, "Fuel riser", &[v(-1.0, 2.35, 9.85), v(FX, 2.35, 9.85), v(FX, 2.35, rz), v(FX, hyy, rz), v(FX, hyy, hz)], 0.1);
    let rp = b.parts[riser].pos;
    b.parts[riser].prims.push(block(v(0.46, 0.42, 0.03), v(FX, 0.3, rz - 0.13) - rp));
    b.parts[riser].prims.push(bar(v(FX, 1.3, rz), v(FX, 1.3, 9.51), 0.05, 0.05, rp));
    refit(&mut b, riser);
    b.join(riser, front, v(FX + 0.6, 1.3, 9.2));
    let header = fuel(&mut b, "Fuel header", &[v(FX + 0.24, hyy, hz), v(1.0, hyy, hz)], 0.1);
    b.seam(header, riser, v(FX + 0.17, hyy, hz), Y, -Z, X, v(0.18, 0.18, 0.13), Kind::Collar, Line::Fuel, false);
    for x in [-1.5f32, 0.6] { b.join(header, front, v(x, -1.5, 9.5)); }
    for (k, (x, z)) in [(-3.1f32, 10.1f32), (-1.25, 10.25)].into_iter().enumerate() {
        let i = wheel(&mut b, "Tank valve", red, v(x, 2.35, z), v(0.16, 0.18, if k == 0 { 0.16 } else { 0.28 }));
        b.role(i, Role::FuelValve); b.role(tanks[k], Role::Tank);
        b.join_as(i, tanks[k], v(x, 2.8, z + 0.3), Kind::Collar, Line::Fuel);
        b.join_as(i, riser, v(x, 2.8, 9.95), Kind::Collar, Line::Fuel);
    }
    let purge = b.bx("Purge port", Style::Pump, Bay::Workshop, Mat::Paint, brass, v(-2.1, hyy, 9.0), v(0.2, 0.2, 0.18));
    b.role(purge, Role::Purge);
    b.join_as(purge, header, v(-2.1, -1.4, 9.2), Kind::Collar, Line::Fuel);
    // the arms: gap, lane on the floor, x of the plate, furnace it stands in front of, middle and half height of the plate
    let arms = [(-3.0f32, 0.9f32, -1.3f32, 1usize, HIGH, 0.42f32), (-0.2, 0.45, -1.3, 2, 0.3, 0.86), (2.6, 0.0, -1.3, 3, LOW, 0.42), (5.1, -0.45, -1.0, 4, LOW, 0.42), (5.72, -0.9, -1.5, 3, HIGH, 0.42)];
    for (n, (gz, lane, ax, who, py, ph)) in arms.into_iter().enumerate() {
        let vb = wheel(&mut b, ["Burner valve 1", "Burner valve 2", "Burner valve 3", "Burner valve 4", "Burner valve 5"][n], red, v(lane, hyy, 9.02), v(0.13, 0.15, 0.17));
        // a number tag stands up behind the wheel, to be read from the alley
        b.parts[vb].prims.push(bar(v(0.0, 0.1, 0.15), v(0.0, 0.46, 0.225), 0.03, 0.02, ZERO));
        b.parts[vb].prims.push(block(v(0.14, 0.14, 0.012), v(0.0, 0.56, 0.235)));
        refit(&mut b, vb);
        b.role(vb, Role::FuelValve);
        b.label(vb, digit[n]);
        b.join_as(vb, header, v(lane, -1.3, 9.2), Kind::Collar, Line::Fuel);
        let fy = -2.05f32;
        let pipe = fuel(&mut b, ["Fuel pipe 1", "Fuel pipe 2", "Fuel pipe 3", "Fuel pipe 4", "Fuel pipe 5"][n], &[v(lane, hyy, 8.8), v(lane, fy, 8.45), v(lane, fy, gz), v(ax + 0.24, fy, gz)], 0.07);
        b.label(pipe, digit[n]);
        b.join_as(pipe, vb, v(lane, -1.3, 8.8), Kind::Collar, Line::Fuel);
        for (r, &z) in ROW.iter().enumerate() { if z > gz && (r + n) % 2 == 0 || z == ROW[4] { b.join(pipe, row[r], v(lane, -1.7, z)); } }
        // the arm: up from the floor, a branch to its burner, and a plate square to the neighbour's pour
        let z1 = ROW[who];
        let s = (z1 - gz).signum();
        let foot = v(ax, fy, gz);
        let m = v(ax, py, z1 - s * 0.3);
        let rod = |p: V3, q: V3, r: f32| { let d = q - p; Prim::new(Form::Cone(r, r), v(r, r, d.len() * 0.5 + r * 0.6)).at((p + q) * 0.5 - m, Q::frame(d, Y)) };
        let inlet = v(FX + 0.8, -1.14, ROW[n]);
        let knee = v(ax, -1.45, gz);
        let mut p = vec![block(v(0.03, ph, 0.46), v(0.0, 0.0, s * 0.3)), rod(v(ax + 0.16, fy, gz), foot, 0.075), rod(foot, v(ax, py, gz), 0.075), rod(v(ax, py, gz), v(ax, py, z1 - s * 0.36), 0.075), rod(knee, inlet, 0.06)];
        p.push(block(v((ax + 1.8) * 0.5, 0.05, 0.09), v((ax - 1.8) * 0.5, -1.82, gz) - m));
        let arm = b.part(["Fuel arm 1", "Fuel arm 2", "Fuel arm 3", "Fuel arm 4", "Fuel arm 5"][n], Style::Arm, Bay::Workshop, Mat::Steel, if n % 2 == 0 { orange } else { white }, p, m, QI);
        b.role(arm, Role::FuelLine);
        b.parts[arm].content = 1.0;
        b.label(arm, digit[n]);
        b.join_as(arm, pipe, v(ax + 0.2, -1.75, gz), Kind::Collar, Line::Fuel);
        b.join_as(arm, burner[n], v(FX + 0.75, -0.8, ROW[n]), Kind::Collar, Line::Fuel);
        b.join(arm, kerb[half(gz)], v(-1.85, -1.5, gz));
    }
    // ---- two more lines with no burner on them, so they have to be pumped out ----
    // the engines' own tank, over the stern
    let (ex, ez) = (0.1f32, 14.1f32);
    b.role(tanks[2], Role::Tank);
    let i = wheel(&mut b, "Engine valve", red, v(ex, 2.38, 12.95), v(0.16, 0.18, 0.16));
    b.role(i, Role::FuelValve); b.label(i, "E");
    b.join_as(i, tanks[2], v(ex, 2.8, 12.6), Kind::Collar, Line::Fuel);
    let pipe = fuel(&mut b, "Engine pipe", &[v(ex, 2.38, 13.26), v(ex, 2.38, ez), v(ex, -0.5, ez), v(-1.4, -0.5, ez)], 0.09);
    b.label(pipe, "E");
    let m = b.parts[pipe].pos;
    b.parts[pipe].prims.push(bar(v(ex, 1.0, 13.12), v(ex, 1.0, ez), 0.05, 0.05, m));
    refit(&mut b, pipe);
    b.join_as(pipe, i, v(ex, 2.8, 13.2), Kind::Collar, Line::Fuel);
    b.join(pipe, back, v(ex + 0.4, 1.2, 13.1));
    b.join_as(pipe, big, v(-1.4, -0.2, ez), Kind::Collar, Line::Fuel);
    let trim = fuel(&mut b, "Trim pipe", &[v(ex + 0.22, -0.5, ez), v(2.88, -0.5, ez)], 0.07);
    b.label(trim, "E");
    b.join_as(trim, pipe, v(ex + 0.15, -0.2, ez), Kind::Collar, Line::Fuel);
    b.join_as(trim, small, v(2.9, -0.2, ez), Kind::Collar, Line::Fuel);
    let i = b.bx("Engine purge port", Style::Pump, Bay::Workshop, Mat::Paint, brass, v(ex, -0.86, ez), v(0.2, 0.2, 0.18));
    b.role(i, Role::Purge);
    b.join_as(i, pipe, v(ex + 0.2, -0.6, ez), Kind::Collar, Line::Fuel);
    // the crew were still draining the satellite when they stopped
    b.role(sat, Role::Tank);
    let at = b.parts[sat].pos;
    let down = q.mul(Q::axis(Z, std::f32::consts::PI));
    let vp = at + q.rot(v(0.0, -0.92, 0.2));
    let i = b.part("Satellite valve", Style::Wheel, Bay::Workshop, Mat::Paint, red, vec![block(v(0.19, 0.05, 0.19), v(0.0, 0.46, 0.0)), block(v(0.045, 0.2, 0.045), v(0.0, 0.26, 0.0)), block(v(0.15, 0.17, 0.15), ZERO)], vp, down);
    b.role(i, Role::FuelValve); b.label(i, "S");
    b.join_as(i, sat, at + q.rot(v(0.0, -0.7, 0.5)), Kind::Collar, Line::Fuel);
    let (p0, end) = (vp + q.rot(v(0.0, 0.0, 0.18)), v(FX + 0.3, -1.12, -13.5));
    let hose = fuel(&mut b, "Drain pipe", &[p0, p0 + q.rot(v(0.0, 0.0, 0.2)), end + v(0.0, 0.0, -0.05), end + v(0.0, 0.0, 0.25)], 0.07);
    b.label(hose, "S");
    b.join_as(hose, i, p0 + Y * 0.2, Kind::Collar, Line::Fuel);
    b.join(hose, frames[1], v(FX + 0.6, -1.2, -13.4));
    let i = b.bx("Drain purge port", Style::Pump, Bay::Workshop, Mat::Paint, brass, v(FX + 0.3, -0.8, -13.36), v(0.18, 0.18, 0.18));
    b.role(i, Role::Purge);
    b.join_as(i, hose, v(FX + 0.4, -1.05, -13.3), Kind::Collar, Line::Fuel);
    let _ = (posts, cradle, fur);
    for p in &mut b.parts { match p.name { "Strip curtain" => p.style = Style::Curtain, "Firebrick wall" => p.style = Style::Brick, _ => {} } }
    b.finish(6, v(12.5, 4.5, -23.0))
}
