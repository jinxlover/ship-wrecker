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
/// A clamp that rides on a machine meets no fixed clamp on the way.
#[test] fn riding_clamps_run_clear_of_fixed_ones() {
    let mut g = quiet();
    let mover = |g: &Game, i: usize| g.machines.iter().any(|m| m.plan.movers.contains(&i));
    let mut bad = std::collections::BTreeMap::new();
    let ride: Vec<usize> = (0..g.joints.len()).filter(|&k| mover(&g, g.joints[k].a) || mover(&g, g.joints[k].b)).collect();
    assert!(ride.len() >= 10);
    for t in 0..60 {
        put(&mut g, t as f32 * 0.2);
        for &k in &ride { for o in 0..g.joints.len() {
            if ride.contains(&o) { continue; }
            let (a, b) = (&g.joints[k], &g.joints[o]);
            let box_of = |j: &Joint| (j.pos, j.rot, j.half);
            let ((p, q, h), (u, w, e)) = (box_of(a), box_of(b));
            if (p - u).len() > h.len() + e.len() { continue; }
            let axes = [X, Y, Z];
            let gap = axes.iter().map(|&x| q.rot(x)).chain(axes.iter().map(|&x| w.rot(x))).map(|n| {
                let r = |q: Q, h: V3| (q.rot(X).dot(n) * h.x).abs() + (q.rot(Y).dot(n) * h.y).abs() + (q.rot(Z).dot(n) * h.z).abs();
                (p - u).dot(n).abs() - r(q, h) - r(w, e)
            }).fold(-9.0f32, f32::max);
            if gap < -0.01 {
                let name = |j: &Joint| (g.parts[j.a].name, g.parts[j.b].name);
                let e = bad.entry((k, o)).or_insert((gap, String::new()));
                if gap <= e.0 { *e = (gap, format!("{:?} at {p:.2?} meets {:?} at {u:.2?} size {e2:.2?}, {gap:.2} riding {:.2?} at {:.1} s", name(a), name(b), a.half, t as f32 * 0.2, e2 = b.half)); }
            }
        } }
    }
    assert!(bad.is_empty(), "{}", bad.values().map(|x| x.1.clone()).collect::<Vec<_>>().join("\n"));
}
/// The arms cannot be made safe from the door: nothing that stops or feeds them can be used or shot from the door, the front of the aisle or the gap between the racks.
#[test] fn arm_controls_are_hidden_from_the_front() {
    let g = quiet();
    let hidden: Vec<usize> = ["First arm stop", "Second arm stop", "Breaker", "Battery bank", "Pressure pump"].iter().flat_map(|n| (0..g.parts.len()).filter(|&i| g.parts[i].name == *n).collect::<Vec<_>>()).collect();
    assert_eq!(hidden.len(), 7);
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
/// Nor can the arms' own pressure lines be shot from the hall, where nobody is at risk.
#[test] fn arm_lines_cannot_be_shot_from_the_hall() {
    let mut rng = Rng(6);
    for beat in 0..24 {
        let mut g = quiet();
        for m in &mut g.machines { m.t = (m.t + beat as f32 * 0.5) % 12.0; }
        g.step();
        let arm = [machine(&g, "first arm"), machine(&g, "second arm")];
        let bottle = find(&g, "Arm bottle");
        let near: Vec<V3> = g.joints.iter().filter(|j| j.line == Line::Gas && j.pos.z > 2.0 && j.pos.x < 0.9 || j.a == bottle || j.b == bottle).map(|j| j.pos).collect();
        assert!(near.len() >= 5 && arm[0] != arm[1]);
        for _ in 0..3000 {
            let e = v(rng.r(-1.6, 1.9), rng.r(-3.2, 2.6), rng.r(-8.2, -4.3));
            let t = near[(rng.r(0.0, 0.999) * near.len() as f32) as usize] + v(rng.r(-0.25, 0.25), rng.r(-0.2, 0.2), rng.r(-0.15, 0.15));
            if let Hit::Joint(k) = g.cast(e, (t - e).norm(), 14.0, false).hit { let j = &g.joints[k]; assert!(j.line != Line::Gas || j.pos.z < 2.0, "{:?} can be shot from {e:?} at beat {beat}", j.pos); }
        }
    }
}
/// With both arms pinned at the far end a player can still get from either alcove to the gate.
#[test] fn pinned_arms_leave_a_way_out() {
    let mut g = quiet();
    for n in ["first arm", "second arm", "day gate"] { let m = machine(&g, n); g.machines[m].t = if n == "day gate" { 4.0 } else if n == "first arm" { 0.0 } else { 6.0 }; g.machines[m].run = Run::Creeping; }
    g.step();
    for m in &mut g.machines { m.run = Run::Pinned; }
    for x in [-1.1f32, 1.1] {
        let way = [v(x, 0.6, 3.3), v(0.0, 0.6, 3.1), v(0.0, 0.0, 0.0), v(0.35, -2.25, -2.5), v(0.35, -2.25, -5.2)];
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
    for n in ["Arm bottle", "Front bottle"] { let i = find(&g, n); assert!(g.filling(i), "{n} is not on the pump"); }
    g.parts[b].on = true;
    run(&mut g, 20.0);
    assert!(g.parts[b].content >= 0.5);
    g.parts[brk].on = false; g.nets();
    run(&mut g, 6.0);
    assert!(g.parts[b].content <= EMPTY);
    for n in ["Front bottle"] { let i = find(&g, n); assert!(g.parts[i].content > 0.9, "{n} emptied too"); }
    let (a, c) = (machine(&g, "first arm"), machine(&g, "day gate"));
    assert!(g.dead(a) && !g.dead(c));
}

/// Coming in from the open stern walk is no short cut: every way to lift an aft wall or low panel tears an arm loose while it runs.
#[test] fn the_back_way_in_is_not_free() {
    let g = quiet();
    let shell = |i: usize| ["Strongroom panel", "Back wall", "Strongroom frame"].contains(&g.parts[i].name);
    let owned = |i: usize| g.machine_of(i).is_some();
    for i in 0..g.parts.len() {
        let p = &g.parts[i];
        if !["Strongroom panel", "Back wall"].contains(&p.name) || p.pos.x.abs() < 1.0 && p.pos.z < 1.0 { continue; }
        let seams: Vec<&Joint> = g.joints.iter().filter(|j| (j.a == i || j.b == i) && shell(j.a) && shell(j.b)).collect();
        assert!(seams.iter().any(|j| owned(j.a) || owned(j.b)), "{} {} comes off for nothing", p.name, p.label);
    }
    // and it really does tear
    let mut g = quiet();
    let i = g.parts.iter().position(|p| p.label == "PANEL 01").unwrap();
    let k = g.joints.iter().position(|j| j.a == i || j.b == i).unwrap();
    g.cut_joint(k);
    let m = machine(&g, "first arm");
    assert!(g.machines[m].run == Run::Wrecked && g.score()[2] < 250);
}
/// Once the arms are dead, nothing still live sits close enough to be caught by the widest blade aimed at their lines.
#[test] fn dead_lines_keep_away_from_live_ones() {
    let mut g = quiet();
    let gas: Vec<(V3, bool)> = { let b = find(&g, "Arm bottle"); for i in 0..g.parts.len() { if g.parts[i].role == Role::Bottle && i != b { g.parts[i].content = 0.0; } }
        g.joints.iter().filter(|j| j.line == Line::Gas).map(|j| (j.pos, g.charged(j.a).is_some() || g.charged(j.b).is_some())).collect() };
    for (p, arm) in &gas { for (q, other) in &gas { if *arm && !other { assert!((*p - *q).len() > 2.2, "{p:?} is {:.2} from {q:?}", (*p - *q).len()); } } }
}
/// The arms' pins hang on the frame, which comes off last, not on a wall that may go first.
#[test] fn arm_pins_hang_on_the_frame() {
    let g = quiet();
    for n in ["First arm pin", "Second arm pin"] { let i = find(&g, n); for j in g.joints.iter().filter(|j| j.a == i || j.b == i) { let o = if j.a == i { j.b } else { j.a }; assert_eq!(g.parts[o].name, "Strongroom frame"); } }
}
/// No clamp inside the strongroom can be hit through its walls.
#[test] fn inside_clamps_stay_inside() {
    let g = quiet();
    let mut rng = Rng(9);
    for (k, j) in g.joints.iter().enumerate() {
        let inside = |i: usize| { let p = &g.parts[i]; p.style != Style::Frame && p.pos.x.abs() < 1.79 && p.pos.y.abs() < 3.39 && p.pos.z > -3.5 && p.pos.z < 4.49 };
        if !(inside(j.a) || inside(j.b)) || j.line == Line::Gas && j.pos.x > 1.7 { continue; }
        for _ in 0..200 {
            let d = rng.dir();
            let e = j.pos + d * rng.r(1.0, 5.0);
            if e.x.abs() < 2.1 && e.y.abs() < 3.7 && e.z > -3.8 && e.z < 4.8 || e.z < 0.0 && e.z < -3.4 { continue; }
            assert!(g.cast(e, -d, 14.0, false).hit != Hit::Joint(k), "{} / {} at {:?} shows outside, seen from {e:?}", g.parts[j.a].name, g.parts[j.b].name, (j.pos, j.rot, j.half));
        }
    }
}

/// What the ship is worth and what springs when cut are set by name and number elsewhere, so they are pinned down here.
#[test] fn its_value_and_loaded_beams_are_set() {
    let g = fresh(S, 0);
    for n in ["Thrust beam", "Keel girder", "Keel stay"] { let v: Vec<_> = g.parts.iter().filter(|p| p.name == n).collect(); assert!(!v.is_empty() && v.iter().all(|p| p.load), "{n} is not under load"); }
    let sum: f32 = g.parts.iter().map(|p| p.value).sum();
    assert!((sum - SHIPS[S].worth).abs() < SHIPS[S].worth * 0.02, "parts add up to {sum}");
    assert!(SHIPS.windows(2).all(|w| w[0].worth < w[1].worth), "a later ship is worth less");
    assert!((600.0..=2400.0).contains(&PAR[S]), "par {}", PAR[S]);
}

/// Follow the arm down, keeping left as the sign says, at an ordinary pace. Whoever gets through the gate reaches the handles unhurt;
/// whoever is late meets the gate, in plain sight, and never an arm further in.
#[test] fn following_the_arm_is_safe() {
    let way = [v(0.4, -2.25, -5.0), v(0.4, -2.25, -3.2), v(0.75, -2.1, 3.0), v(1.15, -1.2, 3.4)];
    for (speed, last) in [(2.5f32, 4.25f32), (3.5, 4.5)] { for k in 0..14 {
        let from = 2.0 + k as f32 * 0.25;
        let mut g = fresh(S, 0);
        for _ in 0..2000 { let t = g.time % BEAT; g.eye = way[0]; g.vel = ZERO; if t >= from && t < from + 0.03 { break; } g.step(); }
        let mut i = 1;
        for _ in 0..1200 {
            if i == way.len() || g.suit < 99.0 { break; }
            let d = way[i] - g.eye;
            if d.len() < 0.3 { i += 1; continue; }
            g.vel = d.norm() * speed;
            g.step();
        }
        assert!(g.suit > 99.0 || from > last, "hit at z {:.1}, having set off at beat {from} at {speed} m/s", g.eye.z);
        assert!(g.suit > 99.0 || g.eye.z < -3.0, "an arm, not the gate, hit a late visitor at z {:.1}", g.eye.z);
    } }
}
