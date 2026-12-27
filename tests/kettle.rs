//! Crooked Kettle: flames keep the metal hot and the pipes full, and the pipes stand in front of the moulds.
mod common;
use common::*;
use ship_wrecker::{math::*, melt::*, sim::*};

const K: usize = 6;
fn kettle() -> Game { let mut g = fresh(K, 0); away(&mut g); g }
fn away(g: &mut Game) { g.eye = v(12.0, 14.0, -12.0); g.vel = ZERO; }
fn named(g: &Game, name: &str) -> usize { g.parts.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no {name}")) }
fn furnace(g: &Game, n: &str) -> usize { g.parts.iter().position(|p| p.name == "Furnace" && p.label == n).unwrap() }
fn slips(g: &Game) -> Vec<(&'static str, u32)> { g.slips.iter().map(|s| (s.name, s.count)).collect() }

/// The narrowest and the widest blade, with nobody hurt and nothing spilt.
#[test] fn a_careful_player_gets_all_the_metal_out() {
    for lv in [0, 4] {
        let mut g = fresh(K, lv);
        let t = g.time;
        pour_all(&mut g);
        let full = g.melts.iter().filter(|m| m.kind == Hold::Mould && m.amount > 24.0).count();
        println!("level {lv}: {full} moulds full after {:.0} s, lost {:.0} of {:.0}, suit {:.0}, {:?}", g.time - t, g.lost, g.total, g.suit, slips(&g));
        assert!(g.suit > 99.0 && slips(&g).is_empty() && full == 12, "{:?}", slips(&g));
    }
}
