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
/// Linen Hour: two supplies on the coils and a third on the beds. Each breaker says truly what is still live.
#[test] fn each_breaker_of_the_ambulance_says_what_is_still_live() {
    let b = roles(&fresh(5, 0), Role::Breaker);
    assert_eq!(b.len(), 3);
    let bed = |g: &Game| (0..g.parts.len()).any(|i| g.parts[i].name == "Bed meter" && g.powered(i));
    let said = |g: &Game, t: &str| g.msgs.iter().any(|m| m.0.contains(t));
    for (first, second, room) in [(b[0], b[1], "ward"), (b[1], b[0], "stretcher lock")] {
        let mut g = fresh(5, 0);
        use_part(&mut g, first);
        assert!(said(&g, "still feeds the coils") && said(&g, &format!("is in the {room}.")), "{:?}", g.msgs);
        run(&mut g, 1.0);
        assert!(roles(&g, Role::Coil).iter().all(|&i| g.powered(i) && g.charge(i) == 1.0));
        g.msgs.clear();
        use_part(&mut g, second);
        assert!(said(&g, "draining") && said(&g, "under the floor of the ward. Get at it from below"), "{:?}", g.msgs);
        run(&mut g, systems::DRAIN + 1.0);
        assert!(!roles(&g, Role::Coil).iter().any(|&i| g.powered(i) || g.charge(i) > 0.0));
        assert!(bed(&g) && said(&g, "still live"), "the beds must stay live: {:?}", g.msgs);
        // the floor hides the reserve until the belly plate is off
        assert!(common::vantage(&g, g.ppos(b[2]), Hit::Part(b[2]), 3).is_none());
    }
    // a mains breaker cut off from its run must not claim the coils are off
    let mut g = fresh(5, 0);
    g.parts[b[0]].on = false; g.nets();
    let k = (0..g.joints.len()).find(|&k| g.joints[k].line == Line::Power && [g.joints[k].a, g.joints[k].b].contains(&b[0]) && [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Wire)).unwrap();
    g.cut_joint(k);
    g.parts[b[0]].on = true; g.nets(); g.msgs.clear();
    use_part(&mut g, b[0]);
    assert!(said(&g, "still feeds the coils"), "{:?}", g.msgs);
    // the whole procedure ends with nothing live
    let mut g = fresh(5, 4);
    make_safe(&mut g);
    assert!(!(0..g.parts.len()).any(|i| g.powered(i) && g.parts[i].role != Role::Source));
    assert_eq!(g.suit, 100.0);
}
/// Linen Hour: scan coils fill their room and stop at its walls; ward coils stop short of the ward; the vent between them is safe.
#[test] fn ambulance_coils_reach_no_one_through_a_wall() {
    let hurt = |e: V3| { let mut g = fresh(5, 0); for r in &mut g.rooms { r.p = 0.0; } for _ in 0..330 { g.eye = e; g.vel = ZERO; g.step(); } g.suit < 99.0 };
    let ship = build(5);
    let coils: Vec<V3> = ship.parts.iter().filter(|p| p.role == Role::Coil).map(|p| p.pos).collect();
    assert!(hurt(v(-0.35, -0.4, 3.1)), "the scan coils must guard the way through");
    for z in [7.45, -0.25, 6.4] { assert!(!hurt(v(-0.35, -0.4, z)), "hit in the doorway at z {z}"); }
    for e in [v(2.7, 0.0, 3.1), v(1.2, 3.0, 3.1), v(1.2, -3.0, 3.1)] { assert!(!hurt(e), "hit through the hull at {e:?}"); }
    let mut w = 0;
    for x in -3..=3 { for y in -3..=3 { for z in 0..10 {
        let e = v(x as f32 * 0.5, y as f32 * 0.55, -5.4 + z as f32 * 0.6);
        for c in coils.iter().filter(|c| c.y < -3.0) { assert!((e - *c).len() > 3.0 + 0.6 * ship.parts.iter().find(|p| p.pos == *c).unwrap().radius, "a ward coil reaches {e:?}"); w += 1; }
    } } }
    assert!(w > 500);
    // take the roof off and the coil can reach out through the hole
    let mut g = fresh(5, 0);
    for r in &mut g.rooms { r.p = 0.0; }
    for i in 0..g.parts.len() { if g.parts[i].name == "Roof plate" { g.parts[i].alive = false; } }
    for _ in 0..330 { g.eye = v(0.4, 3.0, 3.1); g.vel = ZERO; g.step(); }
    assert!(g.suit < 99.0, "an open roof does not stop an arc");
    // no spot from which the ward can be vented is a trap
    let g = fresh(5, 0);
    let i = roles(&g, Role::AirValve).into_iter().find(|&i| g.parts[i].rooms[0] == 0).unwrap();
    let (mut r, mut spots, mut bad) = (Rng(4), 0, 0);
    for _ in 0..4000 {
        let d = r.dir(); let e = g.ppos(i) + d * r.r(1.0, 6.0);
        if g.cast(e, -d, 6.0, false).part != Some(i) || sdf(&g, e) < 0.45 { continue; }
        spots += 1;
        if roles(&g, Role::Coil).iter().any(|&c| (g.ppos(c) - e).len() < 3.0 + 0.6 * g.parts[c].radius) { bad += 1; }
    }
    assert!(spots > 200 && bad * 50 < spots, "{bad} of {spots} spots at the ward vent are in reach of a coil");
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
    // the old fifteen numbers come back as they were, whatever the sixth ship holds
    let old = "1,7,12000,1,3,7,0,2,5,900,0,1000,0,12,3";
    apply_ext(&mut g, old);
    assert_eq!(save_ext(&g), old);
    let e = "1,7,12000,1,3,7,0,2,5,900,0,1000,0,12,31";
    apply_ext(&mut g, e);
    apply_linen(&mut g, "5,640,88,1");
    // a build without this ship rewrites the old keys and leaves this one alone
    assert_eq!((save_ext(&g), save_linen(&g)), (e.to_string(), "5,640,88,1".to_string()));
    for s in ["", "junk", "1,2,3", "1,2,3,4,5"] { apply_linen(&mut g, s); assert_eq!(save_linen(&g), "5,640,88,1"); }
    { let mut g = Game::new(); apply_linen(&mut g, "99,5000,300,0"); assert_eq!(save_linen(&g), "3,1000,100,0"); }
    assert_eq!((g.save.ext.orders[5], g.save.ext.score[5], g.save.best[5], g.unlocked(5)), (5, 640, 88, true));
    // a player who had already earned the sixth ship finds it open; one who had not does not
    for (score, opens) in [(OPENS[4] - 1, false), (OPENS[4], true)] { let mut g = Game::new(); apply_ext(&mut g, &format!("1,7,12000,1,3,7,0,2,5,900,900,900,900,{score},31")); assert_eq!(g.unlocked(5), opens, "{score}"); }
    apply_ext(&mut g, "nonsense");
    assert_eq!(save_ext(&g), e);
}
#[test] fn ships_unlock_upgrades_cost_and_failure_costs() {
    let mut g = Game::new();
    assert!(g.unlocked(0) && !g.unlocked(1));
    // a ship opens on the score of the one before it, and stays open
    for s in 0..5 {
        for (over, opens) in [(-0.02, false), (0.02, true)] {
            let mut g = fresh(s, 0);
            g.save.ext.open = 1 << s; g.clock = 9e4;
            // full salvage and no speed: safety alone makes up the rest
            let need = OPENS[s] as f32 / 1000.0 + over;
            g.paid = g.total * need / 0.75;
            g.finish("");
            assert_eq!(g.unlocked(s + 1), opens, "ship {s}, {:?}", g.score());
            assert!(!(s + 2..6).any(|i| g.unlocked(i)));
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

/// What the page is told on Linen Hour: whether a warning is due, which room holds the bolts, how many breakers are open, and the words around them.
#[test] fn the_ambulance_tells_the_page_the_truth() {
    let told = |g: &mut Game| { let mut s = String::new(); ship_wrecker::state(g, &mut s); s };
    let at = |g: &mut Game, p: V3| { while g.time % 5.0 < 4.0 { g.eye = p; g.vel = ZERO; g.step(); } g.eye = p; };
    // beside a scan coil the warning shows, behind a standing wall or far off it does not
    for (p, near) in [(v(-0.35, -0.4, 3.1), true), (v(-0.35, -0.4, -4.4), false), (v(0.0, 0.0, 9.0), false), (v(4.6, -7.0, -2.8), true), (v(14.0, 6.0, -21.0), false)] {
        let mut g = fresh(5, 0);
        at(&mut g, p);
        assert!(g.arcing());
        assert_eq!(told(&mut g).contains("\"near\":true"), near, "{p:?}");
    }
    // bolts stay in the treatment room until one of its walls is gone
    let mut g = fresh(5, 0);
    let scan = (0..g.parts.len()).find(|&i| g.parts[i].name == "Scan coil").unwrap();
    let ward = (0..g.parts.len()).find(|&i| g.parts[i].name == "Ward coil").unwrap();
    assert_eq!((g.cage(scan), g.cage(ward)), (Some(1), None));
    assert!(told(&mut g).contains("\"cage\":[0,0,[-2.05"));
    let roof = (0..g.parts.len()).find(|&i| g.parts[i].name == "Roof plate" && g.parts[i].rooms[0] == 1).unwrap();
    g.parts[roof].alive = false;
    assert_eq!(g.cage(scan), None);
    // a room says it is venting only while its own air leaves, and with one breaker left the page can name it
    let mut g = fresh(5, 0);
    let full = g.rooms[0].p * ship_wrecker::systems::KPA;
    assert!(!g.emptying(full) && told(&mut g).contains("\"last\":\"\""));
    let k = roles(&g, Role::AirValve)[0];
    let r = g.parts[k].rooms[0] as usize;
    use_part(&mut g, k);
    run(&mut g, 0.3);
    let kpa = |g: &Game, r: usize| g.rooms[r].p * ship_wrecker::systems::KPA;
    assert!(g.emptying(kpa(&g, r)), "its air is leaving");
    let other = (0..g.rooms.len()).find(|&o| o != r && g.rooms[o].p > 0.5).unwrap();
    assert!(!g.emptying(kpa(&g, other)), "the next room is still full");
    run(&mut g, 20.0);
    assert!(!g.emptying(kpa(&g, r)), "an empty room no longer counts as venting");
    for i in roles(&g, Role::Breaker) { if g.parts[i].label != "RESERVE" { g.parts[i].on = false; } }
    assert!(told(&mut g).contains("\"last\":\"RESERVE\""));
    // breakers: how many are open, what the prompt calls them, and what a shock says
    let mut g = fresh(5, 0);
    assert!(told(&mut g).contains("\"brk\":[0,3]") && told(&mut g).contains("\"hum\":[["));
    let b = roles(&g, Role::Breaker);
    use_part(&mut g, b[0]);
    assert!(told(&mut g).contains("\"brk\":[1,3]"));
    assert_eq!(g.usable().unwrap().1, "Close the breaker, mains");
    let k = (0..g.joints.len()).find(|&k| g.joints[k].line == Line::Power && g.powered(g.joints[k].a) && g.powered(g.joints[k].b)).unwrap();
    let (at_, was) = (g.jpos(k), g.cut_state(k));
    g.eye = at_ + v(0.0, 2.0, 0.0);
    g.seam_cut(k, at_, was);
    assert!(g.msgs.iter().any(|m| m.0.contains("every breaker")), "{:?}", g.msgs);
}
/// A door says which room fills, and only when it really does.
#[test] fn a_door_names_the_room_it_fills_only_if_the_room_can_hold_air() {
    let door = |g: &Game| (0..g.parts.len()).find(|&i| g.parts[i].name == "Treatment room door").unwrap();
    for hole in [false, true] {
        let mut g = fresh(5, 0);
        if hole { let i = (0..g.parts.len()).find(|&i| g.parts[i].name == "Roof plate" && g.parts[i].rooms[0] == 2).unwrap(); g.parts[i].alive = false; }
        let d = door(&g);
        g.eye = v(-0.35, -0.4, 9.4);
        let t = g.ppos(d);
        aim_at(&mut g, t);
        g.step();
        assert_eq!(g.usable().map(|u| u.0), Some(d));
        g.press_use();
        assert!(g.msgs.iter().any(|m| m.0.contains("Air rushes")));
        assert_eq!(g.msgs.iter().any(|m| m.0.contains("fills the stretcher lock")), !hole, "{:?}", g.msgs);
        run(&mut g, 0.5);
        if !hole { assert!(g.rooms[2].p > 0.1); }
    }
}
/// Two ships may share a part name only if the scanner's words suit both: the later ship brings none of the old ships' names with a new meaning.
#[test] fn the_ambulance_does_not_reuse_a_name_it_explains_anew() {
    let js = include_str!("../web/src/parts.js");
    let block = js.split("// Linen Hour").nth(1).expect("the Linen Hour lines are marked").split("};").next().unwrap();
    let new: Vec<&str> = block.lines().filter_map(|l| l.trim().strip_prefix('\'')).flat_map(|l| l.split("':").next().unwrap().split('|')).collect();
    assert!(new.len() > 25, "{new:?}");
    for s in 0..5 { for p in &fresh(s, 0).parts { assert!(!new.contains(&p.name), "{} is already on {}", p.name, SHIPS[s].name); } }
}

/// The ward door can only be opened from inside the reach of the scan coils: no safe spot on the stern side sees it within arm's length.
#[test] fn no_safe_spot_opens_the_ward_door() {
    let mut g = fresh(5, 0);
    for i in 0..g.parts.len() { if g.parts[i].name == "Treatment room door" { g.parts[i].on = true; } }
    run(&mut g, 1.5);
    let d = (0..g.parts.len()).find(|&i| g.parts[i].name == "Ward door").unwrap();
    let coils: Vec<(V3, f32)> = (0..g.parts.len()).filter(|&i| g.parts[i].name == "Scan coil").map(|i| (g.ppos(i), 3.0 + 0.6 * g.parts[i].radius)).collect();
    let (mut r, c, mut spots, mut bad) = (Rng(11), g.ppos(d), 0, vec![]);
    while spots < 12000 {
        let e = v(r.r(-1.7, 1.7), r.r(-1.7, 1.9), r.r(5.0, 9.5));
        if sdf(&g, e) < 0.42 || coils.iter().any(|(p, reach)| (*p - e).len() < *reach) { continue; }
        spots += 1;
        for _ in 0..12 { let t = c + v(r.r(-0.7, 0.7), r.r(-1.05, 1.05), 0.0); if g.cast(e, (t - e).norm(), 6.0, false).part == Some(d) { bad.push(e); break; } }
    }
    assert!(bad.is_empty(), "{} of {spots} safe spots open it, such as {:?}", bad.len(), &bad[..bad.len().min(6)]);
}
