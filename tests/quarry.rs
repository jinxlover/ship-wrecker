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

// ---- review 3: ways round the rule, and shots that did what the dial did not say ----
/// Tight ropes of a pack as a mask, and setting them.
fn leave(g: &mut Game, r: usize, m: u32) { for i in 0..g.rigs[r].ties.len() { if m >> i & 1 == 0 { g.rigs[r].ties[i].on = false; } } }
/// Sweep the view across a pack at the speed of a hand and click at every moment. Nothing may open that the last frame did not warn of.
#[test] fn a_shot_does_what_the_last_frame_showed() {
    let base = quarry(2);
    let (mut shots, mut opened) = (0, 0);
    for r in 1..4 { for seed in 0..14u32 {
        let i = seed as usize % base.rigs[r].ties.len();
        let k = base.rigs[r].ties[i].seams[seed as usize % 2];
        let Some(e) = vantage(&base, base.jpos(k), Hit::Joint(k), 900 + seed) else { continue };
        let mut g = base.clone();
        g.eye = e; let t = g.jpos(k); aim_at(&mut g, t); g.look(-0.3, 0.02 * (seed % 5) as f32); g.step();
        for _ in 0..60 {
            let shown = g.look_rig();
            g.look(0.02, 0.0);
            let mut h = g.clone();
            h.key(7, true); h.step();
            shots += (h.shot.n > g.shot.n) as u32;
            for q in 0..h.rigs.len() { if h.rigs[q].state == Pack::Open { opened += 1; assert!(shown.as_ref().is_some_and(|l| l.bad), "{} opened unwarned, shown {shown:?}", h.rigs[q].name); } }
            g.vel = ZERO; g.step();
        }
    } }
    assert!(shots > 1500 && opened > 100, "{shots} shots, {opened} opened: the sweep proves nothing");
}
/// Every dead end can be got out of with one real line, hooked to a real place, at the lowest level. The pack's own short lines do not count.
#[test] fn every_dead_end_has_a_real_guy() {
    let base = quarry(0);
    let anchors: Vec<End> = (0..3).map(End::Bay).chain((0..base.parts.len()).filter(|&i| !base.loose(i)).map(|i| End::Part(i, base.parts[i].prims[0].pos))).collect();
    for r in 0..base.rigs.len() { for m in reach(&base.rigs[r]) { if m == 0 || !cuts(&base.rigs[r], m, None).is_empty() { continue; }
        let mut g = base.clone();
        leave(&mut g, r, m);
        let hooks: Vec<usize> = (0..g.parts.len()).filter(|&i| g.rigs[r].owns(i)).collect();
        let good = hooks.iter().flat_map(|&h| anchors.iter().map(move |&a| (h, a))).filter(|&(h, a)| {
            g.pull_to(r, End::Part(h, ZERO), a, &|e| g.fast(e)).is_some_and(|p| ok(&g.rigs[r], m, Some(p)) && !cuts(&g.rigs[r], m, Some(p)).is_empty())
        }).count();
        println!("{} {m:b}: {good} lines open it", g.rigs[r].name);
        assert!(good >= 8, "{} at {m:b}: only {good} real lines help", g.rigs[r].name);
    } }
}
/// The slab dead end, out of it by key presses alone: F on the pack, F on another part of the ship, then the last ropes.
#[test] fn a_dead_end_is_rescued_with_two_key_presses() {
    let mut g = quarry(0);
    make_safe(&mut g);
    let r = rig(&g, "slabs").0;
    leave(&mut g, r, 0b1001);
    g.eye = v(0.0, 60.0, 0.0); g.step();
    assert!(g.rigs[r].state == Pack::Tight && cuts(&g.rigs[r], 0b1001, None).is_empty());
    let view = |g: &Game, i: usize, s: u32| { let c = g.world(i, g.parts[i].prims[0].pos); vantage(g, c, Hit::Part(i), s).map(|e| (e, c)) };
    let tight = |g: &Game| g.rigs[r].state == Pack::Tight;
    let mut done = false;
    'all: for &h in &g.rigs[r].stones.clone() { let Some((e, c)) = view(&g, h, 7) else { continue };
        for a in 0..g.parts.len() {
            if g.rigs[r].owns(a) || g.loose(a) { continue; }
            let Some((e2, c2)) = view(&g, a, 11) else { continue };
            let mut q = g.clone();
            q.eye = e; q.vel = ZERO; aim_at(&mut q, c); q.step(); q.key(10, true); q.key(10, false);
            if q.pending.is_none() { continue; }
            q.eye = e2; q.vel = ZERO; aim_at(&mut q, c2); q.step();
            let Some(l) = q.look_rig().filter(|l| l.hook) else { continue };
            q.key(10, true); q.key(10, false); q.step();
            if q.tethers.is_empty() || !tight(&q) { continue; }
            let p = l.guy.map(|p| cuts(&q.rigs[r], 0b1001, Some(p)));
            assert_eq!(l.stuck, p.as_ref().is_none_or(|p| p.is_empty()), "the words say one thing and the rule another");
            if l.stuck { continue; }
            let first = (0..6).find(|&i| p.as_ref().unwrap().contains(&(0b1001 & !(1 << i)))).unwrap();
            if !try_tie(&mut q, r, first, true) { continue; }
            assert!(tight(&q), "the guy did not hold");
            let last = if first == 0 { 3 } else { 0 };
            if !try_tie(&mut q, r, last, true) { continue; }
            assert!(q.rigs[r].state == Pack::Off && q.slips.is_empty(), "{:?} {:?}", q.rigs[r].state, q.slips.iter().map(|s| s.name).collect::<Vec<_>>());
            println!("guyed {} to {}", q.parts[h].name, q.parts[a].name);
            done = true;
            break 'all;
        }
    }
    assert!(done, "no way out by hand");
}
#[test] fn a_short_line_is_no_guy() {
    let mut g = quarry(0);
    let r = rig(&g, "slabs").0;
    let slab = g.rigs[r].stones[0];
    for i in 0..6 { if g.rigs[r].ties[i].ang > 180.0 { g.rigs[r].ties[i].on = false; } }
    let bare = g.lean(r).0;
    for i in 0..g.parts.len() { if (g.ppos(i) - g.ppos(slab)).len() < 3.9 { let mut h = g.clone(); guy(&mut h, slab, End::Part(i, ZERO)); assert_eq!(h.lean(r).0, bare, "{} held it", g.parts[i].name); } }
}
#[test] fn a_guy_to_a_spar_outlives_the_stays_and_warns_before_its_end_is_cut() {
    let mut g = quarry(4);
    let (r, s) = (rig(&g, "slabs").0, rig(&g, "spine").0);
    leave(&mut g, r, 1 << 0 | 1 << 3); // 30 and 210 degrees, across from each other
    // a spar that can hold this pack when only the first is left
    let spars: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].name == "Spar").collect();
    let slab = g.rigs[r].stones[0];
    let sp = spars.into_iter().find(|&i| { let mut h = g.clone(); h.rigs[r].ties[3].on = false; let head = h.parts[i].half.z * 0.9; h.tethers.push(Tether::new(End::Part(slab, ZERO), End::Part(i, v(0.0, 0.0, head)))); let (m, l) = h.lean(r); Rig::holds(m, l) }).expect("no spar helps");
    let head = g.parts[sp].half.z * 0.9;
    g.rigs[r].ties[3].on = false;
    g.tethers.push(Tether::new(End::Part(slab, ZERO), End::Part(sp, v(0.0, 0.0, head))));
    g.eye = v(0.0, 60.0, 0.0);
    g.step();
    assert_eq!(g.rigs[r].state, Pack::Tight);
    // the stays come off: the guy is the slabs' own and stays on
    for t in &mut g.rigs[s].ties { t.on = false; }
    g.step();
    assert_eq!((g.rigs[s].state, g.rigs[r].state, g.tethers.len()), (Pack::Off, Pack::Tight, 1), "finishing the stays took the slabs' guy");
    // now part the spar's feet: the last one is warned of, and does open the pack
    let feet: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].alive && (g.joints[k].a == sp || g.joints[k].b == sp)).collect();
    for &k in &feet[1..] { g.joints[k].alive = false; }
    let last = feet[0];
    let e = (1..80).find_map(|s| vantage(&g, g.jpos(last), Hit::Joint(last), s * 31)).expect("no view of the last foot");
    g.eye = e; g.vel = ZERO; let t = g.jpos(last); aim_at(&mut g, t); g.step();
    assert!(g.look_rig().is_some_and(|l| l.rig == r && l.bad), "no warning: {:?}", g.look_rig());
}
#[test] fn splitting_the_beam_that_carries_a_pack_is_warned_of() {
    let base = quarry(4);
    let r = rig(&base, "kerb load").0;
    let mut warned = 0;
    let legs: Vec<usize> = (0..base.parts.len()).filter(|&i| base.parts[i].name == "House leg").collect();
    for &leg in &legs {
        let mut g = base.clone();
        make_safe(&mut g);
        // everything else between the house and the tail is off
        let house: Vec<usize> = { let mut s = vec![g.rigs[r].held[0]]; let mut i = 0; while i < s.len() { for j in &g.joints { for (a, b) in [(j.a, j.b), (j.b, j.a)] { if a == s[i] && !legs.contains(&b) && !s.contains(&b) && !["Tail ring", "Trim line", "Power run", "Loading rail"].contains(&g.parts[b].name) { s.push(b); } } } i += 1; } s };
        for k in 0..g.joints.len() { let j = &g.joints[k]; if house.contains(&j.a) != house.contains(&j.b) && j.a != leg && j.b != leg { g.joints[k].alive = false; } }
        let c = g.ppos(leg);
        for s in 0..60u32 {
            let Some(e) = vantage(&g, c, Hit::Part(leg), 40 + s) else { continue };
            g.eye = e; g.vel = ZERO; aim_at(&mut g, c); g.step();
            if g.rigs[r].state != Pack::Tight { break; }
            let shown = g.look_rig();
            let mut h = g.clone();
            h.key(7, true); h.step();
            if h.rigs[r].state == Pack::Open { assert!(shown.is_some_and(|l| l.bad), "opened with no warning"); warned += 1; break; }
        }
    }
    assert!(warned > 0, "never split a leg that mattered");
}
/// One guy a pack. A new one takes the old one's place, never when that would open the pack, and never needs a spare tether.
#[test] fn a_new_guy_takes_the_old_ones_place() {
    let mut g = quarry(0);
    let r = rig(&g, "slabs").0;
    let slab = g.rigs[r].stones[0];
    let (a, port, star) = (End::Part(slab, ZERO), End::Bay(0), End::Bay(1));
    let put = |g: &mut Game, b| { let no = g.rig_guy(a, b, false); if no.is_none() { g.tethers.push(Tether::new(a, b)); } no };
    assert!(put(&mut g, port).is_none() && put(&mut g, star).is_none());
    assert_eq!(g.tethers.len(), 1, "two guys on one pack");
    g.tethers.clear();
    assert!(put(&mut g, port).is_none());
    for i in 0..6 { if g.rigs[r].ties[i].ang > 180.0 { g.rigs[r].ties[i].on = false; } }
    assert!(g.guy_needed());
    assert!(put(&mut g, star).is_some(), "the guy that held it shut was given up for one that does not");
    assert_eq!(g.tethers.len(), 1);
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

// ---- review 4: the whole shift ----
/// One starting tether brings each long block home, and nobody is told it is caught when it is only heavy.
#[test] fn one_starting_tether_moves_the_heaviest_stone() {
    let base = quarry(0);
    let blocks: Vec<usize> = (0..base.parts.len()).filter(|&i| base.parts[i].name == "Long block").collect();
    assert_eq!(blocks.len(), 4);
    for i in blocks {
        let mut g = base.clone();
        for r in &mut g.rigs { r.state = Pack::Off; for t in &mut r.ties { t.on = false; } }
        // the wire round the load has gone first, as it does in a shift
        for p in &mut g.parts { if p.name == "Main stay" { p.alive = false; } }
        for k in 0..g.joints.len() { let j = &g.joints[k]; if !g.parts[j.a].alive || !g.parts[j.b].alive { g.joints[k].alive = false; } }
        for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i) { g.cut_joint(k); } }
        g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(2)));
        let mut t = 0.0;
        while g.parts[i].alive && t < 90.0 { (g.core, g.eye, g.vel) = (0.0, v(0.0, 70.0, 0.0), ZERO); g.step(); t += DT; }
        println!("block {i}: {t:.0} s, {:.0} kg, {:?}", base.parts[i].mass, g.msgs.iter().filter(|m| m.0.contains("snag")).count());
        assert!(!g.parts[i].alive, "block {i} never got there");
        assert!(!g.msgs.iter().any(|m| m.0.contains("snag")), "called caught when it was only heavy");
    }
}
/// Orders pay for whole stone only.
#[test] fn cracked_stone_fills_no_order() {
    for open in [false, true] {
        let mut g = quarry(4);
        make_safe(&mut g);
        let r = rig(&g, "drums").0;
        g.eye = v(0.0, 60.0, 0.0);
        if open { let k = g.rigs[r].ties[0].seams[0]; g.joints[k].alive = false; let k = g.rigs[r].ties[1].seams[0]; g.joints[k].alive = false; g.step(); assert_eq!(g.rigs[r].state, Pack::Open); }
        for k in 0..g.joints.len() { if g.joints[k].alive { g.cut_joint(k); } }
        g.step();
        for i in g.rigs[r].stones.clone() { let b = g.parts[i].body; g.bodies[b].pos = g.bays[2].pos; g.step(); }
        assert_eq!(g.jobs[1], if open { 0 } else { 6 });
    }
}
/// The middle socket is spare work: once a stay is slack its two aft lengths go home on one line.
#[test] fn a_slack_stay_goes_home_in_one_piece() {
    let mut g = quarry(0);
    make_safe(&mut g);
    let s = rig(&g, "spine").0;
    for r in &mut g.rigs { r.state = Pack::Off; for t in &mut r.ties { t.on = false; } }
    let t = g.rigs[s].ties[2].clone();
    for k in [0, 1, 2, 4] { g.cut_joint(t.seams[k]); }
    let (b, c) = (t.parts[1], t.parts[2]);
    assert!(g.loose(b) && g.parts[b].body == g.parts[c].body);
    g.tethers.push(Tether::new(End::Part(b, ZERO), End::Bay(1)));
    for _ in 0..(60.0 / DT) as usize { (g.eye, g.vel) = (v(0.0, 70.0, 0.0), ZERO); g.step(); if !g.parts[b].alive { break; } }
    assert!(!g.parts[b].alive && !g.parts[c].alive);
}
/// The place inside the wire from which every stay can be reached is not a safe one.
#[test] fn inside_the_wire_is_no_place_to_stand() {
    let g = quarry(0);
    let r = rig(&g, "spine").1;
    let e = v(-2.5, -2.2, 7.4);
    let hit = r.ties.iter().filter(|t| g.path_hits(t, e)).map(|t| t.load).collect::<Vec<_>>();
    assert!(!hit.is_empty(), "safe inside the wire");
    println!("hit by {hit:?}");
}

// ---- review 5: what you see is what happened ----
/// A parted stay swings, settles within a second, and its load board needle drops while the others stay.
#[test] fn a_parted_stay_whips_then_settles() {
    let mut g = quarry(4);
    let (r, _) = rig(&g, "spine");
    let t = g.rigs[r].ties[2].clone();
    let k = g.parts.iter().position(|p| p.name == "Load board").unwrap();
    let was = g.parts[k].param;
    g.eye = v(0.0, 60.0, 0.0);
    g.cut_joint(t.seams[4]); g.step();
    let z = t.parts[2];
    // in the wire's own frame: the spine it hangs on takes longer to come to rest
    let shape = |g: &Game| g.parts[z].prims.iter().map(|q| q.pos).collect::<Vec<_>>();
    let a = shape(&g);
    assert_eq!(a.len(), 12);
    for _ in 0..15 { g.step(); }
    let b = shape(&g);
    assert!((a[0] - b[0]).len().max((a[11] - b[11]).len()) > 0.3, "it did not move");
    for _ in 0..60 { g.step(); }
    let c = shape(&g);
    for _ in 0..60 { g.step(); }
    assert!(shape(&g).iter().zip(&c).all(|(p, q)| (*p - *q).len() < 1e-3), "still moving");
    assert!(g.whips.is_empty());
    assert_eq!(was[0] - g.parts[k].param[0], t.load * 256.0);
    assert_eq!(was[1], g.parts[k].param[1]);
}
/// A pack that opens leaves its stones marked as cracked, for the eye as well as for the pay.
#[test] fn stones_from_an_open_pack_look_cracked() {
    let mut g = quarry(4);
    let r = rig(&g, "drums").0;
    g.eye = v(0.0, 60.0, 0.0);
    for i in 0..2 { let k = g.rigs[r].ties[i].seams[0]; g.joints[k].alive = false; }
    g.step();
    assert_eq!(g.rigs[r].state, Pack::Open);
    assert!(g.parts.iter().enumerate().filter(|(_, p)| p.style == Style::Stone).all(|(i, p)| (p.param[0] > 0.0) == g.rigs[r].stones.contains(&i)));
}

// ---- review 6: what no test had caught ----
/// The number painted on a rope is the number the rule uses.
#[test] fn every_tag_tells_the_truth() {
    let g = quarry(0);
    let mut n = 0;
    for r in &g.rigs { for t in &r.ties { for &p in &t.parts { assert_eq!(g.parts[p].label.trim_end_matches(|c: char| !c.is_ascii_digit()).parse::<f32>().ok(), Some(t.load), "{} in the {} says {:?}", g.parts[p].name, r.name, g.parts[p].label); n += 1; } } }
    assert!(n > 30, "{n} tags");
}
/// The pack itself leans the way the dot goes, by a couple of degrees at the limit.
#[test] fn a_pack_leans_the_way_the_dial_says() {
    let mut seen = 0;
    for r in 0..4 {
        let mut g = quarry(0);
        if g.rigs[r].tilt.is_empty() { continue; }
        seen += 1;
        g.eye = v(0.0, 60.0, 0.0);
        for _ in 0..300 { g.step(); }
        let far = |g: &Game| { let q = &g.rigs[r]; let i = *q.tilt.iter().max_by(|a, b| (g.ppos(**a) - q.pivot).dot(q.arm).total_cmp(&(g.ppos(**b) - q.pivot).dot(q.arm))).unwrap(); (i, g.ppos(i)) };
        let (i, was) = far(&g);
        let full = full(&g.rigs[r]);
        let k = (0..g.rigs[r].ties.len()).find(|&i| ok(&g.rigs[r], full & !(1 << i), None)).unwrap();
        let (m0, l0) = g.lean(r);
        g.rigs[r].ties[k].on = false;
        let (m, l) = g.lean(r);
        for _ in 0..300 { g.step(); }
        let q = &g.rigs[r];
        let d = g.ppos(i) - was;
        let way = (q.u * (m[0] / l - m0[0] / l0) + q.v * (m[1] / l - m0[1] / l0)).norm();
        assert!(d.dot(way) > 0.02 && d.norm().dot(way) > 0.9, "{} moved {d:?}, the lean is {way:?}", q.name);
        assert!(d.len() < 0.4, "{} moved {d:?}", q.name);
    }
    assert!(seen >= 2);
}
/// Once a pack is off, its own line to the ship lets go. A line to a bay stays, ready to pull.
#[test] fn a_finished_pack_drops_its_guy_but_not_its_line_home() {
    let mut g = quarry(4);
    let r = rig(&g, "slabs").0;
    let slab = g.rigs[r].stones[0];
    let spar = g.parts.iter().position(|p| p.name == "Spar").unwrap();
    guy(&mut g, slab, End::Part(spar, ZERO));
    guy(&mut g, slab, End::Bay(2));
    g.eye = v(0.0, 60.0, 0.0);
    leave(&mut g, r, 0);
    g.step();
    assert_eq!(g.rigs[r].state, Pack::Off);
    assert!(g.tethers.len() == 1 && matches!(g.tethers[0].b, End::Bay(2)));
}
/// With no safe cut left, looking at a rope says so before the shot does.
#[test] fn a_dead_end_is_called_one_at_the_rope() {
    let base = quarry(0);
    let r = rig(&base, "slabs").0;
    for (left, dead) in [(0b1001u32, true), (full(&base.rigs[r]), false)] {
        let mut g = base.clone();
        leave(&mut g, r, left);
        let l = g.rigs[r].ties[0].seams.clone().into_iter().flat_map(|k| (1..30u32).map(move |s| (k, s * 71))).find_map(|(k, s)| { let e = vantage(&g, g.jpos(k), Hit::Joint(k), s)?; let mut h = g.clone(); h.eye = e; h.vel = ZERO; let t = h.jpos(k); aim_at(&mut h, t); h.step(); h.look_rig().filter(|l| l.rig == r && !l.cuts.is_empty()) }).expect("no view of the rope");
        assert_eq!(l.stuck, dead, "ropes {left:b}");
    }
}
/// A pack that opens throws its stones out of the side that has no rope left, and a big lean groans first.
#[test] fn stones_leave_by_the_open_side_and_the_lean_is_heard() {
    let mut g = quarry(0);
    make_safe(&mut g);
    let r = rig(&g, "slabs").0;
    g.eye = v(0.0, 60.0, 0.0);
    let groan = (0..6).filter(|&i| ok(&g.rigs[r], full(&g.rigs[r]) & !(1 << i), None)).any(|i| { let mut h = g.clone(); h.ev.clear(); let k = h.rigs[r].ties[i].seams[0]; h.joints[k].alive = false; let (m, l) = h.rigs[r].sum(|n| n != i); h.step(); let loud = (m[0] * m[0] + m[1] * m[1]).sqrt() / l > 0.55; assert_eq!(h.ev.iter().any(|e| e.name == "strain"), loud, "rope {i}"); loud });
    assert!(groan, "no single cut leans far enough to be heard");
    // everything that pulls to starboard goes: what is left squeezes to port, and the gap is to starboard
    for i in 0..6 { let t = &g.rigs[r].ties[i]; if Rig::pull(t)[0] > 0.1 { let k = t.seams[0]; g.joints[k].alive = false; } }
    let m = g.rigs[r].sum(|i| Rig::pull(&g.rigs[r].ties[i])[0] <= 0.1).0;
    let gap = -(g.rigs[r].u * m[0] + g.rigs[r].v * m[1]).norm();
    g.step();
    assert_eq!(g.rigs[r].state, Pack::Open);
    let out: Vec<f32> = g.rigs[r].stones.iter().filter(|&&i| g.loose(i)).map(|&i| g.bodies[g.parts[i].body].vel.dot(gap)).collect();
    assert!(!out.is_empty() && out.iter().sum::<f32>() / out.len() as f32 > 1.0, "{out:?}");
}
/// Each level of yard tether holds more as a guy, and a pack put back to the start has nothing left swinging.
#[test] fn better_tethers_hold_more_and_a_new_shift_starts_still() {
    let h: Vec<f32> = (0..5).map(|l| quarry(l).guy_hold()).collect();
    assert!(h.windows(2).all(|w| w[1] > w[0]), "{h:?}");
    let mut g = quarry(4);
    let k = rig(&g, "spine").1.ties[2].seams[4];
    g.cut_joint(k); g.step();
    assert!(!g.whips.is_empty());
    g.start(S);
    assert!(g.whips.is_empty());
}
/// Past the end of a rod, something solid in between is cover. Out in the open at the same distance is not.
#[test] fn a_plate_stops_a_rod() {
    let g = quarry(0);
    let (mut open, mut covered) = (0, 0);
    for r in &g.rigs { for t in r.ties.iter().filter(|t| t.path.len() == 2) { for (a, b) in [(t.path[0], t.path[1]), (t.path[1], t.path[0])] {
        let d = (b - a).norm();
        for i in 8..55 { let e = b + d * (i as f32 * 0.1); let wall = g.cast(b + d * 0.45, d, i as f32 * 0.1 - 0.45, false).part.is_some(); assert_eq!(g.path_hits(t, e), !wall, "{} {i}", r.name); if wall { covered += 1 } else { open += 1 } }
    } } }
    assert!(open > 50 && covered > 50, "{open} open, {covered} covered");
}
/// Stone is the heaviest cargo in the yard, by the lump and by the metre.
#[test] fn stone_is_heavy() {
    for p in build(S).parts.iter().filter(|p| p.style == Style::Stone) {
        let q = &p.prims[0]; let h = q.half;
        let vol = if let ship_wrecker::shape::Form::Cone(a, _) = q.form { std::f32::consts::PI * a * a * h.z * 2.0 } else { h.x * h.y * h.z * 8.0 };
        let d = p.mass / vol;
        assert!(d > 330.0 && d < 440.0, "{} is {d:.0} kg a cubic metre", p.name);
    }
    let most = |s: usize| build(s).parts.iter().filter(|p| p.bay == Bay::Vault).map(|p| p.mass).fold(0.0, f32::max);
    assert!((0..5).all(|s| most(s) < most(S)), "{:?}", (0..6).map(most).collect::<Vec<_>>());
}
/// Only stone gets the longer wait before a piece counts as caught: the older ships keep their own.
#[test] fn a_heavy_lump_with_no_stone_waits_no_longer_than_it_did() {
    for (s, name, slow) in [(3usize, "", false), (S, "Long block", true)] {
        let mut g = if s == S { quarry(0) } else { fresh(s, 0) };
        // stand a heavy piece still a long way from anything and hold it back
        let i = (0..g.parts.len()).filter(|&i| name.is_empty() || g.parts[i].name == name).max_by(|a, b| g.parts[*a].mass.total_cmp(&g.parts[*b].mass)).unwrap();
        for r in &mut g.rigs { r.state = Pack::Off; for t in &mut r.ties { t.on = false; } }
        for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i) { g.joints[k].alive = false; } }
        g.rebuild(0, ZERO);
        let b = g.parts[i].body;
        let m = g.bodies[b].mass.max(4500.0);
        g.bodies[b].mass = m;
        g.bodies[b].pos = v(40.0, 30.0, 0.0);
        g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(2)));
        g.tethers[0].free = true;
        let mut t = 0.0;
        while g.tethers[0].tries == 0 && t < 3.0 { g.bodies[b].vel = ZERO; (g.eye, g.vel) = (v(0.0, 70.0, 0.0), ZERO); g.step(); t += DT; }
        assert_eq!(t > 1.6, slow, "{} waited {t:.2} s", g.parts[i].name);
    }
}
/// The words for a plain mistake with a tether are as quiet as they always were. On a loaded pack they are a warning.
#[test] fn a_tether_to_itself_is_only_noted_unless_a_pack_is_loaded() {
    let mut g = fresh(0, 0);
    let i = g.parts.iter().position(|p| p.alive).unwrap();
    assert_eq!(g.rig_guy(End::Part(i, ZERO), End::Part(i, X), true), Some("Both ends are on the same piece."));
    assert!(!g.has_pack(End::Part(i, ZERO)));
    let q = quarry(0);
    assert!(q.has_pack(End::Part(q.rigs[1].stones[0], ZERO)));
}

// ---- review 7: a parted stay, and the spine ----
/// Whichever end of whichever stay is cut, the slack wire rests clear of the stone and everything else it is not tied to.
#[test] fn a_slack_stay_lies_clear_of_the_load() {
    let base = quarry(0);
    let (r, q) = rig(&base, "spine");
    let mut seen = 0;
    for (i, t) in q.ties.iter().enumerate() { for &k in &t.seams {
        let mut g = base.clone();
        g.eye = v(0.0, 60.0, 0.0);
        g.cut_joint(k);
        for _ in 0..90 { g.step(); }
        // one of them is a bad first cut, and what flies then is another matter
        if g.rigs[r].state != Pack::Tight { continue; }
        seen += 1;
        for &p in &t.parts { if g.parts[p].prims.len() < 2 { continue; }
            let pts: Vec<V3> = g.parts[p].prims.iter().flat_map(|c| (-3..=3).map(|s| g.world(p, c.pos + c.rot.rot(Z * (c.half.z * s as f32 / 3.0)))).collect::<Vec<_>>()).collect();
            for (n, o) in g.parts.iter().enumerate() {
                if t.parts.contains(&n) || ["Tow ring", "Tail ring", "Spar"].contains(&o.name) { continue; }
                for w in &pts { let d = o.sdf(*w).0; assert!(d > -0.02, "stay {i} cut at {k}: its wire is {:.2} m inside {}", -d, o.name); }
            }
        }
    } }
    assert_eq!(seen, 35);
}
/// With a stay parted and lying where it falls, the drums beside it still go home on one line.
#[test] fn a_drum_beside_a_slack_stay_goes_home() {
    let base = quarry(0);
    let (s, d) = (rig(&base, "spine").0, rig(&base, "drums").0);
    for stay in [1usize, 4] { for &drum in &base.rigs[d].stones {
        let mut g = base.clone();
        make_safe(&mut g);
        g.eye = v(0.0, 60.0, 0.0);
        let k = *g.rigs[s].ties[stay].seams.last().unwrap();
        g.cut_joint(k);
        for _ in 0..70 { g.step(); }
        for t in g.rigs[d].ties.clone() { for k in t.seams { if g.joints[k].alive { g.cut_joint(k); } } }
        g.rigs[d].state = Pack::Off;
        for t in &mut g.rigs[d].ties { t.on = false; }
        for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == drum || g.joints[k].b == drum) { g.cut_joint(k); } }
        g.tethers.push(Tether::new(End::Part(drum, ZERO), End::Bay(2)));
        let mut t = 0.0;
        while g.parts[drum].alive && t < 90.0 { (g.eye, g.vel) = (v(0.0, 70.0, 0.0), ZERO); g.step(); t += DT; }
        assert!(!g.parts[drum].alive, "stay {stay} pins drum {drum}");
    } }
}
/// The spine bends too: the tail house swings the way the dial goes, and nothing on it is left behind.
#[test] fn the_spine_bends_and_carries_the_tail() {
    let mut g = quarry(0);
    let r = rig(&g, "spine").0;
    g.eye = v(0.0, 60.0, 0.0);
    for _ in 0..300 { g.step(); }
    let i = g.parts.iter().position(|p| p.name == "House back").unwrap();
    let was = g.ppos(i);
    let k = (0..8).find(|&k| ok(&g.rigs[r], full(&g.rigs[r]) & !(1 << k), None)).unwrap();
    g.rigs[r].ties[k].on = false;
    let (m, _) = g.lean(r);
    for _ in 0..400 { g.step(); }
    let d = g.ppos(i) - was;
    let q = &g.rigs[r];
    assert!(d.len() > 0.05 && d.len() < 0.25 && d.norm().dot((q.u * m[0] + q.v * m[1]).norm()) > 0.95, "{d:?}");
    for j in &g.joints { for i in [j.a, j.b] { let d = g.parts[i].sdf(j.pos).0; assert!(d < 0.4, "{} is {d:.2} m from its seam", g.parts[i].name); } }
}
/// Nobody new to the trade has to know what a guy is.
#[test] fn no_line_calls_a_tether_a_guy() {
    for f in ["src/rig.rs", "src/sim.rs", "web/src/ui.js", "web/src/parts.js"] {
        let s = std::fs::read_to_string(f).unwrap();
        for l in s.lines() { for (n, w) in l.split(['"', '\'']).enumerate() { if n % 2 == 1 && w.contains(' ') && !w.contains(['(', '{', ';', '=']) { assert!(!w.to_lowercase().split(|c: char| !c.is_alphabetic()).any(|w| w == "guy"), "{f}: {w}"); } } }
    }
}
