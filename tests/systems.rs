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
// ---- loaded steel ----
#[test] fn a_loaded_beam_springs_out_and_hits_only_who_stands_in_front() {
    for (s, name) in [(0, "Crane leg"), (1, "Wing spar"), (2, "Truss brace"), (3, "Ring section"), (4, "Side stringer")] {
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
/// The sixth ship came later: old saves open it if they earned it, and its own numbers survive a save.
#[test] fn the_sixth_ship_fits_old_and_new_saves() {
    for (winter, opens) in [(699, false), (700, true)] {
        let mut g = Game::new();
        apply_save(&mut g, "500,1,1,1,1,1,1,90,90,90,90,90");
        apply_ext(&mut g, &format!("1,7,12000,1,3,7,0,2,5,900,800,700,800,{winter},31"));
        assert_eq!([0, 1, 2, 3, 4, 5].map(|i| g.unlocked(i)), [true, true, true, true, true, opens], "Winter Assembly at {winter}");
        assert_eq!(save_text(&g), "500,1,1,1,1,1,1,90,90,90,90,90");
    }
    // its own record comes back, also after an older build has rewritten the shared line with only five ships open
    let mut g = Game::new();
    apply_ext(&mut g, "1,8,13000,1,3,7,0,2,5,900,800,700,800,600,31");
    apply_six(&mut g, "5,640,88");
    assert_eq!((g.save.ext.orders[5], g.save.ext.score[5], g.save.best[5], g.unlocked(5)), (5, 640, 88, true));
    assert_eq!(save_six(&g), "5,640,88");
    assert_eq!(save_ext(&g).split(',').count(), 15);
    for s in ["", "junk", "1,2"] { apply_six(&mut g, s); assert_eq!(save_six(&g), "5,640,88"); }
}
/// A strike needs a clear line. The same spot is hit in the open and safe behind a shut door or a wall.
#[test] fn steel_stops_a_strike_and_a_grating_does_not() {
    let hit = |eye: V3, open: bool| {
        let mut g = fresh(5, 0);
        for i in roles(&g, Role::Door) { g.parts[i].on = open; }
        for r in &mut g.rooms { r.p = 0.0; }
        g.time = 2.0;
        for _ in 0..170 { g.eye = eye; g.vel = ZERO; g.step(); }
        g.suit < 100.0
    };
    let coil = { let g = fresh(5, 0); g.ppos(*roles(&g, Role::Coil).iter().min_by(|&&a, &&b| (g.ppos(a) - v(-1.3, -0.3, -3.0)).len().total_cmp(&(g.ppos(b) - v(-1.3, -0.3, -3.0)).len())).unwrap()) };
    // below the coil on the landing, and above it through the grating
    assert!(hit(v(0.3, -1.5, coil.z), false), "a coil in plain sight does not strike");
    assert!(hit(v(-0.7, 1.0, coil.z), false), "the grating stopped a strike");
    // outside the block wall and in the neck, both within reach
    assert!((v(0.5, -1.5, -5.0) - coil).len() < 3.3 && (v(1.9, -0.3, coil.z) - coil).len() < 3.4);
    assert!(!hit(v(0.5, -1.5, -5.0), false), "struck through a wall");
    assert!(!hit(v(1.9, -0.3, coil.z), false), "struck through the hull");
    assert!(!hit(v(0.9, -1.5, -4.5), false), "struck through a shut door");
    assert!(hit(v(0.9, -1.5, -4.5), true), "the open doorway stopped the strike");
}
/// Two breakers feed one line. The first one opened must not claim the line is dead.
#[test] fn one_breaker_of_two_leaves_the_line_live() {
    let mut g = fresh(5, 0);
    let b = roles(&g, Role::Breaker);
    let coils = roles(&g, Role::Coil);
    assert_eq!((b.len(), coils.len(), g.supplies()), (2, 5, 2));
    for (n, &i) in b.iter().enumerate() {
        g.msgs.clear();
        use_part(&mut g, i);
        assert_eq!(coils.iter().all(|&c| g.powered(c)), n == 0, "after breaker {n}");
        assert_eq!(g.msgs.iter().any(|m| m.0.contains("other breaker")), n == 0, "{:?}", g.msgs);
        assert_eq!(g.supplies(), 1 - n);
    }
    // a ship with one breaker still gets the plain message
    let mut g = fresh(3, 0);
    let i = roles(&g, Role::Breaker)[0];
    use_part(&mut g, i);
    assert!(g.msgs.iter().any(|m| m.0.starts_with("Supply off")), "{:?}", g.msgs);
}
/// Every landing has one place out of reach, behind the steel screen at the next door. The rest of it is not safe.
#[test] fn the_door_screens_are_cover_and_the_open_landing_is_not() {
    let lost = |eye: V3| { let mut g = fresh(5, 0); for _ in 0..700 { g.eye = eye; g.vel = ZERO; g.step(); } 100.0 - g.suit };
    for (n, y) in [(0, 1.6f32), (1, -1.6), (2, 1.6)] {
        let z = -4.0 + 3.5 * n as f32;
        assert_eq!(lost(v(0.85, y, z + 2.95)), 0.0, "struck behind screen {n}");
        assert!(lost(v(0.5, y, z + 1.0)) > 15.0, "the open landing {n} is safe");
    }
}
/// The landings fire one after another, so there is never a moment when all three are quiet for long.
#[test] fn the_landings_strike_in_turn() {
    let mut g = fresh(5, 0);
    let coils = roles(&g, Role::Coil);
    let mut quiet = 0.0f32;
    let mut most = 0.0f32;
    for _ in 0..1200 { g.eye = v(0.0, 0.0, -30.0); g.vel = ZERO; g.step(); if coils.iter().any(|&i| g.beat(i) > 3.6) { quiet = 0.0; } else { quiet += DT; most = most.max(quiet); } }
    assert!(most < 0.4, "all quiet for {most:.1} s");
    // on an older ship every coil keeps the same beat
    let g = fresh(3, 0);
    assert!(roles(&g, Role::Coil).iter().all(|&i| g.beat(i) == g.time % 5.0));
}
/// A whole cell is five plates round one room. Setting it free while full is one mistake, not five.
#[test] fn a_whole_cell_bursts_once() {
    let mut g = fresh(5, 0);
    let roof = (0..g.parts.len()).find(|&i| g.parts[i].name == "Cell roof").unwrap();
    let room = g.parts[roof].rooms[0];
    let set: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].name.starts_with("Cell ") && g.parts[i].rooms == [room, NOROOM]).collect();
    assert_eq!(set.len(), 5);
    g.eye = g.ppos(roof) + v(0.0, 3.0, 0.0);
    g.rooms[room as usize].p = 0.5;
    g.detached(&set, 0);
    assert_eq!(g.slips.iter().map(|s| s.count).sum::<u32>(), 1);
    assert!((100.0 - g.suit - 20.0).abs() < 0.5, "lost {}", 100.0 - g.suit);
}
/// "Safe to cut" is only said when it is true.
#[test] fn safe_to_cut_means_no_air_and_no_power() {
    for off in [false, true] {
        let mut g = fresh(5, 0);
        if off { for i in roles(&g, Role::Breaker) { g.parts[i].on = false; } g.nets(); for i in roles(&g, Role::Coil) { g.parts[i].content = 0.0; } }
        let i = roles(&g, Role::AirValve)[0];
        use_part(&mut g, i);
        g.msgs.clear();
        assert!(wait(&mut g, 9.0, |g| g.rooms[g.parts[i].rooms[0] as usize].p <= 0.0));
        assert!(g.msgs.iter().any(|m| m.0.contains("is empty")), "{:?}", g.msgs);
        assert_eq!(g.msgs.iter().any(|m| m.0.contains("still live")), !off, "{:?}", g.msgs);
    }
    // power off but charge left, then drained with air left
    let mut g = fresh(5, 0);
    for i in roles(&g, Role::Breaker) { g.parts[i].on = false; }
    g.nets();
    for r in &mut g.rooms { r.p = 0.0; }
    g.rooms[0].p = 0.05; g.venting[0] = true;
    assert!(wait(&mut g, 2.0, |g| g.rooms[0].p <= 0.0));
    assert!(g.msgs.iter().any(|m| m.0 == "The guard post is empty. The coils still hold charge."), "{:?}", g.msgs);
    g.msgs.clear();
    g.rooms[0].p = 1.0;
    assert!(wait(&mut g, 16.0, |g| roles(g, Role::Coil).iter().all(|&i| g.charge(i) <= 0.0)));
    assert!(g.msgs.iter().any(|m| m.0 == "Coils drained. Some rooms still hold air."), "{:?}", g.msgs);
}
/// Dropping the whole ship off its keel with every room still full is a mistake for each room, and no free ride.
#[test] fn dropping_a_full_ship_costs_every_room() {
    let mut g = fresh(5, 0);
    let full = g.rooms.iter().filter(|r| r.p > 0.25).count() as u32;
    assert_eq!(full, 9);
    let set: Vec<usize> = (0..g.parts.len()).filter(|&i| !g.parts[i].anchor).collect();
    let v0 = g.bodies[0].vel;
    g.detached(&set, 0);
    assert_eq!(g.slips.iter().map(|s| s.count).sum::<u32>(), full);
    assert_eq!((g.bodies[0].vel - v0).len(), 0.0);
}
/// The warning on screen is about the coils that can reach the player, not one behind a wall.
#[test] fn the_coil_warning_matches_the_strike() {
    let mut struck = 0;
    for n in 0..3 { for (x, y, z) in [(-0.4f32, -2.2f32, 3.0f32), (-0.4, 0.8, 3.0), (0.6, -1.5, 0.6), (0.6, 1.5, 1.2), (-0.4, 1.5, 0.6)] {
        let mut g = fresh(5, 0);
        let (eye, mut warned) = (v(x, y, -4.0 + 3.5 * n as f32 + z), 0.0f32);
        // arrive as a landing goes quiet, as a player at its door would
        let coil = *roles(&g, Role::Coil).iter().find(|&&i| g.room_at(g.ppos(i)) == g.room_at(eye)).unwrap();
        while g.beat(coil) > 0.1 { g.eye = v(0.0, 0.0, -30.0); g.vel = ZERO; g.step(); }
        for _ in 0..900 {
            g.eye = eye; g.vel = ZERO;
            let suit = g.suit;
            g.step();
            if g.charging() { warned += DT; }
            if g.suit < suit { struck += 1; assert!(g.arcing(), "struck at {eye:?} with nothing on screen"); assert!(warned > 1.0, "struck at {eye:?} after {warned:.1} s of warning"); }
        }
    } }
    assert!(struck > 100);
    // behind a screen, and in the neck behind its shut door, nothing is said
    for eye in [v(0.85, 1.6, -1.05), v(0.85, -1.6, 2.45), v(0.85, 1.6, 5.95), v(-0.3, -0.6, -6.7)] {
        let mut g = fresh(5, 0);
        for _ in 0..600 { g.eye = eye; g.vel = ZERO; g.step(); assert!(!g.arcing() && !g.charging(), "false alarm at {eye:?}"); }
    }
}
/// With the wall between two landings cut away both can reach the player. Each strike, from either, still shows on screen.
#[test] fn the_warning_covers_every_coil_in_reach() {
    let mut g = fresh(5, 0);
    for p in &mut g.parts { if p.style == Style::Bulkhead || p.role == Role::Door { p.alive = false; } }
    for r in &mut g.rooms { r.p = 0.0; }
    let coils = roles(&g, Role::Coil);
    let mut from = [0, 0];
    for _ in 0..900 {
        // nearer to the first landing than to the second
        g.eye = v(-1.0, 0.0, -1.4); g.vel = ZERO; g.suit = 100.0;
        g.step();
        if g.suit < 100.0 {
            assert!(g.arcing(), "struck with nothing on screen");
            for &i in &coils { if g.beat(i) > 3.6 { let z = g.ppos(i).z; if z < -2.0 { from[0] += 1; } else if z < 2.0 { from[1] += 1; } } }
        }
    }
    assert!(from[0] > 0 && from[1] > 0, "the spot is not in reach of two landings: {from:?}");
}
/// Coils behind steel are quieter than coils in view.
#[test] fn steel_dulls_a_coil() {
    let mut g = fresh(5, 0);
    let mut loud = vec![];
    for _ in 0..600 { g.eye = v(0.5, -1.5, -3.0); g.vel = ZERO; g.step(); for e in g.ev.drain(..) { if e.name == "arc" { loud.push((e.p.z < -0.5, e.m)); } } }
    assert!(loud.len() > 5 && loud.iter().all(|&(near, m)| m == if near { 1.0 } else { 0.4 }), "{loud:?}");
}
/// Rooms with a number go without "the", every clamp on a cell warns of the pressure behind it, and a burst panel is thrown.
#[test] fn cells_are_named_sealed_and_burst_outward() {
    let mut g = fresh(5, 0);
    let named = |g: &Game, n: &str| (0..g.parts.len()).find(|&i| g.parts[i].name == n).unwrap();
    let i = *roles(&g, Role::AirValve).iter().find(|&&i| g.rooms[g.parts[i].rooms[0] as usize].name == "cell 2").unwrap();
    use_part(&mut g, i);
    assert!(g.msgs.iter().any(|m| m.0 == "Venting cell 2."), "{:?}", g.msgs);
    let rail = named(&g, "Cell rail");
    let held: Vec<_> = g.joints.iter().filter(|j| (j.a == rail || j.b == rail) && [j.a, j.b].iter().any(|&i| g.parts[i].name.starts_with("Cell ") && i != rail)).collect();
    assert_eq!(held.len(), 4);
    assert!(held.iter().all(|j| j.seal), "a rail clamp gives no pressure warning");
    let roof = named(&g, "Cell roof");
    g.rooms[g.parts[roof].rooms[0] as usize].p = 1.0;
    let v0 = g.bodies[0].vel;
    g.detached(&[roof], 0);
    assert!((g.bodies[0].vel - v0).len() > 0.0, "the panel was not thrown");
}
/// Freeing an empty cell does not drain the landing behind the wall it hangs on. Cutting the landing's own wall does.
#[test] fn a_clamp_leaks_only_the_room_it_holds_shut() {
    let mut g = fresh(5, 0);
    let is = |g: &Game, k: usize, n: &str| { let j = &g.joints[k]; g.parts[j.a].name == n || g.parts[j.b].name == n };
    let cell = g.rooms.iter().position(|r| r.name == "cell 2").unwrap() as u8;
    g.rooms[cell as usize].p = 0.0;
    let cuts: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].seal && is(&g, k, "Cell roof") && [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].rooms == [cell, NOROOM]) && is(&g, k, "Cell front")).collect();
    assert_eq!(cuts.len(), 2);
    for k in cuts { g.cut_joint(k); }
    assert!(g.leaks.is_empty(), "an empty cell's clamp drained another room");
    let k = (0..g.joints.len()).find(|&k| g.joints[k].seal && is(&g, k, "Block wall")).unwrap();
    g.cut_joint(k);
    assert!(g.leaks.len() == 1 && g.rooms[g.leaks[0].room as usize].name.starts_with("landing"));
}
/// Through a shut door the player can read the beat behind it: in the prompt and in its window. The second breaker is within reach of the coils.
#[test] fn a_shut_door_tells_what_the_coils_behind_it_do() {
    let mut g = fresh(5, 0);
    let door = *roles(&g, Role::Door).iter().find(|&&i| g.parts[i].label == "LANDING 2").unwrap();
    let coil = *roles(&g, Role::Coil).iter().find(|&&i| g.rooms[g.room_at(g.ppos(i)).unwrap()].name == "landing 2").unwrap();
    let mut said = vec![];
    for _ in 0..320 {
        g.time += DT;
        let at = g.ppos(door);
        g.eye = at - Z * 1.2; g.aim.t = 1.2; g.aim.part = Some(door);
        let (_, t) = g.usable().unwrap();
        let want = if g.beat(coil) > 3.6 { "firing" } else if g.beat(coil) > 2.4 { "charging" } else { "quiet" };
        assert!(t.ends_with(&format!("coils {want}")), "{t} at {}", g.beat(coil));
        if !said.contains(&want) { said.push(want); }
        let p = g.panes().into_iter().filter(|p| (p.0 - at).len() < 1.0 && p.1.z < -0.9).collect::<Vec<_>>();
        assert!(p.len() == 1 && g.beat(p[0].2) == g.beat(coil));
    }
    assert_eq!(said.len(), 3);
    // the far breaker cannot be pulled from cover
    let far = *roles(&g, Role::Breaker).iter().max_by(|&&a, &&b| g.ppos(a).z.total_cmp(&g.ppos(b).z)).unwrap();
    assert_eq!(g.rooms[g.room_at(g.ppos(far)).unwrap()].name, "landing 3");
    let last = *roles(&g, Role::Coil).iter().max_by(|&&a, &&b| g.ppos(a).z.total_cmp(&g.ppos(b).z)).unwrap();
    let (at, c, h) = (g.ppos(far), g.ppos(last), g.parts[far].half);
    let (mut cover, mut seen) = (0, 0);
    for i in 0..23 * 53 * 28 {
        g.eye = v(-1.1 + (i % 23) as f32 * 0.1, -2.6 + (i / 23 % 53) as f32 * 0.1, 3.35 + (i / 1219) as f32 * 0.1);
        if !g.walled(c) && (g.eye - c).len() < 3.36 { continue; }
        cover += 1;
        if [(-0.9, -0.9), (0.0, 0.0), (0.9, 0.9), (0.9, -0.9), (-0.9, 0.9)].iter().any(|&(x, y)| { let p = at + v(x * h.x, y * h.y, -h.z); (p - g.eye).len() < 6.0 && !g.walled(p) }) {
            seen += 1;
            assert!(!(g.eye.x > 0.0 && g.eye.y > -0.6 && g.eye.z > 4.7), "the breaker shows from behind the screen, at {:?}", g.eye);
        }
    }
    // a few far corners can see an edge of it
    assert!(cover > 1000 && seen * 25 < cover, "the breaker shows from {seen} of {cover} safe spots");
    // nor do the older ships' doors talk about coils
    let g = fresh(3, 0);
    assert!(g.panes().is_empty());
}
/// A lost suit names what hit it.
#[test] fn the_slip_tells_coils_from_cables() {
    let mut g = fresh(5, 0);
    for r in &mut g.rooms { r.p = 0.0; }
    for _ in 0..3000 { if g.phase != Phase::Play { break; } g.eye = v(0.3, -1.5, -3.0); g.vel = ZERO; g.step(); }
    assert_eq!(g.phase, Phase::Done);
    assert!(g.slips.iter().any(|s| s.name == "Struck by a coil") && !g.slips.iter().any(|s| s.name == "Flew into an arc"));
    assert!(g.why.starts_with("The coils struck you"));
}
