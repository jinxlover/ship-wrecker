//! Honest Shadow, a crack finder: a sliding caliper that shines a sealed source through a customer's keel onto film.
//! Coordinates are laid out in `docs/ships/honest_shadow.md`; the way light falls through them is in `src/rays.rs`.
use super::*;

/// The way the source travels, from the tip of the port jaw to its place in the flask.
pub const PATH: [V3; 7] = [v(-6.0, 0.0, -15.0), v(-6.0, 0.0, -9.0), v(-6.0, 0.0, -4.2), v(-4.6, 0.0, -3.1), v(-2.2, -0.25, -2.5), v(-0.9, -0.55, -1.5), v(-0.9, -0.55, 0.4)];
/// Which points of the path the source can rest at: tip, middle, home.
pub const STOPS: [usize; 3] = [0, 1, 6];

pub fn build(mut b: Builder) -> Ship {
    let (cream, ochre, slate, ink, steel, lead, red, green) = (c(0xbdb49a), c(0xb98a2a), c(0x4d5a63), c(0x23262b), c(0x8b9298), c(0x6b7079), c(0x8c3326), c(0x4c5f4f));
    let o = chamfered(0.55, 0.5);
    let st = [Station(2.0, 2.2, 2.1, 0.0), Station(3.0, 2.6, 2.5, 0.0), Station(6.2, 2.6, 2.5, 0.0), Station(11.0, 2.6, 2.5, 0.0), Station(14.2, 2.6, 2.5, 0.0), Station(17.2, 2.6, 2.5, 0.0), Station(18.6, 1.95, 1.85, 0.0)];
    let wind = b.room("winding room", v(-2.45, -2.35, 2.1), v(2.45, 2.35, 6.13), 1.0);
    let read = b.room("reading room", v(-2.45, -2.35, 6.27), v(2.45, 2.35, 10.93), 1.0);
    let bunk = b.room("bunk room", v(-2.45, -2.35, 11.07), v(2.45, 2.35, 14.13), 1.0);
    let eng = b.room("engine room", v(-2.45, -2.35, 14.27), v(2.45, 2.35, 18.5), 0.0);

    // ---- hull ----
    let (d_in, d_out) = ((0.0f32, 0.64f32, -1.6f32, 0.75f32), (0.0f32, 0.7f32, -1.1f32, 1.05f32));
    let d_bow = (1.0f32, 0.5f32, -0.95f32, 0.95f32);
    let bow = b.bulkhead("Bow plate", st[0], &o, 0.0, 0.16, slate, Some(d_bow));
    let f1 = b.ring(st[1], &o, 0.15, steel);
    let w2 = b.bulkhead("Bulkhead", st[2], &o, 0.15, 0.14, cream, Some(d_in));
    let w3 = b.bulkhead("Bulkhead", st[3], &o, 0.15, 0.14, cream, Some(d_in));
    let w4 = b.bulkhead("Bulkhead", st[4], &o, 0.15, 0.14, cream, Some(d_in));
    let f5 = b.ring(st[5], &o, 0.15, steel);
    let stern = b.bulkhead("Stern plate", st[6], &o, 0.0, 0.16, slate, Some(d_out));
    b.parts[bow].rooms = [wind, NOROOM];
    b.parts[w2].rooms = [wind, read];
    b.parts[w3].rooms = [read, bunk];
    b.parts[w4].rooms = [bunk, eng];
    b.parts[stern].rooms = [eng, NOROOM];
    let fr = [bow, f1, w2, w3, w4, f5, stern];
    let sk = b.loft(&st, &o, &fr, &[wind, wind, read, bunk, eng, eng], |s, i| {
        let p = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });
        match (s, i) {
            (0, _) => skin("Bow panel", slate),
            (5, _) => skin("Tail panel", if i % 2 == 0 { ink } else { slate }),
            (2, 1) | (2, 5) => p("Side plate", cream, "HONEST SHADOW"),
            (1, 1) | (1, 5) => p("Side plate", ochre, "SOURCE CREW ONLY"),
            (4, 7) => p("Roof plate", cream, "R-60"),
            (_, 3) => skin("Belly plate", ink),
            (_, 2) | (_, 4) => skin("Bilge plate", slate),
            (_, 7) => skin("Roof plate", cream),
            (_, 1) | (_, 5) => skin("Side plate", cream),
            _ => skin("Shoulder plate", if s == 3 { ochre } else { cream }),
        }
    });
    let db = b.door("Bow door", bow, d_bow, -1.0, 1.0, [wind, NOROOM], ochre);
    b.label(db, "METER ON");
    b.door("Winding room door", w2, d_in, 1.0, 1.0, [wind, read], ochre);
    b.door("Reading room door", w3, d_in, 1.0, 1.0, [read, bunk], red);
    b.door("Bunk room door", w4, d_in, 1.0, 1.0, [bunk, eng], ochre);
    let dr = b.door("Stern door", stern, d_out, 1.0, 1.0, [eng, NOROOM], ochre);
    b.label(dr, "METER ON BEFORE ENTRY");

    // ---- keel and decks ----
    let kb = |b: &mut Builder, z0: f32, z1: f32| b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Paint, ink, v(0.0, -1.97, (z0 + z1) * 0.5), v(0.26, 0.16, (z1 - z0) * 0.5));
    let (k1, keel, k3, k4) = (kb(&mut b, 2.85, 6.11), kb(&mut b, 6.29, 10.91), kb(&mut b, 11.09, 14.11), kb(&mut b, 14.29, 17.35));
    b.parts[keel].anchor = true;
    for (k, f, z, s) in [(k1, f1, 3.7, 1.0f32), (k1, w2, 5.6, -1.0), (keel, w2, 6.9, 1.0), (keel, w3, 10.3, -1.0), (k3, w3, 11.7, 1.0), (k3, w4, 13.6, -1.0), (k4, w4, 14.9, 1.0), (k4, f5, 16.5, -1.0)] { b.join(k, f, v(0.9 * s, -1.92, z)); }
    let mut deck = vec![];
    for (z0, z1, fa, fb) in [(3.15f32, 6.1f32, f1, w2), (6.3, 10.9, w2, w3), (11.1, 14.1, w3, w4), (14.3, 17.05, w4, f5)] {
        let d = b.bx("Deck plate", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, -1.75, (z0 + z1) * 0.5), v(1.7, 0.05, (z1 - z0) * 0.5));
        b.join(d, fa, v(1.2, -1.0, z0 + 0.7));
        b.join(d, fb, v(-1.2, -1.0, z1 - 0.7));
        deck.push(d);
    }

    // ---- yoke: two rails across the bow, struts back to the hull ----
    let mut rails = vec![];
    for y in [-1.35f32, 1.35] {
        let r: Vec<usize> = [-7.0f32, -2.34, 2.34, 7.0].iter().map(|&x| b.bx("Yoke rail", Style::Beam, Bay::Press, Mat::Paint, ochre, v(x, y, 0.0), v(2.3, 0.26, 0.3))).collect();
        for (i, x) in [(0usize, -4.67f32), (1, 0.0), (2, 4.67)] { for z in [1.2f32, -1.2] { b.join(r[i], r[i + 1], v(x, y, z)); } }
        rails.push(r);
    }
    for (i, y) in [(0usize, -1.35f32), (1, 1.35)] {
        for (k, x) in [(1usize, -1.4f32), (2, 1.4)] {
            let s = b.bx("Yoke strut", Style::Pylon, Bay::Press, Mat::Paint, slate, v(x, y, 1.11), v(0.22, 0.24, 0.79));
            b.join(s, bow, v(x * 1.9, y * 1.2, 1.5));
            b.join(s, rails[i][k], v(x * 1.9, y * 1.2, 0.7));
        }
        for (k, x) in [(1usize, -1.0f32), (2, 1.0)] {
            let s = b.beam("Yoke brace", Style::Truss, Bay::Press, Mat::Paint, slate, v(x * 4.35, y * 0.93, 0.44), v(x * 2.79, y * 0.72, 3.9), 0.12, 0.12);
            b.join(s, rails[i][k], v(x * 4.3, y * 0.6, 1.0));
            b.join(s, sk[1][if x > 0.0 { 1 } else { 5 }].unwrap(), v(x * 3.2, y * 0.3, 4.2));
        }
    }
    // a gearbox in the middle turns two long screws; each pushes a jaw carriage
    let gear = b.bx("Jaw gearbox", Style::Pump, Bay::Workshop, Mat::Paint, red, v(0.0, 1.98, 0.0), v(0.45, 0.35, 0.34));
    b.join(gear, rails[1][1], v(-0.3, 1.9, 1.0));
    b.join(gear, rails[1][2], v(0.3, 1.9, -1.0));

    // ---- jaws ----
    let mut chords: Vec<[[usize; 3]; 2]> = vec![];
    let mut posts: Vec<Vec<usize>> = vec![];
    let zs = [(-0.8f32, -6.35f32), (-6.4, -11.95), (-12.0, -17.5)];
    for (side, x) in [(0usize, -7.6f32), (1, 7.6)] {
        let sx = x.signum();
        let car = b.bx("Jaw carriage", Style::Pylon, Bay::Press, Mat::Paint, red, v(x, 0.0, -0.54), v(0.7, 1.72, 0.21));
        for y in [0usize, 1] { for d in [-1.0f32, 1.0] { b.join(car, rails[y][if side == 0 { 0 } else { 3 }], v(x + d * 1.4, [-1.35, 1.35][y], -0.3)); } }
        let nut = b.bx("Screw nut", Style::Pump, Bay::Workshop, Mat::Steel, steel, v(sx * 7.1, 2.05, -0.2), v(0.36, 0.28, 0.4));
        b.join(nut, car, v(sx * 7.1, 1.9, -1.4));
        let scr = b.rod("Jaw screw", Style::Spire, Bay::Workshop, Mat::Steel, steel, v(sx * 0.47, 2.05, 0.0), v(sx * 6.72, 2.05, 0.0), 0.11, 0.11);
        b.join_as(scr, gear, v(sx * 0.6, 2.6, 0.3), Kind::Collar, Line::None);
        b.join_as(scr, nut, v(sx * 6.6, 2.6, 0.3), Kind::Collar, Line::None);
        let mut ch = [[0usize; 3]; 2];
        for (yi, y) in [(0usize, -1.2f32), (1, 1.2)] {
            for (k, &(z0, z1)) in zs.iter().enumerate() {
                ch[yi][k] = b.bx("Jaw chord", Style::Beam, Bay::Press, Mat::Paint, if k == 2 { ochre } else { cream }, v(x, y, (z0 + z1) * 0.5), v(0.17, 0.2, (z0 - z1) * 0.5));
                let on = if k == 0 { car } else { ch[yi][k - 1] };
                for d in [-1.0f32, 1.0] { b.join(ch[yi][k], on, v(x + d, y + d * 0.3, z0 + 0.02)); }
            }
        }
        let mut ps = vec![];
        for (z, k) in [(-3.5f32, 0usize), (-6.1, 0), (-12.4, 2), (-17.2, 2)] {
            let p = b.bx("Jaw post", Style::Beam, Bay::Press, Mat::Paint, cream, v(x, 0.0, z), v(0.12, 0.98, 0.12));
            for yi in 0..2 { b.join(p, ch[yi][k], v(x + sx, [-0.95, 0.95][yi], z + 0.4)); }
            ps.push(p);
        }
        // the port jaw is left open amidships, where the crew reach the middle cup
        for (z0, z1, k0, k1, port) in [(-1.0f32, -3.2f32, 0usize, 0usize, true), (-6.6, -11.8, 1, 1, false), (-12.7, -16.9, 2, 2, true)] {
            if side == 0 && !port { continue; }
            let q = b.beam("Jaw brace", Style::Truss, Bay::Press, Mat::Paint, slate, v(x, -0.93, z0), v(x, 0.93, z1), 0.07, 0.07);
            b.join(q, ch[0][k0], v(x + sx, -0.9, z0));
            b.join(q, ch[1][k1], v(x + sx, 0.9, z1));
        }
        chords.push(ch);
        posts.push(ps);
    }
    b.label(chords[0][1][1], "KEEP BEHIND THE WALL");
    b.label(chords[1][1][1], "KEEP BEHIND THE WALL");
    let block = |b: &mut Builder, name: &'static str, pos: V3, half: V3, rot: Q| { let i = b.part(name, Style::Lead, Bay::Press, Mat::Dark, lead, vec![Prim::new(Form::Box, half)], pos, rot); b.parts[i].mass *= 2.5; i };
    let trim = block(&mut b, "Trim weight", v(-7.6, -2.13, 0.0), v(0.8, 0.48, 0.42), QI);
    for x in [-8.6f32, -6.6] { b.join(trim, rails[0][0], v(x, -1.7, -1.0)); }
    // ---- the shadow wall ----
    let px = [-5.7f32, -3.03, -0.37, 2.3];
    let wp: Vec<usize> = px.iter().enumerate().map(|(i, &x)| {
        let h = if i == 3 { 1.92 } else { 3.7 };
        let p = b.bx("Wall post", Style::Beam, Bay::Press, Mat::Paint, ochre, v(x, 0.0, -0.44), v(0.12, h, 0.12));
        for y in [0usize, 1] { b.join(p, rails[y][[0, 1, 1, 2][i]], v(x + 0.6, [-1.35, 1.35][y], 0.6)); }
        p
    }).collect();
    let mut slip = 0;
    for col in 0..3 {
        for (row, &(y0, y1)) in [(-3.7f32, -2.1f32), (-2.1, -0.47), (-0.47, 1.6), (1.6, 3.7)].iter().enumerate() {
            if col == 2 && (row == 0 || row == 3) { continue; }
            let slipped = col == 1 && row == 2;
            let (x, y) = ((px[col] + px[col + 1]) * 0.5, if slipped { 0.52 } else { (y0 + y1) * 0.5 });
            let rot = if slipped { Q::axis(Z, -0.1) } else { QI };
            let k = block(&mut b, if slipped { "Slipped slab" } else { "Wall slab" }, v(x, y, -0.66), if slipped { v(1.25, 0.85, 0.085) } else { v(1.335, (y1 - y0) * 0.5, 0.085) }, rot);
            for (p, s) in [(wp[col], -1.0f32), (wp[col + 1], 1.0)] { b.join(k, p, v(x + s * 1.2, y, -2.0)); }
            if slipped { slip = k; } else if row == 3 && col == 0 { b.label(k, "SHADOW ENDS HERE"); }
        }
    }

    // ---- lead cups ----
    // each cup is a box of blocks, open towards the film
    let cup = |b: &mut Builder, z: f32, rear: bool, ch: [usize; 2]| -> usize {
        let shoe = b.part("Cup shoe", Style::Pylon, Bay::Press, Mat::Paint, red, vec![Prim::new(Form::Box, v(0.09, 1.38, 0.22)).at(v(-0.24, 0.0, 0.0), QI), Prim::new(Form::Box, v(0.22, 0.3, 0.2)).at(v(0.08, 0.0, 0.0), QI)], v(-7.07, 0.0, z), QI);
        for (i, y) in [(0usize, -1.2f32), (1, 1.2)] { b.join(shoe, ch[i], v(-6.8, y, z - 0.9)); }
        let back = block(b, "Cup block", v(-6.6, 0.0, z), v(0.14, 0.7, 0.72), QI);
        for y in [-1.0f32, 1.0] { b.join(back, shoe, v(-6.9, y, z)); }
        let mut on = vec![(v(0.0, 0.57, 0.0), v(0.44, 0.13, 0.72)), (v(0.0, -0.57, 0.0), v(0.44, 0.13, 0.72)), (v(0.0, 0.0, -0.58), v(0.44, 0.42, 0.14))];
        if rear { on.push((v(0.0, 0.0, 0.58), v(0.44, 0.42, 0.14))); }
        for (p, h) in on {
            let k = block(b, "Cup block", v(-6.0, 0.0, z) + p, h, QI);
            let n = p.norm();
            b.join(k, back, v(-6.44, 0.0, z) + p + n * 1.2);
        }
        back
    };
    let tip = cup(&mut b, -15.0, false, [chords[0][0][2], chords[0][1][2]]);
    let mid = cup(&mut b, -9.0, true, [chords[0][0][1], chords[0][1][1]]);

    // ---- guide tube ----
    let tube = |b: &mut Builder, pts: &[V3]| b.run("Guide tube", Role::GuideTube, pts, 0.085, c(0xa9843a));
    let t_tip = tube(&mut b, &[v(-6.0, 0.0, -15.1), v(-6.0, 0.0, -11.05)]);
    let t_mid = tube(&mut b, &[v(-6.0, 0.0, -11.0), v(-6.0, 0.0, -7.4)]);
    let t_root = tube(&mut b, &[v(-6.0, 0.0, -7.35), v(-6.0, 0.0, -4.25)]);
    let t_loop = tube(&mut b, &[PATH[2], PATH[3], PATH[4], PATH[5], v(-0.9, -0.55, -0.42)]);
    for (x, y, z) in [(t_tip, t_mid, -11.02f32), (t_mid, t_root, -7.37), (t_root, t_loop, -4.22)] { b.join_as(x, y, v(-6.0, 0.6, z), Kind::Collar, Line::None); }
    for (t, on, z) in [(t_tip, tip, -14.45f32), (t_mid, mid, -8.75)] {
        let k = b.bx("Tube clip", Style::Gauge, Bay::Workshop, Mat::Steel, steel, v(-6.27, 0.0, z), v(0.17, 0.06, 0.08));
        b.join(k, on, v(-6.4, 0.5, z));
        b.join(k, t, v(-6.05, 0.5, z));
    }
    for (t, p, z) in [(t_tip, posts[0][2], -12.4f32), (t_root, posts[0][1], -6.1)] {
        let k = b.beam("Tube bracket", Style::Beam, Bay::Press, Mat::Steel, steel, v(-7.46, 0.0, z), v(-6.1, 0.0, z), 0.06, 0.08);
        b.join(k, p, v(-7.2, 0.4, z));
        b.join(k, t, v(-6.2, 0.4, z));
    }
    // the rear block of the tip cup, broken off and jammed across the tube just ahead of the middle cup
    let jam = block(&mut b, "Broken block", v(-6.0, 0.02, -10.4), v(0.44, 0.42, 0.14), Q::axis(Z, 0.35));
    for y in [-1.0f32, 1.0] { b.seam(jam, t_mid, v(-6.0, y * 0.16, -10.57), X, -Z, Y, v(0.26, 0.17, 0.13), Kind::Latch, Line::None, false); }
    b.role(jam, Role::Jam);
    b.parts[jam].param[0] = 4.6;
    // the customer: a length of keel still between the jaws. It swung onto the port jaw and its torn plates closed on the tube
    // upright above its floors, leaning in below them, torn off at the top and the bottom
    let (prime, hull) = (c(0x6a3526), c(0x46545c));
    let kz = [-13.2f32, -10.2, -7.2, -4.2];
    let lean = 0.9f32;
    let kf: Vec<[usize; 2]> = kz.iter().enumerate().map(|(i, &z)| [-1.0f32, 1.0].map(|up| {
        let (top, foot) = (if up > 0.0 { [1.7f32, 2.58, 2.15, 2.58][i] } else { [2.58f32, 2.0, 2.58, 2.3][i] }, 0.08f32);
        let end = if up > 0.0 { 3.04 } else { 3.04 - lean * (top - foot) / 2.5 };
        let h = (top - foot) * 0.5;
        let mut prims = vec![Prim::new(Form::Plate([-3.04, 3.04, -end, end]), v(3.04, 0.06, h)), Prim::new(Form::Box, v(2.1, 0.1, 0.035)).at(v(0.0, -up * 0.12, 0.3), QI)];
        let (pos, rot) = (v(-2.2, up * (foot + h), z), Q::axes(X, v(0.0, 0.0, -up), v(0.0, up, 0.0)));
        // the last frame is still squeezed by the jaws, and its torn feet lie on the loop of the tube
        if i == 3 { prims.push(Prim::new(Form::Box, v(0.2, 0.05, 0.72)).at(rot.inv(v(-3.4, if up > 0.0 { 0.1 } else { -0.35 }, z + 0.75) - pos), rot.conj())); }
        let f = b.part(if i == 3 { "Squeezed frame" } else { "Keel frame" }, Style::Keel, Bay::Press, Mat::Paint, prime, prims, pos, rot);
        b.parts[f].param[1] = 2.0;
        if i == 3 { b.role(f, Role::Jam); b.parts[f].param[0] = 13.86; }
        f
    })).collect();
    let mut plates = [[[0usize; 2]; 3]; 2];
    for k in 0..3 {
        let z = (kz[k] + kz[k + 1]) * 0.5;
        // where the torn edges bear on the tube
        let lip = [-11.7f32, -7.9, -5.3][k];
        let mut prims = vec![Prim::new(Form::Box, v(3.04, 0.05, 1.42)), Prim::new(Form::Box, v(0.33, 0.045, 0.14)).at(v(-3.37, 0.0, lip - z), QI)];
        for (x, r) in [(0.1f32, 0.1f32), (-0.32, 0.07)] { prims.push(Prim::new(Form::Cone(r, r), v(r, r, 1.3)).at(v(x, 0.05 + r, 0.0), QI)); }
        let floor = b.part("Keel floor", Style::Keel, Bay::Workshop, Mat::Paint, prime, prims, v(-2.2, 0.0, z), QI);
        b.role(floor, Role::Jam);
        b.parts[floor].param[0] = lip + 15.0;
        // caught on the tube, under the plates: the keel cannot be dragged off whole
        b.join_as(floor, if k == 0 { t_tip } else if k == 1 { t_mid } else { t_root }, v(-5.8, 1.0, lip), Kind::Latch, Line::None);
        for (f, s) in [(k, -1.0f32), (k + 1, 1.0)] { for (t, y) in [(0usize, -1.0f32), (1, 1.0)] { b.join(floor, kf[f][t], v(-2.2 + s * y * 1.2, y * 0.9, z + s * 0.9)); } }
        for (side, x) in [(0usize, -5.33f32), (1, 0.93)] { for (t, y) in [(0usize, -1.0f32), (1, 1.0)] {
            let d = if y > 0.0 { Y } else { v(if side == 0 { lean } else { -lean }, -2.5, 0.0).norm() };
            let rot = Q::axes(d, Z.cross(d), Z);
            let pos = v(x, y * 0.08, z) + d * 1.25;
            // how far each corner is torn short
            let (n, m) = [[[0.0f32, 0.5], [0.75, 0.1]], [[0.45, 0.0], [0.0, 0.6]], [[0.1, 0.7], [0.4, 0.0]]][k][(side + t) % 2].into();
            let mut prims = vec![Prim::new(Form::Plate([-1.25, 1.25 - n, -1.25, 1.25 - m]), v(1.25, 0.07, 1.42))];
            let inner = if rot.rot(Y).x * (x + 2.2) > 0.0 { -1.0f32 } else { 1.0 };
            for q in [-0.5f32, 0.3] { prims.push(Prim::new(Form::Box, v(0.03, 0.09, 1.2)).at(v(q, inner * 0.15, 0.0), QI)); }
            if side == 0 {
                // a lip bent out over the tube, and its edge folded down round it
                prims.push(Prim::new(Form::Box, v(0.24, 0.05, 0.2)).at(rot.inv(v(-5.65, y * 0.17, lip) - pos), rot.conj()));
                prims.push(Prim::new(Form::Box, v(0.13, 0.04, 0.17)).at(rot.inv(v(-5.99, y * 0.16, lip) - pos), rot.conj().mul(Q::axis(Z, y * 0.45))));
            }
            let p = b.part(if side == 0 { "Torn plate" } else { "Keel plate" }, Style::Keel, Bay::Workshop, Mat::Paint, hull, prims, pos, rot);
            b.parts[p].param = [lip + 15.0, 1.0, -inner, 0.0];
            // cut from inside the keel, where the plate itself is the shade
            for (f, s) in [(k, -1.0f32), (k + 1, 1.0)] { b.join(p, kf[f][t], v(-2.2 + (x + 2.2) * 0.8, y * 1.2 + s * 0.2, z + s * 0.9)); }
            if side == 0 { b.role(p, Role::Jam); }
            plates[side][k][t] = p;
        } }
    }
    b.seam(slip, t_loop, v(-0.9, -0.4, -0.78), X, -Z, Y, v(0.26, 0.16, 0.13), Kind::Latch, Line::None, false);
    b.role(slip, Role::Jam);
    b.parts[slip].param[0] = 17.6;

    // grip pads that clamp the customer
    for (x, y, z, ch, on) in [(-1.0f32, 1.2f32, -12.9f32, chords[0][1][2], plates[0][0][1]), (-1.0, -1.2, -4.35, chords[0][0][0], plates[0][2][0]), (1.0, 1.2, -4.35, chords[1][1][0], plates[1][2][1]), (1.0, -1.2, -4.35, chords[1][0][0], plates[1][2][0])] {
        // the lower pads swivel to lie flat on the leaning side
        let (tilt, dx) = if y < 0.0 { (-x * lean.atan2(2.5), -x * 0.4) } else { (0.0, 0.0) };
        let (pad, arm) = if x < 0.0 { (-5.55f32 + dx, -5.7f32 + dx) } else { (1.15 + dx, 1.3 + dx) };
        let a = b.beam("Grip arm", Style::Beam, Bay::Press, Mat::Paint, slate, v(x * 7.41, y, z), v(arm + x * 0.02, y, z), 0.13, 0.13);
        b.join(a, ch, v(x * 7.0, y + 0.6, z + 0.5));
        let p = b.part("Grip pad", Style::Fender, Bay::Workshop, Mat::Rubber, ink, vec![Prim::new(Form::Box, v(0.13, 0.42, 0.42))], v(pad, y, z), Q::axis(Z, tilt));
        b.join(p, a, v(pad + x * 0.4, y + 0.6, z + 0.3));
        b.join(p, on, v(pad, y + y.signum() * 0.9, z));
    }

    // ---- flask ----
    // a lead drum, closed in front and open at the back, where a separate plug bolts on
    let fc = v(-0.9, -0.55, 0.38);
    let mut shell: Vec<Prim> = (0..8).map(|k| { let a = k as f32 * std::f32::consts::FRAC_PI_4; let d = v(a.sin(), a.cos(), 0.0); Prim::new(Form::Box, v(0.215, 0.07, 0.74)).at(d * 0.45, Q::axes(v(d.y, -d.x, 0.0), d, Z)) }).collect();
    shell.push(Prim::new(Form::Cone(0.4, 0.4), v(0.4, 0.4, 0.08)).at(v(0.0, 0.0, -0.66), QI));
    let flask = b.part("Flask", Style::Flask, Bay::Vault, Mat::Paint, ochre, shell, fc, QI);
    b.role(flask, Role::Flask);
    b.label(flask, "SOURCE INSIDE");
    b.parts[flask].mass *= 9.0;
    b.parts[flask].value *= 11.0;
    let plug = b.rod("Flask plug", Style::Lead, Bay::Vault, Mat::Paint, red, v(-0.9, -0.55, 1.14), v(-0.9, -0.55, 1.32), 0.52, 0.52);
    b.role(plug, Role::Plug);
    b.label(plug, "KEEP ON FLASK");
    b.parts[plug].mass *= 9.0;
    let cradle = b.bx("Flask cradle", Style::Cradle, Bay::Press, Mat::Steel, steel, v(-0.9, -0.55, 1.62), v(0.42, 0.42, 0.28));
    for s in [-1.0f32, 1.0] {
        b.join_as(plug, flask, v(-0.9 + s * 1.2, -0.55, 1.13), Kind::Latch, Line::None);
        b.join(cradle, plug, v(-0.9, -0.55 + s * 1.2, 1.33));
        b.join(cradle, bow, v(-0.9 + s * 0.9, -0.55, 1.85));
    }
    b.join_as(t_loop, flask, v(-0.9, 0.0, -0.4), Kind::Collar, Line::None);

    // ---- film wall ----
    let ze = [-17.4f32, -14.28, -11.14, -8.0, -4.86];
    let ribs: Vec<usize> = ze.iter().enumerate().map(|(i, &z)| {
        let z = z + if i == 0 { 0.12 } else if i == 4 { -0.12 } else { 0.0 };
        let r = b.bx("Film rib", Style::Truss, Bay::Workshop, Mat::Paint, slate, v(7.27, 0.0, z), v(0.13, 3.7, 0.1));
        for y in [0usize, 1] { b.join(r, chords[1][y][[2, 2, 1, 1, 0][i]], v(8.2, [-1.6, 1.6][y], z + if i == 0 { 0.6 } else { -0.6 })); }
        r
    }).collect();
    for k in 0..4 {
        for (y, d) in [(-1.85f32, -1.0f32), (1.85, 1.0)] {
            let z = (ze[k] + ze[k + 1]) * 0.5;
            let s = b.bx("Backing slab", Style::Lead, Bay::Workshop, Mat::Dark, lead, v(7.03, y, z), v(0.085, 1.85, 1.57));
            b.parts[s].mass *= 2.5;
            b.parts[s].value *= 0.4;
            b.join(s, ribs[k], v(8.0, y + d * 0.6, z - 1.0));
            b.join(s, ribs[k + 1], v(8.0, y - d * 0.3, z + 1.0));
            let h = b.bx("Film holder", Style::Holder, Bay::Workshop, Mat::Paint, if (k + (d > 0.0) as usize) % 2 == 0 { cream } else { green }, v(6.83, y, z), v(0.09, 1.72, 1.46));
            b.parts[h].value *= 0.4;
            for e in [-0.8f32, 0.8] { b.join(h, s, v(6.2, y + d * 2.4, z + e)); }
        }
    }

    // ---- engine on a gimbal ring, held off the stern by four struts ----
    let ring = b.rod("Gimbal ring", Style::Cradle, Bay::Press, Mat::Steel, steel, v(0.0, 0.0, 20.5), v(0.0, 0.0, 20.82), 1.2, 1.2);
    for x in [-1.0f32, 1.0] { for y in [-1.0f32, 1.0] {
        let s = b.beam("Thrust strut", Style::Beam, Bay::Press, Mat::Paint, slate, v(x * 1.2, y * 1.32, 18.72), v(x * 0.84, y * 0.74, 20.48), 0.12, 0.12);
        b.join(s, stern, v(x * 1.7, y * 1.5, 19.0));
        b.join(s, ring, v(x * 1.4, y * 1.2, 20.4));
    } }
    let e = b.rod("Tender engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(0.0, 0.0, 20.85), v(0.0, 0.0, 23.6), 0.92, 0.92);
    for x in [-1.0f32, 1.0] { b.join(e, ring, v(x * 1.6, 0.0, 20.9)); }
    let n = b.bell("Engine bell", v(0.0, 0.0, 23.62), v(0.0, 0.0, 26.0), 0.5, 1.4);
    b.join(n, e, v(0.0, 1.4, 23.8));

    // ---- fuel: saddle tanks, one line down each jaw to its tip thruster, and a cross line with the purge port ----
    let fuel = c(0x9c3b26);
    let mut hull_lines = vec![];
    for (side, x) in [(0usize, -1.0f32), (1, 1.0)] {
        let skn = |s: usize| sk[s][if x > 0.0 { 1 } else { 5 }].unwrap();
        let t = b.rod("Fuel tank", Style::Tank, Bay::Workshop, Mat::Paint, red, v(x * 3.27, 0.0, 11.4), v(x * 3.27, 0.0, 16.6), 0.6, 0.6);
        b.role(t, Role::Tank);
        b.label(t, "FUEL");
        b.join(t, skn(3), v(x * 2.9, 1.0, 12.6));
        b.join(t, skn(4), v(x * 2.9, 1.0, 15.6));
        let val = b.bx("Fuel valve", Style::Valve, Bay::Workshop, Mat::Paint, c(0xa03020), v(x * 3.27, 0.0, 11.12), v(0.2, 0.2, 0.24));
        b.role(val, Role::FuelValve);
        b.join_as(val, t, v(x * 3.6, 0.5, 11.35), Kind::Collar, Line::Fuel);
        let l1 = b.run("Fuel line", Role::FuelLine, &[v(x * 3.27, 0.0, 10.8), v(x * 2.84, 0.0, 10.3), v(x * 2.84, 0.0, 0.85)], 0.08, fuel);
        b.join_as(l1, val, v(x * 3.7, 0.4, 10.8), Kind::Collar, Line::Fuel);
        b.join(l1, skn(2), v(x * 3.0, 0.6, 8.6));
        let l2 = b.run("Fuel line", Role::FuelLine, &[v(x * 2.84, 0.0, 0.68), v(x * 8.65, 0.0, 0.62), v(x * 8.65, 0.0, -1.2), v(x * 7.95, -0.7, -2.0)], 0.08, fuel);
        b.join_as(l2, l1, v(x * 3.3, 0.4, 0.75), Kind::Collar, Line::Fuel);
        let l3 = b.run("Fuel line", Role::FuelLine, &[v(x * 7.95, -0.7, -2.15), v(x * 7.95, -0.7, -15.9), v(x * 7.95, -1.3, -16.2)], 0.08, fuel);
        b.join_as(l3, l2, v(x * 8.6, -0.4, -2.1), Kind::Collar, Line::Fuel);
        for (k, z) in [(0usize, -4.6f32), (1, -8.4), (2, -13.2)] { b.join(l3, chords[side][0][k], v(x * 8.6, -1.0, z)); }
        let pod = b.bx("Tip thruster", Style::Pod, Bay::Workshop, Mat::Dark, ink, v(x * 7.72, -1.87, -16.3), v(0.4, 0.42, 0.6));
        b.join(pod, chords[side][0][2], v(x * 7.0, -1.5, -16.3));
        b.join_as(pod, l3, v(x * 8.6, -1.5, -16.1), Kind::Collar, Line::Fuel);
        let sp = b.bx("Stern thruster", Style::Pod, Bay::Workshop, Mat::Dark, ink, v(x * 2.96, 1.0, 9.8), v(0.32, 0.22, 0.42));
        b.join(sp, skn(2), v(x * 2.8, 1.6, 9.8));
        hull_lines.push(l1);
    }
    let cross = b.run("Fuel line", Role::FuelLine, &[v(-2.84, -0.16, 1.5), v(-2.84, -1.74, 1.1), v(-2.84, -1.74, 0.55), v(2.84, -1.74, 0.55), v(2.84, -1.74, 1.1), v(2.84, -0.16, 1.5)], 0.08, fuel);
    for (l, x) in [(hull_lines[0], -3.2f32), (hull_lines[1], 3.2)] { b.join_as(cross, l, v(x, -0.1, 1.5), Kind::Collar, Line::Fuel); }
    let purge = b.bx("Purge valve", Style::Valve, Bay::Workshop, Mat::Paint, ochre, v(2.84, 0.34, 1.7), v(0.2, 0.24, 0.26));
    b.role(purge, Role::Purge);
    b.join_as(purge, hull_lines[1], v(3.3, 0.2, 1.7), Kind::Collar, Line::Fuel);

    // ---- topside: periscope, aerial, radiators, film lock ----
    let peri = b.part("Periscope", Style::Periscope, Bay::Workshop, Mat::Paint, cream, vec![Prim::new(Form::Cone(0.2, 0.15), v(0.2, 0.2, 1.6)), Prim::new(Form::Box, v(0.24, 0.42, 0.26)).at(v(0.0, 0.0, 1.86), QI)], v(0.7, 4.12, 4.5), Q::frame(Y, Z));
    b.join(peri, sk[1][7].unwrap(), v(1.4, 2.7, 4.5));
    b.join(peri, sk[1][7].unwrap(), v(0.0, 2.7, 4.5));
    let am = b.rod("Aerial mast", Style::Mast, Bay::Workshop, Mat::Steel, steel, v(-0.7, 2.52, 12.6), v(-0.7, 4.9, 12.6), 0.12, 0.08);
    b.join(am, sk[3][7].unwrap(), v(0.0, 2.7, 12.6));
    let ae = b.bx("Yard aerial", Style::Gauge, Bay::Workshop, Mat::Steel, cream, v(-0.7, 5.12, 12.6), v(0.5, 0.2, 0.2));
    b.join(ae, am, v(-0.7, 4.9, 13.4));
    for (y, f) in [(1.0f32, 7usize), (-1.0, 3)] {
        let r = b.part("Radiator", Style::Radiator, Bay::Press, Mat::Dark, ink, vec![Prim::new(Form::Plate([-1.3, 1.3, -1.3, 0.6]), v(1.3, 0.06, 0.9))], v(0.0, y * 3.43, 15.7), Q::axes(Z, X * y, Y * y));
        b.join(r, sk[4][f].unwrap(), v(0.8, y * 2.7, 15.0));
        b.join(r, sk[4][f].unwrap(), v(-0.8, y * 2.7, 16.4));
    }
    let lock = b.bx("Film lock", Style::Locker, Bay::Workshop, Mat::Paint, ochre, v(2.99, 0.75, 7.5), v(0.36, 0.42, 0.62));
    b.label(lock, "FILM");
    b.join(lock, sk[2][1].unwrap(), v(2.8, 1.6, 7.5));

    // ---- vents ----
    for (z, s, room) in [(5.2f32, 1usize, wind), (9.0, 2, read), (13.7, 3, bunk)] {
        let i = b.rod("Air valve", Style::Valve, Bay::Workshop, Mat::Paint, c(0x2f6fb0), v(-2.62, -0.8, z), v(-2.98, -0.8, z), 0.2, 0.2);
        b.role(i, Role::AirValve);
        b.parts[i].rooms = [room, NOROOM];
        b.join(i, sk[s][5].unwrap(), v(-2.8, -0.2, z));
    }

    // ---- power ----
    let y0 = -1.7f32;
    let bank = |b: &mut Builder, z: f32| { let i = b.bx("Battery bank", Style::Battery, Bay::Workshop, Mat::Dark, green, v(-1.15, y0 + 0.55, z), v(0.42, 0.55, 0.45)); b.role(i, Role::Source); i };
    let (b0, b1) = (bank(&mut b, 14.95), bank(&mut b, 16.35));
    let brk = b.bx("Breaker", Style::Breaker, Bay::Workshop, Mat::Paint, ochre, v(-1.15, y0 + 0.62, 15.65), v(0.38, 0.62, 0.2));
    b.role(brk, Role::Breaker);
    for (i, z) in [(b0, 14.95f32), (b1, 16.35)] {
        b.join(i, deck[3], v(-0.2, y0 + 0.3, z));
        b.join_as(i, brk, v(-0.9, 0.0, 15.65), Kind::Plug, Line::Power);
    }
    b.join(brk, deck[3], v(-0.2, y0 + 0.3, 15.65));
    let wt = c(0x1c1d20);
    let (wx, wy) = (-1.55f32, 1.62f32);
    let w_a = b.run("Power run", Role::Wire, &[v(-1.15, y0 + 1.33, 15.65), v(wx, wy, 15.65), v(wx, wy, 12.8)], 0.08, wt);
    b.join_as(w_a, brk, v(-0.6, -0.1, 15.65), Kind::Plug, Line::Power);
    let w_b = b.run("Power run", Role::Wire, &[v(wx, wy, 12.65), v(wx, wy, 5.6)], 0.08, wt);
    b.join_as(w_b, w_a, v(-1.0, 1.4, 12.7), Kind::Plug, Line::Power);
    let w_c = b.run("Power run", Role::Wire, &[v(wx, wy, 5.45), v(wx, wy, 4.0), v(-1.3, -0.4, 4.0)], 0.08, wt);
    b.join_as(w_c, w_b, v(-1.0, 1.4, 5.5), Kind::Plug, Line::Power);
    for (w, f, z) in [(w_a, w4, 14.5f32), (w_b, w3, 10.6), (w_b, w2, 6.6)] { b.join(w, f, v(-1.0, 1.2, z)); }

    // ---- winding room ----
    let win = b.rod("Winding gear", Style::Winch, Bay::Workshop, Mat::Paint, red, v(-1.75, -1.02, 4.0), v(-0.75, -1.02, 4.0), 0.58, 0.58);
    b.role(win, Role::Winder);
    b.parts[win].value *= 2.5;
    b.join(win, deck[0], v(-1.25, y0 + 0.3, 4.9));
    b.join(win, deck[0], v(-1.25, y0 + 0.3, 3.2));
    b.join_as(w_c, win, v(-0.8, -0.2, 4.4), Kind::Plug, Line::Power);
    let cable = b.run("Cable duct", Role::Plain, &[v(-1.0, -0.6, 3.6), v(-0.9, -0.5, 3.0), v(-0.9, -0.55, 2.14)], 0.1, steel);
    b.join(cable, win, v(-0.4, -0.3, 3.7));
    b.join(cable, bow, v(-0.4, 0.3, 2.3));
    let desk = b.bx("Winding desk", Style::Console, Bay::Workshop, Mat::Dark, green, v(1.05, y0 + 0.48, 3.95), v(0.55, 0.48, 0.42));
    b.join(desk, deck[0], v(0.2, y0 + 0.3, 3.95));
    for (name, x, r, col) in [("Wind-in handle", 0.76f32, Role::WindIn, green), ("Wind-out handle", 1.34, Role::WindOut, red)] {
        let h = b.rod(name, Style::Handle, Bay::Workshop, Mat::Paint, col, v(x, y0 + 0.97, 3.74), v(x, y0 + 1.42, 3.74), 0.17, 0.12);
        b.role(h, r);
        b.seam(h, desk, v(x, y0 + 0.97, 3.57), X, -Z, Y, v(0.13, 0.09, 0.1), Kind::Collar, Line::None, false);
    }
    let eye = b.rod("Periscope eyepiece", Style::Periscope, Bay::Workshop, Mat::Steel, steel, v(0.7, 2.33, 4.5), v(0.7, 0.95, 4.5), 0.16, 0.2);
    b.join(eye, sk[1][7].unwrap(), v(0.2, 2.2, 4.5));
    b.role(eye, Role::Scope);
    let rack = b.bx("Meter rack", Style::Locker, Bay::Workshop, Mat::Steel, steel, v(1.3, y0 + 0.8, 5.62), v(0.42, 0.8, 0.3));
    b.join(rack, deck[0], v(1.2, y0 + 0.3, 4.9));
    let seat = b.bx("Seat", Style::Seat, Bay::Workshop, Mat::Dark, ochre, v(1.1, y0 + 0.42, 4.74), v(0.3, 0.42, 0.3));
    b.join(seat, deck[0], v(0.3, y0 + 0.3, 4.74));

    // ---- reading room ----
    for z in [7.35f32, 9.7] {
        let t = b.bx("Light table", Style::LightTable, Bay::Workshop, Mat::Paint, cream, v(-1.25, y0 + 0.45, z), v(0.45, 0.45, 0.85));
        b.join(t, deck[1], v(-0.3, y0 + 0.3, z));
    }
    for z in [7.6f32, 9.6] {
        let r = b.bx("Drying rack", Style::FilmRack, Bay::Workshop, Mat::Steel, steel, v(-0.95, 1.62, z), v(0.62, 0.55, 0.75));
        b.join(r, sk[2][7].unwrap(), v(-0.1, 2.1, z));
    }
    let shelf = b.bx("Film shelf", Style::Locker, Bay::Workshop, Mat::Paint, slate, v(1.42, y0 + 0.9, 8.75), v(0.34, 0.9, 1.5));
    b.join(shelf, deck[1], v(0.6, y0 + 0.3, 8.0));
    b.join(shelf, deck[1], v(0.6, y0 + 0.3, 9.6));
    for k in 0..4 {
        let z = 7.68 + 0.71 * k as f32;
        let i = b.bx("Film box", Style::Crate, Bay::Vault, Mat::Paint, if k % 2 == 0 { ochre } else { red }, v(1.42, y0 + 2.12, z), v(0.3, 0.3, 0.31));
        b.role(i, Role::Film);
        b.label(i, "FILM");
        b.parts[i].value *= 6.0;
        b.join(i, shelf, v(0.7, y0 + 1.9, z));
    }

    // ---- bunk room ----
    for z in [11.95f32, 13.35] {
        let k = b.bx("Crew bunk", Style::Bunk, Bay::Workshop, Mat::Dark, slate, v(1.2, y0 + 0.36, z), v(0.42, 0.36, 0.62));
        b.join(k, deck[2], v(0.3, y0 + 0.3, z));
    }
    let lk = b.bx("Locker", Style::Locker, Bay::Vault, Mat::Paint, ochre, v(-1.3, y0 + 0.8, 11.65), v(0.36, 0.8, 0.4));
    b.join(lk, deck[2], v(-0.5, y0 + 0.3, 11.65));
    let gal = b.bx("Galley shelf", Style::Table, Bay::Vault, Mat::Wood, c(0x7a5533), v(-1.3, y0 + 0.42, 12.75), v(0.36, 0.42, 0.55));
    b.join(gal, deck[2], v(-0.5, y0 + 0.3, 12.75));
    let water = b.rod("Water tank", Style::Tank, Bay::Workshop, Mat::Steel, steel, v(1.0, 1.93, 11.6), v(1.0, 1.93, 13.7), 0.36, 0.36);
    b.join(water, sk[3][7].unwrap(), v(0.4, 2.1, 12.6));
    // ---- engine room ----
    let pump = b.rod("Fuel pump", Style::Pump, Bay::Workshop, Mat::Paint, red, v(1.15, y0, 15.1), v(1.15, y0 + 0.95, 15.1), 0.45, 0.45);
    b.join(pump, deck[3], v(0.3, y0 + 0.3, 15.1));
    let scr = b.bx("Air scrubber", Style::Pump, Bay::Workshop, Mat::Paint, slate, v(0.75, 1.85, 15.1), v(0.42, 0.38, 0.45));
    b.join(scr, sk[4][7].unwrap(), v(0.1, 2.1, 15.1));
    // the store: a worn-out source waits here for the trip back to its maker, in an open pot inside a lead box
    let (sx, sz) = (1.15f32, 16.35f32);
    let wall = |b: &mut Builder, x: f32, z: f32, h: V3| { let i = block(b, "Store block", v(x, y0 + 0.5, z), h, QI); b.parts[i].bay = Bay::Workshop; i };
    let side = wall(&mut b, sx - 0.45, sz, v(0.07, 0.5, 0.52));
    let ends = [-0.45f32, 0.45].map(|d| wall(&mut b, sx + 0.07, sz + d, v(0.445, 0.5, 0.07)));
    b.join(side, deck[3], v(0.3, y0 + 0.2, sz));
    b.join(ends[0], deck[3], v(1.3, y0 + 0.2, sz - 0.9));
    b.join(ends[1], deck[3], v(1.3, y0 + 0.2, sz + 0.9));
    for (d, z) in [(0usize, -0.52f32), (1, 0.52)] { b.join(ends[d], side, v(0.3, y0 + 0.7, sz + z * 1.6)); }
    let mut cup: Vec<Prim> = (0..8).map(|k| { let a = k as f32 * std::f32::consts::FRAC_PI_4; let d = v(a.sin(), a.cos(), 0.0); Prim::new(Form::Box, v(0.14, 0.045, 0.36)).at(d * 0.285, Q::axes(v(d.y, -d.x, 0.0), d, Z)) }).collect();
    cup.push(Prim::new(Form::Cone(0.25, 0.25), v(0.25, 0.25, 0.05)).at(v(0.0, 0.0, -0.31), QI));
    let pot = b.part("Spent source", Style::Flask, Bay::Vault, Mat::Paint, red, cup, v(sx, y0 + 0.5, sz), Q::frame(Y, Z));
    b.role(pot, Role::Spent);
    b.label(pot, "SPENT");
    b.parts[pot].mass *= 9.0;
    b.parts[pot].value *= 14.0;
    b.join(pot, side, v(0.9, y0 + 1.6, sz));
    b.join(pot, ends[1], v(1.2, y0 + 1.6, sz + 0.4));
    let lid = block(&mut b, "Store lid", v(sx + 0.03, y0 + 1.08, sz), v(0.53, 0.07, 0.52), QI);
    b.parts[lid].bay = Bay::Workshop;
    b.label(lid, "STAND CLEAR");
    b.join(lid, side, v(0.3, y0 + 1.1, sz));
    b.join(lid, ends[0], v(1.2, y0 + 1.3, sz - 0.9));

    // ---- lights ----
    let l = |b: &Builder, r: u8| (b.rooms[r as usize].lo, b.rooms[r as usize].hi);
    let (warm, safe, cold) = (v(1.0, 0.8, 0.5) * 4.2, v(1.0, 0.07, 0.03) * 6.0, v(0.65, 0.85, 1.0) * 3.6);
    let (lo, hi) = l(&b, wind);
    b.lamp(w2, v(0.0, 1.9, 6.0), v(0.0, -0.8, -0.6), warm, lo, hi);
    let (lo, hi) = l(&b, read);
    b.lamp(w2, v(0.3, 1.95, 6.45), v(0.0, -0.8, 0.6), safe, lo, hi);
    b.lamp(w3, v(0.3, 1.95, 10.75), v(0.0, -0.8, -0.6), safe, lo, hi);
    let (lo, hi) = l(&b, bunk);
    b.lamp(w3, v(0.0, 1.95, 11.25), v(0.0, -0.8, 0.6), warm, lo, hi);
    let (lo, hi) = l(&b, eng);
    b.lamp(f5, v(0.0, 2.05, 17.1), v(0.0, -1.0, -0.4), cold, lo, hi);
    b.finish(5, v(-18.0, 8.0, 13.0))
}
