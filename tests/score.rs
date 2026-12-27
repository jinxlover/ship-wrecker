//! Scoring: salvage, speed and safety, and the mishaps that cost safety.
mod common;
use common::*;
use ship_wrecker::{ships::*, sim::*, *};

/// A shift with this share of the ship delivered after this many seconds.
fn shift(ship: usize, share: f32, secs: f32) -> Game { let mut g = fresh(ship, 0); g.paid = g.total * share; g.clock = secs; g }
/// A seam on a run that still carries power or fuel.
fn live(g: &Game, line: Line) -> Option<usize> { (0..g.joints.len()).find(|&k| { let j = &g.joints[k]; j.line == line && if line == Line::Power { g.powered(j.a) && g.powered(j.b) } else { g.volatile(j.a) && g.volatile(j.b) } }) }
fn sum(g: &Game) -> u32 { g.score().iter().sum() }

#[test] fn a_perfect_shift_is_worth_a_thousand() {
    for s in 0..SHIPS.len() { let g = shift(s, 1.0, SHIPS[s].par * 0.5); assert_eq!(g.score(), [500, 250, 250], "{}", SHIPS[s].name); }
}
#[test] fn slower_scores_less_and_time_never_takes_salvage_points() {
    let at = |k: f32| shift(1, 1.0, SHIPS[1].par * k).score();
    assert_eq!(at(0.5)[1], 250);
    assert_eq!(at(1.0)[1], 167);
    assert!(at(0.7)[1] > at(1.0)[1] && at(1.0)[1] > at(1.5)[1] && at(1.5)[1] > 0);
    assert_eq!(at(2.0)[1], 0);
    assert_eq!(at(9.0), [500, 0, 250]);
}
#[test] fn leaving_with_nothing_scores_nothing() {
    assert_eq!(sum(&shift(0, 0.0, 1.0)), 0);
    assert!(sum(&shift(0, 0.5, 1.0)) == 500);
}
#[test] fn mishaps_cost_safety_and_are_named() {
    // the same careless cut, near and far, is one named mishap per shot
    let mut g = fresh(3, 0);
    let k = live(&g, Line::Power).expect("a live seam");
    let (at, was) = (g.jpos(k), g.cut_state(k));
    g.seam_cut(k, at, was);
    let was = g.cut_state(k);
    g.seam_cut(k, at, was);
    assert_eq!(g.slips.iter().map(|s| (s.name, s.count)).collect::<Vec<_>>(), [("Cut live power", 1)]);
    assert_eq!(g.safety(), 80);
    g.paid = g.total; g.clock = 1.0;
    assert_eq!(g.score(), [500, 250, 200]);
    for i in 0..9 { g.time += 5.0; g.slip("Burst a pressurised room", 20); assert_eq!(g.slips[1].count, i + 1); }
    assert_eq!(g.safety(), 0);
}
#[test] fn a_tank_and_a_full_line_are_mishaps() {
    let mut g = fresh(2, 0);
    let k = live(&g, Line::Fuel).expect("a full line");
    let (at, was) = (g.jpos(k), g.cut_state(k));
    g.seam_cut(k, at, was);
    let t = roles(&g, Role::Tank)[0];
    g.explode(t, "test");
    let n: Vec<_> = g.slips.iter().map(|s| s.name).collect();
    assert!(n.contains(&"Cut a full fuel line") && n.contains(&"Blew up a fuel tank"), "{n:?}");
}
#[test] fn a_lost_shift_scores_nothing() {
    let mut g = shift(0, 0.8, 20.0);
    g.phase = Phase::Play;
    g.finish("The suit failed.");
    assert_eq!(g.score(), [0, 0, 0]);
}
#[test] fn the_best_score_is_kept_and_saved() {
    let mut g = shift(0, 1.0, 20.0);
    g.phase = Phase::Play; g.finish("");
    assert_eq!(g.save.ext.score[0], 1000);
    let e = save_ext(&g);
    let mut h = Game::new();
    apply_ext(&mut h, &e);
    assert_eq!(h.save.ext, g.save.ext);
    assert!(h.unlocked(1));
    g.start(0); g.finish("");
    assert_eq!((g.save.ext.score[0], g.old_score), (1000, 1000));
    // saves from before scoring still load
    apply_ext(&mut h, "1,7,12000,1,3,7,0,2,5");
    assert_eq!((h.save.ext.shifts, h.save.ext.score), (7, [0; SHIPS.len()]));
}
/// Saves written before the sixth ship: 15 numbers in the long line, 12 in the short one. Nothing in them may change.
#[test] fn saves_from_five_ships_lose_nothing() {
    for (score, opens) in [(OPENS[4] - 1, false), (OPENS[4], true)] {
        let mut g = Game::new();
        apply_save(&mut g, "4200,1,2,3,0,1,2,100,97,88,71,64");
        apply_ext(&mut g, &format!("1,9,31000,7,3,5,1,2,37,1000,800,760,655,{score},31"));
        assert_eq!((g.save.money, g.save.up, g.save.best), (4200, [1, 2, 3, 0, 1, 2], [100, 97, 88, 71, 64, 0, 0]));
        assert_eq!((g.save.ext.shifts, g.save.ext.earned, g.save.ext.orders, g.save.ext.taught), (9, 31000, [7, 3, 5, 1, 2, 0, 0], 37));
        assert_eq!(g.save.ext.score, [1000, 800, 760, 655, score as u16, 0, 0]);
        assert_eq!((0..7).map(|i| g.unlocked(i)).collect::<Vec<_>>(), [true, true, true, true, true, opens, false]);
        // an older build reads the first 15 numbers and must still find its own there
        assert_eq!(save_text(&g), "4200,1,2,3,0,1,2,100,97,88,71,64");
        assert!(save_ext(&g).starts_with(&format!("1,9,31000,7,3,5,1,2,37,1000,800,760,655,{score},")));
    }
}
/// Each ship after the fifth has its own numbers, alone or together.
#[test] fn the_later_ships_are_saved_too() {
    for which in [vec![5], vec![6], vec![5, 6]] {
        let mut g = Game::new();
        for &i in &which { (g.save.best[i], g.save.ext.score[i], g.save.ext.orders[i]) = (88 + i as u8, 800 + i as u16, i as u8); }
        g.save.ext.open = 127;
        let mut h = Game::new();
        apply_save(&mut h, &save_text(&g));
        apply_ext(&mut h, &save_ext(&g));
        assert_eq!((h.save.best, &h.save.ext), (g.save.best, &g.save.ext), "{which:?}");
    }
}
/// A save from the build with six ships: its sixth score opens the seventh ship, and only that.
#[test] fn a_six_ship_save_opens_the_seventh_by_score() {
    for (score, opens) in [(OPENS[5] - 1, false), (OPENS[5], true)] {
        let mut g = Game::new();
        apply_save(&mut g, "4200,1,2,3,0,1,2,100,97,88,71,64");
        apply_ext(&mut g, &format!("1,9,31000,7,3,5,1,2,37,1000,800,760,655,700,63,91,3,{score}"));
        assert_eq!((g.save.best[5], g.save.ext.score[5], g.save.ext.orders[5], g.save.best[6]), (91, score as u16, 3, 0));
        assert_eq!((g.unlocked(5), g.unlocked(6)), (true, opens));
    }
}
