//! Evening Ropewalk, a rope layer: two cages of bobbins turning opposite ways on one long bed, a small house at each end and a hoist over the lot.
use super::*;
use crate::spin::Rotor;
use std::f32::consts::PI;

/// Outward direction at an angle in degrees, clockwise from the top.
fn dir(deg: f32) -> V3 { let a = deg.to_radians(); v(a.sin(), a.cos(), 0.0) }
fn at(d: V3, r: f32, z: f32) -> V3 { v(d.x * r, d.y * r, z) }
/// Flat staves round the z axis, making a hollow tube or a disc with a hole in it.
fn tube(n: usize, r0: f32, r1: f32, hz: f32) -> Vec<Prim> {
    let k = (PI / n as f32).tan();
    (0..n).map(|i| {
        let d = dir((i as f32 + 0.5) / n as f32 * 360.0);
        let x = v(d.y, -d.x, 0.0);
        // the wide side of the plate faces along the tube when it is long, and along the axis when it is a disc
        if hz > r1 - r0 { Prim::new(Form::Box, v(r1 * k, (r1 - r0) * 0.5, hz)).at(d * ((r0 + r1) * 0.5), Q::axes(x, d, x.cross(d))) }
        else { Prim::new(Form::Plate([-r0 * k, r0 * k, -r1 * k, r1 * k]), v(r1 * k, hz, (r1 - r0) * 0.5)).at(d * ((r0 + r1) * 0.5), Q::axes(x, d.cross(x), d)) }
    }).collect()
}
/// Half of a ring.
fn split(p: Vec<Prim>, h: usize) -> Vec<Prim> { let n = p.len() / 2; p.into_iter().skip(h * n).take(n).collect() }
/// The same pieces about their own middle, and where that is.
fn middle(mut p: Vec<Prim>) -> (Vec<Prim>, V3) { let c = p.iter().fold(ZERO, |a, p| a + p.pos) * (1.0 / p.len() as f32); let c = v(c.x, c.y, 0.0); for q in &mut p { q.pos -= c; } (p, c) }
fn bar(pos: V3, half: V3) -> Prim { Prim::new(Form::Box, half).at(pos, QI) }
fn strut(a: V3, b: V3, w: f32, h: f32) -> Prim { Prim::new(Form::Box, v(w, h, (b - a).len() * 0.5)).at((a + b) * 0.5, Q::frame(b - a, Z)) }
fn round_bar(a: V3, b: V3, r: f32) -> Prim { Prim::new(Form::Cone(r, r), v(r, r, (b - a).len() * 0.5)).at((a + b) * 0.5, Q::frame(b - a, Y)) }

/// Height of the bed's top, and the middle of its beams.
const TOP: f32 = -4.1;
const BED: f32 = TOP - 0.235;

/// Tie bars: after which cross tie each is built, its side, and where it meets the rail and the keel.
const BARS: [(usize, f32, f32, f32); 6] = [(2, 1.0, -9.9, -6.0), (4, -1.0, -6.0, -9.9), (6, 1.0, -1.6, 1.8), (8, -1.0, 1.8, -1.6), (9, 1.0, 6.3, 3.5), (11, -1.0, 3.5, 6.3)];

pub fn build(mut b: Builder) -> Ship {
    let (green, cream, slate, ink, orange, steel, yellow, blue, wood, zinc) = (c(0x5d7f6c), c(0xc6bfa8), c(0x56606a), c(0x25282c), c(0xb4502a), c(0x8d949a), c(0xc4902a), c(0x35546b), c(0x7a5533), c(0xa9adb0));
    let o = round(8);
    let hull = |z: f32| Station(z, 2.4, 2.4, 0.0);

    // ---- the bed: a keel the yard can hold, two rails, ties underneath ----
    let long = |b: &mut Builder, name: &'static str, x: f32, z0: f32, z1: f32, w: f32| b.bx(name, Style::Beam, Bay::Press, Mat::Paint, if x == 0.0 { ink } else { green }, v(x, BED, (z0 + z1) * 0.5), v(w, 0.235, (z1 - z0) * 0.5));
    let mut keels = vec![];
    for (z0, z1) in [(-19.0f32, -11.25f32), (-11.15, -4.05), (-3.95, 9.45), (9.55, 15.4)] { keels.push((long(&mut b, "Bed keel", 0.0, z0, z1, 0.26), z0, z1)); }
    b.parts[keels[2].0].anchor = true;
    for i in 0..3 { let z = keels[i].2 + 0.05; b.join(keels[i].0, keels[i + 1].0, v(0.0, TOP + 0.6, z)); }
    let mut rails = vec![];
    for x in [-1.9f32, 1.9] { for (z0, z1) in [(-19.0f32, -11.25f32), (-11.15, -4.05), (-3.95, 2.9), (3.0, 9.45), (9.55, 15.4)] { rails.push((long(&mut b, "Bed rail", x, z0, z1, 0.17), x, z0, z1)); } }
    let portals = [-10.6f32, -2.45, 6.75];
    let mut ties = vec![];
    for z in [-17.6f32, -13.4, -10.6, -7.0, -4.5, -2.45, 1.0, 4.0, 6.75, 8.8, 10.9, 14.2] {
        let wide = portals.contains(&z);
        let t = b.bx("Cross tie", Style::Beam, Bay::Press, Mat::Steel, slate, v(0.0, TOP - 0.55, z), v(if wide { 4.4 } else { 2.15 }, 0.07, 0.16));
        for &(k, z0, z1) in &keels { if z > z0 && z < z1 { b.join(t, k, v(0.0, TOP - 1.2, z)); } }
        for &(r, x, z0, z1) in &rails { if z > z0 && z < z1 { b.join(t, r, v(x, TOP - 1.2, z)); } }
        ties.push((t, z));
        // tie bars fitted tight between rail and keel
        let Some(&(_, s, z0, z1)) = BARS.iter().find(|q| q.0 == ties.len()) else { continue };
        let (p, q) = (v(s * 1.66, BED, z0), v(s * 0.33, BED, z1));
        let t = b.beam("Bed tie", Style::Beam, Bay::Press, Mat::Steel, yellow, p, q, 0.07, 0.09);
        let rail = rails.iter().find(|r| r.1 * s > 0.0 && z0 > r.2 && z0 < r.3).unwrap().0;
        let keel = keels.iter().find(|k| z1 > k.1 && z1 < k.2).unwrap().0;
        b.join(t, rail, p + Y * 0.7);
        b.join(t, keel, q + Y * 0.7);
    }
    let rail_at = |rails: &Vec<(usize, f32, f32, f32)>, x: f32, z: f32| rails.iter().find(|r| r.1 * x > 0.0 && z > r.2 && z < r.3).unwrap().0;

    // ---- the two cages ----
    let mut cages = vec![];
    for (k, wheels, sign) in [(0usize, &[-7.0f32, -4.8][..], 1.0f32), (1, &[0.0, 2.2, 4.4][..], -1.0)] {
        let (zf, za) = (wheels[0], wheels[wheels.len() - 1]);
        let first = b.parts.len();
        let (s0, s1) = (zf - 1.6, za + 1.5);
        let shaft = b.part("Cage shaft", Style::Drum, Bay::Press, Mat::Steel, steel, tube(8, 0.36, 0.5, (s1 - s0) * 0.5), v(0.0, 0.0, (s0 + s1) * 0.5), QI);
        let mut spiders = vec![];
        for (j, &z) in wheels.iter().enumerate() {
            let mut p = tube(8, 0.52, 0.76, 0.2);
            for i in 0..6 { let d = dir(60.0 * i as f32); p.push(Prim::new(Form::Box, v(0.16, 1.2, 0.12)).at(d * 1.93, Q::axes(v(d.y, -d.x, 0.0), d, v(d.y, -d.x, 0.0).cross(d)))); }
            // guide pipes beside the arms: strand comes off the underside of each bobbin, through these and into the shaft
            if j > 0 {
                for i in 0..6 {
                    let a = 60.0 * i as f32;
                    p.push(round_bar(at(dir(a + 9.0), 1.6, -0.95), at(dir(a + 9.0), 1.3, 0.3), 0.055));
                    if j > 1 { p.push(round_bar(at(dir(a - 9.0), 1.32, -1.85), at(dir(a - 9.0), 1.32, 0.3), 0.055)); }
                }
            }
            let w = b.part("Wheel spider", Style::Drum, Bay::Press, Mat::Paint, orange, p, v(0.0, 0.0, z), QI);
            for a in [30.0f32, 210.0] { b.join_as(w, shaft, at(dir(a), 0.9, z - 0.5), Kind::Collar, Line::None); }
            for a in [0.0f32, 180.0] {
                let mid = dir(a + 90.0) * 2.1;
                let p = [10.0f32, 30.0, 50.0, 70.0, 90.0, 110.0, 130.0, 150.0, 170.0].map(|g| { let d = dir(a + g); let x = v(d.y, -d.x, 0.0); Prim::new(Form::Box, v(3.49 * (PI / 18.0).tan() - 0.012, 0.17, 0.14)).at(d * 3.32 - mid, Q::axes(x, d, x.cross(d))) }).to_vec();
                let r = b.part("Wheel rim", Style::Frame, Bay::Press, Mat::Paint, orange, p, mid + Z * z, QI);
                for g in [5.0f32, 175.0] { b.join(r, w, at(dir(a + g), 2.9, z - 0.5)); }
            }
            spiders.push(w);
        }
        for q in 0..wheels.len() - 1 {
            let z = (wheels[q] + wheels[q + 1]) * 0.5;
            for i in 0..6 {
                let d = dir(60.0 * i as f32);
                let t = v(d.y, -d.x, 0.0);
                // a cradle is two side bars with a yoke at each end, bolted to the spokes; the bobbin's axle runs across it
                let y = [bar(v(-0.79, 0.0, 0.0), v(0.055, 0.2, 0.95)), bar(v(0.79, 0.0, 0.0), v(0.055, 0.2, 0.95)), bar(v(0.0, 0.0, -0.895), v(0.74, 0.11, 0.05)), bar(v(0.0, 0.0, 0.895), v(0.74, 0.11, 0.05))];
                let cr = b.part("Bobbin cradle", Style::Truss, Bay::Workshop, Mat::Steel, slate, y.to_vec(), at(d, 2.3, z), Q::axes(t, d, t.cross(d)));
                b.join(cr, spiders[q], at(d, 2.3, z - 1.3) + t * 0.4);
                b.join(cr, spiders[q + 1], at(d, 2.3, z + 1.3) - t * 0.4);
                let disc = |x: f32, r: f32, h: f32| Prim::new(Form::Cone(r, r), v(r, r, h)).at(Z * x, QI);
                let bo = b.part("Bobbin", Style::Bobbin, Bay::Vault, Mat::Steel, zinc, vec![disc(-0.6, 0.78, 0.06), disc(0.0, 0.64, 0.54), disc(0.6, 0.78, 0.06), disc(0.0, 0.1, 0.72)], at(d, 2.3, z), Q::axes(-Z, d, t));
                b.parts[bo].mass = 220.0;
                b.join(bo, cr, at(d, 2.75, z) + t * 0.95);
                b.join(bo, cr, at(d, 2.75, z) - t * 0.95);
            }
        }
        // strands from the last wheel into the shaft
        // rings that sit round the shaft are made in halves, so they come off without being slid along it
        for h in 0..2 {
            let legs = (0..3).flat_map(|i| (0..wheels.len() - 1).map(move |k| 180.0 * h as f32 + 60.0 * i as f32 + if k == 0 { 9.0 } else { 51.0 })).map(|a| round_bar(at(dir(a), 1.31, -0.27), at(dir(a), 0.63, 0.3), 0.045)).chain(split(tube(8, 0.52, 0.7, 0.07), h).into_iter().map(|mut p| { p.pos.z += 0.32; p })).collect();
            let (p, c) = middle(legs);
            let st = b.part("Strand set", Style::Rope, Bay::Press, Mat::Steel, zinc, p, c + Z * (za + 0.58), QI);
            b.join_as(st, shaft, at(dir(90.0 + 180.0 * h as f32), 0.95, za + 0.7), Kind::Collar, Line::None);
        }
        for (h, a) in [(0, 15.0f32), (1, 195.0)] {
            let (p, c) = middle(split(tube(12, 1.3, 1.6, 0.06), h));
            let gear = b.part("Ring gear", Style::Drum, Bay::Workshop, Mat::Steel, steel, p, c + Z * (zf - 0.2), QI);
            b.join(gear, spiders[0], at(dir(a), 1.45, zf - 0.1));
        }
        let zd = zf - 0.75;
        for (h, a) in [(0, 45.0f32), (1, 225.0)] {
            let (p, c) = middle(split(tube(12, 0.52, 1.15, 0.06), h));
            let disc = b.part("Brake disc", Style::Drum, Bay::Workshop, Mat::Steel, steel, p, c + Z * zd, QI);
            b.join_as(disc, shaft, at(dir(a), 0.9, zd + 0.3), Kind::Collar, Line::None);
        }
        for i in first..b.parts.len() { b.parts[i].spin = k as u8 + 1; }

        // the stands it turns in
        let mut stands = vec![];
        for (j, z) in [zf - 1.3, za + 1.2].into_iter().enumerate() {
            let mut p = tube(8, 0.53, 0.84, 0.17);
            for s in [-1.0f32, 1.0] {
                p.push(strut(v(s * 0.62, -0.62, 0.0), v(s * 1.9, TOP + 0.12, 0.0), 0.15, 0.17));
                p.push(bar(v(s * 1.9, TOP + 0.08, 0.0), v(0.3, 0.075, 0.3)));
            }
            p.push(bar(v(0.0, -2.1, 0.0), v(1.12, 0.14, 0.12)));
            // a shelf for the retarder and a post for the pin and the radiator
            if j == 0 { p.push(bar(v(1.12, 0.0, 0.0), v(0.3, 0.16, 0.15))); p.push(bar(v(0.0, 1.36, 0.0), v(0.13, 0.54, 0.13))); }
            let s = b.part("Bearing stand", Style::Pylon, Bay::Press, Mat::Paint, green, p, v(0.0, 0.0, z), QI);
            for x in [-1.9f32, 1.9] { let r = rail_at(&rails, x, z); b.join(s, r, v(x * 1.4, TOP + 0.1, z)); }
            let side = if j == 0 { -1.0 } else { 1.0 };
            b.join_as(s, shaft, at(dir(-40.0), 0.8, z + side * 0.4), Kind::Collar, Line::None);
            stands.push(s);
        }
        let zs = zf - 1.3;
        let rp = vec![bar(v(0.0, 0.0, 0.0), v(0.09, 0.34, 0.36)), bar(v(-0.27, 0.0, 0.03), v(0.2, 0.3, 0.075)), bar(v(-0.27, 0.0, 0.36 - 0.02), v(0.2, 0.3, 0.075))];
        let re = b.part("Retarder", Style::Retarder, Bay::Workshop, Mat::Copper, yellow, rp, v(1.32, 0.0, zd - 0.17 - 0.015), QI);
        b.role(re, Role::Brake);
        b.parts[re].param[3] = k as f32;
        b.label(re, if k == 0 { "CAGE A" } else { "CAGE B" });
        b.join(re, stands[0], v(1.2, -0.6, zs + 0.1));
        let pn = b.part("Lock pin", Style::Lock, Bay::Workshop, Mat::Paint, c(0xa33522), vec![Prim::new(Form::Cone(0.13, 0.13), v(0.13, 0.13, 0.16)).at(v(0.0, 0.0, -0.06), QI), Prim::new(Form::Cone(0.07, 0.07), v(0.07, 0.07, 0.16)), bar(v(0.0, 0.13, 0.03), v(0.05, 0.12, 0.05))], v(0.0, 1.0, zs + 0.13 + 0.115), QI);
        b.role(pn, Role::Lock);
        b.parts[pn].param[3] = k as f32;
        b.parts[pn].slide = v(0.0, 0.0, 0.14);
        b.join(pn, stands[0], v(0.0, 1.5, zs + 0.3));
        let ra = b.bx("Brake radiator", Style::Radiator, Bay::Press, Mat::Dark, ink, v(0.0, 2.43, zs), v(0.62, 0.5, 0.05));
        b.join(ra, stands[0], v(0.5, 1.95, zs));
        let pipe = b.run("Brake pipe", Role::Plain, &[v(1.32, 0.38, zs + 0.3), v(1.32, 2.2, zs + 0.3), v(0.66, 2.2, zs + 0.06)], 0.05, steel);
        b.join(pipe, re, v(1.2, 0.6, zs + 0.45));
        b.join(pipe, ra, v(0.7, 2.6, zs + 0.2));
        let mo = b.part("Cage motor", Style::Engine, Bay::Workshop, Mat::Steel, blue, vec![Prim::new(Form::Cone(0.33, 0.33), v(0.33, 0.33, 0.33)), Prim::new(Form::Cone(0.17, 0.17), v(0.17, 0.17, 0.16)).at(v(0.0, 0.13, 0.5), QI)], v(0.0, -1.95, zs + 0.475), QI);
        b.parts[mo].param[3] = k as f32;
        b.join(mo, stands[0], v(0.0, -2.4, zs + 0.1));
        cages.push((shaft, stands, re, zs, mo));
        b.rotors.push(if k == 0 { Rotor::new("Cage A", v(0.0, 0.0, (zf + za) * 0.5), 3.2 * sign, 1.9, 8.0, 0.34, 0.5) } else { Rotor::new("Cage B", v(0.0, 0.0, (zf + za) * 0.5), 2.7 * sign, 2.6, 12.0, 0.32, 0.54) });
    }

    // ---- core reel, dies and the rope through the middle ----
    let zr = -9.9f32;
    let reel = b.part("Core reel", Style::Bobbin, Bay::Vault, Mat::Steel, zinc, vec![(-0.62f32, 1.06f32, 0.07f32), (0.0, 0.95, 0.55), (0.62, 1.06, 0.07), (0.0, 0.12, 0.86)].into_iter().map(|(x, r, h)| Prim::new(Form::Cone(r, r), v(r, r, h)).at(Z * x, QI)).collect(), v(0.0, -1.08, zr), Q::axes(-Z, Y, X));
    b.parts[reel].mass = 420.0;
    for x in [-1.0f32, 1.0] {
        let s = b.part("Reel stand", Style::Pylon, Bay::Press, Mat::Paint, green, vec![bar(v(0.0, 1.35, 0.0), v(0.07, 0.24, 0.24)), strut(v(0.0, 1.2, 0.0), v(0.0, -1.4, -0.55), 0.08, 0.07), strut(v(0.0, 1.2, 0.0), v(0.0, -1.4, 0.55), 0.08, 0.07), bar(v(0.0, -1.5, 0.0), v(0.09, 0.075, 0.75)), bar(v(x * 0.5, -1.5, 0.0), v(0.5, 0.075, 0.12))], v(x * 0.94, -2.43 - 0.09, zr), QI);
        b.join(s, rail_at(&rails, x, zr), v(x * 1.9, TOP + 0.6, zr));
        b.join(s, reel, v(x * 1.4, -0.7, zr));
    }
    let mut rope = vec![];
    let ropes = [("Core strand", 0.1f32, -9.85f32, -2.54f32), ("Inner rope", 0.17, -2.26, 6.06), ("Laid rope", 0.25, 6.34, 11.5), ("Laid rope", 0.25, 11.54, 15.9), ("Laid rope", 0.25, 15.94, 20.4)];
    for (n, r, z0, z1) in ropes {
        // the core comes off the top of its reel, so it starts with the last bit of the turn it lay in
        if n == "Core strand" {
            let c = |g: f32| v(0.0, -1.08 + 1.08 * g.to_radians().cos(), zr - 1.08 * g.to_radians().sin() - (z0 + z1) * 0.5);
            rope.push(b.part(n, Style::Rope, Bay::Press, Mat::Steel, zinc, vec![Prim::new(Form::Cone(r, r), v(r, r, (z1 - z0) * 0.5)), round_bar(c(26.0), c(2.0), r), round_bar(c(50.0), c(26.0), r)], v(0.0, 0.0, (z0 + z1) * 0.5), QI));
            continue;
        }
        rope.push(b.rod(n, Style::Rope, if n == "Laid rope" { Bay::Vault } else { Bay::Press }, Mat::Steel, zinc, v(0.0, 0.0, z0), v(0.0, 0.0, z1), r, r)); }
    b.join(rope[0], reel, v(0.6, 0.0, zr + 0.2));
    for (i, z) in [(0usize, -2.4f32), (1, 6.2)] {
        let mut p = tube(8, 0.2, 0.46, 0.13);
        p.push(strut(v(0.0, -0.45, 0.0), v(0.0, TOP + 0.01, 0.0), 0.17, 0.1));
        p.push(bar(v(0.0, TOP + 0.1, 0.0), v(0.4, 0.09, 0.2)));
        let die = b.part("Closing die", Style::Drum, Bay::Workshop, Mat::Steel, yellow, p, v(0.0, 0.0, z), QI);
        b.join(die, keels[2].0, v(0.7, TOP + 0.3, z));
        b.join_as(rope[i], die, v(0.0, 0.7, z - 0.28), Kind::Collar, Line::None);
        b.join_as(rope[i + 1], die, v(0.0, 0.7, z + 0.28), Kind::Collar, Line::None);
        // where the core and the strands leave the shaft together
        let (sh, z1) = (cages[i].0, [-3.3f32, 5.9][i]);
        b.join_as(rope[i], sh, v(0.35, 0.35, z1 + 0.25), Kind::Collar, Line::None);
    }
    b.join_as(rope[2], rope[3], v(0.0, 0.6, 11.52), Kind::Collar, Line::None);
    b.join_as(rope[3], rope[4], v(0.0, 0.6, 15.92), Kind::Collar, Line::None);

    // ---- forward house ----
    let sf = [Station(-20.2, 1.4, 1.4, 0.0), hull(-18.6), hull(-15.9), hull(-12.7), Station(-11.4, 2.1, 2.1, 0.0)];
    let cabin = b.room("crew cabin", v(-2.26, -2.26, -20.1), v(2.26, 2.26, -15.97), 1.0);
    let strand = b.room("strand room", v(-2.26, -2.26, -15.83), v(2.26, 2.26, -12.77), 1.0);
    let lock = b.room("suit lock", v(-2.26, -2.26, -12.63), v(2.26, 2.26, -11.5), 0.0);
    let (d_in, d_out) = ((0.7f32, 0.7f32, -1.6f32, 0.6f32), (0.9f32, 0.55f32, -1.05f32, 0.95f32));
    let bow = b.bulkhead("Bow plate", sf[0], &o, 0.0, 0.16, cream, None);
    let f1 = b.ring(sf[1], &o, 0.15, slate);
    let w2 = b.bulkhead("Bulkhead", sf[2], &o, 0.15, 0.14, cream, Some(d_in));
    let w3 = b.bulkhead("Bulkhead", sf[3], &o, 0.15, 0.14, green, Some(d_in));
    let w4 = b.bulkhead("Lock plate", sf[4], &o, 0.0, 0.16, green, Some(d_out));
    b.parts[bow].rooms = [cabin, NOROOM];
    b.parts[w2].rooms = [cabin, strand];
    b.parts[w3].rooms = [strand, lock];
    b.parts[w4].rooms = [lock, NOROOM];
    let p = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });
    let sk = b.loft(&sf, &o, &[bow, f1, w2, w3, w4], &[cabin, cabin, strand, lock], |s, i| match (s, i) {
        (0, 7) => glazed("Bow window"),
        (0, _) => skin("Bow panel", cream),
        (2, 0) | (2, 6) | (2, 7) => glazed("Strand window"),
        (1, 1) | (1, 5) => p("Side plate", cream, "EVENING ROPEWALK"),
        (3, _) => skin("Lock panel", if i % 2 == 0 { green } else { slate }),
        (_, 3) => skin("Belly plate", ink),
        (_, 2) | (_, 4) => skin("Bilge plate", green),
        (_, 1) | (_, 5) => skin("Side plate", cream),
        _ => skin("Roof plate", cream),
    });
    b.door("Cabin door", w2, d_in, 1.0, -1.0, [cabin, strand], orange);
    b.door("Lock door", w3, d_in, 1.0, -1.0, [strand, lock], orange);
    let od = b.door("Outer door", w4, d_out, 1.0, -1.0, [lock, NOROOM], orange);
    b.label(od, "CLEAR OF WHEELS");
    // ---- machine house, open to space ----
    let sa = [Station(7.65, 2.0, 2.0, 0.0), hull(8.6), hull(11.8), hull(14.6), Station(15.6, 1.9, 1.9, 0.0)];
    let cap = b.room("haul room", v(-2.26, -2.26, 7.75), v(2.26, 2.26, 11.73), 0.0);
    let pow = b.room("power room", v(-2.26, -2.26, 11.87), v(2.26, 2.26, 15.5), 0.0);
    let port = (0.0f32, 0.95f32, -1.6f32, 0.6f32);
    let g0 = b.bulkhead("End plate", sa[0], &o, 0.0, 0.16, green, Some(port));
    let g1 = b.ring(sa[1], &o, 0.15, slate);
    let g2 = b.bulkhead("Bulkhead", sa[2], &o, 0.15, 0.14, cream, Some(port));
    let g3 = b.ring(sa[3], &o, 0.15, slate);
    let g4 = b.bulkhead("End plate", sa[4], &o, 0.0, 0.16, green, Some(port));
    b.parts[g0].rooms = [cap, NOROOM];
    b.parts[g2].rooms = [cap, pow];
    b.parts[g4].rooms = [pow, NOROOM];
    let ak = b.loft(&sa, &o, &[g0, g1, g2, g3, g4], &[cap, cap, pow, pow], |s, i| match (s, i) {
        (0, _) | (3, _) => skin("End panel", if i % 2 == 0 { green } else { slate }),
        (1, 1) | (1, 5) => p("Side plate", cream, "ER-19"),
        (2, 1) | (2, 5) => p("Side plate", yellow, "HIGH VOLTAGE"),
        (_, 3) => skin("Belly plate", ink),
        (_, 2) | (_, 4) => skin("Bilge plate", green),
        (_, 1) | (_, 5) => skin("Side plate", cream),
        _ => skin("Roof plate", cream),
    });
    // saddles carry the houses on the bed
    for (z, belly) in [(-17.2f32, sk[1][3]), (-14.2, sk[2][3]), (10.1, ak[1][3]), (13.2, ak[2][3])] {
        let belly = belly.unwrap();
        let s = b.part("House saddle", Style::Pylon, Bay::Press, Mat::Paint, green, vec![bar(v(0.0, 0.62, 0.0), v(0.9, 0.2, 0.3)), strut(v(-0.8, 0.5, 0.0), v(-1.85, -0.75, 0.0), 0.16, 0.22), strut(v(0.8, 0.5, 0.0), v(1.85, -0.75, 0.0), 0.16, 0.22), bar(v(-1.9, -0.78, 0.0), v(0.26, 0.05, 0.36)), bar(v(1.9, -0.78, 0.0), v(0.26, 0.05, 0.36))], v(0.0, -3.24, z), QI);
        for x in [-1.9f32, 1.9] { b.join(s, rail_at(&rails, x, z), v(x * 1.35, TOP + 0.2, z)); }
        for x in [-1.0f32, 1.0] { b.join(s, belly, v(x * 0.6, -2.8, z + 0.5)); }
    }
    let mut deck = vec![];
    for (z0, z1, fa, fb) in [(-18.45f32, -15.99f32, f1, w2), (-15.81, -12.79, w2, w3), (8.75, 11.71, g1, g2), (11.89, 14.45, g2, g3)] {
        let d = b.bx("Deck plate", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, -1.68, (z0 + z1) * 0.5), v(1.42, 0.05, (z1 - z0) * 0.5));
        b.join(d, fa, v(1.05, -0.95, z0 + 0.6));
        b.join(d, fb, v(-1.05, -0.95, z1 - 0.6));
        deck.push(d);
    }

    // ---- the hoist: three portals, a beam, a trolley and a rack of spares ----
    let mut legs = vec![];
    let mut bars = vec![];
    for z in portals {
        let tie = ties.iter().find(|t| t.1 == z).unwrap().0;
        let cross = b.bx("Portal head", Style::Beam, Bay::Press, Mat::Paint, yellow, v(0.0, 5.86, z), v(4.3, 0.15, 0.17));
        for x in [-4.1f32, 4.1] {
            let l = b.beam("Portal leg", Style::Beam, Bay::Press, Mat::Paint, yellow, v(x, TOP - 0.47, z), v(x, 5.7, z), 0.16, 0.16);
            b.join(l, tie, v(x * 0.85, TOP - 0.2, z));
            b.join(l, cross, v(x * 0.85, 5.3, z));
            let s = x.signum();
            let k = b.beam("Portal brace", Style::Beam, Bay::Press, Mat::Steel, slate, v(s * 3.88, 4.3, z), v(s * 2.6, 5.66, z), 0.07, 0.07);
            b.join(k, l, v(s * 3.6, 4.1, z));
            b.join(k, cross, v(s * 2.3, 5.5, z));
            legs.push((l, x, z));
        }
        bars.push(cross);
    }
    let hz = |b: &mut Builder, z0: f32, z1: f32| b.bx("Hoist beam", Style::Truss, Bay::Press, Mat::Paint, yellow, v(0.0, 6.32, (z0 + z1) * 0.5), v(0.2, 0.29, (z1 - z0) * 0.5));
    let (h0, h1) = (hz(&mut b, -12.4, -2.5), hz(&mut b, -2.4, 11.2));
    b.label(h1, "2 T");
    for (h, k, z) in [(h0, 0usize, portals[0]), (h0, 1, -2.56), (h1, 1, -2.34), (h1, 2, portals[2])] { b.join(h, bars[k], v(0.7, 6.1, z)); }
    b.join(h0, h1, v(0.0, 7.0, -2.45));
    let trolley = b.part("Hoist trolley", Style::Rig, Bay::Workshop, Mat::Paint, orange, vec![bar(v(-0.33, 0.1, 0.0), v(0.1, 0.42, 0.4)), bar(v(0.33, 0.1, 0.0), v(0.1, 0.42, 0.4)), bar(v(0.0, -0.45, 0.0), v(0.43, 0.13, 0.4))], v(0.0, 6.2, 9.4), QI);
    b.join(trolley, h1, v(0.8, 6.5, 9.4));
    b.join(trolley, h1, v(-0.8, 6.5, 9.4));
    let hook = b.part("Hoist hook", Style::Rig, Bay::Workshop, Mat::Steel, steel, vec![round_bar(v(0.0, 0.62, 0.0), v(0.0, -0.1, 0.0), 0.05), bar(v(0.0, -0.25, 0.0), v(0.16, 0.17, 0.09)), bar(v(0.0, -0.5, 0.0), v(0.3, 0.07, 0.07))], v(0.0, 4.98, 9.4), QI);
    b.join(hook, trolley, v(0.3, 5.5, 9.4));
    let rack = b.part("Bobbin rack", Style::Truss, Bay::Press, Mat::Steel, slate, vec![bar(v(-0.95, 0.0, 0.0), v(0.06, 0.12, 1.55)), bar(v(0.95, 0.0, 0.0), v(0.06, 0.12, 1.55)), bar(v(0.0, -0.06, -1.4), v(0.89, 0.06, 0.1)), bar(v(0.0, -0.06, 0.0), v(0.89, 0.06, 0.1)), bar(v(0.0, -0.06, 1.4), v(0.89, 0.06, 0.1))], v(0.0, 2.53, 10.2), QI);
    b.join(rack, ak[1][7].unwrap(), v(1.3, 2.7, 9.1));
    b.join(rack, ak[1][7].unwrap(), v(-1.3, 2.7, 11.2));
    for z in [9.35f32, 11.05] {
        let disc = |x: f32, r: f32, h: f32| Prim::new(Form::Cone(r, r), v(r, r, h)).at(Z * x, QI);
        let s = b.part("Bobbin", Style::Bobbin, Bay::Vault, Mat::Steel, zinc, vec![disc(-0.6, 0.78, 0.06), disc(0.0, 0.64, 0.54), disc(0.6, 0.78, 0.06), disc(0.0, 0.1, 0.72)], v(0.0, 3.34, z), Q::axes(-Z, Y, X));
        for x in [-1.0f32, 1.0] { b.join(s, rack, v(x * 0.9, 2.85, z + 0.3)); }
    }

    // ---- walkway down the starboard side ----
    let land = b.bx("Landing", Style::Deck, Bay::Press, Mat::Steel, slate, v(3.05, -1.25, -11.06), v(2.2, 0.05, 0.24));
    b.join(land, w4, v(1.6, -0.9, -11.2));
    let mut last = land;
    for (z0, z1) in [(-10.8f32, -6.4f32), (-6.36, -2.0), (-1.96, 2.4), (2.44, 6.95)] {
        let (m, h) = ((z0 + z1) * 0.5, (z1 - z0) * 0.5);
        let w = b.bx("Walkway", Style::Deck, Bay::Press, Mat::Steel, slate, v(4.82, -1.25, m), v(0.44, 0.05, h));
        b.join(w, last, v(4.82, -0.8, z0));
        let mut p = vec![round_bar(v(0.0, 0.5, -h + 0.05), v(0.0, 0.5, h - 0.05), 0.035), round_bar(v(0.0, 0.0, -h + 0.05), v(0.0, 0.0, h - 0.05), 0.03)];
        for z in [-h + 0.2, 0.0, h - 0.2] { p.push(bar(v(0.0, 0.0, z), v(0.035, 0.54, 0.035))); }
        let r = b.part("Handrail", Style::Mast, Bay::Press, Mat::Paint, yellow, p, v(5.2, -0.65, m), QI);
        b.join(r, w, v(4.9, -0.95, m - h + 0.2));
        b.join(r, w, v(4.9, -0.95, m + h - 0.2));
        for &(l, x, z) in &legs { if x > 0.0 && z > z0 && z < z1 { b.join(w, l, v(4.3, -0.8, z)); } }
        last = w;
    }

    // ---- stern: fairlead and four thrusters on an X of arms ----
    let mut cheeks = vec![];
    for x in [-1.0f32, 1.0] {
        let k = b.part("Fairlead cheek", Style::Frame, Bay::Press, Mat::Paint, green, {
            let q = |y: f32, z: f32| v(0.0, y, z - 17.36);
            let mut p = vec![strut(q(-1.45, 15.72), q(-1.86, 18.95), 0.075, 0.13), strut(q(1.45, 15.72), q(1.86, 18.95), 0.075, 0.13)];
            for z in [17.0f32, 18.1, 18.87] { p.push(bar(q(0.0, z), v(0.075, 1.48, 0.1))); }
            for (a, b) in [(-1.35f32, 1.4f32), (1.35, -1.4)] { p.push(strut(q(a, 15.9), q(b, 16.85), 0.07, 0.07)); }
            p
        }, v(x * 0.46, 0.0, 17.36), QI);
        b.join(k, g4, v(x * 1.0, 1.1, 15.8));
        b.join(k, g4, v(x * 1.0, -1.5, 15.8));
        cheeks.push(k);
    }
    for (y, z) in [(-1.06f32, 17.0f32), (1.06, 18.1)] {
        let s = b.rod("Fairlead sheave", Style::Drum, Bay::Workshop, Mat::Steel, steel, v(-0.37, y, z), v(0.37, y, z), 0.8, 0.8);
        for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() { b.join(s, cheeks[i], v(x * 0.4, y * 2.2, z)); }
    }
    for (i, a) in [45.0f32, 135.0, 225.0, 315.0].into_iter().enumerate() {
        let d = dir(a);
        let t = v(d.y, -d.x, 0.0);
        let z = 13.2;
        let f = ak[2][i * 2].unwrap();
        let foot = b.part("Arm foot", Style::Pylon, Bay::Press, Mat::Steel, slate, vec![Prim::new(Form::Box, v(0.5, 0.1, 0.62))], at(d, 2.515, z), Q::axes(t, d, t.cross(d)));
        b.join_as(foot, f, at(d, 2.6, z) - t * 1.0, Kind::Weld, Line::None);
        b.join_as(foot, f, at(d, 2.6, z - 1.3), Kind::Weld, Line::None);
        let a0 = b.beam("Thruster arm", Style::Truss, Bay::Press, Mat::Paint, cream, at(d, 2.63, z), at(d, 5.4, z), 0.2, 0.28);
        let a1 = b.beam("Thruster arm", Style::Truss, Bay::Press, Mat::Paint, cream, at(d, 5.44, z), at(d, 8.2, z), 0.17, 0.24);
        b.join(a0, foot, at(d, 2.9, z - 0.8));
        b.join(a1, a0, at(d, 5.42, z - 0.8));
        let r = b.part("Arm radiator", Style::Radiator, Bay::Press, Mat::Dark, ink, vec![Prim::new(Form::Box, v(1.25, 0.05, 0.75))], at(d, 6.75, z - 1.03), Q::axes(d, t, d.cross(t)));
        b.join(r, a1, at(d, 6.0, z - 0.5) + t * 0.6);
        b.join(r, a1, at(d, 7.5, z - 0.5) - t * 0.6);
        let out = (Z * 0.906 + d * 0.423).norm();
        let mid = at(d, 8.62, z);
        let e = b.rod("Rope thruster", Style::Engine, Bay::Workshop, Mat::Steel, steel, mid - out * 0.95, mid + out * 0.95, 0.42, 0.42);
        b.join(e, a1, at(d, 8.1, z - 0.8));
        let n = b.bell("Thruster bell", mid + out * 0.97, mid + out * 1.75, 0.26, 0.5);
        b.join(n, e, mid + out * 1.0 + d * 0.8);
    }

    // ---- haul room ----
    let y0 = -1.63;
    for x in [-1.0f32, 1.0] {
        let mut p = vec![bar(v(0.0, -1.58, 0.0), v(0.07, 0.1, 0.85)), bar(v(0.0, 1.58, 0.0), v(0.07, 0.1, 0.76))];
        for z in [-0.67f32, 0.67] { p.push(bar(v(0.0, 0.0, z), v(0.07, 1.48, 0.09))); }
        for y in [-0.92f32, 0.8] { p.push(bar(v(0.0, y, 0.0), v(0.07, 0.17, 0.58))); }
        let k = b.part("Haul frame", Style::Frame, Bay::Press, Mat::Paint, green, p, v(x * 0.72, y0 + 1.69, 9.7), QI);
        b.join(k, deck[2], v(x * 1.1, y0 + 0.3, 9.95));
        cheeks.push(k);
    }
    for (y, z) in [(-0.86f32, 9.5f32), (0.86, 9.9)] {
        let s = b.rod("Haul wheel", Style::Drum, Bay::Workshop, Mat::Steel, steel, v(-0.63, y, z), v(0.63, y, z), 0.6, 0.6);
        for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() { b.join(s, cheeks[2 + i], v(x * 0.7, y, z - y.signum() * 0.8)); }
    }
    for x in [-1.0f32, 1.0] {
        let m = b.rod("Haul motor", Style::Engine, Bay::Workshop, Mat::Steel, blue, v(x * 0.81, -0.86, 9.5), v(x * 1.4, -0.86, 9.5), 0.36, 0.36);
        b.join(m, cheeks[if x < 0.0 { 2 } else { 3 }], v(x * 1.0, -0.34, 9.5));
    }
    let die = b.crate_("Die case", wood, v(-1.2, y0 + 0.3, 11.2), v(0.34, 0.28, 0.4));
    b.parts[die].mat = Mat::Wood;
    b.join(die, deck[2], v(-0.65, y0 + 0.3, 11.2));

    // ---- power room, with a separate run to each brake ----
    let bank = |b: &mut Builder, z: f32| { let i = b.bx("Battery bank", Style::Battery, Bay::Workshop, Mat::Dark, green, v(1.0, y0 + 0.56, z), v(0.4, 0.54, 0.44)); b.role(i, Role::Source); i };
    let (b0, b1) = (bank(&mut b, 12.5), bank(&mut b, 13.75));
    // the breaker hangs in the open on the haul room wall; each bank feeds it through the doorway
    let brk = b.bx("Breaker", Style::Breaker, Bay::Workshop, Mat::Paint, yellow, v(1.42, -0.2, 11.56), v(0.4, 0.62, 0.15));
    // its face to the room
    b.parts[brk].rot = Q::axis(Y, PI);
    b.role(brk, Role::Breaker);
    b.join(brk, g2, v(1.42, 0.55, 11.6));
    b.join(brk, g2, v(1.95, -0.6, 11.6));
    let wt = c(0x1c1d20);
    for (i, z, y) in [(b0, 12.5f32, -0.47f32), (b1, 13.75, -0.32)] {
        b.join(i, deck[3], v(0.2, y0 + 0.3, z));
        let r = b.run("Battery lead", Role::Wire, &[v(0.85, -0.47, z + 0.2), v(0.85, y, z - 0.5), v(0.85, y, 11.45)], 0.06, wt);
        // part of the supply: safe to pull once the breaker is open, like the bank itself
        b.role(r, Role::Source);
        b.join(r, i, v(0.6, -0.4, z + 0.1));
        b.join_as(r, brk, v(0.85, y + 0.25, 11.25), Kind::Plug, Line::Power);
    }
    let pu = b.rod("Power unit", Style::Tank, Bay::Workshop, Mat::Paint, cream, v(-1.2, y0 + 0.51, 12.2), v(-1.2, y0 + 0.51, 14.3), 0.5, 0.5);
    b.label(pu, "EMPTIED");
    b.join(pu, deck[3], v(-0.6, y0 + 0.2, 12.7));
    b.join(pu, deck[3], v(-0.6, y0 + 0.2, 13.8));
    for x in [-0.62f32, 0.62] {
        let t = b.rod("Argon bottle", Style::Tank, Bay::Workshop, Mat::Paint, slate, v(x, 1.92, 12.2), v(x, 1.92, 14.2), 0.3, 0.3);
        b.join(t, ak[2][7].unwrap(), v(x, 2.24, 13.1));
        b.label(t, "EMPTIED");
    }
    for (k, x) in [(0usize, 0.42f32), (1, -0.42)] {
        // down the wall, along the deck, out under the rope and down to the bed
        let zb = cages[k].3;
        let (lane, gate) = [(1.3f32, 0.88f32), (1.12, 0.72)][k];
        let mid = b.run("Power run", Role::Wire, &[v(lane, -0.9, 11.5), v(lane, y0 + 0.13, 11.5), v(lane, y0 + 0.13, 8.3), v(gate, y0 + 0.13, 7.95), v(gate, y0 + 0.13, 7.4), v(x, TOP + 0.08, 7.3), v(x, TOP + 0.08, 3.6)], 0.06, wt);
        b.join_as(mid, brk, v(lane, -0.9, 11.2), Kind::Plug, Line::Power);
        b.join(mid, g0, v(gate, -1.0, 7.45));
        let end = v(1.32, -0.4, zb + 0.35);
        let run = b.run("Power run", Role::Wire, &[v(x, TOP + 0.08, 3.5), v(x, TOP + 0.08, zb - 0.42), v(1.32, TOP + 0.5, zb - 0.42), v(1.32, -0.8, zb - 0.42), end], 0.06, wt);
        b.join_as(run, mid, v(x, TOP + 0.6, 3.55), Kind::Plug, Line::Power);
        b.join_as(run, cages[k].2, v(1.32, -0.7, zb + 0.5), Kind::Plug, Line::Power);
        b.join(run, cages[k].1[0], v(1.6, -1.6, zb - 0.45));
    }

    // ---- crew cabin ----
    for x in [-1.0f32, 1.0] {
        let k = b.bx("Crew bunk", Style::Bunk, Bay::Workshop, Mat::Dark, blue, v(x * 1.0, y0 + 0.37, -17.72), v(0.4, 0.36, 0.84));
        b.join(k, deck[0], v(x * 0.2, y0 + 0.3, -17.72));
    }
    let lk = b.bx("Locker", Style::Locker, Bay::Vault, Mat::Paint, orange, v(-1.0, y0 + 0.8, -16.42), v(0.4, 0.79, 0.3));
    b.join(lk, deck[0], v(-0.2, y0 + 0.3, -16.42));
    let wtank = b.rod("Water tank", Style::Tank, Bay::Workshop, Mat::Steel, steel, v(-0.9, 1.45, -18.3), v(-0.9, 1.45, -16.3), 0.34, 0.34);
    b.join(wtank, sk[1][6].unwrap(), v(-1.1, 1.9, -17.2));
    let ga = b.bx("Galley", Style::Rig, Bay::Workshop, Mat::Steel, steel, v(1.06, y0 + 0.66, -16.42), v(0.34, 0.65, 0.38));
    b.join(ga, deck[0], v(0.2, y0 + 0.3, -16.42));
    let kb = b.bx("Knot board", Style::Rig, Bay::Vault, Mat::Wood, wood, v(0.0, 0.2, -19.98), v(0.72, 0.46, 0.045));
    for x in [-1.0f32, 1.0] { b.join(kb, bow, v(x * 0.95, 0.2, -20.0)); }
    // ---- strand room ----
    let k = b.bx("Strand console", Style::Console, Bay::Workshop, Mat::Dark, green, v(-1.0, y0 + 0.51, -13.6), v(0.42, 0.5, 0.42));
    b.join(k, deck[1], v(-0.2, y0 + 0.3, -13.6));
    let seat = b.bx("Seat", Style::Seat, Bay::Workshop, Mat::Dark, orange, v(-0.95, y0 + 0.46, -14.55), v(0.3, 0.45, 0.32));
    b.join(seat, deck[1], v(-0.3, y0 + 0.3, -14.55));
    let gauge = b.bx("Lay gauge", Style::Console, Bay::Workshop, Mat::Steel, steel, v(-1.0, y0 + 0.86, -15.45), v(0.38, 0.85, 0.28));
    b.join(gauge, deck[1], v(-0.3, y0 + 0.3, -15.4));
    let table = b.bx("Splicing bench", Style::Table, Bay::Workshop, Mat::Wood, wood, v(1.0, y0 + 0.45, -14.4), v(0.4, 0.44, 0.8));
    b.join(table, deck[1], v(0.3, y0 + 0.3, -14.4));
    let coil = b.rod("Sample coil", Style::Bobbin, Bay::Vault, Mat::Steel, zinc, v(1.0, y0 + 0.9, -14.6), v(1.0, y0 + 1.16, -14.6), 0.34, 0.34);
    b.join(coil, table, v(0.5, y0 + 1.0, -14.6));
    // ---- suit lock ----
    let sl = b.bx("Suit locker", Style::Locker, Bay::Vault, Mat::Paint, yellow, v(-1.0, y0 + 0.86, -12.27), v(0.5, 0.85, 0.28));
    b.join(sl, w3, v(-1.0, y0 + 1.9, -12.6));
    b.join(sl, w3, v(-0.3, y0 + 0.5, -12.6));

    let su = b.part("Yard suit", Style::Rig, Bay::Workshop, Mat::Paint, orange, vec![bar(v(0.0, 0.18, 0.0), v(0.27, 0.33, 0.17)), Prim::new(Form::Ball, v(0.19, 0.19, 0.19)).at(v(0.0, 0.7, 0.0), QI), bar(v(-0.35, 0.1, 0.0), v(0.075, 0.4, 0.09)), bar(v(0.35, 0.1, 0.0), v(0.075, 0.4, 0.09)), bar(v(-0.14, -0.55, 0.0), v(0.1, 0.4, 0.11)), bar(v(0.14, -0.55, 0.0), v(0.1, 0.4, 0.11))], v(1.22, -0.05, -12.33), QI);
    b.join(su, w3, v(1.22, 0.45, -12.6));

    // ---- vents ----
    for (p, s, room) in [(v(2.4, -0.62, -18.1), sk[1][1].unwrap(), cabin), (v(-2.4, -0.3, -14.3), sk[2][5].unwrap(), strand)] {
        let x = p.x.signum();
        let i = b.rod("Air valve", Style::Valve, Bay::Workshop, Mat::Paint, c(0x2f6fb0), p, p + X * (x * 0.34), 0.2, 0.2);
        b.role(i, Role::AirValve);
        b.parts[i].rooms = [room, NOROOM];
        b.join(i, s, p + v(x * 0.2, if x > 0.0 { -0.7 } else { 0.7 }, 0.0));
    }

    // ---- lights ----
    let (warm, cold) = (v(1.0, 0.74, 0.45) * 4.5, v(0.65, 0.85, 1.0) * 4.0);
    let l = |b: &Builder, r: u8| (b.rooms[r as usize].lo, b.rooms[r as usize].hi);
    let (lo, hi) = l(&b, cabin);
    b.lamp(w2, v(0.0, 1.8, -16.1), v(0.0, -0.8, -0.6), warm, lo, hi);
    let (lo, hi) = l(&b, strand);
    b.lamp(w2, v(0.0, 1.8, -15.7), v(0.0, -0.8, 0.6), cold, lo, hi);
    let (lo, hi) = l(&b, lock);
    b.lamp(w3, v(-0.6, 1.8, -12.5), v(0.0, -1.0, 0.3), warm, lo, hi);
    let (lo, hi) = l(&b, cap);
    b.lamp(g2, v(0.0, 1.85, 11.6), v(0.0, -0.8, -0.6), warm, lo, hi);
    let (lo, hi) = l(&b, pow);
    b.lamp(g2, v(0.0, 1.0, 12.0), v(0.0, -0.8, 0.7), v(1.0, 0.62, 0.38) * 5.0, lo, hi);
    // outermost work first
    b.joints.reverse();
    b.finish(ROPEWALK, v(12.5, 7.5, 24.0))
}
