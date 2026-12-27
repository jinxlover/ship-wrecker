//! Plain Walnut: its machines, what can be seen of their controls from where, and the way out.
mod common;
use common::*;
use ship_wrecker::{machines::*, math::*, ships::*, sim::*};

const S: usize = 6;
fn run(g: &mut Game, secs: f32) { for _ in 0..(secs * 60.0) as i32 { g.step(); } }
fn quiet() -> Game { let mut g = fresh(S, 0); g.eye = v(0.0, 30.0, 0.0); g }
fn put(g: &mut Game, t: f32) { for m in &mut g.machines { m.run = Run::Creeping; m.t = t; } g.step(); }
fn find(g: &Game, n: &str) -> usize { g.parts.iter().position(|p| p.name == n).unwrap_or_else(|| panic!("no {n}")) }
fn machine(g: &Game, n: &str) -> usize { g.machines.iter().position(|m| m.plan.name == n).unwrap_or_else(|| panic!("no {n}")) }
fn deep(g: &Game, i: usize, k: usize) -> f32 {
    let (p, q) = (&g.parts[i], &g.parts[k]);
    if (p.pos - q.pos).len() > p.radius + q.radius { return 0.0; }
    let (mut pts, mut d) = (vec![], 0.0f32);
    for x in &p.prims { x.samples(&mut pts); for l in &pts { d = d.max(-q.sdf(p.pos + p.rot.rot(x.pos + x.rot.rot(*l))).0); } }
    d
}

/// Nothing on the ship is ever in a machine's way. Machines are also checked against each other at every pair of moments.
#[test] fn machines_run_clear_of_everything() {
    let mut g = quiet();
    let mut bad = std::collections::BTreeMap::new();
    let mut at: Vec<Vec<Part>> = vec![];
    for k in 0..120 {
        put(&mut g, k as f32 * 0.1);
        for m in &g.machines { for &i in &m.plan.movers { for o in 0..g.parts.len() {
            if m.plan.movers.contains(&o) { continue; }
            let d = deep(&g, i, o).max(deep(&g, o, i));
            if d > 0.03 { let e = bad.entry((g.parts[i].name, g.parts[o].name)).or_insert((d, k)); if d > e.0 { *e = (d, k); } }
        } } }
        if k % 4 == 0 { at.push(g.machines.iter().map(|m| g.parts[m.plan.movers[0]].clone()).collect()); }
    }
    assert!(bad.is_empty(), "{bad:#?}");
    let mut pts = vec![];
    for a in &at { for b in &at { for x in 0..5 { for y in 0..5 { if x == y { continue; }
        for u in &a[x].prims { u.samples(&mut pts); for l in &pts { assert!(b[y].sdf(a[x].pos + a[x].rot.rot(u.pos + u.rot.rot(*l))).0 > 0.0, "{} meets {}", a[x].name, b[y].name); } }
    } } } }
}
/// The arms cannot be made safe from the door: nothing that stops or feeds them can be used or shot from the door, the front of the aisle or the gap between the racks.
#[test] fn arm_controls_are_hidden_from_the_front() {
    let g = quiet();
    let hidden: Vec<usize> = ["Arm 1 stop", "Arm 2 stop", "Breaker", "Battery bank", "Pressure pump"].iter().flat_map(|n| (0..g.parts.len()).filter(|&i| g.parts[i].name == *n).collect::<Vec<_>>()).collect();
    assert_eq!(hidden.len(), 6);
    let mut rng = Rng(5);
    let mut seen = 0;
    for _ in 0..9000 {
        let e = v(rng.r(-1.75, 1.75), rng.r(-3.3, 3.3), rng.r(-8.0, -0.3));
        if g.parts.iter().any(|p| (e - p.pos).len() < p.radius + 0.42 && p.sdf(e).0 < 0.4) { continue; }
        seen += 1;
        for &i in &hidden {
            let t = g.parts[i].pos + v(rng.r(-0.2, 0.2), rng.r(-0.3, 0.3), 0.1);
            let a = g.cast(e, (t - e).norm(), 14.0, false);
            assert!(a.hit != Hit::Part(i), "{} can be reached from {e:?}", g.parts[i].name);
        }
    }
    assert!(seen > 500, "only {seen} places tried");
}
/// With both arms pinned at the far end a player can still get from either alcove to the gate.
#[test] fn pinned_arms_leave_a_way_out() {
    let mut g = quiet();
    for n in ["first arm", "second arm", "day gate"] { let m = machine(&g, n); g.machines[m].t = if n == "day gate" { 4.0 } else if n == "first arm" { 0.0 } else { 6.0 }; g.machines[m].run = Run::Creeping; }
    g.step();
    for m in &mut g.machines { m.run = Run::Pinned; }
    for x in [-1.1f32, 1.1] {
        let way = [v(x, 0.6, 3.3), v(0.0, 0.6, 3.1), v(0.0, 0.0, 0.0), v(0.0, -2.3, -2.5), v(0.0, -2.3, -5.2)];
        for w in way.windows(2) { for k in 0..=40 {
            let e = w[0].lerp(w[1], k as f32 / 40.0);
            for p in &g.parts { let d = p.sdf(e).0; assert!(d > 0.42, "{} is {d:.2} m from the way out at {e:?}", p.name); }
        } }
    }
}
/// Pin, breaker, bleed. The arm bottle will not empty while the pump is live, and each bottle stands alone.
#[test] fn the_pump_keeps_the_bottles_full() {
    let mut g = quiet();
    let (b, brk) = (find(&g, "Arm bottle"), find(&g, "Breaker"));
    for m in &mut g.machines { m.run = Run::Pinned; }
    for n in ["Arm bottle", "Gate bottle", "Bridge bottle"] { let i = find(&g, n); assert!(g.filling(i), "{n} is not on the pump"); }
    g.parts[b].on = true;
    run(&mut g, 20.0);
    assert!(g.parts[b].content >= 0.5);
    g.parts[brk].on = false; g.nets();
    run(&mut g, 6.0);
    assert!(g.parts[b].content <= EMPTY);
    for n in ["Gate bottle", "Bridge bottle"] { let i = find(&g, n); assert!(g.parts[i].content > 0.9, "{n} emptied too"); }
    let (a, c) = (machine(&g, "first arm"), machine(&g, "day gate"));
    assert!(g.dead(a) && !g.dead(c));
}
