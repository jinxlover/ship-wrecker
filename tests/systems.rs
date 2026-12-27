//! Air, fuel, power, the ember, and saves.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*, *};

fn gas(g: &Game) -> f32 { g.rooms.iter().map(|r| r.p * r.vol()).sum() }
/// Run on with the player parked out of the way.
fn run(g: &mut Game, secs: f32) { for _ in 0..(secs * 60.0) as usize { g.eye = v(0.0, 70.0, 0.0); g.vel = ZERO; g.step(); } }

// ---- air ----
#[test] fn sealed_rooms_hold_and_a_valve_empties_one_over_time() {
    let mut g = fresh(1, 0);
    let p0: Vec<f32> = g.rooms.iter().map(|r| r.p).collect();
    assert!(p0.iter().filter(|&&p| p > 0.9).count() >= 2);
    run(&mut g, 5.0);
    assert!(g.rooms.iter().zip(&p0).all(|(r, p)| (r.p - p).abs() < 0.01), "a room leaks by itself");
    let k = roles(&g, Role::AirValve)[0];
    let r = g.parts[k].rooms[0] as usize;
    use_part(&mut g, k);
    run(&mut g, 0.5);
    let half = g.rooms[r].p;
    assert!(half > 0.4 && half < 0.95, "vents too fast or not at all: {half}");
    run(&mut g, 8.0);
    assert_eq!(g.rooms[r].p, 0.0);
    assert!(g.suit > 99.0);
}
#[test] fn a_door_evens_out_two_rooms_and_keeps_the_gas() {
    for s in [1, 3, 4] {
        let mut g = fresh(s, 0);
        let Some(d) = roles(&g, Role::Door).into_iter().find(|&d| g.parts[d].rooms.iter().all(|&r| r != NOROOM)) else { continue };
        let (a, b) = (g.parts[d].rooms[0] as usize, g.parts[d].rooms[1] as usize);
        g.rooms[a].p = 1.0; g.rooms[b].p = 0.0;
        let others: Vec<usize> = roles(&g, Role::Door).into_iter().filter(|&x| x != d).collect();
        for x in others { g.parts[x].on = false; g.parts[x].open = 0.0; }
        let was = gas(&g);
        g.parts[d].on = true;
        run(&mut g, 6.0);
        assert!((g.rooms[a].p - g.rooms[b].p).abs() < 0.03, "{}: {} against {}", SHIPS[s].name, g.rooms[a].p, g.rooms[b].p);
        assert!((gas(&g) - was).abs() < was * 0.03, "{}: {was} became {}", SHIPS[s].name, gas(&g));
    }
}
#[test] fn cutting_a_full_room_bursts_and_an_empty_one_does_not() {
    for full in [true, false] {
        let mut g = fresh(1, 0);
        for r in &mut g.rooms { r.p = full as i32 as f32; }
        let i = (0..g.parts.len()).find(|&i| Game::seals(&g.parts[i]) && g.parts[i].rooms[1] == NOROOM && !matches!(g.parts[i].role, Role::Door | Role::AirValve) && g.parts[i].half.z > 0.6).unwrap();
        let ks: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].a == i || g.joints[k].b == i).collect();
        g.eye = g.ppos(i) + (g.ppos(i) - g.rooms[g.parts[i].rooms[0] as usize].mid()).norm() * 3.0;
        for k in ks { g.cut_joint(k); }
        let said = g.msgs.iter().any(|m| m.0.contains("blew out") && m.0.contains("Vent it first"));
        assert_eq!((said, g.suit < 80.0, g.ev.iter().any(|e| e.name == "burst")), (full, full, full));
        for _ in 0..240 { g.step(); }
        assert!(g.rooms[g.parts[i].rooms[0] as usize].p < 0.05, "still {}", g.rooms[g.parts[i].rooms[0] as usize].p);
    }
}
#[test] fn a_leak_pulls_the_player_towards_it() {
    let mut g = fresh(1, 0);
    let r = (0..g.rooms.len()).max_by(|&a, &b| g.rooms[a].vol().total_cmp(&g.rooms[b].vol())).unwrap();
    g.eye = g.rooms[r].mid();
    g.rooms[r].p = 1.0;
    let at = g.eye + v(0.0, 1.6, 0.0);
    g.leaks.push(systems::Leak { room: r as u8, to: NOROOM, pos: at, area: 1.0 });
    for _ in 0..12 { g.step(); }
    assert!(g.vel.y > 0.3, "{:?}", g.vel);
}
// ---- fuel ----
#[test] fn a_live_line_burns_to_the_tank_but_leaves_time_to_shut_a_valve() {
    for shut in [false, true] {
        let mut g = fresh(2, 0);
        let k = (0..g.joints.len()).filter(|&k| g.joints[k].line == Line::Fuel && [g.joints[k].a, g.joints[k].b].iter().all(|&i| g.parts[i].role == Role::FuelLine && g.volatile(i)))
            .max_by(|&a, &b| { let d = |k: usize| roles(&g, Role::Tank).iter().map(|&t| (g.ppos(t) - g.jpos(k)).len()).fold(99.0, f32::min); d(a).total_cmp(&d(b)) }).expect("no seam between full lines");
        let tanks = roles(&g, Role::Tank).len();
        g.eye = v(0.0, 70.0, 0.0);
        g.cut_joint(k);
        assert!(!g.fires.is_empty(), "nothing caught");
        run(&mut g, 1.0);
        assert_eq!(roles(&g, Role::Tank).len(), tanks, "no time to react");
        if shut { for i in roles(&g, Role::FuelValve) { g.parts[i].on = false; } g.nets(); }
        run(&mut g, 40.0);
        assert!(g.fires.is_empty(), "still burning");
        let now = roles(&g, Role::Tank).len();
        assert!(if shut { now == tanks } else { now < tanks }, "shut {shut}: {tanks} tanks became {now}");
    }
}
#[test] fn purging_needs_the_valves_shut_and_then_makes_lines_safe() {
    let mut g = fresh(2, 0);
    let p = roles(&g, Role::Purge)[0];
    use_part(&mut g, p);
    assert!(g.purge <= 0.0 && g.msgs.iter().any(|m| m.0.contains("Close every red valve")), "{:?}", g.msgs);
    for i in roles(&g, Role::FuelValve) { use_part(&mut g, i); }
    use_part(&mut g, p);
    run(&mut g, 4.0);
    assert!(!g.parts.iter().any(|p| p.role == Role::FuelLine && p.content > 0.05));
    let ks: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].line == Line::Fuel).collect();
    for k in ks { if g.joints[k].alive { g.cut_joint(k); } }
    assert!(g.fires.is_empty());
}
// ---- power ----
#[test] fn live_cables_shock_and_dead_ones_do_not() {
    for safe in [false, true] {
        let mut g = fresh(3, 0);
        if safe { for i in roles(&g, Role::Breaker) { g.parts[i].on = false; } g.nets(); }
        let k = (0..g.joints.len()).find(|&k| g.joints[k].line == Line::Power && [g.joints[k].a, g.joints[k].b].iter().all(|&i| g.parts[i].role == Role::Wire)).unwrap();
        g.eye = g.jpos(k) + v(0.0, 2.0, 0.0);
        g.cut_joint(k);
        assert_eq!(g.suit < 90.0, !safe);
        assert_eq!(g.arcs.is_empty(), safe);
        for i in roles(&g, Role::Breaker) { g.parts[i].on = false; }
        g.nets();
        run(&mut g, 0.1);
        assert!(g.arcs.is_empty(), "still arcing with the breaker open");
    }
}
#[test] fn coils_warn_before_they_strike() {
    let mut g = fresh(3, 0);
    let c = roles(&g, Role::Coil)[0];
    let (mut warned, mut struck) = (0.0, 0.0);
    for _ in 0..600 {
        g.eye = g.ppos(c) + v(0.0, 1.5, 0.0); g.vel = ZERO; g.ev.clear(); g.step();
        if warned == 0.0 && g.ev.iter().any(|e| e.name == "charge") { warned = g.time; }
        if g.suit < 100.0 { struck = g.time; break; }
    }
    assert!(warned > 0.0 && struck - warned > 0.9, "warned {warned}, struck {struck}");
}
#[test] fn an_isolated_coil_stays_dangerous_until_it_drains() {
    let coil_seam = |g: &Game| (0..g.joints.len()).find(|&k| g.joints[k].alive && g.joints[k].line != Line::Power && [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Coil)).unwrap();
    for (wait, bites) in [(2.0, true), (systems::DRAIN + 1.0, false)] {
        let mut g = fresh(3, 0);
        for i in roles(&g, Role::Breaker) { use_part(&mut g, i); }
        assert!(g.msgs.iter().any(|m| m.0.contains("still hold charge")), "{:?}", g.msgs);
        run(&mut g, wait);
        let k = coil_seam(&g);
        g.suit = 100.0; g.eye = g.jpos(k) + v(0.0, 2.0, 0.0);
        g.cut_joint(k);
        assert_eq!(g.suit < 95.0, bites, "after {wait} s: suit {}", g.suit);
        assert_eq!(g.slips.iter().any(|s| s.name == "Cut a charged coil"), bites);
    }
}
// ---- a circuit fed from both ends (Patient Lantern) ----
fn named(g: &Game, n: &str) -> usize { g.parts.iter().position(|p| p.name == n).unwrap_or_else(|| panic!("no {n}")) }
fn flash(g: &Game, e: V3) -> bool { roles(g, Role::Coil).iter().any(|&c| (g.ppos(c) - e).len() < 3.0 + g.parts[c].radius * 0.6) }
#[test] fn one_breaker_of_two_changes_nothing_and_says_so() {
    for (first, second) in [("Workshop breaker", "Bow breaker"), ("Bow breaker", "Workshop breaker")] {
        let mut g = fresh(5, 0);
        assert_eq!(g.breakers(), [2, 2]);
        unbar(&mut g);
        let (a, b) = (named(&g, first), named(&g, second));
        g.msgs.clear();
        use_part(&mut g, a);
        assert!(g.msgs.iter().any(|m| m.0.contains("other end") && m.0.contains("still closed: 1")), "{first}: {:?}", g.msgs);
        assert!(!g.msgs.iter().any(|m| m.0.contains("Supply off")));
        run(&mut g, systems::DRAIN + 1.0);
        for c in roles(&g, Role::Coil) { assert!(g.powered(c) && g.charge(c) > 0.99, "a coil went flat with one breaker closed"); }
        // the cable at the open breaker is fed from the far end, so it still bites
        let k = (0..g.joints.len()).find(|&k| g.joints[k].line == Line::Power && { let o = [g.joints[k].a, g.joints[k].b]; o.contains(&a) && o.iter().any(|&i| g.parts[i].role == Role::Wire) }).unwrap();
        assert!(g.live_seam(k), "{first}: the back feed is not live");
        g.suit = 100.0; g.eye = g.jpos(k) + v(0.0, 2.0, 0.0);
        let c = g.cut_state(k); let at = g.jpos(k); g.seam_cut(k, at, c);
        assert!(g.suit < 95.0, "{first}: no shock from the back feed");
        // both open: the circuit is dead at once and flat after the wait
        let mut g = fresh(5, 0);
        unbar(&mut g);
        use_part(&mut g, a); use_part(&mut g, b);
        assert!(g.msgs.iter().any(|m| m.0.contains("still hold charge")), "{:?}", g.msgs);
        assert!((0..g.joints.len()).all(|k| !g.live_seam(k) || g.sealed[g.joints[k].a]));
        run(&mut g, systems::DRAIN + 1.0);
        for c in roles(&g, Role::Coil) { assert!(g.charge(c) < 0.05 || g.sealed[c]); }
    }
}
#[test] fn both_breakers_can_be_thrown_clear_of_the_flash() {
    let mut g = fresh(5, 0);
    let bow = named(&g, "Bow breaker");
    // the bar comes first: nobody outside can see the bow breaker while the hatch is shut
    let seen = |g: &Game, i: usize, inside: bool| { let t = g.ppos(i); let mut r = Rng(9); (0..30000).filter_map(|_| { let d = r.dir(); let e = t + d * r.r(1.0, 6.0); (g.cast(e, -d, 20.0, false).hit == Hit::Part(i) && sdf(g, e) > 0.55 && g.room_at(e).is_some() == inside).then_some(e) }).collect::<Vec<_>>() };
    assert!(seen(&g, bow, false).is_empty(), "the bow breaker can be thrown with the hatch still barred");
    unbar(&mut g);
    for n in ["Workshop breaker", "Bow breaker"] {
        let all = seen(&g, named(&g, n), true);
        let safe = all.iter().filter(|&&e| !flash(&g, e)).count();
        assert!(safe > 60, "{n}: only {safe} of {} places to stand are clear of the flash", all.len());
    }
}
#[test] fn the_storm_bar_springs_away_from_the_ship_and_frees_the_hatch() {
    let mut g = fresh(5, 0);
    let (bar, hatch) = (named(&g, "Storm bar"), named(&g, "Bow hatch"));
    unbar(&mut g);
    assert!(g.ppos(bar).x > 3.0, "the bar went nowhere: {:?}", g.ppos(bar));
    assert!(!g.bodies[g.parts[hatch].body].fixed, "the hatch is still held");
    assert!(g.slips.is_empty(), "{:?}", g.slips.iter().map(|s| s.name).collect::<Vec<_>>());
}
/// The latch at the fore end of the storm bar.
fn fore_latch(g: &Game) -> usize { let b = named(g, "Storm bar"); (0..g.joints.len()).filter(|&k| (g.joints[k].a == b || g.joints[k].b == b) && g.joints[k].kind == Kind::Latch).min_by(|&a, &b| g.jpos(a).z.total_cmp(&g.jpos(b).z)).unwrap() }
#[test] fn the_bar_can_only_be_freed_from_inside_the_porch() {
    let g = fresh(5, 0);
    let (k, bar) = (fore_latch(&g), named(&g, "Storm bar"));
    let (t, at) = (g.jpos(k), g.ppos(bar));
    let mut r = Rng(4);
    let (mut out, mut inside, mut good) = (0, 0, 0);
    for _ in 0..200000 {
        let d = r.dir(); let e = t + d * r.r(0.8, LASER_RANGE);
        if g.cast(e, -d, 20.0, false).hit != Hit::Joint(k) || sdf(&g, e) < 0.45 { continue; }
        if e.x > 4.6 || e.z > -13.1 || e.y.abs() > 1.6 { out += 1; continue; }
        inside += 1;
        let l = e - at;
        if !flash(&g, e) && (l.len() > 4.0 || l.norm().dot(X) < 0.6) { good += 1; }
    }
    println!("latch {t:?}: outside {out}, inside {inside}, clear of flash and spring {good}");
    assert!(out == 0, "{out} places outside can shoot the fore latch");
    assert!(good > 100 && good < inside, "{good} of {inside} places in the porch are safe");
}
#[test] fn the_hatch_pops_clear_of_the_doorway() {
    // whichever seam goes last
    for order in [[0usize, 1, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
        let mut g = fresh(5, 0);
        let bar = named(&g, "Storm bar");
        let ks: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].a == bar || g.joints[k].b == bar).collect();
        g.eye = v(0.0, 60.0, 0.0);
        let was = g.ppos(named(&g, "Bow hatch"));
        for o in order { g.cut_joint(ks[o]); }
        run(&mut g, 4.0);
        let h = g.ppos(named(&g, "Bow hatch"));
        assert!((h - was).len() > 0.6 && h.x > was.x + 0.4, "{order:?}: the hatch is still in its frame, moved {:?}", h - was);
    }
}
// ---- loaded steel ----
#[test] fn a_loaded_beam_springs_out_and_hits_only_who_stands_in_front() {
    for (s, name) in [(0, "Crane leg"), (1, "Wing spar"), (2, "Truss brace"), (3, "Ring section"), (4, "Side stringer"), (5, "Launch rail"), (5, "Crane stay"), (5, "Storm bar")] {
        for front in [true, false] {
            let mut g = fresh(s, 0);
            let i = g.parts.iter().position(|p| p.name == name).unwrap();
            assert!(g.parts[i].load);
            let ks: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].a == i || g.joints[k].b == i).collect();
            for &k in &ks { let (a, b) = (g.joints[k].a, g.joints[k].b); let o = if a == i { b } else { a }; if g.parts[o].role == Role::Coil || g.parts[o].role == Role::Wire { g.parts[o].content = 0.0; } }
            for b in roles(&g, Role::Breaker) { g.parts[b].on = false; }
            g.nets();
            let at = g.ppos(i);
            let out = v(at.x, at.y, 0.0).norm();
            g.eye = at + out * if front { 2.5 } else { -2.5 };
            g.slips.clear();
            for k in ks { if g.joints[k].alive { g.cut_joint(k); } }
            let b = g.parts[i].body;
            assert!(!g.bodies[b].fixed && g.bodies[b].vel.dot(out) > 0.5, "{name} did not spring out");
            assert!(!g.parts[i].load, "{name} is still under load");
            assert_eq!(g.slips.iter().any(|s| s.name == "Stood in front of a loaded beam"), front, "{name}, in front: {front}");
        }
    }
}
// ---- suit and kit ----
#[test] fn suit_damage_lasts_and_time_alone_never_ends_a_shift() {
    let mut g = fresh(1, 0);
    g.hit(30.0, "test");
    let suit = g.suit;
    run(&mut g, 600.0);
    assert!(g.phase == Phase::Play && g.suit == suit && suit < 100.0);
}
#[test] fn the_service_kit_makes_a_ship_safe_sooner() {
    let secs = |level: u8, s: usize, role: Role, done: fn(&Game) -> bool| {
        let mut g = fresh(s, level);
        for i in roles(&g, role) { use_part(&mut g, i); }
        let mut n = 0; while !done(&g) && n < 6000 { run(&mut g, 0.05); n += 1; } n
    };
    for level in 0..5 {
        let mut g = fresh(2, level);
        for i in roles(&g, Role::FuelValve) { use_part(&mut g, i); }
        let p = roles(&g, Role::Purge)[0]; use_part(&mut g, p);
        while g.purge > 0.0 { run(&mut g, 0.05); }
        assert!(!g.parts.iter().any(|p| p.role == Role::FuelLine && p.content > 0.05), "level {level} says purged with fuel in the lines");
    }
    let empty = |g: &Game| g.rooms.iter().all(|r| r.p <= 0.0); let drained = |g: &Game| (0..g.parts.len()).all(|i| g.charge(i) <= 0.0);
    assert!(secs(4, 1, Role::AirValve, empty) * 2 < secs(0, 1, Role::AirValve, empty));
    assert!(secs(4, 3, Role::Breaker, drained) * 2 < secs(0, 3, Role::Breaker, drained));
}
// ---- the ember ----
fn latches(g: &Game) -> Vec<usize> { (0..g.joints.len()).filter(|&k| g.joints[k].alive && [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Ember)).collect() }
#[test] fn the_ember_comes_out_in_stages() {
    let mut g = fresh(4, 0);
    assert_eq!(g.procedure().unwrap()[0], 0);
    for i in roles(&g, Role::Feed) { use_part(&mut g, i); }
    assert_eq!(g.procedure().unwrap()[0], 1);
    for i in roles(&g, Role::Coolant) { use_part(&mut g, i); }
    run(&mut g, 13.0);
    assert_eq!(g.procedure().unwrap()[1], 1, "never cooled: {}", g.core);
    assert!(g.core < 0.05);
    for k in latches(&g) { if g.joints[k].alive { g.cut_joint(k); } }
    assert!(g.core_loose && g.suit > 99.0);
    run(&mut g, 60.0);
    assert!(g.core > 0.3 && g.core < 0.95, "a cooled ember should leave over a minute: {}", g.core);
    let e = roles(&g, Role::Ember)[0];
    g.eye = g.ppos(e) + v(0.0, 30.0, 0.0);
    run(&mut g, 90.0);
    assert!(roles(&g, Role::Ember).is_empty(), "it never burned out");
}
#[test] fn rushing_the_ember_hurts_but_can_be_put_right() {
    let mut g = fresh(4, 0);
    let l = latches(&g);
    g.eye = g.jpos(l[0]) + v(0.0, 2.0, 0.0);
    g.cut_joint(l[0]);
    assert!(g.suit < 95.0 && g.suit > 50.0, "{}", g.suit);
    assert!(g.msgs.iter().any(|m| m.0.contains("Shut the feed")));
    let hot = g.core;
    for i in roles(&g, Role::Feed) { g.parts[i].on = false; }
    g.coolant = 12.0;
    run(&mut g, 13.0);
    assert!(g.core < hot * 0.4 && g.procedure().unwrap()[1] == 1);
}
// ---- saves ----
#[test] fn old_saves_load_and_come_back_the_same() {
    let mut g = Game::new();
    for s in ["1234,1,2,3,4,0,1,95,80,50,12,0", "0,0,0,0,0,0,0,0,0,0,0,0", "9999999,4,4,4,4,4,4,100,100,100,100,100"] { apply_save(&mut g, s); assert_eq!(save_text(&g), s); }
    for s in ["", "junk", "1,2,3", "1,2,3,4,5,6,7,8,9,10,11,12,13", "-5,a"] { let was = save_text(&g); apply_save(&mut g, s); assert_eq!(save_text(&g), was, "{s:?} changed the save"); }
    apply_save(&mut g, "99999999,9,9,9,9,9,9,200,200,0,0,0");
    assert_eq!(save_text(&g), "9999999,4,4,4,4,4,4,100,100,0,0,0");
    let e = "1,7,12000,1,3,7,0,2,5,900,0,1000,0,12,3";
    apply_ext(&mut g, e);
    assert_eq!(save_ext(&g), e);
    apply_ext(&mut g, "nonsense");
    assert_eq!(save_ext(&g), e);
}
#[test] fn the_sixth_ship_saves_without_touching_older_saves() {
    // a full save from the five-ship game, loaded and written back: the same text, and Winter's score opens the new ship
    let old = "1,40,90000,7,7,7,7,7,255,1000,900,800,700,699,30";
    let mut g = Game::new();
    apply_ext(&mut g, old);
    assert_eq!(save_ext(&g), old);
    assert!(!g.unlocked(5));
    apply_ext(&mut g, "1,40,90000,7,7,7,7,7,255,1000,900,800,700,700,30");
    assert!(g.unlocked(5), "a Winter score made before this ship existed should open it");
    // a shift on the new ship comes back after a reload, and the twelve old numbers do not move
    let mut g = fresh(5, 4);
    let was = save_text(&g);
    g.paid = g.total; g.save.ext.orders[5] = 5; g.finish("");
    let (a, b) = (save_text(&g), save_ext(&g));
    assert_eq!((a.split(',').count(), was.split(',').count()), (12, 12));
    assert_eq!(a.split(',').skip(7).collect::<Vec<_>>(), was.split(',').skip(7).collect::<Vec<_>>());
    let mut h = Game::new();
    apply_save(&mut h, &a); apply_ext(&mut h, &b);
    assert_eq!((h.save.best[5], h.save.ext.score[5], h.save.ext.orders[5] & 5), (100, g.save.ext.score[5], 5));
    assert!(h.save.ext.score[5] > 500 && save_ext(&h) == b);
    // and a player who had stripped Winter Assembly before shifts were scored gets in too
    let mut g = Game::new();
    apply_save(&mut g, "0,0,0,0,0,0,0,100,100,100,100,100"); apply_ext(&mut g, "1,40,90000,7,7,7,7,7,255");
    assert!(g.unlocked(5));
}
#[test] fn a_cut_stern_light_keeps_arcing_and_says_why() {
    let mut g = fresh(5, 0);
    make_safe(&mut g);
    let bat = named(&g, "Stern battery");
    let k = (0..g.joints.len()).find(|&k| g.joints[k].line == Line::Power && (g.joints[k].a == bat || g.joints[k].b == bat)).unwrap();
    let at = g.jpos(k);
    g.eye = v(0.0, 70.0, 0.0); g.cut_joint(k);
    run(&mut g, 20.0);
    assert_eq!(g.arcs.len(), 1, "the live end went quiet on its own");
    g.eye = at + v(0.0, 0.8, 0.0); g.vel = ZERO; g.suit = 1.0;
    for _ in 0..30 { g.eye = at + v(0.0, 0.8, 0.0); g.step(); }
    assert!(g.phase == Phase::Done && g.why.contains("No breaker"), "{}", g.why);
}
#[test] fn the_prompt_names_which_breaker() {
    for (s, n, want) in [(5usize, "Bow breaker", "Open the bow breaker"), (5, "Workshop breaker", "Open the workshop breaker"), (3, "Breaker", "Open the breaker")] {
        let mut g = fresh(s, 0);
        let i = named(&g, n);
        let t = g.ppos(i);
        g.eye = vantage(&g, t, Hit::Part(i), 5).unwrap(); g.vel = ZERO; aim_at(&mut g, t); g.step();
        assert_eq!(g.usable().map(|u| u.1).as_deref(), Some(want));
    }
}
#[test] fn ships_unlock_upgrades_cost_and_failure_costs() {
    let mut g = Game::new();
    assert!(g.unlocked(0) && !g.unlocked(1));
    // a ship opens on the score of the one before it, and stays open
    for s in 0..OPENS.len() {
        for (over, opens) in [(-0.02, false), (0.02, true)] {
            let mut g = fresh(s, 0);
            g.save.ext.open = 1 << s; g.clock = 9e4;
            // full salvage and no speed: safety alone makes up the rest
            let need = OPENS[s] as f32 / 1000.0 + over;
            g.paid = g.total * need / 0.75;
            g.finish("");
            assert_eq!(g.unlocked(s + 1), opens, "ship {s}, {:?}", g.score());
            assert!(!(s + 2..SHIPS.len()).any(|i| g.unlocked(i)));
            g.start(s); g.finish("");
            assert_eq!(g.unlocked(s + 1), opens, "a bad shift closed a ship");
        }
    }
    // saves from when half of a ship opened the next keep what they had, and new ones do not gain any
    apply_save(&mut g, "0,0,0,0,0,0,0,60,49,50,0,0");
    assert_eq!([1, 2, 3, 4].map(|i| g.unlocked(i)), [true, false, true, false]);
    apply_ext(&mut g, "1,7,12000,1,3,7,0,2,5,400,0,0,0,0,0");
    assert_eq!([1, 2, 3, 4].map(|i| g.unlocked(i)), [false; 4]);
    g.save.money = 259; assert!(!g.buy(0));
    g.save.money = 260; assert!(g.buy(0) && g.save.money == 0 && g.save.up[0] == 1);
    for u in 0..6 { for l in 0..4 { g.save.money = COSTS[u][l]; g.save.up[u] = l as u8; assert!(g.buy(u) && g.save.money == 0); } g.save.money = 9_999_999; assert!(!g.buy(u)); }
    let mut g = fresh(0, 0);
    g.save.money = 1000; g.paid = 400.0; g.why = "test";
    g.hit(500.0, "The suit failed.");
    g.step();
    assert!(g.phase == Phase::Done && g.fee == 60 && g.save.money == 940 && g.towed.contains("suit") && g.score() == [0; 3], "{} {}", g.fee, g.towed);
}

/// One wide shot through several live seams is one shock, not one for each.
#[test] fn one_shot_is_one_shock() {
    let mut worst = 0.0f32;
    for s in [3usize, 4, 5] {
        for k in 0..Game::new().joints.len().max(200) {
            let mut g = fresh(s, 4);
            if k >= g.joints.len() || g.joints[k].line != Line::Power { continue; }
            let at = g.jpos(k);
            g.eye = at + v(0.0, 2.0, 0.0);
            let live: Vec<usize> = (0..g.joints.len()).filter(|&j| g.joints[j].line == Line::Power).collect();
            let was = g.suit;
            for j in live { let b = g.cut_state(j); g.seam_cut(j, at, b); }
            worst = worst.max(was - g.suit);
            break;
        }
    }
    assert!(worst > 5.0 && worst < 27.0, "took {worst}");
}
#[test] fn the_warning_before_a_spring_is_right() {
    // shoot a third of every loaded part's seams in turn: the warning must come exactly when the part springs
    let (mut warned, mut quiet) = (0, 0);
    for s in 0..SHIPS.len() {
        let n = fresh(s, 0).parts.len();
        for i in 0..n {
            let mut g = fresh(s, 0);
            if !g.parts[i].load { continue; }
            g.eye = v(0.0, 90.0, 0.0);
            for k in 0..g.joints.len() {
                if !g.joints[k].alive || (g.joints[k].a != i && g.joints[k].b != i) { continue; }
                let said = g.springs(&[k]).is_some();
                let loads = |g: &Game| g.parts.iter().filter(|p| p.alive && p.load).count();
                let was = loads(&g);
                g.cut_joint(k);
                assert_eq!(said, loads(&g) < was, "{}: {} seam {k}", SHIPS[s].name, g.parts[i].name);
                if said { warned += 1; } else { quiet += 1; }
            }
        }
    }
    assert!(warned > 20 && quiet > 40, "{warned} {quiet}");
}

// ---- the stern light: a live coil with no breaker ----
#[test] fn the_stern_light_cannot_be_switched_off_but_moves_whole() {
    let mut g = fresh(5, 0);
    let bat = named(&g, "Stern battery");
    let k = (0..g.joints.len()).find(|&k| g.joints[k].line == Line::Power && (g.joints[k].a == bat || g.joints[k].b == bat)).unwrap();
    let coil = if g.joints[k].a == bat { g.joints[k].b } else { g.joints[k].a };
    make_safe(&mut g);
    run(&mut g, systems::DRAIN + 2.0);
    assert!(g.powered(coil) && g.charge(coil) > 0.99, "the stern light went out");
    assert!(g.msgs.iter().any(|m| m.0.contains("Coils drained. Safe to cut")), "the deck lamps never read as safe");
    g.slips.clear(); g.suit = 100.0;
    // its mounts are harmless, and it stays live once free
    let mounts: Vec<usize> = (0..g.joints.len()).filter(|&n| n != k && g.joints[n].alive && [g.joints[n].a, g.joints[n].b].iter().any(|&i| i == bat || i == coil)).collect();
    for n in mounts { g.cut_joint(n); }
    run(&mut g, 1.0);
    assert!(g.slips.is_empty() && g.loose(bat) && g.parts[bat].body == g.parts[coil].body && g.powered(coil));
    assert_eq!((g.parts[bat].bay, g.parts[coil].bay), (Bay::Workshop, Bay::Workshop), "it could not be delivered whole");
    // taking it apart is what hurts, and the message says why
    g.suit = 100.0; g.msgs.clear(); g.eye = g.jpos(k) + v(0.0, 3.0, 0.0);
    g.cut_joint(k);
    assert!(g.suit < 95.0 && g.slips.iter().any(|s| s.name == "Cut live power"));
    assert!(g.msgs.iter().any(|m| m.0.contains("no breaker") && m.0.contains("whole")) && !g.msgs.iter().any(|m| m.0.contains("every breaker")), "{:?}", g.msgs);
}
#[test] fn taking_one_plate_off_the_bow_house_does_not_reach_the_breaker() {
    let base = fresh(5, 0);
    let bow = named(&base, "Bow breaker");
    let ring: Vec<usize> = (0..base.parts.len()).filter(|&i| { let p = &base.parts[i]; let n = base.rooms.iter().position(|r| r.name == "bow house").unwrap() as u8; p.rooms.contains(&n) && p.name != "Bow hatch" }).collect();
    assert!(ring.len() > 7);
    let mut bad = vec![];
    for i in ring {
        let mut g = fresh(5, 0);
        let n = (0..g.joints.len()).filter(|&k| g.joints[k].a == i || g.joints[k].b == i).count();
        g.parts[i].alive = false;
        g.step();
        let t = g.ppos(bow); let mut r = Rng(9);
        let seen = (0..60000).filter(|_| { let d = r.dir(); let e = t + d * r.r(1.0, 6.0); g.cast(e, -d, 20.0, false).hit == Hit::Part(bow) && sdf(&g, e) > 0.45 && g.room_at(e).is_none() && !flash(&g, e) }).count();
        println!("{} ({:.1} {:.1}): {n} seams, {seen} safe places outside", g.parts[i].name, g.parts[i].pos.x, g.parts[i].pos.y);
        // a sliver just over the porch roof is left: 5 of 60000 tries
        if seen >= 12 && n < 8 { bad.push((g.parts[i].name, n, seen)); }
    }
    assert!(bad.is_empty(), "a quick way in from outside: {bad:?}");
}
/// One or two shots across any plate of the bow house or its porch must not open a safe way to the breaker.
#[test] fn splitting_a_plate_of_the_bow_house_does_not_reach_the_breaker() {
    let base = fresh(5, 4);
    let bow = named(&base, "Bow breaker");
    let list: Vec<usize> = (0..base.parts.len()).filter(|&i| base.parts[i].pos.z < -12.9 && base.parts[i].bay == Bay::Press && !["Launch rail", "Storm bar"].contains(&base.parts[i].name)).collect();
    let (mut shots, mut bad) = (0, vec![]);
    for i in list {
        let p = &base.parts[i];
        // the outer face of the plate, hit at the middle and either side of it, with the blade level and upright
        for u in [-0.45f32, 0.0, 0.45] { for turn in [false, true] {
            let mut g = fresh(5, 4);
            let up = p.rot.rot(Y) * if p.rot.rot(Y).dot(p.pos - v(0.0, 0.2, -15.0)) < 0.0 { -1.0 } else { 1.0 };
            let at = p.pos + p.rot.rot(v(u * p.half.x, 0.0, 0.0));
            let Some(e) = [1.2f32, 0.8, 2.5].into_iter().map(|d| at + up * d).find(|&e| g.cast(e, (at - e).norm(), 8.0, false).part == Some(i)) else { continue };
            g.eye = e; g.vel = ZERO; aim_at(&mut g, at); g.step();
            if turn { g.key(14, true); g.key(14, false); }
            let n = g.parts.len();
            g.input.laser = true; g.step(); g.input.laser = false;
            for _ in 0..20 { g.step(); }
            if g.parts.len() == n { continue; }
            shots += 1;
            // whatever is adrift, or hangs by two seams or fewer, is gone in another shot or two
            for k in [i, n] { let held = g.joints.iter().filter(|j| j.alive && (j.a == k || j.b == k)).count(); if held <= 2 { g.parts[k].alive = false; } }
            g.step();
            // every point on the breaker's near face, from a grid of spots in and round the porch, by the prompt the player gets
            let (t, h) = (g.ppos(bow), g.parts[bow].half);
            let mut seen = 0;
            for x in 0..8 { for y in 0..9 { for z in 0..12 {
                let e = v(2.4 + x as f32 * 0.3, -1.4 + y as f32 * 0.35, -17.0 + z as f32 * 0.4);
                if (t - e).len() > 6.3 || sdf(&g, e) < 0.45 || g.room_at(e).is_some() || flash(&g, e) { continue; }
                let hit = (0..9).find(|k| { let q = t + v(h.x, (k % 3 - 1) as f32 * h.y * 0.8, (k / 3 - 1) as f32 * h.z * 0.8); g.cast(e, (q - e).norm(), 7.0, false).part == Some(bow) });
                if let Some(k) = hit { let q = t + v(h.x, (k % 3 - 1) as f32 * h.y * 0.8, (k / 3 - 1) as f32 * h.z * 0.8); g.eye = e; g.vel = ZERO; aim_at(&mut g, q); g.step(); if g.usable().is_some_and(|u| u.0 == bow) { seen += 1; } }
            } } }
            if seen > 0 { bad.push((i, p.name, u, turn, seen, g.eye, [i, n].map(|k| g.parts[k].alive), g.parts[n].half)); }
        } }
    }
    assert!(shots > 30, "only {shots} plates were split");
    assert!(bad.is_empty(), "{bad:?}");
}
#[test] fn a_section_with_the_hatch_on_it_is_not_thrown() {
    let mut g = fresh(5, 0);
    g.eye = v(0.0, 90.0, 0.0);
    let keel = (0..g.parts.len()).find(|&i| g.parts[i].anchor).unwrap();
    for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == keel || g.joints[k].b == keel) { g.cut_joint(k); } }
    let b = g.parts[named(&g, "Bow hatch")].body;
    assert!(!g.bodies[b].fixed && g.bodies[b].vel.len() < 0.4, "the whole ship left at {:.2} m/s", g.bodies[b].vel.len());
    assert!(g.msgs.iter().any(|m| m.0.contains("gone slack")), "nothing said about the loaded steel");
}
