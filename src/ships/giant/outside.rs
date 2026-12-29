//! What gives each section of the Vigil an outline of its own: a mast and two lookouts at the bow, cabins built out over the
//! side, houses and tanks on the roof, buttresses and a crown of flues on the nave, ribs and jibs on the boat hall, slag
//! hoppers under the stokers.
use super::kit::*;
use super::vigil::{c2, Ink};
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
    for z in [-21.0f32, -15.0, -9.0, -3.0] {
        stand(t, "Ridge light", (Style::Glass, Bay::Vault, Mat::Glass, c(0xffd9a0)), 0.0, z, v(1.3, 0.75, 2.5), false);
    }
    for s in [-1.0f32, 1.0] { for (n, z) in [-20.7f32, -15.0, -9.0, -3.3].into_iter().enumerate() {
        t.enter(seg(t, z));
        let h = [4.0f32, 7.5, 9.5, 5.0][n];
        let (x, w) = (s * 3.9, 0.62f32);
        let on = t.plate(v(x, 20.6, z));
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
        let d = v(s * 0.04, 1.0, 0.0).norm();
        // it leans, so it starts clear of the foot by its own slope
        let a = v(x, top + 0.035, z);
        let f = t.b.rod("Flue", Style::Pipe, Bay::Workshop, Mat::Copper, k.patina, a, a + d * h, 0.55, 0.5);
        for e in [-1.0f32, 1.0] { t.b.join(f, foot, v(x, top + 0.1, z + e * 0.7)); }
        // the brass caps, unless they went into the hearth
        if story != 2 {
            let ring = |r0: f32, r1: f32, a: f32, b: f32| Prim::new(Form::Cone(r0, r1), v(r0.max(r1), r0.max(r1), (b - a) * 0.5)).at(v(0.0, 0.0, (a + b) * 0.5), QI);
            let c = t.b.part("Flue cap", Style::Bell, Bay::Vault, Mat::Copper, c2(0xd9a441), vec![ring(0.5, 0.5, 0.0, 0.5), ring(0.8, 0.7, 0.5, 0.75), ring(0.7, 0.12, 0.75, 1.3)], a + d * (h + 0.012), Q::frame(d, Z));
            t.b.join(c, f, a + d * h + Z * 0.9);
        }
    } }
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
