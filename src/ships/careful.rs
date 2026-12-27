//! Careful Noon, a solar furnace tender: an open barge with a small furnace amidships and a folding shell of mirrors behind it.
use super::*;

/// Outward direction at an angle in degrees, clockwise from the top, seen from astern.
fn dir(deg: f32) -> V3 { let a = deg.to_radians(); v(a.sin(), a.cos(), 0.0) }

/// A small flat mirror in a frame that keeps cuts off the edge of the glass, on a post if it needs one. Gives the frame and the glass.
fn framed(b: &mut Builder, name: &'static str, m: V3, n: V3, r: f32, foot: Option<V3>) -> (usize, usize) {
    let z = Y.off(n).norm();
    let q = Q::axes(n.cross(z), n, z);
    let e = r + 0.04;
    let mut prims = vec![Prim::new(Form::Box, v(e, 0.025, e)).at(n * -0.065, q)];
    if let Some(f) = foot { prims.push(Prim::new(Form::Box, v(0.07, 0.07, 0.4)).at(f + Y * 0.4 - m, Q::frame(Y, Z))); }
    for (x, z) in [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] { prims.push(Prim::new(Form::Box, v(if x == 0.0 { e } else { 0.03 }, 0.045, if z == 0.0 { e } else { 0.03 })).at(q.rot(v(x * e, 0.0, z * e)) - n * 0.005, q)); }
    let stand = b.part("Mirror stand", Style::Case, Bay::Press, Mat::Paint, c(0x23272a), prims, m, QI);
    let g = b.part(name, Style::Mirror, Bay::Vault, Mat::Glass, c(0xb9c4b8), vec![Prim::new(Form::Box, v(r, 0.03, r))], m, q);
    b.polish(g, 0.0, 0.0);
    b.seam(g, stand, m + n * 0.04 - z * r, q.rot(X), n, ZERO, v(0.2 * r / 0.42, 0.05, 0.08), Kind::Latch, Line::None, false);
    (stand, g)
}

pub fn build(mut b: Builder) -> Ship {
    let (enamel, pale, black, brass, felt, steel, brick, wire) = (c(0x8fa195), c(0xb9c4b8), c(0x23272a), c(0xb98b4a), c(0x7d2a3b), c(0x8c949c), c(0x8a5b45), c(0x1c1d20));
    // flat deck at y 0, upright sides, cut bilges
    let o: Outline = vec![(1.0, 1.0), (1.0, -0.35), (0.62, -1.0), (-0.62, -1.0), (-1.0, -0.35), (-1.0, 1.0)];
    let st = [Station(-11.0, 1.7, 1.1, -1.1), Station(-8.0, 3.0, 1.7, -1.7), Station(-2.5, 3.0, 1.7, -1.7), Station(3.0, 3.0, 1.7, -1.7), Station(8.5, 3.0, 1.7, -1.7)];
    let ctrl = b.room("control room", v(-2.86, -3.2, -10.9), v(2.86, -0.14, -2.57), 0.0);
    let hold = b.room("mirror hold", v(-2.86, -3.2, -2.43), v(2.86, -0.14, 2.93), 0.0);
    let mach = b.room("machine room", v(-2.86, -3.2, 3.07), v(2.86, -0.14, 8.42), 0.0);
    let fl = -2.85f32;

    // ---- hull ----
    let (way, out) = ((0.0f32, 0.7f32, -2.8f32, -0.8f32), (0.0f32, 0.62f32, -2.8f32, -0.8f32));
    let bow = b.bulkhead("Bow plate", st[0], &o, 0.0, 0.16, enamel, None);
    let ring = b.ring(st[1], &o, 0.15, black);
    let w1 = b.bulkhead("Bulkhead", st[2], &o, 0.15, 0.14, pale, Some(way));
    let w2 = b.bulkhead("Bulkhead", st[3], &o, 0.15, 0.14, pale, Some(way));
    let stern = b.bulkhead("Stern plate", st[4], &o, 0.0, 0.16, enamel, Some(out));
    b.parts[bow].rooms = [ctrl, NOROOM];
    b.parts[w1].rooms = [ctrl, hold];
    b.parts[w2].rooms = [hold, mach];
    b.parts[stern].rooms = [mach, NOROOM];
    let fr = [bow, ring, w1, w2, stern];
    let sk = b.loft(&st, &o, &fr, &[ctrl, ctrl, hold, mach], |s, i| {
        let p = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });
        match (s, i) {
            (_, 5) => None,
            (0, 0) | (0, 4) => p("Bow panel", enamel, "V-06"),
            (0, _) => skin("Bow panel", black),
            (2, 0) | (2, 4) => p("Side plate", enamel, "CAREFUL NOON"),
            (1, 0) | (1, 4) => p("Side plate", enamel, "VENNIMORE OPTICAL"),
            (_, 0) | (_, 4) => skin("Side plate", enamel),
            (_, 2) => skin("Belly plate", black),
            _ => skin("Bilge plate", black),
        }
    });
    let d1 = b.door("Hold door", w1, way, 1.0, 1.0, [ctrl, hold], pale);
    let d2 = b.door("Machine room door", w2, way, 1.0, -1.0, [hold, mach], pale);
    let d3 = b.door("Stern door", stern, out, 1.0, 1.0, [mach, NOROOM], pale);
    b.label(d1, "HOLD"); b.label(d2, "PUMPS"); b.label(d3, "KEEP CLEAR");

    // ---- keel and floors ----
    let mut keel = vec![];
    for (z0, z1) in [(-7.85f32, -2.59f32), (-2.41, 2.91), (3.09, 8.4)] { keel.push(b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Paint, black, v(0.0, -3.1, (z0 + z1) * 0.5), v(0.26, 0.13, (z1 - z0) * 0.5))); }
    b.parts[keel[1]].anchor = true;
    for (k, f, z) in [(0, ring, -7.4f32), (0, w1, -3.0), (1, w1, -2.0), (1, w2, 2.5), (2, w2, 3.5), (2, stern, 8.0)] { b.join(keel[k], f, v(0.7, -2.95, z)); }
    let mut floor = vec![];
    for (i, (z0, z1)) in [(-7.7f32, -2.62f32), (-2.36, 2.88), (3.14, 8.36)].into_iter().enumerate() {
        let d = b.bx("Floor plate", Style::Deck, Bay::Press, Mat::Steel, black, v(0.0, -2.9, (z0 + z1) * 0.5), v(1.7, 0.05, (z1 - z0) * 0.5));
        b.join(d, [ring, w1, w2][i], v(1.2, -2.3, z0 + 0.6));
        b.join(d, [w1, w2, stern][i], v(-1.2, -2.3, z1 - 0.6));
        floor.push(d);
    }

    // ---- deck: a strip each side, and a strip down the middle with two hatchways ----
    let plate = |b: &mut Builder, x0: f32, x1: f32, z0: f32, z1: f32, t: V3| b.panel(skin("Deck plate", t).unwrap(), [v(x0, 0.0, z0), v(x1, 0.0, z0), v(x1, 0.0, z1), v(x0, 0.0, z1)], Y, 0.14, 0.015);
    let mut side = vec![];
    for s in 0..4 {
        for x in [-1.0f32, 1.0] {
            let (w0, w1_) = (st[s].1, st[s + 1].1);
            let (z0, z1) = (st[s].0, st[s + 1].0);
            let p = b.panel(skin("Deck plate", enamel).unwrap(), [v(x, 0.0, z0), v(x * w0, 0.0, z0), v(x * w1_, 0.0, z1), v(x, 0.0, z1)], Y, 0.14, 0.015);
            b.parts[p].rooms = [[ctrl, ctrl, hold, mach][s], NOROOM];
            b.join(p, fr[s], v(x * 1.4, 1.0, z0 + 0.12));
            b.join(p, fr[s + 1], v(x * 1.9, 1.0, z1 - 0.12));
            side.push(p);
        }
    }
    let mut mid = vec![];
    for (s, z0, z1, f) in [(1usize, -8.0f32, -6.7f32, Some(ring)), (1, -5.3, -2.5, Some(w1)), (2, -2.5, 1.1, Some(w1)), (2, 2.5, 3.0, Some(w2)), (3, 3.0, 6.0, Some(w2)), (3, 6.0, 8.5, Some(stern))] {
        let p = plate(&mut b, -1.0, 1.0, z0, z1, pale);
        b.parts[p].rooms = [[ctrl, ctrl, hold, mach][s], NOROOM];
        if let Some(f) = f { let zf = if (z0 - b.parts[f].pos.z).abs() < 0.1 { z0 + 0.12 } else { z1 - 0.12 }; b.join(p, f, v(0.35, 1.0, zf)); }
        for x in [0usize, 1] { b.join(p, side[s * 2 + x], v(x as f32 * 2.0 - 1.0, 1.0, if z1 - z0 > 3.5 { z0 + 0.7 } else { (z0 + z1) * 0.5 })); }
        mid.push(p);
    }
    let (fore, mids, post_at, aft) = (mid[1], mid[2], mid[4], mid[5]);

    // ---- covers ----
    let sheet = |b: &mut Builder, pos: V3, rot: Q, half: V3, label: &'static str| { let i = b.part("Cover", Style::Flap, Bay::Press, Mat::Paint, pale, vec![Prim::new(Form::Box, half)], pos, rot); b.parts[i].role = Role::Cover; b.label(i, label); i };
    for (z, on, side_, label, dx) in [(-6.0f32, fore, side[2], "COVER 2", 1.55f32), (1.8, mids, side[4], "COVER 3", 1.55)] {
        let h = sheet(&mut b, v(0.0, 0.045, z), QI, v(0.78, 0.035, 0.78), label);
        b.parts[h].slide = v(dx, 0.0, 0.0);
        b.join(h, on, v(0.45, 0.6, z + 0.82));
        b.join(h, side_, v(-1.0, 0.5, z));
    }

    // ---- bow house over the helm ----
    let (hx, hy) = (0.98f32, 1.15f32);
    let gs = |b: &mut Builder, s: Skin, p: [V3; 4], n: V3| { let i = b.panel(s, p, n, 0.1, 0.012); b.parts[i].rooms = [ctrl, NOROOM]; i };
    let win = gs(&mut b, glazed("Helm window").unwrap(), [v(-hx, 0.0, -10.85), v(hx, 0.0, -10.85), v(hx, hy, -10.05), v(-hx, hy, -10.05)], v(0.0, 0.5, -1.0));
    let roof = gs(&mut b, skin("House roof", pale).unwrap(), [v(-hx, hy, -10.05), v(hx, hy, -10.05), v(hx, hy, -8.0), v(-hx, hy, -8.0)], Y);
    let back = gs(&mut b, skin("House back", enamel).unwrap(), [v(-hx, 0.0, -8.0), v(hx, 0.0, -8.0), v(hx, hy, -8.0), v(-hx, hy, -8.0)], Z);
    b.label(back, "NO STEP");
    let mut walls = vec![];
    for x in [-1.0f32, 1.0] {
        let w = gs(&mut b, skin("House side", enamel).unwrap(), [v(x * hx, 0.0, -10.85), v(x * hx, 0.0, -8.0), v(x * hx, hy, -8.0), v(x * hx, hy, -10.05)], X * x);
        b.join(w, side[if x < 0.0 { 0 } else { 1 }], v(x * 1.6, 0.4, -9.3));
        b.join(w, roof, v(x * 1.6, 1.7, -9.0));
        walls.push(w);
    }
    b.join(back, mid[0], v(0.0, 0.5, -7.4));
    b.join(back, roof, v(0.0, 1.8, -7.6));
    b.join(win, walls[0], v(-0.9, 0.9, -11.2));
    b.join(win, walls[1], v(0.9, 0.9, -11.2));
    // its cover swings up and over on to the roof
    let up = (v(0.0, hy, -10.05) - v(0.0, 0.0, -10.85)).norm();
    let face = X.cross(up);
    let face = if face.z > 0.0 { -face } else { face };
    let c1 = sheet(&mut b, v(0.0, hy * 0.5, -10.45) + face * 0.06, Q::axes(face.cross(up), face, up), v(hx - 0.03, 0.03, 0.66), "COVER 1");
    let pin = v(0.0, hy + 0.05, -10.1);
    let h = b.hinge("cover", pin, X, 150.0, 1.2, None, None);
    b.carry(h, &[c1]);
    b.join_as(c1, roof, v(0.0, 1.9, -10.5), Kind::Collar, Line::None);

    // ---- lesson: a sighting mirror on the bow, whose bounce lands on the clamp of cover 1 ----
    let start = v(6.0, 4.2, -20.5);
    let m = v(1.45, 1.05, -10.7);
    let clamp = b.joints.last().unwrap().pos;
    let n = ((start - m).norm() + (clamp - m).norm()).norm();
    let foot = v(m.x, 0.0, m.z) - v(n.x, 0.0, n.z) * 0.16;
    let (stand, lm) = framed(&mut b, "Sighting mirror", m, n, 0.42, Some(foot));
    b.label(lm, "1");
    b.join(stand, side[1], v(1.9, 0.4, -10.2));

    // ---- furnace ----
    let (fy, fr_) = (2.2f32, 0.75f32);
    let tower = b.bx("Furnace tower", Style::Pylon, Bay::Press, Mat::Paint, black, v(0.0, 0.73, -0.6), v(0.62, 0.72, 0.62));
    b.join(tower, mids, v(1.2, 0.4, -0.7));
    b.join(tower, mids, v(-1.2, 0.4, -0.5));
    let furn = b.rod("Sun furnace", Style::Tank, Bay::Workshop, Mat::Steel, brick, v(0.0, fy, -1.9), v(0.0, fy, 0.5), fr_, fr_);
    b.label(furn, "HOT WORK");
    // its two hold-down clamps sit behind heat shields. The makers left a mirror on the deck under each to see them by
    for x in [-1.0f32, 1.0] {
        let hold = v(x * 0.66, 1.48, -0.6);
        b.seam(furn, tower, hold, Z, X * x, ZERO, v(0.28, 0.09, 0.12), Kind::Weld, Line::None, false);
        b.joints.last_mut().unwrap().hand = true;
        let mut wrap = vec![
            Prim::new(Form::Box, v(0.03, 0.77, 0.95)).at(v(0.0, -0.05, 0.0), QI),
            Prim::new(Form::Box, v(0.13, 0.03, 0.95)).at(v(-x * 0.12, 0.69, 0.0), QI),
            // two lugs carry it on the tower, so the furnace leaves without it
            Prim::new(Form::Box, v(0.125, 0.05, 0.08)).at(v(-x * 0.155, -0.75, -0.6), QI),
            Prim::new(Form::Box, v(0.125, 0.05, 0.08)).at(v(-x * 0.155, -0.75, 0.6), QI),
        ];
        // the ends step in under the curve of the drum
        for z in [-0.92f32, 0.92] { for (y0, y1, w) in [(0.73f32, 1.49f32, 0.9f32), (1.49, 1.62, 0.62), (1.6, 1.85, 0.42), (1.85, 2.24, 0.25)] { wrap.push(Prim::new(Form::Box, v(w * 0.5, (y1 - y0) * 0.5, 0.03)).at(v(-x * w * 0.5, (y0 + y1) * 0.5 - 1.55, z), QI)); } }
        let sh = b.part("Furnace shield", Style::Baffle, Bay::Press, Mat::Steel, steel, wrap, v(x * 0.98, 1.55, -0.6), QI);
        for z in [-1.2f32, 0.0] { b.join(sh, tower, v(x * 0.95, 0.4, z)); }
        let m = v(x * 1.12, 0.2, -0.6);
        let n = ((v(x * 4.2, 1.9, -0.6) - m).norm() + (hold - Y * 0.08 - m).norm()).norm();
        let (stand, _) = framed(&mut b, "Inspection mirror", m, n, 0.3, None);
        b.join(stand, side[if x < 0.0 { 4 } else { 5 }], v(x * 1.2, 0.3, -1.3));
    }
    for k in 0..4 {
        let d = dir(90.0 * k as f32);
        // from the mouth outwards, polish facing in
        let along = (d * 0.36 + Z * 0.5).norm();
        let y = Z.off(along).norm();
        let y = if y.dot(d) > 0.0 { -y } else { y };
        let p = b.part("Mouth mirror", Style::Mirror, Bay::Vault, Mat::Glass, pale, vec![Prim::new(Form::Plate([-0.26, 0.26, -0.6, 0.6]), v(0.6, 0.03, 0.31))], v(0.0, fy, 0.77) + d * 0.46, Q::axes(y.cross(along), y, along));
        b.polish(p, 0.0, 0.0);
        b.join(p, furn, v(0.0, fy, 0.62) + d * 1.1);
    }
    let cap = sheet(&mut b, v(1.75, 0.075, 0.2), QI, v(0.6, 0.035, 0.6), "SPARE");
    b.parts[cap].role = Role::Plain; // lies clipped to the deck, out of use
    b.join(cap, side[5], v(2.6, 0.6, 0.2));

    // ---- ore bin and ram ----
    let bin = b.part("Ore bin", Style::Hopper, Bay::Press, Mat::Paint, enamel, vec![
        Prim::new(Form::Box, v(0.72, 0.95, 0.8)),
        Prim::new(Form::Box, v(0.24, 0.22, 0.3)).at(v(0.94, 0.42, 0.0), QI),
    ], v(-1.85, 0.97, -3.7), QI);
    b.label(bin, "COPPER ORE");
    b.join(bin, side[2], v(-2.9, 0.5, -3.7));
    b.join(bin, side[2], v(-1.85, 0.5, -4.9));
    let ram = b.rod("Ore ram", Style::Pump, Bay::Workshop, Mat::Steel, steel, v(-0.3, 1.4, -4.7), v(-0.3, 1.95, -1.95), 0.32, 0.32);
    b.join(ram, furn, v(-0.3, 2.9, -2.3));
    b.join(ram, bin, v(-0.75, 0.9, -3.9));
    let leg = b.rod("Ram leg", Style::Pylon, Bay::Press, Mat::Paint, black, v(-0.3, 0.01, -4.2), v(-0.3, 1.17, -4.2), 0.12, 0.09);
    b.join(leg, fore, v(-0.3, 0.4, -4.7));
    b.join(leg, ram, v(0.2, 1.1, -4.3));

    // ---- ingots, in a felt-lined rack to starboard ----
    let rack = b.part("Mould rack", Style::Case, Bay::Press, Mat::Paint, black, vec![
        Prim::new(Form::Box, v(0.5, 0.05, 1.1)).at(v(0.0, 0.3, 0.0), QI),
        Prim::new(Form::Box, v(0.42, 0.28, 0.05)).at(v(0.0, -0.03, 0.95), QI),
        Prim::new(Form::Box, v(0.42, 0.28, 0.05)).at(v(0.0, -0.03, -0.95), QI),
    ], v(1.95, 0.33, -3.6), QI);
    b.join(rack, side[3], v(2.8, 0.4, -4.4));
    b.join(rack, side[3], v(2.8, 0.4, -2.8));
    for i in 0..4 {
        let z = -4.35 + 0.5 * i as f32;
        let k = b.bx("Copper ingot", Style::Ingot, Bay::Vault, Mat::Copper, brass, v(1.95, 0.81, z), v(0.36, 0.12, 0.17));
        b.join_as(k, rack, v(2.8, 0.9, z), Kind::Latch, Line::None);
    }

    // ---- sight mast: keeps the shell pointed, and stands in its way ----
    let mast = b.part("Sight mast", Style::Truss, Bay::Press, Mat::Paint, pale, vec![
        Prim::new(Form::Box, v(0.13, 0.13, 2.25)).at(ZERO, Q::frame(Y, Z)),
        Prim::new(Form::Box, v(2.6, 0.1, 0.1)).at(v(0.0, 0.9, 0.0), QI),
        Prim::new(Form::Box, v(0.3, 0.05, 0.26)).at(v(0.0, -2.2, 0.0), QI),
    ], v(0.0, 5.22, 0.1), QI);
    b.join(mast, furn, v(0.3, 3.4, 0.6));
    b.join(mast, furn, v(-0.3, 3.4, -0.6));
    let lens = |b: &mut Builder, name: &'static str, p: V3, d: V3, r: f32| { let i = b.rod(name, Style::Lens, Bay::Vault, Mat::Glass, pale, p - d * 0.05, p + d * 0.05, r, r); b.parts[i].role = Role::Lens; i };
    for x in [-2.2f32, 0.0, 2.2] {
        let l = lens(&mut b, "Sighting lens", v(x, 6.55, 0.27), Z, 0.3);
        b.join_as(l, mast, v(x + 0.2, 6.3, 0.9), Kind::Latch, Line::None);
    }
    let eye = lens(&mut b, "Furnace eye", v(0.98, 2.5, 0.2), X, 0.2);
    b.join_as(eye, furn, v(1.0, 3.0, 0.4), Kind::Latch, Line::None);

    // ---- power: furnace circuit ----
    let bank = |b: &mut Builder, p: V3| { let i = b.bx("Battery bank", Style::Battery, Bay::Workshop, Mat::Dark, enamel, p, v(0.42, 0.55, 0.6)); b.role(i, Role::Source); i };
    let fuse = |b: &mut Builder, name: &'static str, p: V3, label: &'static str| { let i = b.bx(name, Style::Breaker, Bay::Workshop, Mat::Paint, brass, p, v(0.2, 0.6, 0.38)); b.role(i, Role::Breaker); b.label(i, label); i };
    let fb = bank(&mut b, v(-1.25, fl + 0.56, -3.5));
    let fk = fuse(&mut b, "Sun furnace breaker", v(-1.25, fl + 0.61, -4.52), "FURNACE");
    b.join(fb, floor[0], v(-0.4, fl + 0.3, -3.5));
    b.join(fk, floor[0], v(-0.4, fl + 0.3, -4.52));
    b.join_as(fb, fk, v(-1.25, -1.3, -4.1), Kind::Plug, Line::Power);
    let f1 = b.run("Power run", Role::Wire, &[v(-1.25, -1.6, -4.52), v(-1.25, -0.4, -4.52), v(-2.2, -0.23, -2.72)], 0.07, wire);
    b.join_as(f1, fk, v(-0.8, -1.5, -4.72), Kind::Plug, Line::Power);
    let f2 = b.run("Power run", Role::Wire, &[v(-2.2, 0.08, -2.76), v(-2.2, 0.08, 0.6), v(-0.25, 0.08, 0.6), v(-0.25, 1.5, 0.14)], 0.07, wire);
    b.join_as(f2, f1, v(-2.0, 0.5, -2.5), Kind::Plug, Line::Power);
    b.join(f2, side[4], v(-2.6, 0.4, -1.2));
    b.join_as(f2, furn, v(-0.5, 1.3, 0.8), Kind::Plug, Line::Power);

    // ---- shell ----
    let hub_at = v(0.0, 2.2, 4.2);
    let post = b.bx("Shell post", Style::Pylon, Bay::Press, Mat::Paint, black, v(0.0, 0.65, 4.2), v(0.42, 0.64, 0.42));
    b.join(post, post_at, v(1.0, 0.4, 4.2));
    b.join(post, post_at, v(-1.0, 0.4, 4.2));
    let hub = b.rod("Shell hub", Style::Tank, Bay::Workshop, Mat::Paint, black, hub_at - Z * 0.42, hub_at + Z * 0.42, 0.88, 0.88);
    b.join(hub, post, v(0.9, 1.3, 4.2));
    b.join(hub, post, v(-0.9, 1.3, 4.2));
    let lean = 30f32.to_radians();
    let mut motors = vec![];
    for (k, a) in [-80.0f32, -40.0, 0.0, 40.0, 80.0].into_iter().enumerate() {
        let d = dir(a);
        let across = v(d.y, -d.x, 0.0);
        let mo = b.part("Shell motor", Style::Pump, Bay::Workshop, Mat::Steel, brass, vec![Prim::new(Form::Box, v(0.28, 0.25, 0.3))], hub_at + d * 1.14, Q::axes(across, d, across.cross(d)));
        b.role(mo, Role::Drive);
        b.join(mo, hub, hub_at + d * 0.95 - Z * 1.0);
        motors.push(mo);
        // built open; the hinge takes it from 30 to 70 degrees of lean
        let along = d * lean.cos() - Z * lean.sin();
        let y = -Z * lean.cos() - d * lean.sin();
        let x = y.cross(along);
        let q = Q::axes(x, y, along);
        let pin = hub_at + d * 1.5;
        let at = |u: f32, up: f32| pin + along * u + y * up;
        let rib = b.part("Shell rib", Style::Beam, Bay::Press, Mat::Paint, black, vec![Prim::new(Form::Box, v(0.13, 0.09, 2.3))], at(2.3, 0.0), q);
        let back = b.part("Back plate", Style::Skin, Bay::Press, Mat::Paint, enamel, vec![Prim::new(Form::Plate([-0.22, 0.22, -0.9, 0.9]), v(0.9, 0.035, 2.35))], at(2.75, 0.13), Q::axes(-x, -y, along));
        let glass = b.part("Shell mirror", Style::Mirror, Bay::Vault, Mat::Glass, pale, vec![Prim::new(Form::Plate([-0.28, 0.28, -1.05, 1.05]), v(1.05, 0.03, 2.5))], at(2.75, 0.2), q);
        b.polish(glass, 12.5, 8.5);
        b.label(glass, ["M1", "M2", "M3", "M4", "M5"][k]);
        b.label(back, ["1", "2", "3", "4", "5"][k]);
        b.parts[back].param = [0.0, 0.0, -0.42, 1.45]; // the number stands clear of the rib
        // the motor's feed runs on through the collar to warm the glass, so the collar is live for as long as the shell is held open
        b.join_as(rib, mo, pin - Z * 0.6 + d * 0.1, Kind::Collar, Line::Power);
        b.join(back, rib, at(1.6, -0.6) + x * 0.5);
        b.join(back, rib, at(4.0, -0.6) - x * 0.5);
        for (u, s) in [(1.7f32, 1.0f32), (4.1, -1.0)] {
            let w = 0.28 + (u - 0.25) / 5.0 * 0.77;
            b.seam(glass, back, at(u, 0.24) + x * (s * (w - 0.3)), along, y, ZERO, v(0.24, 0.035, 0.12), Kind::Latch, Line::None, false);
        }
        let h = b.hinge("shell", pin, d.cross(-Z), 40.0, 3.0, None, Some(mo));
        b.carry(h, &[rib, back, glass]);
        if (1..4).contains(&k) { b.hinges[h].foul = Some((mast, 0.5)); }
    }

    // ---- power: shell circuit ----
    let sb = bank(&mut b, v(-1.25, fl + 0.56, 6.0));
    let sk_ = fuse(&mut b, "Shell breaker", v(-1.25, fl + 0.61, 4.98), "SHELL");
    b.join(sb, floor[2], v(-0.4, fl + 0.3, 6.0));
    b.join(sk_, floor[2], v(-0.4, fl + 0.3, 4.98));
    b.join_as(sb, sk_, v(-1.25, -1.3, 5.4), Kind::Plug, Line::Power);
    let s1 = b.run("Power run", Role::Wire, &[v(-1.25, -1.6, 4.98), v(-1.25, -0.4, 4.98), v(-1.25, -0.23, 5.5)], 0.07, wire);
    b.join_as(s1, sk_, v(-0.8, -1.5, 4.78), Kind::Plug, Line::Power);
    let s2 = b.run("Power run", Role::Wire, &[v(-1.2, 0.08, 5.5), v(-0.5, 0.08, 5.5), v(-0.1, 0.08, 4.72), v(-0.1, 1.2, 4.72)], 0.07, wire);
    b.join_as(s2, s1, v(-1.0, 0.5, 5.7), Kind::Plug, Line::Power);
    b.join(s2, post_at, v(-0.5, 0.5, 5.8));
    let z = 4.7;
    let pt = |a: f32| hub_at + dir(a) * 1.02 + Z * (z - hub_at.z);
    let ends: Vec<V3> = std::iter::once(v(-0.1, 1.28, z)).chain([-110.0f32, -80.0, -40.0, 0.0, 40.0, 80.0].into_iter().map(pt)).collect();
    let s3 = b.run("Drive ring", Role::Wire, &ends, 0.07, wire);
    b.join_as(s3, s2, v(-0.3, 1.3, 5.3), Kind::Plug, Line::Power);
    for (&m, a) in motors.iter().zip([-80.0f32, -40.0, 0.0, 40.0, 80.0]) { b.join_as(s3, m, pt(a) + Z * 0.6 + dir(a) * 0.1, Kind::Plug, Line::Power); }

    // ---- heat store, pipes and drive ----
    let store = b.part("Heat store", Style::Tank, Bay::Workshop, Mat::Steel, brick, vec![
        Prim::new(Form::Cone(0.72, 0.72), v(0.72, 0.72, 1.1)).at(v(0.0, 0.1, 0.0), Q::frame(X, Y)),
        Prim::new(Form::Box, v(0.08, 0.2, 0.5)).at(v(0.75, -0.66, 0.0), QI),
        Prim::new(Form::Box, v(0.08, 0.2, 0.5)).at(v(-0.75, -0.66, 0.0), QI),
    ], v(0.0, 0.87, 6.9), QI);
    b.label(store, "KEEP LAGGED");
    b.join(store, aft, v(1.3, 0.3, 6.6));
    b.join(store, aft, v(-0.75, 0.3, 7.9));
    let hot = b.run("Heat pipe", Role::Plain, &[v(0.45, 1.75, -2.0), v(2.55, 0.14, -2.2), v(2.55, 0.14, 5.0), v(1.2, 0.8, 6.3)], 0.1, brass);
    b.parts[hot].mat = Mat::Copper;
    b.join_as(hot, furn, v(0.6, 1.2, -2.4), Kind::Collar, Line::None);
    b.join(hot, side[5], v(2.3, 0.5, 1.4));
    b.join_as(hot, store, v(1.5, 1.3, 6.0), Kind::Collar, Line::None);
    let pump = b.bx("Water pump", Style::Pump, Bay::Workshop, Mat::Paint, steel, v(1.25, fl + 0.42, 6.4), v(0.4, 0.42, 0.7));
    b.join(pump, floor[2], v(0.4, fl + 0.3, 6.4));
    let rp = b.bx("Ram pump", Style::Pump, Bay::Workshop, Mat::Paint, brass, v(1.25, fl + 0.42, 4.5), v(0.4, 0.42, 0.6));
    b.join(rp, floor[2], v(0.4, fl + 0.3, 4.5));
    // feed and return run fore and aft along the starboard wall
    for (y, z0, z1, on, zp) in [(-0.75f32, 3.5f32, 7.9f32, pump, 6.75f32), (-1.15, 3.5, 7.9, rp, 4.75)] {
        let p = b.run("Water pipe", Role::Plain, &[v(1.25, fl + 0.86, zp), v(1.25, y, zp), v(2.6, y, zp)], 0.07, brass);
        b.parts[p].mat = Mat::Copper;
        let main = b.run("Water pipe", Role::Plain, &[v(2.68, y, z0), v(2.68, y, z1)], 0.1, steel);
        b.join_as(p, on, v(1.25, fl + 1.0, zp + 0.3), Kind::Collar, Line::None);
        b.join_as(p, main, v(2.4, y + 0.3, zp), Kind::Collar, Line::None);
        b.join(main, sk[3][0].unwrap(), v(2.6, y + 0.3, z1 - 0.7));
    }
    let sg = b.bx("Steam gauges", Style::Gauge, Bay::Vault, Mat::Steel, brass, v(1.75, -1.3, 3.27), v(0.6, 0.5, 0.12));
    b.join(sg, w2, v(1.75, -0.6, 3.5));
    for x in [-1.0f32, 1.0] {
        let bell = b.bell("Steam bell", v(x * 1.6, -1.7, 8.62), v(x * 1.6, -1.7, 9.9), 0.32, 0.72);
        b.join(bell, stern, v(x * 2.3, -1.3, 8.9));
        b.join(bell, stern, v(x * 1.6, -2.4, 8.9));
        let p = b.run("Steam pipe", Role::Plain, &[v(x * 1.2, 0.7, 7.1), v(x * 1.6, 0.14, 7.6), v(x * 1.6, 0.14, 8.72), v(x * 1.6, -1.3, 8.72)], 0.08, brass);
        b.parts[p].mat = Mat::Copper;
        b.join_as(p, store, v(x * 1.5, 1.2, 7.2), Kind::Collar, Line::None);
        b.join_as(p, bell, v(x * 1.6, -0.9, 9.1), Kind::Collar, Line::None);
        let t = b.part("Water tank", Style::Tank, Bay::Workshop, Mat::Steel, steel, vec![
            Prim::new(Form::Cone(0.52, 0.52), v(0.52, 0.52, 2.1)),
            Prim::new(Form::Box, v(0.2, 0.16, 0.14)).at(v(-x * 0.53, 0.0, 1.4), QI),
            Prim::new(Form::Box, v(0.2, 0.16, 0.14)).at(v(-x * 0.53, 0.0, -1.4), QI),
        ], v(x * 3.75, -0.95, 5.75), QI);
        b.label(t, "WATER");
        let hull = sk[3][if x > 0.0 { 0 } else { 4 }].unwrap();
        b.join(t, hull, v(x * 3.1, -0.4, 7.15));
        b.join(t, hull, v(x * 3.1, -1.6, 4.35));
    }

    // ---- helm and control room ----
    let step = b.part("Helm floor", Style::Deck, Bay::Press, Mat::Steel, black, vec![
        Prim::new(Form::Box, v(1.1, 0.05, 1.3)),
        Prim::new(Form::Box, v(0.9, 0.5, 0.05)).at(v(0.0, -0.55, 1.2), QI),
    ], v(0.0, -1.9, -9.55), QI);
    b.join(step, bow, v(0.5, -1.4, -10.6));
    b.join(step, ring, v(-0.5, -2.3, -7.8));
    let seat = |b: &mut Builder, z: f32, x: f32, on: usize, y: f32| { let s = b.bx("Seat", Style::Seat, Bay::Workshop, Mat::Dark, felt, v(x, y + 0.5, z), v(0.32, 0.5, 0.34)); b.join(s, on, v(x + 0.7, y + 0.3, z)); };
    seat(&mut b, -8.85, 0.0, step, -1.85);
    let helm = b.bx("Helm desk", Style::Console, Bay::Vault, Mat::Paint, enamel, v(0.0, -1.43, -10.1), v(0.7, 0.41, 0.28));
    b.join(helm, step, v(0.9, -1.6, -9.7));
    let desk = b.bx("Shell desk", Style::Console, Bay::Vault, Mat::Paint, enamel, v(1.25, fl + 0.46, -4.3), v(0.34, 0.45, 1.0));
    b.join(desk, floor[0], v(0.6, fl + 0.3, -4.3));
    let gauges = b.bx("Sun gauges", Style::Gauge, Bay::Vault, Mat::Steel, brass, v(1.7, -1.3, -2.77), v(0.65, 0.55, 0.12));
    b.join(gauges, w1, v(1.7, -0.5, -3.1));
    seat(&mut b, -5.72, 0.95, floor[0], fl);
    let lk = b.bx("Locker", Style::Locker, Bay::Vault, Mat::Paint, enamel, v(-1.25, fl + 0.85, -6.7), v(0.36, 0.85, 0.42));
    b.join(lk, floor[0], v(-0.4, fl + 0.3, -6.7));
    let tools = b.crate_("Lens case", felt, v(1.2, fl + 0.3, -7.0), v(0.42, 0.3, 0.5));
    b.join(tools, floor[0], v(0.4, fl + 0.3, -7.0));

    // ---- mirror hold: spares face each other across the aisle, behind flaps that swing up ----
    let numbers = [("COVER 4", "S4"), ("COVER 5", "S5"), ("COVER 6", "S6"), ("COVER 7", "S7")];
    for (k, (x, z)) in [(-1.0f32, -1.15f32), (-1.0, 1.35), (1.0, -1.15), (1.0, 1.35)].into_iter().enumerate() {
        let y = -1.52f32;
        let q = Q::axes(Z * -x, X * -x, Y);
        let case = b.part("Mirror case", Style::Case, Bay::Press, Mat::Paint, black, vec![
            Prim::new(Form::Box, v(0.05, 0.62, 1.16)),
            Prim::new(Form::Box, v(0.22, 0.04, 1.16)).at(v(-x * 0.27, 0.58, 0.0), QI),
            Prim::new(Form::Box, v(0.22, 0.04, 1.16)).at(v(-x * 0.27, -0.58, 0.0), QI),
        ], v(x * 2.78, y, z), QI);
        let wall = sk[2][if x > 0.0 { 0 } else { 4 }].unwrap();
        b.join(case, wall, v(x * 2.6, -0.5, z - 0.6));
        b.join(case, wall, v(x * 2.6, -0.5, z + 0.6));
        let m = b.part("Spare mirror", Style::Mirror, Bay::Vault, Mat::Glass, pale, vec![Prim::new(Form::Box, v(1.08, 0.03, 0.5))], v(x * 2.66, y, z), q);
        b.polish(m, 0.0, 0.0);
        b.label(m, numbers[k].1);
        b.seam(m, case, v(x * 2.6, y - 0.44, z + 0.5), Z, X * -x, ZERO, v(0.2, 0.06, 0.1), Kind::Latch, Line::None, false);
        b.seam(m, case, v(x * 2.6, y + 0.44, z - 0.5), Z, X * -x, ZERO, v(0.2, 0.06, 0.1), Kind::Latch, Line::None, false);
        let flap = sheet(&mut b, v(x * 2.27, y, z), q, v(1.15, 0.025, 0.6), numbers[k].0);
        let pin = v(x * 2.27, y + 0.63, z);
        let h = b.hinge("cover", pin, Z * -x, 88.0, 1.0, None, None);
        b.carry(h, &[flap]);
        b.join_as(flap, case, v(x * 2.1, y + 0.9, z), Kind::Collar, Line::None);
    }
    for x in [-1.0f32, 1.0] {
        let board = b.bx("Lens rack", Style::Crate, Bay::Press, Mat::Paint, felt, v(x * 1.42, -1.6, 2.85), v(0.55, 0.6, 0.05));
        b.parts[board].param[3] = 1.0; // its name goes between the lenses
        b.join(board, w2, v(x * 1.42, -0.7, 2.6));
        for y in [-1.25f32, -1.95] { let l = lens(&mut b, "Spare lens", v(x * 1.42, y, 2.73), Z, 0.24); b.join_as(l, board, v(x * 1.92, y, 2.5), Kind::Latch, Line::None); }
    }

    // ---- rails along the working deck ----
    for (x, z0, z1, s) in [(-1.0f32, -7.6f32, -5.0f32, 2usize), (1.0, -7.6, -5.0, 3), (-1.0, -1.6, 2.6, 4), (1.0, 1.0, 2.8, 5), (-1.0, 3.4, 8.2, 6), (1.0, 3.4, 8.2, 7)] {
        let (m, h) = ((z0 + z1) * 0.5, (z1 - z0) * 0.5);
        let r = |p: V3, a: V3, l: f32| Prim::new(Form::Cone(0.035, 0.035), v(0.035, 0.035, l)).at(p, Q::frame(a, X));
        let mut p = vec![r(v(0.0, 0.46, 0.0), Z, h), r(v(0.0, 0.0, 0.0), Z, h)];
        for t in [-1.0f32, 0.0, 1.0] { p.push(r(v(0.0, 0.0, t * (h - 0.04)), Y, 0.48)); }
        let i = b.part("Rail", Style::Pipe, Bay::Press, Mat::Copper, brass, p, v(x * 2.88, 0.49, m), QI);
        b.join(i, side[s], v(x * 2.6, 0.3, z0 + 0.1));
        b.join(i, side[s], v(x * 2.6, 0.3, z1 - 0.1));
    }

    // ---- lights ----
    let (cool, warm) = (v(0.85, 0.95, 1.0) * 4.2, v(1.0, 0.78, 0.5) * 4.2);
    let l = |b: &Builder, r: u8| (b.rooms[r as usize].lo, b.rooms[r as usize].hi);
    let (lo, hi) = l(&b, ctrl);
    b.lamp(ring, v(0.0, -0.5, -7.8), v(0.0, -1.0, 0.4), cool, lo, hi);
    b.lamp(w1, v(0.0, -0.5, -2.8), v(0.0, -0.8, -0.6), warm, lo, hi);
    let (lo, hi) = l(&b, hold);
    b.lamp(w1, v(0.0, -0.4, -2.3), v(0.0, -0.8, 0.6), warm, lo, hi);
    b.lamp(w2, v(0.0, -0.4, 2.8), v(0.0, -0.8, -0.6), warm, lo, hi);
    let (lo, hi) = l(&b, mach);
    b.lamp(w2, v(0.0, -0.4, 3.3), v(0.0, -0.8, 0.6), cool, lo, hi);
    b.lamp(stern, v(0.0, -0.5, 8.2), v(0.0, -0.8, -0.6), cool, lo, hi);
    // finished glass is what the yard is paid for. Bare, it is worth more than the plate behind it
    for p in &mut b.parts { p.value *= match p.name { "Shell mirror" => 2.4, "Spare mirror" | "Mouth mirror" => 1.8, "Sighting lens" | "Spare lens" | "Furnace eye" => 3.0, _ => 1.0 }; }
    b.finish(CAREFUL, start)
}
