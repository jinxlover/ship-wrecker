//! Plain Walnut, a deposit ship: a steel strongroom held by two end frames in four outside beams, with a thin plain hull round it.
use super::*;
use crate::machines::{Path, Plan};

const SIDES: [f32; 2] = [-1.0, 1.0];
/// Strongroom, outside: half width, half height, and the middle of its end frames along z.
const VX: f32 = 2.0;
const VY: f32 = 3.6;
const ZF: f32 = -3.6;
const ZA: f32 = 4.55;
/// Back of the last rack. Everything that controls the arms hangs behind this.
pub const RACK_END: f32 = 2.5;
/// Where both arms rest at the far end of their tracks.
pub const ARM_MARK: f32 = 4.06;
/// Where they turn back at the front. A visitor just inside the gate is clear of them by a hand's width.
pub const ARM_FRONT: f32 = -2.24;

fn bxs(l: &[(V3, V3)]) -> Vec<Prim> { l.iter().map(|&(p, h)| Prim::new(Form::Box, h).at(p, QI)).collect() }

pub fn build(mut b: Builder) -> Ship {
    let (stone, dun, primer, ink, polish, brass, green, white, red) = (c(0x918c7d), c(0x6c6455), c(0x7b6852), c(0x2b2d2f), c(0xc6cbcd), c(0xb08d4a), c(0x24332d), c(0xcdc9bd), c(0x9c2f20));
    // corners cut at three quarters; sides split at half height; a slot along the belly for the keel
    let o: Outline = vec![(0.75, 1.0), (1.0, 0.75), (1.0, 0.0), (1.0, -0.75), (0.75, -1.0), (0.1, -1.0), (-0.1, -1.0), (-0.75, -1.0), (-1.0, -0.75), (-1.0, 0.0), (-1.0, 0.75), (-0.75, 1.0)];
    // the chin rises to the bow; a wide gap behind the bow and a short stern skirt leave the strongroom's steel in the open
    let st = [Station(-8.2, 2.3, 4.75, 0.65), Station(-3.95, 3.45, 5.4, 0.0), Station(-2.2, 3.45, 5.4, 0.0), Station(0.5, 3.45, 5.4, 0.0), Station(3.2, 3.45, 5.4, 0.0)];
    let hall = b.room("banking hall", v(-3.2, -3.45, -8.1), v(3.2, -0.1, -3.76), 0.0);
    let counter = b.room("counter room", v(-3.2, 0.0, -8.1), v(3.2, 5.25, -3.76), 0.0);
    let strong = b.room("strongroom", v(-1.8, -3.4, -3.55), v(1.8, 3.4, 4.5), 0.0);
    let cabin = b.room("watch cab", v(-1.3, 5.4, -6.55), v(1.3, 7.4, -4.25), 0.0);

    // ---- plain hull: skins on five frames that stand on the keel ----
    let d_out = (0.0f32, 0.7f32, -3.3f32, -1.3f32);
    let bow = b.bulkhead("Bow plate", st[0], &o, 0.0, 0.16, stone, Some(d_out));
    let r: Vec<usize> = (1..5).map(|i| b.ring(st[i], &o, 0.15, primer)).collect();
    let fr = [bow, r[0], r[1], r[2], r[3]];
    let sk = b.loft(&st, &o, &fr, &[NOROOM; 4], |s, i| {
        // skin stops short at the front mounts, and the cab sits on the front roof
        if s == 1 || s > 1 && i == 5 || (s, i) == (0, 11) { return None; }
        let p = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });
        match (s, i) {
            // one paint to a section: stone in front, dun behind
            (0, 1) | (0, 9) => p("Side plate", stone, "41"),
            (3, 1) | (3, 9) => p("Side plate", dun, "41"),
            (0, 2) | (0, 8) => skin("Side plate", stone),
            (_, 1) | (_, 2) | (_, 8) | (_, 9) => skin("Side plate", dun),
            (_, 4..=6) => skin("Belly plate", ink),
            (_, 3) | (_, 7) => skin("Bilge plate", primer),
            (_, 11) => skin("Roof plate", dun),
            _ => skin("Shoulder plate", if s == 0 { stone } else { dun }),
        }
    });
    let od = b.door("Outer door", bow, d_out, -1.0, 1.0, [hall, NOROOM], dun);
    b.label(od, "TWO KEYS");
    // the one thing the bank spent money on outside: a steel canopy over the door, with a lamp in it
    let hood = b.part("Door canopy", Style::Slab, Bay::Workshop, Mat::Steel, polish, bxs(&[(v(0.0, 0.0, 0.0), v(1.3, 0.3, 0.05)), (v(0.0, 0.25, -0.5), v(1.3, 0.05, 0.45)), (v(-1.25, 0.02, -0.42), v(0.05, 0.18, 0.37)), (v(1.25, 0.02, -0.42), v(0.05, 0.18, 0.37)), (v(0.0, 0.1, -0.99), v(1.3, 0.2, 0.04))]), v(0.0, -0.62, -8.42), QI);
    for x in SIDES { b.join(hood, bow, v(x * 1.0, -0.1, -8.7)); }
    let mut kb = |z0: f32, z1: f32| b.bx("Keel girder", Style::Beam, Bay::Press, Mat::Paint, ink, v(0.0, -5.46, (z0 + z1) * 0.5), v(0.3, 0.2, (z1 - z0) * 0.5));
    let keel = [kb(-3.93, -1.41), kb(-1.39, 2.59), kb(2.61, 8.1)];
    // the yard has two clamps: each grips one length
    b.parts[keel[1]].anchor = true;
    b.parts[keel[2]].anchor = true;
    b.join(keel[0], keel[1], v(0.8, -5.46, -1.4));
    b.join(keel[1], keel[2], v(0.8, -5.46, 2.6));
    for (k, f, z) in [(0, r[0], -3.4f32), (0, r[1], -2.7), (1, r[2], 1.3), (2, r[3], 4.0)] { b.join(keel[k], f, v(0.0, -5.1, z)); }

    // ---- marble floors ----
    let floor = |b: &mut Builder, name, y: f32, w: f32, tint| {
        let i = b.part(name, Style::Deck, Bay::Press, Mat::Marble, tint, vec![Prim::new(Form::Plate([-w, w, -3.12, 3.12]), v(3.12, 0.05, 2.01))], v(0.0, y, -6.1), QI);
        for x in SIDES { b.join(i, bow, v(x * 1.6, y + 0.6, -7.9)); b.join(i, r[0], v(x * 3.0, y + 0.5, -4.5)); }
        i
    };
    let f_low = floor(&mut b, "Hall floor", -3.5, 1.8, green);
    let f_up = floor(&mut b, "Counter floor", -0.05, 2.12, white);

    // ---- strongroom ----
    let end = |b: &mut Builder, z: f32| b.part("Strongroom frame", Style::Slab, Bay::Press, Mat::Steel, polish, bxs(&[(v(-VX + 0.1, 0.0, 0.0), v(0.1, VY, 0.15)), (v(VX - 0.1, 0.0, 0.0), v(0.1, VY, 0.15)), (v(0.0, VY - 0.1, 0.0), v(VX - 0.2, 0.1, 0.15)), (v(0.0, -VY + 0.1, 0.0), v(VX - 0.2, 0.1, 0.15))]), v(0.0, 0.0, z), QI);
    let (ff, fa) = (end(&mut b, ZF), end(&mut b, ZA));
    // the strongroom is the ship's heavy core: the yard holds it by its aft frame, as it does the keel
    b.parts[fa].anchor = true;
    let (zs, ze, zm) = (ZF + 0.15, ZA - 0.15, 0.5);
    let nums = [["PANEL 01", "PANEL 02"], ["PANEL 03", "PANEL 04"]];
    let mut side = [[[0usize; 2]; 2]; 2]; // [left right][low high][fore aft]
    let mut flat = [[0usize; 2]; 2]; // [floor ceiling][fore aft]
    for (h, &y) in SIDES.iter().enumerate() {
        for (k, (z0, z1)) in [(zs, zm), (zm, ze)].into_iter().enumerate() {
            let (zc, hz) = ((z0 + z1) * 0.5, (z1 - z0) * 0.5);
            let f = b.bx("Strongroom panel", Style::Slab, Bay::Press, Mat::Steel, polish, v(0.0, y * (VY - 0.1), zc), v(VX - 0.2, 0.1, hz));
            b.label(f, [["PANEL 05", "PANEL 06"], ["PANEL 07", "PANEL 08"]][h][k]);
            b.join(f, [ff, fa][k], v(0.9, y * 4.2, [ZF + 0.4, ZA - 0.4][k]));
            b.join(f, [ff, fa][k], v(-0.9, y * 4.2, [ZF + 0.4, ZA - 0.4][k]));
            flat[h][k] = f;
        }
        b.join(flat[h][0], flat[h][1], v(0.8, y * 4.2, zm));
        for (s, &x) in SIDES.iter().enumerate() {
            let p = b.bx("Strongroom panel", Style::Slab, Bay::Press, Mat::Steel, polish, v(x * (VX - 0.1), y * VY * 0.5, (zs + ze) * 0.5), v(0.1, VY * 0.5, (ze - zs) * 0.5));
            b.label(p, nums[s][h]);
            for (f, z) in [(ff, ZF + 0.4), (fa, ZA - 0.4)] { b.join(p, f, v(x * 2.8, y * 1.6, z)); }
            for (k, z) in [(0usize, -1.5f32), (1, 2.5)] { b.join(p, flat[h][k], v(x * 1.9, y * 4.3, z)); }
            side[s][h] = [p; 2];
        }
    }
    for s in 0..2 { for z in [-1.6f32, 2.6] { b.join(side[s][0][0], side[s][1][0], v(SIDES[s] * 2.8, 0.0, z)); } }
    let wall = |b: &mut Builder, name, l: &[(V3, V3)], z: f32, y: f32| { let i = b.part(name, Style::Slab, Bay::Press, Mat::Steel, polish, bxs(l), v(0.0, y, z), QI); i };
    // openings: day gate 1.3 wide, set to starboard so it opens on the clear side of the aisle, y -3.0 to -1.5; box slot x 0.9, y 1.0 to 1.6
    let hw = VX - 0.21;
    let gx = 0.35;
    let w_low = wall(&mut b, "Gate wall", &[(v(0.0, -1.5, 0.0), v(hw, 0.19, 0.1)), (v(0.0, 0.945, 0.0), v(hw, 0.745, 0.1)), (v((gx - 0.65 - hw) * 0.5, -0.555, 0.0), v((hw - 0.65 + gx) * 0.5, 0.755, 0.1)), (v((hw + 0.65 + gx) * 0.5, -0.555, 0.0), v((hw - 0.65 - gx) * 0.5, 0.755, 0.1))], ZF - 0.05, -1.7);
    let w_up = wall(&mut b, "Counter wall", &[(v(0.0, -1.2, 0.0), v(hw, 0.49, 0.1)), (v(0.0, 0.79, 0.0), v(hw, 0.89, 0.1)), (v(-(hw + 0.9) * 0.5, -0.4, 0.0), v((hw - 0.9) * 0.5, 0.31, 0.1)), (v((hw + 0.9) * 0.5, -0.4, 0.0), v((hw - 0.9) * 0.5, 0.31, 0.1))], ZF - 0.05, 1.7);
    for (w, y) in [(w_low, -1.0f32), (w_up, 1.0)] { for x in SIDES { b.join(w, ff, v(x * 1.79, y * 2.4, -4.4)); } }
    b.join(w_low, w_up, v(1.2, 0.0, -4.4));
    let mut back = [0; 2];
    for (h, &y) in SIDES.iter().enumerate() {
        back[h] = b.bx("Back wall", Style::Slab, Bay::Press, Mat::Steel, polish, v(0.0, y * 1.7, ZA + 0.05), v(VX - 0.2, 1.7, 0.1));
        b.label(back[h], ["PANEL 09", "PANEL 10"][h]);
        for x in SIDES { b.join(back[h], fa, v(x * 1.79, y * 2.2, 5.4)); }
    }
    b.join(back[0], back[1], v(0.4, 0.0, 5.4));

    // ---- boxes: two bays each side, two high, with a gap to stand in ----
    let bays = [(-3.42f32, -1.1f32), (0.1, 2.48)];
    let tags = [["BOXES 001-120", "BOXES 121-240"], ["BOXES 241-360", "BOXES 361-480"]];
    for (s, &x) in SIDES.iter().enumerate() {
        let mut rail = [0; 2];
        for (h, &y) in SIDES.iter().enumerate() {
            rail[h] = b.bx("Box rail", Style::Beam, Bay::Workshop, Mat::Steel, ink, v(x * 1.5, y * 3.335, -0.47), v(0.2, 0.055, 2.95));
            for z in [-0.75f32, -0.25] { let k = (z > zm) as usize; b.join(rail[h], flat[h][k], v(x * 0.9, y * 3.1, z)); }
        }
        for (k, (z0, z1)) in bays.into_iter().enumerate() {
            let mut stack = [0; 2];
            let gap = [z1 + 0.5, z0 - 0.5][k];
            for (h, &y) in SIDES.iter().enumerate() {
                let i = b.bx("Box block", Style::Boxes, Bay::Vault, Mat::Steel, polish, v(x * 1.495, y * 1.64, (z0 + z1) * 0.5), v(0.285, 1.62, (z1 - z0) * 0.5));
                b.label(i, tags[s][k]);
                b.join(i, rail[h], v(x * 1.45, y * 3.1, gap));
                stack[h] = i;
            }
            b.join(stack[0], stack[1], v(x * 1.45, 0.0, gap));
        }
    }

    // ---- thrust: eight mounts, four stretched beams, a cross at the stern ----
    let col = b.bx("Thrust column", Style::Beam, Bay::Press, Mat::Paint, ink, v(0.0, -0.62, 7.85), v(0.25, 4.62, 0.25));
    b.join(col, keel[2], v(0.8, -5.0, 7.85));
    b.join(col, keel[2], v(-0.8, -5.0, 7.85));
    for &x in &SIDES { for &y in &SIDES {
        let arm = b.bx("Thrust arm", Style::Beam, Bay::Press, Mat::Paint, ink, v(x * 2.36, y * 3.0, 7.85), v(2.09, 0.25, 0.25));
        b.join(arm, col, v(x * 0.4, y * 3.9, 7.85));
        let (f, a) = (b.bx("Thrust beam", Style::Beam, Bay::Press, Mat::Paint, ink, v(x * 4.2, y * 3.0, -1.11), v(0.25, 0.25, 2.89)), b.bx("Thrust beam", Style::Beam, Bay::Press, Mat::Paint, ink, v(x * 4.2, y * 3.0, 4.69), v(0.25, 0.25, 2.89)));
        b.join(f, a, v(x * 5.0, y * 3.0, 1.79));
        b.join(a, arm, v(x * 5.0, y * 3.0, 7.3));
        for (z, fr, bm) in [(ZF, ff, f), (ZA, fa, a)] {
            let m = b.rod("Strongroom mount", Style::Fender, Bay::Workshop, Mat::Steel, polish, v(x * 2.01, y * 3.0, z), v(x * 3.94, y * 3.0, z), 0.13, 0.13);
            b.join(m, fr, v(x * 2.4, y * 3.7, z));
            b.join(m, bm, v(x * 3.6, y * 3.7, z));
        }
    } }

    // the stretched beams squeeze the keel, and three stays pull the strongroom down onto it so it cannot sway
    for (z, on, k) in [(ZF, ff, 0usize), (-0.9, flat[0][0], 1), (ZA, fa, 2)] {
        let p = b.bx("Keel stay", Style::Beam, Bay::Press, Mat::Paint, ink, v(0.0, -4.43, z), v(0.16, 0.82, 0.13));
        b.join(p, on, v(0.5, -3.6, z));
        b.join(p, keel[k], v(0.5, -5.25, z));
    }

    // ---- open stern: empty tanks between rails, then the plug engine ----
    for &x in &SIDES {
        let mut rl = [0; 2];
        for (h, &y) in SIDES.iter().enumerate() {
            rl[h] = b.bx("Tank rail", Style::Beam, Bay::Press, Mat::Paint, dun, v(x * 1.55, y * 3.3, 6.15), v(0.14, 0.2, 1.44));
            b.join(rl[h], fa, v(x * 2.2, y * 4.0, 4.9));
            let near = b.parts.iter().enumerate().filter(|(_, p)| p.name == "Thrust arm" && p.pos.x * x > 0.0 && p.pos.y * y > 0.0).map(|(i, _)| i).next().unwrap();
            b.join(rl[h], near, v(x * 2.2, y * 3.9, 7.4));
        }
        let t = b.rod("Dry tank", Style::Tank, Bay::Workshop, Mat::Paint, stone, v(x * 1.55, -3.08, 6.1), v(x * 1.55, 3.08, 6.1), 1.0, 1.0);
        for (h, &y) in SIDES.iter().enumerate() { b.join(t, rl[h], v(x * 2.4, y * 3.1, 6.1)); }
        let p = b.run("Dry pipe", Role::Plain, &[v(x * 1.62, -0.9, 7.17), v(x * 1.62, -0.9, 8.75)], 0.1, dun);
        b.join_as(p, t, v(x * 1.62, -0.3, 7.2), Kind::Collar, Line::None);
    }
    let mut last: Option<usize> = None;
    for k in 0..3 {
        let y = (k as f32 - 1.0) * 2.66;
        let w = b.part("Plug ramp", Style::Ramp, Bay::Workshop, Mat::Copper, c(0x8a5a3c), vec![Prim::new(Form::Plate([-0.9, 0.9, -0.12, 0.12]), v(0.9, 1.32, 1.14))], v(0.0, y, 9.26), QI);
        b.join(w, col, v(0.6, y + 0.5, 7.9));
        b.join(w, col, v(-0.6, y - 0.5, 7.9));
        if let Some(l) = last { b.join(w, l, v(0.0, y - 1.33, 11.0)); }
        last = Some(w);
        for &x in &SIDES {
            let mut e = [0.92f32, 1.5, 0.64, 1.26];
            if x < 0.0 { e = [-e[1], -e[0], -e[3], -e[2]]; }
            let m = (e[0] + e[1] + e[2] + e[3]) * 0.25;
            for q in &mut e { *q -= m; }
            let hx = e.iter().fold(0.0f32, |a, b| a.max(b.abs()));
            let u = b.part("Burner block", Style::Burner, Bay::Workshop, Mat::Steel, polish, vec![Prim::new(Form::Plate(e), v(hx, 1.32, 0.4))], v(m, y, 8.52), QI);
            b.join(u, w, v(x * 0.9, y + 0.5, 9.6));
            if k == 1 { let p = b.parts.iter().enumerate().filter(|(_, p)| p.name == "Dry pipe" && p.pos.x * x > 0.0).map(|(i, _)| i).next().unwrap(); b.join_as(u, p, v(x * 1.7, -0.4, 8.5), Kind::Collar, Line::None); }
            else { let a = b.parts.iter().enumerate().filter(|(_, p)| p.name == "Thrust arm" && p.pos.x * x > 0.0 && p.pos.y * y > 0.0).map(|(i, _)| i).next().unwrap(); b.join(u, a, v(x * 1.9, y, 7.9)); }
        }
    }

    // ---- watch cab on the front roof ----
    let ry = 5.33;
    let hatch = b.part("Hatch plate", Style::Slab, Bay::Press, Mat::Paint, dun, vec![
        Prim::new(Form::Plate([-1.72, 1.72, -2.15, 2.15]), v(2.15, 0.07, 1.105)).at(v(0.0, 0.0, -0.935), QI),
        Prim::new(Form::Plate([-2.34, 2.34, -2.52, 2.52]), v(2.52, 0.07, 0.4)).at(v(0.0, 0.0, 1.57), QI),
        Prim::new(Form::Box, v(0.83, 0.07, 0.5)).at(v(-1.33, 0.0, 0.67), QI), Prim::new(Form::Box, v(0.83, 0.07, 0.5)).at(v(1.33, 0.0, 0.67), QI)], v(0.0, ry, -6.07), QI);
    for x in SIDES { b.join(hatch, bow, v(x * 1.2, 5.9, -8.3)); b.join(hatch, r[0], v(x * 2.0, 5.9, -4.2)); }
    let co: Outline = vec![(0.65, 1.0), (1.0, 0.25), (1.0, -1.0), (-1.0, -1.0), (-1.0, 0.25), (-0.65, 1.0)];
    let cs = [Station(-6.6, 1.15, 0.95, 6.36), Station(-4.2, 1.4, 1.05, 6.46)];
    let cf = b.bulkhead("Cab bulkhead", cs[0], &co, 0.0, 0.14, stone, Some((0.0, 0.72, 6.35, 6.8)));
    let cb = b.bulkhead("Cab bulkhead", cs[1], &co, 0.0, 0.14, stone, None);
    let cl = b.loft(&cs, &co, &[cf, cb], &[NOROOM], |_, i| match i { 2 => None, 1 | 3 => skin("Cab side", stone), 5 => skin("Cab roof", dun), _ => skin("Cab roof", stone) });
    let slit = b.panel(glazed("Slit window").unwrap(), [v(-0.71, 6.36, -6.67), v(0.71, 6.36, -6.67), v(0.71, 6.79, -6.67), v(-0.71, 6.79, -6.67)], -Z, 0.06, 0.0);
    b.join(slit, cf, v(0.0, 7.2, -7.2));
    for w in [cf, cb] { let z = b.parts[w].pos.z; for x in SIDES { b.join(w, hatch, v(x * 0.8, 5.9, z + if w == cf { -0.6 } else { 0.6 })); } }
    let con = b.bx("Watch console", Style::Console, Bay::Workshop, Mat::Dark, ink, v(0.0, 5.41 + 0.42, -6.2), v(0.72, 0.42, 0.27));
    b.join(con, hatch, v(0.4, 5.7, -5.5));
    for x in SIDES { let s = b.bx("Seat", Style::Seat, Bay::Workshop, Mat::Dark, primer, v(x * 0.86, 5.41 + 0.45, -5.35), v(0.26, 0.45, 0.28)); b.join(s, hatch, v(x * 0.86, 5.7, -4.6)); }
    let mast = b.rod("Radio mast", Style::Mast, Bay::Workshop, Mat::Steel, polish, v(0.85, 7.52, -4.6), v(0.85, 9.4, -4.6), 0.07, 0.04);
    b.join(mast, cl[0][5].unwrap(), v(1.5, 7.6, -4.6));

    // ---- banking hall and counter ----
    let door = b.part("Round door", Style::Round, Bay::Vault, Mat::Steel, polish, vec![Prim::new(Form::Cone(1.1, 1.0), v(1.1, 1.1, 0.17))], v(1.4, -2.28, -5.0), Q::frame(-X, Y));
    b.label(door, "DUNMARROW DEPOSIT");
    let hinge = b.bx("Door hinge", Style::Slab, Bay::Workshop, Mat::Steel, polish, v(1.42, -2.28, -3.835), v(0.16, 0.75, 0.075));
    b.join(hinge, w_low, v(1.9, -2.28, -4.2));
    b.join(door, hinge, v(1.9, -2.28, -4.1));
    b.join(door, f_low, v(0.7, -3.3, -5.0));
    let desk = b.bx("Counter desk", Style::Table, Bay::Vault, Mat::Marble, green, v(0.0, 0.455, -4.75), v(1.7, 0.45, 0.32));
    b.join(desk, f_up, v(1.0, 0.2, -5.4));
    b.join(desk, f_up, v(-1.0, 0.2, -5.4));
    let table = b.bx("Signing desk", Style::Table, Bay::Vault, Mat::Marble, white, v(-1.5, -3.02, -6.4), v(0.38, 0.42, 0.7));
    b.join(table, f_low, v(-0.8, -3.2, -6.4));
    for x in SIDES {
        let s = b.bx("Seat", Style::Seat, Bay::Workshop, Mat::Dark, green, v(x * 0.75, 0.46, -5.75), v(0.3, 0.45, 0.32));
        b.join(s, f_up, v(x * 0.75, 0.3, -6.5));
    }
    let sign = b.bx("Name plate", Style::Sign, Bay::Vault, Mat::Copper, brass, v(0.0, 3.18, -3.785), v(1.45, 0.17, 0.03));
    b.label(sign, "DUNMARROW DEPOSIT");
    for x in SIDES { b.join(sign, w_up, v(x * 1.7, 3.18, -4.2)); }

    // ---- behind the racks: power for the arms, out of sight from the aisle ----
    let mut ends = [0; 2];
    for (s, &x) in SIDES.iter().enumerate() {
        let i = b.bx("Rack end", Style::Slab, Bay::Workshop, Mat::Steel, polish, v(x * 1.465, 0.0, RACK_END + 0.035), v(0.315, 3.38, 0.03));
        for (h, &y) in SIDES.iter().enumerate() { b.join(i, flat[h][1], v(x * 1.0, y * 3.2, RACK_END + 0.5)); }
        b.join(i, side[s][1][1], v(x * 1.6, [1.9, 1.2][s], RACK_END + 0.7));
        ends[s] = i;
    }
    let zb = RACK_END + 0.07;
    let wt = c(0x1c1d20);
    let brk = b.bx("Breaker", Style::Breaker, Bay::Workshop, Mat::Paint, c(0xc08a2c), v(-1.5, -0.33, zb + 0.15), v(0.25, 0.35, 0.15));
    b.role(brk, Role::Breaker);
    b.join(brk, ends[0], v(-1.0, -0.33, zb + 0.1));
    for y in [0.45f32, -1.11] {
        let i = b.bx("Battery bank", Style::Battery, Bay::Workshop, Mat::Dark, green, v(-1.5, y, zb + 0.15), v(0.25, 0.41, 0.15));
        b.role(i, Role::Source);
        b.join(i, ends[0], v(-1.0, y, zb + 0.1));
        b.join_as(i, brk, v(-1.5, -0.33 + (y + 0.33) * 0.48, zb + 0.9), Kind::Plug, Line::Power);
    }
    let pump = b.bx("Pressure pump", Style::Pump, Bay::Workshop, Mat::Paint, dun, v(-1.5, -1.9, zb + 0.17), v(0.24, 0.32, 0.17));
    b.role(pump, Role::Pump);
    b.join(pump, ends[0], v(-1.0, -1.9, zb + 0.1));
    let pump2 = b.bx("Pressure pump", Style::Pump, Bay::Workshop, Mat::Paint, dun, v(1.5, 2.3, zb + 0.17), v(0.24, 0.32, 0.17));
    b.role(pump2, Role::Pump);
    b.join(pump2, ends[1], v(1.0, 2.3, zb + 0.1));
    let run = b.run("Power run", Role::Wire, &[v(-1.17, -1.9, zb + 0.15), v(-1.17, 3.3, zb + 0.15), v(-1.17, 3.3, 4.2), v(-0.42, 3.3, 4.2)], 0.06, wt);
    b.join_as(run, brk, v(-1.0, -0.33, zb + 0.7), Kind::Plug, Line::Power);
    b.join_as(run, pump, v(-1.0, -1.9, zb + 0.7), Kind::Plug, Line::Power);
    b.join(run, flat[1][1], v(-0.8, 3.1, zb + 0.7));
    // one rail over each arm, tied together at the back where nothing rides
    let bar = b.part("Pickup bar", Style::Wire, Bay::Workshop, Mat::Copper, c(0x9a5f3a), bxs(&[(v(-0.3, 0.0, 0.0), v(0.05, 0.05, 3.9)), (v(0.3, 0.0, 0.0), v(0.05, 0.05, 3.9)), (v(0.0, 0.0, 3.8), v(0.25, 0.05, 0.05))]), v(0.0, 3.34, 0.45), QI);
    b.parts[bar].role = Role::Wire;
    b.join_as(bar, run, v(-0.4, 3.0, 4.2), Kind::Plug, Line::Power);
    let run2 = b.run("Power run", Role::Wire, &[v(1.17, 2.3, zb + 0.15), v(1.17, 3.3, zb + 0.15), v(1.17, 3.3, 4.2), v(0.42, 3.3, 4.2)], 0.06, wt);
    b.join_as(run2, bar, v(0.4, 3.0, 4.2), Kind::Plug, Line::Power);
    b.join_as(run2, pump2, v(1.0, 2.3, zb + 0.7), Kind::Plug, Line::Power);
    for x in SIDES { b.join(bar, flat[1][0], v(x * 0.5, 3.2, -3.3)); }
    b.join(bar, flat[1][1], v(0.0, 3.1, 4.1));

    // ---- machines ----
    let (mut tracks, mut arms, mut ties, mut bufs) = ([0; 2], [0; 2], [0; 2], [0; 2]);
    for (s, &x) in SIDES.iter().enumerate() {
        let t = b.bx("Arm track", Style::Beam, Bay::Workshop, Mat::Steel, ink, v(x * 0.3, -3.34, 0.46), v(0.08, 0.055, 3.9));
        b.join(t, flat[0][0], v(x * 0.8, -3.2, -3.35)); // ahead of the foot's run, so its clamp passes nothing
        let y = [2.3f32, -2.3][s];
        let a = b.part("Picking arm", Style::Picker, Bay::Workshop, Mat::Paint, c(0xc08a2c), bxs(&[(v(0.0, 0.0, -0.26), v(0.17, 3.1, 0.04)), (v(0.0, 0.0, 0.26), v(0.17, 3.1, 0.04)), (v(0.0, -3.19, 0.0), v(0.2, 0.09, 0.3)), (v(0.0, 3.13, 0.0), v(0.2, 0.09, 0.3)), (v(0.0, y, 0.0), v(0.2, 0.24, 0.3))]), v(x * 0.3, 0.0, ARM_MARK), QI);
        b.label(a, ["FIRST ARM", "SECOND ARM"][s]);
        b.join(a, t, v(x * 0.8, -3.3, ARM_MARK - 0.7));
        b.join_as(a, bar, v(x * 0.6, 3.1, ARM_MARK - 0.8), Kind::Plug, Line::Power);
        // tied to the side panel and stopped by a buffer on the back wall, so those cannot come away while the arm runs
        let buf = b.bx("Track buffer", Style::Fender, Bay::Workshop, Mat::Rubber, ink, v(x * 0.3, -3.1, 4.435), v(0.13, 0.26, 0.06));
        b.join(buf, t, v(x * 0.3, -3.0, 4.34));
        b.join(buf, back[0], v(x * 0.3, -2.7, 4.5));
        let tie = b.bx("Track tie", Style::Beam, Bay::Workshop, Mat::Steel, ink, v(x * 1.11, -2.93, 4.42), v(0.67, 0.05, 0.07));
        b.join(tie, buf, v(x * 0.45, -2.4, 4.3));
        b.join(tie, side[s][0][1], v(x * 1.7, -2.6, 4.3));
        (tracks[s], arms[s], ties[s], bufs[s]) = (t, a, tie, buf);
    }
    let gt = b.part("Gate track", Style::Truss, Bay::Workshop, Mat::Steel, ink, bxs(&[(v(-0.81, 0.0, 0.0), v(0.045, 1.57, 0.06)), (v(0.81, 0.0, 0.0), v(0.045, 1.57, 0.06)), (v(0.0, 1.62, 0.0), v(0.855, 0.05, 0.06))]), v(gx, -1.52, -3.82), QI);
    b.join(gt, w_low, v(-0.95, -0.35, -4.2));
    b.join(gt, w_low, v(1.65, -0.3, -4.2));
    let gate = b.bx("Day gate", Style::Grille, Bay::Workshop, Mat::Steel, polish, v(gx, -2.25, -3.86), v(0.75, 0.79, 0.045));
    b.label(gate, "KEEP LEFT|FOLLOW THE ARM");
    b.join(gate, gt, v(gx + 0.7, -2.9, -4.4));
    b.join(gate, gt, v(gx - 0.7, -2.9, -4.4));
    let ct = b.part("Shutter track", Style::Truss, Bay::Workshop, Mat::Steel, ink, bxs(&[(v(-1.06, 0.0, 0.0), v(0.045, 1.02, 0.06)), (v(1.06, 0.0, 0.0), v(0.045, 1.02, 0.06))]), v(0.0, 1.96, -3.82), QI);
    b.join(ct, w_up, v(-1.5, 2.65, -4.2));
    let shut = b.bx("Counter shutter", Style::Grille, Bay::Workshop, Mat::Steel, polish, v(0.0, 1.3, -3.86), v(1.0, 0.33, 0.045));
    for x in SIDES { b.join(shut, ct, v(x * 0.95, 0.9, -4.4)); }
    let mut rails = [0; 2];
    for (s, &x) in SIDES.iter().enumerate() {
        rails[s] = b.bx("Bridge rail", Style::Beam, Bay::Workshop, Mat::Paint, ink, v(x * 0.73, -3.61, -9.99), v(0.1, 0.2, 1.7));
        b.join(rails[s], bow, v(x * 1.3, -3.8, -8.6));
        b.join(rails[s], bow, v(x * 0.73, -3.1, -8.6));
    }
    let bridge = b.bx("Boarding bridge", Style::Gangway, Bay::Workshop, Mat::Steel, polish, v(0.0, -3.51, -9.47), v(0.62, 0.09, 0.95));
    b.label(bridge, "STAND CLEAR");
    for (s, &x) in SIDES.iter().enumerate() { b.join(bridge, rails[s], v(x * 0.68, -2.9, -9.6)); }

    // ---- pressure: a pump and a bottle for the arms; across the aisle, a pump for the bottles of gate and shutter, one for the bridge ----
    let gas = |b: &mut Builder, p: &[V3]| b.run("Pressure line", Role::Plain, p, 0.05, dun);
    let link = |b: &mut Builder, x: usize, y: usize, hint: V3| { b.join_as(x, y, hint, Kind::Collar, Line::Gas); };
    let bottle = |b: &mut Builder, name, x: f32, z: f32, y0: f32, y1: f32, tag, k: f32| {
        let i = b.rod(name, Style::Bottle, Bay::Workshop, Mat::Paint, stone, v(x, y0, z), v(x, y1, z), 0.24, 0.24);
        b.role(i, Role::Bottle);
        b.parts[i].param = [1.0, 0.0, 0.0, k];
        b.label(i, tag);
        i
    };
    let b1 = bottle(&mut b, "Arm bottle", -1.55, zb + 0.26, -3.38, -2.32, "1", 1.0);
    let b2 = bottle(&mut b, "Front bottle", 2.35, -4.3, -3.44, -2.34, "2", 2.0);
    b.join(b1, ends[0], v(-1.0, -2.9, zb + 0.1));
    b.join(b2, f_low, v(2.0, -3.3, -4.7));
    let g1 = gas(&mut b, &[v(-1.62, -1.95, zb + 0.4), v(-1.62, -2.25, zb + 0.56), v(-1.62, -2.8, zb + 0.56)]);
    link(&mut b, g1, pump, v(-1.95, -1.95, zb + 0.42)); link(&mut b, g1, b1, v(-1.62, -2.5, zb + 0.8));
    // behind the racks and across the back wall to the foot of each track, where nothing shows from the hall
    let g2 = gas(&mut b, &[v(-1.6, -2.82, zb + 0.52), v(-1.6, -2.82, 3.9), v(-1.6, -3.04, 4.38)]);
    let g3 = gas(&mut b, &[v(-1.42, -2.82, 3.7), v(-1.42, -2.82, 3.8), v(-1.1, -2.45, 4.42), v(1.6, -2.45, 4.42), v(1.6, -2.84, 4.42)]);
    link(&mut b, g2, b1, v(-1.95, -2.82, zb + 0.55)); link(&mut b, g2, ties[0], v(-1.95, -3.0, 4.4));
    link(&mut b, g3, g2, v(-1.51, -2.5, 3.75)); link(&mut b, g3, ties[1], v(1.95, -2.85, 4.4));
    for x in SIDES {
        let g = b.bx("Pipe guard", Style::Slab, Bay::Press, Mat::Steel, ink, v(x * 1.45, -2.95, 3.5), v(0.33, 0.44, 0.03));
        b.join(g, flat[0][1], v(x * 1.5, -3.2, 3.2));
    }
    // the other pump feeds the front bottle: out through the wall and forward along the starboard walk
    let ga = gas(&mut b, &[v(1.6, 2.45, zb + 0.4), v(1.6, 2.45, zb + 0.5), v(1.74, 2.45, zb + 0.5)]);
    let gc = gas(&mut b, &[v(2.06, 2.45, zb + 0.5), v(2.16, 2.45, zb + 0.4), v(2.16, 2.45, -3.95), v(2.16, -1.9, -3.95), v(2.35, -2.2, -4.3)]);
    link(&mut b, ga, pump2, v(1.6, 2.45, zb + 0.7)); link(&mut b, gc, ga, v(1.9, 2.7, zb + 0.5)); link(&mut b, gc, b2, v(2.35, -2.1, -4.6));
    for (z, k) in [(-1.8f32, 0usize), (1.6, 1)] { b.join(gc, side[1][1][k], v(2.3, 2.8, z)); }
    // from there to the gate, on up to the shutter, and out under the door to the bridge
    let gf = gas(&mut b, &[v(2.2, -2.28, -4.04), v(1.85, -0.72, -3.86), v(1.28, -0.72, -3.86)]);
    let gg = gas(&mut b, &[v(1.66, -0.57, -3.86), v(1.66, 2.5, -3.86), v(1.18, 2.5, -3.86)]);
    link(&mut b, gf, b2, v(2.1, -2.2, -4.2)); link(&mut b, gf, gt, v(1.24, -0.6, -4.0));
    link(&mut b, gg, gf, v(1.66, -0.65, -4.2)); link(&mut b, gg, ct, v(1.15, 2.5, -4.0));
    let gh = gas(&mut b, &[v(2.3, -3.36, -4.6), v(2.05, -3.36, -7.2), v(1.1, -3.36, -7.95), v(1.1, -3.36, -8.05)]);
    let gi = gas(&mut b, &[v(1.1, -3.36, -8.35), v(1.1, -3.45, -8.6), v(0.9, -3.5, -8.7)]);
    link(&mut b, gh, b2, v(2.3, -3.1, -4.6)); link(&mut b, gi, gh, v(1.1, -3.1, -8.2)); link(&mut b, gi, rails[1], v(0.9, -3.3, -8.7));
    b.join(gh, f_low, v(2.2, -3.2, -6.0));

    // ---- a red handle to stop each machine, a pin to hold it ----
    let stop = |b: &mut Builder, name, p: V3, out: V3, on: usize, hint: V3| {
        let i = b.part(name, Style::Stop, Bay::Workshop, Mat::Paint, red, bxs(&[(ZERO, v(0.17, 0.25, 0.07)), (v(0.0, 0.04, 0.14), v(0.05, 0.05, 0.08))]), p + out * 0.08, Q::frame(out, Y));
        b.role(i, Role::Stop);
        b.label(i, "STOP");
        b.join(i, on, p + hint);
        i
    };
    let pin = |b: &mut Builder, name, tip: V3, way: V3, bracket: Vec<(V3, V3)>, on: usize, hint: V3| {
        let q = Q::frame(way, Y);
        let m = tip - way * 0.5;
        let mut p = bxs(&[(ZERO, v(0.13, 0.13, 0.2))]);
        for (c, h) in bracket { p.push(Prim::new(Form::Box, h).at(q.inv(c - m), q.conj())); }
        let i = b.part(name, Style::Pin, Bay::Workshop, Mat::Paint, c(0xc08a2c), p, m, q);
        b.role(i, Role::Pin);
        b.join(i, on, hint);
        i
    };
    // where the pin enters, in the mover's own frame, and the way it goes in
    let socket = |b: &mut Builder, i: usize, tip: V3, way: V3, path: Path, s: f32| {
        let p = &b.parts[i];
        let (pp, pq) = path.at(p.pos, p.rot, s);
        let (l, d) = (pq.inv(tip - pp), pq.inv(way));
        let k = d.main();
        b.parts[i].param = [l.x, l.y, l.z, (k as f32 + 1.0) * d[k].signum()];
    };
    let (go_arm, go_gate, go_shut, go_bridge) = (Path::Slide(v(0.0, 0.0, ARM_FRONT - ARM_MARK)), Path::Slide(v(0.0, 1.5, 0.0)), Path::Slide(v(0.0, 0.62, 0.0)), Path::Slide(v(0.0, 0.0, -2.0)));
    let zw = ZF - 0.16;
    let s_gate = stop(&mut b, "Gate stop", v(-1.05, -1.75, zw), -Z, w_low, v(-0.12, 0.5, -0.2));
    let p_gate = pin(&mut b, "Gate pin", v(gx - 0.71, -1.05, -3.905), Z, vec![(v(gx - 1.05, -1.05, -4.42), v(0.23, 0.07, 0.07)), (v(gx - 1.24, -1.05, -4.06), v(0.07, 0.07, 0.31))], w_low, v(-1.3, -1.05, -3.9));
    let s_shut = stop(&mut b, "Shutter stop", v(-1.4, 2.0, zw), -Z, w_up, v(0.0, 0.5, -0.2));
    let p_shut = pin(&mut b, "Shutter pin", v(0.96, 2.13, -3.905), Z, vec![(v(1.17, 2.13, -4.42), v(0.11, 0.07, 0.07)), (v(1.24, 2.23, -4.06), v(0.07, 0.17, 0.31))], w_up, v(1.24, 2.7, -3.9));
    let s_bridge = stop(&mut b, "Bridge stop", v(-1.15, -2.3, -8.28), -Z, bow, v(0.0, 0.5, -0.2));
    let p_bridge = pin(&mut b, "Bridge pin", v(0.62, -3.51, -9.1), -X, vec![(v(0.88, -3.73, -9.1), v(0.045, 0.32, 0.13))], rails[1], v(0.88, -4.4, -9.1));
    let (mut s_arm, mut p_arm) = ([0; 2], [0; 2]);
    for (s, &x) in SIDES.iter().enumerate() {
        let y = [2.3f32, -2.3][s];
        s_arm[s] = stop(&mut b, ["First arm stop", "Second arm stop"][s], v(x * 1.6, [1.25, -1.2][s], RACK_END + 0.07), Z, ends[s], v(0.0, 0.5, 0.2));
        let (tip, way) = (v(x * 0.5, y, ARM_MARK), v(-x, 0.0, 0.0));
        p_arm[s] = pin(&mut b, ["First arm pin", "Second arm pin"][s], tip, way, vec![(v(x * 1.42, y, 4.12), v(0.3, 0.07, 0.07)), (v(x * 1.71, y, 4.3), v(0.07, 0.07, 0.19))], fa, v(x * 1.6, y + 0.3, 4.45));
        socket(&mut b, arms[s], tip, way, go_arm, 0.0);
    }
    socket(&mut b, gate, v(gx - 0.71, -1.05, -3.905), Z, go_gate, 1.0);
    socket(&mut b, shut, v(0.96, 2.13, -3.905), Z, go_shut, 1.0);
    socket(&mut b, bridge, v(0.62, -3.51, -9.1), -X, go_bridge, 0.0);

    for (k, i) in [(1.0, s_arm[0]), (1.0, p_arm[0]), (1.0, s_arm[1]), (1.0, p_arm[1]), (2.0, s_gate), (2.0, p_gate), (2.0, s_shut), (2.0, p_shut), (2.0, s_bridge), (2.0, p_bridge)] { b.parts[i].param[3] = k; }

    // ---- one beat of twelve seconds. The gate is up while arm 2 runs aft, so a visitor can follow it in ----
    b.machines = vec![
        Plan { name: "boarding bridge", broke: "Cut the bridge while it was live", struck: "Hit by the bridge", why: "The boarding bridge hit you and the suit failed. Stop it and pin it before you go into its reach.",
            movers: vec![bridge], holds: rails.to_vec(), path: go_bridge, keys: &[(0.0, 0.0), (2.0, 0.0), (4.5, 1.0), (7.0, 1.0), (9.5, 0.0), (12.0, 0.0)], mark: 0.0, notch: 0.3, slow: 0.6, creep: 0.05, stop: s_bridge, pin: p_bridge, bottle: b2 },
        Plan { name: "day gate", broke: "Cut the day gate while it was live", struck: "Hit by the day gate", why: "The day gate came down on you and the suit failed. Stop it and pin it before you go into its reach.",
            movers: vec![gate], holds: vec![gt], path: go_gate, keys: &[(0.0, 0.0), (1.8, 0.0), (2.8, 1.0), (4.75, 1.0), (5.2, 0.0), (12.0, 0.0)], mark: 1.0, notch: 0.25, slow: 0.4, creep: 0.05, stop: s_gate, pin: p_gate, bottle: b2 },
        Plan { name: "counter shutter", broke: "Cut the counter shutter while it was live", struck: "Hit by the counter shutter", why: "The counter shutter hit you and the suit failed. Stop it and pin it before you go into its reach.",
            movers: vec![shut], holds: vec![ct], path: go_shut, keys: &[(0.0, 1.0), (0.8, 1.0), (1.2, 0.0), (10.2, 0.0), (11.0, 1.0), (12.0, 1.0)], mark: 1.0, notch: 0.22, slow: 0.4, creep: 0.035, stop: s_shut, pin: p_shut, bottle: b2 },
        Plan { name: "first arm", broke: "Cut the first arm while it was live", struck: "Hit by the first arm", why: "The first arm hit you and the suit failed. Stop it and pin it before you go into its reach.",
            movers: vec![arms[0]], holds: vec![tracks[0], ties[0], bufs[0], side[0][0][1], back[0], flat[1][1]], path: go_arm, keys: &[(0.0, 0.0), (1.0, 0.0), (5.0, 1.0), (7.0, 1.0), (11.0, 0.0), (12.0, 0.0)], mark: 0.0, notch: 0.5, slow: 0.6, creep: 0.065, stop: s_arm[0], pin: p_arm[0], bottle: b1 },
        Plan { name: "second arm", broke: "Cut the second arm while it was live", struck: "Hit by the second arm", why: "The second arm hit you and the suit failed. Stop it and pin it before you go into its reach.",
            movers: vec![arms[1]], holds: vec![tracks[1], ties[1], bufs[1], side[1][0][1], back[0], flat[1][1]], path: go_arm, keys: &[(0.0, 1.0), (1.0, 1.0), (5.0, 0.0), (7.0, 0.0), (11.0, 1.0), (12.0, 1.0)], mark: 0.0, notch: 0.5, slow: 0.6, creep: 0.065, stop: s_arm[1], pin: p_arm[1], bottle: b1 },
    ];

    // ---- bow plate and ring frames come in an upper and a lower half, so each fits a bay ----
    for i in [bow, r[0], r[1], r[2], r[3]] {
        let (low, up): (Vec<Prim>, Vec<Prim>) = b.parts[i].prims.drain(..).partition(|q| q.pos.y < 0.0);
        let (at, mut cy) = (b.parts[i].pos, [0.0f32; 2]); // the waist is where the side plates meet
        for (h, mut prims) in [low, up].into_iter().enumerate() {
            cy[h] = [-2.6, 2.6][h];
            for q in &mut prims { q.pos.y -= cy[h]; }
            let p = &b.parts[i];
            let (name, style, bay, mat, tint, rot) = (p.name, p.style, p.bay, p.mat, p.tint, p.rot);
            b.part(name, style, bay, mat, tint, prims, at + v(0.0, cy[h], 0.0), rot);
        }
        let n = b.parts.len() - 2;
        b.parts[i] = Part { src: i, ..b.parts.pop().unwrap() };
        for j in &mut b.joints {
            let h = (j.pos.y >= at.y) as usize;
            if h == 0 { if j.a == i { j.a = n; } else if j.b == i { j.b = n; } }
            for k in &mut j.on { if k.0 == i { k.1.y -= cy[h]; if h == 0 { k.0 = n; } } }
        }
        let (x, z) = if i == bow { (1.6, -8.7) } else { (3.0, b.parts[i].pos.z) };
        for s in SIDES { b.join(i, n, v(s * x, at.y, z)); }
    }

    // ---- what it is worth: boxes full of other people's things, two fine arms and a round door; the tanks are only tin ----
    for p in &mut b.parts {
        p.value *= match p.name { "Box block" => 1.6, "Picking arm" => 9.0, "Round door" => 6.0, "Strongroom panel" | "Back wall" | "Strongroom frame" => 1.7, "Counter desk" | "Signing desk" => 2.0, "Boarding bridge" => 6.0, "Day gate" => 4.0, "Dry tank" => 0.45, "Door canopy" => 3.0, "Side plate" | "Shoulder plate" | "Belly plate" | "Bilge plate" | "Roof plate" => 2.4, _ => 1.0 };
        if p.name == "Round door" { p.mass = 900.0; }
    }

    // ---- a notice, and clamps on the strongroom's inside kept clear of its outer face ----
    for (y, t) in [(-2.3f32, "ARM CONTROLS"), (-2.53, "BEHIND RACKS")] {
        let note = b.bx("Notice plate", Style::Sign, Bay::Workshop, Mat::Steel, polish, v(-1.155, y, -3.785), v(0.62, 0.105, 0.03));
        b.label(note, t);
        b.join(note, w_low, v(-1.9, y, -4.1));
    }
    // flat on the ceiling beside the bar, to be read from below
    for (z, k) in [(-1.4f32, 0usize), (1.9, 1)] {
        let live = b.part("Live plate", Style::Sign, Bay::Workshop, Mat::Steel, polish, bxs(&[(ZERO, v(0.72, 0.13, 0.02))]), v(-0.93, 3.375, z), Q::frame(Y, X));
        b.label(live, "LIVE BAR");
        b.join(live, flat[1][k], v(-0.93, 3.2, z - 1.0));
    }
    let shell: Vec<usize> = side.iter().flatten().flatten().chain(flat.iter().flatten()).chain(&back).copied().collect();
    let within = |p: &Part| p.pos.x.abs() < 1.8 && p.pos.y.abs() < 3.4 && p.pos.z > ZF && p.pos.z < 4.49;
    for j in &mut b.joints {
        let own = |i: usize| shell.contains(&i) || i == ff || i == fa;
        if own(j.a) && own(j.b) || [j.a, j.b].iter().any(|&i| !own(i) && (!within(&b.parts[i]) || b.parts[i].style == Style::Frame)) { continue; }
        for (n, face) in [(v(-j.pos.x.signum(), 0.0, 0.0), VX), (v(0.0, -j.pos.y.signum(), 0.0), VY), (-Z, ZA + 0.15)] {
            let tall = [(X, j.half.x), (Y, j.half.y), (Z, j.half.z)].iter().map(|&(e, h)| j.rot.rot(e).dot(n).abs() * h).sum::<f32>();
            // aiming favours a clamp by 0.12 m over the wall in front of it
            let d = n * (tall + 0.18 - j.pos.dot(n) - face).clamp(0.0, 0.26);
            j.pos += d;
            for k in &mut j.on { k.1 += b.parts[k.0].rot.inv(d); }
        }
    }

    // ---- lights ----
    let (warm, cold) = (v(1.0, 0.8, 0.55) * 5.0, v(0.8, 0.92, 1.0) * 5.0);
    let bounds = |b: &Builder, r: u8| (b.rooms[r as usize].lo, b.rooms[r as usize].hi);
    let (lo, hi) = bounds(&b, hall);
    b.lamp(hood, v(0.0, -0.78, -8.95), v(0.0, -1.0, 0.1), warm * 2.2, v(-9.0, -9.0, -14.0), v(9.0, 9.0, -8.3));
    b.lamp(f_up, v(-0.9, -0.25, -6.6), v(0.2, -1.0, 0.3), warm, lo, hi);
    b.lamp(f_up, v(0.6, -0.25, -4.6), v(0.0, -1.0, -0.2), warm, lo, hi);
    let (lo, hi) = bounds(&b, counter);
    b.lamp(hatch, v(-1.2, 5.15, -6.9), v(0.2, -1.0, 0.5), warm, lo, hi);
    let (lo, hi) = bounds(&b, strong);
    b.lamp(flat[1][0], v(0.75, 3.3, -2.4), v(-0.1, -1.0, -0.1), cold * 2.4, lo, hi);
    b.lamp(flat[1][1], v(0.75, 3.3, 1.2), v(-0.1, -1.0, 0.1), cold * 1.7, lo, hi);
    b.lamp(flat[1][1], v(0.75, 3.3, 3.4), v(-0.1, -1.0, -0.1), warm * 1.6, lo, hi);
    // the walk round the strongroom and the space under it
    let (lo, hi) = (v(-3.4, -5.3, -3.9), v(3.4, 5.2, 4.6));
    for (s, &x) in SIDES.iter().enumerate() {
        let (a, z) = if s == 0 { (lo.x, -1.99) } else { (1.99, hi.x) };
        b.lamp(side[s][1][0], v(x * 2.12, 3.3, -0.6), v(x * 0.7, -1.0, 0.1), warm * 2.6, v(a, lo.y, lo.z), v(z, hi.y, hi.z));
    }
    b.lamp(flat[0][0], v(0.9, -3.75, -0.6), v(-0.2, -1.0, 0.1), warm, lo, v(hi.x, -3.6, hi.z));
    let (lo, hi) = bounds(&b, cabin);
    b.lamp(cl[0][5].unwrap(), v(0.0, 7.3, -5.0), v(0.0, -1.0, -0.4), warm, lo, hi);
    let _ = sk;
    b.finish(6, v(7.5, 4.0, -19.0))
}
