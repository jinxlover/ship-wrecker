#![allow(dead_code)]
//! Helpers shared by the native tests.
use ship_wrecker::{math::*, melt::*, ships::*, sim::*};

pub fn fresh(s: usize) -> Game { let mut g = Game::new(); g.start(s); g }
/// Everything the suit has taken so far, before its armour: how hard the hazards hit.
pub fn blow(g: &Game) -> f32 { (100.0 - g.suit) / ARMOUR }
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
/// Open every breaker that nothing speaks against. One that would fold mirrors into something waits.
pub fn open_breakers(g: &mut Game) { for i in roles(g, Role::Breaker) { if g.parts[i].on && g.in_the_way(i).is_none() { use_part(g, i); } } }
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
    pour_all(g);
    open_breakers(g);
    for i in roles(g, Role::Cover) { if g.covering(i) { use_part(g, i); } }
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
/// Every open mould with the spot on a full vessel that faces it: vessel, spot, normal, and where the metal would go now.
pub fn pours(g: &Game) -> Vec<(usize, V3, V3, Lands)> {
    let mut out = vec![];
    for m in g.melts.iter().filter(|m| m.kind == Hold::Mould && m.open() && m.amount < 1.0 && g.parts[m.part].alive && !g.loose(m.part)) {
        let (c, d) = (g.ppos(m.part), g.pose(m.part).1.rot(m.face));
        for q in g.melts.iter().filter(|q| q.kind == Hold::Vessel && q.liquid() > 1.0) {
            let (vp, vq) = g.pose(q.part);
            let (o, r) = (vq.inv(c - vp), vq.inv(d));
            let hit = g.parts[q.part].prims.iter().filter_map(|p| p.ray(p.rot.inv(o - p.pos), p.rot.inv(r)).map(|(t, n)| (t, vq.rot(p.rot.rot(n))))).min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((t, n)) = hit { if n.dot(d) < -0.9 && (n.y < 0.5 || g.parts[q.part].name == "Hot top") { let p = c + d * t; out.push((q.part, p, n, g.lands(q.part, p, n).0)); } }
        }
    }
    // straight up first: a winding that is still needed is cut last
    out.sort_by_key(|x| (x.2.y.abs() < 0.5) as u8 * (g.parts[x.0].name == "Hot top") as u8);
    out
}
/// Is anything loose floating near the line the metal would take?
pub fn drift(g: &Game, p: V3, n: V3, m: usize) -> bool {
    let len = (g.ppos(m) - p).len();
    g.parts.iter().enumerate().any(|(i, q)| { if !q.alive || !g.loose(i) { return false; } let r = g.ppos(i) - p; let t = r.dot(n).clamp(0.0, len); (r - n * t).len() < q.radius.min(1.2) + 0.5 })
}
/// Would cutting these seams drop a mould that is still wanted, or a vessel that is still full?
pub fn needed(g: &Game, cut: &[usize]) -> bool {
    if g.streams.is_empty() && g.melts.iter().all(|m| m.kind != Hold::Vessel || m.liquid() < 0.5 || g.loose(m.part)) { return false; }
    let want: Vec<usize> = g.melts.iter().filter(|m| match m.kind { Hold::Mould => !m.spent || !g.streams.is_empty() && m.set < 0.2, Hold::Vessel => m.liquid() > 0.5 }).map(|m| m.part).filter(|&i| g.parts[i].alive && !g.loose(i)).collect();
    // the hot top's own winding and the pot's feeder have to come off, so nothing may be left hanging on them
    let soft = |i: usize| matches!(g.parts[i].name, "Hot top winding" | "Pot feeder") || g.parts[i].role == Role::Wire;
    let lost = |cut: &[usize]| {
        let mut seen = vec![false; g.parts.len()];
        let mut q: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.parts[i].anchor).collect();
        for &i in &q { seen[i] = true; }
        while let Some(i) = q.pop() { for (n, j) in g.joints.iter().enumerate() { if !j.alive || cut.contains(&n) || j.a != i && j.b != i { continue; } let o = j.a + j.b - i; if !seen[o] && !soft(o) { seen[o] = true; q.push(o); } } }
        want.iter().filter(|&&i| !seen[i]).count()
    };
    lost(cut) > lost(&[])
}
fn clear_view(g: &Game, i: usize, p: V3) -> Option<V3> { (1..12).find_map(|s| vantage(g, p, Hit::Part(i), s * 77).filter(|e| { let a = g.cast(*e, (p - *e).norm(), 20.0, false); matches!(g.lands(i, a.p, a.n).0, Lands::Mould(_)) })) }
/// Drain every vessel through real shots, clearing what is in the way, then wait for the metal to set.
pub fn pour_all(g: &mut Game) {
    for _ in 0..90 {
        if g.melts.iter().all(|m| m.kind != Hold::Vessel || m.liquid() < 0.5) { break; }
        let list = pours(g);
        if list.iter().any(|x| matches!(x.3, Lands::Mould(_)) && clear_view(g, x.0, x.1).is_none()) {
            // loose pieces near the shot are taken away, as tethers would
            for b in 0..g.bodies.len() { if g.bodies[b].alive && !g.bodies[b].fixed && !g.parts.iter().any(|q| q.alive && q.body == b && [Role::Vessel, Role::Mould, Role::Casting].contains(&q.role)) && g.bodies[b].pos.z > -40.0 { g.bodies[b].pos += v(0.0, 0.0, -60.0); } }
            calm(g);
        }
        let shot = list.iter().find(|x| matches!(x.3, Lands::Mould(_))).copied();
        // the empty pot leaves its hangers and winding in the way of a look down at the hot top
        let rest = shot.filter(|x| clear_view(g, x.0, x.1).is_none()).and_then(|_| ["Pot hanger", "Pot winding", "Furnace bearer"].iter().find_map(|n| (0..g.parts.len()).find(|&q| g.parts[q].alive && !g.loose(q) && g.parts[q].name == *n)));
        if let (Some((i, p, _, _)), None) = (shot, rest) {
            let was = g.streams.len();
            g.eye = clear_view(g, i, p).unwrap_or_else(|| panic!("no clear shot at the {} at {p:?}: {:?}", g.parts[i].name, { let mut m = std::collections::BTreeMap::new(); for k in 0..600 { let mut r = Rng(k * 7 + 1); r.dir(); let d = r.dir(); let e = p + d * r.r(1.0, 5.0); let a = g.cast(e, -d, 20.0, false); let n = match a.hit { Hit::Part(q) if q == i => { let l = g.lands(i, a.p, a.n).0; format!("vessel sdf ok {} {}", sdf(g, e) > 0.5, matches!(l, Lands::Mould(_))) } Hit::Part(q) => g.parts[q].name.into(), Hit::Joint(q) => format!("seam {} {}", g.parts[g.joints[q].a].name, g.parts[g.joints[q].b].name), _ => "none".into() }; *m.entry(n).or_insert(0) += 1; } m }));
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
        let i = rest.or_else(|| list.iter().find_map(|x| if let Lands::Part(i) = x.3 { Some(i) } else { None })).unwrap_or_else(|| panic!("metal left and nowhere to pour it: loose moulds {:?} {:?} {:?} {:?}", g.melts.iter().filter(|m| m.kind == Hold::Mould && !m.spent).map(|m| (g.parts[m.part].name, g.ppos(m.part), g.parts[m.part].alive, g.loose(m.part))).collect::<Vec<_>>(), list.iter().map(|x| (g.parts[x.0].name, x.2, x.3)).collect::<Vec<_>>(), g.slips.iter().map(|x| x.name).collect::<Vec<_>>(), g.melts.iter().map(|m| (m.kind, m.amount, m.set, m.spent, g.parts[m.body()].alive)).collect::<Vec<_>>()));
        // open only the breaker that feeds it: the other vessel stays hot
        for b in roles(g, Role::Breaker) { if g.powered(i) && g.parts[b].on { g.parts[b].on = false; g.nets(); let dead = !g.powered(i); g.parts[b].on = true; g.nets(); if dead { use_part(g, b); } } }
        while let Some(k) = (0..g.joints.len()).find(|&k| g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i)) {
            // a clean cut: nothing live or liquid, and nothing that holds up a mould still wanted
            let j = &g.joints[k];
            assert!(!needed(g, &[k]) && !g.wet_seam(k) && !(g.powered(j.a) && g.powered(j.b)), "no clean cut on the {}: {} to {}", g.parts[i].name, g.parts[j.a].name, g.parts[j.b].name);
            let spots: Vec<V3> = g.joints[k].runs().iter().flat_map(|&(a, b)| [0.5, 0.05, 0.95].map(|t| g.seam_at(k, mix(a, b, t)))).collect();
            let (t, e) = (0..6).find_map(|s| spots.iter().find_map(|&t| vantage(g, t, Hit::Joint(k), 77 + s * 77).map(|e| (t, e)))).unwrap_or_else(|| panic!("cannot reach the seams of the {}", g.parts[i].name));
            g.eye = e;
            g.vel = ZERO;
            g.input.laser = true;
            for n in 0..600 { if !g.joints[k].alive { break; } let t = if n < 40 { t } else { g.jpos(k) }; aim_at(g, t); g.step(); }
            g.input.laser = false;
            calm(g);
        }
        // taken away, as a tether would
        let b = g.parts[i].body;
        g.bodies[b].pos += v(0.0, 0.0, -60.0);
        g.bodies[b].vel = ZERO;
        calm(g);
    }
    if !g.melts.is_empty() { g.eye = v(12.0, 14.0, -12.0); assert!(wait(g, 400.0, |g| (0..g.parts.len()).all(|i| g.liquid(i) < 0.01)), "metal that never sets"); }
}
