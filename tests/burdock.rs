//! What the Slow Burdock adds: legs sprung shut around a fuel tank, and a cross valve that can trap fuel.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*, *};

const S: usize = 5;
fn said(g: &Game, s: &str) -> bool { g.msgs.iter().any(|m| m.0.contains(s)) }
fn named(g: &Game, n: &str) -> Vec<usize> { (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.parts[i].name == n).collect() }
fn leg_line(g: &Game) -> f32 { named(g, "Leg ram").iter().map(|&i| g.parts[i].content).fold(0.0, f32::max) }
fn seams(g: &Game, i: usize) -> Vec<usize> { (0..g.joints.len()).filter(|&k| g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i)).collect() }

#[test] fn the_purge_needs_the_cross_valve_open_and_says_so() {
    let mut g = fresh(S, 0);
    let cross = named(&g, "Cross valve")[0];
    let purge = roles(&g, Role::Purge)[0];
    let tanks: Vec<usize> = roles(&g, Role::FuelValve).into_iter().filter(|&i| i != cross).collect();
    assert_eq!((roles(&g, Role::Tank).len(), tanks.len()), (3, 3));
    use_part(&mut g, purge);
    assert!(said(&g, "Close every red valve on a tank first") && g.purge <= 0.0);
    for &i in &tanks { use_part(&mut g, i); }
    use_part(&mut g, cross);
    assert!(leg_line(&g) > 0.9);
    g.msgs.clear();
    use_part(&mut g, purge);
    assert!(wait(&mut g, 9.0, |g| g.purge <= 0.0));
    assert!(leg_line(&g) > 0.9, "the purge went through a shut valve");
    assert!(said(&g, "Fuel is trapped") && !said(&g, "Safe to cut"));
    use_part(&mut g, cross);
    assert!(said(&g, "No tank feeds it"));
    g.msgs.clear();
    use_part(&mut g, purge);
    assert!(wait(&mut g, 9.0, |g| g.purge <= 0.0));
    assert!(leg_line(&g) < 0.05 && said(&g, "Safe to cut"));
}
#[test] fn an_open_valve_with_no_tank_behind_it_is_not_counted() {
    let mut g = fresh(S, 0);
    let cross = named(&g, "Cross valve")[0];
    let tanks: Vec<usize> = roles(&g, Role::FuelValve).into_iter().filter(|&i| i != cross).collect();
    use_part(&mut g, tanks[0]);
    assert!(!said(&g, "every valve") && g.parts[cross].on);
    let before = g.msgs.last().unwrap().0.clone();
    use_part(&mut g, tanks[1]); g.msgs.clear();
    use_part(&mut g, tanks[2]);
    let after = g.msgs.last().unwrap().0.clone();
    assert_ne!(before, after, "the last tank valve reads like the first");
    assert!(after.contains("purge") || after.contains("Purge"), "{after}");
}
/// Cut every seam of the first leg with full lines, then with purged ones.
#[test] fn a_leg_freed_with_fuel_in_the_line_burns_and_one_freed_dry_does_not() {
    for dry in [false, true] {
        let mut g = fresh(S, 0);
        if dry { make_safe(&mut g); }
        g.eye = v(0.0, 0.0, -30.0);
        let ram = named(&g, "Leg ram")[0];
        for k in seams(&g, ram) { if g.joints[k].alive { let (at, was) = (g.jpos(k), g.cut_state(k)); g.cut_joint(k); g.seam_cut(k, at, was); } }
        assert_eq!(g.slips.iter().any(|s| s.name == "Cut a full fuel line"), !dry, "dry: {dry}");
        wait(&mut g, 40.0, |_| false);
        assert_eq!(g.slips.iter().any(|s| s.name == "Blew up a fuel tank"), !dry, "dry: {dry}");
    }
}
#[test] fn the_drill_tank_going_up_lets_go_of_the_legs() {
    let mut g = fresh(S, 0);
    g.eye = v(0.0, 0.0, -30.0);
    let t = named(&g, "Drill tank")[0];
    assert!(named(&g, "Grab leg").iter().all(|&i| g.parts[i].load));
    g.explode(t, "test");
    for _ in 0..5 { g.step(); }
    let free = named(&g, "Grab leg").iter().filter(|&&i| !g.bodies[g.parts[i].body].fixed && !g.parts[i].load).count();
    assert!(free >= 1, "no leg sprang");
}
#[test] fn there_is_a_safe_side_to_free_every_leg_from() {
    let mut g = fresh(S, 0);
    make_safe(&mut g);
    for i in named(&g, "Grab leg") {
        let ks = seams(&g, i);
        for k in ks {
            if !g.joints[k].alive { continue; }
            let at = g.ppos(i);
            let out = v(at.x, at.y, 0.0).norm();
            let p = g.jpos(k);
            let mut found = false;
            for s in 1..60 {
                let Some(e) = vantage(&g, p, Hit::Joint(k), s) else { continue };
                if (e - at).len() < 4.5 && (e - at).norm().dot(out) > 0.4 { continue; }
                g.eye = e; found = true; break;
            }
            assert!(found, "no safe place to cut this seam from");
            g.cut_joint(k);
        }
    }
    assert!(g.slips.is_empty(), "{:?}", g.slips.iter().map(|s| s.name).collect::<Vec<_>>());
}
#[test] fn the_sixth_ship_is_saved_and_older_saves_still_load() {
    let mut g = Game::new();
    // a save from before this ship comes back the same, with the ship shut
    let old = "1,7,12000,1,3,7,0,2,5,900,650,1000,0,600,31";
    apply_ext(&mut g, old);
    assert_eq!(save_ext(&g), old);
    assert!(g.unlocked(4) && !g.unlocked(5));
    // a score already good enough opens it
    apply_ext(&mut g, "1,7,12000,1,3,7,0,2,5,900,650,1000,0,700,31");
    assert!(g.unlocked(5));
    g.save.best[5] = 88; g.save.ext.orders[5] = 5; g.save.ext.score[5] = 812;
    let e = save_ext(&g);
    // the first fifteen numbers stay where older builds look for them
    assert_eq!(e, "1,7,12000,1,3,7,0,2,5,900,650,1000,0,700,63,88,5,812");
    assert_eq!(save_text(&g).split(',').count(), 12);
    let mut h = Game::new();
    apply_ext(&mut h, &e);
    assert_eq!((h.save.best[5], &h.save.ext), (88, &g.save.ext));
    apply_ext(&mut h, "1,0,0,0,0,0,0,0,0,0,0,0,0,0,63,999,99,99999");
    assert!(h.save.best[5] <= 100 && h.save.ext.orders[5] < 8 && h.save.ext.score[5] <= 1000);
}
