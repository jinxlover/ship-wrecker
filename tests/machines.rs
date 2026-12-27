//! Machines still running: their reach, the stop, pin and bleed order, and what happens to anyone who skips it.
mod common;
use common::*;
use ship_wrecker::{machines::*, math::*, ships::*, sim::*};

const S: usize = 5;
fn quiet() -> Game { let mut g = fresh(S, 0); g.eye = v(0.0, 30.0, 0.0); g }
/// Put every machine on the ship somewhere on its path by hand.
fn put(g: &mut Game, t: f32) { for m in &mut g.machines { m.run = Run::Creeping; m.t = t; } g.step(); }
/// How deep part `i` sits in part `k`.
fn deep(g: &Game, i: usize, k: usize) -> f32 {
    let (p, q) = (&g.parts[i], &g.parts[k]);
    if (p.pos - q.pos).len() > p.radius + q.radius { return 0.0; }
    let (mut pts, mut d) = (vec![], 0.0f32);
    for x in &p.prims { x.samples(&mut pts); for l in &pts { d = d.max(-q.sdf(p.pos + p.rot.rot(x.pos + x.rot.rot(*l))).0); } }
    d
}

/// Follow every machine through a whole beat: nothing on the ship is ever in its way.
#[test] fn machines_clear_the_ship_at_every_place() {
    let mut g = quiet();
    let mut bad = std::collections::BTreeMap::new();
    for k in 0..120 {
        put(&mut g, k as f32 * 0.1);
        for m in &g.machines { for &i in &m.plan.movers { for o in 0..g.parts.len() {
            if m.plan.movers.contains(&o) { continue; }
            let d = deep(&g, i, o).max(deep(&g, o, i));
            if d > 0.05 { let e = bad.entry((g.parts[i].name, g.parts[o].name)).or_insert((d, k)); if d > e.0 { *e = (d, k); } }
        } } }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
/// Stopped at any two moments, no machine can touch another: their whole sweeps are checked, not just the shared beat.
#[test] fn no_machine_can_touch_another() {
    let mut g = quiet();
    let mut at = vec![];
    for k in 0..48 { put(&mut g, k as f32 * 0.25); at.push(g.machines.iter().map(|m| m.plan.movers.iter().map(|&i| g.parts[i].clone()).collect::<Vec<_>>()).collect::<Vec<_>>()); }
    let mut pts = vec![];
    for a in &at { for b in &at { for x in 0..5 { for y in 0..5 { if x == y { continue; }
        for p in &a[x] { for q in &b[y] {
            if (p.pos - q.pos).len() > p.radius + q.radius { continue; }
            for u in &p.prims { u.samples(&mut pts); for l in &pts { assert!(q.sdf(p.pos + p.rot.rot(u.pos + u.rot.rot(*l))).0 > 0.0, "{} meets {}", p.name, q.name); } }
        } }
    } } } }
}
/// The boxes used for warnings and for the scripted player hold the machine at every moment.
#[test] fn the_reach_holds_the_whole_sweep() {
    let mut g = quiet();
    let mut pts = vec![];
    for k in 0..240 {
        put(&mut g, k as f32 * 0.05);
        for m in &g.machines { for &i in &m.plan.movers { let p = &g.parts[i]; for x in &p.prims { x.samples(&mut pts); for l in &pts { assert!(m.in_reach(p.pos + p.rot.rot(x.pos + x.rot.rot(*l)), 0.08), "{} leaves its reach", p.name); } } } }
    }
}

fn count(g: &Game, name: &str) -> u32 { g.slips.iter().find(|x| x.name == name).map_or(0, |x| x.count) }
fn slips(g: &Game) -> Vec<&'static str> { g.slips.iter().map(|x| x.name).collect() }
/// Run the clock with the player held far away.
fn run(g: &mut Game, secs: f32) { g.eye = v(0.0, 30.0, 0.0); let e = g.eye; for _ in 0..(secs * 60.0) as usize { g.eye = e; g.vel = ZERO; g.step(); } }
/// A seam of a given machine: the first one that holds a mover to something fixed.
fn hold(g: &Game, m: usize) -> usize { let p = &g.machines[m].plan; (0..g.joints.len()).find(|&k| { let j = &g.joints[k]; j.alive && (p.movers.contains(&j.a) != p.movers.contains(&j.b)) && (p.holds.contains(&j.a) || p.holds.contains(&j.b)) }).unwrap() }

/// Done in the right order nothing goes wrong, and only then is a machine dead.
#[test] fn stop_pin_bleed_costs_nothing() {
    let mut g = fresh(S, 0);
    make_safe(&mut g);
    assert!((0..5).all(|m| g.dead(m)), "something is still live");
    assert!(g.slips.is_empty(), "the safe way was punished: {:?}", slips(&g));
    let was: Vec<V3> = g.machines.iter().map(|m| g.parts[m.plan.movers[0]].pos).collect();
    run(&mut g, 30.0);
    for (m, w) in g.machines.iter().zip(was) { assert!((g.parts[m.plan.movers[0]].pos - w).len() < 1e-4, "{} moved while pinned", m.plan.name); }
    for m in 0..5 { let k = hold(&g, m); g.cut_joint(k); }
    assert!(g.slips.is_empty(), "cutting a dead machine was punished: {:?}", slips(&g));
}
/// Neither the breaker nor the handle nor the pin alone makes a machine safe.
#[test] fn every_shortcut_tears_a_machine_loose() {
    for m in 0..5 { for step in 0..4 {
        let mut g = fresh(S, 0);
        if step >= 1 { for i in roles(&g, Role::Breaker) { use_part(&mut g, i); } }
        if step == 2 { let i = g.machines[m].plan.stop; use_part(&mut g, i); assert!(wait(&mut g, 5.0, |g| g.machines[m].run == Run::Creeping)); }
        if step == 3 { pin_machine(&mut g, m); }
        assert!(!g.dead(m));
        g.eye = v(0.0, 30.0, 0.0);
        let (k, n) = (hold(&g, m), g.machines[m].plan.broke);
        let worth = g.parts[g.machines[m].plan.movers[0]].value;
        g.cut_joint(k);
        assert_eq!(count(&g, n), 1, "{n} after {step} steps: {:?}", slips(&g));
        assert_eq!(g.machines[m].run, Run::Wrecked);
        assert!(g.parts[g.machines[m].plan.movers[0]].value < worth * 0.5, "a torn machine keeps its price");
        assert_eq!(g.safety(), 80, "a torn machine costs 20 points of safety");
    } }
}
/// A stopped machine is not a locked one: it creeps out of its notch, and the pin is refused there.
#[test] fn a_stopped_machine_creeps_off_its_mark() {
    for m in 0..5 {
        let mut g = quiet();
        let (stop, pin) = (g.machines[m].plan.stop, g.machines[m].plan.pin);
        while !(g.machines[m].lined_up() && !g.machines[m].plan.place(g.machines[m].t + 0.4).eq(&g.machines[m].place())) { g.step(); }
        g.machine_press(stop);
        run(&mut g, 2.0);
        let a = g.machines[m].place();
        assert_eq!(g.machines[m].run, Run::Creeping);
        let mut secs = 0.0;
        run(&mut g, 0.5);
        assert!(g.machines[m].place() != a, "{} stands still", g.machines[m].plan.name);
        while g.machines[m].lined_up() { run(&mut g, 0.5); secs += 0.5; assert!(secs < 60.0, "{} never leaves its mark", g.machines[m].plan.name); }
        use_pin(&mut g, pin);
        assert_eq!(g.machines[m].run, Run::Creeping, "{} took a pin off its mark", g.machines[m].plan.name);
        // it can always be tried again
        g.machine_press(stop);
        assert_eq!(g.machines[m].run, Run::Running, "{} did not start again", g.machines[m].plan.name);
        run(&mut g, 26.0);
        assert!((g.machines[m].t - g.time % BEAT).abs() < 0.05, "it came back out of step");
        pin_machine(&mut g, m);
    }
}
/// The valve is locked until every machine on the bottle is pinned, and a running pump keeps it half full.
#[test] fn a_bottle_empties_only_last() {
    let mut g = fresh(S, 0);
    let b = roles(&g, Role::Bottle);
    for &i in &b { assert!(g.machine_use(i).is_none() && g.machine_note(i).contains("Pin the"), "offered a valve that is locked"); g.machine_press(i); assert!(!g.parts[i].on, "bled while its machines were free"); }
    for m in 0..5 { pin_machine(&mut g, m); }
    use_part(&mut g, b[0]);
    run(&mut g, 20.0);
    assert!(g.parts[b[0]].content > 0.4, "the pump lost");
    assert!(!g.dead(0));
    for i in roles(&g, Role::Breaker) { use_part(&mut g, i); }
    run(&mut g, 6.0);
    assert!(g.parts[b[0]].content <= EMPTY && g.dead(0) && !g.dead(1));
}
/// Cutting a charged line bursts it, ruins what was not pinned, and costs.
#[test] fn a_charged_line_bursts() {
    let mut g = quiet();
    let k = (0..g.joints.len()).find(|&k| g.joints[k].line == Line::Gas).unwrap();
    g.cut_joint(k);
    assert_eq!(count(&g, "Cut a pressure line"), 1);
    assert!(g.machines.iter().any(|m| m.run == Run::Wrecked));
    assert!(g.safety() <= 60, "a burst line and what it ruins cost safety: {}", g.safety());
}
/// Standing in the way hurts every time, throws the player clear, and is never fatal in one go. Every machine is tried from every side of its reach.
#[test] fn machines_hit_and_never_trap() {
    let mut r = Rng(5);
    let mut hits = [0u32; 5];
    for k in 0..600 {
        let m = k % 5;
        let mut g = quiet();
        run(&mut g, r.r(0.0, BEAT));
        let (c, h) = { let q = &g.machines[m].reach; q[(r.r(0.0, 1.0) * q.len() as f32) as usize % q.len()] };
        let e = c + v((h.x + 0.3) * r.r(-1.0, 1.0), (h.y + 0.3) * r.r(-1.0, 1.0), (h.z + 0.3) * r.r(-1.0, 1.0));
        if sdf(&g, e) < 0.43 { continue; }
        g.eye = e; g.vel = ZERO;
        for _ in 0..(BEAT * 60.0) as usize { g.step(); assert!(g.phase == Phase::Play, "killed in one beat at {e:?} by the {}", g.machines[m].plan.name); }
        for _ in 0..60 { g.step(); }
        assert!(sdf(&g, g.eye) > 0.2, "left inside something after the {} at {e:?}: {:.2}", g.machines[m].plan.name, sdf(&g, g.eye));
        if count(&g, g.machines[m].plan.struck) > 0 { hits[m] += 1; assert!(g.suit <= 86.0); }
    }
    // the gate only has room to hit someone inside its doorway, so stand there while it is open
    for (x, y) in [(0.0, -0.1), (0.15, 0.1), (-0.1, -0.3), (0.2, -0.2)] {
        let mut g = quiet();
        while (g.time % BEAT - 3.0).abs() > 0.02 { g.step(); }
        g.eye = v(x, y, 4.05); g.vel = ZERO;
        for _ in 0..180 { g.step(); }
        hits[3] += count(&g, "Hit by the gate");
        assert!(g.phase == Phase::Play && sdf(&g, g.eye) > 0.2, "the gate shut on someone and kept them: {:.2} at {:?}", sdf(&g, g.eye), g.eye);
    }
    assert!(hits.iter().all(|&n| n > 3), "some machines never hit anyone: {hits:?}");
}
/// The rule for each ship is its own: nothing here touches the other five.
#[test] fn other_ships_have_no_machines() { for s in 0..5 { let g = fresh(s, 0); assert!(g.machines.is_empty() && g.machine_count() == [0, 0]); } }

/// Pulling the handle without looking is not enough on most machines: the pin only goes in for someone who watched the beat.
#[test] fn the_beat_matters() {
    let mut blind = vec![];
    for m in 0..5 {
        let hit = (0..48).filter(|k| { let mut g = quiet(); run(&mut g, 0.05 + *k as f32 * 0.25); let h = g.machines[m].plan.stop; g.machine_press(h); run(&mut g, 4.0); g.machines[m].run == Run::Creeping && g.machines[m].lined_up() }).count();
        blind.push(hit * 100 / 48);
    }
    println!("blind pulls that work: {blind:?}%");
    assert!(blind[0] > 35, "the first machine should be the plain case: {blind:?}");
    assert!(blind[1..].iter().all(|&n| n < 50), "{blind:?}");
}
/// One careless moment is one mishap: no second fine for flying off fast, and at most one hit a beat.
#[test] fn one_hit_is_paid_for_once() {
    for (x, y, z) in [(-0.78, -0.18, -2.4), (0.0, 0.3, 0.0), (0.5, 0.2, 0.4), (1.33, -0.35, -0.65)] {
        let mut g = quiet();
        g.eye = v(x, y, z); g.vel = ZERO; g.key(6, true);
        for _ in 0..(BEAT * 60.0) as usize { g.step(); }
        assert_eq!(count(&g, "Hit something at speed"), 0, "fined twice at {x} {y} {z}: {:?}", slips(&g));
        assert!(g.suit >= 50.0, "{x} {y} {z}: {} {:?} {:?}", g.suit, slips(&g), g.msgs);
        assert!(g.slips.iter().all(|s| s.count == 1), "{:?}", slips(&g));
    }
}
/// The blade warns before any cut that would let a live machine go, however far from the machine it is.
#[test] fn no_cut_frees_a_machine_without_a_warning() {
    let mut r = Rng(8);
    for _ in 0..25 {
        let mut g = quiet();
        g.eye = v(0.0, 30.0, 0.0);
        // only the machines are left to go wrong
        for x in &mut g.rooms { x.p = 0.0; }
        for p in &mut g.parts { if p.role == Role::Breaker { p.on = false; } if matches!(p.role, Role::Tank | Role::FuelLine) { p.content = 0.0; } p.load = false; }
        g.nets();
        let mut live: Vec<usize> = (0..g.joints.len()).collect();
        while !live.is_empty() {
            let k = live.swap_remove((r.r(0.0, 1.0) * live.len() as f32) as usize % live.len());
            if !g.joints[k].alive || g.machine_risk(&[k]).is_some() { continue; }
            let name = format!("{} / {}", g.parts[g.joints[k].a].name, g.parts[g.joints[k].b].name);
            g.cut_joint(k); g.step();
            assert!(g.machines.iter().all(|m| m.run == Run::Running) && count(&g, "Cut a pressure line") == 0, "{name} gave no warning: {:?}", slips(&g));
        }
    }
}
/// Tearing everything loose has to score well below doing it properly.
#[test] fn brute_force_costs_salvage_too() {
    let mut g = fresh(S, 0);
    g.eye = v(0.0, 30.0, 0.0);
    for m in 0..5 { let k = hold(&g, m); g.cut_joint(k); }
    println!("tearing all five loose loses {:.0} of {:.0}", g.lost, g.total);
    assert!(g.lost > g.total * 0.08);
}

/// The hammer's own bottle is out of reach until the floor or the belly is opened, and until it is empty the tower stays live.
#[test] fn the_hammer_keeps_its_pressure_until_the_pit_is_open() {
    let mut g = fresh(S, 0);
    for m in 0..5 { pin_machine(&mut g, m); }
    let b = g.machines[2].plan.bottle;
    let q = g.parts[b].prims[0];
    let ends: Vec<V3> = [-1.0, 0.0, 1.0].iter().map(|k| g.world(b, q.pos + q.rot.rot(Z) * (q.half.z * k))).collect();
    assert!(ends.iter().all(|&t| (0..4).all(|s| vantage(&g, t, Hit::Part(b), 5 + s).is_none())), "the bottle shows without opening anything");
    for i in roles(&g, Role::Breaker) { use_part(&mut g, i); }
    run(&mut g, 60.0);
    assert!(!g.dead(2) && g.standing(2).contains("bottle 4"), "{}", g.standing(2));
    open_pit(&mut g);
    use_part(&mut g, b);
    run(&mut g, 6.0);
    assert!(g.dead(2) && g.slips.is_empty());
}
/// The hammer order is for a whole hammer.
#[test] fn a_torn_hammer_fills_no_order() {
    for torn in [false, true] {
        let mut g = fresh(S, 0);
        if !torn { make_safe(&mut g); }
        let k = hold(&g, 2);
        g.cut_joint(k);
        let head = g.machines[2].plan.movers[0];
        for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == head || g.joints[k].b == head) { g.cut_joint(k); } }
        let (b, bay) = (g.parts[head].body, g.parts[head].bay as usize);
        g.bodies[b].pos = g.bays[bay].pos;
        run(&mut g, 0.1);
        assert!(!g.parts[head].alive, "the hammer was not taken in");
        assert_eq!(g.jobs[0], !torn as u32);
    }
}
/// A seam that slides into line in the very step of the shot was never marked, so the shot may not tear a machine loose.
#[test] fn a_shot_does_not_do_what_the_marks_never_showed() {
    for shown in [false, true] {
        let mut g = fresh(S, 0);
        let (k, e) = (0..g.joints.len()).filter(|&k| g.machine_risk(&[k]).is_some_and(|r| r.0 == 4)).find_map(|k| vantage(&g, g.jpos(k), Hit::Joint(k), 9).map(|e| (k, e))).unwrap();
        g.eye = e;
        for _ in 0..240 { let t = g.jpos(k); aim_at(&mut g, t); g.eye = e; g.vel = ZERO; g.step(); if g.marked.contains(&k) { break; } }
        assert!(g.marked.contains(&k), "the seam was never marked");
        if !shown { g.marked.clear(); }
        g.input.laser = true;
        g.step();
        assert_eq!(g.joints[k].alive, !shown);
    }
}

/// Everything the page is told, once a step, for a player held at one spot.
fn told(g: &mut Game, e: V3, steps: usize, mut f: impl FnMut(&Game, &str)) {
    let mut s = String::new();
    for _ in 0..steps { g.eye = e; g.vel = ZERO; g.suit = 100.0; g.step(); s.clear(); ship_wrecker::state(g, &mut s); f(g, &s); }
}
/// The page reads this text as JSON. Rust writes some letters in a way JSON does not know, and one of them stops the game.
#[test] fn the_page_can_read_every_word() {
    let mut seen = std::collections::BTreeSet::new();
    for m in 0..5 {
        for state in 0..3 {
            let mut g = quiet();
            if state == 1 { g.machine_press(g.machines[m].plan.stop); }
            if state == 2 { pin_machine(&mut g, m); }
            let (c, _) = g.machines[m].reach[0];
            told(&mut g, c, (BEAT * 60.0) as usize, |_, s| {
                assert!(!s.contains("\\u{"), "not JSON: {}", &s[s.find("\\u{").unwrap().saturating_sub(60)..][..80]);
                let t = s.split("\"near\":\"").nth(1).unwrap(); seen.insert(t[..t.find('"').unwrap()].to_string());
            });
        }
    }
    for w in ["", "Moves in 1\u{a0}s", "Moving now", "Not pinned", "In reach of the hammer", "In reach of the rake"] { assert!(seen.iter().any(|t| if w.is_empty() { t.is_empty() } else { t.contains(w) }), "never said {w:?}: {seen:#?}"); }
}
/// Before any shot that would let a live machine go the page gets words, not only a colour: on the blade, on the part, and on a plate that carries a handle.
#[test] fn every_warning_has_words() {
    let clip = |s: &str, k: &str| { let t = s.split(k).nth(1).unwrap_or_default(); t[..t.find('"').unwrap_or(0)].to_string() };
    let look = |g: &mut Game, t: V3, e: V3| { g.eye = e; for _ in 0..8 { aim_at(g, t); g.eye = e; g.vel = ZERO; g.step(); } let mut s = String::new(); ship_wrecker::state(g, &mut s); s };
    // a seam of a machine, and a line under pressure
    for (kind, word) in [(4, "Stop it, pin it"), (5, "Line under pressure")] {
        let mut g = fresh(S, 0);
        let (k, e) = (0..g.joints.len()).filter(|&k| g.machine_risk(&[k]).is_some_and(|r| r.0 == kind) && (kind == 5 || !g.machines.iter().any(|m| m.plan.movers.contains(&g.joints[k].a) || m.plan.movers.contains(&g.joints[k].b)))).find_map(|k| vantage(&g, g.jpos(k), Hit::Joint(k), 9).map(|e| (k, e))).unwrap();
        let t = g.jpos(k);
        let s = look(&mut g, t, e);
        assert!(g.marked.contains(&k));
        assert!(clip(&s, "\"why\":\"").contains(word), "{}", clip(&s, "\"why\":\""));
    }
    // the machine itself under the crosshair
    let mut g = fresh(S, 0);
    let i = g.machines[2].plan.holds.iter().copied().find(|&i| vantage(&g, g.world(i, g.parts[i].prims[0].pos), Hit::Part(i), 9).is_some()).unwrap();
    let t = g.world(i, g.parts[i].prims[0].pos);
    let e = vantage(&g, t, Hit::Part(i), 9).unwrap();
    assert!(clip(&look(&mut g, t, e), "\"note\":\"").contains("hammer is running"));
    // a plate with a live handle on it, looked at where no seam is marked
    let mut found = false;
    for i in 0..g.parts.len() {
        if g.carries(i).is_none() || g.machine_of(i).is_some() { continue; }
        for seed in 0..60 {
            let q = g.parts[i].prims[0];
            let mut r = Rng(seed + 1);
            let t = g.world(i, q.pos + q.rot.rot(v(q.half.x * r.r(-0.8, 0.8), q.half.y * r.r(-0.8, 0.8), q.half.z * r.r(-0.8, 0.8))));
            let Some(e) = vantage(&g, t, Hit::Part(i), seed + 5) else { continue };
            let s = look(&mut g, t, e);
            if g.marked.is_empty() && g.aim.part == Some(i) && g.split_at(i, g.aim.n, g.aim.p).is_some() { assert!(clip(&s, "\"why\":\"").contains("carries a live handle"), "{}: {}", g.parts[i].name, clip(&s, "\"why\":\"")); found = true; break; }
        }
    }
    assert!(found, "no plate with a live handle could be split");
}
/// A shift has every machine heard before and as it moves; behind the menu they are silent.
#[test] fn machines_are_heard_in_a_shift_and_not_in_the_menu() {
    for shift in [true, false] {
        let mut g = quiet();
        if !shift { g.menu(S); }
        let mut heard = std::collections::BTreeSet::new();
        for _ in 0..(BEAT * 60.0) as usize { g.eye = v(0.0, 30.0, 0.0); g.vel = ZERO; g.ev.clear(); g.step(); for e in &g.ev { heard.insert((e.name, e.k)); } }
        for m in 0..5u8 {
            assert_eq!(heard.contains(&("hiss", m)), shift, "machine {m}: {heard:?}");
            assert_eq!(heard.contains(&("slam", m)) || heard.contains(&("seat", m)), shift, "machine {m}: {heard:?}");
        }
    }
}
/// The bill for each accident: safety, and the suit of whoever is next to it.
#[test] fn accidents_cost_safety_and_hurt() {
    // struck
    let mut g = quiet();
    g.eye = v(0.0, 0.3, 0.0); g.vel = ZERO; g.key(6, true);
    for _ in 0..(BEAT * 60.0) as usize { g.step(); }
    assert_eq!((count(&g, "Hit by the hammer"), g.safety()), (1, 90), "{:?}", slips(&g));
    // torn loose beside the player, and far away
    for near in [true, false] {
        let mut g = quiet();
        let k = hold(&g, 0);
        let at = g.ppos(g.machines[0].plan.movers[0]);
        if near { g.eye = at + v(0.0, 1.6, 0.0); }
        g.cut_joint(k);
        assert_eq!(g.suit < 90.0, near, "torn loose, near {near}: suit {}", g.suit);
        // a pipe that bursts
        let mut g = quiet();
        let k = (0..g.joints.len()).find(|&k| g.joints[k].line == Line::Gas).unwrap();
        if near { g.eye = g.jpos(k) + v(0.0, 2.0, 0.0); }
        g.cut_joint(k);
        assert_eq!(g.suit < 90.0, near, "burst, near {near}: suit {}", g.suit);
    }
}
/// Under the hammer there is nowhere to be pushed, so the player is thrown out from between it and the anvil.
#[test] fn the_hammer_throws_you_out_from_under_it() {
    for (x, y, z) in [(0.12, 0.76, 0.65), (-0.28, 0.73, 0.45)] {
        let mut g = quiet();
        g.eye = v(x, y, z); g.vel = ZERO;
        for _ in 0..(BEAT * 60.0) as usize { g.step(); if g.fling.is_some() { break; } }
        assert!(g.fling.is_some() && count(&g, "Hit by the hammer") == 1, "never thrown from {x} {y} {z}");
        for _ in 0..30 { g.step(); }
        assert!(!g.machines[2].in_reach(g.eye, 0.0) && sdf(&g, g.eye) > 0.4, "left at {:?}", g.eye);
    }
}
/// Salvage left where a machine passes is batted away, marked down and fined once.
#[test] fn salvage_in_a_reach_is_batted() {
    let mut g = quiet();
    for m in [0, 1, 3, 4] { pin_machine(&mut g, m); }
    let i = g.parts.iter().position(|p| p.name == "Pit cover").unwrap();
    for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i) { g.cut_joint(k); } }
    let b = g.parts[i].body;
    assert!(!g.bodies[b].fixed && g.slips.is_empty());
    let (c, _) = g.machines[2].reach[0];
    let (worth, mut hit) = (g.parts[i].value, false);
    for _ in 0..(BEAT * 120.0) as usize {
        g.eye = v(0.0, 30.0, 0.0); g.vel = ZERO;
        if !hit { let d = c - g.ppos(i); g.bodies[b].pos += d; g.bodies[b].vel = ZERO; }
        g.step();
        hit |= count(&g, "Left salvage in a machine's reach") > 0;
    }
    assert!(hit && g.safety() == 95 && g.parts[i].value < worth * 0.8, "{:?} {} of {worth}", slips(&g), g.parts[i].value);
}
/// Pressure stops at a pump's check valve, so cutting the pump off a pinned line is a leak from its own bottle only.
#[test] fn a_pump_holds_pressure_back() {
    let g = quiet();
    let (pumps, bottles) = (roles(&g, Role::Pump), roles(&g, Role::Bottle));
    assert!(!pumps.is_empty());
    for &p in &pumps { assert!(g.charged(p).is_none(), "{} is under pressure", g.parts[p].name); }
    // with one bottle charged at a time, no part is ever behind two of them
    let mut owner = vec![None; g.parts.len()];
    for &b in &bottles {
        let mut g = quiet();
        for &o in &bottles { if o != b { g.parts[o].content = 0.0; } }
        for i in 0..g.parts.len() { if g.charged(i).is_some() { assert_eq!(owner[i], None, "{} hangs on two bottles", g.parts[i].name); owner[i] = Some(b); } }
    }
}
/// Taking half a plate off with a live handle on it takes the machine with it, and a bottle cut free while it is charged goes off.
#[test] fn splitting_and_freeing_live_gear_costs() {
    let mut done = 0;
    for m in 0..5 { for i in quiet().machines[m].plan.holds.clone() {
        let mut g = quiet();
        let q = g.parts[i].prims[0];
        let t = g.world(i, q.pos);
        let Some(e) = vantage(&g, t, Hit::Part(i), 5) else { continue };
        g.eye = e; aim_at(&mut g, t); g.step();
        // a clean cut through the plate itself, with no seam on the line
        if !g.marked.is_empty() || g.aim.part != Some(i) || g.split_at(i, g.aim.n, g.aim.p).is_none() { continue; }
        let n = g.parts.len();
        g.input.laser = true; g.step();
        if g.parts.len() == n { continue; }
        assert_eq!((g.machines[m].run, count(&g, g.machines[m].plan.broke)), (Run::Wrecked, 1), "splitting {} was free", g.parts[i].name);
        done += 1;
    } }
    assert!(done > 1, "only {done} plates could be split");
    let mut g = quiet();
    let b = roles(&g, Role::Bottle)[0];
    for j in &mut g.joints { if j.a == b || j.b == b { j.alive = false; } }
    g.rebuild(0, ZERO);
    assert!(g.loose(b));
    run(&mut g, 0.1);
    assert_eq!((count(&g, "Cut a pressure line"), g.parts[b].content), (1, 0.0));
}
/// The pin is driven by hand: from outside arm's length the prompt says so and nothing happens.
#[test] fn a_pin_needs_the_player_close() {
    let mut g = quiet();
    let (stop, pin) = (g.machines[0].plan.stop, g.machines[0].plan.pin);
    let t = g.ppos(pin);
    let e = (1..9).find_map(|k| vantage(&g, t, Hit::Part(pin), k).filter(|e| (*e - t).len() > PIN_RANGE + 1.0)).expect("no clear view of the pin from afar");
    while !g.machines[0].lined_up() || g.machines[0].plan.place(g.machines[0].t + 0.4) == g.machines[0].place() { g.step(); }
    g.machine_press(stop);
    for _ in 0..1800 { if g.machines[0].run == Run::Creeping && g.machines[0].lined_up() { break; } g.step(); }
    g.eye = e; g.vel = ZERO; aim_at(&mut g, t); g.step();
    assert!(g.machines[0].lined_up() && g.aim.t > PIN_RANGE, "{}", g.aim.t);
    assert!(g.usable().is_some_and(|u| u.1.contains("Get closer")), "{:?}", g.usable());
    g.press_use();
    assert_eq!(g.machines[0].run, Run::Creeping, "pinned from {:.1} m", g.aim.t);
}
/// The tower's columns carry the hammer, so they spring like every other loaded member.
#[test] fn the_tower_columns_are_loaded() { let g = quiet(); let c: Vec<_> = g.parts.iter().filter(|p| p.name == "Tower column").collect(); assert!(c.len() >= 2 && c.iter().all(|p| p.load)); }
/// Once the slip is printed nothing more goes on it.
#[test] fn nothing_is_fined_after_the_shift() {
    let mut g = quiet();
    let h = g.machines[2].plan.stop;
    for j in &mut g.joints { if j.a == h || j.b == h { j.alive = false; } }
    g.rebuild(0, ZERO);
    g.finish("");
    let was = g.score();
    for _ in 0..600 { g.step(); }
    assert_eq!((g.safety(), g.score()), (100, was), "{:?}", slips(&g));
}

/// Over the anvil two reaches overlap. Before the blow the page names the hammer, not the drawer that slides past below it.
#[test] fn under_the_hammer_the_hammer_is_named() {
    for e in [v(0.0, -0.3, 0.0), v(0.0, -0.4, -0.9), v(0.0, 0.3, 0.0)] {
        let mut g = quiet();
        while g.time % BEAT > 0.02 { g.step(); }
        let mut n = 0;
        for _ in 0..240 { g.eye = e; g.vel = ZERO; g.step(); let t = g.time % BEAT; if t > 1.0 && t < 3.95 { n += 1; let w = g.machine_near(); assert!(w.starts_with("In reach of the hammer. Moves in"), "{t:.1} s at {e:?}: {w}"); } }
        assert!(n > 150);
    }
}
/// A machine on its way to its mark says how long that takes, and says so when starting it again is quicker.
#[test] fn the_wait_for_a_mark_is_told() {
    let (mut short, mut long) = (0, 0);
    for m in 0..5 { for k in 0..12 {
        let mut g = quiet();
        run(&mut g, k as f32);
        let h = g.machines[m].plan.stop;
        g.machine_press(h);
        while g.machines[m].run == Run::Slowing { run(&mut g, 0.05); }
        let s = g.standing(m);
        let told: Option<f32> = s.split(' ').zip(s.split(' ').skip(1)).find(|x| x.1.starts_with('s') && x.0.parse::<f32>().is_ok()).map(|x| x.0.parse().unwrap());
        let Some(told) = told else { continue };
        if s.contains("Wait for it") { short += 1; } else { assert!(s.contains("Let it run") && told > 15.0, "{s}"); long += 1; }
        let mut real = 0.0;
        while !g.machines[m].lined_up() { run(&mut g, 0.1); real += 0.1; assert!(real < 90.0, "never came: {s}"); }
        assert!((real - told).abs() < 3.0, "{s} It took {real:.0}");
    } }
    assert!(short > 2 && long > 2, "{short} {long}");
}
/// The console's flags follow the five machines, and the last bottle is named with its place.
#[test] fn the_console_and_the_list_say_what_is_left() {
    let mut g = fresh(S, 0);
    let desk = g.parts.iter().position(|p| p.name == "Hammer console").unwrap();
    let flag = |g: &Game, m: u32| (g.parts[desk].param[1] as u32 / 5u32.pow(m)) % 5;
    g.step();
    assert!((0..5).all(|m| flag(&g, m) == 0) && g.to_bleed().is_empty());
    for m in 0..5 { pin_machine(&mut g, m); g.step(); assert_eq!(flag(&g, m as u32), 2); }
    for i in roles(&g, Role::Breaker) { use_part(&mut g, i); }
    for i in roles(&g, Role::Bottle) { if g.parts[i].label != "4" { use_part(&mut g, i); run(&mut g, 6.0); } }
    assert_eq!((0..5).map(|m| flag(&g, m)).collect::<Vec<_>>(), [3, 3, 2, 3, 3]);
    assert_eq!(g.to_bleed(), "bottle 4, under the anvil");
    let k = hold(&g, 2);
    g.cut_joint(k); g.step();
    assert_eq!(flag(&g, 2), 4);
}
