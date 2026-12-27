//! Lean Almanac, a science cruiser: three second-hand hulls bolted in a row on one keel, two instrument
//! arms forward, and the hot source that powers it all on a stem aft, behind its own piece of lead.
use super::*;

/// The ship's number in the list.
pub const WHICH: usize = 6;
/// Height of the stem, the lead and the hot source.
const AXIS: f32 = 0.45;
/// How hard the hot source and a bare core shine, next to the source of the Honest Shadow.
pub const HEAT: f32 = 1.5 * crate::rays::STAY;
pub const CORE: f32 = 0.1125 * crate::rays::STAY;

fn turn(deg: f32) -> V3 { let a = deg.to_radians(); v(a.sin(), a.cos(), 0.0) }
fn off(d: V3, r: f32, z: f32) -> V3 { v(d.x * r, AXIS + d.y * r, z) }

pub fn build(mut b: Builder) -> Ship {
    // three faded second-hand paints, one new grey for the keel and adapters, and clean white for the instruments
    let (sage, brick, mustard, grey, ink, steel) = (c(0x7f8f7c), c(0x8c4f3e), c(0xa08540), c(0x6a7076), c(0x26282c), c(0x8c949c));
    let (chalk, lead, yellow, ply) = (c(0xe4e2d8), c(0x5d6370), c(0xc98f1e), c(0x8d6f4a));
    let (press, shop, vault) = (Bay::Press, Bay::Workshop, Bay::Vault);
    let (eight, six) = (round(8), round(6));
    let four: Outline = vec![(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)];
    let p = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });

    let count = b.room("counting room", v(-2.15, -1.7, -8.35), v(2.15, 2.5, -3.5), 0.0);
    let live = b.room("living box", v(-2.05, -1.75, -3.3), v(2.05, 1.55, 1.7), 0.0);
    let store = b.room("core store", v(-2.3, -1.75, 1.9), v(2.3, 2.35, 6.8), 0.0);

    // ---- keel, in three lengths, and the adapter plates that stand on it ----
    let kb = |b: &mut Builder, z0: f32, z1: f32| b.bx("Keel beam", Style::Beam, press, Mat::Paint, grey, v(0.0, -2.14, (z0 + z1) * 0.5), v(0.28, 0.16, (z1 - z0) * 0.5));
    let (k0, keel, k2) = (kb(&mut b, -5.6, -1.52), kb(&mut b, -1.48, 2.58), kb(&mut b, 2.62, 7.8));
    b.parts[keel].anchor = true;
    b.join(k0, keel, v(1.0, -2.1, -1.5));
    b.join(keel, k2, v(1.0, -2.1, 2.6));
    let plate = |z: f32| Station(z, 2.65, 2.4, 0.45);
    let (d_a, d_b, d_c) = ((0.5f32, 0.7f32, -1.35f32, 0.95f32), (-0.5f32, 0.7f32, -1.35f32, 0.95f32), (-1.3f32, 0.56f32, -0.85f32, 1.2f32));
    let pa = b.bulkhead("Adapter plate", plate(-3.4), &four, 0.0, 0.16, grey, Some(d_a));
    let pb = b.bulkhead("Adapter plate", plate(1.8), &four, 0.0, 0.16, grey, Some(d_b));
    let pc = b.bulkhead("Stern plate", plate(6.9), &four, 0.0, 0.16, grey, Some(d_c));
    for (k, q, z, s) in [(k0, pa, -3.4, 1.0f32), (keel, pb, 1.8, -1.0), (k2, pc, 6.9, 1.0)] { b.join(k, q, v(0.9 * s, -2.0, z - 0.7)); b.join(k, q, v(-0.9 * s, -2.0, z + 0.7)); }

    // ---- counting room: an old eight-sided tank ----
    let st = [Station(-8.5, 1.5, 1.5, 0.4), Station(-7.5, 2.3, 2.3, 0.4), Station(-5.5, 2.3, 2.3, 0.4), Station(-3.62, 2.3, 2.3, 0.4)];
    let cf: Vec<usize> = st.iter().map(|s| b.ring(*s, &eight, if s.1 < 2.0 { 0.04 } else { 0.15 }, steel)).collect();
    let cs = b.loft(&st, &eight, &cf, &[count; 3], |s, i| match (s, i) {
        (0, _) => skin("Nose plate", sage),
        (1, 1) => p("Loading hatch", yellow, "LOADING HATCH"),
        (1, 5) => p("Side plate", sage, "OI 0371"),
        (2, 1) | (2, 5) => p("Side plate", sage, "LEAN ALMANAC"),
        (_, 3) => skin("Belly plate", ink),
        (_, 7) => skin("Roof plate", sage),
        _ => skin("Shoulder plate", sage),
    });
    let win = b.bulkhead("Bow window", Station(-8.56, 1.5, 1.5, 0.4), &eight, 0.16, 0.08, c(0xbfd9e6), None);
    { let w = &mut b.parts[win]; w.style = Style::Glass; w.mat = Mat::Glass; w.bay = vault; w.rooms = [count, NOROOM]; }
    b.join(win, cf[0], v(0.0, 2.4, -8.5));
    b.join(win, cf[0], v(0.0, -1.6, -8.5));

    // ---- living box: a square cargo box ----
    let st = [Station(-3.18, 2.2, 1.8, -0.1), Station(-1.1, 2.2, 1.8, -0.1), Station(1.58, 2.2, 1.8, -0.1)];
    let lf: Vec<usize> = st.iter().map(|s| b.ring(*s, &four, 0.15, steel)).collect();
    let ls = b.loft(&st, &four, &lf, &[live; 2], |s, i| match (s, i) {
        (0, 2) | (1, 0) => p("Box side", brick, "OI 0371"),
        (_, 1) => skin("Box floor", ink),
        (_, 3) => skin("Box roof", brick),
        _ => skin("Box side", brick),
    });

    // ---- core store: a short six-sided locker ----
    let st = [Station(2.02, 2.2, 2.2, 0.3), Station(4.4, 2.2, 2.2, 0.3), Station(6.68, 2.2, 2.2, 0.3)];
    let sf: Vec<usize> = st.iter().map(|s| b.ring(*s, &six, 0.15, steel)).collect();
    let ss = b.loft(&st, &six, &sf, &[store; 2], |s, i| match (s, i) {
        (0, 0) | (0, 4) => p("Store plate", mustard, "HOT CORES"),
        (_, 2) => skin("Store floor", ink),
        _ => skin("Store plate", mustard),
    });
    // each hull stops at its own ring, and the rings bolt to the plates
    for (r, q, z) in [(cf[3], pa, -3.5f32), (lf[0], pa, -3.3), (lf[2], pb, 1.7), (sf[0], pb, 1.9), (sf[2], pc, 6.8)] {
        for y in [2.6f32, -0.9] { for x in [-1.0f32, 1.0] { if y > 0.0 || x > 0.0 { b.join_as(r, q, v(x * 1.7, y, z), Kind::Weld, Line::None); } } }
    }
    for (k, r, z) in [(k0, cs[2][3].unwrap(), -4.6f32), (keel, ls[0][1].unwrap(), -1.1), (keel, ls[1][1].unwrap(), 0.6), (k2, ss[0][2].unwrap(), 3.4), (k2, ss[1][2].unwrap(), 5.6)] { b.join(k, r, v(0.9, -2.0, z)); }

    // ---- decks and doors ----
    let mut deck = |z0: f32, z1: f32, w: f32, fs: &[usize]| {
        let d = b.bx("Deck plate", Style::Deck, press, Mat::Steel, steel, v(0.0, -1.45, (z0 + z1) * 0.5), v(w, 0.05, (z1 - z0) * 0.5));
        b.join(d, fs[0], v(w * 0.5, -0.9, z0 + 0.1));
        b.join(d, fs[1], v(-w * 0.5, -0.9, z1 - 0.1));
        d
    };
    let dc = deck(-7.45, -3.55, 1.15, &[cf[1], cf[3]]);
    let dl = deck(-3.25, 1.65, 1.8, &[lf[0], lf[2]]);
    let ds = deck(1.95, 6.75, 1.3, &[sf[0], sf[2]]);
    b.door("Counting room door", pa, d_a, 1.0, -1.0, [count, live], yellow);
    b.door("Store door", pb, d_b, -1.0, 1.0, [live, store], yellow);
    b.label(b.parts.len() - 2, "LIVING BOX|COUNTING ROOM");
    b.label(b.parts.len() - 1, "CORE STORE|LIVING BOX");
    let out = b.door("Stern door", pc, d_c, 1.0, 1.0, [store, NOROOM], yellow);
    b.label(out, "STAY BEHIND THE LEAD");

    // ---- stem: two trusses, an end frame, the lead, the housing ----
    let mut stem = vec![];
    for (z0, z1) in [(7.0f32, 9.35f32), (9.39, 11.68)] { stem.push(b.bx("Stem truss", Style::Truss, press, Mat::Paint, grey, v(0.0, AXIS, (z0 + z1) * 0.5), v(0.4, 0.4, (z1 - z0) * 0.5))); }
    for x in [-0.6f32, 0.6] { b.join(stem[0], pc, v(x, AXIS, 7.4)); b.join(stem[0], stem[1], v(x, AXIS, 9.37)); }
    let frame = |b: &mut Builder, name, z: f32, cross: bool| {
        let (r, w) = (1.52, 0.09);
        let bar = |x: f32, y: f32, hx: f32, hy: f32| Prim::new(Form::Box, v(hx, hy, w)).at(v(x, y, 0.0), QI);
        let mut q = vec![bar(-r, 0.0, w, r - w), bar(r, 0.0, w, r - w), bar(0.0, -r, r + w, w), bar(0.0, r, r + w, w)];
        if cross { q.push(bar(0.0, 0.0, r - w, w)); q.push(bar(0.0, 0.8, w, 0.7)); q.push(bar(0.0, -0.8, w, 0.7)); }
        b.part(name, Style::Frame, press, Mat::Steel, grey, q, v(0.0, AXIS, z), QI)
    };
    let end = frame(&mut b, "End frame", 11.78, true);
    for y in [0.7f32, -0.7] { b.join(stem[1], end, v(0.6, AXIS + y, 11.5)); }
    // two layers of lead with their joints well apart, so no joint makes a line of light
    let slab = |b: &mut Builder, pos: V3, half: V3| b.bx("Lead slab", Style::Lead, press, Mat::Dark, lead, pos, half);
    let mut slabs = vec![];
    for x in [-1.0f32, 1.0] { let s = slab(&mut b, v(x * 0.68, AXIS, 11.96), v(0.67, 1.35, 0.075)); b.join(s, end, v(x * 1.9, AXIS + 0.5, 11.88)); b.join(s, end, v(x * 0.7, AXIS + 1.9, 11.88)); b.join(s, end, v(x * 0.7, AXIS - 1.9, 11.88)); b.label(s, "HOT SOURCE BEHIND"); slabs.push(s); }
    for (n, x, w) in [(0, -0.455, 0.895f32), (1, 0.905f32, 0.445)] { let s = slab(&mut b, v(x, AXIS, 12.13), v(w, 1.35, 0.075)); b.join(s, slabs[n], v([-1.9, 1.9][n], AXIS, 12.05)); b.label(s, "HOT SOURCE BEHIND"); }
    let hold = frame(&mut b, "Housing frame", 12.62, true);
    for x in [-1.0f32, 1.0] { for y in [-1.0f32, 1.0] {
        let s = b.bx("Stem strut", Style::Beam, press, Mat::Paint, grey, v(x * 1.52, AXIS + y * 1.52, 12.2), v(0.08, 0.08, 0.32));
        b.join(s, end, v(x * 2.0, AXIS + y * 1.8, 11.88));
        b.join(s, hold, v(x * 2.0, AXIS + y * 1.8, 12.52));
    } }
    // the housing: six posts, three closed sides and three open ones, open at the stern
    let hub = v(0.0, AXIS, 13.85);
    let mut q = vec![Prim::new(Form::Cone(0.8, 0.8), v(0.8, 0.8, 0.05)).at(v(0.0, 0.0, -1.08), QI)];
    for i in 0..6 {
        let d = turn(30.0 + 60.0 * i as f32);
        let r = Q::axes(v(d.y, -d.x, 0.0), d, v(d.y, -d.x, 0.0).cross(d));
        q.push(Prim::new(Form::Box, v(0.07, 0.07, 1.02)).at(d * 0.78, r));
        q.push(Prim::new(Form::Box, v(0.02, 0.17, 0.6)).at(d * 0.56 + v(0.0, 0.0, 0.17), r));
        let d = turn(60.0 * i as f32);
        let r = Q::axes(v(d.y, -d.x, 0.0), d, v(d.y, -d.x, 0.0).cross(d));
        if i % 2 == 1 { q.push(Prim::new(Form::Box, v(0.3, 0.03, 1.02)).at(d * 0.68, r)); }
        else if i < 4 { q.push(Prim::new(Form::Box, v(0.33, 0.1, 0.12)).at(d * 0.57 + v(0.0, 0.0, 0.25), r)); }
    }
    // each clamp sits in its own slot, shut before and behind: it is seen only from outside, between two fins, in the light
    for i in 0..6 {
        let d = turn(60.0 * i as f32);
        let (r, (mid, tall)) = (Q::axes(v(d.y, -d.x, 0.0), d, v(d.y, -d.x, 0.0).cross(d)), if i % 2 == 0 { (0.795, 0.405) } else { (0.535, 0.145) });
        for z in [-0.46f32, 0.94] { q.push(Prim::new(Form::Box, v(0.38, tall, 0.03)).at(d * mid + v(0.0, 0.0, z), r)); }
    }
    let house = b.part("Hot source housing", Style::Pod, press, Mat::Steel, grey, q, hub, QI);
    b.join(house, hold, v(0.9, AXIS + 0.7, 12.7));
    b.join(house, hold, v(-0.9, AXIS - 0.7, 12.7));
    let src = b.rod("Hot source", Style::Isotope, vault, Mat::Glow, c(0xb7bcc4), v(0.0, AXIS, 13.05), v(0.0, AXIS, 14.75), 0.36, 0.36);
    b.role(src, Role::Source);
    b.parts[src].param[3] = HEAT;
    b.parts[src].param[2] = house as f32;
    // the metal inside is rare, and worth more than the steel round it
    b.parts[src].value *= 5.0;
    for i in [0, 2] { let d = turn(60.0 * i as f32); b.join_as(src, house, off(d, 0.6, 14.1), Kind::Latch, Line::None); }
    for i in 0..6 {
        let d = turn(30.0 + 60.0 * i as f32);
        let t = v(d.y, -d.x, 0.0);
        let f = b.part("Cooling fin", Style::Radiator, press, Mat::Dark, ink, vec![Prim::new(Form::Box, v(0.4, 0.035, 0.95))], off(d, 1.27, 13.9), Q::axes(d, t, d.cross(t)));
        b.join(f, house, off(d, 1.0, 13.9) + t * 0.5);
    }

    // ---- power: the source feeds the breaker through a duct round the edge of the lead ----
    let wt = c(0x1c1d20);
    let base = v(0.0, 1.45, 8.5);
    let path = [v(-0.4, 1.45, 8.5), v(-1.95, 1.5, 9.4), v(-1.95, 1.5, 13.0), v(-1.95, -0.3, 13.75), v(-1.5, -0.42, 13.85), v(-0.5, 0.16, 13.85)];
    let mut q = vec![Prim::new(Form::Box, v(0.4, 0.58, 0.18))];
    for w in path.windows(2) { let d = w[1] - w[0]; q.push(Prim::new(Form::Cone(0.08, 0.08), v(0.08, 0.08, d.len() * 0.5 + 0.03)).at((w[0] + w[1]) * 0.5 - base, Q::frame(d, Y))); }
    let brk = b.part("Breaker", Style::Breaker, shop, Mat::Paint, yellow, q, base, QI);
    b.role(brk, Role::Breaker);
    b.join(brk, stem[0], v(0.7, 0.9, 8.5));
    b.join(brk, end, v(-2.2, 1.6, 11.78));
    b.join_as(src, brk, v(-0.75, -0.1, 13.85), Kind::Plug, Line::Power);
    let w1 = b.run("Power run", Role::Wire, &[v(0.0, 1.45, 8.24), v(0.0, 1.6, 7.6), v(0.0, 2.98, 7.2), v(0.0, 2.98, 6.1)], 0.08, wt);
    b.join_as(w1, brk, v(0.3, 1.8, 8.3), Kind::Plug, Line::Power);
    b.join(w1, pc, v(0.4, 3.0, 7.0));
    let w2 = b.run("Power run", Role::Wire, &[v(0.0, 2.98, 6.0), v(0.0, 2.98, 1.3), v(0.6, 2.98, 0.9), v(0.6, 2.98, -5.9), v(0.6, 2.86, -6.6)], 0.08, wt);
    b.join_as(w2, w1, v(0.0, 3.4, 6.05), Kind::Plug, Line::Power);
    b.join(w2, pb, v(0.3, 3.1, 1.6));
    b.join(w2, pa, v(0.9, 3.1, -3.4));
    b.join(w2, cs[1][7].unwrap(), v(0.9, 3.0, -6.4));

    // ---- rock tester: two bending magnets and a flight tube, along the port side of the counting room ----
    let y0 = -1.4;
    let mut mags = vec![];
    for (z, tag) in [(-6.85f32, "OI 0372"), (-4.5, "OI 0373")] {
        let m = b.rod("Bending magnet", Style::Coil, shop, Mat::Copper, chalk, v(-0.74, y0 + 0.02, z), v(-0.74, y0 + 0.95, z), 0.4, 0.4);
        b.role(m, Role::Coil);
        b.label(m, tag);
        b.join(m, dc, v(-0.1, y0 + 0.3, z));
        mags.push(m);
    }
    let tube = b.rod("Flight tube", Style::Pipe, shop, Mat::Steel, chalk, v(-0.74, y0 + 0.5, -6.42), v(-0.74, y0 + 0.5, -4.93), 0.13, 0.13);
    b.join_as(tube, mags[0], v(-0.4, y0 + 0.9, -6.4), Kind::Collar, Line::None);
    b.join_as(tube, mags[1], v(-0.4, y0 + 0.9, -4.95), Kind::Collar, Line::None);
    let w3 = b.run("Power run", Role::Wire, &[v(0.6, 2.42, -6.6), v(-0.3, 2.3, -6.75), v(-1.8, 1.1, -6.85), v(-2.02, 0.2, -6.85), v(-0.9, y0 + 1.08, -6.85)], 0.07, wt);
    b.join_as(w3, w2, v(0.9, 2.6, -6.9), Kind::Plug, Line::Power);
    b.join_as(w3, mags[0], v(-0.3, y0 + 1.3, -6.85), Kind::Plug, Line::Power);
    b.join(w3, cs[1][5].unwrap(), v(-1.6, 0.4, -6.4));
    let w4 = b.run("Power run", Role::Wire, &[v(-0.74, y0 + 1.06, -6.4), v(-0.74, y0 + 1.06, -4.6)], 0.07, wt);
    b.join_as(w4, mags[0], v(-0.4, y0 + 1.3, -6.5), Kind::Plug, Line::Power);
    b.join_as(w4, mags[1], v(-0.4, y0 + 1.3, -4.8), Kind::Plug, Line::Power);

    // ---- the counter: a bare hot core clipped to a bench under a lead cover on blocks ----
    let bench = b.bx("Counter bench", Style::Locker, shop, Mat::Paint, chalk, v(0.84, y0 + 0.42, -6.45), v(0.3, 0.4, 0.7));
    b.join(bench, dc, v(0.3, y0 + 0.2, -6.45));
    let by = y0 + 0.82;
    let core = b.rod("Hot core", Style::Core, vault, Mat::Glow, c(0x8f8a80), v(0.84, by + 0.12, -6.74), v(0.84, by + 0.12, -6.26), 0.1, 0.1);
    b.parts[core].param[3] = CORE;
    // its clip is under the lead with it, above the gap: the cover has to go first, and then the clip is cut in the light
    let clip = b.join_as(core, bench, v(0.84, by + 0.23, -6.15), Kind::Latch, Line::None);
    b.joints[clip].half = v(0.1, 0.05, 0.07);
    let q = vec![
        Prim::new(Form::Box, v(0.28, 0.06, 0.46)).at(v(0.0, 0.24, 0.0), QI),
        Prim::new(Form::Box, v(0.05, 0.13, 0.46)).at(v(-0.23, 0.05, 0.0), QI), Prim::new(Form::Box, v(0.05, 0.13, 0.46)).at(v(0.23, 0.05, 0.0), QI),
        Prim::new(Form::Box, v(0.18, 0.13, 0.05)).at(v(0.0, 0.05, -0.41), QI), Prim::new(Form::Box, v(0.18, 0.13, 0.05)).at(v(0.0, 0.05, 0.41), QI),
        Prim::new(Form::Box, v(0.05, 0.05, 0.06)).at(v(-0.2, -0.13, -0.38), QI), Prim::new(Form::Box, v(0.05, 0.05, 0.25)).at(v(0.23, -0.13, 0.21), QI),
        Prim::new(Form::Box, v(0.05, 0.05, 0.06)).at(v(0.2, -0.13, -0.38), QI), Prim::new(Form::Box, v(0.05, 0.05, 0.25)).at(v(-0.23, -0.13, 0.21), QI),
        Prim::new(Form::Box, v(0.18, 0.05, 0.05)).at(v(0.0, -0.13, 0.41), QI),
        Prim::new(Form::Box, v(0.18, 0.05, 0.05)).at(v(0.0, -0.13, -0.41), QI),
    ];
    let cover = b.part("Lead cover", Style::Lead, shop, Mat::Dark, lead, q, v(0.84, by + 0.185, -6.45), QI);
    b.label(cover, "HOT CORE UNDER");
    b.join(cover, bench, v(0.4, by + 0.2, -6.07));
    b.join(cover, bench, v(0.4, by + 0.2, -6.83));
    let desk = b.bx("Core desk", Style::Table, shop, Mat::Wood, ply, v(0.8, y0 + 0.39, -4.65), v(0.34, 0.38, 0.6));
    b.join(desk, dc, v(0.3, y0 + 0.2, -4.65));
    let q = vec![
        Prim::new(Form::Box, v(0.16, 0.04, 0.2)).at(v(0.0, -0.26, 0.0), QI), Prim::new(Form::Box, v(0.05, 0.22, 0.05)).at(v(0.0, 0.0, 0.14), QI),
        Prim::new(Form::Cone(0.05, 0.08), v(0.08, 0.08, 0.22)).at(v(0.0, 0.06, -0.02), Q::frame(v(0.0, 1.0, 0.25), Z)),
    ];
    let mic = b.part("Microscope", Style::Rig, shop, Mat::Paint, chalk, q, v(0.8, y0 + 1.08, -4.75), QI);
    b.label(mic, "OI 0374");
    b.join(mic, desk, v(0.3, y0 + 0.85, -4.75));

    // ---- living box ----
    for (y, t) in [(y0 + 0.36, brick), (y0 + 1.5, sage)] {
        let k = b.bx("Crew bunk", Style::Bunk, shop, Mat::Dark, t, v(-1.52, y, -1.98), v(0.42, 0.34, 0.95));
        if y < 0.0 && t == brick { b.join(k, dl, v(-0.6, y0 + 0.3, -1.98)); } else { b.join(k, ls[0][2].unwrap(), v(-1.9, y + 0.7, -1.98)); }
    }
    let table = b.bx("Mess table", Style::Table, shop, Mat::Wood, ply, v(1.45, y0 + 0.39, -2.2), v(0.42, 0.38, 0.6));
    b.join(table, dl, v(0.8, y0 + 0.2, -2.2));
    let seat = b.bx("Seat", Style::Seat, shop, Mat::Dark, mustard, v(1.45, y0 + 0.45, -1.2), v(0.3, 0.44, 0.3));
    b.join(seat, dl, v(0.8, y0 + 0.2, -1.2));
    let lk = b.bx("Locker", Style::Locker, vault, Mat::Paint, sage, v(1.55, y0 + 0.8, -0.1), v(0.4, 0.79, 0.45));
    b.join(lk, dl, v(0.8, y0 + 0.2, -0.1));
    let mut under = dl;
    for (i, y) in [0.31f32, 0.94, 1.57].into_iter().enumerate() {
        let k = b.crate_("Notebook case", ply, v(-1.5, y0 + y, 0.35), v(0.4, 0.3, 0.5));
        b.parts[k].mat = Mat::Wood;
        b.join(k, under, v(-0.7, y0 + 0.63 * i as f32, 0.35));
        under = k;
    }
    let water = b.rod("Water tank", Style::Tank, shop, Mat::Steel, steel, v(1.42, y0 + 0.02, 1.02), v(1.42, y0 + 2.4, 1.02), 0.4, 0.4);
    b.join(water, dl, v(0.8, y0 + 0.1, 0.7));
    let leg = b.rod("Post leg", Style::Pylon, press, Mat::Steel, grey, v(0.95, y0 + 0.02, -1.1), v(0.12, 1.29, -1.1), 0.1, 0.1);
    b.join(leg, dl, v(1.4, y0 + 0.2, -1.1));
    b.join(leg, lf[1], v(0.5, 1.2, -1.1));

    // ---- core store ----
    for (i, z) in [2.75f32, 3.8].into_iter().enumerate() {
        let k = b.rod("Lead cask", Style::Cask, vault, Mat::Dark, lead, v(0.82, y0 + 0.01, z), v(0.82, y0 + 1.0, z), 0.42, 0.42);
        b.label(k, if i == 0 { "CORE 11" } else { "CORE 12" });
        b.join(k, ds, v(0.2, y0 + 0.2, z));
        b.join(k, ds, v(0.82, y0 + 0.2, z - 0.7));
    }
    // the third lies tipped on a block and has lost half its lid, so its beam lies across the way through
    let cz = 4.85;
    let (tip, cat) = (Q::axis(Z, 0.87), v(0.92, y0 + 0.8, cz));
    let block = b.bx("Cask block", Style::Pylon, press, Mat::Steel, yellow, v(0.92, y0 + 0.07, cz), v(0.3, 0.07, 0.34));
    b.join(block, ds, v(0.4, y0 + 0.1, cz - 0.6));
    let mut q = vec![Prim::new(Form::Cone(0.42, 0.42), v(0.42, 0.42, 0.06)).at(v(0.0, -0.43, 0.0), Q::frame(Y, Z))];
    for i in 0..8 {
        let a = (i as f32 / 8.0) * std::f32::consts::TAU;
        let d = v(a.sin(), 0.0, a.cos());
        q.push(Prim::new(Form::Box, v(0.165, 0.38, 0.06)).at(d * 0.345, Q::axes(v(d.z, 0.0, -d.x), Y, d)));
    }
    q.push(Prim::new(Form::Box, v(0.15, 0.06, 0.36)).at(v(0.25, 0.44, 0.0), QI));
    let cask = b.part("Broken cask", Style::Cask, vault, Mat::Dark, lead, q, cat, tip);
    b.label(cask, "OPEN TOP");
    b.join(cask, block, v(0.4, y0 + 0.2, cz));
    let core2 = b.rod("Hot core", Style::Core, vault, Mat::Glow, c(0x8f8a80), cat + tip.rot(v(-0.13, -0.36, 0.0)), cat + tip.rot(v(-0.13, 0.24, 0.0)), 0.1, 0.1);
    b.parts[core2].param[3] = CORE;
    b.parts[core2].param[2] = cask as f32;
    // a small latch at one side of the mouth, so the core stays in sight
    let k = b.join_as(core2, cask, cat + tip.rot(v(-0.13, 0.34, 0.3)), Kind::Latch, Line::None);
    b.joints[k].half = v(0.13, 0.1, 0.1);
    let oven = b.bx("Neutron oven", Style::Oven, vault, Mat::Paint, chalk, v(0.55, y0 + 0.72, 6.05), v(0.6, 0.7, 0.42));
    b.label(oven, "OI 0375");
    b.join(oven, ds, v(0.3, y0 + 0.2, 5.4));
    b.join(oven, sf[2], v(1.4, y0 + 1.3, 6.4));
    for (i, z) in [2.7f32, 3.75, 4.8].into_iter().enumerate() {
        let k = b.bx("Core tray", Style::Crate, vault, Mat::Paint, [sage, ply, sage][i], v(-0.98, y0 + 0.4, z), v(0.28, 0.38, 0.46));
        b.label(k, ["CORES 1-24", "CORES 25-48", "CORES 49-60"][i]);
        b.join(k, ds, v(-0.4, y0 + 0.2, z));
    }

    // ---- king post on the living box, and its stays ----
    let foot = b.bx("Post foot", Style::Pylon, press, Mat::Steel, grey, v(0.0, 1.82, -1.1), v(0.42, 0.11, 0.42));
    b.join_as(foot, ls[0][3].unwrap(), v(0.0, 1.9, -1.8), Kind::Weld, Line::None);
    b.join_as(foot, ls[1][3].unwrap(), v(0.0, 1.9, -0.4), Kind::Weld, Line::None);
    let (top, post) = (v(0.0, 7.9, -1.1), b.rod("King post", Style::Mast, press, Mat::Steel, grey, v(0.0, 1.94, -1.1), v(0.0, 7.8, -1.1), 0.17, 0.1));
    b.join(post, foot, v(0.5, 2.1, -1.1));
    b.join(post, foot, v(-0.5, 2.1, -1.1));
    let cap = b.bx("Post cap", Style::Pylon, press, Mat::Steel, yellow, v(0.0, 7.9, -1.1), v(0.2, 0.09, 0.2));
    b.join(cap, post, v(0.5, 7.7, -1.1));
    // a stay is steel cable pulled tight by a coupling, and it is under load
    let stay = |b: &mut Builder, a: V3, z: V3, from: usize, to: usize| {
        let d = (z - a).norm();
        // the long one has its coupling half way, the short ones at the foot
        let m = if (z - a).len() > 11.0 { (a + z) * 0.5 } else { z - d * 0.3 };
        let q = b.rod("Stay coupling", Style::Rig, shop, Mat::Steel, steel, m - d * 0.2, m + d * 0.2, 0.09, 0.09);
        for (s, e, k) in [(a, m - d * 0.21, from), (z, m + d * 0.21, to)] {
            if (e - s).len() < 1.0 { b.join(q, k, e + v(0.0, 0.6, 0.0)); continue; }
            let w = b.rod("Stay cable", Style::Rig, press, Mat::Steel, steel, s, e, 0.035, 0.035);
            // solid sockets at both ends, and a banded sleeve every two metres: it is under load
            let l = (e - s).len() * 0.5;
            let n = (l * 0.8).round().max(1.0) as i32;
            let mut add = |z: f32, r: f32, h: f32| b.parts[w].prims.push(Prim::new(Form::Cone(r, r), v(r, r, h)).at(v(0.0, 0.0, z), QI));
            for z in [-1.0f32, 1.0] { add(z * (l - 0.14), 0.06, 0.14); }
            for i in 0..n { add(l * 2.0 * ((i as f32 + 0.5) / n as f32 - 0.5), 0.075, 0.25); }
            b.join(w, k, s + v(0.0, 0.6, 0.0));
            let c = b.join_as(w, q, e + v(0.0, 0.6, 0.0), Kind::Collar, Line::None);
            b.joints[c].half = v(0.15, 0.13, 0.1);
        }
    };
    stay(&mut b, top + v(0.0, 0.0, 0.24), v(0.0, AXIS + 1.62, 11.72), cap, end);

    // ---- two arms, each with one instrument that must be far from the ship ----
    for x in [-1.0f32, 1.0] {
        let m = |a: f32, y: f32, z: f32| v(x * a, y, z);
        let root = b.bx("Arm foot", Style::Pylon, press, Mat::Steel, grey, m(2.86, 1.75, -3.4), v(0.2, 0.42, 0.42));
        b.join(root, pa, m(2.8, 2.5, -3.7));
        b.join(root, pa, m(2.8, 1.0, -3.1));
        let (h, t) = (m(7.1, 3.75, -6.95), m(11.3, 5.75, -10.5));
        let d1 = (h - m(3.06, 1.85, -3.6)).norm();
        let a1 = b.beam("Inner arm", Style::Truss, press, Mat::Paint, grey, m(3.08, 1.85, -3.62), h - d1 * 0.38, 0.26, 0.3);
        b.join(a1, root, m(3.2, 2.5, -3.8));
        b.join(a1, root, m(3.2, 1.2, -3.6));
        let j = b.bx("Arm hinge", Style::Pylon, press, Mat::Steel, yellow, h, v(0.28, 0.32, 0.28));
        b.join(j, a1, h - d1 * 0.36 + Y * 0.8);
        b.join(j, a1, h - d1 * 0.36 - Y * 0.8);
        let d2 = (t - h).norm();
        let a2 = b.beam("Outer arm", Style::Truss, press, Mat::Paint, grey, h + d2 * 0.34, t, 0.2, 0.24);
        b.join(a2, j, h + d2 * 0.34 + Y * 0.8);
        b.join(a2, j, h + d2 * 0.34 - Y * 0.8);
        stay(&mut b, top + v(x * 0.24, 0.0, -0.1), h + v(-x * 0.1, 0.36, 0.1), cap, j);
        stay(&mut b, m(2.7, -1.85, -3.4), h + v(0.0, -0.36, 0.05), pa, j);
        let ap = b.part("Adapter plate", Style::Pylon, press, Mat::Steel, grey, vec![Prim::new(Form::Box, v(0.42, 0.42, 0.04))], t + d2 * 0.06, Q::frame(d2, Y));
        b.join(ap, a2, t + Y * 0.7);
        b.join(ap, a2, t - Y * 0.7);
        let o = t + d2 * 0.1;
        let fr = Q::frame(d2, Y);
        let (name, tag, q) = if x < 0.0 {
            // three long coils at right angles round one white box
            ("Field probe", "OI 0376", vec![
                Prim::new(Form::Box, v(0.42, 0.42, 0.42)).at(v(0.0, 0.0, 0.42), QI),
                Prim::new(Form::Cone(0.15, 0.15), v(0.15, 0.15, 0.95)).at(v(0.0, 0.0, 1.8), QI),
                Prim::new(Form::Cone(0.15, 0.15), v(0.15, 0.15, 1.3)).at(v(0.0, 0.0, 0.42), Q::frame(X, Y)),
                Prim::new(Form::Cone(0.15, 0.15), v(0.15, 0.15, 1.3)).at(v(0.0, 0.0, 0.42), Q::frame(Y, X)),
            ])
        } else {
            // three wide trays in a stack: a ray that crosses all three came from outside
            let mut q: Vec<Prim> = (0..3).map(|i| Prim::new(Form::Box, v(1.0, 1.0, 0.09)).at(v(0.0, 0.0, 0.12 + 0.62 * i as f32), QI)).collect();
            for (sx, sy) in [(1.0f32, 1.0f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] { q.push(Prim::new(Form::Box, v(0.05, 0.05, 0.68)).at(v(sx * 0.92, sy * 0.92, 0.74), QI)); }
            ("Ray counter", "OI 0377", q)
        };
        let i = b.part(name, Style::Probe, shop, Mat::Paint, chalk, q, o, fr);
        b.label(i, tag);
        b.join(i, ap, o + Y * 0.8);
        b.join(i, ap, o - Y * 0.8);
    }

    // ---- core drill under the bow ----
    let dm = b.bx("Drill mount", Style::Pylon, press, Mat::Steel, grey, v(0.0, -2.03, -6.5), v(0.6, 0.1, 0.6));
    b.join_as(dm, cs[1][3].unwrap(), v(0.9, -1.9, -6.5), Kind::Weld, Line::None);
    b.join_as(dm, cs[1][3].unwrap(), v(-0.9, -1.9, -6.5), Kind::Weld, Line::None);
    let rig = b.beam("Drill tower", Style::Truss, press, Mat::Paint, yellow, v(0.0, -2.15, -6.75), v(0.0, -5.4, -6.75), 0.24, 0.2);
    b.join(rig, dm, v(0.6, -2.3, -6.8));
    b.join(rig, dm, v(-0.6, -2.3, -6.8));
    let dr = b.bx("Drill motor", Style::Pump, shop, Mat::Paint, chalk, v(0.0, -2.75, -6.2), v(0.28, 0.4, 0.3));
    b.label(dr, "OI 0378");
    b.join(dr, rig, v(0.6, -2.75, -6.52));
    let p1 = b.rod("Drill pipe", Style::Pipe, press, Mat::Steel, steel, v(0.0, -3.17, -6.2), v(0.0, -5.2, -6.2), 0.1, 0.1);
    b.join_as(p1, dr, v(0.4, -3.2, -6.0), Kind::Collar, Line::None);
    let p2 = b.rod("Drill pipe", Style::Pipe, press, Mat::Steel, steel, v(0.0, -5.24, -6.2), v(0.0, -7.0, -6.2), 0.1, 0.1);
    b.join_as(p2, p1, v(0.4, -5.2, -6.0), Kind::Collar, Line::None);
    let guide = b.bx("Drill guide", Style::Pylon, press, Mat::Steel, yellow, v(0.0, -4.9, -6.43), v(0.2, 0.1, 0.11));
    b.join(guide, rig, v(0.5, -4.9, -6.55));
    let bit = b.rod("Core bit", Style::Bell, shop, Mat::Steel, steel, v(0.0, -7.04, -6.2), v(0.0, -7.5, -6.2), 0.16, 0.22);
    b.parts[bit].style = Style::Rig;
    b.join_as(bit, p2, v(0.4, -7.0, -6.0), Kind::Collar, Line::None);

    // ---- drive: two ion engines on struts, outside the shadow, and their gas on the store roof ----
    for x in [-1.0f32, 1.0] {
        let m = |a: f32, y: f32, z: f32| v(x * a, y, z);
        let (hi, lo) = if x > 0.0 { (0, 1) } else { (4, 3) };
        let e = b.rod("Ion engine", Style::Engine, shop, Mat::Steel, steel, m(4.7, 0.3, 3.2), m(4.7, 0.3, 6.6), 0.62, 0.62);
        for (f, y0, y1, z) in [(hi, 1.36f32, 0.62f32, 4.1f32), (lo, -0.76, -0.02, 4.1), (hi, 1.36, 0.62, 5.6), (lo, -0.76, -0.02, 5.6)] {
            let s = b.beam("Engine strut", Style::Beam, press, Mat::Paint, grey, m(2.02, y0, z), m(4.13, y1, z), 0.11, 0.13);
            b.join(s, ss[if z < 4.4 { 0 } else { 1 }][f].unwrap(), m(2.0, y0 + (y0 - 0.3).signum() * 0.8, z));
            b.join(s, e, m(3.9, y1 + (y1 - 0.3).signum() * 0.8, z));
        }
        let k = b.rod("Drive coil", Style::Coil, shop, Mat::Copper, c(0x9a5f3a), m(4.7, 0.3, 6.64), m(4.7, 0.3, 7.7), 0.8, 0.8);
        b.role(k, Role::Coil);
        b.join(k, e, m(4.7, 1.3, 6.4));
        b.join(k, e, m(4.7, -0.7, 6.4));
        let n = b.rod("Ion grid", Style::Rig, shop, Mat::Steel, steel, m(4.7, 0.3, 7.74), m(4.7, 0.3, 8.1), 0.8, 0.8);
        b.join(n, k, m(4.7, 1.4, 7.8));
        let w = b.run("Power run", Role::Wire, &[m(0.12, 2.98, 6.7), m(1.9, 2.98, 6.75), m(4.3, 1.5, 6.7), m(4.55, 1.16, 7.0)], 0.07, wt);
        b.join_as(w, w1, m(0.2, 3.4, 6.7), Kind::Plug, Line::Power);
        b.join_as(w, k, m(4.4, 1.6, 7.0), Kind::Plug, Line::Power);
        b.join(w, pc, m(1.0, 3.1, 6.6));
        let g = b.rod("Gas tank", Style::Tank, shop, Mat::Paint, sage, m(0.92, 3.18, 2.5), m(0.92, 3.18, 5.7), 0.62, 0.62);
        b.join(g, ss[0][5].unwrap(), m(1.7, 2.6, 3.4));
        b.join(g, ss[1][5].unwrap(), m(1.7, 2.6, 4.9));
        let l = b.run("Gas line", Role::Plain, &[m(1.62, 3.0, 4.1), m(2.6, 2.6, 4.1), m(4.5, 1.0, 4.1)], 0.06, steel);
        b.join_as(l, g, m(1.6, 3.4, 4.1), Kind::Collar, Line::None);
        b.join_as(l, e, m(4.5, 1.3, 4.1), Kind::Collar, Line::None);
        for (q, z) in [(pa, -3.4f32), (pc, 6.9)] {
            let t = b.bx("Thruster pod", Style::Pod, shop, Mat::Dark, ink, m(2.3, 3.1, z), v(0.26, 0.23, 0.34));
            b.join(t, q, m(1.8, 3.0, z - 0.3));
        }
    }

    // ---- radio dish, and a loose lead plate to hide behind ----
    let mast = b.rod("Radio mast", Style::Mast, shop, Mat::Steel, steel, v(-0.5, 2.72, -4.6), v(-0.5, 4.0, -4.6), 0.1, 0.08);
    b.join(mast, cs[2][7].unwrap(), v(-0.9, 2.8, -4.6));
    let dish = b.rod("Radio dish", Style::Dish, shop, Mat::Steel, chalk, v(-0.5, 4.02, -4.6), v(-0.5, 4.45, -4.6), 0.12, 0.85);
    b.join(dish, mast, v(-0.9, 4.0, -4.6));
    // two slabs with a slot between, wide enough for the cutter and too narrow for the source to look through as well
    let q = [(0.43f32, 0.0f32, 0.38f32, 0.85f32), (-0.43, 0.0, 0.38, 0.85), (0.0, 0.79, 0.05, 0.06), (0.0, -0.79, 0.05, 0.06)].map(|(y, z, h, w)| Prim::new(Form::Box, v(0.075, h, w)).at(v(0.0, y, z), QI)).to_vec();
    let hand = b.part("Hand shield", Style::Lead, press, Mat::Dark, lead, q, v(0.5, AXIS, 10.5), QI);
    b.label(hand, "STAY BEHIND THE LEAD");
    b.join_as(hand, stem[1], v(0.5, AXIS + 0.9, 10.5), Kind::Latch, Line::None);

    // ---- lights ----
    let (warm, cold, amber) = (v(1.0, 0.72, 0.42) * 4.0, v(0.8, 0.92, 1.0) * 4.6, v(1.0, 0.66, 0.34) * 9.0);
    // the light has to reach the plates themselves, which stand a little outside the room's own box
    let out = v(0.18, 0.18, 0.0);
    let l = |b: &Builder, r: u8| (b.rooms[r as usize].lo - out, b.rooms[r as usize].hi + out);
    // one at each end, shining down the length of the room, so the walls are lit as well as the deck
    for (r, fore, aft, zf, za, col, y) in [(count, cf[1], cf[3], -7.2f32, -3.85f32, cold, 1.9f32), (live, lf[0], lf[2], -2.95, 1.35, warm, 1.15), (store, sf[0], sf[2], 2.3, 6.4, amber, 1.9)] {
        let (lo, hi) = l(&b, r);
        b.lamp(fore, v(0.0, y, zf), v(0.0, -0.35, 1.0).norm(), col, lo, hi);
        b.lamp(aft, v(0.0, y, za), v(0.0, -0.35, -1.0).norm(), col, lo, hi);
    }

    // what the institute spent its money on
    for p in &mut b.parts { p.value *= match p.name { "Hot core" => 6.0, "Microscope" => 8.0, "Field probe" | "Ray counter" | "Flight tube" => 3.0, "Neutron oven" | "Bending magnet" | "Drill motor" | "Core bit" => 2.0, _ => 1.0 }; }

    b.finish(WHICH, v(7.0, 3.5, -19.0))
}
