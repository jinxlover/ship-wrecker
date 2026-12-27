//! The turning cages of the Evening Ropewalk: brake, band, pin, and what happens when any of it is skipped.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*, spin::*};

const SHIP: usize = 5;
fn fit(g: &Game, r: Role, k: usize) -> usize { roles(g, r).into_iter().find(|&i| g.parts[i].param[3] as usize == k).unwrap() }
fn named(g: &Game, n: &str, k: usize) -> usize { (0..g.parts.len()).find(|&i| g.parts[i].name == n && g.rotor_of(i) == Some(k)).unwrap() }
fn slips(g: &Game, n: &str) -> u32 { g.slips.iter().filter(|s| s.name == n).map(|s| s.count).sum() }
/// Out of the way, so only the cages matter.
fn away(g: &mut Game) { g.eye = v(30.0, 10.0, 0.0); g.vel = ZERO; }
fn run(g: &mut Game, secs: f32, done: impl Fn(&Game) -> bool) -> bool { for _ in 0..(secs * 60.0) as usize { if done(g) { return true; } away(g); g.step(); } done(g) }
fn free(g: &mut Game, i: usize) { let js: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i)).collect(); for k in js { g.cut_joint(k); } }

#[test] fn cages_turn_opposite_ways_and_do_not_slow_by_themselves() {
    let mut g = fresh(SHIP, 0);
    let b = [named(&g, "Bobbin", 0), named(&g, "Bobbin", 1)];
    let p = b.map(|i| g.ppos(i));
    run(&mut g, 0.2, |_| false);
    let turn = [0, 1].map(|k| p[k].cross(g.ppos(b[k])).z);
    assert!(turn[0] * turn[1] < 0.0, "both turn the same way: {turn:?}");
    run(&mut g, 20.0, |_| false);
    assert!(g.rotors.iter().all(|r| r.w == 1.0));
}
/// Turning parts must miss everything that stands still, at every angle, and their seams must stay on them.
#[test] fn nothing_is_in_the_way_of_a_turning_cage() {
    let mut g = fresh(SHIP, 0);
    let mut bad = std::collections::BTreeSet::new();
    let mut pts = vec![];
    for _ in 0..24 {
        for _ in 0..3 { away(&mut g); g.step(); }
        for i in 0..g.parts.len() { for k in 0..g.parts.len() {
            if g.rotor_of(i).is_some() == g.rotor_of(k).is_some() && g.rotor_of(i) == g.rotor_of(k) { continue; }
            let (p, q) = (&g.parts[i], &g.parts[k]);
            if (p.pos - q.pos).len() > p.radius + q.radius { continue; }
            for x in &p.prims { x.samples(&mut pts); for l in &pts { let d = q.sdf(p.pos + p.rot.rot(x.pos + x.rot.rot(*l))).0; if d < -0.005 { bad.insert(format!("{} runs into {}", p.name, q.name)); } } }
        } }
    }
    assert!(bad.is_empty(), "{bad:?}");
    for j in &g.joints { for (i, l, _) in j.on { let w = g.parts[i].pos + g.parts[i].rot.rot(l); assert!((w - j.pos).len() < 0.01, "a seam of the {} came off it", g.parts[i].name); } }
}
#[test] fn the_right_order_costs_nothing() {
    let mut g = fresh(SHIP, 0);
    stop_cages(&mut g);
    g.step();
    let bad: Vec<_> = g.slips.iter().map(|s| s.name).collect();
    assert!(bad.is_empty() && g.suit == 100.0, "{bad:?} {}", g.suit);
    for k in 0..2 { assert!(g.held(k) && g.rotors[k].w == 0.0); }
    let i = named(&g, "Bobbin", 0);
    free(&mut g, i);
    assert!(g.loose(i) && g.slips.is_empty() && g.bodies[g.parts[i].body].vel.len() < 0.5);
}
/// Every pinned pose is the pose the ship was drawn in, turned by a sixth.
#[test] fn the_pin_drops_in_one_of_six_holes() {
    let mut g = fresh(SHIP, 0);
    let was: Vec<V3> = (0..g.parts.len()).filter(|&i| g.rotor_of(i).is_some() && g.parts[i].name == "Bobbin").map(|i| g.ppos(i)).collect();
    stop_cages(&mut g);
    away(&mut g); g.step();
    for i in (0..g.parts.len()).filter(|&i| g.rotor_of(i).is_some() && g.parts[i].name == "Bobbin") {
        let near = was.iter().map(|p| (*p - g.ppos(i)).len()).fold(9.0, f32::min);
        assert!(near < 0.06, "a bobbin stopped {near:.2} m from any place it started in");
    }
}
#[test] fn holding_the_brake_burns_it_out() {
    // the best tools must not take the hazard away
    for (k, kit) in (0..10).map(|n| (n % 2, n as u8 / 2)) {
        let mut g = fresh(SHIP, kit);
        let b = fit(&g, Role::Brake, k);
        use_part(&mut g, b);
        assert!(run(&mut g, 20.0, |g| g.rotors[k].burnt), "cage {k} stopped on one pull with kit {kit}");
        println!("kit {kit} cage {k} burns out at {:.3}", g.rotors[k].w);
        assert!(g.rotors[k].w > CRAWL && !g.rotors[k].on);
        assert_eq!(slips(&g, "Burnt out a brake"), 1);
        g.spin_press(b);
        assert!(!g.rotors[k].on, "a burnt brake came back on");
        assert!(run(&mut g, 60.0, |g| !g.rotors[k].burnt));
        g.spin_press(b);
        assert!(g.rotors[k].on);
    }
}
#[test] fn resting_in_the_band_throws_one_bobbin_upwards() {
    for k in 0..2 {
        let mut g = fresh(SHIP, 0);
        g.rotors[k].driven = false;
        g.rotors[k].w = g.rotors[k].hi - 0.01;
        assert!(run(&mut g, BUILD + 1.0, |g| g.rotors[k].thrown), "nothing was thrown");
        let gone: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].name == "Bobbin" && g.loose(i)).collect();
        assert_eq!(gone.len(), 1);
        let u = g.bodies[g.parts[gone[0]].body].vel;
        assert!(u.y > 2.0 && u.y > 3.0 * u.x.abs(), "it went {u:?}");
        run(&mut g, 12.0, |_| false);
        assert_eq!(slips(&g, "Let a cage shake a bobbin loose"), 1);
        assert_eq!(slips(&g, "Cut a turning cage"), 0, "charged twice for one mistake");
    }
}
#[test] fn one_pull_through_the_band_throws_nothing() {
    for k in 0..2 {
        let mut g = fresh(SHIP, 0);
        let r = &mut g.rotors[k];
        r.w = r.hi + 0.02;
        let b = fit(&g, Role::Brake, k);
        g.spin_press(b);
        assert!(run(&mut g, 20.0, |g| g.rotors[k].w <= CRAWL));
        assert!(g.slips.is_empty());
    }
}
#[test] fn cutting_a_turning_cage_flings_it() {
    let mut g = fresh(SHIP, 0);
    let i = named(&g, "Bobbin", 1);
    away(&mut g); g.step();
    free(&mut g, i);
    let u = g.bodies[g.parts[i].body].vel.len();
    assert!(u > 5.0, "it only left at {u:.1} m/s");
    assert_eq!(slips(&g, "Cut a turning cage"), 1);
}
/// Splitting, or cutting away the stand it turns in, is no way round the rule.
#[test] fn taking_the_stands_away_counts_too() {
    let mut g = fresh(SHIP, 0);
    let rails: Vec<usize> = (0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; let n = [g.parts[j.a].name, g.parts[j.b].name]; n.contains(&"Bearing stand") && n.contains(&"Bed rail") }).collect();
    assert_eq!(rails.len(), 8);
    for k in rails { g.cut_joint(k); }
    let left: Vec<usize> = (0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; j.alive && { let n = [g.parts[j.a].name, g.parts[j.b].name]; n.iter().any(|n| ["Core strand", "Inner rope", "Power run"].contains(n)) } }).collect();
    for k in left { g.cut_joint(k); }
    assert!(!g.caged(0) && !g.caged(1), "a cage still hangs on something");
    assert!(slips(&g, "Cut a turning cage") >= 1);
}
#[test] fn an_unpinned_cage_kicks_each_time() {
    let mut g = fresh(SHIP, 0);
    g.rotors[0].driven = false; g.rotors[0].w = 0.03;
    let (a, b) = { let v: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].name == "Bobbin" && g.rotor_of(i) == Some(0)).collect(); (v[0], v[1]) };
    free(&mut g, a);
    assert!(g.bodies[g.parts[a].body].vel.len() > 2.0);
    free(&mut g, b);
    assert_eq!(slips(&g, "Cut a cage with no pin in"), 1, "two cuts in the same second are one mishap");
    run(&mut g, 1.2, |_| false);
    let c = named(&g, "Bobbin", 0);
    free(&mut g, c);
    assert_eq!(slips(&g, "Cut a cage with no pin in"), 2, "leaving the pin out costs only once");
}
#[test] fn the_pin_will_not_go_in_at_speed() {
    let mut g = fresh(SHIP, 0);
    let p = fit(&g, Role::Pin, 0);
    g.spin_press(p);
    run(&mut g, 2.0, |_| false);
    assert!(!g.held(0) && g.rotors[0].w > 0.9);
}
/// The brakes are magnets. Opening the breaker first leaves both cages coasting, but never stuck.
#[test] fn without_power_the_cages_coast_and_can_still_be_pinned() {
    let mut g = fresh(SHIP, 0);
    let br = roles(&g, Role::Breaker)[0];
    use_part(&mut g, br);
    let b = fit(&g, Role::Brake, 0);
    g.spin_press(b);
    assert!(!g.rotors[0].on, "a dead brake came on");
    assert!(run(&mut g, 520.0, |g| g.rotors.iter().all(|r| r.w < CRAWL)), "they never slowed");
    assert_eq!(slips(&g, "Let a cage shake a bobbin loose"), 1 + (g.parts.iter().filter(|p| p.name == "Bobbin" && p.body != 0).count() as u32 - 1).min(1));
    for k in 0..2 { let p = fit(&g, Role::Pin, k); g.spin_press(p); }
    assert!(run(&mut g, 5.0, |g| g.held(0) && g.held(1)));
}
#[test] fn closing_the_breaker_again_gives_the_brakes_back() {
    let mut g = fresh(SHIP, 0);
    let br = roles(&g, Role::Breaker)[0];
    use_part(&mut g, br); use_part(&mut g, br);
    let b = fit(&g, Role::Brake, 1);
    g.spin_press(b);
    assert!(g.rotors[1].on);
}
#[test] fn a_turning_wheel_hurts_and_a_pinned_one_does_not() {
    let touch = |g: &mut Game| { let i = named(g, "Wheel rim", 0); let s = g.suit; for _ in 0..90 { let z = g.parts[i].pos.z; g.eye = v(3.72, 0.0, z); g.vel = ZERO; g.step(); } s - g.suit };
    let mut g = fresh(SHIP, 0);
    // a spoke or a cradle sweeping through a player who floats inside the wheel's reach
    let sweep = |g: &mut Game| { let s = g.suit; for _ in 0..120 { g.eye = v(2.3, 0.0, -5.9); g.vel = ZERO; g.step(); } s - g.suit };
    assert!(sweep(&mut g) > 5.0, "a cradle at full speed did nothing");
    assert!(slips(&g, "Hit by a turning cage") > 0);
    let mut g = fresh(SHIP, 0);
    stop_cages(&mut g);
    assert_eq!(touch(&mut g), 0.0);
    assert!(g.slips.is_empty());
}
#[test] fn a_tether_on_a_turning_cage_snaps() {
    let mut g = fresh(SHIP, 0);
    let i = named(&g, "Bobbin", 0);
    g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(2)));
    run(&mut g, 0.1, |_| false);
    assert!(g.tethers.is_empty());
}
/// A person can fly from the start to within reach and sight of every switch, with the ship still whole.
#[test] fn every_switch_can_be_reached() {
    let g = fresh(SHIP, 0);
    let cell = 0.25f32;
    let spot = |c: (i32, i32, i32)| v(c.0 as f32 * cell, c.1 as f32 * cell, c.2 as f32 * cell);
    let room = |p: V3| { let mut m = 9.0f32; for q in g.parts.iter().filter(|q| q.role != Role::Door) { if (p - q.pos).len() - q.radius < m { m = m.min(q.sdf(p).0); } } m };
    let start = ((g.eye.x / cell) as i32, (g.eye.y / cell) as i32, (g.eye.z / cell) as i32);
    let mut seen = std::collections::HashSet::from([start]);
    let mut todo = vec![start];
    while let Some(c) = todo.pop() {
        for d in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] {
            let n = (c.0 + d.0, c.1 + d.1, c.2 + d.2);
            let p = spot(n);
            if p.x.abs() > 14.0 || p.y.abs() > 12.0 || p.z.abs() > 27.0 || seen.contains(&n) || room(p) < 0.46 { continue; }
            seen.insert(n); todo.push(n);
        }
    }
    for i in 0..g.parts.len() {
        if !matches!(g.parts[i].role, Role::Brake | Role::Pin | Role::Breaker | Role::AirValve) { continue; }
        let t = g.world(i, g.parts[i].prims[0].pos);
        let n = seen.iter().filter(|c| { let e = spot(**c); let d = t - e; d.len() > 1.0 && d.len() < 3.2 && g.cast(e, d.norm(), 5.0, false).hit == Hit::Part(i) }).count();
        println!("{} {:?}: {n} spots", g.parts[i].name, t);
        assert!(n > 30, "{} can be used from only {n} spots", g.parts[i].name);
    }
}
/// Once the cages are pinned and the breaker is open, no cable on the ship can shock anyone.
#[test] fn an_open_breaker_makes_every_cable_safe() {
    let mut g = fresh(SHIP, 0);
    stop_cages(&mut g);
    let br = roles(&g, Role::Breaker)[0];
    use_part(&mut g, br);
    away(&mut g); g.step();
    for k in 0..g.joints.len() { if g.joints[k].line == Line::Power { g.cut_joint(k); } }
    assert_eq!(slips(&g, "Cut live power"), 0);
}
/// Saves from before this ship load whole, are written back letter for letter, and leave it shut.
#[test] fn old_saves_are_untouched_and_new_ones_come_back() {
    use ship_wrecker::{apply_ext, apply_save, save_ext, save_text};
    let (a, b) = ("1234,1,2,3,4,0,1,100,90,80,70,60", "1,7,12000,1,3,7,0,2,5,900,0,1000,0,12,31");
    let mut g = Game::new();
    apply_save(&mut g, a); apply_ext(&mut g, b);
    assert_eq!((save_text(&g).as_str(), save_ext(&g).as_str()), (a, b));
    assert!(g.save.ext.open & 32 == 0 && g.save.best[4] == 60);
    g.save.ext.open |= 32; g.save.ext.orders[5] = 5; g.save.ext.score[5] = 871; g.save.best[5] = 97;
    let (x, y) = (save_text(&g), save_ext(&g));
    let mut h = Game::new();
    apply_save(&mut h, &x); apply_ext(&mut h, &y);
    assert_eq!((h.save.ext.open, h.save.ext.orders, h.save.ext.score, h.save.best), (g.save.ext.open, g.save.ext.orders, g.save.ext.score, g.save.best));
    // an older build reads the first part and ignores the rest
    assert!(y.starts_with("1,7,12000,1,3,7,0,2,5,900,0,1000,0,12,63"));
    assert_eq!(x.split(',').count(), 12);
}
/// Quick cuts are not cheaper than slow ones, and the bill has an end.
#[test] fn every_second_of_cutting_a_turning_cage_is_charged() {
    for gap in [0.7f32, 1.1] {
        let mut g = fresh(SHIP, 0);
        away(&mut g); g.step();
        let js: Vec<usize> = (0..g.joints.len()).filter(|&k| g.rotor_of(g.joints[k].a) == Some(1) && g.rotor_of(g.joints[k].b) == Some(1)).take(10).collect();
        for k in js { if g.joints[k].alive { g.cut_joint(k); } run(&mut g, gap, |_| false); }
        assert_eq!(slips(&g, "Cut a turning cage"), MOST, "a cut every {gap} s");
    }
}
/// Every way to set a cage free warns first and is paid for, for each cage.
#[test] fn cutting_the_stands_warns_and_lets_each_cage_go() {
    for k in 0..2 {
        let mut g = fresh(SHIP, 0);
        away(&mut g); g.step();
        let rails: Vec<usize> = (0..g.joints.len()).filter(|&n| { let j = &g.joints[n]; let s = [j.a, j.b].into_iter().find(|&i| g.parts[i].name == "Bearing stand"); s.is_some_and(|s| [j.a, j.b].iter().any(|&i| g.parts[i].name == "Bed rail") && g.joints.iter().any(|q| (q.a == s && g.rotor_of(q.b) == Some(k)) || (q.b == s && g.rotor_of(q.a) == Some(k)))) }).collect();
        assert_eq!(rails.len(), 4);
        for &n in &rails { assert_eq!(g.cage_risk(n), 4, "no warning on a stand"); }
        for n in rails { g.cut_joint(n); }
        let fast = |g: &Game| (0..g.parts.len()).filter(|&i| g.parts[i].name == "Bobbin" && g.parts[i].body != 0 && g.bodies[g.parts[i].body].vel.len() > 4.0).count();
        assert!(run(&mut g, 0.2, |g| fast(g) >= 3), "a cage let go threw nothing");
        assert!(!g.caged(k), "cage {k} turns on with nothing to stand on");
        assert!(slips(&g, "Cut a turning cage") >= 1);
    }
}
#[test] fn a_cage_without_its_motor_coasts() {
    let mut g = fresh(SHIP, 0);
    let m = (0..g.parts.len()).find(|&i| g.parts[i].name == "Cage motor" && g.parts[i].param[3] == 0.0).unwrap();
    free(&mut g, m);
    run(&mut g, 5.0, |_| false);
    assert!(g.rotors[0].w < 1.0 && g.rotors[1].w == 1.0);
}
/// The slow roll on to the next hole is not "turning": no snapped tether, no charge for a turning cage.
#[test] fn rolling_on_to_the_pin_hole_is_not_turning() {
    let mut g = fresh(SHIP, 0);
    g.rotors[1].driven = false; g.rotors[1].w = 0.03;
    let (p, i) = (fit(&g, Role::Pin, 1), named(&g, "Bobbin", 1));
    g.spin_press(p);
    g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(2)));
    run(&mut g, 0.3, |_| false);
    assert!(g.rotors[1].pinning && g.rotors[1].w > CRAWL && !g.tethers.is_empty());
    free(&mut g, i);
    assert_eq!((slips(&g, "Cut a turning cage"), slips(&g, "Cut a cage with no pin in")), (0, 1));
}
/// The pin matters until the cage is empty. What holds it warns first.
#[test] fn the_pin_comes_off_after_the_bobbins() {
    let seams = |g: &Game| (0..g.joints.len()).filter(|&k| g.joints[k].alive && g.cage_risk(k) == 6).collect::<Vec<_>>();
    for empty in [false, true] {
        let mut g = fresh(SHIP, 0);
        stop_cages(&mut g);
        away(&mut g); g.step();
        assert_eq!(seams(&g).len(), 8, "a pin, a bearing collar and two stand feet for each cage");
        let bobs: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].name == "Bobbin" && g.rotor_of(i) == Some(0)).collect();
        if empty { for &i in &bobs { free(&mut g, i); } assert!(!seams(&g).iter().any(|&k| [g.joints[k].a, g.joints[k].b].contains(&fit(&g, Role::Pin, 0)))); }
        let p = fit(&g, Role::Pin, 0);
        free(&mut g, p);
        run(&mut g, 0.1, |_| false);
        assert_eq!(g.rotors[0].lost, !empty);
        assert!(g.held(1), "the other cage lost its pin too");
        assert!(!g.loose_cage(), "a lost pin is no reason to close the breaker again");
        if empty { let w = named(&g, "Wheel rim", 0); free(&mut g, w); assert!(g.slips.is_empty()); }
        else { free(&mut g, bobs[0]); assert_eq!(slips(&g, "Cut a cage with no pin in"), 1); assert!(g.rotors[0].w > 0.0 && !g.rotors[0].fast()); }
    }
}
/// Half rings come straight off the shaft: nothing that is left stands in the way.
#[test] fn rings_come_off_the_shaft() {
    let mut g = fresh(SHIP, 4);
    make_safe(&mut g);
    for n in ["Ring gear", "Brake disc", "Strand set"] { assert_eq!(g.parts.iter().filter(|p| p.name == n).count(), 4, "{n}"); }
    for i in (0..g.parts.len()).filter(|&i| ["Bobbin", "Bobbin cradle", "Wheel rim"].contains(&g.parts[i].name)).collect::<Vec<_>>() { free(&mut g, i); }
    let d: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].name == "Brake disc").collect();
    for &i in &d { free(&mut g, i); g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(g.parts[i].bay as usize))); }
    assert!(run(&mut g, 60.0, |g| d.iter().filter(|&&i| !g.parts[i].alive).count() >= 3), "brake discs still hang on the shaft after a minute");
}
/// The heart of it: a disc cools fast while its cage turns fast, so the waiting belongs above the band.
#[test] fn a_disc_cools_faster_at_speed() {
    let lost = |w: f32, kit: u8| { let mut g = fresh(SHIP, kit); let r = &mut g.rotors[0]; (r.driven, r.w, r.heat) = (false, w, 0.9); run(&mut g, 2.0, |_| false); 0.9 - g.rotors[0].heat };
    assert!(lost(0.7, 0) > 1.8 * lost(0.15, 0), "{} at speed, {} when slow", lost(0.7, 0), lost(0.15, 0));
    assert!(lost(0.7, 4) > lost(0.7, 0) && lost(0.7, 4) < 1.5 * lost(0.7, 0), "the best kit takes the hazard away");
}
#[test] fn a_burnt_brake_stays_off_until_it_is_cold() {
    let mut g = fresh(SHIP, 0);
    let b = fit(&g, Role::Brake, 0);
    g.spin_press(b);
    assert!(run(&mut g, 20.0, |g| g.rotors[0].burnt));
    assert!(g.spin_use(b).unwrap().contains("burnt out"));
    for _ in 0..3 { run(&mut g, 1.0, |_| false); g.spin_press(b); assert!(!g.rotors[0].on && g.rotors[0].burnt && g.rotors[0].heat > COLD); }
}
#[test] fn the_bearings_are_slow_and_the_brake_never_quite_stops_it() {
    let mut g = fresh(SHIP, 0);
    g.rotors[0].driven = false;
    run(&mut g, 50.0, |_| false);
    assert!((g.rotors[0].w - 0.9).abs() < 0.01, "coasted to {}", g.rotors[0].w);
    let r = &mut g.rotors[0]; (r.w, r.heat) = (0.2, 0.0);
    let b = fit(&g, Role::Brake, 0);
    g.spin_press(b);
    run(&mut g, 5.0, |g| !g.rotors[0].on);
    assert!(!g.rotors[0].on && g.rotors[0].w > 0.04 && g.rotors[0].w <= CRAWL, "{}", g.rotors[0].w);
}
#[test] fn a_brake_drops_off_with_its_power() {
    let mut g = fresh(SHIP, 0);
    let (b, br) = (fit(&g, Role::Brake, 0), roles(&g, Role::Breaker)[0]);
    use_part(&mut g, br);
    assert!(g.msgs.iter().any(|m| m.0.contains("cages are not pinned")), "no word that the cages still need the power");
    use_part(&mut g, br);
    g.spin_press(b);
    run(&mut g, 0.1, |_| false);
    assert!(g.rotors[0].on);
    use_part(&mut g, br);
    run(&mut g, 0.1, |_| false);
    assert!(!g.rotors[0].on, "a dead brake holds on");
}
/// A cut that sets nothing free is still a cut into a turning cage.
#[test] fn a_cut_that_frees_nothing_is_charged() {
    let mut g = fresh(SHIP, 0);
    away(&mut g); g.step();
    let i = named(&g, "Bobbin", 0);
    let js: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].a == i || g.joints[k].b == i).collect();
    assert!(js.len() > 1);
    g.cut_joint(js[0]);
    assert!(!g.loose(i));
    assert_eq!(slips(&g, "Cut a turning cage"), 1);
}
#[test] fn the_blade_warns_of_each_state_of_a_cage() {
    let mut g = fresh(SHIP, 0);
    let i = named(&g, "Bobbin", 0);
    let k = (0..g.joints.len()).find(|&k| g.joints[k].a == i || g.joints[k].b == i).unwrap();
    assert_eq!(g.cage_risk(k), 4);
    g.rotors[0].driven = false; g.rotors[0].w = 0.03;
    assert_eq!(g.cage_risk(k), 5);
    let mut g = fresh(SHIP, 0);
    stop_cages(&mut g);
    assert_eq!(g.cage_risk(k), 0);
}
/// What each mishap takes off the safety score, as `docs/DESIGN.md` lists it.
#[test] fn every_mishap_costs_what_the_design_says() {
    let cost = |g: &Game, n: &str| g.slips.iter().find(|s| s.name == n).unwrap_or_else(|| panic!("no {n}")).cost;
    let mut g = fresh(SHIP, 0);
    away(&mut g); g.step();
    let i = named(&g, "Bobbin", 0); free(&mut g, i);
    assert_eq!(cost(&g, "Cut a turning cage"), 20);
    let mut g = fresh(SHIP, 0);
    g.rotors[0].driven = false; g.rotors[0].w = 0.03;
    free(&mut g, i);
    assert_eq!(cost(&g, "Cut a cage with no pin in"), 10);
    let mut g = fresh(SHIP, 0);
    let b = fit(&g, Role::Brake, 0); g.spin_press(b);
    run(&mut g, 20.0, |g| g.rotors[0].burnt);
    assert_eq!(cost(&g, "Burnt out a brake"), 10);
    let mut g = fresh(SHIP, 0);
    g.rotors[0].driven = false; g.rotors[0].w = g.rotors[0].hi - 0.01;
    run(&mut g, BUILD + 1.0, |g| g.rotors[0].thrown);
    assert_eq!(cost(&g, "Let a cage shake a bobbin loose"), 20);
    let mut g = fresh(SHIP, 0);
    for _ in 0..120 { g.eye = v(2.3, 0.0, -5.9); g.vel = ZERO; g.step(); }
    assert_eq!(cost(&g, "Hit by a turning cage"), 5);
}
#[test] fn a_second_trip_through_the_band_can_throw_again() {
    let mut g = fresh(SHIP, 0);
    g.rotors[0].driven = false;
    for n in 1..3 {
        g.rotors[0].w = g.rotors[0].hi - 0.01;
        assert!(run(&mut g, BUILD + 1.5, |g| g.rotors[0].thrown), "trip {n} threw nothing");
        assert_eq!(slips(&g, "Let a cage shake a bobbin loose"), n);
        g.rotors[0].w = 0.7;
        run(&mut g, 3.0, |_| false);
    }
}
/// The cages push whatever touches them the way they turn, and they turn opposite ways.
#[test] fn a_turning_cage_carries_what_it_touches() {
    let mut g = fresh(SHIP, 0);
    let top = [0, 1].map(|k| { let i = named(&g, "Wheel rim", k); g.surface(i, g.rotors[k].centre + v(0.0, 3.0, 0.0)).x });
    assert!(top[0] * top[1] < -9.0, "{top:?}");
    // a loose crate of a thing held where the cradles sweep
    let i = (0..g.parts.len()).find(|&i| g.parts[i].name == "Knot board").unwrap();
    free(&mut g, i);
    let n = g.parts[i].body;
    let mut most = 0.0f32;
    for _ in 0..90 { let b = &mut g.bodies[n]; b.pos = v(2.3, 0.0, -5.9); b.vel = ZERO; b.w = ZERO; away(&mut g); g.step(); most = most.max(g.bodies[n].vel.len()); }
    assert!(most > 3.0, "a cage at full speed gave it only {most:.1} m/s");
}
#[test] fn one_stand_is_enough_to_carry_a_cage() {
    let mut g = fresh(SHIP, 0);
    away(&mut g); g.step();
    let p = fit(&g, Role::Pin, 0);
    let s = (0..g.joints.len()).filter(|&k| g.joints[k].a == p || g.joints[k].b == p).map(|k| g.joints[k].a + g.joints[k].b - p).find(|&s| g.parts[s].name == "Bearing stand").unwrap();
    for k in 0..g.joints.len() { let j = &g.joints[k]; if j.alive && (j.a == s && g.parts[j.b].name == "Bed rail" || j.b == s && g.parts[j.a].name == "Bed rail") { g.cut_joint(k); } }
    run(&mut g, 1.0, |_| false);
    assert!(g.caged(0) && g.rotors[0].w == 1.0, "one stand gone and the whole cage went");
}
/// A score earned on the last ship before this one existed opens it, once the save is loaded.
#[test] fn an_old_score_opens_the_ship() {
    use ship_wrecker::apply_ext;
    assert_eq!(OPENS, [500, 550, 600, 650, 700]);
    for (score, open) in [(699, false), (700, true), (820, true)] {
        let mut g = Game::new();
        apply_ext(&mut g, &format!("1,7,12000,1,3,7,0,2,5,900,800,900,800,{score},31"));
        assert_eq!(g.unlocked(5), open, "{score} on Winter Assembly");
    }
}
/// The picture knows a style only by its number, so both lists must run in the same order.
#[test] fn the_picture_and_the_rules_list_styles_alike() {
    let between = |s: &str, a: &str, b: &str| { let s = &s[s.find(a).unwrap() + a.len()..]; s[..s.find(b).unwrap()].to_string() };
    let words = |s: String| s.split(',').map(|w| w.trim().trim_matches('\'').split(' ').next().unwrap().to_string()).filter(|w| !w.is_empty()).collect::<Vec<_>>();
    let rust = words(between(include_str!("../src/ships/mod.rs"), "pub enum Style {", "}"));
    let page = words(between(include_str!("../web/src/models.js"), "const S = [", "]"));
    assert_eq!(rust, page);
}
/// The picture has room for a set number of pieces. Past it a plate no longer splits.
#[test] fn splitting_stops_where_the_picture_is_full() {
    assert!(include_str!("../web/src/engine.js").contains(&format!("new Batch(g, 'ship', {MOST_DRAWN},")));
    let mut g = fresh(SHIP, 0);
    let i = (0..g.parts.len()).find(|&i| g.parts[i].name == "Side plate").unwrap();
    let at = g.ppos(i);
    let seam = g.joints[0].clone();
    let n = g.pose(i).1.rot(Y);
    assert!(g.split_at(i, n, at).is_some());
    while g.parts.len() + g.joints.len() * 2 < MOST_DRAWN { g.joints.push(seam.clone()); }
    assert!(g.split_at(i, n, at).is_none());
}
/// The band is explained before it costs anything, and the brake says how it is switched off.
#[test] fn the_words_come_before_the_bill() {
    let mut g = fresh(SHIP, 0);
    let b = fit(&g, Role::Brake, 0);
    g.spin_press(b);
    assert!(g.msgs.iter().any(|m| m.0.starts_with("Press E again")) && g.spin_use(b).unwrap().starts_with("Brake off"));
    g.rotors[0].w = g.rotors[0].hi + 0.01;
    assert!(run(&mut g, 2.0, |g| g.msgs.iter().any(|m| m.0.contains("striped band"))), "no word about the band");
    assert!(g.slips.is_empty() && !g.rotors[0].thrown);
}
