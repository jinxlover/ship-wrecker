//! Slow Pasture, a livestock carrier: three pens like stacked tubs on a centre post, a wide air plant across the bow,
//! and three ball tanks at the stern. The engine's push was the gravity, so every floor is a wall across the ship.
use super::*;

/// A flat wall seen along `u` (level) and Y, with a doorway: `lo(y)` to `hi` wide, `ys` its heights, `d` the opening in u and half height.
#[allow(clippy::too_many_arguments)]
fn side_wall(b: &mut Builder, name: &'static str, tint: V3, org: V3, u: V3, th: f32, ys: &[f32], lo: impl Fn(f32) -> f32, hi: f32, d: (f32, f32, f32), extra: Vec<Prim>) -> usize {
    let r = Q::axes(u, Y, u.cross(Y));
    let q = Q::axes(X, -Z, Y);
    let c0 = hi * 0.5;
    let mut prims = vec![];
    for w in ys.windows(2) {
        let (y0, y1) = (w[0], w[1]);
        let mut strip = |a0: f32, b0: f32, a1: f32, b1: f32| {
            let c = (a0 + b0 + a1 + b1) * 0.25;
            let e = [a0 - c, b0 - c, a1 - c, b1 - c];
            let hx = e.iter().fold(0.0f32, |a, b| a.max(b.abs()));
            prims.push(Prim::new(Form::Plate(e), v(hx, th * 0.5, (y1 - y0) * 0.5)).at(v(c - c0, (y0 + y1) * 0.5, th * 0.5), q));
        };
        if y0 > -d.2 - 0.01 && y1 < d.2 + 0.01 { strip(lo(y0), d.0, lo(y1), d.0); strip(d.1, hi, d.1, hi); } else { strip(lo(y0), hi, lo(y1), hi); }
    }
    prims.extend(extra);
    b.part(name, Style::Bulkhead, Bay::Press, Mat::Paint, tint, prims, org + u * c0, r)
}
/// A door in a `side_wall`. `side` is +1 on the inside face and -1 on the outside; it slides back along the wall.
fn side_door(b: &mut Builder, name: &'static str, wall: usize, d: (f32, f32, f32), hi: f32, th: f32, side: f32, rooms: [u8; 2], tint: V3) -> usize {
    let (o, r) = (b.parts[wall].pos, b.parts[wall].rot);
    let half = v((d.1 - d.0) * 0.5 + 0.08, d.2 + 0.06, 0.055);
    let at = |x: f32, y: f32, z: f32| o + r.rot(v(x, y, z));
    let (cx, z) = ((d.0 + d.1 - hi) * 0.5, if side > 0.0 { th + 0.065 } else { -0.065 });
    let i = b.part(name, Style::Door, Bay::Workshop, Mat::Paint, tint, vec![Prim::new(Form::Box, half)], at(cx, 0.0, z), r);
    b.parts[i].role = Role::Door;
    // the leaf stops with a hand's width still showing in the doorway, so it can be shut from either side
    b.parts[i].slide = r.rot(X) * -(d.1 - d.0 - 0.08);
    b.parts[i].rooms = rooms;
    b.seam(i, wall, at(cx - 0.3, half.y, z + side * 0.02), r.rot(X), r.rot(Z) * side, Y, v(0.36, 0.12, 0.12), Kind::Bracket, Line::None, false);
    i
}

pub fn build(mut b: Builder) -> Ship {
    let (white, chalk, salmon, zinc, slate, ink, red, brass, straw) = (c(0xc9c8bc), c(0xb3b3a6), c(0xb5725c), c(0x8d959a), c(0x5a6163), c(0x2a2d2f), c(0xa8301f), c(0xa9873f), c(0xb08d3c));
    // floors, bow to stern
    let fl = [-6.6f32, -3.3, 0.0, 3.3];
    let (nw, nh, ww, wh) = (2.35f32, 2.0f32, 3.7f32, 3.3f32);
    let run_z = 3.3 - 0.16;
    // half width and height of a tub this far below its ceiling
    let hw = |d: f32| nw + (ww - nw) * d / run_z;
    let hh = |d: f32| nh + (wh - nh) * d / run_z;

    let cab = b.room("cab", v(-1.45, -1.15, -13.1), v(1.45, 1.15, -10.5), 1.0);
    let plant = b.room("air plant", v(-4.6, -1.7, -10.3), v(4.6, 1.7, -6.7), 1.0);
    let pens = [0usize, 1, 2].map(|n| b.room(["number 1 pen", "number 2 pen", "number 3 pen"][n], v(-3.0, -2.6, fl[n] + 0.09), v(3.0, 2.6, fl[n + 1] - 0.09), 1.0));
    let race = b.room("stock race", v(3.35, -0.92, 1.87), v(5.48, 0.92, 3.22), 0.0);

    // ---- floors and the centre post ----
    let po: Outline = chamfered(0.6, 0.55);
    // the plant is split along its middle, so no plate is wider than the yard can lift
    let bo: Outline = vec![(0.88, 1.0), (1.0, 0.62), (1.0, -0.62), (0.88, -1.0), (0.0, -1.0), (-0.88, -1.0), (-1.0, -0.62), (-1.0, 0.62), (-0.88, 1.0), (0.0, 1.0)];
    let gate = |s: f32| (s * 1.4, 0.62f32, -0.95f32, 0.85f32);
    let way = (0.95f32, 0.58f32, -0.95f32, 0.85f32);
    let wall = b.bulkhead("Cab bulkhead", Station(-10.4, 4.8, 1.5, 0.0), &bo, 0.0, 0.16, chalk, Some(way));
    let d0 = b.bulkhead("Plant floor", Station(fl[0], 4.8, 2.2, 0.0), &bo, 0.0, 0.16, salmon, Some(gate(-1.0)));
    let rim = |z: f32| Station(z, ww + 0.1, wh + 0.1, 0.0);
    let d1 = b.bulkhead("Pen floor", rim(fl[1]), &po, 0.0, 0.16, zinc, Some(gate(1.0)));
    let d2 = b.bulkhead("Pen floor", rim(fl[2]), &po, 0.0, 0.16, zinc, Some(gate(-1.0)));
    let d3 = b.bulkhead("Pen floor", rim(fl[3]), &po, 0.0, 0.16, zinc, None);
    let deck = [d0, d1, d2, d3];
    b.parts[wall].rooms = [cab, plant];
    b.parts[d0].rooms = [plant, pens[0]];
    b.parts[d1].rooms = [pens[0], pens[1]];
    b.parts[d2].rooms = [pens[1], pens[2]];
    b.parts[d3].rooms = [pens[2], NOROOM];
    let mount = b.bx("Engine mount", Style::Beam, Bay::Press, Mat::Paint, slate, v(0.0, 0.0, 7.3), v(1.35, 1.35, 0.27));
    b.label(mount, "NO STEP");
    let ends = [(-10.4f32, wall), (fl[0], d0), (fl[1], d1), (fl[2], d2), (fl[3], d3), (7.11, mount)];
    for k in 0..5 {
        let ((z0, i), (z1, j)) = (ends[k], ends[k + 1]);
        let p = b.beam(if k == 2 { "Held post" } else { "Centre post" }, Style::Beam, Bay::Press, Mat::Steel, slate, v(0.0, 0.0, z0 + 0.085), v(0.0, 0.0, z1 - 0.085), 0.19, 0.19);
        b.join_as(p, i, v(0.0, 0.7, z0 + 0.4), Kind::Weld, Line::None);
        b.join_as(p, j, v(0.0, -0.7, z1 - 0.4), Kind::Weld, Line::None);
        if k == 2 { b.parts[p].anchor = true; b.label(p, "YARD HOLDS HERE"); }
    }
    let gates = [
        b.door("Pen gate", d0, gate(-1.0), -1.0, -1.0, [plant, pens[0]], straw),
        b.door("Pen gate", d1, gate(1.0), -1.0, 1.0, [pens[0], pens[1]], straw),
        b.door("Pen gate", d2, gate(-1.0), -1.0, -1.0, [pens[1], pens[2]], straw),
    ];
    for (g, t) in gates.into_iter().zip(["AIR PLANT / 1", "PEN 1 / 2", "PEN 2 / 3"]) { b.label(g, t); }
    let cd = b.door("Cab door", wall, way, 1.0, 1.0, [cab, plant], salmon);
    b.label(cd, "CAB");

    // ---- pens ----
    let mut tub = vec![];
    for n in 0..3 {
        let st = [Station(fl[n] + 0.08, nw, nh, 0.0), Station(fl[n + 1] - 0.08, ww, wh, 0.0)];
        let lot = ["LOT 1", "LOT 2", "LOT 3"][n];
        let sk = b.loft(&st, &po, &[deck[n], deck[n + 1]], &[pens[n]], |_, i| match i {
            1 if n == 2 => None,
            1 => Some(Skin { label: ["PEN 1", "PEN 2", ""][n], ..skin("Pen side", white).unwrap() }),
            5 => skin("Pen side", white),
            // the duct hides the port side, so the lettering there is on the corner under it
            0 => Some(Skin { label: if n == 1 { "SLOW PASTURE" } else { "OXGARTH" }, ..skin("Pen corner", chalk).unwrap() }),
            4 => Some(Skin { label: lot, ..skin("Pen corner", chalk).unwrap() }),
            7 => skin("Pen roof", white),
            3 => skin("Pen belly", chalk),
            _ => skin("Pen corner", chalk),
        });
        tub.push(sk.into_iter().next().unwrap());
    }

    // two ties a tub, wound up tight at the shipyard, hold the stack together: port roof corner and starboard belly corner
    for n in 0..3 {
        for s in [1.0f32, -1.0] {
            let (x, y) = (s * 3.01, -s * 2.6);
            let i = b.beam("Tub tie", Style::Beam, Bay::Press, Mat::Steel, zinc, v(x, if n == 0 { -s * 2.08 } else { y }, fl[n] + 0.08), v(x, y, fl[n + 1] - 0.08), 0.05, 0.05);
            b.join(i, deck[n], v(x + s * 0.2, y - s * 0.2, fl[n] + 0.2));
            b.join(i, deck[n + 1], v(x + s * 0.3, y - s * 0.3, fl[n + 1] - 0.2));
        }
    }

    // ---- air plant ----
    let st = [Station(-10.32, 4.8, 1.5, 0.0), Station(fl[0] - 0.08, 4.8, 2.2, 0.0)];
    let ps = b.loft(&st, &bo, &[wall, d0], &[plant], |_, i| match i {
        1 | 6 => skin("Plant side", salmon),
        9 | 8 => Some(Skin { label: if i == 9 { "AIR PLANT" } else { "" }, ..skin("Plant roof", salmon).unwrap() }),
        3 | 4 => skin("Plant belly", slate),
        _ => skin("Plant corner", salmon),
    }).remove(0);
    for s in [1.0f32, -1.0] {
        let i = b.rod("Fan drum", Style::Pod, Bay::Workshop, Mat::Steel, zinc, v(s * 4.83, 0.0, -8.5), v(s * 6.2, 0.0, -8.5), 1.45, 1.45);
        b.label(i, if s > 0.0 { "FAN A" } else { "FAN B" });
        let side = ps[if s > 0.0 { 1 } else { 6 }].unwrap();
        for z in [-9.5f32, -7.5] { b.join(i, side, v(s * 4.83, 1.6, z)); b.join(i, side, v(s * 4.83, -1.6, z)); }
    }
    let on_floor = |b: &mut Builder, i: usize, hint: V3| { b.join(i, d0, hint); };
    let blow = b.bx("Blower", Style::Pump, Bay::Workshop, Mat::Paint, zinc, v(-4.0, 0.0, -7.29), v(0.5, 0.8, 0.6));
    on_floor(&mut b, blow, v(-3.95, 1.3, -7.0));
    on_floor(&mut b, blow, v(-3.95, -1.3, -7.0));
    for (x, y, h) in [(0.4f32, -1.5f32, 0.34f32), (3.0, -1.36, 0.44)] {
        let i = b.crate_("Air scrubber", chalk, v(x, y, -7.14), v(0.9, h, 0.45));
        on_floor(&mut b, i, v(x - 1.3, y, -7.0));
        b.parts[i].value *= 2.5;   // the beds inside are the dearest thing aboard
    }

    // ---- cab ----
    let co = round(6);
    let cs = [Station(-13.3, 1.0, 0.85, 0.0), Station(-12.0, 1.7, 1.4, 0.0), Station(-10.48, 1.7, 1.4, 0.0)];
    let nose = b.bulkhead("Nose plate", cs[0], &co, 0.0, 0.16, slate, None);
    b.parts[nose].rooms = [cab, NOROOM];
    let ring = b.ring(cs[1], &co, 0.15, slate);
    b.loft(&cs, &co, &[nose, ring, wall], &[cab, cab], |s, i| match (s, i) {
        (0, 0) | (0, 4) | (0, 5) => glazed("Cab window"),
        (0, _) => skin("Chin plate", chalk),
        (_, 5) => skin("Cab roof", white),
        (_, 2) => skin("Cab belly", chalk),
        (_, 0) | (_, 4) => skin("Cab side", white),
        _ => skin("Cab lower side", chalk),
    });
    let desk = b.bx("Pilot console", Style::Console, Bay::Workshop, Mat::Dark, ink, v(0.0, -0.58, -12.05), v(0.7, 0.32, 0.24));
    b.join(desk, ring, v(0.4, -0.95, -11.6));
    let seat = b.bx("Pilot seat", Style::Seat, Bay::Workshop, Mat::Rubber, slate, v(-0.75, 0.05, -10.85), v(0.32, 0.5, 0.33));
    b.join(seat, wall, v(-0.75, 0.85, -10.7));
    let lock = b.bx("Suit locker", Style::Locker, Bay::Vault, Mat::Paint, straw, v(-0.55, -0.78, -10.82), v(0.42, 0.22, 0.3));
    b.join(lock, wall, v(0.1, -0.78, -10.7));

    // ---- in the pens ----
    for n in 0..3 {
        let (top, bot) = (fl[n] + 0.08, fl[n + 1] - 0.08);
        let f = deck[n + 1];
        // the closed end of the stall is away from the gate in this floor
        let s = [-1.0f32, 1.0, -1.0][n];
        let m = v(0.0, 0.0, bot - 0.53);
        // three straight lengths, so each goes out through a gate end first
        for y in [1.3f32, -1.35] {
            let rail = b.bx("Stall rail", Style::Truss, Bay::Press, Mat::Steel, zinc, m + v(0.0, y, 0.0), v(2.42, 0.05, 0.5));
            b.join(rail, f, v(s * 1.6, y + y.signum() * 0.45, bot - 0.2));
        }
        let end = b.bx("Stall end", Style::Truss, Bay::Press, Mat::Steel, zinc, m + v(s * 2.5, -0.025, 0.0), v(0.05, 1.32, 0.5));
        b.join(end, f, v(s * 2.9, 0.6, bot - 0.2));
        let tr = b.bx("Feed trough", Style::Tray, Bay::Press, Mat::Steel, zinc, v(0.0, 2.3, bot - 0.23), v(1.4, 0.25, 0.21));
        b.join(tr, f, v(-1.7, 2.3, bot - 0.2));
        if n > 0 {
            let i = b.bx("Stock ramp", Style::Deck, Bay::Press, Mat::Wood, brass, v(0.0, -2.25, bot - 0.53), v(1.9, 0.08, 0.5));
            b.join(i, f, v(1.0, -1.95, bot - 0.2));
            b.join(i, f, v(-1.0, -1.95, bot - 0.2));
        }
        match n {
            0 => { let i = b.crate_("Calving box", chalk, v(-1.5, 0.0, bot - 0.56), v(0.75, 0.7, 0.54)); b.label(i, "LOT 1"); b.join(i, f, v(-0.4, 0.0, bot - 0.2)); }
            1 => { let i = b.bx("Shearing stand", Style::Table, Bay::Workshop, Mat::Steel, zinc, v(1.45, 0.0, bot - 0.52), v(0.7, 0.55, 0.5)); b.join(i, f, v(0.4, 0.0, bot - 0.2)); }
            _ => { let i = b.rod("Hose reel", Style::Winch, Bay::Workshop, Mat::Steel, straw, v(-1.4, -0.5, bot - 0.62), v(-1.4, 0.5, bot - 0.62), 0.58, 0.58); b.join(i, f, v(-0.4, 0.0, bot - 0.2)); }
        }
        let light = v(1.0, 0.9, 0.72) * 5.0;
        b.lamp(deck[n], v(-s * 0.2, 1.3, top + 0.12), v(0.0, -0.2, 1.0), light, v(-3.6, -3.2, top), v(3.6, 3.2, bot));
    }
    // the dump valve stands on the ceiling of pen 2, beside the gate, and blows out through the belly
    let zt = fl[1] + 0.08;
    let dump = b.bx("Dump valve", Style::Valve, Bay::Workshop, Mat::Paint, c(0x3d7fb5), v(-1.0, -0.8, zt + 0.18), v(0.25, 0.25, 0.16));
    b.role(dump, Role::AirValve);
    b.parts[dump].rooms = [pens[1], NOROOM];
    b.join(dump, d1, v(-1.6, -0.8, zt + 0.1));
    let pipe = b.run("Dump pipe", Role::Plain, &[v(-1.0, -1.12, zt + 0.18), v(-1.0, -1.85, zt + 0.18)], 0.09, zinc);
    b.join_as(pipe, dump, v(-1.0, -1.06, zt + 0.8), Kind::Collar, Line::None);
    b.join(pipe, d1, v(-1.6, -1.5, zt + 0.1));

    // ---- stock race: the only way in ----
    let z0 = fl[2] + 0.08;
    let u = v(ww - nw, 0.0, run_z).norm();
    let len = v(ww - nw, 0.0, run_z).len();
    let (y0, y1) = (nh * 0.55, wh * 0.55);
    let lo = |y: f32| ((y.abs() - y0) / (y1 - y0)).max(0.0) * len + 0.02;
    let door = (1.94f32, 3.26f32, 0.75f32);
    let pw = side_wall(&mut b, "Race wall", white, v(nw, 0.0, z0), u, 0.14, &[-y1 + 0.02, -y0, -0.75, 0.75, y0, y1 - 0.02], lo, len - 0.02, door, vec![]);
    b.parts[pw].rooms = [pens[2], NOROOM];
    let out = v(u.z, 0.0, -u.x);
    for (f, k) in [(d2, 0.2f32), (d3, len - 0.2)] { b.seam(pw, f, v(nw, 0.0, z0) + u * k - out * 0.07, Y, out, u, v(0.38, 0.15, 0.13), Kind::Weld, Line::None, true); }
    let idr = side_door(&mut b, "Race door", pw, door, len - 0.02, 0.14, 1.0, [pens[2], race], straw);
    b.label(idr, "PEN 3");
    let xw = |z: f32| nw + (ww - nw) * (z - z0) / run_z + 0.02;
    // flat plates with the painted face outward: up is the plate's own thickness
    let shell = |b: &mut Builder, name, tint, pos, w: f32, t: f32, r: Q| { let i = b.part(name, Style::Wing, Bay::Press, Mat::Paint, tint, vec![Prim::new(Form::Box, v(w, t, 1.03))], pos, r); b.parts[i].rooms = [race, NOROOM]; i };
    let fore = shell(&mut b, "Race side", white, v((xw(1.85) + 5.48) * 0.5, 0.0, 1.8), (5.48 - xw(1.85)) * 0.5, 0.05, Q::axes(X, -Z, Y));
    let foot = shell(&mut b, "Race floor", zinc, v(4.655, 0.0, 3.3), 0.825, 0.07, Q::axes(X, Z, -Y));
    let mut lid = vec![];
    for s in [1.0f32, -1.0] {
        let (za, zb) = (1.86f32, 3.21f32);
        let (a, e) = (xw(za), xw(zb));
        let c0 = (a + 5.48 + e + 5.48) * 0.25;
        let h = (5.48 - c0).max(c0 - a);
        let i = b.part("Race side", Style::Wing, Bay::Press, Mat::Paint, white, vec![Prim::new(Form::Plate([a - c0, 5.48 - c0, e - c0, 5.48 - c0]), v(h, 0.05, (zb - za) * 0.5))], v(c0, s * 0.98, (za + zb) * 0.5), QI);
        b.parts[i].rooms = [race, NOROOM];
        lid.push(i);
    }
    let (oz, ol) = (1.75f32, 1.62f32);
    let od = (0.16f32, 1.48f32, 0.75f32);
    // the outer door runs forward on two rails
    let rails = [1.0f32, -1.0].map(|s| Prim::new(Form::Box, v(1.45, 0.045, 0.06)).at(v(-0.64, s * 0.9, -0.06), QI)).to_vec();
    let ow = side_wall(&mut b, "Race end", salmon, v(5.62, 0.0, oz), Z, 0.12, &[-1.03, -0.75, 0.75, 1.03], |_| 0.0, ol, od, rails);
    b.parts[ow].rooms = [race, NOROOM];
    let odr = side_door(&mut b, "Race door", ow, od, ol, 0.12, -1.0, [race, NOROOM], straw);
    b.label(odr, "STOCK RACE");
    let weld = |b: &mut Builder, i: usize, j: usize, h: V3| { b.join_as(i, j, h, Kind::Weld, Line::None); };
    weld(&mut b, fore, pw, v(3.6, 0.0, 1.2));
    weld(&mut b, fore, ow, v(5.2, 0.0, 1.3));
    weld(&mut b, foot, d3, v(4.0, 0.0, 4.0));
    weld(&mut b, foot, ow, v(5.4, 0.0, 4.0));
    for (i, s) in lid.into_iter().zip([1.0f32, -1.0]) { weld(&mut b, i, fore, v(4.4, s * 1.6, 1.8)); weld(&mut b, i, foot, v(4.6, s * 1.6, 3.4)); }
    let strut = b.beam("Race strut", Style::Truss, Bay::Press, Mat::Steel, zinc, v(4.9, 0.0, 1.68), v(3.9, 0.0, 0.12), 0.1, 0.1);
    b.join(strut, fore, v(5.3, 0.0, 1.3));
    b.join(strut, d2, v(4.3, 0.0, -0.3));
    let (ra, rb) = (v(5.72, 0.0, 3.5), v(7.9, 0.0, 4.75));
    let ramp = b.part("Loading ramp", Style::Deck, Bay::Press, Mat::Wood, brass, vec![Prim::new(Form::Box, v(0.72, 0.08, (rb - ra).len() * 0.5))], (ra + rb) * 0.5, Q::frame(rb - ra, v(0.5, 0.0, -0.86)));
    for y in [-0.4f32, 0.4] { b.join(ramp, ow, v(5.9, y, 4.0)); }

    // ---- outside: duct, feed chute, tanks ----
    let duct = b.rod("Air duct", Style::Pod, Bay::Workshop, Mat::Steel, zinc, v(-4.25, 0.5, fl[0] + 0.09), v(-4.25, 0.5, 1.3), 0.42, 0.42);
    b.join(duct, d0, v(-4.25, 1.4, -6.2));
    for k in [1usize, 2] { b.join(duct, deck[k], v(-3.95, 1.3, fl[k] - 0.3)); }
    let chute = b.rod("Feed chute", Style::Pod, Bay::Workshop, Mat::Steel, zinc, v(0.0, 3.63, -7.3), v(0.0, 3.63, 1.1), 0.2, 0.2);
    for k in [1usize, 2] { b.join(chute, deck[k], v(-0.6, 3.5, fl[k] - 0.3)); }
    let hop = b.rod("Feed hopper", Style::Pod, Bay::Workshop, Mat::Steel, zinc, v(0.0, 3.1, -9.5), v(0.0, 3.4, -7.32), 0.95, 0.3);
    b.label(hop, "FEED");
    b.join(hop, chute, v(-0.7, 3.9, -7.3));
    let stand = b.bx("Hopper stand", Style::Pylon, Bay::Press, Mat::Paint, salmon, v(0.55, 2.13, -8.75), v(0.35, 0.27, 0.5));
    b.join(stand, hop, v(1.4, 2.5, -8.75));
    b.join(stand, ps[9].unwrap(), v(1.4, 1.9, -8.75));
    for n in 0..3 {
        let d = 0.62f32;
        let z = fl[n] + 0.08 + d;
        let i = b.rod("Feed spout", Style::Pod, Bay::Workshop, Mat::Steel, zinc, v(0.0, 3.42, z), v(0.0, hh(d) + 0.04, z), 0.13, 0.16);
        b.join_as(i, chute, v(0.5, 3.4, z + 0.3), Kind::Collar, Line::None);
        b.join(i, tub[n][7].unwrap(), v(-0.5, 2.6, z));
        let d = 0.55f32;
        let z = fl[n] + 0.08 + d;
        let (x0, x1) = (3.8f32, hw(d) + 0.05);
        let i = b.bx("Duct boot", Style::Pod, Bay::Workshop, Mat::Steel, zinc, v(-(x0 + x1) * 0.5, 0.5, z), v((x0 - x1) * 0.5, 0.27, 0.24));
        b.label(i, "SHUT");
        b.join(i, duct, v(-3.8, 1.2, z));
        b.join(i, tub[n][5].unwrap(), v(-2.9, 1.2, z));
    }
    let wash = b.rod("Wash tank", Style::Tank, Bay::Workshop, Mat::Paint, white, v(-4.1, 2.47, -8.5), v(-1.7, 2.47, -8.5), 0.55, 0.55);
    b.label(wash, "WASH WATER");
    for x in [-3.6f32, -2.2] { b.join(wash, ps[8].unwrap(), v(x, 1.9, -7.6)); }
    let mast = b.rod("Radio mast", Style::Mast, Bay::Workshop, Mat::Steel, zinc, v(3.3, 1.72, -9.4), v(3.3, 3.7, -9.7), 0.07, 0.03);
    b.join(mast, ps[9].unwrap(), v(3.8, 1.9, -9.4));
    let waste = b.rod("Waste tank", Style::Tank, Bay::Workshop, Mat::Paint, slate, v(-2.37, -2.42, 3.42), v(-2.37, -2.42, 5.6), 0.5, 0.5);
    b.label(waste, "WASTE");
    b.join(waste, d3, v(-3.0, -2.9, 3.7));
    b.join(waste, d3, v(-1.9, -2.9, 3.7));
    let drain = b.run("Drain pipe", Role::Plain, &[v(-1.0, -3.5, fl[1] - 0.3), v(-1.0, -3.5, 4.1), v(-1.95, -2.83, 4.1)], 0.08, zinc);
    for k in [1usize, 2, 3] { b.join(drain, deck[k], v(-1.4, -3.5, fl[k] - 0.3)); }
    b.join_as(drain, waste, v(-1.6, -3.3, 4.5), Kind::Collar, Line::None);

    // ---- fuel ----
    let (mx, my) = (1.2f32, 3.53f32);
    let line = |b: &mut Builder, name, pts: &[V3], r| b.run(name, Role::FuelLine, pts, r, brass);
    let zr = -7.0f32;
    let main = [
        line(&mut b, "Heater main", &[v(mx, 2.27, zr), v(mx, my, zr), v(mx, my, -3.8)], 0.1),
        line(&mut b, "Heater main", &[v(mx, my, -3.8), v(mx, my, -0.5)], 0.1),
        line(&mut b, "Heater main", &[v(mx, my, -0.5), v(mx, my, 2.8)], 0.1),
        line(&mut b, "Heater main", &[v(mx, my, 2.8), v(mx, my, 5.9), v(1.65, my, 6.56), v(1.65, 1.75, 6.56), v(0.0, 1.75, 6.56)], 0.1),
    ];
    let collar = |b: &mut Builder, i: usize, j: usize, p: V3, along: V3, out: V3| { b.seam(i, j, p, along, out, Z, v(0.18, 0.18, 0.14), Kind::Collar, Line::Fuel, false); };
    for (k, z) in [-3.8f32, -0.5, 2.8].into_iter().enumerate() {
        collar(&mut b, main[k], main[k + 1], v(mx, my, z), X, Y);
        b.join(main[k + 1], deck[k + 1], v(mx + 0.5, 3.6, fl[k + 1]));
    }
    for n in 0..3 {
        let d = 0.36f32;
        let z = fl[n] + 0.08 + d;
        let br = line(&mut b, "Heater branch", &[v(mx, my - 0.12, z), v(mx, hh(d) + 0.08, z)], 0.07);
        collar(&mut b, br, main[n], v(mx, my - 0.1, z), Z, X);
        let h = line(&mut b, "Tube heater", &[v(-1.35, 1.8, z), v(1.35, 1.8, z)], 0.1);
        collar(&mut b, br, h, v(mx, hh(d) - 0.03, z), Z, X);
        b.join(h, deck[n], v(-1.0, 1.5, z));
    }
    // inside the plant: day tank, its valve, the burner and the purge port
    let inner = line(&mut b, "Fuel line", &[v(mx, 1.92, zr), v(mx, 1.68, zr), v(3.6, 1.68, zr), v(3.6, 1.3, zr)], 0.09);
    collar(&mut b, main[0], inner, v(mx, 2.08, zr), Z, X);
    let day = b.ball("Day tank", Style::Tank, Bay::Workshop, Mat::Paint, straw, v(2.3, -0.1, -7.3), v(0.6, 0.6, 0.6));
    b.role(day, Role::Tank);
    b.join(day, d0, v(2.9, -0.1, -6.8));
    let valve = |b: &mut Builder, p: V3| { let i = b.bx("Fuel valve", Style::Valve, Bay::Workshop, Mat::Paint, red, p, v(0.2, 0.2, 0.2)); b.role(i, Role::FuelValve); i };
    let dv = valve(&mut b, v(2.3, 0.72, -7.14));
    b.join_as(dv, day, v(1.8, 0.5, -7.2), Kind::Collar, Line::Fuel);
    let rise = line(&mut b, "Fuel line", &[v(2.3, 1.55, zr), v(2.3, 0.99, zr)], 0.09);
    collar(&mut b, rise, inner, v(2.3, 1.58, zr), X, -Z);
    collar(&mut b, rise, dv, v(2.3, 0.94, zr), X, -Z);
    let burn = b.crate_("Start-up burner", slate, v(3.6, 0.76, -7.1), v(0.4, 0.42, 0.4));
    b.label(burn, "BURNER");
    b.join(burn, d0, v(4.2, 0.76, -6.9));
    collar(&mut b, inner, burn, v(3.6, 1.24, zr), X, -Z);
    let port = b.bx("Purge port", Style::Pump, Bay::Workshop, Mat::Paint, c(0xc9a227), v(1.55, 1.3, -7.0), v(0.2, 0.28, 0.24));
    b.role(port, Role::Purge);
    collar(&mut b, port, inner, v(1.55, 1.58, zr), X, -Z);
    // stern tanks between the thrust legs
    let ang = |a: f32, r: f32, z: f32| { let a = a.to_radians(); v(a.cos() * r, a.sin() * r, z) };
    let low = line(&mut b, "Fuel line", &[v(1.65, 1.6, 6.56), v(1.65, -0.875, 6.56), v(-1.65, -0.875, 6.56)], 0.1);
    collar(&mut b, main[3], low, v(1.65, 1.62, 6.56), X, Z);
    for a in [90.0f32, -30.0, 210.0] {
        let t = b.ball("Fuel tank", Style::Tank, Bay::Workshop, Mat::Paint, straw, ang(a, 1.75, 4.86), v(1.2, 1.2, 1.2));
        b.role(t, Role::Tank);
        b.label(t, "FUEL");
        let s = b.bx("Tank saddle", Style::Cradle, Bay::Press, Mat::Steel, slate, ang(a, 1.75, 3.55), v(0.45, 0.45, 0.16));
        b.join(s, d3, ang(a, 2.6, 3.5));
        b.join_as(s, t, ang(a, 2.5, 3.8), Kind::Latch, Line::None);
        let f = valve(&mut b, ang(a, 1.75, 6.27));
        b.join_as(f, t, ang(a, 2.4, 6.1), Kind::Collar, Line::Fuel);
        let l = if a == 90.0 { main[3] } else { low };
        let p = ang(a, 1.75, 6.47);
        collar(&mut b, l, f, p, X, Y);
    }
    let feed = line(&mut b, "Fuel line", &[v(-1.65, -0.875, 6.7), v(-1.65, -0.875, 8.2), v(-1.13, -0.6, 8.2)], 0.1);
    collar(&mut b, low, feed, v(-1.65, -0.875, 6.67), Y, -X);

    // ---- stern ----
    for a in [30.0f32, 150.0, 270.0] {
        let l = b.beam("Thrust leg", Style::Beam, Bay::Press, Mat::Paint, slate, ang(a, 2.9, 3.42), ang(a, 1.1, 7.0), 0.13, 0.13);
        b.join(l, d3, ang(a, 3.4, 3.7));
        b.join(l, mount, ang(a, 1.7, 6.8));
    }
    let eng = b.rod("Carrier engine", Style::Engine, Bay::Workshop, Mat::Steel, zinc, v(0.0, 0.0, 7.6), v(0.0, 0.0, 11.0), 1.15, 1.15);
    for s in [1.0f32, -1.0] { b.join(eng, mount, v(s * 1.7, 0.6, 7.6)); }
    collar(&mut b, feed, eng, v(-1.07, -0.57, 8.2), Z, -Y);
    let bell = b.bell("Engine bell", v(0.0, 0.0, 11.02), v(0.0, 0.0, 13.7), 0.6, 1.3);
    b.join(bell, eng, v(1.4, 0.0, 11.1));

    // ---- lights ----
    let warm = v(1.0, 0.78, 0.5) * 5.0;
    b.lamp(wall, v(-1.8, 0.9, -10.25), v(0.2, -0.3, 1.0), warm, v(-4.7, -2.1, -10.32), v(4.7, 2.1, -6.68));
    b.lamp(wall, v(-0.3, 1.05, -10.55), v(0.0, -0.4, -1.0), warm, v(-1.6, -1.3, -13.2), v(1.6, 1.3, -10.48));
    b.lamp(ow, v(5.4, 0.85, 2.5), v(-1.0, -0.6, 0.2), v(0.9, 0.95, 1.0) * 3.0, v(3.0, -0.93, 1.85), v(5.5, 0.93, 3.23));
    b.finish(5, v(15.0, 7.5, 17.0))
}
