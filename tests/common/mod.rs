#![allow(dead_code)]
//! Helpers shared by the native tests.
use ship_wrecker::{math::*, ships::*, sim::*};

pub fn fresh(s: usize, lv: u8) -> Game { let mut g = Game::new(); g.save.ext.open = 254; g.save.up = [lv; 6]; g.start(s); g }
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
        (g.cast(e, -d, 20.0, false).hit == want && sdf(g, e) > 0.5 && g.acid_near(e) > 0.9).then_some(e)
    })
}
pub fn roles(g: &Game, r: Role) -> Vec<usize> { (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.parts[i].role == r).collect() }
pub fn calm(g: &mut Game) { g.vel = ZERO; for b in &mut g.bodies { b.vel = ZERO; b.w = ZERO; } }
/// Keep out of the way until acid on the move has landed and spent itself. Only the acid moves: the seam test leaves hundreds of loose parts about.
pub fn settle(g: &mut Game) {
    let e = g.eye;
    for _ in 0..4800 {
        if !g.acid.beads.iter().any(|b| b.on.is_some() || b.v != ZERO) && !g.acid.spilling() { break; }
        g.eye = v(0.0, 90.0, 0.0); g.acid_step();
    }
    g.eye = e;
}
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
    for i in roles(g, Role::Lever) { if g.rooms[0].p < ship_wrecker::acid::BLOW { for f in roles(g, Role::Flask) { use_part(g, f); } } use_part(g, i); assert!(wait(g, 12.0, |g| g.acid.blow == [None; 2]), "the blow never ended"); }
    // the tests keep their own time; seals that let go by themselves have a test of their own
    for i in roles(g, Role::Trap) { g.parts[i].param[2] = 1e9; }
    for i in roles(g, Role::FuelValve) { use_part(g, i); }
    for i in roles(g, Role::Purge) { use_part(g, i); assert!(wait(g, 5.0, |g| g.purge <= 0.0), "purge never ended"); }
    for i in roles(g, Role::Breaker) { use_part(g, i); }
    for i in roles(g, Role::AirValve) { use_part(g, i); }
    assert!(wait(g, 12.0, |g| g.rooms.iter().all(|r| r.p < 0.02)), "rooms still hold air: {:?}", g.rooms);
    for i in roles(g, Role::Feed) { use_part(g, i); }
    for i in roles(g, Role::Coolant) { use_part(g, i); assert!(wait(g, 14.0, |g| g.coolant <= 0.0)); }
    assert!(!g.parts.iter().any(|p| p.role == Role::FuelLine && p.content > 0.05), "fuel left in a line");
    assert!(!roles(g, Role::Acid).iter().any(|&i| g.wet(i)), "acid left in a pipe");
    assert!(!roles(g, Role::Coil).iter().any(|&i| g.powered(i)), "a coil still has power");
}
