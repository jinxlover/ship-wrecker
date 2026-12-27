//! The cutter: one shot parts every seam on its line and splits the plate it is aimed at, losing nothing.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*};

fn shoot(g: &mut Game) { g.key(7, true); g.step(); g.key(7, false); for _ in 0..60 { g.step(); } }
fn quiet(g: &mut Game) { for r in &mut g.rooms { r.p = 0.0; } for p in &mut g.parts { if matches!(p.role, Role::Breaker | Role::FuelValve | Role::Feed) { p.on = false; } if p.role == Role::FuelLine { p.content = 0.0; } } g.nets(); }
fn total(g: &Game) -> (f32, f32) { g.parts.iter().filter(|p| p.alive).fold((0.0, 0.0), |a, p| (a.0 + p.mass, a.1 + p.value)) }

#[test] fn one_shot_parts_one_seam() {
    let mut g = fresh(0, 0);
    let k = (0..g.joints.len()).find(|&k| vantage(&g, g.jpos(k), Hit::Joint(k), 5).is_some()).unwrap();
    let t = g.jpos(k);
    g.eye = vantage(&g, t, Hit::Joint(k), 5).unwrap();
    aim_at(&mut g, t);
    shoot(&mut g);
    assert!(!g.joints[k].alive, "the seam held");
    assert_eq!(g.shot.n, 1);
}
#[test] fn one_shot_parts_every_seam_on_the_line_and_none_beside_it() {
    // look for a spot where the blade, one way up, crosses several seams and the other way up crosses fewer
    let mut g = fresh(1, 4);
    quiet(&mut g);
    let mut best = 0;
    for k in 0..g.joints.len() {
        let t = g.jpos(k);
        let Some(e) = vantage(&g, t, Hit::Joint(k), 9 + k as u32) else { continue };
        let mut h = fresh(1, 4);
        quiet(&mut h);
        h.eye = e;
        aim_at(&mut h, t);
        for _ in 0..4 { h.step(); }
        let marked = h.marked.clone();
        if marked.len() < 2 { continue; }
        let before: Vec<bool> = h.joints.iter().map(|j| j.alive).collect();
        h.key(7, true); h.step(); h.key(7, false);
        let gone: Vec<usize> = (0..before.len()).filter(|&i| before[i] && !h.joints[i].alive).collect();
        assert!(marked.iter().all(|m| gone.contains(m)), "shown {marked:?}, cut {gone:?}");
        assert!(gone.len() <= marked.len() + 1, "cut more than it showed: {marked:?} {gone:?}");
        best = best.max(gone.len());
        if best > 2 { break; }
    }
    assert!(best > 1, "no shot ever took two seams");
}
#[test] fn turning_the_blade_changes_the_way_a_plate_splits() {
    let mut axes = vec![];
    for turn in [false, true] {
        let mut g = fresh(0, 2);
        let (i, e, t) = plate(&g);
        g.eye = e;
        aim_at(&mut g, t);
        if turn { g.key(14, true); g.key(14, false); }
        let a = g.cast(g.eye, g.fwd(), 20.0, false);
        axes.push(g.split_at(i, a.n, a.p).map(|a| a.axis));
    }
    assert!(axes[0].is_some() && axes[0] != axes[1], "{axes:?}");
}
/// A big plate, seen from a spot where neither the plate's own seams nor anything else is under the crosshair.
fn plate(g: &Game) -> (usize, V3, V3) {
    (0..g.parts.len()).filter(|&i| g.parts[i].half.x > 1.0 && g.parts[i].half.z > 0.75 && g.parts[i].bay == Bay::Press && g.parts[i].prims.len() == 1).find_map(|i| {
        let t = g.ppos(i);
        let e = vantage(g, t, Hit::Part(i), 31)?;
        // skimming along a plate, the blade reaches the seams at its ends, and a seam always goes first
        if g.pose(i).1.inv((e - t).norm()).y.abs() < 0.35 { return None; }
        ((0..g.joints.len()).all(|k| (g.jpos(k) - t).len() > 0.6 + g.joints[k].half.len())).then_some((i, e, t))
    }).expect("no plate to test")
}
/// The gap a shot leaves must lie where the blade was, whatever way the player is rolled.
#[test] fn the_cut_follows_the_blade() {
    let (mut tried, mut worst) = (0, 0.0f32);
    for s in 0..SHIPS.len() { for turn in 0..8 {
        let mut g = fresh(s, 1);
        quiet(&mut g);
        let (i, e, t) = plate(&g);
        g.eye = e;
        aim_at(&mut g, t);
        g.view = g.view.mul(Q::axis(v(0.0, 0.0, 1.0), turn as f32 * 0.4));
        let a = g.cast(e, g.fwd(), 20.0, false);
        let Some(c) = g.split_at(i, a.n, a.p) else { continue };
        let line = g.pose(i).1.inv(a.n.cross(g.fwd().cross(g.edge()))).norm();
        let h = g.parts[i].prims[0].half.z;
        let cut = if let Some([x, z, _]) = c.line { v(-z, 0.0, x) } else if c.axis == 0 { v(c.end - c.at, 0.0, 2.0 * h).norm() } else { v(1.0, 0.0, 0.0) };
        tried += 1;
        worst = worst.max(line.dot(cut).abs().min(1.0).acos().to_degrees());
    } }
    println!("{tried} shots, worst {worst:.0} degrees off");
    assert!(tried > 35 && worst < 5.0);
}
#[test] fn one_shot_splits_a_plate_and_loses_nothing() {
    for s in 0..SHIPS.len() {
        let mut g = fresh(s, 1);
        quiet(&mut g);
        let (i, e, t) = plate(&g);
        let (n, was, joints) = (g.parts.len(), total(&g), g.joints.iter().filter(|j| j.a == i || j.b == i).count());
        g.eye = e;
        aim_at(&mut g, t);
        g.key(7, true); g.step(); g.key(7, false);
        assert_eq!(g.parts.len(), n + 1, "{}: {} did not split, aim {:?} at {:.1} m, {:?}, {:?}", SHIPS[s].name, g.parts[i].name, g.aim.hit, g.aim.t, g.split_at(i, g.aim.n, g.aim.p), g.marked);
        let now = total(&g);
        assert!((now.0 - was.0).abs() < was.0 * 1e-4 && (now.1 - was.1).abs() < was.1 * 1e-4, "{}: {was:?} became {now:?}", SHIPS[s].name);
        assert!(g.parts[i].mass > 1.0 && g.parts[n].mass > 1.0);
        // the seams moved to whichever half they sit on
        assert_eq!(g.joints.iter().filter(|j| [j.a, j.b].iter().any(|x| *x == i || *x == n)).count(), joints);
        for j in g.joints.iter().filter(|j| j.alive) { for (k, x) in [(0, j.a), (1, j.b)] { assert_eq!(j.on[k].0, x); let d = g.parts[x].sdf(j.pos).0; assert!(d < 0.35, "{}: a seam hangs {d:.2} m off {}", SHIPS[s].name, g.parts[x].name); } }
    }
}
#[test] fn shots_need_a_moment_between_them_and_upgrades_help() {
    let count = |lv: u8| { let mut g = fresh(0, lv); g.eye = v(0.0, 60.0, 0.0); g.key(7, true); for _ in 0..180 { g.step(); } g.shot.n };
    assert_eq!((count(0), count(4)), (5, 11));
    assert!(fresh(0, 4).blade() > 2.0 * fresh(0, 0).blade());
}
#[test] fn a_full_line_warns_before_it_lights() {
    let mut g = fresh(2, 0);
    let i = (0..g.parts.len()).find(|&i| g.volatile(i) && g.parts[i].role == Role::FuelLine && vantage(&g, g.ppos(i), Hit::Part(i), 3).is_some()).expect("no line in reach");
    let t = g.ppos(i);
    let e = vantage(&g, t, Hit::Part(i), 3).unwrap();
    for (shots, fires) in [(1, 0), (2, 1)] {
        g = fresh(2, 0);
        g.eye = e;
        // blade along whichever way misses the collars
        aim_at(&mut g, t);
for _ in 0..shots { g.key(7, true); g.step(); g.key(7, false); while g.reload > 0.0 { g.eye = e; g.vel = ZERO; g.step(); } }
        if fires == 0 { assert!(g.fires.is_empty(), "one shot lit it"); assert!(g.msgs.iter().any(|m| m.0.contains("holds fuel"))); } else { assert!(!g.fires.is_empty(), "two shots did not"); }
    }
}
#[test] fn stray_pieces_keep_their_value_until_paid() {
    let mut g = fresh(0, 4);
    let was = total(&g);
    while let Some(k) = (0..g.joints.len()).find(|&k| g.joints[k].alive) { g.cut_joint(k); }
    let now = total(&g);
    assert!((was.0 - now.0).abs() < 0.1 && (was.1 - now.1).abs() < 0.1);
}

/// Shots from all angles, over and over, into the same plate: every piece keeps a real shape, nothing is lost,
/// and what the ray hits agrees with what the body touches.
#[test] fn slanted_cuts_can_be_cut_again() {
    let (mut cuts, mut slants) = (0, 0);
    for s in 0..SHIPS.len() {
        let mut g = fresh(s, 1);
        quiet(&mut g);
        let (first, ..) = plate(&g);
        let src = g.parts[first].src;
        let sum = |g: &Game| g.parts.iter().filter(|p| p.src == src).fold((0.0f32, 0.0f32, 0.0f32), |a, p| (a.0 + p.mass, a.1 + p.value, a.2 + p.prims[0].volume()));
        let was = sum(&g);
        let mut r = Rng(5 + s as u32);
        for _ in 0..14 {
            let mine: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].src == src).collect();
            let i = mine[(r.f() * mine.len() as f32) as usize % mine.len()];
            let (at, q) = g.pose(i);
            let n = q.rot(v(0.0, 1.0, 0.0));
            g.eye = at + n * 3.0;
            aim_at(&mut g, at);
            g.view = g.view.mul(Q::axis(v(0.0, 0.0, 1.0), r.r(0.0, 6.2)));
            let Some(c) = g.split_at(i, n, at) else { continue };
            slants += c.line.is_some() as i32;
            cuts += 1;
            g.cut_part(i, c);
            for k in [i, g.parts.len() - 1] {
                let p = g.parts[k].prims[0];
                assert!(p.volume() > 0.0 && g.parts[k].mass > 0.0 && p.outline().len() >= 3);
                for _ in 0..40 {
                    let o = v(r.r(-3.0, 3.0), 2.0, r.r(-3.0, 3.0));
                    let hit = p.ray(o, v(0.0, -1.0, 0.0));
                    let d = p.sdf(v(o.x, 0.0, o.z)).0;
                    assert!(d.abs() < 1e-3 || hit.is_some() == (d < 0.0), "ray and body disagree: {hit:?} {d}");
                }
            }
        }
        let now = sum(&g);
        assert!((now.0 / was.0 - 1.0).abs() < 1e-3 && (now.1 / was.1 - 1.0).abs() < 1e-3, "{was:?} became {now:?}");
        assert!(now.2 < was.2 && now.2 > was.2 * 0.8, "volume {} became {}", was.2, now.2);
    }
    println!("{cuts} cuts, {slants} slanted");
    assert!(cuts > 40 && slants > 20);
}
