//! Standing Lintel: four magnets, two circuits, and what they do to each other.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*};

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
    away(&mut g, 12.0);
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
#[test] fn every_magnet_has_steel_that_would_go_to_it_and_the_portal_would_crack() {
    let mut g = fresh(ship(), 0);
    let fates: Vec<_> = (0..g.parts.len()).filter_map(|i| g.threat(i).map(|f| (g.parts[f.magnet].label, g.parts[i].name, f.hard))).collect();
    for l in ["STOCK", "PORTAL", "LONG ARM", "SHORT ARM"] { assert!(fates.iter().filter(|f| f.0 == l).count() >= 2, "{l}: {fates:?}"); }
    assert!(fates.contains(&("PORTAL", "Shutter plate", true)) && fates.contains(&("PORTAL", "Crane hook", true)), "{fates:?}");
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
#[test] fn zz_list() { let mut g = fresh(ship(), 0); let mut l: Vec<_> = (0..g.parts.len()).filter_map(|i| g.threat(i).map(|f| (g.parts[f.magnet].label, g.parts[i].name, f.hard, f.way))).collect(); l.sort(); for x in l { println!("{x:?}"); } }
