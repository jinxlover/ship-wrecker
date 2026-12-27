//! Slow Abacus: its own magnets, its clamps, and the way every load leaves.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*};

const SHIP: usize = 6;
fn guide(g: &Game, l: &str) -> usize { g.parts.iter().position(|p| p.role == Role::Magnet && p.label == l).expect("no guide") }
fn cut_free(g: &mut Game, i: usize) { while let Some(k) = (0..g.joints.len()).find(|&k| g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i)) { g.cut_joint(k); } }
fn count(g: &Game, n: &str) -> u32 { g.slips.iter().filter(|s| s.name == n).map(|s| s.count).sum() }
fn run(g: &mut Game, secs: f32, done: impl Fn(&Game) -> bool) -> bool { for _ in 0..(secs / DT) as usize { if done(g) { return true; } g.step(); } done(g) }
fn away(g: &mut Game) { (g.eye, g.vel) = (v(0.0, 60.0, 0.0), ZERO); }
fn no_power(g: &mut Game) { for i in roles(g, Role::Breaker) { g.parts[i].on = false; } g.nets(); for i in roles(g, Role::Coil) { g.parts[i].content = 0.0; } }
/// Lay a free keeper on the poles of a guide.
fn close(g: &mut Game, m: usize) -> bool {
    let k = roles(g, Role::Keeper).into_iter().find(|&k| g.held(g.parts[k].body).is_none()).expect("no keeper left");
    cut_free(g, k);
    let (o, n) = g.poles(m);
    let b = g.parts[k].body;
    (g.bodies[b].pos, g.bodies[b].vel, g.bodies[b].w) = (o + n * 0.7, ZERO, ZERO);
    run(g, 1.0, |g| g.closed(m))
}

#[test] fn each_guide_starts_as_its_own_problem() {
    let g = fresh(SHIP, 4);
    let on = |l: &str| { let m = guide(&g, l); let mut n: Vec<_> = g.mag.holds.iter().filter(|h| h.magnet == m).map(|h| g.parts.iter().find(|p| p.body == h.body).unwrap().name).collect(); n.sort(); (g.blocked(m), n) };
    assert_eq!(on("GUIDE 1"), (false, vec!["Box door"]));
    assert_eq!(on("GUIDE 2"), (true, vec!["Box door"]));
    assert_eq!(on("GUIDE 3"), (false, vec!["Steel box"]));
    assert_eq!(roles(&g, Role::Keeper).len(), 4, "one for each guide and a spare");
}
/// The box nobody pinned: a tether cannot take it from the open magnet, and it leaves by itself once a keeper is on.
#[test] fn the_unpinned_box_leaves_when_its_guide_is_closed() {
    let mut g = fresh(SHIP, 4);
    away(&mut g);
    let m = guide(&g, "GUIDE 3");
    let b = g.mag.holds.iter().find(|h| h.magnet == m).unwrap().body;
    let i = (0..g.parts.len()).find(|&i| g.parts[i].body == b).unwrap();
    g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(0)));
    run(&mut g, 4.0, |_| false);
    assert!(g.held(b).is_some(), "the tether won against the field");
    assert!(close(&mut g, m));
    assert!(run(&mut g, 30.0, |g| !g.bodies[b].alive), "it never reached the Press");
    assert!(g.slips.is_empty(), "{:?}", g.slips.iter().map(|s| s.name).collect::<Vec<_>>());
}
/// A box is latched to its clamp. With the breaker closed that latch bites, with it open and drained it does not.
#[test] fn the_latch_of_a_live_clamp_bites() {
    for live in [true, false] {
        let mut g = fresh(SHIP, 4);
        away(&mut g);
        if !live { no_power(&mut g); }
        let latches: Vec<usize> = (0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; j.kind == Kind::Latch && [j.a, j.b].iter().any(|&i| g.parts[i].name == "Clamp magnet") }).collect();
        assert_eq!(latches.len(), 12, "one for each place");
        g.cut_joint(latches[0]);
        assert_eq!(count(&g, "Cut a charged coil"), live as u32);
    }
}
/// With its own guide closed and its seams cut, one tether takes every load to its bay past everything that is still in place.
#[test] fn every_load_leaves_sideways_from_a_whole_ship() {
    let n = fresh(SHIP, 4).parts.len();
    let mut bad = vec![];
    for i in 0..n {
        let mut g = fresh(SHIP, 4);
        if !["Steel box", "Cold box", "Roll rack", "Tank frame", "Steel roll"].contains(&g.parts[i].name) { continue; }
        away(&mut g);
        no_power(&mut g);
        close_magnets(&mut g);
        let (name, bay, at) = (g.parts[i].name, g.parts[i].bay as usize, g.ppos(i));
        // a cold box goes with its cooling unit, a rack and a tank frame go with what is in them
        let rides = |g: &Game, k: usize| matches!((name, g.parts[k].name), ("Cold box", "Cooling unit") | ("Roll rack", "Steel roll") | ("Tank frame", "Box tank"));
        while let Some(k) = (0..g.joints.len()).find(|&k| { let j = &g.joints[k]; j.alive && (j.a == i && !rides(&g, j.b) || j.b == i && !rides(&g, j.a)) }) { g.cut_joint(k); }
        let b = g.parts[i].body;
        g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(bay)));
        if !run(&mut g, 45.0, |g| !g.bodies[b].alive) { bad.push(format!("{name} at {at:?} is at {:?}", g.bodies[b].pos)); }
    }
    assert!(bad.is_empty(), "stuck: {bad:#?}");
}
/// The two short cuts found in Review 3: through a split beam, and through a slit beside the bow frame.
#[test] fn there_is_no_short_cut_to_the_first_breaker() {
    let g = fresh(SHIP, 4);
    for n in ["Top beam", "Lower beam"] { let p = g.parts.iter().filter(|p| p.name == n).min_by(|a, b| a.pos.z.total_cmp(&b.pos.z)).unwrap(); assert!(p.prims.len() > 1, "the first {n} can be split"); }
    let i = roles(&g, Role::Breaker).into_iter().min_by(|&a, &b| g.ppos(a).z.total_cmp(&g.ppos(b).z)).unwrap();
    let (c, mut r) = (g.ppos(i), Rng(31));
    let (e, t) = (v(-1.90, -3.00, -9.28), v(-0.14, 0.19, -6.61));
    assert!(g.cast(e, (t - e).norm(), 9.0, false).hit != Hit::Part(i), "the slit beside the bow frame is open");
    // from a ring round the bow frame, at every face of the breaker
    let mut seen = vec![];
    for _ in 0..600_000 {
        let t = c + v(r.r(-0.4, 0.4), r.r(-0.34, 0.34), r.r(-0.14, 0.14));
        let a = r.r(0.0, 6.283);
        let e = v(a.cos() * r.r(1.7, 5.0), a.sin() * r.r(2.4, 5.0), r.r(-11.0, -7.5));
        if g.cast(e, (t - e).norm(), 9.0, false).hit == Hit::Part(i) && sdf(&g, e) > 0.42 { seen.push(e); }
    }
    assert!(seen.is_empty(), "{} ways in, such as {:?}", seen.len(), seen.first());
}
/// With the worst tools there is a way back from the wrong order: the box can be sent home, or dragged off the poles it lands on.
#[test] fn the_unpinned_box_is_no_trap_with_the_first_tools() {
    for middle_first in [true, false] {
        let mut g = fresh(SHIP, 0);
        away(&mut g);
        no_power(&mut g);
        let m = guide(&g, "GUIDE 3");
        let b = g.mag.holds.iter().find(|h| h.magnet == m).unwrap().body;
        let i = (0..g.parts.len()).find(|&i| g.parts[i].body == b).unwrap();
        if middle_first { close_magnets(&mut g); } else { assert!(close(&mut g, m)); }
        g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(0)));
        let home = run(&mut g, 60.0, |g| !g.bodies[b].alive);
        assert!(home || g.bodies[b].mass * ship_wrecker::magnets::PULL * 0.35 <= g.grip(), "middle first: {middle_first}, stuck and too heavy to drag");
        assert!(home || !middle_first, "the right order must work with one tether");
    }
}
#[test] fn a_box_or_a_beam_takes_the_arc() {
    for (e, hurts) in [(v(-4.8, 1.5, -0.0), true), (v(-4.8, -1.5, 0.0), false), (v(0.0, 0.9, 1.9), true), (v(0.0, 3.7, 1.2), false)] {
        let mut g = fresh(SHIP, 0);
        for _ in 0..(5.0 / DT) as usize { (g.eye, g.vel) = (e, ZERO); g.step(); }
        assert_eq!(count(&g, "Flew into an arc") > 0, hurts, "at {e:?}");
    }
}
/// One station drains while the others are live, and the game says so.
#[test] fn each_station_drains_by_itself() {
    let mut g = fresh(SHIP, 0);
    let i = roles(&g, Role::Breaker).into_iter().max_by(|&a, &b| g.ppos(a).z.total_cmp(&g.ppos(b).z)).unwrap();
    use_part(&mut g, i);
    away(&mut g);
    g.msgs.clear();
    assert!(run(&mut g, 16.0, |g| g.msgs.iter().any(|m| m.0 == "Station 3 is drained. Safe to cut.")));
    let near = |g: &Game, z: f32| roles(g, Role::Coil).into_iter().filter(|&c| (g.ppos(c).z - z).abs() < 1.0).map(|c| g.charge(c)).fold(0.0, f32::max);
    assert!(near(&g, 6.0) == 0.0 && near(&g, 0.0) == 1.0);
}
/// The quick way in: take the inner wall out of the open box. The breaker can then be worked from inside it, with arcs on one side.
#[test] fn the_open_box_is_a_way_to_the_first_breaker() {
    let mut g = fresh(SHIP, 4);
    let i = roles(&g, Role::Breaker).into_iter().min_by(|&a, &b| g.ppos(a).z.total_cmp(&g.ppos(b).z)).unwrap();
    let k = (0..g.parts.len()).find(|&k| { let p = &g.parts[k]; p.name == "Steel plate" && (p.pos.x - 1.35).abs() < 0.1 && p.pos.z < -6.0 }).expect("no inner wall");
    let mut r = Rng(8);
    let c = g.ppos(i);
    let mut ways = |g: &Game| (0..200_000).filter(|_| { let e = v(r.r(1.4, 5.5), r.r(-3.0, 0.0), r.r(-8.4, -5.0)); let t = c + v(r.r(-0.34, 0.34), r.r(-0.34, 0.34), 0.0); (t - e).len() < 6.0 && g.cast(e, (t - e).norm(), 6.0, false).hit == Hit::Part(i) && sdf(g, e) > 0.42 }).count();
    assert_eq!(ways(&g), 0);
    g.parts[k].alive = false;
    let n = ways(&g);
    assert!(n > 50, "{n} spots");
}
/// A room's door jammed inside the loose stern is let go. A bunk that works its way out of the same room is not.
#[test] fn a_tether_lets_go_inside_a_loose_section() {
    for (name, jams) in [("Bunk room door", true), ("Crew bunk", false)] {
        let mut g = fresh(SHIP, 4);
        away(&mut g);
        no_power(&mut g);
        close_magnets(&mut g);
        let i = g.parts.iter().position(|p| p.name == name).unwrap();
        let k = g.parts.iter().position(|p| p.name == "Tail frame").unwrap();
        for j in 0..g.joints.len() {
            let (a, b) = (g.joints[j].a, g.joints[j].b);
            let beam = |k: usize| g.parts[k].name.ends_with("beam");
            if g.joints[j].alive && (a == i || b == i || beam(a) && beam(b)) { g.cut_joint(j); }
        }
        assert!(!g.bodies[g.parts[k].body].fixed && g.parts[i].body != g.parts[k].body, "nothing came loose");
        g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(g.parts[i].bay as usize)));
        let body = g.parts[i].body;
        assert!(run(&mut g, 100.0, |g| g.tethers.is_empty()), "{name}: still tied");
        assert_eq!((g.bodies[body].alive, g.msgs.iter().any(|m| m.0.starts_with("Tether let go"))), (jams, jams), "{name}");
    }
}
/// Twelve clamps fire at once. They are heard once a cycle at each station, and the warning shows only near them.
#[test] fn a_station_arcs_with_one_sound() {
    let mut g = fresh(SHIP, 0);
    away(&mut g);
    let mut n = [0, 0];
    for _ in 0..(5.0 / DT) as usize { g.ev.clear(); g.step(); for e in &g.ev { if e.name == "charge" { n[0] += 1; } if e.name == "arc" { n[1] += 1; } } }
    assert_eq!(n, [3, 3]);
    assert!(!g.arcs_near());
    g.eye = v(-4.8, 1.5, 0.0);
    assert!(g.arcs_near());
    no_power(&mut g);
    assert!(!g.arcs_near());
}
/// The banner is for places where the next arc could reach you, not for half the yard.
#[test] fn the_clamp_warning_keeps_quiet_out_of_reach() {
    let mut g = fresh(SHIP, 0);
    let mut r = Rng(5);
    let (mut all, mut warned) = (0, 0);
    while all < 2000 {
        let e = v(r.r(-8.0, 8.0), r.r(-8.0, 8.0), r.r(-14.0, 16.0));
        let d = sdf(&g, e);
        if !(0.5..3.0).contains(&d) { continue; }
        g.eye = e;
        all += 1;
        warned += g.arcs_near() as u32;
    }
    assert!(warned * 100 / all < 35 && warned > 100, "{warned} of {all}");
}
/// Steel beside an open magnet is named as such, and a bolted box says why it stays.
#[test] fn a_bolted_box_says_why_it_stays() {
    let mut g = fresh(SHIP, 0);
    let i = (0..g.parts.len()).find(|&i| g.parts[i].name == "Steel box" && g.held(g.parts[i].body).is_none()).unwrap();
    let c = g.ppos(i);
    g.pending = Some(End::Part(i, ZERO));
    let b = g.bays[g.parts[i].bay as usize].pos;
    g.eye = b + (c - b).norm() * 9.0;
    aim_at(&mut g, b);
    g.press_tether();
    assert!(g.msgs.iter().any(|m| m.0.starts_with("Still bolted on by 3 seams")), "{:?}", g.msgs);
}
