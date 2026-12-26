//! Quiet Thunder, a storm surveyor: an eight-sided pressure hull through the middle of a ring of charged coils.
use super::*;
use std::f32::consts::{PI, TAU};

/// Outward direction at an angle in degrees, clockwise from the top.
fn dir(deg: f32) -> V3 { let a = deg.to_radians(); v(a.sin(), a.cos(), 0.0) }
fn at(d: V3, r: f32, z: f32) -> V3 { v(d.x * r, d.y * r, z) }

/// An open bowl of flat petals facing -z, with a hub plate at the back.
fn bowl(b: &mut Builder, back: f32, rim: f32, r0: f32, r1: f32, tint: V3) -> usize {
    let (n, t, hz) = (10, 0.045, (back - rim) * 0.5);
    let k = (PI / n as f32).tan();
    let mut prims = vec![Prim::new(Form::Cone(r0, r0), v(r0, r0, 0.09)).at(v(0.0, 0.0, hz - 0.02), QI)];
    for i in 0..n {
        let a = i as f32 / n as f32 * TAU;
        let o = v(a.sin(), a.cos(), 0.0);
        // from the hub out to the rim
        let along = (o * (r1 - r0) - Z * (2.0 * hz)).norm();
        let x = v(o.y, -o.x, 0.0);
        let len = ((r1 - r0).powi(2) + 4.0 * hz * hz).sqrt();
        prims.push(Prim::new(Form::Plate([-r0 * k, r0 * k, -r1 * k, r1 * k]), v(r1 * k, t, len * 0.5)).at(o * ((r0 + r1) * 0.5), Q::axes(x, along.cross(x), along)));
    }
    b.part("Storm dish", Style::Dish, Bay::Workshop, Mat::Steel, tint, prims, v(0.0, 0.0, (back + rim) * 0.5), QI)
}

pub fn build(mut b: Builder) -> Ship {
    let (navy, bone, slate, ink, amber, steel, copper, green) = (c(0x33465c), c(0xb4b2a4), c(0x59636e), c(0x25292f), c(0xc08a2c), c(0x8c949c), c(0x9a5f3a), c(0x3f5a4c));
    let o = round(8);
    let st = [Station(-8.5, 1.5, 1.5, 0.0), Station(-6.3, 2.5, 2.5, 0.0), Station(-2.0, 2.5, 2.5, 0.0), Station(2.8, 2.5, 2.5, 0.0), Station(6.6, 2.5, 2.5, 0.0), Station(8.6, 1.9, 1.9, 0.0)];
    let inst = b.room("instrument room", v(-2.36, -2.36, -8.4), v(2.36, 2.36, -2.07), 1.0);
    let crew = b.room("crew cabin", v(-2.36, -2.36, -1.93), v(2.36, 2.36, 2.73), 1.0);
    let mach = b.room("machine room", v(-2.36, -2.36, 2.87), v(2.36, 2.36, 8.5), 0.0);

    // ---- pressure hull ----
    let (d_in, d_out) = ((-0.72f32, 0.7f32, -1.62f32, 0.62f32), (-0.45f32, 0.7f32, -1.05f32, 1.1f32));
    let bow = b.bulkhead("Bow plate", st[0], &o, 0.0, 0.16, bone, None);
    let f1 = b.ring(st[1], &o, 0.15, slate);
    let w2 = b.bulkhead("Bulkhead", st[2], &o, 0.15, 0.14, green, Some(d_in));
    let w3 = b.bulkhead("Bulkhead", st[3], &o, 0.15, 0.14, green, Some(d_in));
    let f4 = b.ring(st[4], &o, 0.15, slate);
    let stern = b.bulkhead("Stern plate", st[5], &o, 0.0, 0.16, bone, Some(d_out));
    b.parts[bow].rooms = [inst, NOROOM];
    b.parts[w2].rooms = [inst, crew];
    b.parts[w3].rooms = [crew, mach];
    b.parts[stern].rooms = [mach, NOROOM];
    let fr = [bow, f1, w2, w3, f4, stern];
    let sk = b.loft(&st, &o, &fr, &[inst, inst, crew, mach, mach], |s, i| {
        let p = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });
        match (s, i) {
            (0, 7) | (0, 0) | (0, 6) => glazed("Survey window"),
            (0, _) => skin("Bow panel", bone),
            (1, 1) | (1, 5) => p("Side plate", navy, "QUIET THUNDER"),
            (2, 1) | (2, 5) => p("Side plate", bone, "S-31"),
            (3, 7) => p("Roof plate", amber, "HIGH VOLTAGE"),
            (4, _) => skin("Tail panel", if i % 2 == 0 { slate } else { navy }),
            (_, 3) => skin("Belly plate", ink),
            (_, 2) | (_, 4) => skin("Bilge plate", slate),
            (_, 7) => skin("Roof plate", bone),
            (_, 1) | (_, 5) => skin("Side plate", navy),
            _ => skin("Shoulder plate", bone),
        }
    });
    let dr1 = b.door("Cabin door", w2, d_in, 1.0, 1.0, [inst, crew], amber);
    let dr2 = b.door("Machine room door", w3, d_in, 1.0, 1.0, [crew, mach], amber);
    let dr3 = b.door("Stern door", stern, d_out, 1.0, 1.0, [mach, NOROOM], amber);
    b.label(dr3, "KEEP CLEAR");
    let _ = (dr1, dr2);

    // ---- keel and decks ----
    let kb = |b: &mut Builder, z0: f32, z1: f32| b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Paint, ink, v(0.0, -1.95, (z0 + z1) * 0.5), v(0.26, 0.16, (z1 - z0) * 0.5));
    let (k0, keel, k2) = (kb(&mut b, -6.5, -2.09), kb(&mut b, -1.91, 2.71), kb(&mut b, 2.89, 6.8));
    b.parts[keel].anchor = true;
    for (k, f, z, s) in [(k0, f1, -5.6, 1.0f32), (k0, w2, -2.6, -1.0), (keel, w2, -1.3, 1.0), (keel, w3, 2.1, -1.0), (k2, w3, 3.5, 1.0), (k2, f4, 5.8, -1.0)] { b.join(k, f, v(0.9 * s, -1.9, z)); }
    let mut deck = vec![];
    for (z0, z1, fa, fb) in [(-6.15f32, -2.1f32, f1, w2), (-1.9, 2.7, w2, w3), (2.9, 6.45, w3, f4)] {
        let d = b.bx("Deck plate", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, -1.73, (z0 + z1) * 0.5), v(1.5, 0.05, (z1 - z0) * 0.5));
        b.join(d, fa, v(1.1, -1.0, z0 + 0.7));
        b.join(d, fb, v(-1.1, -1.0, z1 - 0.7));
        deck.push(d);
    }

    // ---- the ring ----
    let (zr, rm, hr, hz) = (0.4f32, 6.9f32, 0.34f32, 0.46f32);
    let t15 = (PI / 12.0).tan();
    let mut ring = vec![];
    for i in 0..12 {
        let d = dir(15.0 + 30.0 * i as f32);
        let (li, lo) = ((rm - hr) * t15 - 0.012, (rm + hr) * t15 - 0.012);
        let q = b.part("Ring section", Style::Beam, Bay::Press, Mat::Paint, if i % 3 == 1 { amber } else { navy }, vec![Prim::new(Form::Plate([-li, li, -lo, lo]), v(lo, hz, hr))], at(d, rm, zr), Q::axes(v(d.y, -d.x, 0.0), -Z, d));
        ring.push(q);
    }
    for i in 0..12 { b.join(ring[i], ring[(i + 1) % 12], at(dir(30.0 * (i + 1) as f32), 7.0, zr - 1.2)); }
    b.label(ring[3], "NO STEP");
    b.label(ring[8], "NO STEP");
    let mut spokes = vec![];
    for (a, facet, seg) in [(45.0f32, 0usize, 1usize), (135.0, 2, 4), (225.0, 4, 7), (315.0, 6, 10)] {
        let d = dir(a);
        let t = v(d.y, -d.x, 0.0);
        let foot = b.part("Spoke foot", Style::Pylon, Bay::Press, Mat::Steel, slate, vec![Prim::new(Form::Box, v(0.5, 0.11, 0.62))], at(d, 2.62, zr), Q::axes(t, d, t.cross(d)));
        b.join_as(foot, sk[2][facet].unwrap(), at(d, 2.7, zr) - t * 1.2, Kind::Weld, Line::None);
        b.join_as(foot, sk[2][facet].unwrap(), at(d, 2.7, zr - 1.4), Kind::Weld, Line::None);
        let s = b.beam("Ring spoke", Style::Truss, Bay::Press, Mat::Paint, navy, at(d, 2.74, zr), at(d, rm - hr - 0.01, zr), 0.22, 0.34);
        b.join(s, foot, at(d, 3.0, zr - 0.9));
        b.join(s, ring[seg], at(d, 6.3, zr - 0.9));
        spokes.push(s);
    }
    // six coils lie fore and aft across the joints of the ring
    let ridge = (rm + hr) / (PI / 12.0).cos();
    let mut coils = vec![];
    for i in 0..6 {
        let a = 60.0 * i as f32;
        let d = dir(a);
        let k = b.rod("Storm coil", Style::Coil, Bay::Workshop, Mat::Copper, copper, at(d, ridge + 0.5, zr - 1.5), at(d, ridge + 0.5, zr + 2.1), 0.5, 0.5);
        b.role(k, Role::Coil);
        let t = v(d.y, -d.x, 0.0);
        b.join(k, ring[(i * 2 + 11) % 12], at(d, ridge + 0.05, zr) - t * 1.2);
        b.join(k, ring[i * 2], at(d, ridge + 0.05, zr) + t * 1.2);
        coils.push(k);
    }

    // ---- power ----
    let bank = |b: &mut Builder, z: f32| { let i = b.bx("Battery bank", Style::Battery, Bay::Workshop, Mat::Dark, green, v(1.0, -1.1, z), v(0.45, 0.57, 0.65)); b.role(i, Role::Source); i };
    let (b0, b1) = (bank(&mut b, 3.95), bank(&mut b, 5.65));
    let brk = b.bx("Breaker", Style::Breaker, Bay::Workshop, Mat::Paint, amber, v(0.95, -1.05, 4.8), v(0.4, 0.62, 0.2));
    b.role(brk, Role::Breaker);
    for (i, z) in [(b0, 3.95), (b1, 5.65)] {
        b.join(i, deck[2], v(-0.1, -1.4, z));
        b.join_as(i, brk, v(0.9, 0.2, 4.8), Kind::Plug, Line::Power);
    }
    b.join(brk, deck[2], v(-0.1, -1.4, 4.8));
    let d45 = dir(45.0);
    let wt = c(0x1c1d20);
    let zg = 4.8;
    let w_in = b.run("Power run", Role::Wire, &[v(0.95, -0.34, zg), v(0.95, 0.4, zg), at(d45, 2.24, zg)], 0.08, wt);
    b.join_as(w_in, brk, v(0.2, 0.1, zg), Kind::Plug, Line::Power);
    let z_w = zr + hz + 0.08;
    let w_hull = b.run("Power run", Role::Wire, &[at(d45, 2.62, zg), at(d45, 2.62, zr + 1.0), at(d45, 3.05, z_w)], 0.08, wt);
    b.join_as(w_in, w_hull, at(d45, 2.5, zg + 1.0), Kind::Plug, Line::Power);
    b.join(w_hull, sk[2][0].unwrap(), at(d45, 2.7, 2.0) + v(0.6, -0.6, 0.0));
    let w_spoke = b.run("Power run", Role::Wire, &[at(d45, 3.12, z_w), at(d45, 6.86, z_w)], 0.08, wt);
    b.join_as(w_spoke, w_hull, at(d45, 3.1, z_w + 0.9), Kind::Plug, Line::Power);
    b.join(w_spoke, spokes[0], at(d45, 5.0, z_w) + v(0.7, -0.7, 0.0));
    let rw = ridge - 0.09;
    for i in 0..6 {
        let a = 60.0 * i as f32;
        let w = b.run("Power run", Role::Wire, &[at(dir(a + 1.5), rw, z_w), at(dir(a + 30.0), rw, z_w), at(dir(a + 58.5), rw, z_w)], 0.08, wt);
        b.join_as(w, coils[i], at(dir(a + 6.0), rw + 0.2, z_w + 0.6), Kind::Plug, Line::Power);
        b.join_as(w, coils[(i + 1) % 6], at(dir(a + 54.0), rw + 0.2, z_w + 0.6), Kind::Plug, Line::Power);
        b.join(w, ring[i * 2 + 1], at(dir(a + 38.0), 6.5, z_w + 0.8));
        if i == 0 { b.join_as(w, w_spoke, at(d45, 7.0, z_w + 0.9), Kind::Plug, Line::Power); }
    }

    // ---- bow: storm dish on a neck ----
    let neck = b.rod("Dish mount", Style::Pylon, Bay::Workshop, Mat::Steel, steel, v(0.0, 0.0, -8.6), v(0.0, 0.0, -10.3), 0.62, 0.4);
    b.join(neck, bow, v(0.0, 1.3, -9.0));
    b.join(neck, bow, v(0.0, -1.3, -9.0));
    let dish = bowl(&mut b, -10.4, -11.75, 0.6, 3.1, bone);
    b.join(dish, neck, v(0.0, 1.0, -9.6));
    let hub = v(0.0, 0.0, -11.5);
    let mut legs = vec![Prim::new(Form::Cone(0.16, 0.28), v(0.28, 0.28, 0.35)).at(v(0.0, 0.0, -1.35), QI)];
    for a in [0.0f32, 120.0, 240.0] {
        let (p, q) = (at(dir(a), 0.42, -10.55) - hub, at(dir(a), 0.2, -12.7) - hub);
        legs.push(Prim::new(Form::Box, v(0.035, 0.035, (q - p).len() * 0.5)).at((p + q) * 0.5, Q::frame(q - p, Y)));
    }
    let horn = b.part("Dish receiver", Style::Gauge, Bay::Workshop, Mat::Dark, ink, legs, hub, QI);
    b.join(horn, dish, v(0.0, 1.2, -11.2));

    // ---- three weather masts with glass globes ----
    for (a, f, len) in [(0.0f32, 7usize, 3.3f32), (135.0, 2, 2.3), (225.0, 4, 2.3)] {
        let d = dir(a);
        let t = v(d.y, -d.x, 0.0);
        let z = -4.2;
        let m = b.rod("Weather mast", Style::Mast, Bay::Workshop, Mat::Steel, steel, at(d, 2.5, z), at(d, 2.5 + len, z), 0.15, 0.09);
        b.join(m, sk[1][f].unwrap(), at(d, 2.7, z) + t * 0.8);
        let g = b.ball("Storm glass", Style::Dome, Bay::Vault, Mat::Glass, c(0x9fd4d8), at(d, 2.5 + len + 0.55, z), v(0.56, 0.56, 0.56));
        b.join(g, m, at(d, 2.5 + len, z) + t * 0.8);
    }

    // ---- stern: two survey engines, radiators above and below ----
    for (x, f) in [(-1.0f32, 5usize), (1.0, 1)] {
        let side = sk[3][f].unwrap();
        let py = b.bx("Engine pylon", Style::Pylon, Bay::Press, Mat::Paint, slate, v(x * 3.0, 0.0, 4.9), v(0.49, 0.2, 1.2));
        b.join(py, side, v(x * 2.8, 0.8, 4.2));
        b.join(py, side, v(x * 2.8, -0.8, 5.5));
        let e = b.rod("Survey engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(x * 4.27, 0.0, 3.4), v(x * 4.27, 0.0, 8.6), 0.78, 0.78);
        b.join(e, py, v(x * 3.4, 1.1, 4.9));
        let n = b.bell("Engine bell", v(x * 4.27, 0.0, 8.62), v(x * 4.27, 0.0, 10.7), 0.42, 0.95);
        b.join(n, e, v(x * 4.27, 1.0, 8.9));
        let vent = b.bx("Bow thruster", Style::Pod, Bay::Workshop, Mat::Dark, ink, v(x * 2.76, 0.0, -5.4), v(0.26, 0.3, 0.45));
        b.join(vent, sk[1][f].unwrap(), v(x * 2.8, 0.9, -5.4));
    }
    for (y, f) in [(1.0f32, 7usize), (-1.0, 3)] {
        let r = b.part("Radiator", Style::Radiator, Bay::Press, Mat::Dark, ink, vec![Prim::new(Form::Plate([-1.5, 1.1, -1.5, 0.3]), v(1.5, 0.06, 1.0))], v(0.0, y * 3.53, 5.0), Q::axes(Z, X * y, Y * y));
        b.join(r, sk[3][f].unwrap(), v(0.8, y * 2.7, 4.2));
        b.join(r, sk[3][f].unwrap(), v(-0.8, y * 2.7, 5.4));
    }
    for (a, f) in [(135.0f32, 2usize), (225.0, 4)] {
        let d = dir(a);
        let k = b.rod("Sonde canister", Style::Pod, Bay::Workshop, Mat::Paint, bone, at(d, 2.81, 3.1), at(d, 2.81, 6.1), 0.3, 0.3);
        b.join(k, sk[3][f].unwrap(), at(d, 2.7, 4.6) + v(d.y, -d.x, 0.0) * 0.9);
    }
    let pod = b.rod("Lightning recorder", Style::Pod, Bay::Workshop, Mat::Paint, amber, v(0.0, -2.8, -5.7), v(0.0, -2.8, -2.9), 0.28, 0.28);
    b.join(pod, sk[1][3].unwrap(), v(0.7, -2.7, -4.3));

    // ---- vents ----
    for (p, s, room) in [(v(2.5, -0.3, -3.0), sk[1][1].unwrap(), inst), (v(-2.5, -0.3, 2.0), sk[2][5].unwrap(), crew)] {
        let x = p.x.signum();
        let i = b.rod("Air valve", Style::Valve, Bay::Workshop, Mat::Paint, c(0x2f6fb0), p, p + X * (x * 0.34), 0.2, 0.2);
        b.role(i, Role::AirValve);
        b.parts[i].rooms = [room, NOROOM];
        b.join(i, s, p + v(x * 0.2, 0.7, 0.0));
    }

    // ---- instrument room ----
    let y0 = -1.68;
    for x in [-1.0f32, 1.0] {
        let k = b.bx("Survey console", Style::Console, Bay::Workshop, Mat::Dark, green, v(x * 1.05, y0 + 0.5, -5.5), v(0.42, 0.5, 0.55));
        b.join(k, deck[0], v(x * 0.2, y0 + 0.3, -5.5));
        let s = b.bx("Seat", Style::Seat, Bay::Workshop, Mat::Dark, amber, v(x * 1.0, y0 + 0.45, -4.35), v(0.3, 0.45, 0.32));
        b.join(s, deck[0], v(x * 0.3, y0 + 0.3, -4.35));
    }
    let rack = b.bx("Barometer rack", Style::Gauge, Bay::Workshop, Mat::Steel, steel, v(1.0, y0 + 0.85, -2.55), v(0.5, 0.85, 0.3));
    b.join(rack, deck[0], v(0.9, y0 + 0.3, -3.3));
    for (x, y, z) in [(-1.15f32, 0.32f32, -3.3f32), (-1.15, 0.96, -3.3)] {
        let k = b.crate_("Chart case", c(0x7a4a2b), v(x, y0 + y, z), v(0.32, 0.31, 0.5));
        b.parts[k].mat = Mat::Wood;
        if y < 0.5 { b.join(k, deck[0], v(-0.3, y0 + 0.3, z)); } else { let l = k - 1; b.join(k, l, v(-0.3, y0 + 0.64, z)); }
    }
    // ---- crew cabin ----
    for x in [-1.0f32, 1.0] {
        let k = b.bx("Crew bunk", Style::Bunk, Bay::Workshop, Mat::Dark, navy, v(x * 1.05, y0 + 0.36, 0.45), v(0.42, 0.36, 0.95));
        b.join(k, deck[1], v(x * 0.2, y0 + 0.3, 0.45));
    }
    let lk = b.bx("Locker", Style::Locker, Bay::Vault, Mat::Paint, amber, v(1.05, y0 + 0.8, -1.3), v(0.4, 0.8, 0.4));
    b.join(lk, deck[1], v(0.2, y0 + 0.3, -1.3));
    let case = b.crate_("Chart case", c(0x7a4a2b), v(1.05, y0 + 0.31, 1.95), v(0.4, 0.31, 0.45));
    b.parts[case].mat = Mat::Wood;
    b.join(case, deck[1], v(0.2, y0 + 0.3, 1.95));
    let heat = b.rod("Water tank", Style::Tank, Bay::Workshop, Mat::Steel, steel, v(-1.15, 1.45, -1.2), v(-1.15, 1.45, 1.6), 0.36, 0.36);
    b.join(heat, sk[2][6].unwrap(), v(-1.0, 2.1, 0.2));
    // ---- machine room ----
    let gy = b.rod("Gyro", Style::Pump, Bay::Workshop, Mat::Paint, copper, v(-0.95, y0, 5.4), v(-0.95, y0 + 0.9, 5.4), 0.52, 0.52);
    b.join(gy, deck[2], v(0.0, y0 + 0.3, 5.4));
    let scr = b.bx("Air scrubber", Style::Pump, Bay::Workshop, Mat::Paint, slate, v(0.0, 1.65, 3.45), v(0.7, 0.45, 0.4));
    b.join(scr, w3, v(0.0, 0.9, 3.5));

    // ---- lights ----
    let (warm, cold) = (v(1.0, 0.74, 0.45) * 4.5, v(0.65, 0.85, 1.0) * 4.0);
    let l = |b: &Builder, r: u8| (b.rooms[r as usize].lo, b.rooms[r as usize].hi);
    let (lo, hi) = l(&b, inst);
    b.lamp(f1, v(0.0, 2.05, -6.2), v(0.0, -1.0, 0.3), cold, lo, hi);
    b.lamp(w2, v(0.0, 1.9, -2.2), v(0.0, -0.8, -0.6), warm, lo, hi);
    let (lo, hi) = l(&b, crew);
    b.lamp(w2, v(0.0, 1.9, -1.8), v(0.0, -0.8, 0.6), warm, lo, hi);
    let (lo, hi) = l(&b, mach);
    b.lamp(f4, v(0.0, 2.05, 6.5), v(0.0, -1.0, -0.4), v(1.0, 0.45, 0.25) * 4.0, lo, hi);
    b.finish(3, v(10.5, 6.5, 21.0))
}
