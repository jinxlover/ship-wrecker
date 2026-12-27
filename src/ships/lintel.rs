//! Standing Lintel, the station builder: two unequal arms with a gap between them, a tall portal over their roots,
//! a wide fabrication hall, a crew tower on one shoulder and three engines abreast.
//! The design, its numbers and its reviews are in `docs/ships/standing-lintel.md`.
use super::*;

/// What each piece of steel weighs, in kilograms. The bay sets the mass of everything else.
const STEEL: [(&str, f32); 40] = [
    ("Keeper", 600.0), ("Station node", 500.0), ("Unfinished section", 700.0), ("Shutter plate", 900.0), ("Crossbeam", 420.0), ("Jig beam", 190.0),
    ("Splice plate", 85.0), ("Stock girder", 380.0), ("Jig cradle", 240.0), ("Rack post", 120.0), ("Wear rail", 160.0), ("Assembly jig", 460.0),
    ("Plate stack", 620.0), ("Bar stock", 300.0), ("Keel beam", 640.0), ("Arm girder", 680.0), ("Deck plate", 560.0),
    ("Walkway", 240.0), ("Mess floor", 320.0), ("Cab floor", 250.0), ("Magnet bed", 260.0), ("Magnet hanger", 110.0), ("Magnet cover", 260.0), ("Crane rail", 180.0),
    ("Portal hoist", 140.0), ("Hoist rail", 190.0), ("Hoist trolley", 80.0), ("Sling rail", 60.0), ("Lifting hook", 45.0), ("Crane hook", 240.0), ("Hoist rope", 28.0), ("Chain bin", 150.0),
    ("Tool locker", 120.0), ("Contractor engine", 1200.0), ("Braking jet", 190.0), ("Drained tank", 420.0), ("Water tank", 120.0),
    ("Water pipe", 25.0), ("Galley", 70.0), ("Radio mast", 20.0),
];

/// Move everything made since `p0` / `j0`. Hulls are lofted on the centre line and carried to their place.
fn shift(b: &mut Builder, p0: usize, j0: usize, d: V3) {
    for p in &mut b.parts[p0..] { p.pos += d; }
    for j in &mut b.joints[j0..] { j.pos += d; }
}
/// A wall across the hull with any number of holes: left, right, sill and head of each.
#[allow(clippy::too_many_arguments)]
fn wall(b: &mut Builder, name: &'static str, st: Station, o: &Outline, inset: f32, th: f32, tint: V3, holes: &[(f32, f32, f32, f32)]) -> usize {
    let (hw, hh) = (st.1 - inset, st.2 - inset);
    let mut ys: Vec<f32> = o.iter().map(|p| p.1 * hh).collect();
    for h in holes { ys.push(h.2 - st.3); ys.push(h.3 - st.3); }
    ys.sort_by(f32::total_cmp);
    ys.dedup_by(|a, b| (*a - *b).abs() < 0.02);
    let q = Q::axes(X, -Z, Y);
    let mut prims = vec![];
    for y in ys.windows(2) {
        let (y0, y1, e) = (y[0], y[1], 1e-4);
        let (w0, w1, m) = (width(o, y0 / hh + e) * hw, width(o, y1 / hh - e) * hw, (y0 + y1) * 0.5);
        let mut cuts: Vec<(f32, f32)> = holes.iter().filter(|h| m > h.2 - st.3 && m < h.3 - st.3).map(|h| (h.0, h.1)).collect();
        cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut left = (-w0, -w1);
        cuts.push((f32::NAN, 0.0));
        for (x0, x1) in cuts {
            let right = if x0.is_nan() { (w0, w1) } else { (x0, x0) };
            let c = (left.0 + right.0 + left.1 + right.1) * 0.25;
            let e = [left.0 - c, right.0 - c, left.1 - c, right.1 - c];
            let hx = e.iter().fold(0.0f32, |a, b| a.max(b.abs()));
            if hx > 0.03 { prims.push(Prim::new(Form::Plate(e), v(hx, th * 0.5, (y1 - y0) * 0.5)).at(v(c, m, 0.0), q)); }
            left = (x1, x1);
        }
    }
    b.part(name, Style::Bulkhead, Bay::Press, Mat::Paint, tint, prims, v(0.0, st.3, st.0), QI)
}
fn slab(h: V3, at: V3) -> Prim { Prim::new(Form::Box, h).at(at, QI) }
fn bar(a: V3, b: V3, r: f32) -> Prim { Prim::new(Form::Cone(r, r), v(r, r, (b - a).len() * 0.5)).at((a + b) * 0.5, Q::frame(b - a, Y)) }

pub fn build(mut b: Builder) -> Ship {
    // three contracts' worth of paint, then what is under it
    let (teal, brick, cream, grey, ochre, steel, dark, copper) = (c(0x64827e), c(0x86452f), c(0xb3a684), c(0x6f746f), c(0xb07c22), c(0x858b90), c(0x34373a), c(0x9a5f3a));
    // which contract a panel was last painted for
    let coat = |k: usize| [teal, teal, cream, teal, brick, teal, teal, brick, cream, teal, teal][k % 11];
    let tag = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });

    // ---- fabrication hall: flat roof and floor in three strips, cut corners, tapering aft ----
    let ho: Outline = vec![(0.31, 1.0), (0.93, 1.0), (1.0, 0.5), (1.0, -0.5), (0.93, -1.0), (0.31, -1.0), (-0.31, -1.0), (-0.93, -1.0), (-1.0, -0.5), (-1.0, 0.5), (-0.93, 1.0), (-0.31, 1.0)];
    let hs = [Station(-1.0, 7.2, 2.7, 0.0), Station(3.0, 7.2, 2.7, 0.0), Station(7.0, 4.6, 2.7, 0.0)];
    let way = (-0.35f32, 1.05f32, -1.8f32, 0.55f32);
    let front = wall(&mut b, "Hall front", hs[0], &ho, 0.0, 0.18, cream, &[(-2.9, 2.9, -1.8, 1.9), (-6.3, -4.9, -1.0, 1.0), (4.9, 6.3, -1.0, 1.0)]);
    let mid = b.ring(hs[1], &ho, 0.15, grey);
    let back = wall(&mut b, "Hall rear wall", hs[2], &ho, 0.0, 0.16, cream, &[way]);
    let hall = b.loft(&hs, &ho, &[front, mid, back], &[], |s, i| match (s, i) {
        (_, 5) => skin("Belly plate", coat(s + 5)),
        (_, 4) | (_, 6) => skin("Belly plate", coat(s * 3 + i)),
        (_, 3) | (_, 7) => skin("Bilge plate", coat(s * 2 + i)),
        (1, 2) | (1, 8) => tag("Side plate", teal, "STANDING LINTEL"),
        (_, 2) | (_, 8) => skin("Side plate", coat(i)),
        (0, 11) => tag("Roof plate", cream, "NO STEP"),
        (_, 0) | (_, 10) | (_, 11) => skin("Roof plate", coat(s + i)),
        _ => skin("Shoulder plate", coat(s * 5 + i)),
    });

    // ---- aft hull: switch room and machine room ----
    let ao = chamfered(0.7, 0.6);
    let az = [Station(7.28, 3.2, 2.6, 0.0), Station(11.0, 3.2, 2.6, 0.0), Station(15.0, 3.2, 2.6, 0.0)];
    let a0 = b.ring(az[0], &ao, 0.15, grey);
    for (x, y) in [(2.6, 1.2), (-2.6, 1.2), (2.6, -1.2), (-2.6, -1.2)] { b.join(a0, back, v(x * 0.7, y, 7.9)); }
    let a1 = wall(&mut b, "Bulkhead", az[1], &ao, 0.15, 0.14, cream, &[way]);
    let a2 = wall(&mut b, "Stern plate", az[2], &ao, 0.0, 0.18, brick, &[]);
    let aft = b.loft(&az, &ao, &[a0, a1, a2], &[], |s, i| match (s, i) {
        (_, 3) => skin("Belly plate", coat(s + 6)),
        (_, 2) | (_, 4) => skin("Bilge plate", coat(s + i)),
        (0, 1) | (0, 5) => skin("Side plate", brick),
        (_, 1) | (_, 5) => skin("Side plate", teal),
        (0, 0) | (0, 6) => tag("Shoulder plate", cream, "S&C 114"),
        (_, 7) => skin("Roof plate", coat(s + 3)),
        _ => skin("Shoulder plate", coat(s * 4 + i)),
    });

    // ---- keel and decks, bare steel ----
    let kb = |b: &mut Builder, z0: f32, z1: f32| b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Steel, steel, v(0.0, -2.12, (z0 + z1) * 0.5), v(0.3, 0.2, (z1 - z0) * 0.5));
    let (keel, k2, k3) = (kb(&mut b, -0.9, 6.91), kb(&mut b, 7.1, 10.92), kb(&mut b, 11.08, 14.9));
    b.parts[keel].anchor = true;
    for (k, f, z, s) in [(keel, front, -0.2f32, 1.0f32), (keel, mid, 3.7, -1.0), (keel, back, 6.2, 1.0), (k2, a0, 7.9, -1.0), (k2, a1, 10.2, 1.0), (k3, a1, 11.8, -1.0), (k3, a2, 14.2, 1.0)] { b.join(k, f, v(0.95 * s, -2.05, z)); }
    let fl = -1.82f32;
    let deck = |b: &mut Builder, x: f32, w: f32, y: f32, z0: f32, z1: f32| b.bx("Deck plate", Style::Deck, Bay::Press, Mat::Steel, steel, v(x, y - 0.05, (z0 + z1) * 0.5), v(w, 0.05, (z1 - z0) * 0.5));
    // the hall's plates lie on the frames, one each side of the keel
    let hf = -2.2f32;
    let mut floor = vec![];
    for x in [1.0f32, -1.0] {
        let d = deck(&mut b, x * 3.38, 3.06, hf, -0.88, 2.98);
        b.join(d, front, v(x * 3.9, -1.1, -0.3));
        b.join(d, mid, v(x * 3.4, -1.1, 2.5));
        floor.push(d);
    }
    for x in [1.0f32, -1.0] {
        let d = deck(&mut b, x * 2.2, 1.88, hf, 3.02, 6.9);
        b.join(d, mid, v(x * 3.2, -1.1, 3.6));
        b.join(d, back, v(x * 2.6, -1.1, 6.3));
        floor.push(d);
    }
    let sw = deck(&mut b, 0.0, 2.2, fl, 7.1, 10.92);
    let mr = deck(&mut b, 0.0, 2.2, fl, 11.08, 14.9);
    for (d, f, x, z) in [(sw, back, -1.6f32, 7.7f32), (sw, a1, 1.7, 10.3), (mr, a1, 1.7, 11.7), (mr, a2, -1.4, 14.3)] { b.join(d, f, v(x, -1.1, z)); }

    // ---- the two arms: upright sides, bevelled roof, one steel girder each ----
    let ro: Outline = vec![(0.68, 1.0), (1.0, 0.5), (1.0, -1.0), (-1.0, -1.0), (-1.0, 0.5), (-0.68, 1.0)];
    let ax = 5.6f32;
    let mut arms = vec![];
    for x in [1.0f32, -1.0] {
        let zs: &[f32] = if x > 0.0 { &[-19.0, -13.0, -7.0, -1.25] } else { &[-13.0, -7.0, -1.25] };
        let st: Vec<Station> = zs.iter().map(|&z| Station(z, 1.5, 1.75, 0.0)).collect();
        let (p0, j0, n) = (b.parts.len(), b.joints.len(), zs.len());
        let mut fr = vec![if x > 0.0 { wall(&mut b, "Nose plate", st[0], &ro, 0.0, 0.18, brick, &[(-0.75, 0.75, -1.0, 1.05)]) } else { wall(&mut b, "Nose plate", st[0], &ro, 0.0, 0.18, brick, &[]) }];
        for s in &st[1..] { fr.push(b.ring(*s, &ro, 0.15, grey)); }
        // the inner side is facet 3 to starboard and 1 to port
        let inner = if x > 0.0 { 3 } else { 1 };
        let skins = b.loft(&st, &ro, &fr, &[], |s, i| {
            let window = zs[s] == -13.0;
            let k = s * 3 + i + if x > 0.0 { 0 } else { 5 };
            match i {
                // open above the magnet, or nothing could be lifted
                5 if window => None,
                // the girder rack hides the side of this arm, so the owner's name is on top
                5 if s == 0 && x > 0.0 => tag("Roof plate", cream, "STADDLE & COPE"),
                5 => skin("Roof plate", coat(k)),
                2 => skin("Belly plate", coat(k + 2)),
                i if i == inner => if window { None } else { skin("Side plate", coat(k)) },
                1 | 3 => if s == 0 && x < 0.0 { tag("Side plate", teal, "STADDLE & COPE") } else if s + 2 == n { tag("Side plate", brick, if x > 0.0 { "LONG ARM" } else { "SHORT ARM" }) } else { skin("Side plate", coat(k)) },
                _ => skin("Shoulder plate", coat(k + 1)),
            }
        });
        let (z0, z1) = (zs[0] + 0.1, zs[n - 1] + 0.1);
        let gd = b.bx("Arm girder", Style::Beam, Bay::Press, Mat::Steel, steel, v(0.0, -1.23, (z0 + z1) * 0.5), v(0.3, 0.15, (z1 - z0) * 0.5));
        for (i, &f) in fr.iter().enumerate() { let s = if i == 0 { 0.7 } else { -0.7 }; b.join(gd, f, v(0.85, -1.1, zs[i] + s)); }
        let mut walk = vec![];
        for s in 0..n - 1 {
            if zs[s] == -13.0 { continue; }
            let (a, e) = (zs[s] + 0.14, zs[s + 1] - 0.14);
            let d = b.bx("Walkway", Style::Deck, Bay::Press, Mat::Steel, steel, v(0.0, -1.04, (a + e) * 0.5), v(1.08, 0.04, (e - a) * 0.5));
            b.join(d, gd, v(-0.9, -0.6, a + 0.7));
            b.join(d, gd, v(0.9, -0.6, e - 0.7));
            walk.push(d);
        }
        shift(&mut b, p0, j0, X * (x * ax));
        let root = fr[n - 1];
        for (dx, y) in [(-1.3f32, 0.7f32), (1.3, 0.7), (-1.3, -0.9), (1.3, -0.9)] { b.join(root, front, v(x * ax + dx * 1.35, y, -1.6)); }
        arms.push((x, zs[0], fr, skins, gd, walk));
    }

    // ---- portal over the arm roots ----
    let mut tops = vec![];
    for (x, _, _, sk, _, _) in &arms {
        let x = *x;
        let roof = sk[sk.len() - 1][5].unwrap();
        let ft = b.bx("Portal foot", Style::Pylon, Bay::Press, Mat::Paint, dark, v(x * 5.55, 1.86, -4.0), v(0.6, 0.1, 0.85));
        b.join(ft, roof, v(x * 5.55, 1.9, -5.4));
        b.join(ft, roof, v(x * 5.55, 1.9, -2.6));
        let lg = b.bx("Portal leg", Style::Truss, Bay::Press, Mat::Paint, ochre, v(x * 5.55, 5.72, -4.0), v(0.34, 3.74, 0.5));
        b.join(lg, ft, v(x * 4.8, 2.2, -4.0));
        b.join(lg, ft, v(x * 5.55, 2.2, -3.0));
        tops.push(lg);
    }
    let mut beams = vec![];
    for (i, x) in [1.0f32, -1.0].into_iter().enumerate() {
        let k = b.bx("Portal beam", Style::Truss, Bay::Press, Mat::Paint, ochre, v(x * 3.42, 9.88, -4.0), v(3.4, 0.4, 0.5));
        b.join(k, tops[i], v(x * 5.55, 9.5, -3.0));
        b.join(k, tops[i], v(x * 5.55, 9.5, -5.0));
        let br = b.beam("Portal knee", Style::Beam, Bay::Press, Mat::Paint, ochre, v(x * 5.2, 7.4, -4.0), v(x * 3.2, 9.42, -4.0), 0.12, 0.14);
        b.join(br, tops[i], v(x * 4.9, 7.0, -4.0));
        b.join(br, k, v(x * 2.8, 9.2, -4.0));
        beams.push(k);
    }
    b.join(beams[0], beams[1], v(0.0, 10.7, -4.0));
    b.join(beams[0], beams[1], v(0.0, 9.9, -4.9));
    let rail = b.bx("Crane rail", Style::Beam, Bay::Press, Mat::Steel, steel, v(0.0, 9.36, -4.0), v(2.9, 0.11, 0.13));
    b.join(rail, beams[0], v(1.9, 9.4, -4.8));
    b.join(rail, beams[1], v(-1.9, 9.4, -4.8));
    let hoist = b.rod("Portal hoist", Style::Winch, Bay::Workshop, Mat::Steel, ochre, v(0.1, 8.93, -4.0), v(1.1, 8.93, -4.0), 0.32, 0.32);
    b.join(hoist, rail, v(0.6, 9.0, -4.8));
    // its hook was left hanging over the mouth of the hall, under the portal's magnet
    let rope = b.run("Hoist rope", Role::Plain, &[v(0.6, 8.6, -4.0), v(0.6, 4.25, -4.0)], 0.05, dark);
    b.join_as(rope, hoist, v(0.8, 8.5, -4.2), Kind::Collar, Line::None);
    let hk = b.part("Crane hook", Style::Winch, Bay::Workshop, Mat::Steel, ochre, vec![slab(v(0.24, 0.42, 0.3), v(0.0, 0.2, 0.0)), bar(v(0.0, -0.95, 0.0), v(0.0, -0.15, 0.0), 0.13), bar(v(0.0, -0.95, -0.3), v(0.0, -0.95, 0.3), 0.15)], v(0.6, 3.6, -4.0), QI);
    b.join_as(hk, rope, v(0.4, 4.3, -4.0), Kind::Collar, Line::None);

    // ---- battery house on the starboard roof, crew tower on the port one ----
    let hr = 2.7f32;
    // one welded box, doorway forward. The live cable goes out through its side, so it cannot be lifted off a live breaker
    let house = b.part("Battery house", Style::Bulkhead, Bay::Press, Mat::Paint, brick, vec![
        slab(v(1.3, 0.06, 1.42), v(0.0, 1.0, 0.0)), slab(v(0.06, 0.99, 1.42), v(1.24, -0.05, 0.0)), slab(v(0.06, 0.99, 1.42), v(-1.24, -0.05, 0.0)), slab(v(1.18, 0.99, 0.06), v(0.0, -0.05, 1.36)),
        slab(v(0.19, 0.99, 0.06), v(0.99, -0.05, -1.36)), slab(v(0.19, 0.99, 0.06), v(-0.99, -0.05, -1.36)), slab(v(0.8, 0.1, 0.06), v(0.0, 0.84, -1.36))], v(4.7, hr + 1.07, 2.58), QI);
    for z in [1.0f32, 4.2] { for x in [-1.05f32, 1.05] { b.join(house, hall[(z > 3.0) as usize][0].unwrap(), v(4.7 + x, hr + 0.3, z)); } }

    let (p0, j0) = (b.parts.len(), b.joints.len());
    let mo: Outline = vec![(0.8, 1.0), (1.0, 0.65), (1.0, -1.0), (-1.0, -1.0), (-1.0, 0.65), (-0.8, 1.0)];
    let ms = [Station(-0.8, 1.9, 1.25, hr + 1.27), Station(4.0, 1.9, 1.25, hr + 1.27)];
    let m0 = wall(&mut b, "Mess wall", ms[0], &mo, 0.0, 0.12, cream, &[(-0.7, 0.7, hr + 0.1, hr + 2.1)]);
    let m1 = wall(&mut b, "Mess wall", ms[1], &mo, 0.0, 0.12, teal, &[]);
    let mess = b.loft(&ms, &mo, &[m0, m1], &[], |_, i| match i { 2 => None, 1 => skin("Mess side", brick), 3 => skin("Mess side", teal), 5 => skin("Mess roof", grey), _ => skin("Mess eave", cream) });
    let co: Outline = vec![(0.86, 1.0), (1.0, -0.25), (1.0, -1.0), (-1.0, -1.0), (-1.0, -0.25), (-0.86, 1.0)];
    let cy = hr + 2.58;
    let cs = [Station(-2.2, 1.8, 1.15, cy + 1.15), Station(2.2, 1.8, 1.15, cy + 1.15)];
    let c0 = b.ring(cs[0], &co, 0.12, grey);
    b.parts[c0].name = "Cab frame";
    let c1 = wall(&mut b, "Cab rear wall", cs[1], &co, 0.0, 0.12, ochre, &[(-0.6, 0.6, cy + 0.15, cy + 1.95)]);
    let cab = b.loft(&cs, &co, &[c0, c1], &[], |_, i| match i { 0 | 4 => glazed("Cab window"), 2 => None, 5 => tag("Cab roof", ochre, "4"), _ => skin("Cab side", ochre) });
    let cf = b.bx("Cab floor", Style::Deck, Bay::Press, Mat::Steel, steel, v(0.0, cy + 0.06, 0.02), v(1.62, 0.05, 2.0));
    for x in [-1.1f32, 1.1] { b.join(cf, c0, v(x, cy + 0.4, -1.7)); b.join(cf, c1, v(x, cy + 0.4, 1.7)); }
    let mf = b.bx("Mess floor", Style::Deck, Bay::Press, Mat::Steel, steel, v(0.0, hr + 0.08, 1.6), v(1.8, 0.05, 2.32));
    for x in [-1.2f32, 1.2] { b.join(mf, m0, v(x, hr + 0.5, -0.3)); b.join(mf, m1, v(x, hr + 0.5, 3.5)); }
    // the crane driver looks straight down into the gap
    let gl = b.panel(glazed("Cab window").unwrap(), [v(-1.62, cy + 0.62, -2.44), v(1.62, cy + 0.62, -2.44), v(1.42, cy + 2.2, -2.36), v(-1.42, cy + 2.2, -2.36)], -Z, 0.1, 0.018);
    let lo = b.panel(skin("Cab side", ochre).unwrap(), [v(-1.72, cy + 0.02, -2.4), v(1.72, cy + 0.02, -2.4), v(1.68, cy + 0.6, -2.44), v(-1.68, cy + 0.6, -2.44)], -Z, 0.1, 0.018);
    for (k, x, y) in [(gl, 1.45f32, 1.3f32), (gl, -1.45, 1.3), (lo, 1.5, 0.25), (lo, -1.5, 0.25)] { b.join(k, c0, v(x, cy + y, -2.9)); }
    let mx = -4.4f32;
    shift(&mut b, p0, j0, X * mx);
    for x in [-1.45f32, 1.45] {
        b.join(m0, hall[0][10].unwrap(), v(mx + x, hr + 0.4, -1.2));
        b.join(m1, hall[1][10].unwrap(), v(mx + x, hr + 0.4, 4.5));
        b.join(cab[0][if x > 0.0 { 1 } else { 3 }].unwrap(), mess[0][5].unwrap(), v(mx + x * 1.4, cy + 0.02, 0.2));
    }
    b.join(c1, mess[0][5].unwrap(), v(mx, cy + 0.1, 2.7));
    let mast = b.rod("Radio mast", Style::Mast, Bay::Workshop, Mat::Steel, steel, v(mx + 1.2, cy + 2.32, 1.5), v(mx + 1.2, cy + 5.2, 1.5), 0.06, 0.02);
    b.join(mast, cab[0][5].unwrap(), v(mx + 0.9, cy + 2.5, 1.5));

    // ---- engines: three abreast. Wing thrust goes to the hall's rear wall ----
    let engine = |b: &mut Builder, x: f32, z: f32, r: f32| {
        let e = b.rod("Contractor engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(x, 0.0, z), v(x, 0.0, z + 5.0), r, r);
        let k = b.bell("Engine bell", v(x, 0.0, z + 5.02), v(x, 0.0, z + 7.6), r * 0.55, r * 1.2);
        b.join(k, e, v(x + r * 1.1, 0.6, z + 5.1));
        e
    };
    let mt = b.bx("Engine mount", Style::Pylon, Bay::Press, Mat::Paint, dark, v(0.0, 0.0, 15.4), v(0.9, 0.9, 0.29));
    for (x, y) in [(1.2f32, 0.5f32), (-1.2, -0.5)] { b.join(mt, a2, v(x, y, 15.3)); }
    let mid_e = engine(&mut b, 0.0, 15.71, 1.1);
    b.join(mid_e, mt, v(0.0, 1.3, 15.8));
    b.join(mid_e, mt, v(0.0, -1.3, 15.8));
    for x in [1.0f32, -1.0] {
        let e = engine(&mut b, x * 6.2, 10.6, 1.0);
        let side = aft[1][if x > 0.0 { 1 } else { 5 }].unwrap();
        let py = b.bx("Engine pylon", Style::Pylon, Bay::Press, Mat::Paint, dark, v(x * 4.22, 0.0, 13.0), v(1.0, 0.24, 0.9));
        b.join(py, side, v(x * 3.5, 0.6, 12.4));
        b.join(py, side, v(x * 3.5, 0.6, 13.6));
        b.join(py, e, v(x * 5.0, 0.7, 13.0));
        let st = b.beam("Thrust strut", Style::Beam, Bay::Press, Mat::Paint, ochre, v(x * 3.95, 0.0, 7.1), v(x * 4.7, 0.0, 12.08), 0.16, 0.16);
        b.join(st, back, v(x * 4.3, 0.6, 7.3));
        b.join(st, py, v(x * 4.7, 0.6, 12.0));
        // the braking jet blows forward and out, clear of the arm
        let sd = hall[0][if x > 0.0 { 2 } else { 8 }].unwrap();
        let jm = b.bx("Jet mount", Style::Pylon, Bay::Press, Mat::Paint, dark, v(x * 7.4, 0.0, 1.9), v(0.19, 0.4, 0.55));
        b.join(jm, sd, v(x * 7.4, 0.9, 1.6));
        b.join(jm, sd, v(x * 7.4, -0.9, 2.2));
        let d = v(x * 0.42, 0.0, -0.907);
        let at = v(x * 7.98, 0.0, 2.15);
        let j = b.rod("Braking jet", Style::Engine, Bay::Workshop, Mat::Steel, steel, at, at + d * 1.5, 0.4, 0.4);
        b.join(j, jm, v(x * 7.65, 0.6, 1.8));
        let k = b.bell("Jet nozzle", at + d * 1.52, at + d * 2.5, 0.24, 0.5);
        b.join(k, j, at + d * 1.5 + Y * 0.7);
    }
    let roof = [aft[0][7].unwrap(), aft[1][7].unwrap()];
    for x in [1.0f32, -1.0] {
        let t = b.rod("Drained tank", Style::Tank, Bay::Workshop, Mat::Steel, cream, v(x * 0.98, 3.66, 8.4), v(x * 0.98, 3.66, 13.8), 0.82, 0.82);
        for (z, r) in [(9.6f32, roof[0]), (12.6, roof[1])] {
            let s = b.bx("Tank saddle", Style::Pylon, Bay::Press, Mat::Paint, dark, v(x * 0.98, 2.74, z), v(0.6, 0.13, 0.22));
            b.join(s, r, v(x * 1.9, 2.8, z));
            b.join(t, s, v(x * 1.7, 3.0, z));
        }
    }

    // ---- magnets: the same size and rule as Patient Harrow's, in `src/magnets.rs`. The poles are on the local +z face ----
    let magnet = |b: &mut Builder, at: V3, rot: Q, label: &'static str, on: usize, hints: [V3; 2]| {
        let m = b.part("Lifting magnet", Style::Magnet, Bay::Vault, Mat::Dark, dark, vec![Prim::new(Form::Box, v(1.1, 0.5, 0.34))], at, rot);
        b.role(m, Role::Magnet);
        b.label(m, label);
        b.parts[m].mass = 780.0;
        b.parts[m].value *= 4.6;
        for h in hints { b.join(m, on, h); }
        m
    };
    let mut held = vec![];
    for (x, _, fr, sk, gd, _) in &arms {
        let (x, n) = (*x, fr.len());
        let bed = b.bx("Magnet bed", Style::Pylon, Bay::Press, Mat::Steel, steel, v(x * 5.2, -0.9, -10.0), v(0.76, 0.19, 1.3));
        b.join(bed, *gd, v(x * 6.1, -0.9, -11.0));
        b.join(bed, *gd, v(x * 6.1, -0.9, -9.0));
        let m = magnet(&mut b, v(x * 4.92, -0.35, -10.0), Q::axes(-Z, -X, Y), if x > 0.0 { "LONG ARM" } else { "SHORT ARM" }, bed, [v(x * 5.7, -0.6, -10.0), v(x * 4.92, -0.6, -8.8)]);
        held.push(m);
        // one coil in the tunnel, one over the poles
        let walk = arms[if x > 0.0 { 0 } else { 1 }].5.last().copied().unwrap();
        let ck = b.rod("Weld coil", Style::Coil, Bay::Workshop, Mat::Copper, copper, v(x * 6.33, -0.98, -4.5), v(x * 6.33, 0.86, -4.5), 0.36, 0.36);
        b.role(ck, Role::Coil);
        b.join(ck, walk, v(x * 5.5, -0.8, -4.5));
        let ca = b.part("Coil arm", Style::Pylon, Bay::Press, Mat::Paint, ochre, vec![slab(v(0.12, 1.15, 0.22), v(x * 0.02, -0.25, 0.0)), slab(v(0.36, 0.12, 0.22), v(x * -0.22, 1.02, 0.0))], v(x * 7.23, 1.4, -10.0), QI);
        b.join(ca, sk[n - 3][if x > 0.0 { 1 } else { 3 }].unwrap(), v(x * 7.3, 0.4, -9.4));
        b.join(ca, sk[n - 3][if x > 0.0 { 1 } else { 3 }].unwrap(), v(x * 7.3, 0.4, -10.6));
        let cr = b.rod("Weld coil", Style::Coil, Bay::Workshop, Mat::Copper, copper, v(x * 6.27, 2.44, -11.0), v(x * 6.27, 2.44, -9.0), 0.36, 0.36);
        b.role(cr, Role::Coil);
        b.join(cr, ca, v(x * 6.7, 2.95, -10.0));
        held.push(ck); held.push(cr);
    }
    let bed = b.bx("Magnet bed", Style::Pylon, Bay::Press, Mat::Steel, steel, v(4.7, 2.84, 0.38), v(0.8, 0.13, 0.5));
    for x in [-1.0f32, 1.0] { b.join(bed, hall[0][0].unwrap(), v(4.7 + x, 2.9, 0.0)); }
    let stock = magnet(&mut b, v(4.7, 3.48, 0.55), Q::axes(-X, Y, -Z), "STOCK", bed, [v(4.2, 3.0, 0.0), v(5.2, 3.0, 0.0)]);
    let hang = b.bx("Magnet hanger", Style::Pylon, Bay::Press, Mat::Steel, steel, v(-2.3, 9.02, -4.0), v(0.22, 0.22, 0.3));
    b.join(hang, rail, v(-2.3, 9.2, -4.6));
    let top = magnet(&mut b, v(-2.3, 8.45, -4.0), Q::axes(X, Z, -Y), "PORTAL", hang, [v(-1.8, 8.85, -4.0), v(-2.8, 8.85, -4.0)]);

    // ---- what the magnets hold ----
    let sh = b.bx("Shutter plate", Style::Wing, Bay::Workshop, Mat::Steel, steel, v(4.7, 3.78, 0.95), v(0.98, 0.93, 0.04));
    b.join_as(sh, stock, v(4.7, 3.9, 0.7), Kind::Grip, Line::None);
    let cb = b.bx("Crossbeam", Style::Beam, Bay::Press, Mat::Steel, steel, v(-1.0, 8.35, -3.33), v(4.0, 0.2, 0.16));
    b.join_as(cb, top, v(-2.3, 8.7, -3.3), Kind::Grip, Line::None);
    let jb = b.bx("Jig beam", Style::Beam, Bay::Press, Mat::Steel, steel, v(-4.95, 0.13, -10.0), v(0.15, 0.12, 1.4));
    b.join_as(jb, held[3], v(-4.6, 0.1, -9.6), Kind::Grip, Line::None);
    for z in [-10.4f32, -9.6] { let k = b.bx("Splice plate", Style::Wing, Bay::Press, Mat::Steel, steel, v(-5.47, -0.33, z), v(0.04, 0.34, 0.33)); b.join_as(k, held[3], v(-5.5, 0.1, z), Kind::Grip, Line::None); }

    // ---- keepers on the flanks of the aft hull, out of every reach ----
    for (x, z, ys) in [(-1.0f32, 9.3f32, &[1.0f32, -1.0][..]), (-1.0, 13.0, &[1.05]), (1.0, 9.3, &[1.0, -1.0])] {
        let side = aft[if z > 11.0 { 1 } else { 0 }][if x > 0.0 { 1 } else { 5 }].unwrap();
        for &y in ys {
            let r = b.bx("Keeper rack", Style::Frame, Bay::Press, Mat::Paint, ochre, v(x * 3.28, y, z), v(0.07, 0.3, 1.0));
            b.join(r, side, v(x * 3.3, y * 1.36, z - 0.4));
            let k = b.part("Keeper", Style::Keeper, Bay::Vault, Mat::Steel, dark, vec![Prim::new(Form::Box, v(0.36, 0.13, 1.15))], v(x * 3.5, y, z), Q::axes(Y, X * x, Z * -x));
            b.role(k, Role::Keeper);
            for dz in [-0.9f32, 0.9] { b.join_as(k, r, v(x * 3.37, y * 1.37, z + dz), Kind::Latch, Line::None); }
        }
    }

    // the station node, never fitted: a hub with six stubs, each with a flange
    let nc = v(0.66, -0.4, -10.0);
    let mut np = vec![Prim::new(Form::Ball, v(1.25, 1.25, 1.25))];
    for (d, l) in [(X, 3.69f32), (-X, 3.69), (Y, 2.3), (-Y, 2.3), (Z, 2.3), (-Z, 2.3)] {
        np.push(bar(d * 0.6, d * l, 0.7));
        np.push(bar(d * (l - 0.24), d * l, 0.93));
    }
    let node = b.part("Station node", Style::Pod, Bay::Workshop, Mat::Steel, steel, np, nc, QI);
    b.parts[node].value *= 1.4;
    // no seam to the long arm's magnet: the clamps hold the node, and the field takes it when they are cut
    let gp = arms[1].4;
    let cr = b.part("Jig cradle", Style::Frame, Bay::Press, Mat::Steel, steel, vec![slab(v(1.15, 0.13, 0.13), v(0.0, 0.0, -1.2)), slab(v(1.15, 0.13, 0.13), v(0.0, 0.0, 1.2)), slab(v(0.16, 0.13, 1.35), v(0.95, -0.12, 0.0))], v(-4.12, -1.36, -10.0), QI);
    for z in [-11.2f32, -8.8] { b.join(cr, gp, v(-5.1, -1.0, z)); }
    for z in [-0.6f32, 0.6] { b.join_as(node, cr, v(-2.7, -1.2, -10.0 + z), Kind::Latch, Line::None); }

    // ---- girder racks along the long arm, wear rails in the gap ----
    let long = &arms[0].3;
    let mut posts = vec![];
    for (z, s) in [(-17.0f32, 0usize), (-11.9, 1), (-6.2, 2)] {
        let k = b.part("Rack post", Style::Frame, Bay::Press, Mat::Steel, steel, vec![slab(v(0.07, 0.8, 0.12), v(-0.36, 0.0, 0.0)), slab(v(0.4, 0.05, 0.12), v(0.0, -0.75, 0.0)), slab(v(0.4, 0.05, 0.12), v(0.0, 0.0, 0.0))], v(7.54, -0.75, z), QI);
        b.join(k, long[s][1].unwrap(), v(7.3, 0.4, z));
        b.join(k, long[s][1].unwrap(), v(7.3, -1.7, z));
        posts.push(k);
    }
    for (x, y) in [(7.42f32, -1.27f32), (7.76, -1.27), (7.42, -0.52), (7.76, -0.52)] {
        let g = b.bx("Stock girder", Style::Frame, Bay::Press, Mat::Steel, steel, v(x, y, -11.6), v(0.14, 0.17, 6.2));
        b.join(g, posts[0], v(x, y - 0.17, -17.5));
        b.join(g, posts[2], v(x, y - 0.17, -5.7));
    }
    for (x, z0, z1, k) in [(4.02f32, -18.7f32, -13.4f32, long[0][3]), (4.02, -6.6, -1.5, long[2][3]), (-4.02, -6.6, -1.5, arms[1].3[1][1])] {
        let r = b.bx("Wear rail", Style::Beam, Bay::Press, Mat::Steel, steel, v(x, -0.3, (z0 + z1) * 0.5), v(0.07, 0.16, (z1 - z0) * 0.5));
        for z in [z0 + 0.8, z1 - 0.8] { b.join(r, k.unwrap(), v(x * 0.9, 0.2, z)); }
    }

    // ---- fabrication hall ----
    let jig = b.bx("Assembly jig", Style::Frame, Bay::Press, Mat::Steel, steel, v(4.1, hf + 0.2, 1.0), v(1.3, 0.19, 1.3));
    for z in [0.3f32, 1.7] { b.join(jig, floor[0], v(2.5, hf + 0.2, z)); }
    // the spare magnet, stowed on the floor under its own steel cover: asleep until the yard takes that off
    let sp = magnet(&mut b, v(1.2, hf + 0.35, 0.6), Q::axes(-Z, -X, Y), "HALL", floor[0], [v(1.9, hf + 0.2, -0.2), v(1.9, hf + 0.2, 1.4)]);
    let cov = b.bx("Magnet cover", Style::Deck, Bay::Press, Mat::Steel, steel, v(1.2, hf + 0.79, 0.6), v(0.5, 0.09, 1.12));
    b.role(cov, Role::Shield);
    for z in [-0.75f32, 0.75] { b.join(cov, sp, v(1.2 + z.signum() * 0.6, hf + 0.65, 0.6 + z)); }
    let hub = v(4.1, -0.43, 1.0);
    let ring: Vec<Prim> = (0..8).filter(|&i| i != 0).map(|i| { let a = i as f32 * std::f32::consts::TAU / 8.0; let d = v(a.sin(), a.cos(), 0.0); Prim::new(Form::Box, v(0.55, 0.09, 1.0)).at(d * 1.28, Q::axes(v(d.y, -d.x, 0.0), d, Z)) }).collect();
    let un = b.part("Unfinished section", Style::Bulkhead, Bay::Vault, Mat::Steel, steel, ring, hub, QI);
    for z in [-0.6f32, 0.6] { b.join(un, jig, v(3.2, -1.0, 1.0 + z)); }
    let rolls = b.part("Plate rolls", Style::Winch, Bay::Workshop, Mat::Paint, ochre, vec![slab(v(0.14, 0.7, 0.5), v(-1.3, 0.0, 0.0)), slab(v(0.14, 0.7, 0.5), v(1.3, 0.0, 0.0)), bar(v(-1.2, 0.3, 0.0), v(1.2, 0.3, 0.0), 0.2), bar(v(-1.2, -0.18, 0.24), v(1.2, -0.18, 0.24), 0.2), bar(v(-1.2, -0.18, -0.24), v(1.2, -0.18, -0.24), 0.2)], v(-4.6, hf + 0.71, 0.4), QI);
    for x in [-5.9f32, -3.3] { b.join(rolls, floor[1], v(x, hf + 0.3, 1.3)); }
    let drill = b.part("Pillar drill", Style::Pump, Bay::Workshop, Mat::Paint, teal, vec![slab(v(0.4, 0.08, 0.5), v(0.0, -1.1, 0.0)), bar(v(0.0, -1.05, 0.3), v(0.0, 1.1, 0.3), 0.11), slab(v(0.22, 0.3, 0.5), v(0.0, 0.85, 0.0)), slab(v(0.34, 0.05, 0.3), v(0.0, -0.3, -0.05)), bar(v(0.0, 0.2, -0.28), v(0.0, 0.6, -0.28), 0.07)], v(-5.7, hf + 1.19, 2.2), QI);
    b.join(drill, floor[1], v(-5.0, hf + 0.3, 2.2));
    let ws = b.crate_("Welding set", brick, v(-2.6, hf + 0.47, 2.3), v(0.4, 0.45, 0.5));
    b.join(ws, floor[1], v(-1.9, hf + 0.3, 2.3));
    let ps = b.bx("Plate stack", Style::Deck, Bay::Press, Mat::Steel, steel, v(-2.9, hf + 0.26, 4.5), v(0.9, 0.24, 1.0));
    for z in [4.0f32, 5.0] { b.join(ps, floor[3], v(-1.7, hf + 0.3, z)); }
    let bs = b.part("Bar stock", Style::Pipe, Bay::Press, Mat::Steel, steel, (0..5).map(|i| { let (x, y) = [(-0.36f32, 0.0f32), (0.0, 0.0), (0.36, 0.0), (-0.18, 0.31), (0.18, 0.31)][i]; bar(v(x, y, -1.2), v(x, y, 1.2), 0.17) }).collect(), v(-1.3, 2.94, 0.2), QI);
    // lashed on the roof, with nothing between it and the poles of the stock magnet
    for z in [-0.4f32, 0.8] { b.join(bs, hall[0][11].unwrap(), v(-0.6, 2.9, z)); }
    for x in [1.0f32, -1.0] {
        let k = b.bx("Tool locker", Style::Locker, Bay::Vault, Mat::Steel, if x > 0.0 { teal } else { brick }, v(x * 2.75, hf + 1.02, 6.5), v(0.85, 1.0, 0.33));
        b.parts[k].rot = Q::axes(-X, Y, -Z);
        b.join(k, floor[if x > 0.0 { 2 } else { 3 }], v(x * 2.3, hf + 0.3, 5.8));
    }
    // tools hang on boards either side of the way aft
    for (x, w) in [(-2.45f32, 1.55f32), (2.75, 1.15)] {
        let t = b.bx("Tool board", Style::Table, Bay::Workshop, Mat::Wood, c(0xa08c66), v(x, 0.95, 6.76), v(w, 0.8, 0.05));
        for dx in [-0.7f32, 0.7] { b.join(t, back, v(x + dx * w, 1.9, 6.7)); }
    }
    let hrl = b.bx("Hoist rail", Style::Beam, Bay::Press, Mat::Steel, steel, v(0.0, 2.2, 3.0), v(0.12, 0.13, 3.9));
    for (f, z) in [(front, -0.3f32), (mid, 3.6), (back, 6.4)] { b.join(hrl, f, v(0.6, 1.9, z)); }
    let tr = b.rod("Hoist trolley", Style::Winch, Bay::Workshop, Mat::Steel, ochre, v(-0.42, 1.78, 1.2), v(0.42, 1.78, 1.2), 0.28, 0.28);
    b.join(tr, hrl, v(0.0, 1.9, 0.7));

    // ---- long gallery and rigging loft ----
    let w0 = arms[0].5[0];
    let bench = b.bx("Line-up bench", Style::Table, Bay::Workshop, Mat::Wood, dark, v(6.3, -0.6, -15.4), v(0.4, 0.4, 1.0));
    b.join(bench, w0, v(5.6, -0.8, -15.4));
    let tl = b.bx("Tool locker", Style::Locker, Bay::Vault, Mat::Steel, brick, v(6.35, -0.3, -17.6), v(0.33, 0.69, 0.7));
    b.join(tl, w0, v(5.7, -0.8, -17.6));
    let (sr0, sr1) = (v(-6.62, 0.85, -12.8), v(-6.62, 0.85, -7.2));
    let sr = b.rod("Sling rail", Style::Pipe, Bay::Press, Mat::Steel, steel, sr0, sr1, 0.07, 0.07);
    b.join(sr, arms[1].2[0], v(-6.3, 0.8, -12.4));
    b.join(sr, arms[1].2[1], v(-6.3, 0.8, -7.5));
    for z in [-11.9f32, -11.0, -8.2] {
        let k = b.part("Lifting hook", Style::Winch, Bay::Workshop, Mat::Steel, ochre, vec![slab(v(0.1, 0.2, 0.16), v(0.0, 0.1, 0.0)), bar(v(0.0, -0.45, 0.0), v(0.0, -0.05, 0.0), 0.06), bar(v(0.0, -0.45, -0.14), v(0.0, -0.45, 0.14), 0.07)], v(-6.62, 0.47, z), QI);
        b.join(k, sr, v(-6.3, 0.8, z));
    }
    let cbn = b.crate_("Chain bin", dark, v(-5.7, -0.72, -12.2), v(0.5, 0.35, 0.45));
    b.parts[cbn].mat = Mat::Steel;
    b.join(cbn, gp, v(-5.0, -1.0, -11.7));

    // ---- port circuit: switch room, hall, short arm ----
    let wt = c(0x1c1d20);
    let green = c(0x46584a);
    let bank = |b: &mut Builder, p: V3, h: V3, on: usize| { let i = b.bx("Battery bank", Style::Battery, Bay::Workshop, Mat::Dark, green, p, h); b.role(i, Role::Source); b.join(i, on, v(p.x * 0.6, p.y - h.y + 0.2, p.z)); i };
    let (b0, b1) = (bank(&mut b, v(-1.55, fl + 0.56, 7.98), v(0.45, 0.55, 0.45), sw), bank(&mut b, v(-1.55, fl + 0.56, 9.84), v(0.45, 0.55, 0.6), sw));
    let brk = b.bx("Breaker", Style::Breaker, Bay::Workshop, Mat::Paint, ochre, v(-1.25, fl + 0.61, 8.835), v(0.17, 0.6, 0.38));
    b.role(brk, Role::Breaker);
    b.join(brk, sw, v(-0.9, fl + 0.2, 8.835));
    for (i, z) in [(b0, 8.45f32), (b1, 9.22)] { b.join_as(i, brk, v(-1.4, fl + 2.0, z), Kind::Plug, Line::Power); }
    let run = |b: &mut Builder, p: &[V3]| b.run("Power run", Role::Wire, p, 0.08, wt);
    let p1 = run(&mut b, &[v(-1.25, fl + 1.3, 8.835), v(-1.25, 1.95, 8.8), v(-2.2, 1.95, 7.2), v(-3.4, 1.95, 5.8)]);
    b.join_as(p1, brk, v(-0.9, fl + 1.6, 8.9), Kind::Plug, Line::Power);
    let p2 = run(&mut b, &[v(-3.52, 1.95, 5.68), v(-6.3, 1.9, 1.6), v(-6.3, 1.2, -0.6)]);
    b.join_as(p2, p1, v(-3.4, 1.4, 5.6), Kind::Plug, Line::Power);
    b.join(p2, front, v(-6.0, 0.9, -0.4));
    let p3 = run(&mut b, &[v(-6.3, 1.17, -0.78), v(-6.33, 1.08, -4.5)]);
    b.join_as(p3, p2, v(-6.0, 0.8, -0.7), Kind::Plug, Line::Power);
    b.join_as(p3, held[4], v(-5.8, 1.2, -4.4), Kind::Plug, Line::Power);
    let p4 = run(&mut b, &[v(-6.33, 1.1, -4.72), v(-6.3, 1.1, -7.9), v(-6.6, 1.7, -8.5), v(-6.27, 2.44, -8.9)]);
    b.join_as(p4, p3, v(-6.0, 1.0, -4.65), Kind::Plug, Line::Power);
    b.join_as(p4, held[5], v(-6.27, 3.0, -8.8), Kind::Plug, Line::Power);
    // ---- starboard circuit: battery house, roof, long arm ----
    let hs1 = hall[0][0].unwrap();
    let b2 = bank(&mut b, v(4.0, hr + 0.62, 2.9), v(0.4, 0.58, 0.6), hs1);
    let br2 = b.bx("Breaker", Style::Breaker, Bay::Workshop, Mat::Paint, ochre, v(5.0, hr + 0.62, 2.9), v(0.4, 0.58, 0.17));
    // its front to the doorway
    b.parts[br2].rot = Q::axes(-X, Y, -Z);
    b.role(br2, Role::Breaker);
    b.join(br2, hs1, v(5.0, hr + 0.3, 2.5));
    b.join_as(b2, br2, v(4.5, hr + 1.4, 2.8), Kind::Plug, Line::Power);
    let s1 = run(&mut b, &[v(5.48, hr + 0.9, 2.9), v(6.2, hr + 0.9, 2.8), v(6.3, hr + 0.12, 2.2), v(6.3, hr + 0.12, -0.9)]);
    b.join_as(s1, br2, v(5.45, hr + 1.4, 2.8), Kind::Plug, Line::Power);
    b.join_as(s1, house, v(6.05, hr + 1.1, 2.85), Kind::Plug, Line::Power);
    b.join(s1, hs1, v(6.0, hr + 0.4, 0.4));
    let s2 = run(&mut b, &[v(6.3, hr + 0.06, -1.1), v(6.4, 1.92, -1.5), v(6.4, 1.92, -4.3), v(6.33, 1.0, -4.5)]);
    b.join_as(s2, s1, v(6.7, hr + 0.3, -1.0), Kind::Plug, Line::Power);
    b.join_as(s2, held[1], v(5.8, 1.1, -4.4), Kind::Plug, Line::Power);
    let s3 = run(&mut b, &[v(6.4, 1.92, -4.52), v(6.4, 1.92, -8.3), v(6.27, 2.44, -8.9)]);
    b.join_as(s3, s2, v(6.4, 2.4, -4.4), Kind::Plug, Line::Power);
    b.join_as(s3, held[2], v(6.27, 3.0, -8.8), Kind::Plug, Line::Power);

    // ---- switch room, machine room ----
    for (z, tint) in [(8.2f32, brick), (9.5, teal)] { let k = b.crate_("Spares case", tint, v(1.65, fl + 0.42, z), v(0.45, 0.4, 0.5)); b.join(k, sw, v(0.9, fl + 0.3, z)); }
    let gy = b.rod("Gyro", Style::Cradle, Bay::Workshop, Mat::Dark, grey, v(-1.35, fl + 0.02, 12.2), v(-1.35, fl + 1.1, 12.2), 0.75, 0.75);
    b.join(gy, mr, v(-0.5, fl + 0.3, 12.2));
    let gn = b.bx("Generator", Style::Pump, Bay::Workshop, Mat::Paint, teal, v(1.35, fl + 0.62, 12.5), v(0.6, 0.6, 0.95));
    b.join(gn, mr, v(0.6, fl + 0.3, 12.5));
    let wtr = b.rod("Water tank", Style::Tank, Bay::Workshop, Mat::Steel, cream, v(-1.4, fl + 0.62, 13.4), v(-1.4, fl + 0.62, 14.8), 0.6, 0.6);
    b.join(wtr, mr, v(-0.45, fl + 0.25, 13.8));

    let scr = b.bx("Air scrubber", Style::Battery, Bay::Workshop, Mat::Dark, cream, v(1.45, fl + 0.82, 14.3), v(0.5, 0.8, 0.42));
    b.join(scr, mr, v(0.7, fl + 0.3, 14.3));
    let hdr = b.run("Water pipe", Role::Plain, &[v(-1.4, fl + 1.24, 14.1), v(-1.4, 1.75, 14.1), v(1.45, 1.75, 14.1), v(1.45, fl + 1.66, 14.1)], 0.08, teal);
    b.join_as(hdr, wtr, v(-0.8, fl + 1.5, 13.8), Kind::Collar, Line::None);
    b.join_as(hdr, scr, v(0.9, fl + 1.9, 13.8), Kind::Collar, Line::None);

    // ---- mess and cab ----
    let mr0 = mf;
    let my = hr + 0.13;
    let tb = b.bx("Site table", Style::Table, Bay::Workshop, Mat::Wood, dark, v(-4.4, my + 0.36, 1.2), v(0.55, 0.36, 0.6));
    b.join(tb, mr0, v(-3.7, my + 0.3, 1.2));
    for x in [-1.0f32, 1.0] {
        let k = b.bx("Mess seat", Style::Seat, Bay::Workshop, Mat::Dark, brick, v(mx + x * 1.25, my + 0.45, 1.2), v(0.3, 0.44, 0.3));
        b.join(k, mr0, v(mx + x * 0.8, my + 0.2, 1.6));
        let k = b.bx("Crew bunk", Style::Bunk, Bay::Workshop, Mat::Dark, teal, v(mx + x * 1.3, my + 0.4, 2.45 + 0.0), v(0.42, 0.38, 0.52));
        b.join(k, mr0, v(mx + x * 0.7, my + 0.2, 2.45));
    }
    let gal = b.bx("Galley", Style::Locker, Bay::Vault, Mat::Steel, cream, v(-5.72, my + 0.72, 0.0), v(0.36, 0.7, 0.6));
    b.join(gal, mr0, v(-5.1, my + 0.3, 0.0));
    let cfl = cy + 0.11;
    let k = b.bx("Crane desk", Style::Console, Bay::Vault, Mat::Dark, dark, v(mx, cfl + 0.5, -1.6), v(0.95, 0.48, 0.32));
    b.join(k, cf, v(mx, cfl + 0.3, -1.1));
    let k = b.part("Crane seat", Style::Seat, Bay::Workshop, Mat::Dark, brick, vec![slab(v(0.62, 0.44, 0.3), ZERO)], v(mx, cfl + 0.45, -0.7), QI);
    b.join(k, cf, v(mx, cfl + 0.2, -0.2));
    let k = b.bx("Plan chest", Style::Locker, Bay::Vault, Mat::Wood, brick, v(mx - 1.25, cfl + 0.42, 1.0), v(0.36, 0.4, 0.7));
    b.join(k, cf, v(mx - 0.6, cfl + 0.2, 1.0));
    let k = b.part("Survey level", Style::Gauge, Bay::Vault, Mat::Copper, ochre, vec![bar(v(0.0, 0.0, 0.0), v(0.0, 0.75, 0.0), 0.06), Prim::new(Form::Cone(0.12, 0.17), v(0.17, 0.17, 0.28)).at(v(0.0, 0.88, 0.0), QI)], v(mx + 1.2, cfl + 0.01, 0.9), QI);
    b.join(k, cf, v(mx + 0.9, cfl + 0.2, 0.9));

    // ---- floodlights ----
    for (p, d, on) in [(v(5.6, 1.78, -18.2), v(-0.6, -0.4, 0.7), long[0][5]), (v(-5.6, 1.78, -6.3), v(0.7, -0.5, -0.3), arms[1].3[1][5])] {
        let _ = d;
        let k = b.part("Flood light", Style::Gauge, Bay::Workshop, Mat::Copper, ochre, vec![bar(ZERO, v(0.0, 0.42, 0.0), 0.06), Prim::new(Form::Cone(0.2, 0.27), v(0.27, 0.27, 0.22)).at(v(0.0, 0.6, 0.0), Q::frame(d.norm(), Y))], p, QI);
        b.join(k, on.unwrap(), p + v(0.4, 0.1, 0.0));
    }

    // ---- lights ----
    let (cool, warm, work) = (v(0.8, 0.9, 1.0) * 5.0, v(1.0, 0.76, 0.48) * 6.0, v(1.0, 0.82, 0.55) * 6.0);
    for (name, lo, hi, on, at, d, col) in [
        ("long gallery", v(4.15, -1.7, -18.9), v(7.05, 1.7, -1.3), arms[0].2[1], v(5.6, 1.3, -13.2), v(0.0, -0.8, -0.6), cool),
        ("rigging loft", v(-7.05, -1.7, -12.9), v(-4.15, 1.7, -1.3), arms[1].2[1], v(-5.6, 1.3, -7.2), v(0.0, -0.8, -0.6), warm),
        ("fabrication hall", v(-7.0, -2.6, -0.9), v(7.0, 2.6, 6.9), mid, v(0.0, 2.2, 2.8), v(0.0, -1.0, 0.25), work * 1.7),
        ("switch room", v(-3.1, -2.5, 7.1), v(3.1, 2.5, 10.9), a1, v(0.0, 1.9, 10.8), v(0.0, -0.8, -0.6), warm),
        ("machine room", v(-3.1, -2.5, 11.1), v(3.1, 2.5, 14.9), a2, v(0.0, 1.9, 14.8), v(0.0, -0.8, -0.6), cool),
        ("battery house", v(3.45, 2.75, 1.2), v(5.95, 4.8, 3.95), house, v(4.7, 4.55, 1.7), v(0.0, -0.8, 0.55), warm),
        ("mess", v(-6.25, 2.75, -0.7), v(-2.55, 5.15, 3.9), m1, v(-4.4, 4.7, 3.85), v(0.0, -0.7, -0.7), warm),
        ("control cab", v(-6.15, 5.32, -2.1), v(-2.65, 7.5, 2.1), c1, v(-4.4, 7.2, 2.05), v(0.0, -0.8, -0.6), cool)] {
        b.room(name, lo, hi, 0.0);
        b.lamp(on, at, d, col, lo, hi);
    }
    let _ = (&floor, node, p1, dark);
    for p in &mut b.parts { if matches!(p.name, "Ring frame" | "Cab frame") { p.mat = Mat::Paint; } }
    for p in &mut b.parts { if crate::magnets::steel(p) { if let Some(m) = STEEL.iter().find(|m| m.0 == p.name) { p.mass = m.1; } else { debug_assert!(false, "no mass for {}", p.name); } } }
    b.finish(6, v(-20.0, 14.0, -22.0))
}
