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

/// A fuel collar sits beside each side latch. The blade closes on the latch alone, whichever way up it was.
#[test] fn the_blade_leaves_the_fuel_beside_a_side_latch_alone() {
    for side in 0..2 { for lv in 0..5 { for turned in [false, true] {
        let mut g = fresh(LINNET, lv);
        let k = latches(&g)[side];
        let t = g.jpos(k);
        g.turned = turned;
        stand(&mut g, t + v(t.x.signum() * 2.4, 0.5, 0.0), t);
        assert!(g.marked == [k] && !on_fuel(&g), "side {side}, level {lv}: {:?}", g.marked);
        shoot(&mut g);
        assert!(!g.joints[k].alive && g.fires.is_empty() && g.slips.is_empty());
    } } }
}
/// With the covers on, nothing in the bay can be seen, so it cannot be used or shot either. No shot opens a cover part way.
#[test] fn the_covers_hide_the_bay_and_cannot_be_split() {
    let g = fresh(LINNET, 4);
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
            Hit::Part(k) if inside.contains(&k) => seen.push((g.parts[k].name, a.p, e)),
            Hit::Joint(j) if inside.contains(&g.joints[j].a) || inside.contains(&g.joints[j].b) => seen.push((g.parts[g.joints[j].b].name, a.p, e)),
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
        let mut g = fresh(LINNET, 4);
        for i in 0..g.parts.len() { if g.parts[i].role == Role::FuelValve { g.parts[i].on = false; } }
        let (l, t, i) = (latches(&g)[if x > 0.0 { 0 } else { 1 }], top(&g), cover(&g, x));
        g.eye = e; g.vel = ZERO;
        for k in if last_top { [l, t] } else { [t, l] } { g.cut_joint(k); }
        for _ in 0..3 { g.step(); }
        let vel = g.bodies[g.parts[i].body].vel;
        assert!(g.loose(i) && !g.parts[i].load && vel.len() > 0.85 && vel.x * x > 0.4 && vel.y > 0.2, "{vel:?}");
        assert_eq!(g.slips.iter().any(|s| s.name == "Stood in front of a loaded part"), hurt, "standing at {e:?}, cover side {x}");
    } } }
}
/// Both side latches first, top still shut: the top latch tears and both covers spring, so no order skips the spring.
#[test] fn two_side_latches_first_still_springs_both_covers() {
    for (e, hurt) in [(v(2.6, 2.0, 2.0), true), (v(-2.6, 2.0, 2.0), true), (v(2.6, -2.2, 2.0), false)] {
        let mut g = fresh(LINNET, 4);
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
        assert_eq!(g.slips.iter().any(|s| s.name == "Stood in front of a loaded part"), hurt, "standing at {e:?}");
    }
}
/// A slip that cuts the drain off the port must not strand full lines: they empty by themselves, and the purge does not lie about them.
#[test] fn lines_cut_off_from_the_port_empty_by_themselves() {
    let mut g = fresh(LINNET, 4);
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
    let mut g = fresh(LINNET, 4);
    g.eye = v(0.0, 40.0, 0.0);
    let d = seam_of(&g, "Drain line", "Race engine")[0];
    let i = named(&g, "Tank valve");
    g.parts[i].on = false;
    g.nets();
    g.cut_joint(d);
    run(&mut g, 14.0);
    assert!(full(&g) >= 1, "a fed line emptied");
}
fn told(g: &mut Game) -> String { let mut s = String::new(); ship_wrecker::state(g, &mut s); s }
/// "The cut lines are empty" is a promise. It must come when they are, and never when they are not.
#[test] fn the_game_says_empty_only_when_it_is_true() {
    for ship in [2usize, 4, LINNET] {
        for reopen in [false, true] {
            let (mut done, mut tried) = (0, 0);
            let n = fresh(ship, 4).joints.len();
            for k in 0..n {
                let mut g = fresh(ship, 4);
                if g.joints[k].line != Line::Fuel { continue; }
                for i in 0..g.parts.len() { if g.parts[i].role == Role::FuelValve { g.parts[i].on = false; } }
                g.nets();
                g.eye = v(0.0, 60.0, 0.0);
                g.cut_joint(k);
                for _ in 0..3 { g.step(); }
                if g.drip.is_empty() { continue; }
                tried += 1;
                let mut heard = false;
                for t in 0..1500 {
                    g.eye = v(0.0, 60.0, 0.0);
                    if reopen && t == 60 { g.fires.clear(); for i in 0..g.parts.len() { if g.parts[i].role == Role::FuelValve { g.parts[i].on = true; } } g.nets(); }
                    g.step();
                    if g.msgs.iter().any(|m| m.0.contains("cut lines are empty")) {
                        heard = true;
                        for i in 0..g.parts.len() { let p = &g.parts[i]; let ends = p.alive && p.role == Role::FuelLine && !g.fed[i] && g.dry.contains(&i); assert!(!ends || p.content <= 0.05); }
                        assert!(g.drip.is_empty() && g.fires.is_empty(), "ship {ship} seam {k}: said empty too soon");
                    }
                    g.msgs.clear();
                }
                done += heard as usize;
                // lines all fed again: nothing ran dry, so nothing may be said
                if reopen && heard { assert!(g.parts.iter().enumerate().any(|(i, p)| p.alive && p.role == Role::FuelLine && !g.fed[i] && p.content <= 0.05), "ship {ship} seam {k}: said empty while every line is full"); }
            }
            println!("ship {ship} reopen {reopen}: {done} of {tried}");
            assert!(tried > 0 && (reopen || done == tried), "ship {ship}: told {done} of {tried} times");
        }
    }
}
/// What the page needs to warn the player: a cooking tank, a blade that crosses fuel, draining lines, the sound of a spring, and a purge that waits for the valves.
#[test] fn the_page_is_told_of_every_danger() {
    let mut g = fresh(LINNET, 4);
    let i = named(&g, "Purge port");
    let at = g.ppos(i);
    stand(&mut g, at + v(-1.8, 0.2, 0.0), at);
    assert!(told(&mut g).contains("Purge, once every red valve is shut"), "the port offers a purge it will refuse");
    // at a fuel collar the page hears of the fuel, and where the blade has closed
    let mut g = fresh(LINNET, 4);
    let k = (0..g.joints.len()).find(|&k| g.joints[k].line == Line::Fuel && g.volatile(g.joints[k].a) && vantage(&g, g.jpos(k), Hit::Joint(k), 8).is_some()).unwrap();
    let t = g.jpos(k);
    let e = vantage(&g, t, Hit::Joint(k), 8).unwrap();
    stand(&mut g, e, t);
    let s = told(&mut g);
    assert!(s.contains("\"risk\":1") && s.contains("\"on\":["), "{s}");
    // lines that drain show their gas; a stay sounds as a stay and a cover as a cover
    let mut g = fresh(LINNET, 4);
    for i in 0..g.parts.len() { if g.parts[i].role == Role::FuelValve { g.parts[i].on = false; } }
    g.nets();
    g.eye = v(0.0, 40.0, 0.0);
    g.step();
    assert!(told(&mut g).contains("\"leaks\":[]"));
    g.cut_joint(seam_of(&g, "Drain line", "Purge port")[0]);
    for _ in 0..30 { g.step(); }
    assert!(!told(&mut g).contains("\"leaks\":[]"), "lines empty unseen");
    assert!(!g.drip.is_empty());
    g.start(LINNET);
    assert!(g.drip.is_empty() && g.dry.is_empty(), "old lines carry into a new shift");
    for (name, k) in [("Stay", 1), ("Pump cover", 0)] {
        let mut g = fresh(LINNET, 4);
        g.eye = v(0.0, 40.0, 0.0);
        let i = named(&g, name);
        let mut heard = vec![];
        while let Some(j) = (0..g.joints.len()).find(|&j| g.joints[j].alive && (g.joints[j].a == i || g.joints[j].b == i)) { g.cut_joint(j); g.step(); heard.extend(g.ev.iter().filter(|e| e.name == "spring").map(|e| e.k)); g.ev.clear(); }
        assert!(heard.contains(&k), "{name}: {heard:?}");
    }
    // a tank that is cooking
    let mut g = fresh(LINNET, 4);
    g.eye = v(0.0, 40.0, 0.0);
    g.cut_joint(seam_of(&g, "Feed line", "Feed line")[0]);
    let mut cook = false;
    for _ in 0..600 { g.step(); let on = g.fires.iter().any(|f| g.parts[f.part].role == Role::Tank); let s = told(&mut g); assert_eq!(on, s.contains("\"cook\":[[")); assert_eq!(!on, s.contains("\"cook\":[]")); cook |= on; }
    assert!(cook);
}
/// Follow the fuel: every tank reaches the engine and the purge port along lines, and the pump sits in one of them.
#[test] fn every_fuel_part_is_plumbed_in() {
    let g = fresh(LINNET, 0);
    let ends = |n: &str| g.joints.iter().filter(|j| j.line == Line::Fuel && [j.a, j.b].iter().any(|&i| g.parts[i].name == n)).count();
    assert_eq!(ends("Fuel pump"), 2, "the pump pumps nothing");
    for t in roles(&g, Role::Tank) {
        let (mut q, mut seen) = (vec![t], vec![t]);
        while let Some(i) = q.pop() { for j in g.joints.iter().filter(|j| j.line == Line::Fuel) { for (a, b) in [(j.a, j.b), (j.b, j.a)] { if a == i && !seen.contains(&b) { seen.push(b); q.push(b); } } } }
        for n in ["Race engine", "Purge port"] { assert!(seen.iter().any(|&i| g.parts[i].name == n), "{} does not reach the {n}", g.parts[t].name); }
    }
}
/// A freed rod must stay near enough to see.
#[test] fn a_freed_stay_settles_nearby() {
    let mut g = fresh(LINNET, 0);
    for i in (0..g.parts.len()).filter(|&i| g.parts[i].name == "Stay").collect::<Vec<_>>() {
        while let Some(j) = (0..g.joints.len()).find(|&j| g.joints[j].alive && (g.joints[j].a == i || g.joints[j].b == i)) { g.cut_joint(j); }
    }
    for _ in 0..7200 { g.eye = v(0.0, 50.0, 0.0); g.step(); }
    for i in 0..g.parts.len() { if g.parts[i].alive && g.parts[i].name == "Stay" { assert!(g.loose(i) && g.ppos(i).len() < 18.0, "a stay is {} m away", g.ppos(i).len()); } }
}
/// "Get clear" when there is no time for a valve, "shut a valve" when there is. Tried at every fuel seam, on every ship with fuel.
#[test] fn fire_advice_fits_the_time_left() {
    let (mut near, mut far) = (0, 0);
    for ship in [2usize, 4, LINNET] { for k in 0..fresh(ship, 0).joints.len() {
        let mut g = fresh(ship, 0);
        if g.joints[k].line != Line::Fuel { continue; }
        g.eye = v(0.0, 55.0, 0.0);
        g.cut_joint(k);
        if g.fires.is_empty() { continue; }
        let said = g.fire_near();
        assert_eq!(said, g.msgs.iter().any(|m| m.0.contains("Fuel alight next to a tank! Get clear")), "ship {ship} seam {k}: {:?}", g.msgs);
        let mut t = 0.0;
        while !g.fires.is_empty() && !g.fires.iter().any(|f| g.parts[f.part].role == Role::Tank) && t < 60.0 { g.eye = v(0.0, 55.0, 0.0); g.step(); t += DT; }
        let hit = g.fires.iter().any(|f| g.parts[f.part].role == Role::Tank);
        assert_eq!(said, hit && t < 2.05, "ship {ship} seam {k}: said near {said}, reached a tank {hit} after {t:.1} s");
        if said { near += 1; } else { far += hit as u32; }
    } }
    assert!(near > 5 && far > 5, "{near} near, {far} far");
}
/// Pay and menu: between Mudlark and Paper Heron, orders a tip and not the wage, and the menu shows it.
#[test] fn the_pay_stays_in_line() {
    let (g, m) = (fresh(LINNET, 0), fresh(1, 0));
    assert!(g.total < m.total && g.total > SHIPS[0].worth && (g.total - SHIPS[LINNET].worth as f32).abs() < 60.0, "{} against {}", g.total, m.total);
    let tips: u32 = JOBS[LINNET].iter().map(|j| j.pay as u32).sum();
    assert!((tips as f32) < g.total * 0.25, "{tips}");
    let mut g = Game::new();
    g.menu(LINNET);
    assert_eq!((g.which, SHIPS[g.which].name), (LINNET, "Quick Linnet"));
}
/// A blast that frees a cover is not also the player's loaded beam.
#[test] fn a_blast_is_not_charged_as_a_loaded_beam() {
    let mut g = fresh(LINNET, 4);
    g.eye = v(3.4, 1.8, 2.2);
    let k = seam_of(&g, "Feed line", "Feed line")[0];
    g.cut_joint(k);
    for _ in 0..600 { g.step(); }
    assert!(g.slips.iter().any(|s| s.name == "Blew up a fuel tank"));
    assert!(!g.slips.iter().any(|s| s.name == "Stood in front of a loaded part"));
}
/// Take the ship apart in any order, in lumps or piece by piece: every cover and stay springs once, when it is down to a small piece.
#[test] fn no_order_of_cuts_skips_a_spring() {
    let mut lumps = 0;
    for seed in 0..60u32 {
        let mut g = fresh(LINNET, 4);
        for p in &mut g.parts { if p.role == Role::FuelValve { p.on = false; } if p.role == Role::FuelLine { p.content = 0.0; } }
        g.nets();
        g.eye = v(0.0, 60.0, 0.0);
        let mut r = Rng(seed * 77 + 5);
        // half the runs start by taking the backbone off, which sets the whole ship adrift
        let spine = g.parts.iter().position(|p| p.anchor).unwrap();
        let mut order: Vec<usize> = (0..g.joints.len()).collect();
        for i in (1..order.len()).rev() { order.swap(i, (r.f() * (i + 1) as f32) as usize % (i + 1)); }
        if seed % 2 == 0 { order.sort_by_key(|&k| g.joints[k].a != spine && g.joints[k].b != spine); }
        let loaded: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].load).collect();
        assert_eq!(loaded.len(), 8);
        for k in order {
            if !g.joints[k].alive { continue; }
            let (was, held) = (loaded.iter().map(|&i| g.parts[i].load).collect::<Vec<_>>(), loaded.iter().map(|&i| g.bodies[g.parts[i].body].vel).collect::<Vec<_>>());
            g.cut_joint(k);
            for (n, &i) in loaded.iter().enumerate() {
                let b = g.parts[i].body;
                let size = g.parts.iter().filter(|p| p.body == b).count();
                if was[n] && !g.parts[i].load { assert!(size <= 4 && ((g.bodies[b].vel - held[n]).len() > 0.5 || g.parts.iter().filter(|p| p.body == b && p.name == "Stay").count() > 1), "seed {seed}: {} went slack in a piece of {size}", g.parts[i].name); }
                if g.parts[i].load && g.loose(i) { lumps += 1; assert!(size > 4); }
            }
        }
        assert!(loaded.iter().all(|&i| !g.parts[i].load), "seed {seed}");
    }
    assert!(lumps > 100, "never tried a loaded lump: {lumps}");
}
/// The engine is the prize, and it drinks from all three tanks: with the hidden valve open it cannot be taken clean.
#[test] fn the_engine_needs_every_valve_shut() {
    for hidden in [true, false] {
        let mut g = fresh(LINNET, 4);
        for i in 0..g.parts.len() { if g.parts[i].role == Role::FuelValve && !(hidden && g.parts[i].name == "Bottle valve") { g.parts[i].on = false; } }
        g.nets();
        g.eye = v(0.0, 60.0, 0.0);
        let p = named(&g, "Purge port");
        use_part(&mut g, p);
        for _ in 0..240 { g.eye = v(0.0, 60.0, 0.0); g.step(); }
        let e = named(&g, "Race engine");
        for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == e || g.joints[k].b == e) { g.cut_joint(k); } }
        assert!(g.loose(e));
        assert_eq!(g.slips.iter().any(|s| s.name == "Cut a full fuel line"), hidden);
    }
}
/// With the tank valve shut, a slip at the latch costs safety but never reaches a tank.
#[test] fn a_line_fire_stops_at_the_engine_mount() {
    for (shut, tanks) in [(true, 3), (false, 0)] {
        let mut g = fresh(LINNET, 4);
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
    let mut g = fresh(LINNET, 4);
    let i = named(&g, "Tank valve");
    use_part(&mut g, i);
    let i = named(&g, "Purge port");
    use_part(&mut g, i);
    assert!(g.purge <= 0.0, "purged with the start bottle open");
    let mut g = fresh(LINNET, 4);
    make_safe(&mut g);
    assert!(g.slips.is_empty() && g.suit > 99.0 && g.parts.iter().all(|p| p.role != Role::FuelLine || p.content < 0.05));
}
/// Free one stay of an arm and the other holds for a while, then tears loose and bends the arm. Cut it in time and nothing is lost.
#[test] fn stays_pull_in_pairs() {
    let cut = |g: &mut Game, i: usize| for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i) { g.cut_joint(k); } };
    for arm in 0..3 {
        for quick in [true, false] {
            let mut g = fresh(LINNET, 4);
            make_safe(&mut g);
            let away = v(0.0, 60.0, 0.0);
            g.eye = away;
            let stays: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].name == "Stay").collect();
            let (a, b) = (stays[arm * 2], stays[arm * 2 + 1]);
            assert_eq!((g.partner(a), g.partner(b)), (Some(b), Some(a)));
            let (worth, slips) = (g.total - g.lost, g.slips.len());
            cut(&mut g, a);
            assert_eq!(g.strain.len(), 1);
            for _ in 0..240 { g.eye = away; g.step(); }
            assert!(g.parts[b].load, "it holds for a while");
            if quick { cut(&mut g, b); }
            for _ in 0..900 { g.eye = away; g.step(); }
            assert!(g.strain.is_empty() && !g.parts[b].load && g.loose(b));
            assert_eq!(g.slips.len(), slips + !quick as usize);
            assert!(if quick { g.total - g.lost > worth - 0.5 } else { g.total - g.lost < worth - 5.0 }, "arm {arm}, quick {quick}");
        }
    }
}
/// Taking an arm off with both its stays, or the engine first, never leaves one stay counting down.
#[test] fn an_arm_that_goes_as_one_piece_tears_nothing() {
    let mut g = fresh(LINNET, 4);
    make_safe(&mut g);
    g.eye = v(0.0, 60.0, 0.0);
    let arm = named(&g, "Jet arm");
    for k in 0..g.joints.len() { let j = &g.joints[k]; let n = [g.parts[j.a].name, g.parts[j.b].name]; if j.alive && ((j.a == arm || j.b == arm) && !n.contains(&"Stay") && !n.contains(&"Turn jet") || n.contains(&"Stay") && !n.contains(&"Jet arm")) { g.cut_joint(k); } }
    for _ in 0..900 { g.eye = v(0.0, 60.0, 0.0); g.step(); }
    assert!(!g.slips.iter().any(|s| s.name == "Let a stay tear loose"));
}
