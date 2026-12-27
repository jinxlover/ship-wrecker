//! Penny Cork: boats on cocked springs, spring feet inside rooms that hold air, and one room with no valve.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*, *};

const SPRING: &str = "Stood in front of a launch spring";
/// The bare spring and the three boats that carry their own.
fn springs(g: &Game) -> Vec<usize> { (0..g.parts.len()).filter(|&i| matches!(g.parts[i].name, "Launch spring" | "Rescue boat")).collect() }
fn seams(g: &Game, i: usize) -> Vec<usize> { (0..g.joints.len()).filter(|&k| g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i)).collect() }
fn other(g: &Game, k: usize, i: usize) -> usize { if g.joints[k].a == i { g.joints[k].b } else { g.joints[k].a } }
fn foot(g: &Game, i: usize) -> usize { g.foot(i).expect("a spring has a foot on a post") }
/// The room the foot stands in, by where it is and not by what the ship says.
fn foot_room(g: &Game, i: usize) -> usize { let at = g.jpos(foot(g, i)); g.rooms.iter().position(|r| r.has(at)).expect("a foot is in a room") }
/// Everything that holds it but its foot: clamps and latches, or the strap's weld on the bare one.
fn clamps(g: &Game, i: usize) -> Vec<usize> {
    let f = foot(g, i);
    let strap = seams(g, i).iter().map(|&k| other(g, k, i)).find(|&q| g.parts[q].name == "Spring strap");
    match strap { Some(q) => seams(g, q).into_iter().filter(|&k| other(g, k, q) != i).collect(), None => seams(g, i).into_iter().filter(|&k| k != f).collect() }
}
fn slips(g: &Game, name: &str) -> u32 { g.slips.iter().filter(|s| s.name == name).map(|s| s.count).sum() }
fn empty(g: &mut Game) { for r in &mut g.rooms { r.p = 0.0; } }
fn park(g: &mut Game) { g.eye = v(0.0, 70.0, 0.0); g.vel = ZERO; }

#[test] fn spring_feet_can_only_be_cut_from_inside_their_own_room() {
    let g = fresh(5, 0);
    for i in springs(&g) {
        let foot = foot(&g, i);
        let room = &g.rooms[foot_room(&g, i)];
        let (mut r, mut inside, mut tried) = (Rng(11), 0, 0);
        let j = &g.joints[foot];
        for _ in 0..60000 {
            // anywhere on the seam, not only its middle
            let h = j.half + v(0.05, 0.05, 0.05);
            let t = g.jpos(foot) + j.rot.rot(v(r.r(-h.x, h.x), r.r(-h.y, h.y), r.r(-h.z, h.z)));
            let d = r.dir();
            let e = t + d * r.r(0.6, 7.0);
            // the boarding trunk on the roof opens into the hall
            if sdf(&g, e) < 0.3 || (e.x.abs() < 0.8 && e.y > 1.2 && e.y < 3.2 && e.z > -2.4 && e.z < 0.0) { continue; }
            tried += 1;
            if g.cast(e, -d, 20.0, false).hit != Hit::Joint(foot) { continue; }
            assert!(room.has(e), "the foot in the {} can be shot from {e:?}", room.name);
            inside += 1;
        }
        assert!(tried > 5000 && inside > 20, "the foot in the {} cannot be shot from inside either: {inside} of {tried}", room.name);
    }
}
#[test] fn cutting_the_foot_last_throws_the_boat_clear() {
    let mut boats = 0;
    for n in 0..4 {
        let mut g = fresh(5, 0);
        empty(&mut g);
        park(&mut g);
        let i = springs(&g)[n];
        let boat = g.parts[i].name == "Rescue boat";
        for k in clamps(&g, i) { g.cut_joint(k); }
        assert!(!g.loose(i) && g.clamps(i) == 0, "it left before its foot was cut");
        let f = foot(&g, i);
        g.cut_joint(f);
        let out = v(g.ppos(i).x, 0.0, 0.0).norm();
        let b = g.parts[i].body;
        assert!(g.loose(i) && !g.parts[i].load);
        let set = g.parts.iter().filter(|p| p.alive && p.body == b).count();
        assert!(set == if boat { 1 } else { 2 } && g.bodies[b].vel.dot(out) > 0.8, "{} leaves at {:?} with {set} parts", g.parts[i].name, g.bodies[b].vel);
        assert!(g.parts.iter().filter(|p| p.alive && p.body == b).all(|p| p.bay == Bay::Workshop), "it can go home whole");
        let from = g.ppos(i);
        for _ in 0..180 { park(&mut g); g.step(); }
        assert!((g.ppos(i) - from).dot(out) > 1.6, "{} is stuck: moved {:?}", g.parts[i].name, g.ppos(i) - from);
        if boat { boats += 1; assert_eq!(g.jobs[0], 1, "a clean launch counts"); }
    }
    assert_eq!(boats, 3);
}
/// There is no other way: with every clamp off and all the rest of the ship gone, a boat still hangs on its foot.
#[test] fn a_boat_leaves_by_its_spring_or_not_at_all() {
    let mut g = fresh(5, 0);
    empty(&mut g);
    park(&mut g);
    let feet: Vec<usize> = springs(&g).into_iter().map(|i| foot(&g, i)).collect();
    let posts: Vec<usize> = springs(&g).into_iter().flat_map(|i| { let f = foot(&g, i); seams(&g, other(&g, f, i)) }).collect();
    for k in 0..g.joints.len() { if g.joints[k].alive && !feet.contains(&k) && !posts.contains(&k) { g.cut_joint(k); } }
    for i in springs(&g) {
        if g.parts[i].name != "Rescue boat" { continue; }
        assert!(g.parts[i].load && !g.loose(i), "a boat came away with its spring still cocked");
        let f = foot(&g, i);
        g.cut_joint(f);
        assert!(!g.parts[i].load && g.bodies[g.parts[i].body].vel.len() > 0.8, "it did not jump");
    }
    assert_eq!(g.jobs[0], 3);
}
#[test] fn the_boat_hits_whoever_floats_in_its_way() {
    for n in 0..4 { for (off, hurt) in [(v(3.2, 0.0, 0.0), true), (v(0.5, 0.0, 3.0), false), (v(0.5, 3.0, 0.0), false), (v(-2.5, 0.0, 0.0), false)] {
        let mut g = fresh(5, 0);
        empty(&mut g);
        let i = springs(&g)[n];
        for k in clamps(&g, i) { g.cut_joint(k); }
        let at = g.ppos(i);
        g.eye = at + v(off.x * at.x.signum(), off.y, off.z);
        let f = foot(&g, i);
        g.cut_joint(f);
        assert_eq!(slips(&g, SPRING) > 0, hurt, "spring {n}, {off:?}");
        assert_eq!(g.jobs[0], (!hurt && g.parts[i].name == "Rescue boat") as u32, "only a launch that hits nobody counts");
    } }
}
#[test] fn letting_a_spring_go_in_a_full_room_bursts_it() {
    for n in 0..4 { for only in [0, 1] {
        // one room full at a time: a boat can plug two of them
        let mut g = fresh(5, 0);
        park(&mut g);
        let i = springs(&g)[n];
        let f = foot_room(&g, i);
        let hatch = if g.parts[i].name == "Rescue boat" { g.parts[i].rooms[0] as usize } else { f };
        g.rooms[1 - only].p = 0.0;
        for k in clamps(&g, i) { g.cut_joint(k); }
        let k = foot(&g, i);
        g.cut_joint(k);
        let hit = only == f || only == hatch;
        assert_eq!(slips(&g, "Burst a pressurised room"), hit as u32, "{} with only the {} full", g.parts[i].name, g.rooms[only].name);
        assert!(!hit || g.jobs[0] == 0, "a launch that bursts a room does not count");
        for _ in 0..1200 { park(&mut g); g.step(); }
        assert!(!hit || g.rooms[only].p < 0.05, "the hole it left does not leak");
    } }
}
#[test] fn the_words_say_which_boat_needs_a_tether() {
    let mut told = vec![];
    for i in springs(&fresh(5, 0)) {
        let mut g = fresh(5, 0);
        empty(&mut g);
        for k in clamps(&g, i) { g.cut_joint(k); }
        let f = foot(&g, i);
        g.eye = vantage(&g, g.jpos(f), Hit::Joint(f), 7).expect("the foot can be seen");
        let t = g.jpos(f);
        aim_at(&mut g, t);
        for _ in 0..4 { g.step(); }
        let (text, bad) = g.note().expect("the foot has words");
        assert!(!bad && text.contains("throws the"), "{text}");
        told.push(text.contains("Tether it first"));
        // with a tether on it, the advice goes
        let at = g.parts[i].bay as usize;
        g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(at)));
        assert!(!g.note().unwrap().0.contains("Tether"));
    }
    assert_eq!(told, [false, false, true, true], "the left side throws away from the Workshop");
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
    // it opens a crack first, so this takes a while too, but less than a weld
    let mut t = 0.0;
    while g.rooms[cab].p > 0.05 { park(&mut g); g.step(); t += DT; assert!(t < 30.0); }
    assert!((6.0..12.0).contains(&t) && g.slips.is_empty() && g.suit > 99.0, "through the door in {t:.1} s");
    for _ in 0..90 { park(&mut g); g.step(); }
    assert!(g.parts[d].open > 0.95, "the door stays a crack");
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

// ---- faults found by the third review ----
/// The post's own seam would free a spring just as well as its foot.
#[test] fn the_posts_cannot_be_shot_from_outside_the_ship() {
    let g = fresh(5, 0);
    let mut r = Rng(5);
    for i in springs(&g) {
        let post = other(&g, foot(&g, i), i);
        for k in seams(&g, post) {
            let (j, mut tried) = (&g.joints[k], 0);
            for _ in 0..120000 {
                let h = j.half + v(0.05, 0.05, 0.05);
                let t = g.jpos(k) + j.rot.rot(v(r.r(-h.x, h.x), r.r(-h.y, h.y), r.r(-h.z, h.z)));
                let d = r.dir();
                let e = t + d * r.r(0.6, 7.0);
                // the boarding trunk on the roof is inside too, but it is no room
                let trunk = e.x.abs() < 0.8 && e.y > 1.2 && e.y < 3.2 && e.z > -2.4 && e.z < 0.0;
                if trunk || g.rooms.iter().any(|q| q.has(e)) || sdf(&g, e) < 0.3 { continue; }
                tried += 1;
                assert!(g.cast(e, -d, 20.0, false).hit != Hit::Joint(k), "{} to {} can be shot from outside at {e:?}", g.parts[j.a].name, g.parts[j.b].name);
            }
            assert!(tried > 5000);
        }
    }
}
/// Every single shot at a seam of the full cab, from outside and inside, wide blade or narrow: if it bursts, it said so first.
#[test] fn no_shot_bursts_the_cab_without_saying_so() {
    let (mut burst, mut calm, mut wolf) = (0, 0, 0);
    for lv in [0, 4] { for turn in [false, true] {
        let mut g0 = fresh(5, lv);
        for r in &mut g0.rooms { if r.name == "boarding hall" { r.p = 0.0; } }
        let cab = g0.rooms.iter().position(|r| r.name == "cab").unwrap();
        for k in 0..g0.joints.len() {
            if ![g0.joints[k].a, g0.joints[k].b].iter().any(|&i| g0.parts[i].rooms.contains(&(cab as u8))) { continue; }
            for seed in 0..3 {
                let Some(e) = vantage(&g0, g0.jpos(k), Hit::Joint(k), 40 + seed) else { continue };
                let mut g = fresh(5, lv);
                for r in &mut g.rooms { if r.name == "boarding hall" { r.p = 0.0; } }
                g.eye = e;
                aim_at(&mut g, g0.jpos(k));
                if turn { g.key(14, true); g.key(14, false); }
                for _ in 0..4 { g.step(); } // the blade's list is renewed every fourth step
                let said = g.bursts().is_some();
                g.key(7, true); g.step(); g.key(7, false);
                let did = slips(&g, "Burst a pressurised room") > 0;
                if did && !said { println!("aim {:?}, eye {e:?}, turn {turn}, cut {:?}, freed {:?}", g0.jpos(k), (0..g0.joints.len()).filter(|&q| g0.joints[q].alive && !g.joints[q].alive).map(|q| (g0.parts[g0.joints[q].a].name, g0.parts[g0.joints[q].b].name)).collect::<Vec<_>>(), (0..g.parts.len()).filter(|&q| g.loose(q)).map(|q| g.parts[q].name).collect::<Vec<_>>()); }
                assert!(said || !did, "level {lv}: {} / {} burst the cab without a word", g0.parts[g0.joints[k].a].name, g0.parts[g0.joints[k].b].name);
                if did { burst += 1; } else { calm += 1; if said { wolf += 1; } }
            }
        }
    } }
    println!("{burst} shots burst the cab, {calm} did not, {wolf} of those were warned about");
    assert!(burst > 5 && calm > 50 && wolf * 5 < calm, "{wolf} false warnings in {calm} harmless shots");
}
/// Hands drift between reading the words and pulling the trigger. A shot a hair to the side must not burst what the words called safe.
#[test] fn the_warning_still_holds_when_the_hand_drifts() {
    let g0 = { let mut g = fresh(5, 0); for r in &mut g.rooms { if r.name == "boarding hall" { r.p = 0.0; } } g };
    let cab = g0.rooms.iter().position(|r| r.name == "cab").unwrap() as u8;
    let (mut burst, mut silent, mut r) = (0, 0, Rng(9));
    for k in 0..g0.joints.len() {
        if ![g0.joints[k].a, g0.joints[k].b].iter().any(|&i| g0.parts[i].rooms.contains(&cab)) { continue; }
        for seed in 0..12 {
            let Some(e) = vantage(&g0, g0.jpos(k), Hit::Joint(k), 60 + seed) else { continue };
            let mut g = fresh(5, 0);
            for r in &mut g.rooms { if r.name == "boarding hall" { r.p = 0.0; } }
            g.eye = e;
            aim_at(&mut g, g0.jpos(k));
            if seed % 2 == 1 { g.key(14, true); g.key(14, false); }
            for _ in 0..4 { g.step(); }
            let said = g.bursts().is_some();
            g.look(r.r(-0.012, 0.012), r.r(-0.012, 0.012));
            g.key(7, true); g.step(); g.key(7, false);
            if slips(&g, "Burst a pressurised room") > 0 { burst += 1; if !said { silent += 1; } }
        }
    }
    println!("{burst} bursts after a drift, {silent} without a word");
    assert!(burst > 40 && silent * 50 <= burst, "{silent} of {burst} bursts came without a word");
}
/// A side can leave in one big piece. Its springs stay cocked and still jump when they are cut out later.
#[test] fn springs_on_a_big_loose_piece_stay_cocked() {
    let mut g = fresh(5, 0);
    empty(&mut g);
    park(&mut g);
    let i = springs(&g)[0];
    let post = other(&g, foot(&g, i), i);
    let k = *seams(&g, post).iter().find(|&&k| other(&g, k, post) != i).unwrap();
    // cut everything that touches the keel: the hull leaves with every spring still on its post
    let keel = other(&g, k, post);
    for k in seams(&g, keel) { g.cut_joint(k); }
    assert!(g.parts[i].load, "the spring went slack with nothing let go");
    let f = foot(&g, i);
    g.cut_joint(f);
    for k in seams(&g, i) { g.cut_joint(k); }
    assert!(!g.parts[i].load);
}

// ---- faults found by the sixth review: rules that no test would have missed ----
/// Look at a seam from a spot a person could float in, long enough for the words to appear.
fn look(g: &mut Game, k: usize, seed: u32) -> bool {
    let t = g.jpos(k);
    let Some(e) = vantage(g, t, Hit::Joint(k), seed) else { return false };
    (g.eye, g.vel) = (e, ZERO);
    aim_at(g, t);
    for _ in 0..4 { (g.eye, g.vel) = (e, ZERO); g.step(); }
    true
}
fn words(g: &Game) -> String { g.said.clone().map(|s| s.0).unwrap_or_default() }
fn heard(g: &Game, t: &str) -> bool { g.msgs.iter().any(|m| m.0.contains(t)) }

/// The new words belong to this ship. Rooms on the others that fill through a door say what they always said.
#[test] fn the_other_ships_say_nothing_new() {
    for s in 0..5 {
        let mut g = fresh(s, 0);
        assert!(!g.bleed.contains(&true), "{}", SHIPS[s].name);
        let doors = roles(&g, Role::Door);
        for d in doors { use_part(&mut g, d); }
        for _ in 0..240 { park(&mut g); g.step(); }
        let filled = (0..g.rooms.len()).filter(|&r| g.rooms[r].p > 0.02).count();
        if s == 1 || s == 3 { assert!(filled > 1, "{}: the doors filled nothing", SHIPS[s].name); }
        for k in (0..g.joints.len()).step_by(g.joints.len() / 24) { if look(&mut g, k, 5) { assert!(g.said.is_none(), "{}: {:?}", SHIPS[s].name, g.said); } }
        g.msgs.clear();
        for r in &mut g.rooms { r.p = r.p.min(0.021); }
        for r in 0..g.rooms.len() { g.leaks.push(systems::Leak { room: r as u8, to: NOROOM, pos: v(0.0, 50.0, 0.0), area: 0.5 }); }
        for _ in 0..300 { park(&mut g); g.step(); }
        assert!(!heard(&g, "is empty"), "{}: {:?}", SHIPS[s].name, g.msgs);
    }
}
#[test] fn the_words_about_the_cab_are_the_right_ones() {
    let mut g = fresh(5, 0);
    let k = bleed_seams(&g)[0];
    assert!(look(&mut g, k, 3));
    assert_eq!(words(&g), "101 kPa and no valve. One cut lets it out slowly");
    g.msgs.clear();
    g.cut_joint(k);
    for _ in 0..1800 { park(&mut g); g.step(); }
    assert_eq!(g.msgs.iter().filter(|m| m.0 == "The cab is empty. Safe to cut.").count(), 1, "{:?}", g.msgs);
}
#[test] fn a_loose_wall_on_a_spring_says_why_it_stays() {
    let mut g = fresh(5, 0);
    empty(&mut g);
    let i = springs(&g)[0];
    let coil = g.world(i, g.parts[i].prims[5].pos);
    let wall = (0..g.parts.len()).filter(|&p| g.parts[p].name == "Cab wall").min_by(|&a, &b| (g.ppos(a) - coil).len().total_cmp(&(g.ppos(b) - coil).len())).unwrap();
    for k in seams(&g, wall) { g.cut_joint(k); }
    assert!(g.loose(wall));
    calm(&mut g);
    let mut found = false;
    for n in 0..40 {
        let t = g.world(wall, g.parts[wall].prims[n % g.parts[wall].prims.len()].pos);
        let Some(e) = vantage(&g, t, Hit::Part(wall), 1 + n as u32) else { continue };
        (g.eye, g.vel) = (e, ZERO);
        aim_at(&mut g, t);
        for _ in 0..4 { calm(&mut g); g.step(); }
        if words(&g) == "A launch spring runs through it. Free the spring first" { found = true; break; }
    }
    assert!(found, "nothing said why the wall is stuck");
}
#[test] fn boats_have_the_clamps_the_plan_gives_them() {
    let g = fresh(5, 0);
    assert_eq!(springs(&g).iter().map(|&i| g.clamps(i)).collect::<Vec<_>>(), [3, 3, 4, 1]);
}
/// How far and how wide the danger reaches, and what it costs.
#[test] fn the_danger_zone_is_as_big_as_the_plan_says() {
    for (off, hurt) in [(v(3.8, 0.0, 0.0), true), (v(4.3, 0.0, 0.0), false), (v(2.4, 0.0, 2.6), true), (v(1.6, 0.0, 3.0), false)] {
        let mut g = fresh(5, 0);
        empty(&mut g);
        let i = springs(&g)[1];
        for k in clamps(&g, i) { g.cut_joint(k); }
        let at = g.ppos(i);
        g.eye = at + v(off.x * at.x.signum(), off.y, off.z);
        let f = foot(&g, i);
        g.cut_joint(f);
        assert_eq!(g.suit < 95.0, hurt, "{off:?}: suit {}", g.suit);
    }
}
/// The hood is what keeps a foot hidden once a plate is off.
#[test] fn with_one_plate_off_a_foot_is_still_hard_to_hit_from_outside() {
    // where the foot stands, and the most outside spots it may show from: the hall's hoods are closed on one side more
    let limit = |room: &str| if room == "cab" { 0.055 } else { 0.036 };
    let mut worst: (f32, &str) = (0.0, "");
    let g0 = fresh(5, 0);
    for p in 0..g0.parts.len() {
        if !["wall", "plate", "roof", "side", "belly"].iter().any(|w| g0.parts[p].name.to_lowercase().contains(w)) || g0.parts[p].rooms[0] == NOROOM { continue; }
        let mut g = fresh(5, 0);
        g.parts[p].alive = false;
        for i in springs(&g) {
            let f = foot(&g, i);
            let (t, mut r, mut tried, mut hit) = (g.jpos(f), Rng(3), 0, 0);
            while tried < 1500 {
                let d = r.dir();
                let e = t + d * r.r(2.0, 7.0);
                if g.rooms.iter().any(|q| q.has(e)) || (e.x.abs() < 0.8 && e.y > 1.2 && e.y < 3.2 && e.z > -2.4 && e.z < 0.0) || sdf(&g, e) < 0.3 { continue; }
                tried += 1;
                if g.cast(e, -d, 20.0, false).hit == Hit::Joint(f) { hit += 1; }
            }
            let share = hit as f32 / tried as f32;
            let room = g.rooms[foot_room(&g, i)].name;
            assert!(share <= limit(room), "{share:.3} of the spots outside see a foot in the {room} with the {} off", g0.parts[p].name);
            if share > worst.0 { worst = (share, g0.parts[p].name); }
        }
    }
    assert!(worst.0 > 0.01, "nothing was measured");
}
#[test] fn the_orders_are_paid_only_when_they_are_met() {
    let end = |share: f32, burst: bool, lost: f32| { let mut g = fresh(5, 0); g.paid = g.total * share; g.lost = lost; if burst { g.slip("Burst a pressurised room", 20); } g.finish(""); (g.jobs[1], g.jobs[2]) };
    assert_eq!(end(0.8, false, 0.0), (1, 1));
    assert_eq!(end(0.8, true, 0.0), (0, 1), "a burst loses the calm order");
    assert_eq!(end(0.7, false, 0.0), (0, 0), "too little salvage");
    assert_eq!(end(0.8, false, 50.0), (1, 0), "something was lost");
}
#[test] fn seven_hundred_on_the_liner_opens_it() {
    for (score, opens) in [(699, false), (700, true)] {
        let mut g = Game::new();
        g.save.ext.open = 30;
        g.start(4);
        g.clock = SHIPS[4].par;
        let total = g.total;
        // the share of the ship that gives exactly this score
        g.paid = (0..=2000).map(|k| total * k as f32 / 2000.0).find(|&p| { g.paid = p; g.score().iter().sum::<u32>() == score }).expect("no share gives this score");
        assert_eq!(g.score().iter().sum::<u32>(), score);
        g.finish("");
        assert_eq!(g.unlocked(5), opens, "{score}");
    }
}
/// It pays by the minute like its neighbour, not ten times more.
#[test] fn the_pay_is_in_line_with_the_ship_before_it() {
    let rate = |s: usize| SHIPS[s].worth / SHIPS[s].par;
    let k = rate(5) / rate(4);
    assert!((0.6..1.6).contains(&k), "{k:.2} times the liner's pay for a minute");
}

// ---- faults found by the seventh review ----
/// The freed strap floats past the spring's head. However long you take to reach the foot, the spring still jumps clear.
#[test] fn the_bare_spring_never_catches_on_its_strap() {
    for wall_last in [false, true] { for wait in [0.0, 1.0, 1.5, 2.1, 2.7, 3.3, 3.9, 4.5, 8.0, 13.0] {
        let mut g = fresh(5, 0);
        empty(&mut g);
        let i = springs(&g).into_iter().find(|&i| g.parts[i].name == "Launch spring").unwrap();
        let strap = g.parts.iter().position(|p| p.name == "Spring strap").unwrap();
        let mut order = seams(&g, strap);
        if wall_last { order.reverse(); }
        for k in order { g.cut_joint(k); for _ in 0..20 { park(&mut g); g.step(); } }
        for _ in 0..(wait * 60.0) as usize { park(&mut g); g.step(); }
        let (from, f) = (g.ppos(i), foot(&g, i));
        g.cut_joint(f);
        for _ in 0..120 { park(&mut g); g.step(); }
        assert!((g.ppos(i) - from).len() > 3.0, "after {wait} s it moved only {:.2} m", (g.ppos(i) - from).len());
    } }
}
/// Every plate of the full cab says what to do about it, and never to vent what cannot be vented.
#[test] fn the_cabs_plates_do_not_ask_for_a_valve() {
    let g0 = fresh(5, 0);
    let cab = g0.rooms.iter().position(|r| r.name == "cab").unwrap() as u8;
    let mut told = 0;
    for p in (0..g0.parts.len()).filter(|&p| g0.parts[p].rooms.contains(&cab) && matches!(g0.parts[p].name, "Cab roof" | "Cab side" | "Cab wall" | "Cab belly")) {
        for seed in 0..12 {
            let mut g = fresh(5, 0);
            let q = g.parts[p].prims[0].pos;
            let t = g.world(p, q);
            let Some(e) = vantage(&g, t, Hit::Part(p), 1 + seed) else { continue };
            (g.eye, g.vel) = (e, ZERO);
            aim_at(&mut g, t);
            for _ in 0..4 { g.step(); }
            assert!(g.said.is_some(), "{} is silent", g.parts[p].name);
            if words(&g) == "101 kPa inside and no valve. Bleed it at one weld" { told += 1; }
        }
    }
    assert!(told > 20, "{told}");
}
#[test] fn the_words_change_when_you_float_in_the_way() {
    let mut g = fresh(5, 0);
    empty(&mut g);
    let i = springs(&g)[1];
    // foot first, then the last clamp from in front of the boat
    let mut c = clamps(&g, i);
    let last = c.pop().unwrap();
    for k in c { g.cut_joint(k); }
    let f = foot(&g, i);
    g.cut_joint(f);
    let (t, at) = (g.jpos(last), g.ppos(i));
    let mut r = Rng(4);
    let (mut front, mut side) = (0, 0);
    for _ in 0..20000 {
        let d = r.dir();
        let e = t + d * r.r(1.0, 5.0);
        if g.cast(e, -d, 20.0, false).hit != Hit::Joint(last) || sdf(&g, e) < 0.4 { continue; }
        let x = e - at;
        let danger = x.len() < 4.0 && x.x * at.x.signum() / x.len() > 0.6;
        (g.eye, g.vel) = (e, ZERO);
        aim_at(&mut g, t);
        for _ in 0..4 { (g.eye, g.vel) = (e, ZERO); g.step(); }
        if !g.marked.contains(&last) { continue; }
        assert_eq!(words(&g), if danger { "This shot throws the boat at you. Move aside" } else { "This shot throws the boat out" });
        if danger { front += 1 } else { side += 1 }
        if front > 3 && side > 3 { return; }
    }
    assert!(front > 0 && side > 0, "{front} in front, {side} beside");
}
