//! Molten metal: it leaves by the hole you cut, straight out, and it sets from the outside in, thick pieces last.
mod common;
use common::*;
use ship_wrecker::{math::*, melt::*, ships::*, sim::*};

fn bell() -> Game { fresh(5, 0) }
fn slips(g: &Game, name: &str) -> u32 { g.slips.iter().filter(|s| s.name == name).map(|s| s.count).sum() }
fn named(g: &Game, name: &str) -> usize { g.parts.iter().position(|p| p.name == name).unwrap() }
fn away(g: &mut Game) { g.eye = v(12.0, 14.0, -12.0); g.vel = ZERO; }
fn worth(g: &Game) -> f32 { g.parts.iter().filter(|p| p.alive).map(|p| p.value).sum::<f32>() }
fn clear_shot(g: &Game) -> (usize, V3, V3, usize) { pours(g).into_iter().find_map(|(i, p, n, l)| if let Lands::Mould(m) = l { Some((i, p, n, m)) } else { None }).unwrap() }
fn open_breaker(g: &mut Game) { for b in roles(g, Role::Breaker) { use_part(g, b); } away(g); }

#[test] fn a_tap_fills_the_mould_it_faces_and_nothing_is_lost() {
    let mut g = bell();
    let before = worth(&g);
    let (i, p, n, m) = clear_shot(&g);
    away(&mut g);
    assert!(g.tap(i, p, n));
    assert!(wait(&mut g, 9.0, |g| g.streams.is_empty()));
    let pig = g.melts.iter().find(|x| x.part == m).unwrap().pig;
    assert!(g.parts[pig].alive && g.parts[pig].value > 100.0, "no casting");
    assert!((worth(&g) - before).abs() < 1.0 && g.lost < 0.1 && g.slips.is_empty(), "{} to {}, lost {}, {:?}", before, worth(&g), g.lost, g.slips.iter().map(|s| s.name).collect::<Vec<_>>());
    assert!(g.melts.iter().any(|x| x.part == i && (x.amount - 75.0).abs() < 0.5), "one tap is a quarter of the furnace");
}
#[test] fn a_tap_with_nothing_in_front_is_a_spill() {
    let mut g = bell();
    let f = named(&g, "Furnace");
    let p = g.ppos(f) + v(0.0, 0.6, -0.9);
    away(&mut g);
    assert_eq!(g.lands(f, p, v(0.0, 0.0, -1.0)).0, Lands::Space);
    assert!(g.tap(f, p, v(0.0, 0.0, -1.0)));
    wait(&mut g, 9.0, |g| g.streams.is_empty());
    assert!(slips(&g, "Spilled metal") > 0 && g.lost > 500.0, "lost {}", g.lost);
}
#[test] fn a_mould_takes_one_pour() {
    let mut g = bell();
    let (i, p, n, m) = clear_shot(&g);
    away(&mut g);
    g.tap(i, p, n);
    wait(&mut g, 9.0, |g| g.streams.is_empty());
    assert_eq!(g.lands(i, p, n).0, Lands::Spent(m));
    g.tap(i, p, n);
    wait(&mut g, 9.0, |g| g.streams.is_empty());
    assert!(slips(&g, "Spilled metal") > 0);
    // and it stays used up after the casting is gone
    let pig = g.melts.iter().find(|x| x.part == m).unwrap().pig;
    g.parts[pig].alive = false;
    assert_eq!(g.lands(i, p, n).0, Lands::Spent(m));
}
#[test] fn standing_in_the_stream_burns() {
    let mut g = bell();
    let (i, p, n, _) = clear_shot(&g);
    g.eye = p + n * 0.6;
    assert_eq!(g.lands(i, p, n).0, Lands::Player);
    g.tap(i, p, n);
    for _ in 0..60 { g.eye = p + n * 0.6; g.vel = ZERO; g.step(); }
    assert!(g.suit < 90.0 && slips(&g, "Stood in the metal") > 0, "suit {}", g.suit);
    let mut h = bell();
    h.eye = p + n * 0.6 + v(1.6, 0.0, 0.0);
    h.tap(i, p, n);
    for _ in 0..60 { h.eye = p + n * 0.6 + v(1.6, 0.0, 0.0); h.vel = ZERO; h.step(); }
    assert_eq!(h.suit, 100.0, "a step to the side is enough");
}
#[test] fn cutting_a_full_vessel_loose_spills_it_all() {
    let mut g = bell();
    let f = named(&g, "Furnace");
    let k = (0..g.joints.len()).find(|&k| g.joints[k].a == f || g.joints[k].b == f).unwrap();
    assert!(g.wet_seam(k));
    away(&mut g);
    g.cut_joint(k);
    assert_eq!(slips(&g, "Cut a full furnace loose"), 1);
    assert!(wait(&mut g, 12.0, |g| g.liquid(f) < 0.5), "still holds {}", g.liquid(f));
    assert!(g.lost > 1500.0, "lost {}", g.lost);
    // empty, it can be cut like anything else
    let k = (0..g.joints.len()).find(|&k| g.joints[k].alive && (g.joints[k].a == f || g.joints[k].b == f)).unwrap();
    g.cut_joint(k);
    assert_eq!(slips(&g, "Cut a full furnace loose"), 1);
}
#[test] fn a_casting_cut_early_bleeds_and_a_set_one_does_not() {
    for wait_for in [3.0, 60.0] {
        let mut g = bell();
        let (i, p, n, m) = clear_shot(&g);
        away(&mut g);
        g.tap(i, p, n);
        wait(&mut g, 9.0, |g| g.streams.is_empty());
        wait(&mut g, wait_for * 1.7, |_| false);
        let pig = g.melts.iter().find(|x| x.part == m).unwrap().pig;
        let k = (0..g.joints.len()).find(|&k| g.joints[k].alive && (g.joints[k].a == pig || g.joints[k].b == pig)).unwrap();
        let v0 = g.parts[pig].value;
        g.cut_joint(k);
        wait(&mut g, 6.0, |g| g.streams.is_empty());
        if wait_for < 10.0 { assert!(slips(&g, "Cut a casting before it set") == 1 && g.parts[pig].value < v0 * 0.6); }
        else { assert!(g.slips.is_empty() && g.parts[pig].value == v0); }
    }
}
#[test] fn thick_pieces_set_last() {
    let g = bell();
    let t = |n: &str| g.melts.iter().find(|m| g.parts[if m.kind == Hold::Vessel { m.part } else { m.pig }].name == n).unwrap().time;
    let mould = |n: &str| g.melts.iter().find(|m| m.kind == Hold::Mould && g.parts[m.part].name == n).unwrap().time;
    assert!(mould("Pig mould") < mould("Block mould") && mould("Block mould") < t("Holding pot") && t("Holding pot") < t("Furnace") && t("Furnace") < t("Hot top"));
    // twice the size in every direction takes four times as long
    let k = |s: f32| set_time(s * s * s, 6.0 * s * s);
    assert!((k(2.0) / k(1.0) - 4.0).abs() < 0.01);
}
#[test] fn heat_holds_the_metal_and_the_breaker_takes_it_away() {
    let mut g = bell();
    let (f, pot) = (named(&g, "Furnace"), named(&g, "Holding pot"));
    away(&mut g);
    wait(&mut g, 120.0, |_| false);
    assert!(g.liquid(f) > 99.0 && g.liquid(pot) > 49.0, "live windings keep both liquid for as long as you like");
    open_breaker(&mut g);
    assert!(wait(&mut g, 160.0, |g| g.liquid(pot) <= 0.0) && g.liquid(f) > 0.0, "the small pot freezes first");
    assert!(wait(&mut g, 200.0, |g| g.liquid(f) <= 0.0));
    assert!(slips(&g, "Let metal freeze in a furnace") == 6 && g.lost > 1000.0);
    assert!(!g.wet_seam((0..g.joints.len()).find(|&k| g.joints[k].a == f || g.joints[k].b == f).unwrap()), "frozen is safe to cut");
}
#[test] fn the_pot_never_warms_again_once_its_feeder_is_cut() {
    let mut g = bell();
    let (f, pot, feed) = (named(&g, "Furnace"), named(&g, "Holding pot"), named(&g, "Pot feeder"));
    open_breaker(&mut g);
    for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == feed || g.joints[k].b == feed) { g.cut_joint(k); } }
    let b = g.parts[feed].body;
    g.bodies[b].pos += v(0.0, 0.0, -60.0);
    let brk = roles(&g, Role::Breaker)[0];
    use_part(&mut g, brk);
    away(&mut g);
    let set = |g: &Game, i: usize| g.melts.iter().find(|m| m.kind == Hold::Vessel && m.part == i).unwrap().set;
    let was = set(&g, pot);
    wait(&mut g, 30.0, |_| false);
    assert!(set(&g, pot) > was + 0.2, "the pot keeps setting");
    assert!(set(&g, f) < 0.05, "the furnace is warm again");
}
#[test] fn a_shot_at_a_full_vessel_cuts_no_seams() {
    let mut g = fresh(5, 4);
    let (i, p, _, _) = clear_shot(&g);
    let n = g.joints.iter().filter(|j| j.alive).count();
    g.eye = (1..40).find_map(|s| vantage(&g, p, Hit::Part(i), s * 77)).unwrap();
    g.vel = ZERO;
    aim_at(&mut g, p);
    for _ in 0..5 { g.step(); }
    assert!(g.marked.is_empty());
    g.input.laser = true; g.step(); g.input.laser = false;
    assert_eq!(g.streams.len(), 1);
    assert_eq!(g.joints.iter().filter(|j| j.alive).count(), n);
}
#[test] fn all_the_metal_on_board_has_a_way_out() {
    let mut g = fresh(5, 4);
    let all = worth(&g);
    pour_all(&mut g);
    assert!(g.slips.is_empty(), "{:?}", g.slips.iter().map(|s| s.name).collect::<Vec<_>>());
    assert!((worth(&g) - all).abs() < 1.0 && g.melts.iter().filter(|m| m.kind == Hold::Mould).all(|m| (m.amount - TAP).abs() < 0.5));
}
/// Every spot on the vessel wall, 5 cm apart, that pours into the given mould.
fn clean_spots(g: &Game, vessel: &str, n: V3, r: f32, hy: f32) -> usize {
    let i = named(g, vessel);
    let (c, s) = (g.ppos(i), v(-n.z, 0.0, n.x));
    let h = (hy / 0.05) as i32;
    (-h..=h).flat_map(|y| (-6..=6).map(move |x| (x, y))).filter(|&(x, y)| matches!(g.lands(i, c + n * r + s * (x as f32 * 0.05) + v(0.0, y as f32 * 0.05, 0.0), n).0, Lands::Mould(_))).count()
}
#[test] fn the_blocked_moulds_stay_blocked_until_the_way_is_cleared() {
    let mut g = bell();
    g.eye = v(12.0, 14.0, -12.0);
    let front = v(0.0, 0.0, -1.0);
    let gone = |g: &mut Game, n: &str| { let i = named(g, n); g.parts[i].alive = false; };
    assert_eq!(clean_spots(&g, "Furnace", v(-1.0, 0.0, 0.0), 0.9, 1.6), 0, "past the slag pan");
    assert_eq!(clean_spots(&g, "Holding pot", front, 0.75, 0.6), 0, "past the splash screen");
    gone(&mut g, "Splash screen");
    assert_eq!(clean_spots(&g, "Holding pot", front, 0.75, 0.6), 0, "past the pot feeder");
    gone(&mut g, "Pot feeder");
    assert!(clean_spots(&g, "Holding pot", front, 0.75, 0.6) > 50);
    gone(&mut g, "Slag pan");
    assert!(clean_spots(&g, "Furnace", v(-1.0, 0.0, 0.0), 0.9, 1.6) > 50);
}
#[test] fn holding_the_trigger_makes_one_hole() {
    let mut g = fresh(5, 4);
    let (i, p, _, _) = clear_shot(&g);
    g.eye = (1..40).find_map(|s| vantage(&g, p, Hit::Part(i), s * 77).filter(|e| { let a = g.cast(*e, (p - *e).norm(), 20.0, false); matches!(g.lands(i, a.p, a.n).0, Lands::Mould(_)) })).unwrap();
    let e = g.eye;
    g.vel = ZERO;
    aim_at(&mut g, p);
    g.step();
    g.input.laser = true;
    for _ in 0..300 { g.eye = e; g.vel = ZERO; g.step(); if g.streams.is_empty() { break; } }
    assert!(g.streams.len() <= 1 && g.slips.is_empty() && g.lost < 1.0, "{} streams, lost {}", g.streams.len(), g.lost);
}
#[test] fn dumping_the_metal_costs_the_same_fast_or_slow() {
    let cost = |gap: f32| {
        let mut g = bell();
        let f = named(&g, "Furnace");
        let p = g.ppos(f) + v(0.0, 0.6, -0.9);
        away(&mut g);
        for _ in 0..4 { g.tap(f, p, v(0.0, 0.0, -1.0)); wait(&mut g, gap, |_| false); }
        wait(&mut g, 30.0, |g| g.streams.is_empty());
        (slips(&g, "Spilled metal"), g.lost)
    };
    let (a, b) = (cost(0.5), cost(8.0));
    assert!(a.0 == 4 && b.0 == 4 && (a.1 - b.1).abs() < 20.0, "{a:?} {b:?}");
}
#[test] fn a_bay_does_not_pay_for_liquid_metal() {
    let mut g = bell();
    away(&mut g);
    let f = named(&g, "Furnace");
    let full = g.parts[f].value;
    let metal = g.melts.iter().find(|m| m.kind == Hold::Vessel && m.part == f).map(|m| m.worth * m.amount).unwrap();
    assert!(metal > 1000.0);
    // free the furnace with its cradle and lid still on, so that nothing opens it
    let keep: Vec<usize> = (0..g.parts.len()).filter(|&i| ["Furnace", "Furnace cradle", "Furnace lid"].contains(&g.parts[i].name)).collect();
    for k in 0..g.joints.len() { let j = &g.joints[k]; if j.alive && keep.contains(&j.a) != keep.contains(&j.b) { g.cut_joint(k); } }
    assert!(g.loose(f) && g.slips.iter().all(|s| s.name != "Cut a full furnace loose"));
    g.step();
    assert!(g.msgs.iter().any(|m| m.0.contains("still full")), "nobody was told: {:?}", g.msgs);
    let b = g.parts[f].body;
    g.tethers.push(Tether::new(End::Part(f, ZERO), End::Bay(1)));
    g.bodies[b].pos = g.bays[1].pos;
    g.step();
    assert!(!g.parts[f].alive && slips(&g, "Sent liquid metal to a bay") == 4 && g.paid < full - metal * 0.95, "paid {}", g.paid);
}
#[test] fn wasting_it_all_costs_more_than_a_third_of_the_score() {
    // leave the power off and walk away: the laziest way round the rule
    let mut g = bell();
    open_breaker(&mut g);
    wait(&mut g, 420.0, |_| false);
    let safety: u32 = g.slips.iter().map(|s| s.cost * s.count).sum();
    assert!(safety >= 60 && g.lost > g.total * 0.13, "{safety} safety, {} of {}", g.lost, g.total);
}
#[test] fn a_burst_seam_burns_whoever_is_next_to_it() {
    for (far, safe) in [(2.0, false), (9.0, true)] {
        let mut g = bell();
        let f = named(&g, "Furnace");
        let k = (0..g.joints.len()).find(|&k| g.joints[k].a == f || g.joints[k].b == f).unwrap();
        g.eye = g.jpos(k) + v(1.0, 0.0, 1.0).norm() * far;
        g.cut_joint(k);
        assert_eq!(g.suit == 100.0, safe, "at {far} m: {}", g.suit);
    }
}
/// The hot top's sides are under its winding and the furnace stands over its top.
#[test] fn the_hot_top_pours_up_once_the_furnace_is_gone_or_sideways_once_it_is_bare() {
    let mut g = bell();
    away(&mut g);
    let top = |g: &Game| { let i = named(g, "Hot top"); let c = g.ppos(i); (-13..=13).flat_map(|x| (-13..=13).map(move |z| (x, z))).filter(|&(x, z)| { let q = v(x as f32 * 0.05, 0.6, z as f32 * 0.05); g.parts[i].prims.iter().any(|p| { let l = p.rot.inv(q - p.pos); l.x.abs() <= p.half.x && l.z.abs() <= p.half.z }) && matches!(g.lands(i, c + q, Y).0, Lands::Mould(_)) }).count() };
    let gone = |g: &mut Game, names: &[&str]| for i in 0..g.parts.len() { if names.contains(&g.parts[i].name) { g.parts[i].alive = false; } };
    assert_eq!(top(&g), 0);
    gone(&mut g, &["Holding pot", "Pot winding", "Slide gate", "Runner", "Bus bar"]);
    assert_eq!(top(&g), 0, "the furnace is still in the way");
    gone(&mut g, &["Furnace", "Furnace cradle", "Furnace lid", "Furnace winding"]);
    assert!(top(&g) > 60, "{}", top(&g));
    // sideways: nothing until the winding is off, on either side
    for s in [-1.0f32, 1.0] { assert_eq!(clean_spots(&g, "Hot top", v(s, 0.0, 0.0), 0.68, 0.58), 0); }
    gone(&mut g, &["Hot top winding"]);
    for s in [-1.0f32, 1.0] { assert!(clean_spots(&g, "Hot top", v(s, 0.0, 0.0), 0.68, 0.58) > 50); }
    // eight metres up, and all of it arrives
    let i = named(&g, "Hot top");
    let p = g.ppos(i) + v(0.48, 0.6, 0.0);
    let was = g.lost;
    assert!(g.tap(i, p, Y));
    wait(&mut g, 12.0, |g| g.streams.is_empty());
    assert!(g.lost - was < 0.1 && g.melts.iter().any(|m| m.kind == Hold::Mould && g.parts[m.part].name == "Ceiling mould" && (m.amount - TAP).abs() < 0.5));
}
#[test] fn each_breaker_cools_only_its_own_vessels() {
    for (name, cold) in [("Furnace breaker", ["Furnace", "Holding pot"].as_slice()), ("Hot top breaker", &["Hot top"])] {
        let mut g = bell();
        let b = named(&g, name);
        use_part(&mut g, b);
        away(&mut g);
        wait(&mut g, 5.0, |_| false);
        for m in g.melts.iter().filter(|m| m.kind == Hold::Vessel) { assert_eq!(m.set > 0.0, cold.contains(&g.parts[m.part].name), "{name}: {}", g.parts[m.part].name); }
    }
}
