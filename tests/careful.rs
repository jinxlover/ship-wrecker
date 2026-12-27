//! Careful Noon: the shell folds without hitting itself, the order matters, and bounces go where the design says.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*};

const S: usize = CAREFUL;
fn named(g: &Game, n: &str) -> Vec<usize> { (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.parts[i].name == n).collect() }
/// What the display would show for where the player looks now.
fn see(g: &mut Game) { g.aim = g.cast(g.eye, g.fwd(), 80.0, true); g.focus = g.find_focus(); g.look_along(); }
/// Drop the shell's power the quick way and let it settle.
fn fold(g: &mut Game) { let b = named(g, "Shell breaker")[0]; g.parts[b].on = false; g.nets(); g.eye = v(0.0, 2.0, -30.0); wait(g, 4.0, |_| false); }
/// What pressing E would do, read off the screen.
fn prompt(g: &mut Game, i: usize, from: V3) -> String { let t = g.ppos(i); g.eye = from; g.vel = ZERO; aim_at(g, t); g.step(); let (k, s) = g.usable().expect("no prompt"); assert_eq!(k, i, "looking at {}", g.parts[k].name); s }
/// How deep any part of a petal sits in something it does not belong to.
fn clash(g: &Game) -> Vec<String> {
    let mut out = vec![];
    let mut pts = vec![];
    for (i, p) in g.parts.iter().enumerate().filter(|(_, p)| p.alive && p.hinge > 0) {
        for (k, q) in g.parts.iter().enumerate().filter(|(k, q)| *k != i && q.alive && q.hinge != p.hinge) {
            let _ = k;
            if (p.pos - q.pos).len() > p.radius + q.radius { continue; }
            let mut deep = 0.0f32;
            for x in &p.prims { x.samples(&mut pts); for l in &pts { deep = deep.max(-q.sdf(p.pos + p.rot.rot(x.pos + x.rot.rot(*l))).0); } }
            if deep > 0.05 { out.push(format!("{} is {deep:.2} m inside {}", p.name, q.name)); }
        }
    }
    out.sort(); out.dedup();
    out
}

#[test]
fn the_shell_folds_clear_of_everything_once_the_mast_is_gone() {
    let mut g = fresh(S, 0);
    assert_eq!(clash(&g), Vec::<String>::new(), "built open");
    let mast = named(&g, "Sight mast")[0];
    g.parts[mast].alive = false;
    for l in named(&g, "Sighting lens") { g.parts[l].alive = false; }
    let b = named(&g, "Shell breaker")[0];
    g.parts[b].on = false; g.nets();
    let mut worst = vec![];
    for _ in 0..20 { g.eye = v(0.0, 2.0, -30.0); g.vel = ZERO; for _ in 0..11 { g.step(); } worst.extend(clash(&g)); }
    worst.sort(); worst.dedup();
    assert!(g.hinges.iter().filter(|h| h.what == "shell").all(|h| h.at == 1.0));
    assert!(worst.is_empty(), "{worst:#?}");
    assert!(g.slips.is_empty(), "folding in good order cost something");
}

#[test]
fn folding_on_to_the_mast_costs_three_mirrors_and_the_prompt_says_so() {
    let mut g = fresh(S, 0);
    let b = named(&g, "Shell breaker")[0];
    assert_eq!(g.in_the_way(b), Some(("shell", "Sight mast")));
    assert_eq!(g.in_the_way(named(&g, "Sun furnace breaker")[0]), None);
    let at = g.ppos(b) + X * 1.0;
    assert_eq!(prompt(&mut g, b, at), "Open the shell breaker. The sight mast is in the shell's way");
    let before: f32 = named(&g, "Shell mirror").iter().map(|&i| g.parts[i].value).sum();
    fold(&mut g);
    let after: f32 = named(&g, "Shell mirror").iter().map(|&i| g.parts[i].value).sum();
    assert!((after / before - 0.7).abs() < 0.01, "kept {:.2}", after / before);
    // swung open by hand it would hit the mast again on the way back, and says that too
    let m = named(&g, "Shell rib")[2];
    let h = g.parts[m].hinge as usize - 1;
    let from = |g: &Game| g.ppos(m) + g.parts[m].rot.rot(-Y) * 2.0;
    let e = from(&g);
    assert_eq!(prompt(&mut g, m, e), "Swing the mirror open");
    g.hinges[h].want = false;
    let e = from(&g);
    assert_eq!(prompt(&mut g, m, e), "Fold the mirror in. The sight mast is in its way");
    g.hinges[h].want = true;
    // it stops where it touches: not short of the mast, not through it
    let mast = named(&g, "Sight mast")[0];
    for m in named(&g, "Shell mirror").into_iter().skip(1).take(3) {
        let mut pts = vec![];
        let p = &g.parts[m];
        p.prims[0].samples(&mut pts);
        let d = pts.iter().map(|l| g.parts[mast].sdf(p.pos + p.rot.rot(*l)).0).fold(9.0, f32::min);
        println!("{} stops {d:.2} m from the mast", p.label);
        assert!(d > -0.15 && d < 0.45, "{} stops {d:.2} m from the mast", p.label);
    }
}

/// The start of the shift: the lesson mirror is in reach and its bounce lands on the clamp of cover 1.
#[test]
fn the_lesson_works_from_the_way_in() {
    let mut g = fresh(S, 0);
    let (m, s) = (named(&g, "Sighting mirror")[0], g.eye);
    let near = (0..g.parts.len()).filter(|&i| g.parts[i].role == Role::Mirror).min_by(|&a, &b| (g.ppos(a) - s).len().total_cmp(&(g.ppos(b) - s).len()));
    assert_eq!(near, Some(m), "another mirror is nearer the start");
    let k = (0..g.joints.len()).find(|&k| { let j = &g.joints[k]; j.alive && g.parts[j.a].label == "COVER 1" }).unwrap();
    let mut told = false;
    let hits = (0..20).filter(|i| {
        g.eye = s.lerp(g.ppos(m), 0.3 + 0.025 * *i as f32); g.vel = ZERO;
        let t = g.ppos(m); aim_at(&mut g, t);
        for _ in 0..5 { g.step(); }
        if i % 5 == 0 { println!("{i}: {:?} from {:?}, clamp {:?}, lands {:?}", g.bounce_word(), g.eye, g.jpos(k), g.rays[g.rays.len() / 2].aim.p); }
        told |= g.msgs.iter().any(|m| m.0.starts_with("Polished"));
        assert!(!g.rays.iter().any(|r| r.back), "the lesson bites");
        g.marked.contains(&k) && g.rays.iter().any(|r| !r.via.is_empty())
    }).count();
    assert!(told && hits >= 12, "lit the clamp from {hits} of 20 places on the way in");
}

/// The two clips of each shell mirror, the narrow end first.
fn clips(g: &Game) -> Vec<(usize, [usize; 2])> {
    named(g, "Shell mirror").into_iter().map(|m| {
        let mut c: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].alive && g.joints[k].a == m).collect();
        c.sort_by(|&a, &b| g.local(m, g.jpos(a)).z.total_cmp(&g.local(m, g.jpos(b)).z));
        (m, [c[0], c[1]])
    }).collect()
}
/// Stand somewhere this clip can be seen from and aim at it.
fn stand(g: &mut Game, k: usize, r: &mut Rng) {
    let t = g.jpos(k);
    for _ in 0..4000 {
        let e = t + r.dir() * r.r(1.5, 7.0);
        if g.cast(e, (t - e).norm(), 20.0, false).hit != Hit::Joint(k) || sdf(g, e) < 0.5 { continue; }
        g.eye = e; g.vel = ZERO; g.turned = r.r(0.0, 1.0) < 0.5; aim_at(g, t);
        see(g);
        if g.focus.is_some_and(|f| f.0 == k) { return; }
    }
    panic!("clip {k} cannot be seen");
}
/// Hold the trigger until it fires. Returns how long a warning had been up by then.
fn fire(g: &mut Game) -> f32 {
    let (n, mut up) = (g.shot.n, 0.0);
    wait(g, 1.0, |g| g.reload <= 0.0);
    g.input.laser = true;
    for _ in 0..60 { if g.shown.as_ref().is_some_and(|w| w.bad) { up += DT; } g.vel = ZERO; g.step(); if g.shot.n > n { break; } }
    g.input.laser = false;
    assert_eq!(g.shot.n, n + 1, "it never fired");
    up
}

/// Shots at the shell clips from anywhere take the clip and nothing else, and only the wide end is warned of.
#[test]
fn a_clip_shot_takes_the_clip_and_nothing_else() {
    for folded in [false, true] {
        let mut g = fresh(S, 0);
        if folded { let m = named(&g, "Sight mast")[0]; g.parts[m].alive = false; for l in named(&g, "Sighting lens") { g.parts[l].alive = false; } fold(&mut g); }
        let mut r = Rng(5);
        for n in 0..200 {
            let (_, c) = clips(&g)[n % 5];
            let end = n / 5 % 2;
            stand(&mut g, c[end], &mut r);
            assert_eq!(g.marked, vec![c[end]]);
            assert!(g.rays.iter().all(|r| r.via.is_empty()) && g.cracks().is_empty());
            assert_eq!(g.bounce_word().is_some_and(|w| w.1 && w.0.starts_with("Narrow end first")), end == 1);
        }
    }
}

/// Curved glass freed at the wide end first bends, creaks and cracks. Narrow end first is safe for ever, and so is a second cut in time.
#[test]
fn the_narrow_end_goes_first() {
    let mut r = Rng(3);
    for m in 0..5 {
        // the right order, with all the time in the world between
        let mut g = fresh(S, 0);
        let (p, c) = clips(&g)[m];
        let worth = g.parts[p].value;
        stand(&mut g, c[0], &mut r);
        assert_eq!(fire(&mut g), 0.0, "warned of a safe cut");
        assert!(!g.joints[c[0]].alive);
        wait(&mut g, 20.0, |_| false);
        assert!(g.strain.is_empty() && g.parts[p].value == worth);
        stand(&mut g, c[1], &mut r);
        assert_eq!(fire(&mut g), 0.0);
        wait(&mut g, 8.0, |_| false);
        assert!(g.parts[p].value == worth && g.slips.is_empty() && g.lost == 0.0);
        // the wrong order, saved in time or not
        for late in [false, true] {
            let mut g = fresh(S, 0);
            stand(&mut g, c[1], &mut r);
            let up = fire(&mut g);
            assert!(up >= 0.25 - 2.0 * DT, "it was warned of for only {up} s");
            assert!(!g.joints[c[1]].alive);
            g.step();
            assert!(g.strain.iter().any(|s| s.0 == p) && g.strained(p) == g.seam_at(c[0], 0.0), "nothing shows that it is bending");
            assert!(g.msgs.iter().any(|m| m.0.contains("bending on one clip")));
            wait(&mut g, if late { 5.5 } else { 4.0 }, |_| false);
            assert_eq!(g.parts[p].value, worth, "it cracked early");
            if !late { stand(&mut g, c[0], &mut r); fire(&mut g); }
            wait(&mut g, 8.0, |_| false);
            assert_eq!(g.parts[p].value, if late { worth * 0.5 } else { worth });
            assert!(g.strain.is_empty() && g.slips.len() == late as usize);
        }
    }
}

/// A player who does what the words say never cracks a pane. One who takes the clips as they come often does.
#[test]
fn care_keeps_the_glass_and_haste_does_not() {
    // one shift: how many panes cracked, and how many clips were cut at the wrong end
    let shift = |careful: bool, seed: u8| {
        let mut g = fresh(S, seed);
        let mut r = Rng(seed as u32 * 7919);
        let mut wrong = 0;
        let mut todo: Vec<usize> = clips(&g).iter().flat_map(|c| c.1).collect();
        while !todo.is_empty() {
            let n = r.r(0.0, todo.len() as f32 - 0.01) as usize;
            stand(&mut g, todo[n], &mut r);
            if careful && g.shown.as_ref().is_some_and(|w| w.bad) { continue; }
            let k = todo.swap_remove(n);
            wrong += (fire(&mut g) > 0.0) as usize;
            assert!(!g.joints[k].alive);
            // two seconds to look round for the next one
            wait(&mut g, 2.0, |_| false);
        }
        wait(&mut g, 8.0, |_| false);
        [g.parts.iter().filter(|p| p.name == "Shell mirror" && p.param[2] > 0.0).count(), wrong]
    };
    let all = |careful: bool| std::thread::scope(|s| {
        let runs: Vec<_> = (0..4u8).map(|t| s.spawn(move || (0..5).map(|n| shift(careful, 1 + t * 5 + n)).fold([0, 0], |a, b| [a[0] + b[0], a[1] + b[1]]))).collect();
        runs.into_iter().map(|r| r.join().unwrap()).fold([0, 0], |a, b| [a[0] + b[0], a[1] + b[1]])
    });
    let (care, haste) = (all(true), all(false));
    println!("of 100 panes the careful player cracked {}, the careless one {} after {} cuts at the wrong end", care[0], haste[0], haste[1]);
    assert_eq!(care, [0, 0]);
    assert!(haste[0] >= 25);
}

/// The furnace's two hold-down clamps cannot be seen straight on until a shield is off, but the mirror on the deck reaches them.
#[test]
fn the_inspection_mirrors_earn_their_place() {
    let mut g = fresh(S, 0);
    for k in (0..g.joints.len()).filter(|&k| g.joints[k].alive && g.parts[g.joints[k].a].name == "Sun furnace" && g.parts[g.joints[k].b].name == "Furnace tower").collect::<Vec<_>>() {
        let t = g.jpos(k);
        let mut r = Rng(3);
        let straight = (0..20000).filter(|_| { let d = r.dir(); let e = t + d * r.r(0.8, 12.0); g.cast(e, -d, 14.0, false).hit == Hit::Joint(k) && sdf(&g, e) > 0.42 }).count();
        // a chink a hair wide is not a way in
        assert!(straight <= 4, "the clamp at {t:?} can be shot straight on from {straight} of 20000 places");
        let m = named(&g, "Inspection mirror").into_iter().min_by(|&a, &b| (g.ppos(a) - t).len().total_cmp(&(g.ppos(b) - t).len())).unwrap();
        let c = g.ppos(m);

        let (mut spots, mut good) = (0, 0);
        for _ in 0..3000 {
            let e = c + v(t.x.signum() * r.r(1.0, 6.0), r.r(0.3, 4.0), r.r(-2.0, 2.0));
            if sdf(&g, e) < 0.45 || g.cast(e, (c - e).norm(), 14.0, false).hit != Hit::Part(m) { continue; }
            spots += 1;
            g.eye = e; aim_at(&mut g, c);
            see(&mut g);
            if g.marked.contains(&k) && !g.bounce_word().is_some_and(|w| w.1) { good += 1; }
        }
        println!("clamp at x {:.1}: {good} of {spots} places on that side of the deck reach it off the mirror", t.x);
        assert!(good * 12 > spots, "only {good} of {spots}");
    }
}

/// Taking the shell's power away, or a petal off a working shell, always says what it costs first.
#[test]
fn there_is_no_free_way_round_the_order() {
    let g = fresh(S, 0);
    let live = |k: usize| g.joints[k].line == Line::Power && g.powered(g.joints[k].a) && g.powered(g.joints[k].b);
    let collars: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].alive && g.parts[g.joints[k].a].name == "Shell rib" && g.parts[g.joints[k].b].name == "Shell motor").collect();
    assert_eq!(collars.len(), 5);
    assert!(collars.iter().all(|&k| live(k)), "a petal comes off a working shell for nothing");
    let mut told = 0;
    for k in (0..g.joints.len()).filter(|&k| g.joints[k].alive && live(k)) {
        let mut a = fresh(S, 0);
        a.marked = vec![k];
        let word = a.bounce_word().is_some_and(|w| w.0.contains("fold into the sight mast"));
        a.cut_joint(k);
        a.eye = v(0.0, 2.0, -30.0);
        wait(&mut a, 4.0, |_| false);
        let cracked = named(&a, "Shell mirror").iter().filter(|&&i| a.parts[i].param[2] > 0.0).count();
        assert_eq!(word, cracked > 0, "{} / {}: {cracked} cracked", g.parts[g.joints[k].a].name, g.parts[g.joints[k].b].name);
        told += word as u32;
    }
    println!("{told} live seams fold the shell on to the mast, and all say so");
    assert!(told >= 4);
}

#[test]
fn open_covers_clear_everything() {
    let mut g = fresh(S, 0);
    g.eye = v(0.0, 2.0, -30.0);
    let covers: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].role == Role::Cover && g.parts[i].slide != ZERO).collect();
    for &i in &covers { g.parts[i].on = true; }
    wait(&mut g, 4.0, |_| false);
    let mut pts = vec![];
    for &i in &covers {
        assert!(g.parts[i].open > 0.99);
        for (k, q) in g.parts.iter().enumerate().filter(|(k, q)| *k != i && q.alive) {
            let p = &g.parts[i];
            p.prims[0].samples(&mut pts);
            let deep = pts.iter().map(|l| -q.sdf(p.pos + p.rot.rot(p.prims[0].pos + *l)).0).fold(0.0f32, f32::max);
            assert!(deep < 0.02, "an open cover is {deep:.3} m inside {} ({k}) at {:?}", q.name, q.pos);
        }
    }
}

#[test]
fn folding_on_to_the_mast_costs_more_than_a_shock() {
    let mut g = fresh(S, 0);
    fold(&mut g);
    let lost = 100 - g.safety();
    assert!(lost >= 35, "only {lost} percent of safety");
}

#[test]
fn a_cracked_mirror_does_not_fill_the_order() {
    for broken in [false, true] {
        let mut g = fresh(S, 0);
        let m = named(&g, "Shell mirror")[0];
        if broken { g.crack(m); }
        for k in (0..g.joints.len()).filter(|&k| g.joints[k].a == m || g.joints[k].b == m).collect::<Vec<_>>() { g.cut_joint(k); }
        let b = g.parts[m].body;
        g.bodies[b].pos = g.bays[2].pos; g.bodies[b].vel = ZERO;
        g.eye = v(0.0, 2.0, -30.0);
        wait(&mut g, 2.0, |g| !g.parts[m].alive);
        assert!(!g.parts[m].alive, "never went in");
        assert_eq!(g.jobs[0], !broken as u32);
    }
}

/// The bounce has to free the furnace by itself, or it saves nothing.
#[test]
fn two_bounced_cuts_free_the_furnace_from_its_tower() {
    let g = fresh(S, 0);
    let (f, t) = (named(&g, "Sun furnace")[0], named(&g, "Furnace tower")[0]);
    assert!(!g.joints.iter().any(|j| j.alive && [j.a, j.b].contains(&f) && [j.a, j.b].iter().any(|&i| g.parts[i].name == "Furnace shield")));
    assert_eq!(g.joints.iter().filter(|j| j.alive && [j.a, j.b].contains(&f) && [j.a, j.b].contains(&t)).count(), 2);
}

/// The dashed line has to end where the words say, and the words must not hide a seam met head on.
#[test]
fn the_line_ends_where_the_words_say() {
    let mut g = fresh(S, 0);
    let glass: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].role == Role::Mirror).collect();
    let clips: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].alive && (glass.contains(&g.joints[k].a) || glass.contains(&g.joints[k].b))).collect();
    let mut r = Rng(11);
    let mut seams = 0;
    for n in 0..20000 {
        if seams >= 300 { break; }
        let t = if n % 2 == 0 { let p = &g.parts[glass[r.r(0.0, glass.len() as f32 - 0.01) as usize]]; p.pos + p.rot.rot(v(r.r(-0.6, 0.6) * p.half.x, p.half.y, r.r(-0.6, 0.6) * p.half.z)) } else { g.jpos(clips[r.r(0.0, clips.len() as f32 - 0.01) as usize]) };
        let e = t + r.dir() * r.r(2.0, 7.0);
        if sdf(&g, e) < 0.5 { continue; }
        g.eye = e; g.turned = r.r(0.0, 1.0) < 0.5; aim_at(&mut g, t);
        see(&mut g);
        let Some((word, false)) = g.bounce_word() else { continue };
        let name = |k: usize| format!("{} / {}", g.parts[g.joints[k].a].name, g.parts[g.joints[k].b].name);
        if let Some(s) = word.split("ounces to ").nth(1).filter(|s| s.contains(" / ")) {
            let end = *g.bounces()[0].path.last().unwrap();
            assert!(g.marked.iter().any(|&k| name(k) == s && (g.seam_at(k, 0.0) - end).len() < g.joints[k].half.len() + 0.1), "says {word}, line ends at {end:?}");
            seams += 1;
        }
        assert!(g.focus.is_none(), "the crosshair is on a seam and the words speak of a bounce");
    }
    println!("{seams} bounces on to seams");
    assert!(seams >= 100);
}
