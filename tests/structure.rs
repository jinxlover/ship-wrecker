//! Ships are put together sensibly: everything touches, everything is held, everything can be reached.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*};

#[test] fn seams_touch_both_parts() {
    let mut bad = vec![];
    for s in 0..SHIPS.len() {
        let ship = build(s);
        for j in ship.joints.iter().filter(|j| j.alive) {
            for i in [j.a, j.b] {
                let d = ship.parts[i].sdf(j.pos).0;
                if d > 0.27 { bad.push(format!("{}: {} / {}: {} is {d:.2} m away", SHIPS[s].name, ship.parts[j.a].name, ship.parts[j.b].name, ship.parts[i].name)); }
            }
        }
    }
    assert!(bad.is_empty(), "{} bad seams:\n{}", bad.len(), bad.join("\n"));
}
#[test] fn nothing_floats_free_at_the_start() {
    for s in 0..SHIPS.len() {
        let g = fresh(s, 0);
        let mut seen = vec![false; g.parts.len()];
        let mut q = vec![g.parts.iter().position(|p| p.anchor).expect("no anchor")];
        while let Some(i) = q.pop() {
            if std::mem::replace(&mut seen[i], true) { continue; }
            for j in &g.joints { if j.a == i { q.push(j.b) } else if j.b == i { q.push(j.a) } }
        }
        let loose: Vec<_> = (0..seen.len()).filter(|&i| !seen[i]).map(|i| (i, g.parts[i].name)).collect();
        assert!(loose.is_empty(), "{}: unattached {loose:?}", SHIPS[s].name);
    }
}
/// Solid parts may touch, but one should not sit deep inside another.
#[test] fn parts_do_not_overlap() {
    let mut bad = vec![];
    for s in 0..SHIPS.len() {
        let ship = build(s);
        let mut pts = vec![];
        for (i, p) in ship.parts.iter().enumerate() {
            for (k, q) in ship.parts.iter().enumerate() {
                if i == k || (p.pos - q.pos).len() > p.radius + q.radius { continue; }
                let mut deep = 0.0f32;
                for x in &p.prims { x.samples(&mut pts); for l in &pts { deep = deep.max(-q.sdf(p.pos + p.rot.rot(x.pos + x.rot.rot(*l))).0); } }
                if deep > 0.12 { bad.push(format!("{}: {} is {deep:.2} m inside {}", SHIPS[s].name, p.name, q.name)); }
            }
        }
    }
    bad.sort(); bad.dedup();
    assert!(bad.is_empty(), "{} overlaps:\n{}", bad.len(), bad.join("\n"));
}
/// Stand somewhere with a clear view of each seam, fire, and see it part, with the ship made safe first.
fn every_seam_can_be_cut(s: usize) { every_seam_at(s, s.min(4) as u8) }
fn every_seam_at(s: usize, lv: u8) {
    {
        let mut g = fresh(s, lv);
        make_safe(&mut g);
        // charges have tests of their own, in tests/courtesy.rs
        for p in &mut g.parts { if p.role == Role::Charge { p.content = 0.0; } }
        let (n, mut secs) = (g.joints.len(), 0.0);
        let mut tries = vec![0; n];
        loop {
            g.core = 0.0;
            g.rad.dose = 0.0;
            // sources that are parts cannot be switched off first, and this test is about seams
            if g.hot().next().is_some() { g.slips.retain(|x| !x.name.starts_with("Took a dose")); }
            let mut left: Vec<usize> = (0..n).filter(|&k| g.joints[k].alive).collect();
            if left.is_empty() { break; }
            // what holds a lock pin comes off after the bobbins, as the warning says
            left.sort_by_key(|&k| g.cage_risk(k) == 6);
            // any whole stretch of the seam will do: a player aims at the part they can see
            let look = |g: &Game| { let spots = |k: usize| { let mut s = vec![g.jpos(k)]; for (a, b) in g.joints[k].runs() { for t in [0.5, 0.05, 0.95] { s.push(g.seam_at(k, mix(a, b, t))); } } s };
                left.iter().find_map(|&k| spots(k).into_iter().find_map(|t| vantage(g, t, Hit::Joint(k), 77 + (k + tries[k] * 1000) as u32).map(|e| (k, e, (t != g.jpos(k)).then_some(t))))) };
            // plates that are already free still float where they were: when they hide what is left, the player pulls them away
            let found = look(&g).or_else(|| {
                for i in 0..g.parts.len() { if g.parts[i].alive && g.loose(i) && !g.joints.iter().any(|j| j.alive && (g.parts[j.a].body == g.parts[i].body || g.parts[j.b].body == g.parts[i].body)) { let b = g.parts[i].body; g.bodies[b].pos = v(40.0 + b as f32 * 3.0, 60.0, 0.0); } }
                look(&g)
            });
            let Some((k, e, spot)) = found else {
                panic!("{}: buried seams: {:?}", SHIPS[s].name, left.iter().map(|&k| (g.parts[g.joints[k].a].name, g.parts[g.joints[k].b].name)).collect::<Vec<_>>())
            };
            g.eye = e;
            g.vel = ZERO;
            g.input.laser = true;
            for n in 0..600 { if !g.joints[k].alive { break; } let t = spot.filter(|_| n < 40).unwrap_or(g.jpos(k)); aim_at(&mut g, t); g.step(); secs += DT; }
            g.input.laser = false;
            calm(&mut g);
            // lead lies over a source on purpose: once it is free the player lifts it off
            for i in 0..g.parts.len() { if g.parts[i].alive && g.parts[i].style == Style::Lead && g.loose(i) && !(0..n).any(|k| g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i)) { let b = g.parts[i].body; g.bodies[b].pos = v(0.0, 30.0 + i as f32, 0.0); } }
            tries[k] += 1;
            assert!(tries[k] < 12, "{}: a seam in plain view will not part: {} to {}, {:?}, aim {:?} focus {:?} from {e:?} at {:?} half {:?}", SHIPS[s].name, g.parts[g.joints[k].a].name, g.parts[g.joints[k].b].name, g.joints[k].kind, g.aim.hit, g.focus, g.jpos(k), g.joints[k].half);
        }
        // this player stands anywhere with a view, so a loaded beam may catch them; on a safe ship nothing else may
        let sprung: u32 = g.slips.iter().filter(|x| x.name == "Stood in front of a loaded part").map(|x| x.count).sum();
        assert!(g.slips.iter().all(|x| x.name == "Stood in front of a loaded part") && 100.0 - g.suit <= sprung as f32 * 10.0 * g.armour() + 0.1, "{} hurt a careful player: {} {}", SHIPS[s].name, g.suit, g.why);
        println!("{}: {} parts, {n} seams, {secs:.0}s of burning, {:.0} t", SHIPS[s].name, g.parts.len(), g.parts.iter().map(|p| p.mass).sum::<f32>() / 1000.0);
    }
}
#[test] fn seams_of_the_mudlark() { every_seam_can_be_cut(0) }
#[test] fn seams_of_the_paper_heron() { every_seam_can_be_cut(1) }
#[test] fn seams_of_the_tin_orchard() { every_seam_can_be_cut(2) }
#[test] fn seams_of_the_quiet_thunder() { every_seam_can_be_cut(3) }
#[test] fn seams_of_the_winter_assembly() { every_seam_can_be_cut(4) }
#[test] fn seams_of_the_quick_linnet() { every_seam_can_be_cut(LINNET) }
#[test] fn seams_of_the_slow_burdock() { every_seam_can_be_cut(BURDOCK) }
#[test] fn seams_of_the_slow_burdock_with_the_first_cutter() { every_seam_at(BURDOCK, 0) }
/// True if a shot at this seam from here would come back, crack glass or land on live power.
fn bites(g: &mut Game, e: V3, k: usize, t: V3) -> bool {
    let was = (g.eye, g.view, g.focus);
    g.eye = e;
    aim_at(g, t);
    g.aim = g.cast(g.eye, g.fwd(), 80.0, true);
    g.focus = g.find_focus();
    g.look_along();
    let live = |g: &Game, k: usize| { let j = &g.joints[k]; j.line == Line::Power && g.powered(j.a) && g.powered(j.b) };
    let bad = g.focus.is_none_or(|f| f.0 != k) || g.bounce_word().is_some_and(|w| w.1) || g.marked.iter().any(|&k| live(g, k));
    (g.eye, g.view, g.focus) = was;
    bad
}
/// Careful Noon: every seam has a place to shoot it from that neither cracks glass, comes back nor touches live power.
#[test] fn seams_of_the_careful_noon() {
    let s = CAREFUL;
    let mut g = fresh(s, 4);
    make_safe(&mut g);
    let n = g.joints.len();
    let mut tries = vec![0; n];
    loop {
        // each breaker as soon as nothing is left in the way of what it folds
        open_breakers(&mut g);
        assert!(wait(&mut g, 5.0, |g| g.hinges.iter().all(|h| h.at == 0.0 || h.at == 1.0)), "a hinge stuck");
        if !g.joints.iter().any(|j| j.alive) { break; }
        // what is still live waits for its breaker
        let left: Vec<usize> = (0..n).filter(|&k| { let j = &g.joints[k]; j.alive && !(j.line == Line::Power && g.powered(j.a) && g.powered(j.b)) }).collect();
        // any whole stretch of the seam will do: a player aims at the part they can see
        let look = |g: &mut Game| left.iter().find_map(|&k| {
            let mut spots = vec![g.jpos(k)];
            for (a, b) in g.joints[k].runs() { for t in [0.5, 0.05, 0.95] { spots.push(g.seam_at(k, mix(a, b, t))); } }
            spots.into_iter().find_map(|t| (0..12).find_map(|n| vantage(g, t, Hit::Joint(k), 77 + k as u32 + (n + tries[k] * 12) * 1000).filter(|&e| !bites(g, e, k, t))).map(|e| (k, e, t)))
        });
        let found = look(&mut g).or_else(|| {
            // loose plates that hide what is left are pulled away
            for i in 0..g.parts.len() { if g.parts[i].alive && g.loose(i) && !g.joints.iter().any(|j| j.alive && (g.parts[j.a].body == g.parts[i].body || g.parts[j.b].body == g.parts[i].body)) { let b = g.parts[i].body; g.bodies[b].pos = v(40.0 + b as f32 * 3.0, 60.0, 0.0); } }
            look(&mut g)
        });
        let Some((k, e, spot)) = found else { panic!("no harmless shot at: {:?}", left.iter().map(|&k| (g.parts[g.joints[k].a].name, g.parts[g.joints[k].b].name)).collect::<Vec<_>>()) };
        g.eye = e;
        g.vel = ZERO;
        g.input.laser = true;
        for _ in 0..200 { if !g.joints[k].alive { break; } aim_at(&mut g, spot); g.step(); }
        g.input.laser = false;
        calm(&mut g);
        tries[k] += 1;
        if tries[k] > 1 { eprintln!("again {}: {} to {} left {:b} aim {:?}", tries[k], g.parts[g.joints[k].a].name, g.parts[g.joints[k].b].name, g.joints[k].left, g.aim.hit); }
        assert!(!g.joints[k].alive || tries[k] < 12, "a seam in plain view will not part: {} to {}, {:?} aim {:?} focus {:?} word {:?} marked {:?} left {:b} from {e:?} at {:?} half {:?}", g.parts[g.joints[k].a].name, g.parts[g.joints[k].b].name, g.joints[k].kind, g.aim.hit, g.focus, g.bounce_word(), g.marked, g.joints[k].left, g.jpos(k), g.joints[k].half);
        assert!(g.slips.is_empty() && g.suit == 100.0, "{} to {} from {e:?}: {:?} {}", g.parts[g.joints[k].a].name, g.parts[g.joints[k].b].name, g.slips.iter().map(|x| x.name).collect::<Vec<_>>(), g.suit);
    }
    println!("{}: {} parts, {n} seams", SHIPS[s].name, g.parts.len());
}
/// Borrowed Shade has pipes to dry first. What the sun does to them is tested in `cold.rs`.
#[test] fn seams_of_the_borrowed_shade() {
    let s = SHADE;
    let mut g = Game::new();
    g.save.ext.open = (1 << SHIPS.len()) - 1; g.save.up = [4; 6];
    g.start(s);
    for r in [Role::TankValve, Role::Breaker, Role::AirValve] { for i in roles(&g, r) { if r != Role::TankValve || g.parts[i].on { use_part(&mut g, i); } } }
    assert!(wait(&mut g, 12.0, |g| g.rooms.iter().all(|r| r.p < 0.02)));
    for i in roles(&g, Role::ColdLine) { g.parts[i].content = 0.0; }
    let n = g.joints.len();
    loop {
        let left: Vec<usize> = (0..n).filter(|&k| g.joints[k].alive).collect();
        if left.is_empty() { break; }
        let Some((k, e)) = left.iter().find_map(|&k| vantage(&g, g.jpos(k), Hit::Joint(k), 77 + k as u32).map(|e| (k, e))) else {
            panic!("{}: buried seams: {:?}", SHIPS[s].name, left.iter().map(|&k| (g.parts[g.joints[k].a].name, g.parts[g.joints[k].b].name)).collect::<Vec<_>>())
        };
        g.eye = e;
        g.vel = ZERO;
        g.input.laser = true;
        for _ in 0..600 { if !g.joints[k].alive { break; } let t = g.jpos(k); aim_at(&mut g, t); g.step(); }
        g.input.laser = false;
        calm(&mut g);
    }
    let sprung: u32 = g.slips.iter().filter(|x| x.name == "Stood in front of a loaded part").map(|x| x.count).sum();
    assert!(g.slips.iter().all(|x| x.name == "Stood in front of a loaded part") && 100.0 - g.suit <= sprung as f32 * 10.0 * g.armour() + 0.1, "{} hurt a careful player: {} {:?}", SHIPS[s].name, g.suit, g.slips.iter().map(|x| x.name).collect::<Vec<_>>());
}
#[test] fn seams_of_the_lean_almanac() { every_seam_can_be_cut(ALMANAC) }
#[test] fn seams_of_the_patient_harrow() { every_seam_can_be_cut(HARROW) }
#[test] fn seams_of_the_grave_courtesy() { every_seam_can_be_cut(COURTESY) }
#[test] fn seams_of_the_slow_avalanche() { every_seam_can_be_cut(AVALANCHE) }
#[test] fn seams_of_the_unrung_bell() { every_seam_can_be_cut(UNRUNG) }
#[test] fn seams_of_the_evening_ropewalk() { every_seam_can_be_cut(ROPEWALK) }
