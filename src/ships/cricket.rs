//! Slate Cricket, a ground sounder: a tall hull with a narrow belly on six bent legs, two long booms and a bare steel tail.
//! Legs, booms and tail are held on by release bolts, all on one firing line.
use super::*;

const LEG: u32 = 0xb8481f;

/// What the legs, booms and firing line need to know about the hull at one z.
fn hull(st: &[Station], z: f32) -> Station {
    let i = (0..st.len() - 1).find(|&i| z <= st[i + 1].0).unwrap_or(st.len() - 2);
    let t = (z - st[i].0) / (st[i + 1].0 - st[i].0);
    Station(z, mix(st[i].1, st[i + 1].1, t), mix(st[i].2, st[i + 1].2, t), mix(st[i].3, st[i + 1].3, t))
}

/// A charge in a collar: when it goes, every clamp between `yoke` and `root` lets go.
fn bolt(b: &mut Builder, yoke: usize, root: usize, pos: V3, up: V3, on: bool) -> usize {
    let i = b.part("Release bolt", Style::Bolt, Bay::Vault, Mat::Steel, c(0xb9b2a0), vec![Prim::new(Form::Cone(0.15, 0.15), v(0.15, 0.15, 0.17))], pos, Q::frame(up, if up.y.abs() > 0.9 { Z } else { Y }));
    b.role(i, Role::Charge);
    b.parts[i].param = [0.0, yoke as f32, root as f32, 0.0];
    b.parts[i].on = on;
    b.parts[i].value = 0.0;
    b.join(i, yoke, pos + up * 0.5);
    i
}
/// A length of firing line, clipped to something.
fn line(b: &mut Builder, pts: &[V3], clip: usize, hint: V3) -> usize {
    let i = b.run("Firing line", Role::Plain, pts, 0.055, c(0xd8a21c));
    b.parts[i].style = Style::Wire;
    b.parts[i].mat = Mat::Rubber;
    b.join(i, clip, hint);
    i
}
/// A box on its own post, standing on `deck`. It is held down by the two ends of a long foot, across the way its cables leave, so that one cut never takes both.
fn firing_box(b: &mut Builder, deck: usize, foot: V3, along: V3) -> usize {
    let up = 1.06f32;
    let back = if along.x > 0.5 { Z * 0.35 } else { ZERO };
    let foot = foot - back * 0.43;
    let i = b.part("Firing box", Style::Firer, Bay::Workshop, Mat::Paint, c(0xc3992f), vec![
        Prim::new(Form::Box, v(0.3, 0.25, 0.2)),
        Prim::new(Form::Box, v(0.09, 0.38, 0.09)).at(back * 0.43 - Y * 0.63, QI),
        Prim::new(Form::Box, v(0.12, 0.03, 0.12) + along * 0.68).at(back + Y * (0.04 - up), QI),
    ], foot + Y * up, QI);
    b.role(i, Role::Firing);
    for s in [-1.4f32, 1.4] { b.join(i, deck, foot + along * s + back * 4.0 + Y * 0.1); }
    i
}
/// The plug that puts a charge on the line. A charge that is off has its plug hanging loose.
fn lead(b: &mut Builder, charge: usize, run: usize, hint: V3) {
    let k = b.join_as(charge, run, hint, Kind::Plug, Line::Firing);
    b.joints[k].alive = b.parts[charge].on;
}

#[derive(Clone, Copy, PartialEq)]
enum Leg { Braced, Ram, Jump }

/// One leg from its root flange out. Returns the root.
fn leg(b: &mut Builder, kind: Leg, yoke: usize, root: V3, knee: V3, foot: V3, tint: V3) -> usize {
    let (dark, steel) = (c(0x2d2f33), c(0x8d9398));
    let s = root.x.signum();
    // a flange, with a lug under it for the spring
    let r = b.part("Leg root", Style::Yoke, Bay::Press, Mat::Steel, dark, vec![Prim::new(Form::Box, v(0.17, 0.42, 0.44)), Prim::new(Form::Box, v(0.18, 0.1, 0.3)).at(v(s * 0.33, -0.32, 0.0), QI)], root, QI);
    b.join(r, yoke, root + v(-s * 0.2, -0.9, 0.0));
    b.join(r, yoke, root + v(-s * 0.2, 0.0, if root.z > 3.0 { -1.0 } else { 1.0 }));
    let big = if kind == Leg::Jump { 1.0 } else { 0.0 };
    let kr = 0.5 + 0.2 * big;
    let kj = b.rod("Knee", Style::Knee, Bay::Press, Mat::Steel, steel, knee - Z * (0.42 + 0.1 * big), knee + Z * (0.42 + 0.1 * big), kr, kr);
    let d = (knee - root).norm();
    let n = Z.cross(d).norm() * s; // up, across the thigh
    let (a, e) = (root + X * (s * 0.18) + d * 0.12, knee - d * (kr + 0.01));
    if kind == Leg::Braced {
        for z in [-0.29f32, 0.29] {
            let t = b.beam("Thigh", Style::Beam, Bay::Press, Mat::Paint, tint, a + Z * z + n * 0.16, e + Z * z * 0.8 + n * 0.1, 0.13, 0.24);
            b.join(t, r, a + Z * (z * 3.0) + n * 0.4);
            b.join(t, kj, e + Z * (z * 3.0) + n * 0.5);
        }
    } else {
        let w = 0.24 + 0.08 * big;
        let t = b.beam("Thigh", if kind == Leg::Jump { Style::Truss } else { Style::Beam }, Bay::Press, Mat::Paint, tint, a + n * 0.1 + d * (0.3 * big), e + n * 0.1, w, 0.27 + 0.12 * big);
        b.join(t, r, a + n * 1.0);
        b.join(t, kj, e + n * 1.0);
    }
    // the spring lies under the thigh, squeezed between root and knee
    // on the jumping legs it is beside the thigh, out of the way of the shin
    let (o0, o1, side) = if kind == Leg::Jump { { let w = n.cross(d).norm(); let w = if w.z < 0.0 { -w } else { w }; (w * 0.53 + d * 0.06, w * 0.52 + d * 0.04, w * 0.95) } } else { (d * 0.08 - n * 0.32, d * 0.06 - n * 0.26, Z * 0.3 - n * 0.9) };
    let sp = b.rod("Leg spring", Style::Spring, Bay::Workshop, Mat::Steel, steel, a + o0, e + o1, 0.13 + 0.04 * big, 0.13 + 0.04 * big);
    b.join(sp, r, a + side + d * 0.1);
    b.join(sp, kj, e + side - d * 0.1);
    let q = (foot - knee).norm();
    let m = Z.cross(q).norm();
    let ank = foot + Y * 0.72;
    let q2 = (ank - knee).norm();
    let (a, e) = (knee + q2 * (kr + 0.01), ank - q2 * 0.3);
    let an = b.ball("Ankle", Style::Knee, Bay::Press, Mat::Steel, steel, ank, v(0.3, 0.3, 0.3));
    match kind {
        Leg::Ram => {
            let h = a.lerp(e, 0.55);
            let u = b.rod("Shin tube", Style::Ram, Bay::Press, Mat::Paint, tint, a, h, 0.27, 0.27);
            b.join(u, kj, a + m * 0.9);
            let l = b.rod("Shin ram", Style::Ram, Bay::Press, Mat::Steel, steel, h + q2 * 0.01, e, 0.16, 0.16);
            b.join(l, u, h + m * 0.8);
            b.join(l, an, e + m * 0.8);
        }
        _ => {
            let w = 0.17 + 0.07 * big;
            let u = b.beam("Shin", if kind == Leg::Jump { Style::Truss } else { Style::Beam }, Bay::Press, Mat::Paint, tint, a, e, w, w + 0.05);
            b.join(u, kj, a + m * 1.0);
            b.join(u, an, e + m * 1.0);
            if kind == Leg::Jump {
                // the ram that throws the leg straight
                let t0 = root.lerp(knee, 0.62) - n * 0.85;
                let ram = b.rod("Jump ram", Style::Ram, Bay::Press, Mat::Steel, steel, t0, knee.lerp(ank, 0.24) - m * (s * 0.36), 0.14, 0.14);
                b.join(ram, u, knee.lerp(ank, 0.22) + Z * 0.9);
            }
        }
    }
    // a wide cup with a screw under it
    let f = b.part("Listening foot", Style::Foot, Bay::Vault, Mat::Steel, steel, vec![
        Prim::new(Form::Cone(1.15, 0.34), v(1.15, 1.15, 0.2)).at(v(0.0, 0.0, 0.12), QI),
        Prim::new(Form::Cone(0.05, 0.2), v(0.2, 0.2, 0.28)).at(v(0.0, 0.0, -0.36), QI),
    ], foot + Y * 0.08, Q::frame(Y, Z));
    b.join(f, an, ank + v(0.0, -0.3, 1.0));
    let ear = b.rod("Ground ear", Style::Drum, Bay::Vault, Mat::Copper, c(0xa8733c), foot + v(-s * 0.62, 0.31, 0.0), foot + v(-s * 0.62, 0.78, 0.0), 0.2, 0.2);
    b.join(ear, f, foot + v(-s * 1.3, 0.35, 0.3));
    r
}

pub fn build(mut b: Builder) -> Ship {
    let (slate, chalk, dark, steel, felt, timber, red, blue) = (c(0x3d474b), c(0xb8b3a4), c(0x26292d), c(0x8d9398), c(0x6a6d70), c(0x7d5a36), c(LEG), c(0x2f6fb0));
    let o: Outline = vec![(0.62, 1.0), (1.0, 0.12), (0.5, -1.0), (-0.5, -1.0), (-1.0, 0.12), (-0.62, 1.0)];
    let s = |z: f32, w: f32, y: f32| Station(z, w, w * 0.87, y);
    let st = [s(-12.0, 1.3, 0.2), s(-9.8, 2.3, 0.2), s(-7.0, 2.9, 0.3), s(-3.4, 3.1, 0.35), s(0.0, 3.2, 0.4), s(3.4, 3.0, 0.4)];
    let listen = b.room("listening room", v(-2.7, -2.1, -11.9), v(2.7, 2.75, -7.07), 1.0);
    let plant = b.room("plant room", v(-2.95, -2.2, -6.93), v(2.95, 2.9, -3.47), 1.0);
    let cabin = b.room("cabin", v(-3.05, 0.71, -3.33), v(3.05, 3.05, 3.33), 1.0);
    let store = b.room("shot store", v(-3.05, -2.25, -3.33), v(3.05, 0.61, 3.33), 1.0);

    // ---- hull ----
    let d2 = (0.5f32, 0.7f32, -1.35f32, 0.75f32);
    let d3 = (-0.5f32, 0.7f32, 0.85f32, 2.6f32);
    let d5 = (-0.45f32, 0.7f32, 0.85f32, 2.6f32);
    let bow = b.bulkhead("Bow plate", st[0], &o, 0.0, 0.16, dark, None);
    let f1 = b.ring(st[1], &o, 0.15, steel);
    let w2 = b.bulkhead("Bulkhead", st[2], &o, 0.15, 0.14, felt, Some(d2));
    let w3 = b.bulkhead("Bulkhead", st[3], &o, 0.15, 0.14, chalk, Some(d3));
    let f4 = b.ring(st[4], &o, 0.15, steel);
    let stern = b.bulkhead("Stern plate", st[5], &o, 0.0, 0.16, dark, Some(d5));
    b.parts[bow].rooms = [listen, NOROOM];
    b.parts[w2].rooms = [listen, plant];
    b.parts[w3].rooms = [plant, cabin];
    b.parts[stern].rooms = [cabin, NOROOM];
    let fr = [bow, f1, w2, w3, f4, stern];
    let sk = b.loft(&st, &o, &fr, &[listen, listen, plant, cabin, cabin], |s, i| {
        let p = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });
        match (s, i) {
            (0, 0) | (0, 4) | (0, 5) => glazed("Bow window"),
            (3, 2) => None, // the loading hatch frame goes here
            (_, 2) => skin("Belly plate", dark),
            (2, 0) | (2, 4) => p("Shoulder plate", chalk, "SLATE CRICKET"),
            (3, 0) | (3, 4) => p("Shoulder plate", slate, "SC-14"),
            (3, 1) | (3, 3) => p("Underside plate", slate, "SHOTS"),
            (_, 5) => skin("Roof plate", chalk),
            (_, 0) | (_, 4) => skin("Shoulder plate", slate),
            _ => skin("Underside plate", slate),
        }
    });
    let top = |s: usize| sk[s][5].unwrap();
    // below the waist is the shot store
    for row in &sk[3..5] { for i in 1..4 { if let Some(k) = row[i] { b.parts[k].rooms = [store, NOROOM]; } } }

    // ---- loading hatch in the belly ----
    let (hz0, hz1, hw) = (-2.85f32, -1.35f32, 0.75f32);
    let yb = -2.36f32;
    let slab = |x0: f32, x1: f32, z0: f32, z1: f32| Prim::new(Form::Box, v((x1 - x0) * 0.5, 0.07, (z1 - z0) * 0.5)).at(v((x0 + x1) * 0.5, 0.0, (z0 + z1) * 0.5 + 1.7), QI);
    let hf = b.part("Hatch frame", Style::Bulkhead, Bay::Press, Mat::Paint, dark, vec![slab(-1.53, 1.53, -3.37, hz0), slab(-1.53, 1.53, hz1, -0.03), slab(-1.53, -hw, hz0, hz1), slab(hw, 1.53, hz0, hz1)], v(0.0, yb + 0.07, -1.7), QI);
    b.parts[hf].style = Style::Pylon;
    b.parts[hf].rooms = [store, NOROOM];
    b.seam(hf, w3, v(0.0, yb + 0.07, -3.2), X, -Y, Z, v(0.38, 0.15, 0.13), Kind::Weld, Line::None, true);
    b.seam(hf, f4, v(0.0, yb + 0.07, -0.2), X, -Y, Z, v(0.38, 0.15, 0.13), Kind::Weld, Line::None, true);
    let door = |b: &mut Builder, name, pos: V3, half: V3, slide: V3, rooms, tint| { let i = b.bx(name, Style::Door, Bay::Workshop, Mat::Paint, tint, pos, half); b.role(i, Role::Door); b.parts[i].slide = slide; b.parts[i].rooms = rooms; i };
    let lh = b.part("Loading hatch", Style::Door, Bay::Workshop, Mat::Paint, red, vec![Prim::new(Form::Box, v(0.84, 0.84, 0.055))], v(0.0, yb - 0.065, -2.1), Q::axes(X, Z, -Y));
    b.role(lh, Role::Door);
    b.parts[lh].slide = v(1.68, 0.0, 0.0);
    b.parts[lh].rooms = [store, NOROOM];
    b.label(lh, "SHOTS");
    b.join(lh, hf, v(0.0, yb - 0.4, -0.9));

    // ---- keel, decks ----
    let mut rails = vec![];
    let mut keel = vec![];
    for x in [-1.0f32, 1.0] {
        let a = b.bx("Keel rail", Style::Beam, Bay::Press, Mat::Paint, dark, v(x, -1.86, -5.2), v(0.13, 0.13, 1.71));
        let k = b.bx("Keel rail", Style::Beam, Bay::Press, Mat::Paint, dark, v(x, -1.86, 0.0), v(0.13, 0.13, 3.3));
        for (r, f, z, g) in [(a, w2, -6.93, 1.0f32), (a, w3, -3.47, -1.0), (k, w3, -3.33, 1.0), (k, stern, 3.32, -1.0)] {
            // each end of a rail sits in a collar: fire them and the whole hull lifts off its keel
            let s = b.bx("Keel saddle", Style::Yoke, Bay::Press, Mat::Steel, steel, v(x * 0.71, -1.86, z + g * 0.12), v(0.15, 0.14, 0.1));
            b.join(s, f, v(x * 0.71, -1.2, z + g * 0.1));
            b.join(s, r, v(x * 0.87, -1.3, z + g * 0.12));
            keel.push((bolt(&mut b, s, r, v(x * 0.7, -1.86, z + g * 0.4), Z * g, false), x));
        }
        rails.push((a, k));
    }
    let tie = b.bx("Keel tie", Style::Beam, Bay::Press, Mat::Paint, dark, v(0.0, -1.86, -0.7), v(0.85, 0.13, 0.16));
    // the yard has hold of the rails and of the tie between them, which carries the keel's firing box
    for i in [tie, rails[0].1] { b.parts[i].anchor = true; }
    b.join(tie, rails[0].1, v(-0.8, -1.3, -0.5));
    b.join(tie, rails[1].1, v(0.8, -1.3, -0.5));
    let fl0 = b.bx("Deck plate", Style::Deck, Bay::Press, Mat::Steel, steel, v(0.0, -1.45, -8.35), v(1.3, 0.05, 1.22));
    b.join(fl0, f1, v(0.9, -0.8, -9.0));
    b.join(fl0, f1, v(-0.9, -0.8, -9.0));
    b.join(fl0, w2, v(-0.9, -0.8, -7.6));
    let fl1 = b.bx("Deck plate", Style::Deck, Bay::Press, Mat::Steel, steel, v(0.0, -1.68, -5.2), v(1.65, 0.05, 1.7));
    // screwed down to the rails in the middle, well clear of the collars at their ends
    for (x, r) in [(-1.0f32, rails[0].0), (1.0, rails[1].0)] { b.join(fl1, r, v(x * 0.5, -1.0, -5.2)); }
    for (x, r) in [(-1.0f32, rails[0].1), (1.0, rails[1].1)] { for z in [-1.75f32, 1.75] {
        let p = b.bx("Store board", Style::Deck, Bay::Press, Mat::Wood, timber, v(x * 1.14, -1.67, z), v(0.57, 0.05, 1.45));
        // nailed down at the middle of the ship, away from the collars
        let s = z.signum();
        b.join(p, r, v(x * 0.7, -1.4, s * 0.7));
        b.join(p, r, v(x * 0.7, -1.4, s * 1.55));
    } }
    // the deck between cabin and store, with a hatch forward
    let (x0, x1, z0, z1) = (0.75f32, 2.15f32, -2.5f32, -1.1f32);
    let yd = 0.66f32;
    let slab = |x0: f32, x1: f32, z0: f32, z1: f32| Prim::new(Form::Box, v((x1 - x0) * 0.5, 0.05, (z1 - z0) * 0.5)).at(v((x0 + x1) * 0.5, 0.0, (z0 + z1) * 0.5 + 1.75), QI);
    let dk0 = b.part("Cabin deck", Style::Deck, Bay::Press, Mat::Steel, steel, vec![slab(-2.72, 2.72, -3.3, z0), slab(-2.72, 2.72, z1, 0.165), slab(-2.72, x0, z0, z1), slab(x1, 2.72, z0, z1)], v(0.0, yd, -1.75), QI);
    b.parts[dk0].rooms = [store, cabin];
    b.join(dk0, w3, v(1.6, 1.4, -2.7));
    b.join(dk0, w3, v(-1.6, 1.4, -2.7));
    b.join(dk0, f4, v(-2.6, 1.3, -0.7));
    let dk1 = b.bx("Cabin deck", Style::Deck, Bay::Press, Mat::Steel, steel, v(0.0, yd, 1.74), v(2.66, 0.05, 1.56));
    b.parts[dk1].rooms = [store, cabin];
    b.join(dk1, f4, v(2.5, 1.3, 0.7));
    b.join(dk1, stern, v(1.6, 1.4, 2.7));
    b.join(dk1, stern, v(-1.8, 1.4, 2.7));
    let fh = b.part("Floor hatch", Style::Door, Bay::Workshop, Mat::Paint, red, vec![Prim::new(Form::Box, v(0.76, 0.76, 0.05))], v(1.45, yd - 0.105, -1.8), Q::axes(X, Z, -Y));
    b.role(fh, Role::Door);
    b.parts[fh].slide = v(-1.55, 0.0, 0.0);
    b.parts[fh].rooms = [store, cabin];
    b.join(fh, dk0, v(1.45, yd - 0.5, -0.6));
    b.door("Plant room door", w2, d2, 1.0, -1.0, [listen, plant], red);
    b.door("Cabin door", w3, d3, 1.0, 1.0, [plant, cabin], red);
    let sd = door(&mut b, "Stern door", v(d5.0, 1.725, 3.4 + 0.145), v(0.78, 0.935, 0.055), v(0.0, -2.0, 0.0), [cabin, NOROOM], red);
    b.join(sd, stern, v(d5.0, 3.0, 4.0));

    // ---- shot gear: breeches inside, drill tubes outside ----
    let belly = sk[4][2].unwrap();
    let mut shots = vec![];
    let shot = |b: &mut Builder, a: V3, e: V3, hold: usize, hint: V3| {
        let i = b.rod("Survey shot", Style::Shot, Bay::Vault, Mat::Paint, c(0xcfc6ae), a, e, 0.17, 0.17);
        b.role(i, Role::Charge);
        b.parts[i].param = [1.0, hold as f32, i as f32, 0.0];
        b.parts[i].on = true;
        b.parts[i].value *= 3.0;
        b.join_as(i, hold, hint, Kind::Collar, Line::None);
        i
    };
    let mut tubes = vec![];
    for z in [0.9f32, 1.7, 2.5] {
        let y = hull(&st, z).3 - hull(&st, z).2;
        let br = b.rod("Breech", Style::Breech, Bay::Workshop, Mat::Steel, steel, v(0.0, y + 0.16, z), v(0.0, -1.25, z), 0.26, 0.26);
        b.join(br, belly, v(0.8, y + 0.4, z));
        shots.push(shot(&mut b, v(0.0, -1.24, z), v(0.0, -0.6, z), br, v(0.8, -1.2, z)));
        let tb = b.rod("Drill tube", Style::Breech, Bay::Workshop, Mat::Steel, steel, v(0.0, y - 0.02, z), v(0.0, -3.85, z), 0.23, 0.23);
        b.join(tb, belly, v(0.9, y - 0.2, z));
        tubes.push(tb);
        if z != 1.7 { let h = b.rod("Drill head", Style::Foot, Bay::Workshop, Mat::Dark, dark, v(0.0, -4.4, z), v(0.0, -3.86, z), 0.08, 0.24); b.join(h, tb, v(0.8, -3.8, z)); }
    }
    let brace = b.beam("Tube brace", Style::Beam, Bay::Press, Mat::Paint, red, v(0.36, -3.3, 0.7), v(0.36, -3.3, 2.7), 0.12, 0.14);
    for (t, z) in tubes.iter().zip([0.9f32, 1.7, 2.5]) { b.join(brace, *t, v(0.7, -2.6, z)); }
    // the one that was already on its way down
    let last = shot(&mut b, v(0.0, -3.86, 1.7), v(0.0, -4.5, 1.7), tubes[1], v(0.8, -3.7, 1.7));

    // ---- legs ----
    let mut bolts = vec![];
    for x in [-1.0f32, 1.0] {
        for (kind, k, z, knee, foot) in [(Leg::Braced, 2usize, -7.0f32, v(6.2, 2.6, -8.8), v(7.4, -4.9, -10.2)), (Leg::Ram, 4, 0.0, v(6.9, 2.9, -0.2), v(8.6, -4.9, 0.2))] {
            let h = hull(&st, z);
            let (w, y) = (h.1, h.3 + h.2 * 0.12);
            let yoke = b.bx("Leg yoke", Style::Yoke, Bay::Press, Mat::Steel, dark, v(x * (w + 0.13), y, z), v(0.2, 0.5, 0.52));
            let f = if x > 0.0 { [0usize, 1] } else { [4, 3] };
            // on the plates either side of the frame, so the frame carries it
            b.join(yoke, sk[k][f[0]].unwrap(), v(x * (w + 0.4), y + 1.4, z + 0.35));
            b.join(yoke, sk[k - 1][f[0]].unwrap(), v(x * (w + 0.4), y + 1.4, z - 0.35));
            b.join(yoke, sk[k][f[1]].unwrap(), v(x * (w + 0.2), y - 1.4, z + 0.35));
            b.join(yoke, sk[k - 1][f[1]].unwrap(), v(x * (w + 0.2), y - 1.4, z - 0.35));
            let root = leg(&mut b, kind, yoke, v(x * (w + 0.51), y, z), v(x * knee.x, knee.y, knee.z), v(x * foot.x, foot.y, foot.z), red);
            // two came in with their leads off: left front and right middle
            let on = !((kind == Leg::Braced && x < 0.0) || (kind == Leg::Ram && x > 0.0));
            bolts.push((bolt(&mut b, yoke, root, v(x * (w + 0.26), y + 0.68, z), Y, on), x, z));
        }
    }

    // ---- open tail ----
    let (lx, ya, yb2) = (1.5f32, 1.75f32, -1.15f32);
    let ym = (ya + yb2) * 0.5;
    let zs = [5.8f32, 9.0, 12.2];
    let mut fr2 = vec![];
    for z in zs {
        let (hx, hy) = (lx + 0.13, (ya - yb2) * 0.5 + 0.13);
        let g = |p: V3, h: V3| Prim::new(Form::Box, h).at(p, QI);
        fr2.push(b.part("Tail frame", Style::Frame, Bay::Press, Mat::Steel, steel, vec![g(v(0.0, hy - 0.13, 0.0), v(hx - 0.26, 0.13, 0.15)), g(v(0.0, 0.13 - hy, 0.0), v(hx - 0.26, 0.13, 0.15)), g(v(hx - 0.13, 0.0, 0.0), v(0.13, hy, 0.15)), g(v(0.13 - hx, 0.0, 0.0), v(0.13, hy, 0.15))], v(0.0, ym, z), QI));
    }
    let mut tail_bolts = vec![];
    for x in [-1.0f32, 1.0] { for y in [ya, yb2] {
        let foot = b.bx("Tail foot", Style::Yoke, Bay::Press, Mat::Steel, dark, v(x * 1.72, y, 3.59), v(0.38, 0.24, 0.1));
        let up = if y > 0.0 { 1.0f32 } else { -1.0 };
        b.join(foot, stern, v(x * 1.5, y + up * 0.8, 3.7));
        b.join(foot, stern, v(x * 1.75, y - up * 0.9, 3.7));
        let mut last = foot;
        for (i, (a, e)) in [(3.7f32, 5.64f32), (5.96, 8.84), (9.16, 12.04)].into_iter().enumerate() {
            let k = b.beam("Tail beam", Style::Beam, Bay::Press, Mat::Paint, red, v(x * lx, y, a), v(x * lx, y, e), 0.13, 0.13);
            if i == 0 { b.join(k, foot, v(x * 1.1, y - up * 0.3, 3.75)); last = k; } else { b.join(k, fr2[i - 1], v(x * lx, y + up * 0.7, a + 0.3)); }
            b.join(k, fr2[i], v(x * lx, y + up * 0.7, e - 0.3));
        }
        let t = bolt(&mut b, foot, last, v(x * 1.94, y, 3.88), Z, false);
        tail_bolts.push((t, x, y));
    } }
    for x in [-1.0f32, 1.0] {
        for (i, (a, e)) in [(6.1f32, 8.7f32), (9.3, 11.9)].into_iter().enumerate() {
            let (y0, y1) = if i == 0 { (yb2 + 0.3, ya - 0.3) } else { (ya - 0.3, yb2 + 0.3) };
            let k = b.beam("Tail brace", Style::Truss, Bay::Press, Mat::Steel, steel, v(x * lx, y0, a), v(x * lx, y1, e), 0.08, 0.08);
            b.join(k, fr2[i], v(x * 2.3, y0, a));
            b.join(k, fr2[i + 1], v(x * 2.3, y1, e));
        }
        // a trough that keeps grit and stray wire off the two bolts behind it
        let (sy, hy) = (0.3f32, 2.15f32);
        let g = |p: V3, h: V3| Prim::new(Form::Box, h).at(v(x * p.x, p.y - sy, p.z - 3.95), QI);
        let sh = b.part("Collar shroud", Style::Pylon, Bay::Press, Mat::Paint, c(0xc3992f), vec![
            g(v(2.3, sy, 3.86), v(0.04, hy, 0.36)), g(v(1.98, sy, 4.26), v(0.3, hy, 0.04)),
            // the inner wall, up against the beams, with a slot for the line
            g(v(1.665, 1.43, 4.02), v(0.03, 1.01, 0.2)), g(v(1.665, -0.83, 4.02), v(0.03, 1.01, 0.2)),
            g(v(1.98, sy + hy - 0.04, 3.86), v(0.28, 0.04, 0.35)), g(v(1.98, sy - hy + 0.04, 3.86), v(0.28, 0.04, 0.35)),
        ], v(0.0, sy, 3.95), QI);
        b.parts[sh].label = "BOLTS";
        for y in [sy - 0.15, sy + 0.15] { let k = b.join(sh, stern, v(x * 2.6, y, 3.6)); b.joints[k].half.x = 0.13; }
    }
    for (y, up) in [(ya, 1.0f32), (yb2, -1.0)] { let k = b.beam("Tail brace", Style::Truss, Bay::Press, Mat::Steel, steel, v(-1.2, y, 6.1), v(1.2, y, 8.7), 0.08, 0.08); b.join(k, fr2[0], v(-1.0, y + up, 6.0)); b.join(k, fr2[1], v(1.0, y + up, 8.8)); }
    // back legs, on the first tail frame
    for x in [-1.0f32, 1.0] {
        let yoke = b.bx("Leg yoke", Style::Yoke, Bay::Press, Mat::Steel, dark, v(x * 1.86, ym, 5.8), v(0.22, 0.6, 0.52));
        b.join(yoke, fr2[0], v(x * 1.9, ym + 1.1, 5.8));
        b.join(yoke, fr2[0], v(x * 1.9, ym - 1.1, 5.8));
        let root = leg(&mut b, Leg::Jump, yoke, v(x * 2.27, ym, 5.8), v(x * 5.4, 6.4, 8.0), v(x * 7.0, -4.9, 6.6), red);
        bolts.push((bolt(&mut b, yoke, root, v(x * 2.0, ym + 0.78, 5.8), Y, true), x, 5.8));
    }
    // engines
    let eng = b.bx("Engine mount", Style::Pylon, Bay::Press, Mat::Steel, dark, v(0.0, ym, 12.62), v(1.63, 0.5, 0.26));
    b.join(eng, fr2[2], v(1.4, ym + 0.8, 12.3));
    b.join(eng, fr2[2], v(-1.4, ym - 0.8, 12.3));
    for x in [-1.0f32, 1.0] {
        let d = v(x * 0.21, 0.0, 0.978);
        let a = v(x * 0.95, ym, 12.92);
        let e = b.rod("Sounder engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, a, a + d * 3.4, 0.72, 0.72);
        b.join(e, eng, a + v(0.0, 1.2, 0.0));
        let n = b.bell("Engine bell", a + d * 3.43, a + d * 5.3, 0.4, 0.95);
        b.join(n, e, a + d * 3.6 + Y * 1.1);
    }
    // cold gas bottles and leg pumps hang inside the tail
    for (x, y) in [(-0.62f32, 1.02f32), (0.62, 1.02), (-0.62, -0.42), (0.62, -0.42)] {
        let k = b.rod("Gas bottle", Style::Tank, Bay::Workshop, Mat::Paint, chalk, v(x, y, 9.3), v(x, y, 11.85), 0.5, 0.5);
        b.join(k, fr2[1], v(x * 1.6, ym + y.signum() * 2.2, 9.2));
        b.join(k, fr2[2], v(x * 1.6, ym + y.signum() * 2.2, 12.0));
    }
    let mut pumps = vec![];
    for x in [-0.8f32, 0.8] {
        let k = b.bx("Leg pump", Style::Pump, Bay::Workshop, Mat::Paint, slate, v(x, -0.52, 6.75), v(0.42, 0.46, 0.7));
        b.join(k, fr2[0], v(x, -0.2, 5.6));
        pumps.push(k);
    }

    // ---- hold-down jets on the back ----
    for (z, seg) in [(-5.2f32, 2usize), (-1.7, 3)] {
        let y = hull(&st, z).3 + hull(&st, z).2;
        let p = b.bx("Jet base", Style::Pylon, Bay::Press, Mat::Paint, dark, v(0.0, y + 0.24, z), v(0.56, 0.21, 0.6));
        b.join(p, top(seg), v(-1.0, y + 0.1, z));
        b.join(p, top(seg), v(0.0, y + 0.1, z + 1.1));
        let e = b.rod("Hold-down jet", Style::Ram, Bay::Workshop, Mat::Steel, steel, v(0.0, y + 0.46, z), v(0.0, y + 1.3, z), 0.42, 0.42);
        b.join(e, p, v(-0.9, y + 0.5, z));
        let n = b.bell("Jet bell", v(0.0, y + 1.32, z), v(0.0, y + 2.1, z), 0.24, 0.6);
        b.join(n, e, v(-0.9, y + 1.3, z));
    }

    // ---- range booms ----
    for x in [-1.0f32, 1.0] {
        let foot = b.bx("Boom foot", Style::Yoke, Bay::Press, Mat::Steel, dark, v(x * 0.5, 0.95, -12.2), v(0.24, 0.52, 0.11));
        b.join(foot, bow, v(x * 1.3, 0.75, -12.2));
        b.join(foot, bow, v(x * 0.5, -0.4, -12.2));
        let (a, m, t) = (v(x * 0.52, 0.95, -12.32), v(x * 2.9, 3.2, -17.0), v(x * 5.4, 6.9, -22.0));
        let k = b.rod("Range boom", Style::Mast, Bay::Workshop, Mat::Paint, red, a, m, 0.17, 0.12);
        b.join(k, foot, v(x * 0.9, 0.5, -12.6));
        let j = b.rod("Boom tip", Style::Mast, Bay::Workshop, Mat::Steel, steel, m + (t - m).norm() * 0.02, t, 0.09, 0.05);
        b.join(j, k, m + v(x * 0.2, 0.8, 0.0));
        let h = b.ball("Range head", Style::Dome, Bay::Vault, Mat::Glass, c(0xd9c48a), t + (t - m).norm() * 0.36, v(0.34, 0.34, 0.34));
        b.join(h, j, t + v(0.0, 0.9, 0.0));
        bolts.push((bolt(&mut b, foot, k, v(x * 0.5, 1.66, -12.2), Y, true), x, -12.3));
    }

    // ---- the firing box and its line ----
    let py = hull(&st, -9.0).3 + hull(&st, -9.0).2;
    let fb = firing_box(&mut b, top(1), v(0.0, py, -9.0), Z);
    let roof = |z: f32| hull(&st, z).3 + hull(&st, z).2 + 0.1;
    let tx = 0.85f32;
    let t0 = line(&mut b, &[v(0.32, py + 1.0, -9.0), v(tx, roof(-8.8) + 0.1, -8.8), v(tx, roof(-7.1), -7.1)], top(1), v(tx + 0.7, roof(-8.0) + 0.2, -8.0));
    b.join_as(t0, fb, v(0.6, py + 1.6, -9.0), Kind::Plug, Line::Firing);
    let t1 = line(&mut b, &[v(tx, roof(-6.9), -6.9), v(tx, roof(-3.4), -3.4), v(tx, roof(-0.1), -0.1)], top(2), v(tx + 0.7, roof(-5.0) + 0.2, -4.4));
    b.join_as(t0, t1, v(tx, roof(-7.0) + 0.8, -7.0), Kind::Plug, Line::Firing);
    let t2 = line(&mut b, &[v(tx, roof(0.1), 0.1), v(tx, roof(3.4), 3.4), v(tx, roof(3.4) - 0.1, 3.8), v(tx, 0.4, 3.8)], top(4), v(tx + 0.7, roof(2.6) + 0.2, 2.6));
    b.join_as(t1, t2, v(tx, roof(0.0) + 0.8, 0.0), Kind::Plug, Line::Firing);
    // over the shoulders to the legs, and forward to the booms
    for &(k, x, z) in &bolts {
        let bp = b.parts[k].pos;
        if z < -12.0 {
            let y0 = roof(-9.6);
            let w = 1.25 * x;
            // from the box, over the roof edge and down the bow
            let start = if x > 0.0 { v(tx, roof(-9.1) + 0.08, -9.05) } else { v(-0.32, py + 1.0, -9.05) };
            let mut pts = vec![start];
            if x < 0.0 { pts.push(v(-tx, roof(-9.1) + 0.08, -9.05)); }
            pts.push(v(w * 0.7, y0 + 0.03, -9.8));
            pts.push(v(x * 0.62, roof(-11.6) + 0.02, -11.6));
            pts.push(v(x * 0.5, bp.y + 0.1, -11.98));
            let r = line(&mut b, &pts, sk[0][5].unwrap(), v(x * 1.2, roof(-11.0) + 0.5, -11.0));
            if x > 0.0 { b.join_as(r, t0, v(tx, roof(-9.0) + 1.0, -8.95), Kind::Plug, Line::Firing); } else { b.join_as(r, fb, v(-0.6, py + 1.6, -9.0), Kind::Plug, Line::Firing); }
            lead(&mut b, k, r, bp + v(x * 0.3, 0.6, 0.3));
        } else if z < 3.0 {
            let h = hull(&st, z);
            let (rx, ry) = (h.1 * 0.62, h.3 + h.2);
            let zz = z + 0.2;
            let mut pts = vec![v(if x > 0.0 { tx + 0.08 } else { tx - 0.08 }, ry + 0.11, zz), v(x * (rx + 0.06), ry + 0.11, zz), v(x * (h.1 + 0.02), h.3 + h.2 * 0.12 + 0.66, zz)];
            let e = pts[2]; pts[2] = v(e.x, e.y, zz);
            let seg = if z < -3.0 { 2 } else { 4 };
            let sh = sk[seg][if x > 0.0 { 0 } else { 4 }].unwrap();
            let r = line(&mut b, &pts, sh, v(x * (rx + 0.9), ry - 0.2, zz + 0.4));
            let trunk = if z < -3.0 { t1 } else { t2 };
            b.join_as(r, trunk, v(tx, ry + 0.9, zz), Kind::Plug, Line::Firing);
            lead(&mut b, k, r, bp + v(-x * 0.1, 0.6, 0.35));
        }
    }
    // across the stern, behind the shrouds and out to the back legs
    let ty = 0.3f32;
    // the tail has a line and a box of its own: the bow box cannot drop the tail with somebody working on it
    let tz = zs[1];
    let tb = firing_box(&mut b, fr2[1], v(0.0, ya + 0.15, tz), X);
    let feed = line(&mut b, &[v(0.0, ya + 1.15, tz - 0.38), v(0.0, ya + 0.6, tz - 0.55), v(1.5, ya + 0.2, tz - 0.55), v(1.5, ya + 0.2, 4.9), v(1.0, ya + 0.2, 4.5), v(1.0, -0.2, 4.4), v(1.0, -0.2, 3.86)], fr2[0], v(1.5, ya + 0.8, 5.8));
    b.join_as(feed, tb, v(0.0, ya + 1.75, tz - 0.6), Kind::Plug, Line::Firing);
    let cross = line(&mut b, &[v(-1.96, ty, 3.72), v(-1.4, ty, 3.72), v(-1.4, -0.2, 3.72), v(1.4, -0.2, 3.72), v(1.4, ty, 3.72), v(1.96, ty, 3.72)], stern, v(-0.3, 0.3, 3.9));
    b.join_as(cross, feed, v(1.0, 0.4, 4.0), Kind::Plug, Line::Firing);
    for x in [-1.0f32, 1.0] {
        let a = if x > 0.0 { tx + 0.08 } else { tx - 0.08 };
        let r = line(&mut b, &[v(a, ty + 0.1, 3.8), v(x * 1.17, ty + 0.05, 3.74)], stern, v(x * 1.05, ty + 0.4, 3.9));
        b.join_as(r, t2, v(tx, ty + 0.3, 4.5), Kind::Plug, Line::Firing);
        // one drop on each side, past both bolts
        let e = b.run("Firing line", Role::Plain, &[v(x * 1.96, yb2 + 0.22, 3.92), v(x * 1.96, ty, 3.84), v(x * 1.96, ya - 0.22, 3.92)], 0.05, c(0xd8a21c));
        b.parts[e].style = Style::Wire; b.parts[e].mat = Mat::Rubber;
        b.join_as(e, cross, v(x * 2.3, ty, 3.8), Kind::Plug, Line::Firing);
        for &(k, _, y) in tail_bolts.iter().filter(|t| t.1 == x) {
            let up = if y > ty { 1.0f32 } else { -1.0 };
            b.join(e, b.parts[k].param[1] as usize, v(x * 1.96, y - up * 0.3, 4.3));
            lead(&mut b, k, e, v(x * 1.7, y - up * 0.2, 4.4));
        }
        let &(k, _, _) = bolts.iter().find(|q| q.1 == x && q.2 > 5.0).unwrap();
        let bp = b.parts[k].pos;
        let e = line(&mut b, &[v(x * 1.15, ty + 0.13, 3.82), v(x * 1.35, 1.0, 4.9), v(x * 1.9, bp.y + 0.05, 5.35), bp + v(-x * 0.1, 0.0, -0.22)], fr2[0], v(x * 1.2, 1.4, 5.5));
        b.join_as(e, r, v(x * 1.15, ty + 0.6, 4.1), Kind::Plug, Line::Firing);
        lead(&mut b, k, e, bp + v(-x * 0.3, 0.5, -0.4));
    }
    // down the port side to the shots
    let h = hull(&st, 1.7);
    let (rx, ry, wy, bx, by) = (h.1 * 0.62, h.3 + h.2, h.3 + h.2 * 0.12, h.1 * 0.5, h.3 - h.2);
    let sl = line(&mut b, &[v(tx - 0.08, ry + 0.11, 1.7), v(-rx - 0.05, ry + 0.11, 1.7), v(-h.1 - 0.12, wy, 1.7), v(-bx - 0.05, by - 0.07, 1.7), v(-0.33, by - 0.07, 1.7), v(-0.33, -4.1, 1.7)], sk[4][4].unwrap(), v(-2.9, 2.2, 2.2));
    b.join_as(sl, t2, v(tx, ry + 0.9, 1.7), Kind::Plug, Line::Firing);
    b.join(sl, sk[4][3].unwrap(), v(-3.0, -1.0, 2.1));
    lead(&mut b, last, sl, v(-0.5, -4.2, 2.3));
    let il = b.run("Firing line", Role::Plain, &[v(-0.42, by + 0.1, 1.5), v(-0.42, -0.95, 1.5), v(-0.42, -0.95, 0.8), v(-0.42, -0.95, 2.6)], 0.055, c(0xd8a21c));
    b.parts[il].style = Style::Wire; b.parts[il].mat = Mat::Rubber;
    b.join_as(il, sl, v(-0.7, by + 0.35, 1.5), Kind::Plug, Line::Firing);
    b.join(il, belly, v(-0.9, by + 0.5, 1.2));
    for (k, z) in shots.iter().zip([0.9f32, 1.7, 2.5]) { lead(&mut b, *k, il, v(-0.35, -0.4, z)); }
    // the keel has a box of its own, standing on the keel tie in the shot store: nothing cut off the hull can take it away
    let kb = firing_box(&mut b, tie, v(0.0, -1.73, -0.7), X);
    let yk = -2.065f32;
    let k1 = line(&mut b, &[v(0.72, yk, 2.93), v(-0.6, yk, 2.93), v(-0.6, yk, -3.26), v(0.72, yk, -2.93)], rails[0].1, v(-0.8, -1.99, -0.35));
    let kf = line(&mut b, &[v(0.0, -0.72, -1.07), v(0.0, -1.3, -1.2), v(-0.35, -1.7, -1.2), v(-0.35, yk, -1.2), v(-0.49, yk, -1.2)], k1, v(-0.6, -1.7, -1.7));
    b.join_as(kf, kb, v(0.0, -0.1, -1.4), Kind::Plug, Line::Firing);
    let q = b.joints.iter().rposition(|j| j.a == kf && j.b == k1).unwrap();
    b.joints[q].kind = Kind::Plug; b.joints[q].line = Line::Firing;
    let k0 = line(&mut b, &[v(0.72, yk, -3.87), v(-0.6, yk, -3.54), v(-0.6, yk, -6.53), v(0.72, yk, -6.53)], rails[0].0, v(-0.8, -1.7, -5.2));
    b.join_as(k0, k1, v(-0.52, -1.5, -3.4), Kind::Plug, Line::Firing);
    for &(k, x) in &keel { let p = b.parts[k].pos; let run = if p.z < -3.4 { k0 } else { k1 }; lead(&mut b, k, run, v(x * 0.45, -1.8, p.z)); }

    // ---- power ----
    let wt = c(0x1c1d20);
    let bat = b.bx("Battery bank", Style::Battery, Bay::Workshop, Mat::Dark, c(0x46584c), v(-1.15, -1.02, -5.5), v(0.42, 0.6, 0.7));
    b.role(bat, Role::Source);
    b.join(bat, fl1, v(-0.2, -1.4, -5.5));
    let brk = b.bx("Breaker", Style::Breaker, Bay::Workshop, Mat::Paint, c(0xc3992f), v(-1.42, -1.02, -4.3), v(0.18, 0.6, 0.42));
    b.role(brk, Role::Breaker);
    b.join(brk, fl1, v(-1.42, -1.4, -5.3));
    b.join_as(brk, bat, v(-1.35, 0.1, -4.75), Kind::Plug, Line::Power);
    let p0 = b.run("Power run", Role::Wire, &[v(-1.5, -0.36, -4.3), v(-1.9, 1.9, -4.3), v(-1.9, 2.0, -3.52)], 0.07, wt);
    b.join_as(p0, brk, v(-1.5, 0.2, -4.3), Kind::Plug, Line::Power);
    let p1 = b.run("Power run", Role::Wire, &[v(-1.9, 2.0, -3.28), v(-1.9, 2.0, 3.28)], 0.07, wt);
    b.join_as(p1, p0, v(-1.6, 2.3, -3.4), Kind::Plug, Line::Power);
    b.join(p1, f4, v(-1.5, 1.7, 0.4));
    let p2 = b.run("Power run", Role::Wire, &[v(-1.8, 2.02, 3.54), v(-1.25, 2.2, 4.4), v(-1.1, 1.0, 5.3), v(-0.95, 0.2, 6.2)], 0.07, wt);
    b.join_as(p2, p1, v(-1.75, 2.5, 3.9), Kind::Plug, Line::Power);
    b.join_as(p2, pumps[0], v(-0.8, 0.6, 6.2), Kind::Plug, Line::Power);
    let p3 = b.run("Power run", Role::Wire, &[v(-0.8, 0.02, 7.0), v(0.8, 0.02, 7.0)], 0.07, wt);
    for (i, x) in [(0usize, -0.8f32), (1, 0.8)] { b.join_as(p3, pumps[i], v(x, 0.7, 7.0), Kind::Plug, Line::Power); }

    // ---- listening room ----
    for x in [-1.0f32, 1.0] {
        let y0 = -1.4;
        let d = b.bx("Listening desk", Style::Console, Bay::Vault, Mat::Paint, slate, v(x * 0.62, y0 + 0.42, -9.0), v(0.5, 0.42, 0.28));
        b.join(d, fl0, v(x * 0.62, y0 + 0.2, -8.2));
        let q = b.bx("Seat", Style::Seat, Bay::Workshop, Mat::Rubber, dark, v(x * 0.62, y0 + 0.47, -8.0), v(0.3, 0.47, 0.32));
        b.join(q, fl0, v(x * 0.62, y0 + 0.3, -7.3));
        for (i, y) in [0.55f32, 1.25].into_iter().enumerate() {
            let k = b.rod("Drum recorder", Style::Drum, Bay::Vault, Mat::Copper, c(0xa8733c), v(x * 1.7, y, -9.35), v(x * 1.7, y, -8.35), 0.28, 0.28);
            b.join(k, sk[1][if x > 0.0 { 0 } else { 4 }].unwrap(), v(x * 1.2, y + 0.6, -8.8 + i as f32 * 0.2));
        }
    }
    // ---- plant room ----
    let scr = b.bx("Air scrubber", Style::Pump, Bay::Workshop, Mat::Paint, slate, v(1.0, -1.05, -5.7), v(0.42, 0.56, 0.7));
    b.join(scr, fl1, v(0.2, -1.4, -5.6));
    let stove = b.bx("Stove", Style::Locker, Bay::Workshop, Mat::Steel, steel, v(1.2, -1.13, -4.45), v(0.4, 0.5, 0.35));
    b.join(stove, fl1, v(1.2, -1.4, -5.3));
    let wat = b.rod("Water tank", Style::Tank, Bay::Workshop, Mat::Steel, steel, v(1.2, 2.18, -6.5), v(1.2, 2.18, -3.8), 0.4, 0.4);
    b.join(wat, top(2), v(0.4, 2.6, -5.2));
    let bench = b.bx("Drill rack", Style::Crate, Bay::Workshop, Mat::Paint, dark, v(0.36, 2.2, -5.2), v(0.3, 0.38, 1.2));
    b.join(bench, top(2), v(-0.3, 2.65, -5.0));
    // ---- cabin ----
    let y0 = yd + 0.05;
    for (x, z) in [(1.95f32, 2.18), (-1.95, 1.9)] {
        for y in [0.3f32, 1.15] {
            if x < 0.0 && y > 1.0 { continue; }
            let k = b.bx("Bunk", Style::Bunk, Bay::Workshop, Mat::Paint, felt, v(x - if y > 1.0 { 0.35 } else { 0.0 }, y0 + y, z), v(0.42, 0.18, 1.0));
            if y < 1.0 { b.join(k, dk1, v(x * 0.7, y0 + 0.05, z)); } else { b.join(k, stern, v(x * 0.7, y0 + y + 0.4, 3.2)); }
        }
    }
    let lk = b.bx("Locker", Style::Locker, Bay::Workshop, Mat::Paint, slate, v(-2.05, y0 + 0.5, -1.6), v(0.35, 0.5, 0.7));
    b.join(lk, dk0, v(-1.4, y0 + 0.3, -1.6));
    let tab = b.bx("Map table", Style::Table, Bay::Vault, Mat::Wood, timber, v(0.0, y0 + 0.3, 1.1), v(0.5, 0.3, 0.65));
    b.join(tab, dk1, v(0.0, y0 + 0.3, 2.1));
    // ---- shot store ----
    for x in [-1.0f32, 1.0] {
        let bd = if x < 0.0 { rails[0].1 } else { rails[1].1 };
        let k = b.bx("Core rack", Style::Crate, Bay::Vault, Mat::Wood, timber, v(x * 1.62, -0.9, 1.9), v(0.32, 0.6, 1.2));
        let _ = bd;
        let brd = (0..b.parts.len()).find(|&i| b.parts[i].name == "Store board" && b.parts[i].pos.x * x > 0.0 && b.parts[i].pos.z > 0.0).unwrap();
        b.join(k, brd, v(x * 1.0, -1.5, 1.6));
    }
    let _ = store;

    // ---- vents ----
    for (x, z, room, seg, low) in [(1.0f32, -8.4f32, listen, 1usize, true), (-1.0, -5.2, plant, 2, true), (1.0, 2.2, cabin, 4, false), (1.0, 1.9, store, 4, true)] {
        let h = hull(&st, z);
        // middle of the facet, and the way it faces
        let (p, q) = if low { (v(h.1, h.3 + h.2 * 0.12, z), v(h.1 * 0.5, h.3 - h.2, z)) } else { (v(h.1 * 0.62, h.3 + h.2, z), v(h.1, h.3 + h.2 * 0.12, z)) };
        let n = v(q.y - p.y, p.x - q.x, 0.0).norm();
        let n = if n.x < 0.0 { -n } else { n };
        let m = p.lerp(q, 0.5);
        let f = |a: V3| v(a.x * x, a.y, a.z);
        let i = b.rod("Air valve", Style::Valve, Bay::Workshop, Mat::Paint, blue, f(m), f(m + n * 0.34), 0.2, 0.2);
        b.role(i, Role::AirValve);
        b.parts[i].rooms = [room, NOROOM];
        let facet = match (x > 0.0, low) { (true, true) => 1, (false, true) => 3, (true, false) => 0, _ => 4 };
        b.join(i, sk[seg][facet].unwrap(), f(m + n * 0.2) + Z * 0.8);
    }

    // ---- lights ----
    let l = |b: &Builder, r: u8| (b.rooms[r as usize].lo, b.rooms[r as usize].hi);
    let (warm, cold, red_l) = (v(1.0, 0.74, 0.45) * 4.5, v(0.7, 0.85, 1.0) * 3.6, v(1.0, 0.5, 0.25) * 4.0);
    let (lo, hi) = l(&b, listen); b.lamp(w2, v(0.0, 2.0, -7.3), v(0.0, -0.7, -0.7), cold, lo, hi);
    let (lo, hi) = l(&b, plant); b.lamp(w3, v(0.0, 2.3, -3.7), v(0.0, -0.8, -0.6), warm, lo, hi);
    let (lo, hi) = l(&b, cabin); b.lamp(f4, v(0.0, 2.7, 0.0), v(0.0, -1.0, 0.1), warm, lo, hi);
    let (lo, hi) = l(&b, store); b.lamp(dk1, v(0.0, 0.5, 0.6), v(0.0, -1.0, 0.25), red_l, lo, hi); b.lamp(dk0, v(-0.8, 0.5, -1.9), v(0.0, -1.0, 0.0), red_l, lo, hi);
    // pay for what the ship was built to carry and hear with, not for its cable
    for p in &mut b.parts { p.value *= match p.name { "Survey shot" => 3.0, "Range head" => 2.5, "Listening foot" => 1.5, "Ground ear" => 1.5, "Core rack" => 0.7, "Firing line" => 0.15, "Keel rail" => 6.0, "Leg root" => 2.0, _ => 1.0 }; }
    // each box shows a light for every pin on its own line
    for (i, n) in (0..b.parts.len()).filter(|&i| b.parts[i].role == Role::Firing).collect::<Vec<_>>().into_iter().zip([12.0, 4.0, 8.0]) { b.parts[i].param[0] = n; }
    b.finish(5, v(13.0, 7.5, -20.0))
}
