//! Grave Courtesy: six charges that can all be drawn, and sprung steel that throws them if they are not.
mod common;
use common::*;
use ship_wrecker::{charges::*, math::*, ships::*, sim::*};

const S: usize = 6;
fn ship() -> Game { assert_eq!(SHIPS[S].name, "Grave Courtesy"); fresh(S, 0) }
fn named(g: &Game, n: &str) -> Vec<usize> { (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.parts[i].name == n).collect() }
fn cost(g: &Game, name: &str) -> u32 { g.slips.iter().filter(|s| s.name == name).map(|s| s.count * s.cost).sum() }
/// What a charge is bolted to.
fn host(g: &Game, i: usize) -> usize { let j = g.joints.iter().find(|j| (j.a == i || j.b == i) && j.line == Line::None).unwrap(); if j.a == i { j.b } else { j.a } }
fn free(g: &mut Game, i: usize, keep: impl Fn(usize) -> bool) {
    for k in 0..g.joints.len() { let j = &g.joints[k]; if j.alive && (j.a == i || j.b == i) && !keep(if j.a == i { j.b } else { j.a }) { g.cut_joint(k); } }
}

#[test] fn six_charges_on_four_kinds_of_place_and_nothing_fires_them() {
    let g = ship();
    let c = g.charge_ids();
    assert_eq!(c.len(), 6);
    assert!(c.iter().all(|&i| g.is_shot(i) && g.parts[i].on && g.seated(i)));
    let mut on: Vec<_> = c.iter().map(|&i| g.parts[host(&g, i)].name).collect();
    on.sort();
    assert_eq!(on, ["Blow-off panel", "Drum tie", "Drum tie", "Drum tie", "Drum tie", "Escape panel"]);
    assert!(roles(&g, Role::Firing).is_empty() && g.on_line().is_empty(), "nothing on this ship can fire them");
}
#[test] fn every_charge_comes_out_in_two_presses_and_the_vault_takes_it() {
    let mut g = ship();
    for i in g.charge_ids() {
        assert_eq!(g.charge_use(i), Some("Pull the lead off"));
        g.press_charge(i);
        assert_eq!(g.charge_use(i), Some("Draw the charge"));
        g.press_charge(i);
        assert!(g.loose(i) && g.parts[i].alive);
        let b = g.parts[i].body;
        assert!(!g.live_load(b, Bay::Vault as usize), "a drawn charge was refused by the Vault");
        assert!(g.live_load(b, Bay::Press as usize), "a charge went into the Press quietly");
    }
}
/// Where the two hazards meet: a tie freed with its charge on throws the charge into whatever is in the way.
#[test] fn a_tie_freed_with_its_charge_on_goes_off_at_the_first_thing_it_meets() {
    for drawn in [false, true] {
        let mut g = ship();
        let c = *g.charge_ids().iter().find(|&&i| g.parts[host(&g, i)].name == "Drum tie").unwrap();
        let t = host(&g, c);
        let lead = (0..g.joints.len()).find(|&k| g.joints[k].line == Line::Firing && (g.joints[k].a == c || g.joints[k].b == c)).unwrap();
        g.cut_joint(lead);
        if drawn { g.parts[c].on = false; g.press_charge(c); let b = g.parts[c].body; g.bodies[b].pos = v(0.0, 60.0, 0.0); }
        g.eye = v(0.0, 40.0, 0.0);
        let out = g.ppos(t).x.signum();
        free(&mut g, t, |k| k == c);
        let b = g.parts[t].body;
        assert!(g.bodies[b].vel.x * out > KNOCK, "it only left at {}", g.bodies[b].vel.x);
        let at = if drawn { g.ppos(t) } else { g.ppos(c) };
        // a plate stands in the way, as a hull or a bay would
        let wall = named(&g, "Stem plate")[0];
        free(&mut g, wall, |_| false);
        let w = g.parts[wall].body;
        (g.bodies[w].pos, g.bodies[w].vel, g.bodies[w].rot) = (at + v(out * 3.0, 0.0, 0.0), ZERO, Q::frame(X, Y));
        g.bodies[w].mass = 1e5;
        wait(&mut g, 3.0, |_| false);
        assert_eq!(cost(&g, "Set off a charge"), if drawn { 0 } else { 20 }, "drawn {drawn}");
    }
}
#[test] fn armour_is_not_cut_and_comes_off_by_its_two_ends() {
    let g = ship();
    for i in named(&g, "Armour slab").into_iter().chain(named(&g, "Bow slab")) {
        let (p, q) = g.pose(i);
        assert!(g.split_at(i, q.rot(Y), p).is_none());
        let on: Vec<_> = g.joints.iter().filter(|j| j.a == i || j.b == i).map(|j| g.parts[if j.a == i { j.b } else { j.a }].name).collect();
        assert_eq!(on.iter().filter(|n| **n != "Fender").count(), 2, "{} is held by {on:?}", g.parts[i].name);
        assert!(g.charge_ids().iter().all(|&c| g.joints.iter().filter(|j| j.a == i || j.b == i).all(|j| (j.pos - g.parts[c].pos).len() > HEAT)), "a stud of a slab lies too close to a charge");
    }
}
/// The yard holds both hulls, so neither drifts when the drums between them are gone.
#[test] fn both_hulls_stay_put_without_the_drums() {
    let mut g = ship();
    for i in g.charge_ids() { g.press_charge(i); g.press_charge(i); let b = g.parts[i].body; g.bodies[b].alive = false; g.parts[i].alive = false; }
    for n in ["Drum tie", "Drum wall", "Gun ring", "Gun cradle"] { for i in named(&g, n) { free(&mut g, i, |_| false); } }
    let held = |g: &Game, up: bool| g.parts.iter().enumerate().filter(|(i, p)| p.alive && !g.loose(*i) && (p.pos.y > 1.5) == up && p.pos.y.abs() > 1.5).count();
    assert!(held(&g, true) > 60 && held(&g, false) > 60, "{} {}", held(&g, true), held(&g, false));
}
