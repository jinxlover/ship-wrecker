//! Ships are put together sensibly: everything touches, everything is held, everything can be reached.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*};

#[test] fn seams_touch_both_parts() {
    let mut bad = vec![];
    for s in 0..N {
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
    for s in 0..N {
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
    for s in 0..N {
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
/// Stand somewhere with a clear view of each seam, fire, and see it part, with the ship made safe first.
fn every_seam_can_be_cut(s: usize) {
    {
        let mut g = fresh(s, s.min(4) as u8);
        make_safe(&mut g);
        let (n, mut secs, mut later, mut boxed) = (g.joints.len(), 0.0, vec![], vec![]);
        // dead legs are opened last here, in a litter of loose parts that a player would have sent off, so they are looked for in the whole ship first
        let mut plain: Vec<usize> = (0..n).filter(|&k| [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Trap) && vantage(&g, g.jpos(k), Hit::Joint(k), 5 + k as u32).is_some()).collect();
        if s == 6 {
            // what lies in the box under the pump room deck is meant to be hidden until that deck is lifted: two clamps on the bed, two dead legs. Each must be in plain view once it is
            let mut g0 = fresh(s, 4);
            let under: Vec<usize> = (0..n).filter(|&k| [g.joints[k].a, g.joints[k].b].iter().any(|&i| { let p = &g.parts[i]; p.name == "Catalyst bed" || p.name == "Dead leg" && p.pos.y < -0.9 && p.pos.z.abs() < 2.0 && p.pos.x.abs() < 1.4 })).collect();
            for p in g0.parts.iter_mut().filter(|p| p.name == "Deck plate" && p.pos.z.abs() < 0.5) { p.alive = false; }
            for &k in &under { assert!(vantage(&g0, g0.jpos(k), Hit::Joint(k), 5 + k as u32).is_some(), "seam {k} is hidden even with the deck lifted"); }
            assert_eq!(under.len(), 4);
            // the bed comes out between two full legs that face it, so its clamps go before them
            boxed = under.iter().copied().filter(|&k| ![g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Trap)).collect();
            plain.extend(under);
        }
        loop {
            g.core = 0.0;
            // a careful player leaves the dead legs till after the rest, and picks a view whose cut does not catch one by accident
            let leg = |g: &Game, k: usize| [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Trap);
            let mut left: Vec<usize> = (0..n).filter(|&k| g.joints[k].alive).collect();
            let loose = |g: &Game| -> Vec<usize> { (0..g.parts.len()).filter(|&i| g.parts[i].alive && !g.joints.iter().any(|j| j.alive && (j.a == i || j.b == i))).collect() };
            // of the legs, those whose spout still faces something bolted on wait until it is loose and can be put aside. Looked at with the litter put aside, as it will be when the leg is opened
            let litter = loose(&g);
            for &i in &litter { g.parts[i].alive = false; }
            let faces: Vec<usize> = left.iter().copied().filter(|&k| leg(&g, k) && g.lands_all(k).into_iter().any(|i| g.spoils(i))).collect();
            for &i in &litter { g.parts[i].alive = true; }
            let order = |g: &Game, k: usize| if later.contains(&k) { 4 } else if !leg(g, k) { boxed.contains(&k) as u8 * 2 } else { 1 + 2 * faces.contains(&k) as u8 };
            left.sort_by_key(|&k| order(&g, k));
            if left.is_empty() { break; }
            // litter is cleared away to reach a leg that is safe to open before one that is not is opened in its stead
            let safe = left.iter().take_while(|&&k| order(&g, k) < 2).count();
            let (mut found, mut cleared) = (None, false);
            for part in [&left[..safe], &left[safe..]] {
                if found.is_none() { found = part.iter().find_map(|&k| vantage(&g, g.jpos(k), Hit::Joint(k), 77 + k as u32).map(|e| (k, e))); }
                if found.is_none() {
                    for &i in &litter { g.parts[i].alive = false; }
                    found = part.iter().filter(|k| plain.contains(k)).find_map(|&k| vantage(&g, g.jpos(k), Hit::Joint(k), 77 + k as u32).map(|e| (k, e)));
                    for &i in &litter { g.parts[i].alive = true; }
                    cleared = found.is_some();
                }
            }
            let Some((k, mut e)) = found else {
                panic!("{}: buried seams: {:?}", SHIPS[s].name, left.iter().map(|&k| (g.parts[g.joints[k].a].name, g.parts[g.joints[k].b].name)).collect::<Vec<_>>())
            };
            let (at, mut aside) = (g.jpos(k), vec![]);
            if leg(&g, k) || cleared {
                // nothing is delivered in this test, so the parts already cut free are put aside while the acid flies, and off whatever they hide
                aside = loose(&g);
                for &i in &aside { g.parts[i].alive = false; }
            }
            if left.iter().any(|&q| q != k && leg(&g, q)) {
                // the marks show what a shot will take: turn the blade, then move, until no other dead leg is among them. No such view: leave it till the legs are open
                let views: Vec<V3> = std::iter::once(e).chain((1..30).filter_map(|t| vantage(&g, at, Hit::Joint(k), 77 + (k + t * 1000) as u32))).collect();
                let mut clean = |e: V3| { g.eye = e; g.vel = ZERO; aim_at(&mut g, at); g.step(); aim_at(&mut g, at); (0..2).any(|_| { g.key(14, true); g.key(14, false); !g.marked.iter().any(|&q| q != k && g.joints[q].alive && leg(&g, q)) }) };
                match views.into_iter().find(|&v| clean(v)) { Some(v) => e = v, None if leg(&g, k) => {} None => { later.push(k); continue; } }
            }
            g.eye = e;
            g.vel = ZERO;
            g.input.laser = true;
            for _ in 0..600 { if !g.joints[k].alive { break; } let t = g.jpos(k); aim_at(&mut g, t); g.step(); secs += DT; }
            g.input.laser = false;
            settle(&mut g);
            for i in aside { g.parts[i].alive = true; }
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
#[test] fn seams_of_the_iron_laundry() { every_seam_can_be_cut(5) }
#[test] fn seams_of_the_cloud_ladle() { every_seam_can_be_cut(6) }
