//! Borrowed Shade, a liquid nitrogen carrier: three cold balls on a flat barge, under a curved hood that keeps the sun off them.
use super::*;

/// Height of the tank line, the deck, and the size of a tank.
const TY: f32 = 1.0;
const DECK: f32 = -0.43;
const R: f32 = 2.15;
/// The hood is an arc around the tank line. Its strips meet at these angles, in degrees up from starboard.
pub const HOOD: f32 = 4.0;
pub const STRIPS: [f32; 4] = [-34.0, 6.0, 41.0, 77.0];
const TANKS: [f32; 3] = [-7.4, -2.5, 2.4];
const RIBS: [f32; 5] = [-9.0, -5.3, -1.3, 2.7, 6.9];

/// A point on the arc of the hood.
fn arc(deg: f32, r: f32, z: f32) -> V3 { let a = deg.to_radians(); v(a.cos() * r, TY + a.sin() * r, z) }

/// The eight-sided cup a ball stands in, open below so its underside shows in the walkway.
fn skirt(b: &mut Builder, z: f32, tint: V3) -> usize {
    let (r0, r1, y0, y1) = (1.69f32, 2.05f32, -0.52f32, 0.28f32);
    let k = (std::f32::consts::PI / 8.0).tan();
    let c0 = v(0.0, (y0 + y1) * 0.5, z);
    let prims = (0..8).map(|i| {
        let a = i as f32 / 8.0 * std::f32::consts::TAU;
        let o = v(a.sin(), 0.0, a.cos());
        let along = (o * (r1 - r0) + Y * (y1 - y0)).norm();
        let x = v(o.z, 0.0, -o.x);
        Prim::new(Form::Plate([-r0 * k, r0 * k, -r1 * k, r1 * k]), v(r1 * k, 0.045, ((r1 - r0).powi(2) + (y1 - y0).powi(2)).sqrt() * 0.5)).at(o * ((r0 + r1) * 0.5 + 0.03), Q::axes(x, along.cross(x), along))
    }).collect();
    b.part("Tank skirt", Style::Skirt, Bay::Press, Mat::Paint, tint, prims, c0, QI)
}
/// Deck between two tank holes. The corners that turn a square hole into an eight-sided one are part of it.
fn cross_deck(b: &mut Builder, z0: f32, z1: f32, fore: bool, aft: bool, tint: V3) -> usize {
    let (h, w, leg) = (0.07f32, 1.74f32, 1.0f32);
    let mid = (z0 + z1) * 0.5;
    let mut p = vec![Prim::new(Form::Box, v(w, h, (z1 - z0) * 0.5))];
    for (on, s) in [(fore, -1.0f32), (aft, 1.0)] {
        if !on { continue; }
        for x in [-1.0f32, 1.0] {
            // widest against the deck, nothing at the far end
            let near = [-leg * 0.5, leg * 0.5];
            let far = if x > 0.0 { [leg * 0.5 - 0.02, leg * 0.5] } else { [-leg * 0.5, -leg * 0.5 + 0.02] };
            let e = if s > 0.0 { [near[0], near[1], far[0], far[1]] } else { [far[0], far[1], near[0], near[1]] };
            p.push(Prim::new(Form::Plate(e), v(leg * 0.5, h, leg * 0.5)).at(v(x * (w - leg * 0.5), 0.0, s * ((z1 - z0) * 0.5 + leg * 0.5)), QI));
        }
    }
    b.part("Cross deck", Style::Deck, Bay::Press, Mat::Steel, tint, p, v(0.0, DECK - h, mid), QI)
}

pub fn build(mut b: Builder) -> Ship {
    let (ochre, bone, slate, ink, blue, steel, cream, rust, cells, foil) = (c(0xb07a2a), c(0xc4c2b6), c(0x5d6468), c(0x24282d), c(0x2f6fb0), c(0x8c949c), c(0xb9ad8e), c(0x7d3f2a), c(0x16223c), c(0xb8b4a8));
    let hull = c(0x44575a);
    let o: Outline = vec![(0.93, 1.0), (1.0, 0.85), (1.0, -0.55), (0.72, -1.0), (-0.72, -1.0), (-1.0, -0.55), (-1.0, 0.85), (-0.93, 1.0)];
    let s = |z| Station(z, 2.9, 1.6, -2.03);
    let st = [Station(-11.7, 2.3, 1.25, -2.0), s(-9.4), s(-4.95), s(-0.05), s(4.6), s(6.4), s(11.2)];
    let moor = b.room("mooring room", v(-2.7, -3.5, -11.6), v(2.7, -0.6, -9.47), 0.0);
    let walk = b.room("walkway", v(-2.74, -3.5, -9.33), v(2.74, -0.52, 4.53), 0.0);
    let lock = b.room("lock", v(-2.74, -3.5, 4.67), v(2.74, -0.57, 6.33), 1.0);
    let pump = b.room("pump room", v(-2.74, -3.5, 6.47), v(2.74, -0.57, 11.1), 1.0);
    let ctrl = b.room("control room", v(-1.96, -0.42, 7.2), v(1.96, 5.25, 10.3), 1.0);

    // ---- barge ----
    let (d_bow, d_in) = ((0.0f32, 0.65f32, -2.92f32, -1.05f32), (0.0f32, 0.7f32, -2.96f32, -1.05f32));
    let bow = b.bulkhead("Bow plate", st[0], &o, 0.0, 0.16, ochre, Some(d_bow));
    let w1 = b.bulkhead("Bulkhead", st[1], &o, 0.15, 0.14, slate, Some(d_in));
    let f2 = b.ring(st[2], &o, 0.15, slate);
    let f3 = b.ring(st[3], &o, 0.15, slate);
    let w4 = b.bulkhead("Bulkhead", st[4], &o, 0.15, 0.14, hull, Some(d_in));
    let w5 = b.bulkhead("Bulkhead", st[5], &o, 0.15, 0.14, hull, Some(d_in));
    let stern = b.bulkhead("Stern plate", st[6], &o, 0.0, 0.16, ochre, None);
    b.parts[w4].rooms = [lock, walk];
    b.parts[w5].rooms = [lock, pump];
    b.parts[stern].rooms = [pump, NOROOM];
    let fr = [bow, w1, f2, f3, w4, w5, stern];
    let sk = b.loft(&st, &o, &fr, &[NOROOM, NOROOM, NOROOM, NOROOM, lock, pump], |s, i| {
        let p = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });
        match (s, i) {
            (1..=3, 7) | (5, 7) => None,
            (0, 7) => skin("Bow deck", slate),
            (4, 7) => Some(Skin { style: Style::Deck, mat: Mat::Steel, ..skin("Deck plate", slate).unwrap() }),
            (0, _) => skin("Bow panel", if i == 1 || i == 5 { ochre } else { hull }),
            // on two plates, clear of the feet of the shade ribs, and in reading order on either side
            (2, 1) => p("Side plate", hull, "   BORROWED"),
            (1, 5) => p("Side plate", hull, "BORROWED"),
            (1, 1) | (2, 5) => p("Side plate", hull, "SHADE"),
            (5, 1) | (5, 5) => p("Side plate", hull, "N-06"),
            (_, 1) | (_, 5) => skin("Side plate", hull),
            (_, 0) | (_, 6) => skin("Deck edge", ochre),
            (_, 3) => skin("Belly plate", ink),
            _ => skin("Bilge plate", rust),
        }
    });
    let side = |s: usize, f: usize| sk[s][f].unwrap();
    let dr = b.door("Bow door", bow, d_bow, -1.0, 1.0, [NOROOM; 2], ochre);
    b.label(dr, "KEEP CLEAR");
    b.door("Lock door", w4, d_in, -1.0, 1.0, [lock, walk], ochre);
    b.door("Pump room door", w5, d_in, 1.0, 1.0, [lock, pump], ochre);

    // ---- keel and floors ----
    let mut keel = vec![];
    for i in 1..6 {
        let (z0, z1) = (st[i].0 + 0.16, st[i + 1].0 - 0.16);
        let k = b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Paint, ink, v(0.0, -3.3, (z0 + z1) * 0.5), v(0.26, 0.13, (z1 - z0) * 0.5));
        b.join(k, fr[i], v(0.8, -2.9, z0 + 0.4));
        b.join(k, fr[i + 1], v(-0.8, -2.9, z1 - 0.4));
        keel.push(k);
    }
    // yard clamps at the bow, the middle and the stern, so half a hull does not float off when the keel is cut through
    for i in [0, 2, keel.len() - 1] { b.parts[keel[i]].anchor = true; }
    let mut floor = vec![];
    for i in 0..6 {
        let (z0, z1) = (st[i].0 + 0.12, st[i + 1].0 - 0.12);
        let d = b.bx("Floor plate", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, -3.06, (z0 + z1) * 0.5), v(if i == 0 { 1.4 } else { 2.0 }, 0.045, (z1 - z0) * 0.5));
        b.join(d, fr[i], v(1.1, -2.3, z0 + 0.6));
        b.join(d, fr[i + 1], v(-1.1, -2.3, z1 - 0.6));
        floor.push(d);
    }

    // ---- deck around the tanks ----
    let mut decks = vec![];
    for i in 1..4 {
        let (z0, z1) = (st[i].0 + 0.02, st[i + 1].0 - 0.02);
        for x in [-1.0f32, 1.0] {
            let d = b.bx("Side deck", Style::Deck, Bay::Press, Mat::Steel, slate, v(x * 2.22, DECK - 0.07, (z0 + z1) * 0.5), v(0.45, 0.07, (z1 - z0) * 0.5));
            b.join(d, fr[i], v(x * 2.3, 0.3, z0 + 0.3));
            b.join(d, fr[i + 1], v(x * 2.3, 0.3, z1 - 0.3));
            decks.push(d);
        }
    }
    let mut cross = vec![];
    for i in 0..4 {
        let (z0, z1) = (if i == 0 { -9.36 } else { TANKS[i - 1] + 1.75 }, if i == 3 { 4.56 } else { TANKS[i] - 1.75 });
        let d = cross_deck(&mut b, z0, z1, i > 0, i < 3, slate);
        b.join(d, fr[i + 1], v(0.9, 0.3, (z0 + z1) * 0.5 + 0.1));
        b.join(d, fr[i + 1], v(-0.9, 0.3, (z0 + z1) * 0.5 + 0.1));
        cross.push(d);
    }

    // ---- three tanks in their skirts ----
    let mut tanks = vec![];
    for (i, z) in TANKS.into_iter().enumerate() {
        let k = skirt(&mut b, z, ochre);
        for (d, h) in [(decks[i * 2], v(-2.6, 0.1, z)), (decks[i * 2 + 1], v(2.6, 0.1, z)), (cross[i], v(0.0, 0.2, z - 2.3)), (cross[i + 1], v(0.0, 0.2, z + 2.3))] { b.join_as(k, d, h, Kind::Weld, Line::None); }
        let t = b.ball("Nitrogen tank", Style::Dewar, Bay::Vault, Mat::Paint, bone, v(0.0, TY, z), v(R, R, R));
        b.role(t, Role::ColdTank);
        b.parts[t].param = [i as f32 + 1.0, 0.0, 0.0, 0.0];
        b.label(t, ["1", "2", "3"][i]);
        for a in [45.0f32, 135.0, 225.0, 315.0] { let a = a.to_radians(); b.join_as(t, k, v(a.sin() * 2.7, 0.9, z + a.cos() * 2.7), Kind::Latch, Line::None); }
        let d = b.rod("Fill dome", Style::Valve, Bay::Workshop, Mat::Steel, steel, v(0.0, TY + R - 0.04, z), v(0.0, TY + R + 0.3, z), 0.42, 0.3);
        b.join(d, t, v(-1.0, 3.8, z));
        tanks.push(t);
    }

    // ---- cold pipes along the starboard deck ----
    let (px, py, pr, pipe) = (2.42f32, -0.26f32, 0.13f32, c(0x9aa3a8));
    let line = |b: &mut Builder, name, pts: &[V3], which: f32| { let i = b.run(name, Role::ColdLine, pts, pr, pipe); b.parts[i].param = [which, 0.0, 0.0, 0.0]; b.parts[i].content = 1.0; b.parts[i].kpa = 300.0; i };
    let valve = |b: &mut Builder, name, role, p0: V3, p1: V3, on: bool, which: f32| { let i = b.rod(name, Style::Valve, Bay::Workshop, Mat::Paint, if role == Role::ColdVent { blue } else { ochre }, p0, p1, 0.2, 0.2); b.role(i, role); b.parts[i].on = on; b.parts[i].param = [which, 0.0, 0.0, 0.0]; i };
    let at = |z: f32| v(px, py, z);
    let front = line(&mut b, "Front line", &[at(-8.86), at(-4.6)], 1.0);
    let middle = line(&mut b, "Middle line", &[at(-4.0), at(0.5)], 2.0);
    let aft = line(&mut b, "Aft line", &[at(1.1), at(5.5)], 3.0);
    let x1 = valve(&mut b, "Cross valve", Role::ColdValve, at(-4.5), at(-4.1), false, 1.0);
    let x2 = valve(&mut b, "Cross valve", Role::ColdValve, at(0.6), at(1.0), false, 2.0);
    let bv = valve(&mut b, "Bow vent valve", Role::ColdVent, at(-9.36), at(-8.96), false, 1.0);
    let lv = valve(&mut b, "Loading valve", Role::ColdValve, v(2.24, py, -4.95), v(1.56, py, -4.95), false, 3.0);
    let load = line(&mut b, "Loading line", &[v(1.4, py, -4.95), v(-2.45, py, -4.95)], 4.0);
    let up = Y * 0.6;
    let cold = |b: &mut Builder, a: usize, c: usize, h: V3| b.join_as(a, c, h, Kind::Collar, Line::Cold);
    for (a, c, z) in [(bv, front, -8.93f32), (front, x1, -4.53), (x1, middle, -4.07), (middle, x2, 0.57), (x2, aft, 1.03)] { cold(&mut b, a, c, at(z) + up + X * 0.3); }
    cold(&mut b, front, lv, v(2.25, 0.4, -5.05));
    cold(&mut b, lv, load, v(1.5, 0.4, -4.95));
    for (l, zs) in [(front, [-7.6f32, -5.4]), (middle, [-3.2, -0.3]), (aft, [2.1, 3.3])] { for z in zs { let d = decks[if z < -4.95 { 1 } else if z < -0.05 { 3 } else { 5 }]; b.join(l, d, v(px + 0.6, 0.1, z)); } }
    b.join(aft, side(4, 7), v(px - 0.6, 0.1, 4.95));
    b.join(load, cross[1], v(0.9, 0.3, -4.7));
    b.join(load, cross[1], v(-0.9, 0.3, -4.7));
    let flange = b.rod("Loading flange", Style::Valve, Bay::Workshop, Mat::Steel, steel, v(-2.55, py, -4.95), v(-2.86, py, -4.95), 0.16, 0.24);
    b.join_as(flange, load, v(-2.6, 0.4, -4.95), Kind::Collar, Line::Cold);
    for i in 0..3 {
        let z = TANKS[i] + 1.5;
        let n = i as f32 + 1.0;
        let k = valve(&mut b, "Tank valve", Role::TankValve, v(1.6, 0.6, z), v(1.95, 0.6, z), i < 2, n);
        b.join_as(k, tanks[i], v(1.7, 1.4, z + 0.2), Kind::Collar, Line::Cold);
        let l = line(&mut b, "Tank spur", &[v(2.08, 0.6, z), v(px, 0.6, z), v(px, 0.0, z)], n);
        cold(&mut b, k, l, v(2.0, 1.3, z + 0.1));
        cold(&mut b, l, [front, middle, aft][i], v(px + 0.5, 0.1, z));
    }
    // the bow vent goes up a mast, clear of everything
    let mast = b.run("Vent mast", Role::Plain, &[at(-9.48), at(-10.1), v(1.5, -0.32, -10.4), v(1.5, 4.7, -10.4)], 0.12, steel);
    b.join_as(mast, bv, at(-9.42) + up, Kind::Collar, Line::Cold);
    b.join(mast, side(0, 7), v(0.9, 0.0, -10.4));

    // ---- aft line down through the deck, through the lock and the pump room to the engines ----
    let iy = -0.8f32;
    let e1 = line(&mut b, "Engine line", &[v(px, iy, 5.5), v(px, iy, 6.18)], 5.0);
    b.parts[e1].param[1] = 1.0;
    b.seam(aft, e1, v(px, -0.47, 5.5), X, Z, Y, v(0.24, 0.2, 0.14), Kind::Collar, Line::Cold, true);
    let e2 = line(&mut b, "Engine line", &[v(px, iy, 6.62), v(px, iy, 9.55)], 5.0);
    b.parts[e2].param[1] = 1.0;
    b.seam(e1, e2, v(px, iy, 6.4), X, -Y, Z, v(0.24, 0.24, 0.14), Kind::Collar, Line::Cold, false);
    b.join(e2, side(5, 1), v(2.3, -1.5, 8.4));
    b.join(e1, side(4, 1), v(2.3, -1.5, 5.9));
    let sv = valve(&mut b, "Stern vent valve", Role::ColdVent, v(px, iy, 9.7), v(px, iy, 10.3), false, 2.0);
    cold(&mut b, e2, sv, v(2.0, -1.3, 9.66));
    let kp = b.run("Kettle pipe", Role::Plain, &[v(px, iy, 10.42), v(px, iy, 10.98)], 0.12, steel);
    b.join_as(kp, sv, v(2.0, -1.3, 10.34), Kind::Collar, Line::Cold);

    // ---- stern: thrust frame and four kettle engines ----
    let mut p = vec![];
    for x in [-1.5f32, 1.5] { p.push(Prim::new(Form::Box, v(0.15, 2.35, 0.14)).at(v(x, 0.0, 0.0), QI)); }
    for y in [-1.05f32, 1.85] { p.push(Prim::new(Form::Box, v(1.34, 0.13, 0.12)).at(v(0.0, y, 0.0), QI)); }
    let frame = b.part("Thrust frame", Style::Truss, Bay::Press, Mat::Paint, ochre, p, v(0.0, -0.85, 11.45), QI);
    for (x, y) in [(-1.5f32, -2.6f32), (1.5, -2.6), (-1.5, -0.9), (1.5, -0.9)] { b.join(frame, stern, v(x * 0.75, y, 11.5)); }
    let manifold = b.run("Kettle manifold", Role::Plain, &[v(px, iy, 11.45), v(px, iy, 12.3), v(-1.5, iy, 12.3)], 0.12, steel);
    for x in [-1.5f32, 1.5] {
        let m = b.parts[manifold].pos;
        b.parts[manifold].prims.push(Prim::new(Form::Cone(0.1, 0.1), v(0.1, 0.1, 0.9)).at(v(x, iy + 0.0, 12.3) - m, Q::frame(Y, Z)));
    }
    let p = &mut b.parts[manifold];
    p.half = p.prims.iter().fold(ZERO, |a, q| a.max(q.pos.abs() + q.bound()));
    p.radius = p.prims.iter().map(|q| q.pos.len() + q.radius()).fold(0.0, f32::max);
    b.seam(kp, manifold, v(px, iy, 11.2), X, Y, Z, v(0.24, 0.24, 0.14), Kind::Collar, Line::Cold, true);
    for x in [-1.5f32, 1.5] { for y in [iy - 1.45, iy + 1.45] {
        let e = b.rod("Kettle engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(x, y, 11.62), v(x, y, 12.95), 0.5, 0.5);
        b.join(e, frame, v(x * 1.6, y, 11.75));
        b.join_as(e, manifold, v(x * 0.7, iy + (y - iy) * 0.55, 12.6), Kind::Collar, Line::Cold);
        let n = b.bell("Engine bell", v(x, y, 12.98), v(x, y, 14.0), 0.26, 0.55);
        b.join(n, e, v(x * 1.5, y, 13.1));
    } }

    // ---- tower ----
    let to = chamfered(0.82, 0.88);
    let ts = |z| Station(z, 2.1, 2.915, DECK + 2.915);
    let tst = [ts(7.1), ts(8.75), ts(10.4)];
    let win = (0.0f32, 1.5f32, 3.55f32, 4.8f32);
    let t0 = b.bulkhead("Tower wall", tst[0], &to, 0.0, 0.14, cream, Some(win));
    let t1 = b.ring(tst[1], &to, 0.15, slate);
    let t2 = b.bulkhead("Tower wall", tst[2], &to, 0.0, 0.14, cream, None);
    for t in [t0, t2] { b.parts[t].rooms = [ctrl, NOROOM]; }
    let tsk = b.loft(&tst, &to, &[t0, t1, t2], &[ctrl, ctrl], |s, i| match i { 3 => None, 7 => skin("Tower roof", ochre), 1 | 5 => Some(Skin { label: if s == 0 { "" } else { "6" }, ..skin("Tower side", cream).unwrap() }), _ => skin("Tower corner", hull) });
    let glass = b.part("Bridge window", Style::Glass, Bay::Vault, Mat::Glass, c(0xbfd9e6), vec![Prim::new(Form::Box, v(1.58, 0.045, 0.7))], v(0.0, 4.175, 6.98), Q::frame(Y, -Z));
    b.parts[glass].rooms = [ctrl, NOROOM];
    for x in [-1.0f32, 1.0] { let j = b.join(glass, t0, v(x, 5.4, 6.8)); b.joints[j].seal = true; }
    // the pump room roof is the tower floor, with a hatch through it
    let (hx, hz, hh) = (-0.8f32, 9.6f32, 0.62f32);
    let holed = |x0: f32, x1: f32, z0: f32, z1: f32, th: f32| {
        let m = v((x0 + x1) * 0.5, 0.0, (z0 + z1) * 0.5);
        [(x0, x1, z0, hz - hh), (x0, x1, hz + hh, z1), (x0, hx - hh, hz - hh, hz + hh), (hx + hh, x1, hz - hh, hz + hh)].map(|(a, b, c, d)| Prim::new(Form::Box, v((b - a) * 0.5, th, (d - c) * 0.5)).at(v((a + b) * 0.5, 0.0, (c + d) * 0.5) - m, QI)).to_vec()
    };
    let roof = b.part("Hatch deck", Style::Deck, Bay::Press, Mat::Steel, slate, holed(-2.68, 2.68, 6.42, 11.18, 0.07), v(0.0, DECK - 0.07, 8.8), QI);
    b.parts[roof].rooms = [pump, ctrl];
    for (f, z) in [(w5, 6.7f32), (stern, 10.95)] { for x in [-2.35f32, 2.35] { let j = b.join(roof, f, v(x, 0.2, z)); b.joints[j].seal = true; } }
    for (t, z) in [(t0, 6.6f32), (t2, 10.9)] { for x in [-1.0f32, 1.0] { b.join(t, roof, v(x, 0.1, z)); } }
    let hatch = b.bx("Tower hatch", Style::Door, Bay::Workshop, Mat::Paint, ochre, v(hx, DECK - 0.2, hz), v(hh + 0.07, 0.05, hh + 0.07));
    b.parts[hatch].role = Role::Door;
    b.parts[hatch].slide = v(1.4, 0.0, 0.0);
    b.parts[hatch].rooms = [pump, ctrl];
    b.join(hatch, roof, v(hx + 0.3, -1.6, hz - hh - 0.2));
    let cd = b.part("Control deck", Style::Deck, Bay::Press, Mat::Steel, slate, holed(-1.7, 1.7, 7.2, 10.3, 0.05), v(0.0, 2.3, 8.75), QI);
    b.join(cd, t0, v(1.0, 2.9, 7.5));
    b.join(cd, t2, v(1.0, 2.9, 10.0));
    b.join(cd, t1, v(1.4, 3.0, 8.4));
    let nav = b.rod("Signal mast", Style::Mast, Bay::Workshop, Mat::Steel, steel, v(0.9, 5.42, 9.6), v(0.9, 7.4, 9.6), 0.12, 0.07);
    b.join(nav, tsk[1][7].unwrap(), v(0.3, 5.7, 9.6));
    let lamp = b.bx("Signal box", Style::Pod, Bay::Workshop, Mat::Dark, ink, v(-0.8, 5.65, 8.0), v(0.5, 0.22, 0.4));
    b.join(lamp, tsk[0][7].unwrap(), v(-0.1, 5.8, 8.0));
    for x in [-1.5f32, 1.5] {
        let k = b.beam("Frame brace", Style::Beam, Bay::Press, Mat::Paint, ochre, v(x, 1.0, 10.49), v(x, 1.0, 11.3), 0.1, 0.12);
        b.join(k, t2, v(x * 0.6, 1.3, 10.6));
        b.join(k, frame, v(x * 0.6, 1.3, 11.2));
    }

    // ---- the shade ----
    let mut ribs = vec![];
    for z in RIBS {
        let mut p = vec![];
        let c0 = arc(20.0, HOOD, z);
        for k in 0..3 {
            let (a, d) = (arc(STRIPS[k], HOOD, z), arc(if k == 2 { STRIPS[3] + 4.0 } else { STRIPS[k + 1] }, HOOD, z));
            let x = (d - a).norm();
            let out = x.cross(Z);
            let out = if out.dot((a + d) * 0.5 - v(0.0, TY, z)) < 0.0 { -out } else { out };
            p.push(Prim::new(Form::Box, v((d - a).len() * 0.5 + 0.05, 0.11, 0.11)).at((a + d) * 0.5 + out * 0.125 - c0, Q::axes(x, out, x.cross(out))));
        }
        let (a, d) = (arc(STRIPS[0], HOOD + 0.12, z), v(2.93, -1.75, z));
        p.push(Prim::new(Form::Box, v(0.16, 0.11, (d - a).len() * 0.5 - 0.02)).at((a + d) * 0.5 - c0, Q::frame(d - a, Z)));
        let r = b.part("Shade rib", Style::Truss, Bay::Press, Mat::Paint, ochre, p, c0, QI);
        let sp = side(if z < -4.95 { 1 } else if z < -0.05 { 2 } else if z < 4.6 { 3 } else { 5 }, 1);
        b.join_as(r, sp, v(3.2, -2.1, z), Kind::Weld, Line::None);
        b.join_as(r, sp, v(3.1, -1.2, z), Kind::Weld, Line::None);
        ribs.push(r);
    }
    for i in 0..4 {
        for k in 0..3 {
            let (z0, z1) = (RIBS[i], RIBS[i + 1]);
            let q = [arc(STRIPS[k], HOOD, z0), arc(STRIPS[k + 1], HOOD, z0), arc(STRIPS[k + 1], HOOD, z1), arc(STRIPS[k], HOOD, z1)];
            let m = (STRIPS[k] + STRIPS[k + 1]) * 0.5;
            let name = ["Low shade panel", "Middle shade panel", "High shade panel"][k];
            let n = b.panel(Skin { name, label: "", style: Style::Cells, mat: Mat::Foil, bay: Bay::Press, tint: cells }, q, arc(m, 1.0, 0.0) - v(0.0, TY, 0.0), 0.09, 0.02);
            for (r, z) in [(ribs[i], z0 + 0.6), (ribs[i + 1], z1 - 0.6)] { b.join(n, r, arc(m, HOOD + 0.6, z)); }
        }
        let y = arc(STRIPS[3] + 2.4, HOOD + 0.12, 0.0);
        let r = b.beam("Shade rail", Style::Beam, Bay::Press, Mat::Steel, foil, v(y.x, y.y, RIBS[i] + 0.13), v(y.x, y.y, RIBS[i + 1] - 0.13), 0.09, 0.09);
        b.join(r, ribs[i], v(y.x - 0.4, y.y + 0.5, RIBS[i] + 0.4));
        b.join(r, ribs[i + 1], v(y.x - 0.4, y.y + 0.5, RIBS[i + 1] - 0.4));
    }

    // ---- power ----
    let wt = c(0x1c1d20);
    let bat = b.bx("Battery bank", Style::Battery, Bay::Workshop, Mat::Dark, hull, v(-1.75, -2.44, 7.2), v(0.5, 0.56, 0.55));
    b.role(bat, Role::Source);
    b.join(bat, floor[5], v(-0.7, -2.6, 7.2));
    let brk = b.bx("Breaker", Style::Breaker, Bay::Workshop, Mat::Paint, ochre, v(-1.7, -2.3, 8.05), v(0.6, 0.7, 0.26));
    b.role(brk, Role::Breaker);
    b.parts[brk].param[3] = 1.0; // its face is towards the middle of the room
    b.join(brk, floor[5], v(-0.6, -2.7, 8.05));
    let heat = b.bx("Heater set", Style::Pump, Bay::Workshop, Mat::Paint, rust, v(-1.75, -2.4, 9.15), v(0.5, 0.6, 0.8));
    b.join(heat, floor[5], v(-0.7, -2.6, 9.15));
    b.join_as(bat, brk, v(-1.7, -1.2, 7.78), Kind::Plug, Line::Power);
    b.join_as(heat, brk, v(-1.7, -1.2, 8.33), Kind::Plug, Line::Power);
    let (wx, wy) = (-2.43f32, -1.15f32);
    let wa = b.run("Power run", Role::Wire, &[v(-1.75, -1.5, 8.05), v(wx, wy, 8.05), v(wx, wy, 6.6)], 0.08, wt);
    b.join_as(wa, brk, v(-1.2, -1.2, 8.1), Kind::Plug, Line::Power);
    let wb = b.run("Power run", Role::Wire, &[v(wx, wy, 6.2), v(wx, wy, 4.8)], 0.08, wt);
    b.seam(wb, wa, v(wx, wy, 6.4), X, Y, Z, v(0.18, 0.18, 0.14), Kind::Plug, Line::Power, false);
    let wc = b.run("Power run", Role::Wire, &[v(wx, wy, 4.4), v(wx, wy, -7.9)], 0.08, wt);
    b.seam(wc, wb, v(wx, wy, 4.6), X, Y, Z, v(0.18, 0.18, 0.14), Kind::Plug, Line::Power, false);
    b.join(wa, side(5, 5), v(-1.9, -1.0, 7.3));
    b.join(wb, side(4, 5), v(-1.9, -1.0, 5.5));
    for (z, s) in [(-6.4f32, 1usize), (-1.6, 2), (3.4, 3)] { b.join(wc, side(s, 5), v(-1.9, -1.0, z)); }
    for z in TANKS {
        let i = if z < -5.0 { 1 } else if z < 0.0 { 2 } else { 3 };
        let k = b.rod("Booster pump", Style::Pump, Bay::Workshop, Mat::Paint, hull, v(-1.5, -3.0, z), v(-1.5, -2.0, z), 0.42, 0.42);
        b.join(k, floor[i], v(-0.7, -2.6, z));
        let w = b.run("Power run", Role::Wire, &[v(wx, wy - 0.24, z), v(wx, -1.72, z), v(-1.62, -1.86, z)], 0.07, wt);
        b.join_as(w, wc, v(-1.9, -1.2, z), Kind::Plug, Line::Power);
        b.join_as(w, k, v(-1.0, -1.6, z), Kind::Plug, Line::Power);
    }

    // ---- air valves ----
    for (p, s, room) in [(v(-2.9, -1.7, 5.5), side(4, 5), lock), (v(-2.9, -1.7, 9.2), side(5, 5), pump), (v(-2.1, 2.6, 7.9), tsk[0][5].unwrap(), ctrl)] {
        let i = b.rod("Air valve", Style::Valve, Bay::Workshop, Mat::Paint, blue, p, p - X * 0.34, 0.2, 0.2);
        b.role(i, Role::AirValve);
        b.parts[i].rooms = [room, NOROOM];
        b.join(i, s, p + v(-0.2, 0.7, 0.0));
    }

    // ---- outside fittings ----
    for (z, s) in [(-7.4f32, 1usize), (-2.5, 2), (2.4, 3)] {
        let f = b.rod("Fender", Style::Fender, Bay::Workshop, Mat::Rubber, ink, v(-3.18, -2.5, z - 0.7), v(-3.18, -2.5, z + 0.7), 0.27, 0.27); // below the name
        b.join(f, side(s, 5), v(-3.1, -2.45, z + 0.95));
    }
    for (i, z) in [(0usize, -7.2f32), (2, -2.5), (4, 2.3)] {
        let h = 0.55;
        let m = v(-2.6, DECK + h * 0.5, z);
        let mut p = vec![Prim::new(Form::Box, v(0.03, 0.03, 1.7)).at(v(0.0, h * 0.5, 0.0), QI)];
        for k in -1..=1 { p.push(Prim::new(Form::Box, v(0.035, h * 0.5 - 0.02, 0.035)).at(v(0.0, -0.01, k as f32 * 1.6), QI)); }
        let r = b.part("Deck rail", Style::Rail, Bay::Press, Mat::Paint, ochre, p, m, QI);
        b.join(r, decks[i], v(-2.2, 0.0, z));
    }

    // ---- mooring room ----
    let y0 = -3.015;
    let wn = b.bx("Mooring winch", Style::Winch, Bay::Workshop, Mat::Paint, ochre, v(1.0, y0 + 0.45, -10.35), v(0.36, 0.45, 0.6));
    b.join(wn, floor[0], v(0.2, y0 + 0.3, -10.35));
    let rf = b.rod("Fender", Style::Fender, Bay::Workshop, Mat::Rubber, ink, v(-1.05, y0 + 0.28, -11.1), v(-1.05, y0 + 0.28, -9.8), 0.27, 0.27);
    b.join(rf, floor[0], v(-0.4, y0 + 0.3, -10.3));
    // ---- walkway ----
    for (i, z) in [(1usize, -5.9f32), (2, -4.0), (3, 0.9)] {
        let k = b.bx("Locker", Style::Locker, Bay::Vault, Mat::Paint, ochre, v(1.75, y0 + 0.8, z), v(0.32, 0.8, 0.45));
        b.join(k, floor[i], v(0.9, y0 + 0.3, z));
    }
    let gk = b.crate_("Gasket case", c(0x7a4a2b), v(1.6, y0 + 0.3, -8.4), v(0.4, 0.3, 0.45));
    b.join(gk, floor[1], v(0.7, y0 + 0.3, -8.4));
    let gk = b.crate_("Gasket case", c(0x7a4a2b), v(1.6, y0 + 0.3, 3.6), v(0.4, 0.3, 0.45));
    b.join(gk, floor[3], v(0.7, y0 + 0.3, 3.6));
    let spare = b.rod("Spare pipe", Style::Pipe, Bay::Workshop, Mat::Steel, pipe, v(1.7, y0 + 0.16, -3.2), v(1.7, y0 + 0.16, -0.5), 0.15, 0.15);
    b.join(spare, floor[2], v(1.1, y0 + 0.3, -1.8));
    // ---- lock and pump room ----
    let sl = b.bx("Suit locker", Style::Locker, Bay::Vault, Mat::Paint, cream, v(-1.75, y0 + 0.8, 5.5), v(0.32, 0.8, 0.5));
    b.join(sl, floor[4], v(-0.9, y0 + 0.3, 5.5));
    let bp = b.rod("Boil-off pump", Style::Pump, Bay::Workshop, Mat::Paint, hull, v(1.5, y0, 8.2), v(1.5, y0 + 1.1, 8.2), 0.5, 0.5);
    b.join(bp, floor[5], v(0.6, y0 + 0.3, 8.2));
    let gr = b.bx("Gauge board", Style::Gauge, Bay::Workshop, Mat::Steel, steel, v(1.4, y0 + 0.8, 10.6), v(0.6, 0.8, 0.28));
    b.join(gr, floor[5], v(1.3, y0 + 0.3, 9.9));
    let ld = b.part("Ladder", Style::Rail, Bay::Press, Mat::Steel, steel, { let mut p: Vec<Prim> = [-0.26f32, 0.26].map(|x| Prim::new(Form::Box, v(0.035, 1.15, 0.035)).at(v(x, 0.0, 0.0), QI)).to_vec(); for k in 0..6 { p.push(Prim::new(Form::Box, v(0.24, 0.025, 0.025)).at(v(0.0, k as f32 * 0.38 - 0.95, 0.0), QI)); } p }, v(-0.7, y0 + 1.16, 10.5), QI);
    b.join(ld, floor[5], v(-0.7, y0 + 0.3, 10.0));
    // ---- tower: bunks below, controls above ----
    let y1 = DECK + 0.01;
    for x in [-1.0f32, 1.0] {
        let k = b.bx("Crew bunk", Style::Bunk, Bay::Workshop, Mat::Dark, hull, v(x * 1.15, y1 + 0.36, 7.95), v(0.4, 0.36, 0.7));
        b.join(k, roof, v(x * 0.4, y1 + 0.3, 7.95));
    }
    let lk = b.bx("Locker", Style::Locker, Bay::Vault, Mat::Paint, ochre, v(1.2, y1 + 0.8, 9.65), v(0.36, 0.8, 0.42));
    b.join(lk, roof, v(0.4, y1 + 0.3, 9.65));
    let y2 = 2.36;
    let cs = b.bx("Load console", Style::Console, Bay::Workshop, Mat::Dark, hull, v(0.0, y2 + 0.5, 7.62), v(1.1, 0.5, 0.34));
    b.join(cs, cd, v(0.0, y2 + 0.3, 8.3));
    for x in [-0.6f32, 0.6] {
        let k = b.bx("Seat", Style::Seat, Bay::Workshop, Mat::Dark, rust, v(x, y2 + 0.45, 8.45), v(0.28, 0.45, 0.3));
        b.join(k, cd, v(x * 0.3, y2 + 0.3, 8.6));
    }
    let gr = b.bx("Tank gauges", Style::Gauge, Bay::Workshop, Mat::Steel, steel, v(1.2, y2 + 0.8, 9.9), v(0.4, 0.8, 0.28));
    b.join(gr, cd, v(1.0, y2 + 0.3, 9.4));

    // ---- lights ----
    let (warm, cool, red) = (v(1.0, 0.74, 0.45) * 4.5, v(0.65, 0.85, 1.0) * 4.0, v(1.0, 0.5, 0.28) * 4.0);
    let l = |b: &Builder, r: u8| (b.rooms[r as usize].lo, b.rooms[r as usize].hi);
    let (lo, hi) = l(&b, walk);
    b.lamp(f2, v(1.9, -0.95, -5.12), v(-0.4, -1.0, -0.6), cool, lo, hi);
    b.lamp(f3, v(1.9, -0.95, -0.22), v(-0.4, -1.0, -0.6), cool, lo, hi);
    b.lamp(w4, v(1.9, -0.95, 4.45), v(-0.4, -1.0, -0.6), cool, lo, hi);
    let (lo, hi) = l(&b, moor);
    b.lamp(w1, v(0.0, -0.85, -9.55), v(0.0, -1.0, -0.6), warm, lo, hi);
    let (lo, hi) = l(&b, lock);
    b.lamp(w5, v(0.0, -0.85, 6.25), v(0.0, -1.0, -0.6), warm, lo, hi);
    let (lo, hi) = l(&b, pump);
    b.lamp(w5, v(0.8, -0.9, 6.55), v(0.0, -0.9, 0.7), red, lo, hi);
    b.lamp(stern, v(0.8, -0.9, 11.05), v(0.0, -0.9, -0.7), red, lo, hi);
    let (lo, hi) = l(&b, ctrl);
    b.lamp(t2, v(0.6, 5.0, 10.25), v(0.0, -0.8, -0.7), warm, lo, hi);
    b.lamp(cd, v(0.6, 2.18, 9.0), v(0.0, -1.0, 0.0), warm, lo, hi);
    b.lamp(t0, v(-0.7, 5.05, 7.25), v(-0.1, -0.8, 0.7), warm, lo, hi);
    b.lamp(cd, v(-0.9, 2.18, 7.6), v(-0.2, -0.9, 0.4), warm, lo, hi);
    b.finish(SHADE, v(4.2, 1.6, -17.0))
}
