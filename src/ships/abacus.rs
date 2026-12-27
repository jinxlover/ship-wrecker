//! Slow Abacus, a container hauler: two flat beams between two uprights, with freight boxes held on both sides by magnets.
use super::*;

/// Half size of the one freight box this corporation uses, with its length along z.
const BOX: V3 = v(1.5, 1.5, 2.35);
/// Distance from the centre line to the middle of a loaded box.
const OUT: f32 = 2.8;
/// Height of the middle of a loaded box above or below the arms.
const UP: f32 = 1.55;

/// One side of a freight box that is built of plates.
#[derive(Clone, Copy)]
enum Side { Open, Shut(Skin), /** Plate below, window above. */ Window(Skin) }
/// The six sides of a plated box, each long side in two halves: roof, floor, front (-w), back (+w), then the two ends.
type Sides = [[Side; 2]; 5];
struct Boxed { cage: usize, front: [Option<usize>; 2], back: [Option<usize>; 2], roof: [Option<usize>; 2], floor: [Option<usize>; 2], ends: [Option<usize>; 2] }

/// A freight box with a cage of corner posts and plates over it. `across` turns its length onto x.
fn plated(b: &mut Builder, at: V3, across: bool, sides: Sides, tint: V3, door: bool, room: u8) -> Boxed {
    let m = |u: f32, y: f32, w: f32| if across { v(u, y, w) } else { v(w, y, u) };
    let (l, h) = (BOX.z, BOX.x);
    let (li, hi, r) = (l - 0.21, h - 0.21, 0.09);
    let mut prims = vec![];
    let mut bar = |c: V3, half: V3| prims.push(Prim::new(Form::Box, half).at(c, QI));
    for s in [-1.0f32, 1.0] { for t in [-1.0f32, 1.0] {
        bar(m(0.0, s * hi, t * hi), m(li, r, r));
        bar(m(s * li, t * hi, 0.0), m(r, r, hi - r));
        // across the middle of the roof and the floor
        if t > 0.0 { bar(m(0.0, s * hi, 0.0), m(r, r, hi - r)); }
        for u in [-li, li] { if s > 0.0 { bar(m(u, 0.0, t * hi), m(r, hi - r, r)); } }
        // corner castings stand proud of the plates, so boxes meet corner to corner
        for u in [-1.0f32, 1.0] { bar(m(u * (l - 0.08), s * (h - 0.08), t * (h - 0.08)), v(0.13, 0.13, 0.13)); }
    } }
    // the middle posts, left out where there is a door
    for t in [-1.0f32, 1.0] { if t > 0.0 || !door { bar(m(0.0, 0.0, t * hi), m(r, hi - r, r)); } }
    let cage = b.part("Box frame", Style::Cage, Bay::Press, Mat::Steel, tint, prims, at, QI);
    let gap = 0.012;
    let lay = |b: &mut Builder, face: usize, half: usize, y0: f32, y1: f32, s: Skin| {
        let (u0, u1) = if half == 0 { (-l + 0.02, 0.0) } else { (0.0, l - 0.02) };
        let (p, out, up) = match face {
            0 | 1 => { let q = if face == 0 { 1.0 } else { -1.0 }; ([m(u0, q * h, y0), m(u1, q * h, y0), m(u1, q * h, y1), m(u0, q * h, y1)], v(0.0, q, 0.0), m(0.0, 0.0, 1.0)) }
            2 | 3 => { let q = if face == 3 { 1.0 } else { -1.0 }; ([m(u0, y0, q * h), m(u1, y0, q * h), m(u1, y1, q * h), m(u0, y1, q * h)], m(0.0, 0.0, q), Y) }
            _ => { let q = if half == 0 { -1.0 } else { 1.0 }; ([m(q * l, y0, -h + 0.12), m(q * l, y0, h - 0.12), m(q * l, y1, h - 0.12), m(q * l, y1, -h + 0.12)], m(q, 0.0, 0.0), Y) }
        };
        let k = b.panel(s, p.map(|q| at + q), out, 0.1, gap);
        b.parts[k].label = s.label;
        b.parts[k].rooms = [room, NOROOM];
        let mid = (p[0] + p[1] + p[2] + p[3]) * 0.25;
        let len = ((y1 - y0) * 0.5 - 0.15).min(0.36);
        if face < 4 {
            let e = if half == 0 { -1.0 } else { 1.0 };
            let y = (y1 - y0).min(2.0) * 0.18 * e;
            for (u, dy) in [(e * li, -y), (e * 0.17, y)] {
                let c = m(u, 0.0, 0.0) + up * (mid.dot(up) + dy) + out * (h - 0.05);
                b.seam(k, cage, at + c, up, out, ZERO, v(len, 0.14, 0.12), Kind::Weld, Line::None, false);
            }
        } else {
            for t in [-1.0f32, 1.0] { b.seam(k, cage, at + m(mid.dot(m(1.0, 0.0, 0.0)), t * 0.4, t * hi) - out * 0.05, up, out, ZERO, v(len, 0.14, 0.12), Kind::Weld, Line::None, false); }
        }
        k
    };
    let mut all = [[None; 2]; 5];
    for (f, pair) in sides.iter().enumerate() { for (i, s) in pair.iter().enumerate() {
        let w = if f < 2 || f == 4 { h - 0.12 } else { h - 0.02 };
        match *s {
            Side::Open => {}
            Side::Shut(s) => all[f][i] = Some(lay(b, f, i, -w, w, s)),
            Side::Window(s) => { all[f][i] = Some(lay(b, f, i, -w, 0.1, s)); lay(b, f, i, 0.1, w, glazed("Bridge window").unwrap()); }
        }
    } }
    Boxed { cage, front: all[2], back: all[3], roof: all[0], floor: all[1], ends: all[4] }
}

/// The upright portal at either end of the beams: outer half width, z, half depth, thickness of the posts.
fn portal(b: &mut Builder, name: &'static str, w: f32, z: f32, d: f32, t: f32, tint: V3) -> usize {
    let mut prims = vec![];
    for s in [-1.0f32, 1.0] {
        prims.push(Prim::new(Form::Box, v(t, 2.0, d)).at(v(s * (w - t), 0.0, 0.0), QI));
        prims.push(Prim::new(Form::Box, v(w, 0.2, d)).at(v(0.0, s * 2.2, 0.0), QI));
        // cheeks that close the corner between the beams and the first boxes
        if d > 0.3 { for y in [-1.1, 1.1] { prims.push(Prim::new(Form::Box, v(0.035, 0.9, 0.217)).at(v(s * 1.287, y, d + 0.217), QI)); } }
    }
    b.part(name, Style::Beam, Bay::Press, Mat::Paint, tint, prims, v(0.0, 0.0, z), QI)
}

struct Stop { arms: [[usize; 2]; 2], clamps: [[usize; 2]; 2], guide: usize }

/// One station: clamp frame, four arms, four clamps, guide magnet, battery, breaker and cables.
fn station(b: &mut Builder, z: f32, top: usize, keel: usize, plate: &'static str, name: &'static str, nums: [&'static str; 2]) -> Stop {
    let (zinc, dark, amber, copper) = (c(0x8b9196), c(0x2b2d31), c(0xc08a2c), c(0x9a5f3a));
    let mut prims = vec![];
    for s in [-1.0f32, 1.0] {
        prims.push(Prim::new(Form::Box, v(0.14, 1.9, 0.25)).at(v(s * 0.84, 0.0, 0.0), QI));
        prims.push(Prim::new(Form::Box, v(0.7, 0.06, 0.25)).at(v(0.0, s * 1.84, 0.0), QI));
        prims.push(Prim::new(Form::Box, v(0.13, 0.12, 2.64)).at(v(s * 1.11, 0.0, 0.0), QI));
    }
    // station 2 has its arms welded on, so its frame leaves in one piece
    let whole = z == 0.0;
    if whole { for s in [-1.0f32, 1.0] { for e in [-1.0f32, 1.0] {
        prims.push(Prim::new(Form::Box, v(1.36, 0.12, 0.11)).at(v(s * 2.6, 0.0, e * 2.53), QI));
        prims.push(Prim::new(Form::Box, v(0.16, 0.62, 0.11)).at(v(s * 3.8, 0.0, e * 2.53), QI));
    } } }
    let frame = b.part("Clamp frame", Style::Cage, Bay::Press, Mat::Steel, zinc, prims, v(0.0, 0.0, z), QI);
    b.label(frame, plate);
    b.join(frame, top, v(0.85, 1.6, z - 1.0));
    b.join(frame, keel, v(0.85, -1.6, z - 1.0));
    let mut arms = [[0; 2]; 2];
    let mut clamps = [[0; 2]; 2];
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        for (k, e) in [-1.0f32, 1.0].into_iter().enumerate() {
            let o = v(s * 2.6, 0.0, z + e * 2.53);
            let a = if whole { frame } else { b.part("Box arm", Style::Cage, Bay::Press, Mat::Steel, zinc, vec![
                Prim::new(Form::Box, v(1.36, 0.12, 0.11)),
                Prim::new(Form::Box, v(0.16, 0.62, 0.11)).at(v(s * 1.2, 0.0, 0.0), QI),
            ], o, QI) };
            if !whole { b.label(a, nums[i]); b.join(a, frame, v(s * 1.3, 1.0, z + e * 2.53)); }
            arms[i][k] = a;
            let m = b.bx("Clamp magnet", Style::Clamp, Bay::Workshop, Mat::Copper, copper, v(s * 1.14, e * 1.08, z), v(0.16, 0.76, 1.2));
            b.role(m, Role::Coil);
            b.label(m, plate);
            b.parts[m].value *= 0.6;
            b.join(m, frame, v(s * 0.98, e * 1.1, z - 1.0));
            clamps[i][k] = m;
        }
    }
    let post = b.rod("Guide post", Style::Pylon, Bay::Press, Mat::Steel, zinc, v(0.0, 2.3, z), v(0.0, 3.2, z), 0.3, 0.3);
    b.join(post, top, v(0.0, 2.5, z - 1.0));
    // the guide magnet: poles up, always on, as wide as the gap between two boxes
    let guide = b.part("Guide magnet", Style::Magnet, Bay::Vault, Mat::Dark, dark, vec![Prim::new(Form::Box, v(1.38, 0.5, 0.34))], v(0.0, 3.54, z), Q::axes(X, -Z, Y));
    b.role(guide, Role::Magnet);
    b.label(guide, name);
    b.parts[guide].mass = 780.0;
    b.parts[guide].value *= 3.2;
    b.join(guide, post, v(0.0, 2.8, z - 1.0));
    // its keeper is clipped under the station, below the keel beam and clear of the yard's posts
    // station 3 is beside the crew, who keep theirs on the back of the bridge
    if z < 3.0 {
        let k = keeper(b, v(0.78, -2.44, z), QI);
        for e in [-1.0f32, 1.0] { b.join_as(k, keel, v(0.78, -2.6, z + e * 1.4), Kind::Latch, Line::None); }
    }
    let bat = b.bx("Clamp battery", Style::Battery, Bay::Workshop, Mat::Dark, c(0x4a4f55), v(0.0, -0.4, z), v(0.62, 1.5, 0.45));
    b.role(bat, Role::Source);
    b.label(bat, plate);
    b.join(bat, keel, v(0.0, -1.7, z - 1.2));
    let brk = b.part("Breaker", Style::Breaker, Bay::Workshop, Mat::Paint, amber, vec![Prim::new(Form::Box, v(0.34, 0.4, 0.14))], v(0.0, 0.2, z - 0.59), Q::axes(-X, Y, -Z));
    b.role(brk, Role::Breaker);
    b.join_as(brk, bat, v(0.0, 1.2, z - 0.6), Kind::Plug, Line::Power);
    b.join(brk, bat, v(0.8, 0.2, z - 0.7));
    let zw = z - 0.66;
    let wt = c(0x1c1d20);
    // one harness: a tray across, a drop on each side, and a plug to every clamp
    let mut tray = vec![];
    for (p, q) in [(v(-0.9, -0.3, 0.0), v(0.9, -0.3, 0.0)), (v(-0.9, -0.95, 0.0), v(-0.9, 0.95, 0.0)), (v(0.9, -0.95, 0.0), v(0.9, 0.95, 0.0))] {
        let d = q - p;
        tray.push(Prim::new(Form::Cone(0.07, 0.07), v(0.07, 0.07, d.len() * 0.5 + 0.04)).at((p + q) * 0.5, Q::frame(d, Y)));
    }
    let w = b.part("Power run", Style::Wire, Bay::Workshop, Mat::Rubber, wt, tray, v(0.0, 0.0, zw), QI);
    b.role(w, Role::Wire);
    b.join_as(w, brk, v(0.0, -0.3, zw - 0.8), Kind::Plug, Line::Power);
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        for (k, e) in [-1.0f32, 1.0].into_iter().enumerate() { b.join_as(w, clamps[i][k], v(s * 0.8, e * 0.8, zw - 0.8), Kind::Plug, Line::Power); }
    }
    Stop { arms, clamps, guide }
}

fn keeper(b: &mut Builder, pos: V3, rot: Q) -> usize {
    let i = b.part("Keeper", Style::Keeper, Bay::Vault, Mat::Steel, c(0x4b4f55), vec![Prim::new(Form::Box, v(0.36, 0.13, 1.15))], pos, rot);
    b.role(i, Role::Keeper);
    b.parts[i].mass = 280.0;
    i
}
/// Pin a box to the two arm heads beside it, and latch the wall that faces its clamp.
fn pin(b: &mut Builder, k: usize, wall: usize, st: &Stop, side: usize, high: bool, z: f32) {
    let s = if side == 0 { -1.0 } else { 1.0 };
    let y = if high { 0.46 } else { -0.46 };
    for (e, d) in [(0, -1.0f32), (1, 1.0)] {
        b.seam(k, st.arms[side][e], v(s * 4.0, y, z + d * 2.385), Y, X * s, Z, v(0.24, 0.24, 0.16), Kind::Latch, Line::None, false);
    }
    shoe(b, wall, st, side, high, z);
}
/// The latch at the after edge of a clamp. Cut it with the clamp alive and it bites.
fn shoe(b: &mut Builder, wall: usize, st: &Stop, side: usize, high: bool, z: f32) {
    let s = if side == 0 { -1.0 } else { 1.0 };
    b.seam(wall, st.clamps[side][high as usize], v(s * 1.3, if high { 1.08 } else { -1.08 }, z + 1.2), Y, Z, X, v(0.24, 0.14, 0.12), Kind::Latch, Line::None, false);
}
/// An empty place: a steel plate closes the clamp, so it pulls at nothing.
fn empty(b: &mut Builder, st: &Stop, side: usize, high: bool, z: f32) {
    let s = if side == 0 { -1.0 } else { 1.0 };
    let k = b.bx("Closing plate", Style::Deck, Bay::Press, Mat::Rust, c(0x6a4636), v(s * 1.335, if high { 1.08 } else { -1.08 }, z), v(0.03, 0.7, 1.15));
    b.parts[k].mass = 90.0;
    shoe(b, k, st, side, high, z);
}
fn place(side: usize, high: bool, z: f32) -> V3 { v(if side == 0 { -OUT } else { OUT }, if high { UP } else { -UP }, z) }

pub fn build(mut b: Builder) -> Ship {
    let (plum, faded, zinc, dark, steel, foam, amber) = (c(0x5a3a4e), c(0x8a7078), c(0x8b9196), c(0x2b2d31), c(0x9aa0a6), c(0xb9bcb8), c(0xc08a2c));
    const ZS: [f32; 3] = [-6.0, 0.0, 6.0];

    // ---- beams and uprights ----
    let mut beams = [[0; 3]; 2];
    for (k, y) in [2.1f32, -2.1].into_iter().enumerate() {
        for (i, (z0, z1)) in [(-8.8f32, -3.01f32), (-2.99, 2.99), (3.01, 9.65)].into_iter().enumerate() {
            beams[k][i] = b.bx(["Top beam", "Lower beam"][k], Style::Beam, Bay::Press, Mat::Steel, zinc, v(0.0, y, (z0 + z1) * 0.5), v(1.25, 0.2, (z1 - z0) * 0.5));
            // the engines pull on the first length, so it is doubled inside and does not split
            if i == 0 { b.parts[beams[k][0]].prims.push(Prim::new(Form::Box, v(0.62, 0.05, 0.7)).at(v(0.0, -y.signum() * 0.24, -2.0), QI)); }
        }
        for i in 0..2 { for x in [-0.7, 0.7] { b.join(beams[k][i], beams[k][i + 1], v(x, y * 1.6, [-3.0, 3.0][i])); } }
    }
    let [top, keel] = beams;
    b.parts[keel[1]].anchor = true;
    let bow = portal(&mut b, "Bow frame", 2.35, -9.3, 0.5, 0.15, plum);
    let tail = portal(&mut b, "Tail frame", 2.35, 9.77, 0.12, 0.15, plum);
    for (y, bm) in [(1.0f32, top), (-1.0, keel)] {
        for x in [-0.7, 0.7] { b.join(bow, bm[0], v(x, y * 3.4, -8.8)); b.join(tail, bm[2], v(x, y * 3.4, 9.65)); }
    }

    // ---- bow: arms, engines, radiators, tanks ----
    for s in [1.0f32, -1.0] {
        let up = Y * s;
        let arm = b.part("Thrust arm", Style::Pylon, Bay::Press, Mat::Steel, zinc, vec![Prim::new(Form::Plate([-0.5, 0.5, -0.3, 0.3]), v(0.5, 0.35, 1.7))], v(0.0, s * 4.1, -9.3), Q::axes(Z, up.cross(Z), up));
        for x in [-1.0, 1.0] { b.join(arm, bow, v(x, s * 2.6, -9.3)); }
        let stay = b.beam("Arm stay", Style::Beam, Bay::Press, Mat::Steel, zinc, v(0.0, s * 5.35, -8.9), v(0.0, s * 2.42, -7.3), 0.12, 0.12);
        b.join(stay, arm, v(0.9, s * 5.4, -8.9));
        b.join(stay, top_or(top, keel, s), v(0.9, s * 2.5, -7.3));
        let d = v(0.0, s * 0.1045, 0.9945);
        let p = v(0.0, s * 6.63, -9.3);
        let e = b.rod("Towing engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, p - d * 1.8, p + d * 1.8, 0.8, 0.8);
        for x in [-1.0, 1.0] { b.join(e, arm, v(x, s * 5.8, -9.3)); }
        let n = b.bell("Engine bell", p + d * 1.82, p + d * 3.7, 0.42, 0.95);
        b.join(n, e, v(0.0, s * 8.4, -7.3));
        for x in [-1.0f32, 1.0] {
            let r = b.bx("Radiator", Style::Radiator, Bay::Press, Mat::Dark, dark, v(x * 1.52, s * 4.5, -9.3), v(1.15, 1.05, 0.05));
            for y in [3.9, 5.1] { b.join(r, arm, v(x * 0.45, s * y, -10.3)); }
        }
    }
    // the plate is ribbed, so it comes off whole
    let mut ribs = vec![Prim::new(Form::Box, v(2.04, 1.98, 0.04))];
    for y in [-1.3, 0.0, 1.3] { ribs.push(Prim::new(Form::Box, v(2.0, 0.06, 0.07)).at(v(0.0, y, 0.1), QI)); }
    let shut = b.part("Bow cover", Style::Cage, Bay::Press, Mat::Paint, plum, ribs, v(0.0, 0.0, -9.7), QI);
    for x in [-1.0f32, 1.0] { b.seam(shut, bow, v(x * 2.05, 0.0, -9.76), Y, -Z, X, v(0.3, 0.14, 0.12), Kind::Bracket, Line::None, false); }
    let saddle = b.bx("Tank saddle", Style::Pylon, Bay::Press, Mat::Steel, zinc, v(0.0, 0.0, -10.1), v(2.33, 0.5, 0.28));
    for x in [-1.0f32, 1.0] {
        b.join(saddle, bow, v(x * 2.2, 0.9, -9.6));
        let t = b.rod("Drive tank", Style::Tank, Bay::Workshop, Mat::Paint, faded, v(x * 1.15, 0.0, -13.3), v(x * 1.15, 0.0, -10.4), 1.1, 1.1);
        b.label(t, "EMPTY");
        b.join_as(t, saddle, v(x * 1.15, 1.2, -10.3), Kind::Collar, Line::None);
        b.join_as(t, saddle, v(x * 1.15, -1.2, -10.3), Kind::Collar, Line::None);
    }

    // ---- three stations, the same but for what they carry ----
    let st = [
        station(&mut b, ZS[0], top[0], keel[0], "STATION 1", "GUIDE 1", ["01", "02"]),
        station(&mut b, ZS[1], top[1], keel[1], "STATION 2", "GUIDE 2", ["03", "04"]),
        station(&mut b, ZS[2], top[2], keel[2], "STATION 3", "GUIDE 3", ["05", "06"]),
    ];
    let steel_box = |b: &mut Builder, tint: V3, at: V3| {
        let k = b.part("Steel box", Style::Freight, Bay::Press, Mat::Rust, tint, vec![
            Prim::new(Form::Box, v(BOX.x, BOX.y, BOX.z - 0.07)).at(v(0.0, 0.0, -0.07), QI),
            Prim::new(Form::Box, v(BOX.x, BOX.y, 0.07)).at(v(0.0, 0.0, BOX.z - 0.07), QI),
        ], at, QI);
        b.parts[k].mass = 680.0;
        b.label(k, "UNDRELL");
        k
    };
    let (rust, bark) = (c(0x7d4a35), c(0x5f3b30));
    for (i, high, tint) in [(0, true, rust), (0, false, bark), (1, false, rust), (2, false, bark)] {
        let k = steel_box(&mut b, tint, place(0, high, ZS[i]));
        pin(&mut b, k, k, &st[i], 0, high, ZS[i]);
    }
    // the last box of the trip: the guide magnet took it, and nobody drew it down and pinned it
    let k = steel_box(&mut b, rust, v(-2.9, 2.2, ZS[2]));
    b.join_as(k, st[2].guide, v(-1.39, 3.5, ZS[2]), Kind::Grip, Line::None);
    for (i, side, high) in [(1, 1, true), (2, 0, true), (2, 1, false)] { empty(&mut b, &st[i], side, high, ZS[i]); }
    // both doors of the open box, torn off: one hangs on the first guide, one lies across the poles of the second
    for (i, at, up) in [(0usize, v(0.1, 3.62, ZS[0] - 0.56), false), (1, v(0.25, 3.935, 0.1), true)] {
        let (h, q) = (v(1.2, 0.05, 0.7), if up { QI } else { Q::axes(X, -Z, Y) });
        let mut prims = vec![Prim::new(Form::Box, h)];
        for x in [-0.8f32, 0.0, 0.8] { prims.push(Prim::new(Form::Box, v(0.06, 0.03, 0.62)).at(v(x, 0.08, 0.0), QI)); }
        let d = b.part("Box door", Style::Cage, Bay::Press, Mat::Rust, bark, prims, at, q);
        b.parts[d].mass = 130.0;
        b.join_as(d, st[i].guide, at, Kind::Grip, Line::None);
    }
    for i in [0, 2] {
        let at = place(1, true, ZS[i]);
        let mut prims = vec![Prim::new(Form::Box, v(BOX.x, BOX.y, 2.05)).at(v(0.0, 0.0, -0.3), QI)];
        for x in [-1.38, 1.38] { for y in [-1.38, 1.38] { prims.push(Prim::new(Form::Box, v(0.12, 0.12, 0.3)).at(v(x, y, 2.05), QI)); } }
        let k = b.part("Cold box", Style::Freight, Bay::Workshop, Mat::Paint, foam, prims, at, QI);
        b.parts[k].mass = 900.0;
        b.label(k, "UNDRELL");
        pin(&mut b, k, k, &st[i], 1, true, ZS[i]);
        let u = b.bx("Cooling unit", Style::Pump, Bay::Workshop, Mat::Paint, zinc, at + v(0.0, 0.0, 2.04), v(1.2, 1.2, 0.28));
        b.join(u, k, at + v(0.0, 1.6, 1.9));
        b.join(u, k, at + v(0.0, -1.6, 1.9));
    }
    // station 2: steel rolls on an open rack
    let at = place(0, true, ZS[1]);
    let mut prims = vec![Prim::new(Form::Box, v(1.42, 0.1, 2.35)).at(v(0.0, -1.4, 0.0), QI)];
    for z in [-2.25, 2.25] {
        for x in [-1.38, 1.38] { prims.push(Prim::new(Form::Box, v(0.12, 1.4, 0.1)).at(v(x, 0.1, z), QI)); }
        prims.push(Prim::new(Form::Box, v(1.26, 0.1, 0.08)).at(v(0.0, 1.38, z), QI));
        prims.push(Prim::new(Form::Box, v(1.26, 0.1, 0.08)).at(v(0.0, 0.0, z), QI));
    }
    for z in [-0.74, 0.74] { prims.push(Prim::new(Form::Box, v(1.3, 0.1, 0.07)).at(v(0.0, -1.2, z), QI)); }
    // the one wall it keeps is the one the clamp holds
    prims.push(Prim::new(Form::Box, v(0.04, 0.8, 1.3)).at(v(1.46, -0.4, 0.0), QI));
    let rack = b.part("Roll rack", Style::Cage, Bay::Press, Mat::Steel, plum, prims, at, QI);
    b.parts[rack].mass = 700.0;
    pin(&mut b, rack, rack, &st[1], 0, true, ZS[1]);
    for z in [-1.45f32, 0.0, 1.45] {
        let r = b.rod("Steel roll", Style::Roll, Bay::Press, Mat::Steel, steel, at + v(-1.2, -0.62, z), at + v(1.2, -0.62, z), 0.67, 0.67);
        b.parts[r].mass = 900.0;
        b.parts[r].value *= 2.2;
        b.join(r, rack, at + v(-1.9, -1.2, z));
        b.join(r, rack, at + v(1.9, -1.2, z));
    }
    // station 2: a tank in an open frame
    let at = place(1, false, ZS[1]);
    let mut prims = vec![];
    for s in [-1.0f32, 1.0] { for t in [-1.0f32, 1.0] {
        prims.push(Prim::new(Form::Box, v(0.1, 0.1, 2.35)).at(v(s * 1.4, t * 1.4, 0.0), QI));
        prims.push(Prim::new(Form::Box, v(0.1, 1.3, 0.1)).at(v(s * 1.4, 0.0, t * 2.25), QI));
        prims.push(Prim::new(Form::Box, v(1.3, 0.1, 0.1)).at(v(0.0, s * 1.4, t * 2.25), QI));
    } }
    for z in [-1.3, 1.3] { prims.push(Prim::new(Form::Box, v(1.3, 0.12, 0.12)).at(v(0.0, -1.38, z), QI)); }
    prims.push(Prim::new(Form::Box, v(0.04, 0.8, 1.3)).at(v(-1.46, 0.4, 0.0), QI));
    let cage = b.part("Tank frame", Style::Cage, Bay::Workshop, Mat::Steel, plum, prims, at, QI);
    b.parts[cage].mass = 500.0;
    pin(&mut b, cage, cage, &st[1], 1, false, ZS[1]);
    let t = b.rod("Box tank", Style::Tank, Bay::Workshop, Mat::Steel, foam, at + v(0.0, 0.0, -2.1), at + v(0.0, 0.0, 2.1), 1.24, 1.24);
    b.label(t, "EMPTY");
    for z in [-1.3, 1.3] { b.join_as(t, cage, at + v(1.3, -1.4, z), Kind::Collar, Line::None); }
    // station 1: a box built of plates, open on its outer side
    let boxed = |label, tint| Skin { label, style: Style::Corrugate, ..skin("Box plate", tint).unwrap() };
    let (w, wf) = (Side::Shut(boxed("", plum)), Side::Shut(boxed("", faded)));
    // freight boxes are bare steel, the crew's are painted aluminium
    let ws = Side::Shut(Skin { mat: Mat::Rust, name: "Steel plate", ..boxed("FE", bark) });
    let named = |s: &'static str, tint: V3| Side::Shut(boxed(s, tint));
    let at = place(1, false, ZS[0]);
    let parts = plated(&mut b, at, false, [[ws, ws], [ws, ws], [ws, ws], [Side::Open, Side::Open], [ws, ws]], bark, false, NOROOM);
    b.parts[parts.cage].name = "Open box frame";
    pin(&mut b, parts.cage, parts.front[1].unwrap(), &st[0], 1, false, ZS[0]);
    for (i, (z, hz, hy)) in [(-1.5f32, 0.5f32, 0.55f32), (-0.35, 0.45, 0.4), (0.8, 0.5, 0.6), (1.75, 0.3, 0.35)].into_iter().enumerate() {
        let k = b.bx("Small freight", Style::Crate, Bay::Workshop, Mat::Paint, [plum, zinc, amber, plum][i], at + v(-0.35, -1.38 + hy, z), v(0.65, hy, hz));
        b.join(k, parts.floor[(z > 0.0) as usize].unwrap(), at + v(0.6, -1.2, z));
    }

    // ---- the crew's three boxes, crosswise on the tail frame ----
    let zt = 11.4;
    let bridge_r = b.room("bridge", v(-2.24, 1.71, 10.01), v(2.24, 4.49, 12.79), 0.0);
    let bunk_r = b.room("bunk room", v(-2.24, -1.39, 10.01), v(2.24, 1.39, 12.79), 0.0);
    let power_r = b.room("power room", v(-2.24, -4.49, 10.01), v(2.24, -1.71, 12.79), 0.0);
    let sill = |tint| Side::Window(boxed("", tint));
    let bridge = plated(&mut b, v(0.0, 3.1, zt), true, [[w, w], [Side::Open, w], [sill(plum), sill(plum)], [w, sill(plum)], [named("A", plum), named("A", plum)]], zinc, false, bridge_r);
    let bunk = plated(&mut b, v(0.0, 0.0, zt), true, [[Side::Open, wf], [wf, Side::Open], [Side::Open, Side::Open], [named("UNDRELL", faded), named("STERN", faded)], [named("B", faded), named("B", faded)]], zinc, true, bunk_r);
    let power = plated(&mut b, v(0.0, -3.1, zt), true, [[w, Side::Open], [w, w], [w, w], [w, w], [named("C", plum), named("C", plum)]], zinc, false, power_r);
    let sq: Outline = vec![(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)];
    let gate = (0.0f32, 0.62f32, -1.0f32, 1.05f32);
    let front = b.bulkhead("Bunk room wall", Station(zt - 1.45, 2.32, 1.48, 0.0), &sq, 0.0, 0.1, faded, Some(gate));
    b.parts[front].rooms = [bunk_r, NOROOM];
    for x in [-1.0f32, 1.0] { for y in [-0.5f32, 0.5] { b.seam(front, bunk.cage, v(x * 2.14, y, zt - 1.45), Y, -Z, X, v(0.3, 0.14, 0.12), Kind::Weld, Line::None, false); } }
    b.door("Bunk room door", front, gate, 1.0, 1.0, [bunk_r, NOROOM], amber);
    for (lo, hi) in [(bunk.cage, bridge.cage), (power.cage, bunk.cage)] {
        let y = if hi == bridge.cage { UP } else { -UP };
        for x in [-1.0f32, 1.0] { for z in [-1.0f32, 1.0] { b.seam(hi, lo, v(x * 2.25, y, zt + z * 1.4), X, Z * z, Y, v(0.22, 0.2, 0.16), Kind::Latch, Line::None, false); } }
    }
    for x in [-1.0f32, 1.0] { for y in [-1.0f32, 1.0] { b.seam(bunk.cage, tail, v(x * 2.25, y * 1.4, zt - 1.53), Y, X * x, Z, v(0.24, 0.2, 0.16), Kind::Bracket, Line::None, false); } }

    // the keeper of station 3 on the back of the bridge, and the spare on the back of the power room
    for (y, wall) in [(2.3f32, bridge.back), (-2.7, power.back)] {
        let k = keeper(&mut b, v(0.0, y, zt + 1.66), Q::axes(Y, Z, X));
        for (i, x) in [-0.8f32, 0.8].into_iter().enumerate() { b.join_as(k, wall[i].unwrap(), v(x, y + 0.6, zt + 1.6), Kind::Latch, Line::None); }
    }

    // ---- bridge: the floor is under the starboard half ----
    let y0 = 1.7;
    let desk = b.bx("Pilot desk", Style::Console, Bay::Workshop, Mat::Dark, dark, v(1.15, y0 + 0.48, 10.5), v(0.8, 0.48, 0.36));
    b.join(desk, bridge.floor[1].unwrap(), v(1.15, y0 + 0.1, 11.4));
    let seat = b.bx("Pilot seat", Style::Seat, Bay::Workshop, Mat::Dark, dark, v(1.15, y0 + 0.5, 11.75), v(0.32, 0.5, 0.34));
    b.join(seat, bridge.floor[1].unwrap(), v(0.4, y0 + 0.2, 11.75));
    // fittings on the end walls are held at the edge that faces the front of the ship
    let hang = |b: &mut Builder, k: usize, wall: Option<usize>, y: f32| {
        let (x, z) = (b.parts[k].pos.x.signum(), b.parts[k].pos.z - b.parts[k].half.z);
        b.seam(k, wall.unwrap(), v(x * 2.2, y, z - 0.02), Y, -Z, X, v(0.24, 0.14, 0.12), Kind::Bracket, Line::None, false);
    };
    let lk = b.bx("Suit locker", Style::Locker, Bay::Vault, Mat::Paint, zinc, v(-1.98, 3.3, 11.8), v(0.26, 0.9, 0.7));
    hang(&mut b, lk, bridge.ends[0], 3.3);
    let rk = b.bx("Radio rack", Style::Fitting, Bay::Vault, Mat::Paint, dark, v(2.04, 3.55, 12.1), v(0.2, 0.55, 0.45));
    hang(&mut b, rk, bridge.ends[1], 3.55);
    // ladders through the two hatches
    for (x, y, z, cage) in [(-0.42f32, 1.55f32, 12.62f32, bunk.cage), (0.42, -1.55, 12.62, bunk.cage)] {
        let mut prims = vec![];
        for s in [-1.0f32, 1.0] { prims.push(Prim::new(Form::Box, v(0.03, 1.1, 0.03)).at(v(s * 0.21, 0.0, 0.0), QI)); }
        for k in 0..6 { prims.push(Prim::new(Form::Box, v(0.18, 0.02, 0.02)).at(v(0.0, k as f32 * 0.38 - 0.95, 0.0), QI)); }
        let l = b.part("Ladder", Style::Cage, Bay::Press, Mat::Steel, amber, prims, v(x, y, z), QI);
        b.seam(l, cage, v(x - x.signum() * 0.27, y.signum() * 1.15, z), Y, -Z, X, v(0.2, 0.13, 0.12), Kind::Bracket, Line::None, false);
    }
    // ---- bunk room: bunks to port, stores to starboard ----
    for y in [-0.76f32, 0.45] {
        let k = b.bx("Crew bunk", Style::Bunk, Bay::Workshop, Mat::Dark, c(0x8a5a2c), v(-1.82, y, 11.72), v(0.42, 0.32, 0.95));
        hang(&mut b, k, bunk.ends[0], y);
    }
    let gal = b.bx("Galley", Style::Fitting, Bay::Vault, Mat::Paint, zinc, v(1.95, 0.1, 11.8), v(0.29, 0.8, 0.8));
    hang(&mut b, gal, bunk.ends[1], 0.1);
    let wt = b.rod("Water tank", Style::Tank, Bay::Workshop, Mat::Steel, steel, v(0.55, 1.05, 12.42), v(1.55, 1.05, 12.42), 0.31, 0.31);
    b.join(wt, bunk.roof[1].unwrap(), v(1.05, 1.3, 11.6));
    // ---- power room ----
    let y0 = -4.5;
    let gy = b.rod("Gyro", Style::Pump, Bay::Workshop, Mat::Paint, c(0x9a5f3a), v(-1.55, y0, 11.9), v(-1.55, y0 + 0.95, 11.9), 0.55, 0.55);
    b.join(gy, power.floor[0].unwrap(), v(-0.6, y0 + 0.3, 11.5));
    let scr = b.bx("Air scrubber", Style::Pump, Bay::Workshop, Mat::Paint, zinc, v(1.72, y0 + 0.45, 11.9), v(0.42, 0.45, 0.65));
    b.join(scr, power.floor[1].unwrap(), v(0.9, y0 + 0.3, 11.9));
    let drum = b.rod("Cable drum", Style::Winch, Bay::Workshop, Mat::Steel, dark, v(-2.0, -2.2, 12.2), v(-1.2, -2.2, 12.2), 0.38, 0.38);
    b.join(drum, power.roof[0].unwrap(), v(-1.6, -1.9, 11.4));
    let spare = b.bx("Spare clamp", Style::Clamp, Bay::Workshop, Mat::Copper, c(0x9a5f3a), v(-2.08, -3.0, 11.5), v(0.16, 0.42, 0.75));
    hang(&mut b, spare, power.ends[0], -3.0);

    // ---- lights ----
    let (warm, cold) = (v(1.0, 0.76, 0.5) * 4.0, v(0.7, 0.86, 1.0) * 3.6);
    let l = |b: &Builder, r: u8| (b.rooms[r as usize].lo, b.rooms[r as usize].hi);
    let (lo, hi) = l(&b, bridge_r);
    b.lamp(bridge.cage, v(0.0, 4.3, 12.4), v(0.0, -1.0, -0.4), cold, lo, hi);
    let (lo, hi) = l(&b, bunk_r);
    b.lamp(bunk.cage, v(0.9, 1.2, 10.4), v(-0.5, -0.8, 0.5), warm, lo, hi);
    let (lo, hi) = l(&b, power_r);
    b.lamp(power.cage, v(0.0, -1.9, 12.4), v(0.0, -1.0, -0.4), v(1.0, 0.5, 0.28) * 4.0, lo, hi);
    b.finish(6, v(13.0, 7.5, 21.0))
}
fn top_or(top: [usize; 3], keel: [usize; 3], s: f32) -> usize { if s > 0.0 { top[0] } else { keel[0] } }
