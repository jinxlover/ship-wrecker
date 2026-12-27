#![allow(dead_code)]
//! Helpers shared by the native tests.
use ship_wrecker::{math::*, ships::*, sim::*};

pub fn fresh(s: usize, lv: u8) -> Game { let mut g = Game::new(); g.save.ext.open = ((1u32 << SHIPS.len()) - 2) as u8; g.save.up = [lv; 6]; g.start(s); g }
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
/// Stop machine `m` as it comes to its mark, then drive its pin.
pub fn pin_machine(g: &mut Game, m: usize) {
    use_part_at(g, m, |g, m| { let x = &g.machines[m]; let d = x.lands(g.time + DT) - x.mark; let d = if x.round { (d + 0.5).rem_euclid(1.0) - 0.5 } else { d }; d.abs() < x.notch * 0.3 });
    let c = g.machines[m].coast;
    wait(g, c + 0.1, |_| false);
    let p = g.machines[m].pin;
    use_part(g, p);
    assert_eq!(g.machines[m].state, ship_wrecker::machines::State::Pinned, "{} would not pin", g.machines[m].name);
}
/// Stand at a machine's handle until `when`, then pull it.
fn use_part_at(g: &mut Game, m: usize, when: impl Fn(&Game, usize) -> bool) {
    let h = g.machines[m].handle;
    let t = g.world(h, g.parts[h].prims[0].pos);
    g.eye = vantage(g, t, Hit::Part(h), 77).unwrap_or_else(|| panic!("cannot reach the handle of the {}", g.machines[m].name));
    assert!(wait(g, 13.0, |g| when(g, m)), "the {} never comes to its mark", g.machines[m].name);
    aim_at(g, t);
    g.step();
    assert_eq!(g.usable().map(|u| u.0), Some(h));
    g.press_use();
}
/// Follow the safe procedure for everything the ship carries.
pub fn make_safe(g: &mut Game) {
    for m in 0..g.machines.len() { pin_machine(g, m); }
    for i in roles(g, Role::FuelValve) { use_part(g, i); }
    for i in roles(g, Role::Purge) { use_part(g, i); assert!(wait(g, 5.0, |g| g.purge <= 0.0), "purge never ended"); }
    for i in roles(g, Role::Breaker) { use_part(g, i); }
    assert!(wait(g, 20.0, |g| roles(g, Role::Coil).iter().all(|&i| g.charge(i) < 0.05)), "a coil never drained");
    let mut b: Vec<usize> = g.machines.iter().map(|m| m.bottle).collect();
    b.dedup(); b.sort(); b.dedup();
    for i in b { use_part(g, i); }
    assert!(g.machines.iter().all(|m| m.state == ship_wrecker::machines::State::Dead), "a machine is not dead");
    for i in roles(g, Role::AirValve) { use_part(g, i); }
    assert!(wait(g, 12.0, |g| g.rooms.iter().all(|r| r.p < 0.02)), "rooms still hold air: {:?}", g.rooms);
    for i in roles(g, Role::Feed) { use_part(g, i); }
    for i in roles(g, Role::Coolant) { use_part(g, i); assert!(wait(g, 14.0, |g| g.coolant <= 0.0)); }
    assert!(!g.parts.iter().any(|p| p.role == Role::FuelLine && p.content > 0.05), "fuel left in a line");
    assert!(!roles(g, Role::Coil).iter().any(|&i| g.powered(i)), "a coil still has power");
}
