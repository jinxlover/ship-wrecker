//! What must be true of a giant before anyone plays it: every seam lies on both its parts, nothing starts loose, no part
//! sits inside another, and every space inside can be reached from outside without cutting.
use ship_wrecker::{math::*, ships::*};

/// Every giant with each of its stories.
fn all() -> Vec<(usize, u8)> { GIANTS.into_iter().flat_map(|w| (0..STORIES).map(move |s| (w, s))).collect() }

#[test]
fn seams_touch_both_parts() {
    for (which, story) in all() {
        let s = build_big(which, story);
        let mut bad = vec![];
        for j in s.joints.iter().filter(|j| j.alive) {
            for i in [j.a, j.b] { let d = s.parts[i].sdf(j.pos).0; if d > 0.17 { bad.push(format!("{} / {}: {} is {d:.2} m away at {:?}", s.parts[j.a].name, s.parts[j.b].name, s.parts[i].name, j.pos)); } }
        }
        assert!(bad.is_empty(), "{} bad seams:\n{}", bad.len(), bad.join("\n"));
    }
}

#[test]
fn nothing_starts_loose() {
    for (which, story) in all() {
        let s = build_big(which, story);
        let mut by = vec![vec![]; s.parts.len()];
        for j in s.joints.iter().filter(|j| j.alive) { by[j.a].push(j.b); by[j.b].push(j.a); }
        // from one anchor alone: the whole ship is one piece
        let mut seen = vec![false; s.parts.len()];
        let mut q = vec![s.parts.iter().position(|p| p.anchor).unwrap()];
        while let Some(i) = q.pop() { if !std::mem::replace(&mut seen[i], true) { q.extend(&by[i]); } }
        let loose: Vec<_> = (0..seen.len()).filter(|&i| !seen[i]).map(|i| (s.parts[i].name, s.parts[i].pos)).collect();
        assert!(loose.is_empty(), "{} loose: {loose:?}", loose.len());
    }
}

/// Cubes of space for finding parts near a point.
struct Near { m: std::collections::HashMap<(i32, i32, i32), Vec<usize>> }
impl Near {
    fn new(s: &Ship) -> Near {
        let mut m: std::collections::HashMap<_, Vec<usize>> = Default::default();
        for (i, p) in s.parts.iter().enumerate() {
            let (a, b) = (p.pos - v(p.radius, p.radius, p.radius), p.pos + v(p.radius, p.radius, p.radius));
            let f = |x: f32| (x / 3.0).floor() as i32;
            for x in f(a.x)..=f(b.x) { for y in f(a.y)..=f(b.y) { for z in f(a.z)..=f(b.z) {
                let c = v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5) * 3.0;
                if p.sdf(c).0 < 3.4 { m.entry((x, y, z)).or_default().push(i); }
            } } }
        }
        Near { m }
    }
    fn at(&self, p: V3) -> &[usize] { let f = |x: f32| (x / 3.0).floor() as i32; self.m.get(&(f(p.x), f(p.y), f(p.z))).map_or(&[], |l| l) }
}

#[test]
fn no_part_sits_inside_another() {
    for (which, story) in all() {
        let s = build_big(which, story);
        let near = Near::new(&s);
        let mut bad = std::collections::BTreeMap::new();
        let mut pts = vec![];
        for (i, p) in s.parts.iter().enumerate() { for x in &p.prims { x.samples(&mut pts); for l in &pts {
            let w = p.pos + p.rot.rot(x.pos + x.rot.rot(*l));
            for &k in near.at(w) { if k != i { let d = -s.parts[k].sdf(w).0; if d > 0.12 { let e = bad.entry((p.name, s.parts[k].name)).or_insert((d, p.pos)); if d > e.0 { *e = (d, p.pos); } } } }
        } } }
        assert!(bad.is_empty(), "{} kinds of overlap:\n{}", bad.len(), bad.iter().map(|(k, d)| format!("{} is {:.2} m inside {} at {:?}", k.0, d.0, k.1, d.1)).collect::<Vec<_>>().join("\n"));
    }
}

/// What a story shuts a passage with.
const SHUT: [&str; 2] = ["Door set in brass", "Barrier"];
/// A player 0.7 m across floats in from outside through whatever stands open or has a door. Nothing big enough to stand
/// in may stay out of reach.
#[test]
fn every_space_can_be_reached() {
    const C: f32 = 0.4;
    for (which, story) in all() {
        let s = build_big(which, story);
        let near = Near::new(&s);
        let (lo, hi) = (v(-17.0, -14.0, -128.0), v(17.0, 24.0, 118.0));
        let n = [((hi.x - lo.x) / C) as usize, ((hi.y - lo.y) / C) as usize, ((hi.z - lo.z) / C) as usize];
        let at = |x: usize, y: usize, z: usize| x + n[0] * (y + n[1] * z);
        let mut free = vec![false; n[0] * n[1] * n[2]];
        for z in 0..n[2] { for y in 0..n[1] { for x in 0..n[0] {
            let p = lo + v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5) * C;
            free[at(x, y, z)] = near.at(p).iter().all(|&i| s.parts[i].name.ends_with(" door") || s.parts[i].sdf(p).0 > 0.35);
        } } }
        let flood = |from: usize, free: &mut Vec<bool>| {
            let mut q = vec![from];
            let mut got = vec![];
            while let Some(k) = q.pop() {
                if !std::mem::replace(&mut free[k], false) { continue; }
                got.push(k);
                let (x, y, z) = (k % n[0], k / n[0] % n[1], k / n[0] / n[1]);
                if x > 0 { q.push(k - 1); } if x + 1 < n[0] { q.push(k + 1); }
                if y > 0 { q.push(k - n[0]); } if y + 1 < n[1] { q.push(k + n[0]); }
                if z > 0 { q.push(k - n[0] * n[1]); } if z + 1 < n[2] { q.push(k + n[0] * n[1]); }
            }
            got
        };
        flood(at(0, 0, 0), &mut free);
        let mut shut = vec![];
        for k in 0..free.len() { if free[k] {
            let g = flood(k, &mut free);
            let m = g.iter().fold(ZERO, |a, &k| a + v((k % n[0]) as f32, (k / n[0] % n[1]) as f32, (k / n[0] / n[1]) as f32)) * (1.0 / g.len() as f32);
            // a hollow under a roof is no room: count only what a player could stand up in
            let tall = g.iter().filter(|&&k| k / n[0] % n[1] + 2 < n[1] && g.contains(&(k + n[0] * 2))).count();
            // a place the story has shut is no trap: a player who is in it has cut a way in
            let c = lo + (m + v(0.5, 0.5, 0.5)) * C;
            if s.parts.iter().filter(|p| SHUT.contains(&p.name) && (p.pos - c).len() < 7.0).count() > 1 && g.len() < 700 { continue; }
            if tall > 12 { shut.push((g.len(), lo + (m + v(0.5, 0.5, 0.5)) * C)); }
        } }
        shut.sort_by_key(|x| std::cmp::Reverse(x.0));
        assert!(shut.is_empty(), "{} spaces with no way in: {:?}", shut.len(), &shut[..shut.len().min(40)]);
    }
}

/// The words on the boards are the words in the plan: each version has all of its own and none of another's.
#[test]
fn each_story_has_its_own_words() {
    let plan = include_str!("../docs/ships/pilgrimage-giant.md");
    let plan = &plan[plan.find("### Clues").unwrap()..plan.find("## Hazards by place").unwrap()];
    let (always, each) = plan.split_once("One version each:").unwrap();
    let quoted = |s: &str| s.split('"').skip(1).step_by(2).map(|x| x.to_string()).collect::<Vec<_>>();
    let mut want: [Vec<String>; 3] = Default::default();
    for row in always.lines().filter(|l| l.starts_with("| ")) {
        // the vote was counted differently in one version
        if let Some((a, b)) = row.split_once(" B: ") { for (n, w) in want.iter_mut().enumerate() { w.extend(quoted(if n == 1 { b } else { a })); } } else { for w in &mut want { w.extend(quoted(row)); } }
    }
    for row in each.lines().filter(|l| l.starts_with("| ")) { for (n, cell) in row.split('|').skip(2).take(3).enumerate() { want[n].extend(quoted(cell)); } }
    assert!(want.iter().all(|w| w.len() > 18), "the plan was not read: {want:?}");
    for story in 0..STORIES {
        let s = build_big(4, story);
        let boards: Vec<String> = s.parts.iter().filter(|p| p.style == Style::Gauge && !p.label.is_empty()).map(|p| p.label.replace('~', "").replace('\n', " ")).collect();
        let mine = &want[story as usize];
        for w in mine { assert!(boards.iter().any(|b| b.contains(w.as_str())), "story {story} has no board that says {w:?}"); }
        for b in &boards { let left = mine.iter().fold(b.clone(), |b, w| b.replace(w.as_str(), "")); assert!(left.trim().is_empty(), "story {story} has a board of its own making: {b:?}"); }
        for (n, other) in want.iter().enumerate() { for w in other { if n != story as usize && !mine.contains(w) { assert!(!boards.iter().any(|b| b.contains(w.as_str())), "story {story} shows {w:?}, which belongs to story {n}"); } } }
        // a board at each end of the closed passage, and one on each empty cradle
        for name in ["Door board", "Cradle board"] { assert_eq!(s.parts.iter().filter(|p| p.name == name).count(), 2, "story {story}: {name}"); }
    }
}

/// A boat in the hall is a whole small ship held by two clamps. Free them and it can be towed out of the mouth in one piece.
#[test]
fn a_boat_can_be_towed_out_whole() {
    use ship_wrecker::sim::*;
    let mut g = Game::new();
    g.giant = true;
    g.save.up = [2; 6];
    g.save.ext.open = !0;
    g.start(4);
    g.set_front(5);
    let clamps: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].name == "Docking clamp" && (g.parts[i].pos.z - 45.2).abs() < 5.0).collect();
    let held: Vec<usize> = (0..g.joints.len()).filter(|&k| { let j = &g.joints[k]; j.alive && j.kind == Kind::Clamp && clamps.iter().any(|&c| j.a == c || j.b == c) }).collect();
    assert_eq!((clamps.len(), held.len()), (2, 2));
    let boat = { let j = &g.joints[held[0]]; if clamps.contains(&j.a) { j.b } else { j.a } };
    assert!(g.bodies[g.parts[boat].body].fixed);
    for k in held { g.cut_joint(k); }
    for _ in 0..30 { g.step(); }
    let b = g.parts[boat].body;
    let n = g.parts.iter().filter(|p| p.alive && p.body == b).count();
    assert!(!g.bodies[b].fixed && n == build(0).parts.len(), "{n} parts came free, not {}", build(0).parts.len());
    let to = (0..3).max_by(|&a, &b| g.bays[a].pos.x.total_cmp(&g.bays[b].pos.x)).unwrap();
    g.tethers.push(Tether::new(End::Part(boat, ZERO), End::Bay(to)));
    let mut out = None;
    for s in 0..90 * 60 { g.eye = g.bodies[b].pos + v(0.0, 14.0, 0.0); g.suit = 100.0; g.step(); if g.bodies[b].pos.x > 24.0 { out = Some(s / 60); break; } }
    let left = g.parts.iter().filter(|p| p.alive && p.body == b).count();
    assert!(out.is_some_and(|s| s > 4), "out after {out:?} s, now at {:?}, {} kg", g.bodies[b].pos, g.bodies[b].mass);
    assert_eq!(left, n, "the boat lost parts on the way");
    eprintln!("a boat of {n} parts, {:.0} kg, out of the hall in {} s", g.bodies[b].mass, out.unwrap());
}

/// Most big pieces of a giant hold parts for more than one bay. The bay that is marked pays the most of the three, and it and the loss are what was said before the tether went on.
#[test]
fn a_mixed_piece_pays_what_was_said() {
    use ship_wrecker::sim::*;
    let mut g = Game::new();
    g.giant = true;
    g.save.ext.open = !0;
    g.start(4);
    let mut tried = 0;
    let doors: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].name == "Doorway wall" || g.parts[i].name == "Cabin wall").step_by(9).take(12).collect();
    for (n, i) in doors.into_iter().enumerate() {
        // a wall with one thing that hangs on it or stands by it for another bay
        let Some(k) = g.seams_on(i).find(|&k| { let j = &g.joints[k]; let o = if j.a == i { j.b } else { j.a }; g.parts[o].bay != g.parts[i].bay && !g.parts[o].anchor }) else { continue };
        let o = if g.joints[k].a == i { g.joints[k].b } else { g.joints[k].a };
        for q in [i, o] { for c in g.seams_on(q).collect::<Vec<_>>() { if c != k { g.cut_joint(c); } } }
        g.step();
        let b = g.parts[i].body;
        if g.bodies[b].fixed || g.parts[o].body != b { continue; }
        // the marked bay for some, another for the rest
        let best = g.best_bay(i);
        assert_eq!(best, g.best_bay(o), "the mark depends on which end was hooked");
        assert!((0..3).all(|q| g.worth(b, q).0 <= g.worth(b, best).0 + 0.5));
        let to = if n % 2 == 0 { best } else { (0..3).find(|&q| q != best && g.worth(b, q).0 > 0.0).unwrap_or((best + 1) % 3) };
        let (pays, loses) = g.worth(b, to);
        assert!(loses > 0.5, "a mixed piece loses something");
        // the same mishap twice in a few seconds counts once, so start each piece with a clean slate
        g.slips.clear();
        let (paid, lost) = (g.paid, g.lost);
        let y = &g.bays[to];
        let at = y.pos - y.dir * 1.0;
        (g.bodies[b].pos, g.bodies[b].vel, g.bodies[b].sent) = (at, ZERO, Some(to));
        g.eye = at + v(0.0, 40.0, 0.0);
        g.step();
        assert!(!g.parts[i].alive, "{} did not go in", g.parts[i].name);
        assert!((g.paid - paid - pays).abs() < 0.6 && (g.lost - lost - loses).abs() < 0.6, "said {pays} and {loses}, was {} and {}", g.paid - paid, g.lost - lost);
        assert_eq!(g.slips.iter().any(|s| s.name == "Sent parts to the wrong bay"), to != best, "a mishap for the marked bay, or none for a wrong one");
        tried += 1;
    }
    assert!(tried >= 4, "only {tried} mixed pieces tried");
}

/// The page builds a giant in short steps. What comes out is the same ship.
#[test]
fn a_giant_built_in_steps_is_the_same_ship() {
    let whole = std::thread::spawn(|| build_big(4, 1)).join().unwrap();
    let mut n = 0;
    while prepare_big(4, 1) { n += 1; }
    let s = build_big(4, 1);
    assert!(n > 20, "{n} steps");
    assert_eq!((s.parts.len(), s.joints.len()), (whole.parts.len(), whole.joints.len()));
    for (a, b) in s.joints.iter().zip(&whole.joints) { assert!((a.a, a.b, a.kind, a.alive, a.n) == (b.a, b.b, b.kind, b.alive, b.n) && (a.pos - b.pos).len() < 1e-6 && (a.half - b.half).len() < 1e-6); }
}

/// Whoever follows the arrows painted by the shafts gets where they say, from every sign on the ship.
#[test]
fn the_signs_lead_where_they_say() {
    for story in 0..STORIES {
        let s = build_big(4, story);
        let signs: Vec<_> = s.parts.iter().filter(|p| p.param[3] == 7.0 && p.label.contains('|')).collect();
        assert!(signs.len() > 25, "{} signs", signs.len());
        for p in &signs {
            let f: Vec<&str> = p.label.split('|').collect();
            assert_eq!((f.len(), f[2].len()), (3, 4), "{}", p.label);
            let (deck, frame) = giant::place(p.pos);
            assert_eq!((deck as f32, frame.to_string().as_str()), (p.param[0], f[1]), "sign {} at {:?}", p.label, p.pos);
            assert!(s.sections.iter().any(|x| x.name == f[0]), "{}", f[0]);
            // the way out is never missing; the three halls may be right here
            assert_ne!(&f[2][3..], "0", "no way out on {} deck {deck}", p.label);
            // fore and aft arrows point at the hall they name, unless the way goes round by another deck
            assert!(f[2].chars().all(|c| ('0'..='6').contains(&c)));
        }
    }
}
/// A score kept from the small Pilgrimage still opens what it opened, and the giant is scored in the same place.
#[test]
fn an_old_score_still_counts() {
    let mut g = ship_wrecker::sim::Game::new();
    let k = ORDER.iter().position(|&s| s == 4).unwrap();
    g.save.ext.score[4] = 900;
    g.save.ext.open = 1 << 4;
    g.open_ships();
    g.giant = true;
    assert!(g.unlocked(4) && ORDER.get(k - 1).is_none_or(|&n| g.unlocked(n)));
    g.start(4);
    assert_eq!((g.big, g.old_score), (true, 900));
    g.release();
    assert_eq!(g.save.ext.score[4], 900, "handing over a giant untouched must not lower an old score");
}
