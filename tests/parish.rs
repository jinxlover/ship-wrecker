//! Folded Parish: what sixteen bolts, three parachute shots and four rooms of air do to each other.
mod common;
use common::*;
use ship_wrecker::{charges::*, math::*, ships::*, sim::*};

fn ship() -> Game { fresh(6, 0) }
fn kind(g: &Game, shot: bool) -> Vec<usize> { g.charge_ids().into_iter().filter(|&i| g.is_shot(i) == shot).collect() }
fn named(g: &Game, n: &str) -> Vec<usize> { (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.parts[i].name == n).collect() }
fn cost(g: &Game, name: &str) -> u32 { g.slips.iter().filter(|s| s.name == name).map(|s| s.count * s.cost).sum() }
fn slips(g: &Game) -> Vec<(&'static str, u32)> { g.slips.iter().map(|s| (s.name, s.count)).collect() }
fn vent(g: &mut Game) { for i in roles(g, Role::AirValve) { use_part(g, i); } assert!(wait(g, 12.0, |g| g.rooms.iter().all(|r| r.p < 0.02)), "rooms still full"); }
fn lead(g: &mut Game, i: usize, on: bool) { if g.parts[i].on != on { use_part(g, i); assert_eq!(g.parts[i].on, on); } }
/// Beside the wall of a building, away from every waist.
fn covered(g: &Game) -> V3 {
    let mut r = Rng(5);
    let on: Vec<usize> = g.on_line().into_iter().filter(|&i| !g.is_shot(i)).collect();
    (0..20000).map(|_| v(-8.0, 0.0, -2.5) + r.dir() * r.r(0.0, 5.0)).find(|&e| sdf(g, e) > 1.0 && on.iter().all(|&i| !g.exposed(i, e))).expect("no cover beside the Homes")
}
fn fire_from(g: &mut Game, e: V3) { let b = roles(g, Role::Firing)[0]; use_part(g, b); assert!(g.horn > 0.0); g.eye = e; assert!(wait(g, HORN + 0.5, |g| g.horn <= 0.0)); wait(g, 1.0, |_| false); }

#[test] fn the_box_counts_the_whole_ship() {
    let g = ship();
    assert_eq!(g.box_use().unwrap(), "Fire the line: 16 bolts, 3 shots");
    assert!(g.bodies[0].fixed && (0..g.parts.len()).all(|i| !g.loose(i)));
}
#[test] fn a_careful_firing_costs_nothing() {
    let mut g = ship();
    vent(&mut g);
    for i in kind(&g, true) { lead(&mut g, i, false); }
    assert_eq!(g.box_use().unwrap(), "Fire the line: 16 bolts");
    let e = covered(&g);
    fire_from(&mut g, e);
    assert!(g.slips.is_empty(), "blamed for {:?}", slips(&g));
    assert_eq!((g.suit, g.lost, kind(&g, false).len(), kind(&g, true).len()), (100.0, 0.0, 0, 3));
    assert!(g.loose(named(&g, "Shield hub")[0]), "the shield is still held");
    // the buildings stay on their saddles and the empty sleeves stay shut
    for n in ["Works floor", "Homes floor", "Hall floor", "Trunk", "Firing box"] { assert!(named(&g, n).iter().all(|&i| !g.loose(i)), "{n} came loose"); }
}
#[test] fn a_full_sleeve_bursts_once_when_its_bolts_go() {
    let mut g = ship();
    for i in kind(&g, true) { lead(&mut g, i, false); }
    let e = covered(&g);
    fire_from(&mut g, e);
    assert_eq!(slips(&g), vec![("Burst a pressurised room", 1)]);
    assert!(named(&g, "Trunk").iter().all(|&i| g.loose(i)));
    assert!(g.phase == Phase::Play && g.suit > 0.0);
}
#[test] fn bolts_left_in_hold_a_full_sleeve() {
    let mut g = ship();
    for i in kind(&g, true) { lead(&mut g, i, false); }
    // the player may fire the two ends while the middle is still full of air
    for i in kind(&g, false) { let z = g.ppos(i).z; if (-7.0..2.0).contains(&z) { lead(&mut g, i, false); } }
    assert_eq!(g.box_use().unwrap(), "Fire the line: 8 bolts");
    let e = covered(&g);
    fire_from(&mut g, e);
    assert!(g.slips.is_empty(), "blamed for {:?}", slips(&g));
    assert!(g.rooms.iter().filter(|r| r.p > 0.9).count() >= 3, "{:?}", g.rooms.iter().map(|r| r.p).collect::<Vec<_>>());
    // and the rest can still go on the line afterwards
    vent(&mut g);
    for i in kind(&g, false) { lead(&mut g, i, true); }
    assert_eq!(g.box_use().unwrap(), "Fire the line: 8 bolts");
    let e = covered(&g);
    fire_from(&mut g, e);
    assert!(g.slips.is_empty() && kind(&g, false).is_empty());
}
#[test] fn in_line_with_a_gap_is_hit_and_beside_a_wall_is_not() {
    let g = ship();
    let b: Vec<usize> = kind(&g, false);
    for z in [-11.23f32, -5.53, 0.27] { let e = v(-15.0, 1.0, z); assert!(b.iter().any(|&i| g.exposed(i, e)), "no bolt sees out of the gap at {z}"); }
    for e in [v(-5.6, 1.0, -8.4), v(-4.3, 0.5, -2.5)] { assert!(sdf(&g, e) > 0.5 && !b.iter().any(|&i| g.exposed(i, e)), "in sight close beside the wall at {e:?}"); }
}
/// Shots left on the line, rooms left full, or standing in the open: any one of them, wherever the player is, costs a lot and ends nothing.
#[test] fn one_mistake_never_ends_a_fresh_shift() {
    let mut r = Rng(11);
    for what in ["shots left on", "rooms full", "in the open"] {
        let mut worst = (100.0f32, ZERO);
        let mut base = ship();
        if what != "rooms full" { vent(&mut base); }
        if what != "shots left on" { for i in kind(&base, true) { lead(&mut base, i, false); } }
        let on: Vec<usize> = base.on_line().into_iter().filter(|&i| !base.is_shot(i)).collect();
        let b = roles(&base, Role::Firing)[0];
        use_part(&mut base, b);
        for _ in 0..12 {
            let e = (0..90000).map(|_| v(r.r(-7.0, 7.0), r.r(-4.0, 7.0), r.r(-12.0, 9.0))).find(|&e| sdf(&base, e) > 0.6 && on.iter().any(|&i| base.exposed(i, e)) == (what == "in the open")).unwrap();
            let mut g = ship();
            for i in 0..g.parts.len() { g.parts[i].on = base.parts[i].on; }
            for k in 0..g.joints.len() { g.joints[k].alive = base.joints[k].alive; }
            for k in 0..g.rooms.len() { g.rooms[k].p = base.rooms[k].p; }
            g.nets();
            g.eye = e;
            g.press_box(b);
            wait(&mut g, HORN + 1.5, |_| false);
            assert!(kind(&g, false).is_empty());
            if g.suit < worst.0 { worst = (g.suit, e); }
        }
        println!("{what}: {worst:?}");
        assert!(worst.0 > 0.0, "{what} ended the shift at {worst:?}");
    }
}
/// Every wall of a full room cut free together is still one burst.
#[test] fn a_room_that_leaves_whole_bursts_once() {
    let mut g = ship();
    let walls: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].rooms.contains(&3) && Game::seals(&g.parts[i])).collect();
    assert!(walls.len() > 8);
    for k in 0..g.joints.len() { let (a, b) = (g.joints[k].a, g.joints[k].b); if walls.contains(&a) != walls.contains(&b) { g.joints[k].alive = false; } }
    // the hatch leads to the next room, which is empty here so that only one can burst
    g.rooms[1].p = 0.0;
    g.eye = v(-5.0, 0.0, 3.0);
    let at = g.eye;
    g.nets();
    g.rebuild(0, at);
    assert_eq!(slips(&g), vec![("Burst a pressurised room", 1)]);
    assert!(g.suit > 55.0, "suit {}", g.suit);
}
/// With the shield still on, the ramp off and nothing else touched, a tether takes the prize to the Vault.
#[test] fn the_seed_bank_leaves_through_the_ramp() {
    let mut g = ship();
    vent(&mut g);
    for i in kind(&g, true) { lead(&mut g, i, false); }
    let (ramp, bank) = (named(&g, "Loading ramp")[0], named(&g, "Seed bank")[0]);
    for w in [ramp, bank] { for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == w || g.joints[k].b == w) { g.cut_joint(k); } } }
    let b = g.parts[ramp].body; g.bodies[b].pos = v(40.0, -30.0, -30.0); g.bodies[b].vel = ZERO;
    assert!(g.loose(bank));
    let (p, whole) = (g.ppos(bank), g.parts[bank].value);
    g.eye = vantage(&g, p, Hit::Part(bank), 9).unwrap();
    aim_at(&mut g, p); g.step(); g.press_tether();
    assert!(g.pending.is_some());
    let mut r = Rng(4);
    let e = (0..20000).map(|_| v(r.r(5.0, 25.0), r.r(-10.0, 15.0), r.r(-10.0, 25.0))).find(|&e| sdf(&g, e) > 1.0 && g.cast(e, (g.bays[2].pos - e).norm(), 80.0, true).hit == Hit::Bay(2)).unwrap();
    g.eye = e; let t = g.bays[2].pos; aim_at(&mut g, t); g.vel = ZERO; g.step(); g.press_tether();
    assert_eq!(g.tethers.len(), 1);
    assert!(wait(&mut g, 60.0, |g| !g.parts[bank].alive), "the seed bank is stuck at {:?}", g.ppos(bank));
    assert!(g.paid >= whole * 0.95 && g.jobs[0] > 0, "paid {} of {whole}", g.paid);
}
#[test] fn the_three_shots_come_out_and_go_to_the_vault() {
    let mut g = ship();
    vent(&mut g);
    for i in kind(&g, true) {
        lead(&mut g, i, false);
        g.press_charge(i);
        assert!(g.loose(i));
        let b = g.parts[i].body;
        assert!(!g.live_load(b, 2), "a drawn shot was refused by the Vault");
    }
    assert_eq!(cost(&g, "Set off a charge"), 0);
}
