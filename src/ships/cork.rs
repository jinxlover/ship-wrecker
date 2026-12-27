//! Penny Cork, a lifeboat carrier: a short eight-sided hall with rescue boats plugged into its sides, a square boarding
//! trunk on the roof and two engines that do not match, one above the other. Cocked springs throw the boats clear.
use super::*;

type Hole = (f32, f32, f32, f32);
/// A flat wall made of strips that leave rectangular holes: along `u` from `p.0` to `p.1` and up `w` between the heights
/// in `rows`. `wide(h)` narrows a row at height `h`. Holes are given as (low, high) along u, then along w.
fn strips(rows: &[f32], wide: impl Fn(f32) -> (f32, f32), holes: &[Hole], th: f32, at: impl Fn(f32, f32) -> (V3, Q)) -> Vec<Prim> {
    let mut hs: Vec<f32> = rows.to_vec();
    for h in holes { hs.push(h.2); hs.push(h.3); }
    let (lo, hi) = (rows[0], rows[rows.len() - 1]);
    hs.retain(|h| *h >= lo && *h <= hi);
    hs.sort_by(f32::total_cmp);
    hs.dedup_by(|a, b| (*a - *b).abs() < 0.02);
    let mut out = vec![];
    for r in hs.windows(2) {
        let (y0, y1, m) = (r[0], r[1], (r[0] + r[1]) * 0.5);
        let (a, b) = (wide(y0 + 1e-3), wide(y1 - 1e-3));
        let mut cut: Vec<&Hole> = holes.iter().filter(|h| m > h.2 && m < h.3).collect();
        cut.sort_by(|p, q| p.0.total_cmp(&q.0));
        let (mut l0, mut l1) = (a.0, b.0);
        let mut strip = |a0: f32, b0: f32, a1: f32, b1: f32| {
            let c = (a0 + b0 + a1 + b1) * 0.25;
            let e = [a0 - c, b0 - c, a1 - c, b1 - c];
            let hx = e.iter().fold(0.0f32, |a, b| a.max(b.abs()));
            if hx > 0.03 { let (p, q) = at(c, m); out.push(Prim::new(Form::Plate(e), v(hx, th * 0.5, (y1 - y0) * 0.5)).at(p, q)); }
        };
        for h in cut { strip(l0, h.0, l1, h.0); (l0, l1) = (h.1, h.1); }
        strip(l0, a.1, l1, b.1);
    }
    out
}

pub fn build(mut b: Builder) -> Ship {
    let (cream, primer, orange, faded, ink, grey, steel, red, teal) = (c(0xa89c7c), c(0x66705c), c(0xc4541c), c(0x8b8f7a), c(0x2a2d30), c(0x565c5e), c(0x8a9099), c(0x8c3a26), c(0x2f5f63));
    let o = chamfered(0.62, 0.6);
    let st = [Station(-5.2, 1.25, 1.0, 0.0), Station(-3.9, 1.9, 1.55, 0.0), Station(-2.4, 1.9, 1.55, 0.0), Station(0.0, 1.9, 1.55, 0.0), Station(2.8, 1.9, 1.55, 0.0)];
    // only the hall has a valve; the cab empties through the hall door, or at a cut weld
    let hall = b.room("boarding hall", v(-1.75, -1.4, -2.32), v(1.75, 1.4, 2.72), 1.0);
    let cab = b.room("cab", v(-1.6, -1.25, -5.05), v(1.6, 1.25, -2.48), 1.0);

    // ---- walls across the hull ----
    let wall = |b: &mut Builder, name, s: Station, inset: f32, holes: &[Hole], tint| {
        let (hw, hh) = (s.1 - inset, s.2 - inset);
        let rows: Vec<f32> = [-1.0, -0.6, 0.6, 1.0].iter().map(|y| y * hh).collect();
        let q = Q::axes(X, -Z, Y);
        let prims = strips(&rows, |y| { let w = width(&o, y / hh) * hw; (-w, w) }, holes, 0.16, |u, h| (v(u, h, 0.0), q));
        b.part(name, Style::Bulkhead, Bay::Press, Mat::Paint, tint, prims, v(0.0, 0.0, s.0), QI)
    };
    let way = (-0.5f32, 0.55f32, -0.95f32, 0.9f32);
    let slot = (-0.235, 0.235, -1.5, -1.145); // the keel runs through both walls
    let nose = wall(&mut b, "Nose plate", st[0], 0.0, &[(-0.72, 0.72, -0.02, 0.52)], cream);
    let r1 = b.ring(st[1], &o, 0.15, primer);
    let w1 = wall(&mut b, "Cab bulkhead", st[2], 0.15, &[(way.0 - way.1, way.0 + way.1, way.2, way.3), slot], primer);
    let r3 = b.ring(st[3], &o, 0.15, primer);
    let w2 = wall(&mut b, "Aft bulkhead", st[4], 0.15, &[slot], primer);
    b.parts[nose].rooms = [cab, NOROOM];
    b.parts[w1].rooms = [cab, hall];
    b.parts[w2].rooms = [hall, NOROOM];
    let fr = [nose, r1, w1, r3, w2];
    let named = |label, name, t| Some(Skin { label, ..skin(name, t).unwrap() });
    // facets: 1 is the right side, 3 the belly, 5 the left side, 7 the roof. The upright sides are built below, round their holes
    b.loft(&st, &o, &fr, &[cab, cab, hall, hall], |s, i| match (s, i) {
        (1.., 1) | (1.., 5) | (2, 7) => None,
        (0, 7) => named("CORROW", "Cab roof", cream),
        (0, 3) => skin("Cab belly", ink),
        (0, 1) | (0, 5) => named("NO STEP", "Cab side", cream),
        (0, _) => skin("Cab side", cream),
        (1, 7) => named("NO VALVE IN CAB", "Cab roof", red),
        (_, 3) => skin("Belly plate", ink),
        (_, 2) | (_, 4) => skin("Bilge plate", grey),
        (3, 7) => named("12 PERSONS", "Roof plate", cream),
        (2, 0) | (2, 6) => named("CORROW SAFETY SUPPLY", "Shoulder plate", cream),
        (3, 0) | (3, 6) => named("PENNY CORK", "Shoulder plate", cream),
        _ => skin("Shoulder plate", cream),
    });
    // the belly is welded beside the slots, where there is wall to weld to
    let belly: Vec<(usize, usize, f32)> = b.joints.iter().filter(|j| b.parts[j.a].name == "Belly plate" && (j.b == w1 || j.b == w2)).map(|j| (j.a, j.b, j.pos.z)).collect();
    b.joints.retain(|j| !(b.parts[j.a].name == "Belly plate" && (j.b == w1 || j.b == w2)));
    for (i, w, z) in belly { b.seam(i, w, v(0.7, -1.48, z), X, -Y, Z, v(0.3, 0.15, 0.13), Kind::Weld, Line::None, true); }

    // ---- keel and floors ----
    let keel = b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Paint, ink, v(0.0, -1.27, -0.2), v(0.24, 0.13, 3.4));
    b.parts[keel].anchor = true;
    b.join(r1, keel, v(0.6, -0.9, -3.8));
    b.join(w1, keel, v(0.5, -0.9, -2.9));
    b.join(r3, keel, v(0.6, -0.9, 0.0));
    b.join(w2, keel, v(0.5, -0.9, 3.4));
    let cf = b.part("Cab floor", Style::Deck, Bay::Press, Mat::Steel, grey, vec![Prim::new(Form::Plate([-0.85, 0.85, -1.25, 1.25]), v(1.25, 0.05, 0.72))], v(0.0, -1.0, -3.88), QI);
    b.join(cf, r1, v(1.5, -0.4, -3.9));
    b.join(cf, r1, v(-1.5, -0.4, -3.9));
    let fa = b.bx("Hall floor", Style::Deck, Bay::Press, Mat::Steel, grey, v(0.0, -1.0, -1.22), v(1.42, 0.05, 1.07));
    b.join(fa, w1, v(1.2, -0.5, -2.0));
    b.join(fa, r3, v(-1.2, -0.5, -0.4));
    let fb = b.bx("Hall floor", Style::Deck, Bay::Press, Mat::Steel, grey, v(0.0, -1.0, 1.13), v(1.42, 0.05, 0.98));
    b.join(fb, r3, v(1.2, -0.5, 0.4));
    b.join(fb, r3, v(-1.2, -0.5, 0.4));

    // ---- the upright sides, with hatchways for the boats and ports for the springs ----
    const FRONT: f32 = -1.15; // middle of the front boats
    const REAR: f32 = 1.2;
    const SF: f32 = -2.85; // springs
    const SR: f32 = 2.45;
    let port = |z: f32| (z - 0.165, z + 0.165, -0.165, 0.165);
    let hatch = |z: f32| (z - 0.8, z + 0.8, -0.58, 0.58);
    let mut sides = [[0usize; 3]; 2];
    for (k, s) in [(0usize, 1.0f32), (1, -1.0)] {
        // u runs along the ship, so that from outside the text reads the right way round
        for (j, name, z0, z1, room, holes) in [(0usize, "Cab wall", -3.9f32, -2.4f32, cab, vec![port(SF)]), (1, "Hall wall", -2.4, 0.0, hall, vec![hatch(FRONT)]), (2, "Hall wall", 0.0, 2.8, hall, vec![hatch(REAR), port(SR)])] {
            let (mz, hz) = ((z0 + z1) * 0.5, (z1 - z0) * 0.5 - 0.018);
            let hs: Vec<Hole> = holes.iter().map(|h: &Hole| if s > 0.0 { (h.0 - mz, h.1 - mz, h.2, h.3) } else { (mz - h.1, mz - h.0, h.2, h.3) }).collect();
            let prims = strips(&[-0.912, 0.912], |_| (-hz, hz), &hs, 0.14, |u, h| (v(u, 0.0, h), QI));
            let i = b.part(name, Style::Skin, Bay::Press, Mat::Paint, cream, prims, v(s * 1.83, 0.0, mz), Q::axes(Z * s, X * s, Y));
            b.parts[i].rooms = [room, NOROOM];
            b.parts[i].param = [s, j as f32, 0.0, 0.0];
            let ends: [(usize, f32); 2] = [[(1, -3.72), (2, -2.56)], [(2, -2.24), (3, -0.19)], [(3, 0.19), (4, 2.64)]][j];
            for (f, z) in ends { for y in [-0.62f32, 0.62] { b.seam(i, fr[f], v(s * 1.83, y, z), Y, X * s, Z, v(0.24, 0.15, 0.13), Kind::Weld, Line::None, true); } }
            sides[k][j] = i;
        }
    }

    // ---- launch gear ----
    let bx = |x0: f32, x1: f32, y0: f32, y1: f32, z0: f32, z1: f32, m: V3| Prim::new(Form::Box, v((x1 - x0).abs(), y1 - y0, (z1 - z0).abs()) * 0.5).at(v(x0 + x1, y0 + y1, z0 + z1) * 0.5 - m, QI);
    // place: side, middle of the boat, spring, room of the foot, number, older boat, a boat at all
    for (s, zc, zs, room, n, old, boat) in [(1.0f32, FRONT, SF, cab, 1, false, true), (1.0, REAR, SR, hall, 2, false, true), (-1.0, REAR, SR, hall, 3, true, true), (-1.0, FRONT, SF, cab, 4, false, false)] {
        let side = sides[if s > 0.0 { 0 } else { 1 }][if zc < 0.0 { 1 } else { 2 }];
        let into = if zs < zc { -1.0f32 } else { 1.0 }; // from the boat towards its spring
        // a hatchway is held by one collar on each side
        let collars = |b: &mut Builder, i: usize| for k in [-1.0f32, 1.0] { b.seam(i, side, v(s * 1.97, k * into * 0.2, zc + k * into * 0.93), Y, X * s, Z, v(0.22, 0.16, 0.14), Kind::Collar, Line::None, true); };
        // the post stands on the keel and carries one spring, nothing else
        let m = v(s * 1.13, 0.0, zs);
        let mut l = vec![bx(s * 1.06, s * 1.2, -1.14, 0.36, zs - 0.09, zs + 0.09, m), bx(s * 0.06, s * 1.07, -1.14, -0.98, zs - 0.09, zs + 0.09, m)];
        // a hood round the foot, open to the front, and in the narrow cab to the middle too
        let (z0, z1) = if zc > 0.0 { (zs - 0.5, zs + 0.2) } else { (zs - 0.36, zs + 0.2) };
        let x0 = if zc > 0.0 { 0.94 } else { 1.0 };
        for (y0, y1) in [(0.42, 0.47), (-0.47, -0.42)] { l.push(bx(s * x0, s * 1.62, y0, y1, z0, z1, m)); }
        for (y0, y1) in [(0.18, 0.42), (-0.42, -0.18)] { l.push(bx(s * 1.57, s * 1.62, y0, y1, z0, z1, m)); }
        for (a, c) in [(z0, zs - 0.18), (zs + 0.18, z1)] { l.push(bx(s * 1.57, s * 1.62, -0.18, 0.18, a, c, m)); }
        l.push(bx(s * x0, s * 1.57, -0.42, 0.42, z1 - 0.05, z1, m));
        if zc > 0.0 { l.push(bx(s * 0.94, s * 0.99, -0.42, 0.42, z0, z1 - 0.05, m)); }
        let post = b.part("Spring post", Style::Pylon, Bay::Workshop, Mat::Paint, grey, l, m, QI);
        // the weld keeps to the front of the post, out of line with the keel slots in both walls
        b.seam(post, keel, v(s * 0.24, -1.06, zs - 0.1), X, Y, Z, v(0.28, 0.14, 0.12), Kind::Bracket, Line::None, false);
        // the spring's own frame has z outward and sits at its head, where it pushes
        let r = Q::frame(X * s, Y);
        let cone = |x0: f32, x1: f32, a: f32| Prim::new(Form::Cone(a, a), v(a, a, (x1 - x0) * 0.5)).at(v(0.0, 0.0, (x0 + x1) * 0.5 - 2.7), QI);
        let coil = vec![cone(1.22, 2.6, 0.15), cone(1.91, 1.99, 0.24), cone(2.6, 2.7, 0.24)];
        let (foot, fh) = (v(s * 1.21, 0.0, zs - 0.05), v(0.32, 0.16, 0.15));
        // rail under the place
        let m = v(s * 2.6, -0.8, zc);
        let mut l = vec![bx(s * 1.91, s * 2.0, -0.91, -0.68, zc - 0.62, zc + 0.62, m), bx(s * 3.6, s * 3.74, -0.91, -0.8, zc - 0.46, zc + 0.46, m)];
        for z in [-0.4f32, 0.4] { l.push(bx(s * 2.0, s * 3.85, -0.8, -0.68, zc + z - 0.06, zc + z + 0.06, m)); }
        for z in [-0.4f32, 0.4] { let (p, q) = (v(s * 1.98, -1.22, zc + z), v(s * 3.4, -0.84, zc + z)); l.push(Prim::new(Form::Box, v(0.045, 0.045, (q - p).len() * 0.5)).at((p + q) * 0.5 - m, Q::frame(q - p, Y))); }
        let rail = b.part("Launch rail", Style::Cradle, Bay::Press, Mat::Paint, ink, l, m, QI);
        for z in [-0.72f32, 0.72] { b.join(rail, side, v(s * 2.3, -1.1, zc + z)); }
        if boat {
            // one piece: flange, shell, nose, and the arm the spring pushes on
            let at = v(s * 3.4, 0.0, zc);
            let lx = |dz: f32| -s * dz; // ship z to the boat's own x
            let bz = |x0: f32, x1: f32| ((x0 + x1) * 0.5 - 3.4, (x1 - x0) * 0.5);
            let (f, g, h) = (bz(1.915, 2.05), bz(2.05, 4.2), bz(4.2, 4.95));
            let dz = zs - zc;
            let mut l = vec![
                Prim::new(Form::Cone(0.74, 0.76), v(0.76, 0.76, g.1)).at(v(0.0, 0.0, g.0), QI),
                Prim::new(Form::Cone(0.76, 0.36), v(0.76, 0.76, h.1)).at(v(0.0, 0.0, h.0), QI),
                Prim::new(Form::Box, v(0.9, 0.655, f.1)).at(v(0.0, 0.0, f.0), QI),
            ];
            let (p, q) = (dz.abs() + 0.2, 0.68);
            l.push(Prim::new(Form::Box, v((p - q) * 0.5, 0.11, 0.075)).at(v(lx(into * (p + q) * 0.5), 0.0, 2.79 - 3.4), QI));
            let (u, w) = (v(lx(into * 0.7), 0.0, 3.75 - 3.4), v(lx(into * (dz.abs() + 0.05)), 0.0, 2.88 - 3.4));
            l.push(Prim::new(Form::Box, v(0.05, 0.05, (w - u).len() * 0.5)).at((u + w) * 0.5, Q::frame(w - u, Y)));
            // its spring is built into the arm
            for q in coil { l.push(Prim { pos: q.pos + v(lx(dz), 0.0, 2.7 - 3.4), ..q }); }
            let i = b.part("Rescue boat", Style::Boat, Bay::Workshop, Mat::Paint, if old { faded } else { orange }, l, at, r);
            b.parts[i].rooms = [hall, NOROOM];
            b.parts[i].param = [n as f32, if old { 1.0 } else { 0.0 }, room as f32, 0.0];
            b.label(i, ["BOAT 1", "BOAT 2", "BOAT 3"][n - 1]);
            // a boat can plug two rooms, so the port of its spring is dealt with when it goes, not by this seam
            b.seam(i, post, foot, Y, -Z, X, fh, Kind::Bracket, Line::None, room == hall);
            collars(&mut b, i);
            b.join_as(i, rail, v(s * 3.2, -0.9, zc + 1.2), Kind::Latch, Line::None);
            if old { b.join_as(i, rail, v(s * 3.2, -0.9, zc - 1.2), Kind::Latch, Line::None); }
        } else {
            let spring = b.part("Launch spring", Style::Spring, Bay::Workshop, Mat::Steel, steel, coil, v(s * 2.7, 0.0, zs), r);
            b.parts[spring].rooms = [room, NOROOM];
            b.seam(spring, post, foot, Y, -Z, X, fh, Kind::Bracket, Line::None, true);
            let y = 0.655;
            let p = [v(s * 2.03, -y, zc - 0.9), v(s * 2.03, y, zc - 0.9), v(s * 2.03, y, zc + 0.9), v(s * 2.03, -y, zc + 0.9)];
            let i = b.panel(Skin { label: "PLACE 4 CLOSED", ..skin("Blank plate", faded).unwrap() }, p, X * s, 0.115, 0.0);
            b.label(i, "PLACE 4 CLOSED");
            b.parts[i].rooms = [hall, NOROOM];
            collars(&mut b, i);
            let m = v(s * 2.3, 0.37, zs);
            let strap = b.part("Spring strap", Style::Pylon, Bay::Workshop, Mat::Paint, red, vec![bx(s * 1.91, s * 2.74, 0.32, 0.42, zs - 0.09, zs + 0.09, m), bx(s * 1.91, s * 1.97, 0.4, 0.52, zs - 0.09, zs + 0.09, m), bx(s * 2.6, s * 2.74, 0.245, 0.33, zs - 0.07, zs + 0.07, m)], m, QI);
            b.seam(strap, sides[1][0], v(s * 1.94, 0.51, zs), Z, X * s, Y, v(0.14, 0.12, 0.1), Kind::Weld, Line::None, false);
            b.seam(spring, strap, v(s * 2.72, 0.25, zs), Z, X * s, Y, v(0.11, 0.1, 0.08), Kind::Bracket, Line::None, false);
        }
    }

    // ---- boarding trunk ----
    let q = Q::axes(X, Y, Z);
    let prims = strips(&[-1.182, 1.182], |_| (-1.16, 1.16), &[(-0.54, 0.54, -0.34, 0.74)], 0.14, |u, h| (v(u, 0.0, h), q));
    let roof = b.part("Roof plate", Style::Skin, Bay::Press, Mat::Paint, cream, prims, v(0.0, 1.48, -1.2), QI);
    b.parts[roof].rooms = [hall, NOROOM];
    b.parts[roof].param = [0.0, 2.0, 0.0, 0.0];
    for (f, z) in [(w1, -2.2f32), (r3, -0.2)] { b.seam(roof, f, v(0.0, 1.48, z), X, Y, Z, v(0.38, 0.15, 0.13), Kind::Weld, Line::None, true); }
    let (y0, y1, zt) = (1.56, 3.06, -1.0f32);
    let mut tr = vec![];
    for (out, a) in [(-Z, X), (X, Z), (Z, X), (-X, Z)] {
        let w = if out.z != 0.0 { 0.68 } else { 0.56 };
        let m = v(0.0, 0.0, zt) + out * 0.68;
        let p = [m - a * w + Y * y0, m + a * w + Y * y0, m + a * w + Y * y1, m - a * w + Y * y1];
        let i = b.panel(Skin { label: if out.z > 0.0 { "VENT HALL FIRST" } else { "" }, ..skin("Trunk wall", orange).unwrap() }, p, out, 0.12, 0.0);
        b.label(i, if out.z > 0.0 { "VENT HALL FIRST" } else { "" });
        b.parts[i].rooms = [hall, NOROOM];
        let k = b.join_as(i, roof, m + out * 0.6 + Y * (y0 + 0.4), Kind::Weld, Line::None);
        b.joints[k].seal = true;
        tr.push(i);
    }
    for (i, k, d) in [(0, 1, v(1.0, 0.0, -1.0)), (2, 3, v(-1.0, 0.0, 1.0))] { let n = d.norm(); b.seam(tr[i], tr[k], v(0.0, 2.4, zt) + d * 0.68, Y, n, Y.cross(n), v(0.3, 0.15, 0.17), Kind::Bracket, Line::None, false); }
    let lid = b.bx("Trunk lid", Style::Skin, Bay::Press, Mat::Paint, faded, v(0.0, 3.13, zt), v(0.74, 0.06, 0.74));
    b.label(lid, "LID BOLTED");
    b.parts[lid].rooms = [hall, NOROOM];
    for x in [-1.0f32, 1.0] { b.seam(lid, tr[if x > 0.0 { 1 } else { 3 }], v(x * 0.77, 3.07, zt), Z, X * x, Y, v(0.24, 0.12, 0.13), Kind::Bracket, Line::None, true); }

    // ---- hall ----
    b.door("Cab door", w1, way, 1.0, 1.0, [cab, hall], red);
    let roof2 = (0..b.parts.len()).find(|&i| b.parts[i].name == "Roof plate" && b.parts[i].pos.z > 0.0).unwrap();
    let valve = b.bx("Air valve", Style::Valve, Bay::Workshop, Mat::Paint, c(0x3d7fb5), v(0.0, 1.92, -0.14), v(0.22, 0.22, 0.17));
    b.role(valve, Role::AirValve);
    b.parts[valve].rooms = [hall, NOROOM];
    b.join(valve, tr[2], v(0.7, 2.0, 0.0));
    let gp = b.rod("Grab post", Style::Mast, Bay::Workshop, Mat::Steel, steel, v(0.0, -0.95, 0.33), v(0.0, 1.4, 0.33), 0.045, 0.045);
    b.join(gp, fb, v(0.5, -0.6, 0.6));
    b.join(gp, roof2, v(0.5, 1.1, 0.6));
    // two rails overhead, joined across the middle
    let mut l: Vec<Prim> = [-0.72f32, 0.72].iter().map(|&x| Prim::new(Form::Cone(0.04, 0.04), v(0.04, 0.04, 2.5)).at(v(x, 0.0, 0.0), QI)).collect();
    l.push(Prim::new(Form::Cone(0.04, 0.04), v(0.04, 0.04, 0.7)).at(v(0.0, 0.0, 0.45), Q::frame(X, Y)));
    let g = b.part("Grab rails", Style::Pipe, Bay::Workshop, Mat::Steel, c(0xc98f1e), l, v(0.0, 1.09, 0.2), QI);
    b.join(g, w1, v(-0.72, 0.6, -2.0));
    b.join(g, w2, v(0.72, 0.6, 2.4));
    for x in [-0.72f32, 0.72] {
        let t = b.bx("Folding bench", Style::Bench, Bay::Workshop, Mat::Rubber, ink, v(x.signum() * 1.36, -0.2, 0.0), v(0.2, 0.42, 0.33));
        b.seam(t, r3, v(x.signum() * 1.55, 0.25, 0.0), Z, X * -x.signum(), Y, v(0.24, 0.12, 0.13), Kind::Bracket, Line::None, false);
    }
    let rl = b.bx("Ration locker", Style::Locker, Bay::Vault, Mat::Paint, teal, v(0.0, 0.3, 2.53), v(0.6, 0.42, 0.17));
    b.join(rl, w2, v(0.0, 1.0, 2.2));
    let vl = b.bx("Vest locker", Style::Locker, Bay::Vault, Mat::Paint, orange, v(-1.4, -0.15, -2.14), v(0.25, 0.78, 0.15));
    b.join(vl, fa, v(-0.9, -0.7, -1.9));
    let sb = b.bx("Stretcher", Style::Bunk, Bay::Workshop, Mat::Dark, grey, v(-0.98, -0.77, 1.2), v(0.34, 0.17, 0.86));
    b.join(sb, fb, v(-0.3, -0.7, 1.2));
    for (name, label, tint, x, z, f) in [("Flare crate", "FLARES", red, 0.98f32, -1.25f32, fa), ("Medical crate", "MEDICAL", c(0xb9b5a6), 0.98, 1.25, fb), ("Ration crate", "RATIONS", teal, -0.98, -1.15, fa)] {
        let k = b.crate_(name, tint, v(x, -0.75, z), v(0.32, 0.19, 0.46));
        b.label(k, label);
        b.join(k, f, v(x * 0.3, -0.7, z));
    }

    // ---- cab ----
    let win = b.bx("Cab window", Style::Glass, Bay::Vault, Mat::Glass, c(0xbfd9e6), v(0.0, 0.25, -5.33), v(0.78, 0.045, 0.33));
    b.parts[win].rot = Q::axes(X, -Z, Y);
    b.parts[win].rooms = [cab, NOROOM];
    for x in [-1.0f32, 1.0] { let k = b.join(win, nose, v(x * 1.2, 0.25, -5.7)); b.joints[k].seal = true; }
    let helm = b.bx("Helm console", Style::Console, Bay::Workshop, Mat::Dark, grey, v(0.0, -0.6, -4.42), v(0.6, 0.35, 0.18));
    b.join(helm, cf, v(0.9, -0.7, -3.9));
    let seat = b.bx("Helm seat", Style::Seat, Bay::Workshop, Mat::Rubber, ink, v(0.0, -0.45, -3.94), v(0.27, 0.5, 0.25));
    b.join(seat, cf, v(0.6, -0.7, -3.6));
    let set = b.bx("Radio set", Style::Radio, Bay::Workshop, Mat::Dark, teal, v(1.28, 0.45, -3.9), v(0.24, 0.3, 0.3));
    b.join(set, r1, v(1.0, 0.0, -3.9));
    let lk = b.bx("Suit locker", Style::Locker, Bay::Vault, Mat::Paint, grey, v(-1.0, -0.3, -3.98), v(0.24, 0.64, 0.3));
    b.join(lk, cf, v(-0.5, -0.7, -3.95));

    // ---- engines, one above the other so the boats have the sides ----
    let mount = b.bx("Engine mount", Style::Pylon, Bay::Press, Mat::Paint, grey, v(0.0, 0.05, 3.04), v(0.42, 1.12, 0.15));
    b.join(mount, w2, v(0.9, 0.7, 3.1));
    b.join(mount, w2, v(-0.9, -0.4, 3.1));
    for (name, y, r, z1, z2, r0, r1) in [("Tug engine", -0.32f32, 0.8f32, 4.9f32, 6.1f32, 0.45f32, 0.76f32), ("Trim engine", 1.0, 0.45, 4.45, 5.4, 0.25, 0.43)] {
        let e = b.rod(name, Style::Engine, Bay::Workshop, Mat::Steel, steel, v(0.0, y, 3.2), v(0.0, y, z1), r, r);
        b.join(e, mount, v(if r > 0.6 { -1.3 } else { 0.9 }, y, 3.2));
        let n = b.bell("Engine bell", v(0.0, y, z1), v(0.0, y, z2), r0, r1);
        b.join(n, e, v(0.5, if r > 0.6 { y - 0.6 } else { y + 0.4 }, z1 + 0.3));
    }
    for x in [-1.0f32, 1.0] {
        let t = b.rod("Air bottle", Style::Tank, Bay::Workshop, Mat::Paint, if x > 0.0 { teal } else { faded }, v(x * 1.35, 0.35, 2.9), v(x * 1.35, 0.35, 4.5), 0.27, 0.27);
        b.join(t, w2, v(x * 1.35, 0.9, 3.1));
    }
    let mast = b.rod("Radio mast", Style::Mast, Bay::Workshop, Mat::Steel, steel, v(0.75, 1.56, 2.4), v(0.75, 3.7, 2.4), 0.08, 0.035);
    b.join(mast, roof2, v(1.0, 2.0, 2.9));
    let lamp = b.rod("Search light", Style::Gauge, Bay::Workshop, Mat::Dark, ink, v(-0.75, 1.8, 2.25), v(-0.75, 1.8, 2.7), 0.2, 0.24);
    b.join(lamp, roof2, v(-1.2, 1.7, 2.4));

    // ---- lights ----
    let (cold, warm) = (v(0.82, 0.92, 0.86) * 3.6, v(1.0, 0.74, 0.44) * 3.6);
    b.lamp(w1, v(0.0, 1.2, -2.2), v(0.0, -0.8, 0.5), cold, v(-1.76, -1.41, -2.32), v(1.76, 1.41, 0.0));
    b.lamp(w2, v(0.0, 1.2, 2.6), v(0.0, -0.8, -0.5), warm, v(-1.76, -1.41, 0.0), v(1.76, 1.41, 2.72));
    b.lamp(w1, v(0.0, 1.2, -2.6), v(0.0, -0.8, -0.5), warm, v(-1.76, -1.41, -5.1), v(1.76, 1.41, -2.48));
    b.finish(5, v(6.4, 3.2, 11.5))
}
