//! Slow Pasture: one dump valve for a stack of linked rooms, a fuel line fed from both ends, and a lock as the only way in.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*, *};

const SHIP: usize = 5;
const BURST: f32 = 0.25;
fn kit(lv: u8) -> Game { let mut g = fresh(SHIP, 0); g.save.up = [lv; 6]; g }
fn open_gates(g: &mut Game) { for i in gates(g) { use_part(g, i); } wait(g, 2.0, |_| false); }

/// "Safe to cut" has to be true of every room open to the valve, whatever service kit the player owns.
#[test] fn the_dump_valve_never_lies() {
    for lv in 0..5 {
        let mut g = kit(lv);
        open_gates(&mut g);
        let v = roles(&g, Role::AirValve)[0];
        g.msgs.clear();
        use_part(&mut g, v);
        assert!(wait(&mut g, 40.0, |g| g.msgs.iter().any(|m| m.0.contains("Safe to cut"))), "kit {lv}: never said it was safe");
        let worst = g.rooms.iter().map(|r| r.p).fold(0.0, f32::max);
        println!("kit {lv}: safe with {:.0} kPa at worst after {:.1} s", worst * 101.0, g.time);
        assert!(worst < BURST, "kit {lv}: {:.0} kPa left in a linked room: {:?}", worst * 101.0, g.rooms);
    }
}
#[test] fn a_shut_gate_holds_its_air() {
    let mut g = kit(2);
    let cab = g.rooms.iter().position(|r| r.name == "cab").unwrap();
    for i in gates(&g) { if g.parts[i].name != "Cab door" { use_part(&mut g, i); } }
    let v = roles(&g, Role::AirValve)[0];
    use_part(&mut g, v);
    wait(&mut g, 40.0, |g| !g.venting.contains(&true));
    assert!(g.rooms[cab].p > 0.95 && g.rooms.iter().enumerate().all(|(i, r)| i == cab || r.p < BURST), "{:?}", g.rooms);
}
/// The line stays full while any one of the four valves is open, whichever end it is at.
#[test] fn the_line_is_fed_from_both_ends() {
    let valves = roles(&fresh(SHIP, 0), Role::FuelValve);
    assert_eq!(valves.len(), 4);
    for &keep in &valves {
        let mut g = fresh(SHIP, 0);
        for &i in &valves { if i != keep { use_part(&mut g, i); } }
        g.step();
        for i in roles(&g, Role::FuelLine) { assert!(g.fed[i], "{} is not fed by the valve at {:?}", g.parts[i].name, g.parts[keep].pos); }
        let port = roles(&g, Role::Purge)[0];
        use_part(&mut g, port);
        assert!(g.purge <= 0.0, "purged with a valve open");
    }
}
/// From a spot inside the race, with the outer door open, a player can still see it and shut it.
#[test] fn the_lock_can_be_shut_from_inside() {
    let mut g = fresh(SHIP, 0);
    let race = g.rooms.iter().position(|r| r.name == "stock race").unwrap();
    let door = roles(&g, Role::Door).into_iter().find(|&i| g.parts[i].rooms.contains(&NOROOM)).unwrap();
    use_part(&mut g, door);
    wait(&mut g, 2.0, |_| false);
    assert!(g.parts[door].open > 0.99);
    let r = g.rooms[race].clone();
    let mut rng = Rng(9);
    let mut views = 0;
    for _ in 0..4000 {
        let e = v(rng.r(r.lo.x, r.hi.x), rng.r(r.lo.y, r.hi.y), rng.r(r.lo.z, r.hi.z));
        if sdf(&g, e) < 0.45 { continue; }
        if g.cast(e, rng.dir(), 6.0, false).hit == Hit::Part(door) { views += 1; }
    }
    println!("{views} lines of sight to the open door from inside");
    assert!(views > 5);
}
/// The race is the only way in: no other door opens to space, and no valve or port can be used from outside but the three at the stern.
#[test] fn one_door_and_the_last_valve_is_inside() {
    let g = fresh(SHIP, 0);
    assert_eq!(roles(&g, Role::Door).iter().filter(|&&i| g.parts[i].rooms.contains(&NOROOM)).count(), 1);
    for i in [roles(&g, Role::FuelValve), roles(&g, Role::Purge), roles(&g, Role::AirValve)].concat() {
        let c = g.ppos(i);
        let inside = g.room_at(c).is_some();
        let mut rng = Rng(3 + i as u32);
        let from_outside = (0..6000).any(|_| { let d = rng.dir(); let e = c + d * 6.0; g.room_at(e).is_none() && sdf(&g, e) > 0.5 && g.cast(e, -d, 6.5, false).hit == Hit::Part(i) && e.len() > 0.0 && !between_walls(&g, e) });
        assert_ne!(inside, from_outside, "{} at {c:?}", g.parts[i].name);
    }
}
/// A point no room covers but that is still inside the shell.
fn between_walls(g: &Game, e: V3) -> bool { [X, -X, Y, -Y].iter().all(|&d| g.cast(e, d, 30.0, false).part.is_some()) }
/// A fire on the main with everything open reaches a tank and the blast opens a full room: the reason to shut the valves first.
#[test] fn a_fuel_mistake_becomes_an_air_burst() {
    let mut g = fresh(SHIP, 0);
    g.eye = v(0.0, 60.0, 0.0);
    let k = (0..g.joints.len()).find(|&k| { let j = &g.joints[k]; j.line == Line::Fuel && g.parts[j.a].name == "Heater main" && g.parts[j.b].name == "Heater main" }).unwrap();
    let (at, was) = (g.jpos(k), g.cut_state(k));
    g.seam_cut(k, at, was);
    wait(&mut g, 40.0, |g| g.slips.iter().any(|s| s.name == "Burst a pressurised room"));
    let n: Vec<_> = g.slips.iter().map(|s| s.name).collect();
    assert!(n.contains(&"Cut a full fuel line") && n.contains(&"Blew up a fuel tank") && n.contains(&"Burst a pressurised room"), "{n:?}");
}
#[test] fn older_saves_open_it_only_if_they_earned_it() {
    let load = |save: &str, ext: &str| { let mut g = Game::new(); apply_save(&mut g, save); apply_ext(&mut g, ext); g };
    // fifteen numbers, as every build before this ship wrote them: score on Winter Assembly just enough, then one short
    let g = load("5000,1,2,3,4,0,1,95,80,50,90,96", "1,9,12000,7,7,7,7,7,255,900,800,700,680,650,31");
    assert!((0..COUNT).all(|i| g.unlocked(i)), "earned");
    assert_eq!((g.save.money, g.save.up, &g.save.best[..5], g.save.ext.score[4]), (5000, [1, 2, 3, 4, 0, 1], &[95, 80, 50, 90, 96][..], 650));
    assert!(save_ext(&g).starts_with("1,9,12000,7,7,7,7,7,255,900,800,700,680,650,"), "an older build reads the same first fourteen: {}", save_ext(&g));
    let g = load("5000,1,2,3,4,0,1,95,80,50,90,96", "1,9,12000,7,7,7,7,7,255,900,800,700,680,649,31");
    assert!(g.unlocked(4) && !g.unlocked(5), "not earned");
    // progress on this ship comes back
    let mut g = load("0,0,0,0,0,0,0,0,0,0,0,0", "1,0,0,0,0,0,0,0,0,0,0,0,0,0,63");
    (g.save.best[5], g.save.ext.orders[5], g.save.ext.score[5]) = (88, 5, 777);
    let h = load(&save_text(&g), &save_ext(&g));
    assert_eq!((h.save.best[5], h.save.ext.orders[5], h.save.ext.score[5], h.save.ext), (88, 5, 777, g.save.ext));
    assert_eq!(save_text(&h).split(',').count(), 12, "the old save keeps its twelve numbers");
}
/// One door left shut: the valve names the room still full, the last weld holding it warns, and a mistake there hurts without ending the shift.
#[test] fn a_forgotten_door_is_named_and_warned_about() {
    let mut g = fresh(SHIP, 0);
    for i in gates(&g) { if g.parts[i].name != "Cab door" { use_part(&mut g, i); } }
    g.msgs.clear();
    let v = roles(&g, Role::AirValve)[0];
    use_part(&mut g, v);
    wait(&mut g, 40.0, |g| !g.venting.contains(&true));
    let said: Vec<_> = g.msgs.iter().map(|m| m.0.clone()).collect();
    assert!(said.iter().any(|m| m.contains("cab still holds 101 kPa")) && !said.iter().any(|m| m.contains("Safe to cut")), "{said:?}");
    let cab: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].pos.z < -10.3 || g.parts[i].name == "Cab door").collect();
    let mut ks: Vec<usize> = (0..g.joints.len()).filter(|&k| cab.contains(&g.joints[k].a) != cab.contains(&g.joints[k].b)).collect();
    ks.sort_by_key(|&k| !g.joints[k].seal);
    let last = ks.pop().unwrap();
    assert!(!g.joints[last].seal, "the last weld should not be a seal, or this proves nothing");
    for k in ks { g.eye = v3far(); g.cut_joint(k); }
    assert!(g.frees_kpa(&[last]) > 80.0, "no warning on the last weld");
    g.slips.clear();
    g.suit = 100.0;
    g.eye = g.jpos(last) + v3(0.0, 0.8, 0.0);
    g.cut_joint(last);
    let burst: u32 = g.slips.iter().filter(|s| s.name == "Burst a pressurised room").map(|s| s.count).sum();
    assert!(burst == 1 && g.suit > 50.0 && g.suit < 90.0, "{burst} bursts, suit {}", g.suit);
}
/// The long dump is heard and seen the whole way, and so is wind through the race. Still air makes no draft.
#[test] fn moving_air_always_shows() {
    let mut g = fresh(SHIP, 0);
    assert!(g.drafts().is_empty());
    open_gates(&mut g);
    assert!(g.drafts().is_empty(), "equal rooms: {:?}", g.drafts());
    let v = roles(&g, Role::AirValve)[0];
    use_part(&mut g, v);
    let (mut quiet, mut n) = (0, 0);
    while g.venting.contains(&true) && n < 2400 { g.step(); n += 1; if g.drafts().is_empty() { quiet += 1; } }
    assert!(n > 600 && quiet < 60, "{quiet} silent steps of {n}");
}
/// Equal pressure on both sides pushes nothing. A full room against an empty one does.
#[test] fn a_gate_between_equal_rooms_does_not_burst() {
    for (other, bursts) in [(1.0, false), (0.0, true)] {
        let mut g = fresh(SHIP, 0);
        let i = gates(&g).into_iter().find(|&i| g.parts[i].label.contains("2 / 3")).unwrap();
        let r = g.parts[i].rooms[0] as usize;
        g.rooms[r].p = other;
        let ks: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].a == i || g.joints[k].b == i).collect();
        assert_eq!(g.frees_kpa(&ks) > 80.0, bursts);
        for k in ks { g.cut_joint(k); }
        assert_eq!(g.slips.iter().any(|s| s.name == "Burst a pressurised room"), bursts);
    }
}
/// A purge only speaks for the line it is joined to.
#[test] fn a_purge_does_not_speak_for_a_line_cut_off() {
    let mut g = fresh(SHIP, 0);
    for i in roles(&g, Role::FuelValve) { use_part(&mut g, i); }
    let port = roles(&g, Role::Purge)[0];
    let k = (0..g.joints.len()).find(|&k| { let j = &g.joints[k]; j.line == Line::Fuel && g.parts[j.a].name == "Heater main" && g.parts[j.b].name == "Heater main" }).unwrap();
    g.joints[k].alive = false;
    use_part(&mut g, port);
    g.msgs.clear();
    wait(&mut g, 6.0, |g| g.purge <= 0.0);
    let said: Vec<_> = g.msgs.iter().map(|m| m.0.clone()).collect();
    assert!(said.iter().any(|m| m.contains("still holds fuel")) && !said.iter().any(|m| m.contains("Safe to cut")), "{said:?}");
}
fn v3(x: f32, y: f32, z: f32) -> V3 { v(x, y, z) }
fn v3far() -> V3 { v(0.0, 60.0, 0.0) }
