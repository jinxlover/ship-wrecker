#![allow(dead_code)]
//! Helpers shared by the native tests.
use ship_wrecker::{math::*, ships::*, sim::*};

pub fn fresh(s: usize, lv: u8) -> Game { let mut g = Game::new(); g.save.ext.open = 126; g.save.up = [lv; 6]; g.start(s); g }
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
/// The source at rest in its flask, for tests that are about something else.
pub fn home() -> ship_wrecker::rays::Rad { ship_wrecker::rays::Rad { home: true, ..Default::default() } }
/// Sober Witness's window over the desk.
pub fn front_window(g: &Game) -> usize { (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.parts[i].name == "Cabin window").min_by(|&a, &b| g.ppos(a).z.total_cmp(&g.ppos(b).z)).unwrap() }
/// Move every freed jam far from the ship.
pub fn haul_jams(g: &mut Game) { for i in roles(g, Role::Jam) { if g.loose(i) { let b = g.parts[i].body; g.bodies[b].pos += v(0.0, 60.0 + i as f32, 0.0); } } }
/// Clear whatever jams the guide tube and wind the source home, with the motor.
pub fn home_source(g: &mut Game) {
    if g.rad.part.is_none() { return; }
    let jams: Vec<usize> = (0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; [j.a, j.b].iter().any(|&i| g.parts[i].role == Role::Jam) }).collect();
    // on the small inspector the front window comes out first, and is shoved well clear
    let win = if g.which == witness::WHICH { Some(front_window(g)) } else { None };
    let first: Vec<usize> = (0..g.joints.len()).filter(|&k| win.is_some_and(|w| g.joints[k].a == w || g.joints[k].b == w)).collect();
    for k in first.into_iter().chain(jams) {
        if let Some(w) = win { if g.loose(w) { let b = g.parts[w].body; g.bodies[b].pos = v(0.0, 40.0, 0.0); g.bodies[b].vel = ZERO; } }
        if !g.joints[k].alive { continue; }
        // a place from which the blade does not run on through the tube
        let spare = |g: &Game| !g.marked.iter().any(|&m| m != k && [g.joints[m].a, g.joints[m].b].iter().any(|&i| g.parts[i].role == Role::GuideTube));
        let ok = if g.which != witness::WHICH {
            // a careful player works from the shade
            let t = g.jpos(k);
            g.eye = (1..40).filter_map(|s| vantage(g, t, Hit::Joint(k), s * 7)).min_by(|a, b| g.dose_at(*a, usize::MAX).total_cmp(&g.dose_at(*b, usize::MAX))).expect("cannot reach a jam");
            g.vel = ZERO;
            true
        } else { (5..45).any(|seed| [false, true].into_iter().any(|t| {
            let Some(e) = vantage(g, g.jpos(k), Hit::Joint(k), seed) else { return false };
            (g.eye, g.vel, g.turned) = (e, ZERO, t);
            for _ in 0..4 { let t = g.jpos(k); (g.eye, g.vel) = (e, ZERO); aim_at(g, t); g.step(); }
            spare(g)
        })) };
        assert!(ok, "cannot reach a jam without cutting the tube");
        g.input.laser = true;
        for _ in 0..200 { if !g.joints[k].alive { break; } let t = g.jpos(k); aim_at(g, t); g.step(); }
        g.input.laser = false;
        assert!(!g.joints[k].alive, "a jam would not cut");
    }
    // haul them well off the tube; `tests/play.rs` does this with tethers
    haul_jams(g);
    calm(g);
    for _ in 0..2 { if g.rad.home { break; } for i in roles(g, Role::WindIn) { use_part(g, i); } assert!(wait(g, 30.0, |g| g.rad.goal.is_none()), "the source never arrived"); calm(g); }
    assert!(g.rad.home, "the source is not home: {:?}", g.msgs);
}
/// Follow the safe procedure for everything the ship carries.
pub fn make_safe(g: &mut Game) {
    // on the small inspector the air has to go first: the way to the crank leads through the cabin
    let early = g.which == witness::WHICH;
    if early { for i in roles(g, Role::AirValve) { use_part(g, i); } assert!(wait(g, 12.0, |g| g.rooms.iter().all(|r| r.p < 0.02))); }
    home_source(g);
    for i in roles(g, Role::FuelValve) { use_part(g, i); }
    for i in roles(g, Role::Purge) { use_part(g, i); assert!(wait(g, 5.0, |g| g.purge <= 0.0), "purge never ended"); }
    for i in roles(g, Role::Breaker) { use_part(g, i); }
    if !early { for i in roles(g, Role::AirValve) { use_part(g, i); } }
    assert!(wait(g, 12.0, |g| g.rooms.iter().all(|r| r.p < 0.02)), "rooms still hold air: {:?}", g.rooms);
    for i in roles(g, Role::Feed) { use_part(g, i); }
    for i in roles(g, Role::Coolant) { use_part(g, i); assert!(wait(g, 14.0, |g| g.coolant <= 0.0)); }
    assert!(!g.parts.iter().any(|p| p.role == Role::FuelLine && p.content > 0.05), "fuel left in a line");
    assert!(!roles(g, Role::Coil).iter().any(|&i| g.powered(i)), "a coil still has power");
}
