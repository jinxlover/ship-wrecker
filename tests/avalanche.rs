//! Slow Avalanche: its five machines, where they may be worked from, and what is owed to anyone who rushes them.
mod common;
use common::*;
use ship_wrecker::{machines::*, math::*, ships::*, sim::*};

const S: usize = AVALANCHE;
fn quiet() -> Game { let mut g = fresh(S, 0); g.eye = v(0.0, 60.0, 0.0); g }
fn skin(p: &Part, at: (V3, Q)) -> Vec<V3> { let (mut a, mut o) = (vec![], vec![]); for x in &p.prims { x.samples(&mut a); o.extend(a.iter().map(|l| at.0 + at.1.rot(x.pos + x.rot.rot(*l)))); } o }
fn deep(p: &Part, a: (V3, Q), q: &Part, b: (V3, Q)) -> f32 {
    if (a.0 - b.0).len() > p.radius + q.radius { return 0.0; }
    let one = |p: &Part, a, q: &Part, b: (V3, Q)| skin(p, a).into_iter().map(|w| -q.sdf(q.pos + q.rot.rot(b.1.inv(w - b.0))).0).fold(0.0f32, f32::max);
    one(p, a, q, b).max(one(q, b, p, a))
}
/// Every place a machine can stand, whatever the others do.
fn poses(s: &Ship, m: &Plan) -> Vec<(V3, Q)> { let p = &s.parts[m.movers[0]]; (0..=24).map(|i| m.path.at(p.pos, p.rot, i as f32 / 24.0)).collect() }

#[test] fn no_machine_can_touch_another_wherever_they_stop() {
    let ship = build(S);
    assert_eq!(ship.machines.len(), 5);
    for (i, a) in ship.machines.iter().enumerate() { for b in &ship.machines[..i] { for pa in poses(&ship, a) { for pb in poses(&ship, b) {
        let d = deep(&ship.parts[a.movers[0]], pa, &ship.parts[b.movers[0]], pb);
        assert!(d <= 0.0, "the {} runs {d:.2} m into the {}", a.name, b.name);
    } } } }
}
#[test] fn no_machine_runs_through_the_ship() {
    let mut bad = std::collections::BTreeMap::new();
    let ship = build(S);
    for m in &ship.machines { for at in poses(&ship, m) { for (i, p) in ship.parts.iter().enumerate() {
        if i == m.movers[0] { continue; }
        let d = deep(&ship.parts[m.movers[0]], at, p, (p.pos, p.rot));
        if d > 0.06 { let e = bad.entry(format!("the {} and {} at {:.1?}", m.name, p.name, p.pos)).or_insert(0.0f32); *e = e.max(d); }
    } } }
    assert!(bad.is_empty(), "{bad:#.2?}");
}
/// There is a place to work every handle, pin and bottle where nothing ever comes near, close enough to use it.
#[test] fn every_control_can_be_worked_out_of_reach() {
    let g = quiet();
    let ship = build(S);
    let near = |e: V3| ship.machines.iter().map(|m| poses(&ship, m).into_iter().map(|a| { let p = &ship.parts[m.movers[0]]; p.sdf(p.pos + p.rot.rot(a.1.inv(e - a.0))).0 }).fold(9.0f32, f32::min)).fold(9.0f32, f32::min);
    for m in &ship.machines { for (i, far, what) in [(m.stop, 5.5, "handle"), (m.pin, PIN_RANGE - 0.1, "pin"), (m.bottle, 5.5, "bottle")] {
        let t = g.world(i, g.parts[i].prims[0].pos);
        let mut r = Rng(5);
        let ok = (0..4000).any(|_| { let d = r.dir(); let e = t + d * r.r(0.8, far); near(e) > 0.6 && sdf(&g, e) > 0.5 && g.reached(e, 0.42).is_none() && g.cast(e, -d, 20.0, false).hit == Hit::Part(i) });
        assert!(ok, "no safe place to work the {what} of the {}", m.name);
    } }
}
/// Stopped on its mark, a machine stays there long enough to reach the pin, and does not stay for good.
#[test] fn a_stopped_machine_creeps_off_its_mark_in_fair_time() {
    for m in 0..5 {
        let mut g = quiet();
        let e = g.eye;
        let on = |g: &Game| { let x = &g.machines[m]; (x.plan.place(x.t + x.plan.slow * 0.5) - x.plan.mark).abs() * x.plan.path.len() < 0.12 };
        let run = |g: &mut Game, secs: f32, done: &dyn Fn(&Game) -> bool| { for i in 0..(secs * 60.0) as usize { if done(g) { return i as f32 / 60.0; } g.eye = e; g.vel = ZERO; g.step(); } panic!("the {} took over {secs} s", g.machines[m].plan.name) };
        run(&mut g, 13.0, &on);
        let h = g.machines[m].plan.stop;
        g.machine_press(h);
        run(&mut g, 4.0, &|g| g.machines[m].run == Run::Creeping);
        assert!(g.machines[m].lined_up(), "the {} missed its mark", g.machines[m].plan.name);
        let t = run(&mut g, 30.0, &|g| !g.machines[m].lined_up());
        assert!(t > 3.5, "the {} left its mark in {t:.1} s", g.machines[m].plan.name);
        println!("{} stays on its mark for {t:.1} s", g.machines[m].plan.name);
    }
}
/// The breaker stops the pump, and nothing else does: bled with the pump running, a bottle stays half full. Only the bow stands apart.
#[test] fn the_bow_can_be_made_dead_alone_and_the_rest_waits_for_the_breaker() {
    let mut g = quiet();
    let (bow, line, stern) = (g.machines[1].plan.bottle, g.machines[0].plan.bottle, g.machines[4].plan.bottle);
    for m in [1, 2] { pin_machine(&mut g, m); }
    use_part(&mut g, bow);
    assert!(wait(&mut g, 10.0, |g| g.dead(1) && g.dead(2)), "the bow is still live");
    assert!([0, 3, 4].iter().all(|&m| g.machines[m].run == Run::Running));
    // the whole hold and jaw house can now be worked, while the line runs on behind them
    let n = g.slips.len();
    for name in ["Bow lid", "Sweep hub", "Jaw bearing", "Side door wall"] { let i = g.parts.iter().position(|p| p.name == name).unwrap(); let k = g.joints.iter().position(|j| j.alive && (j.a == i || j.b == i)).unwrap(); assert_eq!(g.machine_state(i), 0, "{name}"); g.cut_joint(k); }
    assert_eq!(g.slips.len(), n);
    for m in [0, 3, 4] { pin_machine(&mut g, m); }
    assert!(g.filling(line) && g.filling(stern) && !g.filling(bow));
    for i in [line, stern] { g.machine_press(i); }
    g.eye = v(0.0, 60.0, 0.0);
    wait(&mut g, 8.0, |_| false);
    assert!([line, stern].iter().all(|&i| g.parts[i].content > 0.3) && [0, 3, 4].iter().all(|&m| !g.dead(m)));
    let k = roles(&g, Role::Breaker)[0];
    use_part(&mut g, k);
    assert!(wait(&mut g, 10.0, |g| (0..5).all(|m| g.dead(m))), "still live with the breaker open");
    assert!(g.slips.is_empty() && g.suit == 100.0, "{:?} {}", g.slips.iter().map(|x| x.name).collect::<Vec<_>>(), g.why);
}
/// No few cuts send a great piece of the ship adrift: with every keel butt cut, bow and stern still stand in their clamps.
#[test] fn the_keel_can_be_parted_without_losing_an_end() {
    let mut g = quiet();
    for m in &mut g.machines { m.run = Run::Pinned; }
    let keel: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].name == "Keel box").collect();
    for k in 0..g.joints.len() { let j = &g.joints[k]; if keel.contains(&j.a) && keel.contains(&j.b) { g.cut_joint(k); } }
    let loose = (0..g.parts.len()).filter(|&i| g.loose(i)).count();
    assert!(loose == 0, "{loose} parts adrift");
    // each end stands in a clamp of its own: cut every seam but the ones on those three lengths of keel, and all three are still held
    let own: Vec<usize> = keel.iter().copied().filter(|&i| g.parts[i].anchor).collect();
    for k in 0..g.joints.len() { let j = &g.joints[k]; if !own.contains(&j.a) && !own.contains(&j.b) { g.cut_joint(k); } }
    let held: Vec<f32> = own.iter().filter(|&&i| !g.loose(i)).map(|&i| g.ppos(i).z).collect();
    assert!(held.len() == 3 && held[0] < -8.0 && held[1].abs() < 6.0 && held[2] > 6.0, "held at {held:.1?}");
    // and a yard beam comes up under each
    for i in &own { let p = g.ppos(*i) - Y * (g.parts[*i].half.y + 0.1); assert!(g.yard.iter().any(|(c, h)| { let d = p - *c; d.x.abs() <= h.x && d.y.abs() <= h.y && (d.z.abs() - h.z) <= g.parts[*i].half.z }), "nothing under the keel at {p:.1?}"); }
}
/// Fly in a straight line at a pace anyone can hold, bumping into whatever is really there. True on arrival.
fn fly(g: &mut Game, to: V3, secs: f32) -> bool {
    for _ in 0..(secs * 60.0) as usize {
        let d = to - g.eye;
        if d.len() < 0.15 { return true; }
        let want = d.norm() * (d.len() * 2.0).min(2.0);
        g.vel += (want - g.vel).limit(4.0 / 60.0);
        g.step();
    }
    false
}
/// The wheel is a door: stop it on its mark, go through its pocket, pin it from the far side, open the breaker. No other way in is used.
#[test] fn the_wheel_can_be_stopped_flown_through_and_pinned() {
    let mut g = fresh(S, 0);
    let (stop, pin) = (g.machines[4].plan.stop, g.machines[4].plan.pin);
    let here = v(-0.7, 0.35, 8.05);
    // three seconds into its beat the pocket has come to rest at the bottom
    g.eye = here;
    assert!(wait(&mut g, 26.0, |g| (g.machines[4].t % 12.0 - 3.0).abs() < 0.05));
    let at = g.world(stop, g.parts[stop].prims[0].pos);
    aim_at(&mut g, at);
    g.step();
    assert!(g.usable().is_some_and(|u| u.0 == stop), "the handle is out of reach from beside the pocket");
    g.press_use();
    assert!(wait(&mut g, 4.0, |g| g.machines[4].run == Run::Creeping));
    let from = g.time;
    assert!(fly(&mut g, v(0.0, 0.4, 8.1), 3.0) && fly(&mut g, v(0.0, 0.4, 9.9), 3.0), "stuck in the pocket at {:?}", g.eye);
    assert!(fly(&mut g, v(-1.6, 0.6, 10.5), 3.0));
    let at = g.world(pin, g.parts[pin].prims[0].pos);
    aim_at(&mut g, at);
    g.step();
    g.press_use();
    assert_eq!(g.machines[4].run, Run::Pinned, "{:?}", g.msgs.last());
    println!("through the pocket and pinned in {:.1} s", g.time - from);
    let k = roles(&g, Role::Breaker)[0];
    assert!(fly(&mut g, v(0.0, 0.4, 9.9), 3.0) && fly(&mut g, v(0.4, 0.4, 10.05), 3.0));
    let at = g.world(k, g.parts[k].prims[0].pos);
    aim_at(&mut g, at);
    g.step();
    g.press_use();
    g.step();
    assert!(!roles(&g, Role::Coil).iter().any(|&i| g.powered(i)), "the breaker is still shut");
    assert!(g.slips.is_empty() && g.suit == 100.0, "{:?} {}", g.slips.iter().map(|x| x.name).collect::<Vec<_>>(), g.why);
}
/// Nobody loses a handle or a pin without being told: cut the plate it stands on free, seam by seam, and the last one is marked and costs safety.
#[test] fn what_carries_a_live_control_is_marked_and_costs_you() {
    let g0 = quiet();
    for m in 0..5 { for i in [g0.machines[m].plan.stop, g0.machines[m].plan.pin] {
        let mut g = quiet();
        let j = g.joints.iter().find(|j| j.a == i || j.b == i).unwrap();
        let on = if j.a == i { j.b } else { j.a };
        let own = |j: &Joint| [j.a, j.b].iter().any(|k| g0.machines.iter().any(|m| m.plan.stop == *k || m.plan.pin == *k || m.plan.bottle == *k));
        let mut seams: Vec<usize> = (0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; (j.a == on || j.b == on) && !own(j) }).collect();
        // the pump lines hold on to the wall through the bottles that stand on it
        seams.extend((0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; j.line == Line::Gas && [j.a, j.b].iter().any(|&b| g.parts[b].role == Role::Bottle) }));
        let mut told = false;
        for k in seams {
            let risk = g.machine_risk(&[k]).is_some();
            let was = g.slips.len();
            g.cut_joint(k);
            g.step();
            let paid = g.slips.len() > was && g.slips.iter().any(|x| x.cost == 20);
            if g.loose(i) || paid { assert!(risk, "{} came away unmarked", g.parts[on].name); assert!(paid, "{} was cut for free", g.parts[on].name); told = true; break; }
        }
        assert!(told, "{} never came away", g.parts[on].name);
    } }
}
/// The coils reach no control: nobody is arced while working a pin, a handle or the breaker from in front.
#[test] fn arcs_stay_clear_of_every_control() {
    let g = quiet();
    let hoops = roles(&g, Role::Coil);
    let front = |i: usize, d: f32| { let p = &g.parts[i]; g.ppos(i) + p.rot.rot(Z) * d };
    let mut all: Vec<V3> = g.machines.iter().flat_map(|m| [(m.plan.stop, 1.6), (m.plan.pin, 1.6)]).map(|(i, d)| front(i, d)).collect();
    let k = roles(&g, Role::Breaker)[0];
    all.push(g.ppos(k) + Z * 1.6);
    for e in all { for &c in &hoops { let (d, r) = ((g.ppos(c) - e).len(), ship_wrecker::systems::arc_reach(&g.parts[c])); assert!(d > r + 0.2, "an arc reaches {e:?}: {d:.2} m from a hoop that reaches {r:.2} m"); } }
}
/// A crush is always shown before it lands: anywhere a machine can strike, the display has already named it.
#[test] fn every_blow_is_announced() {
    let mut g = quiet();
    let ship = build(S);
    let mut r = Rng(31);
    let (mut n, mut quiet_hits) = (0, vec![]);
    for m in &ship.machines { let p = &ship.parts[m.movers[0]]; for at in poses(&ship, m) { let pts = skin(p, at); for _ in 0..12 {
        let e = pts[(r.f() * pts.len() as f32) as usize % pts.len()] + r.dir() * 0.41;
        n += 1;
        g.eye = e;
        if g.machine_near().is_empty() { quiet_hits.push((m.name, e)); }
    } } }
    assert!(n > 1000 && quiet_hits.is_empty(), "{} of {n} unannounced, such as {:.1?}", quiet_hits.len(), quiet_hits.first());
}
#[test] fn cutting_what_holds_a_live_machine_costs_you() {
    let ship = build(S);
    let want: [&[&str]; 5] = [&["Kicker rail", "Kicker rail", "Kicker ram"], &["Sweep hub"], &["Jaw bearing", "Jaw bearing"], &["Trough floor"; 3], &["Wheel yoke"]];
    for (m, w) in ship.machines.iter().zip(want) { let mut h: Vec<_> = m.holds.iter().map(|&i| ship.parts[i].name).collect(); h.sort(); assert_eq!(h, w, "what holds the {}", m.name); }
    for m in 0..5 {
        for h in quiet().machines[m].plan.holds.clone() {
            let mut g = quiet();
            let (part, name) = (g.machines[m].plan.movers[0], g.machines[m].plan.broke);
            let worth = g.parts[part].value;
            let k = (0..g.joints.len()).find(|&k| g.joints[k].a == h || g.joints[k].b == h).unwrap();
            g.cut_joint(k);
            assert!(g.slips.iter().any(|x| x.name == name && x.cost == 20 && x.count == 1) && g.loose(part) && (g.parts[part].value - worth * 0.4).abs() < 1.0, "{name}: {:?}", g.slips.iter().map(|x| x.name).collect::<Vec<_>>());
        }
    }
}
/// Standing in the way of each machine for one beat hurts, and is named.
#[test] fn standing_in_the_way_is_hurt_and_named() {
    let ship = build(S);
    for (m, mc) in ship.machines.iter().enumerate() {
        let all = poses(&ship, mc);
        // the wheel can only catch someone who is in its pocket while it waits, so look while it does
        let t0 = if mc.name == "loader wheel" { 4.0 } else { 0.0 };
        let mut free = quiet();
        free.time = t0;
        free.step();
        let mut r = Rng(9);
        let p = &ship.parts[mc.movers[0]];
        let mut spots = vec![];
        for _ in 0..60000 {
            let x = &p.prims[(r.f() * p.prims.len() as f32) as usize];
            let a = all[(r.f() * all.len() as f32) as usize];
            let e = a.0 + a.1.rot(x.pos + x.rot.rot(v(r.r(-1.0, 1.0) * x.half.x, r.r(-1.0, 1.0) * x.half.y, r.r(-1.0, 1.0) * x.half.z)));
            if sdf(&free, e) > 0.5 { spots.push(e); if spots.len() > 5 { break; } }
        }
        assert!(!spots.is_empty(), "nowhere to stand in the way of the {}", mc.name);
        let hurt = spots.iter().any(|&at| { let mut g = quiet(); g.time = t0; for _ in 0..760 { g.eye = at; g.vel = ZERO; g.step(); if g.slips.iter().any(|x| x.name == g.machines[m].plan.struck) { return g.suit < 90.0; } } false });
        assert!(hurt, "the {} did not hurt", mc.name);
    }
}
/// What the sign says about a stopped machine is true: a wait is short and as long as it says, and otherwise it tells you to try again.
#[test] fn the_sign_never_asks_for_a_long_wait() {
    let (mut short, mut again) = (0, 0);
    for m in 0..5 { for k in 0..24 {
        let mut g = quiet();
        let e = g.eye;
        g.time = k as f32 * 0.5;
        for x in &mut g.machines { x.t = g.time; }
        let go = |g: &mut Game| { g.eye = e; g.vel = ZERO; g.step(); };
        go(&mut g);
        let h = g.machines[m].plan.stop;
        g.machine_press(h);
        for _ in 0..240 { if g.machines[m].run == Run::Creeping { break; } go(&mut g); }
        let say = ship_wrecker::ships::avalanche::how_long(&g, g.standing(m));
        assert!(!say.contains("Wait for it"), "{say}");
        if say.contains("too far") { again += 1; }
        if let Some(i) = say.find("Wait ") {
            let s: f32 = say[i + 5..].split(' ').next().unwrap().parse().unwrap();
            let mut n = 0.0;
            while !g.machines[m].lined_up() && n < 60.0 { go(&mut g); n += 1.0 / 60.0; }
            assert!(s <= 15.0 && (n - s).abs() < 1.6, "said {s} s, took {n:.1}: {say}");
            short += 1;
        }
    } }
    assert!(short > 3 && again > 20, "{short} {again}");
}
