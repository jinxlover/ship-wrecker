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
    const P: [(f32, f32); 9] = [(-134.0, 2.2), (-131.5, 5.4), (-126.0, 8.7), (-117.4, 11.4), (-105.4, 13.4), (-93.4, 14.5), (-81.4, 14.8), (-45.0, 15.0), (-24.0, 16.0)];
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

/// What is left out: the long slot in front of the windows, the places where the yard holds the keel, and what the yard took off.
fn open(z0: f32, z1: f32, i: usize, keels: &[f32]) -> bool {
    let over = |a: f32, b: f32| z0 < b - 0.1 && z1 > a + 0.1;
    // the berths and the long table look out to starboard
    i == 1 && z0 > -94.0 || i == 12 && keels.iter().any(|&k| over(k - 1.0, k + 1.0))
        || i == 7 && over(-101.0, -97.0) || i == 6 && over(-70.0, -68.0) || i == 10 && over(-35.0, -33.0)
}

pub(super) fn raise(t: &mut Kit, k: &Ink) {
    // ribs stand just aft of the frames of the strong hull, on whole plates
    let at: Vec<f32> = [-133.4f32, -131.0, -126.0].into_iter().chain((0..8).map(|n| t_z(n * 2) + 0.6)).collect();
    let keels: Vec<f32> = t.b.parts.iter().filter(|p| p.anchor).map(|p| p.pos.z).collect();
    let skins = t.skins.clone();
    let sec = |t: &Kit, z: f32| ((z - t.z0) / SEG).clamp(0.0, t.segs as f32 - 1.0) as usize;
    let mut ribs: Vec<[usize; 4]> = vec![];
    for &z in &at {
        t.enter(sec(t, z));
        let near: Vec<usize> = skins.iter().copied().filter(|&i| (t.b.parts[i].pos.z - z).abs() < 8.0).collect();
        let c0 = v(0.0, MID, z);
        let mut four = [0; 4];
        for (q, slot) in four.iter_mut().enumerate() {
            let mut prims: Vec<Prim> = (0..4).map(|n| {
                let i = q * 4 + n;
                let y = face(i);
                let (a, b) = (corner(z, i) - y * 0.16 - c0, corner(z, i + 1) - y * 0.16 - c0);
                Prim::new(Form::Box, v((b - a).len() * 0.5 - 0.03, 0.11, 0.1)).at((a + b) * 0.5, Q::axes(y.cross(Z), y, Z))
            }).collect();
            // legs down to the strong hull, out of the way of whoever crawls through
            let mut feet = vec![];
            for n in [1usize, 3] {
                let y = face(q * 4 + n);
                let from = c0 + y * (wide(z) - 0.28);
                if let Some((on, p)) = inward(t, &near, from, -y) {
                    let l = (from - p).len();
                    if l > 0.1 { prims.push(Prim::new(Form::Box, v(0.09, l * 0.5 - 0.008, 0.09)).at((from + p) * 0.5 - c0, Q::axes(y.cross(Z), y, Z))); feet.push((on, p, y)); }
                }
            }
            let r = t.b.part("Casing rib", Style::Beam, Bay::Press, Mat::Steel, k.grey, prims, c0, QI);
            for (on, p, y) in feet { t.b.join_as(r, on, p + y.cross(Z) * 0.4 + y * 0.1, Kind::Weld, Line::None); }
            *slot = r;
        }
        for q in 0..4 { let e = (q + 1) % 4; let p = corner(z, e * 4); t.b.join_as(four[q], four[e], c0 + (p - c0) * 0.97, Kind::Weld, Line::None); }
        ribs.push(four);
    }
    for (n, w) in at.windows(2).enumerate() { for i in 0..SIDES {
        let (z0, z1) = (w[0], w[1]);
        if open(z0, z1, i, &keels) { continue; }
        t.enter(sec(t, (z0 + z1) * 0.5));
        // dark above, black below, and a pale band with her name on it a little under the middle
        let high = face(i).y;
        let tint = if high > 0.3 { k.night } else if high < -0.5 { k.black } else if i == 15 || i == 9 { k.bone } else { k.night };
        let label = match (i, n) { (8, 5) | (0, 7) => "VIGIL OF THE", (0 | 8, 6) => "HUNDREDTH", (8, 7) | (0, 5) => "WINTER", _ => "" };
        let p = [corner(z0, i), corner(z0, i + 1), corner(z1, i + 1), corner(z1, i)];
        let q = t.b.panel(Skin { label, ..skin("Casing plate", tint).unwrap() }, p, face(i), 0.05, 0.02);
        t.b.label(q, label);
        t.b.parts[q].param[3] = 2.0;
        let (x, y, z) = { let r = t.b.parts[q].rot; (r.rot(X), r.rot(Y), r.rot(Z)) };
        for (e, r) in [(0usize, ribs[n]), (1, ribs[n + 1])] {
            let f = if e == 0 { (p[0] + p[1]) * 0.5 } else { (p[2] + p[3]) * 0.5 };
            let half = if e == 0 { (p[1] - p[0]).len() } else { (p[2] - p[3]).len() } * 0.5;
            t.b.seam(q, r[i / 4], f + z * (if e == 0 { 0.06 } else { -0.06 }) - y * 0.055, x, y, z, v((half - 0.12).clamp(0.12, 0.38), 0.15, 0.13), Kind::Weld, Line::None, false);
        }
    } }
    gap(t, k, &skins, &keels);
}

/// What lies between the hulls.
fn gap(t: &mut Kit, k: &Ink, skins: &[usize], keels: &[f32]) {
    let sec = |t: &Kit, z: f32| ((z - t.z0) / SEG).clamp(0.0, t.segs as f32 - 1.0) as usize;
    for n in 0..6 {
        let z = t_z(2 + n * 2) + 6.6;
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
