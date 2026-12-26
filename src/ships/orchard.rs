//! Tin Orchard, a greenhouse hauler: an open three-sided truss with a six-sided cab at one end, engines at the other,
//! fuel tanks along the top and four glasshouses slung from arms on either side.
use super::*;

pub fn build(mut b: Builder) -> Ship {
    let (tin, green, rust, slate, ink, steel, red, cream, brass) = (c(0x8f9a94), c(0x4e6e4f), c(0x8a4a2c), c(0x4b5450), c(0x26292b), c(0x868e92), c(0xa8301f), c(0xb7ae92), c(0xa9873f));
    let truss = |b: &mut Builder, name, tint, prims, pos| b.part(name, Style::Truss, Bay::Press, Mat::Paint, tint, prims, pos, QI);
    let stick = |p: V3, q: V3, w: f32, m: V3| Prim::new(Form::Box, v(w, w, (q - p).len() * 0.5)).at((p + q) * 0.5 - m, Q::frame(q - p, Y));

    // ---- spine: two rails on top, one heavy beam below ----
    let (tx, ty, ly) = (1.3f32, 0.7f32, -1.2f32);
    let beam = |b: &mut Builder, z0: f32, z1: f32| b.bx("Spine beam", Style::Truss, Bay::Press, Mat::Paint, rust, v(0.0, ly, (z0 + z1) * 0.5), v(0.18, 0.18, (z1 - z0) * 0.5 - 0.01));
    let spine = [beam(&mut b, -13.1, -5.0), beam(&mut b, -5.0, 6.8), beam(&mut b, 6.8, 13.0)];
    b.parts[spine[1]].anchor = true;
    b.join_as(spine[0], spine[1], v(0.0, ly + 1.0, -5.0), Kind::Weld, Line::None);
    b.join_as(spine[1], spine[2], v(0.0, ly + 1.0, 6.8), Kind::Weld, Line::None);
    let mut rail = [[0; 2]; 2];
    for (k, s) in [1.0f32, -1.0].into_iter().enumerate() {
        for (n, (z0, z1)) in [(-13.1f32, -0.9f32), (-0.9, 13.0)].into_iter().enumerate() {
            rail[k][n] = b.bx("Top rail", Style::Truss, Bay::Press, Mat::Paint, rust, v(s * tx, ty, (z0 + z1) * 0.5), v(0.13, 0.13, (z1 - z0) * 0.5 - 0.01));
        }
        b.join_as(rail[k][0], rail[k][1], v(s * 2.2, ty + 0.5, -0.9), Kind::Weld, Line::None);
    }
    let fz = [-10.8f32, -6.9, -3.0, 0.9, 4.8, 8.7, 12.4];
    let mut fr = vec![];
    for z in fz {
        let m = v(0.0, 0.0, z);
        let f = truss(&mut b, "Cross frame", tin, vec![
            stick(v(-tx + 0.13, ty, z), v(tx - 0.13, ty, z), 0.1, m),
            stick(v(tx - 0.06, ty - 0.12, z), v(0.13, ly + 0.17, z), 0.08, m),
            stick(v(-tx + 0.06, ty - 0.12, z), v(-0.13, ly + 0.17, z), 0.08, m)], m);
        for s in [0usize, 1] { let x = 1.0 - 2.0 * s as f32; b.join(f, rail[s][(z > -0.9) as usize], v(x * 0.95, 1.3, z + 0.3)); }
        b.join(f, spine[if z < -5.0 { 0 } else if z < 6.8 { 1 } else { 2 }], v(0.0, 0.0, z));
        fr.push(f);
    }
    // each brace is a V over two bays; the first bay stays open as the way out of the cab
    for s in [1.0f32, -1.0] {
        for k in 0..3 {
            let (z0, z1, z2) = (fz[k * 2], fz[k * 2 + 1], fz[k * 2 + 2]);
            let (hi, lo) = (|z: f32| v(s * (tx + 0.02), ty - 0.17, z), v(s * 0.24, ly + 0.17, z1));
            let m = v(s * 0.75, -0.25, z1);
            let i = truss(&mut b, "Truss brace", tin, vec![stick(hi(z0 + 0.35), lo - Z * 0.12, 0.07, m), stick(lo + Z * 0.12, hi(z2 - 0.35), 0.07, m)], m);
            b.join(i, rail[(s < 0.0) as usize][(z0 > -0.95) as usize], hi(z0 + 0.4) + v(s * 0.8, -0.3, 0.0));
            b.join(i, spine[if z1 < -5.0 { 0 } else if z1 < 6.8 { 1 } else { 2 }], v(s * 1.1, ly - 0.3, z1));
        }
    }

    // ---- cab ----
    let o = round(6);
    let st = [Station(-17.7, 1.05, 0.9, -0.1), Station(-16.0, 2.0, 1.6, 0.0), Station(-13.2, 2.0, 1.6, 0.0)];
    let cab = b.room("cab", v(-1.9, -1.45, -17.2), v(1.9, 1.45, -13.28), 1.0);
    let way = (-0.64f32, 0.6f32, -1.0f32, 0.9f32);
    let nose = b.bulkhead("Nose plate", st[0], &o, 0.0, 0.16, green, None);
    let ring = b.ring(st[1], &o, 0.15, slate);
    let wall = b.bulkhead("Cab bulkhead", st[2], &o, 0.15, 0.16, slate, Some(way));
    b.parts[nose].rooms = [cab, NOROOM];
    b.parts[wall].rooms = [cab, NOROOM];
    // facets clockwise from the upper right: 0 and 4 are the upper sides, 2 the belly, 5 the roof
    let sk = b.loft(&st, &o, &[nose, ring, wall], &[cab, cab], |s, i| match (s, i) {
        (0, 0) | (0, 4) | (0, 5) => glazed("Cab window"),
        (0, _) => skin("Chin plate", green),
        (_, 0) | (_, 4) => Some(Skin { label: "TIN ORCHARD", ..skin("Cab side", green).unwrap() }),
        (_, 5) => skin("Cab roof", cream),
        (_, 2) => skin("Cab belly", ink),
        _ => skin("Cab lower side", rust),
    });
    for (i, p, h) in [(spine[0], v(0.0, ly, -13.1), v(0.9, -0.9, -12.6)), (rail[0][0], v(tx, ty, -13.1), v(1.6, 1.4, -12.6)), (rail[1][0], v(-tx, ty, -13.1), v(-1.6, 1.4, -12.6))] {
        b.join_as(i, wall, p + (h - p) * 0.8, Kind::Weld, Line::None);
    }
    let floor = b.bx("Cab floor", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, -1.12, -14.58), v(1.2, 0.05, 1.27));
    b.join(floor, wall, v(0.5, -0.7, -13.8));
    b.join(floor, ring, v(0.9, -0.7, -15.4));
    b.door("Cab door", wall, way, -1.0, 1.0, [cab, NOROOM], red);
    let desk = b.bx("Pilot console", Style::Console, Bay::Workshop, Mat::Dark, ink, v(0.0, -0.66, -15.5), v(0.85, 0.4, 0.26));
    b.join(desk, floor, v(0.0, -0.8, -14.8));
    let seat = b.bx("Pilot seat", Style::Seat, Bay::Workshop, Mat::Rubber, slate, v(0.75, -0.58, -14.45), v(0.3, 0.48, 0.32));
    b.join(seat, floor, v(0.1, -0.8, -14.3));
    let roof = sk[1][5].unwrap();
    let av = b.bx("Air valve", Style::Valve, Bay::Workshop, Mat::Paint, c(0x3d7fb5), v(0.5, 1.78, -14.0), v(0.22, 0.17, 0.22));
    b.role(av, Role::AirValve);
    b.parts[av].rooms = [cab, NOROOM];
    b.join(av, roof, v(1.2, 2.0, -14.0));
    let dish = b.rod("Radio dish", Style::Dish, Bay::Workshop, Mat::Steel, steel, v(-0.45, 1.62, -14.9), v(-0.45, 2.3, -15.2), 0.16, 0.55);
    b.join(dish, roof, v(-1.2, 1.8, -14.6));

    // ---- glasshouses ----
    let base = -1.15f32;
    let arch = [(1.75f32, 0.0f32), (1.55, 1.15), (0.7, 1.95), (-0.7, 1.95), (-1.55, 1.15), (-1.75, 0.0)];
    for (n, (s, cz)) in [(-1.0f32, -7.0f32), (1.0, -3.2), (-1.0, 3.6), (1.0, 7.4)].into_iter().enumerate() {
        let cx = s * 4.15;
        let at = |k: usize, z: f32| v(cx + s * arch[k].0, base + arch[k].1, z);
        let tray = b.bx("Growing tray", Style::Tray, Bay::Press, Mat::Rust, brass, v(cx, base - 0.13, cz), v(1.82, 0.12, 2.86));
        let mut ribs = vec![];
        for z in [cz - 2.76, cz, cz + 2.76] {
            let m = v(cx, base + 0.95, z);
            let prims = (0..5).map(|k| {
                let (p, q) = (at(k, z), at(k + 1, z));
                let x = (q - p).norm();
                let mut y = Z.cross(x);
                if y.dot((p + q) * 0.5 - m) < 0.0 { y = -y; }
                Prim::new(Form::Box, v((q - p).len() * 0.5 - 0.01, 0.08, 0.08)).at((p + q) * 0.5 - y * 0.08 - m, Q::axes(y.cross(Z), y, Z))
            }).collect();
            let r = b.part("Glasshouse rib", Style::Frame, Bay::Press, Mat::Steel, cream, prims, m, QI);
            let toward = if z > cz { 0.5 } else { -0.5 };
            b.join(r, tray, v(cx + 2.4, base + 0.3, z + toward));
            b.join(r, tray, v(cx - 2.4, base + 0.3, z + toward));
            ribs.push(r);
        }
        for (h, (z0, z1)) in [(cz - 2.67, cz - 0.09), (cz + 0.09, cz + 2.67)].into_iter().enumerate() {
            // the wall facing the spine is open, so there is a way in from the truss as well as from the ends
            for k in 0..4 {
                let p = [at(k, z0), at(k + 1, z0), at(k + 1, z1), at(k, z1)];
                let mid = (p[0] + p[2]) * 0.5;
                let i = b.panel(glazed("Glass pane").unwrap(), p, mid - v(cx, base + 0.6, mid.z), 0.08, 0.01);
                let q = b.parts[i].rot;
                let (x, y) = (q.rot(X), q.rot(Y));
                for (e, z, g) in [(h, z0, 1.0f32), (h + 1, z1, -1.0)] {
                    b.seam(i, ribs[e], v(mid.x, mid.y, z + g * 0.07) - y * 0.04, x, y, Z, v(0.3, 0.13, 0.12), Kind::Weld, Line::None, false);
                }
            }
        }
        // slung from two arms on the top rail and steadied by a strut from the spine
        for (r, z) in [(ribs[0], cz - 2.76), (ribs[2], cz + 2.76)] {
            let i = b.beam("Gantry arm", Style::Truss, Bay::Press, Mat::Paint, rust, v(s * 1.17, 0.94, z), v(s * 5.2, 0.94, z), 0.12, 0.11);
            b.join(i, rail[(s < 0.0) as usize][(z > -0.9) as usize], v(s * 2.0, 0.6, z));
            b.join(i, r, v(cx, 1.7, z + (z - cz).signum() * 0.9));
        }
        let i = b.beam("Tray strut", Style::Truss, Bay::Press, Mat::Paint, tin, v(s * 0.19, ly, cz + 0.4), v(s * 2.32, base - 0.13, cz + 0.4), 0.08, 0.08);
        b.join(i, spine[if cz < -5.0 { 0 } else if cz < 6.6 { 1 } else { 2 }], v(s * 0.5, ly - 0.7, cz + 0.4));
        b.join(i, tray, v(s * 2.2, base - 0.9, cz + 0.4));
        for (k, z) in [cz - 1.4, cz + 1.4].into_iter().enumerate() {
            let lemon = k == 0 && n != 1;
            let i = b.ball(if lemon { "Lemon tree" } else { "Plum tree" }, Style::Tree, Bay::Vault, Mat::Leaf, if lemon { c(0x6f8a35) } else { c(0x5a3f5c) }, v(cx + s * 0.25, base + 0.8, z), v(0.66, 0.79, 0.66));
            b.parts[i].param = [n as f32, k as f32, 0.0, 0.0];
            b.join(i, tray, v(cx + s * 0.25, base + 0.3, z + 1.0));
        }
    }

    // ---- fuel ----
    let (px, py) = (0.9f32, 0.9f32);
    let run = |b: &mut Builder, pts: &[V3]| b.run("Fuel line", Role::FuelLine, pts, 0.09, brass);
    let main = [run(&mut b, &[v(px, py, -2.1), v(px, py, 1.9)]), run(&mut b, &[v(px, py, 1.9), v(px, py, 5.8)]), run(&mut b, &[v(px, py, 5.8), v(px, py, 9.8)]), run(&mut b, &[v(px, py, 9.8), v(px, py, 12.75)])];
    for (k, z) in [(0usize, 1.9f32), (1, 5.8), (2, 9.8)] { b.seam(main[k], main[k + 1], v(px, py, z), X, Y, Z, v(0.18, 0.18, 0.14), Kind::Collar, Line::Fuel, false); }
    for (l, f) in [(0usize, 3usize), (1, 4), (2, 5), (3, 6)] { b.join(main[l], fr[f], v(px - 0.1, 1.4, fz[f])); }
    for (k, z) in [-3.0f32, 0.9, 4.8].into_iter().enumerate() {
        let t = b.rod("Fuel tank", Style::Tank, Bay::Workshop, Mat::Paint, cream, v(0.0, 1.62, z - 1.75), v(0.0, 1.62, z + 1.75), 0.8, 0.8);
        b.role(t, Role::Tank);
        b.label(t, "FUEL");
        b.join(t, fr[k + 2], v(-0.4, 0.9, z + 0.8));
        b.join(t, fr[k + 2], v(-0.4, 0.9, z - 0.8));
        let f = b.bx("Fuel valve", Style::Valve, Bay::Workshop, Mat::Paint, red, v(0.9, 1.2, z + 1.3), v(0.2, 0.2, 0.2));
        b.role(f, Role::FuelValve);
        b.join_as(f, t, v(1.0, 2.0, z + 1.3), Kind::Collar, Line::Fuel);
        b.join_as(f, main[k], v(1.5, 1.0, z + 1.55), Kind::Collar, Line::Fuel);
    }

    // ---- stern ----
    let m = v(0.0, -0.3, 13.35);
    let mount = b.part("Engine mount", Style::Beam, Bay::Press, Mat::Paint, green, vec![
        Prim::new(Form::Box, v(3.0, 0.35, 0.34)),
        Prim::new(Form::Box, v(1.6, 0.22, 0.34)).at(v(0.0, 0.9, 0.0), QI),
        Prim::new(Form::Box, v(0.45, 0.2, 0.34)).at(v(0.0, 0.5, 0.0), QI),
        Prim::new(Form::Box, v(0.45, 0.4, 0.34)).at(v(0.0, -0.75, 0.0), QI)], m, QI);
    b.label(mount, "NO STEP");
    b.join_as(mount, spine[2], v(0.0, ly - 0.9, 12.7), Kind::Weld, Line::None);
    for (k, s) in [1.0f32, -1.0].into_iter().enumerate() {
        b.join_as(mount, rail[k][1], v(s * 2.0, ty, 12.7), Kind::Weld, Line::None);
        let e = b.rod("Hauler engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(s * 2.5, -0.3, 13.7), v(s * 2.5, -0.3, 17.2), 0.85, 0.85);
        b.join(e, mount, v(s * 2.5, 0.8, 13.5));
        b.join(e, mount, v(s * 2.5, -1.5, 13.5));
        let n = b.bell("Engine bell", v(s * 2.5, -0.3, 17.2), v(s * 2.5, -0.3, 18.7), 0.5, 0.92);
        b.join(n, e, v(s * 3.4, 0.6, 17.5));
        // feed to the engine, over the rail and down into the casing
        let pts = [v(px, py, 12.75), v(s * 2.5, py + 0.02, 12.75), v(s * 2.5, py + 0.02, 14.6), v(s * 2.5, 0.6, 14.6)];
        let l = run(&mut b, &pts);
        b.seam(l, main[3], v(px + s * 0.12, py, 12.72), Z, Y, X, v(0.15, 0.18, 0.12), Kind::Collar, Line::Fuel, false);
        b.join_as(l, e, v(s * 3.2, 0.9, 14.6), Kind::Collar, Line::Fuel);
        b.join(l, mount, v(s * 1.5, 1.5, 13.2));
    }
    let purge = b.bx("Purge port", Style::Pump, Bay::Workshop, Mat::Paint, c(0xc9a227), v(px, 1.25, 11.3), v(0.22, 0.25, 0.3));
    b.role(purge, Role::Purge);
    b.join_as(purge, main[3], v(px - 0.8, 1.0, 11.3), Kind::Collar, Line::Fuel);

    // ---- lights ----
    let (warm, grow) = (v(1.0, 0.72, 0.42) * 5.0, v(1.0, 0.62, 0.85) * 3.5);
    b.lamp(wall, v(0.0, 1.25, -13.4), v(0.0, -1.0, -0.5), warm, v(-1.9, -1.5, -17.6), v(1.9, 1.5, -13.28));
    let ribs: Vec<usize> = (0..b.parts.len()).filter(|&i| b.parts[i].name == "Glasshouse rib").collect();
    for r in ribs.into_iter().skip(1).step_by(3) {
        let p = b.parts[r].pos;
        b.lamp(r, v(p.x, 0.58, p.z), v(0.0, -1.0, 0.0), grow, v(p.x - 1.8, base, p.z - 2.8), v(p.x + 1.8, 0.85, p.z + 2.8));
    }
    b.finish(2, v(12.5, 6.5, 27.0))
}
