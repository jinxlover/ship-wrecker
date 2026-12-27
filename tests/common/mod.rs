#![allow(dead_code)]
//! Helpers shared by the native tests.
use ship_wrecker::{math::*, ships::*, sim::*};

pub fn fresh(s: usize, lv: u8) -> Game { let mut g = Game::new(); g.save.ext.open = (1 << SHIPS.len()) - 1; g.save.up = [lv.min(4); 6]; g.start(s); g }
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
/// The seam between two named parts, still whole.
pub fn seam_of(g: &Game, a: &str, b: &str) -> Vec<usize> { (0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; let n = (g.parts[j.a].name, g.parts[j.b].name); j.alive && (n == (a, b) || n == (b, a)) }).collect() }
/// Cut one seam with real key presses from a spot that `ok` accepts, turning the blade so that no fuel seam is under it.
pub fn cut_clean(g: &mut Game, k: usize, ok: impl Fn(V3) -> bool) {
    let t = g.jpos(k);
    for seed in 0..60 {
        let Some(e) = vantage(g, t, Hit::Joint(k), 400 + seed) else { continue };
        if !ok(e) { continue; }
        for _ in 0..2 {
            g.eye = e; g.vel = ZERO;
            aim_at(g, t);
            for _ in 0..5 { g.eye = e; g.vel = ZERO; g.step(); }
            if g.marked.contains(&k) && !g.marked.iter().any(|&m| g.joints[m].line == Line::Fuel) {
                for _ in 0..90 { if !g.joints[k].alive { break; } g.eye = e; g.vel = ZERO; g.key(7, true); g.step(); g.key(7, false); }
                assert!(!g.joints[k].alive, "the shot missed");
                return;
            }
            g.key(14, true); g.key(14, false); g.step();
        }
    }
    panic!("{}: no clean shot at {} / {}", SHIPS[g.which].name, g.parts[g.joints[k].a].name, g.parts[g.joints[k].b].name);
}
/// The Quick Linnet hides a fuel valve under a sprung cover: side latch first, then the top latch from straight above.
pub fn open_bay(g: &mut Game) {
    let side = seam_of(g, "Pump cover", "Side rail").into_iter().find(|&k| g.jpos(k).x > 0.0).expect("no side latch");
    cut_clean(g, side, |_| true);
    // an upright blade near the ship can take the top latch in the same shot
    if let Some(&top) = seam_of(g, "Pump cover", "Pump cover").first() { cut_clean(g, top, |e| e.x < 0.0); }
    for _ in 0..240 { let e = g.eye; g.step(); g.eye = e; g.vel = ZERO; }
}
pub fn fuel_left(g: &Game) -> bool { g.parts.iter().any(|p| p.alive && p.role == Role::FuelLine && p.content > 0.05) }
pub fn on_a_tank(g: &Game, i: usize) -> bool { g.joints.iter().any(|j| j.alive && j.line == Line::Fuel && (j.a == i && g.parts[j.b].role == Role::Tank || j.b == i && g.parts[j.a].role == Role::Tank)) }
/// Follow the safe procedure for everything the ship carries.
pub fn make_safe(g: &mut Game) {
    if g.which == LINNET {
        let i = roles(g, Role::FuelValve).into_iter().find(|&i| g.parts[i].name == "Tank valve").unwrap();
        use_part(g, i);
        open_bay(g);
    }
    close_magnets(g);
    stop_cages(g);
    for i in roles(g, Role::FuelValve) { if g.parts[i].on { use_part(g, i); } }
    let purge = |g: &mut Game| for i in roles(g, Role::Purge) { use_part(g, i); assert!(wait(g, 5.0, |g| g.purge <= 0.0), "purge never ended"); };
    purge(g);
    // shutting every valve can trap fuel between two of them: open the ones that are not on a tank, as the game says to, and purge again
    if fuel_left(g) && roles(g, Role::FuelValve).iter().any(|&i| !on_a_tank(g, i)) { for i in roles(g, Role::FuelValve) { if !on_a_tank(g, i) { use_part(g, i); } } purge(g); }
    for i in roles(g, Role::Breaker) { use_part(g, i); }
    for i in roles(g, Role::AirValve) { use_part(g, i); }
    assert!(wait(g, 12.0, |g| g.rooms.iter().all(|r| r.p < 0.02)), "rooms still hold air: {:?}", g.rooms);
    for i in roles(g, Role::Feed) { use_part(g, i); }
    for i in roles(g, Role::Coolant) { use_part(g, i); assert!(wait(g, 14.0, |g| g.coolant <= 0.0)); }
    assert!(!fuel_left(g), "fuel left in a line");
    assert!(!roles(g, Role::Coil).iter().any(|&i| g.powered(i)), "a coil still has power");
    for m in 0..g.machines.len() { pin_machine(g, m); }
    for i in roles(g, Role::Bottle) { use_part(g, i); assert!(wait(g, 8.0, |g| g.parts[i].content <= 0.0), "a bottle never emptied"); }
    if !g.machines.is_empty() { assert!(wait(g, 20.0, |g| roles(g, Role::Coil).iter().all(|&i| g.charge(i) < 0.05)), "a coil never drained"); }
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
}
/// Stop and pin one machine the slow, certain way: pull the handle early enough and drive the pin while the mark lines up.
pub fn pin_machine(g: &mut Game, m: usize) {
    use ship_wrecker::machines::*;
    let (stop, pin, mark) = { let p = &g.machines[m].plan; (p.stop, p.pin, p.mark) };
    // pull so that it comes to rest at its mark
    let pull = |m: &Machine| { let ahead = m.t + m.plan.slow * 0.5; m.run == Run::Running && (m.plan.place(ahead) - mark).abs() * m.plan.path.len() < 0.1 };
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
/// What a careful player does with a brake: let go before the disc is full or the band begins, and go through the band only when it can be done in one pull.
pub fn brake_wants(r: &ship_wrecker::spin::Rotor, park: f32) -> bool {
    if r.w <= ship_wrecker::spin::CRAWL || r.burnt { return false; }
    if r.w < r.lo { return r.heat < if r.on { 0.95 } else { 0.7 }; }
    if r.w < r.hi || r.reach() < r.lo - 0.02 { return true; }
    let room = r.w > park.max(r.hi + 0.03) && r.heat < 0.85;
    if r.on { room } else { room && r.heat < 0.3 }
}
/// Brake every cage down, let the discs cool above the band, take each through in one pull and pin it.
pub fn stop_cages(g: &mut Game) {
    let fit = |g: &Game, r: Role, k: usize| roles(g, r).into_iter().find(|&i| g.parts[i].param[3] as usize == k).unwrap();
    for k in 0..g.rotors.len() {
        let (b, p) = (fit(g, Role::Brake, k), fit(g, Role::Lock, k));
        let mut stop = 7200;
        while g.rotors[k].w > ship_wrecker::spin::CRAWL {
            stop -= 1;
            assert!(stop > 0, "the cage never slowed: {:?}", g.rotors[k]);
            if brake_wants(&g.rotors[k], 0.62) != g.rotors[k].on { use_part(g, b); }
            wait(g, 0.05, |_| false);
        }
        use_part(g, p);
        assert!(wait(g, 5.0, |g| g.locked(k)), "the pin never went in");
    }
}
