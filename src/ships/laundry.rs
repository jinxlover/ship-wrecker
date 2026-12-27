//! Iron Laundry, the pickling ship: two tapering arms with spray arches over the throat, a hull lying crosswise behind them, and two long drums.
use super::*;
use crate::acid::SPOUT;

/// Half height of the arms: deep at the root, shallow at the tip.
fn deep(z: f32) -> f32 { if z > -1.0 { 1.9 } else { 1.9 + (z + 1.0) * 0.0792 } }
/// The builder makes hulls along z on the centre line. This turns and moves everything made since `from`.
fn place(b: &mut Builder, from: (usize, usize), q: Q, off: V3) {
    for p in &mut b.parts[from.0..] { p.pos = q.rot(p.pos) + off; p.rot = q.mul(p.rot); p.slide = q.rot(p.slide); }
    for j in &mut b.joints[from.1..] { j.pos = q.rot(j.pos) + off; j.rot = q.mul(j.rot); }
}
/// A length of acid pipe. `run` is 0 for the top one and 1 for the bottom one; the order is the way the acid flows.
fn acid(b: &mut Builder, run: usize, order: &mut [f32; 2], pts: &[V3], tint: V3) -> usize {
    let i = b.run("Acid pipe", Role::Acid, pts, 0.12, tint);
    b.parts[i].param = [run as f32, order[run], 0.0, 0.0];
    b.parts[i].content = 1.0;
    order[run] += 1.0;
    i
}
/// Join two ends of pipe. The splash guard's slot faces `slot`.
fn flange(b: &mut Builder, x: usize, y: usize, at: V3, along: V3, slot: V3) {
    b.seam(x, y, at, along.cross(slot), slot, along, v(0.24, 0.2, 0.14), Kind::Collar, Line::Acid, false);
}
/// A plain clamp square on a pipe's axis.
fn clamp(b: &mut Builder, x: usize, y: usize, at: V3, along: V3, slot: V3) {
    b.seam(x, y, at, along.cross(slot), slot, along, v(0.24, 0.2, 0.14), Kind::Collar, Line::None, false);
}
/// A blind stub on a pipe at `p`. Its slot faces the point `at`; `hang` is the way the stub hangs off the pipe.
fn dead_leg(b: &mut Builder, pipe: usize, p: V3, at: V3, hang: V3, tint: V3, secs: f32) -> usize {
    let (mut j, mut ax) = (p + hang * 0.19, hang);
    for _ in 0..4 { ax = hang.off((at - j).norm()).norm(); j = p + ax * 0.19; }
    let slot = (at - j).norm();
    let i = b.rod("Dead leg", Style::Trap, Bay::Workshop, Mat::Steel, tint, j + ax * 0.07, j + ax * 0.66, 0.15, 0.15);
    b.parts[i].role = Role::Trap;
    b.parts[i].content = 1.0;
    b.parts[i].param[2] = secs;
    // the splash guard on these ends in a spout, so the way it faces can be read from across the throat
    let (o, r) = (b.parts[i].pos, b.parts[i].rot);
    let half = (SPOUT - 0.12) * 0.5;
    b.parts[i].prims.push(Prim::new(Form::Cone(0.085, 0.13), v(0.13, 0.13, half)).at(r.inv(j + slot * (0.12 + half) + ax * 0.075 - o), r.conj().mul(Q::frame(slot, ax))));
    flange(b, i, pipe, j, ax, slot);
    i
}

pub fn build(mut b: Builder) -> Ship {
    let (hull, pale, dark, grey, steel, sour, slop, blue, soda) = (c(0x5d6f66), c(0xb9b7a2), c(0x2a2f31), c(0x666b6d), c(0x9a9fa2), c(0xb59a2a), c(0x6d6a34), c(0x2f6fb0), c(0xd9d6c8));
    let pump_room = b.room("pump room", v(-6.9, -2.25, 3.95), v(-2.48, 2.25, 8.05), 1.0);
    let cab = b.room("cab", v(-2.32, -2.25, 3.95), v(2.32, 2.25, 8.05), 1.0);
    let store = b.room("store", v(2.48, -2.25, 3.95), v(6.9, 2.25, 8.05), 0.0);
    let gal = [-1.0f32, 1.0].map(|x| b.room(if x < 0.0 { "port gallery" } else { "starboard gallery" }, v(x * 4.7 - 1.36, -1.76, -12.9), v(x * 4.7 + 1.36, 1.76, 3.1), 0.0));

    // ---- yoke: a hull lying across the ship ----
    let o = chamfered(0.75, 0.8);
    let xs = [-7.0f32, -4.7, -2.4, 2.4, 4.7, 7.0];
    let st = xs.map(|x| Station(x, 2.2, 2.4, 0.0));
    let from = (b.parts.len(), b.joints.len());
    let dr = (0.0f32, 0.62f32, -1.7f32, 0.45f32);
    let end = b.bulkhead("End plate", st[0], &o, 0.0, 0.16, hull, None);
    let m1 = b.ring(st[1], &o, 0.15, dark);
    let w2 = b.bulkhead("Bulkhead", st[2], &o, 0.15, 0.14, pale, Some(dr));
    let w3 = b.bulkhead("Bulkhead", st[3], &o, 0.15, 0.14, pale, Some(dr));
    let m4 = b.ring(st[4], &o, 0.15, dark);
    let out = b.bulkhead("End plate", st[5], &o, 0.0, 0.16, hull, Some(dr));
    // the yard grips the frames as well as the keel, or cutting the keel first would set the whole ship adrift
    for m in [m1, m4] { b.parts[m].name = "Main frame"; b.parts[m].anchor = true; }
    b.parts[end].rooms = [pump_room, NOROOM];
    b.parts[w2].rooms = [pump_room, cab];
    b.parts[w3].rooms = [cab, store];
    b.parts[out].rooms = [store, NOROOM];
    let yk = b.loft(&st, &o, &[end, m1, w2, w3, m4, out], &[pump_room, pump_room, cab, store, store], |s, i| {
        let p = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });
        match (s, i) {
            (2, 1) => glazed("Splash window"),
            (2, 5) => p("Back plate", hull, "IRON LAUNDRY"),
            (_, 1) => skin("Front plate", pale),
            (_, 5) => skin("Back plate", hull),
            (_, 3) => skin("Belly plate", dark),
            (_, 2) | (_, 4) => skin("Bilge plate", dark),
            (_, 7) => skin("Roof plate", hull),
            _ => skin("Shoulder plate", hull),
        }
    });
    b.door("Pump room door", w2, dr, 1.0, 1.0, [pump_room, cab], sour);
    b.door("Cab door", w3, dr, 1.0, 1.0, [cab, store], sour);
    b.door("Store door", out, dr, 1.0, 1.0, [store, NOROOM], sour);
    // local z runs along the ship's x, and local x points to the bow
    place(&mut b, from, Q::axes(-Z, Y, X), v(0.0, 0.0, 6.0));
    let yoke = |s: usize, f: usize| yk[s][f].unwrap();

    // ---- keel, sills and posts ----
    let keel = b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Paint, dark, v(0.0, -6.64, 5.0), v(0.32, 0.18, 6.0));
    b.parts[keel].anchor = true;
    for z in [5.0f32, 7.0] {
        let sill = b.bx("Cross sill", Style::Beam, Bay::Press, Mat::Paint, dark, v(0.0, -6.3, z), v(6.6, 0.14, 0.18));
        for x in [-1.0f32, 1.0] {
            b.join(sill, keel, v(x * 0.7, -6.4, z));
            let post = b.bx("Keel post", Style::Beam, Bay::Press, Mat::Paint, dark, v(x * 6.32, -4.29, z), v(0.15, 1.86, 0.15));
            b.join(post, sill, v(x * 6.8, -5.9, z));
            b.join(post, yoke(if x < 0.0 { 0 } else { 4 }, 3), v(x * 6.9, -2.7, z));
        }
    }

    // ---- arms ----
    let ao = chamfered(0.55, 0.5);
    let ast = [-13.0f32, -9.9, -4.9, -1.0, 3.2].map(|z| Station(z, 1.5, deep(z), 0.0));
    let (mut arm, mut frames) = (vec![], vec![]);
    for (n, x) in [-1.0f32, 1.0].into_iter().enumerate() {
        let from = (b.parts.len(), b.joints.len());
        let tip = b.bulkhead("Arm tip", ast[0], &ao, 0.0, 0.16, sour, Some((0.0, 0.62, -0.56, 0.56)));
        let f: Vec<usize> = std::iter::once(tip).chain((1..5).map(|k| b.ring(ast[k], &ao, 0.15, dark))).collect();
        let inner = |i: usize| if x < 0.0 { i < 3 } else { (4..7).contains(&i) };
        let sk = b.loft(&ast, &ao, &f, &[gal[n]; 4], |s, i| {
            let p = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });
            match (s, i) {
                // each arm has a gap where the spray pipe dips in to its pump
                (2, 2) if x < 0.0 => None,
                (2, 6) if x > 0.0 => None,
                (1, 1) | (1, 5) if !inner(i) => p("Arm side", hull, "PICKLING"),
                (3, 1) | (3, 5) if !inner(i) => p("Arm side", hull, "IL-06"),
                (_, 1) | (_, 5) => if inner(i) { skin("Throat wall", pale) } else { skin("Arm side", hull) },
                (_, 3) => skin("Arm belly", dark),
                (_, 7) => skin("Arm roof", hull),
                (_, 2) | (_, 4) => if inner(i) { skin("Throat wall", pale) } else { skin("Arm belly", dark) },
                _ => if inner(i) { skin("Throat wall", pale) } else { skin("Arm shoulder", hull) },
            }
        });
        place(&mut b, from, QI, v(x * 4.7, 0.0, 0.0));
        arm.push(sk);
        frames.push(f);
    }
    let seg = |z: f32| if z < -9.9 { 0 } else if z < -4.9 { 1 } else if z < -1.0 { 2 } else { 3 };
    let side = |x: f32| (x > 0.0) as usize;
    let top = |x: f32, z: f32| arm[side(x)][seg(z)][7].unwrap();
    let low = |x: f32, z: f32| arm[side(x)][seg(z)][3].unwrap();
    let outer = |x: f32, z: f32| arm[side(x)][seg(z)][if x < 0.0 { 5 } else { 1 }].unwrap();
    let wall = |x: f32, z: f32| arm[side(x)][seg(z)][if x < 0.0 { 1 } else { 5 }].unwrap();
    for x in [-1.0f32, 1.0] {
        let (s, ys) = (side(x), if x < 0.0 { 1usize } else { 3 });
        let root = b.bx("Arm root", Style::Pylon, Bay::Workshop, Mat::Steel, dark, v(x * 4.7, 0.0, 3.58), v(1.42, 1.82, 0.2));
        for y in [-1.0f32, 1.0] {
            b.join(root, frames[s][4], v(x * 6.6, y * 0.7, 3.35));
            b.join(root, yoke(if x < 0.0 { 0 } else { 4 }, 1), v(x * 6.6, y * 1.2, 3.8));
            b.join(root, yoke(ys, 1), v(x * 2.9, y * 1.45, 3.8));
            for d in [-0.52f32, 0.52] {
                let g = b.beam("Root gusset", Style::Beam, Bay::Press, Mat::Steel, grey, v(x * (4.7 + d), y * 2.03, 1.3), v(x * (4.7 + d), y * 2.33, 4.1), 0.12, 0.1);
                b.join(g, if y > 0.0 { top(x, 1.0) } else { low(x, 1.0) }, v(x * (4.7 + d * 2.2), y * 2.3, 1.7));
                let ysg = if d > 0.0 { if x < 0.0 { 0 } else { 4 } } else { ys };
                b.join(g, yoke(ysg, if y > 0.0 { 0 } else { 2 }), v(x * (4.7 + d * 2.2), y * 2.7, 4.0));
            }
        }
    }

    // ---- throat: arches, ties, plates and jaws ----
    let zc = [0.4f32, -2.6, -5.6, -8.6, -11.6];
    let mut arch = [[0usize; 5]; 2];
    for (t, y) in [1.0f32, -1.0].into_iter().enumerate() {
        for (k, &z) in zc.iter().enumerate() {
            let foot = deep(z) + 0.02;
            let bar = |a: V3, c: V3, w: f32| Prim::new(Form::Box, v(w, 0.15, (c - a).len() * 0.5)).at((a + c) * 0.5, Q::frame(c - a, Z));
            let mut prims = vec![bar(v(-2.7, 0.0, 0.0), v(2.7, 0.0, 0.0), 0.15)];
            for x in [-1.0f32, 1.0] {
                prims.push(bar(v(x * 2.66, 0.0, 0.0), v(x * 4.2, y * -0.62, 0.0), 0.15));
                let (h0, h1) = (3.3 - 0.55, foot);
                prims.push(Prim::new(Form::Box, v(0.15, (h0 - h1) * 0.5, 0.15)).at(v(x * 4.2, y * ((h0 + h1) * 0.5 - 3.3), 0.0), QI));
                prims.push(Prim::new(Form::Box, v(0.09, 0.14, 0.06)).at(v(x * 1.9, y * -0.28, 0.0), QI));
            }
            // a drop bracket for the pipe that brings the acid back
            if k == 2 { prims.push(Prim::new(Form::Box, v(0.06, 0.44, 0.06)).at(v(2.45, y * -0.42, 0.21), QI)); }
            let a = b.part("Spray arch", Style::Arch, Bay::Press, Mat::Paint, if k % 2 == 0 { sour } else { grey }, prims, v(0.0, y * 3.3, z), QI);
            for x in [-1.0f32, 1.0] { b.join(a, if y > 0.0 { top(x, z) } else { low(x, z) }, v(x * 4.6, y * (foot + 0.5), z + 0.5)); }
            arch[t][k] = a;
        }
        for z in [-4.1f32, -12.5] {
            let yy = y * (deep(z) + 0.11);
            let tie = b.beam("Throat tie", Style::Beam, Bay::Press, Mat::Steel, steel, v(-4.25, yy, z), v(4.25, yy, z), 0.1, 0.09);
            for x in [-1.0f32, 1.0] { b.join(tie, if y > 0.0 { top(x, z) } else { low(x, z) }, v(x * 4.0, yy + y * 0.5, z + 0.5)); }
        }
    }
    for (z, jaws, tint) in [(-10.4f32, [-11.6f32, -8.9], c(0x6b3a22)), (-6.4, [-7.6, -5.7], c(0x71503e)), (-2.4, [-3.6, -1.7], c(0x9b9d9c))] {
        let plate = b.bx("Work plate", Style::Sheet, Bay::Press, Mat::Rust, tint, v(0.0, 0.0, z), v(2.6, 0.08, 1.95));
        for x in [-1.0f32, 1.0] { for jz in jaws {
            let jaw = b.part("Plate jaw", Style::Jaw, Bay::Workshop, Mat::Steel, sour, vec![Prim::new(Form::Box, v(0.17, 0.22, 0.2)), Prim::new(Form::Box, v(0.24, 0.05, 0.16)).at(v(-x * 0.3, 0.15, 0.0), QI), Prim::new(Form::Box, v(0.24, 0.05, 0.16)).at(v(-x * 0.3, -0.15, 0.0), QI)], v(x * 3.02, 0.0, jz), QI);
            b.join(jaw, wall(x, jz), v(x * 3.05, 0.6, jz));
            b.join(jaw, plate, v(x * 2.4, 0.6, jz));
        } }
    }
    // finish gauges sit on the arches, looking at the plate
    for (t, k, x, dz) in [(0usize, 2usize, -1.2f32, 1.0f32), (1, 3, 1.2, 1.0), (0, 4, 1.2, 1.0)] {
        let y = [1.0f32, -1.0][t];
        let g = b.bx("Plate gauge", Style::Meter, Bay::Vault, Mat::Paint, pale, v(x, y * 3.3, zc[k] + dz * 0.4), v(0.26, 0.24, 0.22));
        b.parts[g].value *= 7.0;
        b.join(g, arch[t][k], v(x, y * 3.9, zc[k] + dz * 0.2));
    }

    // ---- drums ----
    let drum = |b: &mut Builder, name: &'static str, y: f32, tint: V3| {
        let hz = 5.35f32;
        let cap = |s: f32| Prim::new(Form::Cone(if s < 0.0 { 0.8 } else { 1.25 }, if s < 0.0 { 1.25 } else { 0.8 }), v(1.25, 1.25, 0.2)).at(v(0.0, 0.0, s * (hz + 0.2)), QI);
        let i = b.part(name, Style::Drum, Bay::Workshop, Mat::Steel, tint, vec![Prim::new(Form::Cone(1.25, 1.25), v(1.25, 1.25, hz)), cap(-1.0), cap(1.0)], v(0.0, y, 6.0), Q::axes(-Z, Y, X));
        b.parts[i].role = Role::Vat;
        b.parts[i].content = 1.0;
        i
    };
    let full = drum(&mut b, "Acid drum", 4.5, sour);
    b.label(full, "ACID");
    let used = drum(&mut b, "Slop drum", -4.5, slop);
    b.label(used, "USED ACID");
    for (d, y) in [(full, 1.0f32), (used, -1.0)] { for x in [-1.0f32, 1.0] {
        let horn = |s: f32| { let n = v(0.0, -y, s).norm(); Prim::new(Form::Box, v(0.28, 0.08, 0.38)).at(v(0.0, y * 1.68, 0.0) + n * 1.36, Q::axes(X, n, X.cross(n))) };
        let sd = b.part("Drum saddle", Style::Pylon, Bay::Press, Mat::Steel, dark, vec![Prim::new(Form::Box, v(0.28, 0.4, 0.85)), horn(-1.0), horn(1.0)], v(x * 4.7, y * 2.82, 6.0), QI);
        b.join(sd, yoke(if x < 0.0 { 1 } else { 3 }, if y > 0.0 { 7 } else { 3 }), v(x * 4.0, y * 2.6, 5.5));
        b.join(sd, yoke(if x < 0.0 { 0 } else { 4 }, if y > 0.0 { 7 } else { 3 }), v(x * 5.4, y * 2.6, 6.5));
        for z in [-1.0f32, 1.0] { b.join(sd, d, v(x * 5.4, y * 3.5, 6.0 + z * 1.1)); }
    } }

    // ---- blow levers, air main, spare flask ----
    let (ly, lz) = (2.74f32, 4.62f32);
    let lever = |b: &mut Builder, run: f32, x: f32, label| {
        // a body with a long handle standing up clear of the clamps, so it can be told from the pipes at a distance
        let (h0, h1) = (v(0.0, 0.1, -0.25), v(0.0, 0.95, -0.47));
        let i = b.part("Blow lever", Style::Lever, Bay::Workshop, Mat::Paint, sour, vec![Prim::new(Form::Box, v(0.28, 0.31, 0.23)), Prim::new(Form::Box, v(0.2, 0.035, (h1 - h0).len() * 0.5)).at((h0 + h1) * 0.5, Q::frame(h1 - h0, Z))], v(x, ly, lz), QI);
        b.role(i, Role::Lever);
        b.parts[i].on = true;
        b.parts[i].param = [run, -1.0, 0.0, 0.0];
        b.label(i, label);
        b.join(i, yoke(1, 7), v(x, 2.5, 5.1));
        let p = b.run("Drum outlet", Role::Plain, &[v(x, 3.56, 5.06), v(x, 3.28, 4.76), v(x, 3.15, 4.62)], 0.12, sour);
        clamp(b, p, full, v(x, 3.6, 5.1), v(0.0, 0.7, 0.7), v(0.0, -0.7, 0.7));
        clamp(b, p, i, v(x, 3.05, 4.62), Y, -Z);
        i
    };
    let l0 = lever(&mut b, 0.0, -2.9, "TOP");
    let l1 = lever(&mut b, 1.0, -3.47, "LOW");
    clamp(&mut b, l0, l1, v(-3.185, 2.66, 4.66), X, Y);
    let cock = b.bx("Air main cock", Style::Pump, Bay::Workshop, Mat::Paint, blue, v(-6.1, 2.66, 4.75), v(0.26, 0.24, 0.26));
    b.join(cock, yoke(0, 7), v(-6.1, 2.5, 5.3));
    let main = b.run("Air main", Role::Plain, &[v(-5.74, 2.6, 4.75), v(-3.85, 2.6, 4.75)], 0.1, blue);
    clamp(&mut b, main, cock, v(-5.83, 2.6, 4.75), X, Y);
    clamp(&mut b, main, l1, v(-3.76, 2.6, 4.75), X, Y);
    let flask = b.rod("Spare air flask", Style::Tank, Bay::Workshop, Mat::Paint, blue, v(-2.61, 2.74, 4.7), v(-0.7, 2.74, 4.7), 0.27, 0.27);
    b.role(flask, Role::Flask);
    b.parts[flask].content = 1.0;
    b.label(flask, "AIR");
    clamp(&mut b, flask, l0, v(-2.62, 2.74, 4.7), X, Y);
    b.join(flask, yoke(2, 7), v(-1.2, 2.6, 5.2));
    for (x, z, s, room) in [(-6.35f32, 6.4f32, 0usize, pump_room), (0.9, 4.75, 2, cab)] {
        let i = b.rod("Air valve", Style::Valve, Bay::Workshop, Mat::Paint, blue, v(x, 2.4, z), v(x, 2.76, z), 0.22, 0.22);
        b.role(i, Role::AirValve);
        b.parts[i].rooms = [room, NOROOM];
        b.join(i, yoke(s, 7), v(x + 0.7, 2.7, z));
    }

    // ---- gallery decks and pumps ----
    let mut deck = [[0usize; 2]; 2];
    for x in [-1.0f32, 1.0] {
        let s = side(x);
        for (k, (z0, z1, fa, fb)) in [(-4.72f32, -1.18f32, 2usize, 3usize), (-0.82, 3.02, 3, 4)].into_iter().enumerate() {
            // the port one is narrow where the bottom pipe comes up beside it
            let (mid, half) = if x < 0.0 && k == 0 { (4.92, 0.73) } else { (4.7, 0.95) };
            let d = b.bx("Deck plate", Style::Deck, Bay::Press, Mat::Steel, grey, v(x * mid, -1.19, (z0 + z1) * 0.5), v(half, 0.05, (z1 - z0) * 0.5));
            b.join(d, frames[s][fa], v(x * 4.7 + 0.6, -0.7, z0 + 0.5));
            b.join(d, frames[s][fb], v(x * 4.7 - 0.6, -0.7, z1 - 0.5));
            deck[s][k] = d;
        }
    }
    let on_deck = |b: &mut Builder, i: usize, x: f32, z: f32, dx: f32| b.join(i, deck[side(x)][(z > -1.0) as usize], v(x + dx, -0.8, z));
    let pump = |b: &mut Builder, x: f32| { let i = b.bx("Spray pump", Style::Pump, Bay::Workshop, Mat::Paint, sour, v(x * 4.85, -0.66, -3.0), v(0.42, 0.46, 0.85)); on_deck(b, i, x * 4.85, -3.0, -x * 1.0); i };
    let pumps = [pump(&mut b, -1.0), pump(&mut b, 1.0)];

    // ---- top run ----
    let mut n = [0.0f32; 2];
    let up = Y;
    let hang = |b: &mut Builder, p: usize, t: usize, k: usize| { let y = [1.0f32, -1.0][t]; for x in [-1.0f32, 1.0] { b.join(p, arch[t][k], v(x * 2.3, y * 2.95, zc[k] + 0.5)); } };
    let mut legs = vec![];
    {
        let y = 2.75f32;
        let q = |x: f32, z: f32| v(x, y, z);
        let mut a = |b: &mut Builder, p: &[V3]| acid(b, 0, &mut n, p, pale);
        let s0 = a(&mut b, &[v(-2.9, 2.75, 4.2), q(-2.9, 1.1)]);
        let c1 = a(&mut b, &[q(-2.9, 0.92), q(-2.9, 0.4), q(2.9, 0.4), q(2.9, -0.12)]);
        let i1 = a(&mut b, &[q(2.9, -0.3), q(2.9, -1.7), v(4.6, 0.05, -2.45)]);
        b.parts[pumps[1]].role = Role::Acid; b.parts[pumps[1]].content = 1.0; b.parts[pumps[1]].param = [0.0, 3.0, 0.0, 0.0];
        let o1 = a(&mut b, &[v(4.6, 0.05, -3.5), q(2.9, -4.05), q(2.9, -3.28)]);
        let c2 = a(&mut b, &[q(2.9, -3.1), q(2.9, -2.6), q(-2.9, -2.6), q(-2.9, -3.1)]);
        let k2 = a(&mut b, &[q(-2.9, -3.28), q(-2.9, -4.92)]);
        let c3 = a(&mut b, &[q(-2.9, -5.1), q(-2.9, -5.6), q(2.9, -5.6), q(2.9, -6.1)]);
        let k3 = a(&mut b, &[q(2.9, -6.28), q(2.9, -7.92)]);
        let c4 = a(&mut b, &[q(2.9, -8.1), q(2.9, -8.6), q(-2.9, -8.6), q(-2.9, -9.1)]);
        let k4 = a(&mut b, &[q(-2.9, -9.28), q(-2.9, -10.92)]);
        let c5 = a(&mut b, &[q(-2.9, -11.1), q(-2.9, -11.6), q(2.9, -11.6), q(2.9, -12.1)]);
        let r1 = a(&mut b, &[q(2.9, -12.28), q(2.9, -12.75), v(2.45, 2.3, -12.75), v(2.45, 2.3, -7.1)]);
        let r2 = a(&mut b, &[v(2.45, 2.3, -6.92), v(2.45, 2.3, -1.2)]);
        let r3 = a(&mut b, &[v(2.45, 2.3, -1.02), v(2.45, 2.3, 2.6), v(2.9, 2.0, 3.28), v(2.9, 0.1, 3.28)]);
        let r4 = a(&mut b, &[v(2.9, -0.08, 3.28), v(2.9, -2.8, 3.28), v(2.9, -3.53, 5.0)]);
        for (p, k) in [(c1, 0usize), (c2, 1), (c3, 2), (c4, 3), (c5, 4)] { hang(&mut b, p, 0, k); }
        flange(&mut b, s0, l0, v(-2.9, 2.75, 4.31), Z, up);
        flange(&mut b, c1, s0, q(-2.9, 1.01), Z, up);
        flange(&mut b, i1, c1, q(2.9, -0.21), Z, up);
        flange(&mut b, i1, pumps[1], v(4.63, -0.12, -2.46), Y, X);
        flange(&mut b, o1, pumps[1], v(4.63, -0.12, -3.5), Y, X);
        flange(&mut b, c2, o1, q(2.9, -3.19), Z, up);
        flange(&mut b, k2, c2, q(-2.9, -3.19), Z, up);
        flange(&mut b, c3, k2, q(-2.9, -5.01), Z, up);
        flange(&mut b, k3, c3, q(2.9, -6.19), Z, up);
        flange(&mut b, c4, k3, q(2.9, -8.01), Z, up);
        flange(&mut b, k4, c4, q(-2.9, -9.19), Z, up);
        flange(&mut b, c5, k4, q(-2.9, -11.01), Z, up);
        flange(&mut b, r1, c5, q(2.9, -12.19), Z, up);
        flange(&mut b, r2, r1, v(2.45, 2.3, -7.01), Z, -X);
        flange(&mut b, r3, r2, v(2.45, 2.3, -1.11), Z, -X);
        flange(&mut b, r4, r3, v(2.9, 0.01, 3.28), Y, -Z);
        flange(&mut b, r4, used, v(2.9, -3.58, 5.08), v(0.0, -0.4, 0.92), -Y);
        b.join(r2, arch[0][2], v(2.45, 2.5, -4.9));
        let d = -Y;
        legs.push(dead_leg(&mut b, c1, q(1.0, 0.4), v(1.0, 0.7, 3.7), d, pale, 400.0));
        legs.push(dead_leg(&mut b, c1, q(-1.2, 0.4), v(-1.2, 4.3, 4.8), d, pale, 660.0));
        legs.push(dead_leg(&mut b, c2, q(-1.2, -2.6), v(-1.2, 3.3, -5.0), d, pale, 240.0));
        legs.push(dead_leg(&mut b, c3, q(-1.6, -5.6), v(-4.0, deep(-4.1) + 0.12, -4.1), d, pale, 460.0));
        legs.push(dead_leg(&mut b, r3, v(2.45, 2.3, 1.4), v(-1.5, 2.74, 4.7), d, pale, 340.0));
        legs.push(dead_leg(&mut b, r4, v(2.9, -2.1, 3.28), v(4.4, -1.35, 3.6), -Z, pale, 740.0));
        legs.push(dead_leg(&mut b, i1, v(4.1, 0.85, -2.2), v(5.3, -0.05, -4.35), v(0.6, 0.8, 0.0), pale, 520.0));
    }
    // ---- bottom run ----
    {
        let y = -2.75f32;
        let q = |x: f32, z: f32| v(x, y, z);
        let mut a = |b: &mut Builder, p: &[V3]| acid(b, 1, &mut n, p, pale);
        let s0 = a(&mut b, &[v(-3.47, 2.75, 4.2), v(-3.47, 2.66, 3.6), v(-2.9, 2.0, 3.28), v(-2.9, 0.1, 3.28)]);
        let s1 = a(&mut b, &[v(-2.9, -0.08, 3.28), q(-2.9, 3.28), q(-2.9, 1.1)]);
        let c1 = a(&mut b, &[q(-2.9, 0.92), q(-2.9, 0.4), q(2.9, 0.4), q(2.9, -0.12)]);
        let k1 = a(&mut b, &[q(2.9, -0.3), q(2.9, -1.92)]);
        let c2 = a(&mut b, &[q(2.9, -2.1), q(2.9, -2.6), q(-2.9, -2.6), q(-2.9, -2.1)]);
        let i1 = a(&mut b, &[q(-2.9, -1.92), q(-2.9, -1.5), v(-3.95, -1.15, -1.7), v(-4.3, 0.1, -2.1), v(-4.63, 0.1, -2.46)]);
        b.parts[pumps[0]].role = Role::Acid; b.parts[pumps[0]].content = 1.0; b.parts[pumps[0]].param = [1.0, 6.0, 0.0, 0.0];
        let o1 = a(&mut b, &[v(-4.63, 0.1, -3.5), v(-4.3, 0.1, -4.12), v(-3.95, -1.1, -4.46), q(-2.9, -4.46), q(-2.9, -4.92)]);
        let c3 = a(&mut b, &[q(-2.9, -5.1), q(-2.9, -5.6), q(2.9, -5.6), q(2.9, -6.1)]);
        let k3 = a(&mut b, &[q(2.9, -6.28), q(2.9, -7.92)]);
        let c4 = a(&mut b, &[q(2.9, -8.1), q(2.9, -8.6), q(-2.9, -8.6), q(-2.9, -9.1)]);
        let k4 = a(&mut b, &[q(-2.9, -9.28), q(-2.9, -10.92)]);
        let c5 = a(&mut b, &[q(-2.9, -11.1), q(-2.9, -11.6), q(2.9, -11.6), q(2.9, -12.1)]);
        let r1 = a(&mut b, &[q(2.9, -12.28), q(2.9, -12.75), v(2.45, -2.3, -12.75), v(2.45, -2.3, -7.1)]);
        let r2 = a(&mut b, &[v(2.45, -2.3, -6.92), v(2.45, -2.3, -1.2)]);
        let r3 = a(&mut b, &[v(2.45, -2.3, -1.02), v(2.45, -2.3, 2.6), v(1.9, -3.5, 4.98)]);
        for (p, k) in [(c1, 0usize), (c2, 1), (c3, 2), (c4, 3), (c5, 4)] { hang(&mut b, p, 1, k); }
        let dn = -Y;
        flange(&mut b, s0, l1, v(-3.47, 2.75, 4.31), Z, up);
        flange(&mut b, s1, s0, v(-2.9, 0.01, 3.28), Y, -Z);
        flange(&mut b, c1, s1, q(-2.9, 1.01), Z, dn);
        flange(&mut b, k1, c1, q(2.9, -0.21), Z, dn);
        flange(&mut b, c2, k1, q(2.9, -2.01), Z, dn);
        flange(&mut b, i1, c2, q(-2.9, -2.01), Z, dn);
        flange(&mut b, i1, pumps[0], v(-4.63, -0.1, -2.5), Y, -X);
        flange(&mut b, o1, pumps[0], v(-4.63, -0.1, -3.46), Y, -X);
        flange(&mut b, c3, o1, q(-2.9, -5.01), Z, dn);
        flange(&mut b, k3, c3, q(2.9, -6.19), Z, dn);
        flange(&mut b, c4, k3, q(2.9, -8.01), Z, dn);
        flange(&mut b, k4, c4, q(-2.9, -9.19), Z, dn);
        flange(&mut b, c5, k4, q(-2.9, -11.01), Z, dn);
        flange(&mut b, r1, c5, q(2.9, -12.19), Z, dn);
        flange(&mut b, r2, r1, v(2.45, -2.3, -7.01), Z, -X);
        flange(&mut b, r3, r2, v(2.45, -2.3, -1.11), Z, -X);
        flange(&mut b, r3, used, v(1.87, -3.57, 5.08), v(0.0, -0.4, 0.92), -Y);
        b.join(r2, arch[1][2], v(2.45, -2.5, -4.9));
        legs.push(dead_leg(&mut b, c1, q(-1.0, 0.4), v(-0.9, -4.3, 5.0), up, pale, 920.0));
        legs.push(dead_leg(&mut b, c1, q(1.0, 0.4), v(0.6, -4.3, 5.0), up, pale, 1000.0));
        legs.push(dead_leg(&mut b, c3, q(1.2, -5.6), v(1.2, -3.3, -7.9), up, pale, 290.0));
        legs.push(dead_leg(&mut b, s1, v(-2.9, -2.1, 3.28), v(-4.4, -1.35, 3.6), -Z, pale, 830.0));
        legs.push(dead_leg(&mut b, o1, v(-4.3, 0.1, -4.1), v(-5.3, -0.1, -1.75), Y, pale, 590.0));
    }
    // each drum has a blind drain stub on its back, and it looks straight at an engine
    for (d, s, secs) in [(full, 1.0f32, 1080.0f32), (used, -1.0, 1160.0)] {
        let out = v(0.0, s * 0.66, 0.75).norm();
        legs.push(dead_leg(&mut b, d, v(s * 4.2, s * 4.5, 6.0) + out * 1.13, v(s * 4.7, s * 0.5, 10.8), out, pale, secs));
    }
    // the slop drum has to breathe while a run is blown into it
    let vent = b.run("Vent pipe", Role::Plain, &[v(-1.5, -3.58, 6.95), v(-1.5, -3.32, 7.22), v(-1.5, -2.8, 8.33), v(-1.5, -0.7, 8.33), v(-1.5, -0.45, 8.5), v(-1.5, -0.5, 8.78), v(-1.5, -0.85, 8.86)], 0.1, grey);
    clamp(&mut b, vent, used, v(-1.5, -3.61, 6.92), v(0.0, 0.7, 0.7), v(0.0, 0.7, -0.7));
    b.join(vent, yoke(2, 5), v(-1.1, -1.2, 8.6));

    // what comes off the plate is wiped into a gutter along each wall, and a pipe takes it down to the slop drum
    for x in [-1.0f32, 1.0] {
        let g = b.bx("Catch gutter", Style::Deck, Bay::Press, Mat::Steel, grey, v(x * 3.07, -0.86, -5.4), v(0.1, 0.14, 4.0));
        for z in [-8.6f32, -3.0] { b.join(g, wall(x, z), v(x * 3.0, -0.5, z)); }
        let h = b.run("Slop pipe", Role::Plain, &[v(x * 3.05, -0.9, -1.36), v(x * 2.95, -1.0, -0.9), v(x * 2.0, -1.7, 1.2), v(x * 0.35, -2.7, 3.4), v(x * 0.35, -3.35, 5.25)], 0.09, dark);
        b.parts[h].bay = Bay::Press;
        b.join_as(h, g, v(x * 3.0, -0.6, -1.4), Kind::Collar, Line::None);
        clamp(&mut b, h, used, v(x * 0.35, -3.3, 5.28), v(0.0, -0.9, 0.4), v(0.0, 0.4, 0.9));
    }

    // ---- soda drums on the arms ----
    for (x, y, z) in [(-1.0f32, 1.0f32, -7.4f32), (1.0, 1.0, -10.4), (-1.0, -1.0, -10.4), (1.0, -1.0, -7.4)] {
        let h = deep(z);
        let r = b.bx("Soda rack", Style::Pylon, Bay::Press, Mat::Steel, grey, v(x * 5.0, y * (h + 0.11), z), v(0.34, 0.09, 0.42));
        b.join(r, if y > 0.0 { top(x, z) } else { low(x, z) }, v(x * 5.0, y * (h + 0.4), z - 0.8));
        let s = b.rod("Soda drum", Style::Soda, Bay::Vault, Mat::Paint, soda, v(x * 5.0, y * (h + 0.22), z), v(x * 5.0, y * (h + 1.02), z), 0.32, 0.32);
        b.role(s, Role::Soda);
        b.label(s, "SODA");
        b.join(s, r, v(x * 5.0, y * (h + 0.25), z + 0.7));
    }

    // ---- drive ----
    for x in [-1.0f32, 1.0] {
        let t = b.bx("Thrust block", Style::Pylon, Bay::Press, Mat::Steel, dark, v(x * 4.7, 0.0, 8.52), v(0.95, 0.95, 0.3));
        for y in [-1.0f32, 1.0] {
            b.join(t, yoke(if x < 0.0 { 0 } else { 4 }, 5), v(x * 6.0, y * 0.6, 8.3));
            b.join(t, yoke(if x < 0.0 { 1 } else { 3 }, 5), v(x * 3.4, y * 0.6, 8.3));
        }
        let g = b.rod("Gimbal ring", Style::Winch, Bay::Workshop, Mat::Steel, steel, v(x * 4.7, 0.0, 8.84), v(x * 4.7, 0.0, 9.24), 0.72, 0.72);
        for d in [-1.0f32, 1.0] { b.join(g, t, v(x * 4.7 + d * 1.1, 0.0, 8.9)); }
        let e = b.rod("Pickler engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(x * 4.7, 0.0, 9.27), v(x * 4.7, 0.0, 12.3), 0.98, 0.98);
        for d in [-1.0f32, 1.0] { b.join(e, g, v(x * 4.7, d * 1.4, 9.2)); }
        let bell = b.bell("Engine bell", v(x * 4.7, 0.0, 12.33), v(x * 4.7, 0.0, 14.6), 0.5, 1.2);
        b.join(bell, e, v(x * 4.7 + x * 1.2, 0.5, 12.5));
        let th = b.rod("Bow thruster", Style::Pod, Bay::Workshop, Mat::Paint, pale, v(x * 6.5, -0.5, -12.0), v(x * 6.5, 0.5, -12.0), 0.27, 0.27);
        b.join(th, outer(x, -12.0), v(x * 6.4, 0.2, -11.4));
        for z in [1.1f32, -3.0] {
            let r = b.bx("Radiator", Style::Radiator, Bay::Workshop, Mat::Dark, pale, v(x * 6.52, 0.0, z), v(0.05, 0.82, 1.45));
            let so = b.bx("Radiator stay", Style::Pylon, Bay::Press, Mat::Steel, dark, v(x * 6.335, 0.0, z), v(0.12, 0.3, 0.3));
            b.join(so, outer(x, z), v(x * 6.35, 0.6, z));
            b.join(r, so, v(x * 6.45, 0.6, z + 0.1));
        }
    }

    // power for both engines crosses the back of the yoke in an open tray, with a box beside each thrust block
    let tray = b.beam("Cable tray", Style::Beam, Bay::Press, Mat::Steel, steel, v(-3.9, 1.22, 8.28), v(3.9, 1.22, 8.28), 0.13, 0.07);
    for x in [-1.0f32, 1.0] {
        let k = if x < 0.0 { 1 } else { 3 };
        b.join(tray, yoke(k, 5), v(x * 3.2, 1.6, 8.6));
        let i = b.bx("Engine box", Style::Locker, Bay::Vault, Mat::Paint, dark, v(x * 3.12, 0.1, 8.36), v(0.34, 0.6, 0.15));
        b.join(i, yoke(k, 5), v(x * 3.12, -0.8, 8.5));
    }

    // ---- pump room ----
    let dy = -1.8f32;
    let mut floor = vec![];
    for (x0, x1, fa, fb, room) in [(-6.86f32, -2.52f32, end, w2, pump_room), (-2.28, 2.28, w2, w3, cab), (2.52, 6.86, w3, out, store)] {
        let _ = room;
        let d = b.bx("Deck plate", Style::Deck, Bay::Press, Mat::Steel, grey, v((x0 + x1) * 0.5, dy - 0.05, 6.0), v((x1 - x0) * 0.5, 0.05, 1.45));
        for z in [-0.95f32, 0.95] { b.join(d, fa, v(x0 + 0.5, dy + 0.6, 6.0 + z)); b.join(d, fb, v(x1 - 0.5, dy + 0.6, 6.0 + z)); }
        floor.push(d);
    }
    let put = |b: &mut Builder, i: usize, f: usize, hint: V3| { b.join(i, floor[f], hint); };
    for x in [-6.05f32, -4.1] {
        let i = b.bx("Air blower", Style::Pump, Bay::Workshop, Mat::Paint, blue, v(x, dy + 0.47, 5.0), v(0.55, 0.45, 0.42));
        put(&mut b, i, 0, v(x, dy + 0.3, 5.9));
    }
    let mut flasks = vec![];
    for k in 0..4 {
        let x = -6.4 + k as f32 * 0.62;
        let i = b.rod("Air flask", Style::Tank, Bay::Workshop, Mat::Paint, blue, v(x, dy + 0.02, 7.1), v(x, dy + 2.0, 7.1), 0.25, 0.25);
        put(&mut b, i, 0, v(x, dy + 0.3, 6.4));
        flasks.push(i);
    }
    // one pipe collects the flasks, a dryer stands between the blowers, a trunk brings the air along the front wall
    let mani = b.run("Air manifold", Role::Plain, &[v(-6.5, dy + 2.16, 7.1), v(-4.44, dy + 2.16, 7.1)], 0.08, steel);
    for (k, &f) in flasks.iter().enumerate().step_by(3) { b.join_as(mani, f, v(-6.4 + k as f32 * 0.62, dy + 2.1, 6.7), Kind::Collar, Line::None); }
    let dryer = b.rod("Air dryer", Style::Tank, Bay::Workshop, Mat::Paint, pale, v(-5.08, dy + 0.02, 5.0), v(-5.08, dy + 1.7, 5.0), 0.28, 0.28);
    put(&mut b, dryer, 0, v(-5.08, dy + 0.3, 5.9));
    let trunk = b.run("Air trunk", Role::Plain, &[v(-6.78, 1.2, 4.62), v(-2.56, 1.2, 4.62)], 0.19, grey);
    b.join_as(trunk, end, v(-6.6, 1.2, 5.2), Kind::Collar, Line::None);
    b.join_as(trunk, w2, v(-2.7, 1.2, 5.2), Kind::Collar, Line::None);
    let i = b.bx("Switch locker", Style::Locker, Bay::Vault, Mat::Paint, hull, v(-3.2, dy + 0.85, 7.15), v(0.4, 0.83, 0.28));
    put(&mut b, i, 0, v(-3.2, dy + 0.3, 6.5));
    // ---- cab ----
    let i = b.bx("Spray console", Style::Console, Bay::Vault, Mat::Dark, dark, v(0.0, dy + 0.5, 4.85), v(1.35, 0.48, 0.32));
    b.parts[i].value *= 2.4;
    put(&mut b, i, 1, v(0.0, dy + 0.2, 5.5));
    for x in [-0.75f32, 0.75] {
        let i = b.bx("Seat", Style::Seat, Bay::Workshop, Mat::Dark, sour, v(x, dy + 0.46, 5.85), v(0.32, 0.45, 0.32));
        put(&mut b, i, 1, v(x * 0.2, dy + 0.3, 5.9));
    }
    let i = b.bx("Crew bunk", Style::Bunk, Bay::Workshop, Mat::Dark, hull, v(-1.25, dy + 0.4, 7.05), v(0.95, 0.38, 0.36));
    put(&mut b, i, 1, v(-1.1, dy + 0.2, 6.4));
    let i = b.bx("Sample case", Style::Locker, Bay::Vault, Mat::Paint, pale, v(1.4, dy + 0.75, 7.1), v(0.6, 0.73, 0.3));
    b.parts[i].value *= 2.0;
    put(&mut b, i, 1, v(1.2, dy + 0.2, 6.5));
    // ---- store ----
    for x in [3.1f32, 4.05] {
        let i = b.bx("Rubber coats", Style::Coats, Bay::Workshop, Mat::Paint, sour, v(x, dy + 0.9, 7.1), v(0.42, 0.88, 0.32));
        put(&mut b, i, 2, v(x, dy + 0.3, 6.4));
    }
    for (x, z, name, tint) in [(3.4f32, 5.0f32, "Nozzle crate", steel), (5.9, 5.0, "Nozzle crate", steel), (5.8, 7.05, "Soda bin", soda), (4.7, 4.95, "Acid test kit", sour)] {
        let i = b.crate_(name, tint, v(x, dy + 0.42, z), v(0.48, 0.4, 0.36));
        put(&mut b, i, 2, v(x, dy + 0.2, 6.0));
    }
    let i = b.crate_("Soda bin", soda, v(5.8, dy + 1.26, 7.05), v(0.44, 0.36, 0.34));
    let under = b.parts.iter().rposition(|p| p.name == "Soda bin" && p.pos.y < dy + 1.0).unwrap();
    b.join(i, under, v(5.8, dy + 0.85, 6.4));
    // spare lengths of lined pipe across the front wall
    for (k, y) in [0.55f32, 0.95, 1.35].into_iter().enumerate() {
        let i = b.run("Spare pipe", Role::Plain, &[v(2.56, y, 4.6), v(6.78 - k as f32 * 0.02, y, 4.6)], 0.12, pale);
        b.join_as(i, w3, v(2.7, y, 5.2), Kind::Collar, Line::None);
        b.join_as(i, out, v(6.6, y, 5.2), Kind::Collar, Line::None);
    }
    // ---- galleries ----
    for x in [-1.0f32, 1.0] {
        let s = side(x);
        let z = if x < 0.0 { -1.65f32 } else { -4.35 };
        let i = b.bx("Dosing meter", Style::Meter, Bay::Vault, Mat::Paint, pale, v(x * 5.3, -0.52, z), v(0.24, 0.6, 0.22));
        b.parts[i].value *= 5.0;
        on_deck(&mut b, i, x * 5.3, z, -x * 0.7);
        for z in [0.1f32, 1.9] {
            let i = if x < 0.0 { b.bx("Scale hopper", Style::Crate, Bay::Workshop, Mat::Rust, c(0x6b3a22), v(x * 5.1, -0.5, z), v(0.5, 0.62, 0.62)) } else { b.rod("Rinse tank", Style::Tank, Bay::Workshop, Mat::Paint, blue, v(x * 5.1, -1.12, z), v(x * 5.1, 0.5, z), 0.5, 0.5) };
            on_deck(&mut b, i, x * 5.1, z, -x * 0.9);
        }
        for z in [-6.3f32, -8.4] {
            let i = if x < 0.0 { b.bx("Filter case", Style::Locker, Bay::Workshop, Mat::Paint, sour, v(x * 5.74, 0.0, z), v(0.27, 0.42, 0.5)) } else { b.rod("Hose reel", Style::Winch, Bay::Workshop, Mat::Rubber, dark, v(x * 5.45, 0.0, z), v(x * 6.02, 0.0, z), 0.42, 0.42) };
            b.join(i, outer(x, z), v(x * 5.5, 0.9, z));
        }
        // the narrow end of each arm: a walkway on the belly, a tray of cable and hose along the roof, spare nozzles by the tip
        for (z0, z1, y, h, f0, f1) in [(-9.72f32, -5.08f32, -0.96f32, 0.8f32, 1usize, 2usize), (-12.86, -10.08, -0.76, 0.72, 0, 1)] {
            let d = b.bx("Deck plate", Style::Deck, Bay::Press, Mat::Steel, grey, v(x * 4.7, y, (z0 + z1) * 0.5), v(h, 0.04, (z1 - z0) * 0.5));
            b.join(d, frames[s][f0], v(x * 4.7, y + 0.4, z0 + 0.4));
            b.join(d, frames[s][f1], v(x * 4.7, y + 0.4, z1 - 0.4));
        }
        for (z0, z1) in [(-12.6f32, -10.15f32), (-9.65, -5.15), (-4.65, -1.25)] {
            let up = |z: f32| v(x * 5.1, deep(z) - 0.27, z);
            let t = b.beam("Cable tray", Style::Beam, Bay::Press, Mat::Steel, steel, up(z0), up(z1), 0.2, 0.07);
            for z in [z0 + 0.5, z1 - 0.5] { b.join(t, top(x, z), v(x * 5.5, deep(z) - 0.2, z)); }
        }
        let i = b.bx("Nozzle rack", Style::Locker, Bay::Workshop, Mat::Paint, sour, v(x * 5.82, 0.0, -11.2), v(0.19, 0.36, 0.62));
        b.join(i, outer(x, -11.2), v(x * 5.6, 0.8, -11.2));
    }

    // ---- lights ----
    let (white, sodium, green) = (v(0.85, 0.95, 1.0) * 9.0, v(1.0, 0.62, 0.25) * 5.5, v(0.75, 1.0, 0.6) * 4.5);
    let rooms: Vec<(V3, V3)> = b.rooms.iter().enumerate().map(|(i, r)| { let e = if i > 2 { v(0.3, 0.3, 0.0) } else { v(0.03, 0.3, 0.3) }; (r.lo - e, r.hi + e) }).collect(); // out to the skin
    let mut l = |p: usize, at: V3, d: V3, col: V3, r: (V3, V3)| b.lamp(p, at, d, col, r.0, r.1);
    l(m1, v(-4.7, 1.9, 6.0), v(0.0, -1.0, 0.1), white, rooms[0]);
    l(w3, v(2.25, 1.8, 6.2), v(-0.8, -0.6, 0.0), sodium, rooms[1]);
    l(m4, v(4.7, 1.9, 6.0), v(0.0, -1.0, 0.1), white, rooms[2]);
    for (s, x) in [(0usize, -4.7f32), (1, 4.7)] {
        l(frames[s][3], v(x, 1.4, -0.9), v(0.0, -0.8, 0.6), green, rooms[3 + s]);
        l(frames[s][2], v(x, 1.1, -5.0), v(0.0, -0.7, 0.7), green, rooms[3 + s]);
        l(frames[s][1], v(x, 0.75, -9.8), v(0.0, -0.6, 0.8), green, rooms[3 + s]);
    }
    // a flood on the levers, one over the console
    l(yoke(1, 7), v(-3.2, 2.5, 5.6), v(0.0, 0.5, -0.9), white * 0.6, (v(-7.0, 2.3, 3.4), v(0.5, 4.4, 5.8)));
    l(w2, v(-2.2, 1.7, 5.2), v(0.9, -0.8, -0.1), white * 0.45, rooms[1]);
    let throat = (v(-3.15, -3.1, -14.0), v(3.15, 3.1, 3.75));
    l(arch[0][1], v(0.0, 3.05, -2.6), v(0.0, -1.0, 0.0), sodium, throat);
    l(arch[0][3], v(0.0, 3.05, -8.6), v(0.0, -1.0, 0.0), sodium, throat);
    b.finish(5, v(12.5, 9.0, -25.0))
}
