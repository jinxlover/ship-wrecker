//! A giant that is left half cut comes back as it was, and a record that is damaged gives a whole ship.
use ship_wrecker::{math::*, ships::*, sim::*, wreck};

fn giant(kept: &str) -> Game {
    let mut g = Game::new();
    g.early = true;
    g.save.ext.open = !0;
    g.kept = kept.into();
    g.start(VIGIL);
    assert!(g.big);
    g
}
/// Cut at random: seams, plates in two, and slanted.
fn hack(g: &mut Game, r: &mut Rng, rounds: usize) {
    for round in 0..rounds {
        let live: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].alive).collect();
        let k = live[(r.f() * (live.len() - 1) as f32) as usize];
        if round % 3 == 0 { let i = g.joints[k].a; let (p, q) = g.pose(i); if let Some(c) = g.split_at(i, q.rot(if round % 2 == 0 { X } else { v(0.7, 0.0, 0.7) }), p) { g.cut_part(i, c); } } else { g.cut_joint(k); }
        g.eye = v(200.0, 60.0, 0.0);
        g.suit = 100.0;
        g.step();
    }
}
fn same(a: &Game, b: &Game) {
    assert_eq!(a.parts.len(), b.parts.len());
    assert_eq!(a.joints.len(), b.joints.len());
    for i in 0..a.parts.len() {
        let (p, q) = (&a.parts[i], &b.parts[i]);
        assert_eq!(p.alive, q.alive, "{} {i}", p.name);
        if !p.alive { continue; }
        assert!((a.ppos(i) - b.ppos(i)).len() < 0.02, "{} {i} moved {:.3} m", p.name, (a.ppos(i) - b.ppos(i)).len());
        assert!((p.mass - q.mass).abs() < 0.01 && (p.value - q.value).abs() < 0.02 && p.on == q.on && p.src == q.src && p.name == q.name, "{} {i}", p.name);
        assert_eq!(p.prims.len(), q.prims.len());
        for (x, y) in p.prims.iter().zip(&q.prims) { assert!((x.half - y.half).len() < 1e-3 && x.clips().count() == y.clips().count()); }
    }
    for k in 0..a.joints.len() {
        let (p, q) = (&a.joints[k], &b.joints[k]);
        assert_eq!(p.alive, q.alive, "seam {k}");
        if p.alive { assert!((p.a, p.b, p.left, p.kind as u8) == (q.a, q.b, q.left, q.kind as u8), "seam {k}"); assert!((a.jpos(k) - b.jpos(k)).len() < 0.03, "seam {k} moved {:.3} m", (a.jpos(k) - b.jpos(k)).len()); }
    }
    let loose = |g: &Game| g.bodies.iter().skip(1).filter(|b| b.alive).count();
    assert_eq!(loose(a), loose(b));
}

#[test]
fn a_half_cut_giant_comes_back_as_it_was() {
    let mut g = giant("");
    let mut r = Rng(11);
    let mut text = String::new();
    for shift in 1..=3 {
        hack(&mut g, &mut r, 150);
        g.paid += 500.0;
        g.lost += 3.0;
        text = g.record();
        let mut h = giant(&text);
        assert_eq!(h.wreck.shift, shift);
        assert!((h.paid - g.paid).abs() < 0.01 && (h.lost - g.lost).abs() < 0.01 && h.shift_paid() == 0.0);
        same(&g, &h);
        // and it is still a ship that can be worked on
        hack(&mut h, &mut r, 10);
        println!("shift {shift}: {} characters, {} parts, {} loose", text.len(), g.parts.len(), g.grid.loose.len());
        g = giant(&text);
    }
    assert!(text.len() < 200_000, "{} characters", text.len());
}

#[test]
fn a_damaged_record_gives_a_whole_ship() {
    let mut g = giant("");
    let whole = g.parts.len();
    hack(&mut g, &mut Rng(3), 60);
    let good = g.record();
    let mut r = Rng(8);
    let mut bad: Vec<String> = vec!["x".into(), "AAAA".into(), "é".into(), good[..good.len() / 2].into(), good[4..].into(), format!("{good}AAAA")];
    for _ in 0..40 { let k = (r.f() * (good.len() - 1) as f32) as usize; let c = if &good[k..k + 1] == "Q" { "g" } else { "Q" }; bad.push(format!("{}{c}{}", &good[..k], &good[k + 1..])); }
    let mut h = giant("");
    for b in &bad { assert!(!wreck::load(&mut h, b), "damaged text was taken"); }
    let h = giant(&bad[7]);
    assert!(h.parts.len() == whole && h.parts.iter().all(|p| p.alive) && h.joints.iter().filter(|j| j.half.x > 0.0).all(|j| j.alive) && h.paid == 0.0);
}

#[test]
fn leaving_a_giant_costs_nothing_and_the_score_waits_for_the_finish() {
    let mut g = giant("");
    let money = g.save.money;
    g.paid += g.total * 0.3;
    g.finish("");
    assert!(g.phase == Phase::Done && g.save.money == money && g.fee == 0 && !g.kept.is_empty());
    assert_eq!((g.save.caps[0].best, g.save.caps[0].score), (0, 0), "a wreck that is not finished has no score yet");
    let kept = g.kept.clone();
    let mut g = giant(&kept);
    assert!((g.pct() as i32 - 30).abs() <= 1 && g.wreck.shift == 1);
    let goal = g.wreck.goal;
    g.paid += goal + 1.0;
    g.step();
    assert!(g.wreck.met && g.save.money > money, "the goal of the shift pays a little");
    g.paid = g.total * 0.97;
    g.finish("");
    assert!(g.kept.is_empty() && g.save.caps[0].best >= 96 && g.save.caps[0].score > 400, "{:?} {}", g.score(), g.save.caps[0].best);
}
