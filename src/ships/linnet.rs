//! Quick Linnet, a racing skiff: a wedge cockpit, a bare ball of fuel on rails and an engine, slung inside a diamond of tight rods.
use super::*;

/// A point at an angle clockwise from the top, seen from behind.
fn at(deg: f32, r: f32, z: f32) -> V3 { let a = deg.to_radians(); v(a.sin() * r, a.cos() * r, z) }
/// Boxes around a middle point: centre and half size of each.
fn boxes(l: &[(V3, V3)], m: V3) -> Vec<Prim> { l.iter().map(|(p, h)| Prim::new(Form::Box, *h).at(*p - m, QI)).collect() }
fn bar(a: V3, b: V3, w: f32, h: f32, m: V3) -> Prim { Prim::new(Form::Box, v(w, h, (b - a).len() * 0.5)).at((a + b) * 0.5 - m, Q::frame(b - a, Y)) }

fn tube(a: V3, b: V3, r: f32, m: V3) -> Prim { let d = b - a; Prim::new(Form::Cone(r, r), v(r, r, d.len() * 0.5)).at((a + b) * 0.5 - m, Q::frame(d, Y)) }

pub fn build(mut b: Builder) -> Ship {
    let (violet, white, metal, dark, red, cloth, brass) = (c(0x5b3488), c(0xd9d9d4), c(0xb4b9bf), c(0x33363c), c(0xa52a1c), c(0x33548c), c(0xb08a45));

    // ---- backbone and rails: the push of the engine goes forward through these ----
    let m = v(0.0, -1.5, 0.55);
    let spine = b.part("Backbone", Style::Truss, Bay::Press, Mat::Steel, metal, boxes(&[
        (v(0.0, -1.5, 0.55), v(0.15, 0.13, 2.9)), (v(0.0, -1.1, -2.15), v(0.13, 0.28, 0.09)), (v(0.0, -1.2, 0.95), v(0.13, 0.19, 0.12)), (v(0.0, -1.2, 3.0), v(0.13, 0.19, 0.12))], m), m, QI);
    b.parts[spine].anchor = true;

    // ---- cockpit ----
    let square = vec![(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)];
    let (zn, zf, zb) = (-4.95, -4.35, -2.15);
    let st = [Station(zn, 0.32, 0.4, -0.1), Station(zf, 0.62, 0.8, 0.0), Station(zb, 1.0, 0.8, 0.0)];
    let nose = b.bulkhead("Nose plate", st[0], &square, 0.0, 0.14, violet, None);
    let front = b.ring(st[1], &square, 0.05, metal);
    b.parts[front].name = "Cockpit frame";
    let back = b.bulkhead("Cockpit wall", st[2], &square, 0.02, 0.14, metal, None);
    b.join(back, spine, v(0.7, -1.1, zb - 0.5));
    let fr = [nose, front, back];
    b.loft(&st, &square, &fr, &[], |s, i| match (s, i) {
        (0, _) => skin("Nose cowl", if i % 2 == 0 { violet } else { white }),
        (_, 1) => skin("Belly plate", violet),
        _ => None,
    });
    for x in [1.0f32, -1.0] {
        let p = |z: f32, w: f32, y: f32| v(x * (w + 0.07), y, z);
        let i = b.panel(skin("Side plate", white).unwrap(), [p(zf, 0.62, -0.8), p(zb, 1.0, -0.8), p(zb, 1.0, 0.8), p(zf, 0.62, 0.8)], X * x, 0.09, 0.005);
        for y in [-1.0f32, 1.0] {
            b.join(i, front, v(x * 1.3, y * 0.64, zf - 0.1));
            b.join(i, back, v(x * 1.7, y * 0.64, zb + 0.1));
        }
        b.label(i, "117");
    }
    let hoop = {
        let m = v(0.0, 1.2, -2.3);
        let (a, c0, d, e) = (v(-0.5, 0.45, -2.3), v(-0.36, 1.55, -2.3), v(0.36, 1.55, -2.3), v(0.5, 0.45, -2.3));
        b.part("Roll hoop", Style::Tube, Bay::Press, Mat::Steel, metal, vec![tube(a, c0, 0.06, m), tube(c0, d, 0.06, m), tube(e, d, 0.06, m)], m, QI)
    };
    b.join(hoop, back, v(-0.5, 0.9, -2.8));
    b.join(hoop, back, v(0.5, 0.9, -2.8));
    let screen = b.panel(glazed("Windscreen").unwrap(), [v(-0.6, 0.83, -4.25), v(0.6, 0.83, -4.25), v(0.52, 1.3, -3.72), v(-0.52, 1.3, -3.72)], v(0.0, 1.0, -1.0), 0.06, 0.0);
    b.join(screen, front, v(-0.35, 1.1, -4.7));
    b.join(screen, front, v(0.35, 1.1, -4.7));
    let seat = b.bx("Pilot seat", Style::Seat, Bay::Workshop, Mat::Dark, cloth, v(0.0, -0.2, -2.6), v(0.32, 0.46, 0.34));
    b.join(seat, back, v(0.7, -0.1, -2.4));
    let helm = b.bx("Control box", Style::Console, Bay::Workshop, Mat::Dark, dark, v(0.0, 0.42, -4.05), v(0.4, 0.2, 0.18));
    b.join(helm, front, v(0.0, 0.1, -3.9));
    let log = b.bx("Lap recorder", Style::Battery, Bay::Vault, Mat::Paint, brass, v(-0.62, -0.5, -2.36), v(0.24, 0.17, 0.15));
    b.join(log, back, v(-0.6, 0.1, -2.5));
    b.label(log, "LAPS");

    // ---- hub, mount and rails ----
    let ten: Outline = (0..10).map(|k| { let p = at(k as f32 * 36.0, 1.0, 0.0); (p.x, p.y) }).collect();
    let hub = b.bulkhead("Hub frame", Station(0.95, 1.05, 1.05, 0.0), &ten, 0.0, 0.3, metal, None);
    let mount = b.bulkhead("Engine mount", Station(3.0, 1.05, 1.05, 0.0), &ten, 0.0, 0.3, metal, None);
    b.join(hub, spine, v(0.6, -1.15, 0.6));
    b.join(mount, spine, v(0.6, -1.15, 3.4));
    let mut rails = vec![];
    for (x, d) in [(1.0f32, 125.0f32), (-1.0, 235.0)] {
        let m = at(d, 1.5, 0.45);
        let i = b.part("Side rail", Style::Tube, Bay::Press, Mat::Steel, metal, vec![
            tube(at(d, 1.5, -2.25), at(d, 1.5, 3.15), 0.085, m),
            tube(v(x * 0.98, -0.72, -2.15), at(d, 1.44, -2.15), 0.055, m), tube(at(d, 0.98, 0.93), at(d, 1.44, 0.93), 0.065, m), tube(at(d, 0.98, 3.05), at(d, 1.44, 3.05), 0.065, m)], m, QI);
        b.join(i, back, v(x * 1.3, -0.4, -2.3));
        b.join(i, hub, at(d + x * -14.0, 1.4, 0.7));
        b.join(i, mount, at(d + x * -14.0, 1.4, 3.35));
        rails.push(i);
    }

    // ---- ball tank ----
    let tc = v(0.0, 0.1, -0.6);
    let m = v(0.0, -1.29, -0.6);
    let saddle = b.part("Tank saddle", Style::Cradle, Bay::Press, Mat::Steel, violet, boxes(&[(v(0.0, -1.29, -0.6), v(0.34, 0.08, 0.4))], m), m, QI);
    b.join(saddle, spine, v(0.8, -1.4, -0.9));
    let tank = b.ball("Ball tank", Style::Tank, Bay::Workshop, Mat::Steel, white, tc, v(1.3, 1.3, 1.3));
    b.role(tank, Role::Tank);
    b.label(tank, "FUEL");
    b.join(tank, saddle, v(-0.9, -1.2, -0.6));
    for (k, (x, d)) in [(1.0f32, 125.0f32), (-1.0, 235.0)].into_iter().enumerate() {
        let p = at(d, 1.36, -0.75);
        let i = b.part("Tank clip", Style::Beam, Bay::Press, Mat::Steel, metal, vec![Prim::new(Form::Box, v(0.16, 0.09, 0.16))], p, Q::axes(v(-p.y, p.x, 0.0).norm(), v(p.x, p.y, 0.0).norm(), Z));
        b.join(i, rails[k], v(x * 1.9, -0.5, -0.75));
        b.join(i, tank, v(x * 1.3, -0.3, -1.3));
    }

    // ---- pump bay ----
    let m = v(0.0, -0.9, 1.98);
    let facet = |d: f32, r: f32, z0: f32, z1: f32, th: f32, over: f32, m: V3| {
        // one flat side of the ten-sided bay, its outer face touching radius r at the corners
        let (p, q) = (at(d - 18.0, r, 0.0), at(d + 18.0, r, 0.0));
        let (x, y) = ((q - p).norm(), at(d, 1.0, 0.0));
        let c0 = (p + q) * 0.5 - y * (th * 0.5) + Z * ((z0 + z1) * 0.5);
        Prim::new(Form::Box, v((q - p).len() * 0.5 + over, th * 0.5, (z1 - z0) * 0.5)).at(c0 - m, Q::axes(x, y, x.cross(y)))
    };
    let mut p = [126.0, 162.0, 198.0, 234.0].map(|d| facet(d, 1.05, 1.11, 2.84, 0.06, 0.02, m)).to_vec();
    // stands for the pump and the start bottle
    p.extend(boxes(&[(v(0.32, -0.78, 1.5), v(0.14, 0.09, 0.3)), (v(-0.34, -0.8, 1.9), v(0.12, 0.08, 0.45))], m));
    let floor = b.part("Bay floor", Style::Liner, Bay::Press, Mat::Steel, white, p, m, QI);
    b.join(floor, hub, v(0.35, -0.3, 1.6));
    b.join(floor, hub, v(-0.35, -0.3, 1.6));
    b.join(floor, mount, v(0.35, -0.3, 2.4));
    b.join(floor, mount, v(-0.35, -0.3, 2.4));
    let mut covers = vec![];
    for (x, ds, rail) in [(1.0f32, [18.0f32, 54.0, 90.0], 125.0f32), (-1.0, [342.0, 306.0, 270.0], 235.0)] {
        let m = v(x * 0.75, 0.5, 1.98);
        let mut p: Vec<Prim> = ds.iter().map(|d| facet(*d, 1.17, 1.0, 2.96, 0.08, 0.014, m)).collect();
        // the tab that latches to the rail
        let (t0, t1) = (v(x * 1.13, -0.3, 2.35), at(rail, 1.44, 2.35) + v(x * -0.05, 0.05, 0.0));
        p.push(bar(t0, t1, 0.16, 0.05, m));
        let i = b.part("Pump cover", Style::Cover, Bay::Press, Mat::Steel, violet, p, m, QI);
        b.label(i, "FUEL VALVE INSIDE");
        b.join_as(i, rails[if x > 0.0 { 0 } else { 1 }], v(x * 1.75, -0.68, 2.35), Kind::Latch, Line::None);
        covers.push(i);
    }
    b.join_as(covers[0], covers[1], v(0.0, 1.8, 1.4), Kind::Latch, Line::None);
    let bottle = b.rod("Start bottle", Style::Tank, Bay::Workshop, Mat::Steel, red, v(-0.42, -0.5, 1.35), v(-0.42, -0.5, 2.45), 0.26, 0.26);
    b.role(bottle, Role::Tank);
    b.seam(bottle, floor, v(-0.16, -0.62, 1.95), Z, X, Y, v(0.2, 0.12, 0.09), Kind::Bracket, Line::None, false);
    let p = v(-0.1, 0.2, 1.62);
    let bv = b.part("Bottle valve", Style::Valve, Bay::Workshop, Mat::Paint, red, vec![Prim::new(Form::Box, v(0.2, 0.19, 0.2)), bar(v(-0.06, -0.12, 0.0), v(-0.24, -0.45, 0.0), 0.06, 0.06, ZERO)], p, QI);
    b.role(bv, Role::FuelValve);
    b.join_as(bv, bottle, v(-0.75, 0.0, 1.62), Kind::Collar, Line::Fuel);
    let start = b.run("Start line", Role::FuelLine, &[v(-0.1, 0.02, 1.86), v(-0.1, 0.02, 2.2), v(-0.05, 0.3, 2.45), v(-0.05, 0.3, 2.81)], 0.05, brass);
    b.seam(start, bv, v(-0.1, 0.02, 1.83), X, Y, Z, v(0.2, 0.13, 0.12), Kind::Collar, Line::Fuel, false);
    b.join_as(start, mount, v(-0.05, 0.9, 2.7), Kind::Collar, Line::Fuel);
    let pump = b.bx("Fuel pump", Style::Pump, Bay::Workshop, Mat::Paint, metal, v(0.45, -0.42, 1.5), v(0.25, 0.27, 0.35));
    b.seam(pump, floor, v(0.16, -0.62, 1.5), Z, -X, Y, v(0.2, 0.12, 0.09), Kind::Bracket, Line::None, false);

    // ---- fuel lines outside ----
    let p = v(1.62, -0.12, -0.3);
    let tv = b.part("Tank valve", Style::Valve, Bay::Workshop, Mat::Paint, red, vec![Prim::new(Form::Box, v(0.15, 0.15, 0.15)), bar(ZERO, v(-0.38, 0.02, -0.02), 0.06, 0.06, ZERO)], p, QI);
    b.role(tv, Role::FuelValve);
    b.join_as(tv, tank, v(1.38, 0.4, -0.32), Kind::Collar, Line::Fuel);
    let feed = b.run("Feed line", Role::FuelLine, &[p + v(-0.02, 0.0, 0.16), v(1.5, -0.2, 0.25), v(1.2, -0.52, 0.7), v(1.14, -0.6, 1.2), v(1.13, -0.61, 1.76)], 0.06, metal);
    b.join_as(feed, tv, v(1.6, 0.5, -0.13), Kind::Collar, Line::Fuel);
    let tail = [v(1.13, -0.62, 1.88), v(0.98, -0.74, 2.12), v(0.94, -0.78, 2.6), v(0.72, -0.84, 2.82)];
    let feed2 = b.run("Feed line", Role::FuelLine, &tail, 0.06, metal);
    b.join_as(feed2, feed, v(1.8, -0.55, 1.82), Kind::Collar, Line::Fuel);
    b.join_as(feed2, mount, v(1.1, -1.2, 2.7), Kind::Collar, Line::Fuel);
    let mut back_way = tail.map(|q| v(-q.x, q.y, q.z)).to_vec();
    back_way[0] = v(-1.2, -0.56, 1.84);
    let drain = b.run("Drain line", Role::FuelLine, &back_way, 0.06, metal);
    b.join_as(drain, mount, v(-1.1, -1.2, 2.7), Kind::Collar, Line::Fuel);
    let p = v(-1.34, -0.52, 1.58);
    let port = b.part("Purge port", Style::Gauge, Bay::Workshop, Mat::Paint, c(0xc9a227), vec![Prim::new(Form::Box, v(0.17, 0.17, 0.2)), Prim::new(Form::Box, v(0.07, 0.1, 0.07)).at(v(0.1, -0.24, 0.02), QI)], p, QI);
    b.role(port, Role::Purge);
    b.label(port, "PURGE");
    b.join_as(drain, port, v(-1.6, -0.9, 1.8), Kind::Collar, Line::Fuel);
    b.join(port, rails[1], v(-0.8, -0.9, 1.4));

    // ---- engine ----
    let ez = 5.2;
    let mut p = vec![Prim::new(Form::Cone(0.9, 0.9), v(0.9, 0.9, 1.02)).at(ZERO, QI)];
    for d in [0.0, 125.0, 235.0] { let q = at(d, 0.95, 0.75); p.push(Prim::new(Form::Box, v(0.1, 0.14, 0.14)).at(q, Q::axes(v(q.y, -q.x, 0.0).norm(), v(q.x, q.y, 0.0).norm(), Z))); }
    let engine = b.part("Race engine", Style::Engine, Bay::Workshop, Mat::Steel, metal, p, v(0.0, 0.0, ez - 1.02), QI);
    b.label(engine, "HALVANE 9");
    for x in [-1.0f32, 1.0] { b.join(engine, mount, v(x * 1.4, 0.3, 3.2)); }
    let bell = b.bell("Engine bell", v(0.0, 0.0, ez), v(0.0, 0.0, ez + 1.0), 0.5, 0.88);
    b.join(bell, engine, v(0.9, 0.9, ez + 0.1));
    b.join(bell, engine, v(-0.9, -0.9, ez + 0.1));

    // ---- arms, turn jets and stays ----
    for (k, d) in [0.0f32, 125.0, 235.0].into_iter().enumerate() {
        let (z, root, tip) = (0.92, if k == 0 { 1.06 } else { 1.59 }, 3.1);
        let arm = b.beam("Jet arm", Style::Truss, Bay::Press, Mat::Paint, violet, at(d, root, z), at(d, tip, z), 0.11, 0.09);
        b.join(arm, if k == 0 { hub } else { rails[k - 1] }, at(d + 14.0, root + 0.1, z));
        let jet = {
            let m = at(d, 3.24, z);
            let nozzle = |s: f32| Prim::new(Form::Cone(if s > 0.0 { 0.06 } else { 0.13 }, if s > 0.0 { 0.13 } else { 0.06 }), v(0.13, 0.13, 0.13)).at(Z * (0.33 * s), QI);
            b.part("Turn jet", Style::Jet, Bay::Workshop, Mat::Paint, white, vec![Prim::new(Form::Box, v(0.14, 0.14, 0.2)), nozzle(-1.0), nozzle(1.0)], m, Q::axes(v(-m.y, m.x, 0.0).norm(), v(m.x, m.y, 0.0).norm(), Z))
        };
        b.label(jet, ["1", "2", "3"][k]);
        b.join(jet, arm, at(d + 7.0, 3.1, z));
        let (fore, fp) = if k == 0 { (hoop, v(0.0, 1.62, -2.24)) } else { (front, v([0.66, -0.66][k - 1], -0.8, zf + 0.1)) };
        for (end, who, z0, hint) in [(fp, fore, z - 0.13, -0.3f32), (at(d, 1.09, 4.93), engine, z + 0.13, 0.3)] {
            let tip = at(d, 2.8, z0);
            let s = b.rod("Stay", Style::Stay, Bay::Workshop, Mat::Steel, metal, tip, end, 0.05, 0.05);
            b.join(s, arm, at(d + 8.0, 2.95, z0 + hint));
            b.join(s, who, end + at(d + 60.0, 0.5, 0.0));
        }
    }

    // ---- lights ----
    b.lamp(back, v(0.0, 0.7, -2.3), v(0.0, -0.8, -0.6), v(0.8, 0.88, 1.0) * 3.0, v(-1.0, -0.8, zf), v(1.0, 0.8, zb));
    b.lamp(hub, v(0.0, 0.85, 1.25), v(0.0, -0.8, 0.6), v(1.0, 0.8, 0.55) * 3.0, v(-1.05, -1.05, 1.1), v(1.05, 1.05, 2.85));
    b.finish(5, v(5.2, 2.6, 11.0))
}
