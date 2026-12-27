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
    let own = ["Boom truss", "Arm truss", "Boom foot", "Arm spar", "End spar", "Scatter tray", "Stay post", "Tray stay", "Source shoe", "Source tube", "Tube gate", "Gate guard", "Tube bracket", "Source flask", "Flask plug", "Boom weight", "Fallen stay"];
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
