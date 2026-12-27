//! The Carbolic Sunday's own hazards: two runs of acid, the dead ends air does not reach, and the air that clears the pipes.
mod common;
use common::*;
use ship_wrecker::{acid::*, math::*, ships::*, sim::*};

const S: usize = 6;
fn washer() -> Game { fresh(S, 2) }
fn blow(g: &mut Game) { for i in roles(g, Role::Lever) { if g.rooms[0].p < BLOW { let f = roles(g, Role::Flask)[0]; use_part(g, f); } use_part(g, i); assert!(wait(g, 14.0, |g| g.acid.blow == [None; 2]), "the blow never ended"); } }
fn traps(g: &Game) -> Vec<usize> { (0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; j.alive && j.line == Line::Acid && [j.a, j.b].iter().any(|&i| g.parts[i].role == Role::Trap) }).collect() }

#[test] fn it_is_the_ship_these_tests_think_it_is() { assert_eq!(SHIPS[S].name, "Carbolic Sunday"); assert_eq!(washer().rooms[0].name, "pump room", "the levers use the first room's air"); }
/// Each lever clears its own run and no other. There is air for one, and two ways to get more.
#[test] fn one_room_of_air_two_runs() {
    for by_door in [false, true] {
        let mut g = washer();
        let l = roles(&g, Role::Lever);
        let full = [g.wet_pipes(0), g.wet_pipes(1)];
        assert!(l.len() == 2 && full[0] >= 10 && full[1] >= 3, "{full:?}");
        use_part(&mut g, l[0]);
        assert!(wait(&mut g, 14.0, |g| g.acid.blow == [None; 2]));
        assert_eq!([g.wet_pipes(0), g.wet_pipes(1)], [0, full[1]], "the tank side lever clears the feed alone");
        use_part(&mut g, l[1]);
        assert_eq!((g.acid.blow, g.wet_pipes(1)), ([None; 2], full[1]), "one room of air blew two lines");
        if by_door {
            let d = (0..g.parts.len()).find(|&i| g.parts[i].name == "Pump room door").unwrap();
            use_part(&mut g, d);
            assert!(wait(&mut g, 20.0, |g| g.rooms[0].p >= BLOW), "the lock's air never came through: {}", g.rooms[0].p);
        } else { let f = roles(&g, Role::Flask)[0]; use_part(&mut g, f); }
        use_part(&mut g, l[1]);
        assert!(wait(&mut g, 14.0, |g| g.acid.blow == [None; 2]));
        assert_eq!([g.wet_pipes(0), g.wet_pipes(1)], [0, 0]);
        assert_eq!(g.dead_legs(), 13, "four spray heads and nine dead legs keep theirs");
        assert!(g.slips.is_empty(), "{:?}", g.slips.iter().map(|s| s.name).collect::<Vec<_>>());
    }
}
/// The window order pays for a window without a mark on it, and only for that.
#[test] fn the_window_order_wants_it_clean() {
    for spoiled in [false, true] {
        let mut g = washer();
        let w = (0..g.parts.len()).find(|&i| g.parts[i].name == "Hood window").unwrap();
        g.eye = v(0.0, 90.0, 0.0);
        for r in &mut g.rooms { r.p = 0.0; }
        for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == w || g.joints[k].b == w) { g.cut_joint(k); } }
        calm(&mut g);
        if spoiled { g.parts[w].eaten = 0.4; }
        let (b, bay) = (g.parts[w].body, g.parts[w].bay as usize);
        g.eye = g.bays[bay].pos + g.bays[bay].dir * 6.0;
        g.bodies[b].pos = g.bays[bay].pos;
        g.input.grab = true;
        g.grab = Some((w, ZERO, 6.0));
        g.step();
        assert!(!g.parts[w].alive);
        assert_eq!(g.jobs[0], !spoiled as u32);
    }
}
/// The flask holds one blow and no more. Vent the room first and only one line of the two can be cleared.
#[test] fn the_flask_is_good_for_one_blow() {
    let mut g = washer();
    let v = roles(&g, Role::AirValve).into_iter().find(|&i| g.parts[i].rooms[0] == 0).unwrap();
    use_part(&mut g, v);
    assert!(wait(&mut g, 14.0, |g| g.rooms[0].p < 0.02));
    let f = roles(&g, Role::Flask)[0];
    use_part(&mut g, f);
    let l = roles(&g, Role::Lever);
    assert!(g.rooms[0].p >= BLOW && g.rooms[0].p < 2.0 * BLOW);
    use_part(&mut g, l[0]);
    assert!(wait(&mut g, 14.0, |g| g.acid.blow == [None; 2]));
    assert!(g.wet_pipes(0) == 0 && g.wet_pipes(1) > 0 && g.rooms[0].p < BLOW);
}
/// Where the dead ends point is the puzzle, so it is pinned: eight at good parts, five at scrap that can take it.
#[test] fn dead_ends_point_where_they_were_meant_to() {
    let g = washer();
    let mut hit: Vec<_> = traps(&g).into_iter().map(|k| { let (i, far) = g.lands(k).unwrap_or_else(|| panic!("slot {k} points at nothing")); assert!(far > 0.4, "{} is {far:.1} m off", g.parts[i].name); (g.spoils(i), g.parts[i].name) }).collect();
    hit.sort();
    assert_eq!(hit, [(false, "Eave plate"), (false, "Hood root"), (false, "Rinse gantry"), (false, "Side plate"), (true, "Catch grille"), (true, "Hood window"), (true, "Hood window"), (true, "Paste crate"), (true, "Paste crate"), (true, "Pressing engine"), (true, "Rinse duct"), (true, "Rinse duct"), (true, "Strainer")]);
}
/// Every dead leg's seal lasts the time the paper gives it, and lets go by itself.
#[test] fn every_seal_lets_go_on_time() {
    let mut g = washer();
    g.eye = v(0.0, 90.0, 0.0);
    let mut t: Vec<_> = traps(&g).into_iter().map(|k| (g.seal(k).unwrap() as u32, k)).collect();
    t.sort();
    assert_eq!(t.iter().map(|x| x.0).collect::<Vec<_>>(), [270, 320, 360, 410, 460, 500, 540, 580, 620, 670, 720, 760, 800]);
    // a newcomer needs time: the first three land on scrap, and the window is safe for ten minutes
    let name = |k: usize| { let (i, _) = g.lands(k).unwrap(); (g.spoils(i), g.parts[i].name) };
    assert!(t[..3].iter().all(|x| !name(x.1).0), "{:?}", t[..3].iter().map(|x| name(x.1)).collect::<Vec<_>>());
    assert!(t.iter().all(|x| x.0 >= 600 || name(x.1).1 != "Hood window"));
    // the first one, right through: it spits, it goes, it costs, and what it faces is marked
    let k = t[0].1;
    let hit = g.lands(k).unwrap().0;
    for _ in 0..(269.0 / DT) as usize { g.eye = v(0.0, 90.0, 0.0); g.vel = ZERO; g.step(); }
    assert!(g.seal(k).is_some() && g.slips.is_empty() && g.parts[hit].eaten == 0.0, "{:?}", g.slips.iter().map(|s| s.name).collect::<Vec<_>>());
    for _ in 0..(12.0 / DT) as usize { g.eye = v(0.0, 90.0, 0.0); g.vel = ZERO; g.step(); }
    assert!(g.seal(k).is_none() && g.dead_legs() == 12 && g.parts[hit].eaten > 0.0 && g.safety() < 100);
    assert!(!g.job_spoiled(0));
    let w = (0..g.parts.len()).find(|&i| g.parts[i].name == "Hood window").unwrap();
    g.parts[w].eaten = 0.4;
    assert!(g.job_spoiled(0) && !g.job_spoiled(1), "the order list still offers a window nobody can deliver clean");
}
/// What a spill on a good part costs in safety, on this ship.
#[test] fn acid_on_the_window_costs_safety_too() {
    let mut g = washer();
    blow(&mut g);
    let k = traps(&g).into_iter().find(|&k| g.lands(k).is_some_and(|(i, _)| g.parts[i].name == "Hood window")).unwrap();
    g.eye = v(0.0, 40.0, 0.0);
    g.cut_joint(k);
    settle(&mut g);
    assert!(g.slips.iter().any(|s| s.name == "Let acid onto a good part") && g.safety() <= 80, "{}", g.safety());
}
/// The words aboard and on screen name the right things: tanks, levers, and where each lever stands.
#[test] fn the_signs_tell_the_truth() {
    let mut g = washer();
    let label = |g: &Game, name: &str| g.parts.iter().filter(|p| p.name == name).map(|p| p.label).collect::<Vec<_>>();
    assert_eq!((label(&g, "Acid tank"), label(&g, "Spent tank"), label(&g, "Rinse tank")), (vec!["ACID"; 2], vec!["SPENT"], vec!["RINSE"]));
    for i in roles(&g, Role::Lever) {
        let run = g.parts[i].param[0] as usize;
        assert_eq!(g.parts[i].label.to_lowercase(), runs(S)[run]);
        let near = |g: &Game, name: &str| g.parts.iter().filter(|p| p.name == name).map(|p| (p.pos - g.parts[i].pos).len()).fold(99.0, f32::min);
        assert!(lever_at(S)[run] == if near(&g, "Acid tank") < near(&g, "Catch grille") { "opposite the hood, by the acid tanks" } else { "inside the hood" });
        for k in 0..g.joints.len() { let j = &g.joints[k]; if j.line == Line::Acid && [j.a, j.b].iter().all(|&x| g.parts[x].role == Role::Acid && g.parts[x].param[0] as usize == run) { assert_eq!(g.acid_hint(k), lever_at(S)[run]); } }
    }
    blow(&mut g);
    assert!((0..g.joints.len()).all(|k| g.acid_hint(k).is_empty()), "a clear pipe still asks for its lever");
    assert!(SHIPS[S].warn.contains("more air") && SHIPS[S].warn.contains("spout"));
}
/// What the ship and its orders pay. A window or a nozzle has to be worth the care.
#[test] fn it_pays_what_it_should() {
    let g = washer();
    let worth = |name: &str| g.parts.iter().filter(|p| p.name == name).map(|p| p.value).sum::<f32>() / g.total;
    assert!((g.total - 24000.0).abs() < 50.0, "{}", g.total);
    assert!(worth("Hood window") > 0.012 && worth("Spray head") > 0.05 && worth("Pressing engine") > 0.02, "{} {} {}", worth("Hood window"), worth("Spray head"), worth("Pressing engine"));
    assert!(JOBS[S].iter().all(|j| j.pay >= 1000));
    for (name, bay) in [("Hood plate", Bay::Press), ("Spray head", Bay::Vault), ("Acid tank", Bay::Workshop), ("Drive engine", Bay::Workshop), ("Flight desk", Bay::Workshop)] { assert!(g.parts.iter().filter(|p| p.name == name).all(|p| p.bay == bay), "{name}"); }
    // par came from shifts of 599 s and longer
    assert_eq!(SHIPS[S].par, 2.0 * 650.0);
}
/// Nobody starts the shift inside acid, and no drop hangs in steel or in front of a lever.
#[test] fn hanging_drops_are_fair() {
    let g = washer();
    assert!(g.acid.beads.len() >= 3);
    for b in &g.acid.beads {
        assert!(sdf(&g, b.p) > b.r + 0.1, "a drop at {:?} sits in something", b.p);
        assert!((b.p - g.eye).len() > 5.0);
        for i in roles(&g, Role::Lever) { assert!((b.p - g.ppos(i)).len() > 1.8, "a drop at {:?} hangs {:.1} m from a lever", b.p, (b.p - g.ppos(i)).len()); }
    }
}
/// Cutting the whole network loose and sending it full is a way out of the job, so it has to cost more than doing the job.
#[test] fn sending_the_network_whole_costs_a_tenth_of_the_ship() {
    let mut g = washer();
    blow(&mut g);
    for r in &mut g.rooms { r.p = 0.0; }
    let net = |g: &Game, i: usize| matches!(g.parts[i].role, Role::Acid | Role::Trap);
    g.eye = v(0.0, 90.0, 0.0);
    for k in 0..g.joints.len() { let (a, b) = (g.joints[k].a, g.joints[k].b); if g.joints[k].alive && net(&g, a) != net(&g, b) { g.cut_joint(k); } }
    calm(&mut g);
    let all: Vec<usize> = (0..g.parts.len()).filter(|&i| net(&g, i)).collect();
    let bodies: std::collections::BTreeSet<usize> = all.iter().map(|&i| g.parts[i].body).collect();
    let (paid, bay) = (g.paid, Bay::Workshop as usize);
    for b in bodies {
        g.eye = g.bays[bay].pos + g.bays[bay].dir * 6.0;
        g.bodies[b].pos = g.bays[bay].pos;
        g.input.grab = true;
        g.grab = Some((*all.iter().find(|&&i| g.parts[i].body == b).unwrap(), ZERO, 6.0));
        g.step();
    }
    assert!(all.iter().all(|&i| !g.parts[i].alive), "some of it never arrived");
    assert!(g.paid > paid && g.lost > g.total * 0.09, "lost only {:.1}%", g.lost / g.total * 100.0);
}
/// One full pipe cut is one mishap at full price.
#[test] fn a_full_pipe_costs_safety() {
    let mut g = washer();
    g.eye = v(0.0, 90.0, 0.0);
    let k = (0..g.joints.len()).find(|&k| { let j = &g.joints[k]; j.line == Line::Acid && [j.a, j.b].iter().all(|&i| g.parts[i].role == Role::Acid) }).unwrap();
    g.cut_joint(k);
    assert_eq!(g.safety(), 80);
}
/// Opening one dead end with its target in the way costs the target. With the target gone it does not.
#[test] fn clearing_the_way_first_saves_the_part() {
    for clear in [false, true] {
        let mut g = washer();
        blow(&mut g);
        for r in &mut g.rooms { r.p = 0.0; }
        let k = traps(&g).into_iter().find(|&k| g.lands(k).is_some_and(|(i, _)| g.parts[i].name == "Hood window")).expect("nothing points at the window");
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
