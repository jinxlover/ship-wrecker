//! Tethers bring every piece home, from anywhere on the ship.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*};

fn dead(g: &mut Game) { for r in &mut g.rooms { r.p = 0.0; } for p in &mut g.parts { p.on = p.role == Role::Door; if p.role != Role::Tank { p.content = 0.0; } } g.nets(); }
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
        for j in JOBS[s].iter().filter(|j| !j.part.is_empty() && !j.part.starts_with('*')) { assert!(g.parts.iter().filter(|p| p.name == j.part).count() as u32 >= j.need, "{}: {} is impossible", SHIPS[s].name, j.text); }
        let m = g.save.money;
        dead(&mut g);
        // boats on springs go the proper way: clamps first, foot last
        for i in 0..g.parts.len() { if let Some(f) = g.foot(i) { for k in 0..g.joints.len() { if k != f && g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i) { g.cut_joint(k); } } g.cut_joint(f); } }
        while let Some(k) = (0..g.joints.len()).find(|&k| g.joints[k].alive) { g.cut_joint(k); }
        for i in 0..g.parts.len() {
            if g.phase != Phase::Play { break; }
            let (b, k) = (g.parts[i].body, g.parts[i].bay as usize);
            g.bodies[b].pos = g.bays[k].pos;
            park(&mut g);
            g.step();
        }
        let want: u32 = JOBS[s].iter().map(|j| j.pay).sum();
        assert!(g.phase == Phase::Done && g.pct() >= 99 && g.save.money - m >= want + (g.total * 0.99) as u32, "{}: orders {:?}, {}%, slips {:?}", SHIPS[s].name, g.jobs, g.pct(), g.slips.iter().map(|x| x.name).collect::<Vec<_>>());
        assert_eq!(g.save.ext.orders[s], 7);
    }
}
