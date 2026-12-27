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
