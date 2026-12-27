//! Radiation: time, distance and what stands between. Honest Shadow's source, its shields and its way home.
mod common;
use common::*;
use ship_wrecker::{math::*, rays::*, ships::{shadow::*, *}, sim::*, *};

const NONE: usize = usize::MAX;
const DESK: V3 = v(1.0, 0.3, 5.0);
const FILM: V3 = v(1.42, 0.42, 8.4);
/// Seconds a player could stay at a point.
fn stay(g: &Game, p: V3) -> f32 { 1.0 / g.dose_at(p, NONE).max(1e-9) }
/// Put the source at one of its stops.
fn put(g: &mut Game, stop: usize) {
    let p = PATH[STOPS[stop]];
    let t = (0..g.parts.len()).filter(|&i| g.parts[i].role == Role::GuideTube).min_by(|&a, &b| g.parts[a].sdf(p).0.total_cmp(&g.parts[b].sdf(p).0)).unwrap();
    g.rad.part = Some(t); g.rad.at = g.local(t, p); g.rad.s = mile(STOPS[stop]);
}
fn named(g: &Game, n: &str) -> usize { g.parts.iter().position(|p| p.alive && p.name == n).unwrap() }
fn cut_off(g: &mut Game, i: usize) { for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i) { g.cut_joint(k); } } }
fn hold(g: &mut Game, at: V3, secs: f32) { for _ in 0..(secs * 60.0) as usize { g.eye = at; g.vel = ZERO; g.step(); } }

#[test] fn twice_the_distance_is_a_quarter_of_the_dose_and_metal_multiplies() {
    let mut g = fresh(5, 0);
    let k = named(&g, "Wall slab");
    cut_off(&mut g, k);
    for p in &mut g.parts { if p.role != Role::GuideTube { p.alive = false; } }
    let s = g.source().unwrap();
    let d = v(-0.3, 1.0, 0.2).norm();
    let at = |g: &Game, r: f32| g.dose_at(s + d * r, NONE);
    assert!((at(&g, 1.0) * STAY - 1.0).abs() < 1e-3);
    assert!((at(&g, 3.0) / at(&g, 6.0) - 4.0).abs() < 1e-3);
    // put one slab in the way, wherever it is and however it is turned: only what is behind it goes dark
    let open = at(&g, 6.0);
    g.parts[k].alive = true;
    let b = g.parts[k].body;
    for turn in [0.0f32, 0.4, 1.1] {
        g.bodies[b].fixed = false;
        g.bodies[b].rot = Q::axes(v(d.y, -d.x, 0.0).norm(), d.cross(v(d.y, -d.x, 0.0).norm()), d).mul(Q::axis(v(1.0, 0.0, 0.0), turn));
        g.bodies[b].pos = ZERO;
        let off = g.ppos(k);
        g.bodies[b].pos = s + d * 3.0 - off;
        assert!((at(&g, 6.0) / open - 0.01).abs() < 1e-3, "turned {turn}: {}", at(&g, 6.0) / open);
        assert!((at(&g, 1.5) * STAY * 2.25 - 1.0).abs() < 1e-2, "in front of the slab");
    }
}
#[test] fn the_wall_keeps_the_hull_dark_until_someone_cuts_it() {
    let mut g = fresh(5, 0);
    for stop in [0, 1] {
        put(&mut g, stop);
        for p in [DESK, FILM, v(0.0, 0.0, 12.5), v(0.0, 0.0, 16.0)] { assert!(stay(&g, p) > 3600.0, "stop {stop}, {p:?}: {:.0} s", stay(&g, p)); }
    }
    // the keel shades the wall as well: a player who leaves its frames standing has them for cover
    put(&mut g, 0);
    let mut h = fresh(5, 0);
    clear(&mut h, "Torn plate"); clear(&mut h, "Slipped slab");
    assert!(stay(&h, FILM) * FOG > 600.0, "the frames give no cover: {:.0} s", stay(&h, FILM) * FOG);
    // the slab on the tube is also what shades the desk and the film
    for n in KEEL { clear(&mut g, n); }
    let slip = named(&g, "Slipped slab");
    let was = [stay(&g, DESK), stay(&g, FILM)];
    cut_off(&mut g, slip);
    g.parts[slip].alive = false;
    assert!(was[0] / stay(&g, DESK) > 10.0 && was[1] / stay(&g, FILM) > 10.0, "cutting the slab changed nothing");
    assert!(stay(&g, FILM) * FOG < 120.0, "the film is in no danger: {:.0} s", stay(&g, FILM) * FOG);
    // from the middle cup the same hole hardly matters: that is what the cup is for
    put(&mut g, 1);
    assert!(stay(&g, DESK) > 3600.0 && stay(&g, FILM) * FOG > 600.0);
}
#[test] fn standing_in_the_beam_ends_the_shift_and_standing_behind_lead_does_not() {
    let mut g = fresh(5, 4);
    let lit = v(-6.0, 2.0, -11.5);
    let t = stay(&g, lit);
    assert!(t > 3.0 && t < 60.0, "{t}");
    hold(&mut g, lit, t * 0.6);
    assert!(g.phase == Phase::Play && (g.rad.dose - 0.6).abs() < 0.05, "{}", g.rad.dose);
    assert_eq!((g.slips.len(), g.slips[0].count), (1, (g.rad.dose * 20.0) as u32), "dose costs safety one for one");
    assert_eq!(g.safety(), 100 - g.slips[0].count * 5, "{:?}", g.score());
    let had = g.rad.dose;
    hold(&mut g, DESK, 5.0);
    assert!(g.rad.dose - had < 0.002, "dose behind the wall");
    hold(&mut g, lit, t * 0.6);
    assert!(g.phase == Phase::Done && g.towed.contains("dose limit"), "{:?} {}", g.phase, g.towed);
}
/// Cut loose everything of one name and take it away.
fn clear(g: &mut Game, n: &str) { for i in 0..g.parts.len() { if g.parts[i].alive && g.parts[i].name == n { cut_off(g, i); g.parts[i].alive = false; } } }
const KEEL: [&str; 5] = ["Torn plate", "Keel plate", "Keel floor", "Keel frame", "Squeezed frame"];
const JAMS: [&str; 5] = ["Broken block", "Torn plate", "Keel floor", "Squeezed frame", "Slipped slab"];
#[test] fn each_jam_stops_the_source_until_it_is_hauled_clear() {
    let mut g = fresh(5, 0);
    let (mid, home) = (mile(STOPS[1]), mile(STOPS[2]));
    // cutting is not enough: a freed piece lies where it was until someone takes it away
    let jams = roles(&g, Role::Jam);
    assert_eq!(jams.len(), 13);
    for &i in &jams {
        // this one alone on the tube
        g = fresh(5, 0);
        for &j in &jams { if j != i { g.parts[j].alive = false; } }
        let goal = if g.parts[i].param[0] < mid { mid } else { g.rad.s = mid; home };
        let word = match g.parts[i].name { "Broken block" => "lead block", "Slipped slab" => "slab of the wall", _ => "customer's keel" };
        assert!(g.stuck(goal).is_some_and(|w| w.contains(word)), "{word}: {:?}", g.stuck(goal));
        g.parts[i].load = false;
        cut_off(&mut g, i); calm(&mut g);
        hold(&mut g, v(0.0, 80.0, 0.0), 1.0);
        assert!(g.stuck(goal).is_some_and(|w| w.contains("Haul it clear")), "{word} cleared itself: {:?}", g.stuck(goal));
        haul_jams(&mut g);
        assert!(g.stuck(goal).is_none(), "{:?}", g.stuck(goal));
    }
    // no tube, no winding
    let mut h = fresh(5, 0);
    for n in JAMS { clear(&mut h, n); }
    let k = (0..h.joints.len()).find(|&k| { let j = &h.joints[k]; h.parts[j.a].role == Role::GuideTube && h.parts[j.b].role == Role::GuideTube }).unwrap();
    let (a, c) = (h.joints[k].a, h.joints[k].b); h.parts[if a == h.rad.part.unwrap() { c } else { a }].alive = false;
    assert!(h.stuck(home).unwrap().contains("cut"));
}
#[test] fn the_motor_winds_by_itself_and_the_crank_needs_a_hand_on_it() {
    let run = |power: bool, near: bool| {
        let mut g = fresh(5, 0);
        for n in JAMS { clear(&mut g, n); }
        if !power { for b in roles(&g, Role::Breaker) { g.parts[b].on = false; } g.nets(); }
        let i = roles(&g, Role::WindIn)[0];
        use_part(&mut g, i);
        assert!(g.rad.goal.is_some());
        let at = if near { DESK } else { v(0.0, 60.0, 0.0) };
        let mut t = 0.0;
        while g.rad.goal.is_some() && t < 40.0 { hold(&mut g, at, 0.1); t += 0.1; }
        t
    };
    let (motor, crank) = (run(true, false), run(false, true));
    assert!(motor < 8.0 && crank > motor * 2.5 && crank < 24.0, "{motor} {crank}");
    assert!(run(false, false) >= 40.0, "the crank turned itself");
}
#[test] fn the_whole_procedure_makes_every_place_safe() {
    let mut g = fresh(5, 4);
    home_source(&mut g);
    assert!(g.rad.home && g.plugged());
    for p in [DESK, FILM, v(-1.0, 1.0, -3.0), v(-6.0, 2.0, -11.0), v(4.0, 0.0, -12.0)] { assert!(stay(&g, p) > 1200.0, "{p:?}: {:.0} s", stay(&g, p)); }
    for d in [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.3), v(-0.8, 0.6, 1.0), v(0.3, 0.9, -0.9), v(0.0, 1.0, 0.75), v(0.7, 0.7, 0.75)] { let p = v(-0.9, -0.55, 0.38) + d; assert!(stay(&g, p) > 1200.0, "beside the closed flask at {d:?}: {:.0} s", stay(&g, p)); }
    // the flask is open behind: take the plug off and its beam is there
    let behind = v(-0.9, -0.5, 1.75);
    let was = stay(&g, behind);
    let p = named(&g, "Flask plug"); cut_off(&mut g, p); g.parts[p].alive = false;
    assert!(was / stay(&g, behind) > 50.0, "{was} {}", stay(&g, behind));
}
#[test] fn film_fogs_in_the_light_and_keeps_in_the_dark() {
    let mut g = fresh(5, 0);
    let paid = |g: &Game| g.parts.iter().filter(|p| p.role == Role::Film).map(|p| p.value).sum::<f32>();
    let was = paid(&g);
    let far = v(0.0, 70.0, 0.0);
    hold(&mut g, far, 60.0);
    assert_eq!(paid(&g), was);
    for n in KEEL { clear(&mut g, n); }
    clear(&mut g, "Slipped slab");
    for _ in 0..6 { if paid(&g) < was * 0.3 { break; } hold(&mut g, far, 60.0); g.rad.dose = 0.0; }
    assert!(paid(&g) < was * 0.3 && g.parts.iter().any(|p| p.name == "Fogged film"));
}
/// The way round the hazard: cut the tube with the source inside and tow it off. It has to cost more than doing it right.
#[test] fn towing_the_bare_source_away_never_pays() {
    let end = |skip: bool| {
        let mut g = fresh(5, 4);
        g.rad = Rad { home: !skip, ..g.rad.clone() };
        if !skip { let f = roles(&g, Role::Flask)[0]; g.rad.part = Some(f); }
        for r in &mut g.rooms { r.p = 0.0; }
        for p in &mut g.parts { p.on = p.role == Role::Door; if p.role != Role::Tank && p.role != Role::Film { p.content = 0.0; } }
        g.nets();
        let keep = |g: &Game, k: usize| { let r = [g.parts[g.joints[k].a].role, g.parts[g.joints[k].b].role]; r.contains(&Role::Plug) && r.contains(&Role::Flask) };
        for k in 0..g.joints.len() { if g.joints[k].alive && !keep(&g, k) { g.cut_joint(k); } }
        // the tube with the source in it goes first
        let mut order: Vec<usize> = (0..g.parts.len()).collect();
        order.sort_by_key(|&i| (g.rad.part != Some(i), i));
        for i in order { if g.phase != Phase::Play || !g.parts[i].alive { continue; } let (b, k) = (g.parts[i].body, g.parts[i].bay as usize); g.bodies[b].pos = g.bays[k].pos; (g.eye, g.vel) = (v(0.0, 80.0, 0.0), ZERO); g.step(); }
        // two minutes saved by not going near the handle
        g.clock = if skip { 780.0 } else { 900.0 };
        (g.score().iter().sum::<u32>(), g.paid, g.slips.iter().map(|s| s.name).collect::<Vec<_>>())
    };
    let (right, wrong) = (end(false), end(true));
    println!("{right:?} {wrong:?}");
    assert!(right.2.is_empty() && right.0 > wrong.0 + 80 && right.1 > wrong.1 * 1.03);
}
#[test] fn rings_show_only_what_a_cut_would_light() {
    let mut g = fresh(5, 4);
    // from behind a torn plate, inside the keel
    let s = g.parts.iter().position(|p| p.name == "Torn plate").unwrap();
    let t = g.ppos(s);
    let e = vantage(&g, t, Hit::Part(s), 9).expect("a view of the slab");
    let mut rings = 0;
    for _ in 0..240 { g.eye = e; g.vel = ZERO; aim_at(&mut g, t); g.step(); for m in g.rad.motes.clone() { let now = g.dose_at(m.p, NONE); if m.ghost { rings += 1; assert!(m.rate > now * 4.0); } else { assert!(now > 0.001); } } }
    assert!(rings > 0, "nothing showed what the slab holds back");
    assert_eq!(g.rad.shade, 1);
}
/// Aim at a named part from any clear spot and hold it there for a while.
fn stare(g: &mut Game, i: usize, seed: u32) -> bool {
    let t = g.ppos(i);
    let Some(e) = vantage(g, t, Hit::Part(i), seed) else { return false };
    for _ in 0..60 { g.eye = e; g.vel = ZERO; aim_at(g, t); g.step(); }
    g.aim.part == Some(i)
}
#[test] fn the_label_on_a_shield_tells_the_truth() {
    // the slab on the tube: with the keel in front of it, cutting it lights nothing yet; with the keel gone it lights the film
    let (mut a, mut b) = (fresh(5, 4), fresh(5, 4));
    let i = named(&a, "Slipped slab");
    for n in KEEL { clear(&mut b, n); }
    let mut seen = 0;
    for seed in 1..6 {
        a.rad.dose = 0.0; b.rad.dose = 0.0;
        if stare(&mut a, i, seed) { seen += 1; assert!(!a.rad.film, "the keel still covers the film"); }
        if stare(&mut b, i, seed) { seen += 1; assert!(b.rad.film && b.rad.shade == 1, "film {} shade {}", b.rad.film, b.rad.shade); }
    }
    assert!(seen > 4, "{seen}");
    // every shield in view, checked against a fuller look behind it than the game takes
    let mut g = fresh(5, 4);
    let s = g.source().unwrap();
    let mut told = [0; 3];
    for i in 0..g.parts.len() {
        if !matches!(g.parts[i].name, "Wall slab" | "Keel frame" | "Keel plate" | "Torn plate") || !stare(&mut g, i, 5) { continue; }
        g.rad.dose = 0.0;
        let (r, u, mut lit) = (g.right(), g.up(), 0);
        let mut rng = Rng(9);
        for _ in 0..400 {
            let on = g.aim.p + r * rng.r(-1.1, 1.1) + u * rng.r(-1.1, 1.1);
            let p = on + (on - s).norm() * rng.r(0.3, 6.0);
            let then = g.dose_at(p, i);
            if then > g.dose_at(p, NONE) * 4.0 && then > 0.0012 { lit += 1; }
        }
        told[g.rad.shade as usize] += 1;
        match g.rad.shade { 1 => assert!(lit > 0, "{i} {}", g.parts[i].name), 2 => assert!(lit < 40, "{i} {}: {lit} of 400 would light", g.parts[i].name), _ => panic!("no word on {i} {}", g.parts[i].name) }
    }
    assert!(told[1] > 3 && told[2] > 3, "{told:?}");
}
#[test] fn light_is_drawn_and_runs_away_from_the_source() {
    let mut g = fresh(5, 4);
    let s = g.source().unwrap();
    let e = s + v(-9.0, 5.0, -9.0);
    let mut n = 0;
    for _ in 0..120 { g.eye = e; g.vel = ZERO; aim_at(&mut g, s); g.step(); for m in &g.rad.motes { if !m.ghost { n += 1; assert!(m.d.dot((m.p - s).norm()) > 0.99); } } }
    assert!(n > 60, "{n} streaks in two seconds, looking straight at the source");
}
#[test] fn film_gives_a_warning_before_a_box_is_lost() {
    let mut g = fresh(5, 0);
    for n in KEEL { clear(&mut g, n); }
    clear(&mut g, "Slipped slab");
    g.msgs.clear();
    let mut warned = false;
    for _ in 0..600 {
        g.ev.clear(); hold(&mut g, v(0.0, 70.0, 0.0), 1.0); g.rad.dose = 0.0;
        if g.msgs.iter().any(|m| m.0.contains("film is fogging")) && !warned { warned = true; assert!(g.ev.iter().any(|e| e.name == "dose"), "in silence"); }
        if g.parts.iter().any(|p| p.name == "Fogged film") { assert!(warned, "lost without a word"); return; }
    }
    panic!("nothing fogged");
}
#[test] fn the_source_shines_from_where_it_is_and_winds_both_ways_only_with_its_gear() {
    let mut g = fresh(5, 0);
    for n in JAMS { clear(&mut g, n); }
    let start = g.source().unwrap();
    let (i, o) = (roles(&g, Role::WindIn)[0], roles(&g, Role::WindOut)[0]);
    use_part(&mut g, i);
    let mut last = 0.0;
    for _ in 0..3 { hold(&mut g, v(0.0, 60.0, 0.0), 0.5); let gone = (g.source().unwrap() - start).len(); assert!(gone > last + 0.1, "it did not move: {gone}"); last = gone; }
    while g.rad.goal.is_some() { hold(&mut g, v(0.0, 60.0, 0.0), 0.1); }
    assert!((g.source().unwrap() - PATH[STOPS[1]]).len() < 0.05);
    use_part(&mut g, o);
    while g.rad.goal.is_some() { hold(&mut g, v(0.0, 60.0, 0.0), 0.1); }
    assert!((g.source().unwrap() - start).len() < 0.05, "the way out goes nowhere");
    let w = roles(&g, Role::Winder)[0];
    use_part(&mut g, i);
    cut_off(&mut g, w); g.parts[w].alive = false;
    let at = g.rad.s;
    hold(&mut g, DESK, 2.0);
    assert!((g.rad.s - at).abs() < 1e-3, "wound without its gear");
}
#[test] fn an_open_flask_costs_the_same_left_aboard_or_sent_in() {
    let end = |send: bool| {
        let mut g = fresh(5, 4); g.rad = Rad { part: Some(roles(&g, Role::Flask)[0]), ..home() };
        let p = named(&g, "Flask plug"); cut_off(&mut g, p);
        if send { let f = roles(&g, Role::Flask)[0]; cut_off(&mut g, f); let (b, k) = (g.parts[f].body, g.parts[f].bay as usize); g.bodies[b].pos = g.bays[k].pos; for _ in 0..240 { g.eye = v(0.0, 80.0, 0.0); g.vel = ZERO; g.step(); } }
        g.finish(""); g.safety()
    };
    assert_eq!((end(true), end(false)), (80, 80));
}
#[test] fn the_sixth_ship_saves_without_disturbing_older_saves() {
    let old = "1,7,12000,1,3,7,0,2,5,400,500,600,700,650,31";
    let mut g = Game::new();
    apply_save(&mut g, "900,1,2,0,0,0,0,60,49,50,10,20");
    apply_ext(&mut g, old);
    assert_eq!((g.save.ext.score, g.save.ext.open, g.save.ext.orders[5], g.save.best), ([400, 500, 600, 700, 650, 0], 31, 0, [60, 49, 50, 10, 20, 0]));
    // an older build reads the first fifteen numbers: they must not change
    assert!(save_ext(&g).starts_with(old), "{}", save_ext(&g));
    assert_eq!(save_text(&g).split(',').count(), 12);
    g.save.ext.score[5] = 640; g.save.ext.orders[5] = 5; g.save.best[5] = 88; g.save.ext.open |= 32;
    let (a, b) = (save_text(&g), save_ext(&g));
    let mut h = Game::new();
    apply_save(&mut h, &a); apply_ext(&mut h, &b);
    assert_eq!((h.save.ext.clone(), h.save.best, h.save.money), (g.save.ext.clone(), g.save.best, g.save.money));
    assert!(h.unlocked(5) && b.starts_with(old));
    // a fifth-ship score good enough to open the sixth counts, even if it was made before the sixth was there
    apply_ext(&mut h, "1,7,12000,1,3,7,0,2,5,400,500,600,700,800,31");
    assert!(h.unlocked(5) && h.save.ext.score[4] == 800);
    apply_ext(&mut h, old);
    assert!(!h.unlocked(5));
}
#[test] fn walking_away_from_a_bare_source_is_a_mishap_and_going_home_is_not() {
    let end = |home: bool| { let mut g = fresh(5, 4); if home { g.rad.home = true; g.rad.part = Some(roles(&g, Role::Flask)[0]); } g.paid = g.total * 0.93; g.clock = 900.0; g.finish(""); (g.score().iter().sum::<u32>(), g.safety(), g.save.ext.orders[5]) };
    let (good, bad) = (end(true), end(false));
    assert_eq!((good.1, bad.1), (100, 100 - BARE));
    assert!(good.0 > bad.0 + 100 && good.2 & 4 != 0 && bad.2 & 4 == 0, "{good:?} {bad:?}");
}
#[test] fn a_blade_beside_the_plug_leaves_its_latches_and_a_shot_at_one_does_not() {
    let mut g = fresh(5, 4);
    g.rad = home();
    let latch = |g: &Game| (0..g.joints.len()).filter(|&k| g.joints[k].alive && g.guarded(k)).collect::<Vec<_>>();
    let l = latch(&g);
    assert_eq!(l.len(), 2);
    let near: Vec<usize> = (0..g.joints.len()).filter(|&k| !l.contains(&k) && (g.jpos(k) - g.jpos(l[0])).len() < 1.6).collect();
    let mut shots = 0;
    for k in near { for seed in 1..8 { for turn in [false, true] {
        let mut h = fresh(5, 4); h.rad = home(); h.turned = turn;
        let t = h.jpos(k);
        let Some(e) = vantage(&h, t, Hit::Joint(k), seed) else { continue };
        h.eye = e; h.vel = ZERO; aim_at(&mut h, t);
        h.input.laser = true; h.step();
        if !h.joints[k].alive { shots += 1; assert_eq!(latch(&h).len(), 2, "a shot at another seam opened the flask"); }
    } } }
    assert!(shots > 10, "{shots}");
    let e = vantage(&g, g.jpos(l[0]), Hit::Joint(l[0]), 4).expect("a latch nobody can reach");
    g.eye = e; g.vel = ZERO; let t = g.jpos(l[0]); aim_at(&mut g, t); g.input.laser = true; g.step();
    assert!(!g.joints[l[0]].alive);
}
#[test] fn the_player_hears_when_the_way_home_is_cut_and_when_the_flask_opens() {
    let said = |g: &Game, s: &str| g.msgs.iter().any(|m| m.0.contains(s));
    let mut g = fresh(5, 0); g.msgs.clear();
    hold(&mut g, v(0.0, 60.0, 0.0), 0.5); assert!(!said(&g, "way to wind"));
    let h = roles(&g, Role::WindIn)[0]; cut_off(&mut g, h);
    hold(&mut g, v(0.0, 60.0, 0.0), 0.2); assert!(said(&g, "way to wind"));
    let mut g = fresh(5, 4); home_source(&mut g); g.msgs.clear();
    hold(&mut g, v(0.0, 60.0, 0.0), 0.5); assert!(!said(&g, "open"));
    let p = named(&g, "Flask plug"); cut_off(&mut g, p);
    hold(&mut g, v(0.0, 60.0, 0.0), 0.2); assert!(said(&g, "flask is open"));
}
/// The middle cup throws all its light into one plate of the keel. Take that plate and the far side of the keel is no longer safe.
#[test] fn cutting_the_plate_beside_the_cup_opens_its_beam() {
    let mut g = fresh(5, 4);
    for n in ["Torn plate"] { let near: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].name == n && (g.ppos(i).z + 8.7).abs() < 0.1).collect();
        put(&mut g, 1);
        let inside = v(-2.2, 1.2, -8.7);
        let was = stay(&g, inside);
        assert!(was > 60.0, "{was}");
        for i in near { cut_off(&mut g, i); g.parts[i].alive = false; }
        let now = stay(&g, inside);
        assert!(now < 18.75 * STAY && was / now > 8.0, "{was} {now}");
        // wound back to the tip, the same place is in the shade of the plates ahead
        put(&mut g, 0);
        assert!(stay(&g, inside) > 60.0, "{}", stay(&g, inside));
    }
}

#[test] fn the_spent_source_shines_only_out_of_its_mouth_and_only_once_uncovered() {
    let mut g = fresh(5, 0);
    clear(&mut g, "Guide tube"); g.rad.part = None;
    let pot = named(&g, "Spent source");
    let c = g.ppos(pot);
    let around = |g: &Game| [v(-2.0, 0.0, 0.0), v(0.0, 0.0, 2.2), v(0.0, 0.0, -2.2)].map(|d| g.dose_at(c + d, NONE));
    let up = |g: &Game, r: f32| g.dose_at(c + v(0.0, r, 0.0), NONE);
    assert!(up(&g, 2.0) < 0.003, "the lid lets it through: {}", up(&g, 2.0));
    clear(&mut g, "Store lid");
    let open = up(&g, 1.4);
    assert!(open > 0.05, "open mouth: {open}");
    for d in around(&g) { assert!(d < open / 20.0, "beside the pot: {d} against {open}"); }
    // without its box the pot still shades its sides: only the mouth is dangerous, wherever it points
    clear(&mut g, "Store block");
    for d in around(&g) { assert!(d < open / 20.0, "beside the bare pot: {d} against {open}"); }
    let b = g.parts[pot].body;
    assert!(g.loose(pot), "nothing else holds the pot");
    g.bodies[b].rot = Q::axis(X, 1.4).mul(g.bodies[b].rot);
    let (mouth, back) = (g.world(pot, v(0.0, 0.0, 2.0)), g.world(pot, v(0.0, 0.0, -2.0)));
    assert!(g.dose_at(mouth, NONE) > 0.02 && g.dose_at(back, NONE) < g.dose_at(mouth, NONE) / 20.0);
}
#[test] fn uncovering_the_spent_source_is_said_once_and_the_vault_ends_it() {
    let mut g = fresh(5, 0);
    clear(&mut g, "Guide tube"); g.rad.part = None;
    let pot = named(&g, "Spent source");
    let quiet = v(-1.0, 0.0, 12.5);
    let said = |g: &mut Game| { let n = g.msgs.iter().filter(|m| m.0.starts_with("The spent source is uncovered")).count(); g.msgs.clear(); n };
    hold(&mut g, quiet, 1.0);
    assert_eq!(said(&mut g), 0);
    clear(&mut g, "Store lid");
    let mut n = 0;
    for _ in 0..4 { hold(&mut g, quiet, 0.5); n += said(&mut g); }
    assert_eq!(n, 1);
    assert!(g.shining());
    g.parts[pot].alive = false;
    assert!(!g.shining() && g.dose_at(quiet, NONE) == 0.0);
}
#[test] fn the_periscope_sees_the_source_without_a_dose_and_any_move_steps_back() {
    let mut g = fresh(5, 0);
    let eye = named(&g, "Periscope eyepiece");
    let at = v(0.7, -0.6, 5.0);
    let to = g.world(eye, g.parts[eye].prims[0].pos);
    let aim = |g: &mut Game| { g.eye = at; g.vel = ZERO; g.view = Q::frame(-(to - at).norm(), Y); };
    for _ in 0..3 { aim(&mut g); g.step(); }
    assert!(g.usable().is_some_and(|u| u.0 == eye), "{:?}", g.aim.part.map(|i| g.parts[i].name));
    let was = g.view;
    g.key(13, true); g.step(); g.key(13, false);
    assert!(g.scope == Some(eye) && (g.eye - at).len() < 0.2 && (g.lens() - g.eye).len() > 3.0);
    // what it looks at is in plain sight of the lens, and the player stays in the dark
    let s = g.source().unwrap();
    assert!((s - g.lens()).norm().dot(g.fwd()) > 0.8, "it faces the source");
    let dose = g.rad.dose;
    for _ in 0..120 { g.step(); }
    assert!(g.rad.dose - dose < 1e-3 && g.scope.is_some());
    g.key(0, true); g.step(); g.key(0, false);
    assert!(g.scope.is_none() && (g.view.x - was.x).abs() + (g.view.y - was.y).abs() + (g.view.z - was.z).abs() < 0.02);
    // the head cut away leaves nothing to look through
    clear(&mut g, "Periscope");
    for _ in 0..3 { aim(&mut g); g.step(); }
    assert!(g.usable().is_none());
}
#[test] fn the_first_view_is_a_safe_one() { let g = fresh(5, 0); assert!(stay(&g, g.eye) > 1200.0, "{:.0} s", stay(&g, g.eye)); }
#[test] fn the_count_of_what_jams_the_tube_is_what_still_lies_on_it() {
    let mut g = fresh(5, 0);
    let jams: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].role == Role::Jam).collect();
    let left = |g: &mut Game| { hold(g, DESK, 0.6); g.rad.left };
    assert!(jams.len() > 5 && left(&mut g) == jams.len(), "{} of {}", g.rad.left, jams.len());
    // cut loose but still lying there: it counts. Hauled off: it does not
    cut_off(&mut g, jams[0]);
    assert!(g.lies(jams[0]));
    let b = g.parts[jams[0]].body;
    g.bodies[b].pos += v(0.0, 14.0, 0.0); g.bodies[b].vel = ZERO;
    assert_eq!(left(&mut g), jams.len() - 1);
    // once the source is home nothing jams it any more, whatever lies about
    g.rad.home = true;
    assert_eq!(left(&mut g), 0);
}
