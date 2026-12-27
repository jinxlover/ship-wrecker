//! Charges still fitted: what the firing line does, what heat and knocks do, and what cover is worth.
mod common;
use common::*;
use ship_wrecker::{charges::*, math::*, ships::*, sim::*};

const HID: V3 = v(0.0, -9.0, -3.0);
fn ship() -> Game { fresh(5, 0) }
fn bolts(g: &Game) -> Vec<usize> { g.charge_ids().into_iter().filter(|&i| !g.is_shot(i)).collect() }
fn shots(g: &Game) -> Vec<usize> { g.charge_ids().into_iter().filter(|&i| g.is_shot(i)).collect() }
fn the_box(g: &Game) -> usize { roles(g, Role::Firing)[0] }
fn near_box(g: &mut Game) { let b = the_box(g); use_part(g, b); }
fn hide(g: &mut Game) -> V3 {
    let mut r = Rng(3);
    let on: Vec<usize> = g.on_line().into_iter().filter(|&i| !g.is_shot(i)).collect();
    (0..60000).map(|_| HID + r.dir() * r.r(0.0, 7.0)).find(|&e| sdf(g, e) > 0.6 && on.iter().all(|&i| !g.exposed(i, e))).expect("nowhere to hide")
}
fn cost(g: &Game, name: &str) -> u32 { g.slips.iter().filter(|s| s.name == name).map(|s| s.count * s.cost).sum() }
/// Pull the lead off every shot, the way a player does.
fn shots_off(g: &mut Game) { for i in shots(g) { if g.parts[i].on { use_part(g, i); } } }
fn fire(g: &mut Game, from: V3) { near_box(g); g.eye = from; assert!(wait(g, HORN + 0.5, |g| g.horn <= 0.0)); }

#[test] fn the_box_counts_bolts_and_shots_apart() {
    let mut g = ship();
    assert_eq!((bolts(&g).len(), shots(&g).len()), (12, 4));
    assert_eq!(g.box_use(the_box(&g)).unwrap(), "Fire the line: 6 bolts, 4 shots");
    let i = shots(&g)[3];
    use_part(&mut g, i);
    assert_eq!(g.box_use(the_box(&g)).unwrap(), "Fire the line: 6 bolts, 3 shots");
}
#[test] fn a_clean_firing_drops_the_legs_and_costs_nothing() {
    let mut g = ship();
    shots_off(&mut g);
    for i in bolts(&g) { if !g.parts[i].on && g.parts[g.parts[i].param[1] as usize].name != "Tail foot" { use_part(&mut g, i); } }
    assert_eq!(g.box_use(the_box(&g)).unwrap(), "Fire the line: 8 bolts");
    let e = hide(&mut g);
    fire(&mut g, e);
    assert!(g.slips.is_empty(), "a careful player was blamed for {:?}", g.slips.iter().map(|s| s.name).collect::<Vec<_>>());
    assert_eq!(g.suit, 100.0);
    assert_eq!((bolts(&g).len(), shots(&g).len()), (4, 4));
    for n in ["Leg root", "Range boom"] { assert!((0..g.parts.len()).filter(|&i| g.parts[i].name == n).all(|i| g.loose(i)), "a {n} is still held"); }
    // each leg comes away in one piece with its spring still wound up
    assert!((0..g.parts.len()).filter(|&i| g.parts[i].name == "Leg spring").all(|i| g.parts[i].load));
    assert_eq!(g.lost, 0.0);
}
#[test] fn standing_in_the_open_hurts_and_behind_steel_does_not() {
    let mut g = ship();
    shots_off(&mut g);
    near_box(&mut g);
    let e = v(0.0, 9.0, -9.0);
    g.eye = e;
    g.step();
    assert!(g.charge_state().2 > 0, "the display says covered in the open");
    assert!(wait(&mut g, HORN + 0.5, |g| g.horn <= 0.0));
    assert!(cost(&g, "Stood in sight of a bolt") >= 60, "four bolts or more can see that spot, and each counts");
    assert!(g.suit < 85.0, "suit {}", g.suit);
}
#[test] fn the_horn_can_be_stopped() {
    let mut g = ship();
    near_box(&mut g);
    assert!(g.horn > 0.0);
    wait(&mut g, 1.0, |_| false);
    near_box(&mut g);
    assert_eq!(g.horn, 0.0);
    wait(&mut g, HORN + 1.0, |_| false);
    assert_eq!(g.charge_ids().len(), 16);
}
#[test] fn a_shot_left_on_the_line_wrecks_the_store() {
    let mut g = ship();
    for i in shots(&g).into_iter().skip(1) { use_part(&mut g, i); }
    let e = hide(&mut g);
    fire(&mut g, e);
    assert_eq!(cost(&g, "Fired a survey shot in the yard"), 20);
    assert!(g.msgs.iter().any(|m| m.0.contains("Pull their leads first")), "the reason was never given");
    wait(&mut g, 1.0, |_| false);
    assert!(shots(&g).len() < 3, "the shots beside it should have gone too");
    assert!(g.lost > 0.0);
}
#[test] fn a_cut_too_close_warns_once_then_sets_it_off() {
    let mut g = ship();
    // a clamp on the yoke of the left back leg
    let i = *bolts(&g).iter().find(|&&i| g.ppos(i).z > 5.0).unwrap();
    let yoke = g.parts[i].param[1] as usize;
    let k = (0..g.joints.len()).find(|&k| g.joints[k].a == yoke && (g.jpos(k) - g.ppos(i)).len() < HEAT && vantage(&g, g.jpos(k), Hit::Joint(k), 5).is_some()).unwrap();
    let t = g.jpos(k);
    g.eye = vantage(&g, t, Hit::Joint(k), 5).unwrap();
    aim_at(&mut g, t);
    for _ in 0..8 { aim_at(&mut g, t); g.vel = ZERO; g.step(); }
    assert_eq!(g.hot_charge, Some(i), "no warning on the sight");
    g.input.laser = true;
    g.step();
    g.input.laser = false;
    assert!(g.parts[i].alive && g.parts[i].open > 0.5, "the first cut should only warm it");
    assert!(g.slips.is_empty());
    wait(&mut g, 60.0, |_| false);
    assert!(g.parts[i].open > 0.5, "it must not cool");
    let e = g.eye;
    g.eye = e; aim_at(&mut g, t);
    g.input.laser = true;
    for _ in 0..60 { g.vel = ZERO; g.step(); }
    g.input.laser = false;
    assert!(!g.parts[i].alive, "the second cut should set it off");
    assert!(cost(&g, "Set off a charge") >= 20);
}
#[test] fn a_drawn_shot_can_be_carried_but_not_thrown() {
    for hard in [false, true] {
        let mut g = ship();
        let i = shots(&g)[3];
        use_part(&mut g, i);
        g.press_charge(i);
        assert!(g.loose(i), "the shot did not come out");
        let b = g.parts[i].body;
        // swing it at the tube brace
        let brace = (0..g.parts.len()).find(|&k| g.parts[k].name == "Loading hatch").unwrap();
        g.bodies[b].pos = g.ppos(brace) + v(0.0, -2.5, 0.0);
        g.bodies[b].vel = v(0.0, if hard { 5.0 } else { CARRY }, 0.0);
        let e = v(0.0, -14.0, -12.0);
        g.eye = e;
        wait(&mut g, 4.0, |g| !g.parts[i].alive);
        assert_eq!(g.parts[i].alive, !hard, "hard {hard}");
        assert_eq!(cost(&g, "Set off a charge"), if hard { 20 } else { 0 });
    }
}
#[test] fn the_grapple_holds_a_charge_softly() {
    let mut g = ship();
    let i = shots(&g)[3];
    use_part(&mut g, i);
    g.press_charge(i);
    let mut top = 0.0f32;
    let p = g.ppos(i);
    aim_at(&mut g, p);
    g.input.grab = true;
    for k in 0..90 { g.look(if k < 45 { 0.06 } else { -0.06 }, 0.0); g.vel = ZERO; g.step(); if g.parts[i].alive { top = top.max(g.bodies[g.parts[i].body].vel.len()); } }
    assert!(top > 0.3, "it was never picked up");
    assert!(top <= CARRY + 0.05, "swung at {top}");
}
#[test] fn a_live_charge_in_a_bay_goes_off() {
    let mut g = ship();
    let i = bolts(&g)[0];
    let root = g.parts[i].param[2] as usize;
    let yoke = g.parts[i].param[1] as usize;
    for j in &mut g.joints { if (j.a == root || j.b == root) != (j.a == yoke || j.b == yoke) { continue; } }
    // take the yoke off the hull with the bolt still in it
    for j in &mut g.joints { if (j.a == yoke) != (j.b == yoke) && j.a != i && j.b != i && j.a != root && j.b != root { j.alive = false; } }
    let at = g.ppos(yoke);
    g.nets();
    g.rebuild(0, at);
    assert!(g.loose(yoke), "yoke still held");
    let b = g.parts[yoke].body;
    assert!(g.live_load(b, 0));
    assert_eq!(cost(&g, "Sent a live charge into a bay"), 30);
    assert!(g.lost > 0.0 && !g.parts[yoke].alive);
}
#[test] fn every_shot_can_go_to_the_vault() {
    let mut g = ship();
    for i in shots(&g) {
        use_part(&mut g, i);
        g.press_charge(i);
        let b = g.parts[i].body;
        assert!(!g.live_load(b, 2), "a drawn shot was refused by the Vault");
        assert!(g.loose(i));
        g.bodies[b].pos = v(30.0 + i as f32, 30.0, 0.0);
    }
}
#[test] fn sparks_near_a_charge_set_it_off() {
    let mut g = ship();
    let run = (0..g.parts.len()).filter(|&i| g.parts[i].name == "Power run").min_by(|&a, &b| { let d = |i: usize| bolts(&g).iter().map(|&k| (g.ppos(k) - g.ppos(i)).len()).fold(99.0, f32::min); d(a).total_cmp(&d(b)) }).unwrap();
    assert!(g.live[run], "the tail run should start live");
    let k = (0..g.joints.len()).find(|&k| { let j = &g.joints[k]; j.line == Line::Power && (j.a == run || j.b == run) && bolts(&g).iter().any(|&b| (g.ppos(b) - g.jpos(k)).len() < 1.2) }).unwrap();
    let t = g.jpos(k);
    g.eye = vantage(&g, t, Hit::Joint(k), 5).unwrap();
    let before = g.charge_ids().len();
    for _ in 0..50 { let e = g.eye; aim_at(&mut g, t); g.input.laser = g.joints[k].alive; g.eye = e; g.vel = ZERO; g.step(); }
    assert!(!g.joints[k].alive, "not cut");
    assert!(g.msgs.iter().any(|m| m.0.contains("Sparks beside a charge")), "no warning");
    // back out of the reach of the arc, as the warning says
    g.eye = v(0.0, 30.0, 30.0);
    wait(&mut g, SPARKS - 1.5, |_| false);
    assert_eq!(g.charge_ids().len(), before, "it went off before the time it promised");
    wait(&mut g, 2.5, |_| false);
    assert!(g.charge_ids().len() < before, "nothing went off");
}
#[test] fn a_shot_about_to_fire_is_never_called_safe() {
    let mut g = ship();
    for i in shots(&g).into_iter().take(3) { use_part(&mut g, i); }
    let e = hide(&mut g);
    near_box(&mut g);
    g.eye = e;
    g.step();
    assert_eq!((g.charge_state().2, g.charge_state().3), (0, 1), "no bolt sees this spot, but a shot is still on the line");
}
#[test] fn a_cut_line_is_announced_counted_and_can_be_joined() {
    let mut g = ship();
    let trunk = (0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; j.line == Line::Firing && [j.a, j.b].iter().all(|&i| g.parts[i].name == "Firing line") }).max_by_key(|&k| g.orphans(&[k])).unwrap();
    let (was, lose) = (g.on_line().len(), g.orphans(&[trunk]));
    assert!(lose > 0);
    let a = g.joints[trunk].a;
    g.cut_joint(trunk);
    assert_eq!(g.on_line().len(), was - lose);
    assert!(g.msgs.iter().any(|m| m.0.contains(&format!("{lose} charge")) && m.0.contains("Press E")), "{:?}", g.msgs);
    use_part(&mut g, a);
    assert_eq!(g.on_line().len(), was, "the line was not joined");
    // cutting the box off its post counts the same
    let b = the_box(&g);
    let post = (0..g.joints.len()).find(|&k| { let j = &g.joints[k]; j.line == Line::None && (j.a == b || j.b == b) }).unwrap();
    assert_eq!(g.orphans(&[post]), was);
}
#[test] fn the_tail_box_drops_the_tail() {
    let mut g = ship();
    let b = roles(&g, Role::Firing)[1];
    assert_eq!(g.box_use(b).unwrap(), "Nothing on this line");
    for i in bolts(&g) { if !g.parts[i].on { g.parts[i].on = true; for j in &mut g.joints { if j.line == Line::Firing && (j.a == i || j.b == i) { j.alive = true; } } } }
    g.nets();
    assert_eq!(g.box_use(b).unwrap(), "Fire the line: 4 bolts");
    g.press_box(b);
    g.eye = v(0.0, -40.0, -40.0);
    assert!(wait(&mut g, HORN + 0.5, |g| g.horn <= 0.0));
    assert_eq!(g.charge_ids().len(), 12, "only the tail line should fire");
    for n in ["Tail frame", "Engine mount"] { assert!((0..g.parts.len()).filter(|&i| g.parts[i].name == n).all(|i| g.loose(i)), "the {n} still hangs on by a cable"); }
}
#[test] fn charges_that_go_together_each_count() {
    let mut g = ship();
    for i in bolts(&g).into_iter().take(3) { g.set_off(i, false); }
    assert!(cost(&g, "Set off a charge") >= 60);
}
