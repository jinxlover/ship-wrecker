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
        assert!(g.score()[2] <= 250 - 50, "it cost nothing: {:?}", g.score());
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
    assert!(g.machines.iter().any(|m| m.run == Run::Wrecked) && g.score()[2] < 200);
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
