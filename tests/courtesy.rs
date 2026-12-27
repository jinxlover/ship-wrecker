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
    assert_eq!(on, ["Blow-off panel", "Drum tie", "Drum tie", "Escape panel", "Hull rail", "Hull rail"]);
    assert!(roles(&g, Role::Firing).is_empty() && g.on_line().is_empty(), "nothing on this ship can fire them");
}
#[test] fn every_charge_comes_out_in_two_presses_and_the_vault_takes_it() {
    let mut g = ship();
    for i in g.charge_ids() {
        assert_eq!(g.charge_use(i), Some("Pull the lead off"));
        g.press_charge(i);
        assert_eq!(g.charge_use(i), Some("Pull the charge out"));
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
/// Float near a seam, aim at it with the blade on that seam alone, and shoot it, like a player.
fn shoot(g: &mut Game, k: usize) {
    let t = g.jpos(k);
    let mut r = Rng(5);
    for _ in 0..6000 {
        let e = t + r.dir() * r.r(1.5, 5.0);
        if g.cast(e, (t - e).norm(), 9.0, false).hit != Hit::Joint(k) || sdf(g, e) < 0.6 { continue; }
        for _ in 0..2 {
            for _ in 0..6 { g.eye = e; g.vel = ZERO; aim_at(g, t); g.step(); }
            if g.marked == [k] {
                g.reload = 0.0;
                g.key(7, true);
                g.step();
                g.key(7, false);
                return;
            }
            g.key(14, true);
            g.step();
            g.key(14, false);
        }
    }
    panic!("no clear shot");
}
/// Real shots on both ties that still have a charge, lead on: every time it goes off, once, and takes no second charge with it.
#[test] fn every_tie_that_springs_with_its_charge_on_sets_off_that_one_charge() {
    for n in 0..2 {
        let mut g = ship();
        let c = g.charge_ids()[n];
        let (t, at) = (host(&g, c), g.ppos(c));
        let mut ks: Vec<usize> = (0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; j.kind == Kind::Collar && (j.a == t || j.b == t) }).collect();
        ks.sort_by(|a, b| (g.jpos(*b) - at).len().total_cmp(&(g.jpos(*a) - at).len()));
        assert_eq!(ks.len(), 2);
        shoot(&mut g, ks[0]);
        assert!(!g.loose(t) && g.parts[c].open < 0.5, "the far end is safe to cut");
        wait(&mut g, 1.0, |_| false);
        shoot(&mut g, ks[1]);
        assert!(g.loose(t), "tie {n} still hangs by its cable");
        g.eye = v(0.0, 40.0, 0.0);
        wait(&mut g, 20.0, |_| false);
        assert!(!g.parts[c].alive, "tie {n} flew off with its charge");
        assert_eq!((cost(&g, "Set off a charge"), g.charge_ids().len()), (20, 5), "tie {n}");
    }
}
/// Nobody is blown up without being told what did it.
#[test] fn every_way_to_set_one_off_says_why() {
    let said = |g: &Game, w: &str| assert!(g.msgs.iter().any(|m| m.1 == 2 && m.0.contains(w)), "never said '{w}': {:?}", g.msgs);
    // a second cut beside it
    let mut g = ship();
    let c = g.charge_ids()[0];
    g.eye = v(0.0, 40.0, 0.0);
    g.cook(vec![c]); g.cook(vec![c]);
    assert!(!g.parts[c].alive);
    said(&g, "second cut");
    // a drawn charge, and a piece with one still on it, sent into the yard's steel
    for whole in [false, true] {
        let mut g = ship();
        let c = if whole { *g.charge_ids().iter().find(|&&i| g.parts[host(&g, i)].name == "Blow-off panel").unwrap() } else { g.charge_ids()[0] };
        g.press_charge(c);
        if whole { let h = host(&g, c); free(&mut g, h, |o| o == c); } else { g.press_charge(c); }
        g.eye = v(0.0, 60.0, 0.0);
        assert!(g.loose(c));
        let (b, (at, half)) = (g.parts[c].body, g.yard[0]);
        let to = at + v(0.0, half.y + 3.0, 0.0) - g.ppos(c);
        g.bodies[b].pos += to;
        g.bodies[b].vel = v(0.0, -6.0, 0.0);
        g.msgs.clear();
        wait(&mut g, 2.0, |_| false);
        assert!(!g.parts[c].alive);
        assert!(g.msgs.iter().any(|m| m.1 == 2 && m.0.contains("charge") && m.0.contains("went off")), "{:?}", g.msgs);
    }
}
/// Two charges parked side by side: the first takes the second with it, and the player is told.
#[test] fn one_charge_sets_off_another_beside_it() {
    let mut g = ship();
    let c = g.charge_ids();
    for (n, &i) in c[..2].iter().enumerate() {
        g.press_charge(i); g.press_charge(i);
        let (b, to) = (g.parts[i].body, v(0.0, 40.0 + n as f32 * 1.5, 0.0) - g.ppos(i));
        g.bodies[b].pos += to; g.bodies[b].vel = ZERO;
    }
    g.eye = v(0.0, 70.0, 0.0);
    g.set_off(c[0], false);
    wait(&mut g, 1.0, |_| false);
    assert!(!g.parts[c[1]].alive);
    assert!(g.msgs.iter().any(|m| m.1 == 2 && m.0.contains("another charge")), "{:?}", g.msgs);
}
/// The card for a piece says when a charge is still on it, and the card for a loose charge is not lost behind a warning.
#[test] fn the_card_knows_a_charge_when_it_sees_one() {
    let read = |g: &mut Game| { let mut s = String::new(); ship_wrecker::state(g, &mut s); s.split("\"armed\":").nth(1).unwrap()[..1].to_string() };
    let mut g = ship();
    let c = *g.charge_ids().iter().find(|&&i| g.parts[host(&g, i)].name == "Blow-off panel").unwrap();
    let h = host(&g, c);
    let look = |g: &mut Game, i: usize| { g.aim.part = Some(i); g.aim.hit = Hit::Part(i); g.aim.t = 3.0; };
    look(&mut g, h);
    assert_eq!(read(&mut g), "0", "still on the ship");
    g.press_charge(c);
    free(&mut g, h, |o| o == c);
    look(&mut g, h);
    assert_eq!(read(&mut g), "1");
    g.press_charge(c);
    look(&mut g, c);
    assert_eq!(read(&mut g), "2");
    look(&mut g, h);
    assert_eq!(read(&mut g), "0", "the charge is off it");
}
/// It waits half a second, then goes, even with nothing to hit.
#[test] fn a_sprung_tie_gives_half_a_second() {
    let mut g = ship();
    let c = g.charge_ids()[0];
    let t = host(&g, c);
    g.eye = v(0.0, 40.0, 0.0);
    free(&mut g, t, |o| o == c);
    for _ in 0..24 { g.step(); }
    assert!(g.parts[c].alive, "no time at all to get clear");
    for _ in 0..12 { g.step(); }
    assert!(!g.parts[c].alive, "it should have gone by now");
}
/// The words, the board and the pay all match where the charges are.
#[test] fn what_the_ship_says_about_its_charges_is_true() {
    let g = ship();
    let c = g.charge_ids();
    let at: Vec<V3> = c.iter().map(|&i| g.ppos(i)).collect();
    assert!(at[0].x > 0.0 && at[0].y > 0.0 && at[0].z < 0.0 && at[1].x < 0.0 && at[1].y < 0.0 && at[1].z > 0.0, "one on each drum, at opposite ends: {at:?}");
    for (word, name, n) in [("CHARGE BELOW", "Deck plate", 2), ("CHARGE INSIDE", "Belly plate", 2)] {
        let says: Vec<_> = g.parts.iter().filter(|p| p.label == word).collect();
        assert_eq!(says.len(), n, "{word}");
        for p in says { assert!(p.name == name && c.iter().any(|&i| { let d = g.ppos(i) - p.pos; d.x.abs() < p.half.x.max(p.half.z) && d.z.abs() < p.half.x.max(p.half.z) && d.y.abs() < 0.9 }), "{word} on a {} with nothing there", p.name); }
    }
    let b = named(&g, "Charge board")[0];
    assert_eq!(g.parts[b].label, format!("{} FITTED", c.len()));
    for &i in &c { assert!((200.0..450.0).contains(&g.parts[i].value), "a charge pays {:.0}", g.parts[i].value); }
}
/// The display and the danger music read these: on a line, left, loose, whether there is a box, warm.
#[test] fn the_display_counts_charges() {
    let read = |g: &mut Game| { let mut s = String::new(); ship_wrecker::state(g, &mut s); s.split("\"charges\":[").nth(1).unwrap().split(']').next().unwrap().to_string() };
    let mut g = ship();
    assert_eq!(read(&mut g), "0,6,0,0,0");
    let c = g.charge_ids();
    g.press_charge(c[2]);
    g.press_charge(c[2]);
    assert_eq!(read(&mut g), "0,6,1,0,0");
    g.parts[c[0]].open = 1.0;
    assert_eq!(read(&mut g), "0,6,1,0,1");
    assert!(read(&mut fresh(5, 0)).split(',').nth(3) == Some("1"), "Slate Cricket has a firing box");
}
/// A charge set off where it sits costs that charge and no other.
#[test] fn one_mistake_costs_one_charge() {
    for n in 0..6 { for from in [v(0.0, 40.0, 0.0), v(0.0, -40.0, 0.0)] {
        let mut g = ship();
        g.eye = from;
        let c = g.charge_ids()[n];
        g.set_off(c, false);
        wait(&mut g, 20.0, |_| false);
        assert_eq!((cost(&g, "Set off a charge"), g.charge_ids().len()), (20, 5), "charge {n}");
    } }
}
#[test] fn the_escape_charge_is_out_of_reach_until_the_roof_slab_goes() {
    let reach = |g: &Game| {
        let c = *g.charge_ids().iter().find(|&&i| g.parts[host(g, i)].name == "Escape panel").unwrap();
        let (t, mut r) = (g.ppos(c), Rng(3));
        (0..20000).filter(|_| { let e = t + r.dir() * r.r(0.6, 6.0); let to = t + r.dir() * 0.12; sdf(g, e) > 0.3 && g.cast(e, (to - e).norm(), 6.0, true).part == Some(c) }).count()
    };
    let mut g = ship();
    assert_eq!(reach(&g), 0, "it can be drawn with the slab still on");
    let slab = named(&g, "Roof slab")[0];
    free(&mut g, slab, |_| false);
    let b = g.parts[slab].body;
    g.bodies[b].pos = v(0.0, 80.0, 0.0);
    assert!(reach(&g) > 500, "and only {} spots see it afterwards", reach(&g));
}
/// No clamp or plate may hide a charge once the piece that says it is there has come off.
#[test] fn every_charge_can_be_got_at_once_its_cover_is_off() {
    let mut g = ship();
    let views = |g: &Game, c: usize| {
        let (t, mut r) = (g.ppos(c), Rng(3));
        (0..4000).filter(|_| { let e = t + r.dir() * r.r(1.2, 4.5); sdf(g, e) > 0.6 && g.cast(e, (t - e).norm(), 6.0, false).hit == Hit::Part(c) }).count()
    };
    let hidden = g.charge_ids().iter().filter(|&&c| views(&g, c) == 0).count();
    assert_eq!(hidden, 3, "the roof slab and two belly plates each hide one");
    for i in 0..g.parts.len() {
        if g.parts[i].name != "Roof slab" && g.parts[i].label != "CHARGE INSIDE" { continue; }
        free(&mut g, i, |_| false);
        let b = g.parts[i].body;
        g.bodies[b].pos = v(0.0, 80.0 + i as f32, 0.0);
    }
    for c in g.charge_ids() { let n = views(&g, c); assert!(n > 60, "charge on the {}: {n} places to draw it from", g.parts[host(&g, c)].name); }
}
