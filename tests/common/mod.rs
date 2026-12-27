#![allow(dead_code)]
//! Helpers shared by the native tests.
use ship_wrecker::{math::*, melt::*, ships::*, sim::*};

pub fn fresh(s: usize, lv: u8) -> Game { let mut g = Game::new(); g.save.ext.open = 62; g.save.up = [lv.min(4); 6]; g.start(s); g }
pub fn aim_at(g: &mut Game, p: V3) {
    // turn the shortest way from where the player is already facing
    let d = (p - g.eye).norm();
    let (f, r, u) = (g.fwd(), g.right(), g.up());
    let l = v(d.dot(r), d.dot(u), d.dot(f));
    g.look(l.x.atan2(l.z), 0.0);
    let u = g.up();
    let f = g.fwd();
    g.look(0.0, -(d.dot(u).atan2(d.dot(f))));
}
pub fn sdf(g: &Game, e: V3) -> f32 {
    let mut m = 1e9f32;
    for p in g.parts.iter().filter(|p| p.alive) {
        let b = &g.bodies[p.body];
        let l = b.rot.inv(e - b.pos);
        if (l - p.pos).len() - p.radius > m { continue; }
        m = m.min(p.sdf(l).0);
    }
    m
}
/// A spot a person could float in with a clear line to the target.
pub fn vantage(g: &Game, t: V3, want: Hit, seed: u32) -> Option<V3> {
    let mut r = Rng(seed);
    (0..1200).find_map(|_| {
        let d = r.dir();
        let e = t + d * r.r(1.0, 6.0);
        (g.cast(e, -d, 20.0, false).hit == want && sdf(g, e) > 0.5).then_some(e)
    })
}
pub fn roles(g: &Game, r: Role) -> Vec<usize> { (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.parts[i].role == r).collect() }
pub fn calm(g: &mut Game) { g.vel = ZERO; for b in &mut g.bodies { b.vel = ZERO; b.w = ZERO; } }
/// Turn a switch the way a player would: from a clear spot, by looking at it and pressing E.
pub fn use_part(g: &mut Game, i: usize) {
    let mut t = g.ppos(i);
    let c = g.world(i, g.parts[i].prims[0].pos);
    if g.parts[i].prims.len() > 1 { t = c; }
    g.eye = vantage(g, t, Hit::Part(i), 77).unwrap_or_else(|| panic!("{}: cannot reach {}", SHIPS[g.which].name, g.parts[i].name));
    g.vel = ZERO;
    aim_at(g, t);
    g.step();
    assert!(g.usable().is_some(), "{}: nothing to use on {}", SHIPS[g.which].name, g.parts[i].name);
    g.press_use();
}
pub fn wait(g: &mut Game, secs: f32, done: impl Fn(&Game) -> bool) -> bool {
    let e = g.eye;
    for _ in 0..(secs * 60.0) as usize { if done(g) { return true; } g.eye = e; g.vel = ZERO; g.step(); }
    done(g)
}
/// Follow the safe procedure for everything the ship carries.
pub fn make_safe(g: &mut Game) {
    for i in roles(g, Role::FuelValve) { use_part(g, i); }
    for i in roles(g, Role::Purge) { use_part(g, i); assert!(wait(g, 5.0, |g| g.purge <= 0.0), "purge never ended"); }
    pour_all(g);
    for i in roles(g, Role::Breaker) { if g.parts[i].on { use_part(g, i); } }
    for i in roles(g, Role::AirValve) { use_part(g, i); }
    assert!(wait(g, 12.0, |g| g.rooms.iter().all(|r| r.p < 0.02)), "rooms still hold air: {:?}", g.rooms);
    for i in roles(g, Role::Feed) { use_part(g, i); }
    for i in roles(g, Role::Coolant) { use_part(g, i); assert!(wait(g, 14.0, |g| g.coolant <= 0.0)); }
    assert!(!g.parts.iter().any(|p| p.role == Role::FuelLine && p.content > 0.05), "fuel left in a line");
    assert!(!roles(g, Role::Coil).iter().any(|&i| g.powered(i)), "a coil still has power");
}
/// Every open mould with the spot on a full vessel that faces it: vessel, spot, normal, and where the metal would go now.
pub fn pours(g: &Game) -> Vec<(usize, V3, V3, Lands)> {
    let mut out = vec![];
    for m in g.melts.iter().filter(|m| m.kind == Hold::Mould && m.open() && m.amount < 1.0 && g.parts[m.part].alive && !g.loose(m.part)) {
        let (c, d) = (g.ppos(m.part), g.pose(m.part).1.rot(m.face));
        for q in g.melts.iter().filter(|q| q.kind == Hold::Vessel && q.liquid() > 1.0) {
            let (vp, vq) = g.pose(q.part);
            let (o, r) = (vq.inv(c - vp), vq.inv(d));
            let hit = g.parts[q.part].prims.iter().filter_map(|p| p.ray(p.rot.inv(o - p.pos), p.rot.inv(r)).map(|(t, n)| (t, vq.rot(p.rot.rot(n))))).min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((t, n)) = hit { if n.dot(d) < -0.9 { let p = c + d * t; out.push((q.part, p, n, g.lands(q.part, p, n).0)); } }
        }
    }
    out
}
/// Drain every vessel through real shots, clearing what is in the way, then wait for the metal to set.
pub fn pour_all(g: &mut Game) {
    for _ in 0..40 {
        if g.melts.iter().all(|m| m.kind != Hold::Vessel || m.liquid() < 0.5) { break; }
        let list = pours(g);
        if let Some(&(i, p, _, _)) = list.iter().find(|x| matches!(x.3, Lands::Mould(_))) {
            let was = g.streams.len();
            g.eye = (1..40).find_map(|s| vantage(g, p, Hit::Part(i), s * 77).filter(|e| { let a = g.cast(*e, (p - *e).norm(), 20.0, false); matches!(g.lands(i, a.p, a.n).0, Lands::Mould(_)) })).expect("no clear shot at a full vessel");
            g.vel = ZERO;
            aim_at(g, p);
            g.step();
            g.input.laser = true;
            for _ in 0..90 { g.step(); if g.streams.len() > was { break; } }
            g.input.laser = false;
            assert!(g.streams.len() > was, "the shot let nothing out");
            // step aside: the stream comes straight out
            g.eye = v(12.0, 14.0, -12.0);
            assert!(wait(g, 9.0, |g| g.streams.is_empty()), "a tap never ended");
            continue;
        }
        let i = list.iter().find_map(|x| if let Lands::Part(i) = x.3 { Some(i) } else { None }).unwrap_or_else(|| panic!("metal left and nowhere to pour it: {:?} {:#?}", g.slips.iter().map(|x| x.name).collect::<Vec<_>>(), g.melts.iter().map(|m| (m.kind, m.amount, m.set, m.spent, g.parts[m.body()].alive)).collect::<Vec<_>>()));
        if g.powered(i) { for b in roles(g, Role::Breaker) { if g.parts[b].on { use_part(g, b); } } }
        while let Some(k) = (0..g.joints.len()).find(|&k| g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i)) {
            let t = g.jpos(k);
            // a clean cut: nothing live, liquid or holding a mould on the blade's line
            let clean = (1..90).any(|s| {
                g.turned = s % 2 == 0;
                let Some(e) = vantage(g, t, Hit::Joint(k), s * 77) else { panic!("cannot reach the seams of the {}", g.parts[i].name) };
                g.eye = e;
                g.vel = ZERO;
                aim_at(g, t);
                for _ in 0..5 { g.step(); }
                g.aim.hit == Hit::Joint(k) && g.marked.iter().all(|&m| { let j = &g.joints[m]; j.a == i || j.b == i || !(g.wet_seam(m) || g.powered(j.a) && g.powered(j.b) || [j.a, j.b].iter().any(|&q| g.parts[q].role == Role::Mould || g.parts[q].name == "Mould hanger")) })
            });
            assert!(clean, "no clean cut on the {}: {:?}", g.parts[i].name, g.marked.iter().map(|&m| (g.parts[g.joints[m].a].name, g.parts[g.joints[m].b].name)).collect::<Vec<_>>());
            g.input.laser = true;
            for _ in 0..200 { if !g.joints[k].alive { break; } let t = g.jpos(k); aim_at(g, t); g.step(); }
            g.input.laser = false;
        }
        // taken away, as a tether would
        let b = g.parts[i].body;
        g.bodies[b].pos += v(0.0, 0.0, -60.0);
        g.bodies[b].vel = ZERO;
        calm(g);
    }
    if !g.melts.is_empty() { g.eye = v(12.0, 14.0, -12.0); assert!(wait(g, 400.0, |g| (0..g.parts.len()).all(|i| g.liquid(i) < 0.01)), "metal that never sets"); }
}
