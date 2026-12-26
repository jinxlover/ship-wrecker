//! Winter Assembly, the ember liner: high flared hull with a stem, stepped decks, six spires and a rose window over the bow.
use super::*;
use std::f32::consts::TAU;

pub fn build(mut b: Builder) -> Ship {
    let (black, ivory, oxide, grey, gold, steel, green, wood, ice) = (c(0x23272e), c(0xc2baa6), c(0x6d2f27), c(0x646b72), c(0xa9843f), c(0x8f959b), c(0x31493f), c(0x6b4128), c(0xbfd9e6));
    // high sides that lean in to a narrow bottom
    let o: Outline = vec![(0.7, 1.0), (1.0, 0.72), (1.0, -0.35), (0.4, -1.0), (-0.4, -1.0), (-1.0, -0.35), (-1.0, 0.72), (-0.7, 1.0)];
    let full = |z: f32| Station(z, 3.4, 3.6, 0.0);
    let st = [Station(-17.0, 2.72, 2.88, 0.5), full(-12.5), full(-7.0), full(-1.5), full(4.0), full(9.5), Station(15.5, 2.72, 2.88, 0.5)];
    let lounge = b.room("bow lounge", v(-3.24, -3.4, -16.9), v(3.24, 3.44, -7.07), 1.0);
    let cabins = b.room("passenger cabins", v(-3.24, -3.4, -6.93), v(3.24, 3.44, -1.57), 1.0);
    let hold = b.room("hold", v(-3.24, -3.4, -1.43), v(3.24, 3.44, 3.93), 1.0);
    let hall = b.room("ember hall", v(-3.24, -3.4, 4.07), v(3.24, 3.44, 15.4), 0.0);

    // ---- hull ----
    let dr = (-0.75f32, 0.7f32, -2.6f32, -0.35f32);
    let wy = 1.2f32;
    let bow = b.bulkhead("Bow plate", st[0], &o, 0.0, 0.18, black, Some((0.0, 1.2, wy - 1.2, wy + 1.2)));
    let f1 = b.ring(st[1], &o, 0.15, grey);
    let w2 = b.bulkhead("Bulkhead", st[2], &o, 0.15, 0.14, ivory, Some(dr));
    let w3 = b.bulkhead("Bulkhead", st[3], &o, 0.15, 0.14, ivory, Some(dr));
    let w4 = b.bulkhead("Bulkhead", st[4], &o, 0.15, 0.14, green, Some(dr));
    let f5 = b.ring(st[5], &o, 0.15, grey);
    let hatch = (0.0f32, 1.35f32, -1.3f32, 1.4f32);
    let stern = b.bulkhead("Stern plate", st[6], &o, 0.0, 0.18, black, Some(hatch));
    b.parts[bow].rooms = [lounge, NOROOM];
    b.parts[w2].rooms = [lounge, cabins];
    b.parts[w3].rooms = [cabins, hold];
    b.parts[w4].rooms = [hold, hall];
    b.parts[stern].rooms = [hall, NOROOM];
    let fr = [bow, f1, w2, w3, w4, f5, stern];
    let sk = b.loft(&st, &o, &fr, &[lounge, lounge, cabins, hold, hall, hall], |s, i| {
        let p = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });
        match (s, i) {
            (0, 0) | (0, 6) => glazed("Lounge window"),
            (1, 1) | (1, 5) => p("Side plate", black, "WINTER ASSEMBLY"),
            (4, 1) | (4, 5) => p("Side plate", black, "WA-06"),
            (5, 0) | (5, 6) => glazed("Hall skylight"),
            (_, 3) => skin("Belly plate", oxide),
            (_, 2) | (_, 4) => skin("Bilge plate", oxide),
            (3, 7) => p("Roof plate", ivory, "NO STEP"),
            (_, 7) => skin("Roof plate", ivory),
            (_, 1) | (_, 5) => skin("Side plate", black),
            _ => skin("Shoulder plate", ivory),
        }
    });
    b.door("Lounge door", w2, dr, 1.0, 1.0, [lounge, cabins], gold);
    b.door("Hold door", w3, dr, 1.0, 1.0, [cabins, hold], gold);
    let hd = b.door("Ember hall door", w4, dr, 1.0, 1.0, [hold, hall], oxide);
    b.label(hd, "EMBER");
    // the stern hatch lifts straight up on two rails
    let hz = b.parts[stern].half.z;
    let zh = 15.5 + hz + 0.065;
    let eh = b.bx("Ember hatch", Style::Door, Bay::Workshop, Mat::Paint, oxide, v(0.0, 0.05, zh), v(1.43, 1.42, 0.055));
    b.role(eh, Role::Door);
    b.parts[eh].slide = v(0.0, 2.8, 0.0);
    b.parts[eh].rooms = [hall, NOROOM];
    b.label(eh, "EMBER HATCH");
    b.join(eh, stern, v(0.0, -1.7, 16.6));
    for x in [-1.0f32, 1.0] {
        let r = b.bx("Hatch rail", Style::Beam, Bay::Press, Mat::Steel, steel, v(x * 1.56, 1.55, zh + 0.01), v(0.1, 2.9, 0.08));
        b.join(r, stern, v(x * 2.1, -0.7, 15.9));
        b.join(r, stern, v(x * 2.1, 2.2, 15.9));
    }

    // ---- keel and decks ----
    let kb = |b: &mut Builder, z0: f32, z1: f32| b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Paint, black, v(0.0, -3.02, (z0 + z1) * 0.5), v(0.3, 0.2, (z1 - z0) * 0.5));
    let (k1, k2, keel, k4) = (kb(&mut b, -12.7, -7.09), kb(&mut b, -6.91, -1.59), kb(&mut b, -1.41, 3.91), kb(&mut b, 4.09, 9.7));
    b.parts[keel].anchor = true;
    for (k, f, z, s) in [(k1, f1, -11.7, 1.0f32), (k1, w2, -7.7, -1.0), (k2, w2, -6.3, 1.0), (k2, w3, -2.2, -1.0), (keel, w3, -0.8, 1.0), (keel, w4, 3.3, -1.0), (k4, w4, 4.7, 1.0), (k4, f5, 8.7, -1.0)] { b.join(k, f, v(0.95 * s, -2.95, z)); }
    let fl = -2.7f32;
    let mut deck = vec![];
    for (z0, z1, fa, fb) in [(-12.35f32, -7.1f32, f1, w2), (-6.9, -1.6, w2, w3), (-1.4, 3.9, w3, w4), (4.1, 9.35, w4, f5)] {
        let d = b.bx("Deck plate", Style::Deck, Bay::Press, Mat::Steel, grey, v(0.0, fl - 0.05, (z0 + z1) * 0.5), v(1.82, 0.05, (z1 - z0) * 0.5));
        b.join(d, fa, v(1.3, -1.9, z0 + 0.7));
        b.join(d, fb, v(-1.3, -1.9, z1 - 0.7));
        deck.push(d);
    }
    // the after deck hangs from the last frame alone, clear of the rising belly
    let d = b.bx("After deck", Style::Deck, Bay::Press, Mat::Steel, grey, v(0.0, fl - 0.05, 11.2), v(1.6, 0.05, 1.55));
    for x in [-1.2f32, 1.2] { b.join(d, f5, v(x, -1.9, 10.4)); }
    deck.push(d);
    // stringers brace the widest side openings, and stop a loose plate falling in through its own hole
    for x in [-1.0f32, 1.0] { for (i, j, z0, z1) in [(0usize, 1usize, -16.87f32, -12.68f32), (4, 5, 4.1, 9.33), (5, 6, 9.67, 15.37)] {
        let q = |k: usize, z: f32| v(x * (st[k].1 - 0.36), st[k].3 + 0.3, z);
        let g = b.beam("Side stringer", Style::Beam, Bay::Press, Mat::Steel, grey, q(i, z0), q(j, z1), 0.1, 0.13);
        b.join(g, fr[i], q(i, z0 + 0.6) - X * (x * 0.8));
        b.join(g, fr[j], q(j, z1 - 0.6) - X * (x * 0.8));
    } }
    // raised stage behind the bow window
    let stage = b.bx("Lounge stage", Style::Deck, Bay::Press, Mat::Wood, wood, v(0.0, -1.45, -14.45), v(1.25, 0.05, 2.42));
    b.join(stage, bow, v(0.9, -0.7, -16.2));
    b.join(stage, bow, v(-0.9, -0.7, -16.2));
    let post = b.rod("Stage post", Style::Beam, Bay::Press, Mat::Steel, steel, v(0.0, fl, -12.2), v(0.0, -1.5, -12.2), 0.1, 0.1);
    b.join(post, deck[0], v(0.7, -2.5, -12.0));
    b.join(post, stage, v(0.7, -1.7, -12.0));
    // upper cabin deck, with a gap aft to float through
    let up = b.bx("Upper deck", Style::Deck, Bay::Press, Mat::Wood, wood, v(0.0, 0.1, -5.0), v(3.05, 0.05, 1.88));
    b.join(up, w2, v(1.8, 0.8, -6.3));
    b.join(up, w2, v(-1.8, 0.8, -6.3));
    let post = b.rod("Deck post", Style::Beam, Bay::Press, Mat::Steel, steel, v(1.4, fl, -3.3), v(1.4, 0.05, -3.3), 0.09, 0.09);
    b.join(post, deck[1], v(0.8, -2.5, -3.0));
    b.join(post, up, v(0.8, -0.2, -3.0));

    // ---- bow: rose window, stem and prow ----
    let (n, r) = (10, 1.86f32);
    let mut rim = vec![];
    for i in 0..n {
        let a = i as f32 / n as f32 * TAU;
        let d = v(a.sin(), a.cos(), 0.0);
        rim.push(Prim::new(Form::Box, v(r * (TAU / n as f32 * 0.5).tan() + 0.03, 0.12, 0.16)).at(d * r, Q::axes(v(d.y, -d.x, 0.0), d, Z)));
    }
    let frame = b.part("Window frame", Style::Frame, Bay::Press, Mat::Copper, gold, rim, v(0.0, wy, -17.26), QI);
    b.join(frame, bow, v(-2.6, wy, -17.6));
    b.join(frame, bow, v(2.6, wy, -17.6));
    let win = b.ball("Bow window", Style::Dome, Bay::Vault, Mat::Glass, ice, v(0.0, wy, -17.4), v(1.74, 1.74, 0.46));
    b.parts[win].rooms = [lounge, NOROOM];
    for y in [-1.0f32, 1.0] { let k = b.join(win, frame, v(0.0, wy + y * 1.75, -18.4)); b.joints[k].seal = true; }
    let stem = b.beam("Stem post", Style::Beam, Bay::Press, Mat::Paint, black, v(0.0, -3.79, -12.7), v(0.0, -1.49, -21.2), 0.2, 0.22);
    b.join_as(stem, sk[0][3].unwrap(), v(0.8, -3.5, -14.2), Kind::Weld, Line::None);
    let mut cheeks = vec![];
    for x in [-1.0f32, 1.0] {
        let s = Skin { ..skin("Prow plate", black).unwrap() };
        let p = [v(x * 2.38, -0.9, -17.12), v(x * 1.09, -2.38, -17.12), v(x * 0.2, -1.55, -20.9), v(x * 0.62, -1.07, -20.9)];
        let k = b.panel(s, p, v(x, -0.6, -0.3), 0.14, 0.018);
        b.join_as(k, bow, v(x * 2.3, -2.2, -17.5), Kind::Weld, Line::None);
        b.join(k, stem, v(x * 0.9, -2.3, -20.0));
        cheeks.push(k);
    }
    let pd = b.panel(Skin { style: Style::Deck, ..skin("Prow deck", grey).unwrap() }, [v(-2.36, -0.84, -17.12), v(2.36, -0.84, -17.12), v(0.6, -0.98, -20.9), v(-0.6, -0.98, -20.9)], Y, 0.1, 0.018);
    b.join_as(pd, cheeks[0], v(-1.9, -0.3, -19.2), Kind::Weld, Line::None);
    b.join_as(pd, cheeks[1], v(1.9, -0.3, -19.2), Kind::Weld, Line::None);
    let cap = b.rod("Anchor winch", Style::Winch, Bay::Workshop, Mat::Steel, steel, v(-0.55, -0.58, -18.9), v(0.55, -0.58, -18.9), 0.3, 0.3);
    b.join(cap, pd, v(0.0, -0.6, -19.8));

    let lamp = b.part("Bow lantern", Style::Gauge, Bay::Workshop, Mat::Copper, gold, vec![Prim::new(Form::Box, v(0.07, 0.07, 0.5)), Prim::new(Form::Cone(0.24, 0.17), v(0.24, 0.24, 0.22)).at(v(0.0, 0.0, 0.72), QI)], v(0.0, -0.47, -20.3), Q::frame(Y, Z));
    b.join(lamp, pd, v(0.0, -0.7, -19.6));

    // ---- stepped deckhouses ----
    let ho: Outline = vec![(0.75, 1.0), (1.0, 0.5), (1.0, -1.0), (-1.0, -1.0), (-1.0, 0.5), (-0.75, 1.0)];
    // the upper house has plain leaning sides
    let hu: Outline = vec![(0.8, 1.0), (1.0, -1.0), (-1.0, -1.0), (-0.8, 1.0)];
    let house = |b: &mut Builder, name: &'static str, zs: &[f32], hw: f32, hh: f32, y0: f32, on: &[usize], lower: bool| {
        let s: Vec<Station> = zs.iter().map(|&z| Station(z, hw, hh, y0 + hh)).collect();
        let f: Vec<usize> = s.iter().zip(on).enumerate().map(|(i, (s, &r))| {
            let f = b.ring(*s, if lower { &ho } else { &hu }, 0.15, grey);
            b.parts[f].name = name;
            let side = if i + 1 == zs.len() { -1.0 } else { 1.0 };
            for x in [-1.0f32, 1.0] { b.join_as(f, r, v(x * hw * 0.55, y0 + 0.9, s.0 + side), Kind::Bracket, Line::None); }
            f
        }).collect();
        let k = b.loft(&s, if lower { &ho } else { &hu }, &f, &[], |_, i| match i + 10 * !lower as usize {
            2 => None,
            1 | 3 => glazed("Promenade window"),
            10 | 12 => skin("Deckhouse side", ivory),
            11 => None,
            5 => skin("Deckhouse roof", grey),
            13 => skin("Deckhouse roof", oxide),
            _ => skin("Deckhouse eave", ivory),
        });
        (s, f, k)
    };
    let top = |s: usize| sk[s][7].unwrap();
    let (s1, h1, t1) = house(&mut b, "Promenade frame", &[-9.6, -4.1, 1.4, 6.9], 2.3, 1.3, 3.47, &[top(1), top(2), top(3), top(4)], true);
    let roofs: Vec<usize> = t1.iter().map(|r| r[5].unwrap()).collect();
    let (s2, h2, t2) = house(&mut b, "Upper house frame", &[-6.4, -1.2, 4.0], 1.6, 1.0, 5.94, &roofs, false);
    // end walls with a way through at the stern
    for (s, f, z, open) in [(s1[0], h1[0], -1.0f32, false), (s1[3], h1[3], 1.0, true), (s2[0], h2[0], -1.0, false), (s2[2], h2[2], 1.0, false)] {
        let at = Station(s.0 + z * 0.21, s.1, s.2, s.3);
        let door = open.then_some((0.0, 0.75, s.3 - s.2 + 0.4, s.3 + 0.75));
        let w = b.bulkhead("Deckhouse end", at, if s.1 > 2.0 { &ho } else { &hu }, 0.02, 0.12, ivory, door);
        for x in [-1.0f32, 1.0] { b.join_as(w, f, v(x * (s.1 + 0.6), s.3 + 0.1, at.0 + z * 0.1), Kind::Weld, Line::None); }
    }

    // ---- six spires ----
    let spots = [(-11.1f32, 3.6f32, 5.2f32, top(1)), (-7.9, 6.07, 6.4, roofs[0]), (-3.6, 7.94, 8.6, t2[0][3].unwrap()), (1.3, 7.94, 8.6, t2[1][3].unwrap()), (5.5, 6.07, 6.4, roofs[2]), (8.4, 3.6, 5.2, top(4))];
    for (z, y, h, on) in spots {
        let w = 0.5 + h * 0.05;
        let q = b.bx("Spire base", Style::Pylon, Bay::Press, Mat::Paint, grey, v(0.0, y + 0.41, z), v(w, 0.4, w));
        b.join(q, on, v(w + 0.6, y + 0.1, z));
        b.join(q, on, v(-w - 0.6, y + 0.1, z));
        // a drum, a square collar and a long needle
        let (r, k) = (w * 0.9, h * 0.5);
        let ring = |r0: f32, r1: f32, a: f32, c: f32| Prim::new(Form::Cone(r0, r1), v(r0.max(r1), r0.max(r1), (c - a) * 0.5)).at(v(0.0, 0.0, (a + c) * 0.5 - k), QI);
        let s = b.part("Spire", Style::Spire, Bay::Workshop, Mat::Copper, gold, vec![ring(r, r * 0.8, 0.0, h * 0.2), Prim::new(Form::Box, v(r * 0.92, r * 0.92, h * 0.0125)).at(v(0.0, 0.0, h * 0.2125 - k), QI), ring(r * 0.76, 0.04, h * 0.225, h)], v(0.0, y + 0.82 + k, z), Q::frame(Y, Z));
        b.join(s, q, v(0.7, y + 1.2, z + 0.7));
    }

    // ---- four engines in a square around the stern ----
    let nrm = |x: f32, y: f32| v(x, y, 0.0).norm();
    let sz = 13.0f32;
    let mut engines = vec![];
    for x in [-1.0f32, 1.0] {
        for (y, foot, n, facet) in [(1.0f32, v(x * 2.55, 3.04, sz), nrm(x * 1.008, 1.02), if x > 0.0 { 0usize } else { 6 }), (-1.0, v(x * 2.1, -1.86, sz), nrm(x * 2.34, -2.04), if x > 0.0 { 2 } else { 4 })] {
            let py = b.part("Engine pylon", Style::Pylon, Bay::Press, Mat::Paint, black, vec![Prim::new(Form::Box, v(1.25, 0.24, 0.52))], foot + n * 0.5, Q::axes(Z, n.cross(Z), n));
            let t = n.cross(Z);
            let hull = sk[5][facet].unwrap();
            b.join(py, hull, foot + t * 0.9 + n * 0.3 - Z * 0.5);
            b.join(py, hull, foot - t * 0.9 + n * 0.3 + Z * 0.5);
            let q = foot + n * 2.04;
            let e = b.rod("Liner engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(q.x, q.y, 11.0), v(q.x, q.y, 17.2), 1.0, 1.0);
            b.join(e, py, foot + n * 1.1 + t * 0.9);
            let bell = b.bell("Engine bell", v(q.x, q.y, 17.22), v(q.x, q.y, 20.0), 0.55, 1.25);
            b.join(bell, e, v(q.x + x * 1.2, q.y + y, 17.6));
            engines.push((x, y, e, q));
        }
    }

    // ---- fuel: two tanks a side, one net, one purge port under the belly ----
    let port = b.bx("Purge port", Style::Pump, Bay::Workshop, Mat::Paint, oxide, v(0.0, -3.92, 5.2), v(0.4, 0.3, 0.4));
    b.role(port, Role::Purge);
    b.join(port, sk[4][3].unwrap(), v(0.0, -3.9, 4.2));
    b.label(port, "PURGE");
    let red = c(0xa33a2a);
    for x in [-1.0f32, 1.0] {
        let m = |p: V3| v(p.x * x, p.y, p.z);
        let side = if x > 0.0 { 1 } else { 5 };
        let mut valves = vec![];
        for (z, seg) in [(-4.6f32, 2usize), (1.4, 3)] {
            let sd = b.bx("Tank saddle", Style::Pylon, Bay::Press, Mat::Steel, grey, m(v(3.53, -0.6, z)), v(0.125, 0.45, 0.9));
            b.join(sd, sk[seg][side].unwrap(), m(v(3.6, -0.6, z - 1.5)));
            b.join(sd, sk[seg][side].unwrap(), m(v(3.6, -0.6, z + 1.5)));
            let t = b.rod("Fuel tank", Style::Tank, Bay::Workshop, Mat::Steel, ivory, m(v(4.46, -0.6, z - 2.0)), m(v(4.46, -0.6, z + 2.0)), 0.8, 0.8);
            b.role(t, Role::Tank);
            b.join(t, sd, m(v(3.9, 0.6, z)));
            let vl = b.rod("Fuel valve", Style::Valve, Bay::Workshop, Mat::Paint, red, m(v(4.46, -0.6, z + 2.02)), m(v(4.46, -0.6, z + 2.4)), 0.24, 0.24);
            b.role(vl, Role::FuelValve);
            b.join_as(vl, t, m(v(5.1, 0.0, z + 2.2)), Kind::Collar, Line::Fuel);
            valves.push(vl);
        }
        let fuel = |b: &mut Builder, p: &[V3]| { let p: Vec<V3> = p.iter().map(|&q| m(q)).collect(); b.run("Fuel line", Role::FuelLine, &p, 0.1, red) };
        let trunk = fuel(&mut b, &[v(4.46, -0.6, -2.13), v(4.46, -1.62, -1.5), v(4.2, -1.62, 5.1)]);
        b.join_as(trunk, valves[0], m(v(5.0, -0.2, -2.0)), Kind::Collar, Line::Fuel);
        let short = fuel(&mut b, &[v(4.46, -0.6, 3.87), v(4.46, -0.7, 4.3), v(4.28, -1.48, 4.7)]);
        b.join_as(short, valves[1], m(v(5.0, -0.2, 4.0)), Kind::Collar, Line::Fuel);
        b.join_as(short, trunk, m(v(5.0, -1.4, 4.8)), Kind::Collar, Line::Fuel);
        let cross = fuel(&mut b, &[v(4.12, -1.72, 5.28), v(1.6, -3.95, 5.2), v(0.46, -3.95, 5.2)]);
        b.join_as(cross, trunk, m(v(4.4, -2.3, 4.9)), Kind::Collar, Line::Fuel);
        b.join_as(cross, port, m(v(0.7, -4.6, 5.2)), Kind::Collar, Line::Fuel);
        for &(ex, ey, e, q) in &engines {
            if ex != x { continue; }
            let (qx, qy) = (q.x.abs(), q.y);
            let l = if ey > 0.0 { fuel(&mut b, &[v(4.2, -1.46, 5.3), v(3.9, 0.9, 8.4), v(qx + 0.3, qy - 0.3, 10.6), v(qx + 0.3, qy - 0.3, 10.92)]) } else { fuel(&mut b, &[v(4.24, -1.66, 5.3), v(qx + 0.3, qy + 0.3, 10.4), v(qx + 0.3, qy + 0.3, 10.92)]) };
            b.join_as(l, trunk, m(v(4.9, -1.5 + ey * 0.4, 5.5)), Kind::Collar, Line::Fuel);
            b.join_as(l, e, m(v(qx + 1.0, qy, 10.4)), Kind::Collar, Line::Fuel);
        }
    }

    // ---- power: bank and breaker in the ember hall, a run down each side to two coils ----
    let bank = |b: &mut Builder, z: f32| { let i = b.bx("Battery bank", Style::Battery, Bay::Workshop, Mat::Dark, green, v(1.25, fl + 0.56, z), v(0.45, 0.55, 0.6)); b.role(i, Role::Source); i };
    let (b0, b1) = (bank(&mut b, 4.95), bank(&mut b, 6.55));
    let brk = b.bx("Breaker", Style::Breaker, Bay::Workshop, Mat::Paint, gold, v(1.2, fl + 0.61, 5.75), v(0.4, 0.6, 0.19));
    b.role(brk, Role::Breaker);
    b.join(brk, deck[3], v(0.3, fl + 0.3, 5.75));
    for (i, z) in [(b0, 4.95), (b1, 6.55)] { b.join(i, deck[3], v(0.3, fl + 0.3, z)); b.join_as(i, brk, v(1.2, fl + 2.0, 5.75), Kind::Plug, Line::Power); }
    let wt = c(0x1c1d20);
    let (yb, yw, zw) = (fl + 1.3, 1.0f32, 5.75f32);
    let mut wires = vec![(1.0f32, b.run("Power run", Role::Wire, &[v(1.35, yb, zw), v(1.35, -0.6, zw), v(3.17, yw, zw)], 0.08, wt)), (-1.0, b.run("Power run", Role::Wire, &[v(1.0, yb, zw), v(1.0, 0.6, zw), v(-3.17, yw, zw)], 0.08, wt))];
    b.join_as(wires[0].1, brk, v(2.0, yb + 0.5, zw), Kind::Plug, Line::Power);
    b.join_as(wires[1].1, brk, v(0.4, yb + 0.5, zw), Kind::Plug, Line::Power);
    for (x, w) in wires.drain(..) {
        let m = |p: V3| v(p.x * x, p.y, p.z);
        let side = if x > 0.0 { 1 } else { 5 };
        let mut coil = vec![];
        for (z, seg) in [(-9.8f32, 1usize), (7.2, 4)] {
            let arm = b.bx("Coil arm", Style::Truss, Bay::Press, Mat::Paint, grey, m(v(4.17, 1.7, z)), v(0.76, 0.16, 0.3));
            b.join(arm, sk[seg][side].unwrap(), m(v(3.6, 2.4, z)));
            let k = b.rod("Liner coil", Style::Coil, Bay::Workshop, Mat::Copper, c(0x9a5f3a), m(v(5.38, 0.3, z)), m(v(5.38, 3.1, z)), 0.42, 0.42);
            b.role(k, Role::Coil);
            b.join(k, arm, m(v(4.9, 2.5, z)));
            coil.push(k);
        }
        let xo = 3.49;
        let wa = b.run("Power run", Role::Wire, &[m(v(xo, yw, zw)), m(v(xo, yw, 7.0)), m(v(4.9, yw, 7.2))], 0.08, wt);
        let wf = b.run("Power run", Role::Wire, &[m(v(xo, yw, zw - 0.18)), m(v(xo, yw, -2.0))], 0.08, wt);
        let wg = b.run("Power run", Role::Wire, &[m(v(xo, yw, -2.18)), m(v(xo, yw, -9.6)), m(v(4.9, yw, -9.8))], 0.08, wt);
        b.join_as(wa, w, m(v(3.4, yw + 0.8, zw)), Kind::Plug, Line::Power);
        b.join_as(wf, wa, m(v(4.2, yw, zw)), Kind::Plug, Line::Power);
        b.join_as(wg, wf, m(v(4.2, yw, -2.1)), Kind::Plug, Line::Power);
        b.join_as(wa, coil[1], m(v(4.7, yw, 6.3)), Kind::Plug, Line::Power);
        b.join_as(wg, coil[0], m(v(4.7, yw, -9.0)), Kind::Plug, Line::Power);
        for (w, s, z) in [(wa, 4usize, 6.6f32), (wf, 3, 1.4), (wg, 2, -5.0)] { b.join(w, sk[s][side].unwrap(), m(v(4.0, yw + 0.7, z))); }
    }

    // ---- the ember ----
    let (ez, er) = (8.1f32, 0.9f32);
    let base = v(0.0, fl + 0.3, ez);
    let ec = v(0.0, fl + 0.65 + er, ez);
    let mut cr = vec![Prim::new(Form::Cone(1.0, 0.9), v(1.0, 1.0, 0.3)).at(ZERO, Q::frame(Y, Z))];
    let arms: Vec<V3> = [60.0f32, 180.0, 300.0].iter().map(|a| v(a.to_radians().sin(), 0.0, a.to_radians().cos())).collect();
    for d in &arms { cr.push(Prim::new(Form::Box, v(0.2, 0.86, 0.12)).at(*d * (er + 0.14) + Y * 0.5, Q::axes(v(d.z, 0.0, -d.x), Y, *d))); }
    let cradle = b.part("Ember cradle", Style::Cradle, Bay::Workshop, Mat::Dark, black, cr, base, QI);
    b.join(cradle, deck[3], v(0.8, fl + 0.2, ez + 1.4));
    b.join(cradle, deck[3], v(-0.8, fl + 0.2, ez + 1.4));
    let ember = b.ball("Ember", Style::Ember, Bay::Vault, Mat::Glow, c(0xff7a2a), ec, v(er, er, er));
    b.role(ember, Role::Ember);
    b.parts[ember].value *= 5.0;
    for d in &arms { b.join_as(ember, cradle, ec + *d * (er + 0.1) + Y * 0.9, Kind::Latch, Line::None); }
    let feed = b.bx("Ember feed", Style::Valve, Bay::Workshop, Mat::Paint, red, v(2.0, 0.3, 4.24), v(0.28, 0.34, 0.16));
    b.role(feed, Role::Feed);
    b.join(feed, w4, v(2.0, 1.2, 4.4));
    let fp = b.run("Feed pipe", Role::Plain, &[v(1.66, 0.3, 4.26), v(0.38, 0.3, 4.5), v(0.36, fl + 0.3, 4.5), v(0.36, fl + 0.3, ez - 1.0)], 0.09, gold);
    b.join_as(fp, feed, v(1.6, 0.7, 5.0), Kind::Collar, Line::None);
    b.join_as(fp, cradle, v(0.3, fl + 0.9, ez - 1.6), Kind::Collar, Line::None);
    let pump = b.bx("Coolant pump", Style::Pump, Bay::Workshop, Mat::Paint, c(0x2f6fb0), v(-1.35, fl + 0.46, 6.3), v(0.4, 0.45, 0.5));
    b.role(pump, Role::Coolant);
    b.join(pump, deck[3], v(-0.5, fl + 0.3, 5.9));
    let p = [v(-1.1, fl + 0.3, 6.88), v(-0.9, fl + 0.3, 7.2), v(-0.62, fl + 0.3, 7.38)];
    let l = b.run("Coolant line", Role::Plain, &p, 0.12, c(0x4f86b8));
    b.join_as(l, pump, p[0] + v(0.1, 0.8, 0.2), Kind::Collar, Line::Coolant);
    b.join_as(l, cradle, p[2] + v(-0.2, 0.9, 0.0), Kind::Collar, Line::Coolant);

    // ---- vents ----
    for (x, y, z, s, room) in [(1.0f32, -0.7f32, -8.2f32, sk[1][1].unwrap(), lounge), (-1.0, -0.7, -7.0 + 0.45, sk[2][5].unwrap(), cabins), (1.0, 2.0, 2.6, sk[3][1].unwrap(), hold)] {
        let i = b.rod("Air valve", Style::Valve, Bay::Workshop, Mat::Paint, c(0x2f6fb0), v(x * 3.4, y, z), v(x * 3.76, y, z), 0.22, 0.22);
        b.role(i, Role::AirValve);
        b.parts[i].rooms = [room, NOROOM];
        b.join(i, s, v(x * 3.7, y + 0.8, z));
    }

    // ---- lifeboats ----
    for x in [-1.0f32, 1.0] { for (z, seg) in [(-4.6f32, 2usize), (0.0, 3)] {
        let s = sk[seg][if x > 0.0 { 1 } else { 5 }].unwrap();
        let d = b.bx("Davit", Style::Pylon, Bay::Press, Mat::Paint, grey, v(x * 3.68, 2.1, z), v(0.27, 0.12, 0.7));
        b.join(d, s, v(x * 3.7, 2.7, z));
        let l = b.part("Lifeboat", Style::Pod, Bay::Workshop, Mat::Paint, c(0xb5652c), vec![Prim::new(Form::Cone(0.64, 0.64), v(0.64, 0.64, 1.1)), Prim::new(Form::Cone(0.3, 0.64), v(0.64, 0.64, 0.3)).at(v(0.0, 0.0, -1.4), QI), Prim::new(Form::Cone(0.64, 0.42), v(0.64, 0.64, 0.2)).at(v(0.0, 0.0, 1.3), QI)], v(x * 4.6, 2.1, z), QI);
        b.join(l, d, v(x * 4.1, 3.0, z));
    } }

    // ---- bow lounge ----
    let organ = b.bx("Chart organ", Style::Organ, Bay::Vault, Mat::Wood, wood, v(0.96, fl + 1.4, -7.72), v(0.9, 1.4, 0.45));
    b.join(organ, deck[0], v(0.9, fl + 0.3, -8.8));
    for x in [-1.0f32, 1.0] {
        let t = b.rod("Lounge table", Style::Table, Bay::Workshop, Mat::Wood, wood, v(x * 1.15, fl, -10.6), v(x * 1.15, fl + 0.7, -10.6), 0.5, 0.5);
        b.join(t, deck[0], v(x * 0.2, fl + 0.3, -10.6));
        {
            let z = -9.45f32;
            let s = b.bx("Lounge seat", Style::Seat, Bay::Workshop, Mat::Dark, oxide, v(x * 1.15, fl + 0.45, z), v(0.32, 0.45, 0.34));
            b.join(s, deck[0], v(x * 0.4, fl + 0.3, z));
        }
    }
    // side cabinets forward of the tables, under the windows
    for x in [-1.0f32, 1.0] {
        let k = b.bx("Glass cabinet", Style::Locker, Bay::Vault, Mat::Wood, wood, v(x * 1.2, fl + 0.55, -11.95), v(0.5, 0.55, 0.32));
        b.join(k, deck[0], v(x * 0.2, fl + 0.3, -11.95));
    }
    // ---- wheelhouse and promenade, up on the roof ----
    let ry = 3.6 + 0.02;
    let k = b.bx("Bridge console", Style::Console, Bay::Vault, Mat::Dark, black, v(0.0, ry + 0.55, -8.3), v(1.0, 0.5, 0.36));
    b.join(k, top(1), v(1.4, ry + 0.2, -8.3));
    let k = b.bx("Helm seat", Style::Seat, Bay::Workshop, Mat::Dark, oxide, v(0.0, ry + 0.5, -7.35), v(0.32, 0.45, 0.32));
    b.join(k, top(1), v(0.8, ry + 0.2, -7.35));
    for (z, s) in [(-3.0f32, 2usize), (0.2, 3), (3.0, 3)] {
        let k = b.bx("Promenade bench", Style::Bunk, Bay::Workshop, Mat::Wood, green, v(0.75, ry + 0.27, z), v(0.36, 0.22, 0.85));
        b.join(k, top(s), v(-0.2, ry + 0.2, z));
    }
    // ---- machinery at the after end of the ember hall ----
    for x in [-1.0f32, 1.0] {
        let k = b.bx("Heat exchanger", Style::Battery, Bay::Workshop, Mat::Dark, steel, v(x * 1.1, fl + 0.75, 11.6), v(0.4, 0.72, 0.85));
        b.join(k, deck[4], v(x * 0.2, fl + 0.3, 11.6));
    }
    // ---- cabins ----
    for x in [-1.0f32, 1.0] {
        let k = b.bx("Cabin bunk", Style::Bunk, Bay::Workshop, Mat::Dark, green, v(x * 1.3, fl + 0.4, -4.9), v(0.42, 0.4, 0.95));
        b.join(k, deck[1], v(x * 0.4, fl + 0.3, -4.9));
        let k = b.bx("Cabin bunk", Style::Bunk, Bay::Workshop, Mat::Dark, green, v(x * 2.55, 0.55, -4.9), v(0.45, 0.4, 0.95));
        b.join(k, up, v(x * 1.6, 0.5, -4.9));
        let k = b.crate_("Travel trunk", wood, v(x * 0.9, 0.47, -6.35), v(0.55, 0.32, 0.36));
        b.join(k, up, v(x * 0.9, 0.5, -5.4));
    }
    let k = b.bx("Wardrobe", Style::Locker, Bay::Vault, Mat::Wood, wood, v(1.3, fl + 0.9, -2.15), v(0.45, 0.9, 0.4));
    b.join(k, deck[1], v(0.3, fl + 0.3, -2.15));
    // ---- hold ----
    for (name, p, h, tint) in [
        ("Wine chest", v(1.3, 0.36, -0.6), v(0.45, 0.36, 0.5), oxide), ("Wine chest", v(1.3, 0.36, 0.6), v(0.45, 0.36, 0.5), oxide),
        ("Painting crate", v(1.35, 0.72, 2.6), v(0.2, 0.72, 0.95), ivory), ("Clock crate", v(-1.35, 0.85, 1.6), v(0.4, 0.85, 0.4), gold),
        ("Travel trunk", v(-1.35, 0.32, 0.3), v(0.42, 0.32, 0.55), green)] {
        let k = b.crate_(name, tint, v(p.x, fl + p.y, p.z), h);
        b.parts[k].mat = Mat::Wood;
        b.join(k, deck[2], v(p.x - p.x.signum() * 1.0, fl + 0.3, p.z));
    }
    let chest = b.parts.iter().rposition(|p| p.name == "Wine chest").unwrap();
    let trunk = b.parts.iter().rposition(|p| p.name == "Travel trunk").unwrap();
    let k = b.crate_("Silver case", steel, v(-1.35, fl + 0.64 + 0.26, 0.3), v(0.36, 0.25, 0.42));
    b.join(k, trunk, v(-0.4, fl + 0.7, 0.3));
    let k = b.crate_("Music box", gold, v(1.3, fl + 0.72 + 0.27, 0.6), v(0.35, 0.26, 0.35));
    b.join(k, chest, v(0.4, fl + 0.75, 0.6));

    // ---- lights ----
    let (warm, amber) = (v(1.0, 0.76, 0.48) * 6.0, v(1.0, 0.5, 0.22) * 5.0);
    let mut l = |p: usize, at: V3, d: V3, col: V3, r: u8| { let (lo, hi) = (b.rooms[r as usize].lo, b.rooms[r as usize].hi); b.lamp(p, at, d, col, lo, hi); };
    l(f1, v(0.0, 3.1, -12.3), v(0.0, -1.0, 0.2), warm, lounge);
    l(w2, v(0.0, 3.0, -7.2), v(0.0, -0.8, -0.5), warm, lounge);
    l(w2, v(0.0, 3.0, -6.8), v(0.0, -0.7, 0.6), warm, cabins);
    l(w3, v(0.0, 1.5, -1.7), v(0.0, -0.9, -0.4), warm, cabins);
    l(w3, v(0.0, 3.0, -1.3), v(0.0, -0.8, 0.6), v(0.8, 0.9, 1.0) * 5.0, hold);
    l(f5, v(0.0, 3.1, 9.4), v(0.0, -1.0, -0.2), amber, hall);
    l(stern, v(0.0, 2.9, 15.3), v(0.0, -0.6, -0.8), amber, hall);
    b.finish(4, v(17.0, 11.0, 39.0))
}
