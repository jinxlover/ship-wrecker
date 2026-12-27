//! Grave Courtesy, a patrol frigate sold without its guns: two armoured hulls one above the other, held apart by two empty gun drums.
//! The design, its reasons and its reviews are in `docs/ships/grave-courtesy.md`.
use super::*;

const HX: f32 = 2.4;
const HY: f32 = 1.65;
/// Height of each hull's centre line above or below the middle of the slot.
const CY: f32 = 3.05;
/// The two gun drums stand at plus and minus this.
const DRUM: f32 = 4.8;

/// Four corners of a slab over one sloping side, moved `off` out from the hull. `up` picks the slope above or below the sharp edge.
fn slope(a: Station, b: Station, x: f32, up: f32, z: (f32, f32), off: f32) -> ([V3; 4], V3) {
    let n = v(HY * x, HX * 0.5 * up, 0.0).norm();
    let at = |z: f32| { let t = (z - a.0) / (b.0 - a.0); (mix(a.1, b.1, t), mix(a.2, b.2, t)) };
    let edge = |z: f32| {
        let (w, h) = at(z);
        let flat = v(x * w * 0.5, a.3 + up * h, z);
        let tip = v(x * w, a.3, z);
        // stop short of the flat, and run out to where the two slopes meet
        (flat + (tip - flat) * 0.07 + n * off, tip + X * (x * off / n.x.abs()))
    };
    let ((f0, t0), (f1, t1)) = (edge(z.0), edge(z.1));
    ([f0, t0, t1, f1], n)
}

pub fn build(mut b: Builder) -> Ship {
    let (sage, red, slate, ink, brass, steel) = (c(0xaab39d), c(0x8a3a26), c(0x565d55), c(0x23272a), c(0xb08d3f), c(0x969ca0));
    let (egg, quilt, green, wood, edge) = (c(0xa9c0bd), c(0x6a4a34), c(0x2f4a3f), c(0x7a5230), c(0xa8391f));
    let o: Outline = vec![(0.5, 1.0), (1.0, 0.0), (0.5, -1.0), (-0.5, -1.0), (-1.0, 0.0), (-0.5, 1.0)];
    let names = [["control room", "crew cabin", "upper engine room"], ["chart room", "shell store", "lower engine room"]];
    let zs = [(-10.3, -2.47), (-2.33, 2.33), (2.47, 7.1)];
    let mut rooms = [[0u8; 3]; 2];
    for h in 0..2 { let cy = [CY, -CY][h]; for r in 0..3 { rooms[h][r] = b.room(names[h][r], v(-2.26, cy - 1.5, zs[r].0), v(2.26, cy + 1.5, zs[r].1), 0.0); } }

    let mut all_sk = vec![];
    let mut all_fr = vec![];
    let mut rails = vec![];
    let mut decks = vec![];
    let mut slabs = vec![];
    for h in 0..2 {
        let (cy, s) = ([CY, -CY][h], [1.0f32, -1.0][h]);
        let r = rooms[h];
        let full = |z: f32| Station(z, HX, HY, cy);
        let st = [Station(-10.4, 0.8, 0.55, cy), full(-7.2), full(-DRUM), full(-2.4), full(2.4), full(DRUM), full(7.2)];
        let (tint_a, tint_b) = [(egg, quilt), (green, wood)][h];
        let _ = tint_b;
        // the way through both hulls runs down the left side
        let d = (-0.75f32, 0.7f32, cy - 0.9, cy + 0.86);
        let stem = b.bulkhead("Stem plate", st[0], &o, 0.0, 0.2, steel, None);
        let f1 = b.ring(st[1], &o, 0.15, slate);
        let f2 = b.ring(st[2], &o, 0.15, slate);
        let w3 = b.bulkhead("Bulkhead", st[3], &o, 0.15, 0.14, tint_a, Some(d));
        let w4 = b.bulkhead("Bulkhead", st[4], &o, 0.15, 0.14, slate, Some(d));
        let f5 = b.ring(st[5], &o, 0.15, slate);
        let stern = b.bulkhead("Stern plate", st[6], &o, 0.0, 0.2, red, None);
        for f in [f2, f5] { b.parts[f].name = "Drum frame"; }
        b.parts[w3].rooms = [r[0], r[1]];
        b.parts[w4].rooms = [r[1], r[2]];
        let fr = [stem, f1, f2, w3, w4, f5, stern];
        // facet that faces the slot, and the one that faces away
        let (inner, outer) = if h == 0 { (2, 5) } else { (5, 2) };
        let sk = b.loft(&st, &o, &fr, &[r[0], r[0], r[0], r[1], r[2], r[2]], |g, i| {
            let p = |name, tint, label| Some(Skin { label, ..skin(name, tint).unwrap() });
            match (h, g, i) {
                (_, 3, i) if i == inner => None,
                (0, 5, 0) | (1, 5, 4) => None,
                // the sides fore and aft of the middle are laid below, in one length past the drum frame
                (_, 1 | 2, 0 | 1 | 3 | 4) => None,
                (_, 4 | 5, 0 | 1 | 3 | 4) if !(h == 0 && i == 0 || h == 1 && i == 4) => None,
                (0, 5, 2) | (1, 1, 2) => p("Belly plate", red, "CHARGE INSIDE"),
                (0, 0, 5) => glazed("Sight window"),
                (0, 3, 5) => p("Escape panel", red, "ESCAPE PANEL"),
                (1, 3, 4) => p("Blow-off panel", red, "BLOW-OFF PANEL"),
                (_, 0, _) => skin("Bow plate", red),
                (_, _, 5) => skin("Roof plate", red),
                (_, _, 2) => skin("Belly plate", red),
                _ => skin("Side plate", red),
            }
        });
        let _ = outer;
        for (a, e, fa, fe, rm) in [(1usize, 3usize, f1, w3, r[0]), (4, 6, w4, stern, r[2])] {
            b.loft(&[st[a], st[e]], &o, &[fa, fe], &[rm], |_, i| if i == 2 || i == 5 || a == 4 && (h == 0 && i == 0 || h == 1 && i == 4) { None } else { skin("Side plate", red) });
        }

        // ---- hatch into the slot: a machined frame between two short plates ----
        let y = cy - s * HY;
        let mut ends = vec![];
        for (z0, z1, w, wz) in [(-2.4f32, -0.93f32, w3, -2.4f32), (0.93, 2.4, w4, 2.4)] {
            let p = [v(-HX * 0.5, y, z0), v(HX * 0.5, y, z0), v(HX * 0.5, y, z1), v(-HX * 0.5, y, z1)];
            let k = b.panel(skin(if h == 0 { "Belly plate" } else { "Roof plate" }, red).unwrap(), p, -Y * s, 0.14, 0.018);
            b.parts[k].rooms = [r[1], NOROOM];
            b.seam(k, w, v(0.0, y + s * 0.07, wz - wz.signum() * 0.05), X, -Y * s, Z, v(0.38, 0.15, 0.13), Kind::Weld, Line::None, false);
            ends.push(k);
        }
        let bar = |x: f32, z: f32, hx: f32, hz: f32| Prim::new(Form::Box, v(hx, 0.13, hz)).at(v(x, 0.0, z), QI);
        let co = b.part("Slot frame", Style::Frame, Bay::Workshop, Mat::Steel, steel, vec![bar(-0.96, 0.0, 0.23, 0.91), bar(0.96, 0.0, 0.23, 0.91), bar(0.0, -0.82, 0.73, 0.09), bar(0.0, 0.82, 0.73, 0.09)], v(0.0, y + s * 0.07, 0.0), QI);
        for (k, z) in [(ends[0], -0.92f32), (ends[1], 0.92)] { for x in [-0.8f32, 0.8] { b.seam(k, co, v(x, y + s * 0.07, z), X, -Y * s, Z, v(0.26, 0.16, 0.13), Kind::Weld, Line::None, false); } }
        let hp = v(0.0, y - s * 0.12, 0.0);
        let ht = b.part("Slot hatch", Style::Door, Bay::Workshop, Mat::Paint, sage, vec![Prim::new(Form::Box, v(0.8, 0.8, 0.05))], hp, Q::axes(X, -Z, Y));
        b.parts[ht].role = Role::Door;
        b.parts[ht].slide = v(0.0, 0.0, 1.66);
        b.parts[ht].rooms = [r[1], NOROOM];
        b.seam(ht, co, hp + v(0.0, s * 0.02, -0.84), X, -Z, Y, v(0.36, 0.12, 0.12), Kind::Bracket, Line::None, false);

        // ---- keel rails and decks ----
        let yk = cy - 1.14;
        for (z0, z1, fa, fb) in [(-7.25f32, -2.49f32, f1, w3), (-2.31, 2.31, w3, w4), (2.49, 7.08, w4, stern)] {
            for x in [-0.95f32, 0.95] {
                let k = b.bx("Hull rail", Style::Beam, Bay::Press, Mat::Paint, ink, v(x, yk, (z0 + z1) * 0.5), v(0.13, 0.14, (z1 - z0) * 0.5));
                b.join(k, fa, v(x * 0.2, yk + 0.2, z0 + 0.6));
                b.join(k, fb, v(x * 0.2, yk + 0.2, z1 - 0.6));
                rails.push(k);
            }
        }
        let n = rails.len();
        for (k, f) in [(n - 6, f2), (n - 5, f2), (n - 2, f5), (n - 1, f5)] { let k = rails[k]; let x = b.parts[k].pos.x; let z = b.parts[f].pos.z; b.join(k, f, v(x * 0.2, yk, z + 0.5)); }
        b.parts[rails[n - 4]].anchor = true;
        if h == 0 { for x in [-1.0f32, 1.0] { b.join(rails[if x < 0.0 { n - 4 } else { n - 3 }], co, v(x * 0.2, yk - 0.4, 0.3)); } }
        // over a drum the upper deck stays open, so its bearing can be reached
        let mut dk = vec![];
        let spans: Vec<(f32, f32, usize)> = if h == 0 { vec![(-7.0, -5.2, 0), (-4.4, -2.5, 0), (-2.3, -0.95, 1), (0.95, 2.3, 1), (2.5, 4.4, 2), (5.2, 7.05, 2)] } else { vec![(-7.0, -2.5, 0), (-2.3, 2.3, 1), (2.5, 7.05, 2)] };
        for (z0, z1, seg) in spans {
            let k = b.bx("Deck plate", Style::Deck, Bay::Press, if h == 1 && seg == 1 { Mat::Wood } else { Mat::Steel }, if h == 1 && seg == 1 { wood } else { slate }, v(0.0, cy - 0.95, (z0 + z1) * 0.5), v(1.2, 0.05, (z1 - z0) * 0.5));
            for x in [-1i32, 1] { b.join(k, rails[n - 6 + seg * 2 + (x > 0) as usize], v(x as f32 * 1.6, cy - 0.95, (z0 + z1) * 0.5 + if x < 0 { -0.25 } else { [[0.25, 0.25, 0.25], [0.0, 0.0, 0.25]][h][seg] } * (z1 - z0))); }
            dk.push(k);
        }
        let da = b.door(["Control room door", "Chart room door"][h], w3, d, 1.0, 1.0, [r[0], r[1]], edge);
        let db = b.door("Engine room door", w4, d, 1.0, 1.0, [r[1], r[2]], edge);
        let _ = (da, db);

        // ---- armour, folded over the sharp edge and held at its ends ----
        for x in [-1.0f32, 1.0] {
            for (g0, g1, name) in [(0usize, 1usize, "Bow slab"), (1, 3, "Armour slab"), (3, 4, "Armour slab"), (4, 6, "Armour slab")] {
                // the yard took three off: over the two holes, and there never was one over the blow-off panel
                if (h, g0, x > 0.0) == (0, 4, true) || (h, g0, x > 0.0) == (1, 4, false) || (h, g0, x > 0.0) == (1, 3, false) { continue; }
                let (a, e) = (st[g0], st[g1]);
                let (z0, z1) = (a.0 + 0.2, e.0 - 0.2);
                let mid = v(x * (a.1 + e.1) * 0.5, cy, (z0 + z1) * 0.5);
                let mut prims = vec![];
                for up in [1.0f32, -1.0] {
                    let (p, n) = slope(a, e, x, up, (z0, z1), 0.4);
                    let k = b.panel(skin("Armour slab", sage).unwrap(), p, n, 0.24, 0.0);
                    let q = b.parts.pop().unwrap();
                    debug_assert_eq!(k, b.parts.len());
                    prims.push(Prim { pos: q.pos - mid, rot: q.rot, ..q.prims[0] });
                }
                let k = b.part(name, Style::Wing, Bay::Press, Mat::Paint, sage, prims, mid, QI);
                b.parts[k].param = [x, g0 as f32, h as f32, slabs.len() as f32 + 1.0];
                for (f, z, e) in [(g0, z0 - 0.09, a), (g1, z1 + 0.09, e)] { b.seam(k, fr[f], v(x * (e.1 + 0.1), cy, z), Y, X * x, Z, v(0.3, 0.17, 0.11), Kind::Bracket, Line::None, false); }
                slabs.push((k, h, g0, x));
            }
        }
        all_sk.push(sk);
        all_fr.push(fr);
        decks.push(dk);

        // ---- engine ----
        let e = b.rod("Frigate engine", Style::Engine, Bay::Workshop, Mat::Steel, steel, v(0.0, cy, 7.34), v(0.0, cy, 10.8), 0.95, 0.95);
        b.join_as(e, stern, v(1.6, cy, 7.4), Kind::Collar, Line::None);
        b.join_as(e, stern, v(-1.6, cy, 7.4), Kind::Collar, Line::None);
        let n = b.bell("Engine bell", v(0.0, cy, 10.82), v(0.0, cy, 12.9), 0.5, 1.15);
        b.join(n, e, v(0.0, cy + s * 1.0, 11.0));
        // ---- fins, jets and sight bar on the side away from the slot ----
        let ya = cy + s * HY;
        for x in [-0.75f32, 0.75] {
            let k = b.bx("Radiator", Style::Radiator, Bay::Press, Mat::Dark, ink, v(x, ya + s * 0.62, 6.0), v(0.05, 0.6, 0.85));
            for z in [5.5f32, 6.5] { b.join(k, all_sk[h][5][if h == 0 { 5 } else { 2 }].unwrap(), v(x * 2.0, ya + s * 0.4, z)); }
            let j = b.rod("Bow jet", Style::Pod, Bay::Workshop, Mat::Dark, ink, v(x, ya + s * 0.02, -6.2), v(x, ya + s * 0.42, -6.2), 0.26, 0.2);
            b.join(j, all_sk[h][1][if h == 0 { 5 } else { 2 }].unwrap(), v(x * 2.2, ya + s * 0.3, -6.2));
        }
        let py = b.rod("Sight post", Style::Pylon, Bay::Press, Mat::Paint, sage, v(0.0, ya + s * 0.01, -DRUM), v(0.0, ya + s * 1.18, -DRUM), 0.2, 0.15);
        b.join_as(py, f2, v(0.0, ya + s * 0.1, -DRUM - 0.8), Kind::Collar, Line::None);
        let bar = b.rod("Sight bar", Style::Mast, Bay::Workshop, Mat::Paint, sage, v(-2.3, ya + s * 1.4, -DRUM), v(2.3, ya + s * 1.4, -DRUM), 0.2, 0.2);
        b.join(bar, py, v(0.0, ya + s * 1.1, -DRUM - 0.8));
        for x in [-1.0f32, 1.0] {
            let g = b.bx("Sight glass", Style::Gauge, Bay::Vault, Mat::Glass, brass, v(x * 2.6, ya + s * 1.4, -DRUM - 0.05), v(0.28, 0.27, 0.33));
            b.join(g, bar, v(x * 2.3, ya + s * 1.4, -DRUM + 0.8));
        }
    }

    // ---- the drums and the ties that pull the hulls down on them ----
    let mut ties = vec![];
    for (di, z) in [-DRUM, DRUM].into_iter().enumerate() {
        let f = [2usize, 5][di];
        let mut ring = vec![];
        for (h, s) in [(0usize, 1.0f32), (1, -1.0)] {
            let k = b.rod("Gun ring", Style::Coil, Bay::Workshop, Mat::Steel, brass, v(0.0, s * 1.1, z), v(0.0, s * 1.385, z), 1.1, 1.1);
            for zz in [-1.0f32, 1.0] { b.join_as(k, all_fr[h][f], v(zz * 2.0, s * 1.2, z), Kind::Collar, Line::None); }
            ring.push(k);
        }
        for d in [-1.0f32, 1.0] {
            let prims = [-46.0f32, 0.0, 46.0].iter().map(|a| {
                let a = a.to_radians();
                let n = v(a.sin(), 0.0, a.cos() * d);
                let x = v(n.z, 0.0, -n.x);
                Prim::new(Form::Plate([-0.4, 0.4, -0.4, 0.4]), v(0.4, 0.07, 1.085)).at(n * 0.98 - Z * (0.62 * d), Q::axes(x, n, x.cross(n)))
            }).collect();
            let w = b.part("Drum wall", Style::Bulkhead, Bay::Press, Mat::Paint, sage, prims, v(0.0, 0.0, z + 0.62 * d), QI);
            for r in &ring { let y = b.parts[*r].pos.y; b.join(w, *r, v(0.0, y * 0.8, z + 1.9 * d)); }
        }
        let cr = b.part("Gun cradle", Style::Cradle, Bay::Workshop, Mat::Steel, steel, vec![
            Prim::new(Form::Cone(0.52, 0.45), v(0.52, 0.52, 0.1)).at(v(0.0, -0.38, 0.0), Q::frame(Y, X)),
            Prim::new(Form::Box, v(0.3, 0.38, 0.07)).at(v(0.0, 0.08, -0.34), QI),
            Prim::new(Form::Box, v(0.3, 0.38, 0.07)).at(v(0.0, 0.08, 0.34), QI)], v(0.0, -0.61, z), QI);
        b.join(cr, ring[1], v(1.6, -0.9, z));
        for x in [-1.3f32, 1.3] {
            let t = b.rod("Drum tie", Style::Truss, Bay::Press, Mat::Steel, steel, v(x, -1.36, z), v(x, 1.36, z), 0.09, 0.09);
            b.join_as(t, all_fr[0][f], v(x * 2.0, 1.0, z), Kind::Collar, Line::None);
            b.join_as(t, all_fr[1][f], v(x * 2.0, -1.0, z), Kind::Collar, Line::None);
            // one of each pair still has its charge: fore on the right near the top, aft on the left near the bottom
            let y = if di == 0 { 0.8 } else { -0.8 };
            if (di == 0) == (x > 0.0) { ties.push((t, v(x + x.signum() * 0.235, y, z))); }
        }
    }

    // ---- sprung slab over the escape panel ----
    let top = CY + HY;
    let mut posts = vec![];
    for (z, f) in [(-2.4f32, 3usize), (2.4, 4)] {
        let k = b.bx("Slab post", Style::Pylon, Bay::Press, Mat::Paint, sage, v(0.0, top + 0.26, z), v(0.98, 0.25, 0.09));
        b.join(k, all_fr[0][f], v(0.0, top + 0.1, z * 1.6));
        posts.push(k);
    }
    let leaf = |x: f32| Prim::new(Form::Box, v(0.545, 0.12, 2.5)).at(v(x, 0.0, 0.0), QI);
    // skirts close the long sides, so nothing can reach the charge below until the slab is off
    let skirt = |x: f32| Prim::new(Form::Box, v(0.045, 0.235, 2.48)).at(v(x, -0.355, 0.0), QI);
    let roof = b.part("Roof slab", Style::Wing, Bay::Press, Mat::Paint, sage, vec![leaf(-0.545), leaf(0.545), skirt(-1.05), skirt(1.05)], v(0.0, top + 0.64, 0.0), QI);
    b.parts[roof].param = [0.0, 3.0, 2.0, 0.0];
    for (k, z) in [(posts[0], -4.0f32), (posts[1], 4.0)] { b.join(roof, k, v(0.0, top + 0.4, z)); }

    // the yard's second arm takes hold here
    let lug = b.bx("Clamp lug", Style::Cradle, Bay::Press, Mat::Steel, steel, v(0.0, top + 0.17, DRUM), v(0.32, 0.16, 0.2));
    b.join(lug, all_fr[0][5], v(0.0, top + 0.1, DRUM - 0.9));

    // ---- boarding gear on the right ----
    let co = b.parts.iter().enumerate().filter(|p| p.1.name == "Slot frame").map(|p| p.0).collect::<Vec<_>>();
    let gw = b.bx("Gangway", Style::Truss, Bay::Press, Mat::Paint, brass, v(1.18, -1.2, 0.6), v(0.3, 0.07, 1.7));
    b.join(gw, co[1], v(2.0, -1.1, 0.4));
    b.join(gw, co[1], v(0.7, -0.7, 0.4));
    let sl = b.rod("Search lamp", Style::Gauge, Bay::Workshop, Mat::Steel, ink, v(0.95, 1.13, 0.0), v(1.4, 1.02, 0.0), 0.14, 0.19);
    b.join(sl, co[0], v(1.0, 1.0, -0.7));
    for &(k, h, g, x) in &slabs { if g == 3 && x > 0.0 {
        let cy = [CY, -CY][h];
        let f = b.rod("Fender", Style::Fender, Bay::Press, Mat::Rubber, ink, v(3.03, cy, -1.5), v(3.03, cy, 1.5), 0.15, 0.15);
        for z in [-1.0f32, 1.0] { b.join(f, k, v(3.0, cy + 0.6, z)); }
    } }

    // ---- control room ----
    let floor = |h: usize| [CY, -CY][h] - 0.9;
    let y0 = floor(0) + 0.005;
    let d0 = decks[0][0];
    for x in [-0.62f32, 0.62] {
        let k = b.bx("Gun desk", Style::Console, Bay::Workshop, Mat::Dark, green, v(x, y0 + 0.5, -6.35), v(0.4, 0.5, 0.42));
        b.join(k, d0, v(x * 1.9, y0 + 0.3, -6.0));
    }
    for x in [-0.62f32, 0.85] {
        let s = b.bx("Seat", Style::Seat, Bay::Workshop, Mat::Dark, quilt, v(x, y0 + 0.45, -5.52), v(0.28, 0.45, 0.3));
        b.join(s, d0, v(x * 1.9, y0 + 0.3, -5.52));
    }
    let lk = b.bx("Chart locker", Style::Locker, Bay::Vault, Mat::Paint, egg, v(0.95, y0 + 0.7, -3.92), v(0.36, 0.7, 0.33));
    b.join(lk, decks[0][1], v(0.1, y0 + 0.3, -3.92));
    let board = b.bx("Charge board", Style::Breaker, Bay::Workshop, Mat::Paint, ink, v(0.9, CY + 0.35, -2.56), v(0.42, 0.34, 0.08));
    b.label(board, "6 FITTED");
    b.join(board, all_fr[0][3], v(0.9, CY + 1.0, -2.9));

    // ---- crew cabin ----
    for (y, x, g, zz) in [(CY - 0.25, 1.46f32, 1usize, 0.7f32), (CY + 0.55, 1.2, 0, -0.7)] {
        let k = b.bx("Crew bunk", Style::Bunk, Bay::Workshop, Mat::Dark, quilt, v(x, y, 0.0), v(0.34, 0.24, 0.95));
        b.join(k, all_sk[0][3][g].unwrap(), v(x - 0.2, y + if g == 0 { 0.6 } else { -0.6 }, zz));
        b.join(k, all_sk[0][3][g].unwrap(), v(x - 0.2, y + if g == 0 { 0.6 } else { -0.6 }, -zz * 0.6));
    }
    let l1 = b.bx("Locker", Style::Locker, Bay::Vault, Mat::Paint, brass, v(0.92, y0 + 0.75, 1.65), v(0.36, 0.75, 0.42));
    b.join(l1, decks[0][3], v(0.1, y0 + 0.3, 1.6));
    let tb = b.bx("Mess table", Style::Table, Bay::Workshop, Mat::Wood, wood, v(0.72, y0 + 0.37, -1.6), v(0.42, 0.37, 0.45));
    b.join(tb, decks[0][2], v(-0.2, y0 + 0.2, -1.6));

    // ---- engine rooms ----
    for h in 0..2 {
        let (y, d) = (floor(h) + 0.005, *decks[h].last().unwrap());
        for (z, d) in [(3.5f32, decks[h][[4, 2][h]]), ([5.67, 4.95][h], d)] {
            let p = b.rod("Fuel pump", Style::Pump, Bay::Workshop, Mat::Paint, [slate, green][h], v(0.75, y, z), v(0.75, y + 0.95, z), 0.42, 0.42);
            b.join(p, d, v(-0.1, y + 0.3, z));
        }
        if h == 0 {
            let a = b.bx("Air scrubber", Style::Pump, Bay::Workshop, Mat::Paint, egg, v(-0.7, y + 0.5, 6.35), v(0.45, 0.5, 0.45));
            b.join(a, d, v(0.2, y + 0.3, 6.3));
        } else {
            let a = b.rod("Water tank", Style::Tank, Bay::Workshop, Mat::Steel, steel, v(0.7, y + 0.42, 5.75), v(0.7, y + 0.42, 7.0), 0.4, 0.4);
            b.join(a, d, v(-0.2, y + 0.3, 6.3));
        }
    }

    // ---- chart room ----
    let y1 = floor(1) + 0.005;
    let d1 = decks[1][0];
    let ct = b.bx("Chart table", Style::Table, Bay::Workshop, Mat::Wood, wood, v(0.25, y1 + 0.42, -6.1), v(0.7, 0.42, 0.6));
    b.join(ct, d1, v(-0.9, y1 + 0.2, -6.0));
    let s = b.bx("Seat", Style::Seat, Bay::Workshop, Mat::Dark, quilt, v(0.1, y1 + 0.45, -4.95), v(0.28, 0.45, 0.3));
    b.join(s, d1, v(-0.6, y1 + 0.3, -4.95));
    for (z, n) in [(-4.3f32, "Chart rack"), (-3.2, "Chart rack")] {
        let k = b.bx(n, Style::Locker, Bay::Vault, Mat::Wood, wood, v(0.98, y1 + 0.75, z), v(0.32, 0.75, 0.48));
        b.join(k, d1, v(0.2, y1 + 0.3, z));
    }
    // ---- shell store ----
    for z in [-1.2f32, 1.2] {
        let k = b.bx("Shell rack", Style::Tray, Bay::Workshop, Mat::Wood, wood, v(1.1, y1 + 0.72, z), v(0.28, 0.72, 0.95));
        b.join(k, decks[1][1], v(0.2, y1 + 0.3, z));
    }

    // ---- the charges ----
    let mut at: Vec<(usize, V3, V3)> = ties.iter().map(|&(t, p)| (t, p, X * p.x.signum())).collect();
    at.push((all_sk[0][3][5].unwrap(), v(0.0, top + 0.14, 0.0), Y));
    let bl = all_sk[1][3][4].unwrap();
    let inn = -b.parts[bl].rot.rot(Y);
    let inn = if inn.x < 0.0 { -inn } else { inn };
    at.push((bl, b.parts[bl].pos + inn * 0.22 + Z * 0.9, inn));
    // two on the keel rails, in the low space under a deck: each let one end of a hull go if its keel was bent
    let mut low = vec![];
    for (h, z, deck) in [(1usize, -5.95f32, decks[1][0]), (0, 6.05, *decks[0].last().unwrap())] {
        let p = v(0.61, [CY, -CY][h] - 1.2, z);
        let k = (0..b.parts.len()).find(|&i| b.parts[i].name == "Hull rail" && b.parts[i].pos.x > 0.0 && (b.parts[i].pos - v(0.95, p.y, z)).len() < 2.6).unwrap();
        at.push((k, p, -X));
        low.push(k);
        b.label(deck, "CHARGE BELOW");
    }
    let posts1 = posts[1];
    for (k, p, n) in at {
        let tie = b.parts[k].name == "Drum tie";
        let q = if low.contains(&k) { Q::frame(-Y, X) } else if tie { Q::frame(Y, X) } else { QI };
        let ch = b.part("Release charge", Style::Pod, Bay::Vault, Mat::Paint, edge, vec![Prim::new(Form::Cone(0.13, 0.13), v(0.13, 0.13, 0.2))], p, q);
        b.role(ch, Role::Charge);
        b.parts[ch].on = true;
        b.parts[ch].param = [1.0, 0.0, 0.0, 0.0];
        let side = if tie { Z } else if low.contains(&k) { v(0.0, -0.5, -1.0) } else { X.off(n).norm() };
        b.join_as(ch, k, p + side * 0.8 + n * if low.contains(&k) { -0.2 } else { 0.3 }, Kind::Plug, Line::None);
        // its cable, cut off where the firing box was, and the lead that joins the two
        let (pts, clip, hint) = if tie {
            let (x, s) = (p.x - n.x * 0.235, p.y.signum());
            ([v(x, p.y - s * 0.1, p.z - 0.17), v(x, s * 1.34, p.z - 0.17)], all_fr[if s > 0.0 { 0 } else { 1 }][if p.z < 0.0 { 2 } else { 5 }], v(x, s * 1.5, p.z - 0.8))
        } else if low.contains(&k) {
            ([p + v(0.15, -0.17, -0.1), p + v(0.15, -0.17, 0.8)], k, p + v(0.0, -0.5, 0.75))
        } else if n.y > 0.9 {
            ([v(0.0, top + 0.07, 0.3), v(0.0, top + 0.07, 2.2)], posts1, v(0.5, top + 0.4, 2.2))
        } else {
            let e = p - n * 0.13;
            ([e + Z * 0.3, v(e.x, e.y, 2.24)], all_fr[1][4], e + v(0.5, 0.2, 1.2))
        };
        let run = b.run("Charge cable", Role::Plain, &pts, 0.05, ink);
        b.parts[run].style = Style::Wire;
        b.parts[run].mat = Mat::Rubber;
        b.join(run, clip, hint);
        b.join_as(ch, run, if tie { p - Z * 0.8 } else if low.contains(&k) { p + v(-0.2, -0.7, 0.05) } else { p + Z * 0.6 + n * 0.5 }, Kind::Plug, Line::Firing);
    }

    // ---- lights ----
    let (warm, cold) = (v(1.0, 0.74, 0.45) * 4.5, v(0.65, 0.85, 1.0) * 4.0);
    for h in 0..2 {
        let cy = [CY, -CY][h];
        let l = |b: &Builder, r: usize| { let q = &b.rooms[rooms[h][r] as usize]; (q.lo, q.hi) };
        let (lo, hi) = l(&b, 0);
        b.lamp(all_fr[h][1], v(0.0, cy + 1.1, -7.0), v(0.0, -1.0, 0.4), cold, lo, hi);
        b.lamp(all_fr[h][3], v(0.6, cy + 1.2, -2.6), v(0.0, -0.9, -0.5), warm, lo, hi);
        let (lo, hi) = l(&b, 1);
        b.lamp(all_fr[h][3], v(0.3, cy + 1.2, -2.2), v(0.0, -0.8, 0.6), warm, lo, hi);
        let (lo, hi) = l(&b, 2);
        b.lamp(all_fr[h][5], v(0.0, cy + 1.1, 5.0), v(0.0, -1.0, -0.3), [cold, v(1.0, 0.45, 0.25) * 4.0][h], lo, hi);
    }
    // what the yard pays best for: made charges safe to store, and hand-scraped bearings
    for p in &mut b.parts { p.value *= match p.name { "Release charge" => 8.0, "Gun ring" => 2.0, "Gun cradle" => 3.0, _ => 1.0 }; }
    b.finish(WHICH, v(21.0, 2.5, 13.0))
}
/// Its place in the list.
pub const WHICH: usize = 6;
