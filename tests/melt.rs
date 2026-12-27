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
        wait(&mut g, wait_for, |_| false);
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
    assert!(mould("Pig mould") < mould("Block mould") && mould("Block mould") < t("Holding pot") && t("Holding pot") < t("Furnace") && t("Furnace") < t("Feeder head"));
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
    assert!(wait(&mut g, 100.0, |g| g.liquid(pot) <= 0.0) && g.liquid(f) > 0.0, "the small pot freezes first");
    assert!(wait(&mut g, 120.0, |g| g.liquid(f) <= 0.0));
    assert!(slips(&g, "Let metal freeze in a furnace") == 2 && g.lost > 1000.0);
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
