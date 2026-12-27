//! The outer hull of the Vigil. Under it stands the strong hull that holds the air; between the two is a gap wide enough
//! to crawl in, full of tanks, bottles and pipes. The outer hull holds no pressure: it is thin, round and open to space.
use super::kit::*;
use super::vigil::{t_z, Ink};
use super::super::*;

const SIDES: usize = 16;
/// Height of the middle line of the round hull.
const MID: f32 = -0.6;
/// How far the outer hull stands from its middle line, by the length of the ship.
fn wide(z: f32) -> f32 {
    const P: [(f32, f32); 15] = [(-134.0, 2.2), (-131.5, 5.4), (-126.0, 8.7), (-117.4, 11.4), (-105.4, 13.4), (-93.4, 14.5), (-81.4, 14.8), (-45.0, 15.0), (-24.0, 16.0), (0.0, 17.0), (23.4, 18.2), (65.4, 18.2), (83.4, 17.5), (95.4, 16.9), (104.4, 15.9)];
    let k = P.iter().position(|p| p.0 > z).unwrap_or(P.len() - 1).max(1);
    let (a, b) = (P[k - 1], P[k]);
    a.1 + (b.1 - a.1) * ((z - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)
}
/// A corner of the round hull; the flat of side 0 faces starboard, side 4 is the top.
fn corner(z: f32, i: usize) -> V3 { let a = (i as f32 - 0.5) * std::f32::consts::TAU / SIDES as f32; let r = wide(z) / (std::f32::consts::PI / SIDES as f32).cos(); v(r * a.cos(), MID + r * a.sin(), z) }
fn face(i: usize) -> V3 { let a = i as f32 * std::f32::consts::TAU / SIDES as f32; v(a.cos(), a.sin(), 0.0) }

/// From a point in the gap inwards to the strong hull: the plate it meets and where.
fn inward(t: &Kit, near: &[usize], from: V3, dir: V3) -> Option<(usize, V3)> {
    let mut p = from;
    for _ in 0..200 {
        let (d, i) = near.iter().map(|&i| (t.b.parts[i].sdf(p).0, i)).fold((9.0f32, 0), |a, b| if b.0 < a.0 { b } else { a });
        if d < 0.012 { return Some((i, p)); }
        p += dir * (d * 0.8).max(0.005);
        if (p - from).len() > 7.5 { return None; }
    }
    None
}

/// Where the ribs stand: just aft of the frames of the strong hull, on whole plates, and in the waist between the radiators.
fn stations() -> Vec<f32> {
    [-133.4f32, -131.0, -126.0].into_iter().chain((0..8).map(|n| t_z(n * 2) + 0.6)).chain([-23.4, -11.4, 0.6, 8.3, 23.4, 35.4, 47.4, 59.4, 65.4, 71.4, 83.4, 95.4, 104.4]).collect()
}
/// What is left out: slots in front of windows and radiators, the mouth of the boat hall, the stacks, the place where the sail
/// comes through, the places where the yard holds the keel, and what the yard took off.
fn open(z0: f32, z1: f32, i: usize, keels: &[f32]) -> bool {
    let over = |a: f32, b: f32| z0 < b - 0.1 && z1 > a + 0.1;
    i == 12 && (keels.iter().any(|&k| over(k - 1.0, k + 1.0)) || over(92.0, 95.0))
        // the berths and the long table look out to starboard, the chapel to both sides
        || i == 1 && over(-89.4, -29.4) || matches!(i, 1 | 7) && over(-23.4, 0.6)
        || matches!(i, 3..=5) && over(-23.4, 0.6)
        || matches!(i, 1 | 2 | 6 | 7) && over(0.6, 23.4)
        || matches!(i, 0 | 15) && over(23.4, 65.4)
        || i == 4 && over(71.4, 95.4)
        || i == 7 && over(-101.0, -97.0) || i == 6 && over(-70.0, -68.0) || i == 10 && over(-35.0, -33.0)
}

pub(super) fn raise(t: &mut Kit, k: &Ink) {
    let at = stations();
    let keels: Vec<f32> = t.b.parts.iter().filter(|p| p.anchor).map(|p| p.pos.z).collect();
    let skins = t.skins.clone();
    let sec = |t: &Kit, z: f32| ((z - t.z0) / SEG).clamp(0.0, t.segs as f32 - 1.0) as usize;
    let mut ribs: Vec<[Option<usize>; 4]> = vec![];
    for (m, &z) in at.iter().enumerate() {
        t.enter(sec(t, z));
        // a rib goes only where a plate on one side of it needs it
        let need = |i: usize| m > 0 && !open(at[m - 1], z, i, &keels) || m + 1 < at.len() && !open(z, at[m + 1], i, &keels);
        let near: Vec<usize> = (0..t.b.parts.len()).filter(|&i| (t.b.parts[i].pos - v(0.0, MID, z)).len() < 26.0).collect();
        let c0 = v(0.0, MID, z);
        let mut four = [None; 4];
        for (q, slot) in four.iter_mut().enumerate() {
            let on: Vec<usize> = (q * 4..q * 4 + 4).filter(|&i| need(i)).collect();
            if on.is_empty() { continue; }
            let mut prims: Vec<Prim> = on.iter().map(|&i| {
                let y = face(i);
                let (a, b) = (corner(z, i) - y * 0.16 - c0, corner(z, i + 1) - y * 0.16 - c0);
                Prim::new(Form::Box, v((b - a).len() * 0.5 - 0.03, 0.11, 0.1)).at((a + b) * 0.5, Q::axes(y.cross(Z), y, Z))
            }).collect();
            // legs down to the strong hull, out of the way of whoever crawls through
            let mut feet = vec![];
            for &i in &on {
                if i % 2 == 0 && on.len() > 2 { continue; }
                let y = face(i);
                let from = c0 + y * (wide(z) - 0.28);
                if let Some((on, p)) = inward(t, &near, from, -y) {
                    let l = (from - p).len();
                    if l > 0.1 && skins.contains(&on) { prims.push(Prim::new(Form::Box, v(0.09, l * 0.5 - 0.008, 0.09)).at((from + p) * 0.5 - c0, Q::axes(y.cross(Z), y, Z))); feet.push((on, p, y)); }
                }
            }
            let r = t.b.part("Casing rib", Style::Beam, Bay::Press, Mat::Steel, k.grey, prims, c0, QI);
            for (on, p, y) in feet { t.b.join_as(r, on, p + y.cross(Z) * 0.4 + y * 0.1, Kind::Weld, Line::None); }
            *slot = Some(r);
        }
        for q in 0..4 { let e = (q + 1) % 4; if let (Some(a), Some(b), true) = (four[q], four[e], need(q * 4 + 3) && need(e * 4)) { let p = corner(z, e * 4); t.b.join_as(a, b, c0 + (p - c0) * 0.97, Kind::Weld, Line::None); } }
        ribs.push(four);
    }
    for (n, w) in at.windows(2).enumerate() { for i in 0..SIDES {
        let (z0, z1) = (w[0], w[1]);
        if open(z0, z1, i, &keels) { continue; }
        t.enter(sec(t, (z0 + z1) * 0.5));
        // dark above, black below, and a pale band a little under the middle. Each age of the ship has its own paint
        let high = face(i).y;
        let band = i == 15 || i == 9;
        let own = if z0 < -30.0 { k.night } else if z0 < 0.0 { k.black * 1.4 } else if z0 < 23.0 { k.grey } else if z0 < 65.0 { k.steel * 0.8 } else { k.stoke };
        let tint = if high < -0.5 { k.black } else if band && z0 < 65.0 { k.bone } else { own };
        let label = match (i, n) { (8, 5) | (0, 7) => "VIGIL OF THE", (0 | 8, 6) => "HUNDREDTH", (8, 7) | (0, 5) => "WINTER", _ => "" };
        let p = [corner(z0, i), corner(z0, i + 1), corner(z1, i + 1), corner(z1, i)];
        let q = t.b.panel(Skin { label, ..skin("Casing plate", tint).unwrap() }, p, face(i), 0.05, 0.02);
        t.b.label(q, label);
        t.b.parts[q].param[3] = 2.0;
        let (x, y, z) = { let r = t.b.parts[q].rot; (r.rot(X), r.rot(Y), r.rot(Z)) };
        for (e, r) in [(0usize, ribs[n]), (1, ribs[n + 1])] {
            let f = if e == 0 { (p[0] + p[1]) * 0.5 } else { (p[2] + p[3]) * 0.5 };
            let half = if e == 0 { (p[1] - p[0]).len() } else { (p[2] - p[3]).len() } * 0.5;
            t.b.seam(q, r[i / 4].unwrap(), f + z * (if e == 0 { 0.06 } else { -0.06 }) - y * 0.055, x, y, z, v((half - 0.12).clamp(0.12, 0.38), 0.15, 0.13), Kind::Weld, Line::None, false);
        }
    } }
    sail(t, k);
    fins(t, k);
    gap(t, k, &skins, &keels);
    lit(t, k, &skins);
}
/// The casing plate over a point, on the outside of it.
fn over(t: &Kit, p: V3) -> usize { (0..t.b.parts.len()).filter(|&i| t.b.parts[i].name == "Casing plate").min_by(|&a, &b| t.b.parts[a].sdf(p).0.total_cmp(&t.b.parts[b].sdf(p).0)).unwrap() }
/// The top of the chapel stands out of the round hull like the sail of a submarine. A round nose and a long tail lead the grit past it.
fn sail(t: &mut Kit, k: &Ink) {
    for (z, e, long) in [(-24.0f32, -1.0f32, 5.0f32), (0.0, 1.0, 8.0)] {
        t.enter(if e < 0.0 { 14 } else { 19 });
        let (y1, w, z) = (20.4f32, 6.4f32, z + e * 0.5);
        // half an oval in six flat pieces, seen from above
        let at = |n: usize| { let a = (n as f32 / 6.0 - 0.5) * std::f32::consts::PI; v(w * a.sin(), 0.0, z + e * long * a.cos()) };
        let (mut last, mut sides): (Option<usize>, Vec<usize>) = (None, vec![]);
        for n in 0..6 {
            let (a, b) = (at(n), at(n + 1));
            let m = (a + b) * 0.5;
            let out = (b - a).cross(Y).norm();
            let out = if out.dot(m - v(0.0, 0.0, z)) < 0.0 { -out } else { out };
            // it stands on the casing, just clear of the highest point under it
            let on = over(t, v(m.x, 16.0, m.z));
            let y0 = [a, b, a - out * 0.1, b - out * 0.1].iter().map(|p| { let mut y = 19.0f32; while y > 12.0 && t.b.parts[over(t, v(p.x, y, p.z))].sdf(v(p.x, y, p.z)).0 > 0.015 { y -= 0.02; } y }).fold(0.0, f32::max);
            let q = t.b.panel(skin("Sail fairing", if n % 5 == 0 { k.black * 1.4 } else { k.patina }).unwrap(), [a + Y * y0, b + Y * y0, b * 0.92 + v(0.0, y1, (b.z - b.z * 0.92) - e * 0.4 * (n + 1 != 6 && n + 1 != 0) as i32 as f32), a * 0.92 + v(0.0, y1, (a.z - a.z * 0.92) - e * 0.4 * (n != 0) as i32 as f32)], out, 0.06, 0.03);
            t.b.parts[q].param[3] = 2.0;
            t.b.join(q, on, v(m.x, y0, m.z) + out * 0.5);
            if let Some(l) = last { t.b.join(q, l, v(a.x, (y0 + y1) * 0.5, a.z) + out * 0.4); }
            last = Some(q);
            sides.push(q);
        }
        // its top, with an open well in the middle for a lookout to stand in
        for n in [0, 2] {
            let up = |m: usize| { let p = at(m); v(p.x * 0.92, y1 + 0.08, p.z - e * if m == 0 || m == 6 { 0.0 } else { 0.4 }) };
            let (a, b) = if n < 2 { (up(n + 1), up(5 - n)) } else { let p = up(3); (p - X * 0.3, p + X * 0.3) };
            let q = t.b.panel(skin("Sail top", k.patina).unwrap(), [up(n), up(6 - n), b, a], Y, 0.05, 0.03);
            t.b.parts[q].param[3] = 2.0;
            for (s, w) in [(n, up(n) + a), (5 - n, up(6 - n) + b)] { t.b.join(q, sides[s], w * 0.5 + Y * 0.3); }
        }
    }
}
/// Four fins at the tail. They turn a wake of dust aside, and carry the heat of the stokers' deck out to the cold.
fn fins(t: &mut Kit, k: &Ink) {
    t.enter(35);
    for i in [2usize, 6, 10, 14] {
        let z = 99.8f32;
        let y = face(i);
        let on = over(t, v(0.0, MID, z) + y * wide(z));
        let out = wide(z) + 0.5;
        let c = v(0.0, MID, z) + y * out;
        let x = y.cross(Z);
        let foot = t.b.part("Fin root", Style::Pylon, Bay::Press, Mat::Steel, k.grey, vec![Prim::new(Form::Box, v(0.35, 0.16, 3.2))], c - y * 0.02, Q::axes(x, y, x.cross(y)));
        for e in [-1.0f32, 1.0] { t.b.join(foot, on, c + x * (e * 0.8) - y * 0.3); }
        let f = t.b.part("Stern fin", Style::Radiator, Bay::Workshop, Mat::Steel, k.bone, vec![Prim::new(Form::Box, v(3.4, 0.1, 3.0))], c + y * (0.16 + 3.42), Q::axes(y, -x, y.cross(-x)));
        for e in [-1.0f32, 1.0] { t.b.join(f, foot, c + y * 0.2 + x * (e * 0.6)); }
    }
}

/// What lies between the hulls.
fn gap(t: &mut Kit, k: &Ink, skins: &[usize], keels: &[f32]) {
    let sec = |t: &Kit, z: f32| ((z - t.z0) / SEG).clamp(0.0, t.segs as f32 - 1.0) as usize;
    for z in (0..6).map(|n| t_z(2 + n * 2) + 6.6).chain([29.4, 41.4, 53.4, 77.4]) {
        t.enter(sec(t, z));
        let near: Vec<usize> = skins.iter().copied().filter(|&i| (t.b.parts[i].pos.z - z).abs() < 13.0).collect();
        // on the strong hull at an angle: a thing that lies along the ship on two feet
        let lie = |t: &mut Kit, i: f32, name: &'static str, l: (Style, Bay, Mat, V3), r: f32, half: f32, row: usize| {
            let a = i * std::f32::consts::TAU / SIDES as f32;
            let y = v(a.cos(), a.sin(), 0.0);
            let x = y.cross(Z);
            let mut feet = vec![];
            let mut lift = 0.0f32;
            for e in [-1.0f32, 1.0] { let from = v(0.0, MID, z + e * half * 0.6) + y * (wide(z) - 0.4); let (on, p) = inward(t, &near, from, -y)?; feet.push((on, p)); lift = lift.max((p - v(0.0, MID, p.z)).dot(y)); }
            let c = v(0.0, MID, z) + y * (lift + 0.14 + r);
            if lift + 0.14 + r * 2.0 > wide(z) - 0.42 { return None; }
            let mut prims: Vec<Prim> = (0..row).map(|m| Prim::new(Form::Cone(r, r), v(r, r, half)).at(x * ((m as f32 - (row as f32 - 1.0) * 0.5) * r * 2.12), QI)).collect();
            for (_, p) in &feet {
                let foot = (c - *p).dot(y) - r * 0.6;
                prims.push(Prim::new(Form::Box, v(r * row as f32 * 0.8, foot * 0.5 - 0.006, 0.09)).at(*p + y * (foot * 0.5) - c, Q::axes(x, y, x.cross(y))));
            }
            let e = (x * (r * row as f32 * 1.06)).abs() + (y * r).abs() + Z * half;
            if !super::passage::free(t, c, e) { return None; }
            let q = t.b.part(name, l.0, l.1, l.2, l.3, prims, c, QI);
            for (on, p) in feet { t.b.join(q, on, p + x * (r * row as f32 + 0.3)); }
            Some(q)
        };
        let keel = keels.iter().any(|&a| (a - z).abs() < 9.0);
        let tank = (Style::Tank, Bay::Workshop, Mat::Steel, k.bone);
        let bottle = (Style::Tank, Bay::Vault, Mat::Steel, k.steel);
        for (i, name, l, r, half, row) in [(13.6f32, "Ballast tank", tank, 0.85f32, 4.2f32, 1usize), (10.4, "Ballast tank", tank, 0.85, 4.2, 1), (15.4, "Air bottles", bottle, 0.24, 1.3, 4), (8.6, "Air bottles", bottle, 0.24, 1.3, 4), (0.0, "Trim pipe", (Style::Pipe, Bay::Workshop, Mat::Steel, k.patina), 0.16, 5.3, 2), (7.4, "Trim pipe", (Style::Pipe, Bay::Workshop, Mat::Steel, k.ochre), 0.16, 5.3, 2)] {
            if keel && (i - 12.0).abs() < 1.0 { continue; }
            lie(t, i, name, l, r, half, row);
        }
    }
}

/// A caged lamp on the strong hull every twelve metres down both sides of the gap, so that one can find the way round in it.
fn lit(t: &mut Kit, k: &Ink, skins: &[usize]) {
    let at = stations();
    for (n, w) in at.windows(2).enumerate() {
        let z = if (w[1] - w[0]) > 8.0 { w[0] + 3.6 } else { continue };
        for s in [-1.0f32, 1.0] {
            t.enter(((z - t.z0) / SEG).clamp(0.0, t.segs as f32 - 1.0) as usize);
            let near: Vec<usize> = skins.iter().copied().filter(|&i| (t.b.parts[i].pos.z - z).abs() < 8.0).collect();
            let y = if n % 2 == 0 { 1.6f32 } else { 2.6 };
            let Some((on, p)) = inward(t, &near, v(s * (wide(z) - 0.9), y, z), v(-s, 0.0, 0.0)) else { continue };
            let out = t.b.parts[on].sdf(p + v(s * 0.1, 0.0, 0.0)).1;
            let c = p + out * 0.14;
            if !super::passage::free(t, c + v(s * 0.1, 0.0, 0.0), v(0.12, 0.3, 0.3)) { continue; }
            let up = Z.cross(out) * Z.cross(out).y.signum();
            let q = t.b.part("Gap lamp", Style::Mast, Bay::Vault, Mat::Copper, k.ochre, vec![Prim::new(Form::Box, v(0.16, 0.11, 0.12))], c, Q::axes(Z, out, Z.cross(out)));
            t.b.join(q, on, p + up * 0.35 + out * 0.05);
            let far = wide(z) + 0.2;
            let (a, b) = (p.x.abs().min(far - 0.5), far);
            let (lo, hi) = if s > 0.0 { (v(a, -8.0, z - 8.0), v(b, 9.0, z + 8.0)) } else { (v(-b, -8.0, z - 8.0), v(-a, 9.0, z + 8.0)) };
            t.b.lamp(q, c + out * 0.16, out, v(1.0, 0.7, 0.4) * 5.0, lo, hi);
        }
    }
}
