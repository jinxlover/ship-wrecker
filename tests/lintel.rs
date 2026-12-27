//! Standing Lintel: five magnets, two circuits, and what they do to each other.
mod common;
use common::*;
use ship_wrecker::{apply_ext, math::*, save_ext, ships::*, sim::*, state};

fn ship() -> usize { SHIPS.iter().position(|s| s.name == "Standing Lintel").unwrap() }
fn named(g: &Game, n: &str) -> usize { g.parts.iter().position(|p| p.alive && p.name == n).unwrap_or_else(|| panic!("no {n}")) }
fn magnet(g: &Game, l: &str) -> usize { g.magnets().into_iter().find(|&m| g.parts[m].label == l).unwrap() }
fn away(g: &mut Game, secs: f32) { g.eye = v(0.0, 40.0, 0.0); wait(g, secs, |_| false); }
fn cut_out(g: &mut Game, i: usize) { while let Some(k) = (0..g.joints.len()).find(|&k| g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i)) { g.cut_joint(k); } }
fn on(g: &Game, name: &str) -> Option<&'static str> { let i = named(g, name); g.held(g.parts[i].body).map(|h| g.parts[h.magnet].label) }
/// Set a keeper on one magnet, gently.
fn close(g: &mut Game, l: &str) {
    let (m, k) = (magnet(g, l), (0..g.parts.len()).find(|&i| g.parts[i].role == Role::Keeper && g.held(g.parts[i].body).is_none()).unwrap());
    cut_out(g, k);
    let (at, n) = g.poles(m);
    let b = g.parts[k].body;
    (g.bodies[b].pos, g.bodies[b].vel) = (at + n * 0.5, ZERO);
    g.step();
    assert!(g.closed(m), "{l} would not close");
}

#[test] fn each_magnet_starts_with_its_own_load_and_an_untouched_ship_stays_still() {
    let mut g = fresh(ship(), 0);
    let was: Vec<V3> = (0..g.parts.len()).map(|i| g.ppos(i)).collect();
    away(&mut g, 20.0);
    assert_eq!((on(&g, "Shutter plate"), on(&g, "Crossbeam"), on(&g, "Jig beam"), on(&g, "Splice plate"), on(&g, "Station node")), (Some("STOCK"), Some("PORTAL"), Some("SHORT ARM"), Some("SHORT ARM"), None));
    assert_eq!(["STOCK", "PORTAL", "LONG ARM", "SHORT ARM"].map(|l| g.blocked(magnet(&g, l))), [false, false, false, true]);
    assert!((0..g.parts.len()).all(|i| (g.ppos(i) - was[i]).len() < 0.05) && g.slips.is_empty());
}
#[test] fn the_second_breaker_is_shut_in_until_the_stock_magnet_is_closed() {
    let mut g = fresh(ship(), 0);
    let house = |g: &Game| roles(g, Role::Breaker).into_iter().find(|&i| g.ppos(i).y > 2.7).unwrap();
    let i = house(&g);
    // from anywhere outside the battery house
    let seen = |g: &Game, i: usize| { let t = g.ppos(i); let mut r = Rng(5); (0..4000).filter(|_| { let d = r.dir(); let e = t + d * r.r(1.0, 6.0); (e.z < 0.8 || e.y > 4.9 || e.x > 6.2 || e.x < 3.2) && sdf(g, e) > 0.4 && g.cast(e, -d, 20.0, false).hit == Hit::Part(i) }).count() };
    assert_eq!(seen(&g, i), 0, "the breaker can be seen past the shutter");
    close(&mut g, "STOCK");
    // the first tether is strong enough to take it off to the side, and nothing else catches it
    let sh = named(&g, "Shutter plate");
    g.tethers.push(Tether::new(End::Part(sh, ZERO), End::Bay(g.parts[sh].bay as usize)));
    away(&mut g, 25.0);
    assert!(!g.parts[sh].alive && g.slips.is_empty(), "{:?} {:?}", g.ppos(sh), g.slips.iter().map(|s| s.name).collect::<Vec<_>>());
    let i = house(&g);
    assert!(seen(&g, i) > 0, "the shutter still covers the doorway");
}
#[test] fn the_two_circuits_do_not_meet() {
    let g0 = fresh(ship(), 0);
    for b in roles(&g0, Role::Breaker) {
        let mut g = fresh(ship(), 0);
        use_part(&mut g, b);
        away(&mut g, 0.1);
        let live: Vec<bool> = roles(&g, Role::Coil).into_iter().map(|c| g.powered(c) && (g.ppos(c).x > 0.0) == (g.ppos(b).y > 2.7)).collect();
        assert_eq!(live.iter().filter(|x| **x).count(), 0, "a coil on the same side stayed live");
        assert_eq!(roles(&g, Role::Coil).into_iter().filter(|&c| g.powered(c)).count(), 2, "one breaker cut both circuits");
    }
}
#[test] fn the_node_goes_to_the_long_arm_when_its_clamps_are_cut_and_can_be_had_back() {
    let mut g = fresh(ship(), 0);
    let n = named(&g, "Station node");
    cut_out(&mut g, n);
    away(&mut g, 5.0);
    assert_eq!(on(&g, "Station node"), Some("LONG ARM"));
    assert!(g.slips.is_empty() && !g.blocked(magnet(&g, "LONG ARM")), "the node cracked the magnet or covers its poles");
    close(&mut g, "LONG ARM");
    assert_eq!(on(&g, "Station node"), None);
}
#[test] fn every_open_magnet_has_steel_that_would_go_to_it() {
    let mut g = fresh(ship(), 0);
    let fates: Vec<_> = (0..g.parts.len()).filter_map(|i| g.threat(i).map(|f| (g.parts[f.magnet].label, g.parts[i].name, f.hard))).collect();
    for l in ["STOCK", "PORTAL", "LONG ARM", "SHORT ARM"] { assert!(fates.iter().filter(|f| f.0 == l).count() >= 2, "{l}: {fates:?}"); }
}
#[test] fn burning_out_the_magnets_scores_far_less_than_closing_them() {
    let sum = |burn: bool| {
        let mut g = fresh(ship(), 0);
        if burn { for m in g.magnets() { for _ in 0..4 { let p = g.ppos(m); g.sear(m, p); away(&mut g, 1.5); } } }
        // all of it delivered in the same time
        g.paid = g.total - g.lost; g.clock = SHIPS[ship()].par * 0.5;
        g.score().iter().sum::<u32>()
    };
    let (keepers, heat) = (sum(false), sum(true));
    assert!(keepers == 1000 && heat + 150 < keepers, "{keepers} with keepers, {heat} with heat");
}
#[test] fn one_tether_takes_the_node_out_of_the_gap_with_any_tools() {
    for tools in [0, 2, 4] {
        let mut g = fresh(ship(), tools);
        // what the short arm holds is out of the way
        let m = magnet(&g, "SHORT ARM");
        let on: Vec<usize> = g.mag.holds.iter().filter(|h| h.magnet == m).map(|h| h.body).collect();
        g.mag.holds.retain(|h| h.magnet != m);
        for b in on { g.bodies[b].pos = v(-60.0, 40.0 + b as f32 * 4.0, 0.0); }
        for l in ["STOCK", "SHORT ARM", "PORTAL", "LONG ARM"] { close(&mut g, l); away(&mut g, 2.0); }
        let n = named(&g, "Station node");
        g.tethers.push(Tether::new(End::Part(n, ZERO), End::Bay(g.parts[n].bay as usize)));
        cut_out(&mut g, n);
        let mut t = 0;
        while g.parts[n].alive && t < 120 { away(&mut g, 1.0); t += 1; }
        assert!(!g.parts[n].alive, "tools {tools}: still at {:?}", g.ppos(n));
    }
}
#[test] fn the_shift_starts_where_magnets_and_keepers_can_be_seen() {
    let g = fresh(ship(), 0);
    let seen = |i: usize| { let h = g.parts[i].half; let mut n = 0; for a in -4..=4 { for b in -1..=1 { for c in [-1, 1] { let w = g.world(i, v(h.x * a as f32 * 0.22, h.y * b as f32 * 0.9, h.z * c as f32 * 0.9)); let d = w - g.eye; n += (g.cast(g.eye, d.norm(), 90.0, false).part == Some(i)) as i32; } } } n > 14 };
    let count = |r: Role| roles(&g, r).into_iter().filter(|&i| seen(i)).count();
    assert!(count(Role::Magnet) >= 3 && count(Role::Keeper) >= 2, "{} magnets, {} keepers", count(Role::Magnet), count(Role::Keeper));
}
#[test] fn each_side_says_when_its_own_coils_are_drained() {
    let mut g = fresh(ship(), 0);
    let b = roles(&g, Role::Breaker);
    use_part(&mut g, b[0]);
    g.msgs.clear();
    away(&mut g, 16.0);
    assert!(g.msgs.iter().any(|m| m.0.contains("Others are still live")) && !g.msgs.iter().any(|m| m.0.contains("Safe to cut")), "{:?}", g.msgs);
    let mut s = String::new();
    state(&mut g, &mut s);
    assert!(s.contains("\"breakers\":[1,2]"), "the page is not told that one breaker is still closed");
    use_part(&mut g, b[1]);
    away(&mut g, 16.0);
    assert!(g.msgs.iter().any(|m| m.0 == "Coils drained. Safe to cut."), "{:?}", g.msgs);
    assert_eq!(g.msgs.iter().filter(|m| m.0.contains("Safe to cut")).count(), 1, "said more than once: {:?}", g.msgs);
}
#[test] fn the_battery_house_cannot_be_lifted_off_a_live_breaker() {
    let mut g = fresh(ship(), 0);
    let h = named(&g, "Battery house");
    let ks: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].a == h || g.joints[k].b == h).collect();
    let live: Vec<usize> = ks.iter().copied().filter(|&k| g.joints[k].line == Line::Power && g.powered(g.joints[k].a) && g.powered(g.joints[k].b)).collect();
    assert_eq!(live.len(), 1, "the supply cable does not hold it");
    for &k in ks.iter().filter(|k| !live.contains(k)) { g.cut_joint(k.to_owned()); }
    assert!(g.slips.is_empty() && !g.loose(h), "it came off without touching the cable");
    g.cut_joint(live[0]);
    assert!(g.slips.iter().any(|s| s.name.contains("live power")), "{:?}", g.slips.iter().map(|s| s.name).collect::<Vec<_>>());
}
#[test] fn the_hall_magnet_sleeps_until_its_cover_is_cut() {
    let mut g = fresh(ship(), 0);
    let (m, c) = (magnet(&g, "HALL"), named(&g, "Magnet cover"));
    assert!(g.shielded(m) && !g.pulls(m));
    cut_out(&mut g, c);
    away(&mut g, 1.0);
    assert!(g.pulls(m) && g.blocked(m) && on(&g, "Magnet cover") == Some("HALL"));
}
#[test] fn a_tether_that_a_magnet_beats_says_so() {
    let mut g = fresh(ship(), 0);
    // away from everything else: a bar of stock on a tether, with the stock magnet between it and its bay
    let i = named(&g, "Bar stock");
    cut_out(&mut g, i);
    let (at, n) = g.poles(magnet(&g, "STOCK"));
    let b = g.parts[i].body;
    (g.bodies[b].pos, g.bodies[b].vel) = (at + n * 2.4, ZERO);
    g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(0)));
    g.msgs.clear();
    for t in 0..240 { assert!(t > 75 || g.msgs.is_empty(), "said after {t} ticks of 1/30 s, before the tether had a chance"); let b = g.parts[i].body; if g.held(b).is_none() { g.bodies[b].pos = at + n * 2.4; g.bodies[b].vel = ZERO; } away(&mut g, 1.0 / 30.0); }
    assert!(g.msgs.iter().any(|m| m.0.contains("stock magnet holds back")), "{:?}", g.msgs);
}
#[test] fn both_breakers_show_their_front() {
    let g = fresh(ship(), 0);
    let all: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].role == Role::Breaker).collect();
    assert_eq!(all.len(), 2);
    for i in all {
        // the model puts the handle on the thin axis: away from the ship's side, or along the part's own +z
        let (p, h, at) = (&g.parts[i], g.parts[i].half, g.ppos(i));
        let n = if h.x <= h.z { v(-at.x.signum(), 0.0, 0.0) } else { p.rot.rot(v(0.0, 0.0, 1.0)) };
        for dy in [-0.3f32, 0.0, 0.3] {
            // room for the player to float there and reach the handle
            assert!(sdf(&g, at + n * 1.1 + v(0.0, dy, 0.0)) > 0.3, "no room before the breaker at {at:?}");
            assert!(g.cast(at + n * 1.1 + v(0.0, dy, 0.0), -n, 2.0, false).hit == Hit::Part(i), "something stands before the breaker at {at:?}");
        }
    }
}
/// What the design file promises. A change here is a change to the ship, and to that file.
#[test] fn the_ship_is_as_designed() {
    let mut g = fresh(ship(), 0);
    let count = |n: &str| g.parts.iter().filter(|p| p.name == n).count() as u32;
    let steel = |n: &str| { let p = &g.parts[named(&g, n)]; (p.bay, p.mass) };
    assert_eq!((count("Keeper"), g.magnets().len(), roles(&g, Role::Breaker).len(), roles(&g, Role::Coil).len()), (5, 5, 2, 4));
    assert_eq!(steel("Station node"), (Bay::Workshop, 500.0));
    // too heavy for the first grapple to drag off its magnet
    assert_eq!(steel("Shutter plate").1, 900.0);
    for j in JOBS[ship()].iter().filter(|j| !j.part.is_empty()) { assert_eq!(j.need, count(j.part), "{}", j.text); }
    let names: Vec<_> = g.magnets().into_iter().map(|m| g.magnet_name(m)).collect();
    for n in ["stock magnet", "portal magnet", "long arm magnet", "short arm magnet", "hall magnet"] { assert!(names.iter().any(|x| *x == n), "{n} not in {names:?}"); }
    // each coil goes to the page with its own part number, so that its hum stays with it
    let mut s = String::new();
    state(&mut g, &mut s);
    for c in roles(&g, Role::Coil) { assert!(s.split("\"coils\":").nth(1).unwrap().split("]]").next().unwrap().split(']').chain([""]).any(|q| q.ends_with(&format!(",{c}"))), "coil {c} is not told apart"); }
}
#[test] fn the_seventh_ship_stays_open_in_a_save() {
    let mut g = Game::new();
    g.save.ext.open = 127;
    let e = save_ext(&g);
    let mut h = Game::new();
    apply_ext(&mut h, &e);
    assert_eq!(h.save.ext.open, 127);
    // a save from the game with six ships, with the score that opens the seventh, and with one point less
    for (score, open) in [(700, true), (699, false)] {
        let mut h = Game::new();
        apply_ext(&mut h, &format!("1,9,0,0,0,0,0,0,0,0,0,0,0,0,63,0,{score},100"));
        assert_eq!(h.save.ext.open & 64 != 0, open, "Patient Harrow at {score}");
    }
    // one damaged number does not move the others
    let mut h = Game::new();
    apply_ext(&mut h, "1,9,0,0,x,0,0,0,0,500,0,0,0,0,63,0,650,90");
    assert_eq!((h.save.ext.open, h.save.ext.score[0], h.save.ext.score[5], h.save.best[5]), (63, 500, 650, 90));
}
