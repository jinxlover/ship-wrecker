//! The mirror rule and the hinges, on a bare bench with nothing else in the way. See `src/mirrors.rs`.
mod common;
use common::*;
use ship_wrecker::{math::*, mirrors::*, shape::*, ships::*, sim::*};

const Y45: f32 = std::f32::consts::FRAC_PI_4;
/// An empty yard with the player at the origin looking along -z.
fn bench() -> Game {
    let mut g = fresh(0);
    g.parts.clear(); g.joints.clear(); g.rooms.clear(); g.hinges.clear(); g.lamps.clear();
    g.eye = ZERO; g.vel = ZERO; g.view = QI; g.roll = 0.0;
    g.msgs.clear();
    g
}
/// A box whose +y face looks along `face`.
fn slab(g: &mut Game, role: Role, pos: V3, face: V3, half: V3, name: &'static str) -> usize {
    let mut p = build(0).parts.into_iter().find(|p| p.role == Role::Plain && p.prims.len() == 1).unwrap();
    p.name = name; p.role = role; p.prims = vec![Prim::new(Form::Box, half)]; p.pos = pos; p.half = half; p.radius = half.len(); p.param = [0.0; 4];
    p.rot = { let z = v(0.0, 1.0, 0.0).off(face).norm(); let z = if z == ZERO { X } else { z }; Q::axes(face.cross(z), face, z) };
    p.bay = Bay::Vault; p.src = g.parts.len(); p.rooms = [NOROOM; 2]; p.load = false; p.anchor = false;
    g.parts.push(p);
    g.nets();
    g.parts.len() - 1
}
fn weld(g: &mut Game, a: usize, b: usize, pos: V3, line: Line) -> usize {
    let on = [a, b].map(|i| (i, g.parts[i].rot.inv(pos - g.parts[i].pos), g.parts[i].rot.conj()));
    g.joints.push(Joint { a, b, pos, rot: QI, half: v(0.3, 0.3, 0.3), heat: 0.0, hot: 0.0, tough: 1.0, alive: true, kind: Kind::Bracket, line, seal: false, on, left: 1, n: 1, hand: true });
    g.nets();
    g.joints.len() - 1
}
fn look(g: &mut Game) { g.input = Input::default(); let e = g.eye; for _ in 0..20 { g.step(); g.eye = e; g.vel = ZERO; } }
fn shoot(g: &mut Game) { look(g); g.input.laser = true; g.step(); g.input.laser = false; }
/// A mirror 4 m ahead that turns the cut to the right.
fn corner(g: &mut Game) -> usize { slab(g, Role::Mirror, v(0.0, 0.0, -4.0), v(Y45.sin(), 0.0, Y45.cos()), v(1.5, 0.05, 1.5), "Mirror") }

#[test]
fn a_bounce_leaves_at_the_angle_it_came_in() {
    let mut g = bench();
    corner(&mut g);
    let t = slab(&mut g, Role::Plain, v(5.0, 0.0, -4.0), v(-1.0, 0.0, 0.0), v(1.0, 0.1, 1.0), "Target");
    look(&mut g);
    let r = g.beam(g.fwd(), 0.0, Y);
    assert_eq!(r.via.len(), 1);
    assert_eq!(r.aim.hit, Hit::Part(t));
    assert!((r.aim.p - v(4.9, 0.0, -3.93)).len() < 0.1, "landed at {:?}", r.aim.p);
    assert_eq!(g.bounce_word(), Some(("Bounces to Target".into(), false)));
    // the hook, the tether and the crosshair still stop at the glass
    assert_eq!(g.aim.hit, Hit::Part(0));
}

#[test]
fn a_seam_round_the_corner_can_be_cut_and_lights_up_first() {
    let mut g = bench();
    corner(&mut g);
    let (a, b) = (slab(&mut g, Role::Plain, v(5.0, 1.0, -4.0), v(-1.0, 0.0, 0.0), v(0.9, 0.1, 0.9), "Upper"), slab(&mut g, Role::Plain, v(5.0, -1.0, -4.0), v(-1.0, 0.0, 0.0), v(0.9, 0.1, 0.9), "Lower"));
    let k = weld(&mut g, a, b, v(4.8, 0.0, -4.0), Line::None);
    look(&mut g);
    assert_eq!(g.marked, vec![k], "the seam did not light up");
    assert_eq!(g.bounce_word(), Some(("Bounces to Upper / Lower".into(), false)));
    shoot(&mut g);
    assert!(!g.joints[k].alive, "the seam held");
    assert_eq!(g.suit, 100.0);
}

#[test]
fn only_the_polished_face_bounces() {
    for (face, what) in [(v(0.0, 0.0, -1.0), "back"), (v(1.0, 0.0, 0.0), "edge")] {
        let mut g = bench();
        slab(&mut g, Role::Mirror, v(0.0, 0.0, -4.0), face, v(0.8, 0.3, 0.8), "Mirror");
        look(&mut g);
        assert!(g.rays.iter().all(|r| r.via.is_empty()), "the {what} bounced");
        assert!(g.bounces().is_empty());
    }
}

#[test]
fn square_on_it_comes_back_and_says_so_first() {
    let mut g = bench();
    slab(&mut g, Role::Mirror, v(0.0, 0.0, -4.0), v(0.0, 0.0, 1.0), v(1.5, 0.05, 1.5), "Mirror");
    look(&mut g);
    assert_eq!(g.bounce_word(), Some(("Comes back at you".into(), true)));
    assert!(g.msgs.iter().any(|m| m.0.starts_with("Polished.")), "the first polish was not announced");
    shoot(&mut g);
    assert!((blow(&g) - BITE).abs() < 0.01, "suit at {}", g.suit);
    assert_eq!(g.slips.iter().map(|s| s.count).sum::<u32>(), 1, "one shot is one mishap");
    // a step to the side, past the end of the blade, is enough to be safe
    g.eye = v(BLADE + 0.15, 0.0, 0.0);
    aim_at(&mut g, v(0.0, 0.0, -3.95));
    look(&mut g);
    assert!(!g.rays.iter().any(|r| r.back), "still coming back from the side");
}

#[test]
fn all_legs_share_one_reach() {
    for (x, hit) in [(9.5, true), (11.0, false)] {
        let mut g = bench();
        corner(&mut g);
        slab(&mut g, Role::Plain, v(x, 0.0, -4.0), v(-1.0, 0.0, 0.0), v(3.0, 0.1, 3.0), "Target");
        assert_eq!(matches!(g.beam(g.fwd(), 0.0, Y).aim.hit, Hit::Part(1)), hit, "target {x} m past the glass");
    }
}

#[test]
fn a_ray_gives_up_after_four_mirrors() {
    let mut g = bench();
    g.eye = v(0.0, 0.0, 0.0);
    slab(&mut g, Role::Mirror, v(0.5, 0.0, -4.0), v(-1.0, 0.0, 0.0), v(4.0, 0.05, 4.0), "Right");
    slab(&mut g, Role::Mirror, v(-0.5, 0.0, -4.0), v(1.0, 0.0, 0.0), v(4.0, 0.05, 4.0), "Left");
    let r = g.beam(v(1.0, 0.0, -0.6).norm(), 0.0, Y);
    assert_eq!(r.via.len(), BOUNCES);
}

#[test]
fn a_cover_stops_it() {
    let mut g = bench();
    corner(&mut g);
    slab(&mut g, Role::Cover, v(0.09, 0.0, -3.91), v(Y45.sin(), 0.0, Y45.cos()), v(1.5, 0.03, 1.5), "Cover");
    look(&mut g);
    assert!(g.rays.iter().all(|r| r.via.is_empty()));
}

#[test]
fn half_a_blade_on_glass_cuts_in_two_places() {
    let mut g = bench();
    let m = corner(&mut g);
    // slide the glass so that only the right half of the blade meets it
    g.parts[m].pos = v(1.12, 0.0, -5.12);
    let (a, b) = (slab(&mut g, Role::Plain, v(-0.6, 0.0, -9.0), Z, v(0.5, 0.1, 0.5), "Ahead"), slab(&mut g, Role::Plain, v(6.0, 0.0, -4.0), -X, v(1.5, 0.1, 1.5), "Aside"));
    look(&mut g);
    let on = |t| g.rays.iter().any(|r| r.aim.hit == Hit::Part(t));
    assert!(on(a) && on(b), "blade reached {:?}", g.rays.iter().map(|r| r.aim.hit).collect::<Vec<_>>());
    assert!(g.bounce_word().is_some(), "no warning although part of the blade bounces");
}

#[test]
fn curved_glass_gathers_light() {
    let mut g = bench();
    let m = slab(&mut g, Role::Mirror, v(0.0, 0.0, -4.0), Z, v(1.5, 0.05, 1.5), "Mirror");
    g.parts[m].param[0] = 6.0;
    // rays running straight in cross half a radius out
    for x in [-1.0f32, -0.5, 0.5, 1.0] {
        g.eye = v(x, 0.3, 4.0);
        let r = g.beam(-Z, 0.0, Y);
        let (p, d) = (r.via[0].1, (r.aim.p - r.via[0].1).norm());
        let at = p + d * (-p.x / d.x);
        assert!((at.z - (-3.95 + 3.0)).abs() < 0.2, "a ray at {x} crosses the middle at z {:.2}", at.z);
    }
}

#[test]
fn a_powered_hinge_springs_shut_and_opens_again_in_place() {
    let mut g = bench();
    let post = slab(&mut g, Role::Source, v(0.0, 0.0, -6.0), Y, v(0.3, 0.3, 0.3), "Battery");
    let brk = slab(&mut g, Role::Breaker, v(0.0, 1.0, -6.0), Y, v(0.3, 0.3, 0.3), "Breaker");
    let motor = slab(&mut g, Role::Drive, v(0.0, 2.0, -6.0), Y, v(0.3, 0.3, 0.3), "Motor");
    let leaf = slab(&mut g, Role::Mirror, v(0.0, 4.0, -6.0), Z, v(0.5, 0.05, 1.6), "Leaf");
    g.parts[brk].on = true;
    weld(&mut g, post, brk, v(0.0, 0.5, -6.0), Line::Power);
    weld(&mut g, brk, motor, v(0.0, 1.5, -6.0), Line::Power);
    let pin = weld(&mut g, leaf, motor, v(0.0, 2.3, -6.0), Line::None);
    g.hinges.push(Hinge { what: "shell", pivot: v(0.0, 2.3, -6.0), axis: X, angle: 1.0, secs: 1.0, at: 0.0, want: false, on: None, drive: Some(motor), held: true, foul: None });
    g.parts[leaf].hinge = 1;
    let (was, spin) = (g.parts[leaf].pos, g.parts[leaf].rot);
    let run = |g: &mut Game| { g.msgs.clear(); for _ in 0..90 { g.eye = v(0.0, 0.0, 6.0); g.vel = ZERO; g.step(); } };
    run(&mut g);
    assert_eq!(g.parts[leaf].pos, was, "it moved with the power on");
    assert_eq!(g.hand(leaf), None, "nobody moves it by hand against the motor");
    g.parts[brk].on = false; g.nets();
    let mut said = false;
    for _ in 0..90 { g.step(); said |= g.msgs.iter().any(|m| m.0.contains("lost power")); }
    assert!(said, "nothing said that it was folding");
    assert!((g.parts[leaf].pos - was).len() > 1.0);
    // the seam stays on the pin, on both halves
    let o = g.joints[pin].on[0];
    assert!((g.parts[leaf].pos + g.parts[leaf].rot.rot(o.1) - g.joints[pin].pos).len() < 1e-3);
    assert_eq!(g.hand(leaf), Some(0));
    g.parts[brk].on = true; g.nets();
    run(&mut g);
    // with something in its way it stops there and cracks, and goes on once that is gone
    let mast = slab(&mut g, Role::Plain, v(0.0, 9.0, -6.0), Y, v(0.3, 0.3, 0.3), "Mast");
    g.hinges[0].foul = Some((mast, 0.5));
    assert_eq!(g.in_the_way(brk), Some(("shell", "Mast")));
    let worth = g.parts[leaf].value;
    g.parts[brk].on = false; g.nets();
    run(&mut g);
    assert!((g.hinges[0].at - 0.5).abs() < 1e-3);
    assert_eq!(g.parts[leaf].value, worth * 0.5);
    g.parts[mast].alive = false;
    run(&mut g);
    assert!((g.hinges[0].at - 1.0).abs() < 1e-3);
    g.parts[brk].on = true; g.nets();
    run(&mut g);
    assert!((g.parts[leaf].pos - was).len() < 1e-3 && (g.parts[leaf].rot.rot(Y) - spin.rot(Y)).len() < 1e-3, "it did not come back to where it was");
}

#[test]
fn cut_glass_cracks_once_and_says_so_first() {
    for (role, face) in [(Role::Lens, Z), (Role::Mirror, -Z)] {
        let mut g = bench();
        let t = slab(&mut g, role, v(0.0, 0.0, -4.0), face, v(1.5, 0.05, 1.5), "Glass");
        let worth = g.parts[t].value;
        look(&mut g);
        assert_eq!(g.bounce_word(), Some(("Cracks Glass".into(), true)));
        shoot(&mut g);
        assert_eq!(g.parts[t].value, worth * 0.5);
        for _ in 0..200 { g.step(); g.eye = ZERO; g.vel = ZERO; }
        assert_eq!(g.bounce_word(), None, "it cannot crack twice");
        shoot(&mut g);
        assert_eq!(g.parts[t].value, worth * 0.5);
    }
    // on the polish it does no harm to the mirror
    let mut g = bench();
    let m = corner(&mut g);
    let worth = g.parts[m].value;
    shoot(&mut g);
    assert_eq!(g.parts[m].value, worth);
}

/// Ships built before mirrors have none, so the blade has to follow exactly the same rays as ever.
#[test]
fn older_ships_never_bounce() {
    for s in (0..SHIPS.len()).filter(|&s| s != CAREFUL) {
        let mut g = fresh(s);
        assert!(g.hinges.is_empty() && !g.parts.iter().any(|p| matches!(p.role, Role::Mirror | Role::Cover | Role::Drive)));
        let mut r = Rng(s as u32 + 9);
        for _ in 0..40 {
            let t = g.ppos(r.r(0.0, g.parts.len() as f32) as usize);
            aim_at(&mut g, t);
            g.aim = g.cast(g.eye, g.fwd(), 80.0, true);
            g.focus = g.find_focus();
            for ray in g.trace() { assert!(ray.via.is_empty() && !ray.back); }
            assert_eq!(g.bounce_word(), None);
        }
    }
}

#[test]
fn the_costliest_harm_speaks() {
    let mut g = bench();
    corner(&mut g);
    // round the corner the blade lands on a live seam and on the bare glass beside it
    let b = slab(&mut g, Role::Lens, v(5.0, 0.0, -4.5), -X, v(0.4, 0.05, 1.5), "Glass");
    let a = slab(&mut g, Role::Source, v(5.0, 0.0, -3.2), -X, v(0.4, 0.05, 0.4), "Battery");
    let k = weld(&mut g, a, b, v(4.9, 0.0, -4.0), Line::Power);
    look(&mut g);
    assert!(g.marked.contains(&k) && !g.cracks().is_empty(), "the bounce should be on both: {:?} {:?}", g.marked, g.cracks());
    assert_eq!(g.bounce_word(), Some(("Bounces onto live power".into(), true)));
    g.joints[k].alive = false; g.nets();
    look(&mut g);
    assert_eq!(g.bounce_word(), Some(("Cracks Glass".into(), true)));
}

/// Aimed at a seam the cutter takes that seam and nothing beside it, glass or not.
#[test]
fn a_clip_on_glass_is_cut_like_any_other_seam() {
    for role in [Role::Lens, Role::Mirror] {
        let mut g = bench();
        let b = slab(&mut g, role, v(0.0, 0.0, -4.0), Z, v(1.5, 0.05, 1.5), "Glass");
        let a = slab(&mut g, Role::Plain, v(0.0, 0.0, -4.5), Z, v(1.5, 0.05, 1.5), "Back");
        let k = weld(&mut g, a, b, v(0.0, 0.0, -3.93), Line::None);
        look(&mut g);
        assert_eq!((g.focus.map(|f| f.0), g.marked.clone(), g.bounce_word()), (Some(k), vec![k], None));
        let worth = g.parts[b].value;
        shoot(&mut g);
        assert!(!g.joints[k].alive && g.parts[b].value == worth && g.suit == 100.0 && g.slips.is_empty());
    }
}

#[test]
fn a_warning_can_be_read_before_it_bites() {
    let mut g = bench();
    let t = slab(&mut g, Role::Lens, v(0.0, 0.0, -4.0), Z, v(1.5, 0.05, 1.5), "Glass");
    let worth = g.parts[t].value;
    g.look(3.0, 0.0);
    look(&mut g);
    assert_eq!(g.bounce_word(), None);
    // swing on to it with the trigger already down
    g.look(-3.0, 0.0);
    let was = g.shot.n;
    g.input.laser = true;
    let mut held = 0;
    while g.parts[t].value == worth && held < 200 { g.step(); g.eye = ZERO; g.vel = ZERO; held += 1; if held < 14 { assert_eq!(g.shot.n, was, "fired after {held} steps"); } }
    assert!((14..20).contains(&held), "it bit after {held} steps");
    // plain steel is cut at once
    let mut g = bench();
    slab(&mut g, Role::Plain, v(0.0, 0.0, -4.0), Z, v(1.5, 0.05, 1.5), "Plate");
    g.input.laser = true; g.step();
    assert_eq!(g.shot.n, was + 1);
}

#[test]
fn cracked_glass_is_lost_value_and_every_pane_a_mishap() {
    let mut g = bench();
    let t: Vec<usize> = (0..3).map(|i| slab(&mut g, Role::Lens, v(i as f32, 0.0, -4.0), Z, v(0.4, 0.05, 0.4), "Glass")).collect();
    let worth: f32 = t.iter().map(|&i| g.parts[i].value).sum();
    for i in t { g.crack(i); assert!(g.cracked(i)); g.crack(i); }
    assert!((g.lost - worth * 0.5).abs() < 0.01, "lost {}", g.lost);
    assert_eq!(g.slips.iter().map(|s| s.count).sum::<u32>(), 3);
}

#[test]
fn nothing_is_cut_through_polish() {
    for (role, cut) in [(Role::Mirror, false), (Role::Plain, true)] {
        let mut g = bench();
        let (a, b) = (slab(&mut g, role, v(0.0, 0.0, -4.0), Z, v(1.5, 0.03, 1.5), "Front"), slab(&mut g, Role::Plain, v(0.0, 0.0, -4.4), Z, v(1.5, 0.03, 1.5), "Behind"));
        let k = weld(&mut g, a, b, v(0.0, 0.0, -4.4), Line::None);
        look(&mut g);
        assert_eq!(g.marked.contains(&k), cut, "{role:?}");
    }
}

/// A loose pane goes on moving between the check and the picture. Whatever cracks must have been on screen, unbroken, for as long as the rule says.
#[test]
fn a_drifting_pane_never_cracks_without_a_word() {
    let mut cracked = 0;
    for run in 0..40 {
        let mut r = Rng(run + 5);
        let mut g = bench();
        let t = slab(&mut g, Role::Lens, v(r.r(-1.0, 1.0), r.r(-0.4, 0.4), r.r(-6.0, -3.0)), Z, v(0.5, 0.04, 0.5), "Glass");
        let p = &mut g.parts[t];
        let at = p.pos; p.pos = ZERO;
        p.body = g.bodies.len();
        g.bodies.push(Body { pos: at, rot: p.rot, vel: v(r.r(-0.6, 0.6), r.r(-0.6, 0.6), r.r(-1.2, 1.2)), w: r.dir() * 0.6, mass: 40.0, inertia: 8.0, radius: 0.8, fixed: false, alive: true, sent: None });
        p.rot = QI;
        let (mut said, mut worth) = (0, g.parts[t].value);
        for _ in 0..240 {
            g.input.laser = true;
            // the page draws what is in `shown` after each step
            let up = g.shown.as_ref().is_some_and(|w| w.bad && w.word == "Cracks Glass" && !w.cracks.is_empty());
            said = if up { said + 1 } else { 0 };
            g.step(); g.eye = ZERO; g.vel = ZERO;
            if g.parts[t].value < worth { cracked += 1; worth = g.parts[t].value; assert!(said as f32 * DT >= READ - 2.0 * DT, "run {run}: cracked after {said} steps of warning"); }
        }
    }
    assert!(cracked >= 10, "only {cracked} panes cracked, so this proved nothing");
}

/// Which piece of the ship holds this point.
fn holder(g: &Game, p: V3) -> Option<usize> { (0..g.parts.len()).find(|&i| { let q = &g.parts[i]; q.alive && q.sdf(q.pos + q.rot.rot(g.local(i, p))).0 < 0.0 }) }

/// The blade is tilted 45 degrees. A mirror that turns it to the right leaves it tilted the other way about, so a cut
/// that kept the old flat would run level across these plates.
#[test]
fn a_plate_round_the_corner_is_split_where_the_line_shows() {
    let mut g = bench();
    g.view = Q::axis(Z, Y45);
    let m = corner(&mut g);
    let along = v(0.0, -1.0, 1.0).norm();
    let (at, across) = (v(4.9, 0.0, -4.0), v(0.0, 1.0, 1.0).norm());
    let t = slab(&mut g, Role::Plain, v(5.0, 0.0, -4.0), v(-1.0, 0.0, 0.0), v(0.5, 0.1, 0.5), "Target");
    let n = slab(&mut g, Role::Plain, v(5.0, 0.0, -4.0) + along * 1.1, v(-1.0, 0.0, 0.0), v(0.3, 0.1, 0.3), "Neighbour");
    for i in [t, n] { g.parts[i].bay = Bay::Press; } // only hull plate can be split
    shoot(&mut g);
    assert!(g.parts[m].alive && !g.cracked(m), "the mirror was cut");
    let q = |u: f32, w: f32| holder(&g, at + X * 0.1 + along * u + across * w);
    let (a, b) = (q(0.3, 0.12), q(0.3, -0.12));
    assert!(a.is_some() && b.is_some() && a != b, "not split along the line: {a:?} {b:?}");
    assert_eq!((a, b), (q(-0.3, 0.12), q(-0.3, -0.12)), "split at the wrong angle");
    assert!(g.parts.iter().filter(|p| p.alive && p.name == "Target").count() == 2 && g.parts[t].src == t);
    // the plate beside it is only scored, along the same line
    let c = g.cuts.iter().find(|c| c.part == n).expect("the neighbour was not scored");
    let line = g.parts[n].rot.rot(v(c.line[0], 0.0, c.line[1])).norm();
    assert!(line.dot(across).abs() > 0.97, "scored along {line:?}");
}

#[test]
fn a_cut_that_passes_close_by_is_a_hit_and_one_well_clear_is_not() {
    for (miss, hit) in [(0.0f32, true), (0.32, true), (0.55, false), (1.0, false)] {
        let mut g = bench();
        let a = 0.5 * (miss / 4.0).asin();
        slab(&mut g, Role::Mirror, v(0.0, 0.0, -4.0), v(0.0, a.sin(), a.cos()), v(1.0, 0.05, 1.0), "Mirror");
        look(&mut g);
        assert_eq!(g.beam(g.fwd(), 0.0, Y).back, hit, "passing {miss} m away");
    }
}

#[test]
fn glass_can_curve_more_one_way_than_the_other() {
    let mut g = bench();
    let m = slab(&mut g, Role::Mirror, ZERO, Y, v(1.0, 0.05, 1.0), "Mirror");
    g.parts[m].param = [12.0, 4.0, 0.0, 0.0];
    let lean = |g: &Game, l: V3| { let p = &g.parts[m]; let n = p.rot.inv(g.gloss(m, p.pos + p.rot.rot(l + Y * 0.05)).unwrap()); (n.x / n.y, n.z / n.y) };
    let (x, z) = (lean(&g, X * 0.6), lean(&g, Z * 0.6));
    assert!((x.0 + 0.15).abs() < 0.002 && x.1.abs() < 0.002, "across {x:?}");
    assert!((z.1 + 0.05).abs() < 0.002 && z.0.abs() < 0.002, "along {z:?}");
}

#[test]
fn a_bounce_on_to_fuel_says_so() {
    for (left, word) in [(1.0f32, "Bounces onto fuel: Pipe"), (0.0, "Bounces to Pipe")] {
        let mut g = bench();
        corner(&mut g);
        let t = slab(&mut g, Role::FuelLine, v(5.0, 0.0, -4.0), v(-1.0, 0.0, 0.0), v(1.0, 0.1, 1.0), "Pipe");
        g.parts[t].content = left;
        look(&mut g);
        assert_eq!(g.bounce_word(), Some((word.into(), left > 0.0)));
    }
}
