//! Slow Quarry: the sixth ship and its rule. Every tight rope is balanced by the ones across from it.
mod common;
use common::*;
use ship_wrecker::{math::*, rig::*, ships::*, sim::*, *};

const S: usize = 5;
fn open_all(g: &mut Game) { g.save.ext.open = 62; }
fn quarry(lv: u8) -> Game { let mut g = Game::new(); open_all(&mut g); g.save.up = [lv; 6]; g.start(S); assert_eq!((g.phase, g.which), (Phase::Play, S)); g }

#[test] fn seams_touch_both_parts() {
    let ship = build(S);
    let bad: Vec<_> = ship.joints.iter().flat_map(|j| [j.a, j.b].map(|i| (j, i))).filter_map(|(j, i)| { let d = ship.parts[i].sdf(j.pos).0; (d > 0.27).then(|| format!("{} / {}: {} is {d:.2} m away at {:?}", ship.parts[j.a].name, ship.parts[j.b].name, ship.parts[i].name, j.pos)) }).collect();
    assert!(bad.is_empty(), "{} bad seams:\n{}", bad.len(), bad.join("\n"));
}
#[test] fn nothing_floats_free_at_the_start() {
    let g = quarry(0);
    let mut seen = vec![false; g.parts.len()];
    let mut q = vec![g.parts.iter().position(|p| p.anchor).expect("no anchor")];
    while let Some(i) = q.pop() { if std::mem::replace(&mut seen[i], true) { continue; } for j in &g.joints { if j.a == i { q.push(j.b) } else if j.b == i { q.push(j.a) } } }
    let loose: Vec<_> = (0..seen.len()).filter(|&i| !seen[i]).map(|i| (i, g.parts[i].name)).collect();
    assert!(loose.is_empty(), "unattached {loose:?}");
}
#[test] fn parts_do_not_overlap() {
    let ship = build(S);
    let (mut bad, mut pts) = (vec![], vec![]);
    for (i, p) in ship.parts.iter().enumerate() { for (k, q) in ship.parts.iter().enumerate() {
        if i == k || (p.pos - q.pos).len() > p.radius + q.radius { continue; }
        let (mut deep, mut wh) = (0.0f32, ZERO);
        for x in &p.prims { x.samples(&mut pts); for l in &pts { let w = p.pos + p.rot.rot(x.pos + x.rot.rot(*l)); let d = -q.sdf(w).0; if d > deep { deep = d; wh = w; } } }
        if deep > 0.12 { bad.push(format!("{} is {deep:.2} m inside {} at {:.2} {:.2} {:.2}", p.name, q.name, wh.x, wh.y, wh.z)); }
    } }
    bad.sort(); bad.dedup();
    assert!(bad.is_empty(), "{} overlaps:\n{}", bad.len(), bad.join("\n"));
}

// ---- the arithmetic, over every state ----
/// Which rope sets (bit masks) are safe, with a guy or without.
fn ok(r: &Rig, m: u32, guy: Option<[f32; 2]>) -> bool { if m == 0 { return true; } let (x, l) = r.sum(|i| m >> i & 1 == 1); Rig::holds(Rig::guyed(x, guy), l) }
fn cuts(r: &Rig, m: u32, guy: Option<[f32; 2]>) -> Vec<u32> { (0..r.ties.len()).filter(|i| m >> i & 1 == 1).map(|i| m & !(1 << i)).filter(|&q| ok(r, q, guy)).collect() }
fn full(r: &Rig) -> u32 { (1 << r.ties.len()) - 1 }
fn reach(r: &Rig) -> Vec<u32> { let mut seen = vec![full(r)]; let mut i = 0; while i < seen.len() { for q in cuts(r, seen[i], None) { if !seen.contains(&q) { seen.push(q); } } i += 1; } seen }
/// Share of blind orders that are safe, and how often a player who only dodges the next bad cut gets through.
fn odds(r: &Rig, m: u32, guy: Option<[f32; 2]>) -> (f64, f64) {
    if m == 0 { return (1.0, 1.0); }
    let c = cuts(r, m, guy);
    let s = c.iter().map(|&q| odds(r, q, guy)).fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
    (s.0 / m.count_ones() as f64, if c.is_empty() { 0.0 } else { s.1 / c.len() as f64 })
}
/// A safe order, heaviest rope first where there is a choice.
fn plan(r: &Rig, m: u32) -> Option<Vec<usize>> {
    if m == 0 { return Some(vec![]); }
    let mut c: Vec<usize> = (0..r.ties.len()).filter(|&i| m >> i & 1 == 1 && ok(r, m & !(1 << i), None)).collect();
    c.sort_by(|a, b| r.ties[*b].load.total_cmp(&r.ties[*a].load));
    c.into_iter().find_map(|i| plan(r, m & !(1 << i)).map(|mut p| { p.insert(0, i); p }))
}
fn rig<'a>(g: &'a Game, name: &str) -> (usize, &'a Rig) { g.rigs.iter().enumerate().find(|r| r.1.name == name).unwrap() }

#[test] fn every_pack_has_a_safe_order_and_none_is_easy_to_guess() {
    let g = quarry(0);
    for (name, blind, dodge) in [("kerb load", (0.3, 0.35), (0.99, 1.0)), ("spine", (0.004, 0.02), (0.2, 0.5)), ("slabs", (0.004, 0.02), (0.15, 0.4)), ("drums", (0.02, 0.05), (0.15, 0.4))] {
        let r = rig(&g, name).1;
        assert!(ok(r, full(r), None), "{name} does not hold as it stands");
        assert!(plan(r, full(r)).is_some(), "{name} cannot be done without a guy");
        let (a, b) = odds(r, full(r), None);
        println!("{name}: blind {:.1}%, dodging {:.0}%, {} states", a * 100.0, b * 100.0, reach(r).len());
        assert!(a > blind.0 && a < blind.1 && b >= dodge.0 && b <= dodge.1 + 1e-9, "{name}: blind {a}, dodging {b}");
    }
}
#[test] fn every_dead_end_can_be_opened_with_one_guy_at_the_lowest_level() {
    let g = quarry(0);
    let mut dead = 0;
    for r in &g.rigs { for m in reach(r) { if m != 0 && cuts(r, m, None).is_empty() {
        dead += 1;
        let h = g.guy_hold();
        // to a side bay the line runs a little aft or forward, so it gives four fifths of its hold
        assert!([-1.0f32, 1.0].iter().any(|x| !cuts(r, m, Some([x * h * 0.78, 0.0])).is_empty()) || [-0.5f32, 0.5].iter().any(|y| !cuts(r, m, Some([0.0, y * h])).is_empty()), "{} is stuck at {m:b}", r.name);
    } } }
    assert!(dead >= 5, "only {dead} dead ends: the packs no longer need a plan");
}
#[test] fn a_guy_never_plays_the_game() {
    let g = quarry(4);
    let h = g.guy_hold();
    for r in g.rigs.iter().filter(|r| r.name != "kerb load") { for a in 0..36 {
        let t = (a as f32 * 10.0).to_radians();
        let (blind, _) = odds(r, full(r), Some([t.sin() * h * 0.85, t.cos() * h * 0.85]));
        assert!(blind < 0.4, "{} with a guy at {}: {:.0}% of blind orders are safe", r.name, a * 10, blind * 100.0);
    } }
}

// ---- in the yard ----
/// Fly to a seam of a rope from somewhere its owner would call sensible, and shoot it.
fn cut_tie(g: &mut Game, r: usize, i: usize, clear: bool) { assert!(try_tie(g, r, i, clear), "nowhere to cut rope {i} of {}", g.rigs[r].name); }
fn try_tie(g: &mut Game, r: usize, i: usize, clear: bool) -> bool {
    let t = g.rigs[r].ties[i].clone();
    let Some(spot) = t.seams.iter().flat_map(|&k| (1..40u32).map(move |s| (k, s))).find_map(|(k, s)| {
        let e = vantage(g, g.jpos(k), Hit::Joint(k), s * 91 + k as u32)?;
        g.eye = e;
        if g.in_path(&t) == clear { return None; }
        g.vel = ZERO; g.reload = 0.0;
        let at = g.jpos(k);
        aim_at(g, at);
        g.step();
        let l = g.look_rig()?;
        (l.rig == r && l.cuts == [i] && l.path != clear).then_some(k)
    }) else { return false };
    g.reload = 0.0;
    g.key(7, true); g.step(); g.key(7, false);
    assert!(!g.joints[spot].alive, "the shot missed");
    let e = g.eye;
    for _ in 0..30 { g.eye = e; g.vel = ZERO; g.step(); }
    true
}
fn names(g: &Game) -> Vec<(&'static str, u32)> { g.slips.iter().map(|s| (s.name, s.count)).collect() }

#[test] fn a_planned_order_takes_every_pack_apart_without_a_mark() {
    let mut g = quarry(0);
    make_safe(&mut g);
    for r in 0..g.rigs.len() {
        let p = plan(&g.rigs[r], full(&g.rigs[r])).unwrap();
        for i in p { cut_tie(&mut g, r, i, true); }
        assert_eq!(g.rigs[r].state, Pack::Off, "{}", g.rigs[r].name);
    }
    assert!(g.slips.is_empty() && g.suit > 99.0 && g.lost < 1.0, "{:?} {} {}", names(&g), g.suit, g.lost);
}
#[test] fn a_bad_order_opens_the_pack_and_costs() {
    for (name, slip, cost) in [("slabs", "Let the slab pack open", 40), ("drums", "Let the drum pack open", 40), ("spine", "Let the main stays go", 40), ("kerb load", "Let the kerb load go", 15)] {
        let mut g = quarry(0);
        make_safe(&mut g);
        let r = rig(&g, name).0;
        let worth: f32 = g.rigs[r].stones.iter().map(|&i| g.parts[i].value).sum();
        while g.rigs[r].state == Pack::Tight {
            let on: Vec<usize> = (0..g.rigs[r].ties.len()).filter(|&i| g.rigs[r].ties[i].on).collect();
            let m = on.iter().fold(0u32, |a, i| a | 1 << i);
            let i = on.iter().copied().find(|&i| m != 1 << i && !ok(&g.rigs[r], m & !(1 << i), None)).unwrap_or(on[0]);
            cut_tie(&mut g, r, i, true);
        }
        assert_eq!(g.rigs[r].state, Pack::Open, "{name}");
        assert!(names(&g).contains(&(slip, 1)), "{name}: {:?}", names(&g));
        assert!(g.safety() as i32 <= 100 - cost, "{name}: safety {}", g.safety());
        assert!((g.lost - worth * 0.5).abs() < worth * 0.02 + 1.0, "{name}: lost {} of {worth}", g.lost);
        assert!(g.rigs[r].stones.iter().any(|&i| g.parts[i].alive && g.loose(i) && g.bodies[g.parts[i].body].vel.len() > 0.5), "{name}: nothing moved");
        // the others are untouched
        assert!(g.rigs.iter().enumerate().all(|(k, q)| k == r || q.state == Pack::Tight), "{name} took another pack with it");
    }
}
#[test] fn two_ropes_across_cut_in_one_shot_are_judged_together() {
    // 45 and 225 cancel; 45 and 135 do not
    for (pair, state) in [([0usize, 2], Pack::Tight), ([0, 1], Pack::Open)] {
        let mut g = quarry(0);
        for i in pair { let k = g.rigs[0].ties[i].seams[0]; g.joints[k].alive = false; }
        g.eye = v(0.0, 60.0, 0.0);
        g.step();
        assert_eq!(g.rigs[0].state, state, "{pair:?}");
    }
}
#[test] fn freeing_a_member_under_load_lets_the_lot_go() {
    let base = quarry(0);
    for r in 0..base.rigs.len() {
        for &i in &base.rigs[r].held {
            let mut g = quarry(0);
            g.eye = v(0.0, 60.0, 0.0);
            // part everything that holds this one, except the ropes themselves
            let ropes: Vec<usize> = g.rigs[r].ties.iter().flat_map(|t| t.seams.clone()).collect();
            for (k, j) in g.joints.iter_mut().enumerate() { if (j.a == i || j.b == i) && !ropes.contains(&k) { j.alive = false; } }
            g.rebuild(0, ZERO);
            g.step();
            // a frame or cap stays put while its own ropes still hold it; anything else is out
            let tied = ["Slab frame", "Drum frame", "Kerb cap"].contains(&g.parts[i].name);
            assert_eq!(g.rigs[r].state, if tied { Pack::Tight } else { Pack::Open }, "{} came out of the {}", g.parts[i].name, g.rigs[r].name);
        }
    }
}
#[test] fn a_pack_cut_loose_whole_opens() {
    let mut g = quarry(0);
    g.eye = v(0.0, 60.0, 0.0);
    let r = rig(&g, "drums").0;
    let own = |g: &Game, i: usize| g.rigs[r].owns(i) || g.parts[i].name == "Parted tie";
    for k in 0..g.joints.len() { let (a, b) = (g.joints[k].a, g.joints[k].b); if own(&g, a) != own(&g, b) { g.joints[k].alive = false; } }
    g.rebuild(0, ZERO);
    g.step();
    assert_eq!(g.rigs[r].state, Pack::Open);
}
#[test] fn members_under_load_cannot_be_cut_in_half() {
    let g = quarry(0);
    for r in &g.rigs { for &i in &r.held { let p = &g.parts[i]; assert!(p.bay != Bay::Press || p.prims.len() > 1, "{} can be split", p.name); } }
}
#[test] fn a_rope_hits_whoever_stands_in_its_path_and_nobody_else() {
    for name in ["drums", "slabs", "spine"] { for clear in [true, false] {
        let mut g = quarry(0);
        let r = rig(&g, name).0;
        let first: Vec<usize> = (0..g.rigs[r].ties.len()).filter(|i| ok(&g.rigs[r], full(&g.rigs[r]) & !(1 << i), None)).collect();
        assert!(first.into_iter().any(|p| try_tie(&mut g, r, p, clear)), "{name}: no place to stand, clear {clear}");
        assert_eq!(names(&g).contains(&("Stood in a rope's path", 1)), !clear, "{name} clear {clear}: {:?}", names(&g));
        assert_eq!(g.suit > 99.0, clear, "{name}: suit {}", g.suit);
    } }
}
/// Hook a yard tether from a member of a pack to a point, by hand.
fn guy(g: &mut Game, part: usize, to: End) { g.tethers.push(Tether::new(End::Part(part, ZERO), to)); }
#[test] fn one_guy_holds_a_pack_and_only_one_counts() {
    let mut g = quarry(0);
    let r = rig(&g, "slabs").0;
    let far = g.rigs[r].held.iter().copied().find(|&i| g.parts[i].name == "Slab frame").unwrap();
    // leave the ropes that lean hardest to starboard, then hold it to port
    let i = (0..6).find(|&i| g.rigs[r].ties[i].ang == 270.0).unwrap();
    g.rigs[r].ties[i].on = false;
    let bare = g.lean(r).0;
    assert!(bare[0] > 4.0);
    guy(&mut g, far, End::Bay(0));
    let held = g.lean(r).0;
    assert!(held[0] < bare[0] - 3.0, "{bare:?} {held:?}");
    guy(&mut g, far, End::Bay(0));
    assert_eq!(g.lean(r).0, held, "a second guy counted");
    g.tethers.clear();
    guy(&mut g, far, End::Bay(2));
    let aft = g.lean(r).0;
    assert!((aft[0] - bare[0]).abs() < 0.8, "a line astern held a side lean");
}
#[test] fn a_guy_that_is_needed_is_not_let_go_by_one_key() {
    let mut g = quarry(0);
    let r = rig(&g, "slabs").0;
    let far = g.rigs[r].held.iter().copied().find(|&i| g.parts[i].name == "Slab frame").unwrap();
    guy(&mut g, far, End::Bay(0));
    for i in 0..6 { if g.rigs[r].ties[i].ang > 180.0 { g.rigs[r].ties[i].on = false; } }
    assert!(g.guy_needed());
    g.press_release();
    assert_eq!(g.tethers.len(), 1, "one press dropped it");
    g.press_release();
    assert_eq!(g.tethers.len(), 0);
}
#[test] fn a_pack_that_opens_on_a_full_line_burns() {
    for (safe, fire) in [(true, false), (false, true)] {
        let mut g = quarry(0);
        if safe { make_safe(&mut g); }
        g.ev.clear();
        let r = rig(&g, "drums").0;
        for i in [0, 1] { let k = g.rigs[r].ties[i].seams[0]; g.joints[k].alive = false; }
        g.eye = v(0.0, 60.0, 0.0);
        g.step();
        assert_eq!(g.rigs[r].state, Pack::Open);
        assert_eq!(g.ev.iter().any(|e| e.name == "ignite"), fire, "safe {safe}");
    }
}
#[test] fn a_parted_stay_hangs_slack_and_stays_fast() {
    let mut g = quarry(0);
    let r = rig(&g, "spine").0;
    let p = plan(&g.rigs[r], full(&g.rigs[r])).unwrap()[0];
    let t = g.rigs[r].ties[p].clone();
    cut_tie(&mut g, r, p, true);
    for &i in &t.parts { assert!(g.parts[i].prims.len() > 6, "still straight"); }
    for &k in &t.seams { if g.joints[k].alive { let j = &g.joints[k]; for i in [j.a, j.b] { let d = g.parts[i].sdf(j.pos).0; assert!(d < 0.4, "{} hangs {d:.2} m from its seam", g.parts[i].name); } } }
}
#[test] fn letting_everything_go_scores_far_below_a_careful_shift() {
    let mut g = quarry(0);
    make_safe(&mut g);
    for r in 0..4 { let r = &g.rigs[r]; let k = [r.ties[0].seams[0], r.ties[1].seams[0]]; for k in k { g.joints[k].alive = false; } }
    g.eye = v(0.0, 60.0, 0.0);
    for _ in 0..600 { g.step(); }
    for r in 0..4 { if g.rigs[r].state == Pack::Tight { let ks: Vec<usize> = g.rigs[r].ties.iter().map(|t| t.seams[0]).take(3).collect(); for k in ks { g.joints[k].alive = false; } g.step(); } }
    let open = g.rigs.iter().filter(|r| r.state == Pack::Open).count();
    assert_eq!(open, 4);
    g.paid = g.total - g.lost; g.clock = SHIPS[S].par * 0.5;
    let sum: u32 = g.score().iter().sum();
    println!("reckless: {:?} lost {:.0}", g.score(), g.lost);
    assert!(sum < 800 && g.safety() == 0, "{sum}");
}
/// Take the ropes off by plan, then everything else in any order: nothing is buried and a careful player is never hurt.
#[test] fn every_seam_can_be_cut() {
    let mut g = quarry(3);
    make_safe(&mut g);
    for r in 0..g.rigs.len() { for i in plan(&g.rigs[r], full(&g.rigs[r])).unwrap() { cut_tie(&mut g, r, i, true); } }
    loop {
        let left: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].alive).collect();
        if left.is_empty() { break; }
        let Some((k, e)) = left.iter().find_map(|&k| vantage(&g, g.jpos(k), Hit::Joint(k), 77 + k as u32).map(|e| (k, e))) else {
            panic!("buried seams: {:?}", left.iter().map(|&k| (g.parts[g.joints[k].a].name, g.parts[g.joints[k].b].name, g.jpos(k))).collect::<Vec<_>>())
        };
        g.eye = e; g.vel = ZERO; g.input.laser = true;
        for _ in 0..600 { if !g.joints[k].alive { break; } let t = g.jpos(k); aim_at(&mut g, t); g.step(); }
        g.input.laser = false;
        calm(&mut g);
    }
    assert!(g.slips.is_empty() && g.suit > 99.0, "{:?} {} {}", names(&g), g.suit, g.why);
    println!("{} parts, {} seams, {:.0} t", g.parts.len(), g.joints.len(), g.parts.iter().map(|p| p.mass).sum::<f32>() / 1000.0);
}

/// Progress on the sixth ship is kept, and nobody's old save loses anything.
#[test] fn saves_carry_the_sixth_ship() {
    let mut g = fresh(5, 0);
    g.save.ext = Default::default();
    g.paid = g.total; g.clock = 60.0;
    g.finish("");
    assert_eq!((g.save.ext.score[5], g.save.best[5]), (1000, 100));
    let (a, b) = (save_text(&g), save_ext(&g));
    assert_eq!(a.split(',').count(), 12, "the first save keeps its 12 numbers");
    let mut h = Game::new();
    apply_save(&mut h, &a); apply_ext(&mut h, &b);
    assert_eq!((h.save.ext.clone(), h.save.best), (g.save.ext.clone(), g.save.best));
    // a save from when there were five ships, already good enough on the fifth
    for (score, open) in [(649, false), (650, true)] {
        let old = format!("1,7,12000,1,3,7,0,2,5,900,800,1000,700,{score},31");
        let mut h = Game::new();
        apply_ext(&mut h, &old);
        assert_eq!(h.unlocked(5), open, "{score}");
        assert_eq!((h.save.ext.shifts, h.save.ext.earned, h.save.ext.orders, h.save.ext.score), (7, 12000, [1, 3, 7, 0, 2, 0], [900, 800, 1000, 700, score as u16, 0]));
        if !open { assert_eq!(save_ext(&h), old, "an old save that gains nothing is written back as it was"); }
    }
    // and by playing: Winter Assembly opens it at its score, not below
    for (over, opens) in [(-0.02, false), (0.02, true)] {
        let mut g = fresh(4, 0);
        g.save.ext.open = 16; g.clock = 9e4;
        g.paid = g.total * (OPENS[4] as f32 / 1000.0 + over) / 0.75;
        g.finish("");
        assert_eq!(g.unlocked(5), opens, "{:?}", g.score());
    }
}
