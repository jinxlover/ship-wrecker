//! Borrowed Iron, a rival breaker's salvage ship: two hulls welded into one, side jaws and an overhead boom shut on a
//! wreck, cutting gas in two halves that meet at a cross valve behind the cockpit, and engine gas at the stern.
use super::*;

/// What a copper pipe is worth against a steel one.
const COPPER: f32 = 3.0;
/// The wheel on the boom's knee that the winch rope runs over.
const WHEEL: f32 = 0.46;
/// The ship's own cross-section: square on the left, rounded on the right.
const HW: f32 = 3.0;
const HH: f32 = 2.2;
fn outline() -> Outline { vec![(0.45, 1.0), (1.0, 0.5), (1.0, -0.7), (0.75, -1.0), (-1.0, -1.0), (-1.0, 0.05), (-1.0, 1.0)] }

fn boxes(l: &[(V3, V3)], m: V3) -> Vec<Prim> { l.iter().map(|(p, h)| Prim::new(Form::Box, *h).at(*p - m, QI)).collect() }
fn stick(p: V3, q: V3, w: f32, h: f32, m: V3) -> Prim { Prim::new(Form::Box, v(w, h, (q - p).len() * 0.5)).at((p + q) * 0.5 - m, Q::frame(q - p, Y)) }
fn cone(p: V3, q: V3, r0: f32, r1: f32, m: V3) -> Prim { let r = r0.max(r1); Prim::new(Form::Cone(r0, r1), v(r, r, (q - p).len() * 0.5)).at((p + q) * 0.5 - m, Q::frame(q - p, Y)) }

/// A wall across the hull with its own width on each side, because this hull is not the same left and right.
fn wall(b: &mut Builder, name: &'static str, z: f32, inset: f32, th: f32, tint: V3, door: Option<(f32, f32, f32, f32)>) -> usize {
    let (hw, hh) = (HW - inset, HH - inset);
    let right = |y: f32| { let u = y / hh; hw * if u > 0.5 { mix(1.0, 0.45, (u - 0.5) * 2.0) } else if u < -0.7 { mix(1.0, 0.75, (-0.7 - u) / 0.3) } else { 1.0 } };
    let mut ys = vec![-hh, -0.7 * hh, 0.5 * hh, hh];
    if let Some(d) = door { ys.push(d.2); ys.push(d.3); }
    ys.sort_by(f32::total_cmp);
    let q = Q::axes(X, -Z, Y);
    let mut prims = vec![];
    for y in ys.windows(2) {
        let (y0, y1) = (y[0], y[1]);
        if y1 - y0 < 0.02 { continue; }
        let (r0, r1, m) = (right(y0), right(y1), (y0 + y1) * 0.5);
        let mut strip = |a0: f32, b0: f32, a1: f32, b1: f32| {
            let k = (a0 + b0 + a1 + b1) * 0.25;
            let e = [a0 - k, b0 - k, a1 - k, b1 - k];
            let hx = e.iter().fold(0.0f32, |a, b| a.max(b.abs()));
            prims.push(Prim::new(Form::Plate(e), v(hx, th * 0.5, (y1 - y0) * 0.5)).at(v(k, m, 0.0), q));
        };
        match door {
            Some(d) if m > d.2 && m < d.3 => { strip(-hw, d.0 - d.1, -hw, d.0 - d.1); strip(d.0 + d.1, r0, d.0 + d.1, r1); }
            _ => strip(-hw, r0, -hw, r1),
        }
    }
    b.part(name, Style::Bulkhead, Bay::Press, Mat::Paint, tint, prims, v(0.0, 0.0, z), QI)
}
/// Move everything built since `p0` and `j0` as one piece.
fn place(b: &mut Builder, p0: usize, j0: usize, to: V3, q: Q) {
    for p in &mut b.parts[p0..] { p.pos = to + q.rot(p.pos); p.rot = q.mul(p.rot); }
    for j in &mut b.joints[j0..] { j.pos = to + q.rot(j.pos); j.rot = q.mul(j.rot); }
}

pub fn build(mut b: Builder) -> Ship {
    let (ochre, white, liner, green, grey, rust, slate, ink, steel, red, yellow, brass) = (c(0xa8702c), c(0xb8b3a4), c(0x7a2d25), c(0x4b6650), c(0x7d868a), c(0x744029), c(0x474f55), c(0x26292d), c(0x868e92), c(0xa8301f), c(0xb58a22), c(0xa9873f));
    let o = outline();
    let at = |z: f32| Station(z, HW, HH, 0.0);
    let st = [at(-6.4), at(-2.6), at(1.0), at(4.4), at(8.2)];

    // ---- hull ----
    let way = (-1.3f32, 0.75f32, -1.34f32, 1.62f32);
    let fr = [b.ring(st[0], &o, 0.15, rust), b.ring(st[1], &o, 0.15, slate), b.ring(st[2], &o, 0.15, slate), wall(&mut b, "Hold wall", 4.4, 0.15, 0.14, grey, Some(way)), wall(&mut b, "Stern wall", 8.2, 0.02, 0.18, rust, None)];
    let sk = b.loft(&st, &o, &fr, &[], |s, i| {
        let p = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });
        match (s, i) {
            // the hatch: roof and right shoulder of the middle section stay open
            (1, 6) | (1, 0) => None,
            // cargo side: this plate was never put back, so freed pieces can come out of the hold
            (2, 1) => None,
            (0, 0) => p("Hull plate", liner, ""),
            (0, 1) => p("Hull plate", white, ""),
            (0, 4) => p("Hull plate", ochre, ""),
            (0, 5) => p("Hull plate", ochre, "NO ST"),
            (0, 6) => p("Top plate", grey, ""),
            (1, 1) => p("Hull plate", ochre, "HARROW SLIP"),
            (1, 4) => p("Hull plate", rust, ""),
            (1, 5) => p("Hull plate", white, "HARROW SLIP"),
            (2, 0) => p("Hull plate", green, ""),
            (2, 4) => p("Hull plate", grey, "LINE 4"),
            (2, 5) => p("Hull plate", white, "RVICE"),
            (2, 6) => p("Top plate", rust, ""),
            (3, 0) => p("Hull plate", white, ""),
            (3, 1) => p("Hull plate", grey, ""),
            (3, 4) => p("Hull plate", green, ""),
            (3, 5) => p("Hull plate", green, ""),
            (3, 6) => p("Top plate", ochre, "HS-9"),
            (_, 2) => p("Bottom plate", if s % 2 == 0 { slate } else { rust }, ""),
            _ => p("Bottom plate", if s % 2 == 0 { ink } else { slate }, ""),
        }
    });
    let (front_roof, aft_roof, stern_roof) = (sk[0][6].unwrap(), sk[2][6].unwrap(), sk[3][6].unwrap());
    let keel = b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Paint, ink, v(0.0, -1.65, -1.105), v(0.28, 0.17, 5.415));
    let keel2 = b.bx("Keel beam", Style::Beam, Bay::Press, Mat::Paint, ink, v(0.0, -1.65, 6.29), v(0.28, 0.17, 1.8));
    b.parts[keel].anchor = true;
    for (k, f, z, x) in [(keel, fr[0], -6.0, 1.0f32), (keel, fr[1], -2.2, -1.0), (keel, fr[2], 1.4, 1.0), (keel, fr[3], 4.0, -1.0), (keel2, fr[3], 4.9, 1.0), (keel2, fr[4], 7.7, -1.0)] { b.join(k, f, v(0.95 * x, -1.62, z)); }
    // the floors stop short of the frames, so the keel clamps show through the gaps
    let mut deck = vec![];
    for (z0, z1, fa, fb) in [(-6.5f32, -2.85f32, fr[0], fr[1]), (-2.35, 0.75, fr[1], fr[2]), (1.25, 4.3, fr[2], fr[3]), (4.5, 8.08, fr[3], fr[4])] {
        let d = b.bx("Hold floor", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.04, -1.42, (z0 + z1) * 0.5), v(2.58, 0.05, (z1 - z0) * 0.5));
        b.join(d, fa, v(-2.5, -1.15, z0 + 0.1));
        b.join(d, fb, v(2.55, -1.15, z1 - 0.1));
        deck.push(d);
    }
    // where the square half meets the round half: heavy straps over the join
    for (r, sh, z, h) in [(aft_roof, sk[2][0].unwrap(), 2.7f32, 1.45f32), (stern_roof, sk[3][0].unwrap(), 6.3, 1.6)] {
        // bent over the edge: one leaf on the roof, one down the shoulder
        let (edge, d, n) = (v(1.35, 2.2, z), v(0.832, -0.555, 0.0), v(0.555, 0.832, 0.0));
        let m = edge + Y * 0.05;
        let s = b.part("Join strap", Style::Pod, Bay::Press, Mat::Paint, grey, vec![
            Prim::new(Form::Box, v(0.17, 0.04, h)).at(edge + v(-0.15, 0.05, 0.0) - m, QI),
            Prim::new(Form::Box, v(0.17, 0.04, h)).at(edge + d * 0.17 + n * 0.05 - m, Q::axes(d, n, Z))], m, QI);
        b.join(s, r, v(0.7, 2.6, z - h + 0.4));
        b.join(s, sh, v(2.1, 2.2, z + h - 0.4));
    }
    for (k, x, y, z, hy, hz, t, tilt) in [(sk[2][5].unwrap(), -1.0f32, 0.42f32, 3.55f32, 0.25f32, 0.42f32, slate, 0.07f32), (sk[3][1].unwrap(), 1.0, -0.35, 5.6, 0.7, 0.6, ochre, -0.05),
        (sk[1][4].unwrap(), -1.0, -1.05, -0.75, 0.42, 0.8, slate, 0.08), (sk[3][5].unwrap(), -1.0, 1.35, 5.5, 0.36, 0.3, white, -0.12), (sk[3][4].unwrap(), -1.0, -1.1, 6.7, 0.52, 0.62, rust, 0.06)] {
        let q = Q::axis(X, tilt).mul(Q::axes(Z * -x, X * x, -Y));
        let i = b.part("Patch plate", Style::Skin, Bay::Press, Mat::Paint, t, vec![Prim::new(Form::Box, v(hz, 0.045, hy))], v(x * 3.05, y, z), q);
        b.join_as(i, k, v(x * 3.4, y + hy + 0.2, z), Kind::Weld, Line::None);
    }

    // ---- mouth: a heavy frame, a ramp with rollers ----
    let mz = -6.85f32;
    let beam = |b: &mut Builder, name, tint, p: V3, h: V3| b.bx(name, Style::Beam, Bay::Press, Mat::Paint, tint, p, h);
    let sill = beam(&mut b, "Mouth sill", rust, v(0.0, -1.75, mz), v(3.55, 0.24, 0.3));
    let posts = [beam(&mut b, "Mouth post", ochre, v(-3.2, 0.545, mz), v(0.3, 2.045, 0.3)), beam(&mut b, "Mouth post", liner, v(3.2, 0.545, mz), v(0.3, 2.045, 0.3))];
    let head = beam(&mut b, "Mouth head", rust, v(0.0, 2.85, mz), v(3.65, 0.25, 0.3));
    b.join_as(sill, keel, v(0.7, -1.3, -6.5), Kind::Weld, Line::None);
    b.join_as(sill, fr[0], v(1.7, -1.4, -6.5), Kind::Weld, Line::None);
    b.join_as(sill, fr[0], v(-1.7, -1.4, -6.5), Kind::Weld, Line::None);
    for (k, x) in [(0usize, -1.0f32), (1, 1.0)] {
        b.join_as(posts[k], sill, v(x * 2.6, -1.3, -7.3), Kind::Weld, Line::None);
        b.join_as(posts[k], head, v(x * 2.6, 2.4, -7.4), Kind::Weld, Line::None);
        b.join_as(posts[k], fr[0], v(x * 2.4, 0.9, -6.5), Kind::Weld, Line::None);
    }
    let mut rails = vec![];
    for x in [-1.3f32, 1.3] {
        let r = beam(&mut b, "Ramp rail", slate, v(x, -1.86, -9.3), v(0.13, 0.14, 2.13));
        b.join_as(r, sill, v(x * 1.35, -1.9, -7.4), Kind::Weld, Line::None);
        rails.push(r);
    }
    let ramp = b.bx("Ramp plate", Style::Deck, Bay::Press, Mat::Steel, grey, v(0.0, -1.67, -9.25), v(1.55, 0.05, 2.07));
    b.join(ramp, rails[0], v(-1.9, -1.9, -10.6));
    b.join(ramp, rails[1], v(1.9, -1.9, -8.4));
    for z in [-8.35f32, -10.6] {
        let r = b.rod("Ramp roller", Style::Fender, Bay::Workshop, Mat::Rubber, ink, v(-1.4, -1.46, z), v(1.4, -1.46, z), 0.16, 0.16);
        b.join(r, ramp, v(1.0, -1.4, z + 0.5));
        b.join(r, ramp, v(-1.0, -1.4, z + 0.5));
    }

    // ---- the wreck in the jaws ----
    let (p0, j0) = (b.parts.len(), b.joints.len());
    let hex = round(6);
    let ws = [Station(-2.3, 0.75, 0.675, 0.0), Station(0.0, 1.5, 1.35, 0.0), Station(2.4, 1.5, 1.35, 0.0)];
    let wn = b.bulkhead("Wreck nose", ws[0], &hex, 0.0, 0.14, grey, None);
    let wr = [b.ring(ws[1], &hex, 0.15, rust), b.ring(ws[2], &hex, 0.15, rust)];
    for r in wr { b.parts[r].name = "Wreck frame"; }
    b.loft(&ws, &hex, &[wn, wr[0], wr[1]], &[], |s, i| match (s, i) {
        (0, 5) | (1, 5) | (1, 0) => None,
        (_, 1) | (_, 3) => skin("Wreck plate", c(0x55606a)),
        (1, 4) => Some(Skin { label: "K-31", ..skin("Wreck plate", c(0x8a8f8c)).unwrap() }),
        _ => skin("Wreck plate", c(0x8a8f8c)),
    });
    let wd = b.bx("Wreck deck", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, -0.93, 1.15), v(0.72, 0.05, 1.28));
    b.join(wd, wr[0], v(0.5, -0.5, 0.35));
    b.join(wd, wr[1], v(-0.5, -0.5, 2.0));
    let wp = b.bx("Wreck pump", Style::Pump, Bay::Workshop, Mat::Paint, green, v(-0.2, -0.48, 1.0), v(0.38, 0.38, 0.55));
    b.join(wp, wd, v(0.4, -0.6, 1.0));
    place(&mut b, p0, j0, v(0.08, 0.08, -12.3), Q::axis(Z, 0.12).mul(Q::axis(Y, -0.04)));
    for x in [-0.75f32, 0.75] {
        let d = b.bx("Ramp dog", Style::Beam, Bay::Workshop, Mat::Steel, yellow, v(x, -1.24, -9.62), v(0.13, 0.37, 0.14));
        b.join(d, ramp, v(x * 1.6, -1.4, -9.4));
        b.join(d, wr[1], v(x * 1.3, -0.7, -9.4));
    }

    // ---- side jaws ----
    let mut arms = vec![];
    for (k, s, y, tint) in [(0usize, -1.0f32, 0.25f32, yellow), (1, 1.0, -0.45, grey)] {
        let (h, e) = (v(s * 3.95, y, -7.2), v(s * 5.9, y, -9.9));
        let m = h.lerp(e, 0.32); // the hinge is the heavy end
        let dir = (e - h).norm();
        let mut pr = vec![
            stick(h + dir * 0.3, e - dir * 0.2, 0.26, 0.34, m),
            cone(h - Y * 0.55, h + Y * 0.55, 0.42, 0.42, m),
            Prim::new(Form::Box, v(0.05, 0.3, 0.32)).at(v(s * 3.56, y, -6.83) - m, QI),
            cone(e - Y * 0.5, e + Y * 0.5, 0.36, 0.36, m),
            cone(e + v(-s * 0.3, 0.0, 0.0), e + v(-s * 0.95, 0.0, -0.2), 0.12, 0.05, m)];
        // the left arm carries a skirt that keeps scrap off the tank valve behind it while the jaw is shut
        if k == 0 { pr.extend(boxes(&[(v(-4.1, -0.45, -7.72), v(0.06, 0.42, 0.22)), (v(-4.03, -1.25, -7.7), v(0.04, 0.52, 0.52))], m)); }
        let a = b.part("Jaw arm", Style::Jaw, Bay::Workshop, Mat::Paint, tint, pr, m, QI);
        // two hinge clamps: one in front, one on the outer face, the way the arm goes when it is let go
        b.join(a, posts[k], v(s * 3.45, y, -8.2));
        b.seam(a, posts[k], v(s * 3.63, y, -6.68), Z, Y, X, v(0.1, 0.2, 0.05), Kind::Bracket, Line::None, false);
        let (p, q, n) = (v(s * 5.0, y, -12.3), v(s * 3.0, y + 0.1, -13.0), if k == 0 { v(-1.09, 0.6, -13.02) } else { v(1.2, -0.586, -13.015) });
        let m = e.lerp(p, 0.6);
        let d = (p - e).norm();
        let t = if k == 0 { green } else { ochre };
        let mut pr = vec![stick(e + d * 0.38, p, 0.18, 0.3, m), stick(p, q, 0.16, 0.26, m), cone(q, n, 0.2, 0.05, m), cone(p - Y * 0.36, p + Y * 0.36, 0.32, 0.32, m)];
        if k == 1 { pr.push(cone(p.lerp(q, 0.5) + v(-0.1, -0.1, 0.2), v(1.434, -0.574, -12.14), 0.15, 0.05, m)); }
        let claw = b.part("Jaw claw", Style::Jaw, Bay::Workshop, Mat::Paint, t, pr, m, QI);
        b.join(claw, a, v(s * 6.6, y, -10.5));
        let (r0, r1) = (v(s * 3.66, y + 1.35, -6.9), v(s * 5.18, y + 0.52, -8.95));
        let m = (r0 + r1) * 0.5;
        let ram = b.part("Jaw ram", Style::Ram, Bay::Workshop, Mat::Paint, if k == 0 { liner } else { green }, vec![cone(r0, r0.lerp(r1, 0.62), 0.14, 0.14, m), cone(r0.lerp(r1, 0.6), r1, 0.075, 0.075, m)], m, QI);
        b.join(ram, posts[k], v(s * 3.5, y + 1.9, -6.7));
        b.join(ram, a, v(s * 5.4, y + 0.8, -9.1));
        arms.push(a);
    }

    // ---- boom, cable and winch ----
    let (bx, foot, knee) = (0.45f32, v(0.45, 2.85, -3.15), v(0.45, 6.2, -7.7));
    let m = v(bx, 2.6, -3.15);
    let ped = b.part("Boom foot", Style::Beam, Bay::Press, Mat::Paint, rust, boxes(&[(v(bx, 2.31, -3.2), v(0.6, 0.09, 0.5)), (v(bx - 0.46, 2.75, -3.15), v(0.08, 0.36, 0.34)), (v(bx + 0.46, 2.75, -3.15), v(0.08, 0.36, 0.34))], m), m, QI);
    b.join_as(ped, front_roof, v(1.4, 2.5, -3.2), Kind::Weld, Line::None);
    b.join_as(ped, front_roof, v(-0.6, 2.5, -3.2), Kind::Weld, Line::None);
    let m = foot.lerp(knee, 0.4); // the foot is the heavy end
    let d = (knee - foot).norm();
    let boom = b.part("Boom arm", Style::Jaw, Bay::Workshop, Mat::Paint, ochre, vec![stick(foot + d * 0.25, knee - d * 0.25, 0.22, 0.36, m), cone(foot - X * 0.36, foot + X * 0.36, 0.34, 0.34, m), cone(knee - X * 0.5, knee + X * 0.5, 0.42, 0.42, m), cone(v(-0.2, knee.y, knee.z), v(-0.06, knee.y, knee.z), WHEEL, WHEEL, m)], m, QI);
    b.join(boom, ped, v(bx, 3.3, -2.4));
    let (p, q, n) = (v(bx, 5.6, -11.0), v(0.35, 3.0, -13.3), v(0.093, 1.34, -12.3));
    let m = v(bx, 4.8, -11.2);
    let dk = (p - knee).norm();
    let bclaw = b.part("Boom claw", Style::Jaw, Bay::Workshop, Mat::Paint, liner, vec![stick(knee + dk * 0.44, p, 0.18, 0.3, m), stick(p, q, 0.16, 0.26, m), cone(q, n, 0.2, 0.05, m), cone(p - X * 0.34, p + X * 0.34, 0.32, 0.32, m)], m, QI);
    b.join(bclaw, boom, v(bx, 7.0, -8.2));
    let (r0, r1) = (v(1.0, 2.32, -5.4), v(0.8, 4.35, -5.35));
    let m = (r0 + r1) * 0.5;
    let ram = b.part("Boom ram", Style::Ram, Bay::Workshop, Mat::Paint, grey, vec![cone(r0, r0.lerp(r1, 0.62), 0.16, 0.16, m), cone(r0.lerp(r1, 0.6), r1, 0.085, 0.085, m)], m, QI);
    b.join(ram, front_roof, v(1.6, 2.5, -5.5));
    b.join(ram, boom, v(1.2, 4.7, -5.2));
    // the rope comes up behind the knee, over the wheel and down to the wreck; the angle runs from straight aft over the top
    let over = |a: f32| { let a = a.to_radians(); v(-0.13, knee.y + (WHEEL + 0.06) * a.sin(), knee.z + (WHEEL + 0.06) * a.cos()) };
    let m = v(0.1, 2.75, -5.7);
    let win = b.part("Tow winch", Style::Winch, Bay::Workshop, Mat::Paint, slate, vec![
        cone(v(-0.38, 2.8, -5.7), v(0.58, 2.8, -5.7), 0.34, 0.34, m),
        Prim::new(Form::Box, v(0.06, 0.3, 0.26)).at(v(-0.45, 2.53, -5.7) - m, QI), Prim::new(Form::Box, v(0.06, 0.3, 0.26)).at(v(0.65, 2.53, -5.7) - m, QI),
        cone(v(-0.13, 3.0, -5.42), over(24.0) - v(0.0, 0.09, -0.043), 0.045, 0.045, m)], m, QI);
    b.join(win, front_roof, v(-0.9, 2.4, -5.7));
    let hook = v(0.02, 1.38, -9.9);
    let cable = {
        let m = over(160.0).lerp(hook, 0.5);
        let mut pr = vec![cone(over(160.0), hook, 0.045, 0.045, m)];
        for i in 0..5 { let a = 25.0 + i as f32 * 27.0; pr.push(cone(over(a), over(a + 27.0), 0.045, 0.045, m)); }
        b.part("Tow cable", Style::Cable, Bay::Workshop, Mat::Steel, steel, pr, m, QI)
    };
    b.join(cable, boom, v(-0.4, 5.9, -8.4));
    b.join(cable, wr[1], v(-0.4, 1.8, -9.7));

    // ---- cockpit cut off a courier, open at the back ----
    let (p0, j0) = (b.parts.len(), b.joints.len());
    let oc = vec![(0.6, 1.0), (1.0, 0.1), (0.7, -1.0), (-0.7, -1.0), (-1.0, 0.1), (-0.6, 1.0)];
    let cs = [Station(-1.3, 0.6175, 0.52, -0.12), Station(-0.45, 0.95, 0.8, 0.0), Station(1.3, 0.95, 0.8, 0.0)];
    let cn = b.bulkhead("Cockpit nose", cs[0], &oc, 0.0, 0.12, white, None);
    let cr = [b.ring(cs[1], &oc, 0.12, slate), b.ring(cs[2], &oc, 0.12, slate)];
    let ck = b.loft(&cs, &oc, &[cn, cr[0], cr[1]], &[], |s, i| match (s, i) {
        (0, 0) | (0, 4) | (0, 5) | (1, 0) => glazed("Cockpit window"),
        (1, 4) => Some(Skin { label: "XPRESS", ..skin("Cockpit plate", white).unwrap() }),
        (_, 2) => skin("Cockpit plate", ink),
        (1, 5) => skin("Cockpit plate", red),
        _ => skin("Cockpit plate", white),
    });
    let cf = b.bx("Cockpit floor", Style::Deck, Bay::Press, Mat::Steel, slate, v(0.0, -0.5, 0.42), v(0.6, 0.04, 0.86));
    b.join(cf, cr[1], v(0.5, 0.0, 1.0));
    b.join(cf, cr[0], v(-0.5, 0.0, 0.0));
    let desk = b.bx("Flight desk", Style::Console, Bay::Workshop, Mat::Dark, ink, v(0.0, -0.17, -0.12), v(0.5, 0.28, 0.18));
    b.seam(desk, cf, v(0.0, -0.4, 0.12), X, Y, Z, v(0.16, 0.06, 0.05), Kind::Bracket, Line::None, false);
    let seat = b.bx("Pilot seat", Style::Seat, Bay::Workshop, Mat::Rubber, slate, v(-0.2, -0.02, 0.55), v(0.26, 0.43, 0.26));
    b.join(seat, cf, v(-0.2, -0.3, 1.1));
    place(&mut b, p0, j0, v(-2.02, 3.03, -4.9), Q::axis(Y, -0.09));
    b.join_as(ck[1][2].unwrap(), front_roof, v(-1.0, 2.3, -4.4), Kind::Weld, Line::None);
    b.join_as(ck[1][2].unwrap(), front_roof, v(-2.0, 2.4, -3.2), Kind::Weld, Line::None);

    // ---- tanks 1 and 2 ----
    let valve = |b: &mut Builder, name, p: V3, h: f32| { let i = b.bx(name, Style::Valve, Bay::Workshop, Mat::Paint, red, p, v(h, h, h)); b.role(i, Role::FuelValve); i };
    let t1 = b.rod("Gas tank", Style::Tank, Bay::Workshop, Mat::Paint, white, v(3.95, -0.5, -5.88), v(3.95, -0.5, -2.2), 0.62, 0.62);
    let t2p = v(-3.75, -1.1, -4.1);
    let t2 = b.part("Gas tank", Style::Tank, Bay::Workshop, Mat::Paint, green, vec![cone(v(-3.75, -1.1, -5.9), v(-3.75, -1.1, -2.3), 0.56, 0.56, t2p), cone(v(-3.72, -1.25, -7.48), v(-3.72, -1.25, -5.86), 0.085, 0.085, t2p)], t2p, QI);
    for (t, x, y, side) in [(t1, 3.17f32, -0.5f32, [sk[0][1].unwrap(); 2]), (t2, -3.09, -1.1, [sk[0][4].unwrap(); 2])] {
        b.role(t, Role::Tank);
        for (k, z) in [-5.3f32, -3.2].into_iter().enumerate() {
            let s = b.bx("Tank saddle", Style::Beam, Bay::Press, Mat::Steel, slate, v(x, y, z), v((x.abs() - 3.0).max(0.08), 0.3, 0.13));
            b.join(s, side[k], v(x.signum() * 3.3, y + 0.7, z));
            b.join(s, t, v(x.signum() * 3.3, y + 0.7, z + 0.2));
        }
    }
    b.label(t1, "GAS 1");
    b.label(t2, "GAS 2");
    let v1 = valve(&mut b, "Gas valve", v(3.95, -0.5, -6.1), 0.19);
    b.join_as(v1, t1, v(4.5, -0.2, -6.0), Kind::Collar, Line::Fuel);
    let v2 = valve(&mut b, "Gas valve", v(-3.6, -1.25, -7.69), 0.17);
    b.seam(v2, t2, v(-3.72, -1.2, -7.5), X, Y, Z, v(0.13, 0.12, 0.08), Kind::Collar, Line::Fuel, false);
    // a box round the second valve, open only towards the jaw's skirt; the pipes go through its walls
    let (w, m) = (0.03f32, v(-3.55, -1.25, -7.7));
    // back wall round the tank's neck, inner wall round the line
    let (h, p, q) = (0.43f32, 0.052f32, 0.189f32);
    let mut l = vec![(v(m.x, -0.88, m.z), v(h, 0.08, h)), (v(m.x, m.y - h + w, m.z), v(h, w, h)), (v(m.x, m.y, m.z - h + w), v(h, h - 2.0 * w, w))];
    let back = m.z + h - w;
    l.extend([(v(m.x, m.y + p + q - w, back), v(h, q - w, w)), (v(m.x, m.y - p - q + w, back), v(h, q - w, w)), (v((m.x + h - 3.668) * 0.5, m.y, back), v((m.x + h + 3.668) * 0.5, p, w)), (v((m.x - h - 3.772) * 0.5, m.y, back), v((h - m.x - 3.772) * 0.5, p, w))]);
    let side = m.x + h - w;
    l.extend([(v(side, m.y + p + q - w, m.z - w), v(w, q - w, h - w)), (v(side, m.y - p - q + w, m.z - w), v(w, q - w, h - w)), (v(side, m.y, m.z - (p + h - w) * 0.5), v(w, p, (h - p - w) * 0.5)), (v(side, m.y, m.z + (p + h - w) * 0.5), v(w, p, (h - p - w) * 0.5))]);
    let vb = b.part("Valve box", Style::Beam, Bay::Workshop, Mat::Paint, rust, boxes(&l, m), m, QI);
    b.parts[vb].style = Style::Pod;
    b.seam(vb, v2, v(-3.6, -1.02, -7.7), X, Z, Y, v(0.14, 0.1, 0.04), Kind::Bracket, Line::None, false);

    // ---- hatch beams, gas locker, stacks and the brace over them ----
    let mut hb = vec![];
    for x in [-1.79f32, 1.79] {
        let h = beam(&mut b, "Hatch beam", rust, v(x, 1.66, -0.8), v(0.14, 0.14, 1.65));
        for (f, z) in [(fr[1], -2.2f32), (fr[2], 0.6)] { b.join(h, f, v(x * 1.25, 1.3, z)); }
        hb.push(h);
    }
    let lk = v(0.0, -0.75, -0.78);
    let (y0, y1) = (-1.36f32, -0.14f32);
    let (ym, yh) = ((y0 + y1) * 0.5, (y1 - y0) * 0.5);
    let locker = b.part("Gas locker", Style::Pod, Bay::Workshop, Mat::Paint, liner, boxes(&[
        (v(-0.58, ym, -0.78), v(w, yh, 1.23)), (v(0.58, ym, -0.78), v(w, yh, 1.23)), (v(0.0, ym, 0.42), v(0.55, yh, w)), (v(0.0, y0 + 0.02, -0.78), v(0.55, 0.02, 1.17)),
        (v(0.0, -0.469, -1.98), v(0.55, 0.329, w)), (v(0.0, -1.131, -1.98), v(0.55, 0.229, w)), (v(-0.301, -0.85, -1.98), v(0.249, 0.052, w)), (v(0.301, -0.85, -1.98), v(0.249, 0.052, w))], lk), lk, QI);
    // its clamps are inside, clear of the walls, so nothing outside can reach them
    for (x, z) in [(0.36f32, -1.62f32), (-0.36, -1.62)] { b.seam(locker, deck[1], v(x, -1.26, z), Z, Y, X, v(0.15, 0.04, 0.08), Kind::Bracket, Line::None, false); }
    let t3 = b.rod("Gas tank", Style::Tank, Bay::Workshop, Mat::Paint, ochre, v(0.0, -0.85, -1.38), v(0.0, -0.85, 0.36), 0.42, 0.42);
    b.role(t3, Role::Tank);
    b.label(t3, "GAS 3");
    for x in [0.39f32, -0.39] { b.seam(t3, locker, v(x, -0.6, -0.5), Z, Y, X, v(0.16, 0.07, 0.05), Kind::Bracket, Line::None, false); }
    let v3 = valve(&mut b, "Gas valve", v(0.0, -0.85, -1.59), 0.18);
    b.join_as(v3, t3, v(0.0, -0.3, -1.4), Kind::Collar, Line::Fuel);
    for x in [-1.05f32, 1.05] {
        let m = v(x, -0.75, -0.8);
        let mut l: Vec<(V3, V3)> = (0..13).map(|i| (v(x + ((i * 5) % 4) as f32 * 0.02 - 0.03, y0 + 0.05 + i as f32 * 0.0915, -0.8 + ((i * 7) % 5) as f32 * 0.06 - 0.12), v(0.31 + ((i * 3) % 4) as f32 * 0.012, 0.03 + ((i * 11) % 3) as f32 * 0.006, 0.92 + ((i * 5) % 7) as f32 * 0.022))).collect();
        l.push((v(x, -0.75, -1.45), v(0.4, 0.6, 0.05)));
        l.push((v(x, -0.75, -0.15), v(0.4, 0.6, 0.05)));
        let s = b.part("Plate stack", Style::Beam, Bay::Press, Mat::Rust, if x < 0.0 { grey } else { rust }, boxes(&l, m), m, QI);
        b.parts[s].style = Style::Pod;
        b.join(s, deck[1], v(x * 1.8, -1.2, -0.15));
        b.join(s, deck[1], v(x * 1.8, -1.2, -1.45));
    }
    let (bz, by) = (-0.78f32, 1.62f32);
    let m = v(0.0, 0.25, bz);
    let brace = b.part("Stack brace", Style::Jaw, Bay::Workshop, Mat::Paint, yellow, vec![
        stick(v(-1.62, by, bz), v(1.62, by, bz), 0.1, 0.1, m),
        stick(v(-0.75, 0.0, bz), v(-0.75, by - 0.1, bz), 0.09, 0.09, m), stick(v(0.75, 0.0, bz), v(0.75, by - 0.1, bz), 0.09, 0.09, m),
        stick(v(-0.62, 0.05, bz), v(0.62, by - 0.13, bz), 0.055, 0.055, m),
        Prim::new(Form::Box, v(1.45, 0.05, 1.22)).at(v(0.0, -0.07, bz) - m, QI),
        Prim::new(Form::Box, v(1.4, 0.05, 0.07)).at(v(0.0, 0.03, bz - 0.8) - m, QI), Prim::new(Form::Box, v(1.4, 0.05, 0.07)).at(v(0.0, 0.03, bz + 0.8) - m, QI)], m, QI);
    b.join(brace, hb[0], v(-1.3, by - 0.5, bz));
    b.join(brace, hb[1], v(1.3, by - 0.5, bz));

    // ---- gas, front side: tank 1, both jaw arms, up to the cross valve ----
    // copper pipe goes to the Vault, tanks and valves to the Workshop: joined, they cannot all be paid for, so the lines have to be cleared and cut
    let run = |b: &mut Builder, pts: &[V3], t: V3| {
        let i = b.run("Gas line", Role::FuelLine, pts, 0.075, t);
        let p = &mut b.parts[i];
        (p.bay, p.mat, p.value) = (Bay::Vault, Mat::Copper, p.value * COPPER);
        i
    };
    let (hy, hz) = (3.185f32, -6.95f32);
    let a1 = run(&mut b, &[v(3.95, -0.3, -6.1), v(3.95, hy, -6.1), v(3.95, hy, hz), v(2.6, hy, hz)], brass);
    b.join_as(a1, v1, v(4.5, -0.2, -6.1), Kind::Collar, Line::Fuel);
    b.join(a1, head, v(3.2, 3.6, -6.6));
    let a2 = run(&mut b, &[v(2.6, hy, hz), v(-1.5, hy, hz)], brass);
    b.join(a2, head, v(0.6, 3.5, -6.5));
    let a5 = run(&mut b, &[v(-1.5, hy, hz), v(-4.1, hy, hz), v(-4.1, 0.86, -7.05)], brass);
    b.join(a5, head, v(-2.6, 3.5, -6.5));
    let a3 = run(&mut b, &[v(4.1, hy, -7.08), v(4.1, 0.16, -7.05)], brass);
    let a4 = run(&mut b, &[v(-0.72, hy, -6.87), v(-0.72, hy, -6.35), v(-0.72, 2.3, -6.35), v(-0.72, 2.3, -3.2), v(-0.72, 2.78, -3.2), v(-1.2, 2.78, -3.2)], brass);
    b.join(a4, front_roof, v(-0.4, 2.4, -4.6));
    for (p, q, x) in [(a1, a2, 2.6f32), (a2, a5, -1.5)] { b.seam(p, q, v(x, hy, hz), Z, Y, X, v(0.18, 0.18, 0.14), Kind::Collar, Line::Fuel, false); }
    b.join_as(a3, a1, v(4.5, 3.4, -7.2), Kind::Collar, Line::Fuel);
    b.join_as(a4, a2, v(-0.4, 3.5, -6.7), Kind::Collar, Line::Fuel);
    b.join_as(a5, arms[0], v(-4.6, 1.0, -7.0), Kind::Collar, Line::Fuel);
    b.join_as(a3, arms[1], v(4.6, 0.3, -7.0), Kind::Collar, Line::Fuel);
    let cross = valve(&mut b, "Cross valve", v(-1.45, 2.82, -3.2), 0.24);
    b.label(cross, "CROSS");
    b.seam(cross, a4, v(-1.16, 2.78, -3.2), Z, Y, X, v(0.13, 0.13, 0.06), Kind::Collar, Line::Fuel, false);
    let pa = b.bx("Purge port", Style::Pump, Bay::Workshop, Mat::Paint, c(0xc9a227), v(1.6, hy + 0.27, hz), v(0.2, 0.2, 0.26));
    b.role(pa, Role::Purge);
    b.join_as(pa, a2, v(1.6, 3.3, -7.5), Kind::Collar, Line::Fuel);

    // ---- gas, hold side: tank 2 at the left post, tank 3 in the locker, the torch rack ----
    let tee = v(-2.36, 0.3, -2.25);
    let b0 = run(&mut b, &[v(-3.4, -1.25, -7.7), v(-2.98, -1.25, -7.7), v(-2.98, 0.05, -7.42)], c(0x8c5a34));
    b.seam(b0, v2, v(-3.42, -1.12, -7.7), Z, Y, X, v(0.13, 0.12, 0.08), Kind::Collar, Line::Fuel, false);
    let b1 = run(&mut b, &[v(-2.98, 0.05, -7.42), v(-2.98, 0.4, -7.35), v(-2.45, 0.4, -7.35), v(-2.45, 0.4, -2.9), tee, v(-1.79, 0.3, -2.05), v(-1.79, 0.3, -1.6)], c(0x8c5a34));
    b.join(b1, posts[0], v(-2.4, 0.8, -7.2));
    b.join(b1, fr[1], v(-2.2, 0.8, -2.9));
    b.seam(b0, b1, v(-2.98, 0.05, -7.42), X, -Z, Y, v(0.18, 0.18, 0.14), Kind::Collar, Line::Fuel, false);
    let b2 = run(&mut b, &[v(-1.79, 0.3, -1.6), v(-1.79, 1.1, -1.5), v(-1.79, 1.1, bz)], c(0x8c5a34));
    b.seam(b1, b2, v(-1.79, 0.3, -1.6), X, Y, Z, v(0.18, 0.18, 0.14), Kind::Collar, Line::Fuel, false);
    let b6 = run(&mut b, &[v(-1.79, 1.1, bz), v(-1.79, 1.1, 2.2)], c(0x8c5a34));
    b.seam(b2, b6, v(-1.79, 1.1, bz), X, Y, Z, v(0.18, 0.18, 0.14), Kind::Collar, Line::Fuel, false);
    let b7 = run(&mut b, &[v(-1.79, 1.1, 2.2), v(-1.79, 1.1, 4.3)], c(0x8c5a34));
    b.seam(b6, b7, v(-1.79, 1.1, 2.2), X, Y, Z, v(0.18, 0.18, 0.14), Kind::Collar, Line::Fuel, false);
    let b3 = run(&mut b, &[tee + Y * 0.08, v(-2.36, 2.78, -2.25), v(-2.36, 2.78, -3.2), v(-1.7, 2.78, -3.2)], c(0x8c5a34));
    b.join_as(b3, b1, tee + v(-0.1, 0.4, 0.6), Kind::Collar, Line::Fuel);
    b.seam(b3, cross, v(-1.74, 2.78, -3.2), Z, Y, X, v(0.13, 0.13, 0.06), Kind::Collar, Line::Fuel, false);
    let b4 = run(&mut b, &[v(-2.45, 0.32, -3.12), v(-2.36, -0.85, -3.12), v(-2.36, -0.85, -2.25), v(0.0, -0.85, -2.25), v(0.0, -0.85, -1.8)], c(0x8c5a34));
    b.join_as(b4, b1, v(-2.0, 0.2, -3.3), Kind::Collar, Line::Fuel);
    b.seam(b4, v3, v(0.0, -0.8, -1.79), X, Y, Z, v(0.13, 0.12, 0.08), Kind::Collar, Line::Fuel, false);
    let b5 = run(&mut b, &[v(-1.7, 1.1, 1.6), v(1.5, 1.1, 1.6), v(1.92, 1.42, 1.3), v(1.92, 1.42, bz + 0.56)], c(0x8c5a34));
    b.join_as(b5, b6, v(-1.4, 1.5, 1.5), Kind::Collar, Line::Fuel);
    b.join(b5, fr[2], v(1.4, 1.3, 1.1));
    let rack = b.bx("Torch rack", Style::Locker, Bay::Workshop, Mat::Paint, green, v(2.66, 0.62, -0.25), v(0.18, 0.4, 0.5));
    b.join(rack, sk[1][1].unwrap(), v(2.6, 1.5, 0.1));
    let b8 = run(&mut b, &[v(1.99, 1.42, bz + 0.56), v(2.6, 1.42, bz + 0.56), v(2.6, 1.06, bz + 0.56)], c(0x8c5a34));
    b.seam(b5, b8, v(1.96, 1.42, bz + 0.56), Z, Y, X, v(0.18, 0.18, 0.14), Kind::Collar, Line::Fuel, false);
    b.join_as(b8, rack, v(2.3, 1.3, -0.3), Kind::Collar, Line::Fuel);

    // ---- cargo ----
    let te = b.rod("Taken engine", Style::Engine, Bay::Workshop, Mat::Steel, c(0x46657c), v(1.35, -0.72, 1.5), v(1.35, -0.72, 3.9), 0.62, 0.62);
    for z in [2.1f32, 3.3] { b.seam(te, deck[2], v(0.85, -1.28, z), Z, Y, X, v(0.16, 0.07, 0.09), Kind::Bracket, Line::None, false); }
    let tw = b.part("Taken wing", Style::Wing, Bay::Press, Mat::Paint, white, vec![Prim::new(Form::Plate([-1.15, 1.15, -1.15, 0.45]), v(1.15, 0.05, 1.35))], v(-2.36, -0.2, 2.56), Q::axes(Y, -X, Z));
    b.label(tw, "7-40");
    b.join(tw, deck[2], v(-1.9, -1.1, 2.75));
    b.join(tw, fr[2], v(-2.1, 0.0, 1.0));
    let mut crates = vec![];
    for (n, t, p, h, l) in [("Sorted scrap", ochre, v(1.75, -0.87, -5.2), v(0.55, 0.49, 0.6), "COPPER"), ("Sorted scrap", green, v(1.7, -0.92, -3.7), v(0.5, 0.44, 0.55), "RARE"), ("Sorted scrap", liner, v(-1.95, -0.92, -5.3), v(0.5, 0.44, 0.6), "GLASS")] {
        let k = b.crate_(n, t, p, h);
        b.join(k, deck[0], v(p.x * 0.4, -1.1, p.z));
        b.label(k, l);
        crates.push(k);
    }
    let drum = b.rod("Copper drum", Style::Winch, Bay::Vault, Mat::Copper, c(0x9a5b34), v(-2.35, -0.86, -3.75), v(-1.45, -0.86, -3.75), 0.5, 0.5);
    b.join(drum, deck[0], v(-1.0, -1.2, -3.75));

    // ---- machine room ----
    let gen = b.bx("Generator", Style::Pump, Bay::Workshop, Mat::Paint, grey, v(1.3, -0.72, 6.5), v(0.6, 0.64, 1.0));
    b.join(gen, deck[3], v(0.3, -1.1, 6.5));
    let n2 = v(-2.3, -0.55, 6.6);
    let nitro = b.part("Nitrogen bottles", Style::Tank, Bay::Workshop, Mat::Paint, slate, (0..4).map(|i| { let z = 5.85 + i as f32 * 0.5; cone(v(-2.3, -1.35, z), v(-2.3, 0.35, z), 0.23, 0.23, n2) }).collect(), n2, QI);
    b.join(nitro, deck[3], v(-1.7, -1.1, 6.35));
    b.join(nitro, deck[3], v(-1.7, -1.1, 7.35));
    let pb = b.bx("Purge port", Style::Pump, Bay::Workshop, Mat::Paint, c(0xc9a227), v(-1.79, 1.37, 3.6), v(0.2, 0.2, 0.24));
    b.role(pb, Role::Purge);
    b.join_as(pb, b7, v(-1.3, 1.25, 3.6), Kind::Collar, Line::Fuel);
    b.join(b7, fr[3], v(-1.4, 1.5, 4.2));
    let pump = b.bx("Winch pump", Style::Pump, Bay::Workshop, Mat::Paint, liner, v(-0.45, -0.93, 7.3), v(0.4, 0.43, 0.6));
    b.join(pump, deck[3], v(-0.45, -1.1, 6.4));
    let water = b.rod("Water tank", Style::Tank, Bay::Workshop, Mat::Steel, steel, v(1.5, 0.95, 4.55), v(1.5, 0.95, 8.03), 0.45, 0.45);
    b.join(water, fr[3], v(1.0, 1.3, 4.7));
    b.join(water, fr[4], v(1.0, 1.3, 7.9));

    // ---- stern: three engines that do not match ----
    let m = v(0.0, -0.3, 8.55);
    let mount = b.part("Engine mount", Style::Beam, Bay::Press, Mat::Paint, slate, boxes(&[(v(1.65, -0.95, 8.55), v(0.85, 0.7, 0.24)), (v(-1.9, 0.0, 8.55), v(0.62, 1.8, 0.24)), (v(-0.24, -0.6, 8.55), v(1.04, 0.25, 0.24))], m), m, QI);
    b.join_as(mount, fr[4], v(1.65, 0.3, 8.5), Kind::Weld, Line::None);
    b.join_as(mount, fr[4], v(-1.0, 1.0, 8.5), Kind::Weld, Line::None);
    b.join_as(mount, fr[4], v(-1.0, -1.5, 8.5), Kind::Weld, Line::None);
    let long = b.rod("Long engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(1.7, -0.95, 8.81), v(1.7, -0.95, 12.3), 0.85, 0.85);
    b.join(long, mount, v(1.7, 0.2, 8.6));
    b.join(long, mount, v(0.6, -1.4, 8.7));
    let n = b.bell("Engine bell", v(1.7, -0.95, 12.3), v(1.7, -0.95, 13.9), 0.5, 0.95);
    b.join(n, long, v(2.6, 0.0, 12.6));
    let mut shorts = vec![];
    for y in [1.05f32, -1.05] {
        let e = b.rod("Short engine", Style::Engine, Bay::Workshop, Mat::Paint, if y > 0.0 { ochre } else { red }, v(-1.9, y, 8.81), v(-1.9, y, 10.9), 0.64, 0.64);
        b.join(e, mount, v(-1.9 + 1.0, y + 0.5, 8.7));
        b.join(e, mount, v(-1.9 - 1.0, y - 0.3, 8.7));
        shorts.push(e);
        let n = b.bell("Engine bell", v(-1.9, y, 10.9), v(-1.9, y, if y > 0.0 { 12.0 } else { 12.5 }), 0.36, if y > 0.0 { 0.7 } else { 0.56 });
        b.join(n, e, v(-2.6, y + 0.5, 11.2));
    }
    // two stretched stays hold the long engine straight; the upper one carries a guard plate over the fourth valve
    for (p, q, guard) in [(v(2.86, 0.95, 8.33), v(2.42, -0.3, 11.2), true), (v(2.8, -1.45, 8.33), v(2.62, -1.3, 11.2), false)] {
        let m = (p + q) * 0.5;
        let mut pr = vec![cone(p, q, 0.07, 0.07, m)];
        if guard { pr.push(Prim::new(Form::Box, v(0.035, 0.46, 0.46)).at(v(2.64, 0.95, 8.98) - m, QI)); }
        let s = b.part("Engine stay", Style::Truss, Bay::Workshop, Mat::Paint, yellow, pr, m, QI);
        b.join(s, fr[4], p + v(0.5, 0.3, 0.2));
        b.join(s, long, q + v(0.4, 0.4, 0.2));
    }

    // ---- gas, stern: tank 4 feeds the three engines and nothing else ----
    let blue = c(0x5c7486);
    let vp = v(2.2, 0.95, 8.98);
    let tp = v(1.1, 1.05, 9.75);
    let t4 = b.part("Gas tank", Style::Tank, Bay::Workshop, Mat::Paint, liner, vec![cone(v(1.1, 1.05, 8.56), v(1.1, 1.05, 10.94), 0.5, 0.5, tp), cone(v(1.5, 0.98, 8.98), v(2.03, 0.98, 8.98), 0.085, 0.085, tp)], tp, QI);
    b.role(t4, Role::Tank);
    b.label(t4, "GAS 4");
    let s4 = b.bx("Tank saddle", Style::Beam, Bay::Press, Mat::Steel, slate, v(1.1, 1.05, 8.42), v(0.36, 0.36, 0.12));
    b.join(s4, fr[4], v(0.5, 1.05, 8.3));
    b.join(s4, t4, v(0.5, 1.4, 8.6));
    let v4 = valve(&mut b, "Gas valve", vp, 0.17);
    b.seam(v4, t4, v(2.02, 0.98, 8.98), Z, Y, X, v(0.13, 0.12, 0.08), Kind::Collar, Line::Fuel, false);
    let (h, w, p, q) = (0.36f32, 0.03f32, 0.05f32, 0.155f32);
    let (inner, low) = (vp.x - h + w, vp.y - h + w);
    let l = [
        (v(vp.x, 1.295, vp.z), v(h, 0.105, h)), (v(vp.x, vp.y, vp.z - h + w), v(h, h, w)), (v(vp.x, vp.y, vp.z + h - w), v(h, h, w)),
        // the inner wall, round the neck of the tank
        (v(inner, vp.y + 0.03 + p + q, vp.z), v(w, q, h)), (v(inner, vp.y + 0.03 - p - q, vp.z), v(w, q, h)), (v(inner, vp.y + 0.03, vp.z - p - q), v(w, p, q)), (v(inner, vp.y + 0.03, vp.z + p + q), v(w, p, q)),
        // the floor, round the pipe
        (v(vp.x - p - q, low, vp.z), v(q, w, h)), (v(vp.x + p + q, low, vp.z), v(q, w, h)), (v(vp.x, low, vp.z - p - q), v(p, w, q)), (v(vp.x, low, vp.z + p + q), v(p, w, q))];
    let vb4 = b.part("Valve box", Style::Pod, Bay::Workshop, Mat::Paint, grey, boxes(&l, vp), vp, QI);
    b.seam(vb4, v4, v(2.2, 1.155, 8.98), X, Z, Y, v(0.14, 0.1, 0.04), Kind::Bracket, Line::None, false);
    let c0 = run(&mut b, &[v(2.2, 0.8, 8.98), v(2.2, 0.3, 8.98), v(2.2, 0.3, 10.75), v(2.2, -0.2, 10.75)], blue);
    b.seam(c0, v4, v(2.2, 0.77, 8.98), X, -Z, Y, v(0.13, 0.12, 0.08), Kind::Collar, Line::Fuel, false);
    b.seam(c0, long, v(2.2, -0.22, 10.75), X, -Z, Y, v(0.18, 0.18, 0.1), Kind::Collar, Line::Fuel, false);
    let c1 = run(&mut b, &[v(2.12, 0.3, 9.6), v(-0.6, 0.3, 9.6), v(-0.6, -0.1, 9.6), v(-1.9, -0.1, 9.6), v(-1.9, 0.38, 9.6)], blue);
    b.seam(c1, c0, v(2.1, 0.3, 9.6), Z, Y, X, v(0.18, 0.18, 0.12), Kind::Collar, Line::Fuel, false);
    b.seam(c1, shorts[0], v(-1.9, 0.38, 9.6), X, -Z, Y, v(0.18, 0.18, 0.1), Kind::Collar, Line::Fuel, false);
    b.seam(c1, shorts[1], v(-1.9, -0.29, 9.6), X, -Z, Y, v(0.18, 0.18, 0.14), Kind::Collar, Line::Fuel, false);
    let c2 = run(&mut b, &[v(0.2, 0.3, 9.52), v(0.2, 0.3, 7.8)], blue);
    b.seam(c2, c1, v(0.2, 0.3, 9.5), X, Y, Z, v(0.18, 0.18, 0.1), Kind::Collar, Line::Fuel, false);
    b.join(c2, fr[4], v(0.2, 0.7, 8.5));
    let pc = b.bx("Purge port", Style::Pump, Bay::Workshop, Mat::Paint, c(0xc9a227), v(0.2, 0.3, 7.62), v(0.2, 0.2, 0.22));
    b.role(pc, Role::Purge);
    b.join_as(pc, c2, v(0.2, 0.7, 7.85), Kind::Collar, Line::Fuel);

    // from the port the line goes on to a blanked fitting on the hold wall, so the stern cannot come off whole while its gas is live
    let c3 = run(&mut b, &[v(0.2, 0.54, 7.62), v(0.2, 1.85, 7.62), v(0.2, 1.85, 4.5)], blue);
    b.seam(c3, pc, v(0.2, 0.52, 7.62), X, Z, Y, v(0.13, 0.13, 0.08), Kind::Collar, Line::Fuel, false);
    b.seam(c3, fr[3], v(0.2, 1.85, 4.5), X, Y, Z, v(0.18, 0.18, 0.1), Kind::Collar, Line::Fuel, false);

    // ---- steering pods ----
    for (k, x, y, z) in [(sk[0][5].unwrap(), -1.0f32, 1.7f32, -5.4f32), (sk[0][1].unwrap(), 1.0, 0.65, -3.4), (sk[3][5].unwrap(), -1.0, 1.0, 7.3), (sk[3][1].unwrap(), 1.0, 0.5, 7.3)] {
        let m = v(x * 3.23, y, z);
        let i = b.part("Steering pod", Style::Pod, Bay::Workshop, Mat::Dark, slate, vec![Prim::new(Form::Box, v(0.21, 0.22, 0.34)),
            cone(m + Y * 0.2, m + Y * 0.42, 0.1, 0.17, m), cone(m - Y * 0.2, m - Y * 0.42, 0.1, 0.17, m), cone(m + X * (x * 0.2), m + X * (x * 0.4), 0.1, 0.17, m)], m, QI);
        b.join(i, k, v(x * 3.3, y + 0.2, z + 0.9));
    }

    // ---- lights ----
    let warm = v(1.0, 0.72, 0.42) * 5.0;
    b.lamp(fr[1], v(0.0, 1.75, -2.75), v(0.0, -1.0, -0.4), warm, v(-2.86, -1.5, -6.6), v(2.86, 2.06, -2.6));
    b.lamp(fr[2], v(0.6, 1.75, 1.15), v(0.0, -1.0, 0.4), warm, v(-2.86, -1.5, -2.4), v(2.86, 2.06, 4.33));
    b.lamp(fr[3], v(0.4, 1.7, 4.6), v(0.0, -1.0, 0.5), v(0.75, 0.88, 1.0) * 4.0, v(-2.86, -1.5, 4.47), v(2.86, 2.06, 8.1));
    b.lamp(cr[1], v(-2.0, 3.6, -3.8), v(0.0, -1.0, -0.6), warm * 0.6, v(-3.0, 2.3, -6.2), v(-1.0, 3.8, -3.5));
    b.finish(5, v(12.0, 4.5, -19.0))
}
