//! Sober Witness: the promises its design makes. Cover works, the boom can turn, the drive pushes straight.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*};
use witness::{boom, ROUTE, STUCK, WHICH};

fn named(g: &Game, n: &str) -> Vec<usize> { (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.parts[i].name == n).collect() }
/// Is there lead on the straight line between two points?
fn lead_between(g: &Game, a: V3, b: V3) -> bool {
    let lead = named(g, "Lead slab");
    let n = 400;
    (1..n).any(|i| { let p = a.lerp(b, i as f32 / n as f32); lead.iter().any(|&k| g.parts[k].sdf(g.bodies[g.parts[k].body].rot.inv(p - g.bodies[g.parts[k].body].pos)).0 < 0.0) })
}
/// Take the front window out, seams and all.
fn open_front(g: &mut Game) -> usize {
    let w = named(g, "Cabin window").into_iter().min_by(|&a, &b| g.ppos(a).z.total_cmp(&g.ppos(b).z)).unwrap();
    g.parts[w].alive = false;
    for j in &mut g.joints { if j.a == w || j.b == w { j.alive = false; } }
    w
}
/// The two clamps that hold the fork on the gate.
fn clamps(g: &Game) -> Vec<usize> { (0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; [g.parts[j.a].name, g.parts[j.b].name] == ["Fallen stay", "Tube gate"] }).collect() }

#[test] fn both_clamps_can_be_shot_from_behind_the_lead() {
    let mut g = fresh(WHICH, 0);
    open_front(&mut g);
    let (src, cl) = (boom(STUCK), clamps(&g));
    assert_eq!(cl.len(), 2);
    let (mut good, mut lit, mut all) = (vec![], 0, 0);
    for x in -4..=4 { for y in 0..=16 { for z in 0..=6 {
        let e = v(x as f32 * 0.1, 0.2 + y as f32 * 0.05, -1.0 + z as f32 * 0.1);
        if sdf(&g, e) < 0.47 { continue; }
        let see = cl.iter().all(|&k| { let d = (g.jpos(k) - e).norm(); g.cast(e, d, LASER_RANGE, false).hit == Hit::Joint(k) });
        let dark = lead_between(&g, src, e) && lead_between(&g, src, e - Y * 0.4);
        all += 1;
        if see && dark { good.push(e); } else if see { lit += 1; }
    } } }
    let (lo, hi) = good.iter().fold((1e9f32, -1e9f32), |a, e| (a.0.min(e.y), a.1.max(e.y)));
    println!("{} good spots of {all}, {lit} see the clamps but are lit; heights {lo:.2} to {hi:.2}", good.len());
    assert!(good.len() >= 40 && hi - lo >= 0.3, "too few safe spots: {}", good.len());
    assert!(lit > 0, "leaning up should put the player in the light");
}
#[test] fn the_boom_can_turn_to_every_side() {
    let ship = build(WHICH);
    let own = ["Boom truss", "Arm truss", "Boom foot", "Arm spar", "End spar", "Scatter tray", "Tray stay", "Source shoe", "Source tube", "Tube gate", "Gate guard", "Tube bracket", "Bent bracket", "Source flask", "Flask plug", "Boom weight", "Fallen stay"];
    let (mine, rest): (Vec<_>, Vec<_>) = ship.parts.iter().partition(|p| own.contains(&p.name));
    let mut pts = vec![];
    let mut cloud = vec![];
    for p in mine.iter() { for x in &p.prims { x.samples(&mut pts); for l in &pts { cloud.push((p.name, p.pos + p.rot.rot(x.pos + x.rot.rot(*l)))); } } }
    let (mut bad, mut stay) = (vec![], false);
    for a in 0..180 {
        let q = Q::axis(Y, a as f32 * 0.0349);
        for (n, p) in &cloud {
            let w = q.rot(*p);
            for r in &rest {
                if (w - r.pos).len() > r.radius + 0.05 || r.name == "Slew ring" { continue; }
                if r.sdf(w).0 < 0.02 { if *n == "Fallen stay" { stay = true } else if *n == "Gate guard" && (64..=116).contains(&a) { /* the last 50 degrees either side of straight back: the source never needs to point at the store */ } else { bad.push(format!("{n} hits {} at {} degrees", r.name, a * 2)); } }
            }
        }
    }
    bad.sort(); bad.dedup();
    assert!(bad.is_empty(), "{} of them: {:?}", bad.len(), &bad[..bad.len().min(12)]);
    assert!(stay, "the fallen stay is meant to jam it");
}
#[test] fn the_drive_pushes_through_the_middle_of_the_weight() {
    let ship = build(WHICH);
    let m: f32 = ship.parts.iter().map(|p| p.mass).sum();
    let c = ship.parts.iter().fold(ZERO, |a, p| a + p.pos * p.mass) * (1.0 / m);
    let n = ship.parts.iter().find(|p| p.name == "Drive nozzle").unwrap();
    let d = n.rot.rot(Z);
    let off = (c - n.pos).off(d).len();
    println!("mass {:.1} t, middle at {c:?}, thrust line misses by {off:.2} m", m / 1000.0);
    assert!(off < 0.3, "{off:.2} m off, middle at {c:?}");
}
#[test] fn the_source_runs_along_the_tube() {
    let ship = build(WHICH);
    assert!((ROUTE.path[0] - boom(STUCK)).len() < 1e-3);
    for w in ROUTE.path.windows(2) { for k in 0..=20 {
        let p = w[0].lerp(w[1], k as f32 / 20.0);
        let d = ship.parts.iter().filter(|q| q.name == "Source tube" || q.name == "Source flask").map(|q| q.sdf(p).0).fold(9.0f32, f32::min);
        assert!(d < 0.25, "{p:?} is {d:.2} m from the tube");
    } }
}
/// From outside, no dark place has a view of the clamps. The window, over the lead, is where the job is done.
#[test] fn the_guard_leaves_no_free_shot_from_outside() {
    let g = fresh(WHICH, 0);
    let cl = clamps(&g);
    let (mut dark, mut lit, mut all) = (vec![], vec![], 0);
    let n = 28;
    for x in -n..=n { for y in -n..=n { for z in -n..=n {
        let e = v(x as f32, y as f32, z as f32) * 0.5 + boom(v(0.8, -0.4, -3.1));
        if g.rooms[0].has(e) || sdf(&g, e) < 0.42 { continue; }
        all += 1;
        for &k in &cl {
            let d = g.jpos(k) - e;
            if d.len() > LASER_RANGE { continue; }
            // the middle of the clamp and points towards its edges
            if ![ZERO, X * 0.3, -X * 0.3, Y * 0.12, -Y * 0.12].iter().any(|o| g.cast(e, (d + boom(*o)).norm(), LASER_RANGE, false).hit == Hit::Joint(k)) { continue; }
            if g.dose_at(e, usize::MAX) < 0.0025 { dark.push(e); } else { lit.push(g.dose_at(e, usize::MAX)); }
        }
    } } }
    let mut from = std::collections::BTreeMap::<(i32, i32), u32>::new();
    for e in &dark { let d = Q::axis(Y, -witness::YAW).rot(*e - boom(v(0.8, -0.43, -3.1))).norm(); *from.entry(((d.x.atan2(-d.z).to_degrees() / 15.0).round() as i32 * 15, (d.y.asin().to_degrees() / 15.0).round() as i32 * 15)).or_default() += 1; }
    println!("from (turn off the bow, height): {from:?}");
    println!("{all} places outside: {} dark ones see a clamp, {} lit ones do, at {:.2} %/s or more. {:?}", dark.len(), lit.len(), lit.iter().fold(9.9f32, |a, &b| a.min(b)) * 100.0, &dark[..dark.len().min(6)]);
    lit.sort_by(f32::total_cmp);
    println!("lit ones, %/s: tenth {:.2}, half {:.2}", lit[lit.len() / 10] * 100.0, lit[lit.len() / 2] * 100.0);
    assert!(dark.is_empty(), "{} free shots", dark.len());
}
#[test] fn the_hatch_waits_for_the_valve() {
    let mut g = fresh(WHICH, 0);
    let h = roles(&g, Role::Door).into_iter().find(|&i| g.parts[i].name == "Roof hatch").unwrap();
    use_part(&mut g, h);
    assert!(!g.parts[h].on && g.rooms[0].p > 0.9);
    for i in roles(&g, Role::AirValve) { use_part(&mut g, i); }
    assert!(wait(&mut g, 12.0, |g| g.rooms[0].p < 0.02));
    use_part(&mut g, h);
    assert!(g.parts[h].on);
}
#[test] fn losing_the_way_home_is_said_once_and_at_once() {
    let said = |g: &Game| g.msgs.iter().filter(|m| m.0.contains("cannot be wound home any more")).count();
    for name in ["Source crank", "Crank desk", "Source flask", "Source tube"] {
        let mut g = fresh(WHICH, 0);
        g.eye = v(0.0, 40.0, 40.0);
        for _ in 0..60 { g.vel = ZERO; g.step(); }
        assert_eq!(said(&g), 0);
        let i = named(&g, name)[0];
        for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i) { g.cut_joint(k); } }
        for _ in 0..60 { g.vel = ZERO; g.step(); }
        assert_eq!(said(&g), 1, "{name}");
    }
}
/// Take the lead off first and the film in the store pays for it.
#[test] fn the_lead_is_what_keeps_the_film_good() {
    let secs = |bare: bool| {
        let mut g = fresh(WHICH, 0);
        if bare { for i in named(&g, "Lead slab") { g.parts[i].alive = false; } }
        roles(&g, Role::Film).iter().map(|&i| ship_wrecker::rays::FOG / g.dose_at(g.ppos(i), i)).fold(1e9f32, f32::min)
    };
    let (kept, bare) = (secs(false), secs(true));
    println!("film lasts {kept:.0} s, or {bare:.0} s without the slabs");
    assert!(kept > SHIPS[WHICH].par * 2.0 && bare < SHIPS[WHICH].par * 0.5);
}
/// The crank on screen turns while the source winds, and nothing else on the desk does.
#[test] fn the_crank_turns_as_it_winds() {
    use ship_wrecker::render::{Frame, TEXELS};
    let mut g = fresh(WHICH, 0);
    let turn = |g: &Game, n: &str| {
        let i = g.parts.iter().position(|p| p.name == n).unwrap();
        let mut f = Frame { ents: vec![], cuts: vec![], lamps: vec![] };
        f.draw(g);
        let k = (g.joints.len() * 2 + i) * TEXELS * 4;
        [f.ents[k], f.ents[k + 1], f.ents[k + 2], f.ents[k + 3]]
    };
    let far = |a: [f32; 4], b: [f32; 4]| 1.0 - (0..4).map(|i| a[i] * b[i]).sum::<f32>().abs();
    let (c, d) = (turn(&g, "Source crank"), turn(&g, "Crank desk"));
    g.rad.s += 0.2;
    assert!(far(c, turn(&g, "Source crank")) > 0.1, "the crank stands still");
    assert!(far(d, turn(&g, "Crank desk")) < 1e-5, "the desk turns");
}
