//! Slow Quarry, a stone hauler: a tug pulling a wire kite with packs of cut stone strung down its spine.
use super::*;
use crate::rig::{board, Pack, Rig, Tie};

/// Outward direction at an angle in degrees, clockwise from the top.
fn dir(deg: f32) -> V3 { let a = deg.to_radians(); v(a.sin(), a.cos(), 0.0) }
fn at(d: V3, r: f32, z: f32) -> V3 { v(d.x * r, d.y * r, z) }
fn side(d: V3) -> V3 { v(d.y, -d.x, 0.0) }

/// The main stays: the side they pull and the tonnes on each.
pub const STAYS: [(f32, f32); 8] = [(-16.0, 9.0), (16.0, 5.0), (74.0, 7.0), (106.0, 10.0), (164.0, 4.0), (196.0, 6.0), (254.0, 10.0), (286.0, 7.0)];
pub const SLABS: [(f32, f32); 6] = [(30.0, 9.0), (90.0, 4.0), (150.0, 4.0), (210.0, 7.0), (270.0, 6.0), (330.0, 3.0)];
pub const DRUMS: [(f32, f32); 5] = [(60.0, 6.0), (120.0, 9.0), (180.0, 11.0), (240.0, 6.0), (300.0, 11.0)];
pub const KERBS: [(f32, f32); 4] = [(45.0, 3.0), (135.0, 3.0), (225.0, 3.0), (315.0, 3.0)];

/// The load is painted on every tag.
fn tag(t: f32) -> &'static str { ["", "1 T", "2 T", "3 T", "4 T", "5 T", "6 T", "7 T", "8 T", "9 T", "10 T", "11 T", "12 T"][t as usize] }

struct Site { rig: Rig }
impl Site {
    #[allow(clippy::too_many_arguments)]
    fn new(name: &'static str, slip: &'static str, cost: u32, frame: f32, share: f32, pivot: V3, arm: V3, u: V3, v: V3) -> Site {
        Site { rig: Rig { name, ties: vec![], held: vec![], stones: vec![], posts: vec![], lines: vec![], tilt: vec![], sway: vec![], bend: 0.035, pivot, arm, u, v, frame, share, cost, slip, state: Pack::Tight, shown: [0.0; 2] } }
    }
}

/// A squared frame with spokes to a collar on the spine. `n` flat sides, `r` out to the middle of each.
fn end_frame(b: &mut Builder, name: &'static str, tint: V3, n: usize, r: f32, first: f32, z: f32) -> usize {
    let (w, hz) = (0.17f32, 0.16f32);
    let half = (std::f32::consts::PI / n as f32).tan();
    let mut p = vec![];
    for i in 0..n {
        let d = dir(first + 360.0 / n as f32 * i as f32);
        p.push(Prim::new(Form::Box, v((r - w) * half + if n == 4 { w } else { 0.05 }, w, hz)).at(at(d, r - w, 0.0), Q::axes(side(d), d, side(d).cross(d))));
        // a spoke to every flat, or the pack could squeeze straight past the frame
        p.push(Prim::new(Form::Box, v(0.13, (r - 2.0 * w - 0.5) * 0.5 + 0.02, hz * 0.7)).at(at(d, (r - 2.0 * w + 0.5) * 0.5, 0.0), Q::axes(side(d), d, side(d).cross(d))));
    }
    for i in 0..4 { let d = dir(90.0 * i as f32); p.push(Prim::new(Form::Box, v(0.36, 0.08, hz * 1.3)).at(at(d, 0.59, 0.0), Q::axes(side(d), d, side(d).cross(d)))); }
    b.part(name, Style::Frame, Bay::Press, Mat::Paint, tint, p, v(0.0, 0.0, z), QI)
}
/// Four stones round the spine, each lying along the end of the next.
fn pinwheel(b: &mut Builder, name: &'static str, tint: V3, z: f32, hz: f32, flip: bool, wear: usize) -> Vec<usize> {
    let (s, r, m) = (0.52f32, 1.88f32, if flip { -1.0 } else { 1.0 });
    (0..4).map(|k| {
        let y = dir(90.0 * k as f32);
        let x = side(y);
        let shade = 0.88 + 0.06 * ((k * 3 + wear * 5) % 5) as f32;
        let i = b.part(name, Style::Stone, Bay::Vault, Mat::Stone, tint * shade, vec![Prim::new(Form::Box, v((r + s) * 0.5 - 0.012, (r - s) * 0.5 - 0.012, hz - 0.012))], y * ((r + s) * 0.5) + x * (m * (r - s) * 0.5) + Z * z, Q::axes(x, y, x.cross(y)));
        weigh(b, i);
        i
    }).collect()
}
/// Stone is by far the heaviest cargo in the yard.
fn weigh(b: &mut Builder, i: usize) { let p = &mut b.parts[i]; p.mass = p.prims.iter().map(|q| q.volume()).sum::<f32>() * 400.0; }

pub fn build(mut b: Builder) -> Ship {
    let (bottle, chalk, slate, ink, rust, steel, amber, copper) = (c(0x244638), c(0xc7c1ae), c(0x59636e), c(0x23272b), c(0x8a4524), c(0x8f959b), c(0xc08a2c), c(0x9a5f3a));
    let (lime, blue, pink, pale) = (c(0xb9ab8b), c(0x55606d), c(0xa77468), c(0xa9a79c));

    // ---- spine and hub: the yard holds the middle ----
    let tube = |b: &mut Builder, z0: f32, z1: f32| {
        let h = (z1 - z0) * 0.5;
        let p = vec![Prim::new(Form::Box, v(0.34, 0.34, h)), Prim::new(Form::Box, v(0.33, 0.45, 0.07)).at(v(0.0, 0.0, 0.07 - h), QI), Prim::new(Form::Box, v(0.33, 0.45, 0.07)).at(v(0.0, 0.0, h - 0.07), QI)];
        b.part("Spine", Style::Spine, Bay::Press, Mat::Paint, rust, p, v(0.0, 0.0, (z0 + z1) * 0.5), QI)
    };
    let (s0, s1, s2) = (tube(&mut b, -7.75, -1.42), tube(&mut b, -1.38, 7.38), tube(&mut b, 7.42, 15.45));
    b.parts[s1].anchor = true;
    let mut post_spine = vec![];
    for (p, q, z) in [(s0, s1, -1.4f32), (s1, s2, 7.4)] { post_spine.push([1.0f32, -1.0].map(|y| b.join(p, q, v(0.0, y * 0.9, z))).to_vec()); }
    let mut hp = vec![];
    for i in 0..4 { let d = dir(90.0 * i as f32); hp.push(Prim::new(Form::Box, v(if i % 2 == 0 { 0.95 } else { 0.52 }, 0.21, 0.6)).at(at(d, 0.74, 0.0), Q::axes(side(d), d, side(d).cross(d)))); }
    let hub = b.part("Spar hub", Style::Frame, Bay::Press, Mat::Paint, bottle, hp, ZERO, QI);
    let on_hub = [0.9f32, -0.9].map(|z| b.join(hub, s1, v(0.0, 0.8, z))).to_vec();

    // ---- tow ring and tail ring ----
    let ring = |b: &mut Builder, name: &'static str, z: f32, sp: usize| {
        let (n, r) = (8, 2.1f32);
        let mut p = vec![];
        for i in 0..n { let d = dir(45.0 * i as f32); p.push(Prim::new(Form::Box, v((r + 0.14) * (std::f32::consts::PI / 8.0).tan() - 0.02, 0.14, 0.2)).at(at(d, r, 0.0), Q::axes(side(d), d, side(d).cross(d)))); }
        for i in 0..4 { let d = dir(90.0 * i as f32); p.push(Prim::new(Form::Box, v(0.16, 0.72, 0.13)).at(at(d, 1.24, 0.0), Q::axes(side(d), d, side(d).cross(d)))); p.push(Prim::new(Form::Box, v(0.36, 0.08, 0.2)).at(at(d, 0.53, 0.0), Q::axes(side(d), d, side(d).cross(d)))); }
        let i = b.part(name, Style::Frame, Bay::Press, Mat::Paint, amber, p, v(0.0, 0.0, z), QI);
        let k = [b.join(i, sp, v(0.75, 0.75, z + 0.5)), b.join(i, sp, v(-0.75, -0.75, z + 0.5))].to_vec();
        (i, k)
    };
    let (zt, zr) = (-7.5f32, 15.2f32);
    let ((tow, tk), (tail, rk)) = (ring(&mut b, "Tow ring", zt, s0), ring(&mut b, "Tail ring", zr, s2));

    // ---- four raked spars ----
    let (zh, rh) = (-1.95f32, 8.42f32);
    let mut spars = vec![];
    let mut feet = vec![];
    for i in 0..4 {
        let d = dir(90.0 * i as f32);
        let (p, q) = (at(d, 1.0, -0.1), at(d, rh, zh));
        let (l, w) = ((q - p).len(), (q - p).norm());
        let t = side(d);
        let rot = Q::axes(t, w.cross(t), w);
        let mut pr = vec![Prim::new(Form::Box, v(0.17, 0.2, l * 0.5 - 0.1)).at(v(0.0, 0.0, -0.1), QI)];
        pr.push(Prim::new(Form::Box, v(0.42, 0.42, 0.1)).at(v(0.0, 0.0, 0.1 - l * 0.5), QI));
        pr.push(Prim::new(Form::Box, v(1.16, 0.16, 0.1)).at(v(0.0, 0.0, l * 0.5 - 0.1), QI));
        for x in [-1.0f32, 1.0] {
            // braces from the spar out to the cross-tree
            let (a, e) = (v(x * 0.16, 0.0, l * 0.5 - 1.35), v(x * 0.98, 0.0, l * 0.5 - 0.22));
            pr.push(Prim::new(Form::Box, v(0.06, 0.07, (e - a).len() * 0.5)).at((a + e) * 0.5, Q::frame(e - a, Y)));
        }
        let s = b.part("Spar", Style::Spar, Bay::Press, Mat::Paint, chalk, pr, (p + q) * 0.5, rot);
        b.label(s, "KEEP OUTSIDE THE WIRE");
        feet.push([b.join(s, hub, at(d, 1.0, -0.1) + t * 0.9), b.join(s, hub, at(d, 1.0, -0.1) - t * 0.9)].to_vec());
        let li = b.part("Spar light", Style::Gauge, Bay::Workshop, Mat::Dark, ink, vec![Prim::new(Form::Cone(0.12, 0.2), v(0.2, 0.2, 0.16))], at(d, rh - 0.55, zh + 0.5), Q::frame(v(0.0, 0.0, 1.0) - d * 0.5, X));
        b.join(li, s, at(d, rh - 0.4, zh + 0.9) + t * 0.5);
        spars.push((s, li));
    }

    // ---- main stays ----
    let mut stays = Site::new("spine", "Let the main stays go", 40, 5.5, 0.1, v(0.0, 0.0, 7.4), v(0.0, 0.0, 7.8), X, Y);
    for (k, &(a, load)) in STAYS.iter().enumerate() {
        let n = ((a + 45.0) / 90.0).floor() as usize % 4;
        let d = dir(90.0 * n as f32);
        let head = at(d, rh + 0.17, zh - 0.03) + side(d) * if k % 2 == 0 { -1.0 } else { 1.0 };
        let (fa, ta) = (at(dir(a), 2.34, zt), at(dir(a), 2.34, zr));
        let (f, g) = ((head - fa).norm(), (ta - head).norm());
        let mid = head.lerp(ta, 0.52);
        let rope = |b: &mut Builder, p: V3, q: V3| b.rod("Main stay", Style::Stay, Bay::Workshop, Mat::Steel, steel, p, q, 0.1, 0.1);
        let (x, y, z) = (rope(&mut b, fa + f * 0.05, head - f * 0.13), rope(&mut b, head + g * 0.13, mid - g * 0.02), rope(&mut b, mid + g * 0.02, ta - g * 0.05));
        for i in [x, y, z] { b.label(i, tag(load)); }
        b.parts[x].param = [load, 1.0, 0.0, 0.0]; b.parts[y].param = [load, 0.0, 0.0, 0.0]; b.parts[z].param = [load, 0.0, 1.0, 0.0];
        let (sp, o) = (spars[n].0, dir(a));
        let seams = vec![
            b.join(x, tow, at(o, 2.9, zt - 0.1)), b.join(x, sp, head - Z * 0.35 + d * 0.5), b.join(y, sp, head + Z * 0.35 + d * 0.5),
            b.join_as(y, z, mid + o * 0.5, Kind::Collar, Line::None), b.join(z, tail, at(o, 2.9, zr + 0.1)),
        ];
        stays.rig.ties.push(Tie { load, ang: a, parts: vec![x, y, z], seams, path: vec![fa, head, ta], on: true });
    }
    stays.rig.held = vec![s0, s2, hub, tow, tail];
    stays.rig.held.extend(spars.iter().map(|s| s.0));
    stays.rig.posts = post_spine;
    stays.rig.posts.extend(feet);
    stays.rig.posts.push(on_hub);
    stays.rig.posts.push(tk);
    stays.rig.posts.push(rk);

    // ---- course A: four long blocks on clips ----
    let blocks = pinwheel(&mut b, "Long block", lime, -4.1, 1.8, false, 0);
    for (k, &i) in blocks.iter().enumerate() { let d = dir(90.0 * k as f32); for z in [-6.05f32, -2.15] { b.join_as(i, s0, at(d, 0.55, z) + side(d) * 0.15, Kind::Latch, Line::None); } b.label(i, ["A1", "A2", "A3", "A4"][k]); }
    stays.rig.stones = blocks;

    // ---- course B: slabs ----
    let (z0, z1) = (2.2f32, 6.32f32);
    let fb = [end_frame(&mut b, "Slab frame", bottle, 4, 1.95, 0.0, z0 + 0.16), end_frame(&mut b, "Slab frame", bottle, 4, 1.95, 0.0, z1 - 0.16)];
    for (f, z) in [(fb[0], z0 - 0.3), (fb[1], z1 + 0.3)] { for s in [-1.0f32, 1.0] { b.join(f, s1, v(0.1 * s, 0.9 * s, z)); } }
    let th = (z1 - z0 - 0.64) / 6.0;
    let lay: Vec<Vec<usize>> = (0..3).map(|l| pinwheel(&mut b, "Stone slab", blue, z0 + 0.32 + th * (2.0 * l as f32 + 1.0), th, l % 2 == 1, l + 1)).collect();
    for k in 0..4 {
        let d = dir(90.0 * k as f32);
        // the seams sit on the outer faces, off the middle where the ties run
        let o = |z: f32, m: f32| at(d, 2.4, z) + side(d) * m;
        let z = |l: f32| z0 + 0.32 + th * 2.0 * l;
        b.join_as(lay[0][k], fb[0], o(z(0.0), 0.75), Kind::Latch, Line::None);
        b.join_as(lay[0][k], lay[1][k], o(z(1.0), -0.3 + 0.75 * (k % 2) as f32 * 0.0), Kind::Latch, Line::None);
        b.join_as(lay[1][k], lay[2][k], o(z(2.0), 0.3), Kind::Latch, Line::None);
        b.join_as(lay[2][k], fb[1], o(z(3.0), 0.75), Kind::Latch, Line::None);
    }
    let mut slabs = Site::new("slabs", "Let the slab pack open", 40, 5.0, 0.08, v(0.0, 0.0, z0), v(0.0, 0.0, z1 - z0), X, Y);
    let rod = |b: &mut Builder, site: &mut Site, name: &'static str, f: [usize; 2], a: f32, load: f32, p: V3, q: V3, out: V3| {
        let i = b.rod(name, Style::Tie, Bay::Workshop, Mat::Steel, steel, p, q, 0.075, 0.075);
        b.label(i, tag(load));
        b.parts[i].param = [load, 0.0, 0.0, 0.0];
        let w = (q - p).norm();
        let seams = vec![b.join(i, f[0], p + w * 0.16 + out * 0.6), b.join(i, f[1], q - w * 0.16 + out * 0.6)];
        site.rig.ties.push(Tie { load, ang: a, parts: vec![i], seams, path: vec![p, q], on: true });
    };
    for (a, load) in SLABS {
        let d = dir(a);
        let k = 2.03 / d.x.abs().max(d.y.abs());
        let out = if d.x.abs() > d.y.abs() { X * d.x.signum() } else { Y * d.y.signum() };
        rod(&mut b, &mut slabs, "Tie rod", fb, a, load, at(d, k, z0 - 0.12), at(d, k, z1 + 0.12), out);
    }
    slabs.rig.stones = lay.concat();
    slabs.rig.held = [slabs.rig.stones.clone(), fb.to_vec()].concat();
    slabs.rig.tilt = [vec![fb[1]], lay.concat(), slabs.rig.ties.iter().map(|t| t.parts[0]).collect()].concat();

    // ---- course C: drums, one tie long gone ----
    let (z0, z1) = (8.5f32, 12.9f32);
    let fc = [end_frame(&mut b, "Drum frame", bottle, 6, 2.02, 0.0, z0 + 0.16), end_frame(&mut b, "Drum frame", bottle, 6, 2.02, 0.0, z1 - 0.16)];
    for (f, z) in [(fc[0], z0 - 0.3), (fc[1], z1 + 0.3)] { for s in [-1.0f32, 1.0] { b.join(f, s2, v(0.1 * s, 0.9 * s, z)); } }
    let mut drums = Site::new("drums", "Let the drum pack open", 40, 7.0, 0.1, v(0.0, 0.0, z0), v(0.0, 0.0, z1 - z0), X, Y);
    for k in 0..6 {
        let d = dir(30.0 + 60.0 * k as f32);
        let i = b.rod("Stone drum", Style::Stone, Bay::Vault, Mat::Stone, pink * (0.9 + 0.05 * (k * 2 % 5) as f32), at(d, 1.4, z0 + 0.34), at(d, 1.4, z1 - 0.34), 0.67, 0.67);
        weigh(&mut b, i);
        for (f, z) in [(fc[0], z0 + 0.33), (fc[1], z1 - 0.33)] { b.join_as(i, f, at(d, 2.6, z), Kind::Latch, Line::None); }
        drums.rig.stones.push(i);
    }
    for (a, load) in DRUMS { let d = dir(a); rod(&mut b, &mut drums, "Tie rod", fc, a, load, at(d, 2.1, z0 - 0.12), at(d, 2.1, z1 + 0.12), d); }
    // the stub of the sixth
    let st = b.rod("Parted tie", Style::Tie, Bay::Workshop, Mat::Rust, rust, v(0.0, 2.1, z0 - 0.12), v(0.0, 2.1, z0 + 1.3), 0.075, 0.075);
    b.join(st, fc[0], v(0.0, 2.7, z0 + 0.16));
    drums.rig.held = [drums.rig.stones.clone(), fc.to_vec()].concat();
    drums.rig.tilt = [vec![fc[1]], drums.rig.stones.clone(), drums.rig.ties.iter().map(|t| t.parts[0]).collect()].concat();

    // ---- loading rail under the spine ----
    let rail = |b: &mut Builder, z0: f32, z1: f32| b.bx("Loading rail", Style::Beam, Bay::Press, Mat::Paint, ink, v(0.0, -2.75, (z0 + z1) * 0.5), v(0.2, 0.14, (z1 - z0) * 0.5));
    let (r0, r1) = (rail(&mut b, 0.0, 7.4), rail(&mut b, 7.44, 14.9));
    b.join(r0, r1, v(0.0, -3.2, 7.42));
    for (z, s, r) in [(1.35f32, s1, r0), (6.85, s1, r0), (7.95, s2, r1), (14.2, s2, r1)] {
        let h = b.bx("Rail hanger", Style::Beam, Bay::Press, Mat::Steel, slate, v(0.0, -1.47, z), v(0.09, 1.12, 0.13));
        b.join(h, s, v(0.5, -0.4, z));
        b.join(h, r, v(0.5, -2.55, z));
    }

    // ---- tug ----
    let o = chamfered(0.55, 0.5);
    let ts = [Station(-18.4, 1.15, 1.0, -0.1), Station(-16.5, 2.05, 1.85, 0.0), Station(-13.2, 2.2, 2.0, 0.0), Station(-9.7, 2.1, 1.9, 0.0)];
    let cabin = b.room("tug cabin", v(-2.05, -1.9, -18.3), v(2.05, 1.9, -13.28), 1.0);
    let mach = b.room("machine room", v(-2.05, -1.9, -13.12), v(2.05, 1.9, -9.8), 1.0);
    let (d1, d2) = ((-0.6f32, 0.7f32, -1.35f32, 0.85f32), (0.0f32, 0.72f32, -1.0f32, 1.1f32));
    let bow = b.bulkhead("Bow plate", ts[0], &o, 0.0, 0.16, bottle, None);
    let f1 = b.ring(ts[1], &o, 0.15, slate);
    let w2 = b.bulkhead("Bulkhead", ts[2], &o, 0.15, 0.14, chalk, Some(d1));
    let stern = b.bulkhead("Stern plate", ts[3], &o, 0.0, 0.18, bottle, Some(d2));
    b.parts[bow].rooms = [cabin, NOROOM];
    b.parts[w2].rooms = [cabin, mach];
    b.parts[stern].rooms = [mach, NOROOM];
    let sk = b.loft(&ts, &o, &[bow, f1, w2, stern], &[cabin, cabin, mach], |s, i| {
        let p = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });
        match (s, i) {
            (0, 7) | (0, 0) | (0, 6) => glazed("Cabin window"),
            (1, 1) | (1, 5) => skin("Side plate", bottle),
            (2, 1) | (2, 5) => skin("Side plate", chalk),
            (1, 0) | (1, 6) => p("Shoulder plate", bottle, "SLOW QUARRY"),
            (2, 7) => skin("Roof plate", bottle),
            (_, 7) => skin("Roof plate", chalk),
            (_, 3) => skin("Belly plate", ink),
            (_, 2) | (_, 4) => skin("Bilge plate", slate),
            (_, 1) | (_, 5) => skin("Side plate", bottle),
            _ => skin("Shoulder plate", bottle),
        }
    });
    b.door("Machine room door", w2, d1, 1.0, 1.0, [cabin, mach], amber);
    let sd = b.door("Tow door", stern, d2, 1.0, 1.0, [mach, NOROOM], amber);
    b.label(sd, "STAND CLEAR OF WIRE");
    let keel = [(-16.3f32, -13.3f32, f1, w2), (-13.1, -9.85, w2, stern)].map(|(z0, z1, p, q)| {
        let k = b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Paint, ink, v(0.0, -1.62, (z0 + z1) * 0.5), v(0.24, 0.14, (z1 - z0) * 0.5));
        b.join(k, p, v(0.9, -1.55, z0 + 0.6)); b.join(k, q, v(-0.9, -1.55, z1 - 0.6));
        let d = b.bx("Deck plate", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, -1.43, (z0 + z1) * 0.5), v(1.35, 0.045, (z1 - z0) * 0.5 - 0.02));
        b.join(d, p, v(1.1, -0.8, z0 + 0.6)); b.join(d, q, v(-1.1, -0.8, z1 - 0.6));
        d
    });
    // four legs hold the tug to the tow ring, wide enough to fly between
    for k in 0..4 {
        let d = dir(45.0 + 90.0 * k as f32);
        let l = b.beam("Tow leg", Style::Truss, Bay::Press, Mat::Paint, amber, at(d, 1.75, -9.58), at(d, 2.08, zt - 0.22), 0.16, 0.16);
        b.join(l, stern, at(d, 2.6, -9.5));
        b.join(l, tow, at(d, 2.7, zt - 0.4));
    }

    // ---- engines splayed ahead of the load, blast plates behind them ----
    let fl = c(0x7d2c20);
    let mut tanks = vec![];
    for k in 0..4 {
        let d = dir(45.0 + 90.0 * k as f32);
        let t = side(d);
        let out = (Z * 0.866 + d * 0.5).norm();
        let skn = sk[2][[0usize, 2, 4, 6][k]].unwrap();
        let arm = b.beam("Engine arm", Style::Pylon, Bay::Press, Mat::Paint, bottle, at(d, 2.32, -11.6), at(d, 3.72, -11.6), 0.2, 0.6);
        b.join(arm, skn, at(d, 2.3, -11.2) + t * 0.8);
        b.join(arm, skn, at(d, 2.3, -12.0) - t * 0.8);
        let m = at(d, 4.55, -11.6);
        let e = b.rod("Haul engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, m - out * 1.5, m + out * 1.3, 0.74, 0.74);
        b.join(e, arm, at(d, 3.7, -11.3) + t * 0.9);
        let bell = b.bell("Engine bell", m + out * 1.33, m + out * 2.9, 0.42, 0.88);
        b.join(bell, e, m + out * 1.4 + t * 1.2);
        // a plate stands between each flame and the stays
        let s = b.part("Blast plate", Style::Skin, Bay::Press, Mat::Steel, ink, vec![Prim::new(Form::Plate([-0.75, 0.75, -1.05, 1.05]), v(1.05, 0.06, 0.8))], at(d, 3.02, -8.6), Q::axes(t, (d - Z * 0.35).norm(), t.cross((d - Z * 0.35).norm())));
        let q = b.bx("Plate bracket", Style::Beam, Bay::Press, Mat::Steel, slate, at(d, 2.5, -8.75), v(0.1, 0.1, 0.1));
        b.parts[q].prims[0].half = v(0.12, 0.36, 0.12); b.parts[q].rot = Q::axes(t, d, t.cross(d)); b.parts[q].half = v(0.36, 0.36, 0.36);
        let leg = b.parts.iter().enumerate().filter(|(_, p)| p.name == "Tow leg").nth(k).unwrap().0;
        b.join(q, leg, at(d, 2.2, -8.75) + t * 0.6);
        b.join(q, s, at(d, 2.8, -8.6) + t * 0.6);
    }
    // tanks ride ahead of the engines, out of the exhaust
    for x in [-1.0f32, 1.0] {
        let k = b.rod("Fuel tank", Style::Tank, Bay::Workshop, Mat::Steel, fl, v(x * 3.05, 0.0, -17.3), v(x * 3.05, 0.0, -14.2), 0.72, 0.72);
        b.role(k, Role::Tank);
        let sd = sk[1][if x > 0.0 { 1 } else { 5 }].unwrap();
        for z in [-16.0f32, -14.8] { b.join(k, sd, v(x * 2.3, 0.9, z)); }
        tanks.push((k, x));
    }
    // ---- fuel: both tug tanks, the machine room main and the trim line to the tail ----
    let red = c(0xa03a24);
    let fv = |b: &mut Builder, p: V3, q: V3| { let i = b.rod("Fuel valve", Style::Valve, Bay::Workshop, Mat::Paint, red, p, q, 0.24, 0.24); b.role(i, Role::FuelValve); i };
    let mut mains = vec![];
    for &(k, x) in &tanks {
        let va = fv(&mut b, v(x * 3.05, 0.0, -14.16), v(x * 3.05, 0.0, -13.42));
        b.join_as(va, k, v(x * 3.4, 0.3, -14.1), Kind::Collar, Line::Fuel);
        let p = b.run("Fuel line", Role::FuelLine, &[v(x * 3.05, 0.0, -13.36), v(x * 3.05, 0.0, -13.0), v(x * 2.42, 0.0, -12.7), v(x * 2.42, 0.0, -9.2), v(x * 0.52, 0.0, -8.3)], 0.08, red);
        b.join_as(p, va, v(x * 3.4, 0.3, -13.4), Kind::Collar, Line::Fuel);
        b.join(p, sk[2][if x > 0.0 { 1 } else { 5 }].unwrap(), v(x * 2.6, 0.5, -11.4));
        mains.push(p);
    }
    // the trim line runs down the starboard side of the spine, through every pack
    let xl = 0.43f32;
    let man = b.run("Fuel line", Role::FuelLine, &[v(-xl, 0.0, -8.22), v(xl, 0.0, -8.22), v(xl, 0.0, -6.5)], 0.075, red);
    b.join_as(man, mains[0], v(-0.6, 0.4, -8.3), Kind::Collar, Line::Fuel);
    b.join_as(man, mains[1], v(0.6, 0.4, -8.3), Kind::Collar, Line::Fuel);
    let pg = b.bx("Purge pump", Style::Pump, Bay::Workshop, Mat::Paint, amber, v(0.0, 0.42, -8.05), v(0.22, 0.26, 0.3));
    b.role(pg, Role::Purge);
    b.join_as(pg, man, v(0.0, 0.1, -8.0), Kind::Collar, Line::Fuel);
    b.join(pg, tow, v(0.0, 0.75, -7.95));
    let mut trim = vec![man];
    let mut lines = vec![];
    for (z0, z1, s) in [(-6.44f32, -1.75f32, s0), (-1.69, 1.55, s1), (1.61, 7.0, s1), (7.06, 13.9, s2)] {
        let p = b.run("Trim line", Role::FuelLine, &[v(xl, 0.0, z0), v(xl, 0.0, z1)], 0.075, red);
        b.join_as(p, *trim.last().unwrap(), v(0.9, 0.0, z0 - 0.03), Kind::Collar, Line::Fuel);
        b.join(p, s, v(0.7, 0.4, z1 - 0.35));
        trim.push(p);
        lines.push(p);
    }
    stays.rig.lines = vec![lines[0]];
    slabs.rig.lines = vec![lines[2]];
    drums.rig.lines = vec![lines[3]];

    // ---- tail house ----
    let ho = chamfered(0.6, 0.55);
    let hs = [Station(16.4, 1.75, 1.55, 0.0), Station(20.0, 1.75, 1.55, 0.0)];
    let house = b.room("tail house", v(-1.68, -1.48, 16.5), v(1.68, 1.48, 19.9), 1.0);
    let hf = b.bulkhead("House front", hs[0], &ho, 0.0, 0.16, chalk, Some((0.0, 1.2, -0.25, 0.95)));
    let dh = (0.0f32, 0.72f32, -1.05f32, 0.95f32);
    let hb = b.bulkhead("House back", hs[1], &ho, 0.0, 0.16, chalk, Some(dh));
    b.parts[hf].rooms = [house, NOROOM];
    b.parts[hb].rooms = [house, NOROOM];
    let hk = b.loft(&hs, &ho, &[hf, hb], &[house], |_, i| {
        let p = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });
        match i {
            1 => p("Side plate", bottle, "RIGGERS"),
            5 => p("Side plate", bottle, "SQ-12"),
            3 => skin("Belly plate", ink),
            7 => skin("Roof plate", chalk),
            2 | 4 => skin("Bilge plate", slate),
            // panes that look up along the stays
            _ => glazed("Load window"),
        }
    })[0].clone();
    let win = b.part("Load window", Style::Glass, Bay::Vault, Mat::Glass, c(0xbfd9e6), vec![Prim::new(Form::Plate([-1.3, 1.3, -1.3, 1.3]), v(1.3, 0.045, 0.7))], v(0.0, 0.35, 16.27), Q::axes(X, -Z, Y));
    b.parts[win].rooms = [house, NOROOM];
    for x in [-1.0f32, 1.0] { let k = b.join(win, hf, v(x * 1.25, 0.35, 15.8)); b.joints[k].seal = true; }
    b.door("House door", hb, dh, 1.0, 1.0, [house, NOROOM], amber);
    let hd = b.bx("Deck plate", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, -1.2, 18.2), v(1.2, 0.045, 1.66));
    b.join(hd, hf, v(0.9, -0.7, 17.0)); b.join(hd, hb, v(-0.9, -0.7, 19.4));
    for k in 0..4 {
        let d = v([1.0f32, 1.0, -1.0, -1.0][k] * 1.32, [1.0f32, -1.0, -1.0, 1.0][k] * 1.18, 0.0);
        let e = d.norm();
        let l = b.beam("House leg", Style::Beam, Bay::Press, Mat::Steel, slate, at(e, 1.98, zr + 0.22), at(e, 1.78, 16.29), 0.12, 0.12);
        b.join(l, tail, at(e, 2.5, zr + 0.3));
        b.join(l, hf, at(e, 2.2, 16.2));
    }
    // trim tank, slung under the starboard bilge between two stays
    let td = dir(128.0);
    let tt = b.rod("Trim tank", Style::Tank, Bay::Workshop, Mat::Steel, fl, at(td, 2.62, 17.0), at(td, 2.62, 19.6), 0.6, 0.6);
    b.role(tt, Role::Tank);
    for z in [17.7f32, 18.9] { b.join(tt, hk[2].unwrap(), at(td, 2.0, z) + side(td) * 0.6); }
    let tv = fv(&mut b, at(td, 2.62, 16.95), at(td, 2.62, 16.2));
    b.join_as(tv, tt, at(td, 3.0, 16.9), Kind::Collar, Line::Fuel);
    let last = b.run("Trim line", Role::FuelLine, &[at(td, 2.62, 16.14), at(td, 2.62, 15.6), v(xl, -0.75, 14.55), v(xl, 0.0, 13.96)], 0.075, red);
    b.join_as(last, tv, at(td, 3.0, 16.17), Kind::Collar, Line::Fuel);
    b.join_as(last, *trim.last().unwrap(), v(0.9, 0.0, 13.93), Kind::Collar, Line::Fuel);

    // ---- kerb load on the roof ----
    let (yb, zk) = (1.6f32, 18.2f32);
    let mut pp = vec![];
    for x in [-0.8f32, 0.0, 0.8] { pp.push(Prim::new(Form::Box, v(0.12, 0.09, 1.05)).at(v(x, 0.0, 0.0), QI)); }
    for z in [-0.92f32, 0.92] { pp.push(Prim::new(Form::Box, v(0.92, 0.06, 0.13)).at(v(0.0, 0.14, z), QI)); }
    let pallet = b.part("Kerb pallet", Style::Frame, Bay::Press, Mat::Wood, c(0x6b4a2c), pp, v(0.0, yb + 0.1, zk), QI);
    for x in [-1.0f32, 1.0] { b.join(pallet, hk[7].unwrap(), v(x * 0.82, yb + 0.1, zk + x * 1.4)); }
    let mut kerbs = Site::new("kerb load", "Let the kerb load go", 15, 3.2, 0.05, v(0.0, yb, zk), v(0.0, 1.6, 0.0), X, -Z);
    let hs = 0.27f32;
    let y1 = yb + 0.1 + 0.2 + hs;
    let mut kerb = vec![];
    for l in 0..2 { for x in [-1.0f32, 1.0] {
        let i = b.bx("Kerb stone", Style::Stone, Bay::Vault, Mat::Stone, pale * (0.92 + 0.06 * l as f32), v(x * 0.38, y1 + l as f32 * (hs * 2.0 + 0.01), zk), v(0.36, hs, 1.15));
        weigh(&mut b, i);
        if l == 0 { b.join_as(i, pallet, v(x * 0.9, y1 - hs, zk + 0.5 * x), Kind::Latch, Line::None); } else { b.join_as(i, kerb[if x < 0.0 { 0 } else { 1 }], v(x * 1.0, y1 + hs, zk - 0.45 * x), Kind::Latch, Line::None); }
        kerb.push(i);
    } }
    let yc = y1 + hs * 3.0 + 0.09;
    let cap = b.part("Kerb cap", Style::Frame, Bay::Press, Mat::Paint, amber, vec![Prim::new(Form::Box, v(1.02, 0.07, 0.13)).at(v(0.0, 0.0, -0.85), QI), Prim::new(Form::Box, v(1.02, 0.07, 0.13)).at(v(0.0, 0.0, 0.85), QI), Prim::new(Form::Box, v(0.12, 0.05, 0.72)), ], v(0.0, yc, zk), QI);
    b.join(cap, kerb[2], v(-0.5, yc + 0.5, zk + 0.4));
    b.join(cap, kerb[3], v(0.5, yc + 0.5, zk - 0.4));
    for (a, load) in KERBS {
        let d = dir(a);
        // the pack's top is forward
        let p = v(d.x.signum() * 0.98, 0.0, zk - d.y.signum() * 0.85);
        rod(&mut b, &mut kerbs, "Lashing", [pallet, cap], a, load, p + Y * (yb + 0.02), p + Y * (yc + 0.14), X * d.x.signum());
    }
    kerbs.rig.stones = kerb.clone();
    kerbs.rig.held = [kerb.clone(), vec![cap, pallet]].concat();
    kerbs.rig.tilt = [kerb, vec![cap], kerbs.rig.ties.iter().map(|t| t.parts[0]).collect()].concat();

    // ---- power ----
    let wt = c(0x1c1d20);
    let bat = b.bx("Battery bank", Style::Battery, Bay::Workshop, Mat::Dark, bottle, v(1.0, -0.95, -12.2), v(0.42, 0.42, 0.6));
    b.role(bat, Role::Source);
    b.join(bat, keel[1], v(0.2, -1.2, -12.2));
    let brk = b.bx("Breaker", Style::Breaker, Bay::Workshop, Mat::Paint, amber, v(1.0, -0.85, -11.25), v(0.36, 0.52, 0.2));
    b.role(brk, Role::Breaker);
    b.join(brk, keel[1], v(0.2, -1.2, -11.2));
    b.join_as(bat, brk, v(0.95, 0.0, -11.5), Kind::Plug, Line::Power);
    let w0 = b.run("Power run", Role::Wire, &[v(1.0, -0.26, -11.25), v(1.0, -0.26, -10.4), v(1.55, -0.26, -9.75)], 0.07, wt);
    b.join_as(w0, brk, v(0.6, -0.1, -11.2), Kind::Plug, Line::Power);
    // out through the stern plate, across to the port side of the spine and aft beside the stone
    let w1 = b.run("Power run", Role::Wire, &[v(1.62, -0.3, -9.52), v(1.5, -0.62, -8.9), v(-0.43, -0.62, -8.05), v(-0.43, 0.0, -7.1), v(-0.43, 0.0, -6.5)], 0.07, wt);
    b.join_as(w1, w0, v(1.9, -0.1, -9.6), Kind::Plug, Line::Power);
    b.join(w1, stern, v(1.6, -0.9, -9.4));
    let mut wires = vec![w1];
    for (z0, z1, s) in [(-6.44f32, -1.75f32, s0), (-1.69, 1.55, s1), (1.61, 7.0, s1), (7.06, 13.9, s2)] {
        let p = b.run("Power run", Role::Wire, &[v(-0.42, 0.0, z0), v(-0.42, 0.0, z1)], 0.065, wt);
        b.join_as(p, *wires.last().unwrap(), v(-0.9, 0.0, z0 - 0.03), Kind::Plug, Line::Power);
        b.join(p, s, v(-0.7, 0.4, z1 - 0.35));
        wires.push(p);
    }
    let pl = b.bx("Load board", Style::Gauge, Bay::Workshop, Mat::Dark, ink, v(-1.1, -0.65, 16.95), v(0.42, 0.5, 0.2));
    b.join(pl, hd, v(-0.5, -1.0, 17.2));
    let w5 = b.run("Power run", Role::Wire, &[v(-0.42, 0.0, 13.96), v(-0.42, -0.6, 14.4), v(-1.1, -0.95, 15.4), v(-1.1, -0.95, 16.28)], 0.07, wt);
    b.join_as(w5, *wires.last().unwrap(), v(-0.9, 0.0, 13.93), Kind::Plug, Line::Power);
    b.join_as(w5, hf, v(-1.1, -0.6, 16.1), Kind::Plug, Line::Power);
    for (k, &(s, li)) in spars.iter().enumerate() {
        let d = dir(90.0 * k as f32);
        let t = side(d);
        let rk = |r: f32| -0.1 + (zh + 0.1) * (r - 1.0) / (rh - 1.0) + 0.3;
        let w = b.run("Power run", Role::Wire, &[at(d, 1.45, rk(1.45)), at(d, rh - 0.95, rk(rh - 0.95) + 0.03)], 0.06, wt);
        b.join_as(w, li, at(d, rh - 0.8, zh + 0.9) - t * 0.4, Kind::Plug, Line::Power);
        b.join(w, s, at(d, 3.5, rk(3.5)) + t * 0.6);
        let j = b.run("Power run", Role::Wire, &[v(-0.42, 0.0, 1.0), at(d, 1.2, 0.95), at(d, 1.4, rk(1.4))], 0.06, wt);
        b.join_as(j, w, at(d, 1.45, 0.9), Kind::Plug, Line::Power);
        b.join_as(j, wires[2], v(-0.7, 0.2 * d.y + 0.05, 1.3), Kind::Plug, Line::Power);
    }

    // ---- vents ----
    for (p, s, room) in [(v(-0.5, 2.2, -13.7), sk[1][7].unwrap(), cabin), (v(-2.22, 0.2, -12.0), sk[2][5].unwrap(), mach), (v(-1.78, 0.1, 18.9), hk[5].unwrap(), house)] {
        let x = p.x.signum();
        let i = b.rod("Air valve", Style::Valve, Bay::Workshop, Mat::Paint, c(0x2f6fb0), p, p + X * (x * 0.34), 0.2, 0.2);
        b.role(i, Role::AirValve);
        b.parts[i].rooms = [room, NOROOM];
        b.join(i, s, p + v(x * 0.2, 0.7, 0.0));
    }

    // ---- insides ----
    let y0 = -1.385f32;
    for x in [-1.0f32, 1.0] {
        let k = b.bx("Tug console", Style::Console, Bay::Workshop, Mat::Dark, bottle, v(x * 0.62, y0 + 0.45, -15.95), v(0.5, 0.45, 0.32));
        b.join(k, keel[0], v(x * 0.2, y0 + 0.2, -15.4));
        let s = b.bx("Seat", Style::Seat, Bay::Workshop, Mat::Dark, amber, v(x * 0.72, y0 + 0.45, -15.0), v(0.3, 0.45, 0.32));
        b.join(s, keel[0], v(x * 0.2, y0 + 0.3, -14.9));
    }
    let bk = b.bx("Crew bunk", Style::Bunk, Bay::Workshop, Mat::Dark, slate, v(0.95, y0 + 0.36, -13.95), v(0.42, 0.36, 0.55));
    b.join(bk, keel[0], v(0.2, y0 + 0.3, -13.9));
    let th = b.rod("Tension pump", Style::Pump, Bay::Workshop, Mat::Paint, copper, v(-1.0, y0, -10.6), v(-1.0, y0 + 0.9, -10.6), 0.42, 0.42);
    b.join(th, keel[1], v(-0.3, y0 + 0.3, -10.6));
    let lk = b.bx("Locker", Style::Locker, Bay::Vault, Mat::Paint, amber, v(-1.05, y0 + 0.62, -12.35), v(0.36, 0.62, 0.42));
    b.join(lk, keel[1], v(-0.3, y0 + 0.3, -12.35));
    let bench = b.bx("Rigging bench", Style::Table, Bay::Workshop, Mat::Wood, c(0x6b4a2c), v(0.95, -0.8, 18.0), v(0.36, 0.34, 0.95));
    b.join(bench, hd, v(0.3, -0.95, 18.0));
    let cr = b.crate_("Shackle crate", rust, v(-0.98, -0.86, 18.6), v(0.38, 0.29, 0.42));
    b.join(cr, hd, v(-0.3, -0.95, 18.6));
    let cr = b.crate_("Shackle crate", amber, v(-0.98, -0.26, 18.6), v(0.34, 0.28, 0.38));
    b.join(cr, cr - 1, v(-0.3, -0.55, 18.6));

    // ---- on the tug's back ----
    let wn = b.rod("Hauling winch", Style::Winch, Bay::Workshop, Mat::Steel, steel, v(-0.7, 2.42, -14.6), v(0.7, 2.42, -14.6), 0.42, 0.42);
    b.join(wn, sk[1][7].unwrap(), v(0.0, 2.2, -13.9));
    let ms = b.rod("Signal mast", Style::Mast, Bay::Workshop, Mat::Steel, steel, v(0.75, 1.92, -10.6), v(0.75, 4.1, -10.6), 0.11, 0.06);
    b.join(ms, sk[2][7].unwrap(), v(1.2, 2.2, -10.6));
    let bm = b.bx("Bow fender", Style::Fender, Bay::Press, Mat::Rubber, ink, v(0.0, -0.45, -18.72), v(0.95, 0.24, 0.2));
    b.join(bm, bow, v(0.6, -0.1, -18.6)); b.join(bm, bow, v(-0.6, -0.1, -18.6));

    let ww = b.run("Winch wire", Role::Plain, &[v(0.3, 2.72, -14.35), v(0.25, 2.5, -13.4), v(0.05, 2.14, -11.4), v(0.0, 1.98, -10.0)], 0.055, steel);
    b.parts[ww].bay = Bay::Workshop;
    b.join_as(ww, wn, v(0.5, 3.0, -14.2), Kind::Plug, Line::None);
    b.join_as(ww, sk[2][7].unwrap(), v(0.3, 2.1, -10.4), Kind::Bracket, Line::None);

    // ---- lights ----
    let (warm, cold) = (v(1.0, 0.74, 0.45) * 4.0, v(0.65, 0.85, 1.0) * 3.6);
    let l = |b: &Builder, r: u8| (b.rooms[r as usize].lo, b.rooms[r as usize].hi);
    let (lo, hi) = l(&b, cabin);
    b.lamp(w2, v(0.0, 1.6, -13.5), v(0.0, -0.8, -0.6), warm, lo, hi);
    let (lo, hi) = l(&b, mach);
    b.lamp(w2, v(0.0, 1.6, -12.9), v(0.0, -0.8, 0.6), v(1.0, 0.45, 0.25) * 4.0, lo, hi);
    let (lo, hi) = l(&b, house);
    b.lamp(hb, v(0.0, 1.25, 19.6), v(0.0, -0.8, -0.6), cold, lo, hi);
    // stone sells for less than its size: the ship is worth more than the load
    for p in b.parts.iter_mut().filter(|p| p.style == Style::Stone) { p.value *= 0.6; }
    b.parts[pl].param = board(&stays.rig.ties);
    // the spine bends at its aft joint and swings all that hangs on it: the drums, the tail ring, the house and the wire up to its middle sockets
    let aft = |i: usize| { let p = &b.parts[i]; if p.style == Style::Stay { p.param[2] > 0.0 } else { p.pos.z > 7.45 } };
    stays.rig.sway = (0..b.parts.len()).filter(|&i| aft(i)).collect();
    stays.rig.bend = 0.015;
    b.rigs = vec![kerbs.rig, stays.rig, slabs.rig, drums.rig];
    b.finish(5, v(6.5, 5.0, 29.0))
}
