//! Borrowed Shade: sunlight dries a pipe that has a way out and bursts one that has none.
mod common;
use common::*;
use ship_wrecker::{cold::*, math::*, ships::*, sim::*};

const S: usize = 5;
fn ship(lv: u8) -> Game { let mut g = Game::new(); g.save.ext.open = 63; g.save.up = [lv; 6]; g.start(S); g.eye = v(-30.0, 0.0, 0.0); g }
fn named(g: &Game, n: &str) -> Vec<usize> { (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.parts[i].name == n).collect() }
fn one(g: &Game, n: &str) -> usize { named(g, n)[0] }
/// Take parts away cleanly, as if already delivered.
fn gone(g: &mut Game, l: &[usize]) { for &i in l { g.drop_part(i); } g.nets(); }
fn strip(g: &mut Game, n: &str) { let l = named(g, n); gone(g, &l); }
fn set(g: &mut Game, r: Role, n: f32, on: bool) { let i = roles(g, r).into_iter().find(|&i| g.parts[i].param[0] == n).unwrap(); g.parts[i].on = on; }
fn shut_tanks(g: &mut Game) { for i in roles(g, Role::TankValve) { g.parts[i].on = false; } }
fn slipped(g: &Game, n: &str) -> bool { g.slips.iter().any(|s| s.name == n) }
fn run(g: &mut Game, secs: f32) { wait(g, secs, |_| false); }

#[test] fn left_alone_nothing_happens() {
    let mut g = ship(0);
    let v0: f32 = g.parts.iter().map(|p| p.value).sum();
    run(&mut g, 180.0);
    assert!((g.parts.iter().map(|p| p.value).sum::<f32>() - v0).abs() < 0.5 && g.lost < 0.5 && g.suit == 100.0 && g.slips.is_empty());
    for i in roles(&g, Role::ColdLine) { assert!(g.parts[i].content > 0.99 && g.parts[i].kpa <= REST + 1.0 && g.parts[i].sun == 0.0, "{} at {} kPa, sun {}", g.parts[i].name, g.parts[i].kpa, g.parts[i].sun); }
}
#[test] fn each_strip_shades_what_the_notes_say() {
    let lit = |strips: &[&str]| { let mut g = ship(0); for s in strips { strip(&mut g, s); } g };
    let deck = ["Front line", "Middle line", "Aft line"];
    let g = lit(&["Low shade panel"]);
    for n in deck { assert!(g.sun_on(one(&g, n)) > 0.7, "{n}: {}", g.sun_on(one(&g, n))); }
    assert_eq!(g.sun_on(one(&g, "Loading line")), 0.0);
    for t in roles(&g, Role::ColdTank) { assert!(g.sun_on(t) < 0.12, "a tank is lit by the low strip"); }
    let g = lit(&["High shade panel"]);
    for n in deck { assert_eq!(g.sun_on(one(&g, n)), 0.0, "{n}"); }
    for t in roles(&g, Role::ColdTank) { assert!(g.sun_on(t) > 0.2); }
    let g = lit(&["Low shade panel", "Middle shade panel", "High shade panel"]);
    assert!(g.sun_on(one(&g, "Loading line")) > 0.15, "the last trap never sees the sun: {}", g.sun_on(one(&g, "Loading line")));
}
#[test] fn shut_in_and_sunlit_bursts_with_warning() {
    let mut g = ship(0);
    shut_tanks(&mut g);
    let p = one(&g, "Middle line");
    strip(&mut g, "Low shade panel");
    let (mut warned, mut alarm, mut t) = (None, None, 0.0);
    while g.parts[p].alive && t < 60.0 {
        g.step(); t += DT;
        if g.msgs.iter().any(|m| m.0.contains("shut in")) { warned.get_or_insert(t); }
        if g.ev.iter().any(|e| e.name == "alarm") { alarm.get_or_insert(t); }
        g.ev.clear(); g.msgs.clear();
    }
    assert!((18.0..32.0).contains(&t), "burst after {t} s");
    assert!(warned.unwrap() < 3.0 && t - alarm.unwrap() > 6.0, "warned at {warned:?}, alarm at {alarm:?}, burst at {t}");
    assert!(slipped(&g, "Burst a pipe") && g.suit == 100.0, "far away, it costs no suit");
}
#[test] fn with_a_vent_open_sunlight_dries_the_pipes() {
    let mut g = ship(0);
    shut_tanks(&mut g);
    set(&mut g, Role::ColdVent, 1.0, true); set(&mut g, Role::ColdVent, 2.0, true); set(&mut g, Role::ColdValve, 1.0, true);
    run(&mut g, 60.0);
    let deck = ["Front line", "Middle line", "Aft line", "Tank spur"];
    for n in deck { for i in named(&g, n) { assert!(g.wet(i), "{n} dried in the shade"); } }
    for k in 0..4 { let i = named(&g, "Low shade panel")[0]; gone(&mut g, &[i]); run(&mut g, 45.0); assert!(g.slips.is_empty(), "panel {k}: {:?}", g.slips.iter().map(|s| s.name).collect::<Vec<_>>()); }
    for n in deck { for i in named(&g, n) { assert!(!g.wet(i), "{n} still wet, {} left", g.parts[i].content); } }
    // light dries only what it reaches: the pipe indoors is joined to the same vents and is still full
    for i in named(&g, "Engine line").into_iter().chain(named(&g, "Loading line")) { assert!(g.parts[i].content > 0.99, "{} dried in the dark", g.parts[i].name); }
    for r in &mut g.rooms { r.p = 0.0; }
    let open: Vec<usize> = (0..g.parts.len()).filter(|&i| { let p = g.ppos(i); g.parts[i].alive && ["Side plate", "Deck edge"].contains(&g.parts[i].name) && p.x > 1.0 && p.z > 4.6 }).collect();
    gone(&mut g, &open);
    run(&mut g, 45.0);
    for i in named(&g, "Engine line") { assert!(!g.wet(i), "opening the hull did not dry the engine line: sun {}", g.sun_on(i)); }
    // dry pipe is safe to cut from close by
    for k in 0..g.joints.len() { if g.joints[k].alive && g.joints[k].line == Line::Cold && !g.wet(g.joints[k].a) && !g.wet(g.joints[k].b) { g.eye = g.jpos(k) + v(1.0, 1.0, 0.0); g.cut_joint(k); } }
    assert!(g.suit == 100.0 && g.slips.is_empty() && g.lost < 0.5);
}
#[test] fn too_much_sun_for_the_vents_builds_pressure() {
    let top = |both: bool, panels: usize| {
        let mut g = ship(4);
        shut_tanks(&mut g);
        for n in [1.0, 2.0] { set(&mut g, Role::ColdValve, n, true); }
        set(&mut g, Role::ColdVent, 1.0, true); set(&mut g, Role::ColdVent, 2.0, both);
        let l = named(&g, "Low shade panel");
        gone(&mut g, &l[..panels]);
        let mut top = 0.0f32;
        for _ in 0..3600 { g.step(); top = top.max(g.cold_alarm()); if slipped(&g, "Burst a pipe") { return 9999.0; } }
        top
    };
    let t = [top(true, 1), top(true, 2), top(false, 2), top(true, 4)];
    assert!(t[0] < 500.0 && t[1] < 1400.0, "one or two panels at a time is a fair pace for two vents: {t:?}");
    assert!(t[2] > t[1] + 300.0, "a second vent did not help: {t:?}");
    assert!(t[3] > 2000.0, "the whole strip at once should be too much: {t:?}");
}
#[test] fn a_fed_pipe_never_dries_and_costs_the_load() {
    let mut g = ship(0);
    set(&mut g, Role::ColdVent, 1.0, true);
    strip(&mut g, "Low shade panel");
    let t = roles(&g, Role::ColdTank)[0];
    let (v0, c0) = (g.parts[t].value, g.parts[t].content);
    let f = one(&g, "Front line");
    for _ in 0..1800 { g.step(); }
    assert!(g.wet(f) && g.parts[t].content < c0 - 0.15 && g.parts[t].value < v0 * 0.9 && g.lost > 10.0, "content {}, value {} of {v0}", g.parts[t].content, g.parts[t].value);
}
#[test] fn shade_stops_the_climb() {
    let mut g = ship(0);
    shut_tanks(&mut g);
    let (p, l) = (one(&g, "Middle line"), named(&g, "Low shade panel"));
    // let the sun in, then hang the same panels a little way off the ribs again
    let home: Vec<V3> = l.iter().map(|&i| g.parts[i].pos).collect();
    for &i in &l { g.parts[i].pos += v(0.0, -40.0, 0.0); }
    assert!(wait(&mut g, 20.0, |g| g.parts[p].kpa > 1200.0), "never climbed");
    for (&i, h) in l.iter().zip(&home) { g.parts[i].pos = *h + v(0.3, 0.2, 0.0); }
    run(&mut g, 1.0);
    let k = g.parts[p].kpa;
    run(&mut g, 20.0);
    assert!(g.parts[p].kpa < k - 300.0 && !slipped(&g, "Burst a pipe"), "{k} then {}", g.parts[p].kpa);
}
#[test] fn cutting_wet_pipe_hurts_more_under_pressure() {
    let hurt = |kpa: f32| {
        let mut g = ship(0);
        shut_tanks(&mut g);
        let p = one(&g, "Middle line");
        for i in g.section(p).pipes { g.parts[i].kpa = kpa; }
        let k = (0..g.joints.len()).find(|&k| g.joints[k].line == Line::Cold && (g.joints[k].a == p || g.joints[k].b == p)).unwrap();
        g.eye = g.jpos(k) + v(0.5, 1.2, 0.0);
        g.cut_joint(k);
        assert!(slipped(&g, "Cut a pipe with liquid in it"));
        let hurt = 100.0 - g.suit;
        run(&mut g, 4.0);
        // the end freezes over in the shade: what is left stays until the sun is on it
        assert!(g.wet(p) && g.parts[p].content < 0.8, "{} left", g.parts[p].content);
        g.eye = v(-30.0, 0.0, 0.0);
        strip(&mut g, "Low shade panel");
        run(&mut g, 40.0);
        assert!(g.parts[p].alive && !g.wet(p), "an open end did not let the sun dry it");
        hurt
    };
    let (a, b) = (hurt(300.0), hurt(1900.0));
    assert!((6.0..13.0).contains(&a) && (28.0..46.0).contains(&b), "{a} at rest, {b} near bursting");
}
#[test] fn liquid_let_go_indoors_fills_the_room() {
    let mut g = ship(0);
    shut_tanks(&mut g);
    let e = named(&g, "Engine line")[1];
    let k = (0..g.joints.len()).find(|&k| g.joints[k].line == Line::Cold && [g.joints[k].a, g.joints[k].b].contains(&e) && [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::ColdVent)).unwrap();
    let r = g.rooms.iter().position(|r| r.name == "pump room").unwrap();
    g.cut_joint(k);
    assert!((1.55..1.65).contains(&g.rooms[r].p), "{}", g.rooms[r].p);
    for _ in 0..5 { g.cold_cut(ZERO, (300.0, Some(r))); }
    assert!(g.rooms[r].p <= 2.0);
}
#[test] fn a_tank_survives_a_tow_but_not_a_day_in_the_sun() {
    let mut g = ship(0);
    for s in ["Middle shade panel", "High shade panel", "Low shade panel"] { strip(&mut g, s); }
    let t = roles(&g, Role::ColdTank)[0];
    shut_tanks(&mut g);
    for i in roles(&g, Role::ColdLine) { g.parts[i].content = 0.0; }
    run(&mut g, 60.0);
    assert_eq!(g.parts[t].content, 1.0, "a minute of sun already cost load");
    run(&mut g, 240.0);
    assert!(g.parts[t].content < 0.7 && g.lost > 50.0, "{}", g.parts[t].content);
}
#[test] fn the_loading_line_is_a_trap_that_can_be_seen_and_emptied() {
    let mut g = ship(0);
    shut_tanks(&mut g);
    let l = one(&g, "Loading line");
    assert!(g.section(l).shut_in());
    let i = roles(&g, Role::ColdValve).into_iter().find(|&i| g.parts[i].param[0] == 3.0).unwrap();
    use_part(&mut g, i);
    assert!(!g.section(l).shut_in() || g.section(l).pipes.len() > 1);
    let mut g = ship(0);
    shut_tanks(&mut g);
    for i in roles(&g, Role::ColdLine) { if i != l { g.parts[i].content = 0.0; } }
    for s in ["Low shade panel", "Middle shade panel", "High shade panel"] { strip(&mut g, s); }
    assert!(wait(&mut g, 90.0, |g| !g.parts[l].alive), "the loading line held at {} kPa", g.parts[l].kpa);
}
#[test] fn every_valve_can_be_reached_and_worked() {
    let mut g = ship(0);
    for r in [Role::TankValve, Role::ColdValve, Role::ColdVent] { for i in roles(&g, r) { let was = g.parts[i].on; use_part(&mut g, i); assert_ne!(was, g.parts[i].on, "{}", g.parts[i].name); } }
}
#[test] fn the_sixth_ship_is_saved_without_touching_the_old_numbers() {
    let mut g = Game::new();
    ship_wrecker::apply_save(&mut g, "900,1,0,0,0,0,0,60,0,0,0,0");
    ship_wrecker::apply_ext(&mut g, "1,7,12000,1,3,7,0,2,5,900,0,1000,0,12,31");
    let old = ship_wrecker::save_ext(&g);
    assert_eq!(old, "1,7,12000,1,3,7,0,2,5,900,0,1000,0,12,31");
    assert!(!g.unlocked(5));
    g.save.ext.open |= 32;
    g.start(5);
    g.paid = g.total; g.clock = 1.0;
    g.finish("");
    let (a, b) = (ship_wrecker::save_text(&g), ship_wrecker::save_ext(&g));
    assert_eq!(a.split(',').count(), 12);
    let mut h = Game::new();
    ship_wrecker::apply_save(&mut h, &a); ship_wrecker::apply_ext(&mut h, &b);
    assert_eq!(h.save.ext, g.save.ext);
    assert!(h.unlocked(5) && h.save.ext.score_of(5) == 1000 && h.save.ext.more[0].0 == 100);
}

fn seam(g: &Game, a: usize, b: usize) -> usize { (0..g.joints.len()).find(|&k| g.joints[k].alive && (g.joints[k].a, g.joints[k].b) == (a, b) || (g.joints[k].b, g.joints[k].a) == (a, b)).unwrap() }
fn valve(g: &Game, r: Role, n: f32) -> usize { roles(g, r).into_iter().find(|&i| g.parts[i].param[0] == n).unwrap() }
#[test] fn no_single_cut_empties_the_pipes_in_the_shade() {
    // every seam that can be cut on the pipework, with every line joined together: each is either safe or counted, and nothing dries without sun
    let cuts: Vec<usize> = { let g = ship(0); (0..g.joints.len()).filter(|&k| [g.joints[k].a, g.joints[k].b].iter().any(|&i| matches!(g.parts[i].role, Role::ColdLine | Role::ColdValve | Role::ColdVent | Role::TankValve))).collect() };
    let mut counted = 0;
    for k in cuts {
        let mut g = ship(0);
        for n in [1.0, 2.0, 3.0] { set(&mut g, Role::ColdValve, n, true); }
        set(&mut g, Role::TankValve, 2.0, false);
        g.cut_joint(k);
        run(&mut g, 6.0);
        let dry = roles(&g, Role::ColdLine).into_iter().filter(|&i| !g.wet(i)).count();
        assert_eq!(dry, 0, "cutting {} / {} dried pipes in the shade", g.parts[g.joints[k].a].name, g.parts[g.joints[k].b].name);
        counted += slipped(&g, "Cut a pipe with liquid in it") as u32;
    }
    assert!(counted > 12, "only {counted} seams bite");
    let mut g = ship(0);
    let (t, k) = (roles(&g, Role::ColdTank)[0], valve(&g, Role::TankValve, 1.0));
    let j = seam(&g, k, t);
    g.cut_joint(j);
    assert!(slipped(&g, "Cut a pipe with liquid in it") && g.lost > 1.0, "the weld between an open valve and its tank is not a free drain");
}
#[test] fn the_warning_names_the_line_that_will_burst() {
    let mut g = ship(0);
    strip(&mut g, "Low shade panel");
    let (mut first, mut t) = (None, 0.0);
    while !slipped(&g, "Burst a pipe") && t < 60.0 { g.step(); t += DT; if first.is_none() && g.msgs.iter().any(|m| m.0.contains("aft line") && m.0.contains("shut in")) { first = Some(t); } if t < 20.0 { g.msgs.clear(); } }
    assert!(first.unwrap() < 3.0 && t < 40.0, "named at {first:?}, burst at {t}");
    // the words offer only what can still be done
    let mut g = ship(0);
    shut_tanks(&mut g);
    for n in [1.0, 2.0, 3.0] { set(&mut g, Role::ColdValve, n, true); }
    set(&mut g, Role::ColdVent, 1.0, true);
    strip(&mut g, "Low shade panel");
    assert!(wait(&mut g, 60.0, |g| g.cold_alarm() > 800.0));
    assert_eq!(g.cold_worst().unwrap().2, "Open the stern vent or shade it");
    set(&mut g, Role::ColdVent, 2.0, true);
    assert_eq!(g.cold_worst().unwrap().2, "Shade it");
}
#[test] fn bursts_are_stopped_by_steel_and_do_not_stack_past_the_limit() {
    let go = |eye: V3| { let mut g = ship(0); shut_tanks(&mut g); strip(&mut g, "Low shade panel"); let mut low = 100.0f32; for _ in 0..2400 { g.eye = eye; g.vel = ZERO; g.step(); low = low.min(g.suit); } (low, g.slips.iter().filter(|s| s.name == "Burst a pipe").map(|s| s.count).sum::<u32>()) };
    let (under, n) = go(v(1.2, -1.9, -2.0));
    assert!(n >= 3, "{n} bursts counted");
    assert!(under > 97.0, "burst reached the walkway through the deck: {under}");
    let (near, _) = go(v(3.6, 0.8, -1.7));
    assert!((50.0..85.0).contains(&near), "beside the pipe: {near}");
}
#[test] fn a_wet_pipe_earns_nothing() {
    let mut g = ship(0);
    shut_tanks(&mut g);
    let l = one(&g, "Loading line");
    let bay = g.bays[1].pos;
    for k in 0..g.joints.len() { if g.joints[k].a == l || g.joints[k].b == l { g.joints[k].alive = false; } }
    let was = g.parts[l].body;
    let at = g.ppos(l);
    g.rebuild(was, at);
    let b = g.parts[l].body;
    assert!(!g.bodies[b].fixed && g.wet(l));
    g.bodies[b].pos = bay; g.bodies[b].vel = ZERO;
    g.grab = Some((l, ZERO, 1.0));
    let paid = g.paid;
    g.step();
    assert!(!g.parts[l].alive && g.paid == paid && g.lost > 1.0 && slipped(&g, "Sent a pipe with liquid in it"));
}
#[test] fn opening_a_valve_onto_a_dry_pipe_says_so() {
    let mut g = ship(0);
    shut_tanks(&mut g);
    let f = one(&g, "Front line");
    for i in g.section(f).pipes { g.parts[i].content = 0.0; }
    g.msgs.clear();
    let x = valve(&g, Role::TankValve, 1.0);
    g.cold_press(x);
    run(&mut g, 0.2);
    assert!(g.wet(f) && g.msgs.iter().any(|m| m.0.contains("filling a dry pipe")), "{:?}", g.msgs.iter().map(|m| &m.0).collect::<Vec<_>>());
}
#[test] fn a_burst_pipe_leaves_stubs_and_no_fire() {
    let mut g = ship(0);
    shut_tanks(&mut g);
    strip(&mut g, "Low shade panel");
    let mut t = 0.0;
    while !g.parts.iter().any(|p| p.name == "Burst pipe") && t < 60.0 { g.ev.clear(); g.step(); t += DT; }
    assert!(g.ev.iter().any(|e| e.name == "flash") && !g.ev.iter().any(|e| e.name == "boom"), "it burst like fuel");
    let s: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.parts[i].name == "Burst pipe").collect();
    assert!(s.len() >= 2 && s.len() % 2 == 0);
    for &i in &s {
        assert!(g.parts[i].value == 0.0 && g.parts[i].half.len() < 3.0 && !g.wet(i));
        for j in g.joints.iter().filter(|j| j.alive && (j.a == i || j.b == i)) {
            let l = if j.a == i { j.on[0] } else { j.on[1] };
            assert!(l.0 == i && l.1.len() < g.parts[i].half.len() + 0.6, "a clamp is off its stub by {}", l.1.len());
        }
    }
    assert!(s.iter().any(|&i| !g.loose(i)), "no stub stayed in its clamp");
}
#[test] fn many_bursts_at_once_cost_the_suit_no_more_than_the_limit() {
    let mut g = ship(0);
    shut_tanks(&mut g);
    strip(&mut g, "Low shade panel");
    run(&mut g, 2.0);
    let at = v(3.4, 1.6, 0.8);
    for i in roles(&g, Role::ColdLine) { g.parts[i].kpa = BURST - 1.0; }
    for _ in 0..90 { g.eye = at; g.vel = ZERO; g.step(); }
    let n = g.slips.iter().find(|s| s.name == "Burst a pipe").map_or(0, |s| s.count);
    assert!(n >= 3 && (54.9..70.0).contains(&g.suit), "{n} bursts left the suit at {}", g.suit);
}
#[test] fn a_burst_and_a_wet_cut_cost_safety_and_dent_what_is_near() {
    let mut g = ship(0);
    shut_tanks(&mut g);
    strip(&mut g, "Low shade panel");
    let near = { let m = g.ppos(one(&g, "Middle line")); (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.parts[i].role == Role::Plain && (g.ppos(i) - m).len() < 2.0).collect::<Vec<_>>() };
    let was: Vec<f32> = near.iter().map(|&i| g.parts[i].value).collect();
    assert!(!near.is_empty() && wait(&mut g, 60.0, |g| slipped(g, "Burst a pipe")));
    assert_eq!(g.slips.iter().find(|s| s.name == "Burst a pipe").unwrap().cost, 20 * g.slips.iter().find(|s| s.name == "Burst a pipe").unwrap().count);
    run(&mut g, 5.0);
    assert!(near.iter().zip(&was).any(|(&i, &v)| g.parts[i].alive && g.parts[i].value < v - 0.01), "nothing near a burst lost value");
    let mut g = ship(0);
    let (f, x) = (one(&g, "Front line"), valve(&g, Role::ColdValve, 1.0));
    let k = seam(&g, f, x);
    g.cut_joint(k);
    let s = g.slips.iter().find(|s| s.name == "Cut a pipe with liquid in it").expect("a wet cut is free");
    assert_eq!(s.cost, 15 * s.count);
}
#[test] fn a_drained_tank_does_not_fill_the_order() {
    for (load, counts) in [(1.0f32, true), (0.76, true), (0.6, false)] {
        let mut g = ship(0);
        let t = roles(&g, Role::ColdTank)[0];
        g.parts[t].content = load;
        for k in 0..g.joints.len() { if g.joints[k].a == t || g.joints[k].b == t { g.joints[k].alive = false; } }
        let (was, at) = (g.parts[t].body, g.ppos(t));
        g.rebuild(was, at);
        let b = g.parts[t].body;
        g.bodies[b].pos = g.bays[2].pos; g.bodies[b].vel = ZERO;
        g.grab = Some((t, ZERO, 1.0));
        g.step();
        assert!(!g.parts[t].alive, "the bay did not take the tank");
        assert_eq!(g.jobs[0] == 1, counts, "a tank {load} full");
    }
}
#[test] fn an_old_save_that_earned_it_opens_this_ship() {
    for (score, open) in [(699, false), (700, true)] {
        let mut g = Game::new();
        ship_wrecker::apply_save(&mut g, "900,1,0,0,0,0,0,100,80,60,50,90");
        ship_wrecker::apply_ext(&mut g, &format!("1,7,12000,1,3,7,0,2,255,900,900,900,900,{score},31"));
        assert_eq!(g.unlocked(5), open, "{score} on Winter Assembly");
    }
}
#[test] fn the_lamps_on_a_pipe_show_its_pressure() {
    let mut g = ship(0);
    let f = one(&g, "Front line");
    let mut d = ship_wrecker::render::Frame { ents: vec![], cuts: vec![], lamps: vec![] };
    let mut row = |g: &Game| { d.draw(g); let w = d.ents.len() / (g.joints.len() * 2 + g.parts.len()); let at = (g.joints.len() * 2 + f) * w; (d.ents[at + 25], d.ents[at + 36]) };
    let (rest, full) = row(&g);
    g.parts[f].kpa = BURST * 0.75; g.parts[f].content = 0.4;
    let (high, less) = row(&g);
    assert!((rest - REST / BURST).abs() < 1e-3 && full == 1.0 && (high - 0.75).abs() < 1e-3 && (less - 0.4).abs() < 1e-3, "{rest} {full} {high} {less}");
}
#[test] fn every_part_has_one_line_and_every_sound_a_file() {
    let (words, sound, files) = (include_str!("../web/src/parts.js"), include_str!("../web/src/audio.js"), include_str!("../web/audio/manifest.json"));
    let table = &words[..words.find("const MAP").unwrap()];
    let keys: Vec<&str> = table.lines().filter_map(|l| l.trim_start().strip_prefix('\'')?.split_once("': ").map(|k| k.0)).flat_map(|k| k.split('|')).collect();
    for (i, k) in keys.iter().enumerate() { assert!(!keys[..i].contains(k), "{k} is in the list twice"); }
    for s in 0..SHIPS.len() { let mut g = Game::new(); g.save.ext.open = 63; g.start(s); for p in &g.parts { assert!(keys.contains(&p.name), "{} has no words", p.name); } }
    assert!(keys.contains(&"Burst pipe"));
    // the names in the table that turns events into sounds
    let from = sound.find("  boom: ").unwrap();
    let map = &sound[from..from + sound[from..].find("\n};").unwrap()];
    let mut n = 0;
    for l in map.lines().filter(|l| l.starts_with("  flash:") || l.starts_with("  creak:") || l.starts_with("  burst:") || l.starts_with("  leak:")) {
        for w in l.split('\'').skip(1).step_by(2) { n += 1; assert!(files.contains(&format!("\"{w}_1\"")) || files.contains(&format!("{w}_1.ogg")), "no file for {w}"); }
    }
    assert!(n >= 5, "read only {n} sound names");
    for w in ["boiloff", "simmer"] { assert!(sound.contains(&format!("'{w}'")) && files.contains(&format!("{w}.ogg")), "{w}"); }
}
#[test] fn pipes_dry_in_order_from_a_vent() {
    // everything joined and both vents open: the same panels, taken in two orders
    let go = |order: &[usize]| {
        let mut g = ship(0);
        shut_tanks(&mut g);
        for n in [1.0, 2.0] { set(&mut g, Role::ColdValve, n, true); set(&mut g, Role::ColdVent, n, true); }
        let l = named(&g, "Low shade panel");
        let (mut top, mut said) = (vec![], false);
        for &k in order {
            gone(&mut g, &[l[k]]);
            let mut t = 0.0f32;
            for _ in 0..1800 { g.step(); t = t.max(g.cold_alarm()); }
            said |= g.msgs.iter().any(|m| m.0.contains("behind a full pipe") && m.0.contains("dry the front line first"));
            top.push(if slipped(&g, "Burst a pipe") { 9999.0 } else { t });
        }
        (top, said)
    };
    let (good, quiet) = go(&[0, 1, 2, 3]);
    let (bad, told) = go(&[2, 0]);
    println!("ORDER {good:?} {bad:?}");
    assert!(good.iter().all(|&t| t < 1000.0) && !quiet, "from the bow back: {good:?}");
    assert!(bad[0] > good[0] + 700.0 && told, "the far line first: {bad:?}, told {told}");
}
#[test] fn one_warning_names_the_pipe_that_bursts_and_is_not_repeated() {
    let mut g = ship(0);
    shut_tanks(&mut g);
    let two = named(&g, "Low shade panel")[1..3].to_vec();
    gone(&mut g, &two);
    let (mut said, mut t) = (vec![], 0.0);
    while t < 90.0 { g.step(); t += DT; said.extend(std::mem::take(&mut g.msgs).into_iter().map(|m| m.0)); }
    let burst: Vec<&String> = said.iter().filter(|m| m.contains(" burst. ")).collect();
    assert!(!burst.is_empty());
    for b in burst { let n = b.strip_prefix("The ").unwrap().split(" burst").next().unwrap(); assert!(said.iter().any(|m| m.contains(&format!("on the {n} and it is shut in"))), "no warning named the {n}: {said:?}"); }
    for m in said.iter().filter(|m| m.contains("shut in.")) { assert!(said.iter().filter(|q| *q == m).count() <= 2, "said too often: {m}"); }
}
#[test] fn a_room_with_a_hole_does_not_fill() {
    let mut g = ship(0);
    let r = g.rooms.iter().position(|r| r.name == "pump room").unwrap();
    g.rooms[r].p = 0.0;
    let i = (0..g.parts.len()).find(|&i| g.parts[i].alive && g.parts[i].name == "Side plate" && g.parts[i].rooms.contains(&(r as u8))).unwrap();
    for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i) { g.cut_joint(k); } }
    run(&mut g, 1.0);
    g.msgs.clear();
    g.cold_cut(ZERO, (300.0, Some(r)));
    assert!(g.rooms[r].p < 0.3 && !g.msgs.iter().any(|m| m.0.contains("filling")), "{} {:?}", g.rooms[r].p, g.msgs);
}
#[test] fn the_advice_names_a_valve_that_leads_out() {
    let mut g = ship(0);
    shut_tanks(&mut g);
    set(&mut g, Role::ColdVent, 1.0, true);
    strip(&mut g, "Low shade panel");
    run(&mut g, 2.0);
    let m = g.msgs.iter().find(|m| m.0.contains("on the middle line")).expect("no warning");
    assert!(m.0.contains("Open the valve between the front and middle lines or shade it"), "{}", m.0);
}
