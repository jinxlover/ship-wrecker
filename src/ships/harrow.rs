//! Patient Harrow, a lane sweeper: a wide toothed beam of magnets, a chute behind it and a low open barge to catch what they drop.
//!
//! The poles face aft. When a keeper closes a magnet, a gentle push from the engine leaves the catch behind, and it falls
//! down the chute into the hold. On this ship bare metal is steel and everything painted is not.
use super::*;

/// What each piece of steel weighs, in kilograms. The bay sets the mass of everything else.
const STEEL: [(&str, f32); 21] = [
    ("Keeper", 600.0), ("Lost anchor", 520.0), ("Lost girder", 260.0), ("Lost hatch", 150.0), ("Swept scrap", 90.0), ("Scrap bale", 340.0),
    ("Boom brace", 210.0), ("Steering jet", 380.0), ("Chute rail", 160.0), ("Chute gate", 420.0), ("Gate winch", 240.0), ("Wear plate", 300.0),
    ("Hold floor", 900.0), ("Deck plate", 650.0), ("Keel beam", 520.0), ("Locker", 110.0), ("Tool chest", 90.0), ("Slow engine", 5200.0), ("Power plant", 900.0), ("Argon tank", 420.0), ("Field shield", 380.0),
];

pub fn build(mut b: Builder) -> Ship {
    let (ochre, bone, slate, ink, moss, scale, rust, bronze) = (c(0xc79a2e), c(0xb9b6a6), c(0x5e6870), c(0x24272c), c(0x55644c), c(0x4b4f55), c(0x7a4a34), c(0x8a5e34));
    let o = chamfered(0.7, 0.5);
    let st = [Station(-5.0, 3.0, 1.9, 0.0), Station(-0.8, 3.0, 1.9, 0.0), Station(3.2, 3.0, 1.9, 0.0), Station(7.0, 3.0, 1.9, 0.0), Station(10.0, 2.3, 1.6, 0.0)];
    let cabin = b.room("crew cabin", v(-2.86, -1.76, 3.27), v(2.86, 1.76, 6.93), 1.0);
    let mach = b.room("machine room", v(-2.86, -1.76, 7.07), v(2.86, 1.76, 9.92), 0.0);
    let cab = b.room("sweep cab", v(-2.2, 2.55, 3.45), v(2.2, 4.75, 6.75), 1.0);

    // ---- hull: an open hold, a cabin, a machine room ----
    let (d_hold, d_mach) = ((1.05f32, 0.62f32, -1.25f32, 0.8f32), (-1.05f32, 0.62f32, -1.25f32, 0.8f32));
    let f0 = b.ring(st[0], &o, 0.15, ochre);
    let f1 = b.ring(st[1], &o, 0.15, slate);
    let w2 = b.bulkhead("Bulkhead", st[2], &o, 0.15, 0.14, moss, Some(d_hold));
    let w3 = b.bulkhead("Bulkhead", st[3], &o, 0.15, 0.14, moss, Some(d_mach));
    let stern = b.bulkhead("Stern plate", st[4], &o, 0.0, 0.16, slate, None);
    for f in [f0, f1] { b.parts[f].mat = Mat::Paint; }
    b.parts[w2].rooms = [cabin, NOROOM];
    b.parts[w3].rooms = [cabin, mach];
    b.parts[stern].rooms = [mach, NOROOM];
    let sk = b.loft(&st, &o, &[f0, f1, w2, w3, stern], &[NOROOM, NOROOM, cabin, mach], |s, i| {
        let p = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });
        match (s, i) {
            (0 | 1, 7) => None,
            (0 | 1, 0 | 6) => p("Hold coaming", ochre, if s == 0 { "OPEN HOLD" } else { "" }),
            (0, 1 | 5) => p("Side plate", bone, "PATIENT HARROW"),
            (1, 1 | 5) => p("Side plate", bone, "FIELD REACHES 8 M"),
            (2, 1 | 5) => p("Side plate", moss, ""),
            (2, 7) => skin("Roof plate", bone),
            (2, 0 | 6) => p("Shoulder plate", moss, "LS-12"),
            (_, 3) => skin("Belly plate", ink),
            (_, 2 | 4) => skin("Bilge plate", slate),
            _ => skin("Tail panel", if i % 2 == 0 { slate } else { moss }),
        }
    });
    let dr = b.door("Hold door", w2, d_hold, 1.0, -1.0, [cabin, NOROOM], ochre);
    b.label(dr, "AIR BEHIND");
    b.door("Machine room door", w3, d_mach, -1.0, 1.0, [cabin, mach], ochre);

    // ---- keel and floors, all steel ----
    let kb = |b: &mut Builder, z0: f32, z1: f32| b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Steel, scale, v(0.0, -1.58, (z0 + z1) * 0.5), v(0.26, 0.15, (z1 - z0) * 0.5));
    let (k0, k1, keel) = (kb(&mut b, -4.86, -0.94), kb(&mut b, -0.66, 3.12), kb(&mut b, 3.28, 6.92));
    b.parts[keel].anchor = true;
    for (k, f, z, s) in [(k0, f0, -4.4, 1.0f32), (k0, f1, -1.4, -1.0), (k1, f1, -0.2, 1.0), (k1, w2, 2.6, -1.0), (keel, w2, 3.8, 1.0), (keel, w3, 6.4, -1.0)] { b.join(k, f, v(0.9 * s, -1.5, z)); }
    let mut deck = vec![];
    for (name, z0, z1, fa, fb, hw) in [("Hold floor", -4.84f32, -0.96f32, f0, f1, 2.25f32), ("Hold floor", -0.64, 3.1, f1, w2, 2.25), ("Deck plate", 3.3, 6.9, w2, w3, 2.25), ("Deck plate", 7.1, 9.7, w3, stern, 1.75)] {
        let d = b.bx(name, Style::Deck, Bay::Press, Mat::Steel, scale, v(0.0, -1.36, (z0 + z1) * 0.5), v(hw, 0.05, (z1 - z0) * 0.5));
        b.join(d, fa, v(1.2, -0.7, z0 + 0.6));
        b.join(d, fb, v(-1.2, -0.7, z1 - 0.6));
        deck.push(d);
    }

    // ---- the hold: wear plates on the sides, a magnet in the floor and the last catch on it ----
    for x in [-1.0f32, 1.0] {
        for (s, z0, z1) in [(0usize, -4.8f32, -1.0f32), (1, -0.6, 3.05)] {
            let w = b.bx("Wear plate", Style::Deck, Bay::Press, Mat::Steel, rust, v(x * 2.8, 0.0, (z0 + z1) * 0.5), v(0.045, 0.8, (z1 - z0) * 0.5));
            let side = sk[s][if x > 0.0 { 1 } else { 5 }].unwrap();
            for z in [z0 + 0.5, z1 - 0.5] { b.join(w, side, v(x * 2.75, 1.2, z)); }
        }
    }
    let mag = |b: &mut Builder, label, pos, rot| {
        let i = b.part(match label { "HOLD" => "Hold magnet", "ENGINE" => "Engine magnet", _ => "Sweep magnet" }, Style::Magnet, Bay::Vault, Mat::Dark, ink, vec![Prim::new(Form::Box, v(1.1, 0.5, 0.34))], pos, rot);
        b.role(i, Role::Magnet);
        b.label(i, label);
        b.parts[i].mass = 780.0;
        // the magnets are what this ship was built around, and most of what it is still worth
        b.parts[i].value *= 4.6;
        i
    };
    let keeper = |b: &mut Builder, pos: V3, rot: Q| {
        let i = b.part("Keeper", Style::Keeper, Bay::Vault, Mat::Steel, scale, vec![Prim::new(Form::Box, v(0.36, 0.13, 1.15))], pos, rot);
        b.role(i, Role::Keeper);
        i
    };
    let hold = mag(&mut b, "HOLD", v(0.0, -0.96, 0.9), Q::axes(X, -Z, Y));
    for x in [-0.8f32, 0.8] { b.join_as(hold, deck[1], v(x, -0.9, 0.9 - 0.95 * x.signum()), Kind::Bracket, Line::None); }
    for (x, z, h) in [(-1.68f32, 0.75f32, 0.48f32), (1.7, 1.05, 0.5)] {
        let k = b.bx("Scrap bale", Style::Scrap, Bay::Press, Mat::Rust, rust, v(x, -1.3 + h, z), v(h, h, 0.55));
        b.join_as(k, hold, v(x * 0.7, 0.4, z), Kind::Grip, Line::None);
    }
    for (x, z) in [(-0.45f32, -0.12f32), (0.5, 1.92)] {
        let k = b.bx("Swept scrap", Style::Scrap, Bay::Press, Mat::Rust, scale, v(x, -0.98, z), v(0.5, 0.3, 0.48));
        b.join_as(k, hold, v(x, 0.3, z), Kind::Grip, Line::None);
    }
    // its keeper hangs right over it: cut loose, the field takes it down on to the poles
    let bridge = b.bx("Hold truss", Style::Truss, Bay::Press, Mat::Paint, ochre, v(0.0, 1.42, 0.9), v(2.2, 0.13, 0.3));
    for x in [-1.0f32, 1.0] { b.join(bridge, sk[1][if x > 0.0 { 0 } else { 6 }].unwrap(), v(x * 2.0, 1.75, 0.9 + x * 0.6)); }
    let k = keeper(&mut b, v(0.0, 1.15, 0.9), Q::axes(-Z, Y, X));
    for x in [-0.8f32, 0.8] { b.join_as(k, bridge, v(x, 1.3, 0.9 + x.signum() * 0.55), Kind::Latch, Line::None); }

    // ---- the chute: a bronze funnel from the magnets to the hold ----
    let (zf, zb, yf) = (-9.9f32, -5.22f32, -1.3f32);
    let floor = Skin { name: "Chute floor", label: "", style: Style::Deck, mat: Mat::Copper, bay: Bay::Workshop, tint: bronze };
    let mid = b.panel(floor, [v(-2.0, yf, zf), v(2.0, yf, zf), v(2.0, yf, zb), v(-2.0, yf, zb)], Y, 0.08, 0.012);
    b.join(mid, f0, v(0.6, -0.6, zb));
    let mut booms = vec![];
    for x in [-1.0f32, 1.0] {
        let boom = b.beam("Boom", Style::Beam, Bay::Press, Mat::Paint, ochre, v(x * 1.85, -1.61, -5.15), v(x * 4.6, -1.61, -11.6), 0.2, 0.22);
        b.join(boom, f0, v(x * 1.7, -2.3, -5.2));
        b.join(boom, f0, v(x * 2.5, -1.7, -5.4));
        b.join(boom, mid, v(x * 1.5, -1.8, -6.6));
        let pan = b.panel(floor, [v(x * 2.0, yf, zf), v(x * 7.9, yf, zf), v(x * 2.85, yf, zb), v(x * 2.0, yf, zb)], Y, 0.08, 0.012);
        b.join(pan, boom, v(x * 4.6, -1.8, -8.6));
        b.join(pan, mid, v(x * 2.0, -0.8, -8.9));
        let wall = b.panel(Skin { name: "Chute wall", label: "", style: Style::Skin, mat: Mat::Paint, bay: Bay::Press, tint: bone },
            [v(x * 7.9, yf + 0.02, zf), v(x * 7.9, 0.8, zf), v(x * 2.85, 0.8, zb), v(x * 2.85, yf + 0.02, zb)], v(x * 4.0, 0.0, 4.0), 0.09, 0.01);
        b.label(wall, "KEEP CLEAR OF POLES");
        for z in [-9.0f32, -6.6] { let w = mix(7.9, 2.85, (z - zf) / (zb - zf)); b.join(wall, pan, v(x * (w - 0.7), -0.8, z)); }
        b.join(wall, f0, v(x * 2.4, 0.2, -5.7));
        let rail = b.bx("Chute rail", Style::Beam, Bay::Press, Mat::Steel, scale, v(x * 1.2, yf + 0.1, -7.5), v(0.12, 0.09, 2.15));
        for z in [-9.0f32, -6.0] { b.join(rail, mid, v(x * 0.7, -0.9, z)); }
        booms.push(boom);
    }
    // a gate shuts the mouth of the hold; it lies flat while the ship sweeps
    let gate = b.bx("Chute gate", Style::Deck, Bay::Press, Mat::Steel, rust, v(0.0, -1.22, -4.0), v(1.75, 0.06, 0.75));
    for x in [-1.0f32, 1.0] {
        b.join(gate, deck[0], v(x * 1.75, -0.7, -4.0 + x * 0.4));
        let w = b.rod("Gate winch", Style::Winch, Bay::Workshop, Mat::Steel, scale, v(x * 1.75, 1.55, -3.9), v(x * 1.75, 1.55, -3.1), 0.3, 0.3);
        b.join(w, sk[0][if x > 0.0 { 0 } else { 6 }].unwrap(), v(x * 1.9, 2.2, -3.5));
    }

    // ---- the sweep beam ----
    let (zb0, yb) = (-11.4f32, 1.0f32);
    let beam = |b: &mut Builder, x0: f32, x1: f32, t: V3| b.beam("Sweep beam", Style::Beam, Bay::Press, Mat::Paint, t, v(x0, yb, zb0), v(x1, yb, zb0), 0.4, 0.45);
    let (bp, bm, bs) = (beam(&mut b, -9.3, -3.17, ochre), beam(&mut b, -3.15, 3.15, ochre), beam(&mut b, 3.17, 9.3, ochre));
    for (x, s) in [(-1.0f32, bp), (1.0, bs)] {
        b.join_as(s, bm, v(x * 3.16, 2.2, zb0), Kind::Collar, Line::None);
        b.join_as(s, bm, v(x * 3.16, -0.2, zb0), Kind::Collar, Line::None);
        let i = if x < 0.0 { 0 } else { 1 };
        let post = b.bx("Beam post", Style::Pylon, Bay::Press, Mat::Paint, ochre, v(x * 4.5, -0.42, zb0), v(0.2, 0.95, 0.24));
        b.join(post, booms[i], v(x * 5.2, -1.2, zb0));
        b.join(post, s, v(x * 5.0, 0.4, zb0 + 0.3));
        // two loaded braces a side: one out to the tip, one over the top
        let foot = b.bx("Brace foot", Style::Pylon, Bay::Press, Mat::Paint, slate, v(x * 3.14, 0.62, -4.5), v(0.12, 0.3, 0.4));
        b.join_as(foot, sk[0][if x > 0.0 { 1 } else { 5 }].unwrap(), v(x * 3.2, 0.0, -4.5), Kind::Weld, Line::None);
        let br = b.rod("Boom brace", Style::Brace, Bay::Press, Mat::Steel, scale, v(x * 3.24, 1.06, -4.6), v(x * 8.7, 1.12, zb0 + 0.53), 0.13, 0.13);
        b.join(br, foot, v(x * 3.5, 0.9, -4.5));
        b.join(br, s, v(x * 8.6, 1.9, zb0 + 0.5));
        let br = b.rod("Boom brace", Style::Brace, Bay::Press, Mat::Steel, scale, v(x * 1.8, 1.88, -5.0), v(x * 4.6, 1.59, zb0), 0.13, 0.13);
        b.join(br, f0, v(x * 1.5, 1.9, -5.3));
        b.join(br, s, v(x * 4.9, 1.8, zb0));
        let jet = b.rod("Steering jet", Style::Engine, Bay::Workshop, Mat::Steel, scale, v(x * 9.73, yb - 0.95, zb0), v(x * 9.73, yb + 0.95, zb0), 0.41, 0.41);
        b.join(jet, s, v(x * 9.3, 2.0, zb0));
        b.join(jet, s, v(x * 9.3, 0.0, zb0));
    }
    for i in 0..12 {
        let x = -8.8 + 1.6 * i as f32;
        let s = if x < -3.16 { bp } else if x > 3.16 { bs } else { bm };
        let t = b.rod("Tine", Style::Tine, Bay::Workshop, Mat::Copper, bronze, v(x, yb - 0.1, zb0 - 0.5), v(x, yb - 2.5, zb0 - 1.5), 0.15, 0.08);
        b.join(t, s, v(x + 0.2, yb + 0.5, zb0 - 0.6));
    }
    // three magnets on its aft face, each with something of its last catch
    let zm = zb0 + 0.42 + 0.34;
    let ms: Vec<usize> = [(-6.4f32, bp, "PORT"), (0.0, bm, "MIDDLE"), (6.4, bs, "STARBOARD")].into_iter().map(|(x, s, n)| {
        let m = mag(&mut b, n, v(x, yb, zm), QI);
        b.join(m, s, v(x - 0.6, yb + 1.4, zm - 0.3));
        b.join(m, s, v(x + 0.6, yb - 1.4, zm - 0.3));
        m
    }).collect();
    let find = |b: &mut Builder, m: usize, name, p: V3, h: V3| { let k = b.bx(name, Style::Scrap, Bay::Press, Mat::Rust, if name == "Lost hatch" { scale } else { rust }, p, h); b.join_as(k, m, p + v(0.3, 0.3, 0.0), Kind::Grip, Line::None); };
    find(&mut b, ms[2], "Lost girder", v(6.7, yb + 0.72, zm), v(1.6, 0.2, 0.22));
    find(&mut b, ms[2], "Lost hatch", v(6.2, yb - 0.6, zm - 0.08), v(0.65, 0.08, 0.42));
    find(&mut b, ms[1], "Lost hatch", v(-0.3, yb + 0.6, zm - 0.08), v(0.65, 0.08, 0.42));
    find(&mut b, ms[1], "Swept scrap", v(0.2, yb - 0.8, zm), v(0.55, 0.28, 0.34));
    find(&mut b, ms[0], "Swept scrap", v(-6.0, yb + 0.78, zm), v(0.6, 0.26, 0.34));
    // the find of the last sweep lies right across the port poles
    let zp = zm + 0.34;
    let anchor = b.part("Lost anchor", Style::Scrap, Bay::Press, Mat::Rust, rust, vec![
        Prim::new(Form::Box, v(1.5, 0.15, 0.13)),
        Prim::new(Form::Box, v(0.14, 0.75, 0.13)).at(v(-1.2, 0.0, 0.0), QI),
        Prim::new(Form::Cone(0.3, 0.05), v(0.3, 0.3, 0.3)).at(v(-0.95, 0.62, 0.0), Q::frame(X, Y)),
        Prim::new(Form::Cone(0.3, 0.05), v(0.3, 0.3, 0.3)).at(v(-0.95, -0.62, 0.0), Q::frame(X, Y)),
        Prim::new(Form::Cone(0.24, 0.24), v(0.24, 0.24, 0.07)).at(v(1.62, 0.0, 0.0), QI),
    ], v(-6.2, yb, zp + 0.14), Q::axis(Z, 0.12));
    b.join_as(anchor, ms[0], v(-6.2, yb + 0.5, zp + 0.3), Kind::Grip, Line::None);

    // ---- sweep cab, up on a stand so the operator sees over the hold to the poles ----
    let co = chamfered(0.72, 0.45);
    let cs = [Station(3.3, 2.35, 1.2, 3.65), Station(5.2, 2.35, 1.2, 3.65), Station(6.9, 1.95, 1.05, 3.6)];
    let win = (0.0f32, 1.55f32, 3.15f32, 4.25f32);
    let c0 = b.bulkhead("Cab front", cs[0], &co, 0.0, 0.14, ochre, Some(win));
    let c1 = b.ring(cs[1], &co, 0.15, slate);
    b.parts[c1].mat = Mat::Paint;
    let d_cab = (0.55f32, 0.55f32, 2.72f32, 4.3f32);
    let c2 = b.bulkhead("Cab back", cs[2], &co, 0.0, 0.14, slate, Some(d_cab));
    b.parts[c0].rooms = [cab, NOROOM];
    b.parts[c2].rooms = [cab, NOROOM];
    let cskin = b.loft(&cs, &co, &[c0, c1, c2], &[cab, cab], |s, i| match (s, i) {
        (0, 0 | 1 | 5 | 6) => glazed("Cab window"),
        (_, 7) => skin("Cab roof", bone),
        (_, 3) => skin("Cab belly", ink),
        (_, 1 | 5) => skin("Cab side", ochre),
        _ => skin("Cab lower side", slate),
    });
    let glass = b.panel(glazed("Cab window").unwrap(), [v(-1.62, 3.08, 3.18), v(1.62, 3.08, 3.18), v(1.62, 4.32, 3.18), v(-1.62, 4.32, 3.18)], -Z, 0.09, 0.0);
    b.parts[glass].rooms = [cab, NOROOM];
    for x in [-1.0f32, 1.0] { let k = b.join(glass, c0, v(x * 1.75, 3.7, 3.0)); b.joints[k].seal = true; }
    b.door("Cab door", c2, d_cab, 1.0, -1.0, [cab, NOROOM], ochre);
    for (x, z) in [(-1.2f32, 4.2f32), (1.2, 4.2), (-1.2, 6.1), (1.2, 6.1)] {
        let s = b.bx("Cab stand", Style::Pylon, Bay::Press, Mat::Paint, slate, v(x, 2.18, z), v(0.22, 0.255, 0.22));
        b.join(s, sk[2][7].unwrap(), v(x * 1.4, 2.0, z - 0.4));
        b.join(s, cskin[if z > 5.2 { 1 } else { 0 }][3].unwrap(), v(x * 1.4, 2.4, z + 0.4));
    }
    let desk = b.bx("Sweep desk", Style::Console, Bay::Workshop, Mat::Dark, moss, v(0.0, 2.95, 3.85), v(1.2, 0.34, 0.38));
    b.join(desk, cskin[0][3].unwrap(), v(0.4, 2.7, 4.5));
    for x in [-0.75f32, 0.75] {
        let s = b.bx("Seat", Style::Seat, Bay::Workshop, Mat::Dark, ochre, v(x, 3.07, 4.8), v(0.3, 0.45, 0.32));
        b.join(s, cskin[0][3].unwrap(), v(x * 0.4, 2.8, 4.8));
    }
    let plot = b.bx("Lane plotter", Style::Console, Bay::Workshop, Mat::Dark, slate, v(-1.2, 3.1, 6.1), v(0.35, 0.42, 0.45));
    b.join(plot, cskin[1][3].unwrap(), v(-0.5, 2.8, 6.0));
    let mast = b.rod("Lane radar", Style::Mast, Bay::Workshop, Mat::Copper, bronze, v(0.0, 4.85, 5.9), v(0.0, 6.4, 5.9), 0.14, 0.07);
    b.join(mast, cskin[1][7].unwrap(), v(0.5, 5.0, 5.9));
    let bar = b.bx("Radar bar", Style::Pod, Bay::Workshop, Mat::Paint, bone, v(0.0, 6.52, 5.9), v(1.5, 0.1, 0.16));
    b.join(bar, mast, v(0.4, 6.2, 5.9));

    // ---- keepers on the stern flanks, too far from the hold magnet to feel it. The engine's own hangs inside ----
    let lean = 0.7f32 / 3.0;
    for x in [-1.0f32, 1.0] {
        let side = sk[3][if x > 0.0 { 1 } else { 5 }].unwrap();
        // the hull tapers here, and the racks lie along it
        let (out, aft) = (v(x, 0.0, lean).norm(), v(-lean * x, 0.0, 1.0).norm());
        for y in [-0.45f32, 0.45] {
            if x < 0.0 && y < 0.0 { continue; }
            let at = |d: f32, z: f32| v(x * (3.0 - 1.75 * lean), y, 8.75) + out * d + aft * z;
            let r = b.part("Keeper rack", Style::Frame, Bay::Press, Mat::Paint, ochre, vec![Prim::new(Form::Box, v(0.07, 0.3, 1.0))], at(0.08, 0.0), Q::axes(out, aft.cross(out), aft));
            b.join(r, side, at(0.1, -0.4) + Y * (y * 1.2));
            let k = keeper(&mut b, at(0.3, 0.0), Q::axes(Y, out, Y.cross(out)));
            for z in [-0.9f32, 0.9] { b.join_as(k, r, at(0.17, z) + Y * (y * 1.6), Kind::Latch, Line::None); }
        }
    }

    // ---- stern: one slow engine, its argon and its heat ----
    let eng = b.rod("Slow engine", Style::Engine, Bay::Workshop, Mat::Steel, scale, v(0.0, 0.0, 10.1), v(0.0, 0.0, 14.4), 1.15, 1.15);
    for a in [0.0f32, 2.1, 4.2] { b.join(eng, stern, v(a.sin() * 1.6, a.cos() * 1.6, 10.3)); }
    // its own magnet steers the hot argon. A steel shield bolted across the poles shuts the field in, until the yard takes it off
    let em = mag(&mut b, "ENGINE", v(0.0, 1.52, 12.3), Q::axes(-Z, -X, Y));
    for z in [-0.7f32, 0.7] { b.join(em, eng, v(z.signum() * 0.6, 1.2, 12.3 + z)); }
    let shield = b.bx("Field shield", Style::Deck, Bay::Press, Mat::Steel, scale, v(0.0, 1.96, 12.3), v(0.5, 0.09, 1.12));
    b.role(shield, Role::Shield);
    for z in [-0.75f32, 0.75] { b.join(shield, em, v(z.signum() * 0.6, 1.88, 12.3 + z)); }
    let n = b.bell("Engine bell", v(0.0, 0.0, 14.42), v(0.0, 0.0, 17.3), 0.7, 2.1);
    b.join(n, eng, v(0.0, 1.3, 14.6));
    b.join(n, eng, v(0.0, -1.3, 14.6));
    for (x, y) in [(-1.0f32, 1.0f32), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        let p = v(x * 1.42, y * 1.15, 0.0);
        let t = b.rod("Argon tank", Style::Tank, Bay::Workshop, Mat::Steel, scale, p + Z * 10.12, p + Z * 13.2, 0.6, 0.6);
        b.join(t, eng, v(x * 1.3, y * 0.3, 11.6));
        b.join(t, stern, v(x * 1.9, y * 0.4, 10.2));
    }
    for x in [-1.0f32, 1.0] {
        let k = if x > 0.0 { 1 } else { 5 };
        let r = b.part("Radiator", Style::Radiator, Bay::Press, Mat::Dark, ink, vec![Prim::new(Form::Plate([-1.2, 1.2, -1.2, 0.5]), v(1.2, 0.06, 1.3))], v(x * 4.33, 0.0, 5.0), Q::axes(Z, (X * x).cross(Z), X * x));
        b.join(r, sk[2][k].unwrap(), v(x * 3.0, 0.6, 4.3));
        b.join(r, sk[2][k].unwrap(), v(x * 3.0, -0.6, 5.7));
    }

    // ---- vents ----
    let valve = |b: &mut Builder, p: V3, d: V3, wall: usize, room: u8, hint: V3| {
        let i = b.rod("Air valve", Style::Valve, Bay::Workshop, Mat::Paint, c(0x2f6fb0), p, p + d * 0.34, 0.2, 0.2);
        b.role(i, Role::AirValve);
        b.parts[i].rooms = [room, NOROOM];
        b.join(i, wall, hint);
    };
    valve(&mut b, v(-1.5, 0.5, 3.12), -Z, w2, cabin, v(-1.5, 1.1, 2.9));
    valve(&mut b, v(-1.0, 3.6, 6.98), Z, c2, cab, v(-1.0, 4.2, 7.1));

    // ---- crew cabin ----
    let y0 = -1.31;
    let bunk = |b: &mut Builder, x: f32, y: f32| b.bx("Crew bunk", Style::Bunk, Bay::Workshop, Mat::Dark, moss, v(x, y0 + y, 4.35), v(0.45, 0.36, 0.95));
    let (low, high) = (bunk(&mut b, -1.95, 0.36), bunk(&mut b, -2.36, 1.75));
    b.join(low, deck[2], v(-1.1, y0 + 0.3, 4.35));
    b.join(high, sk[2][5].unwrap(), v(-2.4, 1.3, 4.35));
    for (z, l) in [(4.3f32, "SUITS"), (5.2, "SUITS")] {
        let k = b.bx("Locker", Style::Locker, Bay::Vault, Mat::Steel, scale, v(2.05, y0 + 0.8, z), v(0.35, 0.8, 0.4));
        b.label(k, l);
        b.join(k, deck[2], v(1.3, y0 + 0.3, z));
    }
    let t = b.bx("Mess table", Style::Table, Bay::Vault, Mat::Wood, c(0x7a5533), v(0.3, y0 + 0.4, 5.9), v(0.5, 0.4, 0.45));
    b.join(t, deck[2], v(0.3, y0 + 0.4, 5.2));
    for (x, y) in [(-1.75f32, 0.31f32), (-1.75, 0.95)] {
        let k = b.crate_("Finds crate", c(0x6a4b2f), v(x, y0 + y, 6.3), v(0.42, 0.31, 0.45));
        b.parts[k].mat = Mat::Wood;
        if y < 0.5 { b.join(k, deck[2], v(-0.9, y0 + 0.3, 6.3)); } else { b.join(k, k - 1, v(-0.9, y0 + 0.63, 6.3)); }
    }
    let wt = b.rod("Water tank", Style::Tank, Bay::Workshop, Mat::Paint, bone, v(1.78, 1.4, 3.9), v(1.78, 1.4, 6.4), 0.32, 0.32);
    b.join(wt, sk[2][0].unwrap(), v(1.9, 1.5, 5.2));
    // ---- machine room ----
    let pp = b.bx("Power plant", Style::Battery, Bay::Workshop, Mat::Steel, scale, v(0.55, y0 + 0.62, 8.7), v(0.75, 0.6, 0.75));
    b.join(pp, deck[3], v(-0.4, y0 + 0.3, 8.7));
    let ap = b.rod("Argon pump", Style::Pump, Bay::Workshop, Mat::Paint, ochre, v(-0.95, y0, 8.9), v(-0.95, y0 + 0.85, 8.9), 0.45, 0.45);
    b.join(ap, deck[3], v(-0.95, y0 + 0.3, 8.1));
    let scr = b.bx("Air scrubber", Style::Pump, Bay::Workshop, Mat::Paint, slate, v(0.9, 1.1, 7.5), v(0.6, 0.36, 0.4));
    b.join(scr, w3, v(0.9, 0.4, 7.3));
    let tc = b.bx("Tool chest", Style::Crate, Bay::Vault, Mat::Steel, scale, v(1.3, y0 + 0.3, 7.55), v(0.35, 0.3, 0.35));
    b.join(tc, deck[3], v(0.7, y0 + 0.3, 7.5));

    // the engine magnet's own keeper hangs inside, on the plate the engine is bolted to. The hull has to come open to get it out
    let r = b.part("Keeper rack", Style::Frame, Bay::Press, Mat::Paint, ochre, vec![Prim::new(Form::Box, v(0.07, 0.3, 1.0))], v(0.0, 0.95, 9.82), Q::axes(-Z, Y, X));
    b.join(r, stern, v(-0.4, 1.35, 9.8));
    let k = keeper(&mut b, v(0.0, 0.95, 9.6), Q::axes(Y, -Z, -X));
    for x in [-0.9f32, 0.9] { b.join_as(k, r, v(x, 1.3, 9.7), Kind::Latch, Line::None); }
    let sw = b.bx("Switchboard", Style::Locker, Bay::Vault, Mat::Dark, slate, v(2.1, 0.05, 8.75), v(0.24, 0.62, 0.55));
    b.join(sw, sk[3][1].unwrap(), v(2.1, 0.8, 8.75));
    for z in [8.75f32, 9.25] {
        let s = b.rod("Spare argon", Style::Tank, Bay::Workshop, Mat::Paint, bone, v(-2.02, -0.55, z), v(-2.02, 0.85, z), 0.21, 0.21);
        b.join(s, sk[3][5].unwrap(), v(-2.0, 1.0, z));
    }

    // ---- lights ----
    let (warm, cold) = (v(1.0, 0.74, 0.45) * 4.5, v(0.7, 0.87, 1.0) * 4.0);
    let l = |b: &Builder, r: u8| (b.rooms[r as usize].lo, b.rooms[r as usize].hi);
    let (lo, hi) = l(&b, cabin);
    b.lamp(w2, v(0.0, 1.55, 3.4), v(0.0, -0.8, 0.6), warm, lo, hi);
    b.lamp(w3, v(0.0, 1.55, 6.8), v(0.0, -0.8, -0.6), warm, lo, hi);
    let (lo, hi) = l(&b, mach);
    b.lamp(w3, v(-1.2, 1.5, 7.2), v(0.2, -0.8, 0.6), v(1.0, 0.45, 0.25) * 4.0, lo, hi);
    let (lo, hi) = l(&b, cab);
    b.lamp(c1, v(0.0, 4.6, 5.0), v(0.0, -0.9, -0.4), cold, lo, hi);
    for p in &mut b.parts { if crate::magnets::steel(p) { if let Some(m) = STEEL.iter().find(|m| m.0 == p.name) { p.mass = m.1; } else { debug_assert!(false, "no mass for {}", p.name); } } }
    // the skill is round the poles, so more of the pay is there than in the plain stern
    for p in &mut b.parts { p.value *= match p.name { "Lost anchor" | "Lost girder" | "Lost hatch" | "Swept scrap" | "Scrap bale" | "Boom brace" | "Gate winch" | "Chute gate" => 3.0, "Steering jet" => 1.6, "Slow engine" | "Engine bell" | "Argon tank" => 0.6, _ => 1.0 }; }
    b.finish(HARROW, v(10.0, 8.0, 7.0))
}
