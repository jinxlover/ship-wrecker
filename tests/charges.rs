//! Charges still fitted: what the firing line does, what heat and knocks do, and what cover is worth.
mod common;
use common::*;
use ship_wrecker::{charges::*, math::*, shape::{Form, Prim}, ships::*, sim::*};

const HID: V3 = v(0.0, -9.0, -3.0);
fn ship() -> Game { fresh(5, 0) }
/// What a bolt is fitted to: "Leg yoke", "Boom foot", "Tail foot" or "Keel saddle".
fn seat(g: &Game, i: usize) -> &'static str { g.parts[g.parts[i].param[1] as usize].name }
fn bolts(g: &Game) -> Vec<usize> { g.charge_ids().into_iter().filter(|&i| !g.is_shot(i)).collect() }
fn shots(g: &Game) -> Vec<usize> { g.charge_ids().into_iter().filter(|&i| g.is_shot(i)).collect() }
fn the_box(g: &Game) -> usize { roles(g, Role::Firing)[0] }
fn near_box(g: &mut Game) { let b = the_box(g); use_part(g, b); }
fn hide(g: &mut Game) -> V3 {
    let mut r = Rng(3);
    let on: Vec<usize> = g.on_line().into_iter().filter(|&i| !g.is_shot(i)).collect();
    (0..60000).map(|_| HID + r.dir() * r.r(0.0, 7.0)).find(|&e| sdf(g, e) > 0.6 && on.iter().all(|&i| !g.exposed(i, e))).expect("nowhere to hide")
}
fn cost(g: &Game, name: &str) -> u32 { g.slips.iter().filter(|s| s.name == name).map(|s| s.count * s.cost).sum() }
/// Pull the lead off every shot, the way a player does.
fn shots_off(g: &mut Game) { for i in shots(g) { if g.parts[i].on { use_part(g, i); } } }
fn fire(g: &mut Game, from: V3) { near_box(g); g.eye = from; assert!(wait(g, HORN + 0.5, |g| g.horn <= 0.0)); }

#[test] fn the_box_counts_bolts_and_shots_apart() {
    let mut g = ship();
    assert_eq!((bolts(&g).len(), shots(&g).len()), (20, 4));
    assert_eq!(g.box_use(the_box(&g)).unwrap(), "Fire the line: 6 bolts, 4 shots. 2 with the lead off");
    let i = shots(&g)[3];
    use_part(&mut g, i);
    assert_eq!(g.box_use(the_box(&g)).unwrap(), "Fire the line: 6 bolts, 3 shots. 2 with the lead off");
}
#[test] fn a_clean_firing_drops_the_legs_and_costs_nothing() {
    let mut g = ship();
    shots_off(&mut g);
    for i in bolts(&g) { if !g.parts[i].on && !["Tail foot", "Keel saddle"].contains(&seat(&g, i)) { use_part(&mut g, i); } }
    assert_eq!(g.box_use(the_box(&g)).unwrap(), "Fire the line: 8 bolts");
    let e = hide(&mut g);
    fire(&mut g, e);
    assert!(g.slips.is_empty(), "a careful player was blamed for {:?}", g.slips.iter().map(|s| s.name).collect::<Vec<_>>());
    assert_eq!(g.suit, 100.0);
    assert_eq!((bolts(&g).len(), shots(&g).len()), (12, 4));
    for n in ["Leg root", "Range boom"] { assert!((0..g.parts.len()).filter(|&i| g.parts[i].name == n).all(|i| g.loose(i)), "a {n} is still held"); }
    // each leg comes away in one piece with its spring still wound up
    assert!((0..g.parts.len()).filter(|&i| g.parts[i].name == "Leg spring").all(|i| g.parts[i].load));
    assert_eq!(g.lost, 0.0);
}
#[test] fn standing_in_the_open_hurts_and_behind_steel_does_not() {
    let mut g = ship();
    shots_off(&mut g);
    near_box(&mut g);
    let e = v(0.0, 9.0, -9.0);
    g.eye = e;
    g.step();
    assert!(g.charge_state().2 > 0, "the display says covered in the open");
    assert!(wait(&mut g, HORN + 0.5, |g| g.horn <= 0.0));
    assert!(cost(&g, "Stood in sight of a bolt") >= 60, "four bolts or more can see that spot, and each counts");
    assert!(g.suit < 85.0, "suit {}", g.suit);
}
#[test] fn the_horn_can_be_stopped() {
    let mut g = ship();
    near_box(&mut g);
    assert!(g.horn > 0.0);
    wait(&mut g, 1.0, |_| false);
    near_box(&mut g);
    assert_eq!(g.horn, 0.0);
    wait(&mut g, HORN + 1.0, |_| false);
    assert_eq!(g.charge_ids().len(), 24);
}
#[test] fn a_shot_left_on_the_line_wrecks_the_store() {
    let mut g = ship();
    for i in shots(&g).into_iter().skip(1) { use_part(&mut g, i); }
    // in the open this would end the shift, and the pay slip would give the reason instead
    g.suit = 1e6;
    fire(&mut g, v(0.0, -60.0, -60.0));
    assert_eq!(cost(&g, "Fired a survey shot in the yard"), 20);
    wait(&mut g, 2.0, |_| false);
    let at = |t: &str| g.msgs.iter().rposition(|m| m.0.contains(t)).unwrap_or_else(|| panic!("never said {t:?}: {:?}", g.msgs));
    assert!(at("Pull their leads first") > at(&format!("Still on board: {} bolts", bolts(&g).len())));
    assert!(!g.msgs[at("gone. ")..].iter().any(|m| m.0.contains("knocked") || m.0.contains("blew out")), "the reason was buried: {:?}", g.msgs);
    assert!(shots(&g).len() < 3, "the shots beside it should have gone too");
    assert!(g.lost > 0.0);
}
#[test] fn a_cut_too_close_warns_once_then_sets_it_off() {
    let mut g = ship();
    // a clamp on the yoke of the left back leg
    let i = *bolts(&g).iter().find(|&&i| g.ppos(i).z > 5.0).unwrap();
    let yoke = g.parts[i].param[1] as usize;
    let k = (0..g.joints.len()).find(|&k| g.joints[k].a == yoke && (g.jpos(k) - g.ppos(i)).len() < HEAT && vantage(&g, g.jpos(k), Hit::Joint(k), 5).is_some()).unwrap();
    let t = g.jpos(k);
    g.eye = vantage(&g, t, Hit::Joint(k), 5).unwrap();
    aim_at(&mut g, t);
    for _ in 0..8 { aim_at(&mut g, t); g.vel = ZERO; g.step(); }
    assert_eq!(g.hot_charge, Some(i), "no warning on the sight");
    g.input.laser = true;
    g.step();
    g.input.laser = false;
    assert!(g.parts[i].alive && g.parts[i].open > 0.5, "the first cut should only warm it");
    assert!(g.slips.is_empty());
    wait(&mut g, 60.0, |_| false);
    assert!(g.parts[i].open > 0.5, "it must not cool");
    let e = g.eye;
    g.eye = e; aim_at(&mut g, t);
    g.input.laser = true;
    for _ in 0..60 { g.vel = ZERO; g.step(); }
    g.input.laser = false;
    assert!(!g.parts[i].alive, "the second cut should set it off");
    assert!(cost(&g, "Set off a charge") >= 20);
}
#[test] fn a_drawn_shot_can_be_carried_but_not_thrown() {
    for hard in [false, true] {
        let mut g = ship();
        let i = shots(&g)[3];
        use_part(&mut g, i);
        g.press_charge(i);
        assert!(g.loose(i), "the shot did not come out");
        let b = g.parts[i].body;
        // swing it at the tube brace
        let brace = (0..g.parts.len()).find(|&k| g.parts[k].name == "Loading hatch").unwrap();
        g.bodies[b].pos = g.ppos(brace) + v(0.0, -2.5, 0.0);
        g.bodies[b].vel = v(0.0, if hard { 5.0 } else { CARRY }, 0.0);
        let e = v(0.0, -14.0, -12.0);
        g.eye = e;
        wait(&mut g, 4.0, |g| !g.parts[i].alive);
        assert_eq!(g.parts[i].alive, !hard, "hard {hard}");
        assert_eq!(cost(&g, "Set off a charge"), if hard { 20 } else { 0 });
    }
}
#[test] fn the_grapple_holds_a_charge_softly() {
    let mut g = ship();
    let i = shots(&g)[3];
    use_part(&mut g, i);
    g.press_charge(i);
    let mut top = 0.0f32;
    let p = g.ppos(i);
    aim_at(&mut g, p);
    g.input.grab = true;
    for k in 0..90 { g.look(if k < 45 { 0.06 } else { -0.06 }, 0.0); g.vel = ZERO; g.step(); if g.parts[i].alive { top = top.max(g.bodies[g.parts[i].body].vel.len()); } }
    assert!(top > 0.3, "it was never picked up");
    assert!(top <= CARRY + 0.05, "swung at {top}");
}
#[test] fn a_live_charge_in_a_bay_goes_off() {
    let mut g = ship();
    let i = *bolts(&g).iter().find(|&&i| seat(&g, i) == "Leg yoke").unwrap();
    let root = g.parts[i].param[2] as usize;
    let yoke = g.parts[i].param[1] as usize;
    for j in &mut g.joints { if (j.a == root || j.b == root) != (j.a == yoke || j.b == yoke) { continue; } }
    // take the yoke off the hull with the bolt still in it
    for j in &mut g.joints { if (j.a == yoke) != (j.b == yoke) && j.a != i && j.b != i && j.a != root && j.b != root { j.alive = false; } }
    let at = g.ppos(yoke);
    g.nets();
    g.rebuild(0, at);
    assert!(g.loose(yoke), "yoke still held");
    let b = g.parts[yoke].body;
    assert!(g.live_load(b, 0));
    assert_eq!(cost(&g, "Sent a live charge into a bay"), 30);
    assert!(g.lost > 0.0 && !g.parts[yoke].alive);
}
#[test] fn every_shot_can_go_to_the_vault() {
    let mut g = ship();
    for i in shots(&g) {
        use_part(&mut g, i);
        g.press_charge(i);
        let b = g.parts[i].body;
        assert!(!g.live_load(b, 2), "a drawn shot was refused by the Vault");
        assert!(g.loose(i));
        g.bodies[b].pos = v(30.0 + i as f32, 30.0, 0.0);
    }
}
#[test] fn sparks_near_a_charge_set_it_off() {
    let mut g = ship();
    let run = (0..g.parts.len()).filter(|&i| g.parts[i].name == "Power run").min_by(|&a, &b| { let d = |i: usize| bolts(&g).iter().map(|&k| (g.ppos(k) - g.ppos(i)).len()).fold(99.0, f32::min); d(a).total_cmp(&d(b)) }).unwrap();
    assert!(g.live[run], "the tail run should start live");
    let k = (0..g.joints.len()).find(|&k| { let j = &g.joints[k]; j.line == Line::Power && (j.a == run || j.b == run) && bolts(&g).iter().any(|&b| (g.ppos(b) - g.jpos(k)).len() < 1.2) }).unwrap();
    let t = g.jpos(k);
    g.eye = vantage(&g, t, Hit::Joint(k), 5).unwrap();
    let before = g.charge_ids().len();
    for _ in 0..50 { let e = g.eye; aim_at(&mut g, t); g.input.laser = g.joints[k].alive; g.eye = e; g.vel = ZERO; g.step(); }
    assert!(!g.joints[k].alive, "not cut");
    assert!(g.msgs.iter().any(|m| m.0.contains("Sparks beside a charge")), "no warning");
    // back out of the reach of the arc, as the warning says
    g.eye = v(0.0, 30.0, 30.0);
    wait(&mut g, SPARKS - 1.5, |_| false);
    assert_eq!(g.charge_ids().len(), before, "it went off before the time it promised");
    wait(&mut g, 2.5, |_| false);
    assert!(g.charge_ids().len() < before, "nothing went off");
}
#[test] fn a_shot_about_to_fire_is_never_called_safe() {
    let mut g = ship();
    for i in shots(&g).into_iter().take(3) { use_part(&mut g, i); }
    let e = hide(&mut g);
    near_box(&mut g);
    g.eye = e;
    g.step();
    assert_eq!((g.charge_state().2, g.charge_state().3), (0, 1), "no bolt sees this spot, but a shot is still on the line");
}
#[test] fn a_cut_line_is_announced_counted_and_can_be_joined() {
    let mut g = ship();
    let trunk = (0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; j.line == Line::Firing && [j.a, j.b].iter().all(|&i| g.parts[i].name == "Firing line") }).max_by_key(|&k| g.orphans(&[k])).unwrap();
    let (was, lose) = (g.on_line().len(), g.orphans(&[trunk]));
    assert!(lose > 0);
    let a = g.joints[trunk].a;
    g.cut_joint(trunk);
    assert!(g.on_line().len() < was);
    assert!(g.msgs.iter().any(|m| m.0.contains(&format!("{lose} charge")) && m.0.contains("Press E")), "{:?}", g.msgs);
    use_part(&mut g, a);
    assert_eq!(g.on_line().len(), was, "the line was not joined");
    // a box cut off its post still hangs on its line and still works
    let b = the_box(&g);
    let post = (0..g.joints.len()).find(|&k| { let j = &g.joints[k]; j.line == Line::None && (j.a == b || j.b == b) }).unwrap();
    assert_eq!(g.orphans(&[post]), 0);
    g.cut_joint(post);
    assert!(!g.loose(b) && g.box_use(b).is_some());
    // cut the last things holding it and all it could fire is stranded
    let all: Vec<usize> = (0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; j.alive && (j.a == b || j.b == b) }).collect();
    assert_eq!(g.orphans(&all), 12);
}
/// The widest blade, from anywhere around a box, held either way round.
#[test] fn a_cut_seldom_takes_a_whole_box_and_never_without_warning() {
    let mut g = ship();
    g.save.up = [4; 6];
    for b in roles(&g, Role::Firing) {
        let mine: Vec<usize> = (0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; j.alive && (j.a == b || j.b == b) }).collect();
        let c = g.ppos(b);
        let (mut hit, mut all) = (0, 0);
        for n in 0..1500 {
            let (y, a) = (1.0 - 2.0 * (n as f32 + 0.5) / 1500.0, n as f32 * 2.399);
            let d = v((1.0 - y * y).sqrt() * a.cos(), y, (1.0 - y * y).sqrt() * a.sin());
            g.eye = c + d * (1.5 + (n % 5) as f32 * 0.8);
            let to = g.jpos(mine[n % mine.len()]);
            let roll = n as f32 * 0.7;
            g.view = Q::frame((g.eye - to).norm(), v(roll.cos(), roll.sin(), 0.3));
            g.turned = n % 2 == 0;
            g.aim = g.cast(g.eye, g.fwd(), 14.0, false);
            let (_, seams) = g.fan();
            let got: Vec<usize> = seams.into_iter().filter(|k| mine.contains(k)).collect();
            hit += (got.len() > 0) as i32;
            if got.len() == mine.len() { all += 1; assert!(g.orphans(&got) > 0, "no warning from {d:?}"); }
        }
        assert!(hit > 250, "only {hit} of the cuts touched the box, so this proves nothing");
        assert!(all * 50 < hit, "box {b}: {all} of {hit} cuts took it whole");
    }
}
/// The bow box stands on the hull, so stripping the hull from under it can kill it with its line untouched.
#[test] fn cutting_the_hull_from_under_a_box_is_warned_about() {
    let mut g = ship();
    let saddles: Vec<usize> = (0..g.joints.len()).filter(|&k| [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].name == "Keel saddle")).collect();
    assert_eq!(g.orphans(&saddles[..1]), 0);
    // every way from the keel to the hull but one
    let kb = roles(&g, Role::Firing)[2];
    let mut own = vec![kb];
    let mut at = 0;
    while at < own.len() { for j in &g.joints { if j.line == Line::Firing { for (x, y) in [(j.a, j.b), (j.b, j.a)] { if x == own[at] && g.parts[y].name == "Firing line" && !own.contains(&y) { own.push(y); } } } } at += 1; }
    let keel = |g: &Game, i: usize| ["Keel rail", "Keel tie", "Store board"].contains(&g.parts[i].name) || own.contains(&i);
    let ways: Vec<usize> = (0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; j.alive && keel(&g, j.a) != keel(&g, j.b) }).collect();
    assert!(g.orphans(&ways) == 16, "{}", g.orphans(&ways));
    for &k in &ways[1..] { g.joints[k].alive = false; }
    assert!(g.orphans(&ways[..1]) == 16, "{}", g.orphans(&ways[..1]));
    g.msgs.clear();
    g.cut_joint(ways[0]);
    assert!(g.msgs.iter().any(|m| m.0.starts_with("A firing box went with that piece")), "{:?}", g.msgs);
}
#[test] fn the_tail_box_drops_the_tail() {
    let mut g = ship();
    let b = roles(&g, Role::Firing)[1];
    assert_eq!(g.box_use(b).unwrap(), "Nothing on this line. 4 with the lead off");
    for i in bolts(&g) { if seat(&g, i) == "Tail foot" { g.parts[i].on = true; for j in &mut g.joints { if j.line == Line::Firing && (j.a == i || j.b == i) { j.alive = true; } } } }
    g.nets();
    assert_eq!(g.box_use(b).unwrap(), "Fire the line: 4 bolts");
    g.press_box(b);
    g.eye = v(0.0, -40.0, -40.0);
    assert!(wait(&mut g, HORN + 0.5, |g| g.horn <= 0.0));
    assert_eq!(g.charge_ids().len(), 20, "only the tail line should fire");
    for n in ["Tail frame", "Engine mount"] { assert!((0..g.parts.len()).filter(|&i| g.parts[i].name == n).all(|i| g.loose(i)), "the {n} still hangs on by a cable"); }
}
#[test] fn charges_that_go_together_each_count() {
    let mut g = ship();
    for i in bolts(&g).into_iter().take(3) { g.set_off(i, false); }
    assert!(cost(&g, "Set off a charge") >= 60);
}
/// One shot of the widest blade at the small tie used to let the whole ship go, boxes and all.
#[test] fn no_single_cut_frees_the_hull() {
    let g0 = ship();
    for k in 0..g0.joints.len() {
        if ![g0.joints[k].a, g0.joints[k].b].iter().any(|&i| g0.parts[i].name.starts_with("Keel")) { continue; }
        // everything within a blade's width goes at once
        let mut g = ship();
        for j in 0..g.joints.len() { if (g.jpos(j) - g.jpos(k)).len() < 1.9 && g.joints[j].line == Line::None { g.joints[j].alive = false; } }
        g.nets(); let at = g.jpos(k); g.rebuild(0, at);
        assert!((0..g.parts.len()).filter(|&i| g.parts[i].role == Role::Firing).all(|i| !g.loose(i)), "cutting around {:?} set the ship adrift", at);
    }
}
#[test] fn the_keel_bolts_lift_the_hull_off_its_keel() {
    let mut g = ship();
    let b = roles(&g, Role::Firing)[2];
    assert!(g.box_use(b).unwrap().starts_with("Nothing on this line"));
    for i in bolts(&g) { if seat(&g, i) == "Keel saddle" { g.press_charge(i); assert!(g.wired[i]); } }
    // too early: the other two boxes stand on the hull
    for i in shots(&g) { g.drop_part(i); }
    assert_eq!(g.box_use(b).unwrap(), "Fire the line: 8 charges. 12 others would lose their box");
    for i in g.charge_ids() { if seat(&g, i) != "Keel saddle" { g.drop_part(i); } }
    for r in &mut g.rooms { r.p = 0.0; }
    assert_eq!(g.box_use(b).unwrap(), "Fire the line: 8 bolts");
    g.press_box(b);
    g.eye = v(0.0, -60.0, -60.0);
    assert!(wait(&mut g, HORN + 0.5, |g| g.horn <= 0.0));
    let at = |g: &Game, n: &str| (0..g.parts.len()).find(|&i| g.parts[i].name == n).unwrap();
    let (tie, roof) = (at(&g, "Keel tie"), at(&g, "Roof plate"));
    assert!(!g.loose(tie) && g.loose(roof), "keel held {}, hull free {}", !g.loose(tie), g.loose(roof));
}
#[test] fn fired_pieces_step_away_and_a_spring_still_jumps() {
    let mut g = ship();
    shots_off(&mut g);
    for i in bolts(&g) { if seat(&g, i) != "Keel saddle" && !g.parts[i].on { g.parts[i].on = true; for j in &mut g.joints { if j.line == Line::Firing && (j.a == i || j.b == i) { j.alive = true; } } } }
    g.nets();
    for b in roles(&g, Role::Firing) {
        g.press_box(b);
        g.eye = v(0.0, -60.0, -60.0);
        assert!(wait(&mut g, HORN + 0.5, |g| g.horn <= 0.0));
    }
    let named = |g: &Game, n: &str| (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.parts[i].name == n).collect::<Vec<_>>();
    let was: Vec<(usize, V3)> = ["Tail frame", "Leg root", "Boom foot"].iter().flat_map(|n| named(&g, n)).map(|i| (i, g.ppos(i))).collect();
    let vel = |g: &Game, i: usize| g.bodies[g.parts[i].body].vel.len();
    wait(&mut g, 10.0, |_| false);
    for &(i, p) in was.iter().filter(|w| g.loose(w.0)) { let d = (g.ppos(i) - p).len(); assert!(d > 2.5, "{} only moved {d:.1} m in 10 s", g.parts[i].name); }
    // and nothing is thrown at a bay and back
    let bays: Vec<V3> = g.bays.iter().map(|b| b.pos).collect();
    wait(&mut g, 50.0, |g| { let g = &*g; was.iter().any(|&(i, _)| { let s = vel(g, i); s > 2.5 }) });
    for &(i, _) in &was { assert!(vel(&g, i) < 2.5, "{} came back at {:.1} m/s, {:.0} m from a bay", g.parts[i].name, vel(&g, i), bays.iter().map(|&b| (b - g.ppos(i)).len()).fold(99.0, f32::min)); }
    let s = named(&g, "Leg spring")[0];
    for j in &mut g.joints { if j.a == s || j.b == s { j.alive = false; } }
    let (b, at) = (g.parts[s].body, g.ppos(s));
    g.rebuild(b, at);
    assert!(vel(&g, s) > 1.0, "the spring only drifted off at {:.2} m/s", vel(&g, s));
}
#[test] fn a_line_cracks_one_bolt_at_a_time_and_a_warm_charge_stays_red() {
    let mut g = ship();
    let b = roles(&g, Role::Firing)[0];
    shots_off(&mut g);
    let n = g.on_box(b).len();
    g.press_box(b);
    g.eye = v(0.0, -60.0, -60.0);
    let (mut horn, mut at) = (vec![], vec![]);
    for k in 0..((HORN + 2.0) / DT) as usize {
        g.step();
        for e in g.ev.drain(..) { if e.name == "horn" { horn.push(e.m); } if e.name == "bolt" { at.push(k); } }
    }
    assert!(n > 1 && at.len() == n, "{n} bolts on the line, {} cracks", at.len());
    assert!(at.windows(2).all(|w| w[1] > w[0]), "two bolts cracked in one step: {at:?}");
    assert!(horn.windows(2).all(|w| w[1] > w[0]), "the horn does not climb: {horn:?}");
    let i = bolts(&g).into_iter().next().unwrap();
    g.cook(vec![i]);
    wait(&mut g, 60.0, |_| false);
    assert!(g.parts[i].hot.iter().all(|&h| h > 0.5), "a warmed charge went dark");
}
/// Put a piece in a bay the way the grapple would.
fn hand_in(g: &mut Game, i: usize, bay: usize) {
    let b = g.parts[i].body;
    g.eye = v(0.0, 60.0, 60.0);
    g.bodies[b].pos = g.bays[bay].pos;
    g.bodies[b].vel = ZERO;
    g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(bay)));
    g.step();
}
#[test] fn a_bay_takes_a_drawn_shot_and_nothing_else_that_is_live() {
    // a drawn shot is paid for in the Vault and nowhere else
    for bay in [2, 0, 1] {
        let mut g = ship();
        let i = shots(&g)[3];
        use_part(&mut g, i);
        g.press_charge(i);
        hand_in(&mut g, i, bay);
        assert!(!g.parts[i].alive, "bay {bay} left the shot alone");
        assert_eq!(cost(&g, "Sent a live charge into a bay"), if bay == 2 { 0 } else { 30 }, "bay {bay}");
        assert_eq!(g.paid > 0.0, bay == 2, "bay {bay}");
    }
    // a yoke with its bolt still in it
    let mut g = ship();
    let i = *bolts(&g).iter().find(|&&i| seat(&g, i) == "Leg yoke").unwrap();
    let yoke = g.parts[i].param[1] as usize;
    for j in &mut g.joints { if (j.a == yoke) != (j.b == yoke) && j.a != i && j.b != i { j.alive = false; } }
    let at = g.ppos(yoke);
    g.nets();
    g.rebuild(0, at);
    if !g.loose(i) { for j in &mut g.joints { if (j.a == i || j.b == i) && j.a != yoke && j.b != yoke { j.alive = false; } } g.rebuild(0, at); }
    assert!(g.loose(yoke) && g.parts[i].body == g.parts[yoke].body);
    hand_in(&mut g, yoke, 0);
    assert_eq!(cost(&g, "Sent a live charge into a bay"), 30);
    assert!(!g.parts[yoke].alive && g.paid == 0.0);
}
#[test] fn a_shoulder_past_the_edge_is_not_cover() {
    let mut g = ship();
    shots_off(&mut g);
    let on = g.on_line();
    let mut r = Rng(11);
    // a spot where no bolt can see the eyes, but one can see a hand's width to the side
    let e = (0..200000).map(|_| HID + r.dir() * r.r(0.0, 9.0)).find(|&e| {
        if sdf(&g, e) < 0.6 || g.yard.iter().any(|&(c, h)| Prim::new(Form::Box, h).sdf(e - c).0 < 0.6) || on.iter().any(|&i| g.sees(i, e)) { return false; }
        on.iter().any(|&i| { let d = e - g.ppos(i); let x = d.cross(Y).norm(); g.sees(i, e + x * 0.38) && g.sees(i, e + x * 0.3) })
    }).expect("no edge to stand behind");
    near_box(&mut g);
    g.eye = e;
    g.step();
    assert!(g.charge_state().2 > 0, "called safe with a shoulder out");
    assert!(wait(&mut g, HORN + 0.5, |g| g.horn <= 0.0));
    assert!(g.suit < 100.0 && cost(&g, "Stood in sight of a bolt") > 0);
}
#[test] fn heat_does_not_jump_to_a_piece_that_is_not_joined() {
    let mut g = ship();
    let i = shots(&g)[3];
    let k = (0..g.parts.len()).find(|&k| g.parts[k].alive && k != i && g.parts[k].body == g.parts[i].body && g.parts[k].role == Role::Plain).unwrap();
    let hit = |d: f32| [(Aim { hit: Hit::Part(k), t: 3.0, n: Y, p: g.ppos(i) + Y * d, part: Some(k) }, 1.0)];
    assert_eq!((g.near_charges(&hit(0.9)), g.near_charges(&hit(HEAT + 0.05))), (vec![i], vec![]), "through joined steel");
    let (far, close) = (hit(0.9), hit(0.5));
    use_part(&mut g, i);
    g.press_charge(i);
    assert_ne!(g.parts[i].body, g.parts[k].body);
    assert!(g.near_charges(&far).is_empty(), "heat jumped a gap");
    assert_eq!(g.near_charges(&close), vec![i], "the beam itself was that near");
}
#[test] fn the_steel_of_the_yard_counts_as_a_knock() {
    for (speed, stays) in [(5.0, false), (KNOCK * 0.8, true)] {
        let mut g = ship();
        let i = shots(&g)[3];
        use_part(&mut g, i);
        g.press_charge(i);
        let b = g.parts[i].body;
        // from above onto the long beam under the ship, out of the pull of the bays
        let (c, h) = *g.yard.iter().max_by(|a, b| a.1.z.total_cmp(&b.1.z)).expect("an empty yard");
        g.bodies[b].pos = c + Y * (h.y + g.parts[i].radius + 0.4);
        g.bodies[b].vel = Y * -speed;
        g.eye = v(0.0, 90.0, 90.0);
        wait(&mut g, 1.0, |g| !g.parts[i].alive);
        assert_eq!(g.parts[i].alive, stays, "at {speed} m/s");
        assert_eq!(g.msgs.iter().any(|m| m.0.contains("knocked and went off")), !stays, "it never said why");
    }
}
/// In its breech or collar a charge is shut in by steel. Out of it, one sets off the next.
#[test] fn drawn_shots_kept_together_go_together() {
    for (gap, both) in [(2.0, true), (4.0, false)] {
        let mut g = ship();
        let two: Vec<usize> = shots(&g)[2..].to_vec();
        for &i in &two { use_part(&mut g, i); g.press_charge(i); }
        // side by side in the open with nothing to be thrown against, so only the chain can do it
        for (n, &i) in two.iter().enumerate() { let b = g.parts[i].body; g.bodies[b].pos = v(gap * n as f32, 60.0, 0.0); g.bodies[b].vel = ZERO; }
        g.eye = v(0.0, 120.0, 90.0);
        g.set_off(two[0], false);
        assert!(g.parts[two[1]].alive, "there should be a moment between them");
        wait(&mut g, 1.0, |_| false);
        assert_eq!(!g.parts[two[1]].alive, both, "{gap} m apart");
    }
    // two bolts on the keel: an accident takes both, a firing leaves the one with its lead off
    for meant in [false, true] {
        let mut g = ship();
        let keel: Vec<usize> = bolts(&g).into_iter().filter(|&i| seat(&g, i) == "Keel saddle").collect();
        let (a, b) = keel.iter().flat_map(|&a| keel.iter().map(move |&b| (a, b))).find(|&(a, b)| { let d = (g.ppos(a) - g.ppos(b)).len(); a != b && d < 1.2 }).unwrap();
        g.eye = v(0.0, 90.0, 90.0);
        g.set_off(a, meant);
        wait(&mut g, 1.0, |_| false);
        assert_eq!(g.parts[b].alive, meant);
        assert!(bolts(&g).len() >= 18, "it ran through the whole ship");
    }
}
#[test] fn an_accident_hurts_whoever_is_beside_it() {
    for shot in [false, true] {
        let hurt = |far: bool| {
            let mut g = ship();
            let i = if shot { shots(&g)[3] } else { bolts(&g)[0] };
            let mut r = Rng(5);
            let at = g.ppos(i);
            g.eye = if far { v(0.0, 400.0, 400.0) } else { (0..20000).map(|_| at + r.dir() * 3.0).find(|&e| sdf(&g, e) > 0.5 && g.sees(i, e)).unwrap() };
            g.set_off(i, false);
            100.0 - g.suit
        };
        assert!(hurt(false) >= 15.0, "shot {shot}: only {} beside it", hurt(false));
        assert_eq!(hurt(true), 0.0, "shot {shot}");
    }
}
#[test] fn the_horn_ends_with_the_shift_its_box_and_its_last_lead() {
    // starting again
    let mut g = ship();
    near_box(&mut g);
    assert!(g.horn > 0.0);
    g.start(5);
    assert_eq!(g.horn, 0.0, "a new shift began with the horn going");
    // the box comes away
    let b = the_box(&g);
    near_box(&mut g);
    for j in &mut g.joints { if j.a == b || j.b == b { j.alive = false; } }
    let at = g.ppos(b);
    g.rebuild(0, at);
    assert!(g.loose(b));
    wait(&mut g, HORN + 1.0, |_| false);
    assert_eq!((g.horn, g.charge_ids().len()), (0.0, 24), "a box off the ship fired something");
    assert!(g.msgs.iter().any(|m| m.0.contains("box came off")), "{:?}", g.msgs);
    // every lead pulled while it sounds
    let mut g = ship();
    near_box(&mut g);
    for i in g.on_line() { g.press_charge(i); }
    g.msgs.clear();
    g.step();
    assert_eq!(g.horn, 0.0);
    assert!(g.msgs.iter().any(|m| m.0.contains("Nothing left on the line")) && g.charge_ids().len() == 24, "{:?}", g.msgs);
}
/// Bolts on the keel lie right beside the breeches. A lead pulled off a shot is not enough there.
#[test] fn the_keel_box_warns_of_shots_and_air_before_it_is_pressed() {
    let keel_on = |g: &mut Game| { for i in bolts(g) { if seat(g, i) == "Keel saddle" { g.press_charge(i); } } };
    let mut g = ship();
    shots_off(&mut g);
    keel_on(&mut g);
    for r in &mut g.rooms { r.p = 0.0; }
    let b = roles(&g, Role::Firing)[2];
    assert_eq!(g.box_use(b).unwrap(), "Fire the line: 8 charges. 3 shots beside it. Draw them first");
    g.press_box(b);
    g.eye = v(0.0, 90.0, 90.0);
    g.step();
    assert_eq!(g.charge_state().3, 3, "the horn does not count them");
    wait(&mut g, HORN + 2.0, |_| false);
    assert!(shots(&g).len() <= 1, "the count on the box was wrong");
    assert!(g.msgs.iter().any(|m| m.0.contains("beside the bolts. Draw them first")), "{:?}", g.msgs);
    // no charges in the way, but air in the rooms
    for air in [true, false] {
        let mut g = ship();
        for i in g.charge_ids() { if seat(&g, i) != "Keel saddle" || g.is_shot(i) { g.drop_part(i); } }
        if !air { for r in &mut g.rooms { r.p = 0.0; } }
        keel_on(&mut g);
        assert_eq!(g.box_use(b).unwrap(), if air { "Fire the line: 8 bolts. Rooms still hold air" } else { "Fire the line: 8 bolts" });
        g.press_box(b);
        g.eye = v(0.0, 90.0, 90.0);
        wait(&mut g, HORN + 2.0, |_| false);
        assert_eq!(cost(&g, "Burst a pressurised room") > 0, air);
        assert_eq!(g.msgs.iter().any(|m| m.0.contains("Vent every room first")), air);
        assert!(g.msgs.iter().filter(|m| m.0.contains("blew out")).count() == 0, "the reason is buried");
    }
}
/// The lights on a box are the only list of what hangs on it.
#[test] fn each_box_has_a_light_for_every_pin() {
    let mut g = ship();
    for i in g.charge_ids() { if !g.parts[i].on { g.press_charge(i); } }
    for b in roles(&g, Role::Firing) { assert_eq!(g.on_box(b).len(), g.parts[b].param[0] as usize); }
}
/// The keel can be fired in two halves. The first must not carry off the box that fires the second.
#[test] fn the_front_of_the_keel_can_go_first() {
    for no_tie in [false, true] {
        let mut g = ship();
        for i in g.charge_ids() { if seat(&g, i) != "Keel saddle" || g.is_shot(i) { g.drop_part(i); } }
        for r in &mut g.rooms { r.p = 0.0; }
        if no_tie { let t = (0..g.parts.len()).find(|&i| g.parts[i].name == "Keel tie").unwrap(); for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == t || g.joints[k].b == t) && g.joints[k].line == Line::None { assert_eq!(g.orphans(&[k]), 0); g.cut_joint(k); } } }
        for i in bolts(&g) { if g.ppos(i).z < -3.4 { g.press_charge(i); } }
        let b = roles(&g, Role::Firing)[2];
        assert_eq!(g.box_use(b).unwrap(), "Fire the line: 4 bolts. 4 with the lead off", "tie cut: {no_tie}");
        g.press_box(b);
        g.eye = v(0.0, 90.0, 90.0);
        wait(&mut g, HORN + 2.0, |_| false);
        assert!(!g.loose(b), "the box went with the front rails, tie cut: {no_tie}");
        for i in bolts(&g) { g.press_charge(i); }
        assert_eq!(g.on_box(b).len(), 4);
    }
}
