//! Ordinary Rain: the way to the breaker, and what the air left in the drum does to it.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*};

const RAIN: usize = 5;
fn named(g: &Game, n: &str) -> usize { (0..g.parts.len()).find(|&i| g.parts[i].name == n).unwrap_or_else(|| panic!("no {n}")) }
fn coils(g: &Game) -> Vec<usize> { roles(g, Role::Coil) }
fn reach(g: &Game, i: usize) -> f32 { 3.0 + g.parts[i].radius * 0.6 }

/// Arcs in the rules pass through steel, so the ship must be built so that nobody is hurt by a coil they cannot see.
#[test] fn no_arc_reaches_someone_who_cannot_see_a_coil() {
    let g = fresh(RAIN, 0);
    let (mut inside, mut hidden) = (0, vec![]);
    for c in coils(&g) {
        let at = g.ppos(c);
        let mut r = Rng(11 + c as u32);
        for _ in 0..40000 {
            let e = at + r.dir() * (reach(&g, c) * r.f().powf(0.33));
            if sdf(&g, e) < 0.42 { continue; }
            inside += 1;
            let sees = coils(&g).into_iter().any(|k| (0..24).any(|n| {
                // any visible patch of the coil will do
                let q = g.world(k, v([-0.27, 0.0, 0.27][n % 3], [-0.27, 0.27][n / 3 % 2], [-0.4, -0.15, 0.15, 0.4][n / 6]));
                let h = g.cast(e, (q - e).norm(), 12.0, false);
                h.part == Some(k)
            }));
            let home = g.room_at(at);
            if g.room_at(e) != home || !sees { hidden.push((g.room_at(e), e)); }
        }
    }
    assert!(inside > 5000, "only {inside} spots to stand");
    assert!(hidden.len() * 200 < inside && hidden.iter().all(|h| matches!(h.0, Some(1 | 3))), "{} of {inside} spots are arced blind, such as {:?}", hidden.len(), &hidden[..hidden.len().min(4)]);
}
/// The far hatch is out of reach from every spot that is safe from the arcs.
#[test] fn the_far_hatch_cannot_be_opened_from_safety() {
    let mut g = fresh(RAIN, 0);
    let (near, far) = (named(&g, "Drum hatch"), named(&g, "Pump room hatch"));
    g.parts[near].on = true;
    for _ in 0..60 { g.eye = v(0.0, 60.0, 0.0); g.vel = ZERO; g.step(); }
    let mut r = Rng(5);
    for _ in 0..20000 {
        let e = v(r.r(-2.0, 2.0), r.r(-2.0, 1.2), r.r(-16.0, -10.5));
        if sdf(&g, e) < 0.42 || coils(&g).iter().any(|&c| (g.ppos(c) - e).len() < reach(&g, c)) { continue; }
        let t = g.ppos(far) + v(r.r(-0.6, 0.6), r.r(-0.9, 0.9), 0.0);
        let h = g.cast(e, (t - e).norm(), 6.0, false);
        assert!(h.part != Some(far), "opened from {e:?}, {:.2} m", h.t);
    }
}
/// How long the pump room's air pushes back at someone in the drum behind the hatch, and how hard in all.
fn blow(emptied: bool) -> f32 {
    let mut g = fresh(RAIN, 0);
    let far = named(&g, "Pump room hatch");
    for i in coils(&g) { g.parts[i].role = Role::Plain; }
    if emptied { g.rooms[1].p = 0.0; }
    g.parts[far].on = true;
    let e = v(0.0, 0.0, g.ppos(far).z - 1.9);
    let mut push = 0.0;
    for _ in 0..240 { g.eye = e; g.vel = ZERO; g.step(); push += (-g.vel.z).max(0.0); }
    push
}
#[test] fn an_empty_drum_is_blown_into_harder() {
    let (kept, emptied) = (blow(false), blow(true));
    println!("pushed back by {kept:.1} m/s with the air kept, {emptied:.1} m/s without");
    assert!(kept > 1.0 && emptied > kept * 1.6);
}
#[test] fn the_only_way_in_is_the_cab() {
    let g = fresh(RAIN, 0);
    let out: Vec<_> = roles(&g, Role::Door).into_iter().filter(|&i| g.parts[i].rooms.contains(&NOROOM)).map(|i| g.parts[i].name).collect();
    assert_eq!(out, ["Cab door"]);
    for r in 0..4 { assert!(g.valve_inside(r), "room {r} can be vented from outside"); }
    assert!(!g.valve_inside(4), "the boiler's valve is on top of it");
}
/// The skill in the second half: a few cuts free a whole third of a drum, and the Press takes it.
#[test] fn whole_drum_thirds_go_to_the_press() {
    for s in [-1.0f32, 1.0] {
        let mut g = fresh(RAIN, 4);
        make_safe(&mut g);
        let own = |g: &Game, i: usize| { let p = &g.parts[i]; matches!(p.name, "Bent plate" | "Drum end" | "Ring frame") && p.pos.x * s > 2.0 && (p.pos.z + 9.1).abs() < 3.2 };
        let set: Vec<usize> = (0..g.parts.len()).filter(|&i| own(&g, i)).collect();
        assert_eq!(set.len(), 6);
        let cuts: Vec<usize> = (0..g.joints.len()).filter(|&k| own(&g, g.joints[k].a) != own(&g, g.joints[k].b)).collect();
        println!("{} cuts free {} parts", cuts.len(), set.len());
        assert!(cuts.len() < 12);
        // the strap over it has to go first, as it would for a player
        for i in (0..g.parts.len()).filter(|&i| g.parts[i].name == "Drum strap").collect::<Vec<_>>() { for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i) { g.cut_joint(k); } } g.drop_part(i); }
        for k in cuts { if g.joints[k].alive { g.cut_joint(k); } }
        let b = g.parts[set[0]].body;
        assert!(g.loose(set[0]) && set.iter().all(|&i| g.parts[i].body == b));
        // no help: tethered where it was cut
        let run = |g: &mut Game, secs: f32| for _ in 0..(secs * 60.0) as usize { g.eye = v(0.0, 80.0, 0.0); g.vel = ZERO; g.step(); };
        g.tethers.push(Tether::new(End::Part(set[0], ZERO), End::Bay(0)));
        for _ in 0..60 { run(&mut g, 1.0); if !g.parts[set[0]].alive { break; } }
        assert!(set.iter().all(|&i| !g.parts[i].alive), "side {s}: still at {:?}", g.bodies[b].pos);
    }
}

/// Two circuits: opening the pump room's breaker leaves the second drum live, and the other way round.
#[test] fn each_drum_has_its_own_breaker() {
    for (off, still) in [("Breaker", 3), ("Heater breaker", 1)] {
        let mut g = fresh(RAIN, 0);
        let i = named(&g, off);
        g.parts[i].on = false;
        g.nets();
        for _ in 0..60 * 16 { g.eye = v(0.0, 80.0, 0.0); g.vel = ZERO; g.step(); }
        for c in coils(&g) { let live = g.room_at(g.ppos(c)) == Some(still); assert_eq!(g.powered(c), live); assert_eq!(g.charge(c) > 0.05, live); }
    }
}
/// The second breaker is behind a closed wall: nobody forward of it can press it, in the pump room or in the drum.
/// With the back plate gone it can be pressed from the stern, well clear of the arcs.
#[test] fn the_second_breaker_is_reached_from_the_stern() {
    let g = fresh(RAIN, 0);
    let (b, wall, mut r) = (named(&g, "Heater breaker"), named(&g, "Baffle"), Rng(9));
    let z2 = g.rooms[3].mid().z;
    assert!((g.ppos(wall).z - z2).abs() > 5.0, "the first baffle comes first");
    let press = |g: &Game, e: V3, r: &mut Rng| { let t = g.ppos(b) + v(r.r(-0.4, 0.4), r.r(-0.5, 0.5), 0.1); (t - e).len() < 6.0 && g.cast(e, (t - e).norm(), 6.0, false).part == Some(b) };
    for i in 0..40000 {
        let e = if i % 2 == 0 { v(r.r(-2.2, 2.2), r.r(-1.8, 1.2), r.r(-5.2, -0.6)) } else { v(r.r(-4.6, 4.6), r.r(-2.6, 2.6), r.r(z2 - 2.8, z2 - 0.4)) };
        if sdf(&g, e) < 0.42 { continue; }
        assert!(!press(&g, e, &mut r), "pressed from {e:?}");
    }
    let mut g = g;
    let back = (0..g.parts.len()).filter(|&i| g.parts[i].name == "Drum plate").max_by(|&p, &q| g.ppos(p).z.total_cmp(&g.ppos(q).z)).unwrap();
    g.parts[back].alive = false;
    let coil = coils(&g).into_iter().find(|&c| g.room_at(g.ppos(c)) == Some(3)).unwrap();
    let e = g.ppos(b) + Z * 4.4;
    assert!((0..60).any(|_| press(&g, e, &mut r)) && (e - g.ppos(coil)).len() > 4.5, "not from the stern either");
}
/// No clamp may burst a room without a warning first: cut every seam that shows no pressure and nothing bursts.
#[test] fn no_seam_bursts_a_room_unannounced() {
    {
        let mut g = fresh(RAIN, 0);
        g.eye = v(0.0, 80.0, 0.0);
        let tank = named(&g, "Boiler");
        assert!((0..g.joints.len()).filter(|&k| g.joints[k].a == tank || g.joints[k].b == tank).all(|k| g.seam_kpa(k) > 100.0), "a boiler clamp gives no warning");
        for k in 0..g.joints.len() {
            if g.joints[k].alive && g.seam_kpa(k) < 2.0 { let name = format!("{} / {}", g.parts[g.joints[k].a].name, g.parts[g.joints[k].b].name); g.cut_joint(k); assert!(!g.ev.iter().any(|e| e.name == "burst" && e.m > 0.25), "{name}"); }
        }
    }
}
/// Each drum says for itself when it is safe: the second one being live must not hide that the first has drained.
#[test] fn each_drum_says_when_it_is_safe() {
    let mut g = fresh(RAIN, 0);
    let mut said = vec![];
    for (off, want) in [("Breaker", "Coils in the first drum drained. Safe to cut."), ("Heater breaker", "Coils drained. Safe to cut.")] {
        let i = named(&g, off);
        g.parts[i].on = false;
        g.nets();
        g.msgs.clear();
        for _ in 0..60 * 15 { g.eye = v(0.0, 80.0, 0.0); g.vel = ZERO; g.step(); for m in &g.msgs { if m.0.contains("drained") { said.push(m.0.clone()); } } g.msgs.clear(); }
        assert_eq!(said, [want]);
        said.clear();
    }
}

/// Straps are under load and spring along the ship, off their latch, never sideways.
#[test] fn straps_spring_the_way_they_slide() {
    let g = fresh(RAIN, 0);
    let all: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].name == "Drum strap").collect();
    assert!(all.len() >= 8 && all.iter().all(|&i| g.parts[i].load), "a strap is not under load");
    for i in all {
        let mut g = fresh(RAIN, 0);
        for r in &mut g.rooms { r.p = 0.0; }
        g.eye = v(0.0, 80.0, 0.0);
        for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i) { g.cut_joint(k); } }
        g.vel = ZERO; g.step();
        let u = g.bodies[g.parts[i].body].vel;
        assert!(u.len() > 0.8 && u.norm().dot(g.parts[i].slide.norm()) > 0.95, "{i} left at {u:?}");
    }
}
/// The drums are eight-sided, and so is the air in them: a corner of the box round a drum is outside.
#[test] fn the_corner_of_a_drum_is_outside() {
    let g = fresh(RAIN, 0);
    for r in [1usize, 3] { let (lo, hi) = (g.rooms[r].lo, g.rooms[r].hi); assert!(g.rooms[r].has((lo + hi) * 0.5) && !g.rooms[r].has(v(0.0, hi.y - 0.05, hi.z - 0.05)), "{}", g.rooms[r].name); }
}
/// Each ice block hangs on two welds, and cracks when one is cut.
#[test] fn ice_hangs_on_two_welds_and_cracks() {
    let mut g = fresh(RAIN, 0);
    for i in (0..g.parts.len()).filter(|&i| g.parts[i].name == "Ice block").collect::<Vec<_>>() {
        let ks: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].a == i || g.joints[k].b == i).collect();
        assert_eq!(ks.len(), 2);
        g.ev.clear();
        g.cut_joint(ks[0]);
        assert!(g.ev.iter().any(|e| e.name == "clank" && e.k == Mat::Glass as u8));
    }
}
/// Opening the first breaker says the second drum is still live, and coil warnings reach only those near a live coil.
#[test] fn the_second_supply_is_announced_and_warnings_stay_local() {
    let mut g = fresh(RAIN, 0);
    let (d1, d2) = (g.rooms[1].mid(), g.rooms[3].mid());
    let near = |g: &mut Game, p: V3| { g.eye = p; g.near_coil() };
    assert!(near(&mut g, d1) && near(&mut g, d2), "no warning beside a live coil");
    assert!(!near(&mut g, v(0.0, 40.0, 0.0)), "a warning far outside");
    let first = (0..g.parts.len()).find(|&i| g.parts[i].role == Role::Breaker && g.parts[i].name != "Heater breaker").unwrap();
    let e = g.ppos(first);
    let from = (0..4000).map(|i| { let mut r = Rng(i + 1); e + v(r.r(-3.0, 0.0), r.r(-1.0, 1.0), r.r(-1.5, 1.5)) }).find(|&p| sdf(&g, p) > 0.42 && g.cast(p, (e - p).norm(), 6.0, false).part == Some(first)).expect("a place to press it from");
    g.eye = from;
    let d = (e - from).norm();
    g.vel = ZERO; g.view = ship_wrecker::math::QI; g.look(d.x.atan2(-d.z), -d.y.asin());
    g.step(); g.msgs.clear();
    assert!(g.usable().is_some_and(|u| u.0 == first), "the breaker is not under the crosshair");
    g.key(13, true); g.step(); g.key(13, false);
    assert!(g.msgs.iter().any(|m| m.0.contains("second drum") && m.0.contains("still live")), "{:?}", g.msgs);
    assert!(!near(&mut g, d1) && near(&mut g, d2), "drum 1 is dead, drum 2 is not");
}
