//! Lean Almanac: where the light falls, what opens a hole in the shade, and that no short cut beats doing it properly.
mod common;
use common::*;
use ship_wrecker::{hot::FOUL, math::*, ships::*, sim::*};

const S: usize = almanac::WHICH;
const ALL: usize = usize::MAX;
fn named(g: &Game, n: &str) -> Vec<usize> { (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.parts[i].name == n).collect() }
fn heat(g: &Game) -> usize { named(g, "Hot source")[0] }
fn between(g: &Game, a: usize, b: usize) -> Vec<usize> { (0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; j.alive && ((j.a, j.b) == (a, b) || (j.a, j.b) == (b, a)) }).collect() }
fn free(g: &mut Game, i: usize) { for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i) { g.cut_joint(k); } } }
/// Seconds a player could stay at a spot before the limit is used up.
fn stay(g: &Game, p: V3) -> f32 { 1.0 / g.dose_at(p, ALL).max(1e-9) }
/// Put a loose piece into a bay the way a tether would.
fn send(g: &mut Game, i: usize, bay: usize) {
    let b = g.parts[i].body;
    assert!(!g.bodies[b].fixed, "{} is still fixed to the ship", g.parts[i].name);
    g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(bay)));
    g.bodies[b].vel = ZERO;
    g.bodies[b].pos = g.bays[bay].pos;
    g.eye = v(0.0, 60.0, -60.0);
    g.step();
}

#[test] fn the_lead_keeps_the_ship_and_the_start_dark() {
    let g = fresh(S, 0);
    assert!(stay(&g, g.eye) > 1200.0, "the start is lit: {:.0} s", stay(&g, g.eye));
    for (n, p) in [("nose", v(0.0, 0.4, -10.0)), ("port arm tip", v(-11.0, 6.6, -10.5)), ("starboard arm tip", v(11.0, 6.6, -10.5)), ("post top", v(0.6, 7.6, -1.1)), ("living box", v(0.3, 0.4, -2.0)), ("breaker", v(0.0, 1.5, 9.6))] {
        assert!(stay(&g, p) > 600.0, "{n} is lit: {:.0} s", stay(&g, p));
    }
    for (n, p) in [("behind an engine bell", v(4.7, 0.3, 9.6)), ("beside the housing", v(3.0, 0.5, 14.0))] { assert!(stay(&g, p) < 40.0, "{n} should be lit: {:.0} s", stay(&g, p)); }
}
#[test] fn the_lead_has_no_line_of_light_through_its_joints() {
    let g = fresh(S, 0);
    let s = g.ppos(heat(&g));
    let mut r = Rng(5);
    for _ in 0..4000 {
        let to = v(r.r(-2.2, 2.2), r.r(-1.8, 2.6), r.r(-8.0, 6.0));
        assert!(g.through(s, to, ALL) < 0.02, "light gets to {to:?}: {}", g.through(s, to, ALL));
    }
}
#[test] fn taking_the_lead_away_lights_the_ship() {
    let mut g = fresh(S, 0);
    let p = v(0.6, 3.2, -4.6);
    // the cores inside shine here too, so look at the light of the hot source alone
    let past = |g: &Game| g.through(g.ppos(heat(g)), p, ALL);
    let before = past(&g);
    for i in named(&g, "Lead slab") { let b = i; free(&mut g, b); g.step(); }
    calm(&mut g);
    for i in named(&g, "Lead slab") { let b = g.parts[i].body; g.bodies[b].pos = v(40.0, 40.0, 0.0); }
    assert!(before < 1e-3 && past(&g) > 0.05, "{before} got through with the lead, {} without", past(&g));
}
#[test] fn distance_and_a_hand_shield_both_work() {
    let mut g = fresh(S, 0);
    let s = g.ppos(heat(&g));
    let d = v(0.75f32.cos(), 0.0, 0.75f32.sin());
    let (near, far) = (stay(&g, s + d * 4.0), stay(&g, s + d * 12.0));
    assert!(far > near * 8.0 && far > 50.0, "{near:.0} s at 4 m, {far:.0} s at 12 m");
    let h = named(&g, "Hand shield")[0];
    free(&mut g, h);
    g.step(); calm(&mut g);
    let b = g.parts[h].body;
    let q = Q::frame(d, Y).mul(Q::axis(Y, std::f32::consts::FRAC_PI_2));
    g.bodies[b].rot = q.mul(g.parts[h].rot.conj());
    let at2 = g.bodies[b].at(g.parts[h].pos) - g.bodies[b].pos;
    g.bodies[b].pos = s + d * 3.0 + Y * 0.4 - at2;
    assert!(stay(&g, s + d * 4.0) > near * 40.0, "the hand shield does nothing: {:.0} s", stay(&g, s + d * 4.0));
}
#[test] fn an_open_breaker_makes_the_plug_on_the_source_safe() {
    for open in [false, true] {
        let mut g = fresh(S, 0);
        let i = heat(&g);
        let brk = roles(&g, Role::Breaker)[0];
        if open { use_part(&mut g, brk); }
        let k = between(&g, i, brk)[0];
        let Some(e) = vantage(&g, g.jpos(k), Hit::Joint(k), 9) else { panic!("the plug cannot be seen") };
        g.eye = e; g.vel = ZERO; g.step();
        let suit = g.suit;
        g.cut_joint(k);
        g.step();
        assert_eq!(g.slips.iter().any(|x| x.name.contains("live")) || g.suit < suit - 5.0, !open, "open {open}, {:?}", g.slips.iter().map(|x| x.name).collect::<Vec<_>>());
    }
}
#[test] fn the_counter_and_the_broken_cask_shine_where_the_paper_says() {
    let mut g = fresh(S, 0);
    let cover = named(&g, "Lead cover")[0];
    let bench = named(&g, "Hot core").into_iter().min_by(|a, b| g.ppos(*a).z.total_cmp(&g.ppos(*b).z)).unwrap();
    let c = g.ppos(bench);
    // seen from above the cover is lead; from the side there is a lit gap over the bench
    assert!(stay(&g, c + v(-0.8, 1.2, 0.0)) > 300.0);
    assert!(g.dose_at(c + v(-1.4, -0.12, 0.0), ALL) > g.dose_at(c + v(-1.0, 1.0, 0.0), ALL) * 5.0, "no light under the cover");
    free(&mut g, cover);
    g.step(); calm(&mut g);
    let b = g.parts[cover].body;
    g.bodies[b].pos = v(40.0, 40.0, 0.0);
    assert!(stay(&g, c + v(-0.8, 1.2, 0.0)) < 40.0, "lifting the cover changes nothing");
    let k = g.ppos(named(&g, "Broken cask")[0]);
    let (lane, before) = (g.dose_at(k + v(-1.1, 0.35, 0.0), ALL), g.dose_at(k + v(-0.9, 0.35, -1.5), ALL));
    assert!(lane > before * 10.0, "in the beam across the lane {lane}, short of it {before}");
}
#[test] fn a_core_may_travel_in_its_cask_but_not_on_the_bench() {
    let mut g = fresh(S, 0);
    let cask = named(&g, "Broken cask")[0];
    for k in 0..g.joints.len() { let j = &g.joints[k]; if (j.a == cask || j.b == cask) && ![j.a, j.b].iter().any(|&i| g.parts[i].name == "Hot core") { g.cut_joint(k); } }
    g.step();
    let paid = g.paid;
    send(&mut g, cask, 2);
    assert!(g.paid > paid && g.slips.is_empty(), "{:?}", g.why);
    let bench = named(&g, "Counter bench")[0];
    let deck = named(&g, "Deck plate");
    for k in 0..g.joints.len() { let j = &g.joints[k]; if (j.a == bench && deck.contains(&j.b)) || (j.b == bench && deck.contains(&j.a)) { g.cut_joint(k); } }
    g.step();
    let paid = g.paid;
    send(&mut g, bench, 1);
    assert_eq!(g.paid, paid);
    assert!(g.slips.iter().any(|x| x.cost == FOUL), "no mishap for a source sent on a bench");
}
/// Cut the stem off at the hull, lead, source and all, and drop it in the Vault from the shade.
#[test] fn sending_the_whole_stem_scores_less_than_doing_it_properly() {
    let score = |cheat: bool| {
        let mut g = fresh(S, 4);
        let brk = roles(&g, Role::Breaker)[0];
        use_part(&mut g, brk);
        g.rad.dose = 0.0;
        let src = heat(&g);
        if cheat {
            // everything aft of the stern plate stays in one piece
            let aft = |g: &Game, i: usize| g.parts[i].pos.z > 7.02 && g.parts[i].pos.x.abs() < 2.2 && !["Power run", "Stay cable", "Stay coupling", "Stern door", "Ion grid"].contains(&g.parts[i].name);
            for k in 0..g.joints.len() { if g.joints[k].alive && aft(&g, g.joints[k].a) != aft(&g, g.joints[k].b) { g.cut_joint(k); } }
            g.step(); calm(&mut g);
            send(&mut g, src, 2);
            assert_eq!(g.jobs[0], 0, "the work order paid for a source with metal on it");
        }
        // the rest of the shift is perfect either way
        let left: f32 = g.parts.iter().filter(|p| p.alive).map(|p| p.value).sum();
        g.paid += left;
        g.clock = SHIPS[S].par * if cheat { 0.5 } else { 0.62 };
        // a proper job takes a quarter of the dose limit
        if !cheat { g.slip("Took a dose", 25); }
        g.finish("");
        g.score().iter().sum::<u32>()
    };
    let (proper, cheat) = (score(false), score(true));
    println!("proper {proper}, cheat {cheat}");
    assert!(cheat + 60 < proper, "proper {proper}, cheat {cheat}");
}
#[test] fn the_ship_goes_dark_once_every_source_has_left() {
    let mut g = fresh(S, 0);
    assert!(g.lit());
    for i in named(&g, "Hot source").into_iter().chain(named(&g, "Hot core")) { free(&mut g, i); g.step(); calm(&mut g); send(&mut g, i, 2); }
    assert!(!g.lit());
    assert_eq!(g.dose_at(v(0.0, 0.5, 14.0), ALL), 0.0);
    assert!(g.slips.iter().all(|x| x.cost != FOUL));
}
/// The three clamps on the hot source, and every place in reach that sees one: each stands in the light, and
/// no shot takes all three. Fewer than one in fifty see two, past the rim of the source: the ring there must be loose enough to let it out.
#[test] fn every_clamp_on_the_heat_source_is_cut_in_its_light_and_one_at_a_time() {
    let g = fresh(S, 4);
    let i = heat(&g);
    let seams: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].a == i || g.joints[k].b == i).collect();
    assert_eq!(seams.len(), 3);
    let mut r = Rng(11);
    for &k in &seams {
        let (t, mut seen, mut shade, mut best, mut pairs, mut all, mut worst) = (g.jpos(k), 0, 0, 0.0f32, 0, 0, ZERO);
        for _ in 0..60000 {
            let d = r.dir();
            let e = t + d * r.r(1.5, LASER_RANGE);
            if g.cast(e, -d, LASER_RANGE + 1.0, false).hit != Hit::Joint(k) || sdf(&g, e) < 0.5 { continue; }
            seen += 1;
            if stay(&g, e) > best { best = stay(&g, e); worst = e; }
            if stay(&g, e) > 205.0 { shade += 1; }
            let mut more = 0;
            for &q in seams.iter().filter(|&&q| q != k) {
                let u = g.jpos(q) - e;
if u.len() < LASER_RANGE && g.cast(e, u.norm(), LASER_RANGE + 1.0, false).hit == Hit::Joint(q) { more += 1; }
            }
            if more > 0 { pairs += 1; }
            if more > 1 {
                // the widest blade, rolled every way: does one shot ever take all three?
                let mut h = fresh(S, 4);
                h.eye = e;
                for turn in 0..60 {
                    aim_at(&mut h, t);
                    h.view = h.view.mul(Q::axis(v(0.0, 0.0, 1.0), turn as f32 * std::f32::consts::PI / 60.0));
                    h.key(14, true);
                    if seams.iter().all(|q| h.marked.contains(q)) { all += 1; }
                }
            }
        }
        println!("clamp {k}: {seen} views, {shade} in the shade, {pairs} see another clamp too, {all} shots take three, longest stay {best:.0} s at {worst:?}");
        assert!(seen > 60 && shade == 0 && all == 0 && pairs * 50 < seen, "clamp {k}: {seen} views, {shade} in the shade, {pairs} see two, {all} shots take three");
    }
}
#[test] fn coils_in_the_counting_room_do_not_strike_through_its_walls() {
    let mut g = fresh(S, 0);
    for (e, hurts) in [(v(-2.95, 0.4, -6.8), false), (v(-0.74, -2.7, -4.5), false), (v(0.0, 0.6, -5.6), true)] {
        g.suit = 100.0;
        for _ in 0..360 { g.eye = e; g.vel = ZERO; g.step(); }
        assert_eq!(g.suit < 99.0, hurts, "{e:?}: suit {}", g.suit);
        g.rad.dose = 0.0;
    }
}
#[test] fn leaving_the_heat_source_costs_more_than_a_dose_mishap() {
    let g = fresh(S, 0);
    let share = g.parts[heat(&g)].value / g.total;
    assert!(share * 500.0 > 26.0, "leaving it costs {:.0} points", share * 500.0);
}
/// The slot in the hand shield: the cutter reaches the clamp through it, the source does not reach the player.
#[test] fn a_clamp_can_be_cut_through_the_slot_of_the_hand_shield_in_its_shade() {
    let mut r = Rng(3);
    for n in 0..3 {
        let mut g = fresh(S, 1);
        let brk = roles(&g, Role::Breaker)[0];
        use_part(&mut g, brk);
        let (i, h) = (heat(&g), named(&g, "Hand shield")[0]);
        free(&mut g, h);
        g.step(); calm(&mut g);
        let b = g.parts[h].body;
        g.bodies[b].pos = v(60.0, 60.0, 0.0);
        let k = (0..g.joints.len()).filter(|&k| g.joints[k].a == i || g.joints[k].b == i).nth(n).unwrap();
        let t = g.jpos(k);
        let e = (0..20000).find_map(|_| { let d = r.dir(); let e = t + d * r.r(4.0, 6.0); (g.cast(e, -d, 20.0, false).hit == Hit::Joint(k) && sdf(&g, e) > 1.6).then_some(e) }).unwrap();
        let bare = stay(&g, e);
        // two metres short of the clamp, the slot on the line to the clamp and lying across the line to the source
        let d = (t - e).norm();
        let across = (g.ppos(i) - e).norm().off(d).norm();
        let q = Q::axes(d, across, d.cross(across));
        g.bodies[b].rot = q.mul(g.parts[h].rot.conj());
        g.bodies[b].pos = ZERO;
        let off = g.ppos(h);
        g.bodies[b].pos = t - d * 2.0 - off;
        calm(&mut g);
        g.eye = e; g.vel = ZERO;
        assert!(stay(&g, e) > bare * 40.0, "clamp {n}: {bare:.0} s bare, {:.0} s behind the shield", stay(&g, e));
        aim_at(&mut g, t);
        g.key(7, true); g.step(); g.key(7, false);
        assert!(!g.joints[k].alive, "clamp {n} would not cut through the slot, aim {:?}", g.aim.hit);
    }
}
#[test] fn the_stays_and_the_drill_pipe_are_under_load() {
    let g = fresh(S, 0);
    for n in ["Stay cable", "Drill pipe"] { assert!(named(&g, n).iter().all(|&i| g.parts[i].load) && !named(&g, n).is_empty(), "{n}"); }
}
#[test] fn leaving_a_hot_source_behind_costs_safety_and_sending_them_all_does_not() {
    let end = |left: usize| {
        let mut g = fresh(S, 4);
        let all: Vec<usize> = named(&g, "Hot source").into_iter().chain(named(&g, "Hot core")).collect();
        for &i in &all[left..] { g.parts[i].alive = false; }
        g.paid = g.total * 0.9; g.clock = 900.0; g.finish("");
        g.safety()
    };
    assert_eq!((end(0), end(1), end(3)), (100, 100 - ship_wrecker::rays::BARE, 100 - ship_wrecker::rays::BARE));
}
/// Tether it to any bay by any spot on its side, before it is even free: it must not stay in the housing, shining.
#[test] fn the_freed_heat_source_always_leaves_its_housing() {
    let mut r = Rng(11);
    for n in 0..36 {
        let mut g = fresh(S, (n % 5) as u8);
        for b in roles(&g, Role::Breaker) { use_part(&mut g, b); }
        let (i, bay) = (heat(&g), n % 3);
        let from = g.ppos(i);
        g.eye = v(0.0, 40.0, 0.0);
        let a = r.r(0.0, 6.28);
        g.tethers.push(Tether::new(End::Part(i, v(a.cos() * 0.36, a.sin() * 0.36, r.r(-0.8, 0.8))), End::Bay(bay)));
        free(&mut g, i);
        let mut far = 0.0f32;
        for _ in 0..900 { g.vel = ZERO; g.step(); g.rad.dose = 0.0; if !g.parts[i].alive { far = 99.0; break; } far = far.max((g.ppos(i) - from).len()); }
        assert!(far > 2.5, "tether {n} to bay {bay}: still {far:.1} m from where it sat");
    }
}
/// A core cut out of the broken cask while the cask is still bolted down can be pulled out of the open half by hand.
#[test] fn a_loose_core_comes_out_of_the_broken_cask() {
    let mut r = Rng(5);
    for n in 0..16 {
        let mut g = fresh(S, 0);
        let i = named(&g, "Hot core")[1];
        let from = g.ppos(i);
        g.eye = v(0.0, 40.0, 0.0);
        let out = g.parts[i].rot.rot(Z);
        let out = if out.y > 0.0 { out } else { -out };
        free(&mut g, i);
        let b = g.parts[i].body;
        let mut far = 0.0f32;
        // out along the core by the end that shows, give or take a third, with a fresh pull every two seconds as a hand would
        let mut pull = out;
        for t in 0..600 { if t % 120 == 0 { pull = (out + r.dir() * 0.33).norm(); } let m = g.bodies[b].mass; let p = g.ppos(i) + out * 0.25; g.bodies[b].push(pull * (m * 1.5 * DT), p); g.step(); g.rad.dose = 0.0; far = far.max((g.ppos(i) - from).len()); }
        assert!(far > 0.65, "core {n}: still {far:.1} m from where it sat");
    }
}
/// The shift itself, not only the sum: the meter runs at the strength of the light, costs safety, ends the shift, and lead stops it.
#[test] fn standing_in_the_light_costs_you_the_shift_and_lead_saves_it() {
    let hold = |g: &mut Game, e: V3, secs: f32| for _ in 0..(secs * 60.0) as i32 { if g.phase != Phase::Play { return; } g.suit = 100.0; g.eye = e; g.vel = ZERO; g.step(); };
    let (open, shade) = (v(3.0, 0.5, 14.0), v(0.0, 0.45, 7.6));
    let mut g = fresh(S, 0);
    let full = stay(&g, open);
    hold(&mut g, open, full * 0.5);
    assert!((g.rad.dose - 0.5).abs() < 0.03, "half the time gave {:.2} of the limit", g.rad.dose);
    assert_eq!(g.brightest(open).1, "hot source");
    assert!(g.slips.iter().filter(|x| x.name.starts_with("Took a dose")).map(|x| x.cost * x.count).sum::<u32>() >= 45, "the dose cost no safety");
    hold(&mut g, open, full);
    assert!(g.phase != Phase::Play, "the limit did not end the shift");
    let mut g = fresh(S, 0);
    hold(&mut g, shade, full * 0.5);
    assert!(g.rad.dose < 0.03, "behind the lead: {:.2}", g.rad.dose);
    let core = g.hot().find(|h| g.parts[h.0].role != Role::Source).unwrap().0;
    let p = g.ppos(core) + v(0.0, 0.8, 0.0);
    assert_eq!(g.brightest(p).1, "hot core");
}
#[test] fn a_part_under_load_rings_by_what_it_is_made_of() {
    let mut g = fresh(S, 0);
    let i = named(&g, "Stay cable")[0];
    assert!(g.parts[i].load);
    g.ev.clear();
    free(&mut g, i);
    g.step();
    assert!(g.ev.iter().any(|e| e.name == "clank" && e.k == g.parts[i].mat as u8), "no clank of its own material");
}
/// Coils that still hold charge after the breaker is opened are listed for the sound until they are empty.
#[test] fn draining_coils_are_heard_until_they_are_empty() {
    let mut g = fresh(S, 0);
    let count = |g: &Game| g.draining().count();
    let none = count(&g);
    let brk = roles(&g, Role::Breaker)[0];
    use_part(&mut g, brk);
    for _ in 0..60 { g.step(); }
    assert!(count(&g) > none, "nothing drains");
    for _ in 0..60 * 40 { g.suit = 100.0; g.rad.dose = 0.0; g.eye = v(0.0, 0.45, 7.6); g.vel = ZERO; g.step(); }
    assert_eq!(count(&g), none, "still draining");
}
#[test] fn the_switch_is_at_the_box_not_along_its_cable() {
    let mut g = fresh(S, 0);
    let brk = roles(&g, Role::Breaker)[0];
    let look = |g: &mut Game, at: V3, from: V3| { g.eye = at + from; g.vel = ZERO; aim_at(g, at); g.step(); g.aim.part };
    let box_at = g.ppos(brk);
    assert_eq!(look(&mut g, box_at, v(1.5, 1.5, 1.5)), Some(brk));
    assert!(g.usable().is_some(), "no switch at the box");
    // the cable where it runs past the lead
    assert_eq!(look(&mut g, v(-1.95, 1.5, 12.6), v(-2.5, 0.8, 0.0)), Some(brk));
    assert!(g.usable().is_none(), "switched from the hot end of the cable");
}
/// The clip lies under the lead: no line of fire reaches it while the cover is on, and one does once it is off.
#[test] fn the_core_on_the_bench_is_unclipped_only_after_its_cover_is_off() {
    let mut g = fresh(S, 0);
    let core = named(&g, "Hot core").into_iter().min_by(|a, b| g.ppos(*a).z.total_cmp(&g.ppos(*b).z)).unwrap();
    let k = (0..g.joints.len()).find(|&k| g.joints[k].a == core || g.joints[k].b == core).unwrap();
    let views = |g: &Game| { let (t, mut r) = (g.jpos(k), Rng(5)); (0..20000).filter(|_| { let d = r.dir(); let e = t + d * r.r(0.8, 4.0); sdf(g, e) > 0.4 && g.cast(e, -d, 5.0, false).hit == Hit::Joint(k) }).count() };
    assert_eq!(g.held(core), 1);
    let covered = views(&g);
    let cover = named(&g, "Lead cover")[0];
    free(&mut g, cover); g.step();
    g.drop_part(cover);
    let bare = views(&g);
    println!("clip seen from {covered} places covered, {bare} bare");
    assert!(covered == 0 && bare > 200, "{covered} covered, {bare} bare");
}
