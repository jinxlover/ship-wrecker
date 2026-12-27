//! The bays: every piece fits, loose pieces are drawn in, nothing at the ship is disturbed and nobody who heeds the warning is lost.
mod common;
use common::*;
use ship_wrecker::{bays::*, math::*, ships::*, sim::*};

fn park(g: &mut Game) { (g.core, g.eye, g.vel) = (0.0, v(0.0, 80.0, 0.0), ZERO); }
fn dead(g: &mut Game) { for m in &mut g.melts { if m.amount > 0.0 { m.set = 1.0; } } for r in &mut g.rooms { r.p = 0.0; } for p in &mut g.parts { p.on = p.role == Role::Door; if !matches!(p.role, Role::Tank | Role::ColdTank) { p.content = 0.0; } } g.nets(); }
/// Cut one part free of everything and put it somewhere, at rest.
fn free(g: &mut Game, i: usize, at: V3) -> usize {
    for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i) { g.joints[k].alive = false; } }
    let (was, from) = (g.parts[i].body, g.ppos(i));
    g.rebuild(was, from);
    let b = g.parts[i].body;
    assert!(!g.bodies[b].fixed, "{} is still held", g.parts[i].name);
    (g.bodies[b].pos, g.bodies[b].vel, g.bodies[b].w) = (at, ZERO, ZERO);
    b
}
fn plain(g: &Game, k: usize) -> usize { (0..g.parts.len()).filter(|&i| g.parts[i].bay as usize == k && g.parts[i].role == Role::Plain && !g.parts[i].anchor).max_by(|&a, &b| g.parts[a].mass.total_cmp(&g.parts[b].mass)).unwrap() }

#[test] fn the_biggest_piece_of_every_ship_goes_into_every_bay() {
    for s in 0..SHIPS.len() {
        let g = fresh(s, 0);
        let i = (0..g.parts.len()).filter(|&i| !g.parts[i].anchor).max_by(|&a, &b| g.parts[a].radius.total_cmp(&g.parts[b].radius)).unwrap();
        let h = (0..g.parts.len()).filter(|&i| !g.parts[i].anchor).max_by(|&a, &b| g.parts[a].mass.total_cmp(&g.parts[b].mass)).unwrap();
        println!("{}: longest {} {:.1} m, {:.0} kg; heaviest {} {:.0} kg", SHIPS[s].name, g.parts[i].name, g.parts[i].radius * 2.0, g.parts[i].mass, g.parts[h].name, g.parts[h].mass);
        for i in [i, h] { for k in 0..3 {
            let mut g = fresh(s, 0);
            dead(&mut g);
            let at = g.bays[k].pos + g.bays[k].dir * 15.0 + v(0.0, 4.0, 0.0);
            let b = free(&mut g, i, at);
            g.bodies[b].sent = Some(k);
            let mut t = 0.0;
            while g.parts[i].alive && t < 25.0 { park(&mut g); g.step(); t += DT; }
            assert!(!g.parts[i].alive, "{} did not go into the {}", g.parts[i].name, BAY_NAMES[k]);
            // it has gone right through the mouth before the machinery lets go of it
            let n = g.intake.iter().find(|n| n.body == b).expect("no intake");
            let left = n.dur;
            for _ in 0..(left / DT) as i32 - 1 { park(&mut g); g.step(); }
            let bd = &g.bodies[b];
            let l = g.bays[k].dir;
            let p = &g.parts[i];
            let q = bd.rot.mul(p.rot);
            let ends = p.prims.iter().map(|x| { let r = q.mul(x.rot); let c = (bd.at(p.pos) + q.rot(x.pos) - g.bays[k].pos).dot(l); c + r.rot(v(1.0, 0.0, 0.0)).dot(l).abs() * x.half.x + r.rot(v(0.0, 1.0, 0.0)).dot(l).abs() * x.half.y + r.rot(v(0.0, 0.0, 1.0)).dot(l).abs() * x.half.z }).fold(-99.0, f32::max);
            assert!(ends < 0.6, "{} still sticks {ends:.1} m out of the {}", p.name, BAY_NAMES[k]);
        } }
    }
}
#[test] fn loose_pieces_near_a_mouth_are_drawn_in() {
    for k in 0..3 { for d in [6.0, 12.0, 20.0] {
        let mut g = fresh(0, 0);
        dead(&mut g);
        let i = plain(&g, k);
        let at = g.bays[k].pos + g.bays[k].dir * d + v(0.0, 3.0, 0.0);
        free(&mut g, i, at);
        let mut t = 0.0;
        while g.parts[i].alive && t < 40.0 { park(&mut g); g.step(); t += DT; }
        println!("{} from {d} m into the {}: {t:.1} s", g.parts[i].name, BAY_NAMES[k]);
        assert!(!g.parts[i].alive && g.paid > 0.0 && g.lost == 0.0, "{} was not drawn into the {}", g.parts[i].name, BAY_NAMES[k]);
    } }
}
#[test] fn the_pull_is_gentle_far_off_and_hard_close_up() {
    for size in [1.0, 3.0] { let b = BayBox { pos: ZERO, dir: v(1.0, 0.0, 0.0), size }; let d = |x: f32| b.draw(x * size); assert!(d(21.0) < 0.5 && d(15.0) < 1.0 && d(3.0) > 5.0 && d(22.0) == 0.0); }
    // a heavy piece takes longer than a light one
    let secs = |heavy: f32| { let mut g = fresh(0, 0); dead(&mut g); let i = plain(&g, 0); let at = g.bays[0].pos + g.bays[0].dir * 18.0; let b = free(&mut g, i, at); g.bodies[b].mass = heavy; let mut t = 0.0; while g.parts[i].alive && t < 60.0 { park(&mut g); g.step(); t += DT; } t };
    let (a, b) = (secs(80.0), secs(12000.0));
    println!("80 kg {a:.1} s, 12 t {b:.1} s");
    assert!(b > a * 1.2);
}
#[test] fn strays_from_another_bay_are_not_taken() {
    for k in 0..3 {
        let mut g = fresh(0, 0);
        dead(&mut g);
        let i = plain(&g, (k + 1) % 3);
        let at = g.bays[k].pos + g.bays[k].dir * 7.0;
        let b = free(&mut g, i, at);
        g.bodies[b].vel = g.bays[k].dir * -2.0;
        for _ in 0..1800 { park(&mut g); g.step(); }
        assert!(g.parts[i].alive && g.lost == 0.0 && g.slips.is_empty());
        assert!(g.bays[k].gap(g.bodies[b].pos) > 8.0, "it still hangs at the mouth");
    }
}
#[test] fn a_piece_thrown_at_the_wrong_bay_goes_in_and_costs() {
    let mut g = fresh(0, 4);
    dead(&mut g);
    let i = plain(&g, 1);
    let (p, d) = (g.bays[0].pos, g.bays[0].dir);
    let b = free(&mut g, i, p + d * 24.0);
    g.eye = p + d * 28.0;
    let c = g.bodies[b].pos;
    aim_at(&mut g, c);
    g.key(8, true);
    for _ in 0..20 { g.step(); }
    assert!(g.grab.is_some());
    g.key(12, true);
    assert_eq!(g.bodies[b].sent, Some(0));
    for _ in 0..900 { park(&mut g); g.step(); }
    assert!(!g.parts[i].alive && g.lost > 0.0 && g.paid == 0.0 && g.slips.iter().any(|s| s.name == "Sent parts to the wrong bay"));
}
#[test] fn work_at_the_ship_is_not_disturbed() {
    for s in 0..SHIPS.len() {
        let mut g = fresh(s, 0);
        for i in 0..g.parts.len() { let p = g.ppos(i); for b in &g.bays { assert!(b.gap(p) > b.reach(), "{}: {} is within reach of a bay", SHIPS[s].name, g.parts[i].name); } }
        assert!(g.bays.iter().all(|b| b.gap(g.eye) > b.tow_reach()), "{}: the shift starts in the pull", SHIPS[s].name);
        // a piece cut loose where it stands does not move, and nor does the ship
        dead(&mut g);
        let i = plain(&g, 0);
        let at = g.ppos(i);
        let b = free(&mut g, i, at);
        let keel = g.bodies[0].pos;
        g.bays_step();
        assert!(g.bodies[b].vel == ZERO && g.bodies[0].pos == keel && g.bodies[0].vel == ZERO);
        // everywhere a person works round the hull is free of the pull
        let r = &mut Rng(5);
        for _ in 0..400 { let i = (r.r(0.0, g.parts.len() as f32) as usize).min(g.parts.len() - 1); if g.loose(i) { continue; } let e = g.ppos(i) + r.dir() * r.r(1.0, 7.0); assert!(g.bays.iter().all(|b| b.gap(e) > b.tow_reach()), "{}: a spot 7 m from the hull is pulled on", SHIPS[s].name); }
    }
}
/// Fly at a mouth, or drift, in many ways; act 0.7 s after the warning by thrusting straight away; never be swallowed.
#[test] fn a_player_who_heeds_the_warning_always_gets_out() {
    let mut worst = 99.0f32;
    for lv in 0..5 { for k in 0..3 { for (speed, side) in [(0.0, 0.0), (2.0, 0.0), (5.0, 6.0), (7.0, 0.0), (14.0, 0.0), (14.0, 8.0)] { for push in [false, true] { for brake in [false, true] {
        let mut g = fresh(0, lv);
        dead(&mut g);
        let (p, d) = (g.bays[k].pos, g.bays[k].dir);
        g.eye = p + d * if speed == 0.0 { 13.0 } else { 40.0 } + v(0.0, side, 0.0);
        // clear the ship away so only the bay is in question
        for q in &mut g.parts { q.alive = false; }
        g.parts[0].alive = true;
        g.bodies[0].pos = v(0.0, -400.0, 0.0);
        g.vel = d * -speed;
        aim_at(&mut g, p + v(0.0, side, 0.0));
        let (mut told, mut t, mut near) = (None, 0.0, 99.0f32);
        while t < 40.0 {
            if g.pull.warn > 0.0 && told.is_none() { told = Some(t); }
            let act = told.is_some_and(|w| t > w + 0.7);
            g.key(0, push && !act); g.key(1, act && !brake); g.key(6, act && brake && g.vel.dot(d) < -0.8);
            if act && brake { let still = g.vel.dot(d) > -0.8; g.key(1, still); }
            g.step(); t += DT; near = near.min(g.bays[k].gap(g.eye));
            if act && g.bays[k].gap(g.eye) > 20.0 { break; }
        }
        assert!(told.is_some(), "no warning");
        assert!(g.suit == 100.0 && g.slips.is_empty() && g.bays[k].gap(g.eye) > 18.0, "thrusters {lv}, {speed} m/s, push {push}, brake {brake}, suit {}, {:?}, {:.1} m from the {} after {t:.1} s, closest {near:.1}", g.suit, g.slips.iter().map(|s| s.name).collect::<Vec<_>>(), g.bays[k].gap(g.eye), BAY_NAMES[k]);
        worst = worst.min(near);
    } } } } }
    println!("closest any of them came: {worst:.1} m");
}
#[test] fn going_in_hurts_and_throws_you_out() {
    let go = |suit: f32, lv: u8| { let mut g = fresh(0, lv); dead(&mut g); g.eye = g.bays[0].pos + g.bays[0].dir * 6.0; g.suit = suit; for _ in 0..420 { g.step(); } g };
    let g = go(100.0, 0);
    assert!(g.phase == Phase::Play && (g.suit - (100.0 - SWALLOW * g.armour())).abs() < 0.5, "suit {}", g.suit);
    assert!(g.slips.iter().any(|s| s.name == "Went into a bay" && s.count == 1));
    assert!(g.bays[0].gap(g.eye) > 6.0, "thrown only to {:.1} m", g.bays[0].gap(g.eye));
    let g = go(40.0, 0);
    assert!(g.phase == Phase::Done && g.towed.contains("Press") && g.score() == [0, 0, 0]);
}
#[test] fn the_steel_round_a_mouth_is_solid() {
    for k in 0..3 { for (from, to) in [(v(11.0, 0.0, 8.0), v(11.0, 0.0, -3.0)), (v(20.0, 0.0, -3.0), v(0.0, 0.0, -3.0)), (v(0.0, 0.0, -15.0), v(0.0, 0.0, 0.0))] {
        let mut g = fresh(0, 0);
        let b = &g.bays[k];
        let side = if b.dir.x != 0.0 { v(0.0, 0.0, 1.0) } else { v(1.0, 0.0, 0.0) };
        let w = |l: V3| b.pos + side * l.x + b.dir * l.z;
        let (e, d) = (w(from), (w(to) - w(from)).norm());
        g.eye = e; let mut worst = 9.0f32;
        for _ in 0..600 { g.vel = d * 5.0; g.step(); worst = worst.min(g.bays[k].solid(g.eye).0); }
        assert!(worst > 0.1, "bay {k}: {worst} into the steel");
        assert!(g.slips.is_empty());
    } }
}
/// Cut the ship off its clamps in one lump and send the lot to the bay that wants most of it: it must pay badly.
#[test] fn a_whole_ship_in_one_bay_never_pays() {
    for s in 0..SHIPS.len() { for k in 0..3 {
        let mut g = fresh(s, 4);
        dead(&mut g);
        let held: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].anchor).collect();
        for j in 0..g.joints.len() { if held.contains(&g.joints[j].a) || held.contains(&g.joints[j].b) { g.joints[j].alive = false; } }
        g.rebuild(0, ZERO);
        g.clock = 60.0;
        for b in 1..g.bodies.len() { if g.bodies[b].alive { g.bodies[b].pos = g.bays[k].pos; g.bodies[b].sent = Some(k); } }
        park(&mut g);
        g.step();
        g.finish("");
        let sc: u32 = g.score().iter().sum();
        println!("{} all to the {}: {}% paid, score {sc}", SHIPS[s].name, BAY_NAMES[k], g.pct());
        assert!(sc < 500 && g.pct() <= 55, "{} to the {}: {}%, {sc}", SHIPS[s].name, BAY_NAMES[k], g.pct());
    } }
}
#[test] fn a_tether_brings_a_piece_round_the_steel_and_in() {
    for from in [v(16.0, 0.0, 0.0), v(14.0, 0.0, -9.0), v(0.0, 0.0, -14.0)] {
        let mut g = fresh(0, 0);
        dead(&mut g);
        let i = plain(&g, 0);
        let at = g.bays[0].pos + v(from.z, from.y, from.x);
        free(&mut g, i, at);
        g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(0)));
        let mut t = 0.0;
        while g.parts[i].alive && t < 40.0 { park(&mut g); g.step(); t += DT; }
        println!("from {from:?}: {t:.1} s");
        assert!(!g.parts[i].alive, "stuck at {:?} from {:?}", g.bodies[g.parts[i].body].pos - g.bays[0].pos, from);
    }
}
#[test] fn nothing_is_left_behind_a_bay() {
    let mut g = fresh(0, 0);
    dead(&mut g);
    let i = plain(&g, 1);
    let at = g.bays[0].pos + v(-13.0, 2.0, 3.0);
    let b = free(&mut g, i, at);
    for _ in 0..2400 { park(&mut g); g.step(); }
    assert!(g.parts[i].alive && g.bays[0].place(g.bodies[b].pos).0 > 1.0, "still behind it at {:?}", g.bodies[b].pos - g.bays[0].pos);
}
/// Bigger ships will bring bigger bays. The rules must hold at any size.
fn grown(size: f32, lv: u8) -> Game { let mut g = fresh(0, lv); dead(&mut g); let r = places(6.0, 5.0, v(0.0, 0.0, 10.0), 45.0 * size, 1.0); assert!((r[0].size - size).abs() < 0.01); g.bays = r; g }
#[test] fn a_bay_three_times_the_size_works_the_same_way() {
    for k in 0..3 {
        let mut g = grown(3.0, 0);
        assert!(g.bays[k].mouth() > 28.0 && g.bays[k].gap(ZERO) > g.bays[k].reach());
        let i = plain(&g, k);
        let at = g.bays[k].pos + g.bays[k].dir * 45.0 + v(0.0, 20.0, 0.0);
        free(&mut g, i, at);
        let mut t = 0.0;
        while g.parts[i].alive && t < 60.0 { park(&mut g); g.step(); t += DT; }
        println!("45 m from a big {}: {t:.1} s", BAY_NAMES[k]);
        assert!(!g.parts[i].alive);
        // and a player who heeds the warning still gets out
        for speed in [0.0, 7.0] {
            let mut g = grown(3.0, 0);
            let d = g.bays[k].dir;
            (g.eye, g.vel) = (g.bays[k].pos + d * 34.0, d * -speed);
            let p = g.bays[k].pos;
            aim_at(&mut g, p);
            let (mut told, mut t) = (None, 0.0);
            while t < 60.0 && !(told.is_some() && g.vel.dot(d) > 3.0) { if g.pull.warn > 0.0 && told.is_none() { told = Some(t); } let act = told.is_some_and(|w| t > w + 0.7); g.key(1, act); g.step(); t += DT; }
            assert!(told.is_some() && g.suit == 100.0 && g.vel.dot(d) > 3.0, "{speed} m/s at a big {}", BAY_NAMES[k]);
        }
    }
}
/// When a ship is down to its last loose pieces the bays reel them in. While anything is still joined to the yard, or much is left, they wait.
#[test] fn the_bays_reel_in_the_last_few_pieces() {
    let mut g = fresh(0, 0);
    g.eye = v(0.0, 60.0, 0.0);
    while let Some(k) = (0..g.joints.len()).find(|&k| g.joints[k].alive) { g.cut_joint(k); }
    let many = g.parts.len() / 12;
    for _ in 0..10 { g.eye = v(0.0, 60.0, 0.0); g.step(); }
    assert!(g.tethers.is_empty(), "a whole ship in pieces is still the player's to send");
    for i in 0..g.parts.len() - many { g.parts[i].alive = false; }
    assert!(wait(&mut g, 60.0, |g| g.phase == Phase::Done), "{} pieces never came in", g.parts.iter().filter(|p| p.alive).count());
    assert!(g.lost < 0.5 && g.slips.is_empty());
}

/// Of the last pieces, one that could still do harm waits for the player: nothing sends it in. Made safe, it comes by itself.
#[test] fn the_bays_leave_the_last_dangerous_pieces_alone() {
    // one part of this ship, floating alone
    let alone = |s: usize, pick: &dyn Fn(&Game, usize) -> bool| {
        let mut g = fresh(s, 0);
        let i = (0..g.parts.len()).find(|&i| g.parts[i].alive && pick(&g, i)).expect("no such part");
        for k in 0..g.joints.len() { g.joints[k].alive = false; }
        for n in 0..g.parts.len() { if n != i { g.parts[n].alive = false; } }
        g.mag.holds.clear();
        let at = g.ppos(i);
        g.rebuild(g.parts[i].body, at);
        assert!(g.loose(i));
        (g, i)
    };
    let sent = |g: &mut Game| { let mut any = false; for _ in 0..30 { g.eye = v(0.0, 60.0, 0.0); g.vel = ZERO; g.step(); any |= !g.tethers.is_empty(); } any };
    type Fix = fn(&mut Game, usize);
    let cases: [(&str, usize, fn(&Game, usize) -> bool, Fix, Fix); 5] = [
        ("wet pipe", SHADE, |g, i| g.parts[i].role == Role::ColdLine, |g, i| g.parts[i].content = 1.0, |g, i| g.parts[i].content = 0.0),
        ("charge", COURTESY, |g, i| g.parts[i].role == Role::Charge, |_, _| {}, |g, i| { g.parts[i].role = Role::Plain; }),
        ("full crucible", UNRUNG, |g, i| g.melt_in(i).is_some(), |_, _| {}, |g, i| { let k = g.melt_in(i).unwrap(); g.melts[k].set = 1.0; }),
        ("open magnet", HARROW, |g, i| g.parts[i].role == Role::Magnet && g.parts[i].content > 0.0, |_, _| {}, |g, i| g.parts[i].content = 0.0),
        ("bare hot source", ALMANAC, |g, i| ship_wrecker::hot::heat(&g.parts[i]) > 0.0, |_, _| {}, |g, i| g.parts[i].param[3] = 0.0),
    ];
    // a full bottle and a running machine never get that far: they are wrecked as they come loose
    for pick in [|g: &Game, i: usize| g.parts[i].role == Role::Bottle, |g: &Game, i: usize| g.machines[0].plan.movers.contains(&i)] {
        let (mut g, _) = alone(AVALANCHE, &pick);
        assert_eq!(g.lost, 0.0);
        g.step();
        assert!(g.lost > 0.0 && g.pressure(0) == 0.0);
    }
    for (what, s, pick, arm, calm) in cases {
        let (mut g, i) = alone(s, &pick);
        arm(&mut g, i);
        let took = sent(&mut g);
        assert!(!took, "the bays took a {what} (contents {}, lost {})", g.parts[i].content, g.lost);
        assert!(g.parts[i].alive, "the {what} did not last");
        calm(&mut g, i);
        assert!(sent(&mut g), "a safe {what} is not reeled in");
    }
}
