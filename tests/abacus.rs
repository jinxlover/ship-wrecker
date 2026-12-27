//! Slow Abacus: its own magnets, its clamps, and the way every load leaves.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*};

const SHIP: usize = 6;
fn guide(g: &Game, l: &str) -> usize { g.parts.iter().position(|p| p.role == Role::Magnet && p.label == l).expect("no guide") }
fn cut_free(g: &mut Game, i: usize) { while let Some(k) = (0..g.joints.len()).find(|&k| g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i)) { g.cut_joint(k); } }
fn count(g: &Game, n: &str) -> u32 { g.slips.iter().filter(|s| s.name == n).map(|s| s.count).sum() }
fn run(g: &mut Game, secs: f32, done: impl Fn(&Game) -> bool) -> bool { for _ in 0..(secs / DT) as usize { if done(g) { return true; } g.step(); } done(g) }
fn away(g: &mut Game) { (g.eye, g.vel) = (v(0.0, 60.0, 0.0), ZERO); }
fn no_power(g: &mut Game) { for i in roles(g, Role::Breaker) { g.parts[i].on = false; } g.nets(); for i in roles(g, Role::Coil) { g.parts[i].content = 0.0; } }
/// Lay a free keeper on the poles of a guide.
fn close(g: &mut Game, m: usize) -> bool {
    let k = roles(g, Role::Keeper).into_iter().find(|&k| g.held(g.parts[k].body).is_none()).expect("no keeper left");
    cut_free(g, k);
    let (o, n) = g.poles(m);
    let b = g.parts[k].body;
    (g.bodies[b].pos, g.bodies[b].vel, g.bodies[b].w) = (o + n * 0.7, ZERO, ZERO);
    run(g, 1.0, |g| g.closed(m))
}

#[test] fn each_guide_starts_as_its_own_problem() {
    let g = fresh(SHIP, 4);
    let on = |l: &str| { let m = guide(&g, l); let mut n: Vec<_> = g.mag.holds.iter().filter(|h| h.magnet == m).map(|h| g.parts.iter().find(|p| p.body == h.body).unwrap().name).collect(); n.sort(); (g.blocked(m), n) };
    assert_eq!(on("GUIDE 1"), (false, vec!["Box door"]));
    assert_eq!(on("GUIDE 2"), (true, vec!["Box door"]));
    assert_eq!(on("GUIDE 3"), (false, vec!["Steel box"]));
    assert_eq!(roles(&g, Role::Keeper).len(), 4, "one for each guide and a spare");
}
/// The box nobody pinned: a tether cannot take it from the open magnet, and it leaves by itself once a keeper is on.
#[test] fn the_unpinned_box_leaves_when_its_guide_is_closed() {
    let mut g = fresh(SHIP, 4);
    away(&mut g);
    let m = guide(&g, "GUIDE 3");
    let b = g.mag.holds.iter().find(|h| h.magnet == m).unwrap().body;
    let i = (0..g.parts.len()).find(|&i| g.parts[i].body == b).unwrap();
    g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(0)));
    run(&mut g, 4.0, |_| false);
    assert!(g.held(b).is_some(), "the tether won against the field");
    assert!(close(&mut g, m));
    assert!(run(&mut g, 30.0, |g| !g.bodies[b].alive), "it never reached the Press");
    assert!(g.slips.is_empty(), "{:?}", g.slips.iter().map(|s| s.name).collect::<Vec<_>>());
}
/// A box is latched to its clamp. With the breaker closed that latch bites, with it open and drained it does not.
#[test] fn the_latch_of_a_live_clamp_bites() {
    for live in [true, false] {
        let mut g = fresh(SHIP, 4);
        away(&mut g);
        if !live { no_power(&mut g); }
        let latches: Vec<usize> = (0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; j.kind == Kind::Latch && [j.a, j.b].iter().any(|&i| g.parts[i].name == "Clamp magnet") }).collect();
        assert_eq!(latches.len(), 12, "one for each place");
        g.cut_joint(latches[0]);
        assert_eq!(count(&g, "Cut a charged coil"), live as u32);
    }
}
/// With its own guide closed and its seams cut, one tether takes every load to its bay past everything that is still in place.
#[test] fn every_load_leaves_sideways_from_a_whole_ship() {
    let n = fresh(SHIP, 4).parts.len();
    let mut bad = vec![];
    for i in 0..n {
        let mut g = fresh(SHIP, 4);
        if !["Steel box", "Cold box", "Roll rack", "Tank frame", "Steel roll"].contains(&g.parts[i].name) { continue; }
        away(&mut g);
        no_power(&mut g);
        close_magnets(&mut g);
        let (name, bay, at) = (g.parts[i].name, g.parts[i].bay as usize, g.ppos(i));
        // a cold box goes with its cooling unit, a rack and a tank frame go with what is in them
        let rides = |g: &Game, k: usize| matches!((name, g.parts[k].name), ("Cold box", "Cooling unit") | ("Roll rack", "Steel roll") | ("Tank frame", "Box tank"));
        while let Some(k) = (0..g.joints.len()).find(|&k| { let j = &g.joints[k]; j.alive && (j.a == i && !rides(&g, j.b) || j.b == i && !rides(&g, j.a)) }) { g.cut_joint(k); }
        let b = g.parts[i].body;
        g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(bay)));
        if !run(&mut g, 45.0, |g| !g.bodies[b].alive) { bad.push(format!("{name} at {at:?} is at {:?}", g.bodies[b].pos)); }
    }
    assert!(bad.is_empty(), "stuck: {bad:#?}");
}
