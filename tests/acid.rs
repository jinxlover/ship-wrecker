//! The acid rule on Iron Laundry: every sentence of it in `docs/ships/iron-laundry.md` has a test here.
mod common;
use common::*;
use ship_wrecker::{acid::*, math::*, ships::*, sim::*, systems::KPA};

const LAUNDRY: usize = 5;
fn legs(g: &Game) -> Vec<usize> { (0..g.joints.len()).filter(|&k| [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Trap)).collect() }
fn safe() -> Game { let mut g = fresh(LAUNDRY, 0); make_safe(&mut g); g.acid.beads.clear(); g }
fn far(g: &mut Game) { g.eye = v(0.0, 90.0, 0.0); g.vel = ZERO; }
fn run(g: &mut Game, secs: f32) { for _ in 0..(secs / DT) as usize { g.acid_step(); } }
fn slips(g: &Game, name: &str) -> u32 { g.slips.iter().filter(|s| s.name == name).map(|s| s.count).sum() }

#[test] fn a_lever_blows_its_run_clear_and_spends_the_air() {
    for (n, lever) in [0usize, 1].into_iter().enumerate() {
        let mut g = fresh(LAUNDRY, 0);
        let i = roles(&g, Role::Lever)[lever];
        let (run, other) = (g.parts[i].param[0] as usize, 1 - n);
        assert!(g.wet_pipes(run) > 10 && g.dead_legs() == 14);
        use_part(&mut g, i);
        assert!((g.rooms[0].p - (1.0 - BLOW)).abs() < 0.01, "a blow costs {:.0} kPa", BLOW * KPA);
        assert!(wait(&mut g, 12.0, |g| g.acid.blow[run].is_none()));
        assert_eq!(g.wet_pipes(run), 0);
        assert!(g.wet_pipes(other) > 10, "one lever blew both runs");
        assert_eq!(g.dead_legs(), 14, "air goes past a dead leg, not into it");
    }
}
#[test] fn without_air_a_lever_only_shuts_and_the_flask_puts_it_right_once() {
    let mut g = fresh(LAUNDRY, 0);
    g.rooms[0].p = 0.1;
    let i = roles(&g, Role::Lever)[0];
    use_part(&mut g, i);
    let run = g.parts[i].param[0] as usize;
    assert!(!g.parts[i].on && g.acid.blow[run].is_none() && g.wet_pipes(run) > 10);
    let f = roles(&g, Role::Flask)[0];
    use_part(&mut g, f);
    assert!(g.rooms[0].p > 0.99);
    use_part(&mut g, i);
    assert!(wait(&mut g, 12.0, |g| g.acid.blow[run].is_none()));
    assert_eq!(g.wet_pipes(run), 0);
    g.rooms[0].p = 0.1;
    assert!(g.acid_use(f).is_none(), "the flask filled the room twice");
}
/// A dead leg throws its acid the way the slot faces, onto what the slot faces, every time.
#[test] fn acid_goes_where_the_slot_points() {
    let g0 = safe();
    assert_eq!(legs(&g0).len(), 14);
    let mut hit = vec![];
    for k in legs(&g0) {
        let mut g = safe();
        let want = g.lands(k).map(|x| x.0);
        far(&mut g);
        g.cut_joint(k);
        let mut landed = vec![];
        for _ in 0..(20.0 / DT) as usize { g.acid_step(); for b in &g.acid.beads { if let Some(i) = b.on { if !landed.contains(&i) { landed.push(i); } } } }
        // a soda drum bursts the moment acid touches it
        let drum = |i: usize| g.parts[i].role == Role::Soda;
        if want.is_some_and(drum) { landed = want.into_iter().filter(|&i| g.parts[i].content <= 0.0).collect(); }
        assert!(want.is_some_and(|w| landed.contains(&w)), "slot {k} aimed at {:?}, hit {:?}", want.map(|i| g.parts[i].name), landed.iter().map(|&i| g.parts[i].name).collect::<Vec<_>>());
        let bad = landed.iter().any(|&i| g.spoils(i) && !drum(i));
        assert_eq!(g.slips.len(), bad as usize, "only what the acid lands on is a mishap");
        assert!(want.is_some_and(drum) || landed.iter().all(|i| g0.lands_all(k).contains(i)), "a bead went outside the fan");
        hit.push(g0.parts[want.unwrap()].name);
    }
    // the ones the job turns on
    for (name, n) in [("Splash window", 2), ("Acid drum", 1), ("Slop drum", 1), ("Spare air flask", 1), ("Plate gauge", 2), ("Throat tie", 1), ("Pickler engine", 2), ("Dosing meter", 2), ("Arm root", 2)] { assert_eq!(hit.iter().filter(|h| **h == name).count(), n, "{name}: {hit:?}"); }
}
#[test] fn acid_eats_value_and_the_seam_under_it_then_is_spent() {
    let mut g = safe();
    // the one that faces the throat tie, the beam under load
    let k = legs(&g).into_iter().find(|&k| g.lands(k).is_some_and(|(i, _)| g.parts[i].name == "Throat tie")).unwrap();
    let tie = g.lands(k).unwrap().0;
    let (worth, lost) = (g.parts[tie].value, g.lost);
    far(&mut g);
    g.cut_joint(k);
    run(&mut g, 25.0);
    assert!(g.parts[tie].value == worth && g.lost == lost && g.parts[tie].eaten > 0.3, "Press steel is melted anyway");
    assert!(g.acid.beads.is_empty(), "acid that has eaten is spent");
    let left = g.joints.iter().filter(|j| j.alive && (j.a == tie || j.b == tie)).count();
    assert_eq!(left, 1, "it takes the clamp it lands on and not the far one");
}
#[test] fn it_spoils_good_parts_and_that_is_one_mishap_a_time() {
    for name in ["Plate gauge", "Dosing meter", "Slop drum"] {
        let mut g = safe();
        let k = legs(&g).into_iter().find(|&k| g.lands(k).is_some_and(|(i, _)| g.parts[i].name == name)).unwrap();
        let i = g.lands(k).unwrap().0;
        let (worth, lost) = (g.parts[i].value, g.lost);
        far(&mut g);
        g.cut_joint(k);
        run(&mut g, 25.0);
        let share = 1.0 - g.parts[i].value / worth;
        assert!((0.3..0.6).contains(&share) && (g.lost - lost - worth * share).abs() < 1.0, "{name} lost {share}");
        assert_eq!(slips(&g, "Let acid onto a good part"), 1);
    }
}
#[test] fn it_burns_whoever_is_in_front_and_nobody_beside_it() {
    let g0 = safe();
    let k = legs(&g0).into_iter().find(|&k| g0.lands(k).is_some_and(|(i, _)| g0.parts[i].name == "Splash window")).unwrap();
    let (at, d) = g0.slot(k);
    for (stand, burnt) in [(at + d * 1.6, true), (at + d * 1.6 + d.cross(X).norm() * 1.0, false), (at - d * 1.5, false)] {
        let mut g = safe();
        g.eye = stand;
        g.cut_joint(k);
        run(&mut g, 14.0);
        assert_eq!(g.suit < 100.0, burnt, "suit {} from {stand:?}", g.suit);
        assert_eq!(slips(&g, "Splashed with acid"), burnt as u32);
        if burnt { assert!((60.0..90.0).contains(&g.suit), "one dead leg took {} of the suit", 100.0 - g.suit); }
    }
}
#[test] fn a_loose_plate_shields_what_is_behind_it() {
    let mut g = safe();
    let k = legs(&g).into_iter().find(|&k| g.lands(k).is_some_and(|(i, _)| g.parts[i].name == "Splash window")).unwrap();
    let window = g.lands(k).unwrap().0;
    let plate = (0..g.parts.len()).find(|&i| g.parts[i].name == "Work plate").unwrap();
    for j in 0..g.joints.len() { if g.joints[j].alive && (g.joints[j].a == plate || g.joints[j].b == plate) { g.cut_joint(j); } }
    let (at, d) = g.slot(k);
    let b = g.parts[plate].body;
    g.bodies[b].pos = at + d * 1.8;
    calm(&mut g);
    far(&mut g);
    assert_eq!(g.lands(k).map(|x| x.0), Some(plate));
    g.cut_joint(k);
    run(&mut g, 20.0);
    assert!(g.parts[plate].eaten > 0.0 && g.parts[window].eaten == 0.0);
}
#[test] fn cutting_a_full_pipe_is_worse_than_a_dead_leg_and_an_open_line_cannot_be_blown() {
    let mut g = fresh(LAUNDRY, 0);
    let full = (0..g.joints.len()).find(|&k| { let j = &g.joints[k]; j.line == Line::Acid && [j.a, j.b].iter().all(|&i| g.parts[i].role == Role::Acid && g.parts[i].param[0] == 0.0 && (8.0..12.0).contains(&g.parts[i].param[1])) }).unwrap();
    far(&mut g);
    g.cut_joint(full);
    assert_eq!(slips(&g, "Cut a full acid pipe"), 1);
    let mut most = 0;
    for _ in 0..(12.0 / DT) as usize { g.acid_step(); most = most.max(g.acid.beads.len()); }
    assert!(most > 10, "a fed pipe lets out only {most} beads");
    let before = g.wet_pipes(0);
    let i = roles(&g, Role::Lever).into_iter().find(|&i| g.parts[i].param[0] == 0.0).unwrap();
    g.acid_press(i);
    run(&mut g, 12.0);
    assert!(g.wet_pipes(0) < before && g.wet_pipes(0) > 0, "the pipes past the hole stay full");
}
#[test] fn soda_kills_loose_acid_in_reach_and_none_inside_a_pipe() {
    let mut g = fresh(LAUNDRY, 0);
    let s = roles(&g, Role::Soda)[0];
    let at = g.ppos(s);
    let hang = g.acid.beads[0];
    g.acid.beads.clear();
    for d in [1.0, SODA_REACH - 0.2, SODA_REACH + 0.2] { let mut b = hang; b.p = at + Y * d; g.acid.beads.push(b); }
    let (pipes, legs, lost) = (g.wet_pipes(0), g.dead_legs(), g.lost);
    far(&mut g);
    g.soda(s);
    assert_eq!((g.acid.beads.len(), g.wet_pipes(0), g.dead_legs()), (1, pipes, legs));
    assert!(g.parts[s].alive && g.lost == lost && g.parts[s].content == 0.0, "soda is there to be used");
    g.soda(s);
    assert_eq!(g.acid.clouds.len(), 1, "one drum bursts once");
    // the dust hangs: acid that comes later dies in it too, until it is gone
    for (secs, kept) in [(5.0, false), (SODA_HANGS, true)] {
        run(&mut g, secs);
        let mut b = hang;
        b.p = at + Y;
        b.v = Y * 0.01;
        g.acid.beads.push(b);
        let n = g.acid.beads.len();
        run(&mut g, 0.1);
        assert_eq!(g.acid.beads.len() == n, kept);
    }
}
#[test] fn a_drum_of_soda_saves_what_a_spout_points_at() {
    for soda in [false, true] {
        let mut g = safe();
        let k = legs(&g).into_iter().find(|&k| g.lands(k).is_some_and(|(i, _)| g.parts[i].name == "Acid drum")).unwrap();
        let (at, d) = g.slot(k);
        far(&mut g);
        if soda { g.acid.clouds.push((at + d, SODA_HANGS)); }
        g.cut_joint(k);
        run(&mut g, 25.0);
        assert_eq!(g.lost > 0.0, !soda);
        assert_eq!(slips(&g, "Let acid onto a good part"), !soda as u32);
    }
}
/// Nothing waits: every seal lets go in its own time, with a warning, and it goes where the spout points.
#[test] fn a_dead_leg_lets_go_by_itself() {
    let mut g = safe();
    let all = legs(&fresh(LAUNDRY, 0));
    let mut times: Vec<f32> = all.iter().map(|&k| fresh(LAUNDRY, 0).seal(k).unwrap()).collect();
    times.sort_by(f32::total_cmp);
    assert!(times[0] >= 240.0 && times.windows(2).all(|w| w[1] - w[0] >= 30.0), "never two at once, and none in the first four minutes: {times:?}");
    let k = legs(&g).into_iter().find(|&k| g.lands(k).is_some_and(|(i, _)| g.parts[i].name == "Plate gauge")).unwrap();
    let (gauge, leg) = (g.lands(k).unwrap().0, if g.parts[g.joints[k].a].role == Role::Trap { g.joints[k].a } else { g.joints[k].b });
    g.parts[leg].param[2] = SPITS + 1.0;
    far(&mut g);
    g.msgs.clear();
    for _ in 0..(2.0 / DT) as usize { g.seals_age(); }
    assert!(g.wet(leg) && g.msgs.iter().any(|m| m.0.contains("about to go")), "no warning");
    for _ in 0..(SPITS / DT) as usize { g.seals_age(); g.acid_step(); }
    run(&mut g, 15.0);
    assert!(!g.wet(leg) && g.parts[gauge].eaten > 0.0 && g.joints[k].alive);
    assert_eq!((slips(&g, "A dead leg let go by itself"), slips(&g, "Let acid onto a good part")), (1, 1));
}
#[test] fn leaving_with_full_dead_legs_counts_each_one() {
    let mut g = safe();
    let k = legs(&g)[4];
    far(&mut g);
    g.cut_joint(k);
    let before = g.safety();
    g.finish("");
    assert_eq!(slips(&g, "Left a dead leg full"), 13);
    assert!(g.safety() < before);
}
#[test] fn every_full_pipe_counts_however_fast_they_are_cut() {
    let mut g = fresh(LAUNDRY, 0);
    far(&mut g);
    let full: Vec<usize> = (0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; j.line == Line::Acid && [j.a, j.b].iter().all(|&i| g.parts[i].role == Role::Acid) }).step_by(4).take(5).collect();
    for k in full { g.cut_joint(k); }
    assert_eq!(slips(&g, "Cut a full acid pipe"), 5);
}
/// Air only goes where the air main still goes, and nothing sells a blow or a refill that would do nothing.
#[test] fn air_follows_the_pipes() {
    let g0 = fresh(LAUNDRY, 0);
    let (lever, flask) = (roles(&g0, Role::Lever)[0], roles(&g0, Role::Flask)[0]);
    let run_ = g0.parts[lever].param[0] as usize;
    let part = |g: &mut Game, name: &str| { let i = g.parts.iter().position(|p| p.name == name).unwrap(); for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i) { g.cut_joint(k); } } };
    let mut g = fresh(LAUNDRY, 0);
    part(&mut g, "Air main");
    assert!(g.acid_use(lever).unwrap().contains("air main is cut"));
    g.acid_press(lever);
    assert!(g.wet_pipes(run_) > 10 && g.acid.blow[run_].is_none() && g.rooms[0].p > 0.99 && g.acid_use(lever).is_none());
    let mut g = fresh(LAUNDRY, 0);
    g.rooms[0].p = 0.1;
    part(&mut g, "Spare air flask");
    assert!(g.acid_use(flask).unwrap().contains("goes nowhere"));
    g.acid_press(flask);
    assert!(g.parts[flask].content > 0.0 && g.rooms[0].p < 0.2, "a loose flask filled the room");
    // the line cut right behind the lever: nothing to blow, so no air is spent
    let mut g = fresh(LAUNDRY, 0);
    let near = (0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; j.line == Line::Acid && (j.a == lever || j.b == lever) }).collect::<Vec<_>>();
    for k in near { g.cut_joint(k); }
    g.acid_press(lever);
    assert!(g.rooms[0].p > 0.99 && g.acid_use(lever).is_none());
}
#[test] fn a_dead_leg_shot_open_still_empties_through_its_spout() {
    let mut g = safe();
    let k = legs(&g).into_iter().find(|&k| g.lands(k).is_some_and(|(i, _)| g.parts[i].name == "Plate gauge")).unwrap();
    let (gauge, i) = (g.lands(k).unwrap().0, if g.parts[g.joints[k].a].role == Role::Trap { g.joints[k].a } else { g.joints[k].b });
    let at = g.ppos(i);
    g.eye = vantage(&g, at, Hit::Part(i), 7).unwrap();
    assert!(g.acid_shot(i, at) && g.wet(i), "the first shot only warns");
    assert!(g.acid_shot(i, at) && !g.wet(i));
    run(&mut g, 14.0);
    assert!(g.suit == 100.0 && g.parts[gauge].eaten > 0.0 && g.joints[k].alive);
    assert_eq!(slips(&g, "Let acid onto a good part"), 1);
}
#[test] fn a_bay_pays_nothing_for_acid() {
    for wet in [true, false] {
        let mut g = fresh(LAUNDRY, 0);
        if !wet { make_safe(&mut g); }
        let i = (0..g.parts.len()).find(|&i| g.parts[i].role == Role::Acid && g.parts[i].style == Style::Pipe && legs(&g).iter().all(|&k| g.joints[k].a != i && g.joints[k].b != i)).unwrap();
        far(&mut g);
        let was = g.parts[i].content;
        for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i) { g.cut_joint(k); } }
        // opening its joints empties it; this is a pipe that came away some other way
        g.parts[i].content = was;
        let (b, bay, paid) = (g.parts[i].body, g.parts[i].bay as usize, g.paid);
        calm(&mut g);
        g.bodies[b].pos = g.bays[bay].pos;
        // carried in by hand; a stray that still holds acid is only bounced out
        g.eye = g.bays[bay].pos + g.bays[bay].dir * 6.0;
        g.input.grab = true;
        g.grab = Some((i, ZERO, 6.0));
        g.step();
        assert!(!g.parts[i].alive);
        assert_eq!(g.paid > paid, !wet);
        assert_eq!(slips(&g, "Sent acid to a bay"), wet as u32);
        assert_eq!(slips(&g, "Sent parts to the wrong bay"), 0);
    }
}
#[test] fn what_hangs_in_the_throat_at_the_start_harms_nothing_until_someone_flies_into_it() {
    let mut g = fresh(LAUNDRY, 0);
    let (n, lost) = (g.acid.beads.len(), g.lost);
    assert!(n > 3);
    far(&mut g);
    run(&mut g, 60.0);
    assert_eq!((g.acid.beads.len(), g.lost), (n, lost));
    g.eye = g.acid.beads[0].p;
    run(&mut g, 5.0);
    assert!(g.suit < 100.0 && g.acid.beads.len() == n - 1);
}
#[test] fn the_other_ships_carry_no_acid() {
    for s in 0..5 { let g = fresh(s, 0); assert!(g.acid.beads.is_empty() && !g.joints.iter().any(|j| j.line == Line::Acid) && g.parts.iter().all(|p| !g.wet(g.parts.iter().position(|q| std::ptr::eq(p, q)).unwrap()))); }
}
