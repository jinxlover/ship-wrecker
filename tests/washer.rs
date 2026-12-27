//! The Carbolic Sunday's own hazards: two runs of acid, the dead ends air does not reach, and the air that clears the pipes.
mod common;
use common::*;
use ship_wrecker::{acid::*, math::*, ships::*, sim::*};

const S: usize = 6;
fn washer() -> Game { fresh(S, 2) }
fn blow(g: &mut Game) { for i in roles(g, Role::Lever) { use_part(g, i); assert!(wait(g, 14.0, |g| g.acid.blow == [None; 2]), "the blow never ended"); } }
fn traps(g: &Game) -> Vec<usize> { (0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; j.alive && j.line == Line::Acid && [j.a, j.b].iter().any(|&i| g.parts[i].role == Role::Trap) }).collect() }

#[test] fn it_is_the_ship_these_tests_think_it_is() { assert_eq!(SHIPS[S].name, "Carbolic Sunday"); assert_eq!(washer().rooms[0].name, "pump room", "the levers use the first room's air"); }
/// Both levers clear their own run and no other, and there is air for exactly two blows.
#[test] fn two_levers_two_runs_one_room_of_air() {
    let mut g = washer();
    let l = roles(&g, Role::Lever);
    assert_eq!(l.len(), 2);
    let full = [g.wet_pipes(0), g.wet_pipes(1)];
    assert!(full[0] >= 10 && full[1] >= 3, "{full:?}");
    use_part(&mut g, l[0]);
    assert!(wait(&mut g, 14.0, |g| g.acid.blow == [None; 2]));
    assert_eq!([g.wet_pipes(0), g.wet_pipes(1)], [0, full[1]], "the tank side lever clears the feed alone");
    use_part(&mut g, l[1]);
    assert!(wait(&mut g, 14.0, |g| g.acid.blow == [None; 2]));
    assert_eq!([g.wet_pipes(0), g.wet_pipes(1)], [0, 0]);
    assert!(g.rooms[0].p < BLOW && g.rooms[0].p > 0.2, "{}", g.rooms[0].p);
    assert_eq!(g.dead_legs(), 13, "four spray heads and nine dead legs keep theirs");
    assert!(g.slips.is_empty(), "{:?}", g.slips.iter().map(|s| s.name).collect::<Vec<_>>());
}
/// Venting first is a mistake a player can put right.
#[test] fn the_flask_gives_the_air_back() {
    let mut g = washer();
    let v = roles(&g, Role::AirValve).into_iter().find(|&i| g.parts[i].rooms[0] == 0).unwrap();
    use_part(&mut g, v);
    assert!(wait(&mut g, 14.0, |g| g.rooms[0].p < 0.02));
    let f = roles(&g, Role::Flask)[0];
    use_part(&mut g, f);
    blow(&mut g);
    assert_eq!((g.wet_pipes(0), g.wet_pipes(1)), (0, 0));
}
/// Every slot on a dead end points at something, so there is always a choice to make about it.
#[test] fn every_dead_end_points_at_something() {
    let g = washer();
    let mut hit = std::collections::BTreeSet::new();
    for k in traps(&g) { let (i, far) = g.lands(k).unwrap_or_else(|| panic!("slot {k} points at nothing")); assert!(far > 0.4, "{} is {far:.1} m off", g.parts[i].name); hit.insert(g.parts[i].name); }
    assert!(hit.len() >= 6, "they point at too few kinds of thing: {hit:?}");
}
/// Opening one dead end with its target in the way costs the target. With the target gone it does not.
#[test] fn clearing_the_way_first_saves_the_part() {
    for clear in [false, true] {
        let mut g = washer();
        blow(&mut g);
        for r in &mut g.rooms { r.p = 0.0; }
        let k = traps(&g).into_iter().find(|&k| g.lands(k).is_some_and(|(i, _)| g.parts[i].name == "Splash window")).expect("nothing points at the window");
        let w = g.lands(k).unwrap().0;
        if clear { for j in 0..g.joints.len() { if g.joints[j].alive && (g.joints[j].a == w || g.joints[j].b == w) { g.cut_joint(j); } } let b = g.parts[w].body; g.bodies[b].pos = v(0.0, 60.0, 0.0); }
        let was = g.parts[w].value;
        g.eye = v(0.0, 40.0, 0.0);
        g.cut_joint(k);
        settle(&mut g);
        assert_eq!(g.parts[w].value > was * 0.999, clear, "window worth {} of {was}", g.parts[w].value);
    }
}
/// Acid on the pump room's wall lets its air out, and its air is what the levers need.
#[test] fn acid_on_the_wall_costs_the_air() {
    let mut g = washer();
    let k = traps(&g).into_iter().find(|&k| g.lands(k).is_some_and(|(i, _)| g.parts[i].name == "Side plate" && g.parts[i].rooms[0] == 0)).expect("nothing points at the pump room wall");
    g.eye = v(0.0, 40.0, 0.0);
    g.cut_joint(k);
    settle(&mut g);
    let _ = wait(&mut g, 20.0, |_| false);
    assert!(g.rooms[0].p < BLOW, "the room still holds {}", g.rooms[0].p);
}
/// The acid starts at the slot, even when the piece just cut free is the one that was holding it.
#[test] fn acid_starts_at_the_slot() {
    let n = traps(&washer()).len();
    for x in 0..n {
        let mut g = washer();
        let k = traps(&g)[x];
        let (at, d) = g.slot(k);
        g.acid.beads.clear();
        g.eye = v(0.0, 40.0, 0.0);
        g.cut_joint(k);
        g.step();
        let b = g.acid.beads.first().expect("no acid came out");
        assert!((g.bead_pos(b) - at).len() < 0.3 && b.v.norm().dot(d) > 0.99, "slot {k}: {:?} from {at:?}", g.bead_pos(b));
    }
}
