//! Crooked Kettle: flames keep the metal hot and the pipes full, and the pipes stand in front of the moulds.
mod common;
use common::*;
use ship_wrecker::{math::*, melt::*, sim::*};

const K: usize = 6;
const X: V3 = V3 { x: 1.0, y: 0.0, z: 0.0 };
const Y: V3 = V3 { x: 0.0, y: 1.0, z: 0.0 };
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

fn said(g: &mut Game) -> Vec<String> { std::mem::take(&mut g.msgs).into_iter().map(|m| m.0.to_string()).collect() }
fn seam(g: &Game, a: usize, b: usize) -> usize { (0..g.joints.len()).find(|&k| { let j = &g.joints[k]; [j.a, j.b] == [a, b] || [j.a, j.b] == [b, a] }).unwrap() }
fn press(g: &mut Game, n: &str) -> String { let k = valves(g, n)[0]; said(g); use_part(g, k); away(g); said(g).join(" ") }
/// Everything the game says about fuel has to be true, in the odd corners too.
#[test] fn what_the_game_says_about_fuel_is_true() {
    let mut g = kettle();
    // the purge port on a running ship names the two valves that matter, not all seven
    let port = named(&g, "Purge port");
    use_part(&mut g, port); away(&mut g);
    assert!(said(&mut g).join(" ").contains("Shut both tank valves"));
    // an arm is gone, its pipe is filled again: nothing is left to burn it dry
    assert!(press(&mut g, "3").contains("The flame burns the pipe dry"));
    wait(&mut g, 6.0, |_| false);
    let (arm, pipe) = (named(&g, "Fuel arm 3"), named(&g, "Fuel pipe 3"));
    let k = seam(&g, arm, pipe);
    g.cut_joint(k);
    assert!(slips(&g).is_empty());
    press(&mut g, "3"); wait(&mut g, 4.0, |_| false);
    assert!(g.volatile(pipe));
    let t = press(&mut g, "3");
    assert!(t.contains("has no flame"), "{t}");
    // everything shut: the port cannot reach pipe 3, and says so
    for k in valves(&g, "") { use_part(&mut g, k); }
    away(&mut g); wait(&mut g, 8.0, |_| false);
    use_part(&mut g, port); away(&mut g); said(&mut g); wait(&mut g, 4.0, |_| false);
    let t = said(&mut g).join(" ");
    assert!(g.volatile(pipe) && t.contains("Fuel pipe 3 is still full") && !t.contains("Safe to cut"), "{t}");
    // and what it says to do works
    press(&mut g, "3");
    use_part(&mut g, port); away(&mut g); said(&mut g); wait(&mut g, 4.0, |_| false);
    assert!(!g.volatile(pipe) && said(&mut g).join(" ").contains("Safe to cut"));
}
/// The blade shows a warning on every seam that would burn, a pipe that burnt through included.
#[test] fn no_fire_comes_without_a_warning() {
    let mut g = kettle();
    let (arm, pipe, valve) = (named(&g, "Fuel arm 1"), named(&g, "Fuel pipe 1"), valves(&g, "1")[0]);
    let k = seam(&g, arm, pipe);
    g.cut_joint(k);
    press(&mut g, "1"); wait(&mut g, 30.0, |_| false);
    let t = press(&mut g, "1");
    assert!(t.contains("burnt through"), "{t}");
    let k = seam(&g, pipe, valve);
    g.marked = vec![k];
    assert!(g.culprit().is_some(), "cutting this burns, and nothing warned");
    // all full lines at the start name themselves and a way out
    let g = kettle();
    for i in 0..g.parts.len() { if g.volatile(i) && g.parts[i].role == ship_wrecker::ships::Role::FuelLine { let t = g.advice(i).unwrap(); assert!(t.starts_with(g.parts[i].name) && t.contains("Shut"), "{t}"); } }
}
#[test] fn a_loose_mould_takes_no_metal() {
    let mut g = kettle();
    let i = furnace(&g, "1");
    let p = g.ppos(i) + v(g.parts[i].prims[0].half.z, 0.5, 0.0);
    let Lands::Mould(m) = g.lands(i, p, X).0 else { panic!("line 1 is not clear") };
    for k in 0..g.joints.len() { if g.joints[k].alive && [g.joints[k].a, g.joints[k].b].contains(&m) { g.cut_joint(k); } }
    assert!(g.loose(m) && g.lands(i, p, X).0 == Lands::Part(m));
    assert!(g.outlook(i, p, X).0.contains("is loose"), "{:?}", g.outlook(i, p, X));
}
/// Unhooking a full furnace without touching its own clamps is charged like cutting them.
#[test] fn a_full_furnace_cannot_be_unhooked_for_free() {
    let mut g = kettle();
    press(&mut g, "4"); wait(&mut g, 6.0, |_| false);
    let f = furnace(&g, "4");
    // cut round it: every seam of whatever it stands on and hangs from
    let near: Vec<usize> = g.joints.iter().filter(|j| j.a == f || j.b == f).map(|j| if j.a == f { j.b } else { j.a }).collect();
    for k in 0..g.joints.len() { let (a, b) = (g.joints[k].a, g.joints[k].b); if g.joints[k].alive && a != f && b != f && (near.contains(&a) || near.contains(&b)) { g.cut_joint(k); } }
    wait(&mut g, 0.5, |_| false);
    assert!(g.loose(f) && slips(&g).iter().any(|s| s.0 == "Cut a full furnace loose"), "{:?}", slips(&g));
}
/// The widest blade reaches across to the next furnace from some places. Every clamp has to have a good place to stand.
#[test] fn every_furnace_clamp_can_be_cut_without_touching_the_next_furnace() {
    let mut g = fresh(K, 4);
    let mut worst = (1.0f32, String::new());
    for k in 0..g.joints.len() {
        let (a, b) = (g.joints[k].a, g.joints[k].b);
        let Some(f) = [a, b].into_iter().find(|&i| g.parts[i].name == "Furnace") else { continue };
        let (t, mut r, mut n, mut good) = (g.jpos(k), Rng(9), 0, 0);
        for _ in 0..4000 {
            let d = r.dir();
            let e = t + d * r.r(1.0, 6.0);
            if g.cast(e, d * -1.0, 20.0, false).hit != Hit::Joint(k) || sdf(&g, e) < 0.5 { continue; }
            n += 1;
            (g.eye, g.vel) = (e, ZERO);
            aim_at(&mut g, t);
            good += [false, true].into_iter().any(|turned| { g.turned = turned; g.aim = g.cast(g.eye, g.fwd(), 80.0, true); let m = g.fan().1; m.contains(&k) && !m.iter().any(|&q| [g.joints[q].a, g.joints[q].b].iter().any(|&i| i != f && g.parts[i].name == "Furnace")) }) as u32;
            if n >= 60 { break; }
        }
        let share = good as f32 / (n as f32).max(1.0);
        if share < worst.0 { worst = (share, format!("furnace {} / {}: {good} of {n}", g.parts[f].label, g.parts[a + b - f].name)); }
    }
    println!("worst: {worst:?}");
    assert!(worst.0 > 0.4, "{worst:?}");
}

/// The engines' and the satellite's pipes have no flame. Each has its own valve and its own port, and one port never empties the other's pipe.
#[test] fn a_pipe_with_no_flame_is_shut_and_purged_at_its_own_port() {
    for (l, valve, pipe, port, tank) in [("E", "Engine valve", "Engine pipe", "Engine purge port", "Engine tank"), ("S", "Satellite valve", "Drain pipe", "Drain purge port", "Dead satellite")] {
        let mut g = kettle();
        let (riser, i, p, t) = (named(&g, "Fuel riser"), named(&g, pipe), named(&g, port), named(&g, tank));
        assert!(g.volatile(i) && g.volatile(t));
        assert!(g.advice(i).unwrap().contains("Shut its valve, then purge it"), "{:?}", g.advice(i));
        use_part(&mut g, p); away(&mut g);
        let said1 = said(&mut g).join(" ");
        assert!(g.purge <= 0.0 && said1.contains("Shut its valve first"), "{said1}");
        let said2 = press(&mut g, l);
        assert!(said2.contains(valve) && said2.contains("No flame"), "{said2}");
        wait(&mut g, 10.0, |_| false);
        assert!(g.volatile(i), "nothing burns this pipe dry");
        use_part(&mut g, p); away(&mut g); said(&mut g); wait(&mut g, 4.0, |_| false);
        let said3 = said(&mut g).join(" ");
        assert!(!g.volatile(i) && g.volatile(named(&g, "Trim pipe")) == (l == "S") && g.volatile(riser), "the wrong pipe was emptied");
        assert!(said3.contains("Safe to cut"), "{said3}");
        let k = seam(&g, i, named(&g, valve));
        g.cut_joint(k); wait(&mut g, 1.0, |_| false);
        assert!(g.fires.is_empty() && slips(&g).is_empty(), "{:?}", slips(&g));
        // the lazy way
        let mut g = kettle();
        let k = seam(&g, i, named(&g, valve));
        g.cut_joint(k); wait(&mut g, 1.0, |_| false);
        assert!(!g.fires.is_empty() && slips(&g).iter().any(|s| s.0 == "Cut a full fuel line"), "{:?}", slips(&g));
    }
}
/// A bin that drifts through a pour for a moment costs nothing. One that stays there does.
#[test] fn a_few_drops_are_free_and_a_spill_is_not() {
    for (secs, free) in [(0.7, true), (2.0, false)] {
        let mut g = kettle();
        let (i, bin) = (furnace(&g, "1"), named(&g, "Reject bin"));
        let p = (-18..18).map(|h| g.ppos(i) + v(g.parts[i].prims[0].half.z, h as f32 * 0.05, 0.0)).find(|&p| { let mut h = kettle(); h.parts[bin].alive = false; g.lands(i, p, X).0 == Lands::Part(bin) && matches!(h.lands(i, p + Y * 0.1, X).0, Lands::Mould(_)) && matches!(h.lands(i, p - Y * 0.1, X).0, Lands::Mould(_)) }).unwrap();
        g.tap(i, p, X);
        assert!(wait(&mut g, 3.0, |g| g.streams.iter().any(|s| s.drip > 0.0)), "it never reached the bin");
        wait(&mut g, secs, |_| false);
        g.parts[bin].alive = false;
        wait(&mut g, 12.0, |g| g.streams.is_empty());
        assert_eq!((g.lost < 0.5, slips(&g).is_empty()), (free, free), "{secs} s: lost {}, {:?}", g.lost, slips(&g));
    }
}
