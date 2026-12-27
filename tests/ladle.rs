//! Cloud Ladle: what is only true of this ship. Acid and fuel share the outside of the hull, and one can set off the other.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*};

fn legs(g: &Game) -> Vec<usize> { (0..g.joints.len()).filter(|&k| [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Trap)).collect() }
fn away(g: &mut Game) { g.eye = v(0.0, 60.0, 0.0); g.vel = ZERO; }

/// Opens the dead leg that faces a fuel valve or line, and says whether anything burned or blew up.
fn open_onto_fuel(safe: bool) -> (usize, usize, u32) {
    let mut n = (0, 0, 0);
    for t in 0..legs(&fresh(6, 4)).len() {
        let mut g = fresh(6, 4);
        let k = legs(&g)[t];
        if !matches!(g.lands(k), Some((i, _)) if matches!(g.parts[i].role, Role::FuelValve | Role::FuelLine)) { continue; }
        if safe { make_safe(&mut g); }
        n.0 += 1;
        away(&mut g);
        g.cut_joint(k);
        let (mut burned, seams) = (false, g.joints.iter().filter(|j| j.alive && j.line == Line::Fuel).count());
        for _ in 0..(20.0 / DT) as i32 { away(&mut g); g.step(); burned |= !g.fires.is_empty() || g.ev.iter().any(|e| e.name == "boom" || e.name == "ignite"); g.ev.clear(); }
        if g.joints.iter().filter(|j| j.alive && j.line == Line::Fuel).count() < seams { n.1 += 1; }
        n.2 += burned as u32;
    }
    n
}
#[test] fn acid_on_a_live_fuel_joint_burns() { let (tried, opened, burned) = open_onto_fuel(false); println!("{tried} legs face fuel, {opened} opened a joint, {burned} burned"); assert!(tried >= 3 && opened >= 2 && burned >= 2); }
#[test] fn with_the_fuel_shut_and_purged_it_does_not() { let (tried, _, burned) = open_onto_fuel(true); assert!(tried >= 3 && burned == 0, "{burned} burned"); }
/// No slot is a trick: each dead leg points at a part the player can see it pointing at, less than six metres off.
#[test] fn every_slot_points_at_something_near() {
    let g = fresh(6, 0);
    for k in legs(&g) { let (i, t) = g.lands(k).expect("a slot that faces nothing"); assert!((0.3..6.0).contains(&t), "{} at {t:.1} m", g.parts[i].name); }
    assert!(legs(&g).len() >= 8);
}
