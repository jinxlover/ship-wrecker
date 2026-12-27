//! Carbolic Sunday, a hull washer: three rooms in line with an eight-sided hood gaping out of the port side.
//! The hood is lofted sideways, away from the hull, so its stations are measured in `u`, metres to port.
use super::laundry::{acid, dead_leg, flange, spout};
use super::*;

/// One opening of the hood: distance to port, half length along the ship, half height, and how much the corners are cut.
#[derive(Clone, Copy)]
struct Mouth(f32, f32, f32, f32);
impl Mouth {
    /// Corners going round from the middle of the top edge, forward end last. Even the straight top is two lengths.
    fn at(&self, k: usize) -> V3 {
        let Mouth(u, z, y, c) = *self;
        let (z, y) = [(0.0, y), (z - c, y), (z, y - c), (z, c - y), (z - c, -y), (0.0, -y), (c - z, -y), (-z, c - y), (-z, y - c), (c - z, y)][k % 10];
        v(-u, y, z)
    }
}

/// A plate between two frames, welded to each at the middle of its end. The first two corners lie on the first frame.
fn sheet(b: &mut Builder, s: Skin, p: [V3; 4], out: V3, th: f32, on: [usize; 2], room: u8) -> usize {
    let k = b.panel(s, p, out, th, 0.018);
    b.parts[k].label = s.label;
    b.parts[k].rooms = [room, NOROOM];
    let q = b.parts[k].rot;
    let (x, y) = (q.rot(X), q.rot(Y));
    for (i, (a, c, o)) in [(p[0], p[1], p[3]), (p[3], p[2], p[0])].into_iter().enumerate() {
        let m = (a + c) * 0.5;
        let along = (c - a).norm();
        let inward = (o - a).off(along).norm();
        b.seam(k, on[i], m + inward * 0.12 - y * (th * 0.5), x, y, inward, v(((c - a).len() * 0.5 - 0.12).clamp(0.12, 0.38), 0.15, 0.13), Kind::Weld, Line::None, room != NOROOM);
    }
    k
}

pub fn build(mut b: Builder) -> Ship {
    let (aqua, white, coral, primer, rust, bare, slate, ink, steel, sour, green, rinse) = (c(0x3b8f92), c(0xc9c8ba), c(0xb9503a), c(0x74594a), c(0x7d4630), c(0x7f8684), c(0x566064), c(0x25292b), c(0x868e92), c(0xb8a02c), c(0x4d6f58), c(0x6c8ea0));
    let o = chamfered(0.72, 0.62);
    let full = |z: f32| Station(z, 2.0, 1.75, 0.0);
    let st = [Station(-12.6, 1.45, 1.2, 0.0), full(-10.6), full(-7.5), full(-4.3), full(0.0), full(4.3)];
    // the pump room comes first: its air is what the levers blow with
    // the pump room has leaked down: it holds air for one blow, and there are two lines
    let pump = b.room("pump room", v(-1.86, -1.6, -4.23), v(1.86, 1.6, 4.22), 0.6);
    let cab = b.room("control cab", v(-1.86, -1.6, -12.5), v(1.86, 1.6, -7.57), 1.0);
    let lock = b.room("wash lock", v(-1.86, -1.6, -7.43), v(1.86, 1.6, -4.37), 1.0);

    // ---- hull ----
    let (d1, d2) = ((0.5f32, 0.6f32, -1.2f32, 0.9f32), (-0.55f32, 0.6f32, -1.2f32, 0.9f32));
    let bow = b.bulkhead("Bow plate", st[0], &o, 0.0, 0.16, white, None);
    let f1 = b.ring(st[1], &o, 0.15, slate);
    let w2 = b.bulkhead("Bulkhead", st[2], &o, 0.15, 0.14, white, Some(d1));
    let w3 = b.bulkhead("Bulkhead", st[3], &o, 0.15, 0.14, green, Some(d2));
    let f4 = b.ring(st[4], &o, 0.15, slate);
    let stern = b.bulkhead("Stern plate", st[5], &o, 0.0, 0.16, primer, None);
    b.parts[bow].rooms = [cab, NOROOM];
    b.parts[w2].rooms = [cab, lock];
    b.parts[w3].rooms = [lock, pump];
    b.parts[stern].rooms = [pump, NOROOM];
    let fr = [bow, f1, w2, w3, f4, stern];
    // facets clockwise from the upper right: 1 starboard, 3 belly, 5 port, 7 roof
    let sk = b.loft(&st, &o, &fr, &[cab, cab, lock, pump, pump], |s, i| {
        let p = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });
        match (s, i) {
            (0, 7) | (0, 0) | (0, 6) | (1, 6) => glazed("Cab window"),
            (0, 1) => skin("Bow panel", primer),
            (0, 5) => skin("Bow panel", coral),
            (0, _) => skin("Bow panel", ink),
            (2, 1) => None,
            (_, 3) => None,
            (1, 5) => p("Side plate", white, "CARBOLIC SUNDAY"),
            (2, 5) => skin("Side plate", coral),
            (_, 5) => skin("Side plate", bare),
            (_, 1) => skin("Side plate", if s == 3 { rust } else { primer }),
            (_, 2) => skin("Bilge plate", if s == 1 { green } else { rust }),
            (_, 4) => skin("Bilge plate", primer),
            (_, 7) => skin("Roof plate", if s % 2 == 1 { aqua } else { white }),
            (_, 0) => skin("Shoulder plate", primer),
            _ => skin("Shoulder plate", if s == 2 { coral } else { aqua }),
        }
    });
    let rooms = [cab, cab, lock, pump, pump];
    b.lofted_belly(&st, &fr, &rooms, ink, rust);

    // ---- keel: it runs in a slot between the belly plates, on the outside, where the yard can hold it ----
    let mut keel = 0;
    for (z0, z1, f) in [(-10.72f32, -7.52f32, vec![(f1, -10.6f32), (w2, -7.5)]), (-7.48, -4.32, vec![(w2, -7.5), (w3, -4.3)]), (-4.28, 4.38, vec![(w3, -4.3), (f4, 0.0), (stern, 4.3)])] {
        keel = b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Paint, ink, v(0.0, -1.79, (z0 + z1) * 0.5), v(0.2, 0.18, (z1 - z0) * 0.5));
        for (k, (f, z)) in f.into_iter().enumerate() {
            let z = z.clamp(z0 + 0.06, z1 - 0.06);
            b.seam(keel, f, v(if k % 2 == 0 { 0.2 } else { -0.2 }, -1.78, z), Z, -Y, X, v(0.16, 0.16, 0.13), Kind::Bracket, Line::None, false);
        }
    }
    b.parts[keel].anchor = true;
    let mut deck = vec![];
    for (z0, z1, fa, fb) in [(-11.3f32, -7.6f32, f1, w2), (-7.4, -4.4, w2, w3), (-4.2, -0.02, w3, f4), (0.02, 4.2, f4, stern)] {
        let d = b.bx("Deck plate", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, -1.3, (z0 + z1) * 0.5), v(1.32, 0.05, (z1 - z0) * 0.5));
        let za = if fa == f1 { -10.6 } else { z0 };
        b.join(d, fa, v(1.0, -0.6, za + 0.6));
        b.join(d, fb, v(-1.0, -0.6, z1 - 0.6));
        deck.push(d);
    }
    let fl = -1.25f32;

    // ---- doors ----
    b.door("Cab door", w2, d1, -1.0, -1.0, [cab, lock], coral);
    b.door("Pump room door", w3, d2, 1.0, 1.0, [lock, pump], coral);
    // the outer door slides along the starboard side; the side plate is two pieces with a door frame between
    let (dz, dh) = (-5.9f32, 0.66f32);
    let coaming = b.part("Door frame", Style::Frame, Bay::Press, Mat::Paint, coral, vec![
        Prim::new(Form::Box, v(0.09, 1.08, 0.07)).at(v(0.0, 0.0, -dh - 0.07), QI), Prim::new(Form::Box, v(0.09, 1.08, 0.07)).at(v(0.0, 0.0, dh + 0.07), QI),
        Prim::new(Form::Box, v(0.09, 0.07, dh)).at(v(0.0, 1.01, 0.0), QI), Prim::new(Form::Box, v(0.09, 0.07, dh)).at(v(0.0, -1.01, 0.0), QI)], v(1.92, 0.0, dz), QI);
    b.parts[coaming].rooms = [lock, NOROOM];
    let py = 1.085f32;
    for (z0, z1, on) in [(-7.5f32, dz - dh - 0.14, [w2, coaming]), (dz + dh + 0.14, -4.3, [coaming, w3])] {
        sheet(&mut b, skin("Side plate", primer).unwrap(), [v(2.0, py, z0), v(2.0, -py, z0), v(2.0, -py, z1), v(2.0, py, z1)], X, 0.14, on, lock);
    }
    for (f, y) in [(0usize, 1.0f32), (2, -1.0)] { let i = b.join_as(coaming, sk[2][f].unwrap(), v(2.6, y * 1.2, dz), Kind::Weld, Line::None); b.joints[i].seal = true; }
    let od = b.part("Outer door", Style::Door, Bay::Workshop, Mat::Paint, coral, vec![Prim::new(Form::Box, v(dh + 0.08, 1.06, 0.055))], v(2.075, 0.0, dz), Q::axes(-Z, Y, X));
    b.role(od, Role::Door);
    b.parts[od].slide = v(0.0, 0.0, -1.42);
    b.parts[od].rooms = [lock, NOROOM];
    b.label(od, "KEEP CLEAR");
    b.join(od, coaming, v(2.5, 1.5, dz + 0.3));

    // ---- hood: three hoops outside, plates between ----
    let m = [Mouth(2.13, 4.3, 1.06, 0.4), Mouth(4.4, 4.9, 2.3, 0.9), Mouth(7.0, 5.9, 3.9, 1.5)];
    let quarter = |n: usize| -> [usize; 3] { [[0, 1, 2], [3, 4, 5], [5, 6, 7], [8, 9, 0]][n] };
    let mut hoop = [[0usize; 4]; 3];
    for (h, mo) in m.iter().enumerate() {
        let name = ["Hood root", "Hood hoop", "Hood lip"][h];
        for n in 0..4 {
            // each quarter is half the long edge, a cut corner and half of an end
            let k = quarter(n);
            let mut pts: Vec<V3> = k.iter().map(|&i| mo.at(i)).collect();
            let side = v(-mo.0, 0.0, if n < 2 { mo.1 } else { -mo.1 });
            if n % 2 == 0 { pts.push(side) } else { pts.insert(0, side) }
            let mid = (pts[0] + pts[3]) * 0.5;
            let (d, w) = (0.12, 0.13);
            let prims = pts.windows(2).map(|p| {
                let x = (p[1] - p[0]).norm();
                let c = (p[0] + p[1]) * 0.5;
                let mut out = x.cross(X);
                if out.dot(c - v(c.x, 0.0, 0.0)) < 0.0 { out = -out; }
                Prim::new(Form::Box, v((p[1] - p[0]).len() * 0.5 - 0.01, d, w)).at(c + out * (d + 0.03) - mid, Q::axes(x, out, x.cross(out)))
            }).collect();
            hoop[h][n] = b.part(name, Style::Frame, Bay::Press, Mat::Paint, [slate, aqua, coral][h], prims, mid, QI);
        }
        let u = -mo.0;
        for (n, k, p) in [(0usize, 1usize, v(u, 0.0, mo.1 + 0.15)), (1, 2, v(u, -mo.2 - 0.15, 0.0)), (2, 3, v(u, 0.0, -mo.1 - 0.15)), (3, 0, v(u, mo.2 + 0.15, 0.0))] {
            let out = v(0.0, p.y, p.z).norm();
            b.seam(hoop[h][n], hoop[h][k], p + out * 0.08, X, out, out.cross(X), v(0.18, 0.15, 0.15), Kind::Bracket, Line::None, false);
        }
    }
    // the root is welded to the pump room's side plates, close to each of its frames
    for n in 0..4 {
        let (y, z) = (if n % 3 == 0 { 1.0f32 } else { -1.0 }, if n < 2 { 1.0f32 } else { -1.0 });
        let seg = if z > 0.0 { 4 } else { 3 };
        let f = if y > 0.0 { 6 } else { 4 };
        for z in [z * 0.5, z * 3.6] { b.join_as(hoop[0][n], sk[seg][f].unwrap(), v(-2.3, y * 2.0, z), Kind::Weld, Line::None); }
    }
    let of = |k: usize| -> usize { match k { 0 | 1 => 0, 2 => 0, 3 | 4 => 1, 5 | 6 => 2, 7 => 2, _ => 3 } };
    let mut hood = vec![];
    for s in 0..2 {
        let mut row = vec![];
        for k in 0..10 {
            let j = (k + 1) % 10;
            let p = [m[s].at(k), m[s].at(j), m[s + 1].at(j), m[s + 1].at(k)];
            let mid = (p[0] + p[1] + p[2] + p[3]) * 0.25;
            let sk = match (s, k) {
                (1, 9) => Skin { label: "HULL CARE", ..skin("Hood plate", aqua).unwrap() },
                (1, 0) => Skin { label: "TARROWBY", ..skin("Hood plate", aqua).unwrap() },
                (1, 7) => glazed("Hood window").unwrap(),
                (1, 2) => skin("Hood end", white).unwrap(),
                (0, 2) | (0, 7) => skin("Hood end", aqua).unwrap(),
                (_, 4) | (_, 5) => skin("Hood belly", if s == 0 { primer } else { rust }).unwrap(),
                (_, 3) | (_, 6) => skin("Hood corner", primer).unwrap(),
                (_, 1) | (_, 8) => skin("Hood corner", if s == 0 { white } else { coral }).unwrap(),
                _ => skin("Hood plate", white).unwrap(),
            };
            row.push(sheet(&mut b, sk, p, v(0.0, mid.y, mid.z), 0.12, [hoop[s][of(k)], hoop[s + 1][of(k)]], NOROOM));
        }
        hood.push(row);
    }
    // eaves reach over and under a round hull; the ends are cut to its curve
    let (ue, ye, ze) = (9.2f32, 3.3f32, 4.4f32);
    let mut tips = vec![];
    for (n, y, z) in [(0usize, 1.0f32, 1.0f32), (1, -1.0, 1.0), (2, -1.0, -1.0), (3, 1.0, -1.0)] {
        // the beam turns the corner, so the cheek has something to hang on
        let (c0, k0, k1) = (v(-ue - 0.12, y * (ye - 0.06), z * (ze * 0.5 + 0.01)), v(-ue - 0.12, y * (ye - 0.1), z * (ze + 0.06)), v(-ue - 0.12, y * 2.42, z * 5.2));
        let tip = b.part("Eave beam", Style::Beam, Bay::Press, Mat::Paint, if y > 0.0 { coral } else { rust }, vec![Prim::new(Form::Box, v(0.12, 0.13, ze * 0.5 - 0.02)), Prim::new(Form::Box, v(0.12, 0.12, (k1 - k0).len() * 0.5)).at((k0 + k1) * 0.5 - c0, Q::frame(k1 - k0, Y))], c0, QI);
        let s = match (n, y > 0.0) { (3, _) => Skin { label: "BARE METAL", ..skin("Eave plate", white).unwrap() }, (0, _) => Skin { label: "IN ONE PASS", ..skin("Eave plate", white).unwrap() }, _ => skin("Eave plate", primer).unwrap() };
        sheet(&mut b, s, [v(-7.0, y * 3.9, 0.0), v(-7.0, y * 3.9, z * ze), v(-ue, y * ye, z * ze), v(-ue, y * ye, 0.0)], Y * y, 0.12, [hoop[2][n], tip], NOROOM);
        let brush = b.bx("Brush seal", Style::Fender, Bay::Workshop, Mat::Rubber, ink, v(-ue - 0.37, y * (ye - 0.08), z * (ze * 0.5 + 0.01)), v(0.12, 0.07, ze * 0.5 - 0.1));
        b.join(brush, tip, v(-ue - 0.3, y * 4.2, z * 1.2));
        b.join(brush, tip, v(-ue - 0.3, y * 4.2, z * 3.4));
        tips.push(tip);
        // corner cheek, then the side strip below it
        let zt = |u: f32| z * (5.9 - (u - 7.0) * 0.6 / 2.2 * 1.0);
        let c = sheet(&mut b, skin("Hood cheek", if y > 0.0 { coral } else { primer }).unwrap(), [v(-7.0, y * 3.9, z * 4.4), v(-7.0, y * 2.4, z * 5.9), v(-ue, y * 2.4, z * 5.3), v(-ue, y * 3.3, z * 4.4)], v(0.0, y, z), 0.12, [hoop[2][n], tip], NOROOM);
        let e = b.panel(skin("Hood cheek", white).unwrap(), [v(-7.0, y * 0.01, zt(7.0)), v(-7.72, y * 0.01, zt(7.72)), v(-8.8, y * 2.38, zt(8.8)), v(-7.0, y * 2.38, zt(7.0))], Z * z, 0.12, 0.018);
        b.join_as(e, hoop[2][n], v(-7.1, y * 1.7, z * 6.6), Kind::Weld, Line::None);
        b.join_as(e, c, v(-8.0, y * 2.6, z * 6.4), Kind::Weld, Line::None);
        tips.push(e);
    }
    // stays carry the weight of the lip back over two frames that stand on the hull
    for (n, y, z) in [(0usize, 1.0f32, 1.0f32), (1, -1.0, 1.0), (2, -1.0, -1.0), (3, 1.0, -1.0)] {
        let zf = z * 3.35;
        let mm = v(0.0, y * 3.1, zf);
        let leg = |p: V3, q: V3| Prim::new(Form::Box, v(0.12, 0.12, (q - p).len() * 0.5)).at((p + q) * 0.5 - mm, Q::frame(q - p, Z));
        let apex = v(-1.0, y * 4.35, zf);
        let a = b.part("Stay frame", Style::Truss, Bay::Press, Mat::Paint, if y > 0.0 { white } else { primer }, vec![leg(v(-1.15, y * 1.87, zf), apex), leg(v(1.15, y * 1.87, zf), apex)], mm, QI);
        let seg = if z > 0.0 { 4 } else { 3 };
        for x in [-1.0f32, 1.0] {
            // the belly has a slot for the keel, so the feet stand on the plates either side of it
            let on = if y > 0.0 { sk[seg][7].unwrap() } else { b.belly(seg, x) };
            b.join(a, on, v(x * 1.15, y * 2.1, zf + z * 0.7));
        }
        let s = b.beam("Hood stay", Style::Truss, Bay::Press, Mat::Paint, if y > 0.0 { aqua } else { primer }, v(-1.12, y * 4.42, zf), v(-7.0, y * 4.3, z * 3.7), 0.11, 0.11);
        b.join(s, a, v(-1.0, y * 5.0, zf));
        b.join(s, hoop[2][n], v(-7.0, y * 4.9, z * 3.7));
    }

    // ---- inside the hood ----
    for z in [-2.9f32, 0.0, 2.9] {
        let g = b.part("Catch grille", Style::Radiator, Bay::Workshop, Mat::Steel, bare, vec![Prim::new(Form::Box, v(0.05, 0.78, 0.95)), Prim::new(Form::Box, v(0.24, 0.14, 0.1)).at(v(0.24, 0.0, -1.04), QI), Prim::new(Form::Box, v(0.24, 0.14, 0.1)).at(v(0.24, 0.0, 1.04), QI)], v(-2.49, 0.0, z), QI);
        let on = |z: f32| sk[if z > 0.0 { 4 } else { 3 }][5].unwrap();
        for e in [-1.04f32, 1.04] { b.join(g, on(z + e), v(-2.2, 0.5, z + e)); }
    }
    let path = |y: f32, du: f32| { let a = y.abs(); -(du + if a <= 1.5 { 6.6 } else { 6.6 + (a - 1.5) * 1.4 / 1.95 }) };
    let mut gantry = vec![];
    for (z, name) in [(-3.6f32, "Acid gantry"), (1.4, "Rinse gantry")] {
        let mm = v(-7.0, 0.0, z);
        let pts = [v(path(3.42, 0.0), 3.42, z), v(-6.6, 1.5, z), v(-6.6, -1.5, z), v(path(3.42, 0.0), -3.42, z)];
        let g = b.part(name, Style::Truss, Bay::Press, Mat::Paint, if z < 0.0 { sour } else { rinse }, pts.windows(2).map(|p| Prim::new(Form::Box, v(0.13, 0.13, (p[1] - p[0]).len() * 0.5)).at((p[0] + p[1]) * 0.5 - mm, Q::frame(p[1] - p[0], Z))).collect(), mm, QI);
        for y in [1.0f32, -1.0] {
            let tip = tips[match (y > 0.0, z > 0.0) { (true, true) => 0, (false, true) => 2, (false, false) => 4, _ => 6 }];
            let _ = tip;
            let eave = b.near(v(-8.0, y * 3.55, z), "Eave plate");
            // clamped from below, so nothing shows through the lettering
            b.seam(g, eave, v(-7.93, y * 3.46, z), Z, Y * -y, X, v(0.16, 0.09, 0.13), Kind::Bracket, Line::None, false);
        }
        gantry.push(g);
    }

    // ---- acid: two tanks, starboard, out of the customer's sight ----
    let mut saddles = vec![];
    for (z, seg) in [(-1.4f32, 3usize), (1.4, 4)] {
        let s = b.bx("Tank saddle", Style::Pylon, Bay::Press, Mat::Steel, rust, v(2.13, 0.0, z), v(0.12, 1.05, 0.28));
        b.join(s, sk[seg][1].unwrap(), v(2.1, 0.1, z - 0.9));
        b.join(s, sk[seg][1].unwrap(), v(2.1, -0.1, z + 0.9));
        saddles.push(s);
    }
    // the feed: tanks, lever, pump, over the pump room ceiling, out across the hood to the spray bars, and back to the spent tank
    let (mut n, zc) = ([0.0f32; 2], 2.75f32);
    // the handle faces out to starboard, where the player floats
    let l0 = b.part("Blow lever", Style::Lever, Bay::Workshop, Mat::Paint, sour, vec![Prim::new(Form::Box, v(0.24, 0.31, 0.27))], v(3.05, 0.0, zc), Q::axes(Z, Y, -X));
    b.role(l0, Role::Lever);
    b.parts[l0].on = true;
    b.label(l0, "FEED");
    for y in [0.95f32, -0.95] {
        let t = b.rod("Acid tank", Style::Tank, Bay::Workshop, Mat::Paint, sour, v(3.05, y, -2.2), v(3.05, y, 2.2), 0.8, 0.8);
        b.label(t, "ACID");
        b.parts[t].role = Role::Vat;
        b.parts[t].content = 1.0;
        for &s in &saddles { let z = b.parts[s].pos.z; b.join(t, s, v(2.3, y * 2.4, z)); }
        let k = b.run("Tank outlet", Role::Plain, &[v(3.05, y, 2.36), v(3.05, y, zc), v(3.05, y * 0.5, zc)], 0.1, coral);
        b.join_as(k, t, v(3.8, y * 1.6, 2.3), Kind::Collar, Line::None);
        b.join_as(k, l0, v(3.8, y * 0.4, zc), Kind::Collar, Line::None);
    }
    let blue = c(0x2f6fb0);
    let cock = b.bx("Air main cock", Style::Pump, Bay::Workshop, Mat::Paint, blue, v(2.24, 0.62, 3.2), v(0.2, 0.2, 0.2));
    b.join(cock, sk[4][1].unwrap(), v(2.1, 0.9, 3.2));
    let air = b.run("Air main", Role::Plain, &[v(2.46, 0.62, 3.2), v(3.05, 0.62, 3.2), v(3.05, 0.1, 3.1)], 0.06, blue);
    b.join_as(air, cock, v(2.45, 0.9, 3.2), Kind::Collar, Line::None);
    b.join(air, l0, v(2.9, 0.1, 3.7));
    let feed = acid(&mut b, 0, &mut n, &[v(2.66, 0.0, zc), v(1.72, 0.0, zc)], sour);
    flange(&mut b, feed, l0, v(2.72, 0.0, zc), X, Z);
    let inlet = acid(&mut b, 0, &mut n, &[v(1.4, 0.0, zc), v(1.1, 0.0, zc), v(1.1, -0.24, zc)], sour);
    flange(&mut b, feed, inlet, v(1.56, 0.0, zc), X, Y);
    let ap = b.bx("Acid pump", Style::Pump, Bay::Workshop, Mat::Paint, coral, v(1.1, -0.82, zc), v(0.42, 0.42, 0.45));
    (b.parts[ap].role, b.parts[ap].content, b.parts[ap].param) = (Role::Acid, 1.0, [0.0, n[0], 0.0, 0.0]);
    n[0] += 1.0;
    b.join(ap, deck[3], v(0.4, -1.0, zc));
    flange(&mut b, ap, inlet, v(1.1, -0.36, zc), Y, -X);
    let riser = acid(&mut b, 0, &mut n, &[v(1.1, -0.7, 2.12), v(1.1, 1.1, 2.12), v(-1.1, 1.1, 2.12)], sour);
    flange(&mut b, riser, ap, v(1.1, -0.7, 2.26), Z, -X);
    let over = acid(&mut b, 0, &mut n, &[v(-1.1, 1.1, 1.9), v(-1.1, 1.1, -1.45), v(-1.1, 0.5, -1.45), v(-1.3, 0.5, -1.45)], sour);
    flange(&mut b, over, riser, v(-1.1, 1.1, 1.98), Z, X);
    b.join(over, f4, v(-0.8, 0.9, 0.3));
    let s1 = acid(&mut b, 0, &mut n, &[v(-1.62, 0.5, -1.45), v(-4.35, 0.5, -1.45)], sour);
    flange(&mut b, s1, over, v(-1.46, 0.5, -1.45), X, -Y);
    let s2 = acid(&mut b, 0, &mut n, &[v(-4.6, 0.46, -1.57), v(-6.36, 0.0, -3.1)], sour);
    flange(&mut b, s2, s1, v(-4.47, 0.48, -1.5), v(-0.9, 0.0, -0.4), Y);
    let zp = -3.31f32;
    let mut bars = vec![];
    for y in [1.0f32, -1.0] {
        let bar = acid(&mut b, 0, &mut n, &[v(-6.6, y * 0.14, zp), v(-6.6, y * 1.5, zp), v(path(2.75, 0.0), y * 2.75, zp)], sour);
        flange(&mut b, bar, s2, v(-6.55, y * 0.1, zp + 0.08), Y, v(0.6, 0.0, 0.8));
        b.join(bar, gantry[0], v(-6.3, y * 1.1, -3.2));
        // each head keeps the acid behind its nozzle
        for (a, slot) in [(0.75f32, Z), (2.3, if y > 0.0 { v(0.0, 0.5, 0.87) } else { Z })] {
            let u = path(a, 0.0);
            let h = b.rod("Spray head", Style::Gauge, Bay::Vault, Mat::Steel, steel, v(u - 0.22, y * a, zp), v(u - 0.75, y * a, zp), 0.13, 0.2);
            (b.parts[h].role, b.parts[h].content) = (Role::Trap, 1.0);
            b.parts[h].param[2] = match (y > 0.0, a < 1.0) { (false, false) => 270.0, (true, false) => 320.0, (false, true) => 410.0, _ => 500.0 };
            let at = v(u - 0.17, y * a, zp);
            spout(&mut b, h, at, -X, slot.norm());
            flange(&mut b, h, bar, at, X, slot);
        }
        bars.push(bar);
    }
    let r1 = acid(&mut b, 0, &mut n, &[v(-7.42, -2.98, -3.08), v(-6.4, -3.12, -2.5), v(-4.55, -2.02, -1.3)], sour);
    flange(&mut b, r1, bars[1], v(-7.48, -2.88, -3.2), v(0.2, -0.7, 0.6), -X);
    let r2 = acid(&mut b, 0, &mut n, &[v(-4.3, -1.88, -1.22), v(-2.85, -1.0, -1.2), v(-2.85, -1.2, -1.2)], sour);
    flange(&mut b, r2, r1, v(-4.43, -1.95, -1.26), v(0.85, 0.5, 0.0), Z);
    let r3 = acid(&mut b, 0, &mut n, &[v(-2.85, -1.63, -1.2), v(-2.68, -1.78, -1.2)], sour);
    flange(&mut b, r3, r2, v(-2.85, -1.43, -1.2), Y, -X);
    // blank stubs, where the last overhaul moved a pipe and left the end of the old one
    for (pipe, p, at, hang, secs) in [
        (over, v(-1.1, 1.1, 0.9), v(-1.86, 0.1, 1.05), -Y, 800.0),
        (over, v(-1.1, 1.1, 0.0), v(1.0, -0.7, -1.6), -Y, 540.0),
        (over, v(-1.1, 1.1, -0.9), v(1.0, -0.8, -2.5), -Y, 720.0),
        (riser, v(0.1, 1.1, 2.12), v(1.05, -0.2, 1.25), -Y, 760.0),
        (feed, v(2.4, 0.0, zc), v(3.2, 0.3, 4.3), Y, 460.0),
        (s1, v(-4.0, 0.5, -1.45), v(-5.3, 0.9, -5.3), Y, 620.0),
        (s2, v(-5.5, 0.23, -2.35), v(-5.7, 0.2, -5.4), Y, 670.0),
        (r1, v(-5.5, -2.58, -1.92), v(-2.5, 0.0, -2.6), Y, 580.0)] { dead_leg(&mut b, pipe, p, at, hang, sour, secs); }
    // rinse: a flat duct with square clips, so it cannot be taken for acid
    let tank = b.rod("Rinse tank", Style::Tank, Bay::Workshop, Mat::Paint, rinse, v(2.95, -0.2, -11.2), v(2.95, -0.2, -8.35), 0.72, 0.72);
    b.label(tank, "RINSE");
    let s = b.bx("Tank saddle", Style::Pylon, Bay::Press, Mat::Steel, rust, v(2.12, -0.2, -9.4), v(0.11, 0.6, 0.5));
    b.join(s, sk[1][1].unwrap(), v(2.1, 0.3, -10.4));
    b.join(s, sk[1][1].unwrap(), v(2.1, -0.4, -8.5));
    b.join(tank, s, v(2.4, 0.9, -9.4));
    b.join(tank, s, v(2.4, -1.3, -9.4));
    for y in [1.0f32, -1.0] {
        let d = b.bx("Rinse duct", Style::Locker, Bay::Workshop, Mat::Paint, rinse, v(-6.6, y * 0.76, 1.08), v(0.1, 0.75, 0.18));
        b.join(d, gantry[1], v(-6.2, y * 0.8, 1.3));
        let n = b.bx("Rinse bar", Style::Gauge, Bay::Workshop, Mat::Steel, steel, v(-6.85, y * 0.78, 1.08), v(0.14, 0.5, 0.1));
        b.join_as(n, d, v(-6.9, y * 0.78, 0.5), Kind::Latch, Line::None);
    }

    // the water main: tank, a short pipe into the hull, and out through the grille wall to the duct
    let wp = b.run("Rinse pipe", Role::Plain, &[v(2.95, -0.2, -8.28), v(2.95, -0.2, -7.95), v(2.08, -0.2, -7.95)], 0.08, rinse);
    b.join_as(wp, tank, v(3.2, 0.1, -8.3), Kind::Collar, Line::None);
    b.join(wp, sk[1][1].unwrap(), v(2.1, 0.0, -7.9));
    let main = b.beam("Rinse main", Style::Locker, Bay::Workshop, Mat::Paint, rinse, v(-2.06, 0.82, 1.42), v(-6.47, 0.82, 1.12), 0.12, 0.07);
    b.join(main, sk[4][5].unwrap(), v(-2.1, 0.95, 1.42));
    b.join(main, b.near(v(-6.6, 0.76, 1.08), "Rinse duct"), v(-6.5, 0.9, 1.12));

    // ---- spent acid: sump in the grille, tank tucked under the throat ----
    let sump = b.part("Spent sump", Style::Pump, Bay::Workshop, Mat::Steel, slate, vec![Prim::new(Form::Box, v(0.24, 0.16, 0.24)), Prim::new(Form::Box, v(0.12, 0.1, 0.14)).at(v(-0.34, -0.04, 0.0), QI), Prim::new(Form::Cone(0.1, 0.1), v(0.1, 0.1, 0.3)).at(v(-0.36, -0.42, 0.0), Q::frame(Y, Z))], v(-2.27, -0.5, 1.45), QI);
    (b.parts[sump].role, b.parts[sump].content, b.parts[sump].param) = (Role::Acid, 1.0, [1.0, n[1], 0.0, 0.0]);
    n[1] += 1.0;
    b.join(sump, sk[4][5].unwrap(), v(-2.2, -0.5, 2.1));
    let l1 = b.part("Blow lever", Style::Lever, Bay::Workshop, Mat::Paint, rust, vec![Prim::new(Form::Box, v(0.24, 0.28, 0.27))], v(-2.29, 0.14, 1.45), Q::axes(-Z, Y, X));
    b.role(l1, Role::Lever);
    (b.parts[l1].on, b.parts[l1].param) = (true, [1.0, 0.0, 0.0, 0.0]);
    b.label(l1, "SPENT");
    b.join(l1, sk[4][5].unwrap(), v(-2.2, 0.1, 1.95));
    let k = b.bx("Air main cock", Style::Pump, Bay::Workshop, Mat::Paint, blue, v(-2.17, 0.55, 1.45), v(0.13, 0.12, 0.13));
    b.join(k, sk[4][5].unwrap(), v(-2.1, 0.55, 1.75));
    // a small clamp close to the wall, clear of the handle
    b.seam(k, l1, v(-2.1, 0.43, 1.45), Z, Y, X, v(0.12, 0.06, 0.06), Kind::Collar, Line::None, false);
    flange(&mut b, sump, l1, v(-2.3, -0.24, 1.45), Y, -X);
    let q1 = acid(&mut b, 1, &mut n, &[v(-2.63, -1.56, 1.45), v(-2.95, -1.68, 1.6), v(-2.95, -1.68, 2.5)], rust);
    flange(&mut b, q1, sump, v(-2.63, -1.3, 1.45), Y, -X);
    let q2 = acid(&mut b, 1, &mut n, &[v(-2.95, -1.68, 2.72), v(-2.95, -1.68, 2.95), v(-2.15, -2.18, 2.95), v(-2.15, -2.18, 2.5)], rust);
    flange(&mut b, q2, q1, v(-2.95, -1.68, 2.61), Z, -X);
    dead_leg(&mut b, q1, v(-2.95, -1.68, 2.1), v(-2.15, -1.2, 3.6), -Y, rust, 360.0);
    let t = b.rod("Spent tank", Style::Tank, Bay::Workshop, Mat::Paint, rust, v(-2.15, -2.18, -2.4), v(-2.15, -2.18, 2.3), 0.6, 0.6);
    b.label(t, "SPENT");
    (b.parts[t].role, b.parts[t].content) = (Role::Vat, 1.0);
    flange(&mut b, q2, t, v(-2.15, -2.18, 2.4), Z, -Y);
    flange(&mut b, r3, t, v(-2.63, -1.83, -1.2), v(0.75, -0.65, 0.0), Z);
    let n = v(-0.765, -0.644, 0.0);
    for (z, seg) in [(-1.5f32, 3usize), (1.1, 4)] {
        let foot = v(-1.72, -1.417, z);
        let s = b.part("Tank saddle", Style::Pylon, Bay::Press, Mat::Steel, rust, vec![Prim::new(Form::Box, v(0.3, 0.13, 0.28))], foot + n * 0.13, Q::axes(v(-n.y, n.x, 0.0), n, Z));
        b.join(s, sk[seg][4].unwrap(), foot + n * 0.1 + v(0.6, -0.7, 0.5));
        b.join(t, s, v(-1.3, -2.2, z));
    }

    // ---- engines: two press the hood onto the work, two drive the ship ----
    for z in [-4.3f32, 4.3] {
        let e = b.rod("Pressing engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(2.03, 0.0, z), v(4.3, 0.0, z), 0.5, 0.5);
        for (y, s) in [(0.9f32, 1.0f32), (-0.9, -1.0)] {
            let near = b.near(v(1.95, y * 0.3, z + s * 0.3 * z.signum()), "Side plate");
            b.join(e, near, v(2.1, y * 1.2, z + s * 0.35 * z.signum()));
        }
        let n = b.bell("Engine bell", v(4.32, 0.0, z), v(5.5, 0.0, z), 0.3, 0.62);
        b.join(n, e, v(4.4, 0.9, z));
    }
    let mount = b.part("Engine mount", Style::Beam, Bay::Press, Mat::Paint, primer, vec![Prim::new(Form::Box, v(1.75, 0.5, 0.3)), Prim::new(Form::Box, v(0.3, 0.3, 0.3)).at(v(0.0, 0.8, 0.0), QI), Prim::new(Form::Box, v(0.3, 0.3, 0.3)).at(v(0.0, -0.8, 0.0), QI)], v(0.0, 0.0, 4.69), QI);
    for (x, y) in [(1.0f32, 1.0f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] { b.join_as(mount, stern, v(x * 1.3, y * 0.9, 4.6), Kind::Weld, Line::None); }
    for x in [-1.05f32, 1.05] {
        let e = b.rod("Drive engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(x, 0.0, 5.0), v(x, 0.0, 7.9), 0.72, 0.72);
        b.join(e, mount, v(x * 1.2, 0.9, 5.0));
        b.join(e, mount, v(x * 1.2, -0.9, 5.0));
        let n = b.bell("Engine bell", v(x, 0.0, 7.92), v(x, 0.0, 9.5), 0.42, 0.88);
        b.join(n, e, v(x * 1.6, 0.9, 8.1));
    }

    // ---- show panels: thin covers on clips, only where the customer looks ----
    for (q, on, name) in [
        ([v(-2.13, 0.9, -7.35), v(-2.13, -0.9, -7.35), v(-2.13, -0.9, -4.75), v(-2.13, 0.9, -4.75)], sk[2][5].unwrap(), -X),
        ([v(-1.2, 1.88, -10.3), v(1.2, 1.88, -10.3), v(1.2, 1.88, -7.7), v(-1.2, 1.88, -7.7)], sk[1][7].unwrap(), Y),
        ([v(-1.2, 1.88, -7.3), v(1.2, 1.88, -7.3), v(1.2, 1.88, -4.7), v(-1.2, 1.88, -4.7)], sk[2][7].unwrap(), Y)] {
        let s = Skin { style: Style::Wing, ..skin("Show panel", if name == Y { white } else { aqua }).unwrap() };
        let i = b.panel(s, q, name, 0.05, 0.0);
        let c = (q[0] + q[2]) * 0.5;
        let t = (q[1] - q[0]).norm();
        for (e, f) in [(0.0f32, 0.0f32)] {
            let clip = b.part("Panel clip", Style::Crate, Bay::Workshop, Mat::Steel, steel, vec![Prim::new(Form::Box, v(0.2, 0.05, 0.1))], c + t * f + Z * (e * 1.0) - name * 0.09, Q::axes(t, name, t.cross(name)));
            b.join(clip, on, c + t * f + Z * (e * 1.5));
            b.join_as(i, clip, c + t * (f * 1.1) + Z * (e * 1.0) + name * 0.6, Kind::Latch, Line::None);
        }
    }

    // ---- fittings outside ----
    let up = v(0.765, 0.644, 0.0);
    for (z, s, room) in [(-8.7f32, 1usize, cab), (-5.9, 2, lock), (-3.4, 3, pump)] {
        let p = v(1.72, 1.417, z);
        let i = b.rod("Air valve", Style::Valve, Bay::Workshop, Mat::Paint, c(0x2f6fb0), p, p + up * 0.36, 0.2, 0.2);
        b.role(i, Role::AirValve);
        b.parts[i].rooms = [room, NOROOM];
        b.join(i, sk[s][0].unwrap(), p + up * 0.2 + Z * 0.7);
    }
    for (n, y, z) in [(3usize, 1.0f32, -1.0f32), (0, 1.0, 1.0)] {
        let l = b.rod("Work light", Style::Gauge, Bay::Workshop, Mat::Dark, ink, v(-7.0, y * 4.2, z * 1.4), v(-7.62, y * 4.42, z * 1.4), 0.12, 0.26);
        b.join(l, hoop[2][n], v(-6.9, y * 4.8, z * 1.0));
    }
    let mast = b.rod("Radio mast", Style::Mast, Bay::Workshop, Mat::Steel, steel, v(0.9, 1.76, -4.0), v(0.9, 3.4, -4.0), 0.09, 0.05);
    b.join(mast, sk[3][7].unwrap(), v(1.5, 2.1, -4.0));
    let rad = b.bx("Radiator", Style::Radiator, Bay::Press, Mat::Dark, ink, v(0.25, 1.95, 0.9), v(1.1, 0.06, 0.8));
    let leg = b.bx("Radiator foot", Style::Pylon, Bay::Press, Mat::Steel, slate, v(0.25, 1.82, 0.9), v(0.6, 0.07, 0.25));
    b.join(leg, sk[4][7].unwrap(), v(1.4, 1.9, 0.9));
    b.join(rad, leg, v(0.25, 1.9, 1.9));

    // ---- control cab ----
    let put = |b: &mut Builder, i: usize, d: usize, x: f32| { let p = b.parts[i].pos; b.join(i, deck[d], v(p.x + x, fl + 0.3, p.z)); };
    let fd = b.bx("Flight desk", Style::Console, Bay::Workshop, Mat::Dark, white, v(0.0, fl + 0.42, -11.0), v(0.7, 0.42, 0.26));
    put(&mut b, fd, 0, 1.0);
    let s = b.bx("Pilot seat", Style::Seat, Bay::Workshop, Mat::Rubber, aqua, v(0.0, fl + 0.46, -10.05), v(0.3, 0.46, 0.32));
    put(&mut b, s, 0, 0.7);
    let wc = b.part("Wash console", Style::Console, Bay::Workshop, Mat::Dark, aqua, vec![Prim::new(Form::Box, v(0.6, 0.45, 0.26))], v(-1.02, fl + 0.45, -8.95), Q::axes(-Z, Y, X));
    b.join(wc, deck[0], v(-0.4, fl + 0.3, -8.9));
    let s = b.part("Seat", Style::Seat, Bay::Workshop, Mat::Rubber, aqua, vec![Prim::new(Form::Box, v(0.3, 0.46, 0.3))], v(-0.2, fl + 0.46, -8.95), Q::axes(-Z, Y, X));
    b.join(s, deck[0], v(0.4, fl + 0.3, -8.95));
    let k = b.crate_("Test plate case", white, v(1.0, fl + 0.36, -9.3), v(0.3, 0.36, 0.45));
    put(&mut b, k, 0, -0.7);
    // ---- wash lock ----
    let k = b.bx("Suit locker", Style::Locker, Bay::Vault, Mat::Paint, green, v(0.95, fl + 0.85, -4.86), v(0.3, 0.85, 0.38));
    b.join(k, deck[1], v(0.95, fl + 0.3, -5.6));
    let k = b.crate_("Nozzle case", coral, v(-0.95, fl + 0.32, -6.9), v(0.36, 0.32, 0.42));
    put(&mut b, k, 1, 0.8);
    let k = b.rod("Hose reel", Style::Winch, Bay::Workshop, Mat::Steel, steel, v(-1.72, 0.2, -6.3), v(-1.32, 0.2, -6.3), 0.42, 0.42);
    b.join(k, sk[2][5].unwrap(), v(-1.6, 0.9, -6.3));
    // ---- pump room: machines to starboard, a clear way to port ----
    let k = b.rod("Strainer", Style::Pump, Bay::Workshop, Mat::Paint, green, v(1.05, fl, 1.25), v(1.05, fl + 1.25, 1.25), 0.36, 0.36);
    put(&mut b, k, 3, -0.7);
    let sp = b.run("Strainer pipe", Role::Plain, &[v(0.86, -1.02, 1.56), v(0.86, -1.02, 2.33)], 0.08, green);
    b.join_as(sp, k, v(0.6, -1.0, 1.6), Kind::Collar, Line::None);
    b.join_as(sp, ap, v(0.6, -1.0, 2.3), Kind::Collar, Line::None);
    // spare nozzles hang on the port wall
    let k = b.bx("Nozzle rack", Style::Locker, Bay::Workshop, Mat::Paint, aqua, v(-1.66, 0.1, -2.85), v(0.16, 0.55, 0.7));
    b.join(k, sk[3][5].unwrap(), v(-1.8, 0.9, -3.3));
    b.join(k, sk[3][5].unwrap(), v(-1.8, -0.7, -2.4));
    for (z, tint) in [(-1.6f32, white), (-2.5, coral)] {
        let k = b.crate_("Paste crate", tint, v(1.0, fl + 0.37, z), v(0.34, 0.36, 0.38));
        put(&mut b, k, 2, -0.7);
    }
    // ---- soda, one drum in the pump room and one on the gantry where the slots face the window; and spare air for the levers ----
    for (p, on) in [(v(0.85, fl + 0.02, 3.72), deck[3]), (v(-6.6, -0.4, -4.1), gantry[0])] {
        let i = b.rod("Soda drum", Style::Soda, Bay::Vault, Mat::Paint, c(0xd9d6c8), p, p + Y * 0.8, 0.32, 0.32);
        b.role(i, Role::Soda);
        b.label(i, "SODA");
        b.join(i, on, p + if on == gantry[0] { v(-0.3, 0.4, 0.3) } else { v(-0.7, 0.1, 0.0) });
    }
    let dn = v(0.765, -0.644, 0.0);
    let p = v(1.72, -1.417, 2.7) + dn * 0.26;
    let i = b.rod("Spare air flask", Style::Tank, Bay::Workshop, Mat::Paint, c(0x2f6fb0), p, p + Z * 0.95, 0.24, 0.24);
    b.role(i, Role::Flask);
    // a small flask: enough for one blow and no more
    b.parts[i].content = 0.36;
    b.label(i, "AIR");
    b.join(i, sk[4][2].unwrap(), p + v(-0.2, -0.6, 0.48));
    let down = b.run("Air main", Role::Plain, &[v(2.24, 0.41, 3.2), v(2.24, -1.35, 3.2), v(2.12, -1.45, 3.2)], 0.06, blue);
    b.join_as(down, cock, v(2.3, 0.3, 3.4), Kind::Collar, Line::None);
    b.join_as(down, i, v(2.4, -1.4, 3.2), Kind::Collar, Line::None);

    // ---- lights ----
    let (cold, warm, sick) = (v(0.8, 0.92, 1.0) * 5.0, v(1.0, 0.78, 0.5) * 4.0, v(0.95, 0.95, 0.6) * 4.5);
    // the lining lies just outside the room's box, so the lit box is a little larger; it stops short of the outer skin
    let l = |b: &Builder, r: u8| (b.rooms[r as usize].lo - v(0.12, 0.12, 0.0), b.rooms[r as usize].hi + v(0.12, 0.12, 0.0));
    let (lo, hi) = l(&b, cab);
    b.lamp(f1, v(0.0, 1.32, -10.5), v(0.0, -1.0, 0.3), cold, lo, hi);
    let (lo, hi) = l(&b, lock);
    b.lamp(w2, v(0.0, 1.3, -7.35), v(0.0, -0.9, 0.5), warm, lo, hi);
    let (lo, hi) = l(&b, pump);
    b.lamp(f4, v(0.4, 1.32, 0.15), v(-0.9, -0.8, 0.5), sick, lo, hi);
    b.lamp(w3, v(0.3, 1.3, -4.15), v(0.5, -0.7, 0.8), sick, lo, hi);
    b.lamp(stern, v(0.3, 1.2, 4.1), v(-0.7, -0.5, -1.0), sick, lo, hi);
    for (n, z) in [(0usize, 2.2f32), (3, -2.2)] { b.lamp(hoop[1][n], v(-4.4, 2.1, z), v(-0.5, -1.0, 0.0), sick, v(-9.0, -3.7, -5.8), v(-2.0, 3.7, 5.8)); }
    // clamps for outside gear sit out on the skin, so their backs do not stand in the rooms
    for k in 0..b.joints.len() {
        let (i, j) = (b.joints[k].a, b.joints[k].b);
        let wall = |i: usize| b.parts[i].name.ends_with("plate") && b.parts[i].rooms[0] != NOROOM && b.parts[i].rooms[1] == NOROOM && b.parts[i].style == Style::Skin;
        let out = |i: usize| { let q = b.parts[i].pos; q.x.abs() > 2.0 || q.y.abs() > 1.8 };
        let far = if wall(i) && !wall(j) { j } else if wall(j) && !wall(i) { i } else { continue };
        if !out(far) || b.joints[k].line == Line::Acid || b.joints[k].kind == Kind::Weld { continue; }
        let w = if far == i { j } else { i };
        let n = b.parts[w].rot.rot(Y);
        let n = if n.dot(b.parts[w].pos.off(Z)) < 0.0 { -n } else { n };
        let by = n * if n.x < -0.9 { 0.17 } else { 0.09 };
        b.joints[k].pos += by;
        // each side keeps its own copy of the place, and that is the one that is drawn
        for e in 0..2 { let r = b.parts[b.joints[k].on[e].0].rot; b.joints[k].on[e].1 += r.inv(by); }
    }
    // the nozzles are tantalum, the dearest metal aboard, and the stubs are solid lead: worth emptying, not binning full
    let rest: f32 = b.parts.iter().filter(|p| p.role != Role::Trap).map(|p| p.value).sum();
    for p in b.parts.iter_mut().filter(|p| p.role == Role::Trap) { p.value = rest * if p.name == "Spray head" { 0.018 } else { 0.005 }; }
    b.finish(6, v(-16.5, 0.6, -1.5))
}

impl Builder {
    /// Belly plates in two halves with a slot for the keel between them. The bow piece is whole.
    fn lofted_belly(&mut self, st: &[Station], fr: &[usize], rooms: &[u8], bow: V3, tint: V3) {
        for s in 0..st.len() - 1 {
            let (a, c) = (st[s], st[s + 1]);
            let e = |t: Station, x: f32| v(x, -t.2, t.0);
            for x in if s == 0 { vec![0.0f32] } else { vec![1.0, -1.0] } {
                let (i, j) = if s == 0 { (-0.72, 0.72) } else { (0.0, x * 0.72) };
                let at = |t: Station, k: f32| if k == 0.0 { e(t, x * 0.21) } else { e(t, k * t.1) };
                let k = sheet(self, skin("Belly plate", if s == 0 { bow } else { tint }).unwrap(), [at(a, i), at(a, j), at(c, j), at(c, i)], -Y, 0.14, [fr[s], fr[s + 1]], rooms[s]);
                self.parts[k].param = [s as f32, 3.0, x, 0.0];
            }
        }
    }
    fn belly(&self, seg: usize, x: f32) -> usize { self.parts.iter().position(|p| p.name == "Belly plate" && p.param[0] == seg as f32 && p.param[2] == x).unwrap() }
    /// The part of this name closest to a point.
    fn near(&self, at: V3, name: &str) -> usize { (0..self.parts.len()).filter(|&i| self.parts[i].name == name).min_by(|&a, &b| self.parts[a].sdf(at).0.total_cmp(&self.parts[b].sdf(at).0)).unwrap() }
}
