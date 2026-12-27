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
    bow(t, k);
    berths(t, k);
    table(t, k);
    nave(t, k, story);
    hall(t, k);
    stokers(t, k);
}

/// The bow watch: a sharp stem, a lattice mast with a platform, a cab on a beam to each side, and the anchors in their houses.
fn bow(t: &mut Kit, k: &Ink) {
    t.enter(0);
    let st = t.b.beam("Stem post", Style::Beam, Bay::Press, Mat::Paint, k.black, v(0.0, -2.6, -126.78), v(0.0, 8.8, -131.5), 0.35, 0.45);
    let p = t.plate(v(0.4, -2.4, -126.2));
    t.b.join(st, p, v(1.0, -2.4, -126.8));
    let z = t_z(2) + 3.0;
    let y = top(t, z);
    let foot = stand(t, "Mast foot", of(k.steel), 0.0, z, v(1.3, 0.35, 1.3), false);
    let a = y + 0.73;
    let mast = t.b.beam("Signal mast", Style::Truss, Bay::Press, Mat::Steel, k.steel, v(0.0, a, z), v(0.0, a + 19.0, z), 0.55, 0.55);
    for s in [-1.0f32, 1.0] { t.b.join(mast, foot, v(s * 1.0, a + 0.1, z)); }
    // the platform goes round the mast in four planks
    let pf = |x: f32, dz: f32, hx: f32, hz: f32| Prim::new(Form::Box, v(hx, 0.06, hz)).at(v(x, 0.0, dz), QI);
    let py = a + 11.0;
    let plat = t.b.part("Mast platform", Style::Deck, Bay::Press, Mat::Steel, k.steel, vec![pf(-1.12, 0.0, 0.54, 1.66), pf(1.12, 0.0, 0.54, 1.66), pf(0.0, -1.12, 0.57, 0.54), pf(0.0, 1.12, 0.57, 0.54)], v(0.0, py, z), QI);
    for s in [-1.0f32, 1.0] { t.b.join(plat, mast, v(s * 0.9, py + 0.3, z)); }
    for (x, dz, hx, hz) in [(0.0f32, -1.6f32, 1.6f32, 0.05f32), (0.0, 1.6, 1.6, 0.05), (-1.6, 0.0, 0.05, 1.5), (1.6, 0.0, 0.05, 1.5)] {
        let r = t.b.bx("Hand rail", Style::Rail, Bay::Press, Mat::Paint, k.steel, v(x, py + 0.53, z + dz), v(hx, 0.45, hz));
        t.b.join(r, plat, v(x * 1.3, py + 0.1, z + dz * 1.3));
    }
    for (h, w) in [(14.6f32, 5.2f32), (17.4, 3.4)] { for s in [-1.0f32, 1.0] {
        let arm = t.b.beam("Mast arm", Style::Truss, Bay::Press, Mat::Steel, k.steel, v(s * 0.57, a + h, z), v(s * w, a + h, z), 0.2, 0.2);
        t.b.join(arm, mast, v(s * 0.6, a + h + 0.5, z));
        let l = t.b.bx("Signal lamp", Style::Organ, Bay::Vault, Mat::Copper, k.gold, v(s * (w - 0.4), a + h - 0.66, z), v(0.32, 0.45, 0.32));
        t.b.join(l, arm, v(s * (w - 0.4) + 0.4, a + h - 0.2, z + 0.3));
    } }
    for (x, dz) in [(-2.6f32, 7.4f32), (2.6, 7.4), (-2.6, -8.4), (2.6, -8.4)] {
        let p = t.plate(v(x, y, z + dz));
        let (u, w) = (v(x, y + 0.1, z + dz), v(x.signum() * 0.4, a + 9.4, z + dz.signum() * 0.63));
        let r = t.b.rod("Mast stay", Style::Pipe, Bay::Press, Mat::Steel, k.grey, u, w, 0.06, 0.06);
        t.b.join(r, p, u + v(0.5, 0.0, 0.0));
        t.b.join(r, mast, w + v(x.signum() * 0.6, 0.0, 0.0));
    }
    // lookouts: a cab at the end of a beam, far enough out to see along the whole side
    let z = t_z(3) + 3.0;
    t.enter(3);
    for s in [-1.0f32, 1.0] {
        let hw = t.bar(3).wide(3.4);
        let p = t.plate(v(s * hw, 3.4, z));
        let b = t.b.part("Lookout beam", Style::Truss, Bay::Press, Mat::Steel, k.steel, vec![Prim::new(Form::Box, v(0.6, 0.6, 3.6))], v(s * (hw + 3.62), 3.4, z), Q::frame(X * s, Y));
        for e in [-1.0f32, 1.0] { t.b.join(b, p, v(s * (hw + 0.1), 3.4 + e * 1.0, z)); }
        let cab = t.b.bx("Lookout cab", Style::Pod, Bay::Workshop, Mat::Paint, k.night, v(s * (hw + 7.24 + 1.42), 3.6, z), v(1.4, 1.5, 1.7));
        for e in [-1.0f32, 1.0] { t.b.join(cab, b, v(s * (hw + 7.2), 3.4 + e * 0.9, z)); }
    }
    // the anchors hang in houses that stand out of the narrow bow like cheeks
    for s in [-1.0f32, 1.0] {
        let z = t_z(1) + 3.0;
        let h = side(t, "Anchor house", of(k.black), s, 0.4, z, v(1.1, 1.7, 2.6));
        let x = s * (t.bar(1).wide(0.4) + 1.12);
        let bx = |x: f32, y: f32, hx: f32, hy: f32, hz: f32| Prim::new(Form::Box, v(hx, hy, hz)).at(v(x, y, 0.0), QI);
        let a = t.b.part("Bow anchor", Style::Pylon, Bay::Press, Mat::Dark, k.grey, vec![bx(0.0, 0.0, 0.16, 1.0, 0.16), bx(0.0, -1.1, 0.2, 0.2, 1.1), bx(0.0, 0.7, 0.12, 0.12, 0.7)], v(x + s * 0.5, -2.32, z), QI);
        t.b.join(a, h, v(x + s * 0.9, -1.4, z));
    }
}

/// The berths: beds built out over the side where a family wanted one more, a wash house and water tanks on the roof.
fn berths(t: &mut Kit, k: &Ink) {
    let cab = |c: V3| (Style::Pod, Bay::Workshop, Mat::Wood, c);
    for (n, (s, y, z, l)) in [(1.0f32, -3.7f32, -81.0f32, 1.5f32), (1.0, -3.7, -75.0, 1.5), (1.0, 2.0, -87.0, 1.1), (1.0, -3.7, -57.0, 2.2), (1.0, -3.7, -45.0, 1.3),
        (-1.0, 5.3, -75.0, 1.5), (-1.0, 5.3, -57.0, 2.2), (-1.0, 1.8, -69.0, 1.2), (-1.0, -3.7, -69.0, 1.5), (-1.0, -3.7, -51.0, 1.5), (-1.0, 5.3, -45.0, 1.2)].into_iter().enumerate() {
        side(t, "Bay cabin", cab([k.bone, k.green, k.bone, k.oxide][n % 4]), s, y, z, v(0.8, 1.05, l));
    }
    // the wash house: four walls and a roof, with drying lines inside once
    let (x, z, w, l, h) = (-2.2f32, -63.0f32, 3.4f32, 4.4f32, 1.3f32);
    t.enter(8);
    let y = top(t, z);
    let wall = |t: &mut Kit, c: V3, h: V3, hint: V3| { let q = t.b.bx("Wash house wall", Style::Pylon, Bay::Press, Mat::Paint, k.green, c, h); let p = t.plate(v(hint.x, y, hint.z)); t.b.join(q, p, hint); q };
    let mut ws = vec![];
    for s in [-1.0f32, 1.0] {
        ws.push(wall(t, v(x + s * w, y + h + 0.012, z), v(0.08, h, l), v(x + s * (w + 0.4), y + 0.1, z + 1.0)));
        // the after wall leaves a doorway
        let half = if s > 0.0 { 1.2 } else { w - 0.1 };
        ws.push(wall(t, v(x + if s > 0.0 { w - 0.1 - half } else { 0.0 }, y + h + 0.012, z + s * (l - 0.08)), v(half, h, 0.08), v(x + 1.4, y + 0.1, z + s * (l + 0.4))));
    }
    let roof = t.b.bx("Wash house roof", Style::Deck, Bay::Press, Mat::Steel, k.patina, v(x, y + h * 2.0 + 0.09, z), v(w + 0.35, 0.06, l + 0.35));
    for (n, &q) in ws.iter().enumerate() { let c = t.b.parts[q].pos; t.b.join(roof, q, v(c.x + (c.x - x) * 0.2, y + h * 2.0 - 0.3, c.z + if n % 2 == 0 { 0.6 } else { (c.z - z) * 0.15 })); }
    // four water tanks in pairs, each pair at its own place
    for (x, z) in [(3.9f32, -73.0f32), (6.9, -69.6), (-6.4, -47.0), (0.6, -44.0)] {
        t.enter(seg(t, z));
        let sd: Vec<usize> = [-1.7f32, 1.7].iter().map(|d| stand(t, "Tank saddle", (Style::Pylon, Bay::Press, Mat::Steel, k.grey), x, z + d, v(0.9, 0.25, 0.3), false)).collect();
        let c = y + 0.53 + 1.3;
        let q = t.b.rod("Water tank", Style::Tank, Bay::Workshop, Mat::Steel, k.bone, v(x, c, z - 3.1), v(x, c, z + 3.1), 1.3, 1.3);
        for (n, &s) in sd.iter().enumerate() { t.b.join(q, s, v(x + 0.9, y + 0.7, z + [-1.7, 1.7][n])); }
    }
}

/// The long table: a terrace along the great windows, and grain hoppers under the store.
fn table(t: &mut Kit, k: &Ink) {
    let y = -0.6f32;
    for z in [-39.0f32, -33.0, -27.0] {
        let n = seg(t, z);
        t.enter(n);
        let hw = t.bar(n).wide(y);
        // a deck on two brackets, in one piece
        let b = |x: f32, y: f32, dz: f32, h: V3| Prim::new(Form::Box, h).at(v(x, y, dz), QI);
        let l = if z == -39.0 { 1.9 } else { 2.9 };
        let zc = if z == -39.0 { -37.9 } else { z };
        let d = t.b.part("Terrace deck", Style::Pylon, Bay::Press, Mat::Steel, k.steel, vec![b(0.0, 0.0, 0.0, v(1.3, 0.07, l)), b(-0.5, -0.67, -l * 0.6, v(0.8, 0.6, 0.1)), b(-0.5, -0.67, l * 0.6, v(0.8, 0.6, 0.1))], v(hw + 1.32, y, zc), QI);
        for e in [-1.0f32, 1.0] { let p = t.plate(v(hw, y - 0.8, zc + e * l * 0.6)); t.b.join(d, p, v(hw + 0.1, y - 0.8, zc + e * (l * 0.6 + 0.5))); }
        let r = t.b.bx("Terrace rail", Style::Rail, Bay::Press, Mat::Paint, k.steel, v(hw + 2.55, y + 0.53, zc), v(0.05, 0.45, l));
        for e in [-1.0f32, 1.0] { t.b.join(r, d, v(hw + 2.9, y + 0.1, zc + e * (l - 0.5))); }
    }
    for (x, z) in [(3.6f32, -33.0f32), (-3.6, -33.0), (3.6, -27.0), (-3.6, -27.0)] { hopper(t, "Grain hopper", k.bone, x, z, 1.9, 2.0); }
}
/// A square funnel under the floor, wide at the top, in one piece with its neck.
fn hopper(t: &mut Kit, name: &'static str, tint: V3, x: f32, z: f32, w: f32, h: f32) {
    t.enter(seg(t, z));
    let y = low(t, z);
    let step = |n: usize| { let a = h / 3.0; Prim::new(Form::Box, v(w * (1.0 - n as f32 * 0.27), a * 0.5, w * (1.0 - n as f32 * 0.27))).at(v(0.0, h * 0.5 - (n as f32 + 0.5) * a, 0.0), QI) };
    let q = t.b.part(name, Style::Pylon, Bay::Workshop, Mat::Steel, tint, vec![step(0), step(1), step(2)], v(x, y - 0.012 - h * 0.5, z), QI);
    for s in [-1.0f32, 1.0] { let p = t.plate(v(x, y, z + s * w)); t.b.join(q, p, v(x, y - 0.1, z + s * (w + 0.4))); }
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

/// The stokers' deck: slag falls into hoppers under the floor, and what is still hot waits in boxes on the side.
fn stokers(t: &mut Kit, k: &Ink) {
    for (x, z) in [(-4.2f32, 75.0f32), (4.2, 75.0), (-4.2, 81.0), (4.2, 81.0), (-4.2, 87.0), (4.2, 87.0)] { hopper(t, "Slag hopper", k.black, x, z, 2.1, 2.7); }
    for (s, z) in [(-1.0f32, 90.0f32), (-1.0, 86.0)] { side(t, "Slag box", of(k.stoke * 0.8), s, -2.4, z, v(1.2, 1.7, 1.6)); }
}
