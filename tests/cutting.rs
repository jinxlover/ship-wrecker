//! The cutter: aimed at a seam it closes on that seam and wastes nothing; aimed at bare plate it splits the plate and burns some of its worth.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*};

fn shoot(g: &mut Game) { g.key(7, true); g.step(); g.key(7, false); for _ in 0..60 { g.step(); } }
fn quiet(g: &mut Game) { for m in &mut g.melts { if m.amount > 0.0 { m.set = 1.0; } } for r in &mut g.rotors { r.w = 0.0; r.driven = false; r.pinned = true; } for m in &mut g.machines { m.run = ship_wrecker::machines::Run::Pinned; } for r in &mut g.rooms { r.p = 0.0; } for p in &mut g.parts { if matches!(p.role, Role::Breaker | Role::FuelValve | Role::Feed) { p.on = false; } if matches!(p.role, Role::FuelLine | Role::Bottle) { p.content = 0.0; } } for h in &mut g.hinges { h.drive = None; } g.nets(); }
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
/// How far a point is from the line a joint lies on.
fn off(g: &Game, k: usize, p: V3) -> f32 { let h = g.joints[k].half.x; let l = (g.seam_at(k, 1.0) - g.seam_at(k, 0.0)).norm(); let d = p - g.seam_at(k, 0.0); (d - l * d.dot(l).clamp(-h, h)).len() }
/// On every ship, every seam: once it can be aimed at, the blade lies on it, no longer than it, and the shots burn that seam and nothing else.
#[test] fn the_blade_matches_the_seam_it_is_aimed_at() {
    for s in 0..SHIPS.len() {
        let mut g = fresh(s, 1);
        quiet(&mut g);
        let (mut tried, mut hidden) = (0, vec![]);
        // all of a small ship, an even spread over a large one
        let live: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].alive).collect();
        for &k in live.iter().step_by(live.len() / 90 + 1) {
            let j = g.joints[k].clone();
            let ends = [g.seam_at(k, 0.0), g.seam_at(k, j.half.x * 0.5), g.seam_at(k, -j.half.x * 0.5), g.jpos(k)];
            // somewhere the crosshair can rest on this seam and not on one that runs beside it
            let Some((t, e)) = ends.iter().flat_map(|&t| (0..3).map(move |n| (t, n))).find_map(|(t, n)| {
                let e = vantage(&g, t, Hit::Joint(k), 9 + n * 500 + k as u32)?;
                g.eye = e;
                g.focus = None;
                aim_at(&mut g, t);
                g.vel = ZERO;
                g.step();
                // the yard's own frame may stand there
                ((g.eye - e).len() < 0.01 && g.focus.map(|f| f.0) == Some(k)).then_some((g.view, e))
            }) else { hidden.push(k); continue };
            let mut h = fresh(s, 1);
            quiet(&mut h);
            h.eye = e;
            h.view = t;
            h.key(7, true);
            h.step();
            // a warning about glass is up for a quarter of a second before the cutter fires
            for _ in 0..20 { if h.shot.n > 0 || !h.unread() { break; } h.step(); }
            h.key(7, false);
            tried += 1;
            assert!(h.shot.on && h.shot.n == 1, "{}: the blade did not close on seam {k}", SHIPS[s].name);
            // beside glass the blade stays wide on purpose, so that a bad angle still cracks the pane: it runs past the ends of the seam,
            // and the line is where each ray lands, which can be the front of a clamp. Seen from the eye it still has to cover the seam
            let glass = h.rays.iter().any(|r| !r.via.is_empty() || matches!(r.aim.hit, Hit::Part(i) if matches!(g.parts[i].role, Role::Mirror | Role::Lens))) || s == CAREFUL && [j.a, j.b].iter().any(|&i| matches!(g.parts[i].role, Role::Mirror | Role::Lens));
            let (mid, l) = (g.seam_at(k, 0.0), g.seam_at(k, 1.0) - g.seam_at(k, 0.0));
            let over = (mid - e).cross(l).norm();
            let on: Vec<V3> = h.shot.line.iter().copied().filter(|&p| !glass || (p - mid).dot(l.norm()).abs() <= j.half.x).collect();
            assert!(!on.is_empty() && on.iter().all(|&p| if glass { (p - e).dot(over).abs() < 0.02 } else { off(&g, k, p) < 0.02 }), "{}: the blade left seam {k} ({} / {}, {:?} {:.2} m) for {:?}", SHIPS[s].name, g.parts[j.a].name, g.parts[j.b].name, j.kind, j.half.x * 2.0, h.marked);
            let l = (h.shot.line[0] - h.shot.line[12]).len();
            assert!(glass || l <= j.half.x * 2.0 + 0.01 && l <= h.blade() * 2.0 + 0.01, "{}: {l:.2} m of blade on {:.2} m of seam", SHIPS[s].name, j.half.x * 2.0);
            if j.shots(h.blade()) == 1 { assert!(!h.joints[k].alive, "{}: seam {k} held", SHIPS[s].name); }
            if j.half.x > h.blade() + 0.26 { assert!(h.joints[k].alive, "{}: seam {k} of {:.1} m went in one", SHIPS[s].name, j.half.x * 2.0); }
            // a loaded part may tear the latches beside it, by its own rule
            for (m, q) in h.joints.iter().enumerate() { if m != k && g.joints[m].alive && q.kind != Kind::Latch && !(glass && h.marked.contains(&m)) { assert!(q.alive && q.left == g.joints[m].left, "{}: seam {m} went with {k}", SHIPS[s].name); } }
            assert_eq!(h.burned, 0.0, "{}: a clean cut cost something", SHIPS[s].name);
            assert_eq!(h.parts.len(), g.parts.len());
        }
        println!("{}: {tried} seams aimed at, {} hidden behind other parts at first", SHIPS[s].name, hidden.len());
        assert!(tried > hidden.len(), "{}: {} of {} seams cannot be seen", SHIPS[s].name, hidden.len(), tried + hidden.len());
    }
}
/// A long seam is cut along its length, one blade at a time, and a better cutter needs fewer shots.
#[test] fn long_seams_take_several_shots() {
    let count = |lv: u8| {
        let mut g = fresh(1, lv);
        quiet(&mut g);
        let k = (0..g.joints.len()).filter(|&k| g.joints[k].kind == Kind::Weld && vantage(&g, g.jpos(k), Hit::Joint(k), 3).is_some()).max_by(|&a, &b| g.joints[a].half.x.total_cmp(&g.joints[b].half.x)).unwrap();
        let want = g.joints[k].shots(g.blade());
        let mut n = 0;
        while g.joints[k].alive && n < 12 { let t = g.jpos(k);
            // a view where the blade has closed on this seam, as a player would wait for
            for m in 0..20 { g.eye = vantage(&g, t, Hit::Joint(k), 5 + n + m * 50).expect("no view of what is left"); g.vel = ZERO; let e = g.eye; aim_at(&mut g, t); g.step(); if g.marked == [k] && (g.eye - e).len() < 0.01 { break; } }
            shoot(&mut g); n += 1; }
        assert!(n as usize <= want && n as usize + 1 >= want, "{n} shots, {want} expected");
        assert_eq!(g.burned, 0.0);
        n
    };
    let (a, b) = (count(0), count(4));
    println!("{a} shots with the first cutter, {b} with the best");
    assert!(a >= 3 && b < a);
}
/// Welds lie where both parts are; clamps are few, big, and no bigger than what they hold.
#[test] fn what_holds_the_ships_together() {
    for s in 0..SHIPS.len() {
        let g = fresh(s, 0);
        let live: Vec<&Joint> = g.joints.iter().filter(|j| j.alive).collect();
        let clamps: Vec<&&Joint> = live.iter().filter(|j| j.kind == Kind::Clamp).collect();
        assert!(clamps.len() <= 8 && !live.iter().any(|j| j.kind == Kind::Bracket), "{}: {} clamps", SHIPS[s].name, clamps.len());
        for j in clamps { for i in [j.a, j.b] { let p = &g.parts[i]; assert!(p.radius > 1.0 && j.half.len() < p.radius * 0.75, "{}: a clamp {:.1} m long on {}", SHIPS[s].name, j.half.x * 2.0, p.name); } }
        let mut worst = (0.0f32, "", "");
        for j in live.iter().filter(|j| j.kind == Kind::Weld) { for u in [-0.95f32, -0.5, 0.0, 0.5, 0.95] {
            let p = j.pos + j.rot.rot(v(j.half.x * u, j.half.y - 0.012, 0.0));
            let d = g.parts[j.a].sdf(p).0.max(g.parts[j.b].sdf(p).0);
            if d > worst.0 { worst = (d, g.parts[j.a].name, g.parts[j.b].name); }
        } }
        println!("{}: worst weld {:.2} m off, {} / {}", SHIPS[s].name, worst.0, worst.1, worst.2);
        assert!(worst.0 < 0.3, "{}: a weld floats {:.2} m off {} / {}", SHIPS[s].name, worst.0, worst.1, worst.2);
    }
}
/// Cutting into the part costs: a little for one cut, most of it for a part in scraps, and the pay shows it.
#[test] fn a_shredded_part_pays_far_less() {
    let mut g = fresh(0, 1);
    quiet(&mut g);
    let (i, e, t) = plate(&g);
    let whole = g.parts[i].value;
    g.eye = e;
    aim_at(&mut g, t);
    g.key(7, true); g.step(); g.key(7, false);
    let one: f32 = g.parts.iter().map(|p| p.spoilt).fold(0.0, f32::max) * 2.0;
    assert!(one > 0.0 && one < whole * 0.05, "one cut across cost {one:.0} of {whole:.0}");
    // keep cutting whatever is under the crosshair
    let src = g.parts[i].src;
    for n in 0..60 {
        let Some(k) = (0..g.parts.len()).filter(|&k| g.parts[k].src == src && g.parts[k].alive).max_by(|&a, &b| g.parts[a].half.x.max(g.parts[a].half.z).total_cmp(&g.parts[b].half.x.max(g.parts[b].half.z))) else { break };
        let t = g.ppos(k);
        let Some(e) = vantage(&g, t, Hit::Part(k), 900 + n) else { continue };
        g.eye = e; g.vel = ZERO;
        aim_at(&mut g, t);
        if n % 2 == 1 { g.key(14, true); g.key(14, false); }
        shoot(&mut g);
    }
    let left: f32 = g.parts.iter().filter(|p| p.src == src && p.alive).map(|p| p.value).sum();
    println!("{} pieces, {left:.0} of {whole:.0} left", g.parts.iter().filter(|p| p.src == src).count());
    assert!(left < whole * 0.75);
    assert!((g.burned - g.lost).abs() < 1.0);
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
    // the houses of the Evening Ropewalk are small, and so are their plates
    let (w, l) = if g.which == ROPEWALK { (0.8, 0.6) } else { (1.0, 0.75) };
    (0..g.parts.len()).filter(|&i| g.parts[i].half.x > w && g.parts[i].half.z > l && g.parts[i].bay == Bay::Press && g.parts[i].prims.len() == 1).find_map(|i| {
        let t = g.ppos(i);
        let e = vantage(g, t, Hit::Part(i), 31)?;
        // skimming along a plate, the blade reaches the seams at its ends, and a seam always goes first
        if g.pose(i).1.inv((e - t).norm()).y.abs() < 0.35 { return None; }
        ((0..g.joints.len()).all(|k| !g.joints[k].alive || off(g, k, t) > 0.45)).then_some((i, e, t))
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
/// The cut costs its own width and nothing more, and what was joined stays joined.
#[test] fn one_shot_splits_a_plate_and_costs_only_the_cut() {
    for s in 0..SHIPS.len() {
        let mut g = fresh(s, 1);
        quiet(&mut g);
        let (i, e, t) = plate(&g);
        let (n, was, joints) = (g.parts.len(), total(&g), g.joints.iter().filter(|j| j.half.x > 0.0 && (j.a == i || j.b == i)).count());
        g.eye = e;
        aim_at(&mut g, t);
        g.key(7, true); g.step(); g.key(7, false);
        assert_eq!(g.parts.len(), n + 1, "{}: {} did not split, aim {:?} at {:.1} m, {:?}, {:?}", SHIPS[s].name, g.parts[i].name, g.aim.hit, g.aim.t, g.split_at(i, g.aim.n, g.aim.p), g.marked);
        let now = total(&g);
        assert!((now.0 - was.0).abs() < was.0 * 1e-4 && (now.1 + g.burned - was.1).abs() < was.1 * 1e-4 && g.burned < g.parts[i].value * 0.06 + 1.0, "{}: {was:?} became {now:?}", SHIPS[s].name);
        assert!(g.parts[i].mass > 1.0 && g.parts[n].mass > 1.0);
        // the seams moved to whichever half they sit on
        assert!(g.joints.iter().filter(|j| j.half.x > 0.0 && [j.a, j.b].iter().any(|x| *x == i || *x == n)).count() >= joints);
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
/// A winch is drawn as a drum on feet, so its seam shows in the gap under the drum. Aimed at that line, the blade closes on it.
#[test] fn the_seam_under_a_winch_can_be_cut_where_it_shows() {
    let mut g = fresh(0, 1);
    let i = g.parts.iter().position(|p| p.name == "Winch").unwrap();
    let k = (0..g.joints.len()).find(|&k| g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i)).unwrap();
    let t = g.seam_at(k, 0.0);
    for high in [1.4, 2.2] {
        g.eye = t + v(0.6, high, 6.0);
        g.focus = None;
        aim_at(&mut g, t);
        g.vel = ZERO;
        g.step();
        assert!(matches!(g.aim.hit, Hit::Part(p) if p == i) || g.aim.hit == Hit::Joint(k), "looking at {:?}", g.aim.hit);
        assert_eq!(g.focus.map(|f| f.0), Some(k), "from {high} m up");
    }
    // but not from above, with the drum in the way
    g.eye = t + v(0.0, 6.0, 0.0);
    g.focus = None;
    let mid = g.bodies[g.parts[i].body].at(g.parts[i].pos);
    aim_at(&mut g, mid);
    g.step();
    assert_eq!((g.aim.hit, g.focus), (Hit::Part(i), None));
}
