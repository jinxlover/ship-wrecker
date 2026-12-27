//! Machines still running: stop, pin, bleed. Walks the machines of every ship that has any.
mod common;
use common::*;
use ship_wrecker::{machines::*, math::*, ships::*, sim::*};

fn ships() -> Vec<usize> { let v: Vec<_> = (0..SHIPS.len()).filter(|&s| !build(s).machines.is_empty()).collect(); assert!(!v.is_empty()); v }
/// Points on the skin of a part standing at a pose.
fn skin(p: &Part, at: (V3, Q)) -> Vec<V3> { let (mut a, mut o) = (vec![], vec![]); for x in &p.prims { x.samples(&mut a); o.extend(a.iter().map(|l| at.0 + at.1.rot(x.pos + x.rot.rot(*l)))); } o }
fn deep(p: &Part, a: (V3, Q), q: &Part, b: (V3, Q)) -> f32 {
    if (a.0 - b.0).len() > p.radius + q.radius { return 0.0; }
    let one = |p: &Part, a, q: &Part, b: (V3, Q)| skin(p, a).into_iter().map(|w| -q.sdf(q.pos + q.rot.rot(b.1.inv(w - b.0))).0).fold(0.0f32, f32::max);
    one(p, a, q, b).max(one(q, b, p, a))
}
const STEPS: usize = 24;
fn poses(s: &Ship, m: &Machine) -> Vec<(V3, Q)> { let p = &s.parts[m.part]; (0..=STEPS).map(|i| m.pose((p.pos, p.rot), i as f32 / STEPS as f32)).collect() }

#[test] fn no_machine_can_touch_another_wherever_they_stop() {
    for s in ships() { let ship = build(s); for (i, a) in ship.machines.iter().enumerate() { for b in &ship.machines[..i] { for pa in poses(&ship, a) { for pb in poses(&ship, b) {
        let d = deep(&ship.parts[a.part], pa, &ship.parts[b.part], pb);
        assert!(d <= 0.0, "{}: the {} runs {d:.2} m into the {}", SHIPS[s].name, a.name, b.name);
    } } } } }
}
#[test] fn no_machine_runs_through_the_ship() {
    let mut bad = std::collections::BTreeMap::new();
    for s in ships() { let ship = build(s); for m in &ship.machines { for at in poses(&ship, m) { for (i, p) in ship.parts.iter().enumerate() {
        if i == m.part { continue; }
        let d = deep(&ship.parts[m.part], at, p, (p.pos, p.rot));
        if d > 0.06 { let e = bad.entry(format!("{}: the {} and {} at {:.1?}", SHIPS[s].name, m.name, p.name, p.pos)).or_insert(0.0f32); *e = e.max(d); }
    } } } }
    assert!(bad.is_empty(), "{bad:#.2?}");
}
/// There is a place to work every handle, pin and bottle where nothing ever comes near.
#[test] fn every_control_can_be_worked_out_of_reach() {
    for s in ships() {
        let g = fresh(s, 0);
        let ship = build(s);
        let near = |e: V3| ship.machines.iter().map(|m| poses(&ship, m).into_iter().map(|a| { let p = &ship.parts[m.part]; p.sdf(p.pos + p.rot.rot(a.1.inv(e - a.0))).0 }).fold(9.0f32, f32::min)).fold(9.0f32, f32::min);
        let mut all: Vec<(usize, String)> = vec![];
        for m in &g.machines { all.push((m.handle, format!("handle of the {}", m.name))); all.push((m.pin, format!("pin of the {}", m.name))); all.push((m.bottle, format!("bottle of the {}", m.name))); }
        for (i, name) in all {
            let t = g.world(i, g.parts[i].prims[0].pos);
            let mut r = Rng(5);
            let ok = (0..3000).any(|_| { let d = r.dir(); let e = t + d * r.r(1.0, 5.5); near(e) > 0.6 && sdf(&g, e) > 0.5 && g.cast(e, -d, 20.0, false).hit == Hit::Part(i) });
            assert!(ok, "{}: no safe place to work the {name}", SHIPS[s].name);
        }
    }
}
#[test] fn stop_pin_bleed_and_only_then_cut() {
    for s in ships() {
        let mut g = fresh(s, 0);
        for m in 0..g.machines.len() {
            let (h, p, b) = (g.machines[m].handle, g.machines[m].pin, g.machines[m].bottle);
            // a pin does nothing to a running machine, nor to one that halted off its mark
            assert!(g.press_machine(p) && g.machines[m].state == State::Run);
            let far = |g: &Game| { let x = &g.machines[m]; let d = x.lands(g.time) - x.mark; (if x.round { (d + 0.5).rem_euclid(1.0) - 0.5 } else { d }).abs() > x.notch * 3.0 };
            assert!(wait(&mut g, 13.0, far));
            g.press_machine(h);
            let c = g.machines[m].coast;
            wait(&mut g, c + 0.1, |_| false);
            g.press_machine(p);
            assert_eq!(g.machines[m].state, State::Halt, "pinned the {} off its mark", g.machines[m].name);
            // it can always be let go and tried again
            g.press_machine(h);
            assert!(wait(&mut g, 13.0, |g| g.machines[m].state == State::Run), "the {} never ran again", g.machines[m].name);
            pin_machine(&mut g, m);
            // nothing bleeds while the pump runs
            g.press_machine(b);
            assert!(g.pumping() && g.machines[m].state == State::Pinned && g.parts[b].content == 1.0);
        }
        assert!(g.slips.is_empty() && g.suit == 100.0, "{:?} {}", g.slips.iter().map(|x| x.name).collect::<Vec<_>>(), g.why);
    }
}
#[test] fn a_stopped_machine_creeps_off_its_mark_in_plain_time() {
    for s in ships() { for m in 0..build(s).machines.len() {
        let mut g = fresh(s, 0);
        g.eye = v(40.0, 0.0, 0.0);
        let on = |g: &Game| { let x = &g.machines[m]; let d = x.lands(g.time) - x.mark; (if x.round { (d + 0.5).rem_euclid(1.0) - 0.5 } else { d }).abs() < x.notch * 0.3 };
        assert!(wait(&mut g, 13.0, on));
        let h = g.machines[m].handle;
        g.press_machine(h);
        let c = g.machines[m].coast;
        wait(&mut g, c + 0.1, |_| false);
        let t = g.time;
        assert!(g.machines[m].marked() && wait(&mut g, 25.0, |g| !g.machines[m].marked()), "the {} never crept", g.machines[m].name);
        assert!(g.time - t > 3.5, "the {} left its mark in {:.1} s", g.machines[m].name, g.time - t);
    } }
}
#[test] fn cutting_what_holds_a_live_machine_costs_you() {
    for s in ships() { for m in 0..build(s).machines.len() {
        let mut g = fresh(s, 0);
        g.eye = v(0.0, 60.0, 0.0);
        let (part, hold) = (g.machines[m].part, g.machines[m].holds[0]);
        let worth = g.parts[part].value;
        let k = (0..g.joints.len()).find(|&k| (g.joints[k].a == hold || g.joints[k].b == hold) && ![Line::Power, Line::Fuel].contains(&g.joints[k].line)).unwrap();
        g.cut_joint(k);
        let torn: Vec<_> = g.slips.iter().filter(|x| x.name.starts_with("Tore out")).collect();
        assert!(torn.iter().any(|x| x.name == g.machines[m].torn && x.cost == 20 && x.count == 1), "{}", g.machines[m].name);
        assert!((g.parts[part].value - worth * 0.4).abs() < 1.0 && g.loose(part));
    } }
}
#[test] fn a_dead_machine_is_safe_and_a_full_bottle_is_not() {
    for s in ships() {
        let mut g = fresh(s, 0);
        make_safe(&mut g);
        for m in 0..g.machines.len() { let h = g.machines[m].holds[0]; let k = (0..g.joints.len()).find(|&k| g.joints[k].a == h || g.joints[k].b == h).unwrap(); g.cut_joint(k); }
        assert!(g.slips.is_empty(), "{:?}", g.slips.iter().map(|x| x.name).collect::<Vec<_>>());
        let mut g = fresh(s, 0);
        let b = g.machines[0].bottle;
        g.eye = g.ppos(b) + v(0.0, 1.0, 1.0);
        let k = (0..g.joints.len()).find(|&k| g.joints[k].a == b || g.joints[k].b == b).unwrap();
        g.cut_joint(k);
        assert!(g.slips.iter().any(|x| x.name == "Burst a full bottle") && g.suit < 80.0);
    }
}
/// Standing in the way of each machine for one beat hurts, and is named.
#[test] fn standing_in_the_way_is_hurt_and_named() {
    for s in ships() { let ship = build(s); for m in 0..ship.machines.len() {
        let mc = &ship.machines[m];
        let all = poses(&ship, mc);
        let free = fresh(s, 0);
        let mut r = Rng(9);
        let at = (0..60000).find_map(|_| {
            let p = &ship.parts[mc.part];
            let x = &p.prims[(r.f() * p.prims.len() as f32) as usize];
            let a = all[(r.f() * all.len() as f32) as usize];
            let e = a.0 + a.1.rot(x.pos + x.rot.rot(v(r.r(-1.0, 1.0) * x.half.x, r.r(-1.0, 1.0) * x.half.y, r.r(-1.0, 1.0) * x.half.z)));
            let out = p.sdf(e).0;
            (out > 0.6 && sdf(&free, e) > 0.5).then_some(e)
        }).unwrap_or_else(|| panic!("nowhere to stand in the way of the {}", mc.name));
        let mut g = fresh(s, 0);
        g.time = 0.0;
        g.eye = at;
        for _ in 0..800 { g.step(); if !g.slips.is_empty() { break; } if g.vel.len() < 0.05 { g.eye = at; } }
        assert!(g.slips.iter().any(|x| x.name == mc.struck) && g.suit < 90.0, "the {} did not hurt: {:?}", mc.name, g.slips.iter().map(|x| x.name).collect::<Vec<_>>());
    } }
}
