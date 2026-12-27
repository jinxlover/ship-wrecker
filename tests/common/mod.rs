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
    // a bottle is worked at its valve, which may be all of it that shows
    if g.parts[i].role == Role::Bottle { let q = g.parts[i].prims[0]; t = g.world(i, q.pos + q.rot.rot(Z) * (q.half.z - 0.06)); }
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
    for i in roles(g, Role::Breaker) { use_part(g, i); }
    for m in 0..g.machines.len() { pin_machine(g, m); }
    open_pit(g);
    for i in roles(g, Role::Bottle) { use_part(g, i); assert!(wait(g, 8.0, |g| g.parts[i].content <= 0.0), "a bottle never emptied"); }
    for i in roles(g, Role::AirValve) { use_part(g, i); }
    assert!(wait(g, 12.0, |g| g.rooms.iter().all(|r| r.p < 0.02)), "rooms still hold air: {:?}", g.rooms);
    for i in roles(g, Role::Feed) { use_part(g, i); }
    for i in roles(g, Role::Coolant) { use_part(g, i); assert!(wait(g, 14.0, |g| g.coolant <= 0.0)); }
    assert!(!g.parts.iter().any(|p| p.role == Role::FuelLine && p.content > 0.05), "fuel left in a line");
    assert!(!roles(g, Role::Coil).iter().any(|&i| g.powered(i)), "a coil still has power");
    assert!(wait(g, 20.0, |g| roles(g, Role::Coil).iter().all(|&i| g.charge(i) < 0.05)), "a coil never drained");
}
/// Lift the floor over the hammer's bottle and lay it out of the way, as a player has to. Nothing is lost.
pub fn open_pit(g: &mut Game) {
    let Some(i) = g.parts.iter().position(|p| p.name == "Pit cover" && p.alive) else { return };
    for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i) { assert!(g.machine_risk(&[k]).is_none(), "the way to the bottle is not safe"); g.cut_joint(k); } }
    let b = g.parts[i].body;
    assert!(!g.bodies[b].fixed, "the pit cover is still held");
    g.bodies[b].pos = v(0.0, 0.0, -24.0);
    calm(g);
}
/// Stop, pin and bleed one machine the slow, certain way: pull the handle early enough and drive the pin while the mark lines up.
pub fn pin_machine(g: &mut Game, m: usize) {
    use ship_wrecker::machines::*;
    let (stop, pin, mark) = { let p = &g.machines[m].plan; (p.stop, p.pin, p.mark) };
    // pull so that it comes to rest at its mark
    let pull = |m: &Machine| { let ahead = m.plan.slow * 0.5; m.run == Run::Running && (m.plan.place(m.t + ahead) - mark).abs() * m.plan.path.len() < 0.1 && m.plan.place(m.t + ahead + 0.1) != m.plan.place(m.t + ahead) + 9.0 };
    assert!(wait(g, 26.0, |g| pull(&g.machines[m])), "{} never came to its mark", g.machines[m].plan.name);
    use_part(g, stop);
    assert!(wait(g, 9.0, |g| g.machines[m].run == Run::Creeping), "{} never stopped", g.machines[m].plan.name);
    use_pin(g, pin);
    assert_eq!(g.machines[m].run, Run::Pinned, "{} would not pin: {:?}", g.machines[m].plan.name, g.msgs.last());
}
/// The same as `use_part`, from arm's length.
pub fn use_pin(g: &mut Game, i: usize) {
    let t = g.ppos(i);
    let mut r = Rng(77);
    g.eye = (0..4000).find_map(|_| { let d = r.dir(); let e = t + d * r.r(1.0, 2.4); (g.cast(e, -d, 20.0, false).hit == Hit::Part(i) && sdf(g, e) > 0.45 && g.reached(e, 0.42).is_none()).then_some(e) }).unwrap_or_else(|| panic!("cannot reach {}", g.parts[i].name));
    g.vel = ZERO;
    aim_at(g, t);
    g.step();
    g.press_use();
}
