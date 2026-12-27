//! Tethers bring every piece home, from anywhere on the ship.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*};

fn dead(g: &mut Game) { for m in &mut g.melts { if m.amount > 0.0 { m.set = 1.0; } } for r in &mut g.rotors { r.w = 0.0; r.driven = false; r.pinned = true; } for m in &mut g.machines { m.run = ship_wrecker::machines::Run::Pinned; } for r in &mut g.rooms { r.p = 0.0; } for p in &mut g.parts { p.on = p.role == Role::Door; if !matches!(p.role, Role::Tank | Role::ColdTank) { p.content = 0.0; } } g.nets(); }
fn park(g: &mut Game) { (g.core, g.eye, g.vel) = (0.0, v(0.0, 80.0, 0.0), ZERO); }

#[test] fn tethers_deliver_whole_ships() {
    std::thread::scope(|sc| for s in 0..SHIPS.len() { sc.spawn(move || {
        let mut g = fresh(s, s.min(4) as u8);
        dead(&mut g);
        while let Some(k) = (0..g.joints.len()).find(|&k| g.joints[k].alive) { g.cut_joint(k); }
        let mut secs = 0.0;
        while secs < 1500.0 && g.phase == Phase::Play {
            park(&mut g);
            while g.tethers.len() < g.tether_max() {
                let used = |g: &Game, i: usize| g.tethers.iter().any(|t| matches!(t.a, End::Part(k, _) if k == i));
                // outermost first, like a person would
                let out = |i: usize| { let p = g.ppos(i); p.y.abs() + p.x.abs() };
                let Some(i) = (0..g.parts.len()).filter(|&i| g.parts[i].alive && !used(&g, i)).max_by(|&a, &b| out(a).total_cmp(&out(b))) else { break };
                let bay = g.parts[i].bay as usize;
                g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(bay)));
            }
            g.step();
            secs += DT;
        }
        let left: Vec<_> = g.parts.iter().filter(|p| p.alive).map(|p| p.name).collect();
        println!("{}: delivered {}% in {secs:.0}s, left {left:?}", SHIPS[s].name, g.pct());
        assert!(g.pct() >= 95, "{} reached {}%, left {left:?}", SHIPS[s].name, g.pct());
    }); });
}
/// The case that jammed in a real playthrough: pieces pulled towards a bay on the far side of an intact ship.
#[test] fn tethers_get_pieces_around_the_ship() {
    std::thread::scope(|sc| for s in 0..SHIPS.len() { sc.spawn(move || {
        let n = fresh(s, 0).parts.len();
        let (mut tried, mut slow) = (0, vec![]);
        for i in 0..n {
            let mut g = fresh(s, s.min(4) as u8);
            let side = match g.parts[i].bay { Bay::Press => -1.0, Bay::Workshop => 1.0, Bay::Vault => continue };
            let p = &g.parts[i];
            if p.anchor || p.pos.x * side > -1.8 || g.cast(g.ppos(i) - v(side * 12.0, 0.0, 0.0), v(side, 0.0, 0.0), 30.0, false).part != Some(i) { continue; }
            dead(&mut g);
            for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i) { g.cut_joint(k); } }
            tried += 1;
            g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(g.parts[i].bay as usize)));
            let mut t = 0.0;
            while g.parts[i].alive && t < 60.0 { park(&mut g); g.step(); t += DT; }
            if g.parts[i].alive { slow.push(g.parts[i].name); }
        }
        println!("{}: {tried} far-side pieces, {} stuck {slow:?}", SHIPS[s].name, slow.len());
        assert!(tried > 0 && slow.len() * 5 <= tried, "{}: {slow:?}", SHIPS[s].name);
    }); });
}
#[test] fn work_orders_can_be_filled() {
    for s in 0..SHIPS.len() {
        let mut g = fresh(s, 4);
        for j in JOBS[s].iter().filter(|j| !j.part.is_empty()) { assert!(g.parts.iter().filter(|p| p.name == j.part).count() as u32 >= j.need, "{}: {} is impossible", SHIPS[s].name, j.text); }
        let m = g.save.money;
        close_magnets(&mut g);
        pour_all(&mut g);
        dead(&mut g);
        // the order is for magnets that still work
        for m in g.magnets() { g.parts[m].content = 1.0; }
        while let Some(k) = (0..g.joints.len()).find(|&k| g.joints[k].alive) { g.cut_joint(k); }
        for i in 0..g.parts.len() {
            if g.phase != Phase::Play { break; }
            let (b, k) = (g.parts[i].body, g.parts[i].bay as usize);
            g.bodies[b].pos = g.bays[k].pos;
            park(&mut g);
            g.step();
        }
        let want: u32 = JOBS[s].iter().map(|j| j.pay).sum();
        assert!(g.phase == Phase::Done && g.pct() >= 99 && g.save.money - m >= want + (g.total * 0.99) as u32, "{}", SHIPS[s].name);
        assert_eq!(g.save.ext.orders[s], 7);
    }
}
/// F twice on a loose piece sends it to its own bay. A piece with parts for two bays has to be cut up, or sent on purpose.
#[test] fn a_second_press_sends_a_piece_to_its_own_bay() {
    let mut g = fresh(0, 0);
    let i = (0..g.parts.len()).find(|&i| g.parts[i].name == "Tug engine").unwrap();
    for k in 0..g.joints.len() { if g.joints[k].a == i || g.joints[k].b == i { g.joints[k].alive = false; } }
    let b = g.parts[i].body; let at = g.ppos(i); g.rebuild(b, at);
    calm(&mut g);
    let t = g.ppos(i);
    g.eye = vantage(&g, t, Hit::Part(i), 5).expect("no view of the engine"); aim_at(&mut g, t); g.step();
    g.key(10, true); g.key(10, false);
    assert!(g.pending.is_some() && g.tethers.is_empty());
    g.key(10, true); g.key(10, false);
    let bay = g.parts[i].bay as usize;
    assert!(g.pending.is_none() && matches!(g.tethers[..], [Tether { b: End::Bay(k), .. }] if k == bay), "not sent to its own bay");
    let paid = g.paid;
    assert!(wait(&mut g, 40.0, |g| !g.parts[i].alive), "it never arrived");
    assert!(g.paid > paid);
    // the rest of the ship in one lump holds parts for all three bays
    for j in &mut g.joints { if g.parts[j.a].anchor || g.parts[j.b].anchor { j.alive = false; } }
    g.rebuild(0, ZERO); calm(&mut g);
    let i = (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.loose(i)).max_by_key(|&i| g.parts.iter().filter(|p| p.alive && p.body == g.parts[i].body).count()).unwrap();
    let t = g.ppos(i); g.eye = vantage(&g, t, Hit::Part(i), 5).unwrap(); aim_at(&mut g, t); g.step();
    g.key(10, true); g.key(10, false); g.key(10, true); g.key(10, false);
    assert!(g.tethers.is_empty(), "a mixed load went off by itself");
}

/// A whole hull section is slow to get going, but it goes straight to its bay: being heavy is not being snagged.
#[test] fn a_heavy_section_goes_straight_home() {
    let mut g = fresh(1, 0);
    dead(&mut g);
    for k in 0..g.joints.len() { let j = &g.joints[k]; let (a, b) = (&g.parts[j.a], &g.parts[j.b]); if j.alive && (a.bay != b.bay || a.anchor || b.anchor) { g.cut_joint(k); } }
    let size = |g: &Game, b: usize| g.parts.iter().filter(|p| p.alive && p.body == b).count();
    let b = (0..g.bodies.len()).max_by_key(|&b| size(&g, b)).unwrap();
    assert!(size(&g, b) > 30 && g.bodies[b].mass > 5000.0 && !g.bodies[b].fixed);
    for p in &mut g.parts { if p.body != b { p.alive = false; } }
    for j in &mut g.joints { if !g.parts[j.a].alive || !g.parts[j.b].alive { j.alive = false; } }
    let i = (0..g.parts.len()).find(|&i| g.parts[i].alive).unwrap();
    let bay = g.parts[i].bay as usize;
    g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(bay)));
    let mut secs = 0.0;
    while secs < 60.0 && g.parts[i].alive { park(&mut g); g.step(); secs += DT; assert!(g.tethers.iter().all(|t| t.tries == 0), "called snagged after {secs:.0} s"); }
    assert!(!g.parts[i].alive, "still out after {secs:.0} s");
}
