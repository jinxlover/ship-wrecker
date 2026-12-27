//! What gives each section of the Vigil an outline of its own: a mast and two lookouts at the bow, cabins built out over the
//! side, houses and tanks on the roof, buttresses and a crown of flues on the nave, ribs and jibs on the boat hall, slag
//! hoppers under the stokers.
use super::kit::*;
use super::vigil::{c2, t_z, Ink};
use super::super::*;

type Look = (Style, Bay, Mat, V3);
fn of(k: V3) -> Look { (Style::Pylon, Bay::Press, Mat::Paint, k) }
fn seg(t: &Kit, z: f32) -> usize { ((z - t.z0) / SEG).clamp(0.0, t.segs as f32 - 1.0) as usize }
fn top(t: &Kit, z: f32) -> f32 { let b = t.bar(seg(t, z)); b.cy + b.hh }
fn low(t: &Kit, z: f32) -> f32 { let b = t.bar(seg(t, z)); b.cy - b.hh }

/// A box flat against an upright side, held at its top and its foot. `h` is half of how far it stands out, its height and its length.
fn side(t: &mut Kit, name: &'static str, l: Look, s: f32, y: f32, z: f32, h: V3) -> usize {
    let n = seg(t, z);
    t.enter(n);
    let hw = t.bar(n).wide(y);
    let q = t.b.bx(name, l.0, l.1, l.2, l.3, v(s * (hw + 0.012 + h.x), y, z), h);
    let far = (h.z - 0.5).max(0.0);
    for (e, d) in [(1.0f32, far), (-1.0, -far)] {
        let at = v(s * (hw + 0.1), y + e * (h.y + 0.4), z + d);
        let p = t.plate(v(s * hw, y + e * h.y, z + d));
        t.b.join(q, p, at);
    }
    q
}
/// A thing standing on the roof, or hanging under the floor when `down` is set.
fn stand(t: &mut Kit, name: &'static str, l: Look, x: f32, z: f32, h: V3, down: bool) -> usize {
    let n = seg(t, z);
    t.enter(n);
    let (y, e) = if down { (low(t, z), -1.0) } else { (top(t, z), 1.0) };
    let q = t.b.bx(name, l.0, l.1, l.2, l.3, v(x, y + e * (h.y + 0.012), z), h);
    for s in [-1.0f32, 1.0] {
        let d = s * (h.z - 0.4).max(0.0);
        let p = t.plate(v(x + s * h.x, y, z + d));
        t.b.join(q, p, v(x + s * (h.x + 0.4), y + e * 0.1, z + d));
    }
    q
}

pub(super) fn raise(t: &mut Kit, k: &Ink, story: u8) {
    water(t, k);
    nave(t, k, story);
    hall(t, k);
    stokers(t, k);
}

/// Water for the berths, in tanks on the roof of the strong hull, under the casing.
fn water(t: &mut Kit, k: &Ink) {
    for (x, z) in [(3.4f32, -73.0f32), (-3.4, -61.0), (3.4, -57.0), (-3.4, -47.0)] {
        t.enter(seg(t, z));
        let y = top(t, z);
        let sd: Vec<usize> = [-1.7f32, 1.7].iter().map(|d| stand(t, "Tank saddle", (Style::Pylon, Bay::Press, Mat::Steel, k.grey), x, z + d, v(0.8, 0.2, 0.3), false)).collect();
        let c = y + 0.43 + 1.0;
        let q = t.b.rod("Water tank", Style::Tank, Bay::Workshop, Mat::Steel, k.bone, v(x, c, z - 3.1), v(x, c, z + 3.1), 1.0, 1.0);
        for (n, &s) in sd.iter().enumerate() { t.b.join(q, s, v(x + 0.9, y + 0.6, z + [-1.7, 1.7][n])); }
    }
}
/// The nave: buttresses down both sides, a ridge of glass, and eight flues for the ember's heat that lean out like a crown.
fn nave(t: &mut Kit, k: &Ink, story: u8) {
    for z in [-21.0f32, -18.0, -12.0, -6.0, -3.0] { for s in [-1.0f32, 1.0] {
        if z == -3.0 || z == -21.0 { continue; }
        t.enter(seg(t, z));
        let b = |x: f32, y: f32, hx: f32, hy: f32| Prim::new(Form::Box, v(hx, hy, 0.32)).at(v(s * x, y, 0.0), QI);
        let q = t.b.part("Buttress", Style::Pylon, Bay::Press, Mat::Steel, k.patina, vec![b(0.0, -2.6, 1.3, 2.0), b(-0.35, 1.4, 0.95, 2.0), b(-0.7, 5.2, 0.6, 1.8)], v(s * (13.515 + 1.3), 0.2, z), QI);
        for (y, d) in [(-3.2f32, -0.5f32), (2.0, 0.5), (4.2, -0.5)] { let p = t.plate(v(s * 13.5, y, z + d * 2.0)); t.b.join(q, p, v(s * 13.6, y, z + d * 1.4)); }
    } }
    for z in [-21.0f32, -15.0, -9.0, -3.0] {
        stand(t, "Ridge light", (Style::Glass, Bay::Vault, Mat::Glass, c(0xffd9a0)), 0.0, z, v(1.3, 0.75, 2.5), false);
    }
    for s in [-1.0f32, 1.0] { for (n, z) in [-20.7f32, -15.0, -9.0, -3.3].into_iter().enumerate() {
        t.enter(seg(t, z));
        let h = [8.0f32, 12.5, 12.5, 8.0][n];
        let (x, w) = (s * 9.4, 0.95f32);
        let on = t.plate(v(x, 16.9, z));
        // the shoulders slope, so the foot is cut in steps
        let skin = |x: f32, z: f32| { let mut y = 24.0f32; while y > 8.0 && t.b.parts[on].sdf(v(x, y, z)).0 > 0.02 { y -= 0.02; } y };
        let n = 6;
        let lows: Vec<f32> = (0..n).map(|i| { let a = |k: usize| x - w + 2.0 * w * k as f32 / n as f32; [(a(i), z - w), (a(i + 1), z - w), (a(i), z + w), (a(i + 1), z + w), ((a(i) + a(i + 1)) * 0.5, z)].iter().map(|p| skin(p.0, p.1)).fold(0.0, f32::max) }).collect();
        let top = lows.iter().copied().fold(0.0, f32::max) + 0.5;
        let half = (top - lows.iter().copied().fold(99.0, f32::min)) * 0.5;
        let at = v(x, top - half, z);
        let steps = lows.iter().enumerate().map(|(i, l)| Prim::new(Form::Box, v(w / n as f32, (top - l) * 0.5, w)).at(v(-w + w / n as f32 * (2 * i + 1) as f32, (top + l) * 0.5 - at.y, 0.0), QI)).collect();
        let mid = skin(x, z) + 0.3;
        let foot = t.b.part("Flue foot", Style::Pylon, Bay::Press, Mat::Paint, k.black, steps, at, QI);
        for e in [-1.0f32, 1.0] { t.b.join(foot, on, v(x, mid, z + e * (w + 0.5))); }
        let d = v(s * 0.24, 1.0, 0.0).norm();
        // it leans, so it starts clear of the foot by its own slope
        let a = v(x, top + 0.2, z);
        let f = t.b.rod("Flue", Style::Pipe, Bay::Workshop, Mat::Copper, k.patina, a, a + d * h, 0.78, 0.62);
        for e in [-1.0f32, 1.0] { t.b.join(f, foot, v(x, top + 0.2, z + e * 1.1)); }
        // the brass caps, unless they went into the hearth
        if story != 2 {
            let ring = |r0: f32, r1: f32, a: f32, b: f32| Prim::new(Form::Cone(r0, r1), v(r0.max(r1), r0.max(r1), (b - a) * 0.5)).at(v(0.0, 0.0, (a + b) * 0.5), QI);
            let c = t.b.part("Flue cap", Style::Bell, Bay::Vault, Mat::Copper, c2(0xd9a441), vec![ring(0.5, 0.5, 0.0, 0.5), ring(1.05, 0.85, 0.5, 0.75), ring(0.85, 0.12, 0.75, 1.5)], a + d * (h + 0.012), Q::frame(d, Z));
            t.b.join(c, f, a + d * h + Z * 0.9);
        }
    } }
}

/// The boat hall: ribs on its blind side, a hood over the mouth and two jibs to lift boats by.
fn hall(t: &mut Kit, k: &Ink) {
    for n in 0..8 {
        let z = t_z(23) + n as f32 * 6.0;
        let z = z.clamp(t_z(23) + 0.9, t_z(30) - 0.9);
        let q = side(t, "Hall rib", (Style::Beam, Bay::Press, Mat::Paint, k.steel), -1.0, 0.0, z, v(0.45, 8.2, 0.22));
        let _ = q;
    }
    for n in 0..5 {
        let z = t_z(24) + 3.0 + n as f32 * 6.0;
        t.enter(seg(t, z));
        let b = |x: f32, y: f32, dz: f32, h: V3| Prim::new(Form::Box, h).at(v(x, y, dz), QI);
        let q = t.b.part("Mouth hood", Style::Pylon, Bay::Press, Mat::Steel, k.steel, vec![b(0.0, 0.0, 0.0, v(1.5, 0.08, 2.94)), b(-0.75, 0.55, -1.8, v(0.75, 0.47, 0.1)), b(-0.75, 0.55, 1.8, v(0.75, 0.47, 0.1))], v(14.515 + 1.5, 5.0, z), QI);
        for e in [-1.0f32, 1.0] { let p = t.plate(v(14.5, 5.4, z + e * 2.3)); t.b.join(q, p, v(14.6, 5.5, z + e * 2.3)); }
    }
    for z in [39.0f32, 53.0] {
        t.enter(seg(t, z));
        let y = top(t, z) + 1.0;
        let Some(h) = (0..t.b.parts.len()).filter(|&i| t.b.parts[i].name == "Crane housing").min_by(|&a, &b| (t.b.parts[a].pos.z - z).abs().total_cmp(&(t.b.parts[b].pos.z - z).abs())) else { continue };
        let (a, b) = (v(10.86, y + 0.1, z), v(22.5, y + 3.4, z));
        let j = t.b.beam("Boat jib", Style::Truss, Bay::Press, Mat::Steel, k.ochre, a, b, 0.42, 0.5);
        for e in [-1.0f32, 1.0] { t.b.join(j, h, v(10.9, y + 0.2, z + e * 0.8)); }
        let hook = t.b.bx("Jib block", Style::Winch, Bay::Workshop, Mat::Steel, k.steel, v(21.6, y + 1.9, z), v(0.35, 0.5, 0.35));
        t.b.join(hook, j, v(21.6, y + 2.6, z + 0.5));
    }
}

/// A square funnel under the floor, wide at the top, in one piece with its neck.
fn hopper(t: &mut Kit, name: &'static str, tint: V3, x: f32, z: f32, w: f32, h: f32) {
    t.enter(seg(t, z));
    let y = low(t, z);
    let step = |n: usize| { let a = h / 3.0; Prim::new(Form::Box, v(w * (1.0 - n as f32 * 0.27), a * 0.5, w * (1.0 - n as f32 * 0.27))).at(v(0.0, h * 0.5 - (n as f32 + 0.5) * a, 0.0), QI) };
    let q = t.b.part(name, Style::Pylon, Bay::Workshop, Mat::Steel, tint, vec![step(0), step(1), step(2)], v(x, y - 0.012 - h * 0.5, z), QI);
    for s in [-1.0f32, 1.0] { let p = t.plate(v(x, y, z + s * w)); t.b.join(q, p, v(x, y - 0.1, z + s * (w + 0.4))); }
}

/// The stokers' deck: slag goes into hoppers under the floor, and what is still hot waits in boxes on the side.
fn stokers(t: &mut Kit, k: &Ink) {
    for (x, z) in [(-4.2f32, 75.0f32), (4.2, 75.0), (-4.2, 81.0), (4.2, 81.0), (-4.2, 87.0), (4.2, 87.0)] { hopper(t, "Slag hopper", k.black, x, z, 2.1, 2.7); }
    for (s, z) in [(-1.0f32, 90.0f32), (-1.0, 86.0)] { side(t, "Slag box", of(k.stoke * 0.8), s, -2.4, z, v(1.2, 1.7, 1.6)); }
}
