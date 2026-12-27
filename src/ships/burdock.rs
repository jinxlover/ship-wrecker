//! Slow Burdock, an asteroid prospector: three sprung grab legs clenched round a core drill and its fuel tank,
//! a short six-sided drum with the driller's cab on one shoulder, and one engine on the drill's own line.
use super::*;

/// Angles run clockwise from the top, seen from the stern.
fn at(deg: f32, r: f32, z: f32) -> V3 { let a = deg.to_radians(); v(a.sin() * r, a.cos() * r, z) }
/// Stands a part on the flat of the drum that faces `deg`: x along the flat, y outwards, z aft.
fn on(deg: f32) -> Q { let a = deg.to_radians(); Q::axes(v(a.cos(), -a.sin(), 0.0), v(a.sin(), a.cos(), 0.0), Z) }
fn stick(p: V3, q: V3, w: f32, m: V3) -> Prim { Prim::new(Form::Box, v(w, w, (q - p).len() * 0.5)).at((p + q) * 0.5 - m, Q::frame(q - p, Y)) }
fn cone(p: V3, q: V3, r0: f32, r1: f32, m: V3) -> Prim { Prim::new(Form::Cone(r0, r1), v(r0.max(r1), r0.max(r1), (q - p).len() * 0.5)).at((p + q) * 0.5 - m, Q::frame(q - p, Y)) }
/// Six short bars round the axis.
fn hoop(r: f32, z: f32, w: f32, m: V3) -> Vec<Prim> { (0..6).map(|k| stick(at(k as f32 * 60.0, r, z), at(k as f32 * 60.0 + 60.0, r, z), w, m)).collect() }
/// A collar that sits round the pipe it joins: `join_as` finds the place, this puts it on the pipe's own axis.
fn ring_on(b: &mut Builder, i: usize, j: usize, hint: V3, line: Line) {
    let k = b.join_as(i, j, hint, Kind::Collar, line);
    let at = b.joints[k].pos;
    let mut best: Option<(f32, V3, V3)> = None;
    for (n, s) in [(i, 1.0f32), (j, -1.0)] {
        let p = &b.parts[n];
        for g in &p.prims {
            let Form::Cone(r, _) = g.form else { continue };
            let (mid, axis) = (p.pos + p.rot.rot(g.pos), p.rot.rot(g.rot.rot(Z)));
            let t = (at - mid).dot(axis).clamp(-g.half.z, g.half.z);
            let q = mid + axis * t;
            // thin pipe first, then a tank or a drum
            let cost = (at - q).len() + if r > 0.2 { 1.0 } else { 0.0 };
            if best.is_none_or(|x| cost < x.0) { best = Some((cost, q, axis * if t > 0.0 { -s } else { s })); }
        }
    }
    let Some((_, q, z)) = best else { return };
    let mut y = (hint - q).off(z);
    if y.len() < 0.05 { y = Y.off(z); }
    let y = y.norm();
    let rot = Q::axes(y.cross(z), y, z);
    let on = [i, j].map(|n| { let p = &b.parts[n]; (n, p.rot.inv(q - p.pos), p.rot.conj().mul(rot)) });
    let s = &mut b.joints[k];
    (s.pos, s.rot, s.on) = (q, rot, on);
}

const LEGS: [f32; 3] = [0.0, 120.0, 240.0];
const R: f32 = 1.9;
const FLOOR: f32 = -1.25;

pub fn build(mut b: Builder) -> Ship {
    // house paint, the hire band, and whatever the repairs came in
    let (putty, plum, olive, sky, primer) = (c(0x9c9482), c(0x5e3a52), c(0x5f6440), c(0x5b7487), c(0x8a4433));
    let (ink, slate, steel, red, brass, yellow) = (c(0x2a2c2e), c(0x4d5153), c(0x868c90), c(0xa8301f), c(0xa9873f), c(0xc9a227));

    // ---- drum ----
    let o = round(6);
    let st = [Station(-2.5, R, R, 0.0), Station(0.3, R, R, 0.0), Station(3.1, R, R, 0.0)];
    let core = b.room("core room", v(-1.8, -1.7, -2.4), v(1.8, 1.7, 0.2), 0.0);
    let cabin = b.room("cabin", v(-1.8, -1.7, 0.4), v(1.8, 1.7, 3.0), 0.0);
    let way = (0.0f32, 0.6f32, FLOOR + 0.05, FLOOR + 1.95);
    let front = b.bulkhead("Front bulkhead", st[0], &o, 0.15, 0.2, putty, Some((0.0, 0.3, -0.3, 0.3)));
    let mid = b.bulkhead("Bulkhead", st[1], &o, 0.15, 0.16, slate, Some(way));
    let after = b.bulkhead("After bulkhead", st[2], &o, 0.15, 0.16, putty, Some(way));
    b.parts[front].rooms = [core, NOROOM];
    b.parts[mid].rooms = [core, cabin];
    b.parts[after].rooms = [cabin, NOROOM];
    // flats clockwise from the upper right: 0 core hatch, 1 lower right, 2 belly, 3 lower left, 4 cab, 5 top
    let sk = b.loft(&st, &o, &[front, mid, after], &[core, cabin], |s, i| match (s, i) {
        (0, 0) | (0, 4) => None,
        (0, 3) => skin("Drum plate", olive),
        (1, 0) => skin("Drum plate", sky),
        (_, 2) => skin("Belly plate", ink),
        (1, 4) | (1, 1) => Some(Skin { label: "TENPEG HIRE 31", ..skin("Drum plate", plum).unwrap() }),
        (1, _) => skin("Drum plate", plum),
        _ => skin("Drum plate", putty),
    });
    let keel = b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Paint, ink, v(0.0, -1.5, 1.41), v(0.22, 0.14, 3.79));
    // the yard holds the keel and all three bulkheads, so a few cuts do not set the ship loose in big lumps
    for i in [keel, front, mid, after] { b.parts[i].anchor = true; }
    b.join(keel, front, v(-0.8, -0.9, -2.0));
    b.join(keel, mid, v(0.8, -1.4, 0.6));
    b.join(keel, after, v(0.7, -1.5, 3.6));
    let deck = [("Core room deck", -1.1f32, front, mid), ("Cabin deck", 1.7, mid, after)].map(|(n, z, f, a)| {
        let d = b.bx(n, Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, FLOOR - 0.05, z), v(1.2, 0.05, 1.27));
        b.join(d, f, v(0.8, -0.7, z - 1.2));
        b.join(d, a, v(-0.8, -0.7, z + 1.2));
        d
    });
    b.door("Core room door", mid, way, 1.0, -1.0, [core, cabin], olive);
    b.door("Cabin door", after, way, 1.0, -1.0, [cabin, NOROOM], red);

    // ---- the open core hatch, its rim and its cover ----
    let q = on(60.0);
    let m = at(60.0, R + 0.02, -1.1);
    let coam = b.part("Hatch coaming", Style::Deck, Bay::Press, Mat::Paint, plum, vec![
        Prim::new(Form::Box, v(0.08, 0.1, 1.3)).at(v(-0.99, 0.0, 0.0), QI), Prim::new(Form::Box, v(0.08, 0.1, 1.3)).at(v(0.99, 0.0, 0.0), QI),
        Prim::new(Form::Box, v(0.9, 0.1, 0.08)).at(v(0.0, 0.0, -1.22), QI), Prim::new(Form::Box, v(0.9, 0.1, 0.08)).at(v(0.0, 0.0, 1.22), QI)], m, q);
    b.join_as(coam, front, m + q.rot(v(0.3, 0.7, -1.7)), Kind::Weld, Line::None);
    b.join_as(coam, mid, m + q.rot(v(0.3, 0.8, 1.6)), Kind::Weld, Line::None);
    let cover = b.part("Hatch cover", Style::Skin, Bay::Press, Mat::Paint, sky, vec![Prim::new(Form::Plate([-0.72, 0.72, -0.72, 0.72]), v(0.72, 0.05, 1.12))], m + q.rot(v(-1.06, 0.86, 0.0)), q.mul(Q::axes(Y, -X, Z)));
    for z in [-0.75f32, 0.75] { b.join(cover, coam, m + q.rot(v(-1.6, 0.3, z))); }

    // ---- driller's cab, on the upper left flat ----
    let q = on(300.0);
    let (cy, cz, h) = (R + 0.76, -1.1f32, v(1.0, 0.8, 1.27));
    let m = at(300.0, cy, cz);
    let place = |l: V3| m + q.rot(l);
    let mut bars = vec![];
    for x in [-1.0f32, 1.0] {
        for z in [-1.0f32, 1.0] { bars.push(Prim::new(Form::Box, v(0.07, h.y, 0.07)).at(v(x * (h.x - 0.07), 0.0, z * (h.z - 0.07)), QI)); }
        for y in [-1.0f32, 1.0] { bars.push(Prim::new(Form::Box, v(0.07, 0.07, h.z - 0.14)).at(v(x * (h.x - 0.07), y * (h.y - 0.07), 0.0), QI)); }
    }
    for z in [-1.0f32, 1.0] { for y in [-1.0f32, 1.0] { bars.push(Prim::new(Form::Box, v(h.x - 0.14, 0.07, 0.07)).at(v(0.0, y * (h.y - 0.07), z * (h.z - 0.07)), QI)); } }
    let cage = b.part("Cab frame", Style::Frame, Bay::Press, Mat::Steel, yellow, bars, m, q);
    b.join_as(cage, front, place(v(0.4, -0.5, -2.0)), Kind::Weld, Line::None);
    b.join_as(cage, mid, place(v(0.4, 0.3, 2.0)), Kind::Weld, Line::None);
    for (f, x) in [(5usize, 1.0f32), (3, -1.0)] { b.join(cage, sk[0][f].unwrap(), place(v(x * 2.2, -0.7, 0.2))); }
    let wall = |b: &mut Builder, name, glass: bool, tint, n: V3, l: V3, w: f32, t: f32, hint: V3| {
        let s = if glass { (Style::Glass, Bay::Vault, Mat::Glass) } else { (Style::Skin, Bay::Press, Mat::Paint) };
        let up = if n.y > 0.5 { Z } else { Y };
        let i = b.part(name, s.0, s.1, s.2, tint, vec![Prim::new(Form::Plate([-w, w, -w, w]), v(w, 0.045, t))], place(l + n * 0.045), q.mul(Q::axes(n.cross(up), n, up)));
        b.join(i, cage, place(hint));
        i
    };
    let ice = c(0xbfd9e6);
    wall(&mut b, "Cab window", true, ice, -Z, v(0.0, 0.0, -h.z), 0.98, 0.76, v(0.6, 1.4, -1.9));
    for x in [-1.0f32, 1.0] {
        wall(&mut b, "Cab window", true, ice, X * x, v(x * h.x, 0.0, -0.45), 0.78, 0.76, v(x * 1.7, 1.2, -0.9));
        wall(&mut b, "Cab side", false, if x < 0.0 { putty } else { olive }, X * x, v(x * h.x, 0.0, 0.81), 0.44, 0.78, v(x * 1.7, -0.4, 1.4));
    }
    wall(&mut b, "Cab back", false, putty, Z, v(0.0, 0.0, h.z), 0.98, 0.78, v(-0.6, 1.3, 1.9));
    let roof = wall(&mut b, "Cab roof", false, plum, Y, v(0.0, h.y, 0.0), 1.06, 1.33, v(1.5, 1.3, -0.8));
    b.join(roof, cage, place(v(-1.5, 1.3, 0.9)));
    b.label(roof, "31");
    let desk = b.part("Drill console", Style::Console, Bay::Workshop, Mat::Dark, slate, vec![Prim::new(Form::Box, v(0.62, 0.34, 0.22))], place(v(-0.22, -0.38, -0.95)), q);
    b.join(desk, cage, place(v(-0.3, -1.0, -0.6)));
    let floor = b.part("Cab floor", Style::Deck, Bay::Press, Mat::Steel, slate, vec![Prim::new(Form::Box, v(0.93, 0.03, 0.5))], place(v(0.0, -0.775, 0.35)), q);
    for x in [-1.0f32, 1.0] { b.join(floor, cage, place(v(x * 0.7, -1.2, 0.9))); }
    let seat = b.part("Driller's seat", Style::Seat, Bay::Workshop, Mat::Rubber, ink, vec![Prim::new(Form::Box, v(0.3, 0.46, 0.32))], place(v(0.55, -0.28, 0.35)), q);
    b.join(seat, floor, place(v(-0.2, -0.4, 0.35)));
    let light = b.rod("Search light", Style::Gauge, Bay::Workshop, Mat::Dark, ink, place(v(-0.6, 1.1, -0.9)), place(v(-0.6, 1.1, -1.4)), 0.2, 0.25);
    b.join(light, roof, place(v(-0.6, 0.9, -1.8)));
    let mast = b.rod("Radio mast", Style::Mast, Bay::Workshop, Mat::Steel, steel, place(v(0.6, 0.89, 0.9)), place(v(0.6, 2.5, 0.9)), 0.08, 0.04);
    b.join(mast, roof, place(v(1.0, 1.1, 1.3)));

    // ---- drill and mast ----
    let tri = [60.0f32, 180.0, 300.0];
    let sect = [(-4.96f32, -2.62f32), (-7.36, -5.0)].map(|(z0, z1)| {
        let m = v(0.0, 0.0, (z0 + z1) * 0.5);
        let mut p: Vec<Prim> = tri.iter().map(|&a| stick(at(a, 0.62, z0), at(a, 0.62, z1), 0.075, m)).collect();
        for z in [z0 + 0.06, z1 - 0.06] { p.extend(hoop(0.62, z, 0.05, m)); }
        b.part("Drill mast", Style::Truss, Bay::Press, Mat::Paint, plum, p, m, QI)
    });
    for a in tri { b.join_as(sect[0], front, at(a, 1.3, -3.0), Kind::Weld, Line::None); b.join(sect[0], sect[1], at(a, 1.4, -4.98)); }
    let muz = b.part("Muzzle ring", Style::Truss, Bay::Press, Mat::Steel, steel, hoop(0.66, 0.0, 0.1, ZERO), v(0.0, 0.0, -7.48), QI);
    for a in [60.0f32, 300.0] { b.join_as(muz, sect[1], at(a, 1.4, -7.3), Kind::Weld, Line::None); }
    let m = v(0.0, 0.0, -3.5);
    let head = b.part("Drill head", Style::Engine, Bay::Workshop, Mat::Steel, yellow, vec![
        cone(v(0.0, 0.0, -3.98), v(0.0, 0.0, -3.0), 0.34, 0.34, m), cone(v(0.0, 0.0, -4.28), v(0.0, 0.0, -3.98), 0.15, 0.2, m), cone(v(0.0, 0.0, -3.0), v(0.0, 0.0, -2.74), 0.16, 0.16, m),
        Prim::new(Form::Box, v(0.1, 0.1, 0.4)).at(at(60.0, 0.42, 0.0), on(60.0)), Prim::new(Form::Box, v(0.1, 0.1, 0.4)).at(at(300.0, 0.42, 0.0), on(300.0))], m, QI);
    for a in [60.0f32, 300.0] { b.join(head, sect[0], at(a - 14.0, 1.3, -3.4)); }
    let rod = |b: &mut Builder, z0: f32, z1: f32, x: V3| b.rod("Drill rod", Style::Mast, Bay::Workshop, Mat::Steel, steel, x + Z * z1, x + Z * z0, 0.1, 0.1);
    let r1 = rod(&mut b, -5.9, -4.3, ZERO);
    let r2 = rod(&mut b, -7.5, -5.92, ZERO);
    ring_on(&mut b, r1, head, v(1.0, 0.6, -4.3), Line::None);
    ring_on(&mut b, r1, r2, v(1.0, 0.6, -5.91), Line::None);
    let m = v(0.0, 0.0, -7.75);
    let bit = b.part("Core bit", Style::Truss, Bay::Workshop, Mat::Steel, brass, vec![cone(v(0.0, 0.0, -7.78), v(0.0, 0.0, -7.52), 0.21, 0.13, m), cone(v(0.0, 0.0, -7.95), v(0.0, 0.0, -7.78), 0.17, 0.21, m)], m, QI);
    ring_on(&mut b, bit, r2, v(1.0, 0.8, -7.5), Line::None);
    let screw = b.rod("Feed screw", Style::Mast, Bay::Workshop, Mat::Steel, steel, at(0.0, 0.44, -2.62), at(0.0, 0.44, -4.95), 0.05, 0.05);
    b.join(screw, sect[0], at(8.0, 1.2, -4.9));
    b.join(screw, front, at(20.0, 0.9, -2.8));
    let tube = b.rod("Core tube", Style::Mast, Bay::Workshop, Mat::Steel, steel, v(0.0, 0.0, -2.72), v(0.0, 0.0, -1.2), 0.13, 0.13);
    ring_on(&mut b, tube, head, v(0.4, 0.8, -2.73), Line::None);
    b.join(tube, front, v(0.5, 0.5, -1.8));
    // spare rods ride beside the string they feed
    let q = on(60.0);
    let cradle = b.part("Rod cradle", Style::Truss, Bay::Press, Mat::Paint, primer, [-6.9f32, -5.5].iter().map(|z| Prim::new(Form::Box, v(0.34, 0.09, 0.06)).at(v(0.0, 0.0, z + 6.2), QI)).chain([Prim::new(Form::Box, v(0.06, 0.06, 0.64))]).collect(), at(60.0, 0.8, -6.2), q);
    for z in [-6.9f32, -5.5] { b.join(cradle, sect[1], at(80.0, 1.2, z)); }
    for (x, y) in [(-0.22f32, 0.19f32), (0.0, 0.19), (0.22, 0.19)] {
        let p = at(60.0, 0.8 + y, 0.0) + q.rot(X * x);
        let i = b.rod("Spare rod", Style::Mast, Bay::Workshop, Mat::Steel, steel, p - Z * 7.1, p - Z * 5.2, 0.095, 0.095);
        b.join(i, cradle, at(60.0, 2.0, -6.9) + q.rot(X * (x * 3.0)));
    }

    // ---- legs: sprung open, held shut, latched to the transit stand ----
    let m = v(0.0, 0.0, -9.4);
    let mut p: Vec<Prim> = tri.iter().map(|&a| stick(at(a, 0.64, -7.62), at(a, 0.22, -10.2), 0.06, m)).collect();
    p.push(cone(v(0.0, 0.0, -10.55), v(0.0, 0.0, -10.12), 0.2, 0.28, m));
    let stand = b.part("Transit stand", Style::Truss, Bay::Press, Mat::Steel, yellow, p, m, QI);
    for a in tri { b.join_as(stand, muz, at(a, 1.5, -7.7), Kind::Weld, Line::None); }
    let mut legs = vec![];
    let mut hips = vec![];
    for (k, a) in LEGS.into_iter().enumerate() {
        let t = on(a).rot(X);
        let hip = b.part("Hip block", Style::Pylon, Bay::Press, Mat::Paint, if k == 2 { primer } else { slate }, vec![Prim::new(Form::Box, v(0.36, 0.2, 0.13))], at(a, R - 0.04, -2.74), on(a));
        b.join_as(hip, front, at(a, 1.0, -3.1) + t * 0.2, Kind::Weld, Line::None);
        b.join_as(hip, sk[0][[5, 1, 3][k]].unwrap(), at(a, 2.6, -2.5) + t * 0.1, Kind::Weld, Line::None);
        // the origin sits on the thigh, which is what swings
        let m = at(a, 3.0, -4.15);
        let (h, kn, wr, cl, tip) = (at(a, 2.0, -3.12), at(a, 4.0, -5.2), at(a, 3.4, -8.3), at(a, 2.1, -9.7), at(a, 0.44, -10.34));
        let pin = |p: V3, r: f32, w: f32| cone(p - t * w, p + t * w, r, r, m);
        let leg = b.part("Grab leg", Style::Truss, Bay::Workshop, Mat::Steel, [putty, plum, primer][k], vec![
            stick(h, kn, 0.26, m), stick(kn, wr, 0.22, m), cone(wr, cl, 0.24, 0.19, m), cone(cl, tip, 0.19, 0.06, m), pin(h, 0.24, 0.6), pin(kn, 0.38, 0.34), pin(wr, 0.29, 0.3)], m, QI);
        b.join(leg, hip, at(a, 3.2, -2.9));
        b.join_as(leg, stand, at(a, 1.2, -10.9), Kind::Latch, Line::None);
        b.label(leg, ["LEG 1", "LEG 2", "LEG 3"][k]);
        legs.push(leg);
        hips.push(hip);
    }
    // one shin has been broken and splinted
    let (kn, wr) = (at(240.0, 4.16, -5.95), at(240.0, 3.82, -7.65));
    let splint = b.beam("Leg splint", Style::Beam, Bay::Workshop, Mat::Steel, steel, kn, wr, 0.1, 0.05);
    b.join(splint, legs[2], at(240.0, 4.6, -6.4) + on(240.0).rot(X * 0.4));

    // ---- fuel ----
    let run = |b: &mut Builder, pts: &[V3]| b.run("Fuel line", Role::FuelLine, pts, 0.08, brass);
    let collar = |b: &mut Builder, i, j, h: V3| ring_on(b, i, j, h, Line::Fuel);
    let (lz, lr) = (-2.75f32, 1.46f32);
    let side = v(2.33, 0.0, 0.0);
    let la = run(&mut b, &[side - Z * 2.2, side + Z * lz, v(1.42, 0.0, lz), at(120.0, lr, lz), at(150.0, 1.4, lz), at(178.0, lr, lz)]);
    let lb = run(&mut b, &[at(182.0, lr, lz), at(210.0, 1.4, lz), at(240.0, lr, lz), at(270.0, 1.42, lz)]);
    let lc = run(&mut b, &[at(272.0, 1.42, lz), at(300.0, 1.4, lz), at(330.0, 1.4, lz), at(0.0, lr, lz)]);
    collar(&mut b, la, lb, at(180.0, 1.6, -3.4));
    collar(&mut b, lb, lc, at(271.0, 1.6, -3.4));
    for (l, a) in [(la, 140.0f32), (lb, 215.0), (lc, 315.0)] { b.join(l, front, at(a, 1.0, -2.9)); }
    for (k, a) in LEGS.into_iter().enumerate() {
        let m = at(a, 2.2, -3.7);
        let r = b.part("Leg ram", Style::Pipe, Bay::Workshop, Mat::Steel, yellow, vec![cone(at(a, 1.46, -3.0), at(a, 1.9, -3.66), 0.13, 0.13, m), cone(at(a, 1.9, -3.66), at(a, 2.72, -4.42), 0.07, 0.07, m)], m, QI);
        b.role(r, Role::FuelLine);
        b.parts[r].content = 1.0;
        collar(&mut b, r, [lc, la, lb][k], at(a, 1.3, -3.5) + on(a).rot(X * 0.4));
        b.join(r, legs[k], at(a, 2.6, -4.9) + on(a).rot(X * 0.5));
    }
    let feed = run(&mut b, &[at(0.0, 1.32, lz - 0.06), at(0.0, 0.75, -3.1), at(0.0, 0.42, -3.35)]);
    collar(&mut b, feed, lc, at(12.0, 1.5, -3.2));
    collar(&mut b, feed, head, at(0.0, 0.8, -3.9));
    // drill tank, inside the legs
    let ty = -1.25f32;
    let tank = b.rod("Drill tank", Style::Tank, Bay::Workshop, Mat::Copper, sky, v(0.0, ty, -7.1), v(0.0, ty, -5.3), 0.45, 0.45);
    b.role(tank, Role::Tank);
    b.label(tank, "DRILL TANK");
    for z in [-6.8f32, -5.6] { b.join(tank, sect[1], v(0.7, -0.7, z)); }
    let shield = b.bx("Rock shield", Style::Skin, Bay::Press, Mat::Paint, olive, v(0.0, ty + 0.02, -7.42), v(0.6, 0.55, 0.05));
    b.join(shield, sect[1], v(0.5, -0.9, -7.0));
    b.join(shield, muz, v(0.5, -0.3, -8.0));
    let valve = |b: &mut Builder, name, p: V3, z: f32, s: &'static str| {
        let i = b.bx(name, Style::Valve, Bay::Workshop, Mat::Paint, red, p, v(0.19, 0.19, z));
        b.role(i, Role::FuelValve);
        b.label(i, s);
        i
    };
    let dv = valve(&mut b, "Fuel valve", v(0.0, ty, -5.09), 0.19, "DRILL");
    collar(&mut b, dv, tank, v(0.6, ty - 0.7, -5.2));
    let dl = run(&mut b, &[v(0.0, ty, -4.86), v(0.0, ty, -3.5), v(0.0, -lr, -2.86)]);
    collar(&mut b, dl, dv, v(0.6, ty - 0.6, -4.8));
    collar(&mut b, dl, la, v(0.3, -2.0, -3.3));
    // cross line along the right corner of the drum
    let xf = run(&mut b, &[side - Z * 2.16, side - Z * 0.24]);
    collar(&mut b, xf, la, side + v(0.6, 0.3, -2.18));
    b.join(xf, sk[0][1].unwrap(), side + v(0.1, -0.7, -1.2));
    let xv = valve(&mut b, "Cross valve", side + v(0.05, 0.0, 0.14), 0.34, "CROSS");
    collar(&mut b, xv, xf, side + v(0.6, 0.4, -0.22));
    // over the drum and down, clear of the way the strut under it flies
    let xa = run(&mut b, &[side + Z * 0.52, side + Z * 2.8, v(1.17, 2.02, 2.8), v(0.5, 2.03, 2.8), v(0.5, 2.03, 3.35), v(0.5, 1.2, 4.55)]);
    collar(&mut b, xv, xa, side + v(0.6, 0.4, 0.5));
    b.join(xa, sk[1][1].unwrap(), side + v(0.1, -0.7, 1.7));
    // stern line over the engine
    let sl = run(&mut b, &[v(1.5, 1.18, 4.7), v(-1.5, 1.18, 4.7)]);
    collar(&mut b, sl, xa, v(0.5, 1.9, 4.5));
    b.join(xa, sk[1][0].unwrap(), at(60.0, 2.6, 2.75));
    let fd = run(&mut b, &[v(0.0, 1.18, 4.84), v(0.0, 1.18, 5.6), v(0.0, 0.78, 5.6)]);
    collar(&mut b, fd, sl, v(0.0, 1.9, 4.8));
    let purge = b.bx("Purge port", Style::Pump, Bay::Workshop, Mat::Paint, yellow, v(-0.62, 1.47, 4.7), v(0.22, 0.21, 0.24));
    b.role(purge, Role::Purge);
    collar(&mut b, purge, sl, v(-0.62, 1.2, 5.3));

    // ---- stern ----
    let ring = b.ring(Station(4.95, 0.98, 0.98, 0.0), &o, 0.0, steel);
    for a in [50.0f32, 130.0, 230.0, 310.0] {
        let s = b.beam("Thrust strut", Style::Truss, Bay::Press, Mat::Steel, slate, at(a, 1.62, 3.2), at(a, 0.98, 4.8), 0.1, 0.1);
        // drawn up hard so the engine cannot shake loose
        b.parts[s].load = true;
        b.join_as(s, after, at(a, 2.3, 3.5), Kind::Weld, Line::None);
        b.join_as(s, ring, at(a, 1.8, 4.6), Kind::Weld, Line::None);
    }
    let post = b.bx("Keel post", Style::Pylon, Bay::Press, Mat::Paint, ink, v(0.0, -1.17, 4.95), v(0.14, 0.18, 0.12));
    b.join_as(post, keel, v(0.7, -1.3, 4.95), Kind::Weld, Line::None);
    b.join_as(post, ring, v(-0.7, -1.1, 4.95), Kind::Weld, Line::None);
    let engine = b.rod("Prospector engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(0.0, 0.0, 4.6), v(0.0, 0.0, 7.1), 0.7, 0.7);
    for a in [30.0f32, 150.0, 270.0] { b.join(engine, ring, at(a, 1.5, 5.5)); }
    collar(&mut b, fd, engine, v(0.3, 1.1, 6.1));
    let bell = b.bell("Engine bell", v(0.0, 0.0, 7.1), v(0.0, 0.0, 8.9), 0.45, 1.2);
    b.join(bell, engine, v(1.0, 0.7, 7.4));
    for s in [1.0f32, -1.0] {
        let t = b.ball("Ball tank", Style::Tank, Bay::Workshop, Mat::Copper, if s > 0.0 { putty } else { primer }, v(s * 1.95, 0.0, 4.7), v(0.85, 0.85, 0.85));
        b.role(t, Role::Tank);
        let m = v(s * 1.7, 0.0, 3.5);
        let end = v(s * 1.75, 0.0, 3.84);
        let k = b.part("Tank cradle", Style::Truss, Bay::Press, Mat::Paint, slate, vec![stick(v(s * 1.25, 0.6, 3.22), end, 0.07, m), stick(v(s * 1.25, -0.6, 3.22), end, 0.07, m), stick(v(s * 1.8, 0.0, 3.2), end, 0.09, m)], m, QI);
        b.join_as(k, after, v(s * 1.25, 1.0, 3.5), Kind::Weld, Line::None);
        b.join_as(k, after, v(s * 1.25, -1.0, 3.5), Kind::Weld, Line::None);
        b.join(k, t, v(s * 2.5, 0.5, 3.6));
        let f = valve(&mut b, "Fuel valve", v(s * 1.45, 0.86, 4.7), 0.19, "TANK");
        collar(&mut b, f, t, v(s * 2.0, 1.2, 4.7));
        collar(&mut b, f, sl, v(s * 1.45, 1.2, 5.3));
    }

    // ---- on the drum ----
    for (a, f, z, x) in [(120.0f32, 1usize, 2.3f32, 0.62f32), (240.0, 3, 2.3, 0.0), (0.0, 5, 2.3, 0.0)] {
        let x = on(a).rot(X * x);
        let i = b.part("Gas thruster", Style::Pod, Bay::Workshop, Mat::Steel, steel, vec![Prim::new(Form::Box, v(0.2, 0.14, 0.26)), Prim::new(Form::Cone(0.13, 0.07), v(0.13, 0.13, 0.12)).at(v(-0.3, 0.02, 0.0), Q::frame(X, Y)), Prim::new(Form::Cone(0.07, 0.13), v(0.13, 0.13, 0.12)).at(v(0.3, 0.02, 0.0), Q::frame(X, Y))], at(a, R + 0.15, z) + x, on(a));
        b.join(i, sk[1][f].unwrap(), at(a, 2.6, z + 0.6) + x);
    }
    let rad = b.part("Radiator", Style::Radiator, Bay::Workshop, Mat::Dark, ink, vec![Prim::new(Form::Box, v(0.7, 0.06, 0.75))], at(240.0, R + 0.14, 1.15), on(240.0));
    for z in [0.5f32, 1.8] { b.join(rad, sk[1][3].unwrap(), at(240.0, 2.4, z) + on(240.0).rot(X * 1.0)); }
    // every repair is a plate over the hole, with its number on it
    for (s, f, x, z, w, l, tint, n) in [
        (0usize, 5usize, 0.35f32, 0.25f32, 0.46f32, 0.55f32, primer, "R4"), (1, 5, -0.3, -0.55, 0.44, 0.6, sky, "R7"), (1, 0, 0.2, 0.3, 0.5, 0.58, putty, "R9"),
        (0, 1, 0.2, 0.25, 0.44, 0.62, sky, "R12"), (1, 4, 0.63, -0.5, 0.42, 0.6, olive, "R16"), (0, 3, -0.2, 0.2, 0.46, 0.62, putty, "R19")] {
        let k = sk[s][f].unwrap();
        let (p, r) = (b.parts[k].pos, b.parts[k].rot);
        let i = b.part("Patch plate", Style::Skin, Bay::Press, Mat::Paint, tint, vec![Prim::new(Form::Plate([-w, w, -w, w]), v(w, 0.03, l))], p + r.rot(v(x, 0.1, z)), r);
        b.label(i, n);
        b.join_as(i, k, p + r.rot(v(x + w * 0.5, 0.5, if n == "R19" { z - l - 0.25 } else { z + l + 0.25 })), Kind::Weld, Line::None);
    }

    // ---- core room ----
    let table = b.bx("Core table", Style::Table, Bay::Workshop, Mat::Steel, steel, v(-0.14, -0.78, -0.95), v(0.28, 0.46, 0.75));
    b.join(table, deck[0], v(0.0, -1.0, 0.1));
    for (k, z) in [-1.98f32, -1.22, -0.46].into_iter().enumerate() {
        let (x, y) = (0.79f32, -1.03f32);
        let i = b.crate_("Core box", [olive, sky, putty][k], v(x, y, z), v(0.48, 0.21, 0.33));
        b.join(i, deck[0], v(0.0, y - 0.2, z));
        b.label(i, "CORE");
    }
    let lock = b.bx("Tool locker", Style::Locker, Bay::Workshop, Mat::Paint, primer, v(-0.95, -0.85, -1.85), v(0.33, 0.4, 0.42));
    b.join(lock, deck[0], v(-0.2, -1.1, -1.85));
    let win = b.rod("Core winch", Style::Winch, Bay::Workshop, Mat::Steel, steel, v(-1.06, -0.86, -0.66), v(-1.06, -0.86, 0.12), 0.3, 0.3);
    b.join(win, mid, v(-1.0, -0.2, -0.3));
    let barrel = b.rod("Core barrel", Style::Mast, Bay::Workshop, Mat::Steel, steel, v(-0.3, -0.21, -1.6), v(-0.3, -0.21, -0.5), 0.1, 0.1);
    b.join(barrel, table, v(0.3, -0.1, -0.6));

    // ---- cabin ----
    let bunk = b.bx("Cabin bunk", Style::Bunk, Bay::Workshop, Mat::Dark, slate, v(-0.95, -0.95, 1.95), v(0.36, 0.3, 0.92));
    b.join(bunk, deck[1], v(-0.3, -1.1, 1.95));
    let gal = b.bx("Galley locker", Style::Locker, Bay::Workshop, Mat::Paint, putty, v(0.95, -0.72, 0.95), v(0.34, 0.53, 0.45));
    b.join(gal, deck[1], v(0.3, -1.1, 0.95));
    let water = b.rod("Water tank", Style::Tank, Bay::Workshop, Mat::Paint, sky, v(0.93, -0.92, 1.65), v(0.93, -0.92, 2.85), 0.32, 0.32);
    b.join(water, deck[1], v(0.3, -1.1, 2.2));
    let meter = b.bx("Hour meter", Style::Breaker, Bay::Workshop, Mat::Paint, plum, v(1.0, 0.5, 0.5), v(0.2, 0.26, 0.1));
    b.label(meter, "HOURS");
    b.join(meter, mid, v(1.0, 1.1, 0.7));

    // ---- lights ----
    let (warm, cold) = (v(1.0, 0.74, 0.45) * 5.0, v(0.75, 0.88, 1.0) * 4.0);
    b.lamp(mid, v(0.0, 1.35, 0.1), v(0.0, -1.0, -0.5), cold, v(-1.9, -1.7, -2.45), v(1.9, 1.75, 0.25));
    b.lamp(after, v(0.0, 1.35, 2.9), v(0.0, -1.0, -0.5), warm, v(-1.9, -1.7, 0.35), v(1.9, 1.75, 3.05));
    b.lamp(front, v(0.0, 1.62, -2.75), v(0.0, -0.4, -1.0), warm * 1.4, v(-2.6, -2.4, -7.6), v(2.6, 2.4, -2.55));
    // tools and cores are worth more than their weight
    for p in &mut b.parts { match p.name { "Core bit" | "Drill head" | "Drill rod" | "Spare rod" | "Core tube" | "Core barrel" | "Feed screw" => p.value *= 3.0, "Core box" => p.value *= 2.0, _ => {} } }
    b.finish(BURDOCK, v(8.5, 3.6, -17.0))
}
