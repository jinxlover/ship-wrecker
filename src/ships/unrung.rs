//! Unrung Bell, a flying bell foundry: a blast furnace on engines. Heights run up y; the ship stands on its bells.
use super::*;
use crate::melt::Melt;

/// Four crossed boxes that make an eight-sided drum standing on y. `r` is from the middle to a flat side.
fn drum(r: f32, hy: f32) -> Vec<Prim> {
    let w = r * (std::f32::consts::PI / 8.0).tan();
    (0..4).map(|i| Prim::new(Form::Box, v(w, hy, r)).at(ZERO, Q::axis(Y, i as f32 * std::f32::consts::FRAC_PI_4))).collect()
}
/// Half of an eight-sided band: the flats on one side of x = 0. `s` is the side.
fn band(r: f32, th: f32, hy: f32, s: f32) -> Vec<Prim> {
    let w = (r + th) * (std::f32::consts::PI / 8.0).tan();
    let mut p: Vec<Prim> = [45.0f32, 90.0, 135.0].iter().map(|a| { let a = a.to_radians(); let d = v(s * a.sin(), 0.0, a.cos()); Prim::new(Form::Box, v(w, hy, th * 0.5)).at(d * (r + th * 0.5), Q::frame(d, Y)) }).collect();
    for z in [-1.0f32, 1.0] { p.push(Prim::new(Form::Box, v(w * 0.5 - 0.012, hy, th * 0.5)).at(v(s * (w * 0.5 + 0.012), 0.0, z * (r + th * 0.5)), QI)); }
    p
}
/// A trough open towards `face`, with the casting that will form in it. `size` is the casting: across, high, deep.
fn mould(b: &mut Builder, name: &'static str, mouth: V3, face: V3, size: V3, tint: V3) -> usize {
    let (h, t) = (size * 0.5, 0.05);
    let up = if face.y.abs() > 0.5 { Z } else { Y };
    let q = Q::frame(face, up);
    let mid = mouth - face * h.z;
    let mut p = vec![Prim::new(Form::Box, v(h.x + 2.0 * t, h.y + 2.0 * t, t)).at(v(0.0, 0.0, -h.z - t), QI)];
    for s in [-1.0f32, 1.0] {
        p.push(Prim::new(Form::Box, v(t, h.y + 2.0 * t, h.z)).at(v(s * (h.x + t), 0.0, 0.0), QI));
        p.push(Prim::new(Form::Box, v(h.x, t, h.z)).at(v(0.0, s * (h.y + t), 0.0), QI));
    }
    let m = b.part(name, Style::Mould, Bay::Press, Mat::Dark, tint, p, mid, q);
    b.role(m, Role::Mould);
    let pig = b.part("Copper pig", Style::Casting, Bay::Vault, Mat::Copper, c(0xa8623c), vec![Prim::new(Form::Box, h)], mid, q);
    b.role(pig, Role::Casting);
    b.parts[pig].value *= 7.0;
    let along = q.rot(X);
    for s in [-1.0f32, 1.0] { b.seam(pig, m, mouth + up * (s * h.y), along, face, up, v(0.2, 0.09, 0.1), Kind::Bracket, Line::None, false); }
    b.melts.push(Melt::mould(m, pig, size));
    m
}

pub fn build(mut b: Builder) -> Ship {
    b.upright = true;
    let (iron, oxide, slate, ink, ochre, steel, copper, bone, sand) = (c(0x4a4642), c(0x7a3524), c(0x565d62), c(0x26272a), c(0xc58a28), c(0x8b9197), c(0x9a5f3a), c(0xaea68f), c(0x8a7352));
    let wt = c(0x1c1d20);
    let o = chamfered(0.9, 0.86);
    let house = b.room("crew house", v(-2.36, 7.09, -2.52), v(2.36, 9.91, 2.52), 1.0);
    let cab = b.room("pour cab", v(-1.6, 7.0, -4.75), v(1.6, 9.5, -2.68), 1.0);
    let plant = b.room("plant room", v(-2.36, -8.56, -2.32), v(2.36, -5.34, 2.32), 0.0);

    // ---- foot: thrust frame, engines ----
    let block = b.bx("Thrust block", Style::Beam, Bay::Press, Mat::Paint, ink, v(0.0, -9.0, 0.0), v(0.5, 0.2, 1.46));
    b.parts[block].anchor = true;
    let mut thrust = vec![];
    for z in [-1.7f32, 1.7] {
        let t = b.bx("Thrust beam", Style::Beam, Bay::Press, Mat::Paint, ink, v(0.0, -9.0, z), v(4.0, 0.22, 0.22));
        for x in [-1.0f32, 1.0] { b.join_as(t, block, v(0.35 * x, -9.6, z * 0.86), Kind::Weld, Line::None); }
        for x in [-1.0f32, 1.0] {
            let e = b.rod("Foundry engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(x * 3.3, -9.24, z), v(x * 3.3, -11.2, z), 0.72, 0.72);
            b.join(e, t, v(x * 3.3, -9.2, z + z.signum() * 1.2));
            b.join(e, t, v(x * 2.4, -9.6, z));
            let n = b.bell("Engine bell", v(x * 3.3, -11.22, z), v(x * 3.3, -13.0, z), 0.38, 0.9);
            b.join(n, e, v(x * 3.3, -11.2, z + z.signum() * 1.3));
        }
        thrust.push(t);
    }

    // ---- plant room ----
    let ps = [Station(-2.4, 2.5, 1.75, -6.95), Station(0.0, 2.5, 1.75, -6.95), Station(2.4, 2.5, 1.75, -6.95)];
    let d_out = (0.0f32, 0.62f32, -8.3f32, -6.1f32);
    let p0 = b.bulkhead("Plant front plate", ps[0], &o, 0.0, 0.16, iron, None);
    let p1 = b.ring(ps[1], &o, 0.15, slate);
    let p2 = b.bulkhead("Plant back plate", ps[2], &o, 0.0, 0.16, iron, Some(d_out));
    b.parts[p0].rooms = [plant, NOROOM];
    b.parts[p2].rooms = [plant, NOROOM];
    let pk = b.loft(&ps, &o, &[p0, p1, p2], &[plant, plant], |s, i| match i {
        7 => skin("Roof plate", slate),
        3 => skin("Belly plate", ink),
        1 | 5 => Some(Skin { label: if s == 0 { "UB-6" } else { "  BREAKERS  " }, ..skin("Side plate", if s == 0 { iron } else { oxide }).unwrap() }),
        _ => skin("Shoulder plate", iron),
    });
    let pd = b.door("Plant room door", p2, d_out, 1.0, 1.0, [plant, NOROOM], ochre);
    b.label(pd, "KEEP CLEAR");
    for (z, x) in [(-1.7f32, 1.6f32), (-1.7, -1.6), (1.7, 1.6), (1.7, -1.6)] { b.join(thrust[(z > 0.0) as usize], pk[(z > 0.0) as usize][3].unwrap(), v(x, -8.75, z + z.signum() * 0.9)); }
    let floor = b.bx("Deck plate", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, -8.38, 0.0), v(2.0, 0.05, 2.2));
    b.join(floor, p1, v(1.5, -7.6, 0.6));
    b.join(floor, p1, v(-1.5, -7.6, -0.6));
    let y0 = -8.33;
    let bank = |b: &mut Builder, z: f32| { let i = b.bx("Battery bank", Style::Battery, Bay::Workshop, Mat::Dark, c(0x3f5a4c), v(1.45, y0 + 0.7, z), v(0.45, 0.68, 0.62)); b.role(i, Role::Source); b.join(i, floor, v(0.4, y0 + 0.3, z)); i };
    let banks = [bank(&mut b, -1.5), bank(&mut b, 0.7)];
    let brk = b.bx("Furnace breaker", Style::Breaker, Bay::Workshop, Mat::Paint, ochre, v(1.24, y0 + 0.75, -0.4), v(0.22, 0.75, 0.4));
    b.label(brk, "FURNACE");
    b.role(brk, Role::Breaker);
    b.join(brk, floor, v(0.4, y0 + 0.3, -0.4));
    // two circuits: one for the furnace and pot, one for the hot top, so that either can be cut dead alone
    let brk2 = b.bx("Hot top breaker", Style::Breaker, Bay::Workshop, Mat::Paint, ochre, v(1.24, y0 + 0.75, 1.74), v(0.22, 0.75, 0.38));
    b.label(brk2, "HOT TOP");
    b.role(brk2, Role::Breaker);
    b.join(brk2, floor, v(0.4, y0 + 0.3, 1.65));
    b.join_as(banks[0], brk, v(1.2, y0 + 2.2, -0.65), Kind::Plug, Line::Power);
    b.join_as(banks[1], brk2, v(1.2, y0 + 2.2, 1.4), Kind::Plug, Line::Power);
    let gen = b.bx("Generator", Style::Pump, Bay::Workshop, Mat::Paint, oxide, v(-1.25, y0 + 0.7, -1.2), v(0.62, 0.7, 0.85));
    b.join(gen, floor, v(0.2, y0 + 0.3, -1.2));
    let pump = b.bx("Argon pump", Style::Pump, Bay::Workshop, Mat::Paint, slate, v(-1.35, y0 + 0.5, 0.75), v(0.5, 0.5, 0.6));
    b.join(pump, floor, v(-0.2, y0 + 0.3, 0.75));
    let br = b.crate_("Lining bricks", c(0xa9774f), v(-1.5, y0 + 0.3, 1.78), v(0.42, 0.3, 0.34));
    b.join(br, floor, v(-0.4, y0 + 0.3, 1.78));

    // argon tanks in front, radiators to the sides
    for x in [-1.0f32, 1.0] {
        let t = b.rod("Argon tank", Style::Tank, Bay::Workshop, Mat::Paint, bone, v(x * 1.15, -8.5, -3.5), v(x * 1.15, -5.3, -3.5), 0.78, 0.78);
        b.parts[t].value *= 0.4;
        for y in [-7.9f32, -5.9] {
            let s = b.bx("Tank saddle", Style::Cradle, Bay::Press, Mat::Paint, iron, v(x * 1.15, y, -2.6), v(0.4, 0.12, 0.12));
            b.join(s, p0, v(x * 0.4, y + 0.5, -2.5));
            b.join(t, s, v(x * 0.4, y + 0.4, -2.8));
        }
        for z in [-1.35f32, 1.35] {
            let r = b.bx("Radiator", Style::Radiator, Bay::Press, Mat::Dark, ink, v(x * 4.1, -6.95, z * 1.6), v(1.55, 1.6, 0.06));
            let side = pk[(z > 0.0) as usize][if x > 0.0 { 1 } else { 5 }].unwrap();
            for y in [-6.0f32, -7.9] { b.join(r, side, v(x * 2.7, y, z * 1.6 - z.signum() * 0.4)); }
        }
    }

    // ---- open frame: three square levels on four posts ----
    let k = 2.15f32;
    let mut level = vec![];
    for y in [-5.04f32, 0.6, 6.55] {
        let mut l = vec![];
        for s in [-1.0f32, 1.0] { l.push(b.bx("Ring beam", Style::Beam, Bay::Press, Mat::Paint, oxide, v(0.0, y, s * k), v(k + 0.15, 0.14, 0.15))); }
        for s in [-1.0f32, 1.0] { l.push(b.bx("Ring beam", Style::Beam, Bay::Press, Mat::Paint, oxide, v(s * k, y, 0.0), v(0.15, 0.14, k - 0.17))); }
        for (i, x) in [(2usize, -1.0f32), (3, 1.0)] { for (j, z) in [(0usize, -1.0f32), (1, 1.0)] { b.join(l[i], l[j], v(x * 2.7, y, z * 1.98)); } }
        level.push(l);
    }
    for (i, z) in [(0usize, -1.0f32), (1, 1.0)] { for x in [-1.2f32, 1.2] { b.join(level[0][i], pk[i][7].unwrap(), v(x, -4.9, z * 1.4)); } }
    let mut posts = vec![];
    for (n, (y0, y1)) in [(-4.88f32, 0.44f32), (0.76, 6.39)].into_iter().enumerate() {
        for x in [-1.0f32, 1.0] { for (j, z) in [(0usize, -1.0f32), (1, 1.0)] {
            let p = b.bx("Frame post", Style::Beam, Bay::Press, Mat::Paint, if n == 0 { iron } else { oxide }, v(x * k, (y0 + y1) * 0.5, z * k), v(0.15, (y1 - y0) * 0.5, 0.15));
            b.join(p, level[n][j], v(x * k, y0 + 0.1, z * 2.9));
            b.join(p, level[n + 1][j], v(x * k, y1 - 0.1, z * 2.9));
            posts.push(p);
        } }
    }
    let post = |n: usize, x: f32, z: f32| posts[n * 4 + if x > 0.0 { 2 } else { 0 } + if z > 0.0 { 1 } else { 0 }];
    for x in [-1.0f32, 1.0] { for z in [-1.0f32, 1.0] {
        let kn = b.beam("Knee brace", Style::Beam, Bay::Press, Mat::Paint, iron, v(x * k, 5.35, z * 1.95), v(x * k, 6.35, z * 1.2), 0.09, 0.09);
        b.join(kn, post(1, x, z), v(x * 2.6, 5.4, z * 1.8));
        b.join(kn, level[2][if x > 0.0 { 3 } else { 2 }], v(x * 2.6, 6.2, z * 1.1));
    } }

    // ---- furnace ----
    let mut fb = vec![];
    for z in [-0.55f32, 0.55] {
        let f = b.bx("Furnace bearer", Style::Beam, Bay::Press, Mat::Paint, iron, v(0.0, 0.6, z), v(1.98, 0.14, 0.14));
        for x in [-1.0f32, 1.0] { b.join(f, level[1][if x > 0.0 { 3 } else { 2 }], v(x * 1.9, 0.3, z + z.signum() * 0.5)); }
        fb.push(f);
    }
    let cradle = b.bx("Furnace cradle", Style::Cradle, Bay::Press, Mat::Dark, ink, v(0.0, 0.87, 0.0), v(1.15, 0.12, 1.15));
    // a hole in the middle for the runner is left out of the shape: the runner starts under it
    for (f, z) in [(fb[0], -1.0f32), (fb[1], 1.0)] { for x in [-0.9f32, 0.9] { b.join(cradle, f, v(x, 0.7, z * 1.5)); } }
    let fur = b.part("Furnace", Style::Furnace, Bay::Workshop, Mat::Dark, iron, drum(0.9, 1.6), v(0.0, 2.6, 0.0), QI);
    b.role(fur, Role::Vessel);
    for x in [-1.0f32, 1.0] { b.join(fur, cradle, v(x * 0.4, 1.1, 1.5)); b.join(fur, cradle, v(x * 0.4, 1.1, -1.5)); }
    let lid = b.part("Furnace lid", Style::Cradle, Bay::Press, Mat::Dark, ink, vec![Prim::new(Form::Cone(1.12, 0.8), v(1.12, 1.12, 0.17))], v(0.0, 4.39, 0.0), Q::frame(Y, Z));
    for z in [-1.0f32, 1.0] { b.join(lid, fur, v(0.45, 4.3, z * 1.5)); }
    let mut coil = vec![];
    for y in [1.4f32, 2.6, 3.8] {
        let hs: Vec<usize> = [-1.0f32, 1.0].iter().map(|&s| { let i = b.part("Furnace winding", Style::Winding, Bay::Workshop, Mat::Copper, copper, band(0.93, 0.13, 0.29, s), v(0.0, y, 0.0), QI); b.role(i, Role::Wire); i }).collect();
        for z in [-1.0f32, 1.0] { b.join_as(hs[0], hs[1], v(0.0, y, z * 1.8), Kind::Plug, Line::Power); }
        coil.push(hs);
    }
    // tie rods at the corners squeeze lid and cradle together
    for x in [-1.0f32, 1.0] { for z in [-1.0f32, 1.0] {
        let (rx, rz) = (x * 0.93, z * 0.93);
        let t = b.rod("Tie rod", Style::Mast, Bay::Press, Mat::Steel, steel, v(rx, 1.0, rz), v(rx, 4.95, rz), 0.075, 0.075);
        b.join(t, cradle, v(x * 1.6, 1.1, z * 1.6));
        for (n, hs) in coil.iter().enumerate() { if n != 1 { b.join(t, hs[(x > 0.0) as usize], v(rx + x * 0.5, 1.4 + 1.2 * n as f32, rz + z * 0.5)); } }
        // the yoke arm that reaches the lid
        let y = b.beam("Yoke arm", Style::Beam, Bay::Press, Mat::Paint, iron, v(rx * 0.42, 4.64, rz * 0.42), v(rx * 1.12, 4.64, rz * 1.12), 0.1, 0.075);
        b.join(y, lid, v(x * 0.7, 4.8, z * 0.2));
        b.join(t, y, v(x * 1.5, 4.9, z * 1.5));
    } }

    // ---- moulds round the furnace, one a side ----
    let (pig, blk) = (v(0.76, 0.6, 0.32), v(0.52, 0.52, 0.54));
    let stand = |b: &mut Builder, m: usize, at: V3, top: f32, l: usize| -> usize {
        let s = b.beam("Mould stand", Style::Beam, Bay::Press, Mat::Paint, iron, v(at.x, at.y + 0.75, at.z), v(at.x, top - 0.01, at.z), 0.13, 0.1);
        let side = v(-at.z, 0.0, at.x).norm();
        b.join(s, l, v(at.x, at.y + 0.8, at.z) + side * 0.6);
        b.join(s, m, v(at.x, top, at.z) + side * 0.7);
        s
    };
    let far = 1.92f32;
    let front = mould(&mut b, "Pig mould", v(0.0, 2.0, -far), Z, pig, sand);
    stand(&mut b, front, v(0.0, 0.0, -far - 0.2), 1.6, level[1][0]);
    let right = mould(&mut b, "Pig mould", v(far, 2.0, 0.0), -X, pig, sand);
    stand(&mut b, right, v(far + 0.2, 0.0, 0.0), 1.6, level[1][3]);
    let back = mould(&mut b, "Block mould", v(0.0, 3.2, far), -Z, blk, sand);
    stand(&mut b, back, v(0.0, 0.0, far + 0.25), 2.84, level[1][1]);
    let left = mould(&mut b, "Block mould", v(-far, 3.2, 0.0), X, blk, sand);
    stand(&mut b, left, v(-far - 0.25, 0.0, 0.0), 2.84, level[1][2]);
    // the slag pan hangs across the line to the left mould
    let arm = |z: f32| { let (p, q) = (v(0.0, 0.42, z * 0.55), v(-0.56, 0.62, z * 1.98)); Prim::new(Form::Box, v(0.05, 0.05, (q - p).len() * 0.5)).at((p + q) * 0.5, Q::frame(q - p, Y)) };
    let pan = b.part("Slag pan", Style::Mould, Bay::Press, Mat::Rust, oxide, vec![Prim::new(Form::Box, v(0.1, 0.45, 0.6)), arm(-1.0), arm(1.0)], v(-1.5, 3.2, 0.0), QI);
    for z in [-1.0f32, 1.0] { b.join(pan, post(1, -1.0, z), v(-1.6, 4.3, z * 1.7)); }

    // ---- charge chute from the skip head to the lid ----
    let head = b.bx("Skip head", Style::Pylon, Bay::Press, Mat::Paint, ochre, v(-2.85, 6.55, 0.0), v(0.52, 0.42, 0.7));
    for z in [-1.0f32, 1.0] { b.join(head, level[2][2], v(-2.4, 7.1, z * 0.55)); }
    let (ca, cb) = (v(-2.27, 6.1, 0.0), v(-0.75, 4.98, 0.0));
    let cq = Q::frame(cb - ca, Y);
    let cl = (cb - ca).len() * 0.5;
    let chute = b.part("Charge chute", Style::Deck, Bay::Press, Mat::Steel, steel, vec![Prim::new(Form::Box, v(0.4, 0.035, cl)), Prim::new(Form::Box, v(0.03, 0.16, cl)).at(v(0.4, 0.16, 0.0), QI), Prim::new(Form::Box, v(0.03, 0.16, cl)).at(v(-0.4, 0.16, 0.0), QI)], (ca + cb) * 0.5, cq);
    b.join(chute, head, v(-2.3, 5.9, 0.7));
    b.join(chute, head, v(-2.3, 5.9, -0.7));

    // ---- holding pot, hung under the bearers ----
    let py = -0.62f32;
    let pot = b.part("Holding pot", Style::Furnace, Bay::Workshop, Mat::Dark, iron, drum(0.75, 0.6), v(0.0, py, 0.0), QI);
    b.role(pot, Role::Vessel);
    for x in [-1.0f32, 1.0] {
        let h = b.bx("Pot hanger", Style::Cradle, Bay::Press, Mat::Paint, oxide, v(x * 0.84, -0.36, 0.0), v(0.08, 0.8, 0.62));
        for (f, z) in [(fb[0], -1.0f32), (fb[1], 1.0)] { b.join(h, f, v(x * 1.3, 0.4, z * 0.55)); }
        b.join(pot, h, v(x * 0.86, -0.1, 0.9));
        b.join(pot, h, v(x * 0.86, -0.1, -0.9));
    }
    let ph: Vec<usize> = [1.0f32, -1.0].iter().map(|&s| {
        // the pot's winding stops short of the hangers, front and back halves
        let i = b.part("Pot winding", Style::Winding, Bay::Workshop, Mat::Copper, copper, band(0.78, 0.13, 0.2, s).into_iter().map(|mut p| { p.pos = Q::axis(Y, std::f32::consts::FRAC_PI_2).rot(p.pos); p.rot = Q::axis(Y, std::f32::consts::FRAC_PI_2).mul(p.rot); p }).filter(|p| p.pos.x.abs() < 0.72).collect(), v(0.0, py - 0.36, 0.0), QI);
        b.role(i, Role::Wire);
        i
    }).collect();
    let runner = b.rod("Runner", Style::Pipe, Bay::Workshop, Mat::Steel, steel, v(0.0, 0.74, 0.0), v(0.0, 0.42, 0.0), 0.2, 0.2);
    b.join_as(runner, cradle, v(0.0, 0.6, 0.6), Kind::Collar, Line::None);
    let gate = b.bx("Slide gate", Style::Valve, Bay::Workshop, Mat::Paint, ochre, v(0.0, 0.2, 0.0), v(0.34, 0.2, 0.34));
    b.join_as(gate, runner, v(0.0, 0.5, -0.8), Kind::Collar, Line::None);
    b.join_as(gate, pot, v(0.0, 0.1, 0.9), Kind::Collar, Line::None);

    let hang = |b: &mut Builder, m: usize, z: f32| {
        let s = b.beam("Mould hanger", Style::Beam, Bay::Press, Mat::Paint, iron, v(0.0, 0.45, z), v(0.0, 0.08, z), 0.13, 0.1);
        let l = level[1][(z > 0.0) as usize];
        b.join(s, l, v(0.6, 0.4, z));
        b.join(s, m, v(0.6, 0.0, z));
    };
    let jet = py + 0.2;
    let pb = mould(&mut b, "Pig mould", v(0.0, jet, far), -Z, v(0.76, 0.6, 0.32), sand);
    hang(&mut b, pb, far + 0.2);
    let pf = mould(&mut b, "Pig mould", v(0.0, jet, -far), Z, v(0.76, 0.6, 0.32), sand);
    hang(&mut b, pf, -far - 0.2);
    let sarm = |x: f32| { let (p, q) = (v(x * 0.6, 0.42, 0.0), v(x * 0.75, 0.88, -0.65)); Prim::new(Form::Box, v(0.045, 0.045, (q - p).len() * 0.5)).at((p + q) * 0.5, Q::frame(q - p, Y)) };
    let scr = b.part("Splash screen", Style::Mould, Bay::Press, Mat::Steel, steel, vec![Prim::new(Form::Box, v(0.66, 0.44, 0.04)), sarm(-1.0), sarm(1.0)], v(0.0, jet, -1.28), QI);
    for x in [-1.0f32, 1.0] { b.join(scr, level[1][0], v(x * 0.9, 0.3, -1.7)); }

    // ---- power: up a front corner, across to the furnace, and a branch to the pot ----
    let (cx, cz) = (1.8f32, -1.8f32);
    let w0 = b.run("Power run", Role::Wire, &[v(1.45, y0 + 1.58, -0.4), v(1.45, -5.8, -0.9), v(1.45, -5.42, cz)], 0.07, wt);
    b.join_as(w0, brk, v(0.8, y0 + 1.9, -0.4), Kind::Plug, Line::Power);
    let w1 = b.run("Power run", Role::Wire, &[v(1.45, -5.12, cz), v(cx, -4.75, cz), v(cx, -0.5, cz)], 0.07, wt);
    b.join_as(w1, w0, v(1.45, -5.27, cz - 0.6), Kind::Plug, Line::Power);
    b.join(w1, post(0, 1.0, -1.0), v(1.5, -3.0, -2.4));
    let w2 = b.run("Power run", Role::Wire, &[v(cx, -0.3, cz), v(cx, 0.95, cz), v(1.24, 1.4, -0.5)], 0.07, wt);
    b.join_as(w2, w1, v(1.4, -0.4, -2.3), Kind::Plug, Line::Power);
    b.join_as(w2, coil[0][1], v(1.5, 1.7, -0.5), Kind::Plug, Line::Power);
    // the pot's own supply: a stack of bare copper bars as high as the mouth of the mould behind it
    let (fa, fb_) = (v(-0.58, jet - 0.3, -1.6), v(-0.6, py - 0.36, -0.98));
    let mid = v(0.5, jet, -1.62);
    let feed = b.part("Pot feeder", Style::Winding, Bay::Workshop, Mat::Copper, copper, vec![Prim::new(Form::Box, v(1.17, 0.4, 0.045)).at(ZERO, Q::frame(-Z, Y)), Prim::new(Form::Box, v(0.09, 0.05, (fb_ - fa).len() * 0.5)).at((fa + fb_) * 0.5 - mid, Q::frame(fb_ - fa, Y))], mid, QI);
    b.role(feed, Role::Wire);
    b.join_as(feed, w1, v(1.5, jet + 0.6, -1.7), Kind::Plug, Line::Power);
    b.join_as(feed, ph[0], v(-1.1, py - 0.4, -1.3), Kind::Plug, Line::Power);
    b.join(feed, pf, v(0.55, jet - 0.2, -1.8));
    for n in 0..2 {
        let y = 2.0 + 1.2 * n as f32;
        let j = b.run("Bus bar", Role::Wire, &[v(1.17, y - 0.36, -0.35), v(1.17, y + 0.36, -0.35)], 0.05, copper);
        for (hs, s) in [(&coil[n], -1.0f32), (&coil[n + 1], 1.0)] { b.join_as(j, hs[1], v(1.5, y + 0.38 * s, -0.75), Kind::Plug, Line::Power); }
    }
    // front and back halves of the pot winding are bridged under the pot
    let br = b.run("Bus bar", Role::Wire, &[v(-0.36, py - 0.66, -0.8), v(-0.36, py - 0.7, 0.8)], 0.05, copper);
    b.join_as(br, ph[0], v(-0.4, py - 0.9, -1.2), Kind::Plug, Line::Power);
    b.join_as(br, ph[1], v(-0.4, py - 0.9, 1.2), Kind::Plug, Line::Power);

    // ---- the bell mould under the pot, a new bell in it, and the hot top over it ----
    let bell = b.bell("New bell", v(0.0, -3.12, 0.0), v(0.0, -5.0, 0.0), 0.34, 0.82);
    b.parts[bell].value *= 4.0;
    let mut flask = vec![];
    for s in [-1.0f32, 1.0] {
        let t = 0.06;
        let p = vec![
            Prim::new(Form::Box, v(t, 0.9, 1.0)).at(v(s * 0.5, 0.0, 0.0), QI),
            Prim::new(Form::Box, v(0.46, 0.9, t)).at(v(0.0, 0.0, 0.94), QI),
            Prim::new(Form::Box, v(0.46, 0.9, t)).at(v(0.0, 0.0, -0.94), QI),
            Prim::new(Form::Box, v(0.24, t, 0.9)).at(v(s * 0.24, 0.84, 0.0), QI),
            // feet down to the plant roof
            Prim::new(Form::Box, v(0.1, 0.15, 0.12)).at(v(s * 0.44, -1.04, 0.7), QI),
            Prim::new(Form::Box, v(0.1, 0.15, 0.12)).at(v(s * 0.44, -1.04, -0.7), QI),
        ];
        let f = b.part("Bell mould", Style::Mould, Bay::Press, Mat::Dark, sand, p, v(s * 0.49, -4.1 + 0.09, 0.0), QI);
        let side = pk[1][7].unwrap();
        b.join(f, side, v(s * 1.3, -5.0, 0.7));
        b.join(f, pk[0][7].unwrap(), v(s * 1.3, -5.0, -0.7));
        flask.push(f);
    }
    for z in [-1.0f32, 1.0] { b.join(flask[0], flask[1], v(0.0, -3.6, z * 1.6)); }
    b.join(bell, pk[0][7].unwrap(), v(0.0, -5.0, -0.88));
    // a heated reservoir that feeds the bell while it shrinks. Its winding covers the sides, front half and back half;
    // only the top is bare
    let ty = -2.47f32;
    let fh = b.part("Hot top", Style::Furnace, Bay::Workshop, Mat::Dark, iron, drum(0.68, 0.6), v(0.0, ty, 0.0), QI);
    b.role(fh, Role::Vessel);
    for z in [-1.0f32, 1.0] { b.join(fh, flask[0], v(-0.35, -3.0, z * 1.1)); b.join(fh, flask[1], v(0.35, -3.0, z * 1.1)); }
    let hw: Vec<usize> = [-1.0f32, 1.0].iter().map(|&s| {
        let mut p = band(0.73, 0.11, 0.53, s);
        // a strip over each joint: no gap to pour through
        if s < 0.0 { for z in [-1.0f32, 1.0] { p.push(Prim::new(Form::Box, v(0.05, 0.53, 0.012)).at(v(0.0, 0.0, z * 0.854), QI)); } }
        let i = b.part("Hot top winding", Style::Winding, Bay::Workshop, Mat::Copper, copper, p, v(0.0, ty + 0.06, 0.0), Q::axis(Y, -std::f32::consts::FRAC_PI_2)); b.role(i, Role::Wire); i }).collect();
    for x in [-1.0f32, 1.0] { b.join_as(hw[0], hw[1], v(x * 1.6, ty + 0.1, 0.0), Kind::Plug, Line::Power); }
    let r0 = b.run("Power run", Role::Wire, &[v(1.45, y0 + 1.58, 1.65), v(1.45, -5.8, 1.7), v(1.45, -5.42, 1.8)], 0.07, wt);
    b.join_as(r0, brk2, v(0.8, y0 + 1.9, 1.65), Kind::Plug, Line::Power);
    let r1 = b.run("Power run", Role::Wire, &[v(1.45, -5.12, 1.8), v(cx, -4.75, 1.8), v(cx, -2.75, 1.8)], 0.07, wt);
    b.join_as(r1, r0, v(1.45, -5.27, 2.4), Kind::Plug, Line::Power);
    b.join(r1, post(0, 1.0, 1.0), v(1.5, -4.0, 2.4));
    let r2 = b.run("Power run", Role::Wire, &[v(cx, -2.55, 1.8), v(1.4, -2.35, 1.35), v(0.72, -2.3, 0.72)], 0.07, wt);
    b.join_as(r2, r1, v(1.4, -2.65, 2.3), Kind::Plug, Line::Power);
    b.join_as(r2, hw[1], v(0.9, -1.9, 0.6), Kind::Plug, Line::Power);
    // one mould each side of it, and two hung mouth down from the heat shield, eight metres straight up
    for x in [-1.0f32, 1.0] {
        let m = mould(&mut b, "Pig mould", v(x * far, ty + 0.12, 0.0), X * -x, pig, sand);
        let s = stand(&mut b, m, v(x * (far + 0.2), -5.64, 0.0), ty - 0.28, level[0][if x > 0.0 { 3 } else { 2 }]);
        // the winding hangs on its own strap under the mould, so it comes off without touching the vessel's clamps
        let t = b.beam("Winding strap", Style::Beam, Bay::Press, Mat::Paint, iron, v(x * 0.88, ty - 0.39, 0.0), v(x * (far + 0.04), ty - 0.39, 0.0), 0.09, 0.05);
        b.join(t, hw[(x > 0.0) as usize], v(x * 1.05, ty - 0.2, x * 0.5));
        b.join(t, s, v(x * 1.8, ty - 0.6, 0.5));
    }
    let sky: Vec<usize> = [-1.0f32, 1.0].iter().map(|&x| mould(&mut b, "Ceiling mould", v(x * 0.48, 6.25, 0.0), -Y, pig, sand)).collect();
    b.join(bell, fh, v(0.0, -3.1, 0.0));

    // the metal itself: a bath inside the lining
    let bath = |r: f32, h: f32| { let a = std::f32::consts::PI * r * r; (a * h, 2.0 * a + std::f32::consts::TAU * r * h) };
    let (fv, fs) = bath(0.42, 1.05);
    b.melts.push(Melt::vessel(fur, 100.0, fv, fs, coil.concat()));
    let (pv, pa) = bath(0.5, 0.37);
    b.melts.push(Melt::vessel(pot, 50.0, pv, pa, ph.clone()));
    let (hv, ha) = bath(0.48, 0.9);
    b.melts.push(Melt::vessel(fh, 100.0, hv, ha, hw.clone()));

    // ---- skip track up the left side ----
    let (ta, tb) = (v(-6.3, -8.6, 0.0), v(-3.56, 6.75, 0.0));
    let mut track = vec![];
    for i in 0..3 {
        let (p, q) = (ta.lerp(tb, i as f32 / 3.0), ta.lerp(tb, (i + 1) as f32 / 3.0));
        let d = (q - p).norm() * 0.02;
        let t = b.beam("Skip track", Style::Track, Bay::Press, Mat::Paint, ochre, p + d, q - d, 0.5, 0.17);
        if i > 0 { let l = track[i - 1]; for z in [-1.0f32, 1.0] { b.join(t, l, p + v(-0.7, 0.0, z * 0.42)); } }
        track.push(t);
    }
    b.join(track[2], head, v(-3.4, 6.4, 0.9));
    b.join(track[2], head, v(-3.4, 6.4, -0.9));
    let along = |y: f32| { let t = (y - ta.y) / (tb.y - ta.y); ta.lerp(tb, t) };
    for (y, l, t) in [(0.6f32, 1usize, 1usize), (-5.04, 0, 0)] {
        let x = along(y).x + 0.24;
        for z in [-0.35f32, 0.35] {
            let s = b.beam("Track strut", Style::Truss, Bay::Press, Mat::Paint, iron, v(-k - 0.17, y, z), v(x, y, z), 0.08, 0.08);
            b.join(s, level[l][2], v(-2.5, y + 0.5, z * 2.0));
            b.join(s, track[t], v(x - 0.1, y + 0.6, z * 1.6));
        }
    }
    let foot = b.bx("Shears", Style::Pylon, Bay::Workshop, Mat::Paint, oxide, v(-5.55, -9.0, 0.0), v(1.05, 0.38, 0.75));
    b.join(foot, track[0], v(-6.3, -8.4, 0.9));
    b.join(foot, track[0], v(-6.3, -8.4, -0.9));
    for z in [-1.0f32, 1.0] {
        let s = b.beam("Track strut", Style::Truss, Bay::Press, Mat::Paint, iron, v(-4.4, -8.78, z * 0.6), v(-3.0, -8.85, z * 1.46), 0.1, 0.1);
        b.join(s, foot, v(-4.7, -8.4, z * 1.0));
        b.join(s, thrust[(z > 0.0) as usize], v(-2.9, -8.5, z * 1.5));
    }
    // the car rides the upper face of the track
    let sq = Q::frame(tb - ta, X);
    let cp = along(-2.6) + sq.rot(Y) * -0.62;
    let car = b.part("Skip car", Style::Mould, Bay::Press, Mat::Rust, oxide, vec![Prim::new(Form::Box, v(0.45, 0.05, 0.6)).at(v(0.0, 0.36, 0.0), QI), Prim::new(Form::Box, v(0.05, 0.36, 0.6)).at(v(0.42, -0.02, 0.0), QI), Prim::new(Form::Box, v(0.05, 0.36, 0.6)).at(v(-0.42, -0.02, 0.0), QI), Prim::new(Form::Box, v(0.37, 0.36, 0.05)).at(v(0.0, -0.02, -0.55), QI)], cp, sq);
    b.join(car, track[1], cp + sq.rot(v(0.9, 0.4, 0.0)));
    let scrap = b.part("Bell scrap", Style::Pod, Bay::Workshop, Mat::Copper, copper, vec![Prim::new(Form::Box, v(0.3, 0.22, 0.36))], cp + sq.rot(v(0.0, 0.05, 0.02)), sq);
    b.join(scrap, car, cp + sq.rot(v(0.38, -0.5, 0.0)));

    // ---- hoist rail down the right side, with a finished bell on it ----
    let rx = 3.75f32;
    let rail = b.bx("Hoist rail", Style::Beam, Bay::Press, Mat::Paint, ochre, v(rx, 0.75, 0.0), v(0.17, 5.95, 0.2));
    for (l, y) in [(0usize, -5.04f32), (1, 0.6), (2, 6.55)] {
        let a = b.bx("Hoist arm", Style::Beam, Bay::Press, Mat::Paint, iron, v((k + 0.15 + rx - 0.17) * 0.5, y, 0.0), v((rx - 0.17 - k - 0.15) * 0.5 - 0.01, 0.13, 0.16));
        b.join(a, level[l][3], v(2.4, y + 0.1, 0.8));
        b.join(a, rail, v(3.5, y + 0.1, 0.8));
    }
    let trol = b.bx("Hoist trolley", Style::Winch, Bay::Workshop, Mat::Dark, slate, v(rx + 0.5, -1.4, 0.0), v(0.32, 0.4, 0.42));
    b.join(trol, rail, v(rx + 0.2, -0.8, 0.5));
    b.join(trol, rail, v(rx + 0.2, -2.0, -0.5));
    let hook = b.rod("Hoist hook", Style::Mast, Bay::Workshop, Mat::Steel, steel, v(rx + 0.98, -1.81, 0.0), v(rx + 0.98, -2.5, 0.0), 0.09, 0.07);
    let jib = b.bx("Hoist jib", Style::Beam, Bay::Press, Mat::Paint, ochre, v(rx + 0.95, -1.7, 0.0), v(0.12, 0.1, 0.12));
    b.join(jib, trol, v(rx + 0.8, -1.2, 0.3));
    b.join(hook, jib, v(rx + 1.4, -1.8, 0.0));
    let fin = b.bell("New bell", v(rx + 0.98, -2.52, 0.0), v(rx + 0.98, -4.3, 0.0), 0.34, 0.86);
    b.parts[fin].value *= 4.0;
    b.join(fin, hook, v(rx + 1.4, -2.5, 0.0));

    // ---- heat shield and crew house ----
    let mut shield = vec![];
    for x in [-1.0f32, 1.0] {
        let s = b.bx("Heat shield", Style::Deck, Bay::Press, Mat::Steel, steel, v(x * 1.2, 6.76, 0.0), v(1.18, 0.06, 2.45));
        for z in [-1.0f32, 1.0] { b.join(s, level[2][(z > 0.0) as usize], v(x * 1.2, 6.6, z * 2.8)); }
        for z in [-0.75f32, 0.75] { b.join(sky[(x > 0.0) as usize], s, v(x * 0.6, 6.5, z)); }
        shield.push(s);
    }
    let hs = [Station(-2.6, 2.5, 1.55, 8.5), Station(0.0, 2.5, 1.55, 8.5), Station(2.6, 2.5, 1.55, 8.5)];
    let (d_cab, d_st) = ((0.0f32, 0.6f32, 7.35f32, 9.25f32), (-0.9f32, 0.65f32, 7.3f32, 9.45f32));
    let h0 = b.bulkhead("Bulkhead", hs[0], &o, 0.0, 0.14, bone, Some(d_cab));
    let h1 = b.ring(hs[1], &o, 0.15, slate);
    let h2 = b.bulkhead("Stern plate", hs[2], &o, 0.0, 0.16, bone, Some(d_st));
    b.parts[h0].rooms = [house, cab];
    b.parts[h2].rooms = [house, NOROOM];
    let hk = b.loft(&hs, &o, &[h0, h1, h2], &[house, house], |s, i| match (s, i) {
        (_, 7) => skin("Roof plate", slate),
        (_, 3) => skin("Belly plate", ink),
        // the name runs over both plates of a side, clear of the clamps between them
        (_, 1 | 5) => Some(Skin { label: if (s == 0) == (i == 5) { "HYMN OF THE" } else { "POURED BELL" }, ..skin("Side plate", if (s == 0) == (i == 1) { bone } else { oxide }).unwrap() }),
        _ => skin("Shoulder plate", bone),
    });
    for (n, z) in [(0usize, -1.0f32), (1, 1.0)] { for (m, x) in [(0usize, -1.0f32), (1, 1.0)] { b.join(shield[m], hk[n][3].unwrap(), v(x * 2.6, 6.9, z * 1.3)); } }
    let cs = [Station(-4.8, 1.25, 0.95, 8.25), Station(-2.67, 1.7, 1.28, 8.25)];
    let co = chamfered(0.72, 0.6);
    let c0 = b.ring(cs[0], &co, 0.0, ochre);
    let c1 = b.ring(Station(-2.82, 1.7, 1.28, 8.25), &co, 0.15, ochre);
    for x in [-1.0f32, 1.0] { b.join(c1, h0, v(x * 1.9, 8.2, -2.9)); }
    b.join(c1, h0, v(0.0, 9.8, -2.9));
    let _ck = b.loft(&cs, &co, &[c0, c1], &[cab], |_, i| match i { 7 => skin("Cab roof", ochre), 3 | 1 | 5 | 0 | 6 => glazed("Cab window"), _ => skin("Cab lower side", ochre) });
    let nose = b.panel(glazed("Nose window").unwrap(), [v(-0.98, 7.42, -4.95), v(0.98, 7.42, -4.95), v(0.98, 9.08, -4.95), v(-0.98, 9.08, -4.95)], -Z, 0.1, 0.0);
    b.parts[nose].rooms = [cab, NOROOM];
    for y in [-1.0f32, 1.0] { let j = b.join_as(nose, c0, v(0.0, 8.25 + y * 0.9, -5.2), Kind::Weld, Line::None); b.joints[j].seal = true; }
    let dc = b.door("Cab door", h0, d_cab, 1.0, 1.0, [house, cab], ochre);
    let ds = b.door("Stern door", h2, d_st, 1.0, 1.0, [house, NOROOM], ochre);
    b.label(ds, "KEEP CLEAR");
    let _ = dc;
    // floors
    let hf = b.bx("Deck plate", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, 7.2, 0.0), v(2.0, 0.05, 2.45));
    b.join(hf, h1, v(1.6, 7.7, 0.6));
    b.join(hf, h1, v(-1.6, 7.7, -0.6));
    // ---- crew house ----
    let f0 = 7.25;
    for x in [-1.0f32, 1.0] {
        let bk = b.bx("Crew bunk", Style::Bunk, Bay::Workshop, Mat::Dark, oxide, v(x * 1.5, f0 + 0.34, -1.15), v(0.42, 0.34, 0.92));
        b.join(bk, hf, v(x * 0.6, f0 + 0.3, -1.15));
    }
    let tb_ = b.bx("Table", Style::Table, Bay::Workshop, Mat::Wood, c(0x7a5533), v(1.35, f0 + 0.42, 1.0), v(0.5, 0.42, 0.55));
    b.join(tb_, hf, v(0.4, f0 + 0.3, 1.0));
    let lk = b.bx("Suit locker", Style::Locker, Bay::Vault, Mat::Paint, ochre, v(-1.6, f0 + 0.85, 0.45), v(0.36, 0.85, 0.42));
    b.join(lk, hf, v(-0.7, f0 + 0.3, 0.45));
    let pat = b.crate_("Bell patterns", c(0x7a4a2b), v(-1.55, f0 + 0.32, 1.65), v(0.42, 0.32, 0.5));
    b.parts[pat].mat = Mat::Wood;
    b.join(pat, hf, v(-0.6, f0 + 0.3, 1.65));
    let scr2 = b.bx("Air scrubber", Style::Pump, Bay::Workshop, Mat::Paint, slate, v(1.3, 9.45, 2.05), v(0.6, 0.35, 0.36));
    b.join(scr2, h2, v(0.5, 9.0, 2.3));
    // ---- pour cab ----
    let desk = b.bx("Pour desk", Style::Console, Bay::Workshop, Mat::Dark, c(0x3f5a4c), v(-0.85, 7.72, -3.85), v(0.3, 0.42, 0.5));
    b.join(desk, _ck[0][4].unwrap(), v(-0.5, 7.3, -3.2));
    let seat = b.bx("Seat", Style::Seat, Bay::Workshop, Mat::Dark, oxide, v(0.9, 7.75, -3.5), v(0.28, 0.42, 0.3));
    b.join(seat, _ck[0][2].unwrap(), v(0.5, 7.3, -3.2));

    // ---- roof ----
    let wtk = b.rod("Water tank", Style::Tank, Bay::Workshop, Mat::Steel, steel, v(-1.1, 10.45, -1.7), v(-1.1, 10.45, 1.3), 0.38, 0.38);
    for z in [-1.0f32, 0.7] { b.join(wtk, hk[(z > 0.0) as usize][7].unwrap(), v(-0.4, 10.2, z)); }
    let wn = b.rod("Hoist winch", Style::Winch, Bay::Workshop, Mat::Dark, slate, v(1.55, 10.5, -0.9), v(1.55, 10.5, 0.7), 0.42, 0.42);
    b.join(wn, hk[0][7].unwrap(), v(0.9, 10.1, -0.6));
    b.join(wn, hk[1][7].unwrap(), v(0.9, 10.1, 0.5));
    let mast = b.rod("Radio mast", Style::Mast, Bay::Workshop, Mat::Steel, steel, v(0.3, 10.06, 1.7), v(0.3, 12.9, 1.7), 0.11, 0.05);
    b.join(mast, hk[1][7].unwrap(), v(0.8, 10.2, 1.7));

    // ---- ladder down the back, crew house to plant room ----
    for (ya, yb, l, u) in [(-5.6f32, 0.62f32, 0usize, 1usize), (0.68, 7.0, 1, 2)] {
        let la = b.bx("Ladder", Style::Ladder, Bay::Press, Mat::Paint, ochre, v(-1.25, (ya + yb) * 0.5, 2.62), v(0.3, (yb - ya) * 0.5, 0.3));
        for q in [l, u] { let y = [-5.04f32, 0.6, 6.55][q].clamp(ya + 0.25, yb - 0.25); b.join(la, level[q][1], v(-0.75, y + 0.1, 2.4)); }
    }

    // ---- vents ----
    for (p, s, room) in [(v(2.5, 7.65, -1.5), hk[0][1].unwrap(), house), (v(1.0, 9.62, -3.6), _ck[0][7].unwrap(), cab)] {
        let up = room == cab;
        let d = if up { Y } else { X };
        let p = if up { v(0.6, 0.0, -3.4) + Y * { let q = b.parts[s].pos; q.y + 0.08 } } else { p };
        let i = b.rod("Air valve", Style::Valve, Bay::Workshop, Mat::Paint, c(0x2f6fb0), p, p + d * 0.34, 0.2, 0.2);
        b.role(i, Role::AirValve);
        b.parts[i].rooms = [room, NOROOM];
        b.join(i, s, p + d * 0.2 + if up { X * 0.7 } else { Z * -0.7 });
    }

    // ---- lights ----
    let (warm, cold) = (v(1.0, 0.74, 0.45) * 4.5, v(0.65, 0.85, 1.0) * 4.0);
    let l = |b: &Builder, r: u8| (b.rooms[r as usize].lo, b.rooms[r as usize].hi);
    let (lo, hi) = l(&b, house);
    b.lamp(h1, v(0.0, 9.65, 0.1), v(0.0, -1.0, 0.2), warm, lo, hi);
    let (lo, hi) = l(&b, cab);
    b.lamp(c1, v(0.0, 9.2, -2.95), v(0.0, -0.8, -0.5), warm, lo, hi);
    let (lo, hi) = l(&b, plant);
    b.lamp(p1, v(0.0, -5.6, 0.1), v(0.0, -1.0, 0.2), cold, lo, hi);
    b.finish(UNRUNG, v(9.5, 3.5, -17.0))
}
