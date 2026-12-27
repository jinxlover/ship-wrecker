//! The small craft in the boat hall of the Vigil and how they are stowed: launches that carry pilgrims down, one-person
//! tugs and stores lighters. Each is a whole little ship that comes apart like any other, or goes out in one piece.
use super::kit::*;
use super::vigil::{Ink, FLOORS};
use super::super::*;

/// What a small craft is worth beside the big boats, part for part.
const WORTH: f32 = 0.22;
fn done(b: Builder) -> Ship { let mut s = b.finish(0, ZERO); for p in &mut s.parts { p.value *= WORTH; } s }
fn blk(p: V3, h: V3) -> Prim { Prim::new(Form::Box, h).at(p, QI) }

/// A launch for twelve: an eight-sided hull 6.4 m long with windows, two benches, a dry tank and two motors.
pub fn launch(name: &'static str, tint: V3) -> Ship {
    let mut b = Builder::new(0);
    let (dark, bone, steel) = (c(0x2b2f36), c(0xb9b19c), c(0x8a9099));
    let o = chamfered(0.55, 0.45);
    let st = [Station(-3.2, 0.95, 0.8, 0.0), Station(-1.9, 1.45, 1.2, 0.0), Station(0.6, 1.45, 1.2, 0.0), Station(2.9, 1.45, 1.2, 0.0)];
    let bow = b.bulkhead("Launch end", st[0], &o, 0.0, 0.12, tint, None);
    let mut fr = vec![bow];
    for s in &st[1..3] { fr.push(b.ring(*s, &o, 0.15, dark)); }
    fr.push(b.bulkhead("Launch end", st[3], &o, 0.15, 0.12, tint, None));
    let sk = b.loft(&st, &o, &fr, &[], |s, i| match (s, i) {
        (1, 1) | (1, 5) => glazed("Launch window"),
        (0, 0) | (0, 6) => glazed("Launch window"),
        (2, 1) | (2, 5) => Some(Skin { label: name, ..skin("Launch panel", tint).unwrap() }),
        (_, 2..=4) => skin("Launch panel", dark),
        (_, 7) => skin("Launch panel", bone),
        _ => skin("Launch panel", tint),
    });
    let floor = b.bx("Launch floor", Style::Deck, Bay::Press, Mat::Steel, steel, v(0.0, -0.78, -0.2), v(0.95, 0.04, 2.0));
    for (f, z) in [(1usize, -1.9f32), (2, 0.6)] { b.join(floor, fr[f], v(0.7, -0.6, z + 0.2)); }
    for x in [-1.0f32, 1.0] {
        let q = b.bx("Launch bench", Style::Seat, Bay::Workshop, Mat::Wood, c(0x6b4128), v(x * 0.68, -0.48, 0.1), v(0.24, 0.25, 1.4));
        b.join(q, floor, v(x * 0.3, -0.7, 0.1));
    }
    let helm = b.bx("Launch helm", Style::Console, Bay::Vault, Mat::Dark, dark, v(0.0, -0.4, -1.85), v(0.45, 0.33, 0.2));
    b.join(helm, floor, v(0.0, -0.7, -1.5));
    let tank = b.bx("Launch tank", Style::Battery, Bay::Workshop, Mat::Paint, c(0x7a5c40), v(0.0, -0.62, 2.31), v(0.62, 0.42, 0.45));
    b.label(tank, "DRY");
    b.join(tank, fr[3], v(0.8, -0.6, 2.8));
    b.join(tank, sk[2][3].unwrap(), v(0.5, -0.9, 1.6));
    for x in [-1.0f32, 1.0] {
        let q = b.rod("Launch motor", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(x * 0.62, 0.0, 2.98), v(x * 0.62, 0.0, 4.0), 0.4, 0.36);
        b.join(q, fr[3], v(x * 0.62, 0.7, 3.0));
        let n = b.bell("Launch bell", v(x * 0.62, 0.0, 4.02), v(x * 0.62, 0.0, 4.6), 0.2, 0.42);
        b.join(n, q, v(x * 0.62, 0.5, 4.0));
        let s = b.bx("Launch skid", Style::Beam, Bay::Press, Mat::Paint, dark, v(x * 0.55, -1.34, -0.4), v(0.09, 0.11, 2.2));
        for r in 1..3 { b.join(s, sk[r][3].unwrap(), v(x * 0.9, -1.25, [0.0, -1.2, 1.3][r])); }
    }
    done(b)
}

/// A tug for one: a cab no bigger than a cupboard, two motors and two arms to push with.
pub fn tug(tint: V3) -> Ship {
    let mut b = Builder::new(0);
    let (dark, steel) = (c(0x2b2f36), c(0x8a9099));
    let body = b.bx("Tug body", Style::Pylon, Bay::Press, Mat::Paint, tint, v(0.0, -0.75, 0.1), v(0.75, 0.32, 1.25));
    let cab = b.bx("Tug cab", Style::Pod, Bay::Workshop, Mat::Paint, tint, v(0.0, 0.33, -0.45), v(0.62, 0.74, 0.66));
    for x in [-1.0f32, 1.0] { b.join(cab, body, v(x * 0.9, -0.4, -0.45)); }
    let lamp = b.rod("Work light", Style::Gauge, Bay::Workshop, Mat::Dark, dark, v(0.0, 1.27, -0.4), v(0.0, 1.27, -0.75), 0.18, 0.2);
    b.join(lamp, cab, v(0.0, 1.1, -0.9));
    let tank = b.rod("Tug tank", Style::Tank, Bay::Workshop, Mat::Steel, c(0xb9b19c), v(0.0, 0.0, 0.35), v(0.0, 0.0, 1.3), 0.42, 0.42);
    b.join(tank, body, v(0.4, -0.4, 1.0));
    for x in [-1.0f32, 1.0] {
        let m = b.rod("Tug motor", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(x * 1.08, -0.72, 0.1), v(x * 1.08, -0.72, 1.3), 0.32, 0.32);
        b.join(m, body, v(x * 0.8, -0.3, 0.6));
        let n = b.bell("Tug bell", v(x * 1.08, -0.72, 1.32), v(x * 1.08, -0.72, 1.8), 0.16, 0.34);
        b.join(n, m, v(x * 1.08, -0.3, 1.3));
        let a = b.beam("Push arm", Style::Truss, Bay::Press, Mat::Paint, c(0xb27a2b), v(x * 0.55, -0.8, -1.17), v(x * 0.55, -0.8, -2.3), 0.13, 0.16);
        b.join(a, body, v(x * 0.55, -0.4, -1.2));
        let p = b.bx("Push pad", Style::Fender, Bay::Workshop, Mat::Rubber, dark, v(x * 0.55, -0.7, -2.43), v(0.32, 0.4, 0.12));
        b.join(p, a, v(x * 0.55, -0.4, -2.3));
    }
    done(b)
}

/// A stores lighter: an open frame with a cab at one end, motors at the other, and what it carried still tied down.
pub fn lighter(tint: V3) -> Ship {
    let mut b = Builder::new(0);
    let (dark, steel, wood) = (c(0x2b2f36), c(0x8a9099), c(0x6b4128));
    let f = b.part("Lighter frame", Style::Beam, Bay::Press, Mat::Paint, tint, vec![blk(v(-1.2, 0.0, 0.0), v(0.12, 0.16, 3.0)), blk(v(1.2, 0.0, 0.0), v(0.12, 0.16, 3.0)), blk(v(0.0, 0.0, -2.88), v(1.07, 0.16, 0.12)), blk(v(0.0, 0.0, 0.0), v(1.07, 0.16, 0.12)), blk(v(0.0, 0.0, 2.88), v(1.07, 0.16, 0.12))], v(0.0, -1.1, 0.0), QI);
    let mut deck = vec![];
    for z in [-1.45f32, 1.45] { let d = b.bx("Lighter deck", Style::Deck, Bay::Press, Mat::Steel, steel, v(0.0, -0.9, z), v(1.3, 0.035, 1.42)); b.join(d, f, v(1.5, -0.9, z)); b.join(d, f, v(-1.5, -0.9, z)); deck.push(d); }
    let cab = b.bx("Lighter cab", Style::Pod, Bay::Workshop, Mat::Paint, tint, v(0.0, -0.1, -2.2), v(0.9, 0.76, 0.62));
    b.join(cab, deck[0], v(0.0, -0.8, -1.4));
    for (n, (x, z, h, col)) in [(-0.62f32, -0.75f32, 0.42f32, wood), (0.62, -0.75, 0.55, c(0x4a5560)), (-0.62, 0.65, 0.5, c(0x49604a)), (0.62, 0.65, 0.4, wood)].into_iter().enumerate() {
        let q = b.bx("Stores crate", Style::Crate, Bay::Vault, Mat::Wood, col, v(x, -0.862 + h, z), v(0.52, h, 0.58));
        b.join(q, deck[n / 2], v(x * 2.1, -0.8, z));
    }
    let tank = b.rod("Tug tank", Style::Tank, Bay::Workshop, Mat::Steel, c(0xb9b19c), v(-0.9, -0.44, 2.0), v(0.9, -0.44, 2.0), 0.41, 0.41);
    b.join(tank, deck[1], v(0.0, -0.8, 1.5));
    for x in [-1.0f32, 1.0] {
        let m = b.rod("Tug motor", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(x * 0.7, -1.1, 3.01), v(x * 0.7, -1.1, 4.0), 0.3, 0.3);
        b.join(m, f, v(x * 0.7, -0.7, 3.0));
        let n = b.bell("Tug bell", v(x * 0.7, -1.1, 4.02), v(x * 0.7, -1.1, 4.5), 0.16, 0.34);
        b.join(n, m, v(x * 0.7, -0.7, 4.0));
    }
    let _ = dark;
    done(b)
}

/// The tile of the hall's floor under a point.
fn tile(t: &Kit, p: V3) -> usize { *t.tiles.iter().filter(|x| x.0.0 == 5).min_by(|a, b| t.b.parts[*a.1].sdf(p).0.total_cmp(&t.b.parts[*b.1].sdf(p).0).then(a.1.cmp(b.1))).unwrap().1 }
fn near(t: &Kit, of: (usize, usize), p: V3) -> usize { (of.0..of.1).min_by(|&a, &b| t.b.parts[a].sdf(p).0.total_cmp(&t.b.parts[b].sdf(p).0)).unwrap() }

/// Everything in the hall but the five cradles. The two empty ones keep clear floor on all sides, so that they are what one sees missing.
pub fn stow(t: &mut Kit, k: &Ink) {
    let y = FLOORS[5];
    let (ochre, blue, green) = (k.ochre, k.night, k.green);
    // ---- the blind side: two rows of small craft, the upper one on racks ----
    for (n, z) in [27.9f32, 34.7, 41.4, 48.2, 55.4, 62.3].into_iter().enumerate() {
        t.enter(((z - t.z0) / SEG) as usize);
        let (x, up) = (-11.5f32, y + 4.2);
        // two posts by the wall and two arms, tied along the top
        let rack = t.b.part("Boat rack", Style::Beam, Bay::Press, Mat::Paint, ochre, vec![
            blk(v(-2.05, -2.15, -1.3), v(0.14, 2.0, 0.14)), blk(v(-2.05, -2.15, 1.3), v(0.14, 2.0, 0.14)),
            blk(v(0.0, 0.0, -1.3), v(2.2, 0.15, 0.14)), blk(v(0.0, 0.0, 1.3), v(2.2, 0.15, 0.14)),
            blk(v(-2.05, 0.0, 0.0), v(0.14, 0.15, 1.16)), blk(v(2.06, 0.0, 0.0), v(0.14, 0.12, 1.16)),
        ], v(x, up - 0.05, z), QI);
        for s in [-1.0f32, 1.0] { let p = v(x - 1.7, y + 0.1, z + s * 1.3); let f = tile(t, p); t.b.join(rack, f, p); }
        let shelf = |t: &mut Kit, s: Ship, low: f32, on: usize, hold: V3| {
            let r = t.stow(s, v(x, low, z), QI);
            for e in [-1.0f32, 1.0] { let p = v(hold.x, hold.y, z + e * hold.z); let q = near(t, r, p); t.b.join_as(q, on, p, Kind::Clamp, Line::None); }
        };
        // above: what is light. Below: what is heavy
        match n {
            0 | 3 => shelf(t, tug([k.bone, k.oxide][n / 3]), up + 0.11 + 1.07, rack, v(x + 1.0, up + 0.2, 0.9)),
            1 | 5 => shelf(t, launch(["LITTLE ROAD", "LONG THREAD"][n / 5], [green, k.oxide][n / 5]), up + 0.11 + 1.455, rack, v(x + 0.67, up + 0.16, 1.3)),
            4 => shelf(t, lighter(blue), up + 0.11 + 1.43, rack, v(x + 1.6, up + 0.3, 1.3)),
            _ => {}
        }
        let floor = tile(t, v(x, y, z));
        match n {
            0 | 4 => shelf(t, launch(["FIRST THAW", "GOOD BREAD"][n / 4], [blue, k.bone][n / 4]), y + 0.004 + 1.455, floor, v(x + 0.67, y + 0.06, 1.0)),
            2 => shelf(t, lighter(k.oxide), y + 0.004 + 1.43, floor, v(x + 1.6, y + 0.1, 1.0)),
            3 | 5 => shelf(t, tug([green, blue][n / 5]), y + 0.004 + 1.07, floor, v(x + 1.0, y + 0.1, 0.8)),
            _ => {}
        }
    }
    // ---- by the shut door forward: a launch half taken apart on a stand, its motors on the floor beside it ----
    let (x, z) = (9.4f32, 27.6f32);
    t.enter(23);
    let stand = t.b.part("Work stand", Style::Truss, Bay::Press, Mat::Steel, k.steel, vec![blk(v(0.0, 0.3, -1.2), v(1.3, 0.1, 0.12)), blk(v(0.0, 0.3, 1.2), v(1.3, 0.1, 0.12)), blk(v(-1.1, -0.1, 0.0), v(0.12, 0.29, 1.5)), blk(v(1.1, -0.1, 0.0), v(0.12, 0.29, 1.5))], v(x, y + 0.394, z), QI);
    for s in [-1.0f32, 1.0] { let p = v(x + s * 1.4, y + 0.1, z + 0.5); let f = tile(t, p); t.b.join(stand, f, p); }
    let mut s = launch("SLOW HARE", k.bone);
    // the roof, one side and all that drove her are off
    let gone: Vec<usize> = (0..s.parts.len()).filter(|&i| { let p = &s.parts[i]; matches!(p.name, "Launch motor" | "Launch bell" | "Launch tank") || matches!(p.name, "Launch panel" | "Launch window") && (p.pos.y > 0.9 || p.pos.x < -1.2) }).collect();
    let new: Vec<usize> = (0..s.parts.len()).scan(0usize, |n, i| { let at = *n; if !gone.contains(&i) { *n += 1; } Some(at) }).collect();
    s.joints.retain(|j| !gone.contains(&j.a) && !gone.contains(&j.b));
    for j in &mut s.joints { j.a = new[j.a]; j.b = new[j.b]; for o in &mut j.on { o.0 = new[o.0]; } }
    s.lamps.clear();
    let mut i = 0;
    s.parts.retain(|_| { i += 1; !gone.contains(&(i - 1)) });
    for (i, p) in s.parts.iter_mut().enumerate() { p.src = i; }
    let r = t.stow(s, v(x, y + 0.8 + 1.455, z), QI);
    for e in [-1.0f32, 1.0] { let p = v(x + 0.67, y + 0.86, z + e * 1.2); let q = near(t, r, p); t.b.join_as(q, stand, p, Kind::Clamp, Line::None); }
    let on = |t: &mut Kit, name, l: (Style, Bay, Mat, V3), x: f32, z: f32, h: V3| -> usize {
        t.enter(((z - t.z0) / SEG) as usize);
        let q = t.b.bx(name, l.0, l.1, l.2, l.3, v(x, y + h.y + 0.004, z), h);
        let p = v(x + h.x + 0.3, y + 0.1, z);
        let f = tile(t, p);
        t.b.join(q, f, p);
        q
    };
    for (n, dz) in [-0.9f32, 0.9].into_iter().enumerate() {
        let b = on(t, "Motor block", (Style::Pylon, Bay::Press, Mat::Wood, k.wood), 12.4, z + dz, v(0.5, 0.12, 0.4));
        let q = t.b.rod("Launch motor", Style::Engine, Bay::Workshop, Mat::Steel, k.steel, v(12.4, y + 0.25, z + dz), v(12.4, y + 1.25 + n as f32 * 0.02, z + dz), 0.4, 0.36);
        t.b.join(q, b, v(12.9, y + 0.3, z + dz));
    }
    // ---- what the hands left standing about ----
    let trolley = (Style::Tray, Bay::Workshop, Mat::Paint, k.oxide);
    for (x, z) in [(6.4f32, 26.2f32), (6.6, 31.6), (-7.9, 38.6), (11.6, 62.0), (-7.9, 52.0)] { on(t, "Tool trolley", trolley, x, z, v(0.35, 0.5, 0.6)); }
    for (x, z) in [(9.0f32, 63.2f32), (10.3, 63.2), (9.0, 61.8)] { on(t, "Stores crate", (Style::Crate, Bay::Vault, Mat::Wood, k.wood), x, z, v(0.52, 0.5, 0.58)); }
    // the fuel stands and their hoses, one for each pair of cradles: the ends lie where boats two and four stood
    for (z, to) in [(39.6f32, 37.0f32), (55.4, 53.0)] {
        let s = on(t, "Fuel stand", (Style::Pump, Bay::Workshop, Mat::Paint, k.oxide), -7.6, z, v(0.4, 0.75, 0.4));
        let a = v(-7.15, y + 0.9, z);
        let h = t.b.run("Fuel hose", Role::Plain, &[a, v(-6.2, y + 0.16, z - 0.3), v(-3.4, y + 0.16, z - 0.9), v(-2.2, y + 0.16, to + 0.6), v(-1.5, y + 0.16, to + 0.4)], 0.09, k.black);
        t.b.join_as(h, s, a + v(0.1, 0.3, 0.0), Kind::Collar, Line::None);
        let p = v(-3.4, y + 0.3, z - 0.9);
        let f = tile(t, p - Y * 0.25);
        t.b.join(h, f, p + X * 0.3);
    }
    // ---- the gantry: two rails under the beams, a bridge across the empty place aft, and its hook ----
    let ry = FLOORS[2] - 0.62;
    for x in [-8.6f32, 12.6] { for n in 0..7 {
        let z = t.z0 + (23 + n) as f32 * SEG + 3.0;
        t.enter(23 + n);
        let q = t.b.bx("Gantry rail", Style::Beam, Bay::Press, Mat::Paint, ochre, v(x, ry, z), v(0.14, 0.16, 2.98));
        for e in [-1.0f32, 1.0] {
            let p = v(x, ry + 0.4, z + e * 2.9);
            let Some(m) = (0..t.b.parts.len()).filter(|&i| t.b.parts[i].name == "Deck beam" && (t.b.parts[i].pos.y - ry).abs() < 1.0).min_by(|&a, &b| t.b.parts[a].sdf(p).0.total_cmp(&t.b.parts[b].sdf(p).0)) else { continue };
            t.b.join(q, m, p + X * 0.4);
        }
    } }
    let z = 51.0f32;
    t.enter(27);
    let bridge = t.b.beam("Gantry bridge", Style::Truss, Bay::Press, Mat::Paint, ochre, v(-8.8, ry - 0.5, z), v(12.8, ry - 0.5, z), 0.32, 0.32);
    for x in [-8.6f32, 12.6] { let p = v(x, ry - 0.17, z); let m = (0..t.b.parts.len()).filter(|&i| t.b.parts[i].name == "Gantry rail").min_by(|&a, &b| t.b.parts[a].sdf(p).0.total_cmp(&t.b.parts[b].sdf(p).0)).unwrap(); t.b.join(bridge, m, p + Z * 0.5); }
    let hoist = t.b.bx("Gantry hoist", Style::Winch, Bay::Workshop, Mat::Steel, k.steel, v(6.2, ry - 1.2, z), v(0.5, 0.36, 0.4));
    t.b.join(hoist, bridge, v(6.2, ry - 0.8, z + 0.6));
    let hook = t.b.part("Gantry hook", Style::Mast, Bay::Press, Mat::Steel, k.black, vec![blk(v(0.0, 1.05, 0.0), v(0.03, 1.05, 0.03)), blk(ZERO, v(0.16, 0.22, 0.1))], v(6.2, ry - 1.57 - 2.1, z), QI);
    t.b.join(hook, hoist, v(6.5, ry - 1.6, z));
    // ---- outside: a launch against each pad of the docking arms, and one on a stage on the blind side ----
    for (n, (z, name, tint)) in [(t.z0 + 23.0 * SEG + 2.6, "EARLY LAMP", k.oxide), (t.z0 + 30.0 * SEG - 2.6, "", blue)].into_iter().enumerate() {
        t.enter(if n == 0 { 23 } else { 29 });
        let pad = (0..t.b.parts.len()).filter(|&i| t.b.parts[i].name == "Docking pad").min_by(|&a, &b| (t.b.parts[a].pos.z - z).abs().total_cmp(&(t.b.parts[b].pos.z - z).abs())).unwrap();
        let (s, half, hi) = if n == 0 { (launch(name, tint), 1.45f32, 0.0f32) } else { (lighter(tint), 1.32, 1.1) };
        let r = t.stow(s, v(28.835 + half, 0.8 + hi, z), QI);
        for e in [-1.0f32, 1.0] { let p = v(28.84, 0.8 + 0.4 * e * (1 - n) as f32, z + e * 1.2); let q = near(t, r, p); t.b.join_as(q, pad, p, Kind::Clamp, Line::None); }
    }
    let z = 57.0f32;
    t.enter(28);
    let lock = (0..t.b.parts.len()).filter(|&i| t.b.parts[i].name == "Side lock" && t.b.parts[i].pos.x < 0.0).min_by(|&a, &b| (t.b.parts[a].pos.z - z).abs().total_cmp(&(t.b.parts[b].pos.z - z).abs())).unwrap();
    let at = t.b.parts[lock].pos;
    let col = t.b.part("Boarding stage", Style::Pylon, Bay::Press, Mat::Steel, k.steel, vec![blk(v(0.0, 0.0, -1.05), v(0.84, 1.5, 0.14)), blk(v(0.0, 0.0, 1.05), v(0.84, 1.5, 0.14)), blk(v(0.0, -1.43, 0.0), v(0.84, 0.07, 0.9))], v(-14.515 - 0.84, at.y, z), QI);
    for e in [-1.0f32, 1.0] { let p = v(-14.6, at.y - 0.8, z + e * 1.6); let q = t.plate(v(-14.5, at.y - 0.8, z + e * 1.2)); t.b.join(col, q, p); }
    // a whole plate of her side lies against the stage
    let r = t.stow(launch("KIND NEIGHBOUR", k.green), v(-16.2 - 1.45, at.y, z - 1.75), QI);
    for e in [-1.0f32, 1.0] { let p = v(-16.2, at.y + 0.2, z + e * 1.0); let q = near(t, r, p); t.b.join_as(q, col, p + v(-0.1, 0.0, e * 0.4), Kind::Clamp, Line::None); }
}
