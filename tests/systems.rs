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
#[test] fn a_big_room_fills_through_a_door() {
    let mut g = fresh(1, 0);
    let d = roles(&g, Role::Door).into_iter().find(|&d| g.parts[d].rooms.iter().all(|&r| r != NOROOM)).unwrap();
    let (a, b) = (g.parts[d].rooms[0] as usize, g.parts[d].rooms[1] as usize);
    for x in roles(&g, Role::Door) { g.parts[x].on = x == d; g.parts[x].open = 0.0; }
    // so big that one step through the door adds less than the trace that counts as empty
    g.rooms[b].hi.x += 400.0;
    (g.rooms[a].p, g.rooms[b].p) = (1.0, 0.0);
    let was = gas(&g);
    run(&mut g, 12.0);
    assert!(g.rooms[b].p > 0.004, "{} stays empty: {}", g.rooms[b].name, g.rooms[b].p);
    assert!((gas(&g) - was).abs() < was * 0.03, "{was} became {}", gas(&g));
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
// ---- loaded steel ----
/// Two crane legs on one piece fly no faster than one: the cap on spring speed, on the ship that needs it.
#[test] fn legs_that_leave_together_fly_no_faster_than_one() {
    let mut pairs = 0;
    for seed in 0..40usize {
        let mut g = fresh(0, 4);
        g.eye = v(0.0, 60.0, 0.0);
        let n = g.joints.len();
        for i in 0..n {
            let k = (i * 37 + seed * 101) % n;
            if !g.joints[k].alive { continue; }
            let was: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.parts[i].load).collect();
            g.cut_joint(k);
            let gone: Vec<usize> = was.into_iter().filter(|&i| !g.parts[i].load).collect();
            if gone.len() > 1 && gone.iter().all(|&i| g.parts[i].body == g.parts[gone[0]].body) { pairs += 1; }
            for &i in &gone { let s = g.bodies[g.parts[i].body].vel.len(); assert!(s < 3.3, "sprang at {s} m/s"); }
            g.eye = v(0.0, 60.0, 0.0);
        }
    }
    assert!(pairs > 0, "no order freed two at once");
}
#[test] fn a_loaded_beam_springs_out_and_hits_only_who_stands_in_front() {
    for (s, name) in [(0, "Crane leg"), (1, "Wing spar"), (2, "Truss brace"), (3, "Ring section"), (4, "Side stringer"), (LINNET, "Stay"), (LINNET, "Pump cover"), (BURDOCK, "Grab leg"), (ALMANAC, "Drill pipe"), (ROPEWALK, "Bed keel")] {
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
            assert_eq!(g.slips.iter().any(|s| s.name == "Stood in front of a loaded part"), front, "{name}, in front: {front}");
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
    // nothing earned yet: the text comes back as it was
    let e = "1,7,12000,1,3,7,0,2,5,400,0,0,0,12,0";
    apply_ext(&mut g, e);
    assert_eq!(save_ext(&g), e);
    apply_ext(&mut g, "nonsense");
    assert_eq!(save_ext(&g), e);
    // a save from the five ship game keeps every number, and gains only the ships that stand before one it had open
    apply_ext(&mut g, "1,7,12000,1,3,7,0,2,5,900,560,1000,0,12,15");
    let x = g.save.ext;
    assert_eq!((x.shifts, x.earned, x.taught, &x.orders[..5], &x.score[..5]), (7, 12000, 5, &[1, 3, 7, 0, 2][..], &[900, 560, 1000, 0, 12][..]));
    for k in 0..ORDER.len() { assert_eq!(g.unlocked(ORDER[k]), k <= place(3), "{}", SHIPS[ORDER[k]].name); }
    assert!((5..SHIPS.len()).all(|i| x.score[i] == 0 && x.orders[i] == 0));
    // a full save of every ship at its longest survives the trip through the page, and one cut off halfway loses only the ships at the end
    g.save.ext = Ext { shifts: 99999, earned: u32::MAX, orders: [7; SHIPS.len()], taught: 255, score: [1000; SHIPS.len()], open: (1 << SHIPS.len()) - 1 };
    g.save.best = [100; SHIPS.len()];
    let (full, want) = (save_ext(&g), g.save.ext);
    assert!(full.len() < 1024, "{} characters", full.len());
    let mut h = Game::new();
    apply_save(&mut h, &save_text(&g)); apply_ext(&mut h, &full);
    assert_eq!((h.save.ext, h.save.best), (want, g.save.best));
    let mut h = Game::new();
    apply_ext(&mut h, &full[..full.len() - 4]);
    assert_eq!((h.save.ext.score[4], h.save.ext.score[5], h.save.ext.score[SHIPS.len() - 1]), (1000, if SHIPS.len() > 6 { 1000 } else { 0 }, 0));
}
#[test] fn every_ship_has_one_place_in_the_order() {
    let mut o = ORDER.to_vec();
    assert_eq!(o[0], 0, "Mudlark teaches the game");
    o.sort();
    assert_eq!(o, (0..SHIPS.len()).collect::<Vec<_>>());
}
#[test] fn ships_unlock_upgrades_cost_and_failure_costs() {
    let mut g = Game::new();
    assert!(g.unlocked(0) && !(1..SHIPS.len()).any(|i| g.unlocked(i)));
    // a ship opens on the score of the one before it, and stays open
    for k in 0..ORDER.len() - 1 {
        let s = ORDER[k];
        for (over, opens) in [(-0.02, false), (0.02, true)] {
            let mut g = fresh(s, 0);
            g.save.ext.open = 1 << s; g.clock = 9e4;
            // a hot source left aboard would cost safety of its own
            for p in &mut g.parts { if ship_wrecker::hot::heat(p) > 0.0 { p.alive = false; } }
            // full salvage and no speed: safety alone makes up the rest
            let need = OPENS[k] as f32 / 1000.0 + over;
            g.paid = g.total * need / 0.75;
            g.finish("");
            assert_eq!(g.unlocked(ORDER[k + 1]), opens, "ship {s}, {:?}", g.score());
            assert!(!ORDER[k + 2..].iter().any(|&i| g.unlocked(i)));
            g.start(s); g.finish("");
            assert_eq!(g.unlocked(ORDER[k + 1]), opens, "a bad shift closed a ship");
        }
    }
    // saves from when half of a ship opened the next keep what they had. Everything before the last open ship is open too
    apply_save(&mut g, "0,0,0,0,0,0,0,60,49,50,0,0");
    for k in 0..ORDER.len() { assert_eq!(g.unlocked(ORDER[k]), k <= place(3)); }
    apply_ext(&mut g, "1,7,12000,1,3,7,0,2,5,400,0,0,0,0,0");
    assert!(!(1..SHIPS.len()).any(|i| g.unlocked(i)));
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
    for s in [3usize, 4] {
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
/// Doors tell the pressure behind them on every ship that carries air, and only there.
#[test] fn doors_tell_the_pressure_where_there_is_any() {
    for s in 0..SHIPS.len() {
        let mut g = fresh(s, 0);
        let air = g.rooms.iter().any(|r| r.p > 0.02);
        assert_eq!(g.airless, !air, "{}", SHIPS[s].name);
        for i in roles(&g, Role::Door) {
            if g.parts[i].on || g.parts[i].rooms[0] == NOROOM { continue; }
            g.eye = g.ppos(i) + v(0.0, 0.0, 2.0);
            (g.aim.part, g.aim.t) = (Some(i), 2.0);
            let (_, t) = g.usable().unwrap();
            if t.contains("door to the") { assert_eq!(t.contains("kPa"), air, "{}: {t}", SHIPS[s].name); }
        }
    }
}
/// A seam rides on its door whichever way the door is turned.
#[test] fn seams_slide_with_their_doors() {
    for s in 0..SHIPS.len() {
        let mut g = fresh(s, 0);
        for i in roles(&g, Role::Door) {
            let was = (0..g.joints.len()).flat_map(|k| (0..2).map(move |e| (k, e))).filter(|&(k, e)| g.joints[k].on[e].0 == i).map(|(k, e)| (k, e, g.world(i, g.joints[k].on[e].1))).collect::<Vec<_>>();
            g.parts[i].on = !g.parts[i].on;
            run(&mut g, 1.5);
            // the door slides away under its seam, which stays on the frame
            for (k, e, p) in was { assert!((g.world(i, g.joints[k].on[e].1) - p).len() < 0.02, "{} on {}: its seam moved", g.parts[i].name, SHIPS[s].name); }
        }
    }
}
/// Two loose pieces tied together pull on each other equally, so the pair cannot fly off by itself.
#[test] fn a_tied_pair_goes_nowhere() {
    let mut g = fresh(4, 4);
    make_safe(&mut g);
    // the whole ship cut to pieces, then a light one tied to a heavy one, far from the rest and from every bay
    let (mut light, mut heavy) = ((9e9f32, 0), (0.0f32, 0));
    while let Some(k) = (0..g.joints.len()).find(|&k| g.joints[k].alive) { g.cut_joint(k); g.core = 0.0; }
    for i in (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.parts[i].role == Role::Plain) { let m = g.parts[i].mass; if m < light.0 { light = (m, i); } if m > heavy.0 { heavy = (m, i); } }
    assert!(heavy.0 > light.0 * 5.0);
    calm(&mut g);
    for (i, x) in [(light.1, 7.0), (heavy.1, 0.0)] { let b = g.parts[i].body; g.bodies[b].pos = v(x, -45.0, 0.0); }
    g.tethers.clear();
    g.tethers.push(Tether::new(End::Part(light.1, ZERO), End::Part(heavy.1, ZERO)));
    let mid = |g: &Game| { let (a, b) = (&g.bodies[g.parts[light.1].body], &g.bodies[g.parts[heavy.1].body]); (a.pos * a.mass + b.pos * b.mass) * (1.0 / (a.mass + b.mass)) };
    let was = mid(&g);
    let mut most = 0.0f32;
    for _ in 0..1200 { g.eye = v(-50.0, 40.0, 0.0); g.vel = ZERO; g.core = 0.0; g.step(); most = most.max((mid(&g) - was).len()); }
    assert!(most < 4.0, "the pair went {most:.1} m on its own");
}
