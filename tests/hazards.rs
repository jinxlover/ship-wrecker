//! Every way to be hurt: said before it happens, blamed on the right thing, and named at the time.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*};

fn count(g: &Game, name: &str) -> u32 { g.slips.iter().find(|x| x.name == name).map_or(0, |x| x.count) }
fn said(g: &Game, t: &str) -> bool { g.msgs.iter().any(|m| m.0.contains(t)) }

/// A piece on its way to a bay can come from behind. It shoves the player, and that is all: nobody can look out for it.
#[test] fn a_piece_from_behind_is_not_a_crash() {
    let mut g = fresh(0, 0);
    let i = (0..g.parts.len()).find(|&i| g.parts[i].name == "Deck plate").unwrap();
    for j in &mut g.joints { if j.a == i || j.b == i { j.alive = false; } }
    let (b, at) = (g.parts[i].body, g.ppos(i));
    g.rebuild(b, at);
    let b = g.parts[i].body;
    assert!(!g.bodies[b].fixed, "the plate is not free");
    g.eye = v(0.0, 50.0, 0.0); g.vel = ZERO;
    g.bodies[b].pos = g.eye - Y * (g.parts[i].radius + 2.0); g.bodies[b].vel = Y * 11.0; g.bodies[b].w = ZERO;
    for _ in 0..60 { g.step(); }
    assert!(g.vel.y > 1.0, "it never hit: {:?}", g.vel);
    assert!(g.slips.is_empty() && g.suit == 100.0, "billed for being hit: {:?}, suit {}", g.slips.iter().map(|x| x.name).collect::<Vec<_>>(), g.suit);
}
/// Flying into the hull at speed still costs, and says so at once.
#[test] fn a_crash_is_named_when_it_happens() {
    let mut g = fresh(0, 4);
    let t = g.ppos((0..g.parts.len()).find(|&i| g.parts[i].name == "Deck plate").unwrap());
    g.eye = t + Y * 6.0;
    for _ in 0..120 { g.vel = -Y * 11.0; g.step(); if count(&g, "Hit something at speed") > 0 { break; } }
    assert_eq!(count(&g, "Hit something at speed"), 1);
    assert!(g.suit < 100.0 && said(&g, "too fast"), "nothing said why");
}
/// The words say to tether a loose charge to the Vault. Doing just that, at once, must not set it off.
#[test] fn a_charge_can_be_tethered_where_it_was_pulled() {
    let (mut n, mut first, all) = (0, 0, roles(&fresh(COURTESY, 0), Role::Charge));
    for i in all {
        let mut g = fresh(COURTESY, 0);
        if vantage(&g, g.ppos(i), Hit::Part(i), 77).is_none() { continue; }
        use_part(&mut g, i); g.step(); g.press_use(); g.step();
        if !g.loose(i) { continue; }
        n += 1;
        for _ in 0..2 { g.key(10, true); g.key(10, false); g.step(); }
        let home = wait(&mut g, 60.0, |g| !g.parts[i].alive);
        assert!(g.slips.is_empty(), "{i} went off: {:?}", g.slips.iter().map(|x| x.name).collect::<Vec<_>>());
        assert!(home || said(&g, "Grab the piece and guide it out"), "{i} hangs somewhere and nothing says so");
        first += home as u32;
    }
    // the one between the two hulls has to be led out by hand
    assert!(n >= 3 && first >= 2, "{first} of {n} charges got home alone");
}
