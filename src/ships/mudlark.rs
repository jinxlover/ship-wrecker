//! Mudlark, a harbour tug: squat eight-sided hull, raised wheelhouse, two fat engines and an A-frame over an open stern.
use super::*;

pub fn build(mut b: Builder) -> Ship {
    let (ochre, slate, cream, ink, red, teal, steel) = (c(0xb5762a), c(0x4b5563), c(0xb9b09a), c(0x2b2f36), c(0x8c3a26), c(0x2f5f63), c(0x8a9099));
    let o = chamfered(0.55, 0.45);
    let st = [Station(-5.6, 1.35, 1.05, 0.0), Station(-4.0, 2.25, 1.75, 0.0), Station(0.2, 2.25, 1.75, 0.0), Station(4.4, 2.25, 1.75, 0.0)];
    let bow = b.bulkhead("Bow plate", st[0], &o, 0.0, 0.16, ochre, None);
    let mut fr = vec![bow];
    for s in &st[1..] { fr.push(b.ring(*s, &o, 0.15, slate)); }
    let sk = b.loft(&st, &o, &fr, &[], |s, i| match (s, i) {
        (1, 7) => None,
        (0, 1) | (0, 5) => Some(Skin { label: "07", ..skin("Bow panel", ochre).unwrap() }),
        (0, _) => skin("Bow panel", ochre),
        (1, 1) | (1, 5) => Some(Skin { label: "MUDLARK", ..skin("Side plate", ochre).unwrap() }),
        (_, 3) => skin("Belly plate", ink),
        (_, 2) | (_, 4) => skin("Bilge plate", slate),
        (_, 7) => skin("Roof plate", cream),
        (_, 1) | (_, 5) => skin("Side plate", ochre),
        _ => skin("Shoulder plate", cream),
    });
    // keel and decks
    let keel = b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Paint, ink, v(0.0, -1.22, 0.2), v(0.28, 0.16, 4.3));
    b.parts[keel].anchor = true;
    for (k, z) in [(1, -3.7), (2, 0.5), (3, 4.1)] { b.join(fr[k], keel, v(0.7, -0.9, z)); }
    let mut deck = vec![];
    for (k, z) in [(1usize, -1.9f32), (2, 2.3)] {
        let d = b.bx("Deck plate", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, -1.0, z), v(1.62, 0.05, 1.95));
        b.join(d, fr[k], v(1.2, -0.6, z - 1.9));
        b.join(d, fr[k + 1], v(-1.2, -0.6, z + 1.9));
        deck.push(d);
    }
    // wheelhouse
    let boxes = |l: &[(V3, V3)], m: V3| l.iter().map(|(p, h)| Prim::new(Form::Box, *h).at(*p - m, QI)).collect::<Vec<_>>();
    let m = v(0.0, 1.68, -1.9);
    let coam = b.part("Hatch coaming", Style::Deck, Bay::Press, Mat::Paint, cream, boxes(&[
        (v(0.0, 1.68, -3.62), v(1.2, 0.07, 0.36)), (v(0.0, 1.68, -0.42), v(1.2, 0.07, 0.6)), (v(-0.98, 1.68, -2.14), v(0.22, 0.07, 1.1)), (v(0.98, 1.68, -2.14), v(0.22, 0.07, 1.1))], m), m, QI);
    b.join_as(coam, fr[1], v(0.0, 2.2, -4.0), Kind::Weld, Line::None);
    b.join_as(coam, fr[2], v(0.0, 2.2, 0.2), Kind::Weld, Line::None);
    let m = v(0.0, 2.7, -2.1);
    let (zf, zb, y0, y1) = (-3.4f32, -0.8f32, 1.76f32, 3.5f32);
    let mut posts = vec![];
    for x in [-1.12f32, 1.12] { for z in [zf, zb] { posts.push((v(x, (y0 + y1) * 0.5, z), v(0.07, (y1 - y0) * 0.5, 0.07))); } }
    for x in [-1.12f32, 1.12] { posts.push((v(x, y1 - 0.05, m.z), v(0.06, 0.06, 1.3))); posts.push((v(x, y0 + 0.05, m.z), v(0.07, 0.06, 1.3))); }
    for z in [zf, zb] { posts.push((v(0.0, y1 - 0.05, z), v(1.1, 0.06, 0.06))); posts.push((v(0.0, y0 + 0.05, z), v(1.1, 0.06, 0.06))); }
    let cage = b.part("Wheelhouse frame", Style::Frame, Bay::Press, Mat::Steel, slate, boxes(&posts, m), m, QI);
    b.join(cage, coam, v(1.6, 2.0, -3.0));
    b.join(cage, coam, v(-1.6, 2.0, -1.0));
    let wall = |b: &mut Builder, name, glass: bool, p: V3, h: V3, tint, hint: V3| {
        let s = if glass { (Style::Glass, Bay::Vault, Mat::Glass) } else { (Style::Skin, Bay::Press, Mat::Paint) };
        // plates are thin along their own y
        let (r, w) = if h.x < h.z { (Q::axes(-Z, X * p.x.signum(), -Y * p.x.signum()), v(h.z, h.x, h.y)) } else { (Q::axes(X, Z * (p.z - m.z).signum(), -Y * (p.z - m.z).signum()), v(h.x, h.z, h.y)) };
        let i = b.part(name, s.0, s.1, s.2, tint, vec![Prim::new(Form::Plate([-w.x, w.x, -w.x, w.x]), w)], p, r);
        b.join(i, cage, hint);
        i
    };
    let ice = c(0xbfd9e6);
    wall(&mut b, "Wheelhouse window", true, v(0.0, 2.95, zf - 0.1), v(1.1, 0.5, 0.04), ice, v(0.6, 3.7, zf - 0.6));
    wall(&mut b, "Wheelhouse side", false, v(0.0, 2.1, zf - 0.11), v(1.1, 0.33, 0.05), cream, v(-0.6, 2.1, zf - 0.7));
    for x in [-1.0f32, 1.0] {
        wall(&mut b, "Side window", true, v(x * 1.23, 2.95, -2.1), v(0.04, 0.5, 1.2), ice, v(x * 1.9, 3.7, -2.1));
        wall(&mut b, "Wheelhouse side", false, v(x * 1.24, 2.1, -2.1), v(0.05, 0.33, 1.28), cream, v(x * 1.9, 2.0, -2.6));
    }
    let back = wall(&mut b, "Wheelhouse back", false, v(0.0, 2.62, zb + 0.11), v(1.1, 0.84, 0.05), cream, v(0.8, 2.9, zb + 0.7));
    b.label(back, "KEEP CLEAR");
    let roof = b.bx("Wheelhouse roof", Style::Skin, Bay::Press, Mat::Paint, red, v(0.0, 3.57, -2.15), v(1.4, 0.07, 1.55));
    b.join(roof, cage, v(1.7, 3.4, -3.1));
    b.join(roof, cage, v(-1.7, 3.4, -1.2));
    let mast = b.rod("Radio mast", Style::Mast, Bay::Workshop, Mat::Steel, steel, v(0.7, 3.64, -1.3), v(0.7, 5.5, -1.3), 0.09, 0.05);
    b.join(mast, roof, v(1.3, 4.0, -1.0));
    let light = b.rod("Search light", Style::Gauge, Bay::Workshop, Mat::Dark, ink, v(-0.7, 3.95, -3.0), v(-0.7, 3.95, -3.5), 0.26, 0.3);
    b.join(light, roof, v(-0.7, 3.7, -3.9));
    let helm = b.bx("Helm console", Style::Console, Bay::Workshop, Mat::Dark, teal, v(0.0, 2.2, -3.0), v(0.7, 0.45, 0.25));
    b.join(helm, coam, v(0.0, 1.9, -2.3));
    // engines on short pylons
    for (x, f) in [(-1.0f32, 5usize), (1.0, 1)] {
        let sd = sk[2][f].unwrap();
        let py = b.bx("Engine pylon", Style::Pylon, Bay::Press, Mat::Paint, slate, v(x * 2.47, -0.05, 2.3), v(0.22, 0.26, 1.0));
        b.join(py, sd, v(x * 2.5, 0.8, 1.9));
        b.join(py, sd, v(x * 2.5, -0.8, 2.8));
        let e = b.rod("Tug engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(x * 3.5, -0.05, 0.5), v(x * 3.5, -0.05, 4.1), 0.82, 0.82);
        b.join(e, py, v(x * 2.9, 1.2, 2.3));
        let n = b.bell("Engine bell", v(x * 3.5, -0.05, 4.1), v(x * 3.5, -0.05, 5.2), 0.45, 0.76);
        b.join(n, e, v(x * 4.2, 0.8, 4.4));
    }
    // A-frame, winch and deck gear
    let roof2 = sk[2][7].unwrap();
    let mut legs = vec![];
    for x in [-1.0f32, 1.0] {
        let l = b.beam("Crane leg", Style::Truss, Bay::Workshop, Mat::Paint, ochre, v(x * 1.0, 1.75, 2.9), v(x * 0.45, 4.6, 4.9), 0.13, 0.13);
        b.join(l, roof2, v(x * 1.5, 2.1, 2.5));
        legs.push(l);
    }
    let head = b.bx("Crane head", Style::Beam, Bay::Workshop, Mat::Paint, ochre, v(0.0, 4.78, 5.0), v(0.75, 0.2, 0.3));
    b.join(head, legs[0], v(-0.9, 4.5, 4.4));
    b.join(head, legs[1], v(0.9, 4.5, 4.4));
    let win = b.rod("Winch", Style::Winch, Bay::Workshop, Mat::Steel, steel, v(-0.55, 2.12, 1.4), v(0.55, 2.12, 1.4), 0.36, 0.36);
    b.join(win, roof2, v(0.0, 2.0, 0.6));
    // push bumper
    for x in [-0.72f32, 0.72] {
        let k = b.bx("Push knee", Style::Fender, Bay::Press, Mat::Rubber, ink, v(x, 0.0, -6.02), v(0.26, 0.95, 0.34));
        b.join(k, bow, v(x * 1.9, 0.2, -5.8));
    }
    let bar = b.rod("Bumper bar", Style::Fender, Bay::Press, Mat::Rubber, ink, v(-1.5, 0.45, -6.5), v(1.5, 0.45, -6.5), 0.17, 0.17);
    let knee = b.parts.iter().position(|p| p.name == "Push knee").unwrap();
    b.join(bar, knee, v(-0.72, 1.0, -6.6));
    b.join(bar, knee + 1, v(0.72, 1.0, -6.6));
    // below deck
    let k1 = b.crate_("Tool crate", teal, v(-0.95, -0.45, -2.6), v(0.55, 0.5, 0.6));
    b.join(k1, deck[0], v(-0.2, -0.7, -2.6));
    b.label(k1, "TOOLS");
    let k2 = b.bx("Rope locker", Style::Locker, Bay::Vault, Mat::Paint, red, v(1.0, -0.45, 2.9), v(0.45, 0.5, 0.65));
    b.join(k2, deck[1], v(0.3, -0.7, 2.9));
    let gen = b.bx("Gen set", Style::Pump, Bay::Workshop, Mat::Paint, teal, v(-0.95, -0.4, 2.2), v(0.5, 0.55, 0.85));
    b.join(gen, deck[1], v(-0.2, -0.7, 2.2));
    let bunk = b.bx("Crew bunk", Style::Bunk, Bay::Workshop, Mat::Dark, slate, v(1.05, -0.6, -1.4), v(0.42, 0.35, 0.95));
    b.join(bunk, deck[0], v(0.3, -0.7, -1.4));
    // lights
    let (warm, lo, hi) = (v(1.0, 0.72, 0.42) * 5.0, v(-2.1, -1.7, -4.0), v(2.1, 1.7, 0.2));
    b.lamp(fr[2], v(0.0, 1.3, -0.1), v(0.0, -1.0, -0.3), warm, lo, hi);
    b.lamp(fr[3], v(0.0, 1.3, 4.1), v(0.0, -1.0, -0.3), warm, v(-2.1, -1.7, 0.2), v(2.1, 1.7, 4.8));
    b.lamp(cage, v(0.0, 3.35, -2.1), v(0.0, -1.0, 0.0), v(0.7, 0.85, 1.0) * 3.0, v(-1.2, 1.7, -3.5), v(1.2, 3.5, -0.7));
    b.finish(0, v(5.6, 2.9, 13.0))
}
