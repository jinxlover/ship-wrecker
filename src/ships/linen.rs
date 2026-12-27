//! Linen Hour, an ambulance: a slab-sided van with rounded corners, a low glass cab, two engines held out ahead of it
//! and a docking collar on a flat stern. Two supplies feed one power run, and the second breaker lies beyond two full rooms.
//! The beds have a third of their own, under the floor.
use super::*;

/// Half widths of the unit outline where the rounded corners begin.
const RX: f32 = 0.27;
const RY: f32 = 0.255;
/// Four flat sides with corners of two narrow plates. Facets: 0 1 upper right, 2 right, 3 4 lower right, 5 belly, 6 7 lower left, 8 left, 9 10 upper left, 11 roof.
fn soft() -> Outline {
    let (a, d, e, f) = (1.0 - RX, 1.0 - RY, 1.0 - RX * 0.293, 1.0 - RY * 0.293);
    vec![(a, 1.0), (e, f), (1.0, d), (1.0, -d), (e, -f), (a, -1.0), (-a, -1.0), (-e, -f), (-1.0, -d), (-1.0, d), (-e, f), (-a, 1.0)]
}
/// The rounded corner between two frames: two plates in one piece, welded at both ends.
fn corner(b: &mut Builder, st: [Station; 2], o: &Outline, k: usize, frames: [usize; 2], room: u8, tint: V3) -> usize {
    let c = v(0.0, (st[0].3 + st[1].3) * 0.5, 0.0);
    let at = |s: usize, i: usize| st[s].p(o[i % 12], 0.0);
    let mut both = vec![];
    for i in [k, k + 1] {
        let p = [at(0, i), at(0, i + 1), at(1, i + 1), at(1, i)];
        let mid = (p[0] + p[1] + p[2] + p[3]) * 0.25;
        b.panel(skin("Corner plate", tint).unwrap(), p, v(mid.x, mid.y - c.y, 0.0), 0.12, 0.018);
        both.push(b.parts.pop().unwrap());
    }
    let mid = (both[0].pos + both[1].pos) * 0.5;
    let prims = both.iter().map(|p| p.prims[0].clone().at(p.pos - mid, p.rot)).collect();
    let i = b.part("Corner plate", Style::Skin, Bay::Press, Mat::Paint, tint, prims, mid, QI);
    b.parts[i].rooms = [room, NOROOM];
    let z = (at(1, k + 1) - at(0, k + 1)).norm();
    let y = v(o[k + 1].0, o[k + 1].1, 0.0).off(z).norm();
    for (s, g) in [(0usize, 1.0f32), (1, -1.0)] {
        b.seam(i, frames[s], at(s, k + 1) + z * (g * 0.2) - y * 0.06, y.cross(z), y, z, v(0.2, 0.15, 0.13), Kind::Weld, Line::None, true);
    }
    i
}

pub fn build(mut b: Builder) -> Ship {
    let (white, mint, plum, slate, ink, steel, green, cream) = (c(0xc9ccc4), c(0x8fae9d), c(0x5c2f4d), c(0x59636a), c(0x26292e), c(0x8d959c), c(0x476356), c(0xb9b3a0));
    let o = soft();
    // ---- hull: lock, treatment room, ward ----
    let full = |z: f32| Station(z, 2.2, 2.35, 0.0);
    let (z_cab, z_mid, z_ward, z_lock, z_stern) = (-6.0f32, -2.8f32, -0.05f32, 7.2f32, 10.7f32);
    let ward = b.room("ward", v(-2.05, -2.2, z_cab + 0.08), v(2.05, 2.2, z_ward - 0.08), 1.0);
    let treat = b.room("treatment room", v(-2.05, -2.2, z_ward + 0.08), v(2.05, 2.2, z_lock - 0.08), 1.0);
    let lock = b.room("stretcher lock", v(-2.05, -2.2, z_lock + 0.08), v(2.05, 2.2, z_stern - 0.08), 0.0);
    let cab = b.room("cab", v(-1.6, -2.05, -9.5), v(1.6, 1.35, z_cab - 0.08), 1.0);
    let way = (-0.35f32, 0.72f32, -1.6f32, 0.6f32);
    let w_cab = b.bulkhead("Cab bulkhead", full(z_cab), &o, 0.0, 0.16, white, Some(way));
    let f_mid = b.ring(full(z_mid), &o, 0.15, slate);
    let w_ward = b.bulkhead("Main bulkhead", full(z_ward), &o, 0.15, 0.14, mint, Some(way));
    let w_lock = b.bulkhead("Bulkhead", full(z_lock), &o, 0.15, 0.14, mint, Some(way));
    let stern = b.bulkhead("Stern plate", full(z_stern), &o, 0.0, 0.16, white, Some(way));
    b.parts[w_cab].rooms = [ward, cab];
    b.parts[w_ward].rooms = [treat, ward];
    b.parts[w_lock].rooms = [treat, lock];
    b.parts[stern].rooms = [lock, NOROOM];
    let named = |label, name, t| Some(Skin { label, ..skin(name, t).unwrap() });
    let st = [full(z_cab), full(z_mid), full(z_ward), full(z_lock), full(z_stern)];
    let fr = [w_cab, f_mid, w_ward, w_lock, stern];
    let rooms = [ward, ward, treat, lock];
    let sk = b.loft(&st, &o, &fr, &rooms, |s, i| match (s, i) {
        (2, 2 | 8) => named("OSTREY VALE", "Side plate", white),
        (0, 2 | 8) => named("LINEN HOUR", "Side plate", white),
        (3, 2 | 8) => named("OV 7", "Side plate", plum),
        (1, 8) => glazed("Ward window"),
        (_, 2 | 8) => skin("Side plate", white),
        (3, 11) => named("CLEAR OF COLLAR", "Roof plate", mint),
        (_, 11) => skin("Roof plate", white),
        (1, 5) => named("RESERVE", "Belly plate", slate),
        (_, 5) => skin("Belly plate", slate),
        _ => None,
    });
    for (s, e) in [(0usize, 2usize), (2, 3), (3, 4)] {
        for k in [0usize, 3, 6, 9] { corner(&mut b, [st[s], st[e]], &o, k, [fr[s], fr[e]], rooms[s], if k == 3 || k == 6 { plum } else { mint }); }
    }
    // ---- cab: lower and narrower, glass in front ----
    let ct = [Station(z_cab, 1.75, 1.85, -0.35), Station(-7.5, 1.75, 1.85, -0.35), Station(-9.6, 1.2, 1.1, -0.75)];
    let f_cab = b.ring(ct[1], &o, 0.15, slate);
    let nose = b.bulkhead("Nose plate", ct[2], &o, 0.0, 0.16, plum, Some((0.0, 0.78, -0.92, 0.0)));
    b.parts[nose].rooms = [cab, NOROOM];
    let win = b.panel(glazed("Cab window").unwrap(), [v(-0.78, -0.92, -9.65), v(0.78, -0.92, -9.65), v(0.78, 0.0, -9.65), v(-0.78, 0.0, -9.65)], -Z, 0.1, 0.018);
    b.parts[win].rooms = [cab, NOROOM];
    for x in [-1.0f32, 1.0] { let k = b.join(win, nose, v(x * 0.79, -0.46, -10.4)); b.joints[k].seal = true; }
    // stations run bow to stern everywhere else, so list these the same way
    let ct = [ct[2], ct[1], ct[0]];
    let cf = [nose, f_cab, w_cab];
    let cs = b.loft(&ct, &o, &cf, &[cab, cab], |s, i| match (s, i) {
        (0, 2 | 8 | 11) => glazed("Cab window"),
        (1, 2 | 8) => None, // spar roots
        (_, 5) => skin("Cab underside", slate),
        (_, 11) => skin("Cab roof", mint),
        _ => None,
    });
    for s in 0..2 { for k in [0usize, 3, 6, 9] { corner(&mut b, [ct[s], ct[s + 1]], &o, k, [cf[s], cf[s + 1]], cab, if k == 3 || k == 6 { plum } else { mint }); } }

    // doors stand in one line from the stern to the cab
    let d1 = b.door("Lock door", stern, way, -1.0, 1.0, [lock, NOROOM], plum);
    b.label(d1, "BILLED BY THE MINUTE");
    let d2 = b.door("Treatment room door", w_lock, way, 1.0, 1.0, [treat, lock], plum);
    b.label(d2, "TREATMENT");
    let d3 = b.door("Ward door", w_ward, way, 1.0, 1.0, [ward, treat], plum);
    b.label(d3, "VENT ON ROOF");
    let d4 = b.door("Cab door", w_cab, way, 1.0, 1.0, [cab, ward], plum);
    b.label(d4, "VENT ON ROOF");

    // ---- keel and decks ----
    let kb = |b: &mut Builder, z0: f32, z1: f32| b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Paint, ink, v(0.0, -1.95, (z0 + z1) * 0.5), v(0.26, 0.12, (z1 - z0) * 0.5));
    let k_ward = kb(&mut b, z_cab + 0.1, z_ward - 0.09);
    let k_treat = kb(&mut b, z_ward + 0.09, z_lock - 0.09);
    let k_lock = kb(&mut b, z_lock + 0.09, z_stern - 0.1);
    b.parts[w_ward].anchor = true;
    for (k, f, z, s) in [(k_ward, w_cab, z_cab + 0.6, 1.0f32), (k_ward, w_ward, z_ward - 0.6, -1.0), (k_treat, w_ward, z_ward + 0.6, 1.0), (k_treat, w_lock, z_lock - 0.6, -1.0), (k_lock, w_lock, z_lock + 0.6, 1.0), (k_lock, stern, z_stern - 0.6, -1.0)] { b.join(k, f, v(0.9 * s, -1.95, z)); }
    let mut deck = vec![];
    for (z0, z1, fa, fb, w) in [(z_cab + 0.1, z_ward - 0.09, w_cab, w_ward, 1.75f32), (z_ward + 0.09, z_lock - 0.09, w_ward, w_lock, 1.75), (z_lock + 0.09, z_stern - 0.1, w_lock, stern, 1.75), (-9.0f32, z_cab - 0.1, f_cab, w_cab, 1.0)] {
        let d = b.bx("Deck plate", Style::Deck, Bay::Press, Mat::Paint, if w > 1.5 { cream } else { slate }, v(0.0, -1.77, (z0 + z1) * 0.5), v(w, 0.05, (z1 - z0) * 0.5));
        if w > 1.5 { b.join(d, fa, v(1.3, -1.0, z0 + 0.6)); } else { b.join(d, fa, v(0.8, -1.3, -7.2)); }
        b.join(d, fb, v(-1.4 * w / 1.75, -1.0, z1 - 0.6));
        deck.push(d);
    }
    let (d_ward, d_treat, d_lock, d_cab) = (deck[0], deck[1], deck[2], deck[3]);
    let fl = -1.72f32;

    // ---- engines, out ahead on spars ----
    let turn = 20f32.to_radians();
    let mut roots = vec![];
    for x in [-1.0f32, 1.0] {
        let m = |p: V3| v(p.x * x, p.y, p.z);
        let root = b.bx("Spar root", Style::Pylon, Bay::Press, Mat::Paint, slate, m(v(1.84, -0.35, -6.78)), v(0.26, 1.34, 0.68));
        b.parts[root].rooms = [cab, NOROOM];
        b.seam(root, w_cab, m(v(2.0, 0.3, -6.09)), Y, X * x, Z, v(0.38, 0.2, 0.14), Kind::Weld, Line::None, true);
        b.seam(root, w_cab, m(v(2.0, -1.0, -6.09)), Y, X * x, Z, v(0.38, 0.2, 0.14), Kind::Weld, Line::None, true);
        b.seam(root, f_cab, m(v(1.72, -0.35, -7.45)), Y, X * x, Z, v(0.38, 0.2, 0.14), Kind::Weld, Line::None, true);
        let spar = b.beam("Engine spar", Style::Beam, Bay::Press, Mat::Paint, white, m(v(2.2, -0.1, -6.9)), m(v(4.72, 0.0, -10.75)), 0.17, 0.3);
        b.join(spar, root, m(v(2.7, 0.9, -7.0)));
        b.join(spar, root, m(v(2.7, -1.1, -7.0)));
        let d = v(x * turn.sin(), 0.0, turn.cos());
        let mid = m(v(5.45, 0.0, -11.3));
        let e = b.rod("Ambulance engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, mid - d * 1.9, mid + d * 1.9, 0.72, 0.72);
        b.join(e, spar, m(v(4.6, 0.9, -10.9)));
        b.join(e, spar, m(v(4.6, -0.9, -10.9)));
        let n = b.bell("Engine bell", mid + d * 1.93, mid + d * 3.5, 0.4, 0.88);
        b.join(n, e, mid + d * 2.1 + Y);
        roots.push((x, root, spar));
    }

    // ---- roof: reaction water, radiators ----
    for &(x, _, spar) in &roots {
        let m = |p: V3| v(p.x * x, p.y, p.z);
        let t = b.rod("Reaction tank", Style::Tank, Bay::Workshop, Mat::Steel, steel, m(v(0.68, 3.12, -5.5)), m(v(0.68, 3.12, -0.1)), 0.58, 0.58);
        for (z, s) in [(-4.6f32, 0usize), (-1.0, 1)] {
            let sd = b.bx("Tank saddle", Style::Pylon, Bay::Press, Mat::Paint, plum, m(v(0.68, 2.455, z)), v(0.44, 0.1, 0.16));
            b.join(sd, sk[s][11].unwrap(), m(v(1.3, 2.6, z)));
            b.join(t, sd, m(v(1.4, 2.7, z)));
        }
        let p = b.run("Water line", Role::Plain, &[m(v(0.68, 3.12, -5.6)), m(v(0.68, 3.12, -6.1)), m(v(2.45, 1.4, -6.5)), m(v(2.45, 0.45, -7.4))], 0.09, c(0xb9bfb8));
        b.join_as(p, t, m(v(0.68, 3.9, -5.6)), Kind::Collar, Line::None);
        b.join_as(p, spar, m(v(2.9, 0.7, -7.5)), Kind::Collar, Line::None);
        let r = b.bx("Radiator", Style::Radiator, Bay::Press, Mat::Dark, ink, m(v(0.85, 2.86, 3.8)), v(0.72, 0.05, 1.9));
        for z in [2.4f32, 5.2] {
            let ft = b.bx("Radiator foot", Style::Pylon, Bay::Press, Mat::Steel, steel, m(v(0.85, 2.58, z)), v(0.14, 0.22, 0.14));
            b.join(ft, sk[2][11].unwrap(), m(v(1.4, 2.6, z)));
            b.join(r, ft, m(v(1.4, 2.7, z)));
        }
    }

    // ---- ward coils, slung low ----
    let zc = -2.8f32;
    let mut coils = vec![];
    for x in [1.0f32, -1.0] {
        let m = |p: V3| v(p.x * x, p.y, p.z);
        let k = b.rod("Ward coil", Style::Coil, Bay::Workshop, Mat::Copper, white, m(v(4.6, -4.6, zc - 1.1)), m(v(4.6, -4.6, zc + 1.1)), 0.42, 0.42);
        b.role(k, Role::Coil);
        for (z, s) in [(zc - 0.75, 0usize), (zc + 0.75, 1)] {
            let arm = b.beam("Coil arm", Style::Truss, Bay::Press, Mat::Paint, plum, m(v(1.5, -2.5, z)), m(v(4.28, -4.34, z)), 0.12, 0.16);
            b.join_as(arm, sk[s][5].unwrap(), m(v(1.0, -2.7, z)), Kind::Weld, Line::None);
            b.join(arm, k, m(v(4.0, -4.0, z)));
        }
        coils.push(k);
    }

    // ---- scanner: two drums above and below the table ----
    let zs = 3.1f32;
    let low = b.rod("Scan coil", Style::Coil, Bay::Workshop, Mat::Copper, white, v(1.11, fl + 0.01, zs), v(1.11, fl + 0.61, zs), 0.62, 0.62);
    let top = b.rod("Scan coil", Style::Coil, Bay::Workshop, Mat::Copper, white, v(1.11, 0.95, zs), v(1.11, 1.55, zs), 0.62, 0.62);
    for k in [low, top] { b.role(k, Role::Coil); }
    b.join(low, d_treat, v(0.3, fl + 0.3, zs));
    let gm = v(1.2, 0.05, zs + 0.86);
    let gan = b.part("Scan gantry", Style::Pylon, Bay::Press, Mat::Paint, mint, vec![
        Prim::new(Form::Box, v(0.08, 1.75, 0.15)).at(v(-0.25, 0.0, 0.0), QI), Prim::new(Form::Box, v(0.08, 1.75, 0.15)).at(v(0.25, 0.0, 0.0), QI),
        Prim::new(Form::Box, v(0.17, 0.05, 0.09)).at(v(0.0, -0.45, 0.0), QI), Prim::new(Form::Box, v(0.17, 0.05, 0.09)).at(v(0.0, 0.55, 0.0), QI),
        Prim::new(Form::Box, v(0.42, 0.09, 0.32)).at(v(0.0, -1.66, 0.0), QI), Prim::new(Form::Box, v(0.24, 0.18, 0.68)).at(v(0.0, 1.69, -0.68), QI),
    ], gm, QI);
    b.join(gan, d_treat, v(0.6, fl + 0.3, zs + 1.2));
    b.join(top, gan, v(0.3, 1.6, zs));
    let table = b.bx("Treatment table", Style::Bunk, Bay::Workshop, Mat::Dark, white, v(1.2, -0.45, zs - 0.25), v(0.36, 0.14, 0.95));
    let post = b.bx("Table post", Style::Pylon, Bay::Press, Mat::Steel, steel, v(1.2, -1.16, zs - 1.0), v(0.16, 0.555, 0.16));
    b.join(post, d_treat, v(0.7, fl + 0.3, zs - 1.0));
    b.join(table, post, v(0.6, -0.9, zs - 1.0));

    // ---- power ----
    let wt = c(0x1c1d20);
    let supply = |b: &mut Builder, z: f32, zb: f32, d: usize, label: &'static str| {
        let i = b.bx("Battery bank", Style::Battery, Bay::Workshop, Mat::Dark, green, v(1.45, fl + 0.57, z), v(0.4, 0.57, 0.55));
        b.role(i, Role::Source);
        b.join(i, d, v(0.7, fl + 0.3, z));
        let k = b.bx("Breaker", Style::Breaker, Bay::Workshop, Mat::Paint, c(0xc08a2c), v(1.5, fl + 0.72, zb), v(0.22, 0.7, 0.36));
        b.role(k, Role::Breaker);
        b.label(k, label);
        b.join(k, d, v(1.5, fl + 0.3, zb - 0.8));
        b.join_as(k, i, v(1.4, fl + 1.6, (z + zb) * 0.5), Kind::Plug, Line::Power);
        k
    };
    let main = supply(&mut b, 9.75, 8.78, d_lock, "MAINS");
    let standby = supply(&mut b, -3.35, -4.32, d_ward, "STANDBY");
    let (xo, xi, yw) = (2.29f32, 1.99f32, 1.3f32);
    let w_main = b.run("Power run", Role::Wire, &[v(1.5, -0.22, 8.78), v(1.5, 0.5, 8.78), v(xi, yw, 8.78)], 0.08, wt);
    b.join_as(w_main, main, v(1.0, 0.1, 8.78), Kind::Plug, Line::Power);
    let w_aft = b.run("Power run", Role::Wire, &[v(xo, yw, 8.78), v(xo, yw, zs - 0.2)], 0.08, wt);
    b.join_as(w_aft, w_main, v(2.2, yw + 0.9, 8.78), Kind::Plug, Line::Power);
    b.join(w_aft, sk[2][2].unwrap(), v(2.5, yw + 0.6, 5.0));
    let w_scan = b.run("Power run", Role::Wire, &[v(xi, yw, zs), v(xi, 0.1, zs), v(xi, -0.9, zs)], 0.08, wt);
    b.join_as(w_scan, w_aft, v(2.2, yw + 0.9, zs), Kind::Plug, Line::Power);
    b.join_as(w_scan, top, v(1.7, 0.5, zs - 0.6), Kind::Plug, Line::Power);
    b.join_as(w_scan, low, v(1.7, -0.7, zs - 0.6), Kind::Plug, Line::Power);
    let w_fore = b.run("Power run", Role::Wire, &[v(xo, yw, zs - 0.32), v(xo, yw, -4.32)], 0.08, wt);
    b.join_as(w_fore, w_aft, v(2.9, yw + 0.5, zs - 0.26), Kind::Plug, Line::Power);
    b.join(w_fore, sk[1][2].unwrap(), v(2.5, yw + 0.6, -1.2));
    let w_stand = b.run("Power run", Role::Wire, &[v(1.5, -0.22, -4.32), v(1.5, 0.5, -4.32), v(xi, yw, -4.32)], 0.08, wt);
    b.join_as(w_stand, standby, v(1.0, 0.1, -4.32), Kind::Plug, Line::Power);
    b.join_as(w_stand, w_fore, v(2.2, yw + 0.9, -4.32), Kind::Plug, Line::Power);
    let w_drop = b.run("Power run", Role::Wire, &[v(xo + 0.02, yw - 0.16, zc), v(xo + 0.02, -1.9, zc), v(4.55, -4.12, zc)], 0.08, wt);
    b.join_as(w_drop, w_fore, v(2.9, yw, zc + 0.5), Kind::Plug, Line::Power);
    b.join(w_drop, sk[0][2].unwrap(), v(2.6, -0.4, zc - 0.6));
    b.join_as(w_drop, coils[0], v(5.0, -3.6, zc), Kind::Plug, Line::Power);
    let w_belly = b.run("Power run", Role::Wire, &[v(4.12, -4.6, zc), v(3.6, -4.6, zc), v(1.4, -2.56, zc), v(-1.4, -2.56, zc), v(-3.6, -4.6, zc), v(-4.12, -4.6, zc)], 0.08, wt);
    for (k, x) in [(coils[0], 1.0f32), (coils[1], -1.0)] { b.join_as(w_belly, k, v(x * 3.7, -5.2, zc), Kind::Plug, Line::Power); }
    b.join(w_belly, sk[1][5].unwrap(), v(0.5, -2.9, zc + 0.5));

    // ---- vents ----
    let valve = |b: &mut Builder, a: V3, d: V3, room: u8, on: usize, hint: V3| {
        let i = b.rod("Air valve", Style::Valve, Bay::Workshop, Mat::Paint, c(0x2f6fb0), a, a + d * 0.32, 0.2, 0.2);
        b.role(i, Role::AirValve);
        b.parts[i].rooms = [room, NOROOM];
        b.join(i, on, hint);
    };
    valve(&mut b, v(-1.5, -0.2, z_lock + 0.08), Z, treat, w_lock, v(-1.5, 0.5, z_lock + 0.4));
    valve(&mut b, v(0.0, 2.36, -5.62), Y, ward, sk[0][11].unwrap(), v(0.0, 2.9, -6.4));
    valve(&mut b, v(0.6, 1.51, -6.8), Y, cab, cs[1][11].unwrap(), v(0.0, 1.7, -6.8));

    // ---- stern: docking collar and bumpers ----
    let ring = |b: &mut Builder, name, style, mat, tint, z: f32, hz: f32, r: f32, t: f32| {
        // mitred plates, so the ring closes at every corner
        let (k, turn) = ((std::f32::consts::PI / 16.0).tan(), std::f32::consts::TAU / 16.0);
        let mut prims: Vec<Prim> = (0..16).map(|i| {
            let a = (i as f32 + 0.5) * turn;
            let d = v(a.sin(), a.cos(), 0.0);
            let (i, o) = ((r - t) * k, (r + t) * k);
            Prim::new(Form::Plate([-i, i, -o, o]), v(o, hz, t)).at(d * r, Q::axes(v(d.y, -d.x, 0.0), -Z, d))
        }).collect();
        // three guide petals lean in and line the other ship up
        if hz > 0.2 { for i in 0..3 { let a = (i as f32 / 3.0) * std::f32::consts::TAU; let d = v(a.sin(), a.cos(), 0.0); let out = (Z - d * 0.45).norm(); prims.push(Prim::new(Form::Box, v(0.24, 0.035, 0.3)).at(d * (r - t - 0.12) + Z * (hz + 0.24), Q::axes(v(d.y, -d.x, 0.0), v(d.y, -d.x, 0.0).cross(-out), out))); } }
        b.part(name, style, Bay::Press, mat, tint, prims, v(0.0, 0.0, z), QI)
    };
    let collar = ring(&mut b, "Docking collar", Style::Pylon, Mat::Steel, mint, z_stern + 0.52, 0.42, 1.78, 0.12);
    for a in [45.0f32, 135.0, 225.0, 315.0] { let d = v(a.to_radians().sin(), a.to_radians().cos(), 0.0); b.join_as(collar, stern, d * 2.5 + Z * (z_stern + 0.2), Kind::Latch, Line::None); }
    let seal = ring(&mut b, "Collar seal", Style::Pylon, Mat::Rubber, ink, z_stern + 1.05, 0.09, 1.78, 0.16);
    for x in [-1.0f32, 1.0] { b.join(seal, collar, v(x * 2.4, 0.4, z_stern + 1.1)); }
    for (x, y) in [(-1.0f32, 1.0f32), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        let f = b.rod("Stern bumper", Style::Fender, Bay::Workshop, Mat::Rubber, ink, v(x * 1.78, y * 1.95, z_stern + 0.09), v(x * 1.78, y * 1.95, z_stern + 0.75), 0.17, 0.17);
        b.join(f, stern, v(x * 1.3, y * 2.3, z_stern + 0.4));
    }
    for x in [-1.0f32, 1.0] {
        let l = b.rod("Search light", Style::Gauge, Bay::Workshop, Mat::Dark, ink, v(x * 1.35, 2.62, 9.7), v(x * 1.35, 2.62, 10.3), 0.18, 0.26);
        b.join(l, sk[3][11].unwrap(), v(x * 0.9, 2.7, 9.9));
    }
    // cold gas thrusters for docking, clear of the collar and the cab
    for (y, z, s) in [(-0.95f32, 10.0f32, 3usize), (-0.9, -5.3, 0)] {
        for (x, f) in [(1.0f32, 2usize), (-1.0, 8)] {
            let t = b.bx("Docking thruster", Style::Pod, Bay::Workshop, Mat::Dark, ink, v(x * 2.42, y, z), v(0.21, 0.26, 0.4));
            b.join(t, sk[s][f].unwrap(), v(x * 2.5, y + 0.8, z));
        }
    }

    // ---- stretcher lock ----
    for (y, n) in [(-0.85f32, 0), (0.35, 1)] {
        let s = b.bx("Stretcher", Style::Bunk, Bay::Workshop, Mat::Dark, plum, v(-1.72, y, 9.2), v(0.3, 0.13, 0.95));
        let r = b.bx("Stretcher rack", Style::Beam, Bay::Press, Mat::Steel, steel, v(-1.78, y - 0.21, 9.2), v(0.24, 0.07, 1.0));
        b.join(r, sk[3][8].unwrap(), v(-1.7, y - 0.5, 9.2 + 0.5 - n as f32));
        b.join(s, r, v(-1.1, y - 0.1, 9.6));
    }
    for i in 0..2 {
        let z = 7.82 + i as f32 * 0.02;
        let x = 1.68 - i as f32 * 0.52;
        let t = b.rod("Oxygen bottle", Style::Pod, Bay::Workshop, Mat::Paint, white, v(x, fl, z), v(x, fl + 1.25, z), 0.2, 0.2);
        b.label(t, "OXYGEN");
        b.join(t, d_lock, v(x - 0.1, fl + 0.3, z + 0.6));
    }

    // ---- treatment room ----
    let meter = |b: &mut Builder, name, p: V3, h: V3| b.bx(name, Style::Meter, Bay::Workshop, Mat::Paint, white, p, h);
    let sink = b.bx("Scrub sink", Style::Locker, Bay::Workshop, Mat::Steel, steel, v(-1.45, fl + 0.45, 6.32), v(0.35, 0.45, 0.6));
    b.join(sink, d_treat, v(-0.7, fl + 0.3, 6.32));
    let drug = b.bx("Drug cabinet", Style::Locker, Bay::Vault, Mat::Paint, mint, v(-1.45, fl + 0.95, 4.3), v(0.35, 0.95, 0.5));
    b.label(drug, "METERED");
    b.join(drug, d_treat, v(-0.7, fl + 0.3, 4.3));
    let con = b.bx("Scan console", Style::Console, Bay::Workshop, Mat::Dark, plum, v(-1.42, fl + 0.55, 1.75), v(0.42, 0.55, 0.62));
    b.join(con, d_treat, v(-0.6, fl + 0.3, 1.75));
    // a lead screen hides the scanner and the ward door from the waiting end; the way on bends round it, through the coils' reach
    let screen = b.bx("Lead screen", Style::Pylon, Bay::Press, Mat::Paint, white, v(-0.48, 0.18, 5.55), v(1.48, 1.85, 0.05));
    b.label(screen, "WAIT BEHIND SCREEN");
    for x in [-1.45f32, 0.3] { b.join(screen, d_treat, v(x, fl + 0.3, 5.2)); }
    let lampb = b.rod("Surgery lamp", Style::Gauge, Bay::Workshop, Mat::Paint, white, v(1.15, 2.1, 1.45), v(1.15, 1.5, 1.45), 0.2, 0.46);
    b.join(lampb, sk[2][11].unwrap(), v(1.15, 2.0, 0.8));
    let wall = sk[2][8].unwrap();
    let view = b.bx("Scan viewer", Style::Meter, Bay::Workshop, Mat::Dark, plum, v(-1.95, 0.42, 1.75), v(0.09, 0.36, 0.62));
    b.join(view, wall, v(-1.95, 1.3, 1.75));
    let cup = b.bx("Wall locker", Style::Locker, Bay::Press, Mat::Paint, mint, v(-1.82, 0.72, 6.32), v(0.22, 0.34, 0.66));
    b.join(cup, wall, v(-1.85, 1.6, 6.25));
    let rail = b.rod("Gas rail", Style::Pipe, Bay::Press, Mat::Steel, steel, v(-1.93, 0.86, 2.75), v(-1.93, 0.86, 5.1), 0.06, 0.06);
    for z in [3.0f32, 4.85] { b.join(rail, wall, v(-1.93, 1.6, z)); }
    for z in [3.55f32, 4.35] {
        let jar = b.rod("Suction jar", Style::Pod, Bay::Workshop, Mat::Paint, white, v(-1.9, 0.38, z), v(-1.9, 0.8, z), 0.13, 0.13);
        b.join(jar, rail, v(-1.5, 0.85, z));
    }
    let tm = meter(&mut b, "Time meter", v(-1.45, fl + 1.16, 6.2), v(0.12, 0.25, 0.3));
    b.join(tm, sink, v(-1.45, fl + 1.1, 7.1));

    // ---- ward ----
    let bed = |b: &mut Builder, x: f32, z: f32, bed_no: &'static str| {
        let k = b.bx("Ward bed", Style::Bunk, Bay::Workshop, Mat::Dark, white, v(x * 1.42, fl + 0.45, z), v(0.45, 0.45, 0.98));
        b.join(k, d_ward, v(x * 0.4, fl + 0.3, z));
        b.label(k, bed_no);
        let h = Prim::new(Form::Box, v(0.1, 0.24, 0.24));
        let post = Prim::new(Form::Box, v(0.04, 0.13, 0.05)).at(v(-x * 0.02, -0.36, -0.1), QI);
        let k2 = b.part("Bed meter", Style::Meter, Bay::Workshop, Mat::Paint, white, vec![h, post], v(x * 1.76, fl + 1.41, z - 0.72), QI);
        b.join(k2, k, v(x * 1.76, fl + 1.0, z - 1.5));
        k2
    };
    let m1 = bed(&mut b, -1.0, -1.15, "BED 2");
    let m2 = bed(&mut b, -1.0, -3.2, "BED 1");
    bed(&mut b, 1.0, -1.15, "BED 3");
    // the beds have a reserve of their own under the floor, wired straight to them
    let (xr, yr) = (-0.95f32, -2.0f32);
    let bank = b.bx("Battery bank", Style::Battery, Bay::Workshop, Mat::Dark, green, v(xr, yr, -0.85), v(0.4, 0.15, 0.55));
    b.role(bank, Role::Source);
    b.join(bank, d_ward, v(-0.42, -2.0, -0.85));
    let spare = b.bx("Breaker", Style::Breaker, Bay::Workshop, Mat::Paint, c(0xc08a2c), v(xr, yr, -1.75), v(0.28, 0.14, 0.28));
    b.role(spare, Role::Breaker);
    b.label(spare, "RESERVE");
    b.join(spare, d_ward, v(-0.45, -2.0, -1.75));
    b.join_as(spare, bank, v(xr, -2.5, -1.43), Kind::Plug, Line::Power);
    let riser = b.run("Power run", Role::Wire, &[v(-1.3, yr, -1.75), v(-1.68, yr, -1.75), v(-1.92, -1.78, -1.85), v(-1.92, -0.42, -2.05)], 0.06, wt);
    b.join_as(riser, spare, v(-1.27, -2.5, -1.75), Kind::Plug, Line::Power);
    let rail = b.run("Power run", Role::Wire, &[v(-1.8, -0.28, -3.7), v(-1.8, -0.28, -1.72)], 0.05, wt);
    b.join_as(rail, riser, v(-1.5, -0.2, -2.1), Kind::Plug, Line::Power);
    b.join_as(rail, m2, v(-1.4, 0.0, -3.8), Kind::Plug, Line::Power);
    b.join_as(rail, m1, v(-1.4, 0.0, -1.8), Kind::Plug, Line::Power);
    let linen = b.bx("Linen locker", Style::Locker, Bay::Vault, Mat::Paint, mint, v(1.45, fl + 0.95, -2.46), v(0.38, 0.95, 0.32));
    b.label(linen, "LINEN");
    b.join(linen, d_ward, v(0.7, fl + 0.3, -2.46));
    let chest = b.crate_("Blood chest", plum, v(-1.45, fl + 0.4, -5.1), v(0.4, 0.4, 0.5));
    b.label(chest, "KEEP COLD");
    b.join(chest, d_ward, v(-0.7, fl + 0.3, -5.1));

    // ---- cab ----
    let desk = b.bx("Flight desk", Style::Console, Bay::Workshop, Mat::Dark, plum, v(0.0, fl + 0.42, -8.65), v(0.85, 0.42, 0.28));
    b.join(desk, d_cab, v(0.0, fl + 0.3, -8.1));
    for x in [-1.0f32, 1.0] {
        let s = b.bx("Seat", Style::Seat, Bay::Workshop, Mat::Dark, green, v(x * 0.55, fl + 0.45, -7.85), v(0.3, 0.45, 0.32));
        b.join(s, d_cab, v(x * 0.55, fl + 0.3, -7.2));
    }

    // ---- lights ----
    let (clean, soft_) = (v(0.86, 0.96, 1.0) * 5.0, v(1.0, 0.82, 0.6) * 4.6);
    let mut l = |p: usize, at: V3, d: V3, col: V3, r: u8| { let (lo, hi) = (b.rooms[r as usize].lo, b.rooms[r as usize].hi); b.lamp(p, at, d, col, lo, hi); };
    l(w_lock, v(0.0, 1.95, z_lock + 0.2), v(0.0, -0.8, 0.6), clean, lock);
    l(w_lock, v(0.0, 1.95, z_lock - 0.2), v(0.0, -0.8, -0.6), clean, treat);
    l(w_ward, v(0.0, 1.95, z_ward + 0.2), v(0.0, -0.8, 0.6), clean, treat);
    l(lampb, v(1.15, 1.42, 1.45), v(-0.1, -1.0, 0.25), v(1.0, 0.95, 0.85) * 4.0, treat);
    l(sk[2][11].unwrap(), v(-0.8, 2.0, 4.0), v(-0.75, -0.65, 0.0), clean * 0.7, treat);
    l(w_ward, v(0.0, 1.95, z_ward - 0.2), v(0.0, -0.8, -0.6), soft_, ward);
    l(w_cab, v(0.0, 1.95, z_cab + 0.2), v(0.0, -0.8, 0.6), soft_, ward);
    l(w_cab, v(0.0, 1.2, z_cab - 0.2), v(0.0, -0.7, -0.6), soft_, cab);
    b.finish(5, v(10.0, 4.0, 14.0))
}
