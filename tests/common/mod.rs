#![allow(dead_code)]
//! Helpers shared by the native tests.
use ship_wrecker::{math::*, ships::*, sim::*};

pub fn fresh(s: usize, lv: u8) -> Game { let mut g = Game::new(); g.save.ext.open = 62; g.save.up = [lv; 6]; g.start(s); g }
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
/// True if a shot now would cut into a full gas line.
pub fn live_on_line(g: &Game) -> bool { g.marked.iter().any(|&k| g.joints[k].line == Line::Fuel && [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.volatile(i) || g.parts[i].role == Role::FuelValve && g.parts[i].on && g.fed[i])) }
/// Cut one seam the way a careful player would: a clear view, out of the way of loaded steel, and the blade laid so that no full line is on it.
pub fn cut_clean(g: &mut Game, k: usize) -> bool {
    let t = g.jpos(k);
    let mut r = Rng(901 + k as u32);
    let shy = |g: &Game, e: V3| [g.joints[k].a, g.joints[k].b].iter().all(|&i| !g.parts[i].load || { let at = g.ppos(i); (e - at).norm().dot(v(at.x, at.y, 0.0).norm()) < 0.5 || (e - at).len() > 4.3 });
    for _ in 0..6000 {
        let d = r.dir();
        let e = t + d * r.r(1.0, 6.0);
        if g.cast(e, -d, 20.0, false).hit != Hit::Joint(k) || sdf(g, e) < 0.5 || !shy(g, e) { continue; }
        for _ in 0..2 {
            g.eye = e; g.vel = ZERO;
            aim_at(g, t);
            g.step(); g.eye = e; g.vel = ZERO;
            g.key(14, true); // the marks are worked out afresh when the blade turns
            if !g.marked.contains(&k) || live_on_line(g) { continue; }
            g.reload = 0.0;
            g.key(7, true); g.step(); g.key(7, false);
            for _ in 0..40 { g.eye = e; g.vel = ZERO; g.step(); }
            if !g.joints[k].alive { return true; }
        }
    }
    false
}
/// Free a part by cutting every seam that holds it, then give it time to get out of the way.
pub fn free_part(g: &mut Game, i: usize) {
    for k in 0..g.joints.len() {
        if g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i) { assert!(cut_clean(g, k), "no clean cut on {} / {}", g.parts[g.joints[k].a].name, g.parts[g.joints[k].b].name); }
    }
    assert!(g.loose(i), "{} is still held", g.parts[i].name);
    wait(g, 6.0, |_| false);
}
pub fn named(g: &Game, n: &str) -> Vec<usize> { (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.parts[i].name == n).collect() }
/// The valve on the same collar as a tank.
pub fn valve_of(g: &Game, label: &str) -> usize {
    let t = (0..g.parts.len()).find(|&i| g.parts[i].label == label).unwrap();
    g.joints.iter().find_map(|j| if j.a == t && g.parts[j.b].role == Role::FuelValve { Some(j.b) } else if j.b == t && g.parts[j.a].role == Role::FuelValve { Some(j.a) } else { None }).unwrap()
}
pub fn purge_at(g: &mut Game, i: usize) { use_part(g, i); assert!(g.purge > 0.0, "purge refused"); assert!(wait(g, 5.0, |g| g.purge <= 0.0), "purge never ended"); }
/// Borrowed Iron: front side first, then the hold side while it is still live.
pub fn two_sides(g: &mut Game) {
    let (v1, v2, v3) = (valve_of(g, "GAS 1"), valve_of(g, "GAS 2"), valve_of(g, "GAS 3"));
    let (cross, ports, arm, brace) = (named(g, "Cross valve")[0], roles(g, Role::Purge), named(g, "Jaw arm")[0], named(g, "Stack brace")[0]);
    use_part(g, v1);
    use_part(g, cross);
    purge_at(g, ports[0]);
    free_part(g, arm);
    use_part(g, v2);
    free_part(g, brace);
    use_part(g, v3);
    purge_at(g, ports[1]);
    // the stern has gas of its own, behind the upper engine stay
    free_part(g, named(g, "Engine stay")[0]);
    use_part(g, valve_of(g, "GAS 4"));
    purge_at(g, ports[2]);
    assert!(g.slips.is_empty() && g.suit > 99.9, "the clean way through still hurt: {} {:?}", g.why, g.slips.iter().map(|s| s.name).collect::<Vec<_>>());
}
/// Follow the safe procedure for everything the ship carries.
pub fn make_safe(g: &mut Game) {
    if !named(g, "Cross valve").is_empty() { two_sides(g); return; }
    for i in roles(g, Role::FuelValve) { use_part(g, i); }
    for i in roles(g, Role::Purge) { use_part(g, i); assert!(wait(g, 5.0, |g| g.purge <= 0.0), "purge never ended"); }
    for i in roles(g, Role::Breaker) { use_part(g, i); }
    for i in roles(g, Role::AirValve) { use_part(g, i); }
    assert!(wait(g, 12.0, |g| g.rooms.iter().all(|r| r.p < 0.02)), "rooms still hold air: {:?}", g.rooms);
    for i in roles(g, Role::Feed) { use_part(g, i); }
    for i in roles(g, Role::Coolant) { use_part(g, i); assert!(wait(g, 14.0, |g| g.coolant <= 0.0)); }
    assert!(!g.parts.iter().any(|p| p.role == Role::FuelLine && p.content > 0.05), "fuel left in a line");
    assert!(!roles(g, Role::Coil).iter().any(|&i| g.powered(i)), "a coil still has power");
}
