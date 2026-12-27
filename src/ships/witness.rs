//! Sober Witness, a hull inspector: an upright lead drum of a cabin with a wide boom turning round its waist, both arms
//! drooping. A plate store and a cold gas drive hang behind it on a spine beam. The source that lights the hull plates is
//! stuck in its tube in front of the cabin.
use super::*;
use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2};

/// How far round the boom stopped, in radians.
pub const YAW: f32 = 0.2094;
/// Where the source is stuck, on the boom before it is turned.
pub const STUCK: V3 = v(0.5, -0.7, -3.2);
/// Where the tube meets the pot, and the middle of the pot, on the boom before it is turned.
const PORT: [V3; 2] = [v(5.43, -2.4077, -3.2), v(5.85, -2.623, -3.2)];
/// The way the source runs home: through the gate, down the right arm and into the pot. Turned with the boom.
static PATH: [V3; 4] = [v(-0.17624, -0.7, -3.23406), v(1.38881, -0.7, -3.56672), v(4.64606, -2.4077, -4.25906), v(5.05689, -2.623, -4.34639)];
/// The cable only pulls, so the crank winds the source one way: home.
pub static ROUTE: crate::rays::Route = crate::rays::Route { path: &PATH, stops: &[0, 3], port: 2, inside: 0.0, jams: &[("Fallen stay", "Stuck. The fallen stay is clamped on the tube gate, in front of the window."), ("Bent bracket", "Stuck. A bent bracket is pinching the tube, out on the arm by the red flask.")],
    lost: Some("The source cannot be wound home any more. Cut free the piece it sits in and send that to a bay. It costs safety and the pay for the flask."),
    safe: "The source is home. The red plug is all that covers the hole in the back of the flask: keep it on." };
/// A point on the boom, turned with it.
pub fn boom(p: V3) -> V3 { Q::axis(Y, YAW).rot(p) }

/// Stand or turn everything built since `from` (parts, seams).
fn turn(b: &mut Builder, from: (usize, usize), q: Q) {
    for p in &mut b.parts[from.0..] { p.pos = q.rot(p.pos); p.rot = q.mul(p.rot); p.slide = q.rot(p.slide); }
    for j in &mut b.joints[from.1..] { j.pos = q.rot(j.pos); j.rot = q.mul(j.rot); }
}
/// A point on an arm: side, distance along from the bend (0 to 1), height off its middle line, z.
fn arm(s: f32, t: f32, h: f32, z: f32) -> V3 { v(s * (2.0 + 3.9 * t + 0.4563 * h), -1.2 - 2.0 * t + 0.8898 * h, z) }
/// Local x runs outwards or inwards along the arm, y stands off it.
fn lean(s: f32) -> Q { Q::axes(v(0.8898, -0.4563 * s, 0.0), v(0.4563 * s, 0.8898, 0.0), Z) }
/// Lead weighs more than its size suggests.
fn heavy(b: &mut Builder, i: usize) { b.parts[i].style = Style::Lead; b.parts[i].mass *= 2.5; }
fn boxes(l: &[(V3, V3)], m: V3) -> Vec<Prim> { l.iter().map(|(p, h)| Prim::new(Form::Box, *h).at(*p - m, QI)).collect() }

pub fn build(mut b: Builder) -> Ship {
    let bone = c(0xc9c6ba);
    let (chalk, ox, line, lead, green, steel, slate) = (c(0xc9c6ba), c(0x6e2323), c(0x24262a), c(0x6c7178), c(0x8fa793), c(0x8b9197), c(0x4a525b));
    let (gas, brass) = (c(0x9fb0b4), c(0x9a7b3c));
    let cabin = b.room("cabin", v(-1.35, -1.42, -1.35), v(1.35, 1.5, 1.35), 1.0);
    let store = b.room("plate store", v(-1.46, 0.08, 2.3), v(1.46, 1.82, 4.75), 0.0);
    let o = round(8);

    // ---- the cabin drum, built lying down and then stood up: local z is up, local y points out of the front ----
    let st = [Station(-1.5, 1.9, 1.9, 0.0), Station(0.1, 1.9, 1.9, 0.0), Station(1.6, 1.9, 1.9, 0.0)];
    let from = (b.parts.len(), b.joints.len());
    let floor = b.bulkhead("Cabin floor", st[0], &o, 0.02, 0.16, slate, None);
    let sill = b.ring(st[1], &o, 0.15, steel);
    b.parts[sill].name = "Sill ring";
    let hatchway = (0.0f32, 0.58f32, -1.58f32, -0.42f32);
    let roof = b.bulkhead("Cabin roof", st[2], &o, 0.02, 0.16, chalk, Some(hatchway));
    let named = |label, name, t| Some(Skin { label, ..skin(name, t).unwrap() });
    // facets run clockwise from the front right: 1 is the right side, 3 the back, 5 the left side, 7 the front
    let sk = b.loft(&st, &o, &[floor, sill, roof], &[cabin, cabin], |s, i| match (s, i) {
        (_, 3) => None, // stern post below, way into the store above
        (0, 1) => skin("Lower plate", chalk),
        (0, _) => skin("Lower plate", chalk),
        (_, 7) | (_, 0) | (_, 6) => glazed("Cabin window"),
        (_, 1) | (_, 5) => skin("Upper plate", chalk),
        _ => skin("Upper plate", ox),
    });
    let hatch = b.door("Roof hatch", roof, hatchway, 1.0, 1.0, [cabin, NOROOM], ox);
    turn(&mut b, from, Q::axis(X, -FRAC_PI_2));
    b.label(hatch, "HATCH");
    // the front window's lower clamp sits to the left, so the jammed gate can be seen past it
    let front = sk[1][7].unwrap();
    for j in b.joints.iter_mut().filter(|j| (j.a == front || j.b == front) && j.pos.y < 0.8) {
        j.pos.x -= 0.42;
        for o in &mut j.on { let p = &b.parts[o.0]; o.1 = p.rot.inv(j.pos - p.pos); }
    }
    b.parts[hatch].param[3] = 1.0; // opens inwards: air holds it shut
    b.parts[floor].rooms = [cabin, NOROOM];
    b.parts[roof].rooms = [cabin, NOROOM];
    let low = |i: usize| sk[0][i].unwrap();

    // ---- backbone: post, spine, drive ----
    let post = b.bx("Stern post", Style::Beam, Bay::Press, Mat::Paint, line, v(0.0, -0.73, 1.89), v(0.7, 0.68, 0.13));
    b.join(post, floor, v(0.45, -1.1, 1.3));
    b.join(post, floor, v(-0.45, -1.1, 1.3));
    b.join(post, sill, v(0.4, -0.35, 1.2));
    b.join(post, sill, v(-0.4, -0.35, 1.2));
    b.parts[post].rooms = [cabin, NOROOM];
    let spine = b.bx("Spine beam", Style::Beam, Bay::Press, Mat::Paint, line, v(0.0, -0.18, 4.42), v(0.15, 0.12, 2.38));
    b.parts[spine].anchor = true;
    b.join(spine, post, v(0.7, -0.18, 2.4));
    b.join(spine, post, v(-0.7, -0.18, 2.4));

    // ---- lead slabs on the front: they stop short of the slew ring ----
    for (i, f) in [6usize, 7, 0].iter().enumerate() {
        let k = low(*f);
        let (n, x) = { let q = b.parts[k].rot; (q.rot(Y), q.rot(X)) };
        let c0 = v(n.x * 1.985, -0.375, n.z * 1.985);
        let s = b.part("Lead slab", Style::Lead, Bay::Press, Mat::Dark, lead, vec![Prim::new(Form::Box, v(0.8, 0.08, 0.475))], c0, Q::axes(x, n, x.cross(n)));
        heavy(&mut b, s);
        b.parts[s].value *= 6.0; // clean lead, worth taking and worth waiting for
        b.label(s, ["1 OF 3", "2 OF 3", "3 OF 3"][i]);
        for e in [-0.5f32, 0.5] { b.join_as(s, k, c0 + x * e + n * 0.3 - Y * 0.7, Kind::Bracket, Line::None); }
    }

    // ---- slew ring: two halves on four bearers. They turn with the boom, so they are built with it ----
    let mut bear = vec![];
    for f in [0usize, 2, 4, 6] {
        let k = low(f);
        let (n, x) = { let q = b.parts[k].rot; (q.rot(Y), q.rot(X)) };
        let i = b.part("Ring bearer", Style::Pump, Bay::Workshop, Mat::Steel, steel, vec![Prim::new(Form::Box, v(0.3, 0.09, 0.16))], v(n.x * 1.99, -1.2, n.z * 1.99), Q::axes(x, n, x.cross(n)));
        b.join(i, k, v(n.x * 2.3, -1.75, n.z * 2.3) + x * 0.1);
        bear.push(i);
    }
    let from = (b.parts.len(), b.joints.len());
    let mut slew = vec![];
    for h in 0..2 {
        let m = v([1.6f32, -1.6][h], -1.2, 0.0);
        let prims = (0..8).map(|i| {
            let a = (i as f32 + 0.5 + 8.0 * h as f32) / 16.0 * std::f32::consts::TAU;
            let n = v(a.sin(), 0.0, a.cos());
            let x = Y.cross(n);
            Prim::new(Form::Box, v(0.455, 0.2, 0.125)).at(n * 2.225 + v(0.0, -1.2, 0.0) - m, Q::axes(x, Y, n))
        }).collect();
        slew.push(b.part("Slew ring", Style::Frame, Bay::Workshop, Mat::Steel, steel, prims, m, QI));
        b.label(slew[h], "SLEW");
    }
    for z in [2.225f32, -2.225] { b.join_as(slew[0], slew[1], v(0.0, -1.9, z * 1.1), Kind::Bracket, Line::None); }

    // ---- boom: two straight trusses, four arms, spars across them ----
    let truss = |b: &mut Builder, name, p: V3, q: V3| b.beam(name, Style::Truss, Bay::Press, Mat::Paint, bone, p, q, 0.16, 0.25);
    let mut span = vec![];
    let mut arms = vec![]; // right front, right back, left front, left back
    for z in [-2.75f32, 2.75] { span.push(truss(&mut b, "Boom truss", v(-1.93, -1.2, z), v(1.93, -1.2, z))); }
    for s in [1.0f32, -1.0] { for (k, z) in [(0usize, -2.75f32), (1, 2.75)] {
        let a = truss(&mut b, "Arm truss", arm(s, 0.045, 0.0, z), arm(s, 0.97, 0.0, z));
        // knee plates close the bend top and bottom
        b.join_as(a, span[k], v(s * 2.0, -2.0, z), Kind::Weld, Line::None);
        b.join_as(a, span[k], v(s * 2.1, -0.4, z), Kind::Weld, Line::None);
        arms.push(a);
    } }
    for (k, z) in [(0usize, -1.0f32), (1, 1.0)] {
        let m = v(0.0, -1.2, z * 2.45);
        let f = b.part("Boom foot", Style::Pylon, Bay::Press, Mat::Steel, slate, boxes(&[(v(0.85, -1.2, z * 2.405), v(0.17, 0.16, 0.2)), (v(-0.85, -1.2, z * 2.405), v(0.17, 0.16, 0.2)), (v(0.0, -1.2, z * 2.53), v(0.7, 0.1, 0.07))], m), m, QI);
        for x in [0.85f32, -0.85] {
            b.join(f, slew[if x > 0.0 { 0 } else { 1 }], v(x * 1.2, -0.75, z * 2.3));
            b.join(f, span[k], v(x, -0.75, z * 2.55));
        }
    }
    let mut ends = vec![];
    for (s, r) in [(1.0f32, 0usize), (-1.0, 2)] {
        let mut hold = vec![];
        for (t, name) in [(0.3f32, "Arm spar"), (0.93, "End spar")] {
            let i = b.part(name, Style::Beam, Bay::Press, Mat::Paint, ox, vec![Prim::new(Form::Box, v(0.09, 0.1, 2.57))], arm(s, t, 0.0, 0.0), lean(s));
            for (k, z) in [(0usize, -2.6f32), (1, 2.6)] { b.join(i, arms[r + k], arm(s, t, 0.5, z * 0.96)); }
            hold.push(i);
        }
        ends.push(hold[1]);
        for z in [-1.32f32, 1.32] {
            let i = b.part("Scatter tray", Style::Tray, Bay::Workshop, Mat::Paint, chalk, vec![Prim::new(Form::Box, v(1.55, 0.07, 1.2))], arm(s, 0.615, -0.185, z), lean(s));
            b.label(i, if s * z > 0.0 { "TRAY A" } else { "TRAY B" });
            for (h, t) in [(hold[0], 0.3f32), (hold[1], 0.93)] { for e in [-0.7f32, 0.7] { b.join_as(i, h, arm(s, t - 0.03 * (t - 0.5).signum(), 0.3, z + e) , Kind::Latch, Line::None); } }
            // each tray is steadied by a stay from a post on the boom; the one on the front right has come off
            let k = if z < 0.0 { 0 } else { 1 };
            let zp = z.signum() * 3.0;
            let foot = v(s * 1.8, -0.68, zp);
            let lug = arm(s, 0.42, -0.02, z.signum() * 2.2);
            if s > 0.0 && z < 0.0 {
                // it broke off its post, flew in at the open end of the guard, and its spring fork clipped over the horns of the gate
                let m = v(0.8, -0.35, -3.1);
                let stay = b.part("Fallen stay", Style::Beam, Bay::Press, Mat::Steel, brass, boxes(&[
                    (m, v(0.24, 0.05, 0.06)), (v(0.8, -0.3, -3.1), v(0.22, 0.05, 0.12)), (v(0.62, -0.24, -3.1), v(0.04, 0.09, 0.05)), (v(0.98, -0.24, -3.1), v(0.04, 0.09, 0.05)), (v(0.95, -0.28, -2.86), v(0.045, 0.045, 0.13))], m), m, QI);
                b.role(stay, Role::Jam);
                b.parts[stay].param[0] = 0.3;
                fallen(&mut b, stay, span[0]);
            } else {
                let a = v(s * 1.8, -0.5, z.signum() * 3.0);
                let d = (lug - a).norm();
                let (p0, p1) = (a + d * 0.1, lug - d * 0.02);
                let (m, q) = ((p0 + p1) * 0.5, Q::frame(d, Y));
                let i = b.part("Tray stay", Style::Mast, Bay::Workshop, Mat::Steel, brass, vec![Prim::new(Form::Cone(0.05, 0.05), v(0.05, 0.05, (p1 - p0).len() * 0.5)), Prim::new(Form::Box, v(0.07, 0.26, 0.07)).at(q.inv(foot - m), q.conj())], m, q);
                b.join(i, span[k], v(s * 1.8, -0.8, z.signum() * 2.4));
                let tray = b.parts.iter().rposition(|p| p.name == "Scatter tray").unwrap();
                b.join(i, tray, lug + v(s * 0.1, 0.5, 0.0));
            }
        }
    }

    // ---- what carries the source: shoe, tube, pot, and a weight to balance them ----
    let m = v(-0.6, -0.72, -3.23);
    let shoe = b.part("Source shoe", Style::Crate, Bay::Press, Mat::Dark, lead, boxes(&[
        (v(-0.6, -0.5, -3.23), v(0.32, 0.06, 0.32)), (v(-0.6, -0.77, -3.5), v(0.32, 0.21, 0.05)), (v(-0.6, -0.77, -2.96), v(0.32, 0.21, 0.05)), (v(-0.87, -0.77, -3.23), v(0.05, 0.21, 0.22))], m), m, QI);
    heavy(&mut b, shoe);
    b.label(shoe, "SHOE");
    b.join(shoe, span[0], v(-0.9, -0.5, -2.6));
    b.join(shoe, span[0], v(-0.35, -0.5, -2.6));
    let t1 = b.run("Source tube", Role::Plain, &[v(-0.45, -0.7, -3.2), v(2.06, -0.7, -3.2)], 0.06, brass);
    let t2 = b.run("Source tube", Role::Plain, &[v(2.13, -0.715, -3.2), v(5.36, -2.372, -3.2)], 0.06, brass);
    for t in [t1, t2] { b.role(t, Role::GuideTube); }
    b.join_as(t1, shoe, v(-0.3, -0.2, -3.3), Kind::Collar, Line::None);
    b.join_as(t2, t1, v(2.1, -0.3, -3.4), Kind::Collar, Line::None);
    let gate = b.parts.iter().position(|p| p.name == "Tube gate").unwrap();
    b.join_as(t1, gate, v(1.2, -0.75, -3.6), Kind::Bracket, Line::None);
    for (t, p) in [(t1, v(1.62, -0.7, -3.2)), (t2, arm(1.0, 0.68, 0.5, -3.2))] {
        let (k, q) = if t == t1 { (span[0], QI) } else { (arms[0], lean(1.0)) };
        let n = q.rot(Y);
        let c0 = p - n * 0.15;
        let i = b.part("Tube bracket", Style::Beam, Bay::Workshop, Mat::Steel, slate, vec![Prim::new(Form::Box, v(0.05, 0.075, 0.05)).at(v(0.0, 0.015, 0.0), QI), Prim::new(Form::Box, v(0.05, 0.04, 0.29)).at(v(0.0, -0.05, 0.22), QI)], c0, q);
        if p.x > 4.0 {
            // the loose tray struck this one: its foot broke off the arm and it pinches the tube
            b.parts[i].name = "Bent bracket";
            b.parts[i].prims = vec![Prim::new(Form::Box, v(0.13, 0.12, 0.13)).at(v(0.0, 0.03, 0.0), QI), Prim::new(Form::Box, v(0.13, 0.05, 0.16)).at(v(0.0, -0.06, 0.26), QI)];
            b.parts[i].rot = q.mul(Q::axis(Y, 0.35));
            b.role(i, Role::Jam);
            b.parts[i].param[0] = 4.7; // how far along the tube it lies; `both_jams_have_to_go` holds it to that
        } else { b.join(i, k, c0 + n * 0.5 + Z * 0.45); }
        b.join(i, t, c0 + n * 0.1 - Z * 0.5 + q.rot(X) * 0.2);
    }
    // small clamps, clear of the line from the window to the gate
    for j in b.joints.iter_mut().filter(|j| [j.a, j.b].contains(&t1)) { j.half = v(j.half.x.min(0.16), j.half.y.min(0.1), j.half.z.min(0.1)); }
    // the flask is a shell: eight staves and one end, with the source at rest in the middle. The other end is the hole the plug covers
    let along = (PORT[1] - PORT[0]).norm();
    let (a, e) = (PORT[0] - along * 0.05, PORT[1] + along * 0.42);
    let (r, l) = (0.36f32, (e - a).len() * 0.5);
    let mut shell = vec![];
    shell.push(Prim::new(Form::Cone(r, r), v(r, r, 0.1)).at(-Z * (l - 0.1), QI));
    for i in 0..8 { let q = Q::axis(Z, i as f32 * FRAC_PI_2 * 0.5); shell.push(Prim::new(Form::Box, v(0.1, 0.14, l - 0.1)).at(q.rot(X * (r - 0.1)) + Z * 0.1, q)); }
    let pot = b.part("Source flask", Style::Flask, Bay::Vault, Mat::Paint, ox, shell, (a + e) * 0.5, Q::frame(along, Y));
    b.parts[pot].param = [r, l, 0.0, 0.0];
    b.parts[pot].mass *= 3.0;
    b.parts[pot].value *= 3.0;
    b.role(pot, Role::Flask);
    b.label(pot, "ATTESBY");
    let plug = b.rod("Flask plug", Style::Lead, Bay::Vault, Mat::Paint, c(0xa8321f), e + along * 0.01, e + along * 0.13, 0.22, 0.22);
    b.role(plug, Role::Plug);
    b.join(plug, pot, e + v(0.1, -0.2, -0.7));
    b.join_as(pot, t2, PORT[0] + v(0.2, 0.6, -0.3), Kind::Collar, Line::None);
    b.join(pot, arms[0], v(5.6, -1.9, -2.6));
    b.join(pot, arms[0], v(5.5, -3.4, -2.8));
    let ballast = b.part("Boom weight", Style::Crate, Bay::Press, Mat::Dark, lead, vec![Prim::new(Form::Box, v(0.42, 0.34, 0.3))], arm(-1.0, 0.82, 0.0, -3.22), lean(-1.0));
    heavy(&mut b, ballast);
    b.label(ballast, "BALANCE");
    b.join(ballast, arms[2], arm(-1.0, 0.75, 0.6, -2.9));
    b.join(ballast, arms[2], arm(-1.0, 0.9, -0.6, -2.9));
    turn(&mut b, from, Q::axis(Y, YAW));
    // the ring rides on the bearers
    for (i, k) in bear.iter().enumerate() {
        let p = b.parts[*k].pos;
        let near = if b.parts[slew[0]].sdf(p).0 < b.parts[slew[1]].sdf(p).0 { 0 } else { 1 };
        let n = v(p.x, 0.0, p.z).norm();
        b.join_as(*k, slew[near], p + n * 0.1 - Y * 0.6 + Y.cross(n) * [0.15, -0.15, 0.15, -0.15][i], Kind::Bracket, Line::None);
    }

    // ---- plate store ----
    let box8 = chamfered(0.86, 0.78);
    let sx = [Station(2.24, 1.6, 1.0, 0.95), Station(4.82, 1.6, 1.0, 0.95)];
    let way = (-0.2f32, 0.48f32, 0.24f32, 1.36f32);
    let front = b.bulkhead("Store wall", sx[0], &box8, 0.0, 0.16, chalk, Some(way));
    // a steel sheet on the corner that faces the flask, so a source on its way home does not spoil the front rack
    let screen = b.bx("Film screen", Style::Holder, Bay::Press, Mat::Paint, ox, v(1.5, 0.36, 2.09), v(0.36, 0.54, 0.02));
    b.join(screen, front, v(1.35, 0.7, 2.12));
    b.join(screen, front, v(1.35, 0.1, 2.12));
    let back = b.bulkhead("Store end", sx[1], &box8, 0.0, 0.16, chalk, None);
    b.parts[front].rooms = [cabin, store];
    let ss = b.loft(&sx, &box8, &[front, back], &[], |_, i| match i {
        1 => named("NO LIGHT", "Store side", chalk),
        5 => named("FILM", "Store side", chalk),
        7 => named("ATTESBY SURETY", "Store roof", chalk),
        3 => skin("Store floor", line),
        _ => skin("Store edge", ox),
    });
    b.join(front, spine, v(0.6, -0.3, 2.1));
    b.join(front, spine, v(-0.6, -0.3, 2.1));
    b.join(back, spine, v(0.6, -0.2, 5.1));
    b.join(back, spine, v(-0.6, -0.2, 5.1));
    b.door("Store door", front, way, 1.0, 1.0, [cabin, store], ox);
    // a short lined tunnel closes the gap between the drum and the store
    let (x0, x1, y0, y1) = (way.0 - way.1, way.0 + way.1, way.2, way.3);
    let m = v(-0.2, 0.8, 1.95);
    let coll = b.part("Door collar", Style::Frame, Bay::Press, Mat::Steel, steel, boxes(&[
        (v(x0 - 0.03, 0.8, 1.98), v(0.03, 0.58, 0.18)), (v(x1 + 0.03, 0.8, 1.98), v(0.03, 0.58, 0.18)),
        (v(-0.2, y0 - 0.02, 2.0), v(0.48, 0.03, 0.15)), (v(-0.2, y1 + 0.03, 1.98), v(0.48, 0.03, 0.18)),
        (v((x1 + 0.74) * 0.5, 0.87, 1.83), v((0.74 - x1) * 0.5, 0.63, 0.05)), (v(-0.2, 1.45, 1.83), v(0.5, 0.05, 0.05))], m), m, QI);
    b.parts[coll].rooms = [cabin, NOROOM];
    b.join(coll, sill, v(0.5, 0.6, 1.4));
    b.join(coll, roof, v(0.5, 1.2, 1.4));
    b.join(coll, front, v(0.9, 0.8, 2.0));
    b.join(coll, front, v(-1.3, 0.8, 2.0));
    let (flr, side) = (ss[0][3].unwrap(), [ss[0][1].unwrap(), ss[0][5].unwrap()]);
    for (k, x) in [(0usize, 1.0f32), (1, -1.0)] {
        // racks down both walls, two boxes in each
        let z = [3.35f32, 3.85][k];
        let m = v(x * 1.12, 0.8, z);
        let mut l = vec![];
        for y in [0.2f32, 0.98] { l.push((v(m.x, y, z), v(0.3, 0.03, 0.82))); }
        for e in [-0.8f32, 0.8] { l.push((v(x * 0.84, 0.9, z + e), v(0.03, 0.72, 0.03))); }
        l.push((v(x * 0.84, 1.6, z), v(0.03, 0.03, 0.8)));
        let r = b.part("Plate rack", Style::Frame, Bay::Press, Mat::Steel, slate, boxes(&l, m), m, QI);
        b.join(r, flr, v(x * 0.6, 0.35, z));
        b.join(r, side[k], v(x * 1.3, 1.35, z));
        for (y, zz) in [(0.54f32, z - 0.38), (1.3, z + 0.35)] {
            let i = b.crate_("Film box", ox, v(x * 1.14, y, zz), v(0.25, 0.29, 0.38));
            b.label(i, "FILM");
            b.role(i, Role::Film);
            let j = b.join_as(i, r, v(x * 0.5, y - 0.2, zz), Kind::Latch, Line::None);
            b.joints[j].half = v(0.18, 0.11, 0.13);
        }
    }
    let dry = b.bx("Date press", Style::Locker, Bay::Workshop, Mat::Paint, chalk, v(1.12, 0.72, 4.47), v(0.3, 0.6, 0.24));
    b.join(dry, back, v(0.6, 0.5, 4.4));
    let dose = b.bx("Dose locker", Style::Locker, Bay::Vault, Mat::Paint, green, v(-1.2, 0.5, 2.62), v(0.22, 0.38, 0.26));
    b.label(dose, "SEALED");
    b.join(dose, front, v(-0.8, 0.6, 2.9));
    let cell = b.bx("Power cell", Style::Battery, Bay::Workshop, Mat::Paint, slate, v(-0.1, 0.27, 4.45), v(0.3, 0.16, 0.24));
    b.label(cell, "FLAT");
    b.join(cell, flr, v(-0.6, 0.4, 4.3));

    // ---- drive: two bottles, a valve block and one nozzle, all on cold nitrogen, all empty ----
    let m = v(0.0, 0.03, 5.925);
    let hold = b.part("Bottle cradle", Style::Cradle, Bay::Press, Mat::Steel, slate, boxes(&[(v(0.0, 0.03, 5.35), v(1.0, 0.09, 0.09)), (v(0.0, 0.03, 6.5), v(1.0, 0.09, 0.09)), (v(0.9, 0.0, 5.925), v(0.06, 0.06, 0.485)), (v(-0.9, 0.0, 5.925), v(0.06, 0.06, 0.485))], m), m, QI);
    for z in [5.35f32, 6.5] { b.join(hold, spine, v(0.5, -0.25, z + 0.1)); }
    let mut bot = vec![];
    for x in [0.62f32, -0.62] {
        let i = b.rod("Gas bottle", Style::Tank, Bay::Workshop, Mat::Paint, gas, v(x, 0.63, 5.0), v(x, 0.63, 6.95), 0.5, 0.5);
        b.label(i, "DRAINED");
        b.join(i, hold, v(x * 1.6, 0.0, 5.0));
        b.join(i, hold, v(x * 1.6, 0.0, 6.9));
        bot.push(i);
    }
    let block = b.bx("Valve block", Style::Pump, Bay::Workshop, Mat::Steel, steel, v(0.0, -0.24, 7.0), v(0.26, 0.24, 0.2));
    b.join(block, spine, v(0.5, 0.1, 6.8));
    b.join(block, spine, v(-0.5, -0.3, 6.7));
    let n = b.bell("Drive nozzle", v(0.0, -0.25, 7.2), v(0.0, -0.244, 8.05), 0.17, 0.4);
    b.join_as(n, block, v(0.4, 0.2, 7.3), Kind::Collar, Line::None);
    let i = b.run("Gas line", Role::Plain, &[v(-0.62, 0.63, 7.0), v(-0.62, 0.63, 7.2), v(-0.62, 0.06, 7.1), v(0.62, 0.06, 7.1), v(0.62, 0.63, 7.2), v(0.62, 0.63, 7.0)], 0.05, brass);
    for (x, k) in [(1.0f32, 0usize), (-1.0, 1)] { b.join_as(i, bot[k], v(x * 0.9, 0.9, 7.2), Kind::Collar, Line::None); }
    b.join_as(i, block, v(0.1, 0.4, 7.1), Kind::Collar, Line::None);
    // four small jets: two on the cabin, two on the store
    for x in [1.0f32, -1.0] {
        // the cabin pair sit on the red panels behind the name, square to them
        let n = v(x * FRAC_1_SQRT_2, 0.0, FRAC_1_SQRT_2);
        for (p, k, out, t) in [(n * 2.03 + Y * 1.05, sk[1][if x > 0.0 { 2 } else { 4 }].unwrap(), n, v(-n.z * x, 0.0, n.x * x) * -0.45), (v(x * 1.73, 1.45, 4.35), side[if x > 0.0 { 0 } else { 1 }], X * x, Z * 0.6)] {
            let l = vec![Prim::new(Form::Box, v(0.17, 0.13, 0.12)), Prim::new(Form::Cone(0.05, 0.1), v(0.1, 0.1, 0.09)).at(v(0.0, 0.2, 0.0), Q::frame(Y, X)), Prim::new(Form::Cone(0.05, 0.1), v(0.1, 0.1, 0.09)).at(v(0.0, -0.2, 0.0), Q::frame(-Y, X)), Prim::new(Form::Cone(0.05, 0.1), v(0.1, 0.1, 0.09)).at(v(0.0, 0.0, 0.2), QI)];
            let i = b.part("Cold jet", Style::Gauge, Bay::Workshop, Mat::Steel, steel, l, p, Q::frame(out, Y));
            b.join(i, k, p + out * 0.1 + Y * 0.1 + t);
        }
    }

    // ---- on the roof ----
    let wheel = b.rod("Counter wheel", Style::Winch, Bay::Workshop, Mat::Steel, steel, v(0.0, 1.72, -0.72), v(0.0, 1.98, -0.72), 0.74, 0.74);
    b.join(wheel, roof, v(0.9, 1.75, -0.9));
    b.join(wheel, roof, v(-0.9, 1.75, -0.9));
    let vent = b.bx("Air valve", Style::Valve, Bay::Workshop, Mat::Paint, c(0x3d7fb5), v(-1.22, 1.85, 0.95), v(0.2, 0.17, 0.2));
    b.role(vent, Role::AirValve);
    b.parts[vent].rooms = [cabin, NOROOM];
    b.join(vent, roof, v(-1.22, 1.9, 1.6));
    let mast = b.rod("Radio mast", Style::Mast, Bay::Workshop, Mat::Steel, steel, v(1.42, 1.69, -0.35), v(1.42, 3.0, -0.35), 0.05, 0.03);
    b.join(mast, roof, v(1.75, 1.9, -0.1));

    // ---- in the cabin ----
    let desk = b.bx("Crank desk", Style::Console, Bay::Workshop, Mat::Dark, green, v(0.0, -0.74, -1.24), v(0.62, 0.62, 0.26));
    b.join(desk, floor, v(-0.4, -1.2, -0.7));
    b.join(desk, low(7), v(0.75, -0.6, -1.4));
    b.role(desk, Role::Winder);
    let crank = b.rod("Source crank", Style::Valve, Bay::Workshop, Mat::Paint, brass, v(0.3, -0.48, -0.97), v(0.3, -0.48, -0.78), 0.24, 0.24);
    let j = b.join_as(crank, desk, v(0.3, -0.95, -0.85), Kind::Plug, Line::None);
    b.joints[j].half = v(0.1, 0.07, 0.08);
    b.role(crank, Role::WindIn);
    let seat = b.bx("Seat", Style::Seat, Bay::Workshop, Mat::Rubber, line, v(-0.2, -0.98, 0.0), v(0.3, 0.42, 0.3));
    b.join(seat, floor, v(0.3, -1.2, 0.1));
    let bunk = b.bx("Bunk", Style::Bunk, Bay::Workshop, Mat::Dark, green, v(-1.36, -0.95, 0.0), v(0.34, 0.3, 0.72));
    b.join(bunk, floor, v(-0.85, -1.2, 0.4));
    let read = b.bx("Picture reader", Style::Locker, Bay::Vault, Mat::Paint, green, v(1.42, -0.5, -0.25), v(0.27, 0.42, 0.34));
    b.label(read, "READER");
    b.join(read, low(1), v(1.4, 0.2, -0.2));
    let water = b.rod("Water drum", Style::Tank, Bay::Workshop, Mat::Paint, chalk, v(1.36, -1.38, 0.55), v(1.36, -0.55, 0.55), 0.26, 0.26);
    b.label(water, "WATER");
    b.join(water, floor, v(1.0, -1.2, 0.8));

    // lights: a clean one in the cabin, a red one in the store
    b.lamp(roof, v(0.7, 1.45, 0.0), v(-0.4, -1.0, -0.1), v(1.0, 0.86, 0.62) * 4.0, v(-1.8, -1.45, -1.85), v(1.8, 1.55, 1.85));
    b.lamp(back, v(0.0, 1.6, 4.7), v(0.0, -0.7, -0.6), v(1.0, 0.12, 0.05) * 3.5, v(-1.55, -0.02, 2.3), v(1.55, 1.92, 4.8));
    b.finish(WHICH, v(5.5, 2.2, 13.0))
}
/// Where this ship stands in the list.
pub const WHICH: usize = 6;

/// The gate on the tube, held shut by the fork that fell on it.
fn fallen(b: &mut Builder, stay: usize, truss: usize) {
    let m = v(0.8, -0.7, -3.2);
    let g = b.part("Tube gate", Style::Pump, Bay::Workshop, Mat::Steel, c(0x7b8288), boxes(&[
        (m, v(0.13, 0.14, 0.14)), (v(0.8, -0.48, -3.1), v(0.24, 0.05, 0.05)), (v(0.8, -0.9, -3.03), v(0.1, 0.05, 0.13))], m), m, QI);
    b.label(g, "GATE");
    b.join(g, truss, v(0.8, -0.55, -2.7));
    for x in [0.62f32, 0.98] { b.join(stay, g, v(x, 0.4, -3.1)); b.joints.last_mut().unwrap().half = v(0.2, 0.14, 0.16); }
    // a steel guard round the gate, open only towards the cabin so the crew can reach it from the window
    let m = v(0.8, -0.35, -3.3);
    let mut hood = boxes(&[
        (v(0.9, -0.62, -3.66), v(0.66, 0.3, 0.025)), (v(0.9, 0.045, -2.97), v(0.66, 0.02, 0.44)),
        (v(0.265, -0.305, -3.33), v(0.025, 0.335, 0.1)), (v(1.535, -0.3, -3.21), v(0.025, 0.33, 0.22)), (v(1.535, -0.33, -3.485), v(0.025, 0.31, 0.06)), (v(1.535, -0.41, -3.595), v(0.025, 0.23, 0.055)), (v(0.265, -0.33, -3.485), v(0.025, 0.31, 0.06)), (v(0.265, -0.41, -3.595), v(0.025, 0.23, 0.055)), (v(1.535, -0.79, -3.465), v(0.025, 0.16, 0.195)),
        (v(0.265, -0.8, -3.465), v(0.025, 0.16, 0.195)), (v(0.9, -0.93, -3.35), v(0.66, 0.02, 0.3))], m);
    hood.push(Prim::new(Form::Box, v(0.02, 0.09, 0.25)).at(v(1.53, -0.87, -3.02) - m, QI));
    // the front corner is cut off on the slope
    let (a, e) = (v(0.0, 0.05, -3.4), v(0.0, -0.33, -3.67));
    hood.push(Prim::new(Form::Box, v(0.66, 0.02, (a - e).len() * 0.5)).at(v(0.9, (a.y + e.y) * 0.5, (a.z + e.z) * 0.5) - m, Q::frame((a - e).norm(), v(0.0, 0.58, -0.82))));
    // the cabin end narrows to a slot facing the window
    let (a, e) = (v(1.535, -0.32, -2.99), v(1.1, -0.32, -2.13));
    hood.push(Prim::new(Form::Box, v(0.025, 0.57, (a - e).len() * 0.5)).at((a + e) * 0.5 - m, Q::frame((e - a).norm(), Y)));
    // the other wall flares out, so a pull towards the Press slides the stay into the open
    let (a, e) = (v(0.265, -0.305, -3.25), v(-0.17, -0.305, -2.3));
    hood.push(Prim::new(Form::Box, v(0.025, 0.335, (a - e).len() * 0.5)).at((a + e) * 0.5 - m, Q::frame((e - a).norm(), Y)));
    hood.push(Prim::new(Form::Box, v(0.02, 0.09, 0.07)).at(v(1.53, -0.7, -3.055) - m, QI));
    let k = b.part("Gate guard", Style::Holder, Bay::Press, Mat::Steel, c(0x5d656c), hood, m, QI);
    b.label(k, "KEEP CLEAR");
    // a lamp under the lid shines on the gate
    b.lamp(k, v(0.85, -0.02, -2.75), v(-0.1, -0.7, -0.7), v(1.0, 0.8, 0.5) * 3.0, v(0.1, -0.95, -3.7), v(1.55, 0.03, -2.2));
    b.join(k, truss, v(0.55, -0.9, -3.05));
    b.join(k, truss, v(1.05, -0.9, -3.05));
}
