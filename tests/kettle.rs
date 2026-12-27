//! Crooked Kettle: flames keep the metal hot and the pipes full, and the pipes stand in front of the moulds.
mod common;
use common::*;
use ship_wrecker::{math::*, melt::*, sim::*};

const K: usize = 6;
const X: V3 = V3 { x: 1.0, y: 0.0, z: 0.0 };
const Z: V3 = V3 { x: 0.0, y: 0.0, z: 1.0 };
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

fn gone(g: &mut Game, name: &str) { for i in 0..g.parts.len() { if g.parts[i].name == name { g.parts[i].alive = false; } } }
/// Spots 5 cm apart over one flat of a furnace that pour into a mould, by the height they pour at: low and high.
fn open_spots(g: &Game, n: &str, out: V3) -> [usize; 2] {
    let i = furnace(g, n);
    let (c, s, r) = (g.ppos(i), v(-out.z, 0.0, out.x), g.parts[i].prims[0].half.z);
    let w = r * (std::f32::consts::PI / 8.0).tan() - 0.02;
    let mut k = [0, 0];
    for y in -18..=18 { for x in -8..=8 { let (a, h) = (x as f32 * 0.05, y as f32 * 0.05); if a.abs() < w && matches!(g.lands(i, c + out * r + s * a + v(0.0, h, 0.0), out).0, Lands::Mould(_)) { k[(c.y + h > 0.3) as usize] += 1; } } }
    k
}
/// The table in docs/ships/crooked-kettle.md, over the whole width of every flat.
#[test] fn every_blocked_line_is_blocked_until_its_own_part_is_gone() {
    let g = kettle();
    let shut = |g: &Game, n: &str, d: V3, k: usize| assert!(open_spots(g, n, d)[k] == 0, "furnace {n} line {k} is open: {:?}", open_spots(g, n, d));
    let open = |g: &Game, n: &str, d: V3, k: usize| assert!(open_spots(g, n, d)[k] > 30, "furnace {n} line {k} is shut: {:?}", open_spots(g, n, d));
    for (n, d, k) in [("1", X, 1), ("2", X, 0), ("5", X, 1)] { open(&g, n, d, k); }
    for (n, d, k, part) in [("1", X, 0, "Reject bin"), ("2", X, 1, "Fuel arm 1"), ("3", X, 0, "Fuel arm 2"), ("3", X, 1, "Fuel arm 2"), ("4", X, 0, "Fuel arm 3"), ("4", X, 1, "Fuel arm 5"), ("5", X, 0, "Fuel arm 4")] {
        shut(&g, n, d, k);
        let mut h = kettle();
        gone(&mut h, part);
        open(&h, n, d, k);
    }
    for (n, d, part) in [("1", Z * -1.0, "Belt motor"), ("5", Z, "Fuel riser")] {
        for k in [0, 1] { shut(&g, n, d, k); }
        let mut h = kettle();
        gone(&mut h, part);
        assert!(open_spots(&h, n, d).iter().sum::<usize>() > 60, "furnace {n} past the {part}: {:?}", open_spots(&h, n, d));
    }
}
#[test] fn a_shut_valve_puts_out_one_flame_and_only_that_furnace_cools() {
    let mut g = kettle();
    let (arm, burner) = (named(&g, "Fuel arm 3"), named(&g, "Burner 3"));
    wait(&mut g, 30.0, |_| false);
    assert!(g.volatile(arm) && g.flame(burner) && g.melts.iter().all(|m| m.set == 0.0), "left alone, nothing changes");
    let k = valves(&g, "3")[0];
    use_part(&mut g, k);
    away(&mut g);
    assert!(g.volatile(arm), "the pipe is still full just after");
    assert!(wait(&mut g, 6.0, |g| !g.volatile(arm)) && !g.flame(burner));
    wait(&mut g, 10.0, |_| false);
    for m in g.melts.iter().filter(|m| m.kind == Hold::Vessel) { assert_eq!(m.set > 0.0, g.parts[m.part].label == "3", "furnace {}", g.parts[m.part].label); }
    for n in ["1", "2", "4", "5"] { assert!(g.volatile(named(&g, &format!("Fuel arm {n}"))), "arm {n} went dry"); }
    // open it again and the furnace warms
    let set = |g: &Game| g.melts.iter().find(|m| m.part == furnace(g, "3")).unwrap().set;
    let was = set(&g);
    let k = valves(&g, "3")[0];
    use_part(&mut g, k);
    away(&mut g);
    assert!(wait(&mut g, 40.0, |g| set(g) <= 0.0) && was > 0.0 && g.flame(burner), "{was} to {}", set(&g));
}
#[test] fn a_lit_flame_empties_the_riser_and_without_one_the_purge_port_does() {
    for lit in [true, false] {
        let mut g = kettle();
        let riser = named(&g, "Fuel riser");
        for n in if lit { vec!["1", "2", "3", "4"] } else { vec!["1", "2", "3", "4", "5"] } { let k = valves(&g, n)[0]; use_part(&mut g, k); }
        away(&mut g);
        wait(&mut g, 8.0, |_| false);
        for k in valves(&g, "") { use_part(&mut g, k); }
        away(&mut g);
        assert_eq!(wait(&mut g, 12.0, |g| !g.volatile(riser)), lit);
        if !lit { let p = named(&g, "Purge port"); use_part(&mut g, p); away(&mut g); assert!(wait(&mut g, 8.0, |g| !g.volatile(riser)), "stuck with a full riser"); }
    }
}
#[test] fn metal_on_a_full_arm_lights_it_and_the_aim_line_warns() {
    for full in [true, false] {
        let mut g = kettle();
        let (i, arm) = (furnace(&g, "3"), named(&g, "Fuel arm 2"));
        if !full { let k = valves(&g, "2")[0]; use_part(&mut g, k); away(&mut g); assert!(wait(&mut g, 8.0, |g| !g.volatile(arm))); }
        let p = g.ppos(i) + v(g.parts[i].prims[0].half.z, 0.4, 0.0);
        assert_eq!(g.lands(i, p, X).0, Lands::Part(arm));
        assert_eq!(g.outlook(i, p, X), (if full { "Will set fire to fuel arm 2" } else { "Will hit the fuel arm 2" }.into(), false));
        g.tap(i, p, X);
        wait(&mut g, 2.5, |_| false);
        assert_eq!(slips(&g).iter().any(|s| s.0 == "Poured metal on a full fuel pipe"), full, "{:?}", slips(&g));
        assert_eq!(g.fires.is_empty(), !full);
    }
}
/// The other ship with molten metal has no burner, so nothing here may touch it.
#[test] fn the_burner_rule_leaves_other_ships_alone() {
    for s in 0..K { let g = fresh(s, 0); assert!((0..g.parts.len()).all(|i| !g.flame(i) && g.valve_note(i).is_none()), "ship {s}"); }
}
/// An arm cut while it is full burns, and the fire is stopped by the valve behind it.
#[test] fn a_full_arm_cut_loose_is_a_fire_and_a_valve_stops_it() {
    let mut g = kettle();
    let (a, p) = (named(&g, "Fuel arm 1"), named(&g, "Fuel pipe 1"));
    let k = (0..g.joints.len()).find(|&k| [g.joints[k].a, g.joints[k].b] == [a, p] || [g.joints[k].a, g.joints[k].b] == [p, a]).unwrap();
    g.cut_joint(k);
    wait(&mut g, 0.5, |_| false);
    assert!(!g.fires.is_empty() && slips(&g).iter().any(|s| s.0 == "Cut a full fuel line"));
    let v1 = valves(&g, "1")[0];
    use_part(&mut g, v1);
    away(&mut g);
    wait(&mut g, 60.0, |g| g.fires.is_empty());
    assert!(!slips(&g).iter().any(|s| s.0 == "Blew up a fuel tank"), "{:?}", slips(&g));
}
