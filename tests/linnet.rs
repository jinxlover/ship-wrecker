//! The Quick Linnet's puzzle: a second fuel valve under sprung covers, each latched in line with a fuel collar.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*};

fn named(g: &Game, n: &str) -> usize { (0..g.parts.len()).find(|&i| g.parts[i].alive && g.parts[i].name == n).unwrap() }
fn latches(g: &Game) -> [usize; 2] { let k = seam_of(g, "Pump cover", "Side rail"); if g.jpos(k[0]).x > 0.0 { [k[0], k[1]] } else { [k[1], k[0]] } }
fn top(g: &Game) -> usize { seam_of(g, "Pump cover", "Pump cover")[0] }
fn cover(g: &Game, x: f32) -> usize { (0..g.parts.len()).find(|&i| g.parts[i].name == "Pump cover" && g.parts[i].pos.x * x > 0.0).unwrap() }
fn stand(g: &mut Game, e: V3, t: V3) { g.eye = e; g.vel = ZERO; aim_at(g, t); for _ in 0..5 { g.eye = e; g.vel = ZERO; g.step(); } }
fn shoot(g: &mut Game) { let e = g.eye; for _ in 0..60 { if g.reload <= 0.0 { break; } g.step(); g.eye = e; } g.key(7, true); g.step(); g.key(7, false); }
fn on_fuel(g: &Game) -> bool { g.marked.iter().any(|&m| g.joints[m].line == Line::Fuel) }

/// The blade starts level. Level, it has the latch and the fuel collar beside it; upright, the latch alone.
#[test] fn the_blade_must_be_turned_at_the_side_latches() {
    for side in 0..2 { for lv in 0..5 {
        let mut g = fresh(5, lv);
        let k = latches(&g)[side];
        let t = g.jpos(k);
        let x = t.x.signum();
        stand(&mut g, t + v(x * 2.4, 0.5, 0.0), t);
        assert!(g.marked.contains(&k), "side {side}, level {lv}: latch not under the blade");
        assert!(on_fuel(&g), "side {side}, level {lv}, blade level: {:?}", g.marked);
        { let mut h = fresh(5, lv); stand(&mut h, t + v(x * 2.4, 0.5, 0.0), t); shoot(&mut h); assert!(!h.fires.is_empty() && h.slips.iter().any(|s| s.name == "Cut a full fuel line")); }
        g.key(14, true); g.key(14, false);
        for _ in 0..5 { g.step(); }
        assert!(g.marked.contains(&k) && !on_fuel(&g), "side {side}, level {lv}, blade upright: {:?}", g.marked);
        shoot(&mut g);

        assert!(!g.joints[k].alive && g.fires.is_empty() && g.slips.is_empty());
    } }
}
/// With the covers on, nothing in the bay can be seen, so it cannot be used or shot either. No shot opens a cover part way.
#[test] fn the_covers_hide_the_bay_and_cannot_be_split() {
    let g = fresh(5, 4);
    let inside = ["Bottle valve", "Start bottle", "Start line", "Fuel pump"].map(|n| named(&g, n));
    let mut r = Rng(11);
    let (mut covers, mut seen) = (0, vec![]);
    for _ in 0..60000 {
        let i = inside[(r.f() * 4.0) as usize % 4];
        let h = g.parts[i].half;
        let t = g.ppos(i) + v(r.r(-h.x, h.x), r.r(-h.y, h.y), r.r(-h.z, h.z));
        let d = r.dir();
        let e = v(0.0, 0.0, 1.98) + d * r.r(1.6, 7.0);
        if sdf(&g, e) < 0.05 { continue; }
        let a = g.cast(e, (t - e).norm(), 14.0, false);
        match a.hit {
            Hit::Part(k) if inside.contains(&k) => seen.push((g.parts[k].name, a.p)),
            Hit::Joint(j) if inside.contains(&g.joints[j].a) || inside.contains(&g.joints[j].b) => seen.push((g.parts[g.joints[j].b].name, a.p)),
            Hit::Part(k) if g.parts[k].name == "Pump cover" => { covers += 1; assert!(g.split_at(k, a.n, a.p).is_none(), "a shot can split a cover"); }
            _ => {}
        }
    }
    assert!(covers > 5000, "only {covers} looks at a cover");
    for s in seen.iter().step_by(1 + seen.len() / 12) { println!("{s:?}"); }
    assert!(seen.is_empty(), "{} looks into the closed bay, first {:?}", seen.len(), seen[0]);
}
/// Whichever fixing goes last, the cover springs up and to its own side, and only somebody standing there is hit.
#[test] fn a_cover_springs_out_whichever_fixing_goes_last() {
    for x in [1.0f32, -1.0] { for last_top in [false, true] { for (e, hurt) in [(v(x * 2.6, 2.0, 2.0), true), (v(-x * 1.4, 2.6, 2.0), false), (v(x * 3.0, -1.6, 2.0), false)] {
        let mut g = fresh(5, 4);
        for i in 0..g.parts.len() { if g.parts[i].role == Role::FuelValve { g.parts[i].on = false; } }
        let (l, t, i) = (latches(&g)[if x > 0.0 { 0 } else { 1 }], top(&g), cover(&g, x));
        g.eye = e; g.vel = ZERO;
        for k in if last_top { [l, t] } else { [t, l] } { g.cut_joint(k); }
        for _ in 0..3 { g.step(); }
        let vel = g.bodies[g.parts[i].body].vel;
        assert!(g.loose(i) && !g.parts[i].load && vel.len() > 0.85 && vel.x * x > 0.4 && vel.y > 0.2, "{vel:?}");
        assert_eq!(g.slips.iter().any(|s| s.name == "Stood in front of a loaded beam"), hurt, "standing at {e:?}, cover side {x}");
    } } }
}
/// Both side latches first, top still shut: the top latch tears and both covers spring, so no order skips the spring.
#[test] fn two_side_latches_first_still_springs_both_covers() {
    for (e, hurt) in [(v(2.6, 2.0, 2.0), true), (v(-2.6, 2.0, 2.0), true), (v(2.6, -2.2, 2.0), false)] {
        let mut g = fresh(5, 4);
        for i in 0..g.parts.len() { if g.parts[i].role == Role::FuelValve { g.parts[i].on = false; } }
        let (l, t, both) = (latches(&g), top(&g), [cover(&g, 1.0), cover(&g, -1.0)]);
        g.eye = e; g.vel = ZERO;
        g.cut_joint(l[0]);
        // the screen says so before the shot, and says whether the player is in the way
        g.marked = vec![l[1]];
        assert_eq!(g.springing(), if hurt { 2 } else { 1 });
        g.cut_joint(l[1]);
        for _ in 0..3 { g.step(); }
        assert!(!g.joints[t].alive);
        for (x, i) in [(1.0f32, both[0]), (-1.0, both[1])] { let vel = g.bodies[g.parts[i].body].vel; assert!(g.loose(i) && !g.parts[i].load && vel.x * x > 0.4 && vel.y > 0.2, "{x} {vel:?}"); }
        assert_eq!(g.slips.iter().any(|s| s.name == "Stood in front of a loaded beam"), hurt, "standing at {e:?}");
    }
}
/// A slip that cuts the drain off the port must not strand full lines: they empty by themselves, and the purge does not lie about them.
#[test] fn lines_cut_off_from_the_port_empty_by_themselves() {
    let mut g = fresh(5, 4);
    for i in 0..g.parts.len() { if g.parts[i].role == Role::FuelValve { g.parts[i].on = false; } }
    g.nets();
    g.eye = v(0.0, 40.0, 0.0);
    g.cut_joint(seam_of(&g, "Drain line", "Purge port")[0]);
    let full = |g: &Game| g.parts.iter().filter(|p| p.alive && p.role == Role::FuelLine && p.content > 0.05).count();
    let run = |g: &mut Game, s: f32| for _ in 0..(s * 60.0) as usize { g.eye = v(0.0, 40.0, 0.0); g.step(); };
    run(&mut g, 4.0);
    assert!(full(&g) >= 3, "emptied at once");
    let i = named(&g, "Purge port");
    use_part(&mut g, i);
    let mut told = vec![];
    for _ in 0..200 { g.step(); told.extend(g.msgs.iter().map(|m| format!("{m:?}"))); }
    assert!(!told.iter().any(|m| m.contains("Safe to cut")), "{told:?}");
    run(&mut g, 9.0);
    assert_eq!(full(&g), 0);
    // while a tank still feeds them they stay full
    let mut g = fresh(5, 4);
    g.eye = v(0.0, 40.0, 0.0);
    let d = seam_of(&g, "Drain line", "Engine mount")[0];
    let i = named(&g, "Tank valve");
    g.parts[i].on = false;
    g.nets();
    g.cut_joint(d);
    run(&mut g, 14.0);
    assert!(full(&g) >= 1, "a fed line emptied");
}
/// A blast that frees a cover is not also the player's loaded beam.
#[test] fn a_blast_is_not_charged_as_a_loaded_beam() {
    let mut g = fresh(5, 4);
    g.eye = v(3.4, 1.8, 2.2);
    let k = seam_of(&g, "Feed line", "Feed line")[0];
    g.cut_joint(k);
    for _ in 0..600 { g.step(); }
    assert!(g.slips.iter().any(|s| s.name == "Blew up a fuel tank"));
    assert!(!g.slips.iter().any(|s| s.name == "Stood in front of a loaded beam"));
}
/// A body of more than four parts comes off without a spring. No four cuts anywhere may free a cover that way.
#[test] fn no_short_cut_frees_a_cover_without_its_spring() {
    let ship = build(5);
    let (n, m) = (ship.parts.len(), ship.joints.len());
    let anchor = ship.parts.iter().position(|p| p.anchor).unwrap();
    let covers: Vec<usize> = (0..n).filter(|&i| ship.parts[i].name == "Pump cover").collect();
    let mut to = vec![vec![]; n];
    for (k, j) in ship.joints.iter().enumerate() { to[j.a].push((k, j.b)); to[j.b].push((k, j.a)); }
    let reach = |from: usize, cut: &[usize]| { let mut seen = 1u64 << from; let mut q = vec![from]; while let Some(i) = q.pop() { for &(k, o) in &to[i] { if seen >> o & 1 == 0 && !cut.contains(&k) { seen |= 1 << o; q.push(o); } } } seen };
    assert!(n <= 64);
    // only seams on the way from a cover to the backbone matter: drop those whose loss frees nothing a cover hangs on
    let (mut freed, mut tried) = (0, 0);
    let near: Vec<usize> = (0..m).filter(|&k| { let j = &ship.joints[k]; [j.a, j.b].iter().any(|&i| covers.contains(&i) || ship.parts[i].name == "Side rail" || covers.iter().any(|&c| to[c].iter().any(|&(_, o)| to[o].iter().any(|&(_, w)| w == i)))) }).collect();
    let mut check = |cut: &[usize]| { tried += 1; for &c in &covers { let s = reach(c, cut); if s >> anchor & 1 == 0 { freed += 1; assert!(s.count_ones() <= 4, "{cut:?} frees {} parts at once", s.count_ones()); } } };
    for (x, &a) in near.iter().enumerate() { for (y, &b) in near.iter().enumerate().skip(x + 1) { check(&[a, b]); for (z, &c) in near.iter().enumerate().skip(y + 1) { check(&[a, b, c]); for &d in &near[z + 1..] { check(&[a, b, c, d]); } } } }
    println!("{tried} ways to make up to four cuts, {freed} freed a cover");
    assert!(freed > 100);
}
/// With the tank valve shut, a slip at the latch costs safety but never reaches a tank.
#[test] fn a_line_fire_stops_at_the_engine_mount() {
    for (shut, tanks) in [(true, 2), (false, 0)] {
        let mut g = fresh(5, 4);
        if shut { let i = named(&g, "Tank valve"); g.parts[i].on = false; g.nets(); }
        let k = seam_of(&g, "Feed line", "Feed line")[0];
        g.eye = v(0.0, 40.0, 0.0);
        g.cut_joint(k);
        assert!(!g.fires.is_empty(), "nothing lit");
        for _ in 0..1200 { g.eye = v(0.0, 40.0, 0.0); g.step(); }
        assert_eq!(roles(&g, Role::Tank).len(), tanks, "tank valve shut: {shut}");
        assert!(g.fires.is_empty());
    }
}
/// The purge refuses until the hidden valve is shut too.
#[test] fn both_valves_must_be_shut_before_the_purge() {
    let mut g = fresh(5, 4);
    let i = named(&g, "Tank valve");
    use_part(&mut g, i);
    let i = named(&g, "Purge port");
    use_part(&mut g, i);
    assert!(g.purge <= 0.0, "purged with the start bottle open");
    let mut g = fresh(5, 4);
    make_safe(&mut g);
    assert!(g.slips.is_empty() && g.suit > 99.0 && g.parts.iter().all(|p| p.role != Role::FuelLine || p.content < 0.05));
}
