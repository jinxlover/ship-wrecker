//! Penny Cork: boats on cocked springs, spring feet inside rooms that hold air, and one room with no valve.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*, *};

const BEAM: &str = "Stood in front of a loaded beam";
fn springs(g: &Game) -> Vec<usize> { (0..g.parts.len()).filter(|&i| g.parts[i].name == "Launch spring").collect() }
fn seams(g: &Game, i: usize) -> Vec<usize> { (0..g.joints.len()).filter(|&k| g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i)).collect() }
fn other(g: &Game, k: usize, i: usize) -> usize { if g.joints[k].a == i { g.joints[k].b } else { g.joints[k].a } }
/// The seam on the post, and what the head pushes on.
fn foot_and_head(g: &Game, i: usize) -> (usize, usize) {
    let ks = seams(g, i);
    let foot = *ks.iter().find(|&&k| g.parts[other(g, k, i)].name == "Spring post").expect("a spring has a foot on a post");
    (foot, other(g, *ks.iter().find(|&&k| k != foot).expect("a spring has a head"), i))
}
fn slips(g: &Game, name: &str) -> u32 { g.slips.iter().filter(|s| s.name == name).map(|s| s.count).sum() }
fn empty(g: &mut Game) { for r in &mut g.rooms { r.p = 0.0; } }
fn park(g: &mut Game) { g.eye = v(0.0, 70.0, 0.0); g.vel = ZERO; }

#[test] fn spring_feet_can_only_be_cut_from_inside_their_own_room() {
    let g = fresh(5, 0);
    for i in springs(&g) {
        let (foot, _) = foot_and_head(&g, i);
        let room = &g.rooms[g.parts[i].rooms[0] as usize];
        let (mut r, mut inside, mut tried) = (Rng(11), 0, 0);
        let j = &g.joints[foot];
        for _ in 0..60000 {
            // anywhere on the seam, not only its middle
            let h = j.half + v(0.05, 0.05, 0.05);
            let t = g.jpos(foot) + j.rot.rot(v(r.r(-h.x, h.x), r.r(-h.y, h.y), r.r(-h.z, h.z)));
            let d = r.dir();
            let e = t + d * r.r(0.6, 7.0);
            if sdf(&g, e) < 0.3 { continue; }
            tried += 1;
            if g.cast(e, -d, 20.0, false).hit != Hit::Joint(foot) { continue; }
            assert!(room.has(e), "the foot in the {} can be shot from {e:?}", room.name);
            inside += 1;
        }
        assert!(tried > 5000 && inside > 20, "the foot in the {} cannot be shot from inside either: {inside} of {tried}", room.name);
    }
}
#[test] fn cutting_the_foot_last_throws_the_boat_clear_with_its_spring() {
    let (mut boats, mut bare) = (0, 0);
    for n in 0..4 {
        let mut g = fresh(5, 0);
        empty(&mut g);
        park(&mut g);
        let i = springs(&g)[n];
        let (foot, head) = foot_and_head(&g, i);
        for k in seams(&g, head) { if other(&g, k, head) != i { g.cut_joint(k); } }
        assert!(!g.loose(head) && !g.loose(i), "it left before its foot was cut");
        g.cut_joint(foot);
        let out = v(g.ppos(i).x, 0.0, 0.0).norm();
        assert!(g.loose(i) && g.parts[i].body == g.parts[head].body && !g.parts[i].load, "they leave together");
        let set = g.parts.iter().filter(|p| p.alive && p.body == g.parts[i].body).count();
        let b = g.parts[i].body;
        assert!(set <= 4 && g.bodies[b].vel.dot(out) > 0.89, "{} leaves at {:?} with {set} parts", g.parts[head].name, g.bodies[b].vel);
        assert!(g.parts.iter().filter(|p| p.alive && p.body == b).all(|p| p.bay == Bay::Workshop), "it can go home whole");
        let from = g.ppos(head);
        for _ in 0..180 { park(&mut g); g.step(); }
        assert!((g.ppos(head) - from).dot(out) > 1.6, "{} is stuck: moved {:?}", g.parts[head].name, g.ppos(head) - from);
        if g.parts[head].name == "Rescue boat" { boats += 1; } else { bare += 1; }
    }
    assert_eq!((boats, bare), (3, 1));
}
/// Walls, floors and engines can all go first. No spring loses its load on the way.
#[test] fn springs_stay_cocked_until_they_are_let_go() {
    let mut g = fresh(5, 0);
    empty(&mut g);
    park(&mut g);
    let keep: Vec<usize> = springs(&g).into_iter().flat_map(|i| { let (foot, _) = foot_and_head(&g, i); let post = other(&g, foot, i); [seams(&g, i), seams(&g, post)].concat() }).collect();
    for k in 0..g.joints.len() { if g.joints[k].alive && !keep.contains(&k) { g.cut_joint(k); } }
    for i in springs(&g) {
        assert!(g.parts[i].load && !g.loose(i), "a spring went slack without a word");
        let (foot, _) = foot_and_head(&g, i);
        g.cut_joint(foot);
        assert!(!g.parts[i].load && g.bodies[g.parts[i].body].vel.len() > 0.89, "it did not jump");
    }
}
#[test] fn the_boat_hits_whoever_floats_in_its_way() {
    for n in 0..4 { for (off, hurt) in [(v(3.2, 0.0, 0.0), true), (v(0.5, 0.0, 3.0), false), (v(0.5, 3.0, 0.0), false), (v(-2.0, 0.0, 0.0), false)] {
        let mut g = fresh(5, 0);
        empty(&mut g);
        let i = springs(&g)[n];
        let (foot, head) = foot_and_head(&g, i);
        for k in seams(&g, head) { if other(&g, k, head) != i { g.cut_joint(k); } }
        let at = g.ppos(i);
        g.eye = at + v(off.x * at.x.signum(), off.y, off.z);
        g.cut_joint(foot);
        assert_eq!(slips(&g, BEAM) > 0, hurt, "spring {n}, {off:?}");
    } }
}
#[test] fn letting_a_spring_go_in_a_full_room_bursts_it() {
    for n in 0..4 {
        let mut g = fresh(5, 0);
        park(&mut g);
        let i = springs(&g)[n];
        for k in seams(&g, i) { g.cut_joint(k); }
        assert_eq!(slips(&g, "Burst a pressurised room"), 1);
    }
}
#[test] fn the_cab_has_no_valve_but_two_ways_to_empty() {
    let full = fresh(5, 0);
    let cab = full.rooms.iter().position(|r| r.name == "cab").unwrap();
    assert!(!roles(&full, Role::AirValve).iter().any(|&i| full.parts[i].rooms[0] == cab as u8));
    // the hall valve alone does nothing for it
    let mut g = fresh(5, 0);
    let k = roles(&g, Role::AirValve)[0];
    use_part(&mut g, k);
    for _ in 0..900 { park(&mut g); g.step(); }
    assert!(g.rooms[1 - cab].p == 0.0 && g.rooms[cab].p > 0.99);
    // through the door, once there is a hole in the hall
    let plate = g.parts.iter().position(|p| p.name == "Blank plate").unwrap();
    for k in seams(&g, plate) { g.cut_joint(k); }
    let d = roles(&g, Role::Door)[0];
    use_part(&mut g, d);
    for _ in 0..360 { park(&mut g); g.step(); }
    assert!(g.rooms[cab].p < 0.05 && g.slips.is_empty() && g.suit > 99.0, "{}", g.rooms[cab].p);
    // or at one weld, in about the time written on the wall
    let mut g = full;
    let k = bleed_seams(&g).iter().copied().find(|&k| g.parts[g.joints[k].a].rooms[0] == cab as u8).unwrap();
    g.cut_joint(k);
    let mut t = 0.0;
    while g.rooms[cab].p > 0.06 { park(&mut g); g.step(); t += DT; assert!(t < 60.0); }
    assert!((15.0..25.0).contains(&t) && g.slips.is_empty(), "bled in {t:.0} s");
}
#[test] fn a_save_from_before_this_ship_loads_and_keeps_everything() {
    let (main, more) = ("9000,4,3,2,1,0,4,95,80,70,60,55", "1,7,12000,1,3,7,0,2,5,900,850,800,720,699,31");
    let mut g = Game::new();
    apply_save(&mut g, main);
    apply_ext(&mut g, more);
    assert_eq!((save_text(&g).as_str(), save_ext(&g).as_str()), (main, more), "an untouched save goes back byte for byte");
    assert!((0..5).all(|i| g.unlocked(i)) && !g.unlocked(5), "699 on the liner does not open it");
    // a score that was already good enough opens it
    apply_ext(&mut g, "1,7,12000,1,3,7,0,2,5,900,850,800,720,700,31");
    assert!(g.unlocked(5));
    // and what is done on it survives a round trip
    (g.save.ext.score[5], g.save.ext.orders[5], g.save.best[5]) = (912, 7, 98);
    let (a, b) = (save_text(&g), save_ext(&g));
    assert_eq!(a.split(',').count(), 12, "old builds still read the main save");
    let mut h = Game::new();
    apply_save(&mut h, &a);
    apply_ext(&mut h, &b);
    assert_eq!((h.save.ext, h.save.best, h.unlocked(5)), (g.save.ext, g.save.best, true));
}
