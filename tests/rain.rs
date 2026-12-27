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
            if g.room_at(e) != Some(1) || !sees { hidden.push((g.room_at(e), e)); }
        }
    }
    assert!(inside > 5000, "only {inside} spots to stand");
    assert!(hidden.len() * 200 < inside && hidden.iter().all(|h| h.0 == Some(1)), "{} of {inside} spots are arced blind, such as {:?}", hidden.len(), &hidden[..hidden.len().min(4)]);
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
#[test] fn air_left_in_the_drum_softens_the_blow() {
    let (kept, emptied) = (blow(false), blow(true));
    println!("pushed back by {kept:.1} m/s with the air kept, {emptied:.1} m/s without");
    assert!(kept > 1.0 && emptied > kept * 1.6);
}
#[test] fn the_only_way_in_is_the_cab() {
    let g = fresh(RAIN, 0);
    let out: Vec<_> = roles(&g, Role::Door).into_iter().filter(|&i| g.parts[i].rooms.contains(&NOROOM)).map(|i| g.parts[i].name).collect();
    assert_eq!(out, ["Cab door"]);
    let v = roles(&g, Role::AirValve).into_iter().find(|&i| g.parts[i].rooms[0] == 2).unwrap();
    assert_eq!(g.room_at(g.ppos(v)), Some(2), "the pump room's valve is inside it");
}
/// The skill in the second half: a few cuts free a whole third of a drum, and the Press takes it.
/// The left one flies straight in. The right one has to be hauled clear of the baffle before it is tethered.
#[test] fn whole_drum_thirds_go_to_the_press() {
    for s in [-1.0f32, 1.0] {
        let mut g = fresh(RAIN, 2);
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
        let run = |g: &mut Game, secs: f32| for _ in 0..(secs * 60.0) as usize { g.eye = v(0.0, 80.0, 0.0); g.vel = ZERO; g.step(); };
        if s > 0.0 { for _ in 0..240 { g.bodies[b].vel = v(1.8, 1.2, 0.0); run(&mut g, DT); } }
        g.tethers.push(Tether::new(End::Part(set[0], ZERO), End::Bay(0)));
        for _ in 0..60 { run(&mut g, 1.0); if !g.parts[set[0]].alive { break; } }
        assert!(set.iter().all(|&i| !g.parts[i].alive), "side {s}: still at {:?}", g.bodies[b].pos);
    }
}
