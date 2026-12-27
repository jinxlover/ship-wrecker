//! Machines still running: their reach, the stop, pin and bleed order, and what happens to anyone who skips it.
mod common;
use common::*;
use ship_wrecker::{machines::*, math::*, ships::*, sim::*};

const S: usize = 5;
fn quiet() -> Game { let mut g = fresh(S, 0); g.eye = v(0.0, 30.0, 0.0); g }
fn find(g: &Game, n: &str) -> usize { g.machines.iter().position(|m| m.plan.name == n).unwrap_or_else(|| panic!("no {n}")) }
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
