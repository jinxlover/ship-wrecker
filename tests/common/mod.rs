#![allow(dead_code)]
//! Helpers shared by the native tests.
use ship_wrecker::{math::*, melt::*, ships::*, sim::*};

pub fn fresh(s: usize, lv: u8) -> Game { let mut g = Game::new(); g.save.ext.open = 126; g.save.up = [lv.min(4); 6]; g.start(s); g }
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
    if burners(g) { make_kettle_safe(g); }
    for i in roles(g, Role::FuelValve) { if g.parts[i].on { use_part(g, i); } }
    // on a ship with burners the last flame has already emptied the lines
    for i in roles(g, Role::Purge) { if burners(g) && !g.net(i).iter().any(|&k| g.volatile(k)) { continue; } use_part(g, i); assert!(wait(g, 5.0, |g| g.purge <= 0.0), "purge never ended"); }
    pour_all(g);
    for i in roles(g, Role::Breaker) { if g.parts[i].on { use_part(g, i); } }
    for i in roles(g, Role::AirValve) { use_part(g, i); }
    assert!(wait(g, 12.0, |g| g.rooms.iter().all(|r| r.p < 0.02)), "rooms still hold air: {:?}", g.rooms);
    for i in roles(g, Role::Feed) { use_part(g, i); }
    for i in roles(g, Role::Coolant) { use_part(g, i); assert!(wait(g, 14.0, |g| g.coolant <= 0.0)); }
    assert!(!g.parts.iter().any(|p| p.role == Role::FuelLine && p.content > 0.05), "fuel left in a line");
    assert!(!roles(g, Role::Coil).iter().any(|&i| g.powered(i)), "a coil still has power");
}
/// Is this a ship whose furnaces burn fuel?
pub fn burners(g: &Game) -> bool { g.melts.iter().any(|m| m.heat.iter().any(|&h| g.parts[h].role == Role::FuelLine)) }
/// The valve with this number, or the two on the tanks for "".
pub fn valves(g: &Game, label: &str) -> Vec<usize> { roles(g, Role::FuelValve).into_iter().filter(|&i| g.parts[i].label == label).collect() }
/// A pipe with no burner on it: the engines' and the satellite's.
pub fn cold_line(p: &Part) -> bool { p.label == "E" || p.label == "S" }
/// The number painted on a fuel pipe's valve, and the furnace whose flame the pipe feeds. "" is the riser, that all of them hang on.
pub fn supply(g: &Game, pipe: usize) -> &'static str { g.parts[pipe].label }
/// Pour everything while the burners are lit, then let the last flames empty the pipes.
pub fn make_kettle_safe(g: &mut Game) {
    pour_all(g);
    for l in ["", "1", "2", "3", "4", "5"] { for i in valves(g, l) { if g.parts[i].on { use_part(g, i); } } }
    wait(g, 12.0, |g| !g.parts.iter().any(|p| p.alive && p.role == Role::FuelLine && p.content > 0.05 && !cold_line(p)));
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
    // small arms and bins swing wide here: look where a piece will be over the next few seconds as well
    if burners(g) { return g.parts.iter().enumerate().any(|(i, q)| { if !q.alive || !g.loose(i) { return false; } let vel = g.bodies[q.body].vel; [0.0f32, 1.0, 2.0, 3.0, 4.0].iter().any(|s| { let r = g.ppos(i) + vel * *s - p; let t = r.dot(n).clamp(0.0, len); (r - n * t).len() < q.radius.min(1.6) + 0.35 }) }); }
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
/// Shut the valve behind a pipe and wait for its flame to empty it. The riser needs both tanks shut and a flame still lit.
pub fn empty(g: &mut Game, i: usize) {
    for k in valves(g, supply(g, i)) { if g.parts[k].on { use_part(g, k); } }
    g.eye = v(12.0, 14.0, -12.0);
    if !wait(g, 8.0, |g| !g.volatile(i)) { for k in roles(g, Role::Purge) { if g.net(k).contains(&i) { use_part(g, k); } } }
    assert!(wait(g, 8.0, |g| !g.volatile(i)), "the {} never emptied", g.parts[i].name);
}
fn clear_view(g: &Game, i: usize, p: V3) -> Option<V3> { (1..12).find_map(|s| vantage(g, p, Hit::Part(i), s * 77).filter(|e| { let a = g.cast(*e, (p - *e).norm(), 20.0, false); matches!(g.lands(i, a.p, a.n).0, Lands::Mould(_)) })) }
/// Would cutting this seam open a pipe with fuel in it?
pub fn full_fuel(g: &Game, k: usize) -> bool { let j = &g.joints[k]; j.line == Line::Fuel && [j.a, j.b].iter().any(|&i| g.volatile(i) || g.parts[i].role == Role::FuelValve && g.parts[i].on && g.fed[i]) }
/// Metal that starts to set if this part is taken out of the way: a fuel pipe has to be emptied first, and its flame with it.
pub fn cost(g: &Game, i: usize) -> f32 {
    // a full furnace in front of another one is not a thing to clear away
    if g.liquid(i) > 0.5 { return 1e6; }
    if g.parts[i].role != Role::FuelLine { return 0.0; }
    let l = supply(g, i);
    g.melts.iter().filter(|m| m.kind == Hold::Vessel && m.set <= 0.0 && m.heat.iter().any(|&h| g.flame(h)) && (l.is_empty() || g.parts[m.part].label == l)).map(|m| m.liquid()).sum::<f32>() - if l.is_empty() { 1.0 } else { 0.0 }
}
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
        let i = rest.or_else(|| list.iter().filter_map(|x| if let Lands::Part(i) = x.3 { Some(i) } else { None }).min_by(|&a, &b| cost(g, a).total_cmp(&cost(g, b)))).unwrap_or_else(|| panic!("metal left and nowhere to pour it: loose moulds {:?} {:?} {:?} {:?}", g.melts.iter().filter(|m| m.kind == Hold::Mould && !m.spent).map(|m| (g.parts[m.part].name, g.ppos(m.part), g.parts[m.part].alive, g.loose(m.part))).collect::<Vec<_>>(), list.iter().map(|x| (g.parts[x.0].name, x.2, x.3)).collect::<Vec<_>>(), g.slips.iter().map(|x| x.name).collect::<Vec<_>>(), g.melts.iter().map(|m| (m.kind, m.amount, m.set, m.spent, g.parts[m.body()].alive)).collect::<Vec<_>>()));
        if g.volatile(i) { empty(g, i); }
        // open only the breaker that feeds it: the other vessel stays hot
        for b in roles(g, Role::Breaker) { if g.powered(i) && g.parts[b].on { g.parts[b].on = false; g.nets(); let dead = !g.powered(i); g.parts[b].on = true; g.nets(); if dead { use_part(g, b); } } }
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
                g.aim.hit == Hit::Joint(k) && !needed(g, &g.marked) && !g.marked.iter().any(|&m| full_fuel(g, m)) && g.marked.iter().all(|&m| { let j = &g.joints[m]; j.a == i || j.b == i || !(g.wet_seam(m) || g.powered(j.a) && g.powered(j.b) || [j.a, j.b].iter().any(|&q| g.parts[q].role == Role::Mould || g.parts[q].name == "Mould hanger")) })
            });
            assert!(clean, "no clean cut on the {}: {:?}", g.parts[i].name, g.marked.iter().map(|&m| (g.parts[g.joints[m].a].name, g.parts[g.joints[m].b].name)).collect::<Vec<_>>());
            g.input.laser = true;
            for _ in 0..200 { if !g.joints[k].alive { break; } let t = g.jpos(k); aim_at(g, t); g.step(); }
            g.input.laser = false;
            if std::env::var("TRACE").is_ok() { println!("{:.0}s cut {} / {}: volatile {:?} {:?}", g.time, g.parts[g.joints[k].a].name, g.parts[g.joints[k].b].name, (0..g.parts.len()).filter(|&i| g.volatile(i)).map(|i| (g.parts[i].name, g.parts[i].content)).collect::<Vec<_>>(), g.slips.iter().map(|x| (x.name, x.count)).collect::<Vec<_>>()); }
        }
        // taken away, as a tether would
        let b = g.parts[i].body;
        g.bodies[b].pos += v(0.0, 0.0, -60.0);
        g.bodies[b].vel = ZERO;
        calm(g);
    }
    if !g.melts.is_empty() { g.eye = v(12.0, 14.0, -12.0); assert!(wait(g, 400.0, |g| (0..g.parts.len()).all(|i| g.liquid(i) < 0.01)), "metal that never sets"); }
}
