//! Ships are put together sensibly: everything touches, everything is held, everything can be reached.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*};

#[test] fn seams_touch_both_parts() {
    let mut bad = vec![];
    for s in 0..6 {
        let ship = build(s);
        for j in &ship.joints {
            for i in [j.a, j.b] {
                let d = ship.parts[i].sdf(j.pos).0;
                if d > 0.27 { bad.push(format!("{}: {} / {}: {} is {d:.2} m away", SHIPS[s].name, ship.parts[j.a].name, ship.parts[j.b].name, ship.parts[i].name)); }
            }
        }
    }
    assert!(bad.is_empty(), "{} bad seams:\n{}", bad.len(), bad.join("\n"));
}
#[test] fn nothing_floats_free_at_the_start() {
    for s in 0..6 {
        let g = fresh(s, 0);
        let mut seen = vec![false; g.parts.len()];
        let mut q = vec![g.parts.iter().position(|p| p.anchor).expect("no anchor")];
        while let Some(i) = q.pop() {
            if std::mem::replace(&mut seen[i], true) { continue; }
            for j in &g.joints { if j.a == i { q.push(j.b) } else if j.b == i { q.push(j.a) } }
        }
        let loose: Vec<_> = (0..seen.len()).filter(|&i| !seen[i]).map(|i| (i, g.parts[i].name)).collect();
        assert!(loose.is_empty(), "{}: unattached {loose:?}", SHIPS[s].name);
    }
}
/// Solid parts may touch, but one should not sit deep inside another.
#[test] fn parts_do_not_overlap() {
    let mut bad = vec![];
    for s in 0..6 {
        let ship = build(s);
        let mut pts = vec![];
        for (i, p) in ship.parts.iter().enumerate() {
            for (k, q) in ship.parts.iter().enumerate() {
                if i == k || (p.pos - q.pos).len() > p.radius + q.radius { continue; }
                let mut deep = 0.0f32;
                for x in &p.prims { x.samples(&mut pts); for l in &pts { deep = deep.max(-q.sdf(p.pos + p.rot.rot(x.pos + x.rot.rot(*l))).0); } }
                if deep > 0.12 { bad.push(format!("{}: {} is {deep:.2} m inside {}", SHIPS[s].name, p.name, q.name)); }
            }
        }
    }
    bad.sort(); bad.dedup();
    assert!(bad.is_empty(), "{} overlaps:\n{}", bad.len(), bad.join("\n"));
}
/// The blade would take something that holds a lock pin along with seam `k`.
fn clips(g: &Game, k: usize) -> bool { g.rotors.iter().any(|r| r.pinned) && g.cage_risk(k) != 6 && g.fan().1.iter().any(|&m| g.joints[m].alive && g.cage_risk(m) == 6) }
/// Stand somewhere with a clear view of each seam, fire, and see it part, with the ship made safe first.
fn every_seam_can_be_cut(s: usize) {
    {
        let mut g = fresh(s, s.min(4) as u8);
        make_safe(&mut g);
        let (n, mut secs) = (g.joints.len(), 0.0);
        let mut later = std::collections::HashSet::new();
        loop {
            g.core = 0.0;
            let mut left: Vec<usize> = (0..n).filter(|&k| g.joints[k].alive).collect();
            left.sort_by_key(|&k| if g.cage_risk(k) == 6 { 2 } else { later.contains(&k) as u8 });
            if left.is_empty() { break; }
            let Some((k, e)) = left.iter().find_map(|&k| vantage(&g, g.jpos(k), Hit::Joint(k), 77 + k as u32).map(|e| (k, e))) else {
                panic!("{}: buried seams: {:?}", SHIPS[s].name, left.iter().map(|&k| (g.parts[g.joints[k].a].name, g.parts[g.joints[k].b].name)).collect::<Vec<_>>())
            };
            g.eye = e;
            g.vel = ZERO;
            // the blade marks every seam it would cut; turn it if one of them holds a lock pin, or come back to this seam later
            let t = g.jpos(k);
            aim_at(&mut g, t);
            g.step();
            aim_at(&mut g, t);
            if clips(&g, k) { g.key(14, true); g.key(14, false); if clips(&g, k) && later.insert(k) { continue; } }
            g.input.laser = true;
            for _ in 0..600 { if !g.joints[k].alive { break; } let t = g.jpos(k); aim_at(&mut g, t); g.step(); secs += DT; }
            g.input.laser = false;
            calm(&mut g);
        }
        // this player stands anywhere with a view, so a loaded beam may catch them; on a safe ship nothing else may
        let sprung: u32 = g.slips.iter().filter(|x| x.name == "Stood in front of a loaded beam").map(|x| x.count).sum();
        assert!(g.slips.iter().all(|x| x.name == "Stood in front of a loaded beam") && 100.0 - g.suit <= sprung as f32 * 10.0 * g.armour() + 0.1, "{} hurt a careful player: {} {}", SHIPS[s].name, g.suit, g.why);
        println!("{}: {} parts, {n} seams, {secs:.0}s of burning, {:.0} t", SHIPS[s].name, g.parts.len(), g.parts.iter().map(|p| p.mass).sum::<f32>() / 1000.0);
    }
}
#[test] fn seams_of_the_mudlark() { every_seam_can_be_cut(0) }
#[test] fn seams_of_the_paper_heron() { every_seam_can_be_cut(1) }
#[test] fn seams_of_the_tin_orchard() { every_seam_can_be_cut(2) }
#[test] fn seams_of_the_quiet_thunder() { every_seam_can_be_cut(3) }
#[test] fn seams_of_the_winter_assembly() { every_seam_can_be_cut(4) }
#[test] fn seams_of_the_evening_ropewalk() { every_seam_can_be_cut(5) }
