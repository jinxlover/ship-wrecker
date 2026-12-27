//! Ordinary Rain, a water carrier: two great drums lying across a flat frame, a bare berth where the third one was,
//! a cab in front and one steam engine behind. The quick way to the breaker is through a drum that is live and full of air.
use super::*;

/// Half the width of a drum across its flats, half the length between its end rings, and where the inner rings stand.
const R: f32 = 3.0;
const END: f32 = 4.45;
const MID: f32 = 1.4;
/// How far each heater stands from the middle of its drum.
const HEAT: f32 = 2.1;
/// Middle of each berth along the ship.
const BERTH: [f32; 3] = [-9.1, 2.3, 8.6];
const DECK: f32 = -3.4;
/// Hatches: x of the middle, half width, sill and head.
const WAY: (f32, f32, f32, f32) = (0.0, 0.68, -1.0, 0.95);

/// Turns everything made since `p0` and `j0`, so a hull lofted along z can lie across the ship.
fn turn(b: &mut Builder, p0: usize, j0: usize, t: V3) {
    let q = Q::axes(-Z, Y, X);
    for p in &mut b.parts[p0..] { p.pos = q.rot(p.pos) + t; p.rot = q.mul(p.rot); p.slide = q.rot(p.slide); }
    for j in &mut b.joints[j0..] { j.pos = q.rot(j.pos) + t; j.rot = q.mul(j.rot); }
}
/// Makes one part out of the parts added since `from`.
fn fuse(b: &mut Builder, from: usize, name: &'static str, style: Style, tint: V3) -> usize {
    let old: Vec<Part> = b.parts.drain(from..).collect();
    let mid = old.iter().fold(ZERO, |a, p| a + p.pos) * (1.0 / old.len() as f32);
    let prims = old.iter().flat_map(|p| p.prims.iter().map(move |q| q.at(p.pos + p.rot.rot(q.pos) - mid, p.rot.mul(q.rot)))).collect();
    b.part(name, style, Bay::Press, Mat::Paint, tint, prims, mid, QI)
}
struct Drum { rings: [usize; 4], baffle: usize, belly: [usize; 3] }

/// One drum: four rings, single plates round the middle, bent plates over two flats each side, a dished end on four welds.
fn drum(b: &mut Builder, n: usize, room: u8, open: [bool; 2], tint: [V3; 4]) -> Drum {
    let (p0, j0, o, th) = (b.parts.len(), b.joints.len(), round(8), 0.14);
    let rings = [-END, -MID, MID, END].map(|z| b.ring(Station(z, R, R, 0.0), &o, 0.15, tint[1]));
    // facets: 1 looks forward, 3 down, 5 aft, 7 up
    let mid = b.loft(&[Station(-MID, R, R, 0.0), Station(MID, R, R, 0.0)], &o, &rings[1..3], &[room], |_, i| if (i == 1 && open[0]) || (i == 5 && open[1]) { None } else if n == 1 && i == 5 { Some(Skin { label: "BREAKER BEHIND", ..skin("Drum plate", tint[i % 3]).unwrap() }) } else { skin("Drum plate", tint[i % 3]) });
    let at = |i: usize, r: f32, z: f32| { let u = o[i % 8]; v(u.0 * r, u.1 * r, z) };
    let mut outer = [[0; 4]; 2];
    for (s, z0, z1, f0, f1) in [(0usize, -END, -MID, 0usize, 1usize), (1, MID, END, 2, 3)] {
        for k in 0..4 {
            let i = k * 2 + 7;
            let from = b.parts.len();
            for i in [i, i + 1] {
                let p = [at(i, R, z0), at(i + 1, R, z0), at(i + 1, R, z1), at(i, R, z1)];
                b.panel(skin("", ZERO).unwrap(), p, (p[0] + p[2]).off(Z), th, 0.018);
            }
            let q = fuse(b, from, "Bent plate", Style::Skin, tint[(k + s) % 3]);
            b.parts[q].rooms = [room, NOROOM];
            // one long weld over the crease at each end
            let c = at(i + 1, R, 0.0);
            let y = c.norm();
            for (f, z, g) in [(f0, z0, 1.0f32), (f1, z1, -1.0)] { b.seam(q, rings[f], c - y * 0.14 + Z * (z + g * 0.2), y.cross(Z), y, Z, v(0.34, 0.17, 0.13), Kind::Weld, Line::None, true); }
            outer[s][k] = q;
        }
    }
    for s in [-1.0f32, 1.0] {
        let from = b.parts.len();
        let (z0, z1, r1) = (s * (END + 0.02), s * (END + 0.78), 1.75);
        for i in 0..8 { let p = [at(i, R, z0), at(i + 1, R, z0), at(i + 1, r1, z1), at(i, r1, z1)]; b.panel(skin("", ZERO).unwrap(), p, Z * s, th, 0.004); }
        b.bulkhead("", Station(z1 - s * 0.07, r1, r1, 0.0), &o, 0.0, th, ZERO, None);
        let h = fuse(b, from, "Drum end", Style::Bulkhead, tint[0]);
        b.parts[h].label = ["1", "2"][n];
        b.parts[h].rooms = [room, NOROOM];
        for i in [1, 3, 5, 7] { let u = (at(i, 1.0, 0.0) + at(i + 1, 1.0, 0.0)) * 0.5; b.seam(h, rings[if s < 0.0 { 0 } else { 3 }], u * (R - 0.1) + Z * (s * (END + 0.06)), u.cross(Z), u, Z, v(0.42, 0.17, 0.12), Kind::Weld, Line::None, true); }
    }
    turn(b, p0, j0, v(0.0, 0.0, BERTH[n]));
    // a wall across the middle stops the water sloshing, and the heaters stand in holes in it. In drum 1 it is open at the right-hand end.
    // In drum 2 it was carried right across, so what is behind it can only be reached from the stern
    let open_end = if n == 0 { 2.7 } else { 4.3 };
    let (yt, hole) = (2.55f32, 0.52f32);
    let mut prims = vec![];
    let mut wall = |x0: f32, x1: f32, y0: f32, y1: f32| { let (x0, x1) = if n == 0 { (x0, x1) } else { (-x1, -x0) }; prims.push(Prim::new(Form::Plate([-(x1 - x0) * 0.5, (x1 - x0) * 0.5, -(x1 - x0) * 0.5, (x1 - x0) * 0.5]), v((x1 - x0) * 0.5, 0.04, (y1 - y0) * 0.5)).at(v((x0 + x1) * 0.5, (y0 + y1) * 0.5, 0.0), Q::axes(X, -Z, Y))); };
    wall(-4.3, open_end, hole, yt);
    wall(-4.3, open_end, -yt, -hole);
    if n == 0 { wall(-4.3, -HEAT - hole, -hole, hole); wall(-HEAT + hole, HEAT - hole, -hole, hole); } else { wall(-4.3, HEAT - hole, -hole, hole); }
    wall(HEAT + hole, open_end, -hole, hole);
    let baffle = b.part("Baffle", Style::Bulkhead, Bay::Press, Mat::Paint, c(0xb9bdb0), prims, v(0.0, 0.0, BERTH[n]), QI);
    for (r, x) in [(1usize, -MID), (2, MID)] { for s in [1.0f32, -1.0] { b.join(baffle, rings[r], v(x + 0.1, s * 2.5, BERTH[n] - 0.9)); } }
    Drum { rings, baffle, belly: [outer[0][2], mid[0][3].unwrap(), outer[1][2]] }
}

pub fn build(mut b: Builder) -> Ship {
    // one colour, laid on by many hands in many years
    let (green, old, pale, worn) = (c(0x8fae9d), c(0x7e9c8c), c(0x9dbaa9), c(0x6f8c7d));
    let coats = [green, pale, old, worn];
    let (ink, steel, red, blue, copper, ice) = (c(0x2a302d), c(0x8a9290), c(0xa8301f), c(0x3d7fb5), c(0x9a5f3a), c(0xbfe0ea));
    let square: Outline = vec![(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)];
    let slab = chamfered(0.8, 0.75);
    let [z1, z2, z3] = BERTH;

    // ---- rooms ----
    let (zc, zp, zq) = (z1 - R - 0.38, z1 + R + 0.58, z2 - R - 0.38);
    let cab = b.room("cab", v(-2.15, -2.4, -17.1), v(2.15, 1.3, z1 - R - 0.1), 1.0);
    let d1 = b.room("first drum", v(-4.8, -2.8, z1 - R - 0.08), v(4.8, 2.8, z1 + R + 0.08), 1.4);
    let pump = b.room("pump room", v(-2.55, -2.4, z1 + R + 0.1), v(2.55, 1.3, z2 - R - 0.1), 1.5);
    let d2 = b.room("second drum", v(-4.8, -2.8, z2 - R - 0.08), v(4.8, 2.8, z2 + R + 0.08), 1.5);
    let steam = b.room("boiler", v(-1.0, -2.0, 13.1), v(1.0, 0.0, 15.5), 1.5);
    for r in [d1, d2] { b.rooms[r as usize].chop = R * std::f32::consts::SQRT_2 + 0.15; }

    // ---- frame ----
    let long = |b: &mut Builder, name, x: f32, w: f32, z0: f32, z1: f32, t| b.bx(name, Style::Beam, Bay::Press, Mat::Paint, t, v(x, DECK - 0.35, (z0 + z1) * 0.5), v(w, 0.35, (z1 - z0) * 0.5 - 0.01));
    let keel = [long(&mut b, "Keel beam", 0.0, 0.3, -15.5, -4.4, worn), long(&mut b, "Keel beam", 0.0, 0.3, -4.4, 4.6, old), long(&mut b, "Keel beam", 0.0, 0.3, 4.6, 12.9, worn)];
    b.parts[keel[1]].anchor = true;
    for (k, z) in [(0usize, -4.4f32), (1, 4.6)] { b.join_as(keel[k], keel[k + 1], v(1.2, DECK - 0.3, z), Kind::Weld, Line::None); }
    let under = |z: f32| keel[(z > -4.4) as usize + (z > 4.6) as usize];
    let mut side = [[0; 2]; 2];
    for (k, s) in [1.0f32, -1.0].into_iter().enumerate() {
        side[k] = [long(&mut b, "Side girder", s * 3.9, 0.2, -12.4, 0.2, old), long(&mut b, "Side girder", s * 3.9, 0.2, 0.2, 12.9, worn)];
        b.join_as(side[k][0], side[k][1], v(s * 5.0, DECK - 0.3, 0.2), Kind::Weld, Line::None);
    }
    for z in [-12.1f32, -3.3, 5.7, 11.9] {
        let i = b.bx("Cross beam", Style::Beam, Bay::Press, Mat::Paint, green, v(0.0, DECK - 0.89, z), v(4.15, 0.18, 0.2));
        b.join(i, under(z), v(0.9, DECK - 0.5, z));
        for (k, s) in [1.0f32, -1.0].into_iter().enumerate() { b.join(i, side[k][(z > 0.2) as usize], v(s * 5.0, DECK - 0.7, z)); }
    }

    // ---- drums ----
    let drums = [drum(&mut b, 0, d1, [true, true], coats), drum(&mut b, 1, d2, [true, false], coats)];
    for (n, z) in BERTH.into_iter().enumerate() {
        for (k, x) in [3.9f32, 0.0, -3.9].into_iter().enumerate() {
            let i = b.bx("Drum chock", Style::Pylon, Bay::Press, Mat::Paint, worn, v(x, DECK + 0.2, z), v(if x == 0.0 { 0.45 } else { 0.28 }, 0.19, 1.05));
            let below = if x == 0.0 { under(z) } else { side[(x < 0.0) as usize][(z > 0.2) as usize] };
            b.join(i, below, v(x + 0.1, DECK + 0.1, z + 2.0));
            if n < 2 { b.join(i, drums[n].belly[[2, 1, 0][k]], v(x + 0.1, DECK + 0.3, z - 2.0)); }
        }
    }
    for n in 0..2 { let z = BERTH[n]; for (k, s) in [1.0f32, -1.0].into_iter().enumerate() {
        let (x, w, t) = (s * 3.78, 0.17, 0.035);
        let half: Vec<usize> = [-1.0f32, 1.0].into_iter().map(|f| {
            // over the top, round the side and down to the girder
            let l = R * (std::f32::consts::PI / 8.0).tan();
            let mut prims = vec![Prim::new(Form::Box, v(w, t, l * 0.5 - 0.01)).at(v(0.0, R + t, f * l * 0.5), QI)];
            for a in [45.0f32, 90.0, 135.0] { let a = a.to_radians(); let y = v(0.0, a.cos(), f * a.sin()); prims.push(Prim::new(Form::Box, v(w, t, l)).at(y * (R + t), Q::axes(X, y, X.cross(y)))); }
            prims.push(Prim::new(Form::Box, v(w, (-DECK - R) * 0.5 + 0.03, t)).at(v(0.0, (DECK - R) * 0.5, f * (l + t)), QI));
            let m = v(0.0, 0.0, f * 1.5);
            for p in &mut prims { p.pos -= m; }
            let i = b.part("Drum strap", Style::Fender, Bay::Press, Mat::Steel, worn, prims, v(x, 0.0, z) + m, QI);
            b.parts[i].slide = Z * f;
            b.join(i, side[k][(z > 0.2) as usize], v(x, DECK + 0.1, z + f * 3.0));
            i
        }).collect();
        b.seam(half[0], half[1], v(x, R + t, z), X, Y, Z, v(0.26, 0.17, 0.2), Kind::Latch, Line::None, false);
    } }

    // ---- hatch plates and necks ----
    let hatch = |b: &mut Builder, n: usize, z: f32, rooms: [u8; 2]| {
        let i = b.bulkhead("Hatch plate", Station(z, MID - 0.02, 1.215, 0.0), &square, 0.0, 0.14, old, Some(WAY));
        b.parts[i].rooms = rooms;
        for (r, s) in [(2usize, 1.0f32), (1, -1.0)] { b.seam(i, drums[n].rings[r], v(s * (MID - 0.2), 0.0, z), Y, Z * (z - BERTH[n]).signum(), X, v(0.4, 0.17, 0.13), Kind::Weld, Line::None, true); }
        i
    };
    let plates = [hatch(&mut b, 0, z1 - R + 0.07, [d1, cab]), hatch(&mut b, 0, z1 + R - 0.07, [d1, pump]), hatch(&mut b, 1, z2 - R + 0.07, [d2, pump])];
    let neck = |b: &mut Builder, z: f32, wall: usize, plate: usize| {
        let (x, y, m, t, h) = (WAY.1 + 0.1, (WAY.3 - WAY.2) * 0.5 + 0.1, (WAY.2 + WAY.3) * 0.5, 0.09, 0.145);
        let prims = vec![Prim::new(Form::Box, v(x + t, t, h)).at(v(0.0, y, 0.0), QI), Prim::new(Form::Box, v(x + t, t, h)).at(v(0.0, -y, 0.0), QI), Prim::new(Form::Box, v(t, y - t, h)).at(v(x, 0.0, 0.0), QI), Prim::new(Form::Box, v(t, y - t, h)).at(v(-x, 0.0, 0.0), QI)];
        let i = b.part("Hatch neck", Style::Pylon, Bay::Press, Mat::Paint, worn, prims, v(0.0, m, z), QI);
        for (k, s) in [(wall, 1.0f32), (plate, -1.0)] { b.join_as(i, k, v(s * 0.3, m + y + 0.9, z + if b.parts[k].pos.z > z { 0.1 } else { -0.1 }), Kind::Collar, Line::None); }
        i
    };

    // ---- cab ----
    let st = [Station(-17.3, 1.75, 1.35, -0.75), Station(-15.65, 2.3, 2.0, -0.55), Station(zc, 2.3, 2.0, -0.55)];
    let nose = b.bulkhead("Nose plate", st[0], &slab, 0.0, 0.16, old, None);
    let ring = b.ring(st[1], &slab, 0.15, worn);
    let back = b.bulkhead("Cab bulkhead", st[2], &slab, 0.15, 0.16, green, Some(WAY));
    b.parts[nose].rooms = [cab, NOROOM];
    b.parts[back].rooms = [cab, d1];
    let sk = b.loft(&st, &slab, &[nose, ring, back], &[cab, cab], |s, i| match (s, i) {
        (0, 0) | (0, 6) | (0, 7) | (0, 1) | (0, 5) => glazed("Cab window"),
        (0, _) => skin("Chin plate", old),
        (_, 1) => None,
        (_, 5) => Some(Skin { label: "FAR STATIONS WATER", ..skin("Cab side", green).unwrap() }),
        (_, 7) => skin("Cab roof", pale),
        (_, 3) => skin("Cab belly", worn),
        _ => skin("Cab lower side", green),
    });
    // the right side is a plate with the only outside door in it; the leaf is inside, so it can be shut from there
    let (p0, j0) = (b.parts.len(), b.joints.len());
    let (mz, hz) = ((st[1].0 + zc) * 0.5, (zc - st[1].0) * 0.5);
    let gate = (-0.68f32, 0.62f32, -1.55f32, 0.4f32);
    let port = b.bulkhead("Door plate", Station(2.3 - 0.07, hz - 0.018, 1.482, -0.55), &square, 0.0, 0.14, green, Some(gate));
    b.door("Cab door", port, gate, -1.0, 1.0, [cab, NOROOM], pale);
    turn(&mut b, p0, j0, v(0.0, 0.0, mz));
    b.parts[port].rooms = [cab, NOROOM];
    for (k, z) in [(ring, st[1].0 + 0.2), (back, zc - 0.2)] { b.seam(port, k, v(2.23, -0.55, z), Y, X, Z, v(0.4, 0.17, 0.13), Kind::Weld, Line::None, true); }
    b.door("Drum hatch", back, WAY, -1.0, -1.0, [cab, d1], pale);
    neck(&mut b, z1 - R - 0.15, back, plates[0]);
    let floor = b.bx("Cab floor", Style::Deck, Bay::Press, Mat::Steel, ink, v(0.0, -2.0, (st[1].0 + zc) * 0.5 - 0.3), v(1.9, 0.05, 1.7));
    b.join(floor, back, v(0.9, -1.5, zc - 0.6));
    b.join(floor, ring, v(-0.9, -1.4, -16.2));
    let desk = b.bx("Pilot console", Style::Console, Bay::Workshop, Mat::Paint, worn, v(-0.5, -1.53, -15.7), v(0.95, 0.42, 0.26));
    b.join(desk, floor, v(-0.5, -1.7, -14.9));
    let seat = b.bx("Pilot seat", Style::Seat, Bay::Workshop, Mat::Rubber, ink, v(-0.6, -1.46, -14.7), v(0.3, 0.48, 0.32));
    b.join(seat, floor, v(0.1, -1.7, -14.7));
    let kit = b.bx("Suit locker", Style::Locker, Bay::Workshop, Mat::Paint, old, v(-1.85, -0.85, -13.3), v(0.27, 0.95, 0.55));
    b.join(kit, floor, v(-1.2, -1.8, -13.3));
    let roof = sk[1][7].unwrap();
    let valve = |b: &mut Builder, r: u8, p: V3| { let i = b.bx("Air valve", Style::Valve, Bay::Workshop, Mat::Paint, blue, p, v(0.24, 0.17, 0.24)); b.role(i, Role::AirValve); b.parts[i].rooms = [r, NOROOM]; i };
    let av = valve(&mut b, cab, v(-1.85, 0.28, -13.3));
    b.join_as(av, kit, v(-1.85, 0.4, -14.2), Kind::Collar, Line::None);
    let dish = b.rod("Radio dish", Style::Dish, Bay::Workshop, Mat::Steel, steel, v(-0.9, 1.45, -13.9), v(-0.9, 2.2, -14.2), 0.16, 0.6);
    b.join(dish, roof, v(-1.8, 1.7, -13.6));

    // ---- pump room ----
    let sp = [Station(zp, 2.7, 2.0, -0.55), Station(zq, 2.7, 2.0, -0.55)];
    let fore = b.bulkhead("Bulkhead", sp[0], &slab, 0.15, 0.16, green, Some(WAY));
    let aft = b.bulkhead("Bulkhead", sp[1], &slab, 0.15, 0.16, green, Some(WAY));
    b.parts[fore].rooms = [pump, d1];
    b.parts[aft].rooms = [pump, d2];
    let pk = b.loft(&sp, &slab, &[fore, aft], &[pump], |_, i| match i {
        1 => Some(Skin { label: "WATER", ..skin("Side plate", green).unwrap() }),
        5 => Some(Skin { label: "WATER", ..skin("Side plate", old).unwrap() }),
        7 => skin("Roof plate", pale),
        3 => skin("Belly plate", worn),
        _ => skin("Bilge plate", green),
    });
    b.door("Pump room hatch", fore, WAY, 1.0, -1.0, [pump, d1], pale);
    // left open, it slides back as the shift starts: the pump room and the second drum are one big body of air behind the first hatch
    let i = b.door("Drum hatch", aft, WAY, -1.0, -1.0, [pump, d2], pale);
    b.parts[i].on = true;
    neck(&mut b, z1 + R + 0.25, fore, plates[1]);
    neck(&mut b, z2 - R - 0.15, aft, plates[2]);
    for (z, k, up) in [(-15.1f32, 0usize, sk[1][3].unwrap()), (-13.1, 0, sk[1][3].unwrap()), (-4.9, 0, pk[0][3].unwrap()), (-1.7, 1, pk[0][3].unwrap())] {
        let i = b.bx("Room stand", Style::Pylon, Bay::Press, Mat::Paint, worn, v(0.0, (DECK - 2.55) * 0.5, z), v(0.7, (-2.55 - DECK) * 0.5 - 0.005, 0.2));
        b.join(i, keel[k], v(0.2, DECK, z + 1.0));
        b.join(i, up, v(0.2, -2.55, z - 1.0));
    }
    let zm = (zp + zq) * 0.5;
    let deck = b.bx("Deck plate", Style::Deck, Bay::Press, Mat::Steel, ink, v(0.0, -2.0, zm), v(2.4, 0.05, (zq - zp) * 0.5 - 0.09));
    b.join(deck, fore, v(1.0, -1.5, zp + 0.6));
    b.join(deck, aft, v(-1.0, -1.5, zq - 0.6));
    // supply on the right, facing the way in
    let bank = |b: &mut Builder, z: f32| { let i = b.bx("Battery bank", Style::Battery, Bay::Workshop, Mat::Paint, worn, v(1.95, -1.4, z), v(0.45, 0.55, 0.66)); b.role(i, Role::Source); b.join(i, deck, v(1.0, -1.8, z)); i };
    let banks = [bank(&mut b, zm - 0.95), bank(&mut b, zm + 0.95)];
    let brk = b.bx("Breaker", Style::Breaker, Bay::Workshop, Mat::Paint, pale, v(2.38, -0.26, zm), v(0.17, 0.58, 0.46));
    b.role(brk, Role::Breaker);
    let post = b.bx("Breaker stand", Style::Pylon, Bay::Press, Mat::Paint, old, v(2.38, -1.4, zm), v(0.15, 0.54, 0.24));
    b.join(post, deck, v(1.6, -1.6, zm));
    b.join(brk, post, v(2.38, -0.9, zm - 1.0));
    for (i, s) in [(banks[0], -1.0f32), (banks[1], 1.0)] { b.join_as(i, brk, v(1.8, -0.4, zm + s * 0.4), Kind::Plug, Line::Power); }
    let cable = b.run("Power run", Role::Wire, &[v(2.38, 0.36, zm), v(2.38, 0.75, zm), v(2.38, 0.75, zp + 0.4), v(1.2, 0.75, zp + 0.4), v(1.2, 0.75, z1 + 2.25)], 0.07, ink);
    b.join_as(cable, brk, v(2.0, 0.45, zm), Kind::Plug, Line::Power);
    b.join(cable, fore, v(1.2, 1.4, zp + 0.5));
    // the drums and this room can only be vented from inside
    let stand = b.bx("Valve stand", Style::Tank, Bay::Workshop, Mat::Paint, old, v(-2.05, -1.42, zm), v(0.3, 0.5, 0.95));
    b.join(stand, deck, v(-1.2, -1.8, zm));
    for (r, z) in [(d1, zm - 0.62), (pump, zm), (d2, zm + 0.62)] { let i = valve(&mut b, r, v(-2.05, -0.75, z)); b.join_as(i, stand, v(-2.05, -0.6, z - 0.75), Kind::Collar, Line::None); }
    // pumps, and the meters on their risers
    let mut meters = vec![];
    for z in [zp + 0.62, zq - 0.62] {
        let i = b.rod("Water pump", Style::Pump, Bay::Workshop, Mat::Paint, green, v(-1.5, -1.94, z), v(-1.5, -0.95, z), 0.42, 0.42);
        b.join(i, deck, v(-0.6, -1.8, z));
        let r = b.run("Water pipe", Role::Plain, &[v(-1.5, -0.92, z), v(-1.5, 1.28, z)], 0.14, old);
        b.join_as(r, i, v(-0.9, -0.8, z), Kind::Collar, Line::None);
        b.join_as(r, pk[0][7].unwrap(), v(-0.9, 1.1, z), Kind::Collar, Line::None);
        meters.push((r, v(-1.5 + 0.34, 0.1, z)));
    }

    // ---- live heaters: two in drum 1 on the pump room's breaker, one in drum 2 on a circuit of its own ----
    let heater = |b: &mut Builder, n: usize, s: f32| {
        let z = BERTH[n];
        let k = b.rod("Heater coil", Style::Coil, Bay::Workshop, Mat::Copper, copper, v(s * HEAT, 0.0, z - 0.42), v(s * HEAT, 0.0, z + 0.42), 0.28, 0.28);
        for y in [0.4f32, -0.4] { let h = b.bx("Heater bracket", Style::Pylon, Bay::Press, Mat::Paint, worn, v(s * HEAT, y * 1.05, z), v(0.16, 0.125, 0.1)); b.join(h, drums[n].baffle, v(s * HEAT + 0.05, y * 1.7, z - 0.6)); b.join(h, k, v(s * HEAT + 0.4, y * 0.8, z + 0.3)); }
        b.role(k, Role::Coil);
        k
    };
    let coils = [heater(&mut b, 0, 1.0), heater(&mut b, 0, -1.0)];
    // the second drum was built later: its battery and breaker are on the far side of its baffle, where the arcs do not reach from the stern
    let third = heater(&mut b, 1, -1.0);
    let far_brk = b.bx("Heater breaker", Style::Breaker, Bay::Workshop, Mat::Paint, pale, v(1.2, 0.0, z2 + 0.2), v(0.46, 0.58, 0.15));
    b.role(far_brk, Role::Breaker);
    b.label(far_brk, "DRUM 2");
    b.join(far_brk, drums[1].baffle, v(1.2, 0.9, z2 + 0.4));
    let cell = b.bx("Heater battery", Style::Battery, Bay::Workshop, Mat::Paint, worn, v(2.4, -0.3, z2 + 0.48), v(0.5, 0.5, 0.42));
    b.role(cell, Role::Source);
    b.join(cell, drums[1].baffle, v(2.4, 0.5, z2 + 0.4));
    b.join_as(cell, far_brk, v(1.75, 0.3, z2 + 0.6), Kind::Plug, Line::Power);
    let w = b.run("Power run", Role::Wire, &[v(0.68, 0.35, z2 + 0.2), v(-1.2, 0.8, z2 + 0.3), v(-HEAT, 0.62, z2 + 0.9), v(-HEAT, 0.12, z2 + 0.46)], 0.07, ink);
    b.join_as(w, far_brk, v(0.6, 0.6, z2 + 0.5), Kind::Plug, Line::Power);
    b.join_as(w, third, v(-1.7, 0.1, z2 + 0.6), Kind::Plug, Line::Power);
    let zj = z1 + 2.25;
    let near = b.run("Power run", Role::Wire, &[v(1.32, 0.62, zj - 0.05), v(HEAT, 0.62, zj - 0.6), v(HEAT, 0.12, z1 + 0.46)], 0.07, ink);
    let far = b.run("Power run", Role::Wire, &[v(1.2, 0.9, zj - 0.05), v(1.2, 2.12, z1 + 1.55), v(-HEAT, 2.12, z1 + 1.55), v(-HEAT, 0.12, z1 + 0.46)], 0.07, ink);
    b.join_as(near, cable, v(1.6, 0.3, zj), Kind::Plug, Line::Power);
    b.join_as(far, cable, v(0.9, 1.0, zj - 0.1), Kind::Plug, Line::Power);
    for (w, k, s) in [(near, coils[0], 1.0f32), (far, coils[1], -1.0)] { b.join_as(w, k, v(s * 1.7, 0.1, z1 + 0.6), Kind::Plug, Line::Power); }
    b.join(far, drums[0].rings[1], v(-1.4, 1.6, z1 + 1.2));

    // hand rails along the way through, and a sight glass for the water
    for s in [1.0f32, -1.0] {
        let i = b.rod("Hand rail", Style::Pipe, Bay::Press, Mat::Paint, pale, v(s * 1.02, -1.12, z1 - 2.8), v(s * 1.02, -1.12, z1 - 0.15), 0.05, 0.05);
        b.join(i, plates[0], v(s * 0.8, -0.8, z1 - 2.6));
        b.join(i, drums[0].baffle, v(s * 0.8, -0.8, z1 - 0.3));
    }
    let glass = b.rod("Level gauge", Style::Gauge, Bay::Vault, Mat::Glass, ice, v(-3.4, -1.7, z1 + 0.16), v(-3.4, 1.7, z1 + 0.16), 0.1, 0.1);
    for y in [1.4f32, -1.4] { b.join(glass, drums[0].baffle, v(-3.0, y, z1 + 0.4)); }

    // ---- ice, frozen to the shell of drum 2 ----
    // all of it on the middle bay, either side of the baffle, so an outer third can leave with none on it
    for (k, (x, f, off, h)) in [(-0.62f32, 180.0f32, 0.68f32, v(0.6, 0.4, 0.5)), (0.55, 180.0, -0.68, v(0.68, 0.45, 0.5)), (-0.66, 135.0, -0.45, v(0.55, 0.38, 0.6)), (0.68, 135.0, -0.45, v(0.58, 0.44, 0.65)), (-0.6, 225.0, 0.45, v(0.62, 0.4, 0.6))].into_iter().enumerate() {
        let n = v(0.0, f.to_radians().cos(), f.to_radians().sin());
        let t = X.cross(n);
        let q = Q::axes(X, -n, X.cross(-n));
        let prims = vec![Prim::new(Form::Plate([-h.x, h.x * 0.8, -h.x * 0.75, h.x]), h), Prim::new(Form::Plate([-h.x * 0.6, h.x * 0.45, -h.x * 0.35, h.x * 0.6]), v(h.x * 0.6, h.y * 0.6, h.z * 0.6)).at(v(0.06, h.y * 1.1, -0.05), Q::axis(Y, 0.4 + k as f32))];
        let pos = v(x, 0.0, z2) + n * (R - 0.15 - h.y) + t * off;
        let i = b.part("Ice block", Style::Pod, Bay::Vault, Mat::Glass, ice, prims, pos, q);
        let on = (0..b.parts.len()).filter(|&j| j != i && b.parts[j].rooms[0] == d2 && b.parts[j].name == "Drum plate").min_by(|&p, &q| b.parts[p].sdf(pos + n * h.y).0.total_cmp(&b.parts[q].sdf(pos + n * h.y).0)).unwrap();
        for s in [1.0f32, -1.0] { b.join_as(i, on, pos + n * (h.y - 0.05) + X * (s * (h.x + 0.4)) + t * 0.05 - n * 0.2, Kind::Weld, Line::None); }
    }

    // ---- loading arms, folded over the drums ----
    for (k, s) in [1.0f32, -1.0].into_iter().enumerate() {
        let (x, z) = (s * 0.6, zm);
        let base = b.rod("Arm base", Style::Winch, Bay::Workshop, Mat::Paint, old, v(x, 1.46, z), v(x, 2.0, z), 0.5, 0.42);
        b.join(base, pk[0][7].unwrap(), v(x + s * 0.9, 1.6, z + 0.2));
        b.join(base, pk[0][7].unwrap(), v(x - s * 0.9, 1.6, z - 0.2));
        let m = v(x, 3.9, z);
        let lower = b.part("Loading arm", Style::Pipe, Bay::Workshop, Mat::Paint, green, vec![Prim::new(Form::Cone(0.2, 0.2), v(0.2, 0.2, 1.75)).at(v(0.0, -0.1, 0.0), Q::frame(Y, X)), Prim::new(Form::Cone(0.3, 0.3), v(0.3, 0.3, 0.42)).at(v(s * 0.12, 1.85, 0.0), Q::frame(X, Y))], m, QI);
        b.join_as(lower, base, v(x + s * 0.7, 2.1, z + 0.2), Kind::Collar, Line::None);
        let f = [1.0f32, -1.0][k];
        let (p, q) = (v(x + s * 0.8, 5.72, z + f * 0.05), v(x + s * 0.8, 3.55, z + f * 5.5));
        let upper = b.rod("Loading arm", Style::Pipe, Bay::Workshop, Mat::Paint, pale, p, q, 0.2, 0.2);
        b.join_as(upper, lower, v(x + s * 0.7, 6.4, z), Kind::Collar, Line::None);
        let d = (q - p).norm();
        let end = b.rod("Loading nozzle", Style::Gauge, Bay::Workshop, Mat::Steel, steel, q + d * 0.01, q + d * 0.55, 0.22, 0.28);
        b.join_as(end, upper, q + v(0.0, 0.8, 0.0), Kind::Collar, Line::None);
        // a rest on the drum's inner ring holds the folded end, so an outer third can leave without it
        let rest = b.beam("Arm rest", Style::Truss, Bay::Press, Mat::Paint, worn, v(x + s * 0.8, R + 0.01, z + f * 5.1), v(x + s * 0.8, 3.55, z + f * 5.1), 0.1, 0.1);
        let d = (z + f * 5.1 - z2).abs() < 3.0;
        b.join(rest, drums[d as usize].rings[if s > 0.0 { 2 } else { 1 }], v(x + s * 1.6, R + 0.1, z + f * 5.1));
        b.join(rest, upper, v(x + s * 1.6, 3.6, z + f * 5.1));
    }

    // ---- water pipes under the drums ----
    let low = -3.22;
    let mut pipes = vec![];
    for (n, zr) in [(0usize, zp + 0.9), (1, zq - 0.9)] {
        let z = if n == 0 { z1 + 0.9 } else { z2 - 0.9 };
        let i = b.run("Water pipe", Role::Plain, &[v(-2.1, -2.98, z), v(-2.1, low, z), v(-2.1, low, zr), v(-2.1, -2.5, zr)], 0.15, green);
        b.join_as(i, drums[n].belly[0], v(-2.7, -3.1, z), Kind::Collar, Line::None);
        b.join_as(i, pk[0][3].unwrap(), v(-2.6, -2.9, zr), Kind::Collar, Line::None);
        pipes.push(i);
    }
    let third = b.run("Water pipe", Role::Plain, &[v(2.1, -2.5, z3), v(2.1, low, z3), v(2.1, low, zq - 0.9), v(2.1, -2.5, zq - 0.9)], 0.15, green);
    b.join_as(third, pk[0][3].unwrap(), v(2.6, -2.9, zq - 0.9), Kind::Collar, Line::None);
    let cap = b.rod("Pipe cap", Style::Tank, Bay::Workshop, Mat::Paint, red, v(2.1, -2.42, z3), v(2.1, -2.2, z3), 0.24, 0.24);
    b.join_as(cap, third, v(1.5, -2.4, z3), Kind::Collar, Line::None);
    b.label(cap, "3");

    // ---- stern ----
    let m = v(0.0, -1.4, 12.6);
    let mount = b.part("Thrust frame", Style::Beam, Bay::Press, Mat::Paint, old, vec![
        Prim::new(Form::Box, v(4.1, 0.25, 0.25)).at(v(0.0, DECK + 0.255 + 1.4, 0.0), QI),
        Prim::new(Form::Box, v(0.24, 1.7, 0.25)).at(v(1.25, 0.0, 0.0), QI),
        Prim::new(Form::Box, v(0.24, 1.7, 0.25)).at(v(-1.25, 0.0, 0.0), QI),
        Prim::new(Form::Box, v(1.0, 0.24, 0.24)).at(v(0.0, 0.4, 0.0), QI),
        Prim::new(Form::Box, v(1.0, 0.2, 0.24)).at(v(0.0, 1.5, 0.0), QI)], m, QI);
    b.join_as(mount, keel[2], v(0.6, DECK - 0.1, 11.9), Kind::Weld, Line::None);
    for (k, s) in [1.0f32, -1.0].into_iter().enumerate() {
        b.join_as(mount, side[k][1], v(s * 4.8, DECK, 12.4), Kind::Weld, Line::None);
    }
    let boiler = b.rod("Boiler", Style::Tank, Bay::Workshop, Mat::Paint, green, v(0.0, -1.0, 12.88), v(0.0, -1.0, 15.7), 1.45, 1.45);
    b.label(boiler, "BOILER");
    // still up to pressure, long after everything forward of it is safe
    b.parts[boiler].rooms = [steam, NOROOM];
    let bv = valve(&mut b, steam, v(0.0, 0.62, 14.6));
    b.join_as(bv, boiler, v(0.8, 0.7, 14.6), Kind::Collar, Line::None);
    for s in [1.0f32, -1.0] { b.join(boiler, mount, v(s * 1.9, -0.6, 12.86)); }
    let engine = b.rod("Steam engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(0.0, -1.0, 15.72), v(0.0, -1.0, 17.2), 0.95, 0.75);
    for s in [1.0f32, -1.0] { b.join(engine, boiler, v(s * 1.4, -0.7, 15.75)); }
    let bell = b.bell("Steam bell", v(0.0, -1.0, 17.2), v(0.0, -1.0, 19.0), 0.5, 1.5);
    b.join(bell, engine, v(1.2, -0.2, 17.3));
    let feed = b.run("Boiler pipe", Role::Plain, &[v(2.1, low + 0.26, z3 - 0.8), v(2.1, -2.35, z3 - 0.8), v(2.75, -2.35, z3 - 0.8), v(2.75, -2.35, 14.0), v(1.25, -1.75, 14.0)], 0.12, green);
    b.join_as(feed, boiler, v(1.9, -1.4, 14.1), Kind::Collar, Line::None);
    b.join(feed, third, v(2.6, -2.9, z3 - 0.8));
    let gauge = |b: &mut Builder, to: usize, p: V3, h: V3| { let i = b.bx("Water meter", Style::Gauge, Bay::Vault, Mat::Paint, pale, p, v(0.2, 0.2, 0.17)); b.join_as(i, to, h, Kind::Collar, Line::None); };
    for (r, p) in meters { gauge(&mut b, r, p, p + v(0.0, 0.6, 0.3)); }
    gauge(&mut b, boiler, v(0.0, 0.64, 13.7), v(0.7, 0.9, 13.7));

    // ---- lights ----
    let (white, warm) = (v(0.85, 0.95, 0.9) * 4.5, v(1.0, 0.86, 0.62) * 4.5);
    let l = |b: &Builder, r: u8| (b.rooms[r as usize].lo, b.rooms[r as usize].hi);
    let (lo, hi) = l(&b, cab);
    b.lamp(ring, v(0.0, 1.05, -15.6), v(0.0, -1.0, 0.3), warm, lo, hi);
    let (lo, hi) = l(&b, d1);
    b.lamp(drums[0].rings[1], v(-1.4, 2.2, z1 - 1.6), v(0.3, -1.0, 0.1), white, lo, hi);
    b.lamp(drums[0].rings[2], v(1.4, 2.2, z1 + 1.6), v(-0.3, -1.0, -0.1), white, lo, hi);
    let (lo, hi) = l(&b, pump);
    b.lamp(aft, v(0.0, 1.15, zq - 0.2), v(0.0, -1.0, -0.6), warm, lo, hi);
    let (lo, hi) = l(&b, d2);
    let cold = v(0.55, 0.8, 1.0) * 2.6;
    b.lamp(drums[1].rings[2], v(1.4, 2.2, z2 - 1.6), v(-0.3, -1.0, 0.1), cold, lo, hi);
    b.lamp(drums[1].rings[1], v(-1.4, 2.2, z2 + 1.6), v(0.3, -1.0, -0.1), cold, lo, hi);
    b.finish(5, v(18.0, 6.0, -22.0))
}
