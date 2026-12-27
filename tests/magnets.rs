//! Magnets that never switch off: what they pull, what they hold, and how a player beats them.
mod common;
use common::*;
use ship_wrecker::{magnets::*, math::*, ships::*, sim::*};

const SHIP: usize = HARROW;
fn named(g: &Game, n: &str) -> usize { g.parts.iter().position(|p| p.name == n && p.alive).unwrap_or_else(|| panic!("no {n}")) }
fn magnet(g: &Game, l: &str) -> usize { g.parts.iter().position(|p| p.role == Role::Magnet && p.label == l).expect("no magnet") }
/// Part `i` cut off everything and set down, at rest, with its centre `at`.
fn free(g: &mut Game, i: usize, at: V3) -> usize {
    while let Some(k) = (0..g.joints.len()).find(|&k| g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i)) { g.cut_joint(k); }
    let b = g.parts[i].body;
    (g.bodies[b].pos, g.bodies[b].vel, g.bodies[b].w) = (at, ZERO, ZERO);
    b
}
/// A shift with nobody in the way, and one magnet with nothing on it.
fn bare(l: &str) -> (Game, usize) {
    let mut g = fresh(SHIP, 4);
    g.eye = v(0.0, 40.0, 0.0);
    let m = magnet(&g, l);
    for b in g.mag.holds.iter().filter(|h| h.magnet == m).map(|h| h.body).collect::<Vec<_>>() { g.bodies[b].alive = false; for p in &mut g.parts { if p.body == b { p.alive = false; } } }
    g.step();
    (g, m)
}
fn run(g: &mut Game, secs: f32, done: impl Fn(&Game) -> bool) -> bool { for _ in 0..(secs / DT) as usize { if done(g) { return true; } g.step(); } done(g) }
fn count(g: &Game, n: &str) -> u32 { g.slips.iter().filter(|s| s.name == n).map(|s| s.count).sum() }

#[test] fn steel_flies_to_the_poles_and_paint_does_not() {
    for (n, comes) in [("Chute rail", true), ("Locker", true), ("Tine", false), ("Mess table", false), ("Side plate", false)] {
        let (mut g, m) = bare("STARBOARD");
        let (o, f) = g.poles(m);
        let i = named(&g, n);
        let at = o + f * 4.0 + v(0.0, 4.0, 0.0);
        let b = free(&mut g, i, at);
        let got = run(&mut g, 6.0, |g| g.held(b).is_some());
        assert_eq!(got, comes, "{n}");
        if !comes { assert!((g.bodies[b].pos - at).len() < 0.6, "{n} moved {:.2} m", (g.bodies[b].pos - at).len()); }
    }
}
#[test] fn the_field_ends_where_it_says() {
    let (mut g, m) = bare("STARBOARD");
    let (o, f) = g.poles(m);
    let i = named(&g, "Locker");
    let at = o + v(0.0, 1.0, 0.6).norm() * (REACH + 1.2);
    let b = free(&mut g, i, at);
    run(&mut g, 4.0, |_| false);
    assert!((g.bodies[b].pos - at).len() < 0.1 && f.len() > 0.9, "steel moved outside the field");
}
/// From close by it lands softly. From further off it cracks the magnet, and both are worth less.
#[test] fn a_long_fall_cracks_the_magnet_and_a_short_one_does_not() {
    for (d, cracks) in [(1.4, false), (5.0, true)] {
        let (mut g, m) = bare("STARBOARD");
        let (o, f) = g.poles(m);
        let i = named(&g, "Wear plate");
        let (vm, vi) = (g.parts[m].value, g.parts[i].value);
        let b = free(&mut g, i, o + (f + v(0.0, 1.6, 0.0)).norm() * (d + 0.6));
        assert!(run(&mut g, 8.0, |g| g.held(b).is_some()), "never landed");
        assert_eq!(count(&g, "Slammed steel into a magnet") > 0, cracks, "from {d} m");
        assert_eq!(g.parts[m].value < vm && g.parts[i].value < vi, cracks);
    }
}
/// The display promises "hard enough to crack it" with this number, so it has to match what the game does.
#[test] fn the_warning_matches_the_landing() {
    for d in [1.0f32, 2.0, 3.5, 5.5] {
        let (mut g, m) = bare("HOLD");
        let (o, f) = g.poles(m);
        let i = named(&g, "Tool chest");
        let k = named(&g, "Hold truss");
        for i in 0..g.parts.len() { if g.parts[i].role == Role::Keeper || i == k { g.parts[i].alive = false; } }
        let h = g.parts[i].half.y;
        let b = free(&mut g, i, o + f * (d + h));
        let mut top = 0.0f32;
        for _ in 0..600 { if g.held(b).is_some() { break; } top = top.max(g.bodies[b].vel.len()); g.step(); }
        assert!((top - landing(d)).abs() < 0.12 * landing(d) + 0.25, "from {d} m: landed at {top:.2}, promised {:.2}", landing(d));
    }
}
#[test] fn a_tether_beats_the_field_on_light_steel_and_loses_on_heavy() {
    for (n, lv, wins) in [("Tool chest", 0, true), ("Lost anchor", 0, false), ("Lost anchor", 4, true)] {
        let mut g = fresh(SHIP, lv);
        g.eye = v(0.0, 40.0, 0.0);
        let m = magnet(&g, "STARBOARD");
        let (o, f) = g.poles(m);
        g.mag.holds.retain(|h| g.parts[h.magnet].label != "PORT");
        let i = named(&g, n);
        let b = free(&mut g, i, o + f * 1.6 + v(0.0, 1.6, 0.0));
        g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(g.parts[i].bay as usize)));
        run(&mut g, 5.0, |g| g.held(b).is_some() || !g.bodies[b].alive);
        assert_eq!(g.held(b).is_none(), wins, "{n} with level {lv} tethers");
    }
}
#[test] fn a_tether_cannot_take_steel_off_an_open_magnet() {
    let mut g = fresh(SHIP, 4);
    g.eye = v(0.0, 40.0, 0.0);
    let i = named(&g, "Lost girder");
    let b = g.parts[i].body;
    assert!(g.held(b).is_some());
    g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(0)));
    run(&mut g, 6.0, |_| false);
    assert!(g.held(b).is_some(), "the tether won");
    // but the moment a keeper goes on, it leaves by itself
    close_magnets(&mut g);
    assert!(run(&mut g, 30.0, |g| !g.bodies[b].alive), "it never reached the Press");
    assert!(g.slips.is_empty(), "{:?}", g.slips.iter().map(|s| s.name).collect::<Vec<_>>());
}
/// Straight off, the magnet keeps it. Sideways, it lets go.
#[test] fn the_grapple_slides_steel_off_but_never_lifts_it() {
    for lv in [0u8, 4] { for (way, comes) in [(v(0.0, 0.0, 1.0), false), (v(0.0, 1.0, 0.15), true)] {
        let mut g = fresh(SHIP, lv);
        let i = named(&g, "Lost anchor");
        let b = g.parts[i].body;
        g.eye = g.ppos(i) + v(0.0, 0.6, 4.0);
        g.vel = ZERO;
        let t = g.ppos(i);
        aim_at(&mut g, t);
        g.step();
        g.key(8, true);
        g.step();
        assert!(g.grab.is_some_and(|x| g.parts[x.0].body == b), "missed the anchor: {:?}", g.aim.hit);
        // a flick of the view is not enough: it creeps along the face first
        for n in 0..260 { g.eye += way * (2.2 * DT); g.vel = ZERO; g.step(); if g.held(b).is_none() { assert!(n > 40, "off in {n} steps"); break; } }
        assert_eq!(g.held(b).is_none(), comes, "level {lv}, dragged along {way:?}");
    } }
}
#[test] fn a_keeper_closes_the_field_and_the_catch_lets_go() {
    let mut g = fresh(SHIP, 4);
    g.eye = v(0.0, 40.0, 0.0);
    let m = magnet(&g, "STARBOARD");
    let on: Vec<usize> = g.mag.holds.iter().filter(|h| h.magnet == m).map(|h| h.body).collect();
    assert!(on.len() >= 2);
    let (o, f) = g.poles(m);
    let k = named(&g, "Keeper");
    free(&mut g, k, o + f * 0.6);
    g.step();
    assert!(g.closed(m) && !g.pulls(m) && on.iter().all(|&b| g.held(b).is_none()));
    // and steel nearby is left alone
    let i = named(&g, "Locker");
    let at = o + f * 2.0 + v(0.0, 3.0, 0.0);
    let b = free(&mut g, i, at);
    let mid = magnet(&g, "MIDDLE");
    let k2 = (0..g.parts.len()).find(|&i| g.parts[i].role == Role::Keeper && g.held(g.parts[i].body).is_none()).unwrap();
    let (o2, f2) = g.poles(mid);
    free(&mut g, k2, o2 + f2 * 0.6);
    g.bodies[b].pos = at;
    g.bodies[b].vel = ZERO;
    run(&mut g, 3.0, |_| false);
    assert!((g.bodies[b].pos - at).len() < 0.2, "a closed magnet still pulls");
}
#[test] fn a_fast_keeper_cracks_the_magnet() {
    for (speed, cracks) in [(1.0, false), (3.6, true)] {
        let (mut g, m) = bare("STARBOARD");
        let (o, f) = g.poles(m);
        let k = named(&g, "Keeper");
        let b = free(&mut g, k, o + f * 1.1);
        g.bodies[b].vel = f * -speed;
        g.step();
        assert!(g.closed(m));
        assert_eq!(count(&g, "Slammed steel into a magnet"), cracks as u32, "at {speed} m/s");
    }
}
#[test] fn steel_across_the_poles_keeps_a_keeper_out() {
    let mut g = fresh(SHIP, 4);
    g.eye = v(0.0, 40.0, 0.0);
    let m = magnet(&g, "PORT");
    assert!(g.blocked(m) && !["STARBOARD", "MIDDLE", "HOLD"].iter().any(|l| g.blocked(magnet(&g, l))));
    let (o, f) = g.poles(m);
    let k = named(&g, "Keeper");
    free(&mut g, k, o + f * 0.9);
    run(&mut g, 1.0, |_| false);
    assert!(!g.closed(m), "seated through the anchor");
}
#[test] fn an_open_magnet_pays_half_and_a_closed_one_pays_in_full() {
    for shut in [false, true] {
        let mut g = fresh(SHIP, 4);
        g.eye = v(0.0, 40.0, 0.0);
        if shut { close_magnets(&mut g); }
        let m = magnet(&g, "STARBOARD");
        let mut want = g.parts[m].value * if shut { 1.0 } else { 0.5 };
        if shut { want += g.mag.holds.iter().find(|h| h.seat && h.magnet == m).map(|h| g.parts.iter().find(|p| p.body == h.body).unwrap().value).unwrap(); }
        while let Some(k) = (0..g.joints.len()).find(|&k| g.joints[k].alive && (g.joints[k].a == m || g.joints[k].b == m)) { g.cut_joint(k); }
        let (b, was) = (g.parts[m].body, g.paid);
        g.bodies[b].pos = g.bays[2].pos;
        g.step();
        assert!((g.paid - was - want).abs() < 1.0, "paid {} for {want}", g.paid - was);
        assert_eq!(count(&g, "Sent an open magnet to a bay"), !shut as u32);
    }
}
#[test] fn an_open_magnet_cut_free_throws_itself_at_the_ship() {
    let (mut g, m) = bare("STARBOARD");
    let at = g.ppos(m);
    let b = free(&mut g, m, at + v(0.0, 2.0, 3.0));
    run(&mut g, 5.0, |g| (g.bodies[b].pos - at).len() > 6.0 || count(g, "Slammed steel into a magnet") > 0);
    assert!((g.bodies[b].pos - at - v(0.0, 2.0, 3.0)).len() > 1.0, "it stayed where it was");
}
#[test] fn heat_kills_a_magnet_after_a_warning() {
    let (mut g, m) = bare("STARBOARD");
    let t = g.poles(m).0;
    g.eye = t + v(1.5, 2.5, 3.0);
    let was = g.parts[m].value;
    let (mut shots, from) = (0, g.time);
    while g.pulls(m) && shots < 40 { g.vel = ZERO; aim_at(&mut g, t); g.key(7, true); g.step(); g.key(7, false); shots += 1; if shots == 1 { assert!(g.msgs.iter().any(|x| x.0.contains("Heat kills"))); } while g.reload > 0.0 { g.eye = t + v(1.5, 2.5, 3.0); g.step(); } }
    assert!(g.time - from > 2.0, "a held trigger killed it in {:.2} s", g.time - from);
    assert!((g.parts[m].value - was * 0.2).abs() < 0.5 && count(&g, "Burned out a magnet") == 1);
}
#[test] fn pulled_steel_hits_whoever_stands_in_its_way() {
    for aside in [false, true] {
        let (mut g, m) = bare("STARBOARD");
        let (o, f) = g.poles(m);
        let up = (f + v(0.0, 0.8, 0.0)).norm();
        let i = named(&g, "Wear plate");
        free(&mut g, i, o + up * 6.6);
        let eye = o + up * 1.9 + if aside { v(4.0, 1.0, 0.0) } else { ZERO };
        let mut warned = false;
        for _ in 0..400 { g.eye = eye; g.vel = ZERO; g.step(); warned |= g.incoming(); }
        assert_eq!(count(&g, "Stood in the way of pulled steel"), !aside as u32);
        assert_eq!(g.suit < 100.0, !aside);
        assert!(aside || warned, "hit without a warning");
    }
}
#[test] fn a_shift_can_always_be_finished_without_keepers() {
    // every keeper wasted: the magnets can still be burned out, so nothing is ever stuck for good
    let mut g = fresh(SHIP, 0);
    for i in 0..g.parts.len() { if g.parts[i].role == Role::Keeper { g.parts[i].alive = false; } }
    for m in g.magnets() { for _ in 0..4 { let p = g.ppos(m); g.sear(m, p); for _ in 0..80 { g.eye = v(0.0, 40.0, 0.0); g.step(); } } }
    g.eye = v(0.0, 40.0, 0.0);
    g.step();
    assert!(g.mag.holds.is_empty() && !g.magnets().iter().any(|&m| g.pulls(m)));
}
#[test] fn other_ships_have_no_magnets_and_pay_nothing_for_them() {
    for s in (0..SHIPS.len()).filter(|&s| s != SHIP) { let g = fresh(s, 0); assert!(g.magnets().is_empty() && g.mag.holds.is_empty() && !g.joints.iter().any(|j| j.kind == Kind::Grip), "{}", SHIPS[s].name); }
}
/// The display says where each loose piece of steel will go. Every one on the ship is cut free to see.
#[test] fn the_display_tells_the_truth_about_every_piece_of_steel() {
    let g0 = fresh(SHIP, 0);
    let (mut seen, mut wrong) = (0, vec![]);
    for i in 0..g0.parts.len() {
        if !steel(&g0.parts[i]) || g0.parts[i].anchor || g0.held(g0.parts[i].body).is_some() { continue; }
        let mut g = fresh(SHIP, 0);
        g.eye = v(0.0, 40.0, 0.0);
        let said = g.threat(i).map(|f| (f.magnet, f.seat, f.hard));
        let at = g.ppos(i);
        let b = free(&mut g, i, at);
        run(&mut g, 10.0, |g| g.held(b).is_some());
        let real = g.held(b).map(|h| (h.magnet, h.seat, !g.slips.is_empty()));
        seen += 1;
        assert!(!real.is_some_and(|r| r.2) || said.is_some_and(|s| s.2), "{} cracked a magnet with no warning", g.parts[i].name);
        if said != real { wrong.push(format!("{} said {said:?} did {real:?}", g.parts[i].name)); }
    }
    assert!(seen > 30 && wrong.len() <= 3, "{wrong:?}");
}
/// Hold, port, middle, starboard, with a tether on each catch first: no crash, even with the first tools and three tethers.
#[test] fn there_is_a_clean_order() {
    for lv in [0u8, 4] {
        let mut g = fresh(SHIP, lv);
        for l in ["HOLD", "PORT", "MIDDLE", "STARBOARD"] {
            let m = magnet(&g, l);
            for b in g.mag.holds.iter().filter(|h| h.magnet == m).map(|h| h.body).collect::<Vec<_>>() {
                let i = g.parts.iter().position(|p| p.alive && p.body == b).unwrap();
                if g.tethers.len() < g.tether_max() { let bay = g.parts[i].bay as usize; g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(bay))); }
            }
            if g.blocked(m) { for b in g.mag.holds.iter().filter(|h| h.magnet == m).map(|h| h.body).collect::<Vec<_>>() { if g.blocked(m) { g.mag.holds.retain(|h| h.body != b); g.bodies[b].pos = v(0.0, 25.0, -30.0); } } }
            let k = (0..g.parts.len()).filter(|&i| g.parts[i].role == Role::Keeper && g.held(g.parts[i].body).is_none()).min_by(|&a, &b| (g.ppos(a) - g.ppos(m)).len().total_cmp(&(g.ppos(b) - g.ppos(m)).len())).unwrap();
            let (o, f) = g.poles(m);
            free(&mut g, k, o + f * 0.5);
            for _ in 0..720 { g.eye = v(0.0, 40.0, 0.0); g.vel = ZERO; g.step(); }
            assert!(g.closed(m));
        }
        assert!(g.slips.is_empty(), "tools {lv}: {:?}", g.slips.iter().map(|s| s.name).collect::<Vec<_>>());
    }
}
/// The pay for closing them, for burning them and for leaving them open.
#[test] fn the_magnet_order_wants_them_closed_and_working() {
    for way in ["closed", "open", "burned"] {
        let mut g = fresh(SHIP, 4);
        g.eye = v(0.0, 40.0, 0.0);
        let full: f32 = g.magnets().iter().map(|&m| g.parts[m].value).sum();
        assert!(full > g.total * 0.2, "the magnets are only worth {full}");
        let wake = |g: &mut Game| { let s = g.parts.iter().position(|p| p.role == Role::Shield).unwrap(); let b = free(g, s, v(6.0, 25.0, -30.0)); g.bodies[b].vel = ZERO; };
        if way == "closed" { close_magnets(&mut g); } else { wake(&mut g); }
        for m in g.magnets() {
            if way == "burned" { while g.parts[m].content > 0.0 { let p = g.ppos(m); g.sear(m, p); g.step(); } }
            while let Some(k) = (0..g.joints.len()).find(|&k| g.joints[k].alive && (g.joints[k].a == m || g.joints[k].b == m)) { g.cut_joint(k); }
            let b = g.parts[m].body;
            g.bodies[b].pos = g.bays[2].pos;
            g.step();
        }
        assert_eq!(g.jobs[0], if way == "closed" { 3 } else { 0 }, "{way}");
        assert_eq!(g.jobs[1], (way == "closed") as u32, "{way}");
        assert!(way == "closed" || g.lost >= full * 0.45, "{way} lost only {}", g.lost);
    }
}
/// The engine magnet sleeps behind its shield. Take the shield off and it wakes, late in the job, with four steel tanks beside it.
#[test] fn the_engine_magnet_wakes_when_its_shield_comes_off() {
    let mut g = fresh(SHIP, 4);
    g.eye = v(0.0, 40.0, 0.0);
    let m = magnet(&g, "ENGINE");
    let tank = g.parts.iter().position(|p| p.name == "Argon tank").unwrap();
    assert!(!g.pulls(m) && g.threat(tank).is_none());
    let s = g.parts.iter().position(|p| p.role == Role::Shield).unwrap();
    while let Some(k) = (0..g.joints.len()).find(|&k| g.joints[k].alive && (g.joints[k].a == s || g.joints[k].b == s)) { g.cut_joint(k); }
    let b = g.parts[s].body;
    assert!(run(&mut g, 2.0, |g| g.held(b).is_some()) && g.pulls(m) && g.blocked(m), "the shield did not stay on the poles");
    assert!(g.slips.is_empty() && g.threat(tank).is_some());
}
/// Pull and be pulled. Two loose magnets, and a loose magnet with loose steel, must not carry each other off.
/// One of the pair is three times as heavy: between equals, a one-sided pull cancels out and hides.
#[test] fn loose_magnets_do_not_fly_off_by_themselves() {
    for other in ["STARBOARD", "steel"] { for heavy in [1.0f32, 3.0] {
        let mut g = fresh(SHIP, 4);
        g.eye = v(0.0, 80.0, 0.0);
        g.mag.holds.clear();
        let a = magnet(&g, "PORT");
        let c = if other == "steel" { named(&g, "Hold floor") } else { magnet(&g, other) };
        let (x, y) = (free(&mut g, a, v(0.0, 30.0, 0.0)), free(&mut g, c, v(0.8, 30.5, 3.5)));
        g.bodies[y].mass *= heavy;
        g.bodies[y].inertia *= heavy;
        let mid = |g: &Game| (g.bodies[x].pos * g.bodies[x].mass + g.bodies[y].pos * g.bodies[y].mass) * (1.0 / (g.bodies[x].mass + g.bodies[y].mass));
        let was = mid(&g);
        let mut far = 0.0f32;
        for _ in 0..(40.0 / DT) as usize { (g.eye, g.vel) = (v(0.0, 80.0, 0.0), ZERO); g.step(); far = far.max((mid(&g) - was).len()); }
        assert!((g.bodies[x].pos - g.bodies[y].pos).len() < 3.4, "they never met");
        // a stuck pair may swing about its middle, but it stays where it met
        assert!(far < 4.0, "{other}, {heavy} to 1: carried {far:.1} m");
    } }
}
/// Five magnets, five keepers. Sending one off before every magnet is closed gets a warning, and one sent with its magnet does not.
#[test] fn the_game_says_when_a_keeper_is_still_needed() {
    let mut g = fresh(SHIP, 4);
    let need = |g: &Game| (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.last_keeper(i).is_some()).count();
    assert_eq!((g.magnets().len(), need(&g)), (5, 5));
    g.eye = v(0.0, 40.0, 0.0);
    close_magnets(&mut g);
    assert_eq!(need(&g), 0);
    // one magnet burned out: five keepers for four magnets, so one is to spare and nothing is said
    let mut g = fresh(SHIP, 4);
    let m = magnet(&g, "STARBOARD");
    g.parts[m].content = 0.0;
    assert_eq!(need(&g), 0);
    // and it is said out loud when the last one goes on a tether to a bay
    for spare in [false, true] {
        let mut g = fresh(SHIP, 4);
        if spare { let m = magnet(&g, "STARBOARD"); g.parts[m].content = 0.0; }
        let i = named(&g, "Keeper");
        let t = g.ppos(i);
        g.eye = vantage(&g, t, Hit::Part(i), 5).expect("no view of a keeper");
        aim_at(&mut g, t);
        g.press_tether();
        assert!(matches!(g.pending, Some(End::Part(k, _)) if k == i));
        g.eye = g.bays[0].pos + v(0.0, 3.0, 14.0).norm() * 14.0;
        let c = g.bays[0].pos;
        aim_at(&mut g, c);
        for d in [v(-14.0, 1.0, 0.0), v(14.0, 1.0, 0.0), v(0.0, 1.0, -14.0), v(0.0, 14.0, 0.0)] { if matches!(g.cast(g.eye, g.fwd(), 80.0, true).hit, Hit::Bay(0)) { break; } g.eye = c + d; aim_at(&mut g, c); }
        g.press_tether();
        assert_eq!(g.tethers.len(), 1, "the tether did not take");
        assert_eq!(g.msgs.iter().any(|x| x.0.contains("No keeper to spare")), !spare);
    }
}
/// A tether on a seated keeper takes the magnet with it, not the keeper off it.
#[test] fn a_tether_on_a_seated_keeper_goes_to_its_magnet() {
    let mut g = fresh(SHIP, 4);
    close_magnets(&mut g);
    let m = magnet(&g, "STARBOARD");
    let b = g.mag.holds.iter().find(|h| h.seat && h.magnet == m).unwrap().body;
    let i = g.parts.iter().position(|p| p.alive && p.body == b).unwrap();
    run(&mut g, 1.0, |_| false);
    let t = g.ppos(i);
    g.eye = vantage(&g, t, Hit::Part(i), 5).expect("no view of the keeper");
    aim_at(&mut g, t);
    g.press_tether();
    assert!(matches!(g.pending, Some(End::Part(k, _)) if k == m), "{:?}", g.pending.map(|e| if let End::Part(k, _) = e { g.parts[k].name } else { "a bay" }));
}
/// One crash is one mishap at 15 points, however long the pieces grind. Small steel is no crash at all.
#[test] fn a_crash_is_charged_once_and_only_for_heavy_steel() {
    for (kg, n) in [(200.0, 1), (25.0, 0)] {
        let (mut g, m) = bare("STARBOARD");
        let (o, f) = g.poles(m);
        let i = named(&g, "Wear plate");
        let b = free(&mut g, i, o + (f + v(0.0, 1.6, 0.0)).norm() * 5.6);
        g.bodies[b].inertia *= kg / g.bodies[b].mass;
        g.bodies[b].mass = kg;
        assert!(run(&mut g, 8.0, |g| g.held(b).is_some()), "never landed");
        assert_eq!((count(&g, "Slammed steel into a magnet"), g.safety()), (n, 100 - 15 * n), "{kg} kg");
        // the same piece knocked against the same magnet again at once
        let lost = g.lost;
        for _ in 0..30 { let at = g.poles(m).0; g.mag.holds.retain(|h| h.body != b); g.mag.hits.push((i, m, 6.0, at)); g.step(); }
        assert_eq!(count(&g, "Slammed steel into a magnet"), n, "{kg} kg, grinding");
        assert_eq!(g.lost, lost, "{kg} kg, grinding");
    }
}
/// A whole pile coming in one after another is one crash, and a piece dragged off and let fly again does not count a second time on the same magnet.
#[test] fn a_pile_of_steel_is_one_mishap() {
    let (mut g, m) = bare("STARBOARD");
    for o in g.magnets() { if o != m { g.parts[o].content = 0.0; } }
    for p in &mut g.parts { if p.role == Role::Keeper { p.alive = false; } }
    let list: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].alive && steel(&g.parts[i]) && g.bodies[g.parts[i].body].fixed && !g.parts[i].anchor && g.parts[i].radius < 2.5 && !matches!(g.parts[i].role, Role::Keeper | Role::Shield | Role::Magnet)).collect();
    // thrown at the poles, one after another
    let hit = |g: &mut Game, i: usize, secs: f32| {
        let b = if g.bodies[g.parts[i].body].fixed { free(g, i, ZERO) } else { g.parts[i].body };
        g.bodies[b].inertia *= 200.0 / g.bodies[b].mass; g.bodies[b].mass = 200.0;
        let (o, f) = g.poles(m);
        g.mag.holds.retain(|h| h.body != b);
        let far = g.bodies[b].radius + 1.5;
        (g.bodies[b].pos, g.bodies[b].vel, g.bodies[b].w) = (o + (f + v(0.0, 1.0, 0.0)).norm() * far, (f + v(0.0, 1.0, 0.0)).norm() * -7.0, ZERO);
        run(g, secs, |_| false);
        let on = g.held(b).is_some();
        if !on { g.bodies[b].alive = false; g.parts[i].alive = false; }
        on
    };
    let mut landed = vec![];
    for &i in &list { if landed.len() < 9 && hit(&mut g, i, 1.5) { landed.push(i); } }
    assert!(landed.len() > 8, "only {} landed", landed.len());
    assert_eq!(count(&g, "Slammed steel into a magnet"), 1, "a pile of {}", landed.len());
    run(&mut g, 6.0, |_| false);
    for _ in 0..5 { assert!(hit(&mut g, landed[0], 5.0)); }
    assert_eq!(count(&g, "Slammed steel into a magnet"), 1, "the same piece again");
    // another piece, once the first crash is over, is a new mistake
    assert!(list.iter().any(|&i| !landed.contains(&i) && hit(&mut g, i, 1.0)), "nothing left to throw");
    assert_eq!(count(&g, "Slammed steel into a magnet"), 2);
}
/// What the display says to whoever floats between loose steel and the poles, and that it says nothing to whoever does not.
#[test] fn the_display_warns_whoever_is_in_the_way() {
    for aside in [false, true] {
        let (mut g, m) = bare("STARBOARD");
        let (o, f) = g.poles(m);
        let up = (f + v(0.0, 0.8, 0.0)).norm();
        let i = named(&g, "Wear plate");
        free(&mut g, i, o + up * 6.6);
        g.eye = o + up * 1.9 + if aside { v(4.0, 1.0, 0.0) } else { ZERO };
        let f = g.threat(i).expect("no warning at all");
        assert_eq!((f.magnet, f.way), (m, !aside));
    }
}
/// "Closing it throws ..." is said when a catch would crack the next magnet, and it is true.
#[test] fn closing_a_magnet_says_where_its_catch_will_go() {
    let mut throws = 0;
    for l in ["HOLD", "PORT", "MIDDLE", "STARBOARD"] {
        let mut g = fresh(SHIP, 4);
        g.eye = v(0.0, 40.0, 0.0);
        let m = magnet(&g, l);
        let said = g.sends(m);
        let on: Vec<usize> = g.mag.holds.iter().filter(|h| h.magnet == m).map(|h| h.body).collect();
        // the field ends; what it held is let go
        g.parts[m].content = 0.0;
        run(&mut g, 30.0, |g| on.iter().all(|&b| g.held(b).is_some_and(|h| h.magnet != m)));
        let real = on.iter().filter_map(|&b| g.held(b)).any(|h| h.magnet != m);
        assert_eq!(said.is_some(), real, "{l}: said {:?}", said.map(|s| (g.parts[s.0].name, s.1)));
        throws += said.is_some() as u32;
    }
    assert!(throws > 0, "no magnet on the ship throws its catch, so this proved nothing");
}
#[test] fn a_piece_too_heavy_to_slide_stays_until_it_is_smaller() {
    let mut g = fresh(SHIP, 0);
    let i = named(&g, "Lost anchor");
    let b = g.parts[i].body;
    g.bodies[b].mass = g.grip() / (PULL * 0.35) * 1.1;
    g.eye = g.ppos(i) + v(0.0, 0.6, 4.0);
    g.vel = ZERO;
    let t = g.ppos(i);
    aim_at(&mut g, t);
    g.step();
    g.key(8, true);
    let mut told = false;
    for _ in 0..260 { g.eye += v(0.0, 1.0, 0.15) * (2.2 * DT); g.vel = ZERO; g.step(); told |= g.msgs.iter().any(|x| x.0.starts_with("Too heavy to slide")); }
    assert!(g.held(b).is_some() && told);
}
/// Bronze and aluminium are not pulled, but a field slows them. Titanium drifts through.
#[test] fn a_field_brakes_bronze_and_draws_the_player() {
    let speed = |mat: Mat| {
        let (mut g, m) = bare("STARBOARD");
        let (o, f) = g.poles(m);
        let i = named(&g, "Mess table");
        g.parts[i].mat = mat;
        let b = free(&mut g, i, o + f * 3.0 + v(0.0, 2.0, 0.0));
        g.bodies[b].vel = v(0.0, 0.3, 0.0);
        run(&mut g, 2.0, |_| false);
        g.bodies[b].vel.len()
    };
    let (bronze, titanium) = (speed(Mat::Copper), speed(Mat::Dark));
    assert!(bronze < titanium * 0.8, "bronze {bronze:.2}, titanium {titanium:.2}");
    for (d, near) in [(1.2, true), (REACH + 2.0, false)] {
        let (mut g, m) = bare("STARBOARD");
        let (o, f) = g.poles(m);
        g.eye = o + f * d;
        g.vel = ZERO;
        for _ in 0..30 { g.step(); }
        assert_eq!((g.mag.field > 0.6, g.vel.dot(f) < -0.1), (near, near), "at {d} m: field {}, {:?}", g.mag.field, g.vel);
    }
}
/// The last clamp of every piece of steel, one at a time: the words at the clamp name the piece that goes, before it goes.
#[test] fn the_display_tells_the_truth_at_the_clamps() {
    let g0 = fresh(SHIP, 2);
    let (mut flew, mut wrong) = (0, vec![]);
    for i in 0..g0.parts.len() {
        if !steel(&g0.parts[i]) || g0.parts[i].anchor { continue; }
        let mine: Vec<usize> = (0..g0.joints.len()).filter(|&k| g0.joints[k].alive && (g0.joints[k].a == i || g0.joints[k].b == i)).collect();
        for &k in &mine {
            let mut g = fresh(SHIP, 2);
            g.eye = v(0.0, 40.0, 0.0);
            g.step();
            for &q in &mine { if q != k { g.cut_joint(q); } }
            if !g.bodies[g.parts[i].body].fixed { continue; }
            let who = g.leaves(k);
            let said = g.threat(who).map(|f| (who, f.hard));
            g.cut_joint(k);
            let before = count(&g, "Slammed steel into a magnet");
            for _ in 0..480 { (g.eye, g.vel) = (v(0.0, 40.0, 0.0), ZERO); g.step(); if g.held(g.parts[i].body).is_some() { break; } }
            if g.held(g.parts[i].body).is_none() { continue; }
            flew += 1;
            let hard = count(&g, "Slammed steel into a magnet") > before;
            if said.is_none_or(|s| s.0 != i || hard && !s.1) { wrong.push(format!("{}: said {:?}, hard {hard}", g0.parts[i].name, said.map(|s| (g0.parts[s.0].name, s.1)))); }
        }
    }
    assert!(flew > 25 && wrong.is_empty(), "{flew} flew, {wrong:?}");
}
