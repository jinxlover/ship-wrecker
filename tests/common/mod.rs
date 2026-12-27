#![allow(dead_code)]
//! Helpers shared by the native tests.
use ship_wrecker::{math::*, ships::*, sim::*};

pub fn fresh(s: usize, lv: u8) -> Game { let mut g = Game::new(); g.save.ext.open = ((1u16 << SHIPS.len()) - 2) as u8; g.save.up = [lv.min(4); 6]; g.start(s); g }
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
    close_magnets(g);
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
/// Clear every magnet's poles and set a keeper on them, gently. Takes the short way: pieces are placed, not flown.
pub fn close_magnets(g: &mut Game) {
    for m in g.magnets() {
        // the engine magnet's own shield comes off first and is put out of the way
        if g.shielded(m) {
            let s = g.parts.iter().position(|p| p.alive && p.role == Role::Shield).unwrap();
            while let Some(k) = (0..g.joints.len()).find(|&k| g.joints[k].alive && (g.joints[k].a == s || g.joints[k].b == s)) { g.cut_joint(k); }
            let b = g.parts[s].body;
            g.bodies[b].pos = v(6.0, 25.0, -30.0);
        }
        for k in 0..g.joints.len() { if g.joints[k].alive && [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Keeper) && (g.jpos(k) - g.ppos(m)).len() < 4.0 { g.cut_joint(k); } }
        if g.blocked(m) { for b in g.mag.holds.iter().filter(|h| h.magnet == m).map(|h| h.body).collect::<Vec<_>>() { if g.blocked(m) { g.mag.holds.retain(|h| h.body != b); g.bodies[b].pos = v(0.0, 25.0, -30.0); } } }
        let free = |g: &Game, i: usize| g.parts[i].role == Role::Keeper && g.held(g.parts[i].body).is_none();
        let i = (0..g.parts.len()).filter(|&i| free(g, i)).min_by(|&a, &b| (g.ppos(a) - g.ppos(m)).len().total_cmp(&(g.ppos(b) - g.ppos(m)).len())).expect("no keeper left");
        while let Some(k) = (0..g.joints.len()).find(|&k| g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i)) { g.cut_joint(k); }
        let (at, n) = g.poles(m);
        let b = g.parts[i].body;
        (g.bodies[b].pos, g.bodies[b].vel) = (at + n * 0.5, ZERO);
        g.step();
        assert!(g.closed(m), "{} would not close", g.magnet_name(m));
    }
    // what the fields held drifts off; until then it may still cover a doorway
    if !g.magnets().is_empty() { wait(g, 10.0, |_| false); }
}
