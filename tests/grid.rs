//! The grid must find what a walk over every part and seam would find, at any point of taking a ship apart.
use ship_wrecker::{math::*, ships::*, sim::*};

/// The nearest part and seam along a ray, the long way round.
fn walk(g: &Game, o: V3, d: V3, max: f32) -> (Hit, f32) {
    let (mut hit, mut best) = (Hit::None, max);
    for (i, p) in g.parts.iter().enumerate().filter(|x| x.1.alive) {
        let (pp, pq) = g.pose(i);
        let (lo, ld) = (pq.inv(o - pp), pq.inv(d));
        for q in &p.prims { if let Some((t, _)) = q.ray(q.rot.inv(lo - q.pos), q.rot.inv(ld)) { if t < best { best = t; hit = Hit::Part(i); } } }
    }
    let mut jt = best + 0.12;
    for (k, j) in g.joints.iter().enumerate().filter(|x| x.1.alive) {
        let q = g.jrot(k);
        if let Some((t, _)) = ray_box(q.inv(o - g.seam_at(k, 0.0)), q.inv(d), j.half + v(0.05, 0.05, 0.05)) { if t < jt && t < max { jt = t; best = t; hit = Hit::Joint(k); } }
    }
    (hit, best)
}
#[test]
fn the_grid_finds_what_a_full_walk_finds() {
    for s in [0, 1, 4, BURDOCK, SHADE] {
        let mut g = Game::new();
        g.save.ext.open = !0;
        g.start(s);
        let mut r = Rng(31 + s as u32);
        let mut met = 0;
        for round in 0..90 {
            let live: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].alive).collect();
            if live.is_empty() { break; }
            // cut seams, and now and then a plate across
            g.cut_joint(live[(r.f() * live.len() as f32) as usize % live.len()]);
            if round % 3 == 0 {
                let plates: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.parts[i].half.x > 0.6 && g.parts[i].half.z > 0.6).collect();
                if !plates.is_empty() { let i = plates[(r.f() * plates.len() as f32) as usize % plates.len()]; let (p, q) = g.pose(i); if let Some(c) = g.split_at(i, q.rot(Y), p) { g.cut_part(i, c); } }
            }
            for _ in 0..8 { g.suit = 100.0; g.step(); }
            for _ in 0..32 {
                let (o, d) = (g.eye.lerp(ZERO, r.f()) + r.dir() * r.r(0.0, 9.0), r.dir());
                let (a, w) = (g.cast(o, d, 70.0, false), walk(&g, o, d, 70.0));
                assert!(a.hit == w.0 && (a.t - w.1).abs() < 1e-3 || (a.t - w.1).abs() < 1e-5, "{} round {round}: the grid met {:?} at {}, a full walk {:?} at {}", SHIPS[s].name, a.hit, a.t, w.0, w.1);
                met += (w.0 != Hit::None) as u32;
                // everything close to a point is found
                let near = g.near(o, 1.0);
                for i in (0..g.parts.len()).filter(|&i| g.parts[i].alive) { if g.parts[i].prims.iter().any(|q| { let l = g.local(i, o); q.sdf(q.rot.inv(l - q.pos)).0 < 0.5 }) { assert!(near.contains(&i), "{}: missed {} beside a point", SHIPS[s].name, g.parts[i].name); } }
                let seams = g.seams_near(o, 1.0);
                for k in (0..g.joints.len()).filter(|&k| g.joints[k].alive && (g.seam_at(k, 0.0) - o).len() < 1.0) { assert!(seams.contains(&k), "{}: missed a seam beside a point", SHIPS[s].name); }
            }
            for b in 0..g.bodies.len() { assert_eq!(g.grid.by[b], (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.parts[i].body == b).collect::<Vec<_>>(), "{}: body {b}", SHIPS[s].name); }
            for (k, j) in g.joints.iter().enumerate().filter(|x| x.1.alive) { for i in [j.a, j.b] { assert!(g.grid.links[i].contains(&k), "{}: seam {k} is not on part {i}", SHIPS[s].name); } }
        }
        assert!(met > 300, "{}: only {met} rays met anything", SHIPS[s].name);
    }
}
