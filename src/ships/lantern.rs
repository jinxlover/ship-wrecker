//! Patient Lantern, a buoy tender: an open deck of racks with marker lamps standing through it, a launch track down the
//! middle, a small bow house in front and a lamp workshop with a glass wheelhouse behind.
use super::*;
use std::f32::consts::{PI, TAU};

pub fn build(mut b: Builder) -> Ship {
    let (lead, buff, ox, ink, brass, red, green, slate, steel) = (c(0xc9c5b6), c(0xb39a68), c(0x6b2a22), c(0x24272a), c(0xa9873f), c(0x9c2f24), c(0x2f6a49), c(0x4d5557), c(0x868e92));
    let stick = |p: V3, q: V3, w: f32, m: V3| Prim::new(Form::Box, v(w, w, (q - p).len() * 0.5)).at((p + q) * 0.5 - m, Q::frame(q - p, Y));
    let ky = -1.85f32;

    // ---- workshop hull: tumblehome sides, everything between bulkheads ----
    let o: Outline = vec![(0.45, 1.0), (0.92, 0.6), (1.0, -0.45), (0.62, -1.0), (-0.62, -1.0), (-1.0, -0.45), (-0.92, 0.6), (-0.45, 1.0)];
    let st = [Station(3.2, 3.3, 2.3, 0.15), Station(6.2, 3.3, 2.3, 0.15), Station(9.2, 3.3, 2.3, 0.15), Station(11.9, 3.3, 2.3, 0.15), Station(14.6, 2.6, 1.9, 0.15)];
    let shop = b.room("lamp workshop", v(-3.1, -2.0, 3.28), v(3.1, 2.3, 9.12), 0.0);
    let cabin = b.room("crew cabin", v(-3.1, -2.0, 9.28), v(3.1, 2.3, 11.82), 0.0);
    let eng = b.room("engine room", v(-3.0, -2.0, 11.98), v(3.0, 2.3, 14.5), 0.0);
    let wall = c(0x55604f);
    let (d_front, d_in) = ((1.55f32, 0.65f32, -0.1f32, 1.8f32), (0.0f32, 0.65f32, -1.5f32, 0.45f32));
    let w0 = b.bulkhead("Workshop bulkhead", st[0], &o, 0.0, 0.14, buff, Some(d_front));
    let f1 = b.ring(st[1], &o, 0.15, slate);
    let w2 = b.bulkhead("Bulkhead", st[2], &o, 0.15, 0.14, wall, Some(d_in));
    let w3 = b.bulkhead("Bulkhead", st[3], &o, 0.15, 0.14, wall, Some(d_in));
    let w4 = b.bulkhead("Stern plate", st[4], &o, 0.0, 0.16, buff, None);
    b.label(w0, "KEEP LAMPS LIT");
    b.label(w4, "STERN LIGHT LIVE");
    b.parts[w0].rooms = [shop, NOROOM];
    b.parts[w2].rooms = [shop, cabin];
    b.parts[w3].rooms = [cabin, eng];
    b.parts[w4].rooms = [eng, NOROOM];
    // facets clockwise from the upper right: 1 and 5 are the sides, 3 the belly, 7 the roof
    let sk = b.loft(&st, &o, &[w0, f1, w2, w3, w4], &[shop, shop, cabin, eng], |s, i| match (s, i) {
        (1, 7) => None,
        (0, 6) | (1, 6) | (0, 0) => glazed("Workshop window"),
        (0, 5) | (1, 1) => Some(Skin { label: "PATIENT", ..skin("Side plate", lead).unwrap() }),
        (1, 5) | (0, 1) => Some(Skin { label: "LANTERN", ..skin("Side plate", lead).unwrap() }),
        (2, 5) | (2, 1) => Some(Skin { label: "ORROW LIGHTS TRUST", ..skin("Side plate", lead).unwrap() }),
        (3, 1) | (3, 5) => skin("Tail side", buff),
        (_, 3) => skin("Belly plate", ink),
        (_, 2) | (_, 4) => skin("Bilge plate", ink),
        (_, 7) => skin("Roof plate", buff),
        _ => skin("Shoulder plate", buff),
    });
    let dr = b.door("Workshop door", w0, d_front, 1.0, -1.0, [shop, NOROOM], ox);
    b.label(dr, "WORKSHOP BREAKER");
    b.door("Cabin door", w2, d_in, 1.0, 1.0, [shop, cabin], ox);
    let ed = b.door("Engine room door", w3, d_in, 1.0, 1.0, [cabin, eng], ox);
    b.label(ed, "STERN LIGHT LIVE");

    // ---- keel ----
    let kb = |b: &mut Builder, z0: f32, z1: f32| b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Paint, ink, v(0.0, ky, (z0 + z1) * 0.5), v(0.26, 0.15, (z1 - z0) * 0.5));
    let k = [kb(&mut b, -13.0, -5.31), kb(&mut b, -5.29, 3.12), kb(&mut b, 3.28, 6.19), kb(&mut b, 6.21, 9.12), kb(&mut b, 9.28, 11.82), kb(&mut b, 11.98, 14.2)];
    b.parts[k[1]].anchor = true;
    b.join_as(k[0], k[1], v(0.0, -0.9, -5.3), Kind::Weld, Line::None);
    b.join_as(k[1], w0, v(0.9, ky + 0.1, 2.9), Kind::Weld, Line::None);
    for (i, w, z) in [(2usize, w0, 3.7f32), (2, f1, 5.8), (3, f1, 6.6), (3, w2, 8.7), (4, w2, 9.7), (4, w3, 11.4), (5, w3, 12.4)] { b.join(k[i], w, v(if i % 2 == 0 { 0.9 } else { -0.9 }, -1.8, z)); }

    // ---- rack deck: cross frames with webs down to the keel, beams between them, a walkway down the middle ----
    let fz = [-12.9f32, -9.1, -5.3, -1.5, 2.95];
    let (xi, xo, ry) = (1.9f32, 4.1f32, -0.3f32);
    let mut fr = vec![];
    for (n, z) in fz.into_iter().enumerate() {
        let m = v(0.0, ry, z);
        let mut p = vec![Prim::new(Form::Box, v(xo + 0.12, 0.12, 0.13))];
        for s in [1.0f32, -1.0] { p.push(stick(v(s * 3.75, ry - 0.16, z), v(s * 0.33, ky + 0.1, z), 0.09, m)); }
        p.push(stick(v(0.0, ry - 0.12, z), v(0.0, ky + 0.16, z), 0.09, m));
        let f = b.part("Cross frame", Style::Frame, Bay::Press, Mat::Steel, ox, p, m, QI);
        b.join_as(f, k[(n > 1) as usize], v(0.8, -1.2, z + if n == 4 { -0.5 } else { 0.5 }), Kind::Weld, Line::None);
        if n == 4 { for s in [1.0f32, -1.0] { b.join_as(f, w0, v(s * 2.6, 0.3, 2.7), Kind::Weld, Line::None); } }
        fr.push(f);
    }
    let mut beams = vec![];
    for n in 0..4 {
        let (z0, z1) = (fz[n] + 0.14, fz[n + 1] - 0.14);
        let mut row = vec![];
        for x in [xi, xo, -xi, -xo] {
            let i = b.bx("Rack beam", Style::Beam, Bay::Press, Mat::Paint, ox, v(x, ry, (z0 + z1) * 0.5), v(0.1, 0.12, (z1 - z0) * 0.5));
            b.join(i, fr[n], v(x, 0.4, z0));
            b.join(i, fr[n + 1], v(x, 0.4, z1));
            row.push(i);
        }
        beams.push(row);
        let w = b.bx("Walkway", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, -0.13, (z0 + z1) * 0.5), v(1.0, 0.045, (z1 - z0) * 0.5 + 0.05));
        b.join(w, fr[n], v(0.35, 0.5, z0 + 0.1));
        b.join(w, fr[n + 1], v(-0.35, 0.5, z1 - 0.1));
    }

    // ---- lamps in their racks ----
    let xr = 3.0f32;
    let collar = |b: &mut Builder, beams: &[usize], s: f32, z: f32| {
        let mut p: Vec<Prim> = [-0.45f32, 0.45].into_iter().map(|d| Prim::new(Form::Box, v(0.98, 0.07, 0.08)).at(v(0.0, 0.0, d), QI)).collect();
        for d in [-0.45f32, 0.45] { p.push(Prim::new(Form::Box, v(0.08, 0.07, 0.36)).at(v(d, 0.0, 0.0), QI)); }
        let i = b.part("Rack collar", Style::Frame, Bay::Press, Mat::Steel, brass, p, v(s * xr, ry, z), QI);
        let r = if s > 0.0 { 0 } else { 2 };
        b.join(i, beams[r], v(s * 2.1, 0.3, z + 0.45));
        b.join(i, beams[r + 1], v(s * 3.9, 0.3, z - 0.45));
        i
    };
    let weight = |b: &mut Builder, s: f32, lo: V3, hi: V3| {
        // port marks are cans, starboard marks are cones, so the shape tells them apart as well as the colour
        let (r0, r1) = if s > 0.0 { (0.2, 0.56) } else { (0.5, 0.5) };
        b.rod("Lamp weight", Style::Weight, Bay::Press, Mat::Paint, if s > 0.0 { green } else { red }, lo, hi, r0, r1)
    };
    let frame = |b: &mut Builder, at: V3, rot: Q| {
        let mut p = vec![Prim::new(Form::Cone(0.36, 0.36), v(0.36, 0.36, 0.04)).at(v(0.0, 0.0, -0.53), QI), Prim::new(Form::Cone(0.36, 0.36), v(0.36, 0.36, 0.04)).at(v(0.0, 0.0, 0.53), QI)];
        for a in 0..4 { let t = (a as f32 + 0.5) * TAU / 4.0; p.push(Prim::new(Form::Box, v(0.03, 0.03, 0.5)).at(v(t.cos() * 0.28, t.sin() * 0.28, 0.0), QI)); }
        b.part("Lamp frame", Style::LampFrame, Bay::Press, Mat::Steel, lead, p, at, rot)
    };
    let up = Q::frame(Y, Z);
    let lens = |b: &mut Builder, p: V3| b.ball("Lamp lens", Style::Lens, Bay::Vault, Mat::Glass, brass, p, v(0.48, 0.5, 0.48));
    let mut coils = vec![];
    for (n, z) in [-11.0f32, -7.2, -3.4].into_iter().enumerate() {
        for s in [1.0f32, -1.0] {
            let c0 = collar(&mut b, &beams[n], s, z);
            let w = weight(&mut b, s, v(s * xr, -2.2, z), v(s * xr, ry - 0.08, z));
            for d in [-1.0f32, 1.0] { b.join(w, c0, v(s * xr, -0.7, z + d)); }
            let q = b.rod("Flash coil", Style::FlashCoil, Bay::Workshop, Mat::Copper, if s > 0.0 { green } else { red }, v(s * xr, ry + 0.08, z), v(s * xr, 1.18, z), 0.5, 0.5);
            b.role(q, Role::Coil);
            for d in [-1.0f32, 1.0] { b.join_as(q, c0, v(s * xr + d * 0.2, 0.1, z + d), Kind::Latch, Line::None); }
            let f = frame(&mut b, v(s * xr, 1.77, z), up);
            b.join(f, q, v(s * (xr + 0.8), 1.3, z));
            let l = lens(&mut b, v(s * xr, 2.83, z));
            b.join(l, f, v(s * (xr + 0.8), 2.4, z));
            coils.push((q, s, z, n));
        }
    }
    // the aft racks: a spare weight to starboard, the crane to port
    let spare = collar(&mut b, &beams[3], 1.0, 0.7);
    let w = weight(&mut b, 1.0, v(xr, 1.6, 0.7), v(xr, ry + 0.08, 0.7));
    for d in [-1.0f32, 1.0] { b.join(w, spare, v(xr, 0.1, 0.7 + d)); }
    let step = collar(&mut b, &beams[3], -1.0, 0.7);

    // ---- bow house, on a stem that rises from the keel: a battery room, and a fore peak ahead of it ----
    let oh = chamfered(0.7, 0.7);
    let sh = [Station(-17.4, 1.35, 0.8, 0.1), Station(-15.0, 2.2, 1.2, 0.2), Station(-13.1, 2.4, 1.25, 0.25)];
    let peak = b.room("fore peak", v(-2.1, -0.95, -17.3), v(2.1, 1.35, -15.08), 0.0);
    let bow = b.room("bow house", v(-2.3, -0.95, -14.92), v(2.3, 1.45, -13.18), 0.0);
    let nose = b.bulkhead("Nose plate", sh[0], &oh, 0.0, 0.16, lead, None);
    let hr = b.bulkhead("Inner bulkhead", sh[1], &oh, 0.12, 0.14, c(0x7a3524), None);
    let hw = b.bulkhead("Bow house bulkhead", sh[2], &oh, 0.0, 0.14, lead, None);
    b.label(hw, "BOTH ENDS LIVE");
    b.label(hr, "FORE PEAK");
    b.parts[nose].rooms = [peak, NOROOM];
    b.parts[hr].rooms = [bow, peak];
    b.parts[hw].rooms = [bow, NOROOM];
    let hs = b.loft(&sh, &oh, &[nose, hr, hw], &[peak, bow], |s, i| match (s, i) {
        (1, 1) => None,
        (0, 1) | (0, 5) => skin("Side plate", lead),
        (_, 5) => Some(Skin { label: "ORROW", ..skin("Side plate", lead).unwrap() }),
        (_, 7) => skin("Roof plate", buff),
        (_, 0) | (_, 6) => skin("Shoulder plate", buff),
        (_, 3) => skin("Belly plate", ink),
        _ => skin("Bilge plate", ink),
    });
    // the battery room is welded along every edge, not only at its ends
    for i in 2..8usize { let (p, q) = (hs[1][i].unwrap(), hs[1][(i + 1) % 8].unwrap()); let u = oh[(i + 1) % 8]; for z in [-14.5f32, -13.6] { b.join_as(p, q, v(u.0 * 3.0, 0.2 + u.1 * 1.7, z), Kind::Weld, Line::None); } }
    for s in [1.0f32, -1.0] { b.join_as(hw, fr[0], v(s * 1.7, 0.5, -12.8), Kind::Weld, Line::None); }
    let stem = b.beam("Bow stem", Style::Beam, Bay::Press, Mat::Paint, ink, v(0.0, ky, -13.0), v(0.0, -0.93, -17.05), 0.2, 0.13);
    b.join_as(stem, k[0], v(0.0, -1.2, -12.8), Kind::Weld, Line::None);
    b.join(stem, hs[0][3].unwrap(), v(0.9, -1.2, -16.4));
    // the hatch: a plain plate held shut by one bar across it, pulled tight at both ends. Its fore latch
    // can only be seen from the fore end of the porch
    let hp = |s: &Station, u: (f32, f32)| v(u.0 * s.1, s.3 + u.1 * s.2, s.0);
    let q = [hp(&sh[1], oh[1]), hp(&sh[1], oh[2]), hp(&sh[2], oh[2]), hp(&sh[2], oh[1])];
    let hatch = b.panel(skin("Bow hatch", ox).unwrap(), q, X, 0.12, 0.05);
    b.label(hatch, "UNDER LOAD");
    // two heavy ribs along it: too stiff to split, so the bar is the only way to open it
    let hh = b.parts[hatch].half;
    for x in [-0.72f32, 0.72] { b.parts[hatch].prims.push(Prim::new(Form::Box, v(0.06, 0.045, hh.z * 0.94)).at(v(x * hh.x, hh.y + 0.035, 0.0), QI)); }
    b.parts[hatch].rooms = [bow, NOROOM];
    let (ba, bz) = (v(2.54, 0.22, -12.98), v(2.27, 0.22, -15.52));
    let (bm, br) = ((ba + bz) * 0.5, Q::frame(bz - ba, Y));
    let bar = b.part("Storm bar", Style::Beam, Bay::Press, Mat::Steel, brass, vec![Prim::new(Form::Box, v(0.1, 0.13, (bz - ba).len() * 0.5)), Prim::new(Form::Box, v(0.28, 0.14, 0.05)).at(br.inv(v(2.66, 0.22, -15.24) - bm), QI)], bm, br);
    // two cheeks on the hull cover the fore latch from aft. The bar lies in the slot between them
    let ck = v(2.5, 0.22, -15.24);
    let cheek = b.part("Latch guard", Style::Frame, Bay::Press, Mat::Steel, ox, vec![Prim::new(Form::Box, v(0.42, 0.3, 0.06)).at(v(0.0, 0.42, 0.0), QI), Prim::new(Form::Box, v(0.42, 0.3, 0.06)).at(v(0.0, -0.42, 0.0), QI)], ck, QI);
    for u in [0.5f32, -0.5] { b.join_as(cheek, hs[0][1].unwrap(), v(2.1, 0.22 + u, -14.9), Kind::Weld, Line::None); }
    b.join_as(bar, hw, v(2.7, 0.5, -12.9), Kind::Latch, Line::None);
    b.seam(bar, hs[0][1].unwrap(), v(2.12, 0.22, -15.52), Y, -Z, X, v(0.28, 0.17, 0.17), Kind::Latch, Line::None, false);
    b.join(bar, hatch, v(2.6, 0.75, -13.7));
    // the porch over it: open only aft, beside the foremost lamp
    let ph = |z: f32, up: f32| { let (a, c, k) = if z < -15.0 { (&sh[0], &sh[1], (z + 17.4) / 2.4) } else { (&sh[1], &sh[2], (z + 15.0) / 1.9) }; v(mix(a.1, c.1, k) + 0.06, mix(a.3 + up * 0.7 * a.2, c.3 + up * 0.7 * c.2, k) + up * 0.16, z) };
    let (px, pt, pb, pf, pa) = (4.6f32, 1.62f32, -0.86f32, -16.6f32, -13.12f32);
    let porch = |b: &mut Builder, label, tint, q: [V3; 4], out: V3| { let i = b.panel(skin("Porch plate", tint).unwrap(), q, out, 0.1, 0.03); b.label(i, label); i };
    let side = porch(&mut b, "BOW BREAKER", lead, [v(px, pt, pf - 0.12), v(px, pb, pf - 0.12), v(px, pb, pa), v(px, pt, pa)], X);
    let top = porch(&mut b, "", lead, [ph(-17.15, 1.0), v(px - 0.1, pt, pf), v(px - 0.1, pt, pa), ph(pa, 1.0)], Y);
    let foot = porch(&mut b, "", ink, [v(px - 0.1, pb, pf), ph(-17.15, -1.0), ph(pa, -1.0), v(px - 0.1, pb, pa)], -Y);
    let end = porch(&mut b, "ORROW LIGHTS TRUST", ox, [ph(-17.32, 1.0) + v(-0.16, 0.42, 0.0), ph(-17.32, -1.0) - v(0.16, 0.42, 0.0), v(px + 0.05, pb - 0.12, pf - 0.18), v(px + 0.05, pt + 0.12, pf - 0.18)], -Z);
    // rubber fenders where the bow comes up against a lamp or a dock
    for x in [1.66f32, 4.42] {
        let f = b.bx("Bow fender", Style::Fender, Bay::Press, Mat::Rubber, ink, v(x, 0.38, mix(-17.62, -17.06, (x - 1.4) / 3.2) - 0.14), v(0.17, 0.95, 0.16));
        b.join(f, end, v(x + if x < 3.0 { 0.2 } else { -0.2 }, 0.9, -17.4));
    }
    for z in [-15.5f32, -13.7] { b.join(side, top, v(4.9, 1.8, z)); b.join(side, foot, v(4.9, -1.2, z)); }
    b.join(side, end, v(4.9, 0.7, -16.7));
    b.join(side, end, v(4.9, -0.1, -16.7));
    b.join(top, hs[1][0].unwrap(), v(2.3, 1.7, -13.9));
    b.join(top, hs[0][0].unwrap(), v(2.1, 1.7, -15.8));
    b.join(foot, hs[1][2].unwrap(), v(2.3, -1.4, -13.9));
    b.join(foot, hs[0][2].unwrap(), v(2.1, -1.4, -15.8));
    let hf = b.bx("Bow house floor", Style::Deck, Bay::Press, Mat::Steel, ox, v(0.0, -0.7, -14.05), v(1.8, 0.04, 0.82));
    b.join(hf, hw, v(0.6, -0.2, -13.4));
    b.join(hf, hr, v(0.6, -0.2, -14.7));
    // a raised sill inside the hatch, so nobody sees the breaker from under the bilge
    let sl = b.bx("Hatch sill", Style::Beam, Bay::Press, Mat::Paint, brass, v(1.62, -0.49, -14.05), v(0.06, 0.17, 0.8));
    b.join(sl, hw, v(1.4, -0.35, -13.35));
    b.join(sl, hr, v(1.4, -0.35, -14.75));
    let ld = b.rod("Line drum", Style::Winch, Bay::Workshop, Mat::Paint, brass, v(-0.55, 0.1, -15.6), v(0.55, 0.1, -15.6), 0.42, 0.42);
    b.join(ld, hr, v(0.0, 0.7, -15.2));

    // ---- launch track ----
    let (tx, ty) = (0.75f32, 1.9f32);
    let slope = (3.2 - ty) / 7.1;
    let ry_at = |z: f32| if z > -11.9 { ty } else { ty + (-11.9 - z) * slope };
    let mut rails: [Vec<usize>; 2] = [vec![], vec![]];
    for (n, s) in [1.0f32, -1.0].into_iter().enumerate() {
        for (z0, z1) in [(3.11f32, -4.6f32), (-4.62, -11.9), (-11.92, -19.0)] {
            let (p, q) = (v(s * tx, ry_at(z0), z0), v(s * tx, ry_at(z1), z1));
            let l = (q - p).len() * 0.5;
            let i = b.part("Launch rail", Style::Rail, Bay::Press, Mat::Steel, steel, vec![Prim::new(Form::Box, v(0.05, 0.1, l)).at(v(0.0, -0.04, 0.0), QI), Prim::new(Form::Box, v(0.1, 0.04, l)).at(v(0.0, 0.1, 0.0), QI)], (p + q) * 0.5, Q::frame(q - p, Y));
            b.role(i, Role::Wire);
            if let Some(&a) = rails[n].last() { b.join_as(i, a, v(s * 1.4, ty + 0.1, z0 + 0.01), Kind::Plug, Line::Power); }
            rails[n].push(i);
        }
        b.join(rails[n][0], w0, v(s * 0.3, 2.3, 2.9));
    }
    // trestles stand on the cross frames, then on the bow house
    let trestle = |b: &mut Builder, z: f32, foot: f32, on: [usize; 2], r: [usize; 2]| {
        let top = ry_at(z) - 0.15;
        let m = v(0.0, (foot + top) * 0.5, z);
        let mut p = vec![];
        for s in [1.0f32, -1.0] { p.push(Prim::new(Form::Box, v(0.06, (top - foot) * 0.5, 0.06)).at(v(s * tx, 0.0, 0.0), QI)); }
        p.push(Prim::new(Form::Box, v(tx - 0.07, 0.05, 0.05)).at(v(0.0, foot + 0.12 - m.y, 0.0), QI));
        let i = b.part("Track trestle", Style::Truss, Bay::Press, Mat::Paint, ox, p, m, QI);
        for (k, s) in [1.0f32, -1.0].into_iter().enumerate() {
            b.join(i, on[k], v(s * 1.3, foot + 0.1, z + 0.4));
            b.join(i, r[k], v(s * 1.3, top, z - 0.3));
        }
        i
    };
    for (z, f, n) in [(-9.1f32, 1usize, 1usize), (-5.3, 2, 1), (-1.5, 3, 0)] { trestle(&mut b, z, ry + 0.12, [fr[f]; 2], [rails[0][n], rails[1][n]]); }
    let roof_y = |z: f32| if z > -15.0 { mix(1.4, 1.5, (z + 15.0) / 1.9) } else { mix(0.9, 1.4, (z + 17.4) / 2.4) };
    trestle(&mut b, -13.6, roof_y(-13.6), [hs[1][7].unwrap(); 2], [rails[0][2], rails[1][2]]);
    trestle(&mut b, -15.7, roof_y(-15.7), [hs[0][7].unwrap(); 2], [rails[0][2], rails[1][2]]);
    for (n, s) in [1.0f32, -1.0].into_iter().enumerate() {
        let i = b.beam("Track strut", Style::Truss, Bay::Press, Mat::Paint, ox, v(s * 0.45, 0.35, -17.53), v(s * tx, ry_at(-18.4) - 0.2, -18.4), 0.07, 0.07);
        b.join(i, nose, v(s * 0.9, 0.7, -17.6));
        b.join(i, rails[n][2], v(s * 1.4, 2.8, -18.5));
    }
    // the sled, with a lamp lying on it, lens forward; its coil is still on the bench
    let sled = b.part("Launch sled", Style::Cradle, Bay::Press, Mat::Paint, buff, vec![
        Prim::new(Form::Box, v(0.95, 0.06, 0.16)).at(v(0.0, 0.0, 1.0), QI), Prim::new(Form::Box, v(0.95, 0.06, 0.16)).at(v(0.0, 0.0, -1.0), QI),
        Prim::new(Form::Box, v(0.12, 0.07, 0.83)).at(v(-0.42, 0.0, 0.0), QI), Prim::new(Form::Box, v(0.12, 0.07, 0.83)).at(v(0.42, 0.0, 0.0), QI)], v(0.0, ty + 0.21, -2.6), QI);
    for (n, s) in [1.0f32, -1.0].into_iter().enumerate() { b.join_as(sled, rails[n][0], v(s * 1.4, 2.3, -1.6), Kind::Latch, Line::None); }
    let sw = weight(&mut b, -1.0, v(0.0, 2.66, -0.95), v(0.0, 2.66, -2.75));
    for (x, z) in [(0.9f32, -1.6f32), (-0.9, -1.6)] { b.join(sw, sled, v(x, 2.3, z)); }
    let sf = frame(&mut b, v(0.0, 2.66, -3.34), Q::frame(-Z, Y));
    b.join(sf, sw, v(0.8, 3.0, -2.8));
    let sl = lens(&mut b, v(0.0, 2.66, -4.38));
    b.join(sl, sf, v(0.0, 3.4, -3.95));

    // ---- power: a battery and a breaker at each end of the rails ----
    let wt = c(0x1c1d20);
    let run = |b: &mut Builder, n, pts: &[V3]| b.run(n, Role::Wire, pts, 0.07, wt);
    let yd = -1.57f32;
    let mut deck = vec![];
    for (z0, z1, x, fa, fb) in [(3.3f32, 6.04f32, 2.25f32, w0, f1), (6.36, 9.1, 2.25, f1, w2), (9.3, 11.8, 2.25, w2, w3)] {
        let d = b.bx("Deck plate", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, yd - 0.05, (z0 + z1) * 0.5), v(x, 0.05, (z1 - z0) * 0.5));
        b.join(d, fa, v(1.1, -0.9, z0 + 0.5));
        b.join(d, fb, v(-1.1, -0.9, z1 - 0.5));
        deck.push(d);
    }
    let d3 = b.bx("Deck plate", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, yd - 0.02, 13.0), v(1.55, 0.05, 1.02));
    b.join(d3, w3, v(1.2, -0.9, 12.5));
    b.join(d3, k[5], v(0.0, -1.2, 13.9));
    let bank = |b: &mut Builder, name, p: V3, h: V3| { let i = b.bx(name, Style::Battery, Bay::Workshop, Mat::Dark, green, p, h); b.role(i, Role::Source); i };
    let brk = |b: &mut Builder, name, p: V3, h: V3| { let i = b.bx(name, Style::Breaker, Bay::Workshop, Mat::Paint, brass, p, h); b.role(i, Role::Breaker); i };
    let mb = bank(&mut b, "Workshop battery", v(1.9, yd + 0.55, 5.32), v(0.42, 0.55, 0.6));
    let mk = brk(&mut b, "Workshop breaker", v(2.02, yd + 0.62, 4.33), v(0.2, 0.62, 0.36));
    b.join(mb, deck[0], v(1.1, yd + 0.3, 5.4));
    b.join(mk, deck[0], v(1.1, yd + 0.3, 4.4));
    b.join_as(mb, mk, v(1.7, -0.1, 4.7), Kind::Plug, Line::Power);
    let min = run(&mut b, "Power run", &[v(2.02, yd + 1.32, 4.33), v(2.3, 0.2, 4.3), v(2.25, 1.35, 3.6), v(1.6, 2.02, 3.55), v(0.3, 2.02, 3.42)]);
    b.join_as(min, mk, v(1.5, 0.0, 4.5), Kind::Plug, Line::Power);
    let mout = run(&mut b, "Power run", &[v(0.3, 2.02, 3.0), v(0.3, 1.66, 2.98), v(-0.7, 1.66, 2.98), v(0.7, 1.66, 2.98)]);
    b.join_as(min, mout, v(0.3, 2.3, 3.2), Kind::Plug, Line::Power);
    for (n, s) in [1.0f32, -1.0].into_iter().enumerate() { b.join_as(mout, rails[n][0], v(s * 0.9, 1.4, 2.7), Kind::Plug, Line::Power); }
    let yh = -0.66f32;
    let bb = bank(&mut b, "Bow battery", v(-1.35, yh + 0.5, -14.42), v(0.4, 0.5, 0.42));
    let bk = brk(&mut b, "Bow breaker", v(-1.4, yh + 0.6, -13.62), v(0.2, 0.58, 0.34));
    // the breaker stands against a board that covers it from every side but the room's
    let bd = b.part("Switchboard", Style::Frame, Bay::Press, Mat::Wood, brass, vec![Prim::new(Form::Box, v(0.03, 0.86, 0.8)).at(v(0.0, 0.0, 0.0), QI), Prim::new(Form::Box, v(0.56, 0.03, 0.76)).at(v(0.59, 0.83, 0.0), QI)], v(-1.83, yh + 0.88, -14.03), QI);
    b.join(bd, hf, v(-1.75, yh + 0.2, -14.9));
    b.join(bd, hw, v(-1.6, 0.6, -13.3));
    b.join(bb, hf, v(-0.4, yh + 0.3, -14.4));
    b.join(bk, hf, v(-0.8, yh + 0.3, -13.6));
    b.join_as(bb, bk, v(-1.0, 0.6, -14.0), Kind::Plug, Line::Power);
    let bin = run(&mut b, "Power run", &[v(-1.4, yh + 1.24, -13.62), v(-0.5, 0.95, -13.9), v(-0.4, 1.12, -14.35)]);
    b.join_as(bin, bk, v(-1.0, 0.8, -13.4), Kind::Plug, Line::Power);
    let fy = ry_at(-14.35) - 0.24;
    let bout = run(&mut b, "Power run", &[v(-0.4, roof_y(-14.35) + 0.08, -14.35), v(-0.4, fy, -14.35), v(-0.7, fy, -14.35), v(0.7, fy, -14.35)]);
    b.join_as(bin, bout, v(0.2, roof_y(-14.35) + 0.2, -14.2), Kind::Plug, Line::Power);
    for (n, s) in [1.0f32, -1.0].into_iter().enumerate() { b.join_as(bout, rails[n][2], v(s * 1.2, fy, -14.1), Kind::Plug, Line::Power); }
    for (q, s, z, n) in coils {
        let l = run(&mut b, "Lamp lead", &[v(s * 0.9, 1.86, z), v(s * 1.7, 1.86, z), v(s * 2.45, 0.95, z)]);
        b.join_as(l, rails[(s < 0.0) as usize][(n < 2) as usize], v(s * 1.1, 2.3, z + 0.3), Kind::Plug, Line::Power);
        b.join_as(l, q, v(s * 2.1, 1.3, z + 0.3), Kind::Plug, Line::Power);
    }

    // ---- lamp workshop ----
    let bench = b.bx("Lamp bench", Style::Table, Bay::Workshop, Mat::Wood, brass, v(-2.08, yd + 0.45, 6.2), v(0.42, 0.45, 1.3));
    b.join(bench, deck[0], v(-1.1, yd + 0.3, 5.3));
    b.join(bench, deck[1], v(-1.1, yd + 0.3, 7.1));
    let bc = b.rod("Flash coil", Style::FlashCoil, Bay::Workshop, Mat::Copper, brass, v(-2.08, yd + 0.91, 6.2), v(-2.08, yd + 1.61, 6.2), 0.3, 0.3);
    b.role(bc, Role::Coil);
    b.join(bc, bench, v(-1.2, yd + 1.1, 6.2));
    let bl = run(&mut b, "Lamp lead", &[v(-2.08, -0.2, 5.84), v(-2.35, 0.5, 5.3), v(-2.2, 1.4, 3.75), v(-1.4, 2.0, 3.6), v(0.3, 2.02, 3.6)]);
    b.join_as(bl, bc, v(-1.4, 0.2, 5.8), Kind::Plug, Line::Power);
    b.join_as(bl, min, v(0.4, 1.6, 3.6), Kind::Plug, Line::Power);
    let hoist = b.bx("Hoist beam", Style::Truss, Bay::Press, Mat::Paint, brass, v(0.0, 1.98, 5.9), v(1.7, 0.09, 0.12));
    for s in [1.0f32, -1.0] { b.join(hoist, f1, v(s * 1.0, 1.7, 6.0)); }
    let hw1 = b.rod("Hoist wire", Style::Mast, Bay::Workshop, Mat::Steel, steel, v(-0.2, 1.88, 5.9), v(-0.2, 1.3, 5.9), 0.04, 0.04);
    b.join(hw1, hoist, v(0.2, 1.9, 5.6));
    let hung = frame(&mut b, v(-0.2, 0.72, 5.9), up);
    b.join(hung, hw1, v(0.2, 1.4, 5.7));
    let hl = lens(&mut b, v(-0.2, -0.34, 5.9));
    b.join(hl, hung, v(0.5, 0.2, 5.7));
    let rack = b.bx("Lens rack", Style::Locker, Bay::Vault, Mat::Wood, brass, v(1.95, yd + 0.85, 7.85), v(0.4, 0.85, 0.95));
    for z in [7.2f32, 8.5] { b.join(rack, deck[1], v(1.2, yd + 0.3, z)); }
    let pol = b.rod("Polishing wheel", Style::Pump, Bay::Workshop, Mat::Paint, green, v(-1.8, yd, 8.45), v(-1.8, yd + 0.95, 8.45), 0.42, 0.42);
    b.join(pol, deck[1], v(-1.0, yd + 0.3, 8.4));
    let dw = b.bx("Tool drawers", Style::Locker, Bay::Vault, Mat::Wood, brass, v(-1.75, yd + 0.55, 4.1), v(0.5, 0.55, 0.38));
    b.join(dw, deck[0], v(-1.0, yd + 0.3, 4.1));
    for (y, h) in [(0.3f32, 0.3f32), (0.86, 0.25)] {
        let i = b.crate_("Lens case", c(0x7a4a2b), v(0.75, yd + y, 8.55), v(0.42, h, 0.4));
        b.parts[i].mat = Mat::Wood;
        if y < 0.5 { b.join(i, deck[1], v(0.2, yd + 0.3, 8.0)); } else { b.join(i, i - 1, v(0.2, yd + 0.62, 8.0)); }
    }

    // ---- crew cabin ----
    let bunk = |b: &mut Builder, p: V3| b.bx("Cabin bunk", Style::Bunk, Bay::Workshop, Mat::Wood, green, p, v(0.42, 0.34, 0.98));
    let b0 = bunk(&mut b, v(-1.8, yd + 0.34, 10.65));
    b.join(b0, deck[2], v(-1.0, yd + 0.3, 10.6));
    let b1 = bunk(&mut b, v(-2.66, 0.45, 10.65));
    b.join(b1, sk[2][5].unwrap(), v(-2.7, 0.2, 9.6));
    let tb = b.bx("Mess table", Style::Table, Bay::Workshop, Mat::Wood, brass, v(1.5, yd + 0.42, 10.15), v(0.5, 0.42, 0.5));
    b.join(tb, deck[2], v(0.8, yd + 0.3, 10.1));
    let sv = b.bx("Stove", Style::Pump, Bay::Workshop, Mat::Dark, ink, v(1.6, yd + 0.5, 11.3), v(0.42, 0.5, 0.38));
    b.join(sv, deck[2], v(0.9, yd + 0.3, 11.2));
    let lg = b.bx("Log chest", Style::Crate, Bay::Workshop, Mat::Wood, brass, v(0.0, 1.92, 10.55), v(0.85, 0.36, 0.7));
    b.join(lg, sk[2][7].unwrap(), v(0.6, 1.9, 9.7));

    // ---- engine room and engine ----
    let pm = b.bx("Drive pump", Style::Pump, Bay::Workshop, Mat::Paint, brass, v(-1.12, yd + 0.63, 13.0), v(0.42, 0.6, 0.6));
    b.join(pm, d3, v(-0.3, yd + 0.3, 13.0));
    let gy = b.rod("Gyro", Style::Pump, Bay::Workshop, Mat::Paint, green, v(1.08, yd + 0.04, 13.0), v(1.08, yd + 0.9, 13.0), 0.46, 0.46);
    b.join(gy, d3, v(0.2, yd + 0.3, 13.2));
    let wtk = b.rod("Water tank", Style::Tank, Bay::Workshop, Mat::Steel, steel, v(-1.85, 0.55, 12.35), v(-1.85, 0.55, 14.0), 0.36, 0.36);
    b.join(wtk, sk[3][5].unwrap(), v(-2.4, 1.1, 13.0));
    // the stern light: the ship's own, on a battery of its own with no breaker, so nobody can put it out by mistake
    let sb = bank(&mut b, "Stern battery", v(0.0, yd + 0.42, 13.45), v(0.42, 0.38, 0.42));
    b.label(sb, "NO BREAKER");
    for s in [1.0f32, -1.0] { b.join_as(sb, d3, v(s * 0.3, yd + 0.1, 12.85), Kind::Latch, Line::None); }
    let sc = b.rod("Flash coil", Style::FlashCoil, Bay::Workshop, Mat::Copper, brass, v(0.0, yd + 0.82, 13.45), v(0.0, yd + 2.02, 13.45), 0.4, 0.4);
    b.role(sc, Role::Coil);
    b.join_as(sc, sb, v(0.0, yd + 0.8, 12.9), Kind::Plug, Line::Power);
    let ry3 = mix(2.45, 2.05, (13.45 - 11.9) / 2.7);
    let sf = frame(&mut b, v(0.0, ry3 + 0.6, 13.45), up);
    b.join(sf, sk[3][7].unwrap(), v(0.8, ry3 + 0.1, 13.45));
    let sl = lens(&mut b, v(0.0, ry3 + 1.66, 13.45));
    b.join(sl, sf, v(0.8, ry3 + 1.2, 13.45));
    // a sprung contact hangs from the roof and only rests on the coil, so there is no cable to cut between them
    let ct = b.rod("Contact tube", Style::Mast, Bay::Workshop, Mat::Copper, brass, v(0.0, yd + 2.04, 13.45), v(0.0, ry3 - 0.17, 13.45), 0.1, 0.1);
    b.join(ct, sk[3][7].unwrap(), v(0.4, ry3 - 0.25, 13.45));
    let e = b.rod("Tender engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(0.0, 0.15, 14.69), v(0.0, 0.15, 17.5), 0.95, 0.95);
    for a in 0..3 { let t = (a as f32 + 0.5) * TAU / 3.0; b.join(e, w4, v(t.sin() * 1.4, 0.15 + t.cos() * 1.4, 14.8)); }
    let n = b.bell("Engine bell", v(0.0, 0.15, 17.52), v(0.0, 0.15, 19.4), 0.5, 1.1);
    b.join(n, e, v(0.0, 1.3, 17.8));
    for (s, f) in [(1.0f32, 1usize), (-1.0, 5)] {
        let r = b.bx("Radiator", Style::Radiator, Bay::Press, Mat::Dark, ink, v(s * 3.92, 0.1, 13.2), v(0.9, 0.05, 1.05));
        for z in [12.6f32, 13.8] { b.join(r, sk[3][f].unwrap(), v(s * 3.2, 0.7, z)); }
        let t = b.bx("Holding thruster", Style::Pod, Bay::Workshop, Mat::Dark, slate, v(s * 3.55, -0.2, 10.5), v(0.3, 0.3, 0.45));
        b.join(t, sk[2][f].unwrap(), v(s * 3.4, 0.5, 10.5));
        let t = b.bx("Holding thruster", Style::Pod, Bay::Workshop, Mat::Dark, slate, v(s * 4.53, ry - 0.1, -12.3), v(0.3, 0.3, 0.45));
        b.join(t, fr[0], v(s * 4.4, 0.4, -12.8));
    }

    // ---- wheelhouse: eight sides of glass leaning out, over the ladder hole ----
    let wc = v(0.0, 0.0, 7.7);
    let at = |i: usize, ap: f32, y: f32| { let a = (i as f32 + 0.5) * TAU / 8.0; let r = ap / (PI / 8.0).cos(); wc + v(a.sin() * r, y, a.cos() * r) };
    let hoop = |b: &mut Builder, name, ap: f32, y: f32, w: f32, tint| {
        let m = wc + Y * y;
        let p = (0..8).map(|i| { let (p, q) = (at(i, ap, y) - m, at(i + 1, ap, y) - m); let x = (q - p).norm(); Prim::new(Form::Box, v((q - p).len() * 0.5, 0.07, w)).at((p + q) * 0.5, Q::axes(x, Y, x.cross(Y))) }).collect();
        b.part(name, Style::Frame, Bay::Press, Mat::Paint, tint, p, m, QI)
    };
    let base = hoop(&mut b, "Wheelhouse frame", 1.42, 2.44, 0.07, brass);
    let sill = hoop(&mut b, "Wheelhouse frame", 1.54, 3.3, 0.06, brass);
    let eave = hoop(&mut b, "Wheelhouse frame", 1.86, 4.42, 0.07, brass);
    b.join(base, f1, v(0.6, 2.9, 6.1));
    b.join(base, f1, v(-0.6, 2.9, 6.1));
    b.join(base, w2, v(0.6, 2.9, 9.3));
    b.join(base, w2, v(-0.6, 2.9, 9.3));
    for i in 0..8 {
        let out = (at(i, 1.0, 0.0) + at(i + 1, 1.0, 0.0)) * 0.5 - wc;
        let mut pane = |s: Skin, a: (f32, f32), z: (f32, f32), lo: usize, hi: usize| {
            let k = b.panel(s, [at(i, a.0, a.1), at(i + 1, a.0, a.1), at(i + 1, z.0, z.1), at(i, z.0, z.1)], out, 0.08, 0.02);
            b.join(k, lo, wc + out * (a.0 + 0.4) + Y * (a.1 + 0.05));
            b.join(k, hi, wc + out * (z.0 + 0.4) + Y * (z.1 - 0.05));
        };
        pane(skin("Wheelhouse side", lead).unwrap(), (1.48, 2.51), (1.57, 3.23), base, sill);
        pane(glazed("Wheelhouse window").unwrap(), (1.59, 3.37), (1.88, 4.35), sill, eave);
    }
    let cap = b.rod("Wheelhouse roof", Style::Cap, Bay::Press, Mat::Paint, ox, wc + Y * 4.5, wc + Y * 5.0, 2.0, 0.5);
    for s in [1.0f32, -1.0] { b.join(cap, eave, wc + v(s * 2.3, 4.5, 0.3)); }
    let ms = b.rod("Radio mast", Style::Mast, Bay::Workshop, Mat::Steel, steel, wc + Y * 5.0, wc + Y * 6.6, 0.09, 0.04);
    b.join(ms, cap, wc + v(0.4, 5.2, 0.0));
    let mut wf = vec![];
    for (z0, z1, w, z) in [(6.34f32, 6.95f32, f1, 6.4f32), (8.1, 9.12, w2, 9.0)] {
        let d = b.bx("Wheelhouse floor", Style::Deck, Bay::Press, Mat::Steel, ox, v(0.0, 2.3, (z0 + z1) * 0.5), v(1.4, 0.04, (z1 - z0) * 0.5));
        for s in [1.0f32, -1.0] { b.join(d, w, v(s * 0.9, 2.0, z)); }
        wf.push(d);
    }
    let helm = b.bx("Helm console", Style::Console, Bay::Workshop, Mat::Wood, brass, v(0.0, 2.7, 6.68), v(0.6, 0.36, 0.22));
    b.join(helm, wf[0], v(0.4, 2.5, 6.95));
    let seat = b.bx("Helm seat", Style::Seat, Bay::Workshop, Mat::Rubber, ox, v(0.25, 2.76, 8.45), v(0.28, 0.42, 0.28));
    b.join(seat, wf[1], v(0.25, 2.5, 8.1));
    let ch = b.bx("Chart table", Style::Table, Bay::Workshop, Mat::Wood, brass, v(-0.7, 2.66, 8.5), v(0.36, 0.32, 0.28));
    b.join(ch, wf[1], v(-0.7, 2.5, 8.1));

    // ---- crane ----
    let post = b.rod("Crane post", Style::Truss, Bay::Press, Mat::Paint, ox, v(-xr, ry + 0.08, 0.7), v(-xr, 10.0, 0.7), 0.34, 0.2);
    for d in [-1.0f32, 1.0] { b.join_as(post, step, v(-xr + d * 0.9, 0.1, 0.7 + d * 0.4), Kind::Weld, Line::None); }
    let tip = v(0.0, 8.0, -10.4);
    let boom = b.beam("Crane boom", Style::Truss, Bay::Press, Mat::Paint, buff, v(-xr + 0.09, 7.0, 0.42), tip, 0.17, 0.2);
    b.label(boom, "STAYS UNDER LOAD");
    b.join(boom, post, v(-2.4, 7.4, 0.3));
    b.join(boom, post, v(-3.4, 6.7, 0.2));
    let stay = |b: &mut Builder, p: V3, q: V3| b.rod("Crane stay", Style::Stay, Bay::Press, Mat::Steel, steel, p, q, 0.045, 0.045);
    let fs = stay(&mut b, v(-2.94, 9.9, 0.49), tip + v(-0.06, 0.24, 0.35));
    b.join_as(fs, post, v(-2.5, 10.1, 0.5), Kind::Latch, Line::None);
    b.join_as(fs, boom, tip + v(0.4, 0.5, 0.5), Kind::Latch, Line::None);
    let bs = stay(&mut b, v(-2.94, 9.9, 0.92), v(-1.3, 2.22, 12.6));
    b.join_as(bs, post, v(-2.5, 10.1, 1.0), Kind::Latch, Line::None);
    b.join_as(bs, sk[3][6].unwrap(), v(-1.0, 2.7, 12.5), Kind::Latch, Line::None);
    let win = b.rod("Winch", Style::Winch, Bay::Workshop, Mat::Paint, brass, v(-xr - 0.45, 1.2, 1.34), v(-xr + 0.45, 1.2, 1.34), 0.32, 0.32);
    b.join(win, post, v(-xr + 0.5, 1.7, 0.9));
    // from the drum up over a sheave on the post head, and out to the sheave at the boom tip
    let ln = b.run("Hoist line", Role::Plain, &[v(-xr - 0.3, 1.5, 1.34), v(-xr - 0.3, 9.96, 0.98), v(-xr - 0.2, 10.12, 0.72), v(-0.3, 8.06, -10.0)], 0.03, steel);
    b.parts[ln].style = Style::Mast;
    b.parts[ln].mat = Mat::Steel;
    b.join(ln, win, v(-xr - 0.3, 1.6, 1.4));
    b.join(ln, boom, v(-0.35, 8.1, -9.9));
    let hw2 = b.rod("Hoist wire", Style::Mast, Bay::Workshop, Mat::Steel, steel, tip + v(0.0, -0.18, 0.25), v(0.0, 5.4, -10.15), 0.04, 0.04);
    b.join(hw2, boom, v(0.4, 7.7, -10.1));
    let hook = b.bx("Crane hook", Style::Pylon, Bay::Workshop, Mat::Paint, brass, v(0.0, 5.2, -10.15), v(0.18, 0.22, 0.14));
    b.join(hook, hw2, v(0.4, 5.6, -10.1));
    let lc = b.crate_("Lens case", c(0x7a4a2b), v(0.0, 4.5, -10.15), v(0.6, 0.46, 0.5));
    b.parts[lc].mat = Mat::Wood;
    b.join(lc, hook, v(0.5, 5.1, -10.1));

    // ---- lights ----
    let (warm, cold) = (v(1.0, 0.76, 0.46) * 5.0, v(0.8, 0.9, 1.0) * 4.0);
    let l = |b: &Builder, r: u8| (b.rooms[r as usize].lo, b.rooms[r as usize].hi);
    let (lo, hi) = l(&b, shop);
    b.lamp(w0, v(1.0, 2.0, 3.6), v(0.0, -1.0, 0.5), warm, lo, hi);
    b.lamp(w2, v(-1.0, 1.9, 9.0), v(0.0, -0.9, -0.6), warm, lo, hi);
    let (lo, hi) = l(&b, cabin);
    b.lamp(w2, v(1.2, 1.9, 9.4), v(0.0, -0.8, 0.6), warm, lo, hi);
    let (lo, hi) = l(&b, eng);
    b.lamp(w3, v(1.2, 1.7, 12.1), v(0.0, -0.8, 0.6), v(1.0, 0.5, 0.28) * 4.0, lo, hi);
    let (lo, hi) = l(&b, bow);
    b.lamp(hw, v(0.8, 1.2, -13.4), v(0.0, -0.8, -0.6), cold, lo, hi);
    b.finish(5, v(10.0, 4.2, -25.0))
}
