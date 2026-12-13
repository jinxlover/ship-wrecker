//! Plays every ship with the real tools: the laser burns each seam, tethers haul each piece.
use ship_wrecker::{math::*, ships::*, sim::*};

fn aim_at(g: &mut Game, p: V3) { let d = (p - g.eye).norm(); g.view = QI; g.look(d.x.atan2(-d.z), -d.y.asin()); }
fn clear_of_parts(g: &Game, e: V3) -> bool {
    (0..g.parts.len()).all(|i| {
        let p = &g.parts[i];
        let b = &g.bodies[p.body];
        let l = b.rot.inv(e - b.pos) - p.pos;
        !p.alive || (0..3).any(|a| l[a].abs() > p.half[a] + 0.5)
    })
}
/// A spot a person could float in with a clear line to the target.
fn vantage(g: &Game, t: V3, want: Hit) -> Option<V3> {
    let mut r = Rng(77);
    (0..800).find_map(|_| { let d = r.dir(); let e = t + d * r.r(1.2, 6.0); (clear_of_parts(g, e) && g.cast(e, -d, 20.0, false).hit == want).then_some(e) })
}
fn make_safe(g: &mut Game) {
    for i in 0..g.parts.len() {
        if !matches!(g.parts[i].role, Role::AirValve | Role::FuelValve | Role::Breaker) { continue; }
        let t = g.ppos(i);
        g.eye = vantage(g, t, Hit::Part(i)).unwrap_or_else(|| panic!("cannot reach {}", g.parts[i].name));
        g.vel = ZERO;
        aim_at(g, t);
        g.step();
        g.press_use();
    }
    assert!(!g.pressure && !g.fuel && !g.power);
}
fn fresh(s: usize, lv: u8) -> Game { let mut g = Game::new(); g.save.best = [100; 5]; g.save.up = [lv; 6]; g.start(s); g }
fn role(g: &Game, r: Role) -> usize { (0..g.parts.len()).find(|&i| g.parts[i].role == r).unwrap() }

#[test] fn every_seam_can_be_reached_and_burned() {
    for s in 0..5 {
        let mut g = fresh(s, s as u8);
        make_safe(&mut g);
        let (n, mut secs) = (g.joints.len(), 0.0);
        loop {
            g.core = 0.0;
            let left: Vec<usize> = (0..n).filter(|&k| g.joints[k].alive).collect();
            if left.is_empty() { break; }
            let Some((k, e)) = left.iter().find_map(|&k| vantage(&g, g.jpos(k), Hit::Joint(k)).map(|e| (k, e))) else {
                panic!("{}: buried seams: {:?}", SHIPS[s].name, left.iter().map(|&k| (g.parts[g.joints[k].a].name, g.parts[g.joints[k].b].name)).collect::<Vec<_>>())
            };
            g.eye = e;
            g.vel = ZERO;
            g.input.laser = true;
            for _ in 0..600 { if !g.joints[k].alive { break; } let t = g.jpos(k); aim_at(&mut g, t); g.step(); g.air = 100.0; secs += 1.0 / 60.0; }
            g.input.laser = false;
            for b in &mut g.bodies { b.vel = ZERO; b.w = ZERO; }
        }
        assert!(g.suit > 99.0, "{} hurt a careful player: {}", SHIPS[s].name, g.suit);
        println!("{}: {} parts, {n} seams, {secs:.0}s of burning", SHIPS[s].name, g.parts.len());
    }
}
#[test] fn nothing_floats_free_at_the_start() {
    for s in 0..5 {
        let mut g = fresh(s, 0);
        (g.pressure, g.fuel, g.power) = (false, false, false);
        g.cut_joint(0);
        assert!(g.bodies.iter().filter(|b| b.alive).count() <= 2, "{} has unattached parts", SHIPS[s].name);
    }
}
#[test] fn tethers_deliver_whole_ships() {
    for s in 0..5 {
        let mut g = fresh(s, s as u8);
        (g.pressure, g.fuel, g.power) = (false, false, false);
        while let Some(k) = (0..g.joints.len()).find(|&k| g.joints[k].alive) { g.cut_joint(k); }
        let mut secs = 0.0;
        while secs < 900.0 && g.phase == Phase::Play {
            (g.air, g.core, g.eye, g.vel) = (100.0, 0.0, v(0.0, 60.0, 0.0), ZERO);
            while g.tethers.len() < g.tether_max() {
                let used = |g: &Game, i: usize| g.tethers.iter().any(|t| matches!(t.a, End::Part(k, _) if k == i));
                // outermost first, like a person would
                let out = |i: usize| { let p = g.ppos(i); p.y.abs() + p.x.abs() };
                let Some(i) = (0..g.parts.len()).filter(|&i| g.parts[i].alive && !used(&g, i)).max_by(|&a, &b| out(a).total_cmp(&out(b))) else { break };
                let bay = g.parts[i].bay as usize;
                g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(bay)));
            }
            g.step();
            secs += 1.0 / 60.0;
        }
        println!("{}: delivered {}% in {secs:.0}s", SHIPS[s].name, g.pct());
        assert!(g.pct() >= 95, "{} reached {}%, {} parts left", SHIPS[s].name, g.pct(), g.parts.iter().filter(|p| p.alive).count());
    }
}
#[test] fn slicing_keeps_value_and_mass() {
    let mut g = fresh(0, 0);
    let sum = |g: &Game| (g.parts.iter().map(|p| p.value).sum::<f32>(), g.parts.iter().map(|p| p.mass).sum::<f32>());
    let (a, n) = (sum(&g), g.parts.len());
    g.cut_part(0, 2, 0.4);
    g.cut_part(1, 1, -0.2);
    let b = sum(&g);
    assert!(g.parts.len() == n + 2 && (a.0 - b.0).abs() < 1.0 && (a.1 - b.1).abs() < 1.0);
}
#[test] fn hazards_bite() {
    let mut g = fresh(1, 0);
    g.eye = v(0.0, 4.0, -4.0);
    let k = (0..g.joints.len()).find(|&k| g.parts[g.joints[k].a].sealed).unwrap();
    g.cut_joint(k);
    assert!(g.suit < 90.0 && !g.pressure);

    let mut g = fresh(2, 0);
    let p = g.ppos(role(&g, Role::Fuel));
    let n = g.parts.iter().filter(|p| p.alive).count();
    g.eye = p + v(0.0, 6.0, 0.0);
    g.input.laser = true;
    for _ in 0..120 { aim_at(&mut g, p); g.step(); }
    assert!(g.parts.iter().filter(|p| p.alive).count() < n && g.suit < 80.0);

    let mut g = fresh(3, 0);
    g.eye = g.ppos(role(&g, Role::Coil)) + v(2.5, 2.5, 0.0);
    for _ in 0..300 { g.step(); }
    assert!(g.suit < 95.0);

    let mut g = fresh(4, 0);
    g.power = false;
    let e = role(&g, Role::Ember);
    let k = (0..g.joints.len()).find(|&k| g.joints[k].a == e || g.joints[k].b == e).unwrap();
    g.cut_joint(k);
    assert!(g.core_loose);
    g.eye = v(60.0, 0.0, 0.0);
    for _ in 0..60 * 62 { g.air = 100.0; g.step(); }
    assert!(!g.parts[e].alive);
}
#[test] fn progress_unlocks_saves_and_charges() {
    let mut g = Game::new();
    assert!(!g.unlocked(1));
    g.start(1);
    assert!(g.phase == Phase::Menu);
    g.start(0);
    g.paid = g.total * 0.6;
    g.save.money = 1000;
    g.finish("towed");
    assert!(g.unlocked(1) && g.fee > 0);
    let m = g.save.money;
    assert!(g.buy(0) && g.save.money == m - COSTS[0][0]);
    g.save.money = 0;
    assert!(!g.buy(0));
    ship_wrecker::apply_save(&mut g, "500,9,0,0,0,0,0,60,0,0,0,0");
    assert_eq!((g.save.money, g.save.up[0]), (500, 4));
    ship_wrecker::apply_save(&mut g, "junk");
    assert_eq!(g.save.money, 500);
}

/// The case that jammed in a real playthrough: pieces pulled towards a bay on the far side of an intact ship.
#[test] fn tethers_get_pieces_around_the_ship() {
    for s in 0..5 {
        let n = fresh(s, 0).parts.len();
        let (mut tried, mut slow) = (0, vec![]);
        for i in 0..n {
            let mut g = fresh(s, s as u8);
            let p = &g.parts[i];
            // outside parts whose bay is on the opposite side
            let side = match p.bay { Bay::Press => -1.0, Bay::Workshop => 1.0, Bay::Vault => continue };
            if p.anchor || p.pos.x * side > -1.8 || g.cast(g.ppos(i) - v(side * 12.0, 0.0, 0.0), v(side, 0.0, 0.0), 30.0, false).part != Some(i) { continue; }
            (g.pressure, g.fuel, g.power) = (false, false, false);
            for k in 0..g.joints.len() { if g.joints[k].alive && (g.joints[k].a == i || g.joints[k].b == i) { g.cut_joint(k); } }
            tried += 1;
            g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(g.parts[i].bay as usize)));
            let mut t = 0.0;
            while g.parts[i].alive && t < 45.0 { (g.air, g.eye, g.vel) = (100.0, v(0.0, 60.0, 0.0), ZERO); g.step(); t += 1.0 / 60.0; }
            if g.parts[i].alive { slow.push(g.parts[i].name); }
        }
        println!("{}: {tried} far-side pieces, {} stuck {slow:?}", SHIPS[s].name, slow.len());
        assert!(tried > 0 && slow.len() * 5 <= tried, "{}: {slow:?}", SHIPS[s].name);
    }
}

/// Cutting has to be drawn: holding still only bores a short slot, sweeping along the line divides the plate.
#[test] fn plates_are_cut_by_sweeping() {
    for s in 0..5 {
        let mut g = fresh(s, s as u8);
        make_safe(&mut g);
        let i = (0..g.parts.len()).filter(|&i| g.parts[i].name == "Roof plate").last().unwrap_or(0);
        let top = g.ppos(i) + v(1.2, g.parts[i].half.y, 0.4);
        let eye = top + v(0.0, 3.5, 0.1);
        let n = g.parts.len();
        g.input.laser = true;
        let hold = |g: &mut Game, p: V3| { (g.eye, g.vel, g.air) = (eye, ZERO, 100.0); aim_at(g, p); g.step(); };
        for _ in 0..400 { hold(&mut g, top); }
        assert!(g.parts.len() == n, "{}: cut without sweeping", SHIPS[s].name);
        let (along, half) = (if s == 0 || s == 2 { 0 } else { 2 }, g.parts[i].half[if s == 0 || s == 2 { 0 } else { 2 }]);
        let mut secs = 0.0;
        while g.parts.len() == n && secs < 30.0 {
            let mut p = top;
            p[along] = g.ppos(i)[along] + half * 0.97 * (secs * 1.1f32).sin();
            if let Some(c) = g.cuts.first() { assert!(g.cuts.len() == 1 && c.along == along, "cut ignored the sweep direction"); }
            hold(&mut g, p);
            secs += 1.0 / 60.0;
        }
        println!("{}: roof plate cut by sweeping in {secs:.1}s", SHIPS[s].name);
        assert!(g.parts.len() == n + 1 && secs < 12.0, "{} took {secs}", SHIPS[s].name);
    }
}

#[test] fn drift_roll_and_work_orders() {
    let mut g = fresh(0, 0);
    g.eye = v(0.0, 30.0, 0.0);
    g.vel = v(3.0, 0.0, 0.0);
    for _ in 0..180 { g.step(); }
    assert!(g.vel.len() > 2.2, "momentum lost: {}", g.vel.len());
    g.input.brake = true;
    for _ in 0..90 { g.step(); }
    assert!(g.vel.len() < 0.1);
    let f = g.fwd();
    g.input.roll_l = true;
    for _ in 0..60 { g.step(); }
    assert!((g.fwd() - f).len() < 0.01 && g.up().y < 0.6);
    for s in 0..5 {
        let mut g = fresh(s, 4);
        for j in JOBS[s].iter().filter(|j| !j.part.is_empty()) { assert!(g.parts.iter().filter(|p| p.name == j.part).count() as u32 >= j.need, "{} is impossible", j.text); }
        let m = g.save.money;
        (g.pressure, g.fuel, g.power) = (false, false, false);
        while let Some(k) = (0..g.joints.len()).find(|&k| g.joints[k].alive) { g.cut_joint(k); }
        for i in 0..g.parts.len() {
            if g.phase != Phase::Play { break; }
            let (b, k) = (g.parts[i].body, g.parts[i].bay as usize);
            g.bodies[b].pos = g.bays[k].pos;
            (g.core, g.air, g.eye) = (0.0, 100.0, v(0.0, 60.0, 0.0));
            g.step();
        }
        let want: u32 = JOBS[s].iter().map(|j| j.pay).sum();
        assert!(g.phase == Phase::Done && g.pct() >= 99 && g.save.money - m >= want + (g.total * 0.99) as u32, "{}", SHIPS[s].name);
    }
}
