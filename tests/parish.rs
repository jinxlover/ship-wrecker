//! Folded Parish: what sixteen bolts, three parachute shots and four rooms of air do to each other.
mod common;
use common::*;
use ship_wrecker::{charges::*, math::*, ships::*, sim::*};

fn ship() -> Game { fresh(6, 0) }
fn kind(g: &Game, shot: bool) -> Vec<usize> { g.charge_ids().into_iter().filter(|&i| g.is_shot(i) == shot).collect() }
/// The box on the beam and the one in the hall.
/// On the beam, in the hall, and behind the seed bank.
fn boxes(g: &Game) -> [usize; 3] { let b = roles(g, Role::Firing); [b[0], b[1], b[2]] }
fn says(g: &Game) -> [String; 3] { boxes(g).map(|b| g.box_use(b).unwrap()) }
fn named(g: &Game, n: &str) -> Vec<usize> { (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.parts[i].name == n).collect() }
fn cost(g: &Game, name: &str) -> u32 { g.slips.iter().filter(|s| s.name == name).map(|s| s.count * s.cost).sum() }
fn slips(g: &Game) -> Vec<(&'static str, u32)> { g.slips.iter().map(|s| (s.name, s.count)).collect() }
fn vent(g: &mut Game) { for i in roles(g, Role::AirValve) { use_part(g, i); } assert!(wait(g, 12.0, |g| g.rooms.iter().all(|r| r.p < 0.02)), "rooms still full"); }
fn lead(g: &mut Game, i: usize, on: bool) { if g.parts[i].on != on { use_part(g, i); assert_eq!(g.parts[i].on, on); } }
/// Beside the wall of a building, away from every waist.
fn covered(g: &Game) -> V3 {
    let mut r = Rng(5);
    let on: Vec<usize> = g.on_line().into_iter().filter(|&i| !g.is_shot(i)).collect();
    (0..20000).map(|_| v(-8.0, 0.0, -2.5) + r.dir() * r.r(0.0, 5.0)).find(|&e| sdf(g, e) > 1.0 && on.iter().all(|&i| !g.exposed(i, e))).expect("no cover beside the Homes")
}
fn fire_from(g: &mut Game, e: V3) { for b in boxes(g) { if !g.on_box(b).is_empty() { g.press_box(b); assert!(g.horn > 0.0); g.eye = e; assert!(wait(g, HORN + 0.5, |g| g.horn <= 0.0)); wait(g, 1.0, |_| false); } } }

#[test] fn the_box_counts_the_whole_ship() {
    let g = ship();
    assert_eq!(says(&g), ["Fire the line: 7 bolts, 2 shots", "Fire the line: 4 bolts, 1 shot", "Fire the line: 5 bolts"]);
    assert!(g.bodies[0].fixed && (0..g.parts.len()).all(|i| !g.loose(i)));
}
#[test] fn a_careful_firing_costs_nothing() {
    let mut g = ship();
    vent(&mut g);
    for i in kind(&g, true) { lead(&mut g, i, false); }
    assert_eq!(says(&g), ["Fire the line: 7 bolts", "Fire the line: 4 bolts", "Fire the line: 5 bolts"]);
    let e = covered(&g);
    fire_from(&mut g, e);
    assert!(g.slips.is_empty(), "blamed for {:?}", slips(&g));
    assert_eq!((g.suit, g.lost, kind(&g, false).len(), kind(&g, true).len()), (100.0, 0.0, 0, 3));
    // the cradle still holds the buildings, the shield and the drop frame back away and the empty sleeves slide free
    for n in ["Works floor", "Homes floor", "Hall floor", "Firing box"] { assert!(named(&g, n).iter().all(|&i| !g.loose(i)), "{n} came loose"); }
    for n in ["Shield hub", "Trunk", "Drop engine", "Frame strut", "Empty tank"] { assert!(named(&g, n).iter().all(|&i| g.loose(i)), "{n} is still held"); }
}
#[test] fn a_full_sleeve_bursts_once_when_its_bolts_go() {
    let mut g = ship();
    for i in kind(&g, true) { lead(&mut g, i, false); }
    let e = covered(&g);
    fire_from(&mut g, e);
    assert_eq!(slips(&g), vec![("Burst a pressurised room", 2)]);
    assert!(named(&g, "Trunk").iter().all(|&i| g.loose(i)));
    assert!(g.phase == Phase::Play && g.suit > 0.0);
}
#[test] fn bolts_left_in_hold_a_full_sleeve() {
    let mut g = ship();
    for i in kind(&g, true) { lead(&mut g, i, false); }
    // the player may fire the two ends while the middle is still full of air
    for i in kind(&g, false) { let z = g.ppos(i).z; if (-7.0..2.0).contains(&z) { lead(&mut g, i, false); } }
    assert_eq!(says(&g), ["Fire the line: 3 bolts. 4 with the lead off", "Nothing on this line", "Fire the line: 5 bolts"]);
    let e = covered(&g);
    fire_from(&mut g, e);
    assert!(g.slips.is_empty(), "blamed for {:?}", slips(&g));
    assert!(g.rooms.iter().filter(|r| r.p > 0.9).count() >= 3, "{:?}", g.rooms.iter().map(|r| r.p).collect::<Vec<_>>());
    // and the rest can still go on the line afterwards
    vent(&mut g);
    for i in kind(&g, false) { lead(&mut g, i, true); }
    assert_eq!(says(&g), ["Fire the line: 4 bolts", "Fire the line: 4 bolts", "Nothing on this line"]);
    let e = covered(&g);
    fire_from(&mut g, e);
    assert!(g.slips.is_empty() && kind(&g, false).is_empty());
}
#[test] fn in_line_with_a_gap_is_hit_and_beside_a_wall_is_not() {
    let g = ship();
    let b: Vec<usize> = kind(&g, false);
    for z in [-11.23f32, -5.53, 0.27] { let e = v(-15.0, 1.0, z); assert!(b.iter().any(|&i| g.exposed(i, e)), "no bolt sees out of the gap at {z}"); }
    for e in [v(-5.6, 1.0, -8.4), v(-4.3, 0.5, -2.5)] { assert!(sdf(&g, e) > 0.5 && !b.iter().any(|&i| g.exposed(i, e)), "in sight close beside the wall at {e:?}"); }
}
/// Shots left on the line, rooms left full, or standing in the open: any one of them, wherever the player is, costs a lot and ends nothing.
#[test] fn one_mistake_never_ends_a_fresh_shift() {
    let mut r = Rng(11);
    for what in ["shots left on", "rooms full", "in the open"] {
        let mut worst = (100.0f32, ZERO);
        let mut base = ship();
        if what != "rooms full" { vent(&mut base); }
        if what != "shots left on" { for i in kind(&base, true) { lead(&mut base, i, false); } }
        let on: Vec<usize> = base.on_line().into_iter().filter(|&i| !base.is_shot(i)).collect();
        let b = roles(&base, Role::Firing)[0];
        use_part(&mut base, b);
        for _ in 0..12 {
            let e = (0..90000).map(|_| v(r.r(-7.0, 7.0), r.r(-4.0, 7.0), r.r(-12.0, 9.0))).find(|&e| sdf(&base, e) > 0.6 && on.iter().any(|&i| base.exposed(i, e)) == (what == "in the open")).unwrap();
            let mut g = ship();
            for i in 0..g.parts.len() { g.parts[i].on = base.parts[i].on; }
            for k in 0..g.joints.len() { g.joints[k].alive = base.joints[k].alive; }
            for k in 0..g.rooms.len() { g.rooms[k].p = base.rooms[k].p; }
            g.nets();
            g.eye = e;
            for b in boxes(&g) { g.eye = e; g.press_box(b); wait(&mut g, HORN + 1.5, |_| false); }
            assert!(!what.starts_with("shots") && kind(&g, false).is_empty() || g.on_box(boxes(&g)[0]).is_empty());
            if g.suit < worst.0 { worst = (g.suit, e); }
        }
        println!("{what}: {worst:?}");
        assert!(worst.0 > 0.0, "{what} ended the shift at {worst:?}");
    }
}
/// Every wall of a full room cut free together is still one burst.
#[test] fn a_room_that_leaves_whole_bursts_once() {
    let mut g = ship();
    let walls: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].rooms.contains(&3) && Game::seals(&g.parts[i])).collect();
    assert!(walls.len() > 8);
    for k in 0..g.joints.len() { let (a, b) = (g.joints[k].a, g.joints[k].b); if walls.contains(&a) != walls.contains(&b) { g.joints[k].alive = false; } }
    // the hatch leads to the next room, which is empty here so that only one can burst
    g.rooms[1].p = 0.0;
    g.eye = v(-5.0, 0.0, 3.0);
    let at = g.eye;
    g.nets();
    g.rebuild(0, at);
    assert_eq!(slips(&g), vec![("Burst a pressurised room", 1)]);
    assert!(g.suit > 55.0, "suit {}", g.suit);
}
/// It stands against the top wall, under a shot. With the upper half of the roof off, a tether takes it to the Vault.
#[test] fn the_seed_bank_leaves_past_the_roof() {
    let mut g = ship();
    vent(&mut g);
    for i in kind(&g, true) { lead(&mut g, i, false); }
    // the two boxes that can be reached are fired first, as in a shift
    let e = covered(&g);
    for b in &boxes(&g)[..2] { g.press_box(*b); g.eye = e; assert!(wait(&mut g, HORN + 0.5, |g| g.horn <= 0.0)); wait(&mut g, 1.0, |_| false); }
    let (ramp, bank) = (named(&g, "Works roof")[0], named(&g, "Seed bank")[0]);
    for w in [ramp, bank] { for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == w || g.joints[k].b == w) { g.cut_joint(k); } } }
    let b = g.parts[ramp].body; g.bodies[b].pos = v(40.0, -30.0, -30.0); g.bodies[b].vel = ZERO;
    assert!(g.loose(bank));
    // there is a real way out: down off the shot, back over the sill, up through the gap
    let (b, home) = (g.parts[bank].body, g.ppos(bank));
    for (from, to) in [(ZERO, v(0.0, -0.3, 0.0)), (v(0.0, -0.3, 0.0), v(0.0, -0.3, 3.98)), (v(0.0, -0.3, 3.98), v(0.0, 3.6, 3.98))] {
        for k in 0..=40 {
            g.bodies[b].pos = home + from + (to - from) * (k as f32 / 40.0);
            let mut pts = vec![];
            for q in &g.parts[bank].prims { let mut l = vec![]; q.samples(&mut l); pts.extend(l.iter().map(|x| g.world(bank, q.pos + q.rot.rot(*x)))); }
            let hit = g.parts.iter().enumerate().filter(|(i, o)| *i != bank && o.alive && !g.loose(*i)).find(|(i, o)| pts.iter().any(|x| { let l = g.local(*i, *x); l.len() < o.radius + 0.1 && o.prims.iter().any(|q| q.sdf(q.rot.inv(l - q.pos)).0 < -0.03) }));
            assert!(hit.is_none(), "{} is in the way at {:?}", hit.unwrap().1.name, g.bodies[b].pos);
        }
    }
    // the player guides it that far by hand, and a tether does the rest
    let (p, whole) = (g.ppos(bank), g.parts[bank].value);
    g.eye = vantage(&g, p, Hit::Part(bank), 9).unwrap();
    aim_at(&mut g, p); g.step(); g.press_tether();
    assert!(g.pending.is_some());
    let mut r = Rng(4);
    let e = (0..20000).map(|_| v(r.r(5.0, 25.0), r.r(-10.0, 15.0), r.r(-10.0, 25.0))).find(|&e| sdf(&g, e) > 1.0 && g.cast(e, (g.bays[2].pos - e).norm(), 80.0, true).hit == Hit::Bay(2)).unwrap();
    g.eye = e; let t = g.bays[2].pos; aim_at(&mut g, t); g.vel = ZERO; g.step(); g.press_tether();
    assert_eq!(g.tethers.len(), 1);
    assert!(wait(&mut g, 60.0, |g| !g.parts[bank].alive), "the seed bank is stuck at {:?}", g.ppos(bank));
    assert!(g.paid >= whole * 0.95 && g.jobs[0] > 0, "paid {} of {whole}", g.paid);
}
#[test] fn the_three_shots_come_out_and_go_to_the_vault() {
    let mut g = ship();
    vent(&mut g);
    for i in kind(&g, true) {
        lead(&mut g, i, false);
        g.press_charge(i);
        assert!(g.loose(i));
        let b = g.parts[i].body;
        assert!(!g.live_load(b, 2), "a drawn shot was refused by the Vault");
    }
    assert_eq!(cost(&g, "Set off a charge"), 0);
}

// ---- what the third review found ----
/// Clear places to cut a clamp from, with the smallest blade, and whether that cut would also part the firing line.
fn views(g: &mut Game, k: usize, n: usize) -> (usize, usize) {
    let at = g.jpos(k);
    let mut r = Rng(11);
    let (mut seen, mut bad) = (0, 0);
    for _ in 0..4000 {
        if seen == n { break; }
        let e = at + r.dir() * r.r(1.5, 5.0);
        if sdf(g, e) < 0.6 || g.cast(e, (at - e).norm(), 9.0, false).hit != Hit::Joint(k) { continue; }
        g.eye = e; g.vel = ZERO; aim_at(g, at);
        for turned in [false, true] { if g.turned != turned { g.key(14, true); g.key(14, false); } for _ in 0..4 { g.step(); } seen += 1; if g.orphans(&g.marked) > 0 { bad += 1; } }
    }
    (seen, bad)
}
#[test] fn cutting_the_beam_leaves_the_line_alone() {
    let mut g = ship();
    let ks: Vec<usize> = (0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; g.parts[j.a].name == "Carry beam" && g.parts[j.b].name == "Carry beam" || g.parts[j.a].name == "Saddle" && g.parts[j.b].name == "Carry beam" }).collect();
    assert_eq!(ks.len(), 12);
    let (mut seen, mut bad) = (0, 0);
    for k in ks { let (s, b) = views(&mut g, k, 16); println!("{:?}: {b} of {s}", g.jpos(k)); seen += s; bad += b; }
    assert!(seen > 100 && bad * 25 <= seen, "{bad} of {seen} cuts also part the firing line");
}
#[test] fn a_cut_line_can_be_joined_again() {
    let mut g = ship();
    let runs = named(&g, "Firing cable");
    let k = (0..g.joints.len()).find(|&k| g.joints[k].line == Line::Firing && [g.joints[k].a, g.joints[k].b].iter().all(|i| runs.contains(i))).unwrap();
    let off = g.orphans(&[k]);
    assert!(off > 3);
    g.cut_joint(k);
    g.step();
    assert_eq!(g.on_line().len(), 19 - off);
    let i = g.joints[k].a;
    use_part(&mut g, i);
    assert_eq!(g.on_line().len(), 19);
}
#[test] fn shots_behind_walls_are_unplugged_and_warmed_from_inside_only() {
    let g = ship();
    let mut hidden = 0;
    for s in kind(&g, true) {
        let at = g.ppos(s);
        // the third shot hangs outside, where anyone can see it
        let out = at.off(Z).norm();
        if g.cast(at + out * 6.0, -out, 8.0, false).hit == Hit::Part(s) { continue; }
        hidden += 1;
        let r = g.rooms.iter().position(|r| r.has(at - out * 0.3)).unwrap();
        let lead = (0..g.joints.len()).find(|&k| g.joints[k].line == Line::Firing && (g.joints[k].a == s || g.joints[k].b == s)).unwrap();
        let wire = g.joints[lead].a + g.joints[lead].b - s;
        for j in g.joints.iter().filter(|j| j.line == Line::Firing && (j.a == wire || j.b == wire)) { assert!(g.rooms[r].has(j.pos - out * 0.2), "a plug on the shot in the {} is outside at {:?}", g.rooms[r].name, j.pos); }
        for j in g.joints.iter().filter(|j| j.a != s && j.b != s && !g.rooms.iter().any(|r| r.has(j.pos - (j.pos - v(0.0, 0.0, j.pos.z)).norm() * 0.5))) { assert!((j.pos - at).len() > HEAT + 0.15, "{} / {} is {:.2} m from a shot nobody can see", g.parts[j.a].name, g.parts[j.b].name, (j.pos - at).len()); }
    }
    assert_eq!(hidden, 2);
}
#[test] fn nobody_presses_the_box_and_stays_there() {
    let g = ship();
    let b = boxes(&g)[0];
    let on = g.on_box(b).into_iter().filter(|&i| !g.is_shot(i)).collect::<Vec<_>>();
    let (at, mut r) = (g.ppos(b), Rng(3));
    let (mut n, mut hid) = (0, 0);
    for _ in 0..60000 { if n == 1500 { break; } let e = at + r.dir() * r.r(0.8, 5.9); if sdf(&g, e) > 0.55 && g.cast(e, (at - e).norm(), 6.0, false).hit == Hit::Part(b) { n += 1; hid += on.iter().all(|&i| !g.exposed(i, e)) as usize; } }
    assert!(n == 1500 && hid <= 15, "{hid} of {n} places beside the box are already safe");
}
#[test] fn the_shield_is_too_wide_until_it_is_cut_down() {
    let mut g = ship();
    vent(&mut g);
    for i in kind(&g, true) { lead(&mut g, i, false); }
    let e = covered(&g);
    fire_from(&mut g, e);
    let (hub, stay) = (named(&g, "Shield hub")[0], named(&g, "Shield stay")[0]);
    for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == stay || g.joints[k].b == stay) { g.cut_joint(k); } }
    assert!(g.loose(hub), "something else holds the shield");
    assert!(g.too_wide(g.parts[hub].body));
    for k in 0..g.joints.len() { let j = &g.joints[k]; if j.alive && (j.a == hub || j.b == hub) && g.parts[j.a].name != "Shield cap" && g.parts[j.b].name != "Shield cap" { g.cut_joint(k); } }
    assert!(g.loose(hub) && !g.too_wide(g.parts[hub].body), "still {:.1} m", g.bodies[g.parts[hub].body].radius);
}
#[test] fn the_last_bolt_on_a_full_sleeve_says_so() {
    let mut g = ship();
    let t = named(&g, "Trunk")[1];
    let p = g.parts[t].param;
    let mine: Vec<usize> = (p[0] as usize..(p[0] + p[1]) as usize).map(|b| (0..g.joints.len()).find(|&k| g.joints[k].line == Line::None && (g.joints[k].a == b || g.joints[k].b == b)).unwrap()).collect();
    for &k in &mine[1..] { assert_eq!(g.sleeve_air(&[k]), 0.0); g.joints[k].alive = false; }
    assert!(g.sleeve_air(&mine[..1]) > 0.9);
    vent(&mut g);
    assert_eq!(g.sleeve_air(&mine[..1]), 0.0);
}
#[test] fn the_box_and_a_valve_are_in_view_at_the_start() {
    let g = ship();
    let f = g.fwd();
    let see = |r| roles(&g, r).into_iter().filter(|&i| { let d = g.ppos(i) - g.eye; d.norm().dot(f) > 0.82 && d.len() < 30.0 && g.cast(g.eye, d.norm(), 60.0, true).hit == Hit::Part(i) }).count();
    assert!(see(Role::Firing) == 1 && see(Role::AirValve) >= 1, "box {}, valves {}", see(Role::Firing), see(Role::AirValve));
}

// ---- what the fourth review found ----
/// Three tiles, their rim and its rib come away together, so the shield is six petals and not eighteen tiles.
#[test] fn a_petal_of_the_shield_leaves_in_one_piece() {
    let mut g = ship();
    let hub = named(&g, "Shield hub")[0];
    let rim = named(&g, "Shield rim")[0];
    let near = |g: &Game, i: usize| g.joints.iter().filter(|j| j.alive && (j.a == i || j.b == i)).map(|j| j.a + j.b - i).collect::<Vec<_>>();
    let mine = near(&g, rim);
    let cuts: Vec<usize> = (0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; j.alive && (j.a == hub && mine.contains(&j.b) || j.b == hub && mine.contains(&j.a)) }).collect();
    assert_eq!(cuts.len(), 4);
    for k in cuts { g.cut_joint(k); }
    let b = g.parts[rim].body;
    let got: Vec<&str> = g.parts.iter().filter(|p| p.alive && p.body == b).map(|p| p.name).collect();
    assert!(g.loose(rim) && got.iter().filter(|n| **n == "Shield tile").count() == 3 && got.len() == 5, "{got:?}");
    assert!(!g.too_wide(b));
}
/// The bolts and the shots matter: a good part of the ship cannot be had by cutting only where no charge is near.
#[test] fn the_charges_hold_a_good_part_of_the_ship() {
    let mut g = ship();
    for r in &mut g.rooms { r.p = 0.0; }
    let ids = g.charge_ids();
    let far: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].line != Line::Firing && ids.iter().all(|&i| (g.ppos(i) - g.jpos(k)).len() >= HEAT + 0.05)).collect();
    for k in far { if g.joints[k].alive { g.cut_joint(k); } }
    let held: f32 = (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.joints.iter().any(|j| j.alive && j.line != Line::Firing && (j.a == i || j.b == i))).map(|i| g.parts[i].value).sum();
    println!("held by what is near a charge: {:.1}%", held / g.total * 100.0);
    assert!(held / g.total > 0.22);
}
/// A whole building does not go into a bay ten metres across.
#[test] fn a_whole_building_is_too_wide() {
    for (n, lo, hi) in [("Works floor", -11.0f32, -5.9f32), ("Homes floor", -5.0, -0.2)] {
        let mut g = ship();
        vent(&mut g);
        for i in 0..g.joints.len() {
            let j = &g.joints[i];
            if !j.alive { continue; }
            let inside = |i: usize| { let p = &g.parts[i]; (lo..hi).contains(&p.pos.z) && !["Saddle", "Carry beam", "Trunk", "Release bolt", "Bolt lead", "Firing cable"].contains(&p.name) };
            if inside(j.a) != inside(j.b) { g.cut_joint(i); }
        }
        let f = named(&g, n)[0];
        assert!(g.loose(f) && g.too_wide(g.parts[f].body), "{n}: {:.1} m", g.bodies[g.parts[f].body].radius);
    }
}

// ---- what the fifth review found ----
/// A sleeve that slides free is heard, once each, and a pump is heard only while its room holds air.
#[test] fn the_sleeve_and_the_machines_make_a_sound() {
    let mut g = ship();
    let loud = |g: &Game| g.hums().map(|(_, k)| k.fract()).collect::<Vec<_>>();
    assert!(loud(&g).len() == 3 && loud(&g).iter().all(|&k| k > 0.5), "{:?}", loud(&g));
    vent(&mut g);
    assert!(loud(&g).iter().all(|&k| k < 0.1), "{:?}", loud(&g));
    let trunk = (0..g.parts.len()).find(|&i| g.parts[i].role == Role::Sleeve).unwrap();
    let p = g.parts[trunk].param;
    g.ev.clear();
    for k in p[0] as usize..(p[0] + p[1]) as usize { for j in 0..g.joints.len() { if g.joints[j].alive && (g.joints[j].a == k || g.joints[j].b == k) { g.cut_joint(j); } } }
    g.sleeves();
    assert_eq!(g.ev.iter().filter(|e| e.name == "slide").count(), 1);
}

// ---- what the sixth review found ----
/// The box says when firing would burst something, and stops saying it once the rooms are empty or the leads are off.
#[test] fn the_box_knows_when_the_sleeves_are_full() {
    let mut g = ship();
    let b = boxes(&g);
    assert!(g.sleeves_full(b[0]) && g.sleeves_full(b[1]) && !g.sleeves_full(b[2]), "two boxes hold a full sleeve and the shield has none");
    for i in kind(&g, false) { let z = g.ppos(i).z; if (-7.0..2.0).contains(&z) { lead(&mut g, i, false); } }
    assert!(b.iter().all(|&i| !g.sleeves_full(i)), "the middle bolts still hold them");
    let mut g = ship();
    vent(&mut g);
    assert!(b.iter().all(|&i| !g.sleeves_full(i)));
}
/// A bay hands back what is too wide for it: nothing is paid, the player is told, and it comes out again.
#[test] fn a_bay_refuses_what_is_too_wide() {
    let mut g = ship();
    vent(&mut g);
    let f = named(&g, "Works floor")[0];
    let held = |g: &Game, i: usize| { let p = &g.parts[i]; (-11.0..-5.9).contains(&p.pos.z) && !["Saddle", "Carry beam", "Trunk", "Release bolt", "Bolt lead", "Firing cable"].contains(&p.name) };
    let set: Vec<bool> = (0..g.parts.len()).map(|i| held(&g, i)).collect();
    for k in 0..g.joints.len() { let (a, b) = (g.joints[k].a, g.joints[k].b); if set[a] != set[b] { g.cut_joint(k); } }
    let b = g.parts[f].body;
    assert!(g.loose(f) && g.too_wide(b));
    // a tether will not take it either
    g.eye = v(0.0, 40.0, 0.0);
    let bay = (g.bays[0].pos, g.bays[0].dir);
    for i in 0..g.bodies.len() { if i != b { g.bodies[i].vel = ZERO; } }
    (g.bodies[b].pos, g.bodies[b].vel) = (bay.0, bay.1 * -1.0);
    g.tethers.push(Tether::new(End::Part(f, ZERO), End::Bay(0)));
    g.msgs.clear();
    let was = g.save.money;
    g.step();
    assert!(g.bodies[b].alive && g.save.money == was && g.intake.is_empty());
    assert!(g.tethers.is_empty() && g.msgs.iter().any(|m| m.0.contains("Too wide for the bay")));
    assert!(g.bodies[b].vel.dot(bay.1) > 2.0, "it goes back out");
}
/// Machines are heard on this ship alone, and not once they are cut free.
#[test] fn only_fixed_machines_hum() {
    for s in 0..6 { let mut g = Game::new(); g.start(s); assert_eq!(g.hums().count(), 0); }
    let mut g = ship();
    let i = named(&g, "Water pump")[0];
    for k in 0..g.joints.len() { if g.joints[k].a == i || g.joints[k].b == i { g.cut_joint(k); } }
    assert!(g.loose(i) && g.hums().count() == 2);
}
/// What the page is told, read the way the page reads it.
#[test] fn the_page_is_told_what_a_shot_is_and_what_a_bolt_holds() {
    use ship_wrecker as x;
    let read = |dt: f32| { x::tick(dt, 0); std::str::from_utf8(unsafe { std::slice::from_raw_parts(x::json_ptr(), x::json_len()) }).unwrap().to_string() };
    x::init();
    let save = b"1,0,0,0,0,0,0,0,0,0,0,0,0,0,127";
    unsafe { std::ptr::copy_nonoverlapping(save.as_ptr(), x::in_ptr() as *mut u8, save.len()); }
    x::load_ext(save.len());
    x::start(6);
    let g = ship();
    // stand all round something, look at it, and wait for the page to be told a thing
    let round = |at: V3, want: &str| { let mut r = Rng(3); (0..4000).map(|_| at + r.dir() * r.r(1.5, 3.0)).filter(|&e| sdf(&g, e) > 0.4).take(300).find_map(|e| { x::debug_view(e.x, e.y, e.z, at.x, at.y, at.z); let s = read(0.06); s.contains(want).then_some(s) }) };
    let said = [true, false].iter().flat_map(|&t| kind(&g, t)).find_map(|i| round(g.ppos(i), "\"hot\":[")).expect("the page is told a charge is close to the blade");
    assert!(said.contains("\"hot\":[\"Parachute shot\"") || said.contains("\"hot\":[\"Release bolt\""), "{said}");
    assert!(!said.contains("\"hold\":"));
    // fired with the shots still on: the player reads this ship's word for them
    let b = boxes(&g)[1];
    let used = { let at = g.ppos(b); let mut r = Rng(4); (0..4000).map(|_| at + r.dir() * r.r(1.0, 2.0)).filter(|&e| sdf(&g, e) > 0.4).take(300).any(|e| { x::debug_view(e.x, e.y, e.z, at.x, at.y, at.z); if !read(0.02).contains("Fire the line") { return false; } x::key(13, 1); let s = read(0.02); x::key(13, 0); !s.contains("\"horn\":0.0") }) };
    assert!(used);
    x::debug_view(0.0, 60.0, 0.0, 0.0, 0.0, 0.0);
    let all: String = (0..140).map(|_| read(0.05)).collect();
    assert!(!all.contains("survey shot") && all.contains("went off"), "{:?}", all.match_indices("\"msgs\":[[").map(|(i, _)| &all[i..(i + 300).min(all.len())]).collect::<Vec<_>>());
    assert!(all.contains("parachute shot went off") && !all.contains("survey shot"));
}
/// The last bolt on a full sleeve is holding air back, and the page says how much.
#[test] fn the_last_bolt_on_a_full_sleeve_is_named_to_the_page() {
    let mut g = ship();
    let c = named(&g, "Trunk")[0];
    assert!(g.sleeve_air(&[]) == 0.0 && !g.loose(c));
    let bolts = kind(&g, false);
    let of = |g: &Game, i: usize| (0..g.joints.len()).filter(|&k| g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i)).collect::<Vec<_>>();
    // every seam of every bolt at once must count as the last one; one bolt alone must not
    let every: Vec<usize> = bolts.iter().flat_map(|&i| of(&g, i)).collect();
    assert!(g.sleeve_air(&every) > 0.9 && g.sleeve_air(&of(&g, bolts[0])) == 0.0);
    vent(&mut g);
    assert!(g.sleeve_air(&every) < 0.05);
}

// ---- what the seventh review found ----
/// Between two buildings the player is in no room, and a hatch must still name what is behind it and not what was left.
#[test] fn a_hatch_names_the_room_beyond_it_from_both_sides() {
    let mut g = ship();
    for (hatch, z, near, far) in [("Homes hatch", -4.25f32, "works, 0 kPa", "bunk hall, 40 kPa"), ("Hall hatch", 1.55, "bunk hall, 40 kPa", "landing hall, 81 kPa")] {
        let i = named(&g, hatch)[0];
        for (e, want) in [(v(0.0, 0.0, z - 1.2), far), (v(0.0, 0.0, z + 1.4), near)] {
            g.eye = e;
            let at = g.ppos(i); aim_at(&mut g, at); g.step(); g.eye = e; g.vel = ZERO; g.step();
            for (n, p) in [(0, 0.0), (1, 0.4), (2, 0.6), (3, 0.8)] { g.rooms[n].p = p; }
            assert_eq!(g.usable(), Some((i, format!("Open the door to the {want}"))), "{hatch} from {e:?}");
        }
        assert!(g.in_sleeve(v(0.0, 0.0, z - 1.2)).is_some());
    }
    assert!(g.in_sleeve(v(0.0, 2.0, -5.4)).is_none());
}
/// The lead of a hidden shot leaves the line at the line, not in the air beside it.
#[test] fn every_stub_starts_on_its_line() {
    let g = ship();
    let mut n = 0;
    for i in named(&g, "Bolt lead") {
        let p = &g.parts[i];
        for (k, q) in p.prims.iter().enumerate() {
            let ends = [q.pos + q.rot.rot(Z) * q.half.z, q.pos - q.rot.rot(Z) * q.half.z];
            let near = p.prims.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, o)| ends.iter().map(|e| o.sdf(o.rot.inv(*e - o.pos)).0).fold(9.0f32, f32::min)).fold(9.0f32, f32::min);
            assert!(near < 0.02, "a piece of lead {:?} hangs {near:.2} m off the rest", p.pos + q.pos);
            n += 1;
        }
    }
    assert!(n > 20);
}
/// The third box stands behind the seed bank, so the shield can only be fired once the prize is out.
#[test] fn the_last_box_is_behind_the_seed_bank() {
    let mut g = ship();
    vent(&mut g);
    let (last, bank) = (boxes(&g)[2], named(&g, "Seed bank")[0]);
    let at = g.ppos(last);
    let seen = |g: &Game| { let mut r = Rng(8); (0..60000).filter(|_| { let e = at + r.dir() * r.r(0.4, 6.0); sdf(g, e) > 0.4 && { let a = g.cast(e, (at + r.dir() * 0.25 - e).norm(), 6.0, false); a.part == Some(last) && g.parts[last].prims[0].sdf(g.local(last, a.p)).0 < 0.05 } }).count() };
    assert_eq!(seen(&g), 0, "the box can be used past the seed bank");
    for k in 0..g.joints.len() { if g.joints[k].a == bank || g.joints[k].b == bank { g.cut_joint(k); } }
    let b = g.parts[bank].body; g.bodies[b].pos = v(40.0, -30.0, -30.0); g.bodies[b].vel = ZERO;
    assert!(seen(&g) > 200);
}
/// Five bolts are all that holds the heat shield. When they go it backs away in one piece.
#[test] fn the_shield_backs_away_when_its_bolts_go() {
    let mut g = ship();
    vent(&mut g);
    for i in kind(&g, true) { lead(&mut g, i, false); }
    let (hub, e) = (named(&g, "Shield hub")[0], covered(&g));
    let z = g.ppos(hub).z;
    assert!(!g.loose(hub));
    let b = boxes(&g)[2];
    g.press_box(b); g.eye = e;
    wait(&mut g, HORN + 4.0, |_| false);
    assert!(g.loose(hub) && g.bodies[g.parts[hub].body].vel.z < -0.3 && g.ppos(hub).z < z - 0.8, "{:?} from {z}", g.ppos(hub));
    assert!(g.slips.is_empty(), "{:?}", slips(&g));
}
/// A folded leg is held down against its spring: cut free, it kicks away from the hull.
#[test] fn a_folded_leg_springs_out() {
    let mut g = ship();
    vent(&mut g);
    let l = named(&g, "Works leg")[0];
    let out = { let p = g.ppos(l); v(p.x, p.y, 0.0).norm() };
    assert!(g.parts[l].load);
    g.eye = v(0.0, 0.0, 40.0);
    for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == l || g.joints[k].b == l) { g.cut_joint(k); } }
    assert!(g.bodies[g.parts[l].body].vel.dot(out) > 0.5);
}
