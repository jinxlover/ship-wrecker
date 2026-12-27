//! Cloud Ladle, a gas skimmer: a wide shovel mouth, a narrow box hull behind it, and a refinery standing on the roof.
use super::*;
use crate::acid::SPOUT;

/// Some sides of a ring frame as one part, so a frame wider than a bay comes away in pieces.
fn rim(b: &mut Builder, name: &'static str, st: Station, o: &Outline, sides: &[usize], tint: V3) -> usize {
    let (n, d, w, c0) = (o.len(), 0.12, 0.14, v(0.0, st.3, st.0));
    let prims = sides.iter().map(|&i| {
        let (p, q) = (st.p(o[i], 0.15) - c0, st.p(o[(i + 1) % n], 0.15) - c0);
        let (m, x) = ((p + q) * 0.5, (q - p).norm());
        let y = Z.cross(x);
        let y = if y.dot(m) < 0.0 { -y } else { y };
        Prim::new(Form::Box, v((q - p).len() * 0.5 - 0.02, d, w)).at(m - y * d, Q::axes(y.cross(Z), y, Z))
    }).collect::<Vec<_>>();
    // the part sits at the middle of its own steel, not at the middle of the mouth
    let mid = prims.iter().fold(ZERO, |a, p: &Prim| a + p.pos) * (1.0 / prims.len() as f32);
    let prims = prims.into_iter().map(|mut p| { p.pos -= mid; p }).collect();
    b.part(name, Style::Frame, Bay::Press, Mat::Steel, tint, prims, c0 + mid, QI)
}
/// The hull outline part way between two stations.
fn between(a: Station, b: Station, z: f32) -> Station { let t = (z - a.0) / (b.0 - a.0); Station(z, mix(a.1, b.1, t), mix(a.2, b.2, t), mix(a.3, b.3, t)) }

/// A length of acid pipe. `run` is 0 for the feed ("top") and 1 for the drain ("bottom"); `n` is how far the air has to push to reach it.
fn acid(b: &mut Builder, run: usize, n: f32, pts: &[V3], tint: V3, label: &'static str) -> usize {
    let i = b.run("Acid pipe", Role::Acid, pts, 0.12, tint);
    b.parts[i].param = [run as f32, n, 0.0, 0.0];
    b.parts[i].content = 1.0;
    b.label(i, label);
    i
}
/// Join two ends of acid pipe. The splash guard's slot faces the point `aim`, as near as the pipe allows.
fn flange(b: &mut Builder, x: usize, y: usize, at: V3, along: V3, aim: V3) { let slot = (aim - at).off(along).norm(); b.seam(x, y, at, along.cross(slot), slot, along, v(0.24, 0.2, 0.14), Kind::Collar, Line::Acid, false); }
/// A ring round a pipe of radius `r` where it meets the next thing, square to the pipe.
fn ring(b: &mut Builder, x: usize, y: usize, at: V3, along: V3, r: f32, line: Line) {
    let out = [v(at.x.signum(), 0.0, 0.0), Y, X].into_iter().map(|o| o.off(along)).find(|o| o.len() > 0.5).unwrap().norm();
    // thin on a valve, so its body stays in reach of the hand
    let thick = if [x, y].iter().any(|&i| b.parts[i].style == Style::Valve) { 0.07 } else { 0.14 };
    b.seam(x, y, at, along.cross(out), out, along, v(r.max(0.12) + 0.12, r.max(0.12) + 0.08, thick), Kind::Collar, line, false);
}
/// A ring on the open end of a pipe, halfway across the gap to what it is joined to. `last` picks the end.
fn cap(b: &mut Builder, pipe: usize, last: bool, to: usize, line: Line) {
    let p = &b.parts[pipe];
    let q = if last { p.prims.last().unwrap() } else { &p.prims[0] };
    let d = p.rot.rot(q.rot.rot(Z)) * if last { 1.0 } else { -1.0 };
    let (tip, r) = (p.pos + p.rot.rot(q.pos) + d * q.half.z, q.half.x);
    let gap = b.parts[to].sdf(tip).0;
    ring(b, pipe, to, tip + d * (gap * 0.5).clamp(-0.1, 0.1), d, r, line);
}
/// A blind stub on a pipe at `p`, still full, whose seal lasts `secs`. Its spout faces the point `at`; `hang` is the way the stub hangs off the pipe.
fn dead_leg(b: &mut Builder, pipe: usize, p: V3, at: V3, hang: V3, tint: V3, secs: f32) {
    let (mut j, mut ax) = (p + hang * 0.19, hang);
    for _ in 0..4 { ax = hang.off((at - j).norm()).norm(); j = p + ax * 0.19; }
    let slot = (at - j).norm();
    let i = b.rod("Dead leg", Style::Trap, Bay::Workshop, Mat::Steel, tint, j + ax * 0.07, j + ax * 0.66, 0.15, 0.15);
    b.parts[i].role = Role::Trap;
    b.parts[i].content = 1.0;
    b.parts[i].param[2] = secs;
    let (o, r) = (b.parts[i].pos, b.parts[i].rot);
    let half = (SPOUT - 0.12) * 0.5;
    b.parts[i].prims.push(Prim::new(Form::Cone(0.085, 0.13), v(0.13, 0.13, half)).at(r.inv(j + slot * (0.12 + half) + ax * 0.075 - o), r.conj().mul(Q::frame(slot, ax))));
    flange(b, i, pipe, j, ax, at);
}

pub fn build(mut b: Builder) -> Ship {
    let (sour, slop, pale, blue, soda) = (c(0xb59a2a), c(0x6d6a34), c(0xb9b7a2), c(0x2f6fb0), c(0xd9d6c8));
    let (ochre, soot, cream, primer, dark, steel, red, scour) = (c(0xa8762f), c(0x3b3731), c(0xbdb298), c(0x5d6257), c(0x26282a), c(0x8b9094), c(0xa33a2a), c(0x76706a));
    let o = chamfered(0.62, 0.55);
    let (lip, gullet, throat) = (Station(-13.0, 5.5, 3.2, -0.5), Station(-9.8, 3.9, 2.8, -0.25), Station(-6.6, 2.3, 2.3, 0.0));
    let st = [throat, Station(-2.2, 2.3, 2.3, 0.0), Station(2.4, 2.3, 2.3, 0.0), Station(3.7, 2.3, 2.9, 0.6), Station(7.0, 2.3, 2.9, 0.6)];
    // the pump room comes first, because its air is what blows the acid pipes clear; the rest was left open to space
    let pump = b.room("pump room", v(-2.16, -2.16, -2.13), v(2.16, 2.16, 2.33), 1.0);
    let wash = b.room("wash room", v(-2.16, -2.16, -6.5), v(2.16, 2.16, -2.27), 0.0);
    let ctrl = b.room("control room", v(-2.16, -2.16, 2.47), v(2.16, 3.36, 6.92), 0.0);

    // ---- hull ----
    let (d2, d3, d4, d6) = ((-0.7f32, 0.62f32, -0.6f32, 1.25f32), (-0.7f32, 0.62f32, -0.6f32, 1.25f32), (0.7f32, 0.62f32, 0.42f32, 1.95f32), (-0.7f32, 0.65f32, 1.45f32, 2.95f32));
    let w2 = b.bulkhead("Throat bulkhead", st[0], &o, 0.0, 0.16, scour, Some(d2));
    let w3 = b.bulkhead("Bulkhead", st[1], &o, 0.15, 0.14, primer, Some(d3));
    let w4 = b.bulkhead("Bulkhead", st[2], &o, 0.04, 0.14, primer, Some(d4));
    let f5 = b.ring(st[3], &o, 0.15, primer);
    let stern = b.bulkhead("Stern plate", st[4], &o, 0.0, 0.16, soot, Some(d6));
    let fr = [w2, w3, w4, f5, stern];
    let p = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });
    let sk = b.loft(&st, &o, &fr, &[wash, pump, ctrl, ctrl], |s, i| match (s, i) {
        (2, 7) | (2, 0) | (2, 6) => glazed("Plant window"),
        (3, 1) | (3, 5) => p("Side plate", ochre, "DF 14"),
        (_, 3) => skin("Belly plate", soot),
        (_, 2) | (_, 4) => skin("Bilge plate", soot),
        (_, 7) => skin("Roof plate", primer),
        (_, 1) | (_, 5) => skin("Side plate", ochre),
        _ => skin("Shoulder plate", primer),
    });
    b.parts[w2].rooms = [wash, NOROOM];
    b.parts[w3].rooms = [wash, pump];
    b.parts[w4].rooms = [pump, ctrl];
    b.parts[stern].rooms = [ctrl, NOROOM];
    b.door("Throat door", w2, d2, 1.0, 1.0, [wash, NOROOM], ochre);
    b.door("Pump room door", w3, d3, 1.0, 1.0, [wash, pump], ochre);
    b.door("Control door", w4, d4, -1.0, -1.0, [pump, ctrl], ochre);
    let sd = b.door("Stern door", stern, d6, 1.0, 1.0, [ctrl, NOROOM], ochre);
    b.label(sd, "WAY OUT");

    // ---- keel and decks ----
    let kb = |b: &mut Builder, z0: f32, z1: f32| b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Paint, dark, v(0.0, -1.8, (z0 + z1) * 0.5), v(0.28, 0.17, (z1 - z0) * 0.5));
    let k0 = kb(&mut b, -6.5, -2.29);
    // the catalyst bed lies in a box: a floor on the keel, and skirts that hang from the pump room deck, so its clamps can only be reached from above
    let k1 = b.part("Keel beam", Style::Beam, Bay::Press, Mat::Paint, dark, vec![Prim::new(Form::Box, v(0.28, 0.17, 2.21)), Prim::new(Form::Plate([-1.43, 1.43, -1.43, 1.43]), v(1.43, 0.03, 2.19)).at(v(0.0, -0.17, 0.0), QI)], v(0.0, -1.8, 0.1), QI);
    let keel = kb(&mut b, 2.49, 6.9);
    // the yard grips every length of keel, so what is left stays put when the hull comes apart in the middle
    for k in [k0, k1, keel] { b.parts[k].anchor = true; }
    for (k, f, z, s) in [(k0, w2, -5.9, 1.0f32), (k0, w3, -2.9, -1.0), (k1, w3, -1.5, 1.0), (k1, w4, 1.7, -1.0), (keel, w4, 3.1, 1.0), (keel, stern, 6.3, -1.0)] { b.join(k, f, v(0.95 * s, -1.8, z)); }
    let fl = -0.65f32;
    let cd = 0.4f32;
    let mut deck = vec![];
    for (y, z0, z1, fa, fb) in [(fl, -6.5f32, -2.29f32, w2, w3), (fl, -2.11, 2.31, w3, w4)] {
        let mut prims = vec![Prim::new(Form::Box, v(1.9, 0.05, (z1 - z0) * 0.5))];
        if fa == w3 { for x in [-1.465f32, 1.465] { prims.push(Prim::new(Form::Box, v(0.025, 0.635, 2.19)).at(v(x, -0.665, 0.0), QI)); } }
        let d = b.part("Deck plate", Style::Deck, Bay::Press, Mat::Steel, primer, prims, v(0.0, y - 0.05, (z0 + z1) * 0.5), QI);
        for x in [-1.0f32, 1.0] { b.join(d, fa, v(1.3 * x, y + 0.7, z0 + 0.7)); b.join(d, fb, v(1.3 * x, y + 0.7, z1 - 0.7)); }
        deck.push(d);
    }
    // the control deck starts a metre aft of the door, so you float up past its edge
    let d = b.bx("Deck plate", Style::Deck, Bay::Press, Mat::Steel, primer, v(0.0, cd - 0.05, 5.22), v(1.9, 0.05, 1.7));
    for x in [-1.0f32, 1.0] {
        b.join(d, stern, v(1.3 * x, cd + 0.7, 6.3));
        let post = b.bx("Deck post", Style::Beam, Bay::Press, Mat::Steel, steel, v(1.5 * x, -0.65, 3.7), v(0.1, 0.94, 0.1));
        b.join(post, f5, v(1.2 * x, -1.3, 4.4));
        b.join(post, d, v(1.1 * x, 0.1, 3.4));
    }
    deck.push(d);

    // ---- mouth: frames in four parts, two pairs of long beams, plates ----
    let sides = [vec![7usize], vec![3], vec![0, 1, 2], vec![4, 5, 6]];
    let names = ["Lip beam", "Lip beam", "Lip cheek", "Lip cheek"];
    let inner = ["Mouth frame"; 4];
    let mut rims = vec![];
    for (s, nm) in [(lip, names), (gullet, inner)] {
        let r: Vec<usize> = sides.iter().zip(nm).map(|(f, n)| rim(&mut b, n, s, &o, f, if s.0 < -12.0 { soot } else { scour })).collect();
        for (beam, y) in [(r[0], 1.0f32), (r[1], -1.0)] { for (cheek, x) in [(r[2], 1.0f32), (r[3], -1.0)] {
            let k = s.p((o[0].0 * x, y), 0.3);
            b.join(beam, cheek, v(k.x * 0.94, s.3 + (k.y - s.3) * 0.72, s.0 + 0.1));
        } }
        rims.push(r);
    }
    let of = |facet: usize| match facet { 7 => 0usize, 3 => 1, 0..=2 => 2, _ => 3 };
    let mouth = [lip, gullet, throat];
    let mut mk = vec![vec![usize::MAX; 8]; 2];
    for s in 0..2 { for i in 0..8 {
        let hood = s == 1 && i == 7;
        let (a, z) = (mouth[s], if hood { between(gullet, throat, -8.35) } else { mouth[s + 1] });
        let j = (i + 1) % 8;
        let q = [a.p(o[i], 0.0), a.p(o[j], 0.0), z.p(o[j], 0.0), z.p(o[i], 0.0)];
        let mid = (q[0] + q[1] + q[2] + q[3]) * 0.25;
        let out = mid - v(0.0, (a.3 + z.3) * 0.5, mid.z);
        let d = match (s, i) {
            (1, 7) => skin("Hood plate", primer),
            (0, 1) | (0, 5) => p("Cheek plate", ochre, "CLOUD LADLE"),
            (_, 1) | (_, 5) => p("Cheek plate", ochre, "DUNMARROW FUEL"),
            (_, 2..=4) => skin("Mouth floor plate", soot),
            _ => skin("Mouth roof plate", primer),
        }.unwrap();
        let k = b.panel(d, q, out, 0.14, 0.018);
        b.parts[k].label = d.label;
        b.parts[k].param = [s as f32, i as f32, 0.0, 0.0];
        mk[s][i] = k;
        let r = b.parts[k].rot;
        let (x, y, zz) = (r.rot(X), r.rot(Y), r.rot(Z));
        for (e, g) in [(0usize, -1.0f32), (1, 1.0)] {
            if hood && e == 1 { continue; }
            let (m, w) = if e == 0 { ((q[0] + q[1]) * 0.5, (q[1] - q[0]).len() * 0.5) } else { ((q[3] + q[2]) * 0.5, (q[2] - q[3]).len() * 0.5) };
            let f = match s + e { 0 => rims[0][of(i)], 1 => rims[1][of(i)], _ => w2 };
            // wide plates take two clamps an end
            for u in if w > 1.3 { vec![-0.55f32, 0.55] } else { vec![0.0] } {
                b.seam(k, f, m + x * (w * u) - zz * (g * 0.2) - y * 0.07, x, y, zz, v((w - 0.12).clamp(0.12, 0.38), 0.15, 0.13), Kind::Weld, Line::None, false);
            }
        }
    } }
    let mut chin = vec![];
    let mut jaw = vec![];
    for x in [-1.0f32, 1.0] {
        let k = b.beam("Chin beam", Style::Beam, Bay::Press, Mat::Steel, scour, v(x * 1.2, -1.75, -6.7), v(x * 1.2, -3.13, -12.86), 0.13, 0.16);
        b.join(k, w2, v(x * 0.8, -1.2, -7.1));
        b.join(k, rims[1][1], v(x * 0.7, -2.2, -9.8));
        b.join(k, rims[0][1], v(x * 0.7, -2.7, -12.7));
        chin.push(k);
        let k = b.beam("Cheek beam", Style::Beam, Bay::Press, Mat::Steel, scour, v(x * 1.83, -0.1, -6.7), v(x * 4.9, -0.4, -12.86), 0.13, 0.16);
        b.join(k, w2, v(x * 1.4, 0.4, -7.1));
        b.join(k, rims[1][if x > 0.0 { 2 } else { 3 }], v(x * 3.0, 0.4, -9.6));
        b.join(k, rims[0][if x > 0.0 { 2 } else { 3 }], v(x * 4.4, 0.2, -12.6));
        jaw.push(k);
    }
    // a hardened scoop edge runs ahead of the lower lip
    let edge = b.panel(Skin { style: Style::Deck, mat: Mat::Steel, ..skin("Scoop edge", scour).unwrap() }, [v(-3.3, -3.36, -13.16), v(3.3, -3.36, -13.16), v(2.7, -3.62, -14.5), v(-2.7, -3.62, -14.5)], -Y, 0.16, 0.0);
    for x in [-2.0f32, 2.0] { b.join_as(edge, rims[0][1], v(x, -3.0, -13.6), Kind::Weld, Line::None); }
    for (x, j) in [(-1.0f32, 0usize), (1.0, 1)] {
        let vane = b.bx("Guide vane", Style::Wing, Bay::Press, Mat::Steel, scour, v(x * 1.6, -0.26, -9.8), v(0.06, 2.38, 0.62));
        b.join(vane, rims[1][0], v(x * 1.0, 1.7, -9.4));
        b.join(vane, rims[1][1], v(x * 2.2, -2.2, -9.4));
        let g = b.bx("Grit screen", Style::Tray, Bay::Workshop, Mat::Rust, scour, v(x * 1.55, -0.12, -8.0), v(0.76, 1.74, 0.06));
        b.join(g, chin[j], v(x * 1.2, -1.6, -8.5));
        b.join(g, jaw[j], v(x * 2.0, 0.4, -8.5));
    }

    // ---- brow: a slope that keeps the wind off the wash towers ----
    let cross = b.beam("Brow beam", Style::Truss, Bay::Press, Mat::Paint, soot, v(-2.35, 5.2, -8.95), v(2.35, 5.2, -8.95), 0.16, 0.16);
    let mut brow = vec![];
    for x in [-1.0f32, 1.0] {
        let q = [v(x * 0.02, 2.86, -12.95), v(x * 3.3, 2.86, -12.95), v(x * 2.45, 5.6, -8.75), v(x * 0.02, 5.6, -8.75)];
        let k = b.panel(skin("Brow plate", soot).unwrap(), q, v(0.0, 1.0, -0.7), 0.14, 0.018);
        for u in [0.9f32, 2.5] { b.join_as(k, rims[0][0], v(x * u, 3.0, -13.3), Kind::Weld, Line::None); }
        b.join(k, cross, v(x * 1.3, 4.9, -8.6));
        let s = b.beam("Brow strut", Style::Truss, Bay::Press, Mat::Paint, soot, v(x * 1.9, 2.72, -10.15), v(x * 1.9, 5.05, -9.05), 0.13, 0.13);
        b.join(s, mk[0][7], v(x * 1.4, 2.8, -10.4));
        b.join(s, cross, v(x * 1.4, 4.9, -8.8));
        brow.push(k);
    }

    let (sx, sz) = (-0.6f32, 0.1f32);
    // ---- gas path on the roof: ducts, two wash towers, compressor ----
    let mut towers = vec![];
    for (x, z, top) in [(-0.95f32, -4.9f32, 5.5f32), (0.95, -3.5, 5.0)] {
        let foot = b.bx("Tower foot", Style::Pylon, Bay::Press, Mat::Steel, soot, v(x, 2.47, z), v(0.47, 0.16, 0.62));
        for s in [-1.0f32, 1.0] { b.join(foot, sk[0][7].unwrap(), v(x, 2.5, z + s * 1.0)); }
        let (y0, k) = (2.65f32, (top + 2.65) * 0.5);
        let ring = |r: f32, y: f32, h: f32| Prim::new(Form::Cone(r, r), v(r, r, h)).at(v(0.0, 0.0, y - k), QI);
        let t = b.part("Wash tower", Style::Tank, Bay::Workshop, Mat::Steel, cream, vec![ring(0.7, k, (top - y0) * 0.5), ring(0.95, mix(y0, top, 0.62), 0.05), Prim::new(Form::Cone(0.7, 0.34), v(0.7, 0.7, 0.14)).at(v(0.0, 0.0, top + 0.14 - k), QI)], v(x, k, z), Q::frame(Y, Z));
        for s in [-1.0f32, 1.0] { b.join(t, foot, v(x + s * 0.8, 2.6, z)); }
        let d = b.run("Gas duct", Role::Plain, &[v(x, 1.45, -7.24), v(x, 3.2, -7.24), v(x, 3.2, z - 0.98)], 0.5, scour);
        cap(&mut b, d, true, t, Line::None);
        b.join(d, w2, v(x, 1.7, -6.3));
        b.label(t, if x < 0.0 { "ACID BOTTOM" } else { "ACID TOP" });
        b.parts[t].role = Role::Vat;
        b.parts[t].content = 1.0;
        towers.push(t);
    }
    let comp = b.part("Compressor", Style::Pump, Bay::Workshop, Mat::Paint, ochre, vec![Prim::new(Form::Box, v(0.46, 0.5, 0.75))], v(0.95, 2.81, 0.1), QI);
    for s in [-1.0f32, 1.0] { b.join(comp, sk[1][7].unwrap(), v(0.9, 2.4, 0.1 + s * 1.2)); }
    let g1 = b.run("Gas pipe", Role::Plain, &[v(-0.95, 5.97, -4.9), v(-0.95, 6.35, -4.9), v(0.95, 6.35, -3.5), v(0.95, 5.47, -3.5)], 0.24, scour);
    cap(&mut b, g1, false, towers[0], Line::None);
    cap(&mut b, g1, true, towers[1], Line::None);
    let g2 = b.run("Gas pipe", Role::Plain, &[v(0.95, 4.6, -2.62), v(0.95, 4.6, -0.25), v(0.95, 3.58, -0.25)], 0.24, scour);
    cap(&mut b, g2, false, towers[1], Line::None);
    cap(&mut b, g2, true, comp, Line::None);

    // ---- splitter: a cold column full of mixed fuel ----
    let up = Q::frame(Y, Z);
    let skirt = b.part("Splitter skirt", Style::Pylon, Bay::Press, Mat::Paint, soot, vec![Prim::new(Form::Box, v(0.6, 0.6, 0.6))], v(sx, 2.93, sz), QI);
    for s in [-1.0f32, 1.0] { b.join(skirt, sk[1][7].unwrap(), v(sx - 0.2, 2.4, sz + s * 1.0)); }
    let col = b.part("Splitter", Style::Tank, Bay::Workshop, Mat::Steel, cream, vec![Prim::new(Form::Cone(0.62, 0.62), v(0.62, 0.62, 1.9)), Prim::new(Form::Cone(0.86, 0.86), v(0.86, 0.86, 0.05)).at(v(0.0, 0.0, -0.4), QI), Prim::new(Form::Cone(0.86, 0.86), v(0.86, 0.86, 0.05)).at(v(0.0, 0.0, 1.3), QI)], v(sx, 5.45, sz), up);
    b.role(col, Role::Tank);
    b.label(col, "FUEL 3");
    for s in [-1.0f32, 1.0] { b.join(col, skirt, v(sx + s * 0.8, 3.5, sz - 0.3)); }
    let head = b.part("Splitter head", Style::Tank, Bay::Workshop, Mat::Steel, ochre, vec![Prim::new(Form::Cone(0.62, 0.3), v(0.62, 0.62, 0.4))], v(sx, 7.77, sz), up);
    b.join(head, col, v(sx + 0.9, 7.4, sz));
    b.join(head, col, v(sx - 0.9, 7.4, sz));
    let g3 = b.run("Gas pipe", Role::Plain, &[v(0.85, 3.56, 0.45), v(0.85, 4.15, 0.45), v(0.13, 4.15, 0.25)], 0.17, scour);
    cap(&mut b, g3, false, comp, Line::None);
    cap(&mut b, g3, true, col, Line::None);
    let vent = b.rod("Vent stack", Style::Mast, Bay::Workshop, Mat::Steel, steel, v(1.0, 2.32, 1.95), v(1.0, 6.4, 1.95), 0.17, 0.13);
    b.join(vent, sk[1][7].unwrap(), v(1.4, 2.4, 1.6));

    // ---- acid drums on the flanks: fresh to starboard, used to port ----
    let mut drums = vec![];
    for (x, z, name, tint, label, plate) in [(1.0f32, -4.6f32, "Acid drum", sour, "ACID", sk[0][1]), (-1.0, 4.6, "Slop drum", slop, "USED ACID", sk[3][5])] {
        let d = b.rod(name, Style::Tank, Bay::Workshop, Mat::Paint, tint, v(x * 3.1, -0.6, z - 1.3), v(x * 3.1, -0.6, z + 1.3), 0.55, 0.55);
        b.parts[d].role = Role::Vat;
        b.parts[d].content = 1.0;
        b.label(d, label);
        let base = v(x * 2.42, -0.6, z);
        let bx = |p: V3, h: V3| Prim::new(Form::Box, h).at(v(p.x * x, p.y, z) - base, QI);
        let k = b.part("Drum saddle", Style::Pylon, Bay::Press, Mat::Steel, soot, vec![bx(v(2.42, -0.85, 0.0), v(0.11, 0.5, 0.4)), bx(v(3.1, -1.27, 0.0), v(0.57, 0.11, 0.4))], base, QI);
        for s in [-1.0f32, 1.0] { b.join(k, plate.unwrap(), v(x * 2.5, -0.55, z + s * 0.75)); }
        for s in [-1.0f32, 1.0] { b.join(d, k, v(x * 3.1, -1.25, z + s * 0.75)); }
        drums.push(d);
    }
    let breather = b.run("Vent pipe", Role::Plain, &[v(-3.1, 0.13, 5.4), v(-3.1, 0.9, 5.4), v(-2.46, 1.3, 5.4), v(-2.46, 2.05, 5.4)], 0.1, steel);
    cap(&mut b, breather, false, drums[1], Line::None);
    b.join(breather, sk[3][5].unwrap(), v(-2.4, 1.8, 5.0));

    // ---- blow levers, air main, spare flask ----
    let lever = |b: &mut Builder, run: f32, x: f32, label, stub: &[V3], tower: usize| {
        let i = b.bx("Blow lever", Style::Lever, Bay::Workshop, Mat::Paint, sour, v(x, 2.64, -2.75), v(0.28, 0.31, 0.23));
        b.parts[i].rot = Q::axis(Y, std::f32::consts::PI); // handles aft, where the player comes from
        b.parts[i].role = Role::Lever;
        b.parts[i].on = true;
        b.parts[i].param = [run, -1.0, 0.0, 0.0];
        b.label(i, label);
        b.join(i, sk[0][7].unwrap(), v(x, 2.4, -2.4));
        let p = b.run("Drum outlet", Role::Plain, stub, 0.12, sour);
        cap(b, p, false, tower, Line::None);
        cap(b, p, true, i, Line::None);
        i
    };
    let l0 = lever(&mut b, 0.0, -0.1, "TOP", &[v(0.07, 2.95, -3.5), v(-0.1, 2.95, -3.5), v(-0.1, 2.75, -3.17)], towers[1]);
    let l1 = lever(&mut b, 1.0, -0.95, "BOTTOM", &[v(-0.95, 2.95, -4.02), v(-0.95, 2.75, -3.17)], towers[0]);
    let link = b.run("Air main", Role::Plain, &[v(-0.47, 2.55, -2.75), v(-0.58, 2.55, -2.75)], 0.1, blue);
    cap(&mut b, link, false, l0, Line::None);
    cap(&mut b, link, true, l1, Line::None);
    let cock = b.bx("Air main cock", Style::Pump, Bay::Workshop, Mat::Paint, blue, v(-1.05, 2.56, -1.35), v(0.24, 0.24, 0.24));
    b.join(cock, sk[1][7].unwrap(), v(-1.05, 2.4, -0.95));
    let main = b.run("Air main", Role::Plain, &[v(-1.13, 2.5, -1.68), v(-1.13, 2.5, -2.43)], 0.1, blue);
    cap(&mut b, main, false, cock, Line::None);
    cap(&mut b, main, true, l1, Line::None);
    let flask = b.rod("Spare air flask", Style::Tank, Bay::Workshop, Mat::Paint, blue, v(0.25, 2.59, -1.35), v(1.4, 2.59, -1.35), 0.27, 0.27);
    b.parts[flask].role = Role::Flask;
    b.parts[flask].content = 1.0;
    b.label(flask, "AIR");
    b.join(flask, sk[1][7].unwrap(), v(0.8, 2.4, -1.7));
    let tie = b.run("Air main", Role::Plain, &[v(0.12, 2.59, -1.35), v(-0.68, 2.59, -1.35)], 0.1, blue);
    cap(&mut b, tie, false, flask, Line::None);
    cap(&mut b, tie, true, cock, Line::None);
    let bleed = b.rod("Air valve", Style::Valve, Bay::Workshop, Mat::Paint, blue, v(-0.9, 2.3, 2.05), v(-0.9, 2.66, 2.05), 0.22, 0.22);
    b.parts[bleed].role = Role::AirValve;
    b.parts[bleed].rooms = [pump, NOROOM];
    b.join(bleed, sk[1][7].unwrap(), v(-0.4, 2.5, 2.05));

    // ---- feed run: tower 2, over the roof, wash pump, acid drum, tower heads ----
    let p0 = acid(&mut b, 0, 0.0, &[v(-0.1, 2.75, -2.33), v(-0.1, 2.75, -2.1), v(1.9, 2.75, -2.1), v(2.76, 1.95, -2.5), v(2.76, 1.37, -2.75)], pale, "ACID TOP");
    flange(&mut b, p0, l0, v(-0.1, 2.75, -2.44), Z, v(-2.0, 2.7, -2.44));
    let r0 = acid(&mut b, 0, 1.0, &[v(0.1, 3.05, -2.1), v(0.1, 5.0, -2.1)], pale, "ACID TOP");
    flange(&mut b, r0, p0, v(0.1, 2.94, -2.1), Y, v(0.95, 2.94, -0.4));
    let r1 = acid(&mut b, 0, 2.0, &[v(0.1, 5.18, -2.1), v(0.1, 5.4, -2.1), v(-0.95, 5.1, -2.9), v(-0.95, 5.1, -4.01)], pale, "ACID TOP");
    flange(&mut b, r1, r0, v(0.1, 5.09, -2.1), Y, v(sx, 5.09, sz));
    flange(&mut b, r1, towers[0], v(-0.95, 5.1, -4.12), Z, v(-0.05, 5.98, -4.12));
    let wp = b.bx("Wash pump", Style::Pump, Bay::Workshop, Mat::Paint, sour, v(2.76, 0.75, -2.75), v(0.42, 0.43, 0.42));
    b.parts[wp].role = Role::Acid;
    b.parts[wp].param = [0.0, 1.0, 0.0, 0.0];
    b.parts[wp].content = 1.0;
    for z in [-3.3f32, -2.4] { b.join(wp, sk[0][1].unwrap(), v(2.4, 0.4, z)); }
    flange(&mut b, p0, wp, v(2.76, 1.26, -2.75), Y, v(4.0, 1.26, 0.1));
    let p1 = acid(&mut b, 0, 2.0, &[v(2.95, 0.13, -2.6), v(2.95, -0.6, -2.6), v(3.1, -0.6, -3.11)], pale, "ACID TOP");
    flange(&mut b, p1, wp, v(2.95, 0.24, -2.6), Y, v(4.0, 0.24, 0.1));
    flange(&mut b, p1, drums[0], v(3.1, -0.6, -3.22), Z, v(9.0, -0.6, -3.22));
    let p2 = acid(&mut b, 0, 2.0, &[v(2.85, 0.75, -3.36), v(2.85, 0.75, -4.2), v(2.4, 2.2, -4.2), v(2.2, 2.65, -3.5), v(2.2, 2.82, -3.5)], pale, "ACID TOP");
    flange(&mut b, p2, wp, v(2.85, 0.75, -3.25), Z, v(1.2, 3.4, -3.25));
    let p3 = acid(&mut b, 0, 3.0, &[v(2.2, 3.0, -3.5), v(2.2, 4.7, -3.5), v(1.84, 4.7, -3.5)], pale, "ACID TOP");
    flange(&mut b, p3, p2, v(2.2, 2.91, -3.5), Y, v(0.95, 2.91, -3.5));
    flange(&mut b, p3, towers[1], v(1.73, 4.7, -3.5), X, v(1.73, 4.7, 9.0));

    // ---- drain run: tower 1, down the port shoulder, along the flank under the fuel hoop, slop drum ----
    let q0 = acid(&mut b, 1, 0.0, &[v(-1.42, 2.75, -2.75), v(-1.75, 2.7, -2.75), v(-2.62, 1.7, -2.75), v(-2.62, 1.35, -2.75)], pale, "ACID BOTTOM");
    flange(&mut b, q0, l1, v(-1.31, 2.75, -2.75), X, v(-1.31, 3.0, -4.9));
    let q1 = acid(&mut b, 1, 1.0, &[v(-2.62, 1.17, -2.75), v(-2.62, 0.95, -2.6), v(-2.62, 0.95, -0.2)], pale, "ACID BOTTOM");
    flange(&mut b, q1, q0, v(-2.62, 1.26, -2.75), Y, v(-4.0, 1.26, 0.1));
    let q2 = acid(&mut b, 1, 2.0, &[v(-2.62, 0.95, -0.02), v(-2.62, 0.95, 2.9)], pale, "ACID BOTTOM");
    flange(&mut b, q2, q1, v(-2.62, 0.95, -0.11), Z, v(-4.0, 0.72, -0.11));
    let q3 = acid(&mut b, 1, 3.0, &[v(-2.62, 0.95, 3.08), v(-2.62, 0.95, 3.9), v(-3.1, 0.6, 4.2), v(-3.1, 0.14, 4.2)], pale, "ACID BOTTOM");
    flange(&mut b, q3, q2, v(-2.62, 0.95, 2.99), Z, v(-2.0, 2.3, 2.99));
    flange(&mut b, q3, drums[1], v(-3.1, 0.03, 4.2), Y, v(-3.1, 0.03, 9.0));
    for (l, k, z) in [(q1, sk[1][5], -1.4f32), (q2, sk[1][5], 1.9), (q3, sk[2][5], 3.4)] {
        let q = b.bx("Pipe bracket", Style::Beam, Bay::Press, Mat::Steel, soot, v(-2.405, 0.95, z), v(0.09, 0.1, 0.13));
        b.join(q, k.unwrap(), v(-2.35, 0.45, z));
        b.join(l, q, v(-2.7, 1.45, z));
    }

    // ---- dead legs: blind ends that the air cannot clear ----
    let drain = b.run("Drain pipe", Role::Plain, &[v(1.4, 0.36, -5.6), v(1.4, 1.3, -5.6), v(1.4, 1.3, -4.4), v(1.4, 0.36, -4.4)], 0.12, pale);
    let waste = b.run("Drain pipe", Role::Plain, &[v(-1.4, 0.99, 1.5), v(-1.4, 1.5, 1.5), v(-1.4, 1.5, -1.8)], 0.12, pale);
    for (pipe, p, at, hang, secs) in [
        (p0, v(0.6, 2.75, -2.1), v(0.95, 3.1, -0.4), Y, 420.0f32),
        (p0, v(2.33, 2.35, -2.3), v(4.0, 0.5, 0.1), v(0.7, 0.7, 0.0), 180.0),
        (drums[0], v(3.53, -0.6, -5.5), v(3.54, -0.95, -8.6), X, 300.0),
        (towers[1], v(1.36, 3.5, -3.09), v(0.95, 3.0, -0.4), v(1.0, 0.0, 1.0), 540.0),
        (towers[0], v(-1.53, 3.7, -4.9), v(-0.75, 4.6, 0.1), -X, 660.0),
        (q1, v(-2.62, 0.95, -1.7), v(-4.0, 0.9, 0.1), Y, 600.0),
        (q2, v(-2.62, 0.95, 2.3), v(-3.2, 2.07, 1.42), -X, 390.0),
        (drums[1], v(-3.53, -0.6, 5.6), v(-1.2, -0.1, 9.6), -X, 780.0),
        (q3, v(-2.62, 0.95, 3.7), v(-2.05, 2.55, 3.0), -X, 860.0),
        (drain, v(1.4, 1.3, -5.0), v(-0.7, 0.4, -6.4), -X, 900.0),
        (waste, v(-1.4, 1.5, -0.9), v(1.35, 0.0, -1.0), Y, 720.0),
    ] { dead_leg(&mut b, pipe, p, at, hang.norm(), pale, secs); }

    // ---- pump room bilge: the dearest vessel on the ship, under the deck, with two full legs beside its clamps ----
    let bed = b.rod("Catalyst bed", Style::Tank, Bay::Vault, Mat::Steel, cream, v(-0.1, -1.2, -1.75), v(-0.1, -1.2, 1.95), 0.4, 0.4);
    b.label(bed, "CATALYST");
    for z in [-0.9f32, 1.1] { b.join(bed, k1, v(0.8, -1.55, z)); }
    let wash_line = b.run("Drain pipe", Role::Plain, &[v(0.95, -1.66, -2.08), v(0.95, -1.66, 2.28)], 0.12, pale);
    b.join(wash_line, w3, v(1.3, -1.5, -1.95));
    b.join(wash_line, w4, v(1.3, -1.5, 2.15));
    for (z, secs) in [(-1.55f32, 1020.0f32), (1.78, 1080.0)] { dead_leg(&mut b, wash_line, v(0.95, -1.66, z), v(-0.1, -1.2, z), Y, pale, secs); }

    // ---- soda drums, within reach of the pipes ----
    for (x, y, z, k) in [(1.0f32, 0.3f32, -5.6f32, sk[0][1]), (-1.0, 0.1, -5.6, sk[0][5]), (1.0, -0.6, 1.8, sk[1][1]), (-1.0, -0.6, 1.8, sk[1][5])] {
        let r = b.bx("Soda rack", Style::Pylon, Bay::Press, Mat::Steel, soot, v(x * 2.76, y, z), v(0.44, 0.09, 0.34));
        for s in [-1.0f32, 1.0] { b.join(r, k.unwrap(), v(x * 2.4, y + 0.1, z + s * 0.6)); }
        let d = b.rod("Soda drum", Style::Soda, Bay::Vault, Mat::Paint, soda, v(x * 2.8, y + 0.11, z), v(x * 2.8, y + 0.91, z), 0.32, 0.32);
        b.role(d, Role::Soda);
        b.label(d, "SODA");
        b.join(d, r, v(x * 3.3, y + 0.2, z));
    }

    // ---- two fuel spheres low on the flanks ----
    let mut valves = vec![];
    for (x, f) in [(-1.0f32, 5usize), (1.0, 1)] {
        let side = sk[1][f].unwrap();
        // a pad on the plate, a knee and an arm under the sphere
        let base = v(x * 2.42, -1.2, 0.1);
        let bx = |p: V3, h: V3| Prim::new(Form::Box, h).at(v(p.x * x, p.y, p.z) - base, QI);
        let s = b.part("Sphere saddle", Style::Pylon, Bay::Press, Mat::Steel, soot, vec![bx(v(2.42, -1.25, 0.1), v(0.11, 1.15, 0.55)), bx(v(3.4, -2.5, 0.1), v(1.09, 0.12, 0.4))], base, QI);
        for (y, z) in [(0.2f32, 0.1f32), (-0.4, -0.9), (-0.4, 1.1)] { b.join(s, side, v(x * 2.5, y, z)); }
        let t = b.ball("Fuel sphere", Style::Tank, Bay::Workshop, Mat::Steel, cream, v(x * 4.0, -0.92, 0.1), v(1.45, 1.45, 1.45));
        b.role(t, Role::Tank);
        b.join(t, s, v(x * 3.7, -2.5, -0.8));
        b.join(t, s, v(x * 3.7, -2.5, 1.0));
        let vl = b.rod("Fuel valve", Style::Valve, Bay::Workshop, Mat::Paint, red, v(x * 4.0, 0.52, 0.1), v(x * 4.0, 0.92, 0.1), 0.24, 0.24);
        b.role(vl, Role::FuelValve);
        ring(&mut b, vl, t, v(x * 4.0, 0.53, 0.1), Y, 0.2, Line::Fuel);
        b.label(vl, if x < 0.0 { "FUEL 1" } else { "FUEL 2" });
        valves.push(vl);
    }
    let vs = b.rod("Fuel valve", Style::Valve, Bay::Workshop, Mat::Paint, red, v(sx, 4.15, sz + 0.62), v(sx, 4.15, sz + 1.02), 0.24, 0.24);
    b.role(vs, Role::FuelValve);
    b.label(vs, "FUEL 3");
    ring(&mut b, vs, col, v(sx, 4.15, sz + 0.63), Z, 0.2, Line::Fuel);

    // ---- fuel hoop over the hull, one leg down the starboard flank ----
    let hz = 1.42f32;
    let r = 0.11f32;
    let hs = b.run("Fuel line", Role::FuelLine, &[v(4.0, 0.99, 0.1), v(4.0, 1.35, hz), v(2.45, 2.75, hz), v(0.12, 2.75, hz)], r, red);
    let hp = b.run("Fuel line", Role::FuelLine, &[v(-4.0, 0.99, 0.1), v(-4.0, 1.35, hz), v(-2.45, 2.75, hz), v(-0.12, 2.75, hz)], r, red);
    cap(&mut b, hs, false, valves[1], Line::Fuel);
    cap(&mut b, hp, false, valves[0], Line::Fuel);
    cap(&mut b, hs, true, hp, Line::Fuel);
    let drop = b.run("Fuel line", Role::FuelLine, &[v(sx, 4.15, sz + 1.09), v(sx, 4.15, hz), v(sx, 2.94, hz)], r, red);
    cap(&mut b, drop, false, vs, Line::Fuel);
    cap(&mut b, drop, true, hp, Line::Fuel);
    let leg = b.run("Fuel line", Role::FuelLine, &[v(3.05, 2.1, hz + 0.2), v(2.75, 1.55, 2.0), v(2.75, 1.55, 4.7)], r, red);
    cap(&mut b, leg, false, hs, Line::Fuel);
    let tail = b.run("Fuel line", Role::FuelLine, &[v(2.75, 1.55, 4.88), v(2.75, 1.55, 7.35), v(0.9, 0.55, 7.6), v(0.9, 0.55, 7.83)], r, red);
    cap(&mut b, tail, false, leg, Line::Fuel);
    for (l, t) in [(hp, "FUEL 1"), (hs, "FUEL 2"), (drop, "FUEL 3"), (leg, "FUEL 4"), (tail, "FUEL 4")] { b.label(l, t); }
    let port = b.bx("Purge port", Style::Pump, Bay::Workshop, Mat::Paint, red, v(2.68, 0.98, 2.0), v(0.36, 0.38, 0.32));
    b.role(port, Role::Purge);
    b.label(port, "PURGE");
    b.join(port, sk[1][1].unwrap(), v(2.6, 0.4, 2.0));
    ring(&mut b, leg, port, v(2.75, 1.4, 2.0), Y, 0.11, Line::Fuel);
    for (l, k, p) in [(hs, sk[1][7], v(1.25, 2.5, hz)), (hp, sk[1][7], v(-1.25, 2.5, hz)), (leg, sk[3][1], v(2.5, 1.3, 4.2)), (tail, sk[3][1], v(2.5, 1.3, 6.3))] {
        // stand-off clips, steel to steel
        let at = if p.y > 2.0 { v(p.x, 2.47, p.z) } else { v(p.x.signum() * 2.47, 1.55, p.z) };
        let h = if p.y > 2.0 { v(0.1, 0.155, 0.13) } else { v(0.155, 0.1, 0.13) };
        let q = b.bx("Pipe bracket", Style::Beam, Bay::Press, Mat::Steel, soot, at, h);
        b.join(q, k.unwrap(), at + if p.y > 2.0 { v(0.0, -0.05, 0.5) } else { v(-0.05, -0.5, 0.0) });
        b.join(l, q, at + if p.y > 2.0 { v(0.0, 0.3, -0.5) } else { v(0.3, 0.5, 0.0) });
    }

    // ---- stern: one big engine under the way out ----
    let ey = -0.1f32;
    let mount = b.part("Engine mount", Style::Pylon, Bay::Press, Mat::Paint, soot, vec![Prim::new(Form::Box, v(1.5, 0.35, 0.4)), Prim::new(Form::Box, v(0.35, 1.0, 0.4))], v(0.0, ey, 7.5), QI);
    for p in [v(1.3, 0.5, 7.4), v(-1.3, 0.5, 7.4), v(0.6, -0.9, 7.4), v(-0.6, -0.9, 7.4)] { b.join(mount, stern, p); }
    let eng = b.rod("Skimmer engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(0.0, ey, 7.92), v(0.0, ey, 11.9), 1.25, 1.25);
    for p in [v(1.3, 0.7, 7.7), v(-1.3, 0.7, 7.7), v(0.6, -1.1, 7.7)] { b.join(eng, mount, p); }
    cap(&mut b, tail, true, eng, Line::Fuel);
    let bell = b.bell("Engine bell", v(0.0, ey, 11.92), v(0.0, ey, 14.2), 0.8, 1.65);
    b.join(bell, eng, v(1.4, ey, 12.2));
    b.join(bell, eng, v(-1.4, ey, 12.2));
    for (x, f) in [(-1.0f32, 4usize), (1.0, 2)] {
        // the bilge slopes, and the fin stands square to it
        let n = v(x * 1.305, -0.87, 0.0).norm();
        let fin = b.part("Trim fin", Style::Wing, Bay::Press, Mat::Paint, ochre, vec![Prim::new(Form::Plate([-1.25, 1.25, -0.35, 1.25]), v(1.25, 0.08, 0.95))], v(x * 1.865, -1.65, 5.4) + n * 0.97, Q::axes(Z, n.cross(Z), n));
        for z in [4.7f32, 6.1] { b.join(fin, sk[3][f].unwrap(), v(x * 1.865, -1.65, z) + n * 0.2 + v(0.0, 0.5, 0.0)); }
        let (a, m) = (v(-x * 0.447, 0.0, 0.894), v(x * 0.894, 0.0, 0.447));
        let pod = b.part("Bow thruster", Style::Pod, Bay::Workshop, Mat::Dark, dark, vec![Prim::new(Form::Box, v(0.26, 0.3, 0.5))], v(x * 4.7, -1.55, -11.4) + m * 0.27, Q::axes(m, a.cross(m), a));
        b.join(pod, mk[0][if x > 0.0 { 1 } else { 5 }], v(x * 4.8, -0.9, -11.4));
    }

    // reads the catch on its way in; the leg on the acid drum points at it
    let (a, m) = (v(-0.447, 0.0, 0.894), v(0.894, 0.0, 0.447));
    let meter = b.part("Catch meter", Style::Meter, Bay::Vault, Mat::Paint, cream, vec![Prim::new(Form::Box, v(0.24, 0.32, 0.34))], v(3.3, -0.95, -8.6) + m * 0.27, Q::axes(m, a.cross(m), a));
    for s in [-1.0f32, 1.0] { b.join(meter, mk[1][1], v(3.5, -0.95, -8.6) + a * s * 0.6); }

    // ---- wash room ----
    let sd = b.rod("Soda drum", Style::Soda, Bay::Vault, Mat::Paint, soda, v(1.5, fl + 0.02, -3.0), v(1.5, fl + 0.82, -3.0), 0.32, 0.32);
    b.role(sd, Role::Soda);
    b.label(sd, "SODA");
    b.join(sd, deck[0], v(0.9, fl + 0.2, -3.0));
    let bench = b.bx("Sample bench", Style::Table, Bay::Vault, Mat::Steel, steel, v(-1.72, fl + 0.45, -4.4), v(0.26, 0.45, 0.8));
    b.join(bench, deck[0], v(-1.2, fl + 0.3, -4.4));
    let sump = b.rod("Sump", Style::Tank, Bay::Workshop, Mat::Steel, scour, v(0.0, -1.2, -5.7), v(0.0, -1.2, -3.0), 0.42, 0.42);
    b.parts[sump].role = Role::Vat;
    b.parts[sump].content = 1.0;
    b.label(sump, "ACID");
    for z in [-5.0f32, -3.7] { b.join(sump, k0, v(0.8, -1.55, z)); }
    for z in [-5.6f32, -4.4] {
        let q = b.bx("Drain pump", Style::Pump, Bay::Workshop, Mat::Paint, sour, v(1.4, fl + 0.44, z), v(0.42, 0.43, 0.42));
        b.join(q, deck[0], v(0.6, fl + 0.3, z));
        cap(&mut b, drain, z > -5.0, q, Line::None);
    }

    // ---- pump room ----
    let fp = b.bx("Fuel pump", Style::Pump, Bay::Workshop, Mat::Paint, red, v(1.35, fl + 0.5, -1.0), v(0.45, 0.48, 0.5));
    b.join(fp, deck[1], v(0.6, fl + 0.3, -1.0));
    let motor = b.rod("Drive motor", Style::Pump, Bay::Workshop, Mat::Paint, ochre, v(1.35, fl + 0.47, -0.45), v(1.35, fl + 0.47, 0.75), 0.4, 0.4);
    b.join(motor, deck[1], v(0.7, fl + 0.3, 0.3));
    b.join(motor, fp, v(0.7, fl + 0.7, -0.48));
    let hop = b.rod("Salt hopper", Style::Tank, Bay::Workshop, Mat::Steel, steel, v(-1.4, fl + 0.02, 1.5), v(-1.4, fl + 1.5, 1.5), 0.3, 0.5);
    b.join(hop, deck[1], v(-0.8, fl + 0.2, 1.5));
    cap(&mut b, waste, false, hop, Line::None);
    b.join(waste, w3, v(-1.4, 1.9, -1.9));
    for y in [0.32f32, 0.96] {
        let k = b.crate_("Catalyst crate", ochre, v(-1.45, fl + y, 0.0), v(0.36, 0.31, 0.5));
        if y < 0.5 { b.join(k, deck[1], v(-0.8, fl + 0.3, 0.0)); } else { b.join(k, k - 1, v(-0.8, fl + 0.64, 0.0)); }
    }

    // ---- control room ----
    for x in [-1.0f32, 1.0] {
        let k = b.bx("Plant desk", Style::Console, Bay::Workshop, Mat::Dark, primer, v(x * 1.1, cd + 0.5, 4.3), v(0.42, 0.49, 0.5));
        b.join(k, deck[2], v(x * 0.3, cd + 0.3, 4.3));
        let s = b.bx("Seat", Style::Seat, Bay::Workshop, Mat::Dark, dark, v(x * 1.05, cd + 0.45, 5.35), v(0.3, 0.44, 0.32));
        b.join(s, deck[2], v(x * 0.4, cd + 0.3, 5.35));
    }
    let lk = b.bx("Tag locker", Style::Locker, Bay::Vault, Mat::Paint, ochre, v(1.4, cd + 0.85, 6.4), v(0.42, 0.84, 0.34));
    b.join(lk, deck[2], v(0.7, cd + 0.3, 6.4));
    let case = b.crate_("Dive samples", cream, v(-1.45, cd + 0.3, 6.45), v(0.36, 0.29, 0.36));
    b.join(case, deck[2], v(-0.8, cd + 0.3, 6.45));
    for x in [-1.0f32, 1.0] {
        let t = b.rod("Water tank", Style::Tank, Bay::Workshop, Mat::Steel, steel, v(x * 0.62, -1.22, 4.4), v(x * 0.62, -1.22, 6.86), 0.42, 0.42);
        b.join(t, stern, v(x * 0.9, -0.6, 6.7));
        b.join(t, keel, v(x * 1.0, -1.75, 5.2));
    }

    // ---- lights ----
    let (warm, cold, sick) = (v(1.0, 0.74, 0.45) * 4.5, v(0.72, 0.87, 1.0) * 4.0, v(0.85, 1.0, 0.62) * 3.6);
    let l = |b: &Builder, r: u8| (b.rooms[r as usize].lo, b.rooms[r as usize].hi);
    let (lo, hi) = l(&b, wash);
    b.lamp(w2, v(0.9, 1.9, -6.4), v(-0.3, -1.0, 0.6), sick, lo, hi);
    b.lamp(w3, v(-0.9, 1.9, -2.4), v(0.3, -1.0, -0.6), sick, lo, hi);
    let (lo, hi) = l(&b, pump);
    b.lamp(w3, v(0.9, 1.9, -2.0), v(-0.3, -1.0, 0.6), warm, lo, hi);
    b.lamp(w4, v(-0.9, 1.9, 2.2), v(0.3, -1.0, -0.6), warm, lo, hi);
    let (lo, hi) = l(&b, ctrl);
    b.lamp(f5, v(-0.9, 3.0, 3.8), v(0.8, -0.9, 0.7), cold, lo, hi);
    b.lamp(stern, v(1.0, 3.0, 6.8), v(-0.8, -0.9, -0.7), cold, lo, hi);
    let (lo, hi) = (v(-5.4, -3.8, -13.2), v(5.4, 2.8, -6.6));
    b.lamp(rims[1][2], v(3.2, 1.2, -9.6), v(-0.6, -0.5, -0.5), warm * 1.6, lo, hi);
    b.lamp(rims[1][3], v(-3.2, 1.2, -9.6), v(0.6, -0.5, 0.4), warm * 1.6, lo, hi);
    for (i, k) in [(bed, 6.0f32), (meter, 4.0)] { b.parts[i].value *= k; }
    b.finish(6, v(13.5, 5.5, -25.0))
}
