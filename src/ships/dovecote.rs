//! Slate Dovecote, a prison transport: four cells and a tall store on one side of a gallery, three shut landings, one door circuit fed from both ends.
//! Laid out here with the cells at +x, then mirrored, so they face the Press.
use super::*;

/// The three landings start at these heights along z. Each is 3.5 m long.
const BAYS: [f32; 3] = [-4.0, -0.5, 3.0];
const BAY: f32 = 3.5;
/// Half width and half height of every doorway on the ship.
const DW: f32 = 0.58;
const DH: f32 = 0.95;
/// Inner and outer face of the gallery wall the cells bolt to.
const WALL: f32 = 1.46;
const HULL: f32 = 1.6;
/// Outer end of the cells, and half the height of the block.
const END: f32 = 4.6;
const TALL: f32 = 3.1;

/// Move everything built since `p0` and `j0` sideways, and seat its seams again.
fn shift(b: &mut Builder, p0: usize, j0: usize, d: V3) {
    for p in &mut b.parts[p0..] { p.pos += d; }
    for k in j0..b.joints.len() {
        b.joints[k].pos += d;
        let (pos, rot) = (b.joints[k].pos, b.joints[k].rot);
        b.joints[k].on = [b.joints[k].a, b.joints[k].b].map(|i| { let p = &b.parts[i]; (i, p.rot.inv(pos - p.pos), p.rot.conj().mul(rot)) });
    }
}
/// Swap port and starboard. Every shape is its own mirror image, so only places, turns and slanted plates change.
fn mirror(b: &mut Builder) {
    let p = |a: V3| v(-a.x, a.y, a.z);
    let q = |a: Q| Q { x: a.x, y: -a.y, z: -a.z, w: a.w };
    for i in &mut b.parts {
        i.pos = p(i.pos); i.rot = q(i.rot); i.slide = p(i.slide);
        for s in &mut i.prims {
            s.pos = p(s.pos); s.rot = q(s.rot);
            if let Form::Plate(e) = s.form { s.form = Form::Plate([-e[1], -e[0], -e[3], -e[2]]); }
        }
    }
    for j in &mut b.joints { j.pos = p(j.pos); j.rot = q(j.rot); for o in &mut j.on { o.1 = p(o.1); o.2 = q(o.2); } }
    for r in &mut b.rooms { (r.lo.x, r.hi.x) = (-r.hi.x, -r.lo.x); }
    for l in &mut b.lamps { l.pos = p(l.pos); l.dir = p(l.dir); l.at = p(l.at); (l.lo.x, l.hi.x) = (-l.hi.x, -l.lo.x); }
}
/// A length of door cable with branches, all one part.
fn cable(b: &mut Builder, paths: &[&[V3]]) -> usize {
    let (r, mid) = (0.08, paths[0][0]);
    let prims = paths.iter().flat_map(|p| p.windows(2)).map(|w| {
        let d = w[1] - w[0];
        Prim::new(Form::Cone(r, r), v(r, r, d.len() * 0.5 + r * 0.6)).at((w[0] + w[1]) * 0.5 - mid, Q::frame(d, if d.norm().y.abs() > 0.9 { X } else { Y }))
    }).collect();
    let i = b.part("Power run", Style::Wire, Bay::Workshop, Mat::Rubber, c(0x1c1d20), prims, mid, QI);
    b.parts[i].role = Role::Wire;
    i
}
fn sealed(b: &mut Builder, j: usize) { b.joints[j].seal = true; }
fn valve(b: &mut Builder, on: usize, at: V3, out: V3, room: u8, hint: V3) {
    let i = b.rod("Air valve", Style::Valve, Bay::Workshop, Mat::Paint, c(0x2f6fb0), at, at + out * 0.36, 0.19, 0.19);
    b.role(i, Role::AirValve);
    b.parts[i].rooms = [room, NOROOM];
    // a small bracket, so it does not hide the wheel
    let j = b.join(i, on, at + hint);
    b.joints[j].half = v(0.2, 0.1, 0.1);
}

pub fn build(mut b: Builder) -> Ship {
    let (slate, dark, pale, chalk, ink, mint, steel, ochre, blue) = (c(0x5b636b), c(0x3b4248), c(0x7f878b), c(0xb9bcb6), c(0x24272b), c(0x8fa596), c(0x8c949c), c(0xa8842f), c(0x40566b));
    let six = vec![(0.62f32, 1.0f32), (1.0, 0.55), (1.0, -1.0), (-1.0, -1.0), (-1.0, 0.55), (-0.62, 1.0)];
    let buff = c(0xa79f86);
    let square = vec![(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)];
    let named = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });

    let guard = b.room("guard post", v(-2.46, -3.56, -11.92), v(2.46, 0.76, -7.07), 1.0);
    let neck = b.room("neck", v(-1.46, -2.96, -6.93), v(1.46, -0.04, -4.07), 0.0);
    let bay: Vec<u8> = ["landing 1", "landing 2", "landing 3"].iter().zip(BAYS).map(|(n, z)| b.room(n, v(-WALL, -2.96, z + 0.07), v(WALL, 2.96, z + BAY - 0.07), 1.0)).collect();
    // two cells to a landing, the lower one first. The last landing has one store, both tiers high
    let tier = |k: usize| if k == 4 { (-3.0f32, 3.0f32, -1.5f32) } else if k % 2 == 0 { (-3.0f32, -0.2f32, -1.5f32) } else { (0.2, 3.0, 1.5) };
    let span = |k: usize| { let z = BAYS[k / 2]; (z + 0.3, z + 3.1) };
    let cell: Vec<u8> = ["cell 1", "cell 2", "cell 3", "cell 4", "store"].iter().enumerate().map(|(k, n)| {
        let ((y0, y1, _), (z0, z1)) = (tier(k), span(k));
        b.room(n, v(WALL + 0.07, y0 + 0.14, z0 + 0.14), v(END - 0.14, y1 - 0.14, z1 - 0.14), if k == 3 { 0.0 } else { 1.0 })
    }).collect();
    let plant = b.room("plant room", v(-1.7, -3.3, 6.57), v(4.7, 3.3, 9.32), 1.0);

    // ---- plant room: a wedge behind the block, built on the middle line and moved across to sit behind the weight ----
    let ps = [Station(6.5, 3.4, 3.5, 0.0), Station(9.4, 1.7, 1.7, 0.0)];
    let low = |x: f32| (x, DW, -1.5 - DH, -1.5 + DH);
    let high = |x: f32| (x, DW, 1.5 - DH, 1.5 + DH);
    let pw = b.bulkhead("Plant wall", ps[0], &square, 0.0, 0.14, slate, Some(high(-2.0)));
    let stern = b.bulkhead("Stern plate", ps[1], &square, 0.0, 0.16, dark, None);
    b.parts[pw].rooms = [bay[2], plant];
    b.parts[stern].rooms = [plant, NOROOM];
    b.loft(&ps, &square, &[pw, stern], &[plant], |_, i| match i { 0 => named("Wedge plate", slate, "SUPPLY 2"), 1 => skin("Wedge plate", ink), _ => skin("Wedge plate", slate) });
    shift(&mut b, pw, 0, X * 1.5);

    // ---- guard post, neck, gallery ----
    let gs = [Station(-12.0, 1.9, 1.5, -1.5), Station(-10.2, 2.6, 2.3, -1.4), Station(-7.0, 2.6, 2.3, -1.4)];
    let bow = b.bulkhead("Bow plate", gs[0], &six, 0.0, 0.16, slate, Some(low(0.0)));
    let gf = b.ring(gs[1], &six, 0.15, dark);
    let gw = b.bulkhead("Guard wall", gs[2], &six, 0.0, 0.14, dark, Some(low(0.5)));
    b.parts[bow].rooms = [guard, NOROOM];
    b.parts[gw].rooms = [guard, neck];
    let gsk = b.loft(&gs, &six, &[bow, gf, gw], &[guard, guard], |s, i| match (s, i) {
        (0, 0) | (0, 4) | (0, 5) => glazed("Guard window"),
        (0, _) => skin("Bow panel", dark),
        (1, 1) | (1, 3) => named("Side plate", slate, "OSTRAND CUSTODY"),
        (1, 2) => skin("Belly plate", ink),
        (1, 5) => named("Roof plate", pale, "SUPPLY 1"),
        _ => skin("Shoulder plate", pale),
    });
    let fw = b.bulkhead("Block front", Station(-4.0, 2.0, TALL, 0.0), &square, 0.0, 0.14, slate, Some(low(-0.5)));
    b.parts[fw].rooms = [neck, bay[0]];
    let nsk = b.loft(&[Station(-7.0, HULL, HULL, -1.5), Station(-4.0, HULL, HULL, -1.5)], &square, &[gw, fw], &[neck], |_, i| skin(["Neck side", "Neck floor", "Neck side", "Neck roof"][i], if i == 1 { ink } else { dark }));
    let bs: Vec<Station> = [-4.0, -0.5, 3.0, 6.5].iter().map(|&z| Station(z, HULL, TALL, 0.0)).collect();
    let w1 = b.bulkhead("Landing wall", bs[1], &square, 0.15, 0.14, mint, Some(high(-0.5)));
    let w2 = b.bulkhead("Landing wall", bs[2], &square, 0.15, 0.14, buff, Some(low(-0.5)));
    b.parts[w1].rooms = [bay[0], bay[1]];
    b.parts[w2].rooms = [bay[1], bay[2]];
    let gal = b.loft(&bs, &square, &[fw, w1, w2, pw], &bay, |s, i| match (s, i) {
        (_, 0) => None,
        (_, 1) => skin("Belly plate", ink),
        (s, 2) => named("Block wall", slate, ["COTE", "DOVE", "SLATE"][s]),
        _ => skin("Roof plate", pale),
    });

    // ---- the wall the cells bolt to, one panel for each cell, with its door ----
    let turn = Q::axes(Z, Y, -X);
    let mut berth = vec![];
    for k in 0..5 {
        let (z, (_, _, yc)) = (BAYS[k / 2], tier(k));
        let (a, e) = (z + if k < 2 { 0.08 } else { 0.01 }, z + BAY - if k > 3 { 0.08 } else { 0.01 });
        let m = (a + e) * 0.5;
        let w = b.bulkhead(if k == 4 { "Store front" } else { "Cell front" }, if k == 4 { Station(0.0, (e - a) * 0.5, 2.95, 0.0) } else { Station(0.0, (e - a) * 0.5, 1.47, yc.signum() * 1.48) }, &square, 0.0, 0.14, [mint, mint, buff, buff, pale][k], Some((z + 1.0 - m, DW, yc - DH, yc + DH)));
        b.parts[w].pos = v(1.53, if k == 4 { 0.0 } else { yc.signum() * 1.48 }, m);
        b.parts[w].rot = turn;
        b.parts[w].rooms = [bay[k / 2], cell[k]];
        for &y in if k == 4 { &[-1.0f32, 1.0][..] } else if yc > 0.0 { &[1.0][..] } else { &[-1.0][..] } {
        for (f, zz, s) in [(if k < 2 { fw } else if k < 4 { w1 } else { w2 }, z, 1.0f32), (if k < 2 { w1 } else if k < 4 { w2 } else { pw }, z + BAY, -1.0)] {
            // the seam sits in the corner, seen from the landing
            let j = b.join_as(w, f, v(1.0, y * 2.0, zz + s * 0.5), Kind::Weld, Line::None);
            sealed(&mut b, j);
        }
        let (rf, yy) = if y > 0.0 { (gal[k / 2][3], 2.7) } else { (gal[k / 2][1], -2.7) };
        let j = b.join_as(w, rf.unwrap(), v(1.0, yy, z + 2.1), Kind::Weld, Line::None);
        sealed(&mut b, j);
        }
        if k % 2 == 1 { let j = b.join_as(w, berth[k - 1], v(1.0, 0.15, z + 3.32), Kind::Weld, Line::None); sealed(&mut b, j); }
        berth.push(w);
        // the door slides aft along the wall
        let d = b.part("Cell door", Style::Door, Bay::Workshop, Mat::Paint, slate, vec![Prim::new(Form::Box, v(DW + 0.08, DH + 0.06, 0.055))], v(WALL - 0.065, yc, z + 1.0), turn);
        b.parts[d].role = Role::Door;
        b.parts[d].label = ["CELL 1", "CELL 2", "CELL 3", "CELL 4", "STORE"][k];
        b.parts[d].slide = Z * (DW * 2.0 + 0.1);
        b.parts[d].rooms = [bay[k / 2], cell[k]];
        b.seam(d, w, v(WALL - 0.05, yc + DH + 0.05, z + 1.35), Z, -X, Y, v(0.3, 0.1, 0.1), Kind::Bracket, Line::None, false);
    }
    // each door opens the other way up from the last: low, low, high, low, high
    let d0 = b.door("Loading door", bow, low(0.0), -1.0, 1.0, [guard, NOROOM], ochre);
    b.door("Guard door", gw, low(0.5), -1.0, -1.0, [guard, neck], ochre);
    let d1 = b.door("Landing door", fw, low(-0.5), -1.0, 1.0, [neck, bay[0]], ochre);
    let d2 = b.door("Landing door", w1, high(-0.5), -1.0, 1.0, [bay[0], bay[1]], ochre);
    let d3 = b.door("Landing door", w2, low(-0.5), -1.0, 1.0, [bay[1], bay[2]], ochre);
    b.door("Plant door", pw, high(-0.5), -1.0, 1.0, [bay[2], plant], ochre);
    for (i, s) in [(d0, "KEEP CLEAR"), (d1, "LANDING 1"), (d2, "LANDING 2"), (d3, "LANDING 3"), (fw, "|1"), (w1, "1|2"), (w2, "2|3"), (pw, "3|")] { b.label(i, s); }

    // ---- keel, rail and braces ----
    let kb = |b: &mut Builder, z0: f32, z1: f32| b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Paint, ink, v(0.0, -3.3, (z0 + z1) * 0.5), v(0.3, 0.19, (z1 - z0) * 0.5));
    let (k0, keel, k2) = (kb(&mut b, -6.92, -2.26), kb(&mut b, -2.24, 4.74), kb(&mut b, 4.76, 6.42));
    b.parts[keel].anchor = true;
    for (k, f, z, s) in [(k0, gw, -6.6, 1.0f32), (k0, nsk[0][1].unwrap(), -5.5, -1.0), (k0, gal[0][1].unwrap(), -3.0, 1.0), (keel, gal[0][1].unwrap(), -1.4, -1.0), (keel, gal[1][1].unwrap(), 0.3, 1.0), (keel, gal[1][1].unwrap(), 2.2, -1.0), (keel, gal[2][1].unwrap(), 3.9, 1.0), (k2, gal[2][1].unwrap(), 5.4, -1.0), (k2, pw, 6.0, 1.0)] { b.join(k, f, v(0.8 * s, -3.4, z)); }
    b.join(k0, keel, v(0.8, -3.6, -2.25));
    b.join(keel, k2, v(-0.8, -3.6, 4.75));
    for (p, q) in [(v(1.2, 0.5, -6.86), v(1.2, 2.3, -4.14)), (v(-1.2, 0.5, -6.86), v(-1.2, 2.3, -4.14)), (v(2.0, -1.5, -6.9), v(1.82, -1.5, -4.1)), (v(-2.0, -1.5, -6.9), v(-1.82, -1.5, -4.1))] {
        let t = b.beam("Truss brace", Style::Truss, Bay::Press, Mat::Paint, ochre, p, q, 0.09, 0.09);
        let o = v(p.x.signum() * 0.6, 0.3, 0.0);
        b.join(t, gw, p + o + Z * 0.3);
        b.join(t, fw, q + o - Z * 0.3);
    }
    let rail = b.bx("Cell rail", Style::Beam, Bay::Press, Mat::Paint, ink, v(4.05, 0.0, -0.425), v(0.15, 0.185, 3.555));
    for (z, w) in [(-3.86, berth[1]), (-0.5, berth[1]), (3.0, berth[3])] {
        let r = b.bx("Rail bearer", Style::Beam, Bay::Press, Mat::Paint, ink, v(2.755, 0.0, z), v(1.14, 0.15, 0.13));
        b.join(r, w, v(1.9, 0.5, z));
        b.join(r, rail, v(3.7, 0.6, z));
    }
    for z in [-0.5, 3.0] {
        let r = b.bx("Wall rib", Style::Beam, Bay::Press, Mat::Paint, dark, v(-1.72, 0.0, z), v(0.11, 2.95, 0.13));
        let s = if z < 0.0 { 0 } else { 1 };
        b.join(r, gal[s][2].unwrap(), v(-2.0, 1.9, z - 0.5));
        b.join(r, gal[s + 1][2].unwrap(), v(-2.0, -1.9, z + 0.5));
    }

    // ---- cells: open-backed boxes ----
    let berths = ["CELL 1", "CELL 2", "CELL 3", "CELL 4", "STORE"];
    let x0 = HULL + 0.02;
    let mut boxes = vec![];
    for k in 0..5 {
        let ((y0, y1, yc), (z0, z1)) = (tier(k), span(k));
        let up = yc > 0.0;
        let zm = (z0 + z1) * 0.5;
        let mut plate = |name, label, tint, p: [V3; 4], out| { let i = b.panel(named(name, tint, label).unwrap(), p, out, 0.14, 0.004); b.parts[i].label = label; b.parts[i].rooms = [cell[k], NOROOM]; b.parts[i].param = [k as f32, 9.0, 0.0, 0.0]; i };
        let body = [slate, dark, chalk, dark, ochre][k];
        let roof = plate(if k == 4 { "Store roof" } else { "Cell roof" }, "", if up || k == 4 { pale } else { dark }, [v(x0, y1, z0), v(END, y1, z0), v(END, y1, z1), v(x0, y1, z1)], Y);
        let floor = plate(if k == 4 { "Store floor" } else { "Cell floor" }, "", ink, [v(x0, y0, z0), v(END, y0, z0), v(END, y0, z1), v(x0, y0, z1)], -Y);
        let (lo, hi) = (y0 + 0.14, y1 - 0.14);
        let end = plate(if k == 4 { "Store end" } else { "Cell end" }, berths[k], body, [v(END, lo, z0), v(END, hi, z0), v(END, hi, z1), v(END, lo, z1)], X);
        let fore = plate(if k == 4 { "Store side" } else { "Cell side" }, "", slate, [v(x0, lo, z0), v(x0, hi, z0), v(END - 0.14, hi, z0), v(END - 0.14, lo, z0)], -Z);
        let aft = plate(if k == 4 { "Store side" } else { "Cell side" }, "", slate, [v(x0, lo, z1), v(x0, hi, z1), v(END - 0.14, hi, z1), v(END - 0.14, lo, z1)], Z);
        for (p, y, s) in [(roof, y1, 1.0f32), (floor, y0, -1.0)] {
            // the faces between the two tiers are reached from the side
            let o = if (s > 0.0) == up || k == 4 { 0.4 } else { 0.05 } * s;
            for (q, h) in [(end, v(END + 0.4, y + o, zm)), (fore, v(3.4, y + o, z0 - 0.4)), (aft, v(3.4, y + o, z1 + 0.4))] { let j = b.join_as(p, q, h, Kind::Weld, Line::None); sealed(&mut b, j); }
        }
        // the store hangs on four clamps of its own
        if k == 4 {
            for (p, y) in [(roof, y1 + 0.5), (floor, y0 - 0.5)] { for z in [z0 + 0.7, z1 - 0.7] { let j = b.join(p, berth[k], v(1.75, y, z)); sealed(&mut b, j); } }
            boxes.push([roof, floor, end, fore, aft]);
            continue;
        }
        // two clamps on the gallery wall, one on the rail
        let (p, y) = if up { (roof, y1 + 0.5) } else { (floor, y0 - 0.5) };
        for z in [z0 + 0.7, z1 - 0.7] { let j = b.join(p, berth[k], v(1.75, y, z)); sealed(&mut b, j); }
        let j = b.join(if up { floor } else { roof }, rail, v(4.6, if up { 0.1 } else { -0.1 }, zm));
        sealed(&mut b, j);
        boxes.push([roof, floor, end, fore, aft]);
    }
    // what is in them
    for k in [0usize, 1] {
        let ((y0, _, _), (z0, _)) = (tier(k), span(k));
        let y = y0 + 0.44 + k as f32 * 0.9;
        let i = b.bx("Cell bunk", Style::Bunk, Bay::Press, Mat::Dark, dark, v(4.03, y, z0 + 1.0), v(0.42, 0.26, 0.82));
        b.join(i, boxes[k][2], v(4.1, y + 0.6 - 0.2 * k as f32, z0 + 1.0));
    }
    for k in [0usize, 1] {
        let ((y0, _, _), (_, z1)) = (tier(k), span(k));
        let i = b.bx("Cell toilet", Style::Console, Bay::Workshop, Mat::Steel, steel, v(4.0, y0 + 0.66, z1 - 0.48), v(0.3, 0.52, 0.32));
        b.join(i, boxes[k][1], v(3.5, y0 + 0.3, z1 - 0.5));
    }
    // belongings, in the store
    for (x, t) in [(4.0f32, ochre), (3.15, blue), (2.3, ochre)] {
        let z = span(4).0 + 2.24;
        let l = b.bx("Property locker", Style::Locker, Bay::Vault, Mat::Paint, t, v(x, 1.2, z), v(0.38, 0.85, 0.36));
        b.join(l, boxes[4][4], v(x, 2.25, z + 0.35));
    }
    let (y3, z3) = (tier(2).0 + 0.14, span(2).0);
    let couch = b.bx("Sick couch", Style::Bunk, Bay::Workshop, Mat::Steel, chalk, v(4.0, y3 + 0.4, z3 + 1.35), v(0.42, 0.4, 0.95));
    b.join(couch, boxes[2][1], v(3.2, y3 + 0.3, z3 + 1.35));
    let scan = b.bx("Body scanner", Style::Console, Bay::Workshop, Mat::Dark, steel, v(3.0, y3 + 0.55, z3 + 2.3), v(0.42, 0.55, 0.32));
    b.join(scan, boxes[2][1], v(2.9, y3 + 0.3, z3 + 1.6));
    let med = b.crate_("Medicine case", chalk, v(4.18, y3 + 1.75, z3 + 0.7), v(0.26, 0.3, 0.45));
    b.join(med, boxes[2][2], v(4.0, y3 + 1.2, z3 + 0.7));
    let (y4, z4) = (tier(3).0 + 0.14, span(3).0);
    let chair = b.bx("Holding chair", Style::Seat, Bay::Workshop, Mat::Dark, ink, v(3.5, y4 + 0.55, z4 + 1.4), v(0.38, 0.55, 0.38));
    b.join(chair, boxes[3][1], v(2.7, y4 + 0.3, z4 + 1.4));
    let (y6, z6) = (tier(4).0 + 0.14, span(4).0);
    let mut below = None;
    for (y, z, t) in [(0.36f32, 0.65f32, ochre), (1.08, 0.65, pale), (0.36, 2.0, ochre)] {
        let i = b.crate_("Ration crate", t, v(3.9, y6 + y, z6 + z), v(0.5, 0.355, 0.48));
        match below { Some(l) if y > 1.0 => b.join(i, l, v(3.0, y6 + 0.72, z6 + z)), _ => b.join(i, boxes[4][1], v(3.0, y6 + 0.3, z6 + z)) };
        below = Some(i);
    }

    // ---- power: a battery and a breaker at each end of one cable ----
    let deck = b.bx("Deck plate", Style::Deck, Bay::Press, Mat::Steel, dark, v(0.0, -2.56, -8.65), v(2.2, 0.05, 1.56));
    b.join(deck, gf, v(2.3, -3.0, -9.9));
    b.join(deck, gf, v(-2.3, -3.0, -9.9));
    b.join(deck, gw, v(-1.0, -2.0, -7.6));
    b.join(deck, gw, v(1.7, -2.0, -7.6));
    let bank = |b: &mut Builder, p: V3, l: f32| { let i = b.bx("Battery bank", Style::Battery, Bay::Workshop, Mat::Dark, c(0x4b5a52), p, v(0.45, 0.57, l)); b.role(i, Role::Source); i };
    let brk = |b: &mut Builder, p: V3| { let i = b.bx("Breaker", Style::Breaker, Bay::Workshop, Mat::Paint, ochre, p, v(0.4, 0.62, 0.2)); b.role(i, Role::Breaker); i };
    let (b1, q1) = (bank(&mut b, v(-1.65, -1.93, -9.35), 0.75), brk(&mut b, v(-1.65, -1.88, -8.4)));
    b.join(b1, deck, v(-0.6, -2.2, -9.35));
    b.join(q1, deck, v(-0.6, -2.2, -8.4));
    b.join_as(b1, q1, v(-1.6, -0.8, -8.6), Kind::Plug, Line::Power);
    let yc = -0.16;
    let c0 = cable(&mut b, &[&[v(-1.65, -1.2, -8.4), v(-1.65, yc, -8.4), v(-1.25, yc, -8.0), v(-1.25, yc, -7.1)]]);
    b.join_as(c0, q1, v(-1.0, -1.0, -8.4), Kind::Plug, Line::Power);
    let c1 = cable(&mut b, &[&[v(-1.25, yc, -6.9), v(-1.25, yc, -4.1)]]);
    b.join_as(c0, c1, v(-0.9, -0.5, -7.0), Kind::Plug, Line::Power);
    b.join(c1, nsk[0][3].unwrap(), v(-0.9, -0.4, -5.5));
    let mut last = c1;
    for (n, z) in BAYS.into_iter().enumerate() {
        let (top, x, zz) = (2.86, 1.3, z + 0.2);
        let trunk = [v(0.85, top, if n == 0 { zz } else { z + 0.1 }), v(0.85, top, z + BAY - 0.1)];
        let drop = [v(0.85, top, zz), v(x, top, zz), v(x, -0.32, zz), v(x, -0.32, z + 0.33)];
        let feed = [v(-1.25, yc, -3.9), v(-1.25, yc, zz), v(-1.25, top, zz), v(0.85, top, zz)];
        let w = if n == 0 { cable(&mut b, &[&feed, &trunk, &drop]) } else { cable(&mut b, &[&trunk, &drop]) };
        if n == 0 { b.join_as(w, last, v(-0.9, -0.5, -4.0), Kind::Plug, Line::Power); } else { b.join_as(w, last, v(0.85, 2.4, z), Kind::Plug, Line::Power); }
        b.join(w, gal[n][3].unwrap(), v(0.4, 2.6, z + 2.3));
        for (k, y) in [(n * 2, -0.32f32), (n * 2 + 1, 2.7)] {
            if k > 4 { continue; }
            let i = b.rod("Door coil", Style::Coil, Bay::Workshop, Mat::Copper, c(0x9a5f3a), v(1.31, y, z + 0.42), v(1.31, y, z + 1.6), 0.14, 0.14);
            b.role(i, Role::Coil);
            // the landings fire in turn, the far one first
            b.parts[i].param[3] = n as f32 * 5.0 / 3.0;
            b.join(i, berth[k], v(0.8, y - 0.1, z + 1.1));
            b.join_as(i, w, v(0.8, y, z + 0.36), Kind::Plug, Line::Power);
        }
        last = w;
    }
    // the second supply sits in the plant room, but its breaker is on the landing side, out in the open
    let deck2 = b.bx("Deck plate", Style::Deck, Bay::Press, Mat::Steel, dark, v(1.5, -1.55, 7.94), v(1.5, 0.05, 1.36));
    for x in [0.6, 2.4] { b.join(deck2, pw, v(x, -1.0, 7.0)); b.join(deck2, stern, v(x, -1.0, 8.9)); }
    let (b2, q2) = (bank(&mut b, v(0.9, 1.0, 7.22), 0.62), brk(&mut b, v(0.9, 1.0, 6.2)));
    for y in [0.2, 1.75] { b.join(b2, pw, v(1.1, y, 6.8)); }
    b.join(q2, pw, v(1.15, 0.2, 6.25));
    b.join_as(b2, q2, v(0.6, 0.2, 6.25), Kind::Plug, Line::Power);
    let c4 = cable(&mut b, &[&[v(0.85, 2.7, 6.3), v(0.85, 1.55, 6.3)]]);
    b.join_as(c4, last, v(0.55, 2.55, 6.2), Kind::Plug, Line::Power);
    b.join_as(c4, q2, v(0.6, 1.8, 6.2), Kind::Plug, Line::Power);
    b.join(c4, pw, v(1.15, 2.2, 6.25));

    // a steel screen in front of each way out of a landing: the one place the coils cannot reach
    for (n, z) in BAYS.into_iter().enumerate() {
        let (s, f) = if n == 1 { (-1.0f32, 1usize) } else { (1.0, 3) };
        let i = b.bulkhead("Door screen", Station(0.0, 0.8, 1.92, 0.0), &square, 0.0, 0.1, chalk, None);
        b.parts[i].pos = v(0.24, s * 1.02, z + 2.42);
        b.parts[i].rot = turn;
        for zz in [z + 2.0, z + 2.8] { b.join(i, gal[n][f].unwrap(), v(-0.2, s * 2.7, zz)); }
    }

    // ---- landings and valves ----
    for (n, z) in BAYS.into_iter().enumerate() {
        for (k, y) in [(n * 2, -0.27f32), (n * 2 + 1, 2.7)] { if k != 3 && k < 5 { valve(&mut b, berth[k], v(WALL, y, z + 2.45), -X, cell[k], v(-0.1, 0.0, 0.8)); } }
        // the store has no upper door, so the last landing needs no grating
        if n == 2 { continue; }
        // two rails and a row of slats, open enough to see through
        let mut bars: Vec<Prim> = [-0.53f32, 0.53].map(|x| Prim::new(Form::Box, v(0.04, 0.045, 1.4)).at(X * x, QI)).to_vec();
        bars.extend((0..12).map(|i| Prim::new(Form::Box, v(0.49, 0.03, 0.028)).at(Z * (i as f32 * 0.24 - 1.32), QI)));
        let l = b.part("Landing", Style::Frame, Bay::Press, Mat::Steel, steel, bars, v(0.87, 0.0, z + 1.8), QI);
        for zz in [z + 0.8, z + 2.8] { b.join(l, berth[n * 2 + 1], v(0.8, 0.6, zz)); }
    }
    valve(&mut b, fw, v(-0.75, -0.24, -4.07), -Z, bay[0], v(0.8, 0.0, 0.1));
    valve(&mut b, w1, v(-0.75, 0.1, -0.57), -Z, bay[1], v(-0.8, 0.0, 0.1));
    valve(&mut b, w2, v(-0.75, 0.1, 2.93), -Z, bay[2], v(-0.8, 0.0, 0.1));
    valve(&mut b, pw, v(-0.75, 0.1, 6.43), -Z, plant, v(-0.8, 0.0, 0.1));
    valve(&mut b, bow, v(1.3, -1.9, -12.08), -Z, guard, v(0.0, -0.45, 0.0));

    // ---- guard post ----
    let y0 = -2.51;
    let desk = b.bx("Guard desk", Style::Console, Bay::Workshop, Mat::Dark, c(0x4b5a52), v(1.55, y0 + 0.5, -9.55), v(0.45, 0.5, 0.6));
    b.join(desk, deck, v(0.6, y0 + 0.3, -9.55));
    let seat = b.bx("Seat", Style::Seat, Bay::Workshop, Mat::Dark, ink, v(0.65, y0 + 0.45, -9.5), v(0.28, 0.45, 0.3));
    b.join(seat, deck, v(0.0, y0 + 0.3, -9.4));
    let bunk = b.bx("Crew bunk", Style::Bunk, Bay::Workshop, Mat::Dark, blue, v(1.98, -0.55, -8.35), v(0.4, 0.28, 0.9));
    b.join(bunk, gsk[1][1].unwrap(), v(1.9, -1.1, -8.35));
    // one cage of bars over the three bow windows
    let mut bars = vec![];
    let mid = v(0.0, -0.2, -11.1);
    for i in [0usize, 4, 5] {
        let (a, e) = (six[i], six[(i + 1) % 6]);
        let at = |s: &Station, u: f32| { let q = (mix(a.0, e.0, u), mix(a.1, e.1, u)); let n = v((e.1 - a.1) * -1.0, e.0 - a.0, 0.0).norm(); let n = if n.dot(v(q.0, q.1, 0.0)) < 0.0 { -n } else { n }; v(q.0 * s.1, s.3 + q.1 * s.2, s.0) + n * 0.09 };
        let k = if i == 5 { 6 } else { 4 };
        for u in 0..k { let u = (u as f32 + 0.5) / k as f32; let (p, q) = (at(&gs[0], u), at(&gs[1], u)); bars.push(Prim::new(Form::Box, v(0.028, 0.028, (q - p).len() * 0.5)).at((p + q) * 0.5 - mid, Q::frame(q - p, Y))); }
        for t in [0.12f32, 0.5, 0.88] {
            let s = Station(mix(gs[0].0, gs[1].0, t), mix(gs[0].1, gs[1].1, t), mix(gs[0].2, gs[1].2, t), mix(gs[0].3, gs[1].3, t));
            let (p, q) = (at(&s, 0.0), at(&s, 1.0));
            bars.push(Prim::new(Form::Box, v(0.04, 0.02, (q - p).len() * 0.5 + 0.03)).at((p + q) * 0.5 - mid, Q::frame(q - p, Y)));
        }
    }
    let cage = b.part("Window bars", Style::Truss, Bay::Press, Mat::Steel, ink, bars, mid, QI);
    for (i, h) in [(0usize, v(2.6, -0.1, -11.1)), (4, v(-2.6, -0.1, -11.1)), (5, v(0.0, 1.2, -11.1))] { b.join(cage, gsk[0][i].unwrap(), h); }
    // ---- neck ----
    let rec = b.bx("Head-count recorder", Style::Gauge, Bay::Workshop, Mat::Dark, steel, v(1.2, -1.9, -5.3), v(0.24, 0.5, 0.4));
    b.join(rec, nsk[0][0].unwrap(), v(0.9, -1.0, -5.3));
    // ---- plant room ----
    let gy = b.rod("Gyro", Style::Pump, Bay::Workshop, Mat::Paint, c(0x9a5f3a), v(0.6, -1.5, 8.2), v(0.6, -0.6, 8.2), 0.5, 0.5);
    b.join(gy, deck2, v(1.3, -1.2, 8.3));
    let scr = b.bx("Air scrubber", Style::Pump, Bay::Workshop, Mat::Paint, slate, v(3.6, 0.9, 7.0), v(0.5, 0.6, 0.42));
    b.join(scr, pw, v(3.0, 0.4, 7.0));
    let tank = b.rod("Water tank", Style::Tank, Bay::Workshop, Mat::Steel, steel, v(-0.6, -1.6, 7.02), v(-0.6, 0.0, 7.02), 0.4, 0.4);
    b.join(tank, pw, v(0.2, -0.8, 6.9));

    // ---- engine ----
    let e = b.rod("Transport engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(1.5, 0.0, 9.49), v(1.5, 0.0, 11.9), 1.25, 1.25);
    b.join(e, stern, v(1.5, 1.9, 9.7));
    b.join(e, stern, v(1.5, -1.9, 9.7));
    let n = b.bell("Engine bell", v(1.5, 0.0, 11.92), v(1.5, 0.0, 13.8), 0.6, 1.35);
    b.join(n, e, v(1.5, 1.5, 12.0));

    // ---- outside ----
    for (x, f) in [(1.0f32, 1usize), (-1.0, 3)] {
        let t = b.bx("Bow thruster", Style::Pod, Bay::Workshop, Mat::Dark, ink, v(x * 2.87, -3.1, -9.3), v(0.26, 0.3, 0.42));
        b.join(t, gsk[1][f].unwrap(), v(x * 2.9, -2.6, -9.3));
        let l = b.rod("Search light", Style::Gauge, Bay::Workshop, Mat::Steel, steel, v(x * 1.4, 3.3, -3.7), v(x * 1.4, 3.3, -4.45), 0.12, 0.2);
        b.join(l, gal[0][3].unwrap(), v(x * 1.0, 3.5, -3.6));
    }
    for (n, z) in [(2usize, 4.75f32)] {
        let r = b.bx("Radiator", Style::Radiator, Bay::Press, Mat::Dark, ink, v(-0.7, 3.72, z), v(0.06, 0.6, 1.35));
        for zz in [z - 0.8, z + 0.8] { b.join(r, gal[n][3].unwrap(), v(-1.1, 3.4, zz)); }
    }
    let mast = b.rod("Radio mast", Style::Mast, Bay::Workshop, Mat::Steel, steel, v(-0.9, 0.9, -8.6), v(-0.9, 2.9, -8.6), 0.11, 0.07);
    b.join(mast, gsk[1][5].unwrap(), v(-0.5, 1.1, -8.6));

    // ---- lights ----
    let (warm, cold, red) = (v(1.0, 0.74, 0.45) * 4.5, v(0.7, 0.95, 0.88) * 4.0, v(1.0, 0.45, 0.25) * 4.5);
    let l = |b: &Builder, r: u8| (b.rooms[r as usize].lo, b.rooms[r as usize].hi);
    let (lo, hi) = l(&b, guard);
    b.lamp(gf, v(0.0, 0.55, -10.1), v(0.0, -1.0, 0.5), warm, lo, hi);
    let (lo, hi) = l(&b, neck);
    b.lamp(gw, v(-0.6, -0.4, -6.8), v(0.1, -0.5, 0.9), cold * 2.0, lo, hi);
    for (n, w) in [fw, w1, w2].into_iter().enumerate() {
        let (lo, hi) = l(&b, bay[n]);
        b.lamp(w, v(-0.9, 2.8, BAYS[n] + 0.12), v(0.2, -0.9, 0.7), cold, lo, hi);
    }
    for k in 0..5 {
        let (lo, hi) = l(&b, cell[k]);
        b.lamp(boxes[k][0], v(2.6, tier(k).1 - 0.2, span(k).0 + 0.4), v(0.3, -0.9, 0.5), if k == 2 { v(0.85, 0.95, 1.0) * 5.0 } else { warm * 0.7 }, lo, hi);
    }
    let (lo, hi) = l(&b, plant);
    b.lamp(pw, v(0.3, 2.2, 6.7), v(0.4, -0.9, 0.5), red, lo, hi);
    // goods and coils are what the job is for; plain walls are only plate
    for p in &mut b.parts {
        p.value *= match p.name { "Property locker" => 2.2, "Medicine case" => 4.0, "Ration crate" => 1.6, "Door coil" => 3.5, "Body scanner" | "Head-count recorder" => 1.5, "Plant wall" | "Landing wall" | "Cell front" | "Block front" | "Guard window" => 0.6, _ => 1.0 };
    }
    mirror(&mut b);
    b.finish(5, v(-12.0, 4.5, -19.0))
}
