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
/// Follow the safe procedure for everything the ship carries.
pub fn make_safe(g: &mut Game) {
    for i in roles(g, Role::FuelValve) { use_part(g, i); }
    for i in roles(g, Role::Purge) { use_part(g, i); assert!(wait(g, 5.0, |g| g.purge <= 0.0), "purge never ended"); }
    for i in roles(g, Role::Breaker) {
        // a reserve built in under a floor: burn the plate below it off first, once the coils are empty
        if g.parts[i].label.starts_with("RESERVE") {
            assert!(wait(g, 16.0, |g| !roles(g, Role::Coil).iter().any(|&i| g.charge(i) > 0.0)), "a coil never drained");
            for r in roles(g, Role::AirValve) { use_part(g, r); }
            assert!(wait(g, 12.0, |g| g.rooms.iter().all(|r| r.p < 0.02)));
            let plate = g.cast(g.ppos(i) - v(0.0, 0.2, 0.0), v(0.0, -1.0, 0.0), 2.0, false).part.expect("a plate under the reserve");
            for k in 0..g.joints.len() {
                if !g.joints[k].alive || (g.joints[k].a != plate && g.joints[k].b != plate) { continue; }
                // a careful player heeds the live power warning and finds a line that crosses no live seam
                let clear = (5..60).any(|seed| {
                    let Some(e) = vantage(g, g.jpos(k), Hit::Joint(k), seed) else { return false };
                    g.eye = e; g.vel = ZERO;
                    for _ in 0..5 { let t = g.jpos(k); aim_at(g, t); g.step(); g.vel = ZERO; }
                    !g.marked.iter().any(|&m| g.joints[m].line == Line::Power && g.powered(g.joints[m].a) && g.powered(g.joints[m].b))
                });
                assert!(clear, "no safe line to a seam of the reserve's plate");
                for _ in 0..90 { if !g.joints[k].alive { break; } let t = g.jpos(k); aim_at(g, t); g.input.laser = true; g.step(); g.input.laser = false; g.vel = ZERO; }
                assert!(!g.joints[k].alive);
            }
            let b = g.parts[plate].body;
            g.bodies[b].pos -= v(0.0, 30.0, 0.0);
            calm(g);
        }
        use_part(g, i);
    }
    for i in roles(g, Role::AirValve) { if g.rooms[g.parts[i].rooms[0] as usize].p > 0.0 { use_part(g, i); } }
    assert!(wait(g, 12.0, |g| g.rooms.iter().all(|r| r.p < 0.02)), "rooms still hold air: {:?}", g.rooms);
    assert!(wait(g, 16.0, |g| !roles(g, Role::Coil).iter().any(|&i| g.charge(i) > 0.0)), "a coil never drained");
    for i in roles(g, Role::Feed) { use_part(g, i); }
    for i in roles(g, Role::Coolant) { use_part(g, i); assert!(wait(g, 14.0, |g| g.coolant <= 0.0)); }
    assert!(!g.parts.iter().any(|p| p.role == Role::FuelLine && p.content > 0.05), "fuel left in a line");
    assert!(!roles(g, Role::Coil).iter().any(|&i| g.powered(i)), "a coil still has power");
}
