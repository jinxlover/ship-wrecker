//! Paper Heron, a mail courier: a long eight-sided tube with a glazed beak, thin swept wings, engines tucked over the
//! wing roots and a T tail. Two rooms hold air, with an open mail hold behind them.
use super::*;

pub fn build(mut b: Builder) -> Ship {
    let (white, blue, navy, slate, red, ink, steel, wood) = (c(0xb8b6aa), c(0x3f6b8c), c(0x25364a), c(0x4d5762), c(0xa04630), c(0x272b31), c(0x8c939b), c(0x8a6a45));
    let o = round(8);
    let st = [Station(-12.0, 0.4, 0.4, -0.25), Station(-6.9, 1.85, 1.85, 0.0), Station(-3.9, 1.9, 1.9, 0.0), Station(0.2, 1.9, 1.9, 0.0), Station(4.4, 1.9, 1.9, 0.0), Station(11.2, 0.5, 0.5, 0.95)];
    let cockpit = b.room("cockpit", v(-1.25, -1.35, -10.6), v(1.25, 1.35, -6.98), 1.0);
    let lock = b.room("airlock", v(-1.72, -1.72, -6.82), v(1.72, 1.72, -3.98), 1.0);
    let hold = b.room("mail hold", v(-1.76, -1.76, -3.82), v(1.76, 1.76, 4.4), 0.0);

    // frames: nose cap, two walls with doors, two rings and a tail plate
    let way = (-0.64f32, 0.6f32, -1.0f32, 0.9f32);
    let cap = b.bulkhead("Nose cap", st[0], &o, 0.0, 0.16, navy, None);
    let w1 = b.bulkhead("Cockpit bulkhead", st[1], &o, 0.15, 0.16, slate, Some(way));
    let w2 = b.bulkhead("Hold bulkhead", st[2], &o, 0.15, 0.16, slate, Some(way));
    let r3 = b.ring(st[3], &o, 0.15, slate);
    let r4 = b.ring(st[4], &o, 0.15, slate);
    let tail = b.bulkhead("Tail plate", st[5], &o, 0.0, 0.16, navy, None);
    b.parts[cap].rooms = [cockpit, NOROOM];
    b.parts[w1].rooms = [cockpit, lock];
    b.parts[w2].rooms = [lock, hold];
    let fr = [cap, w1, w2, r3, r4, tail];
    let named = |label, name, t| Some(Skin { label, ..skin(name, t).unwrap() });
    // facets run clockwise from the upper right: 1 is the right side, 3 the belly, 5 the left side, 7 the roof
    let sk = b.loft(&st, &o, &fr, &[cockpit, lock, NOROOM, NOROOM, NOROOM], |s, i| match (s, i) {
        (0, 2..=4) => skin("Chin plate", blue),
        (0, _) => glazed("Nose window"),
        (2, 1) | (3, 1) | (3, 5) => None, // loading hatch, wing roots
        (1, 1) => named("MAIL 22", "Side plate", white),
        (2, 5) => named("PAPER HERON", "Side plate", white),
        (1, 5) => named("MAIL 22", "Side plate", white),
        (4, 7) => named("NO STEP", "Tail plate skin", blue),
        (4, 1) | (4, 5) => named("PAPER HERON", "Tail side", white),
        (4, 3) => skin("Tail belly", navy),
        (4, _) => skin("Tail skin", if i == 0 || i == 6 { white } else { blue }),
        (_, 3) => skin("Belly plate", navy),
        (_, 2) | (_, 4) => skin("Lower plate", blue),
        (_, 7) => skin("Roof plate", if s == 1 { red } else { white }),
        _ => skin("Shoulder plate", white),
    });

    // keel and floors
    let keel = b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Paint, ink, v(0.0, -1.38, 0.45), v(0.24, 0.15, 4.1));
    b.parts[keel].anchor = true;
    b.join(r3, keel, v(0.7, -1.0, 0.2));
    b.join(r3, keel, v(-0.7, -1.0, 0.2));
    b.join(r4, keel, v(0.7, -1.0, 4.4));
    let e = [-0.55, 0.55, -1.05, 1.05];
    let fd = b.part("Cockpit floor", Style::Deck, Bay::Press, Mat::Steel, slate, vec![Prim::new(Form::Plate(e), v(1.05, 0.05, 1.2))], v(0.0, -0.95, -8.22), QI);
    b.join(fd, w1, v(0.5, -0.5, -7.4));
    let la = b.bx("Airlock floor", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, -1.12, -5.4), v(1.2, 0.05, 1.38));
    b.join(la, w1, v(0.8, -0.7, -6.4));
    b.join(la, w2, v(0.8, -0.7, -4.4));
    let da = b.bx("Hold floor", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, -1.1, -1.93), v(1.25, 0.05, 1.85));
    b.join(da, w2, v(0.5, -0.6, -3.4));
    b.join(da, r3, v(1.1, -0.6, -0.2));
    let dc = b.bx("Hold floor", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, -1.1, 2.3), v(1.25, 0.05, 1.85));
    b.join(dc, r3, v(-1.1, -0.6, 0.6));
    b.join(dc, r4, v(1.1, -0.6, 4.0));

    // doors and vents
    b.door("Cockpit door", w1, way, 1.0, 1.0, [cockpit, lock], red);
    b.door("Airlock door", w2, way, 1.0, 1.0, [lock, hold], red);
    for (room, k, z) in [(cockpit, sk[0][2].unwrap(), -7.75f32), (lock, sk[1][0].unwrap(), -5.4)] {
        // stand the valve flat on its panel
        let p = &b.parts[k];
        let (n, along) = (p.rot.rot(Y), p.rot.rot(Z));
        let at = p.pos + along * ((z - p.pos.z) / along.z) + n * 0.24;
        let i = b.part("Air valve", Style::Valve, Bay::Workshop, Mat::Paint, c(0x3d7fb5), vec![Prim::new(Form::Box, v(0.22, 0.17, 0.22))], at, Q::frame(along, n));
        b.role(i, Role::AirValve);
        b.parts[i].rooms = [room, NOROOM];
        b.join(i, k, at + along * 1.0 + n * 0.3);
    }

    // cockpit
    let desk = b.bx("Flight desk", Style::Console, Bay::Workshop, Mat::Dark, navy, v(0.0, -0.55, -9.15), v(0.62, 0.34, 0.24));
    b.join(desk, fd, v(0.0, -0.6, -8.6));
    let seat = b.bx("Pilot seat", Style::Seat, Bay::Workshop, Mat::Rubber, ink, v(0.15, -0.4, -8.4), v(0.32, 0.5, 0.34));
    b.join(seat, fd, v(0.15, -0.6, -7.6));
    // airlock
    let l = b.bx("Suit locker", Style::Locker, Bay::Vault, Mat::Paint, blue, v(1.1, -0.27, -5.75), v(0.35, 0.8, 0.6));
    b.join(l, la, v(0.4, -0.9, -5.7));

    // mail hold: racks down the sides, an aisle between them
    let boxes = |l: &[(V3, V3)], m: V3| l.iter().map(|(p, h)| Prim::new(Form::Box, *h).at(*p - m, QI)).collect::<Vec<_>>();
    let rack = |b: &mut Builder, x: f32, z: f32, d: usize| {
        let m = v(x * 1.15, -0.3, z);
        let mut l = vec![];
        for y in [-0.98f32, 0.1] { l.push((v(m.x, y, z), v(0.33, 0.05, 1.35))); }
        for k in [-1.38f32, 0.0, 1.38] { l.push((v(x * 0.86, -0.12, z + k), v(0.04, 0.9, 0.04))); }
        l.push((v(x * 0.86, 0.78, z), v(0.04, 0.04, 1.35)));
        let i = b.part("Mail rack", Style::Frame, Bay::Press, Mat::Steel, steel, boxes(&l, m), m, QI);
        b.join(i, d, v(x * 0.5, -0.8, z - 0.6));
        i
    };
    let ra = rack(&mut b, -1.0, -1.45, da);
    let rb = rack(&mut b, -1.0, 2.3, dc);
    let rc = rack(&mut b, 1.0, 2.3, dc);
    for (r, name, tint, p) in [
        (ra, "Letter crate", red, v(-1.17, 0.5, -2.1)), (ra, "Letter crate", red, v(-1.17, -0.58, -0.8)), (rb, "Letter crate", red, v(-1.17, 0.5, 2.95)),
        (rb, "Parcel crate", wood, v(-1.17, -0.58, 1.65)), (rc, "Parcel crate", wood, v(1.17, -0.58, 2.95)),
    ] {
        let i = b.crate_(name, tint, p, v(0.28, 0.33, 0.52));
        b.label(i, if name == "Letter crate" { "MAIL" } else { "PARCELS" });
        b.join(i, r, v(p.x * 0.25, p.y - 0.25, p.z));
    }
    // the loading door hangs open over the hatch
    let ld = b.bx("Loading door", Style::Skin, Bay::Press, Mat::Paint, red, v(2.72, 0.86, -1.85), v(0.74, 0.06, 1.85));
    b.label(ld, "MAIL ONLY");
    for z in [-3.0f32, -0.7] { b.join(ld, sk[2][0].unwrap(), v(2.2, 1.7, z)); }

    // gull wings: up to the knee, then down to the tip. Chords run fore and aft, so every panel keeps parallel ends.
    const KNEE: f32 = 6.1;
    let at = |x: f32, a: f32, z: f32| {
        let y = if x < KNEE { mix(-0.25, 1.25, (x - 2.08) / (KNEE - 2.08)) } else { mix(1.25, 0.35, (x - KNEE) / (10.68 - KNEE)) };
        v(x, y, mix(a, z, (x - 2.08) / 8.6))
    };
    for s in [1.0f32, -1.0] {
        let m = |p: V3| v(p.x * s, p.y, p.z);
        let root = b.bx("Wing root", Style::Wing, Bay::Press, Mat::Paint, slate, v(s * 1.91, 0.0, 2.3), v(0.15, 0.73, 2.02));
        b.seam(root, r3, v(s * 1.92, 0.05, 0.37), Y, X * s, Z, v(0.36, 0.2, 0.14), Kind::Weld, Line::None, false);
        b.seam(root, r4, v(s * 1.92, -0.5, 4.23), Y, X * s, Z, v(0.24, 0.2, 0.14), Kind::Weld, Line::None, false);
        let spar = b.beam("Wing spar", Style::Beam, Bay::Press, Mat::Steel, steel, m(at(2.1, 2.0, 7.0)), m(at(KNEE - 0.01, 2.0, 7.0)), 0.13, 0.14);
        let outer = b.beam("Outer spar", Style::Beam, Bay::Press, Mat::Steel, steel, m(at(KNEE + 0.01, 2.0, 7.0)), m(at(10.68, 2.0, 7.0)), 0.13, 0.12);
        b.join_as(outer, spar, m(at(KNEE, 2.0, 7.0)) + Y, Kind::Weld, Line::None);
        b.join(spar, root, m(v(2.5, 0.6, 1.4)));
        b.join(spar, root, m(v(2.5, -1.1, 2.6)));
        let (lead, back) = (|x: f32| at(x, 0.35, 6.1), |x: f32| at(x, 4.3, 7.8));
        let (fore, aft) = (|x: f32| at(x, 1.84, 6.84), |x: f32| at(x, 2.16, 7.16));
        for (name, label, tint, x0, x1, front) in [
            ("Wing panel", "", white, 2.08f32, KNEE - 0.01, true), ("Outer wing panel", "MAIL 22", blue, KNEE + 0.01, 10.6, true),
            ("Flap", "NO STEP", white, 2.08, KNEE - 0.01, false), ("Aileron", "", red, KNEE + 0.01, 10.6, false),
        ] {
            let q = if front { [lead(x0), fore(x0), fore(x1), lead(x1)] } else { [aft(x0), back(x0), back(x1), aft(x1)] };
            let q = q.map(|p| m(p) + Y * 0.07);
            let i = b.panel(Skin { label, style: Style::Wing, ..skin(name, tint).unwrap() }, q, Y, 0.14, 0.012);
            b.label(i, label);
            let edge = |x: f32| m(if front { fore(x) } else { aft(x) });
            let sp = if x0 < 3.0 { spar } else { outer };
            b.join(i, sp, edge(mix(x0, x1, 0.3)) + Y * 0.8);
            b.join(i, sp, edge(mix(x0, x1, 0.8)) + Y * 0.8);
        }
        let tip = b.rod("Wing tip", Style::Pod, Bay::Workshop, Mat::Paint, red, m(v(10.82, 0.41, 5.9)), m(v(10.82, 0.41, 8.3)), 0.13, 0.17);
        b.join(tip, outer, m(v(10.7, 1.2, 7.0)));
        // engine over the root
        let e = b.rod("Courier engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(s * 2.66, 0.62, 0.9), v(s * 2.66, 0.62, 5.0), 0.58, 0.58);
        for z in [1.6f32, 3.8] { b.join(e, root, v(s * 2.1, 1.4, z)); }
        let n = b.bell("Engine bell", v(s * 2.66, 0.62, 5.0), v(s * 2.66, 0.62, 6.2), 0.36, 0.6);
        b.join(n, e, v(s * 3.4, 1.2, 5.3));
    }

    // T tail. The fin follows the slope of the tail roof.
    let top = sk[4][7].unwrap();
    let f = |y: f32, z: f32| v(0.08, y - 0.059 * (z - 8.0), z);
    let wing = |name, tint| Skin { style: Style::Wing, ..skin(name, tint).unwrap() };
    let fin = b.panel(Skin { label: "22", ..wing("Tail fin", white) }, [f(1.63, 6.9), f(1.63, 9.9), f(5.1, 11.2), f(5.1, 9.6)], X, 0.16, 0.0);
    b.label(fin, "22");
    b.join(fin, top, v(0.9, 2.2, 7.7));
    b.join(fin, top, v(-0.9, 2.2, 9.3));
    let rud = b.panel(wing("Rudder", red), [f(1.72, 9.94), f(1.72, 11.1), f(5.0, 12.2), f(5.0, 11.2)], X, 0.12, 0.0);
    b.join(rud, fin, v(1.0, 2.6, 10.2));
    b.join(rud, fin, v(-1.0, 4.2, 10.8));
    let pod = b.rod("Tail fairing", Style::Pod, Bay::Workshop, Mat::Paint, navy, v(0.0, 5.15, 9.2), v(0.0, 5.15, 12.5), 0.12, 0.22);
    b.join(pod, fin, v(0.9, 4.9, 10.2));
    for s in [1.0f32, -1.0] {
        let q = [v(s * 0.2, 5.22, 9.9), v(s * 0.2, 5.22, 11.9), v(s * 3.7, 5.22, 12.5), v(s * 3.7, 5.22, 11.5)];
        let i = b.panel(wing("Tailplane", blue), q, Y, 0.14, 0.0);
        b.join(i, pod, v(s * 0.4, 6.0, 10.9));
    }

    // beak and aerial
    let probe = b.rod("Nose probe", Style::Mast, Bay::Workshop, Mat::Steel, steel, v(0.0, -0.25, -12.08), v(0.0, -0.25, -14.2), 0.1, 0.03);
    b.join(probe, cap, v(0.0, 0.3, -12.5));
    let mast = b.rod("Radio mast", Style::Mast, Bay::Workshop, Mat::Steel, steel, v(0.0, 1.9, -1.2), v(0.0, 3.3, -0.7), 0.08, 0.04);
    b.join(mast, sk[2][7].unwrap(), v(0.0, 2.3, -2.0));

    // lights
    let (cool, warm) = (v(0.75, 0.88, 1.0) * 3.5, v(1.0, 0.74, 0.44) * 5.0);
    b.lamp(w1, v(0.0, 1.3, -7.1), v(0.0, -0.8, -0.6), cool, v(-1.5, -1.5, -11.6), v(1.5, 1.6, -6.98));
    b.lamp(w2, v(0.0, 1.4, -4.1), v(0.0, -1.0, -0.4), cool, v(-1.75, -1.75, -6.82), v(1.75, 1.75, -3.98));
    b.lamp(r3, v(0.0, 1.45, -0.05), v(0.0, -1.0, -0.4), warm, v(-1.8, -1.8, -3.82), v(1.8, 1.8, 0.2));
    b.lamp(r4, v(0.0, 1.45, 4.15), v(0.0, -1.0, -0.4), warm, v(-1.8, -1.8, 0.2), v(1.8, 1.8, 7.5));
    b.finish(1, v(10.0, 5.0, 18.0))
}
