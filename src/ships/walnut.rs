//! Plain Walnut, a deposit ship: a steel strongroom held by two end frames in four outside beams, with a thin plain hull round it.
use super::*;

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

fn bxs(l: &[(V3, V3)]) -> Vec<Prim> { l.iter().map(|&(p, h)| Prim::new(Form::Box, h).at(p, QI)).collect() }

pub fn build(mut b: Builder) -> Ship {
    let (stone, dun, primer, ink, polish, brass, green, white, red) = (c(0x918c7d), c(0x6c6455), c(0x7b6852), c(0x2b2d2f), c(0xc6cbcd), c(0xb08d4a), c(0x24332d), c(0xcdc9bd), c(0x9c2f20));
    // corners cut at three quarters; sides split at half height; a slot along the belly for the keel
    let o: Outline = vec![(0.75, 1.0), (1.0, 0.75), (1.0, 0.0), (1.0, -0.75), (0.75, -1.0), (0.1, -1.0), (-0.1, -1.0), (-0.75, -1.0), (-1.0, -0.75), (-1.0, 0.0), (-1.0, 0.75), (-0.75, 1.0)];
    let st = [Station(-8.2, 2.3, 5.4, 0.0), Station(-3.95, 3.45, 5.4, 0.0), Station(-3.25, 3.45, 5.4, 0.0), Station(0.5, 3.45, 5.4, 0.0), Station(4.2, 3.45, 5.4, 0.0)];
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
        if s == 1 || i == 5 || (s, i) == (0, 11) { return None; }
        let p = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });
        match (s, i) {
            (0, 1) | (0, 9) => p("Side plate", stone, "41"),
            (0, _) if i == 2 || i == 8 => skin("Side plate", stone),
            (2, 2) | (2, 8) => skin("Side plate", dun),
            (3, 1) | (3, 9) => p("Side plate", dun, "41"),
            (_, 1) | (_, 2) | (_, 8) | (_, 9) => skin("Side plate", stone),
            (_, 4) | (_, 6) => skin("Belly plate", ink),
            (_, 3) | (_, 7) => skin("Bilge plate", primer),
            (_, 11) => skin("Roof plate", dun),
            _ => skin("Shoulder plate", if s == 3 { primer } else { stone }),
        }
    });
    let od = b.door("Outer door", bow, d_out, -1.0, 1.0, [hall, NOROOM], dun);
    b.label(od, "TWO KEYS");
    let mut kb = |z0: f32, z1: f32| b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Paint, ink, v(0.0, -5.46, (z0 + z1) * 0.5), v(0.3, 0.2, (z1 - z0) * 0.5));
    let keel = [kb(-8.27, -2.41), kb(-2.39, 2.59), kb(2.61, 8.1)];
    b.parts[keel[1]].anchor = true;
    b.join(keel[0], keel[1], v(0.8, -5.46, -2.4));
    b.join(keel[1], keel[2], v(0.8, -5.46, 2.6));
    for (k, f, z, s) in [(0, bow, -8.2, 1.0f32), (0, r[0], -3.95, -1.0), (1, r[2], 0.5, 1.0), (2, r[3], 4.2, 1.0)] { b.join(keel[k], f, v(0.0, -5.1, z + s * 0.8)); }
    // the band ring behind the front mounts stands on the keel by its other face
    b.join(keel[0], r[1], v(0.0, -5.1, -3.25 + 0.8));

    // ---- marble floors ----
    let floor = |b: &mut Builder, name, y: f32, tint| {
        let i = b.part(name, Style::Deck, Bay::Press, Mat::Marble, tint, vec![Prim::new(Form::Plate([-2.12, 2.12, -3.12, 3.12]), v(3.12, 0.05, 2.01))], v(0.0, y, -6.1), QI);
        for x in SIDES { b.join(i, bow, v(x * 1.6, y + 0.6, -7.9)); b.join(i, r[0], v(x * 3.0, y + 0.5, -4.5)); }
        i
    };
    let f_low = floor(&mut b, "Hall floor", -3.5, green);
    let f_up = floor(&mut b, "Counter floor", -0.05, white);

    // ---- strongroom ----
    let end = |b: &mut Builder, z: f32| b.part("Strongroom frame", Style::Slab, Bay::Press, Mat::Steel, polish, bxs(&[(v(-VX + 0.1, 0.0, 0.0), v(0.1, VY, 0.15)), (v(VX - 0.1, 0.0, 0.0), v(0.1, VY, 0.15)), (v(0.0, VY - 0.1, 0.0), v(VX - 0.2, 0.1, 0.15)), (v(0.0, -VY + 0.1, 0.0), v(VX - 0.2, 0.1, 0.15))]), v(0.0, 0.0, z), QI);
    let (ff, fa) = (end(&mut b, ZF), end(&mut b, ZA));
    let (zs, ze, zm) = (ZF + 0.16, ZA - 0.16, 0.5);
    let nums = [["PANEL 01", "PANEL 02"], ["PANEL 03", "PANEL 04"], ["PANEL 05", "PANEL 06"], ["PANEL 07", "PANEL 08"]];
    let mut side = [[[0usize; 2]; 2]; 2]; // [left right][low high][fore aft]
    let mut flat = [[0usize; 2]; 2]; // [floor ceiling][fore aft]
    for (h, &y) in SIDES.iter().enumerate() {
        for (k, (z0, z1)) in [(zs, zm - 0.01), (zm + 0.01, ze)].into_iter().enumerate() {
            let (zc, hz) = ((z0 + z1) * 0.5, (z1 - z0) * 0.5);
            let f = b.bx("Strongroom panel", Style::Slab, Bay::Press, Mat::Steel, polish, v(0.0, y * (VY - 0.1), zc), v(VX - 0.21, 0.1, hz));
            b.label(f, if h == 0 { "PANEL 09" } else { "PANEL 10" });
            b.join(f, [ff, fa][k], v(0.9, y * 4.2, [ZF + 0.4, ZA - 0.4][k]));
            b.join(f, [ff, fa][k], v(-0.9, y * 4.2, [ZF + 0.4, ZA - 0.4][k]));
            flat[h][k] = f;
            for (s, &x) in SIDES.iter().enumerate() {
                let p = b.bx("Strongroom panel", Style::Slab, Bay::Press, Mat::Steel, polish, v(x * (VX - 0.1), y * VY * 0.5, zc), v(0.1, VY * 0.5 - 0.01, hz));
                b.label(p, nums[s * 2 + h][k]);
                b.join(p, [ff, fa][k], v(x * 2.8, y * 1.6, [ZF + 0.4, ZA - 0.4][k]));
                b.join(p, f, v(x * 1.9, y * 4.3, zc));
                side[s][h][k] = p;
            }
        }
        b.join(flat[h][0], flat[h][1], v(0.8, y * 4.2, zm));
    }
    for s in 0..2 { for k in 0..2 { b.join(side[s][0][k], side[s][1][k], v(SIDES[s] * 2.8, 0.0, [-1.6, 2.6][k])); } for h in 0..2 { b.join(side[s][h][0], side[s][h][1], v(SIDES[s] * 2.8, SIDES[h] * 1.0, zm)); } }
    let wall = |b: &mut Builder, name, l: &[(V3, V3)], z: f32, y: f32| { let i = b.part(name, Style::Slab, Bay::Press, Mat::Steel, polish, bxs(l), v(0.0, y, z), QI); i };
    // openings: day gate x 0.65, y -3.0 to -1.5; counter x 0.9, y 1.0 to 1.9
    let hw = VX - 0.21;
    let w_low = wall(&mut b, "Gate wall", &[(v(0.0, -1.5, 0.0), v(hw, 0.19, 0.1)), (v(0.0, 0.945, 0.0), v(hw, 0.745, 0.1)), (v(-(hw + 0.65) * 0.5, -0.555, 0.0), v((hw - 0.65) * 0.5, 0.755, 0.1)), (v((hw + 0.65) * 0.5, -0.555, 0.0), v((hw - 0.65) * 0.5, 0.755, 0.1))], ZF - 0.05, -1.7);
    let w_up = wall(&mut b, "Counter wall", &[(v(0.0, -1.2, 0.0), v(hw, 0.49, 0.1)), (v(0.0, 0.94, 0.0), v(hw, 0.74, 0.1)), (v(-(hw + 0.9) * 0.5, -0.255, 0.0), v((hw - 0.9) * 0.5, 0.455, 0.1)), (v((hw + 0.9) * 0.5, -0.255, 0.0), v((hw - 0.9) * 0.5, 0.455, 0.1))], ZF - 0.05, 1.7);
    for (w, y) in [(w_low, -1.0f32), (w_up, 1.0)] { for x in SIDES { b.join(w, ff, v(x * 1.79, y * 2.4, -4.4)); } }
    b.join(w_low, w_up, v(1.2, 0.0, -4.4));
    let mut back = [0; 2];
    for (h, &y) in SIDES.iter().enumerate() {
        back[h] = b.bx("Back wall", Style::Slab, Bay::Press, Mat::Steel, polish, v(0.0, y * 1.7, ZA + 0.05), v(hw, 1.69, 0.1));
        b.label(back[h], ["PANEL 11", "PANEL 12"][h]);
        for x in SIDES { b.join(back[h], fa, v(x * 1.79, y * 2.2, 5.4)); }
    }
    b.join(back[0], back[1], v(0.4, 0.0, 5.4));

    // ---- boxes: two bays each side, two high, with a gap to stand in ----
    let bays = [(-3.42f32, -1.1f32), (0.1, 2.48)];
    let tags = [["BOXES 001-120", "BOXES 121-240"], ["BOXES 241-360", "BOXES 361-480"]];
    for (s, &x) in SIDES.iter().enumerate() {
        let mut rail = [0; 2];
        for (h, &y) in SIDES.iter().enumerate() {
            rail[h] = b.bx("Rack rail", Style::Beam, Bay::Workshop, Mat::Steel, ink, v(x * 1.5, y * 3.335, -0.47), v(0.2, 0.055, 2.95));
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
        let (f, a) = (b.bx("Thrust beam", Style::Beam, Bay::Press, Mat::Paint, primer, v(x * 4.2, y * 3.0, -1.11), v(0.25, 0.25, 2.89)), b.bx("Thrust beam", Style::Beam, Bay::Press, Mat::Paint, primer, v(x * 4.2, y * 3.0, 4.69), v(0.25, 0.25, 2.89)));
        b.join(f, a, v(x * 5.0, y * 3.0, 1.79));
        b.join(a, arm, v(x * 5.0, y * 3.0, 7.3));
        for (z, fr, bm) in [(ZF, ff, f), (ZA, fa, a)] {
            let m = b.rod("Strongroom mount", Style::Fender, Bay::Workshop, Mat::Steel, polish, v(x * 2.01, y * 3.0, z), v(x * 3.94, y * 3.0, z), 0.13, 0.13);
            b.join(m, fr, v(x * 2.4, y * 3.7, z));
            b.join(m, bm, v(x * 3.6, y * 3.7, z));
        }
    } }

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
    let sign = b.bx("Name plate", Style::Sign, Bay::Vault, Mat::Copper, brass, v(0.0, 3.08, -3.785), v(1.15, 0.2, 0.03));
    b.label(sign, "DUNMARROW DEPOSIT");
    b.join(sign, w_up, v(0.6, 3.6, -4.2));

    // ---- behind the racks: power for the arms, out of sight from the aisle ----
    let mut ends = [0; 2];
    for (s, &x) in SIDES.iter().enumerate() {
        let i = b.bx("Rack end", Style::Slab, Bay::Workshop, Mat::Steel, polish, v(x * 1.495, 0.0, RACK_END + 0.035), v(0.285, 3.38, 0.03));
        for (h, &y) in SIDES.iter().enumerate() { b.join(i, flat[h][1], v(x * 1.0, y * 3.2, RACK_END + 0.5)); }
        b.join(i, side[s][1][1], v(x * 1.6, 1.2, RACK_END + 0.7));
        ends[s] = i;
    }
    let zb = RACK_END + 0.07;
    let wt = c(0x1c1d20);
    let brk = b.bx("Breaker", Style::Breaker, Bay::Workshop, Mat::Paint, c(0xc08a2c), v(-1.5, 0.15, zb + 0.15), v(0.25, 0.35, 0.15));
    b.role(brk, Role::Breaker);
    b.join(brk, ends[0], v(-1.0, 0.15, zb + 0.1));
    for y in [0.93f32, -0.63] {
        let i = b.bx("Battery bank", Style::Battery, Bay::Workshop, Mat::Dark, green, v(-1.5, y, zb + 0.15), v(0.25, 0.41, 0.15));
        b.role(i, Role::Source);
        b.join(i, ends[0], v(-1.0, y, zb + 0.1));
        b.join_as(i, brk, v(-1.5, 0.15 + (y - 0.15) * 0.48, zb + 0.9), Kind::Plug, Line::Power);
    }
    let pump = b.bx("Pressure pump", Style::Pump, Bay::Workshop, Mat::Paint, dun, v(-1.5, 1.9, zb + 0.17), v(0.24, 0.32, 0.17));
    b.join(pump, ends[0], v(-1.0, 1.9, zb + 0.1));
    let run = b.run("Power run", Role::Wire, &[v(-1.17, 0.15, zb + 0.15), v(-1.17, 3.3, zb + 0.15), v(-0.12, 3.3, zb + 0.15)], 0.06, wt);
    b.join_as(run, brk, v(-1.0, 0.0, zb + 0.7), Kind::Plug, Line::Power);
    b.join_as(run, pump, v(-1.0, 1.9, zb + 0.7), Kind::Plug, Line::Power);
    b.join(run, flat[1][1], v(-0.8, 3.1, zb + 0.7));
    let bar = b.bx("Pickup bar", Style::Wire, Bay::Workshop, Mat::Copper, c(0x9a5f3a), v(0.0, 3.34, 0.45), v(0.05, 0.05, 3.9));
    b.parts[bar].role = Role::Wire;
    b.join_as(bar, run, v(-0.2, 3.0, zb + 0.7), Kind::Plug, Line::Power);
    for (z, k) in [(-2.6f32, 0usize), (0.0, 0), (3.4, 1)] { b.join(bar, flat[1][k], v(0.5, 3.2, z)); }

    // ---- machines ----
    for (s, &x) in SIDES.iter().enumerate() {
        let t = b.bx("Arm track", Style::Beam, Bay::Workshop, Mat::Steel, ink, v(x * 0.3, -3.34, 0.46), v(0.08, 0.055, 3.9));
        for (z, k) in [(-2.4f32, 0usize), (0.0, 0), (3.2, 1)] { b.join(t, flat[0][k], v(x * 0.8, -3.2, z)); }
        let y = [-0.6f32, 1.3][s];
        let a = b.part("Picking arm", Style::Arm, Bay::Workshop, Mat::Paint, c(0xc08a2c), bxs(&[(v(0.0, 0.0, -0.26), v(0.17, 3.1, 0.04)), (v(0.0, 0.0, 0.26), v(0.17, 3.1, 0.04)), (v(0.0, -3.19, 0.0), v(0.2, 0.09, 0.3)), (v(0.0, 3.13, 0.0), v(0.2, 0.09, 0.3)), (v(0.0, y, 0.0), v(0.2, 0.24, 0.3))]), v(x * 0.3, 0.0, ARM_MARK), QI);
        b.label(a, ["ARM 1", "ARM 2"][s]);
        b.join(a, t, v(x * 0.8, -3.3, ARM_MARK - 0.7));
        b.join_as(a, bar, v(x * 0.2, 3.0, ARM_MARK - 0.8), Kind::Plug, Line::Power);
    }
    let gt = b.part("Gate track", Style::Truss, Bay::Workshop, Mat::Steel, ink, bxs(&[(v(-0.81, 0.0, 0.0), v(0.045, 1.57, 0.06)), (v(0.81, 0.0, 0.0), v(0.045, 1.57, 0.06)), (v(0.0, 1.62, 0.0), v(0.855, 0.05, 0.06))]), v(0.0, -1.52, -3.82), QI);
    b.join(gt, w_low, v(-1.3, -0.4, -4.2));
    b.join(gt, w_low, v(-1.3, -2.8, -4.2));
    let gate = b.bx("Day gate", Style::Grille, Bay::Workshop, Mat::Steel, polish, v(0.0, -2.25, -3.86), v(0.75, 0.79, 0.045));
    b.label(gate, "STAND CLEAR");
    b.join(gate, gt, v(0.7, -2.9, -4.4));
    b.join(gate, gt, v(-0.7, -1.6, -4.4));
    let ct = b.part("Shutter track", Style::Truss, Bay::Workshop, Mat::Steel, ink, bxs(&[(v(-1.06, 0.0, 0.0), v(0.045, 0.94, 0.06)), (v(1.06, 0.0, 0.0), v(0.045, 0.94, 0.06))]), v(0.0, 1.88, -3.82), QI);
    for x in SIDES { b.join(ct, w_up, v(x * 1.5, 2.3, -4.2)); }
    let shut = b.bx("Counter shutter", Style::Grille, Bay::Workshop, Mat::Steel, polish, v(0.0, 1.45, -3.86), v(1.0, 0.47, 0.045));
    for x in SIDES { b.join(shut, ct, v(x * 0.95, 1.5, -4.4)); }
    let mut rails = [0; 2];
    for (s, &x) in SIDES.iter().enumerate() {
        rails[s] = b.bx("Bridge rail", Style::Beam, Bay::Workshop, Mat::Paint, ink, v(x * 0.73, -3.52, -9.44), v(0.1, 0.11, 1.15));
        b.join(rails[s], bow, v(x * 1.3, -3.9, -8.6));
        b.join(rails[s], bow, v(x * 0.73, -3.1, -8.6));
    }
    let bridge = b.bx("Boarding bridge", Style::Gangway, Bay::Workshop, Mat::Steel, polish, v(0.0, -3.51, -9.47), v(0.62, 0.09, 0.95));
    b.label(bridge, "STAND CLEAR");
    for (s, &x) in SIDES.iter().enumerate() { b.join(bridge, rails[s], v(x * 0.68, -2.9, -9.0)); }

    // ---- lights ----
    let (warm, cold) = (v(1.0, 0.8, 0.55) * 5.0, v(0.8, 0.92, 1.0) * 5.0);
    let bounds = |b: &Builder, r: u8| (b.rooms[r as usize].lo, b.rooms[r as usize].hi);
    let (lo, hi) = bounds(&b, hall);
    b.lamp(f_up, v(-0.9, -0.25, -6.6), v(0.2, -1.0, 0.3), warm, lo, hi);
    b.lamp(f_up, v(0.6, -0.25, -4.6), v(0.0, -1.0, -0.2), warm, lo, hi);
    let (lo, hi) = bounds(&b, counter);
    b.lamp(hatch, v(-1.2, 5.15, -6.9), v(0.2, -1.0, 0.5), warm, lo, hi);
    let (lo, hi) = bounds(&b, strong);
    b.lamp(flat[1][0], v(0.75, 3.3, -2.4), v(-0.1, -1.0, 0.2), cold, lo, hi);
    b.lamp(flat[1][1], v(0.75, 3.3, 1.2), v(-0.1, -1.0, 0.1), cold, lo, hi);
    b.lamp(flat[1][1], v(0.0, 3.3, 3.4), v(0.0, -1.0, -0.1), warm, lo, hi);
    let (lo, hi) = bounds(&b, cabin);
    b.lamp(cl[0][5].unwrap(), v(0.0, 7.3, -5.0), v(0.0, -1.0, -0.4), warm, lo, hi);
    let _ = (red, sk);
    b.finish(5, v(7.5, 4.0, -19.0))
}
