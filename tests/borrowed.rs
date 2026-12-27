//! Borrowed Iron: two gas sides, two valves behind loaded steel, and clamps with full gas lines beside them.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*};

/// How many of many places round a part give a clear line to it, within reach of a hand. The whole face is tried, not only the middle.
fn sights(g: &Game, i: usize) -> u32 {
    let (mut r, c, h) = (Rng(4242), g.ppos(i), g.parts[i].half);
    (0..60000).filter(|_| {
        let d = r.dir();
        let t = c + v(r.r(-1.0, 1.0) * h.x, r.r(-1.0, 1.0) * h.y, r.r(-1.0, 1.0) * h.z);
        let e = t + d * r.r(1.5, 6.0); // from outside the box it sits in
        g.cast(e, -d, 8.0, false).part == Some(i) && sdf(g, e) > 0.3
    }).count() as u32
}
fn touches(g: &Game, k: usize, i: usize) -> bool { g.joints[k].a == i || g.joints[k].b == i }

/// Question: can either hidden valve be reached without freeing the loaded piece over it?
#[test] fn hidden_valves_open_only_when_the_loaded_piece_goes() {
    for (tank, cover, nth) in [("GAS 2", "Jaw arm", 0), ("GAS 3", "Stack brace", 0), ("GAS 4", "Engine stay", 0)] {
        let mut g = fresh(5, 0);
        let (valve, cover) = (valve_of(&g, tank), named(&g, cover)[nth]);
        assert_eq!(sights(&g, valve), 0, "{tank}: its valve shows on the untouched ship");
        // take the ship apart round it: every clamp a player can see, except on a loaded piece, its mount or a gas line
        let keep = |g: &Game, i: usize| g.parts[i].load || g.parts[i].role == Role::FuelLine || ["Mouth post", "Hatch beam", "Boom foot", "Stern wall", "Long engine"].contains(&g.parts[i].name);
        let mut cuts = 0;
        loop {
            let ks: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].alive && g.joints[k].line == Line::None && !keep(&g, g.joints[k].a) && !keep(&g, g.joints[k].b) && vantage(&g, g.jpos(k), Hit::Joint(k), 5 + k as u32).is_some()).collect();
            if ks.is_empty() { break; }
            for k in ks { if g.joints[k].alive { g.cut_joint(k); cuts += 1; } }
            for i in 0..g.parts.len() { if g.parts[i].body != g.parts[valve].body { g.parts[i].alive = false; } }
        }
        println!("{tank}: {cuts} cuts made round it, {} parts left {:?}", g.parts.iter().filter(|p| p.alive).count(), g.parts.iter().filter(|p| p.alive && (p.pos - g.parts[valve].pos).len() < 3.0).map(|p| p.name).collect::<Vec<_>>());
        // the blade can also split any single plate or beam, so take all of those away too, except what the loaded piece hangs on
        for i in 0..g.parts.len() { if g.parts[i].prims.len() == 1 && g.parts[i].bay == Bay::Press && !keep(&g, i) { g.parts[i].alive = false; } }
        assert!(cuts > 100 && g.parts[cover].alive, "{tank}: {cuts} cuts, cover {}", g.parts[cover].alive);
        assert_eq!(sights(&g, valve), 0, "{tank}: its valve can be reached without freeing the {}", g.parts[cover].name);
        // and it does open up once the piece is out
        let mut g = fresh(5, 0);
        for k in 0..g.joints.len() { if touches(&g, k, cover) && g.joints[k].alive { g.cut_joint(k); } }
        g.parts[cover].alive = false;
        assert!(sights(&g, valve) > 40, "{tank}: still hidden, {}", sights(&g, valve));
    }
}
/// Question: at each clamp with gas beside it, does one way of laying the blade hit the gas and the other miss it, at every upgrade?
#[test] fn the_blade_decides_at_every_live_clamp() {
    let mut upright = vec![];
    for (piece, side) in [("Jaw arm", -1.0f32), ("Stack brace", -1.0), ("Stack brace", 1.0)] {
        for lv in [0u8, 4] {
            let mut g = fresh(5, lv);
            let i = named(&g, piece)[0];
            let k = (0..g.joints.len()).find(|&k| touches(&g, k, i) && g.joints[k].line == Line::None && g.jpos(k).x * side > 0.0 && g.jpos(k).x.abs() < 3.6 && ["Mouth post", "Hatch beam"].iter().any(|n| g.parts[g.joints[k].a].name == *n || g.parts[g.joints[k].b].name == *n)).unwrap();
            // straight on to the clamp, head up, from clear spots with a level view
            let t = g.jpos(k);
            let (mut r, mut n, mut hit, mut clean) = (Rng(5), 0, [0, 0], 0);
            for _ in 0..6000 {
                let d = r.dir();
                let e = t + d * r.r(1.2, 4.0);
                // the brace is worked from inside the hold, below the hatch
                if d.y.abs() > 0.45 || piece == "Stack brace" && (e.y > 1.9 || e.x.abs() > 2.6) { continue; }
                if g.cast(e, -d, 9.0, false).hit != Hit::Joint(k) || sdf(&g, e) < 0.45 { continue; }
                // only from where the piece will not spring into the player
                let at = g.ppos(i);
                if (e - at).len() < 4.0 && (e - at).norm().dot(v(at.x, at.y, 0.0).norm()) > 0.6 { continue; }
                n += 1;
                g.view = QI; g.eye = e;
                aim_at(&mut g, t);
                g.aim = g.cast(g.eye, g.fwd(), 80.0, true);
                let mut bad = [false; 2];
                for _ in 0..2 { g.key(14, true); bad[g.turned as usize] = live_on_line(&g); }
                for b in 0..2 { hit[b] += bad[b] as u32; }
                clean += (!bad[0] || !bad[1]) as u32;
            }
            println!("{piece} {side} level {lv}: {n} spots, flat blade hits gas from {}, upright from {}, a clean way from {clean}", hit[0], hit[1]);
            assert!(n > 60, "{piece}: only {n} spots");
            assert!(clean * 10 >= n * 8, "{piece}, level {lv}: no clean blade from {} of {n} spots", n - clean);
            assert!(hit[0].max(hit[1]) * 10 >= n * 3, "{piece}, level {lv}: the gas is hardly ever on the line, {hit:?} of {n}");
            if lv == 4 { upright.push(hit[0] > hit[1]); }
        }
    }
    assert_eq!(upright, [true, false, true], "the three clamps should not all want the same blade");
}
/// Question: does each side purge on its own, and is the hold side refused while a tank feeds it?
#[test] fn each_side_purges_on_its_own() {
    let mut g = fresh(5, 0);
    let ports = roles(&g, Role::Purge);
    let (v1, cross) = (valve_of(&g, "GAS 1"), named(&g, "Cross valve")[0]);
    let full = |g: &Game, side: usize| (0..g.parts.len()).filter(|&i| g.parts[i].role == Role::FuelLine && g.parts[i].tint == g.parts[named(g, "Gas line")[side * 5]].tint && g.parts[i].content > 0.05).count();
    let start = [full(&g, 0), full(&g, 1)];
    use_part(&mut g, v1);
    use_part(&mut g, ports[0]);
    assert!(g.purge <= 0.0, "the front purged while the hold side still fed it");
    use_part(&mut g, cross);
    purge_at(&mut g, ports[0]);
    assert_eq!([full(&g, 0), full(&g, 1)], [0, start[1]]);
    assert!(g.msgs.iter().any(|m| m.0.contains("Other lines still hold fuel")) && !g.msgs.iter().any(|m| m.0.contains("Safe to cut")), "{:?}", g.msgs);
    use_part(&mut g, ports[1]);
    assert!(g.purge <= 0.0, "the hold side purged with two tanks open");
    // opening the cross valve again fills the front: the work has to be done twice
    use_part(&mut g, cross);
    wait(&mut g, 4.0, |_| false);
    assert_eq!([full(&g, 0), full(&g, 1)], start);
}
/// Question: does the cross valve change what a careless cut on the left arm costs?
#[test] fn a_shut_cross_valve_saves_the_hold_tanks() {
    let mut lost = vec![];
    for shut in [false, true] {
        let mut g = fresh(5, 0);
        let (v1, cross, arm) = (valve_of(&g, "GAS 1"), named(&g, "Cross valve")[0], named(&g, "Jaw arm")[0]);
        g.parts[v1].on = false;
        g.parts[cross].on = !shut;
        g.nets();
        g.eye = v(0.0, 70.0, 0.0);
        let k = (0..g.joints.len()).find(|&k| touches(&g, k, arm) && g.joints[k].line == Line::Fuel).unwrap();
        g.cut_joint(k);
        for _ in 0..3600 { g.eye = v(0.0, 70.0, 0.0); g.vel = ZERO; g.step(); }
        lost.push(4 - roles(&g, Role::Tank).len());
    }
    assert!(lost[0] >= 1 && lost[1] == 0, "tanks lost with the cross valve open and shut: {lost:?}");
}
/// Question: does every loaded piece spring, the way it looks as if it should, in the order that carries the most with it?
#[test] fn every_loaded_piece_springs_outward_in_any_order() {
    let g = fresh(5, 0);
    let all: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].load).collect();
    assert_eq!(all.len(), 7, "{:?}", all.iter().map(|&i| g.parts[i].name).collect::<Vec<_>>());
    for &i in &all {
        let far = (0..g.joints.len()).filter(|&k| touches(&g, k, i)).map(|k| (g.jpos(k) - g.ppos(i)).len()).fold(0.0, f32::max);
        assert!(far < 3.9, "{}: a clamp is {far:.1} m from its middle, out of its own reach", g.parts[i].name);
        for own_last in [true, false] {
            let mut g = fresh(5, 0);
            for p in &mut g.parts { if p.role != Role::Tank { p.content = 0.0; } p.on = false; }
            g.nets();
            // what hangs on the piece goes with it, or stays behind
            let hung: Vec<usize> = (0..g.joints.len()).filter(|&k| touches(&g, k, i)).map(|k| if g.joints[k].a == i { g.joints[k].b } else { g.joints[k].a }).filter(|&n| !g.parts[n].load && ["Jaw claw", "Boom claw", "Jaw ram", "Boom ram"].contains(&g.parts[n].name)).collect();
            let mut ks: Vec<usize> = (0..g.joints.len()).filter(|&k| { let (a, b) = (g.joints[k].a, g.joints[k].b); touches(&g, k, i) && !hung.contains(&a) && !hung.contains(&b) || hung.contains(&a) && b != i || hung.contains(&b) && a != i }).collect();
            if own_last { ks.reverse(); }
            for k in ks { if g.joints[k].alive { g.cut_joint(k); } }
            assert!(g.loose(i), "{} is still held", g.parts[i].name);
            let (at, b) = (g.ppos(i), g.parts[i].body);
            let out = v(at.x, at.y, 0.0).norm();
            assert!(g.bodies[b].vel.dot(out) >= 0.85, "{} did not spring: {:?}", g.parts[i].name, g.bodies[b].vel);
        }
    }
    // the brace leaves by the hatch and nothing on the ship is in its way
    let mut g = fresh(5, 0);
    let i = named(&g, "Stack brace")[0];
    for k in 0..g.joints.len() { if touches(&g, k, i) { g.cut_joint(k); } }
    for _ in 0..360 { g.eye = v(0.0, 70.0, 0.0); g.vel = ZERO; g.step(); }
    assert!(g.ppos(i).y > 3.0 && g.ppos(i).x.abs() < 1.0, "the brace is stuck at {:?}", g.ppos(i));
}
/// Question: can the last clamp of a loaded piece be shot from a natural spot that is in its way, and also from one that is not?
#[test] fn loaded_steel_can_hit_and_can_be_dodged() {
    let g = fresh(5, 0);
    for (piece, mount) in [("Jaw arm", "Mouth post"), ("Stack brace", "Hatch beam"), ("Boom arm", "Boom foot"), ("Tow cable", "Boom arm"), ("Engine stay", "Stern wall")] {
        for i in named(&g, piece) {
            let (mut n, mut hit, mut r) = (0, 0, Rng(5));
            for k in (0..g.joints.len()).filter(|&k| touches(&g, k, i) && (g.parts[g.joints[k].a].name == mount || g.parts[g.joints[k].b].name == mount)) {
                let (t, at) = (g.jpos(k), g.ppos(i));
                for _ in 0..4000 {
                    let d = r.dir();
                    let e = t + d * r.r(1.2, 4.0);
                    if g.cast(e, -d, 20.0, false).hit != Hit::Joint(k) || sdf(&g, e) < 0.5 { continue; }
                    n += 1;
                    hit += ((e - at).len() < 4.0 && (e - at).norm().dot(v(at.x, at.y, 0.0).norm()) > 0.6) as u32;
                }
            }
            println!("{piece}: {hit} of {n} spots are in its way");
            assert!(hit * 20 >= n && hit * 4 <= n * 3, "{piece}: {hit} of {n} spots within 4 m are in its way");
        }
    }
}
/// Question: with one port gone, can the ship still be made safe?
#[test] fn either_port_can_clear_both_sides() {
    for keep in [0usize, 1] {
        let mut g = fresh(5, 0);
        let ports = roles(&g, Role::Purge);
        let stern = g.parts[*named(&g, "Gas line").last().unwrap()].tint; // the engines' own gas is not part of this
        g.parts[ports[1 - keep]].alive = false;
        for i in roles(&g, Role::FuelValve) { g.parts[i].on = g.parts[i].name == "Cross valve"; }
        g.nets();
        purge_at(&mut g, ports[keep]);
        assert!(!g.parts.iter().any(|p| p.role == Role::FuelLine && p.tint != stern && p.content > 0.05), "port {keep} left gas behind");
    }
}
/// Question: does letting a tank back in stop a purge, and do the words for the valve and for a loaded clamp follow what is there?
#[test] fn words_and_purge_follow_the_valves() {
    let mut g = fresh(5, 0);
    let (v1, cross, port) = (valve_of(&g, "GAS 1"), named(&g, "Cross valve")[0], roles(&g, Role::Purge)[0]);
    let mut prompt = |g: &mut Game| { use_part(g, v1); g.usable().unwrap().1 };
    assert_eq!([prompt(&mut g), prompt(&mut g)], ["Open the gas valve", "Close the gas valve"]);
    use_part(&mut g, v1);
    use_part(&mut g, cross);
    use_part(&mut g, port);
    assert!(g.purge > 0.0);
    g.parts[v1].on = true;
    g.nets();
    g.step();
    assert!(g.purge <= 0.0 && g.msgs.iter().any(|m| m.0.contains("The purge stopped")), "{:?}", g.msgs);
    for (name, load) in [("Jaw arm", true), ("Wreck deck", false)] {
        let mut g = fresh(5, 0);
        let i = named(&g, name)[0];
        let k = (0..g.joints.len()).find(|&k| touches(&g, k, i) && (load || !g.parts[g.joints[k].a].load && !g.parts[g.joints[k].b].load) && vantage(&g, g.jpos(k), Hit::Joint(k), 3).is_some()).unwrap();
        let t = g.jpos(k);
        g.eye = vantage(&g, t, Hit::Joint(k), 3).unwrap();
        aim_at(&mut g, t);
        g.step();
        let mut s = String::new();
        ship_wrecker::state(&mut g, &mut s);
        let aim = s.split("\"kind\":\"seam\"").nth(1).unwrap_or_else(|| panic!("no clamp in view: {:?}", g.aim.hit));
        assert!(aim[..aim.find('}').unwrap()].contains(&format!("\"load\":{load}")), "{name}: {aim:.120}");
    }
}
/// Question: does a stretched cable crack like a cable, a stretched beam not, and a tank ring hollow on every ship?
#[test] fn pieces_sound_like_what_they_are() {
    for (name, whip) in [("Tow cable", true), ("Boom arm", false)] {
        let mut g = fresh(5, 0);
        g.eye = v(0.0, 70.0, 0.0);
        let i = named(&g, name)[0];
        g.ev.clear();
        for k in 0..g.joints.len() { if touches(&g, k, i) && g.joints[k].alive { g.cut_joint(k); } }
        assert!(g.ev.iter().any(|e| e.name == "clank" && e.k == g.parts[i].ring()), "{name} made no knock of its own");
        assert_eq!(g.ev.iter().any(|e| e.name == "whip"), whip, "{name}");
    }
    for s in 0..6 { for p in build(s).parts.iter().filter(|p| p.role == Role::Tank) { assert_eq!(p.ring(), Mat::Copper as u8, "{}: {}", SHIPS[s].name, p.name); } }
}
/// Question: is the ship paid, timed and timbered like the five before it, and is the way out of the hold still open?
#[test] fn pay_and_par_sit_among_the_old_ships() {
    let rate = |s: usize| SHIPS[s].worth / SHIPS[s].par;
    let jobs = |s: usize| JOBS[s].iter().map(|j| j.pay as f32).sum::<f32>() / SHIPS[s].worth;
    let old = |f: &dyn Fn(usize) -> f32| (0..5).map(f).fold((f32::MAX, 0.0f32), |a, x| (a.0.min(x), a.1.max(x)));
    let (r, j) = (old(&rate), old(&jobs));
    assert!(rate(5) > r.0 && rate(5) < r.1, "{} marks a second of par, others {r:?}", rate(5));
    assert!(jobs(5) > j.0 * 0.85 && jobs(5) < j.1 * 1.15, "jobs pay {} of the ship, others {j:?}", jobs(5));
    assert!(SHIPS[5].tough >= SHIPS[3].tough && SHIPS[5].tough <= SHIPS[4].tough);
    let mut g = fresh(5, 0);
    g.menu(5);
    assert_eq!((g.which, named(&g, "Jaw arm").len()), (5, 2), "the menu shows another ship");
    // straight out of the right side of the hold, from beside the taken engine
    let n = (0..100).filter(|&k| g.cast(v(1.9, 0.4 + (k / 10) as f32 * 0.06, 2.0 + (k % 10) as f32 * 0.14), X, 6.0, false).part.is_none()).count();
    assert!(n > 90, "the open side of the hold is blocked: {n} of 100 lines are clear");
}
/// Question: does the stern stay on the ship until a gas joint is cut, whatever else is cut round it?
#[test] fn the_stern_stays_on_while_its_gas_is_live() {
    let mut g = fresh(5, 0);
    g.eye = v(0.0, 70.0, 0.0);
    for k in 0..g.joints.len() { if g.joints[k].alive && g.joints[k].line == Line::None && g.jpos(k).z > 4.45 { g.cut_joint(k); } }
    for n in ["Long engine", "Short engine"] { for i in named(&g, n) { assert!(!g.loose(i), "a {n} came off without a gas joint cut"); } }
    // and cutting round the stays at the stern does not take the load out of them
    let mut g = fresh(5, 0);
    g.eye = v(0.0, 70.0, 0.0);
    let stays = named(&g, "Engine stay");
    for k in 0..g.joints.len() { if g.joints[k].alive && g.joints[k].line == Line::None && g.jpos(k).z > 4.45 && !stays.iter().any(|&i| touches(&g, k, i)) { g.cut_joint(k); } }
    assert!(stays.len() == 2 && stays.iter().all(|&i| g.parts[i].load), "a stay lost its load while its own clamps held");
    // with only the front purged, its port has nothing more to offer and the other two still do
    let mut g = fresh(5, 0);
    let (v1, cross, ports) = (valve_of(&g, "GAS 1"), named(&g, "Cross valve")[0], roles(&g, Role::Purge));
    let front = *ports.iter().min_by(|&&a, &&b| g.ppos(a).z.total_cmp(&g.ppos(b).z)).unwrap();
    for i in [v1, cross, front] { use_part(&mut g, i); }
    g.eye = v(0.0, 70.0, 0.0);
    while g.purge > 0.0 { g.step(); }
    for i in ports {
        let t = g.ppos(i);
        g.eye = vantage(&g, t, Hit::Part(i), 77).unwrap();
        aim_at(&mut g, t);
        g.step();
        assert_eq!(g.usable().is_some_and(|u| u.0 == i), i != front, "wrong offer at the port at z {:.1}", t.z);
    }
}
