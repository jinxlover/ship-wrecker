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
    for s in 0..6 { let g = shift(s, 1.0, SHIPS[s].par * 0.5); assert_eq!(g.score(), [500, 250, 250], "{}", SHIPS[s].name); }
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
    // a good Winter Assembly score from before there was a sixth ship opens it, a poor one does not
    for (score, open) in [(720, true), (690, false)] {
        let mut h = Game::new();
        apply_save(&mut h, "900,1,0,0,0,0,0,95,95,95,95,95");
        apply_ext(&mut h, &format!("1,7,12000,1,3,7,0,2,5,900,800,700,710,{score},31"));
        assert_eq!((h.unlocked(4), h.unlocked(5), h.save.ext.score[4], h.save.ext.score[5]), (true, open, score, 0));
    }
    // saves from before scoring still load
    apply_ext(&mut h, "1,7,12000,1,3,7,0,2,5");
    assert_eq!((h.save.ext.shifts, h.save.ext.score), (7, [0; 6]));
}
/// Pars and opening scores are the ones the design doc promises.
#[test] fn pars_and_opening_scores_match_the_design_doc() {
    let doc = include_str!("../docs/DESIGN.md");
    for (i, s) in SHIPS.iter().enumerate() {
        let opens = OPENS.get(i).map_or(String::new(), |o| format!("{o} "));
        let end = format!("| {}:{:02} | {opens}|", s.par as u32 / 60, s.par as u32 % 60);
        assert!(doc.lines().any(|l| l.starts_with(&format!("| {} |", s.name)) && l.ends_with(&end)), "{} {end}", s.name);
    }
}
#[test] fn every_work_order_names_a_real_part_and_pays() {
    for s in 0..6 { let g = fresh(s, 0); for j in &JOBS[s] { assert!(j.pay > 0 && (j.part.is_empty() || g.parts.iter().filter(|p| p.name == j.part).count() >= j.need as usize), "{}: {}", SHIPS[s].name, j.text); } }
}
