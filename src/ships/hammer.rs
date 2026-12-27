//! Patient Hammer, a block ship: an open jaw, a power hammer in a tower through the roof, and a rack of blocks under a swinging arm.
//! Bow is -z, starboard +x. The five machines are listed at the end of `build`.
use super::*;
use crate::machines::{Path, Plan};
use std::f32::consts::PI;

fn at(p: V3, h: V3) -> Prim { Prim::new(Form::Box, h).at(p, QI) }
/// Boxes given in ship space, as pieces of a part centred on `m`.
fn boxes(l: &[(V3, V3)], m: V3) -> Vec<Prim> { l.iter().map(|&(p, h)| at(p - m, h)).collect() }

pub fn build(mut b: Builder) -> Ship {
    let (umber, clay, dust, slate, ink, blue, red, steel, bone, sign) = (c(0x4b3a33), c(0x7d3f2a), c(0xa8997f), c(0x5d6468), c(0x272a2e), c(0x3f6478), c(0xa33a2a), c(0x8c949c), c(0xc4bda6), c(0xd8d2c4));
    let o = chamfered(0.62, 0.5);
    let st = [Station(-8.0, 3.0, 2.2, 0.0), Station(-4.8, 3.0, 2.2, 0.0), Station(-1.6, 3.0, 2.2, 0.0), Station(1.6, 3.0, 2.2, 0.0), Station(4.0, 3.0, 2.2, 0.0), Station(6.3, 3.0, 2.2, 0.0), Station(9.4, 3.0, 2.2, 0.0), Station(12.5, 2.6, 2.0, 0.0)];
    let hall = b.room("hammer hall", v(-2.86, -2.0, -8.0), v(2.86, 2.06, 3.93), 0.0);
    let store = b.room("block room", v(-2.86, -2.0, 4.07), v(2.86, 2.06, 12.42), 0.0);

    // ---- hull ----
    let (gateway, back) = ((0.0f32, 0.7f32, -0.9f32, 0.65f32), (-1.6f32, 0.65f32, -1.15f32, 0.85f32));
    let mut fr = vec![];
    for (i, s) in st.iter().enumerate() {
        fr.push(match i { 4 => b.bulkhead("Bulkhead", *s, &o, 0.15, 0.14, slate, Some(gateway)), 7 => b.bulkhead("Stern plate", *s, &o, 0.0, 0.16, clay, Some(back)), _ => b.ring(*s, &o, 0.15, slate) });
    }
    let sk = b.loft(&st, &o, &fr, &[], |s, i| {
        let p = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });
        match (s, i) {
            (2, 7) | (4, 1) => None,
            (1, 1) | (2, 5) => p("Side plate", umber, "HAMMER"),
            (2, 1) | (1, 5) => p("Side plate", umber, "PATIENT"),
            (5, 1) => p("Side plate", dust, "KEEP OUT"),
            (3, 7) => p("Roof plate", dust, "NO STEP"),
            (2, 2) | (2, 4) => p("Bilge plate", slate, "BOTTLE 4"),
            (_, 3) => skin("Belly plate", ink),
            (_, 2) | (_, 4) => skin("Bilge plate", slate),
            (_, 7) => skin("Roof plate", dust),
            (0, 1) | (0, 5) | (3, _) => skin("Side plate", umber),
            (_, 1) | (_, 5) => skin("Side plate", dust),
            _ => skin("Shoulder plate", if s < 4 { umber } else { dust }),
        }
    });
    let sk = |s: usize, f: usize| sk[s][f].unwrap();
    b.door("Stern door", fr[7], back, -1.0, 1.0, [NOROOM; 2], blue);
    // the upper half of the opening the blocks leave by
    let mouth = b.panel(skin("Slot plate", dust).unwrap(), [v(3.0, 0.1, 4.0), v(3.0, 1.1, 4.0), v(3.0, 1.1, 6.3), v(3.0, 0.1, 6.3)], X, 0.14, 0.018);
    b.join_as(mouth, fr[4], v(2.7, 0.6, 4.3), Kind::Weld, Line::None);
    b.join_as(mouth, fr[5], v(2.7, 0.6, 6.0), Kind::Weld, Line::None);

    // ---- keel, anvil and decks ----
    let kb = |b: &mut Builder, z0: f32, z1: f32| b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Paint, ink, v(0.0, -1.65, (z0 + z1) * 0.5), v(0.3, 0.16, (z1 - z0) * 0.5));
    let (k0, keel, k2) = (kb(&mut b, -7.8, -3.6), kb(&mut b, -3.4, 3.9), kb(&mut b, 4.1, 12.3));
    for k in [k0, keel, k2] { b.parts[k].anchor = true; }
    for (k, f, z, s) in [(k0, 0usize, -7.5f32, 1.0f32), (k0, 1, -5.1, -1.0), (keel, 2, -1.9, 1.0), (keel, 3, 1.9, -1.0), (keel, 4, 3.6, 1.0), (k2, 5, 6.6, -1.0), (k2, 6, 9.7, 1.0)] { b.join(k, fr[f], v(1.0 * s, -1.7, z)); }
    let mut deck = vec![];
    for (z0, z1, fa, fb) in [(-7.8f32, -4.98f32, 0usize, 1usize), (-4.62, -1.8, 1, 2), (1.8, 3.88, 3, 4), (4.12, 6.12, 4, 5), (6.48, 9.22, 5, 6), (9.58, 12.36, 6, 7)] {
        let d = b.bx("Deck plate", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, -1.43, (z0 + z1) * 0.5), v(2.05, 0.05, (z1 - z0) * 0.5));
        b.join(d, fr[fa], v(1.9, -1.0, z0 + 0.3));
        b.join(d, fr[fb], v(-1.9, -1.0, z1 - 0.3));
        deck.push(d);
    }
    let fl = -1.38f32;
    let anvil = b.bx("Anvil", Style::Anvil, Bay::Press, Mat::Steel, ink, v(0.0, -1.185, 0.0), v(1.12, 0.285, 1.2));
    b.join(anvil, keel, v(0.4, -1.4, -1.6));
    b.join(anvil, keel, v(-0.4, -1.4, 1.6));

    // the pit under the anvil is closed from above by this and from below by the belly
    let lid = b.bx("Pit cover", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, -1.43, 1.5), v(1.1, 0.05, 0.27));
    b.join(lid, deck[2], v(0.95, -1.1, 1.8));
    b.join(lid, deck[2], v(-0.95, -1.1, 1.8));

    // ---- the hammer tower ----
    let mut bed = vec![];
    for x in [-1.0f32, 1.0] {
        let i = b.bx("Bed beam", Style::Beam, Bay::Press, Mat::Paint, slate, v(x * 1.36, -1.6, 0.0), v(0.2, 0.18, 1.75));
        b.join(i, anvil, v(x * 1.2, -1.0, 0.0));
        b.join(i, fr[2], v(x * 1.7, -1.3, -1.4));
        b.join(i, fr[3], v(x * 1.7, -1.3, 1.4));
        bed.push(i);
    }
    let crown = b.part("Tower crown", Style::Beam, Bay::Press, Mat::Paint, clay, vec![at(v(1.0, 0.0, 0.0), v(0.58, 0.27, 1.5)), at(v(-1.0, 0.0, 0.0), v(0.58, 0.27, 1.5)), at(v(0.0, 0.0, 0.98), v(0.42, 0.27, 0.52)), at(v(0.0, 0.0, -0.98), v(0.42, 0.27, 0.52))], v(0.0, 4.78, 0.0), QI);
    let mut col = vec![];
    for x in [-1.0f32, 1.0] { for z in [-1.0f32, 1.0] {
        let i = b.beam("Tower column", Style::Truss, Bay::Press, Mat::Paint, dust, v(x * 1.35, -1.41, z * 1.3), v(x * 1.35, 4.5, z * 1.3), 0.14, 0.14);
        b.join(i, bed[(x > 0.0) as usize], v(x * 1.8, -1.2, z * 1.3));
        b.join(i, crown, v(x * 1.8, 4.4, z * 1.3));
        col.push(i);
    } }
    for y in [0.0f32, 1.0] {
        for s in [-1.0f32, 1.0] {
            if y > 0.0 {
                let i = b.beam("Tower tie", Style::Beam, Bay::Press, Mat::Paint, slate, v(-1.19, 3.1, s * 1.3), v(1.19, 3.1, s * 1.3), 0.07, 0.12);
                let k = (s > 0.0) as usize;
                b.join(i, col[k], v(-1.2, 3.1, s * 1.7)); b.join(i, col[2 + k], v(1.2, 3.1, s * 1.7));
            } else {
                let i = b.beam("Tower tie", Style::Beam, Bay::Press, Mat::Paint, slate, v(s * 1.35, 2.75, -1.14), v(s * 1.35, 2.75, 1.14), 0.07, 0.12);
                let k = (s > 0.0) as usize * 2;
                b.join(i, col[k], v(s * 1.7, 2.75, -1.15)); b.join(i, col[k + 1], v(s * 1.7, 2.75, 1.15));
                // between the columns at chest height, so nobody drifts in from the side
                let g = b.bx("Guard board", Style::Guard, Bay::Press, Mat::Paint, sign, v(s * 1.42, 0.35, 0.0), v(0.04, 0.16, 1.14));
                b.label(g, "KEEP OUT");
                b.join(g, col[k], v(s * 1.8, 0.35, -1.15)); b.join(g, col[k + 1], v(s * 1.8, 0.35, 1.15));
            }
        }
    }
    let head = b.part("Power hammer", Style::Ram, Bay::Workshop, Mat::Steel, steel, vec![
        at(v(0.0, -0.45, 0.0), v(1.0, 0.55, 1.0)), at(v(0.0, 0.45, 0.0), v(0.78, 0.35, 0.78)), Prim::new(Form::Cone(0.5, 0.42), v(0.5, 0.5, 0.1)).at(v(0.0, 0.9, 0.0), Q::frame(Y, Z)),
        at(v(1.08, -0.4, 1.04), v(0.1, 0.35, 0.1)), at(v(-1.08, -0.4, 1.04), v(0.1, 0.35, 0.1)), at(v(1.08, -0.4, -1.04), v(0.1, 0.35, 0.1)), at(v(-1.08, -0.4, -1.04), v(0.1, 0.35, 0.1))], v(0.0, 2.45, 0.0), QI);
    let rod = b.rod("Hammer rod", Style::Pipe, Bay::Workshop, Mat::Steel, steel, v(0.0, 3.46, 0.0), v(0.0, 7.2, 0.0), 0.2, 0.2);
    b.join(rod, head, v(0.6, 3.6, 0.3));
    b.join(rod, head, v(-0.6, 3.6, -0.3));
    for (k, x, z) in [(0usize, -1.0f32, -1.0f32), (1, -1.0, 1.0), (2, 1.0, -1.0), (3, 1.0, 1.0)] { b.join(head, col[k], v(x * 1.15, 2.05, z * 1.6)); }
    let cyl = {
        let (n, r, t, h) = (8, 0.52f32, 0.05f32, 1.35f32);
        let l = r * (PI / n as f32).tan();
        let mut p: Vec<Prim> = (0..n).map(|i| { let a = i as f32 * PI / 4.0; let d = v(a.cos(), 0.0, a.sin()); Prim::new(Form::Plate([-l, l, -l, l]), v(l, t, h)).at(d * (r - t), Q::axes(d.cross(Y), d, Y)) }).collect();
        p.push(Prim::new(Form::Cone(r, r * 0.7), v(r, r, 0.12)).at(v(0.0, h + 0.13, 0.0), Q::frame(Y, Z)));
        b.part("Hammer cylinder", Style::Ram, Bay::Workshop, Mat::Paint, blue, p, v(0.0, 6.42, 0.0), QI)
    };
    b.join(cyl, crown, v(1.0, 5.2, 0.0));
    b.join(cyl, crown, v(-1.0, 5.2, 0.0));

    // ---- the jaw ----
    let (z0, z1) = (-8.0f32, -12.4f32);
    let jaw = Station(z1, 4.3, 3.3, 0.0);
    let rim: Vec<V3> = o.iter().map(|&u| jaw.p(u, 0.12)).collect();
    let (mut lip, mut lips) = (vec![], vec![]);
    for i in 0..8 {
        let (p, q) = (rim[i], rim[(i + 1) % 8]);
        let d = (q - p).norm();
        lip.push(b.beam("Jaw beam", Style::Beam, Bay::Press, Mat::Paint, if i % 2 == 0 { clay } else { slate }, p + d * 0.09, q - d * 0.09, 0.12, 0.12));
    }
    for i in 0..8 { b.join(lip[i], lip[(i + 1) % 8], rim[(i + 1) % 8] * 1.15 - Z * 1.6); }
    for i in 0..8 {
        let (u, w) = (o[i], o[(i + 1) % 8]);
        let p = [st[0].p(u, 0.0), st[0].p(w, 0.0), jaw.p(w, 0.0), jaw.p(u, 0.0)];
        let mid = (p[0] + p[2]) * 0.5;
        let s = match i { 1 | 5 => Skin { label: if i == 5 { "KEEP OUT" } else { "STOP PIN BLEED" }, ..skin("Jaw cheek", clay).unwrap() }, 7 | 3 => skin("Jaw plate", slate).unwrap(), _ => skin("Jaw plate", clay).unwrap() };
        let k = b.panel(s, p, v(mid.x, mid.y, 0.0), 0.14, 0.018);
        b.parts[k].label = s.label;
        lips.push(k);
        let (a, c) = ((p[0] + p[1]) * 0.5, (p[2] + p[3]) * 0.5);
        b.join_as(k, fr[0], a * 0.8 + v(0.0, 0.0, z0 * 0.2 - 0.4), Kind::Weld, Line::None);
        b.join_as(k, lip[i], c * 0.8 + v(0.0, 0.0, z1 * 0.2 + 0.3), Kind::Weld, Line::None);
    }

    // bars on the floor of the jaw crowd the dust in towards the drawer
    for x in [-1.0f32, 1.0] {
        let i = b.beam("Dust guide", Style::Beam, Bay::Press, Mat::Steel, steel, v(x * 1.75, -2.93, -11.9), v(x * 0.95, -2.1, -8.55), 0.08, 0.09);
        for z in [-9.4f32, -11.2] { b.join(i, lips[3], v(x * (0.95 + (-8.55 - z) * 0.24 + 0.4), -2.3 - (-8.55 - z) * 0.25, z)); }
    }

    // ---- the rake ----
    let ram = |b: &mut Builder, name, p: V3, q: V3, r: f32| b.rod(name, Style::Ram, Bay::Workshop, Mat::Paint, blue, p, q, r, r);
    let mut slide = vec![];
    for x in [-1.0f32, 1.0] {
        let i = ram(&mut b, "Rake ram", v(x * 3.3, -2.5, -12.68), v(x * 3.3, 2.5, -12.68), 0.14);
        for y in [-1.0f32, 1.0] { b.join(i, lip[match (x > 0.0, y > 0.0) { (true, true) => 0, (true, false) => 2, (false, false) => 4, _ => 6 }], v(x * 3.1, y * 2.3, -13.0)); }
        slide.push(i);
    }
    let mut rake = vec![];
    for (x, h) in [(0.0f32, 1.14f32), (-2.32, 1.14), (2.32, 1.14)] {
        let mut p = vec![at(ZERO, v(h, 0.13, 0.13))];
        for k in 0..5 { let tx = -h + 0.16 + k as f32 * (2.0 * h - 0.32) / 4.0; if (x + tx).abs() < 3.05 { p.push(Prim::new(Form::Box, v(0.045, 0.07, 0.36)).at(v(tx, -0.3, 0.28), Q::axis(X, 0.75))); } }
        rake.push(b.part("Rake bar", Style::Rake, Bay::Workshop, Mat::Steel, bone, p, v(x, 2.0, -12.97), QI));
    }
    b.join(rake[0], rake[1], v(-1.16, 2.4, -13.3));
    b.join(rake[0], rake[2], v(1.16, 2.4, -13.3));
    b.join(rake[1], slide[0], v(-3.3, 2.5, -12.9));
    b.join(rake[2], slide[1], v(3.3, 2.5, -12.9));

    // ---- the feed drawer ----
    let mut rail = vec![];
    for x in [-1.0f32, 1.0] {
        let i = b.bx("Drawer rail", Style::Beam, Bay::Press, Mat::Paint, slate, v(x * 0.72, -1.165, -3.85), v(0.08, 0.205, 2.5));
        b.join(i, deck[0], v(x * 1.0, -1.2, -5.8));
        b.join(i, deck[1], v(x * 1.0, -1.2, -2.4));
        rail.push(i);
    }
    let m = v(0.0, -0.55, -5.0);
    let drawer = b.part("Feed drawer", Style::Drawer, Bay::Workshop, Mat::Paint, clay, boxes(&[(v(0.0, -0.88, -5.0), v(0.88, 0.05, 0.8)), (v(0.84, -0.5, -5.0), v(0.05, 0.33, 0.8)), (v(-0.84, -0.5, -5.0), v(0.05, 0.33, 0.8)), (v(0.0, -0.5, -5.76), v(0.79, 0.33, 0.05)), (v(0.0, -0.5, -4.24), v(0.79, 0.33, 0.05))], m), m, QI);
    let blade = b.bx("Pusher blade", Style::Drawer, Bay::Workshop, Mat::Steel, steel, v(0.0, -0.74, -2.96), v(0.8, 0.12, 1.21));
    b.join(blade, drawer, v(0.5, -0.4, -4.0));
    b.join(blade, drawer, v(-0.5, -0.4, -4.0));
    b.join(drawer, rail[0], v(-1.2, -1.0, -5.0));
    b.join(drawer, rail[1], v(1.2, -1.0, -5.0));
    let dram = ram(&mut b, "Drawer ram", v(-1.0, -1.18, -6.2), v(-1.0, -1.18, -3.6), 0.13);
    b.join(dram, rail[0], v(-1.0, -0.9, -4.4));

    // ---- roller tables, blocks and the way out ----
    let table = |b: &mut Builder, name, p: V3, h: V3, on: &[(usize, V3)]| {
        let mut l = vec![at(ZERO, h)];
        for x in [-1.0f32, 1.0] { for z in [-1.0f32, 1.0] { let q = v(x * (h.x - 0.1), 0.0, z * (h.z - 0.1)); if (p.x + q.x).abs() < 2.0 { let y = (p.y - h.y - fl) * 0.5; l.push(at(q - Y * (h.y + y), v(0.06, y - 0.01, 0.06))); } } }
        let i = b.part(name, Style::Rollers, Bay::Press, Mat::Steel, slate, l, p, QI);
        for &(k, q) in on { b.join(i, k, q); }
        i
    };
    let t1 = table(&mut b, "Roller table", v(0.0, -1.0, 2.52), v(0.75, 0.07, 1.22), &[(deck[2], v(1.0, -1.2, 3.7)), (deck[2], v(-1.0, -1.2, 3.7)), (anvil, v(0.5, -0.7, 1.2))]);
    let t2 = table(&mut b, "Roller table", v(0.0, -1.0, 5.2), v(0.75, 0.07, 0.86), &[(deck[3], v(-1.0, -1.2, 4.3)), (deck[3], v(-1.0, -1.2, 6.1))]);
    let chute = table(&mut b, "Block chute", v(2.65, -1.0, 5.2), v(1.87, 0.07, 0.55), &[(t2, v(0.8, -1.3, 4.9)), (sk(4, 2), v(2.8, -1.4, 5.2))]);
    let block = |b: &mut Builder, p: V3, turned: bool, on: usize, hint: V3| {
        let i = b.bx("Shield block", Style::Block, Bay::Vault, Mat::Paint, dust, p, if turned { v(0.4, 0.17, 0.52) } else { v(0.56, 0.17, 0.4) });
        b.join(i, on, p + hint);
        i
    };
    for z in [1.78f32, 2.9] { block(&mut b, v(0.0, -0.75, z), false, t1, v(0.9, -0.1, 0.0)); }
    block(&mut b, v(0.0, -0.75, 5.2), false, t2, v(-0.9, -0.1, 0.0));
    for x in [1.5f32, 4.1] { block(&mut b, v(x, -0.75, 5.2), true, chute, v(0.0, 0.0, if x > 3.0 { -0.9 } else { 0.9 })); }

    // ---- the gate ----
    let gate = b.bx("Block gate", Style::Gate, Bay::Workshop, Mat::Paint, red, v(0.0, -0.125, 4.145), v(0.78, 0.83, 0.055));
    b.label(gate, "SHUTS FAST");
    let track = b.bx("Gate track", Style::Beam, Bay::Press, Mat::Steel, steel, v(-0.8, 0.79, 4.16), v(1.62, 0.07, 0.08));
    for x in [-1.5f32, 0.5] { b.join(track, fr[4], v(x, 1.1, 4.2)); }
    b.join(gate, track, v(-0.45, 0.7, 4.6));
    b.join(gate, track, v(0.45, 0.7, 4.6));
    let gram = ram(&mut b, "Gate ram", v(0.95, 0.82, 4.22), v(2.2, 0.82, 4.22), 0.12);
    b.join(gram, fr[4], v(1.5, 1.2, 4.2));
    b.join(gram, track, v(0.9, 1.1, 4.3));

    // ---- the stacker arm and the rack it fills ----
    let foot = b.bx("Mast foot", Style::Pylon, Bay::Press, Mat::Paint, slate, v(3.7, -0.72, 8.6), v(0.68, 0.13, 0.32));
    b.join(foot, sk(5, 1), v(3.2, -0.3, 8.3));
    b.join(foot, sk(5, 1), v(3.2, -1.0, 8.9));
    let mast = ram(&mut b, "Arm mast", v(4.1, -0.58, 8.6), v(4.1, 0.03, 8.6), 0.2);
    b.join(mast, foot, v(4.1, -0.4, 9.0));
    let m = v(4.1, 0.3, 8.6);
    let arm = b.part("Stacker arm", Style::Arm, Bay::Workshop, Mat::Paint, clay, vec![
        Prim::new(Form::Cone(0.3, 0.3), v(0.3, 0.3, 0.24)).at(ZERO, Q::frame(Y, Z)), at(v(0.0, 0.02, -1.76), v(0.13, 0.16, 1.5)), at(v(0.0, 0.0, 0.52), v(0.16, 0.2, 0.26)),
        // a lifting frame with a foot over each corner socket of the block
        at(v(0.0, -0.06, -3.4), v(0.4, 0.08, 0.52)), at(v(0.32, -0.5, -2.96), v(0.07, 0.36, 0.07)), at(v(-0.32, -0.5, -2.96), v(0.07, 0.36, 0.07)), at(v(0.32, -0.5, -3.84), v(0.07, 0.36, 0.07)), at(v(-0.32, -0.5, -3.84), v(0.07, 0.36, 0.07))], m, QI);
    b.join(arm, mast, v(4.5, 0.05, 8.9));
    b.join(arm, mast, v(3.7, 0.05, 8.3));
    let mut runner = vec![];
    for x in [7.25f32, 8.15] { runner.push(b.bx("Rack rail", Style::Beam, Bay::Press, Mat::Paint, clay, v(x, -1.0, 10.45), v(0.09, 0.1, 2.3))); }
    for z in [8.35f32, 10.4, 12.5] { let i = b.bx("Rack tie", Style::Beam, Bay::Press, Mat::Paint, slate, v(7.7, -1.0, z), v(0.35, 0.07, 0.07)); for (k, x) in [(0usize, 7.3f32), (1, 8.1)] { b.join(i, runner[k], v(x, -1.4, z - 0.3)); } }
    for (z, hx) in [(9.9f32, 2.94f32), (12.0, 2.67)] {
        let i = b.beam("Outrigger", Style::Truss, Bay::Press, Mat::Paint, dust, v(hx + 0.03, -0.9, z), v(7.15, -1.0, z), 0.15, 0.15);
        b.join(i, sk(6, 1), v(hx + 0.3, -0.4, z - 0.3));
        b.join(i, runner[0], v(6.9, -0.7, z));
        let s = b.beam("Rack strut", Style::Truss, Bay::Press, Mat::Paint, slate, v(hx - 0.42, -1.75, z), v(7.1, -1.22, z), 0.09, 0.09);
        b.join(s, sk(6, 2), v(hx - 0.2, -2.0, z + 0.3));
        b.join(s, runner[0], v(7.0, -1.5, z));
    }
    let sign_ = b.bx("Guard board", Style::Guard, Bay::Press, Mat::Paint, sign, v(7.7, -0.98, 8.1), v(0.62, 0.17, 0.04));
    b.label(sign_, "KEEP OUT");
    for (k, x) in [(0usize, 7.25f32), (1, 8.15)] { b.join(sign_, runner[k], v(x, -1.4, 8.2)); }
    let mut row = vec![];
    for z in [9.75f32, 10.65, 11.55, 12.3] { if z < 12.0 { row.push(block(&mut b, v(7.7, -0.72, z), false, runner[1], v(0.9, -0.1, 0.0))); } }
    for (k, z) in [(1usize, 10.65f32), (2, 11.55)] { let on = row[k]; block(&mut b, v(7.7, -0.37, z), false, on, v(-0.9, -0.17, 0.0)); }
    let trim = b.rod("Trim thruster", Style::Pod, Bay::Workshop, Mat::Dark, ink, v(8.6, -1.0, 10.7), v(8.6, -1.0, 12.1), 0.3, 0.3);
    b.join(trim, runner[1], v(8.4, -0.6, 11.4));

    // ---- the crew cab and its lock, on the roof to port ----
    let (n0, j0) = (b.parts.len(), b.joints.len());
    let co: Outline = vec![(0.7, 1.0), (1.0, 0.3), (1.0, -1.0), (-1.0, -1.0), (-1.0, 0.3), (-0.7, 1.0)];
    let cs = [Station(4.3, 1.35, 0.9, 3.32), Station(5.6, 1.5, 1.0, 3.42), Station(7.4, 1.5, 1.0, 3.42), Station(9.0, 1.5, 1.0, 3.42)];
    let cab = b.room("crew cab", v(-2.4, 2.45, 4.36), v(0.4, 4.4, 7.33), 1.0);
    let lock = b.room("cab lock", v(-2.4, 2.45, 7.47), v(0.4, 4.4, 8.9), 0.0);
    let way = (-0.55f32, 0.56f32, 2.66f32, 4.0f32);
    let front = b.bulkhead("Cab front", cs[0], &co, 0.0, 0.14, bone, Some((0.0, 0.95, 2.95, 3.85)));
    let cf = b.ring(cs[1], &co, 0.14, slate);
    let cw = b.bulkhead("Cab wall", cs[2], &co, 0.14, 0.12, bone, Some(way));
    let ce = b.bulkhead("Cab wall", cs[3], &co, 0.0, 0.14, bone, Some(way));
    b.parts[front].rooms = [cab, NOROOM];
    b.parts[cw].rooms = [cab, lock];
    b.parts[ce].rooms = [lock, NOROOM];
    let cr = b.loft(&cs, &co, &[front, cf, cw, ce], &[cab, cab, lock], |s, i| match (s, i) {
        (0, 1) | (0, 3) => glazed("Cab window"),
        (1, 1) | (2, 3) => Some(Skin { label: "14", ..skin("Cab side", bone).unwrap() }),
        (_, 2) => skin("Cab belly", slate),
        (_, 5) => skin("Cab roof", blue),
        (_, 1) | (_, 3) => skin("Cab side", bone),
        _ => skin("Cab shoulder", bone),
    });
    let pane = b.panel(glazed("Cab window").unwrap(), [v(-1.08, 2.84, 4.2), v(1.08, 2.84, 4.2), v(1.08, 3.96, 4.2), v(-1.08, 3.96, 4.2)], -Z, 0.06, 0.0);
    b.parts[pane].rooms = [cab, NOROOM];
    for (x, y) in [(-0.7f32, 4.1f32), (0.7, 2.7)] { b.join_as(pane, front, v(x, y, 4.0), Kind::Weld, Line::None); }
    b.door("Cab door", cw, way, 1.0, 1.0, [cab, lock], blue);
    b.door("Lock door", ce, way, 1.0, 1.0, [lock, NOROOM], blue);
    let cfl = b.bx("Cab floor", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, 2.63, 6.55), v(1.2, 0.03, 0.72));
    b.join(cfl, cw, v(0.9, 2.9, 7.2));
    b.join(cfl, cf, v(-0.9, 2.9, 5.8));
    let desk = b.bx("Hammer console", Style::Console, Bay::Workshop, Mat::Dark, ink, v(0.0, 2.86, 4.68), v(0.85, 0.24, 0.24));
    b.join(desk, front, v(0.5, 3.3, 4.5));
    let seat = b.bx("Seat", Style::Seat, Bay::Workshop, Mat::Rubber, clay, v(0.7, 3.12, 6.2), v(0.3, 0.45, 0.32));
    b.join(seat, cfl, v(0.2, 2.8, 6.2));
    let bunk = b.bx("Crew bunk", Style::Bunk, Bay::Workshop, Mat::Dark, blue, v(0.85, 2.98, 7.0), v(0.44, 0.31, 0.3));
    b.join(bunk, cfl, v(0.3, 2.8, 6.95));
    let lk = b.bx("Suit locker", Style::Locker, Bay::Vault, Mat::Paint, clay, v(1.03, 3.28, 8.45), v(0.28, 0.6, 0.3));
    b.join(lk, ce, v(0.6, 3.2, 8.8));
    let lfl = b.bx("Cab floor", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, 2.63, 8.18), v(1.2, 0.03, 0.62));
    b.join(lfl, cw, v(-0.9, 2.9, 7.6));
    b.join(lfl, ce, v(-0.9, 2.9, 8.8));
    let side = cr[1][3].unwrap();
    let av = b.rod("Air valve", Style::Valve, Bay::Workshop, Mat::Paint, c(0x2f6fb0), v(-1.52, 3.35, 6.9), v(-1.86, 3.35, 6.9), 0.2, 0.2);
    b.role(av, Role::AirValve);
    b.parts[av].rooms = [cab, NOROOM];
    b.join(av, side, v(-1.7, 3.0, 6.6));
    let ab = b.rod("Air bottle", Style::Tank, Bay::Workshop, Mat::Steel, bone, v(-1.72, 2.8, 7.7), v(-1.72, 2.8, 8.8), 0.2, 0.2);
    b.join(ab, cr[2][3].unwrap(), v(-1.7, 3.2, 8.2));
    let ant = b.rod("Radio mast", Style::Mast, Bay::Workshop, Mat::Steel, steel, v(0.5, 4.43, 8.2), v(0.5, 6.0, 8.2), 0.09, 0.05);
    b.join(ant, cr[2][5].unwrap(), v(0.8, 4.6, 8.2));
    // built on the middle line, then carried over to port
    for p in &mut b.parts[n0..] { p.pos.x -= 1.0; }
    for j in &mut b.joints[j0..] { j.pos.x -= 1.0; }
    for (z, s) in [(5.0f32, 4usize), (8.2, 5)] {
        let i = b.bx("Cab mount", Style::Pylon, Bay::Press, Mat::Paint, slate, v(-1.0, 2.31, z), v(0.75, 0.1, 0.28));
        b.join(i, cr[if z < 6.0 { 0 } else { 2 }][2].unwrap(), v(-2.0, 2.35, z + if z < 6.0 { -0.3 } else { 0.3 }));
        b.join(i, sk(s, 7), v(0.0, 2.25, z - 0.5));
    }

    // ---- fuel: two tanks to port, against the weight of the rack ----
    let mut valves = vec![];
    for (z0, z1, s, hx) in [(4.7f32, 7.5f32, 4usize, 3.0f32), (8.2, 11.0, 6, 2.95)] {
        let zm = (z0 + z1) * 0.5;
        let sd = b.bx("Tank saddle", Style::Pylon, Bay::Press, Mat::Paint, slate, v(-hx - 0.17, -0.3, zm), v(0.16, 0.45, 0.8));
        let near = if s == 4 { [sk(4, 5), sk(4, 5)] } else { [sk(6, 5), sk(6, 5)] };
        b.join(sd, near[0], v(-hx - 0.2, 0.5, zm + if s == 4 { -0.4 } else { 0.4 }));
        b.join(sd, near[1], v(-hx - 0.2, -1.0, zm + if s == 4 { -0.6 } else { 0.6 }));
        let t = b.rod("Fuel tank", Style::Tank, Bay::Workshop, Mat::Steel, bone, v(-4.15, -0.3, z0), v(-4.15, -0.3, z1), 0.85, 0.85);
        b.role(t, Role::Tank);
        b.label(t, "FUEL");
        b.join(t, sd, v(-3.6, 0.7, zm + 0.5));
        b.join(t, sd, v(-3.6, 0.7, zm - 0.5));
        let vl = b.rod("Fuel valve", Style::Valve, Bay::Workshop, Mat::Paint, red, v(-4.15, -0.3, z1 + 0.02), v(-4.15, -0.3, z1 + 0.38), 0.22, 0.22);
        b.role(vl, Role::FuelValve);
        b.join_as(vl, t, v(-4.7, 0.3, z1 + 0.2), Kind::Collar, Line::Fuel);
        valves.push(vl);
    }
    let fuel = |b: &mut Builder, p: &[V3]| b.run("Fuel line", Role::FuelLine, p, 0.09, red);
    let trunk = fuel(&mut b, &[v(-4.15, -0.62, 7.72), v(-4.15, -1.32, 7.72), v(-4.15, -1.32, 11.3)]);
    b.join_as(trunk, valves[0], v(-4.6, -0.6, 7.8), Kind::Collar, Line::Fuel);
    let drop = fuel(&mut b, &[v(-4.15, -0.62, 11.2), v(-4.15, -1.1, 11.2)]);
    b.join_as(drop, valves[1], v(-4.6, -0.6, 11.3), Kind::Collar, Line::Fuel);
    b.join_as(drop, trunk, v(-4.6, -1.2, 11.2), Kind::Collar, Line::Fuel);
    let main = fuel(&mut b, &[v(-4.1, -1.4, 11.5), v(-3.0, -1.75, 13.1), v(-0.35, -1.75, 13.3)]);
    b.join_as(main, trunk, v(-4.4, -1.6, 11.4), Kind::Collar, Line::Fuel);
    let port = b.bx("Purge port", Style::Pump, Bay::Workshop, Mat::Paint, blue, v(-4.15, -1.66, 9.6), v(0.26, 0.22, 0.32));
    b.role(port, Role::Purge);
    b.label(port, "PURGE");
    b.join_as(port, trunk, v(-4.6, -1.4, 9.6), Kind::Collar, Line::Fuel);

    // ---- two swivelling engines, one above the other, set towards the weight ----
    for y in [-1.0f32, 1.0] {
        let r = b.rod("Swivel collar", Style::Pylon, Bay::Press, Mat::Steel, slate, v(0.75, y, 12.6), v(0.75, y, 12.95), 0.85, 0.7);
        b.join(r, fr[7], v(1.7, y * 1.2, 12.7));
        b.join(r, fr[7], v(-0.2, y * 1.2, 12.7));
        let e = b.rod("Creep engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(0.75, y, 12.97), v(0.75, y, 15.4), 0.72, 0.72);
        b.join(e, r, v(1.6, y, 13.0));
        let n = b.bell("Engine bell", v(0.75, y, 15.42), v(0.75, y, 17.1), 0.4, 0.92);
        b.join(n, e, v(1.7, y, 15.6));
        let l = if y < 0.0 { fuel(&mut b, &[v(-0.18, -1.68, 13.35), v(0.05, -1.4, 13.5)]) } else { fuel(&mut b, &[v(-0.35, -1.55, 13.35), v(-0.35, 0.75, 13.35), v(-0.05, 0.95, 13.5)]) };
        b.join_as(l, main, v(-0.4, -1.9 + y * 0.2, 13.9), Kind::Collar, Line::Fuel);
        b.join_as(l, e, v(-0.2, y * 1.2, 13.9), Kind::Collar, Line::Fuel);
    }

    // ---- power ----
    let bank = |b: &mut Builder, z: f32| { let i = b.bx("Battery bank", Style::Battery, Bay::Workshop, Mat::Dark, slate, v(1.45, fl + 0.56, z), v(0.45, 0.55, 0.5)); b.role(i, Role::Source); i };
    let (b0, b1) = (bank(&mut b, 10.1), bank(&mut b, 11.82));
    let brk = b.bx("Breaker", Style::Breaker, Bay::Workshop, Mat::Paint, bone, v(1.1, fl + 0.62, 10.96), v(0.2, 0.61, 0.34));
    b.role(brk, Role::Breaker);
    b.join(brk, deck[5], v(1.5, fl + 0.1, 10.96));
    for (i, z) in [(b0, 10.1f32), (b1, 11.82)] { b.join(i, deck[5], v(0.6, fl + 0.3, z)); b.join_as(i, brk, v(1.4, fl + 1.6, if z < 11.0 { 10.6 } else { 11.3 }), Kind::Plug, Line::Power); }
    let wt = c(0x1c1d20);
    let pump = b.bx("Pressure pump", Style::Pump, Bay::Workshop, Mat::Paint, blue, v(-1.5, fl + 0.5, 9.95), v(0.46, 0.49, 0.34));
    b.role(pump, Role::Pump);
    b.join(pump, deck[5], v(-0.8, fl + 0.3, 9.95));
    let wire = |b: &mut Builder, p: &[V3]| b.run("Power run", Role::Wire, p, 0.07, wt);
    let w0 = wire(&mut b, &[v(1.0, fl + 1.3, 10.8), v(0.7, 1.4, 10.7), v(-1.1, 1.4, 10.2), v(-1.1, fl + 1.07, 10.2)]);
    b.join_as(w0, brk, v(0.9, fl + 1.5, 10.8), Kind::Plug, Line::Power);
    b.join_as(w0, pump, v(-0.9, fl + 1.2, 10.4), Kind::Plug, Line::Power);
    let w1 = wire(&mut b, &[v(1.22, fl + 1.3, 11.1), v(1.9, 1.3, 10.4), v(2.05, 1.42, 4.14)]);
    b.join_as(w1, brk, v(1.4, fl + 1.5, 11.2), Kind::Plug, Line::Power);
    let w2 = wire(&mut b, &[v(2.05, 1.42, 3.86), v(2.05, 1.42, -4.4)]);
    b.join_as(w2, w1, v(1.7, 1.1, 3.9), Kind::Plug, Line::Power);
    let motor = b.bx("Sieve motor", Style::Pump, Bay::Workshop, Mat::Paint, blue, v(1.72, 0.92, -6.9), v(0.22, 0.24, 0.3));
    let w3 = wire(&mut b, &[v(2.05, 1.42, -4.56), v(2.0, 1.3, -6.2), v(1.85, 1.1, -6.55)]);
    b.join_as(w3, w2, v(1.7, 1.1, -4.5), Kind::Plug, Line::Power);
    b.join_as(w3, motor, v(1.5, 1.3, -6.5), Kind::Plug, Line::Power);
    for (w, s, z) in [(w1, 4usize, 5.2f32), (w2, 3, 2.8), (w2, 1, -3.2)] { b.join(w, sk(s, 0), v(1.6, 1.1, z)); }

    // ---- sieve and bins ----
    let drum = b.rod("Sieve drum", Style::Drum, Bay::Workshop, Mat::Steel, dust, v(-1.25, 1.22, -6.9), v(1.25, 0.92, -6.9), 0.5, 0.5);
    for x in [-1.0f32, 1.0] {
        let h = b.bx("Sieve hanger", Style::Pylon, Bay::Press, Mat::Paint, slate, v(x * 1.38, 1.62, -6.9), v(0.08, 0.42, 0.24));
        b.join(h, sk(0, 7), v(x * 1.0, 1.9, -6.5));
        b.join(h, drum, v(x * 1.3, 1.0, -6.3));
        if x > 0.0 { b.join(motor, h, v(1.8, 1.4, -7.2)); }
        for z in [-7.3f32, -6.1] {
            let i = b.rod("Dust bin", Style::Bin, Bay::Workshop, Mat::Paint, clay, v(x * 1.55, fl + 0.01, z), v(x * 1.55, fl + 0.95, z), 0.28, 0.46);
            b.join(i, deck[0], v(x * 1.0, fl + 0.2, z));
        }
    }

    // what passes the screen slides down this into the drawer
    let (sq, sm) = (Q::axis(X, 0.49), v(0.0, 0.17, -6.08));
    let mut p = vec![Prim::new(Form::Box, v(0.72, 0.025, 0.52)).at(ZERO, sq)];
    for x in [-1.0f32, 1.0] {
        p.push(Prim::new(Form::Box, v(0.025, 0.12, 0.52)).at(v(x * 0.745, 0.0, 0.0) + sq.rot(v(0.0, 0.095, 0.0)), sq));
        p.push(at(v(x * 0.5, -0.67, -0.3), v(0.05, 0.86, 0.05)));
    }
    let slip = b.part("Dust chute", Style::Beam, Bay::Press, Mat::Steel, steel, p, sm, QI);
    for x in [-1.0f32, 1.0] { b.join(slip, deck[0], v(x * 0.5, fl + 0.2, -6.7)); }

    // ---- pressure ----
    let gas = |b: &mut Builder, p: &[V3], tint: V3| { let i = b.run("Pressure line", Role::Plain, p, 0.07, tint); b.parts[i].role = Role::Plain; i };
    let mut bottle = vec![];
    for (k, (z, name, tag)) in [(5.1f32, "Bottle 1", "1"), (7.05, "Bottle 2", "2"), (8.15, "Bottle 3", "3")].into_iter().enumerate() {
        let i = b.rod(name, Style::Bottle, Bay::Workshop, Mat::Paint, blue, v(-2.28, fl + 0.01, z), v(-2.28, 0.6, z), 0.31, 0.31);
        b.role(i, Role::Bottle);
        b.parts[i].param = [1.0, 0.0, 0.0, k as f32 + 1.0];
        b.label(i, tag);
        b.join(i, deck[if z < 6.0 { 3 } else { 4 }], v(-1.7, fl + 0.2, z + 0.3));
        let (xp, y) = (-1.8 + 0.28 * k as f32, 1.18 - 0.17 * k as f32);
        let l = gas(&mut b, &[v(xp, fl + 1.1, 9.95), v(xp, y, 9.95), v(-2.2, y, z + 0.3), v(-2.28, 0.72, z)], blue);
        b.parts[l].param[3] = k as f32 + 1.0;
        b.join_as(l, pump, v(xp, fl + 1.2, 10.4), Kind::Collar, Line::Gas);
        b.join_as(l, i, v(-1.8, 0.7, z), Kind::Collar, Line::Gas);
        bottle.push(i);
    }
    let first = b.parts.len();
    let link = |b: &mut Builder, x: usize, y: usize, hint: V3| { b.join_as(x, y, hint, Kind::Collar, Line::Gas); };
    // bottle 1: through the bulkhead, along the port wall and out to the jaw
    let r0 = gas(&mut b, &[v(-2.45, 0.3, 4.76), v(-2.5, 0.3, 4.12)], steel);
    let r1 = gas(&mut b, &[v(-2.5, 0.3, 3.88), v(-2.5, 0.3, -1.9)], steel);
    let r2 = gas(&mut b, &[v(-2.5, 0.3, -2.06), v(-2.5, 0.3, -7.95)], steel);
    let r3 = gas(&mut b, &[v(-2.5, 0.3, -8.1), v(-2.84, 0.3, -8.6), v(-3.72, 0.3, -11.6), v(-3.3, 0.3, -12.5)], steel);
    link(&mut b, r0, bottle[0], v(-2.2, 0.6, 4.6)); link(&mut b, r1, r0, v(-2.2, 0.3, 3.9)); link(&mut b, r2, r1, v(-2.2, 0.4, -1.98)); link(&mut b, r3, r2, v(-2.1, 0.4, -8.0)); link(&mut b, r3, slide[0], v(-3.0, 0.3, -12.3));
    b.join(r1, sk(3, 5), v(-2.5, 0.8, 2.2));
    b.join(r2, sk(0, 5), v(-2.5, 0.8, -6.2));
    for z in [-9.4f32, -10.9] { b.join(r3, lips[5], v(-3.0 - (-8.6 - z) * 0.29, 0.6, z)); }
    // bottle 2: under the gate and along the floor to the drawer
    let h0 = gas(&mut b, &[v(-1.96, -1.18, 7.05), v(-1.8, -1.18, 6.7), v(-1.8, -1.18, 4.12)], steel);
    let h1 = gas(&mut b, &[v(-1.8, -1.18, 3.88), v(-1.8, -1.18, -0.14)], steel);
    let h3 = gas(&mut b, &[v(-1.8, -1.18, -0.3), v(-1.8, -1.18, -1.6), v(-1.0, -1.18, -3.45)], steel);
    link(&mut b, h0, bottle[1], v(-1.7, -0.9, 7.2)); link(&mut b, h1, h0, v(-1.5, -1.0, 4.3)); link(&mut b, h3, h1, v(-2.1, -1.0, -0.22)); link(&mut b, h3, dram, v(-1.2, -0.9, -3.5));
    // bottle 4: in the pit under the anvil, filled through a check valve, straight up the tower to the cylinder
    let bp = b.rod("Bottle 4", Style::Bottle, Bay::Workshop, Mat::Paint, blue, v(-0.73, -1.77, -0.75), v(-0.73, -1.77, 1.15), 0.24, 0.24);
    b.role(bp, Role::Bottle);
    b.parts[bp].param = [1.0, 0.0, 0.0, 4.0];
    b.label(bp, "4");
    b.join(bp, keel, v(-0.42, -1.6, 1.4));
    bottle.push(bp);
    let cv = b.bx("Check valve", Style::Pump, Bay::Workshop, Mat::Paint, blue, v(-1.86, -1.5, -0.75), v(0.13, 0.13, 0.17));
    b.role(cv, Role::Pump);
    let h2 = gas(&mut b, &[v(-0.73, -1.86, -0.86), v(-0.9, -1.93, -1.05), v(-1.72, -1.93, -1.05), v(-1.72, 5.75, -1.05), v(-0.55, 5.75, -0.25)], steel);
    link(&mut b, cv, h3, v(-2.0, -1.2, -0.75)); link(&mut b, h2, cv, v(-1.8, -1.5, -1.2)); link(&mut b, h2, bp, v(-0.7, -2.0, -0.8)); link(&mut b, h2, cyl, v(-0.8, 6.0, -0.6));
    b.join(h2, col[0], v(-2.0, 2.4, -1.3));
    // bottle 3: across the floor to the gate and out to the mast
    let a0 = gas(&mut b, &[v(-1.96, -1.18, 8.15), v(1.9, -1.18, 8.15), v(2.79, -0.85, 8.13)], steel);
    let a1 = gas(&mut b, &[v(3.1, -0.85, 8.12), v(4.1, -0.4, 8.2), v(4.1, -0.3, 8.34)], steel);
    let a2 = gas(&mut b, &[v(2.42, -0.8, 7.95), v(2.52, 0.9, 7.7), v(2.52, 0.86, 4.5), v(2.3, 0.84, 4.24)], steel);
    link(&mut b, a0, bottle[2], v(-1.7, -0.9, 8.3)); link(&mut b, a1, a0, v(2.95, -0.5, 7.9)); link(&mut b, a2, a0, v(2.2, -0.7, 7.9)); link(&mut b, a1, mast, v(4.4, -0.2, 8.2)); link(&mut b, a2, gram, v(2.1, 1.2, 4.5));
    b.join(a2, sk(5, 1), v(2.4, 1.2, 7.2));
    // rings painted on each pipe count its bottle
    for (i, k) in [1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 0.0, 0.0, 4.0, 3.0, 3.0, 3.0].into_iter().enumerate() { if k > 0.0 { b.parts[first + i].param[3] = k; } }

    // ---- controls ----
    let stop = |b: &mut Builder, name, p: V3, out: V3, on: usize, hint: V3| {
        let i = b.part(name, Style::Stop, Bay::Workshop, Mat::Paint, red, vec![at(ZERO, v(0.17, 0.25, 0.07)), at(v(0.0, 0.04, 0.14), v(0.05, 0.05, 0.08))], p + out * 0.08, Q::frame(out, Y));
        b.role(i, Role::Stop);
        b.label(i, "STOP");
        b.join(i, on, p + hint);
        i
    };
    // `tip` is where the pin meets the machine, `way` the direction it is driven in
    let pin = |b: &mut Builder, name, tip: V3, way: V3, arm: Vec<(V3, V3)>, on: usize, hint: V3| {
        let q = Q::frame(way, if way.y.abs() > 0.8 { Z } else { Y });
        let m = tip - way * 0.5;
        let mut p = vec![at(v(0.0, 0.0, 0.0), v(0.13, 0.13, 0.2))];
        for (c, h) in arm { p.push(Prim::new(Form::Box, h).at(q.inv(c - m), q.conj())); }
        let i = b.part(name, Style::Pin, Bay::Workshop, Mat::Paint, sign, p, m, q);
        b.role(i, Role::Pin);
        b.join(i, on, hint);
        i
    };
    // where the pin enters, in the mover's own frame, and the way it goes in
    let socket = |b: &mut Builder, i: usize, tip: V3, way: V3, path: Path, s: f32| {
        let p = &b.parts[i];
        let (pp, pq) = path.at(p.pos, p.rot, s);
        let (l, d) = (pq.inv(tip - pp), pq.inv(way));
        let k = d.main();
        b.parts[i].param = [l.x, l.y, l.z, (k as f32 + 1.0) * d[k].signum()];
    };
    let cheek = b.parts.iter().position(|p| p.name == "Jaw cheek" && p.pos.x > 0.0).unwrap();
    let out = v(4.4, 0.0, 1.3).norm();
    let rs = stop(&mut b, "Rake stop", v(3.9, -0.95, -11.0) + out * 0.02, out, cheek, v(0.2, 0.0, 0.6));
    let rp = pin(&mut b, "Rake pin", v(3.48, 2.0, -12.97), -X, vec![(v(3.98, 2.0, -12.66), v(0.1, 0.1, 0.12))], lip[0], v(4.3, 2.3, -12.5));
    let ds = stop(&mut b, "Drawer stop", v(-2.84, -0.45, -0.2), X, sk(2, 5), v(0.1, 0.0, 0.5));
    let dp = pin(&mut b, "Drawer pin", v(-0.9, -0.55, -5.0), X, vec![(v(-1.4, -1.0, -5.07), v(0.09, 0.34, 0.09))], deck[0], v(-1.7, -1.2, -5.1));
    let hs = stop(&mut b, "Hammer stop", v(-2.84, -0.45, 2.9), X, sk(3, 5), v(0.1, 0.0, 0.5));
    let hp = pin(&mut b, "Hammer pin", v(-1.01, 1.7, 0.72), X, vec![(v(-1.45, 1.7, 1.0), v(0.09, 0.11, 0.15))], col[1], v(-1.9, 1.4, 1.2));
    let gs = stop(&mut b, "Gate stop", v(1.5, 0.15, 4.08), Z, fr[4], v(0.0, 0.7, 0.0));
    let gp = pin(&mut b, "Gate pin", v(-1.55, 0.7, 4.3) + v(0.0, 0.0, 0.0), -Y, vec![(v(-1.55, 1.2, 4.18), v(0.1, 0.13, 0.1))], fr[4], v(-1.55, 1.6, 4.2));
    let sh = v(1.1, 1.14, 0.0).norm();
    let as_ = stop(&mut b, "Arm stop", v(2.42, 1.62, 10.5) + sh * 0.0, sh, sk(6, 0), v(0.6, 0.0, 0.3));
    let ap = pin(&mut b, "Arm pin", v(3.73, 0.5, 8.97), -Y, vec![(v(3.35, 1.0, 8.97), v(0.34, 0.09, 0.12))], sk(5, 1), v(3.2, 1.4, 9.0));

    // ---- lights ----
    let (warm, cold) = (v(1.0, 0.7, 0.42) * 4.5, v(0.75, 0.88, 1.0) * 4.0);
    let l = |b: &Builder, r: u8| (b.rooms[r as usize].lo, b.rooms[r as usize].hi);
    let (lo, hi) = l(&b, hall);
    b.lamp(fr[1], v(0.0, 1.75, -4.7), v(0.0, -1.0, -0.3), warm, lo, hi);
    b.lamp(fr[3], v(0.0, 1.75, 1.8), v(0.0, -1.0, 0.3), warm, lo, hi);
    b.lamp(fr[0], v(0.0, 1.85, -8.25), v(0.0, -0.75, -0.65), warm * 1.3, v(-4.4, -3.4, -12.8), v(4.4, 3.4, -8.0));
    let (lo, hi) = l(&b, store);
    b.lamp(fr[5], v(0.0, 1.75, 6.4), v(0.0, -1.0, -0.2), cold, lo, hi);
    b.lamp(fr[6], v(0.0, 1.75, 9.6), v(0.0, -1.0, 0.3), cold, lo, hi);
    let (lo, hi) = l(&b, cab);
    b.lamp(cf, v(-1.0, 4.1, 5.7), v(0.0, -1.0, 0.2), warm * 0.8, lo, hi);
    let (lo, hi) = l(&b, lock);
    b.lamp(cw, v(-1.0, 4.15, 7.6), v(0.0, -1.0, 0.4), cold * 0.7, lo, hi);

    // ---- the five machines, all on one beat of twelve seconds ----
    let (rake_at, draw_at, ham_at, gate_at) = (Path::Slide(v(0.0, -4.0, 0.0)), Path::Slide(v(0.0, 0.0, 2.6)), Path::Slide(v(0.0, -2.0, 0.0)), Path::Slide(v(-1.55, 0.0, 0.0)));
    let arm_at = Path::Swing { pivot: v(4.1, 0.3, 8.6), axis: Y, angle: -PI * 0.5, arm: 3.5 };
    socket(&mut b, rake[2], v(3.46, 2.0, -12.97), -X, rake_at, 0.0);
    socket(&mut b, drawer, v(-0.89, -0.55, -5.0), X, draw_at, 0.0);
    socket(&mut b, head, v(-1.0, 1.7, 0.72), X, ham_at, 0.0);
    socket(&mut b, gate, v(-1.55, 0.705, 4.145), -Y, gate_at, 1.0);
    socket(&mut b, arm, v(3.73, 0.5, 8.97), -Y, arm_at, 0.5);
    for (k, i) in [(1.0, rs), (1.0, rp), (2.0, ds), (2.0, dp), (4.0, hs), (4.0, hp), (3.0, gs), (3.0, gp), (3.0, as_), (3.0, ap)] { b.parts[i].param[3] = k; }
    b.machines = vec![
        Plan { name: "rake", broke: "Cut the rake while it was live", struck: "Hit by the rake", why: "The rake hit you and the suit failed. Stop it and pin it before you go into its reach.",
            movers: rake.clone(), holds: vec![slide[0], slide[1]], path: rake_at, keys: &[(0.0, 0.0), (4.0, 0.0), (5.5, 1.0), (7.0, 1.0), (12.0, 0.0)], mark: 0.0, notch: 0.28, slow: 0.6, creep: 0.05, stop: rs, pin: rp, bottle: bottle[0], apart: "" },
        Plan { name: "feed drawer", broke: "Cut the feed drawer while it was live", struck: "Hit by the feed drawer", why: "The feed drawer hit you and the suit failed. Stop it and pin it before you go into its reach.",
            movers: vec![drawer, blade], holds: vec![rail[0], rail[1], dram], path: draw_at, keys: &[(0.0, 0.0), (2.0, 0.0), (3.4, 1.0), (4.0, 1.0), (10.8, 0.0), (12.0, 0.0)], mark: 0.0, notch: 0.28, slow: 0.6, creep: 0.045, stop: ds, pin: dp, bottle: bottle[1], apart: "" },
        Plan { name: "hammer", broke: "Cut the hammer while it was live", struck: "Hit by the hammer", why: "The hammer hit you and the suit failed. Stop it and pin it before you go into its reach.",
            movers: vec![head, rod], holds: vec![col[0], col[1], col[2], col[3], crown, cyl, anvil, bed[0], bed[1]], path: ham_at, keys: &[(0.0, 0.0), (4.0, 0.0), (4.4, 1.0), (7.0, 1.0), (12.0, 0.0)], mark: 0.0, notch: 0.3, slow: 1.0, creep: 0.08, stop: hs, pin: hp, bottle: bottle[3], apart: ", under the anvil" },
        Plan { name: "gate", broke: "Cut the gate while it was live", struck: "Hit by the gate", why: "The gate shut on you and the suit failed. Pin it open before you use the doorway.",
            movers: vec![gate], holds: vec![track, gram], path: gate_at, keys: &[(0.0, 0.0), (1.6, 0.0), (2.0, 1.0), (4.4, 1.0), (4.8, 0.0), (12.0, 0.0)], mark: 1.0, notch: 0.25, slow: 0.4, creep: 0.05, stop: gs, pin: gp, bottle: bottle[2], apart: "" },
        Plan { name: "stacker arm", broke: "Cut the stacker arm while it was live", struck: "Hit by the stacker arm", why: "The stacker arm hit you and the suit failed. Stop it and pin it before you go into its reach.",
            movers: vec![arm], holds: vec![mast, foot], path: arm_at, keys: &[(0.0, 0.0), (1.0, 0.0), (4.0, 1.0), (5.5, 1.0), (9.0, 0.0), (12.0, 0.0)], mark: 0.5, notch: 0.4, slow: 0.7, creep: 0.09, stop: as_, pin: ap, bottle: bottle[2], apart: "" },
    ];
    // the money sits where the danger is, and blocks weigh like blocks
    for p in &mut b.parts {
        p.value *= match p.name { "Power hammer" | "Hammer rod" => 2.4, "Hammer cylinder" | "Stacker arm" | "Feed drawer" | "Anvil" => 2.0, "Rake bar" | "Block gate" | "Shield block" | "Pusher blade" => 1.8, "Tower crown" | "Tower column" | "Rake ram" | "Arm mast" => 1.6, "Fuel tank" | "Crew bunk" => 0.55, "Dust bin" => 0.35, _ => 1.0 };
        if p.name == "Shield block" { p.mass = 160.0; }
    }
    b.finish(5, v(12.0, 6.5, -21.0))
}
