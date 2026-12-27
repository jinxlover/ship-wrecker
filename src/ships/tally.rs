//! Brass Tally, a customs cutter: a low open bow that takes in goods, a scanner mounted on the outside of the lock behind it,
//! a raised cabin and three slim engines in a row. The lock is worked inside the coils' reach; their breaker is past the air.
use super::*;

/// The hull section, the same shape at every frame: flat roof, flared shoulders, sides that fall in to a narrow belly.
fn launch() -> Outline { vec![(0.62, 1.0), (1.0, 0.25), (0.72, -0.6), (0.22, -1.0), (-0.22, -1.0), (-0.72, -0.6), (-1.0, 0.25), (-0.62, 1.0)] }

pub fn build(mut b: Builder) -> Ship {
    let (maroon, stone, brass, slate, ink, steel, copper, wood, grey) = (c(0x7d2c38), c(0xb5ae9c), c(0x8d7240), c(0x515a63), c(0x26292e), c(0x8c939a), c(0x9a5f3a), c(0x6d5238), c(0x6f767a));
    let o = launch();
    let st = [Station(-6.4, 2.1, 1.647, 0.157), Station(-4.6, 1.9, 1.49, 0.0), Station(-1.9, 1.9, 1.49, 0.0), Station(1.2, 1.9, 1.49, 0.0), Station(2.6, 2.6, 2.039, 0.549), Station(5.3, 2.35, 1.843, 0.353)];
    // where the outside of the hull is, for the things fixed to it
    let part = |z: f32| { let i = (0..4).find(|&i| z < st[i + 1].0).unwrap_or(4); (i, (z - st[i].0) / (st[i + 1].0 - st[i].0)) };
    let mixed = |z: f32, f: &dyn Fn(Station) -> f32| { let (i, t) = part(z); mix(f(st[i]), f(st[i + 1]), t) };
    let side = |z: f32, y: f32| { let (hh, cy) = (mixed(z, &|s| s.2), mixed(z, &|s| s.3)); mixed(z, &|s| s.1) * width(&launch(), (y - cy) / hh) };
    let top = |z: f32| mixed(z, &|s| s.2 + s.3);
    let bay = b.room("inspection bay", v(-1.75, -1.36, -4.5), v(1.75, 1.36, 1.12), 1.0);
    let cabin = b.room("duty cabin", v(-2.2, -1.36, 1.28), v(2.2, 2.35, 5.2), 1.0);

    // ---- frames ----
    let (d1, d2) = ((0.62f32, 0.6f32, -0.6f32, 1.0f32), (-0.62f32, 0.6f32, -0.6f32, 1.0f32));
    let lip = b.ring(st[0], &o, 0.15, slate);
    let w1 = b.bulkhead("Front wall", st[1], &o, 0.15, 0.16, stone, Some(d1));
    let f2 = b.ring(st[2], &o, 0.15, slate);
    let w3 = b.bulkhead("Cabin wall", st[3], &o, 0.1, 0.16, grey, Some(d2));
    let f4 = b.ring(st[4], &o, 0.15, slate);
    let stern = b.bulkhead("Stern plate", st[5], &o, 0.0, 0.16, stone, None);
    b.parts[w1].rooms = [bay, NOROOM];
    b.parts[w3].rooms = [bay, cabin];
    b.parts[stern].rooms = [cabin, NOROOM];
    let fr = [lip, w1, f2, w3, f4, stern];
    let sk = b.loft(&st, &o, &fr, &[NOROOM, bay, bay, cabin, cabin], |s, i| {
        let p = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });
        match (s, i) {
            (0, 1) | (0, 5) => p("Bow panel", maroon, "DUES 6"),
            (1, 1) | (1, 5) => Some(Skin { mat: Mat::Dark, ..skin("Scan panel", grey).unwrap() }),
            (2, 1) | (2, 5) => p("Side plate", maroon, "BRASS TALLY"),
            (3, 7) | (3, 0) | (3, 6) => glazed("Windscreen"),
            (4, 1) | (4, 5) => p("Side plate", maroon, "CUSTOMS"),
            (0, _) => skin("Bow panel", if i == 7 || i == 0 || i == 6 { stone } else { maroon }),
            (_, 3) => skin("Belly plate", ink),
            (_, 2) | (_, 4) => skin("Bilge plate", maroon),
            (_, 7) => skin("Roof plate", stone),
            (_, 1) | (_, 5) => skin("Side plate", maroon),
            _ => skin("Shoulder plate", stone),
        }
    });
    let front = b.door("Outer door", w1, d1, 1.0, -1.0, [bay, NOROOM], brass);
    let inner = b.door("Cabin door", w3, d2, 1.0, 1.0, [bay, cabin], brass);
    let _ = (front, inner);

    // ---- keel and floors ----
    let kb = |b: &mut Builder, z0: f32, z1: f32| b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Paint, ink, v(0.0, -0.96, (z0 + z1) * 0.5), v(0.24, 0.14, (z1 - z0) * 0.5));
    let (k0, keel, k2) = (kb(&mut b, -6.5, -4.7), kb(&mut b, -4.5, 1.1), kb(&mut b, 1.3, 5.2));
    b.parts[keel].anchor = true;
    for (k, f, z, s) in [(k0, lip, -6.0, 1.0f32), (k0, w1, -5.1, -1.0), (keel, w1, -4.1, 1.0), (keel, f2, -1.5, -1.0), (keel, w3, 0.7, 1.0), (k2, w3, 1.7, -1.0), (k2, f4, 2.3, -1.0), (k2, stern, 4.7, -1.0)] { b.join(k, f, v(0.8 * s, -0.9, z)); }
    let fl = |b: &mut Builder, name, tint, w: f32, z0: f32, z1: f32, th: f32| b.bx(name, Style::Deck, Bay::Press, Mat::Steel, tint, v(0.0, -0.8 + th, (z0 + z1) * 0.5), v(w, th, (z1 - z0) * 0.5));
    let dock = fl(&mut b, "Dock floor", slate, 1.1, -6.3, -4.72, 0.05);
    b.join(dock, lip, v(0.8, -0.2, -5.9));
    b.join(dock, w1, v(-0.6, -0.4, -5.2));
    let floor = fl(&mut b, "Bay floor", slate, 1.1, -4.48, -0.14, 0.05);
    b.join(floor, w1, v(-0.6, -0.4, -4.0));
    b.join(floor, f2, v(-0.8, -0.2, -1.4));
    // the safe half of the threshold is behind the shield, and the half in line with the door says to keep off it
    let half = |b: &mut Builder, name, word, tint, x: f32, w: f32| { let i = b.bx(name, Style::Deck, Bay::Press, Mat::Paint, tint, v(x, -0.73, 0.5), v(w, 0.07, 0.6)); b.label(i, word); i };
    let wait = half(&mut b, "Wait plate", "WAIT HERE", brass, 0.6, 0.5);
    let sill = half(&mut b, "Door plate", "KEEP CLEAR", maroon, -0.52, 0.58);
    b.join(wait, w3, v(0.6, -0.3, 0.6));
    b.join(sill, w3, v(-0.2, -0.3, 0.6));
    b.join(sill, floor, v(-0.8, -0.4, -0.2));
    b.join(wait, floor, v(0.95, -0.4, -0.2));
    let cf = fl(&mut b, "Cabin floor", slate, 1.4, 1.3, 5.2, 0.05);
    b.join(cf, w3, v(-0.6, -0.4, 1.9));
    b.join(cf, stern, v(0.0, -0.3, 4.6));

    // ---- the scanner: a bank of three coils on each side of the bay ----
    let boxes = |l: &[(V3, V3)], m: V3| l.iter().map(|(p, h)| Prim::new(Form::Box, *h).at(*p - m, QI)).collect::<Vec<_>>();
    let (zc, xc) = (-3.5f32, 2.45f32);
    let mut coils = vec![];
    for (x, si, up, dn) in [(1.0f32, 0usize, 0usize, 2usize), (-1.0, 1, 6, 4)] {
        let _ = si;
        let m = v(x * xc, 0.1, zc);
        let mut l = vec![];
        for z in [zc - 0.9, zc + 0.9] {
            l.push((v(m.x, 0.1, z), v(0.2, 1.17, 0.09)));
            l.push((v(x * 1.84, 1.17, z), v(0.42, 0.07, 0.09)));
            l.push((v(x * 1.78, -1.0, z), v(0.48, 0.07, 0.09)));
        }
        for y in [-1.0f32, 1.2] { l.push((v(m.x, y, zc), v(0.09, 0.07, 0.8))); }
        let rack = b.part("Scanner rack", Style::Frame, Bay::Press, Mat::Steel, slate, boxes(&l, m), m, QI);
        for z in [zc - 0.9, zc + 0.9] {
            b.join(rack, sk[1][up].unwrap(), v(x * 1.7, 1.9, z));
            b.join(rack, sk[1][dn].unwrap(), v(x * 1.6, -1.8, z));
        }
        for y in [-0.55f32, 0.2, 0.95] {
            let k = b.rod("Scanner coil", Style::Coil, Bay::Workshop, Mat::Copper, copper, v(m.x, y, zc - 0.8), v(m.x, y, zc + 0.8), 0.28, 0.28);
            b.role(k, Role::Coil);
            for z in [zc - 0.85, zc + 0.85] { b.join(k, rack, v(x * 3.3, y, z)); }
            coils.push(k);
        }
    }

    // ---- power: batteries and breaker in the cabin, one run along the right side, one across the roof ----
    let bank = |b: &mut Builder, z: f32| { let i = b.bx("Battery bank", Style::Battery, Bay::Workshop, Mat::Dark, slate, v(1.25, -0.27, z), v(0.3, 0.42, 0.37)); b.role(i, Role::Source); i };
    let (zb, wt) = (4.0f32, c(0x1c1d20));
    let (b0, b1) = (bank(&mut b, zb - 0.8), bank(&mut b, zb + 0.8));
    let brk = b.bx("Breaker", Style::Breaker, Bay::Workshop, Mat::Paint, brass, v(1.25, -0.2, zb), v(0.24, 0.5, 0.4));
    b.role(brk, Role::Breaker);
    for (i, s) in [(b0, -1.0f32), (b1, 1.0)] {
        b.join(i, cf, v(0.4, -0.4, zb + s * 0.8));
        b.join_as(i, brk, v(1.15, 0.9, zb + s * 0.42), Kind::Plug, Line::Power);
    }
    let w_in = b.run("Power run", Role::Wire, &[v(1.25, 0.38, zb), v(1.25, 0.55, zb), v(side(zb, 0.55) - 0.26, 0.55, zb)], 0.08, wt);
    b.join_as(w_in, brk, v(0.45, 0.7, zb), Kind::Plug, Line::Power);
    let w_side = b.run("Power run", Role::Wire, &[v(side(zb, 0.55) + 0.1, 0.55, zb), v(side(2.6, 0.55) + 0.1, 0.55, 2.6), v(1.93, 0.55, 1.15), v(1.93, 0.55, -2.1), v(2.81, 0.57, -2.35), v(2.81, 0.57, -2.8)], 0.08, wt);
    b.join_as(w_in, w_side, v(side(zb, 0.55) - 0.05, 0.6, zb + 1.0), Kind::Plug, Line::Power);
    b.join(w_side, sk[2][0].unwrap(), v(2.3, 1.1, -0.4));
    let mut feed = vec![];
    for (x, k) in [(1.0f32, 0usize), (-1.0, 3)] {
        let w = b.run("Power run", Role::Wire, &[v(x * 2.81, -0.62, zc + 0.53), v(x * 2.81, 1.45, zc + 0.53)], 0.08, wt);
        for (j, y) in [-0.55f32, 0.2, 0.95].iter().enumerate() { b.join_as(w, coils[k + j], v(x * 3.4, *y, zc + 0.15), Kind::Plug, Line::Power); }
        feed.push(w);
    }
    b.join_as(w_side, feed[0], v(3.5, 0.57, -2.5), Kind::Plug, Line::Power);
    let w_top = b.run("Power run", Role::Wire, &[v(2.81, 1.62, zc + 0.53), v(1.2, 1.6, zc + 0.53), v(-1.2, 1.6, zc + 0.53), v(-2.81, 1.62, zc + 0.53)], 0.08, wt);
    for (x, w) in [(1.0f32, feed[0]), (-1.0, feed[1])] { b.join_as(w_top, w, v(x * 3.5, 1.7, zc + 0.53), Kind::Plug, Line::Power); }
    b.join(w_top, sk[1][7].unwrap(), v(0.0, 2.1, zc + 0.1));

    // ---- blue valves: one in the dock for the bay, one in the cabin for the cabin ----
    for (name, wall, p, n, room) in [("Bay valve", w1, v(1.52, 0.3, -4.86), -Z, bay), ("Cabin valve", w3, v(-1.52, 0.3, 1.46), Z, cabin)] {
        let i = b.part(name, Style::Valve, Bay::Workshop, Mat::Paint, c(0x2f6fb0), vec![Prim::new(Form::Box, v(0.19, 0.17, 0.19))], p, Q::frame(Y, n));
        b.role(i, Role::AirValve);
        b.parts[i].rooms = [room, NOROOM];
        b.join(i, wall, p + v(0.0, if n.z > 0.0 { -0.8 } else { 0.8 }, n.z * 0.3));
    }

    // ---- bow gear ----
    // a square collar, clearly wider than the hull, with rubber on its corners
    let c0 = v(0.0, 0.1, -6.68);
    let (cw, ch) = (2.4f32, 1.75f32);
    let mut l = vec![];
    for q in [-1.0f32, 1.0] {
        l.push(Prim::new(Form::Box, v(cw - 0.32, 0.16, 0.14)).at(v(0.0, q * ch, 0.0), QI));
        l.push(Prim::new(Form::Box, v(0.16, ch - 0.32, 0.14)).at(v(q * cw, 0.0, 0.0), QI));
        for x in [-1.0f32, 1.0] { l.push(Prim::new(Form::Box, v(0.34, 0.15, 0.14)).at(v(x * (cw - 0.16), q * (ch - 0.16), 0.0), Q::axis(Z, -x * q * std::f32::consts::FRAC_PI_4))); }
        l.push(Prim::new(Form::Box, v(0.2, 0.12, 0.13)).at(v(q * 2.08, 0.42, 0.01), QI));
    }
    let collar = b.part("Dock collar", Style::Pylon, Bay::Press, Mat::Paint, maroon, l, c0, QI);
    for p in [v(1.0, 2.4, -6.55), v(-1.0, 2.4, -6.55), v(2.1, 0.9, -6.3), v(-2.1, 0.9, -6.3)] { b.join_as(collar, lip, p, Kind::Weld, Line::None); }
    for x in [-1.0f32, 1.0] {
        let f = b.rod("Bow fender", Style::Fender, Bay::Press, Mat::Rubber, ink, v(x * (cw + 0.02), c0.y - 1.35, -6.97), v(x * (cw + 0.02), c0.y + 1.35, -6.97), 0.15, 0.15);
        for y in [-0.9f32, 0.9] { b.join(f, collar, v(x * 3.1, c0.y + y, -6.85)); }
        let arm = b.beam("Docking arm", Style::Truss, Bay::Workshop, Mat::Paint, slate, v(x * 1.75, 2.17, -6.6), v(x * 1.55, 1.6, -8.3), 0.12, 0.14);
        b.join(arm, collar, v(x * 1.7, 2.6, -6.9));
        let jaw = b.bx("Arm pad", Style::Fender, Bay::Press, Mat::Rubber, ink, v(x * 1.53, 1.4, -8.46), v(0.24, 0.34, 0.14));
        b.join(jaw, arm, v(x * 2.3, 1.8, -8.3));
        let t = b.bx("Bow thruster", Style::Pod, Bay::Workshop, Mat::Dark, ink, v(x * (side(-5.4, -1.0) + 0.2), -1.0, -5.4), v(0.18, 0.17, 0.34));
        b.join(t, sk[0][if x > 0.0 { 2 } else { 4 }].unwrap(), v(x * 2.2, -1.5, -5.4));
    }
    // the collar is where the coils' reach begins, so the warning hangs there
    let warn = b.part("Scanner sign", Style::Wing, Bay::Press, Mat::Paint, stone, vec![Prim::new(Form::Box, v(1.0, 0.03, 0.2))], v(0.0, 1.85, -6.86), Q::axes(X, -Z, Y));
    b.label(warn, "ARC ZONE");
    b.join(warn, collar, v(0.85, 2.3, -7.0));
    let ramp = b.beam("Goods ramp", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, -0.76, -6.36), v(0.0, -1.22, -8.1), 1.1, 0.05);
    // hinged on the end of the dock floor
    for x in [0.1f32, 0.9] { b.join(ramp, dock, v(x, -0.4, -6.33)); }
    let win = b.rod("Winch", Style::Winch, Bay::Workshop, Mat::Steel, steel, v(-1.05, -0.42, -5.85), v(-0.35, -0.42, -5.85), 0.27, 0.27);
    b.join(win, dock, v(-0.7, -0.4, -6.3));

    // ---- roof: owner's board, stop lamps, mast, radiators ----
    let mut posts = vec![];
    for z in [-1.4f32, 0.4] {
        let p = b.rod("Sign post", Style::Mast, Bay::Workshop, Mat::Steel, steel, v(0.0, 1.5, z), v(0.0, 2.07, z), 0.08, 0.08);
        b.join(p, sk[2][7].unwrap(), v(0.6, 1.7, z));
        posts.push(p);
    }
    let sign = b.part("Owner's board", Style::Wing, Bay::Press, Mat::Paint, stone, vec![Prim::new(Form::Box, v(0.34, 0.05, 1.85))], v(0.0, 2.41, -0.5), Q::axes(Y, X, -Z));
    b.label(sign, "TOLMERE PORT DUES");
    for (p, z) in posts.iter().zip([-1.4f32, 0.4]) { b.join(sign, *p, v(0.7, 1.95, z)); }
    let roof = sk[4][7].unwrap();
    // an arch over the cabin carries what has to see and be heard over a customer's hull
    let m = v(0.0, 3.2, 4.0);
    let (y0, y1) = (top(4.0), 4.1f32);
    let mut l = vec![Prim::new(Form::Box, v(1.05, 0.13, 0.17)).at(v(0.0, y1, 4.35) - m, QI)];
    for x in [-1.0f32, 1.0] {
        let (p, q) = (v(x * 1.3, y0 + 0.06, 3.7), v(x * 1.05, y1 - 0.1, 4.33));
        l.push(Prim::new(Form::Box, v(0.17, 0.13, (q - p).len() * 0.5)).at((p + q) * 0.5 - m, Q::frame(q - p, X)));
        l.push(Prim::new(Form::Box, v(0.22, 0.05, 0.3)).at(v(x * 1.3, y0 + 0.05, 3.7) - m, QI));
    }
    let arch = b.part("Signal arch", Style::Pylon, Bay::Press, Mat::Paint, stone, l, m, QI);
    for x in [-1.0f32, 1.0] { b.join(arch, roof, v(x * 1.3, y0 + 0.6, 3.1)); }
    for x in [-0.8f32, 0.8] {
        let l = b.rod("Stop lamp", Style::Gauge, Bay::Workshop, Mat::Dark, ink, v(x, y1 - 0.05, 4.16), v(x, y1 - 0.05, 3.76), 0.16, 0.2);
        b.join(l, arch, v(x, y1 + 0.5, 4.1));
    }
    let hail = b.rod("Hailer", Style::Gauge, Bay::Workshop, Mat::Steel, brass, v(0.0, y1 - 0.05, 4.16), v(0.0, y1 - 0.05, 3.6), 0.14, 0.3);
    b.join(hail, arch, v(0.0, y1 + 0.6, 4.1));
    let mast = b.rod("Radio mast", Style::Mast, Bay::Workshop, Mat::Steel, steel, v(0.55, y1 + 0.13, 4.4), v(0.55, y1 + 1.5, 4.6), 0.08, 0.04);
    b.join(mast, arch, v(1.1, y1 + 0.4, 4.4));
    for (x, f) in [(1.0f32, 0usize), (-1.0, 6)] {
        let p = &b.parts[sk[4][f].unwrap()];
        let (at, n, al) = (p.pos, p.rot.rot(Y), p.rot.rot(Z));
        let r = b.part("Radiator", Style::Radiator, Bay::Press, Mat::Dark, ink, vec![Prim::new(Form::Box, v(0.4, 0.05, 0.85))], at + n * 0.49 + al * (0.2 * al.z.signum()), Q::axes(n, al.cross(n), al));
        for z in [-0.4f32, 0.7] { b.join(r, sk[4][f].unwrap(), at + n * 0.3 + al * (z * al.z.signum()) + v(-x * 0.5, 0.7, 0.0)); }
    }

    // ---- three engines across the stern ----
    for x in [-1.1f32, 0.0, 1.1] {
        let m = b.bx("Engine mount", Style::Pylon, Bay::Press, Mat::Paint, slate, v(x, 0.1, 5.55), v(0.3, 0.36, 0.16));
        b.join(m, stern, v(x, 0.9, 5.6));
        b.join(m, stern, v(x, -0.7, 5.6));
        let e = b.rod("Cutter engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(x, 0.1, 5.72), v(x, 0.1, 7.1), 0.44, 0.44);
        b.join(e, m, v(x, 1.0, 5.7));
        let n = b.bell("Engine bell", v(x, 0.1, 7.1), v(x, 0.1, 7.85), 0.28, 0.46);
        b.join(n, e, v(x, 0.9, 7.2));
    }

    // propellant bottles lie in the hollow under the cabin
    for (x, f) in [(1.0f32, 2usize), (-1.0, 4)] {
        let p = &b.parts[sk[4][f].unwrap()];
        let (at, n) = (p.pos, p.rot.rot(Y));
        let t = b.rod("Propellant bottle", Style::Tank, Bay::Workshop, Mat::Steel, stone, at + n * 0.33 - Z * 1.05, at + n * 0.33 + Z * 1.05, 0.29, 0.29);
        for z in [-0.6f32, 0.6] { b.join(t, sk[4][f].unwrap(), at + n * 0.3 + v(x * 0.8, 0.3, z)); }
    }

    // ---- inspection bay ----
    let m = v(0.82, -0.5, -1.95);
    let mut bed = boxes(&[(v(0.5, -0.42, m.z), v(0.05, 0.06, 1.35)), (v(1.14, -0.42, m.z), v(0.05, 0.06, 1.35))], m);
    for z in [-1.25f32, 1.25] { for x in [0.5f32, 1.14] { bed.push(Prim::new(Form::Box, v(0.04, 0.12, 0.04)).at(v(x, -0.58, m.z + z) - m, QI)); } }
    for k in 0..8 { bed.push(Prim::new(Form::Cone(0.05, 0.05), v(0.05, 0.05, 0.27)).at(v(0.82, -0.4, m.z - 1.19 + 0.34 * k as f32) - m, Q::frame(X, Y))); }
    let bed = b.part("Roller bed", Style::Cradle, Bay::Press, Mat::Steel, brass, bed, m, QI);
    b.join(bed, floor, v(0.2, -0.5, -3.0));
    b.join(bed, floor, v(0.2, -0.5, -0.9));
    for (z, hz, tint) in [(-2.65f32, 0.46f32, wood), (-1.35, 0.4, slate)] {
        let k = b.crate_("Held crate", tint, v(0.82, -0.05, z), v(0.29, 0.29, hz));
        b.label(k, "HELD");
        b.join(k, bed, v(0.0, -0.3, z));
    }
    // the inspector stood behind this shield while the scanner ran: it reaches the roof, so the way in bends round it
    let shield = b.part("Shield wall", Style::Wing, Bay::Press, Mat::Dark, grey, vec![Prim::new(Form::Box, v(0.52, 0.07, 0.96))], v(0.62, 0.32, -0.3), Q::axes(X, Z, -Y));
    b.label(shield, "STAND BEHIND");
    b.join(shield, wait, v(0.4, -0.2, 0.2));
    b.join(shield, sk[2][7].unwrap(), v(0.4, 0.9, 0.3));
    let table = b.bx("Inspection table", Style::Table, Bay::Workshop, Mat::Steel, steel, v(-0.98, -0.4, -1.15), v(0.26, 0.3, 0.55));
    b.join(table, floor, v(-0.4, -0.5, -1.15));
    let m = v(-0.95, -0.35, -2.35);
    let scale = b.part("Mass gauge", Style::Pod, Bay::Workshop, Mat::Copper, c(0xb98b4a), boxes(&[(v(-0.92, -0.64, -2.35), v(0.26, 0.055, 0.25)), (v(-1.08, -0.3, -2.35), v(0.05, 0.3, 0.05)), (v(-1.04, 0.12, -2.35), v(0.09, 0.2, 0.2))], m), m, QI);
    b.join(scale, floor, v(-0.4, -0.5, -2.35));
    // a barred cage for goods held as proof, floor to roof on the left just inside the front door
    let (cx, cz) = (-1.02f32, -3.4f32);
    let m = v(cx, 0.1, cz);
    let mut bars = vec![(v(cx, -0.665, cz), v(0.28, 0.03, 0.5)), (v(cx, 1.05, cz), v(0.28, 0.03, 0.5)), (v(cx, 0.1, cz), v(0.28, 0.025, 0.5))];
    // the gate on the open side is gone, so a case comes straight out
    for k in 0..5 { bars.push((v(cx - 0.255, 0.19, cz - 0.47 + 0.235 * k as f32), v(0.022, 0.84, 0.022))); }
    for z in [cz - 0.47, cz + 0.47] { for x in [cx - 0.085, cx + 0.085] { bars.push((v(x, 0.19, z), v(0.022, 0.84, 0.022))); } }
    let cage = b.part("Evidence cage", Style::Pod, Bay::Press, Mat::Steel, steel, boxes(&bars, m), m, QI);
    b.join(cage, floor, v(-0.2, -0.5, cz));
    for (y, tint) in [(-0.4f32, brass), (0.36, wood)] {
        let case = b.crate_("Sealed case", tint, v(cx, y, cz), v(0.2, 0.22, 0.33));
        b.join(case, cage, v(-0.3, y - 0.14, cz));
    }
    let suit = b.bx("Suit locker", Style::Locker, Bay::Vault, Mat::Paint, slate, v(-1.02, -0.1, -4.98), v(0.32, 0.6, 0.22));
    b.join(suit, dock, v(-0.9, -0.3, -5.6));
    let dk = b.crate_("Held crate", wood, v(0.72, -0.37, -5.45), v(0.36, 0.33, 0.4));
    b.label(dk, "HELD");
    b.join(dk, dock, v(0.1, -0.4, -5.45));

    // ---- duty cabin ----
    let y0 = -0.7;
    let helm = b.bx("Helm console", Style::Console, Bay::Workshop, Mat::Dark, slate, v(0.8, y0 + 0.5, 1.8), v(0.45, 0.5, 0.25));
    b.join(helm, cf, v(0.0, -0.4, 1.85));
    let seat = b.bx("Seat", Style::Seat, Bay::Workshop, Mat::Dark, ink, v(0.8, y0 + 0.45, 2.45), v(0.28, 0.45, 0.3));
    b.join(seat, cf, v(0.2, -0.4, 2.45));
    let desk = b.bx("Fee desk", Style::Table, Bay::Workshop, Mat::Wood, wood, v(-0.95, y0 + 0.36, 3.1), v(0.32, 0.36, 0.5));
    b.join(desk, cf, v(-0.2, -0.4, 3.1));
    let safe = b.bx("Fee safe", Style::Locker, Bay::Vault, Mat::Steel, ink, v(-1.05, y0 + 0.46, 4.62), v(0.36, 0.46, 0.4));
    b.join(safe, cf, v(-0.3, -0.4, 4.62));
    let bunk = b.bx("Crew bunk", Style::Bunk, Bay::Workshop, Mat::Dark, slate, v(-(side(3.9, 1.0) - 0.62), 1.0, 3.9), v(0.36, 0.15, 0.92));
    b.join(bunk, sk[4][5].unwrap(), v(-1.7, 0.5, 3.9));
    let scr = b.bx("Air scrubber", Style::Pump, Bay::Workshop, Mat::Paint, slate, v(0.0, 1.0, 4.96), v(0.5, 0.35, 0.25));
    b.join(scr, stern, v(0.0, 1.7, 5.0));

    // ---- lights ----
    let (warm, cold) = (v(1.0, 0.74, 0.45) * 4.5, v(0.65, 0.85, 1.0) * 4.0);
    let l = |b: &Builder, r: u8| (b.rooms[r as usize].lo, b.rooms[r as usize].hi);
    b.lamp(lip, v(0.0, 1.35, -6.1), v(0.0, -1.0, 0.5), cold, v(-2.1, -1.4, -6.8), v(2.1, 1.75, -4.68));
    let (lo, hi) = l(&b, bay);
    b.lamp(f2, v(0.0, 1.08, -2.1), v(0.0, -1.0, -0.4), cold, lo, hi);
    b.lamp(w3, v(-0.6, 1.15, 1.0), v(0.0, -1.0, -0.4), warm, lo, hi);
    let (lo, hi) = l(&b, cabin);
    b.lamp(f4, v(0.0, 2.15, 2.72), v(0.0, -1.0, 0.5), warm, lo, hi);
    b.finish(5, v(9.0, 4.0, -17.0))
}
