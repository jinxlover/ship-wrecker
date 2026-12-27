//! What the Slow Burdock adds: legs sprung shut around a fuel tank, and a cross valve that can trap fuel.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*, *};

const S: usize = 5;
fn said(g: &Game, s: &str) -> bool { g.msgs.iter().any(|m| m.0.contains(s)) }
fn named(g: &Game, n: &str) -> Vec<usize> { (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.parts[i].name == n).collect() }
fn leg_line(g: &Game) -> f32 { named(g, "Leg ram").iter().map(|&i| g.parts[i].content).fold(0.0, f32::max) }
fn seams(g: &Game, i: usize) -> Vec<usize> { (0..g.joints.len()).filter(|&k| g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i)).collect() }

#[test] fn the_purge_needs_the_cross_valve_open_and_says_so() {
    let mut g = fresh(S, 0);
    let cross = named(&g, "Cross valve")[0];
    let purge = roles(&g, Role::Purge)[0];
    let tanks: Vec<usize> = roles(&g, Role::FuelValve).into_iter().filter(|&i| i != cross).collect();
    assert_eq!((roles(&g, Role::Tank).len(), tanks.len()), (3, 3));
    use_part(&mut g, purge);
    assert!(said(&g, "Close every red valve on a tank first") && g.purge <= 0.0);
    for &i in &tanks { use_part(&mut g, i); }
    use_part(&mut g, cross);
    assert!(leg_line(&g) > 0.9);
    g.msgs.clear();
    use_part(&mut g, purge);
    assert!(wait(&mut g, 9.0, |g| g.purge <= 0.0));
    assert!(leg_line(&g) > 0.9, "the purge went through a shut valve");
    assert!(said(&g, "Fuel is trapped") && !said(&g, "Safe to cut"));
    use_part(&mut g, cross);
    assert!(said(&g, "No tank feeds it"));
    g.msgs.clear();
    use_part(&mut g, purge);
    assert!(wait(&mut g, 9.0, |g| g.purge <= 0.0));
    assert!(leg_line(&g) < 0.05 && said(&g, "Safe to cut"));
}
#[test] fn an_open_valve_with_no_tank_behind_it_is_not_counted() {
    let mut g = fresh(S, 0);
    let cross = named(&g, "Cross valve")[0];
    let tanks: Vec<usize> = roles(&g, Role::FuelValve).into_iter().filter(|&i| i != cross).collect();
    use_part(&mut g, tanks[0]);
    assert!(said(&g, "Valve closed. 2 still open on tanks.") && g.parts[cross].on);
    let before = g.msgs.last().unwrap().0.clone();
    g.msgs.clear();
    use_part(&mut g, tanks[1]);
    assert!(said(&g, "Valve closed. 1 still open on a tank."));
    g.msgs.clear();
    use_part(&mut g, tanks[2]);
    let after = g.msgs.last().unwrap().0.clone();
    assert_ne!(before, after, "the last tank valve reads like the first");
    assert!(after.contains("purge") || after.contains("Purge"), "{after}");
}
/// Cut every seam of the first leg with full lines, then with purged ones.
#[test] fn a_leg_freed_with_fuel_in_the_line_burns_and_one_freed_dry_does_not() {
    for dry in [false, true] {
        let mut g = fresh(S, 0);
        if dry { make_safe(&mut g); }
        g.eye = v(0.0, 0.0, -30.0);
        let ram = named(&g, "Leg ram")[0];
        for k in seams(&g, ram) { if g.joints[k].alive { let (at, was) = (g.jpos(k), g.cut_state(k)); g.cut_joint(k); g.seam_cut(k, at, was); } }
        assert_eq!(g.slips.iter().any(|s| s.name == "Cut a full fuel line"), !dry, "dry: {dry}");
        wait(&mut g, 40.0, |_| false);
        assert_eq!(g.slips.iter().any(|s| s.name == "Blew up a fuel tank"), !dry, "dry: {dry}");
    }
}
#[test] fn the_drill_tank_going_up_lets_go_of_the_legs() {
    let mut g = fresh(S, 0);
    g.eye = v(0.0, 0.0, -30.0);
    let t = named(&g, "Drill tank")[0];
    assert!(named(&g, "Grab leg").iter().all(|&i| g.parts[i].load));
    g.explode(t, "test");
    for _ in 0..5 { g.step(); }
    let free = named(&g, "Grab leg").iter().filter(|&&i| !g.bodies[g.parts[i].body].fixed && !g.parts[i].load).count();
    assert!(free >= 1, "no leg sprang");
}
#[test] fn there_is_a_safe_side_to_free_every_leg_from() {
    let mut g = fresh(S, 0);
    make_safe(&mut g);
    for i in named(&g, "Grab leg") {
        let ks = seams(&g, i);
        for k in ks {
            if !g.joints[k].alive { continue; }
            let at = g.ppos(i);
            let out = v(at.x, at.y, 0.0).norm();
            let p = g.jpos(k);
            let mut found = false;
            for s in 1..60 {
                let Some(e) = vantage(&g, p, Hit::Joint(k), s) else { continue };
                    if (e - at).len() < 4.5 && (e - at).norm().dot(out) > 0.4 || g.parts[i].sdf(e).0 < 2.2 && g.parts[i].sdf(e - out * 0.5).0 < g.parts[i].sdf(e).0 { continue; }
                g.eye = e; found = true; break;
            }
            assert!(found, "no safe place to cut this seam from");
            g.cut_joint(k);
        }
    }
    assert!(g.slips.is_empty(), "{:?}", g.slips.iter().map(|s| s.name).collect::<Vec<_>>());
}
#[test] fn the_sixth_ship_is_saved_and_older_saves_still_load() {
    let mut g = Game::new();
    // a save from before this ship comes back the same, with the ship shut
    let old = "1,7,12000,1,3,7,0,2,5,900,650,1000,0,600,31";
    apply_ext(&mut g, old);
    assert_eq!(save_ext(&g), old);
    assert!(g.unlocked(4) && !g.unlocked(5));
    // a score already good enough opens it
    apply_ext(&mut g, "1,7,12000,1,3,7,0,2,5,900,650,1000,0,700,31");
    assert!(g.unlocked(5));
    g.save.best[5] = 88; g.save.ext.orders[5] = 5; g.save.ext.score[5] = 812;
    let e = save_ext(&g);
    // the first fifteen numbers stay where older builds look for them
    assert_eq!(e, "1,7,12000,1,3,7,0,2,5,900,650,1000,0,700,63,88,5,812");
    assert_eq!(save_text(&g).split(',').count(), 12);
    let mut h = Game::new();
    apply_ext(&mut h, &e);
    assert_eq!((h.save.best[5], &h.save.ext), (88, &g.save.ext));
    apply_ext(&mut h, "1,0,0,0,0,0,0,0,0,0,0,0,0,0,63,999,99,99999");
    assert!(h.save.best[5] <= 100 && h.save.ext.orders[5] < 8 && h.save.ext.score[5] <= 1000);
}

/// Anywhere along the outside of a leg is in its way; beside it and inside the claw is not.
#[test] fn the_whole_outside_of_a_leg_is_in_its_way() {
    for (e, hit) in [(v(0.0, 6.0, -4.0), true), (v(0.0, 5.0, -7.0), true), (v(0.0, 4.0, -9.5), true), (v(3.0, 3.0, -4.5), false), (v(0.0, 1.8, -7.0), false), (v(2.0, 3.6, -8.0), false), (v(0.0, 9.0, -6.0), false), (v(0.0, 6.3, -7.5), false)] {
        let mut g = fresh(S, 0);
        make_safe(&mut g);
        let i = named(&g, "Grab leg")[0];
        g.eye = e;
        let ks = seams(&g, i);
        assert!(!g.springs(&ks[..1]) && g.springs(&ks), "the warning is wrong");
        for (n, &k) in ks.iter().enumerate() {
            // the warning comes with the last cut and not before
            assert_eq!(g.springs(&[k]), n + 1 == ks.len());
            g.cut_joint(k);
        }
        assert_eq!(g.slips.iter().any(|s| s.name == "Stood in front of a loaded beam"), hit, "standing at {e:?}");
    }
}
#[test] fn fuel_cut_off_from_the_port_is_called_that() {
    let mut g = fresh(S, 0);
    let cross = named(&g, "Cross valve")[0];
    let purge = roles(&g, Role::Purge)[0];
    for i in roles(&g, Role::FuelValve) { use_part(&mut g, i); }
    use_part(&mut g, purge);
    assert!(wait(&mut g, 9.0, |g| g.purge <= 0.0));
    // the stern line is dry; part it from the cross line, then do what the game said
    let k = seams(&g, cross).into_iter().find(|&k| { let j = &g.joints[k]; j.line == Line::Fuel && g.parts[if j.a == cross { j.b } else { j.a }].content < 0.05 }).unwrap();
    g.cut_joint(k);
    use_part(&mut g, cross);
    g.msgs.clear();
    use_part(&mut g, purge);
    assert!(wait(&mut g, 9.0, |g| g.purge <= 0.0));
    assert!(said(&g, "cut off from the purge port") && !said(&g, "purge again"));
}
/// No short cut: the most value a few seams hold up as one lump.
#[test] fn cutting_the_keel_free_does_not_set_the_ship_loose() {
    let mut g = fresh(S, 0);
    let keel = named(&g, "Keel beam")[0];
    g.eye = v(0.0, 0.0, -30.0);
    for k in seams(&g, keel) { g.cut_joint(k); }
    let held: f32 = g.parts.iter().filter(|p| p.alive && g.bodies[p.body].fixed).map(|p| p.value).sum();
    assert!(held > g.total * 0.9, "{held} of {} still held", g.total);
}
#[test] fn the_thrust_struts_spring_too_and_warn_first() {
    let mut g = fresh(S, 0);
    let struts = named(&g, "Thrust strut");
    assert_eq!(struts.len(), 4);
    for i in struts {
        let ks = seams(&g, i);
        g.eye = g.ppos(i) + v(0.0, 0.0, 30.0);
        g.cut_joint(ks[0]);
        assert!(g.springs(&ks[1..]) && g.parts[i].load);
        g.cut_joint(ks[1]);
        let at = g.ppos(i);
        assert!(!g.parts[i].load && g.bodies[g.parts[i].body].vel.dot(v(at.x, at.y, 0.0).norm()) > 0.5);
    }
}
/// The yard holds every frame, so the ship never comes away in a few big lumps.
#[test] fn the_frames_stay_put_when_everything_between_them_is_cut() {
    let mut g = fresh(S, 0);
    g.eye = v(0.0, 0.0, -30.0);
    let mid = g.parts.iter().position(|p| p.name == "Bulkhead").unwrap();
    for i in [named(&g, "Keel beam")[0], mid] { for k in seams(&g, i) { if g.joints[k].alive { g.cut_joint(k); } } }
    let held: f32 = g.parts.iter().filter(|p| p.alive && g.bodies[p.body].fixed).map(|p| p.value).sum();
    assert!(held > g.total * 0.85, "{held} of {}", g.total);
    for n in ["Front bulkhead", "After bulkhead"] { assert!(!g.loose(named(&g, n)[0]), "{n} came away"); }
}
/// What the game offers when the player faces this part.
fn offer(g: &mut Game, i: usize) -> Option<String> {
    let t = g.world(i, g.parts[i].prims[0].pos);
    g.eye = vantage(g, t, Hit::Part(i), 77).expect("cannot reach it");
    g.vel = ZERO;
    aim_at(g, t);
    g.step();
    g.usable().map(|u| u.1)
}
#[test] fn the_prompt_names_the_valve() {
    let mut g = fresh(S, 0);
    for (n, t) in [("Cross valve", "Close the cross valve"), ("Fuel valve", "Close the fuel valve")] { let i = named(&g, n)[0]; assert_eq!(offer(&mut g, i).as_deref(), Some(t)); }
}
/// A port that came away can still purge what came with it, and offers nothing once that is dry.
#[test] fn a_loose_port_purges_only_the_lines_still_on_it() {
    for s in [2, 4, S] {
        for dry in [false, true] {
            let mut g = fresh(s, 0);
            for i in roles(&g, Role::FuelValve) { if on_a_tank(&g, i) { use_part(&mut g, i); } }
            let port = roles(&g, Role::Purge)[0];
            if dry { use_part(&mut g, port); assert!(wait(&mut g, 9.0, |g| g.purge <= 0.0)); }
            // the port and one full line
            let line = seams(&g, port).into_iter().filter(|&k| g.joints[k].line == Line::Fuel).map(|k| if g.joints[k].a == port { g.joints[k].b } else { g.joints[k].a }).find(|&i| g.parts[i].role == Role::FuelLine).unwrap();
            g.eye = v(0.0, 0.0, -60.0);
            for k in 0..g.joints.len() { let j = &g.joints[k]; if j.alive && [j.a, j.b].iter().filter(|&&i| i == port || i == line).count() == 1 { g.cut_joint(k); } }
            if !dry { let other = roles(&g, Role::FuelLine).into_iter().any(|i| i != line && g.parts[i].content > 0.05); assert!(other, "nothing else is full"); }
            assert!(g.loose(port) && g.loose(line));
            for b in &mut g.bodies { b.vel = ZERO; b.w = ZERO; }
            assert_eq!(offer(&mut g, port).is_some(), !dry, "{} dry {dry}", SHIPS[s].name);
            if dry { continue; }
            g.press_use();
            for _ in 0..600 { g.step(); if g.purge <= 0.0 { break; } }
            assert!(g.parts[line].content < 0.05, "{}: the line on the port is still full", SHIPS[s].name);
        }
    }
}
#[test] fn no_warning_for_a_strut_the_yard_still_holds() {
    let mut g = fresh(S, 0);
    g.eye = v(0.0, 0.0, -30.0);
    let (wall, strut) = (named(&g, "After bulkhead")[0], named(&g, "Thrust strut")[0]);
    let (on, off): (Vec<_>, Vec<_>) = seams(&g, strut).into_iter().partition(|&k| g.joints[k].a == wall || g.joints[k].b == wall);
    for k in seams(&g, wall) { if !on.contains(&k) { g.cut_joint(k); } }
    assert!(!g.springs(&off) && g.springs(&[on.clone(), off.clone()].concat()));
    g.cut_joint(off[0]);
    assert!(!g.loose(strut) && g.parts[strut].load);
}
#[test] fn a_strut_hits_whoever_stands_in_front_and_is_heard() {
    let mut g = fresh(S, 0);
    let i = named(&g, "Thrust strut")[0];
    let at = g.ppos(i);
    g.eye = at + v(at.x, at.y, 0.0).norm() * 2.5;
    for k in seams(&g, i) { g.ev.clear(); g.cut_joint(k); }
    assert!(g.slips.iter().any(|s| s.name == "Stood in front of a loaded beam"));
    assert!(g.ev.iter().any(|e| e.name == "spring") && g.ev.iter().any(|e| e.name == "clank" && e.k == Mat::Steel as u8));
}
/// The longer reach belongs to jointed legs. A plain brace on an older ship hits only what is in front of its middle.
#[test] fn plain_braces_on_other_ships_reach_no_further_than_before() {
    let mut tried = 0;
    for s in 0..5 {
        for i in 0..fresh(s, 0).parts.len() {
            let mut g = fresh(s, 0);
            if !g.parts[i].load { continue; }
            let at = g.ppos(i);
            let out = v(at.x, at.y, 0.0).norm();
            // off to one end, just outside the metal, where the old rule says clear
            let gap = |e: V3| g.parts[i].sdf(e).0;
            let Some(e) = (0..400).map(|n| { let a = n as f32 * 2.4; at + out * (0.4 + (n % 20) as f32 * 0.1) + (X * a.cos() + Y * a.sin() + Z * (a * 0.37).sin() * 2.0).off(out).norm() * (n as f32 * 0.01) }).find(|&e| gap(e) > 0.4 && gap(e) < 1.7 && gap(e - out * 0.5) < gap(e) - 0.3 && (e - at).norm().dot(out) < 0.55) else { continue };
            g.eye = e;
            for k in seams(&g, i) { g.cut_joint(k); }
            assert!(!g.parts[i].load);
            assert!(!g.slips.iter().any(|x| x.name == "Stood in front of a loaded beam"), "{} {}", SHIPS[s].name, g.parts[i].name);
            tried += 1;
        }
    }
    assert!(tried >= 4, "only {tried} braces tried");
}
#[test] fn a_shift_with_no_work_order_met_is_still_saved() {
    let mut g = Game::new();
    (g.save.best[5], g.save.ext.score[5]) = (41, 390);
    let mut h = Game::new();
    apply_ext(&mut h, &save_ext(&g));
    assert_eq!((h.save.best[5], h.save.ext.orders[5], h.save.ext.score[5]), (41, 0, 390));
}
/// Numbers the ship's page in docs/ships states.
#[test] fn the_ship_matches_its_page() {
    let g = fresh(S, 0);
    assert_eq!((PAR[S], SHIPS[S].worth, OPENS[4]), (375.0, 3400.0, 700));
    assert_eq!(JOBS[S].each_ref().map(|j| j.pay), [350, 250, 400]);
    for j in &JOBS[S][..2] { assert_eq!(named(&g, j.part).len(), j.need as usize, "{}", j.text); }
    let mut m = Game::new();
    m.menu(S);
    assert_eq!(m.which, S);
}
/// What the page is told: tanks still open, and the last hold on a loaded part.
#[test] fn the_display_counts_tanks_and_warns_of_the_last_hold() {
    let page = || { for _ in 0..5 { tick(1.0 / 60.0, 0); } unsafe { String::from_utf8_lossy(std::slice::from_raw_parts(json_ptr(), json_len())).to_string() } };
    let save = b"1,0,0,0,0,0,0,0,0,0,0,0,0,0,63";
    init();
    unsafe { std::ptr::copy_nonoverlapping(save.as_ptr(), in_ptr() as *mut u8, save.len()); }
    load_ext(save.len());
    start(S);
    assert!(page().contains("\"fuel\":[3,"));
    let mut g = fresh(S, 0);
    let i = named(&g, "Thrust strut")[0];
    let ks = seams(&g, i);
    g.cut_joint(ks[0]);
    let p = g.jpos(ks[1]);
    let e = vantage(&g, p, Hit::Joint(ks[1]), 3).unwrap();
    debug_view(e.x, e.y, e.z, p.x, p.y, p.z);
    assert!(page().contains("\"spring\":false"));
    debug_cut(ks[0]);
    debug_view(e.x, e.y, e.z, p.x, p.y, p.z);
    assert!(page().contains("\"spring\":true"));
}
#[test] fn a_port_that_came_away_alone_offers_nothing() {
    let mut g = fresh(S, 0);
    let port = roles(&g, Role::Purge)[0];
    g.eye = v(0.0, 0.0, -60.0);
    for k in seams(&g, port) { g.cut_joint(k); }
    assert!(g.loose(port) && fuel_left(&g));
    assert_eq!(offer(&mut g, port), None);
}
#[test] fn the_yard_holds_each_frame_by_itself() {
    for n in ["Keel beam", "Front bulkhead", "Bulkhead", "After bulkhead"] {
        let mut g = fresh(S, 0);
        g.eye = v(0.0, 0.0, -60.0);
        let i = named(&g, n)[0];
        let keep = seams(&g, i);
        for k in 0..g.joints.len() { if g.joints[k].alive && !keep.contains(&k) { g.cut_joint(k); } }
        // drop the other clamped frames as well, so nothing but its own clamp can hold it
        for k in keep { let j = &g.joints[k]; let o = if j.a == i { j.b } else { j.a }; if g.parts[o].anchor { g.cut_joint(k); } }
        assert!(!g.loose(i), "{n} came away");
    }
}
/// Loaded steel has to move, not only cost suit. Every leg, with its ram still on, hip last or claw last.
#[test] fn a_freed_leg_flies_open() {
    for n in 0..3 {
        for hip_last in [false, true] {
            let mut g = fresh(S, 0);
            make_safe(&mut g);
            g.eye = v(0.0, 0.0, -40.0);
            let (leg, ram) = (named(&g, "Grab leg")[n], named(&g, "Leg ram")[n]);
            let stand = named(&g, "Transit stand")[0];
            let mut ks: Vec<usize> = seams(&g, leg).into_iter().chain(seams(&g, ram)).filter(|&k| { let j = &g.joints[k]; let o = [j.a, j.b]; !(o.contains(&leg) && o.contains(&ram)) && !o.iter().any(|&i| g.parts[i].name == "Leg splint") }).collect();
            ks.sort_by_key(|&k| (g.joints[k].a == stand || g.joints[k].b == stand) == hip_last);
            if hip_last { ks.reverse(); ks.sort_by_key(|&k| g.joints[k].a != stand && g.joints[k].b != stand); }
            let at = g.ppos(leg);
            for k in ks { g.cut_joint(k); }
            assert!(!g.parts[leg].load);
            let e = g.eye;
            for _ in 0..60 { g.eye = e; g.vel = ZERO; g.step(); }
            let d = g.ppos(leg) - at;
            println!("leg {n} hip last {hip_last}: {:.2} {:.2} {:.2}, set loose with mass {:.0}", d.x, d.y, d.z, g.bodies[g.parts[leg].body].mass);
            assert!(d.dot(v(at.x, at.y, 0.0).norm()) > 0.8, "leg {n} moved {d:?}");
        }
    }
}
#[test] fn a_freed_strut_flies_off() {
    for n in 0..4 {
        let mut g = fresh(S, 0);
        g.eye = v(0.0, 0.0, -40.0);
        let i = named(&g, "Thrust strut")[n];
        let at = g.ppos(i);
        for k in seams(&g, i) { g.cut_joint(k); }
        for _ in 0..60 { g.eye = v(0.0, 0.0, -40.0); g.vel = ZERO; g.step(); }
        assert!((g.ppos(i) - at).len() > 0.8, "strut {n} moved {:?}", g.ppos(i) - at);
    }
}
/// What the yard holds must be seen to be held: a post under every clamped frame, and steel under every post.
#[test] fn every_held_frame_stands_on_a_post() {
    let g = fresh(S, 0);
    let posts: Vec<_> = g.yard.iter().filter(|(_, h)| h.x < 0.35 && h.z < 0.35).collect();
    for i in (0..g.parts.len()).filter(|&i| g.parts[i].anchor) {
        assert!(posts.iter().any(|(c, h)| g.parts[i].sdf(v(c.x, c.y + h.y, c.z)).0 < 0.05), "{} stands on nothing", g.parts[i].name);
    }
    for (c, h) in posts { assert!(g.yard.iter().any(|(b, k)| k.y == 0.6 && (c.z - b.z).abs() < k.z && (c.y - h.y - b.y).abs() < 0.7), "a post at {} stands on nothing", c.z); }
}
