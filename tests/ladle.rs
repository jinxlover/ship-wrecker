//! Cloud Ladle: what is only true of this ship. Acid and fuel share the outside of the hull, and one can set off the other.
mod common;
use common::*;
use ship_wrecker::{math::*, shape::Form, ships::*, sim::*};

fn legs(g: &Game) -> Vec<usize> { (0..g.joints.len()).filter(|&k| [g.joints[k].a, g.joints[k].b].iter().any(|&i| g.parts[i].role == Role::Trap)).collect() }
fn away(g: &mut Game) { g.eye = v(0.0, 60.0, 0.0); g.vel = ZERO; }

/// Opens the dead leg that faces a fuel valve or line, and says whether anything burned or blew up.
fn open_onto_fuel(safe: bool) -> (usize, usize, u32) {
    let mut n = (0, 0, 0);
    for t in 0..legs(&fresh(6, 4)).len() {
        let mut g = fresh(6, 4);
        let k = legs(&g)[t];
        if !matches!(g.lands(k), Some((i, _)) if matches!(g.parts[i].role, Role::FuelValve | Role::FuelLine)) { continue; }
        if safe { make_safe(&mut g); }
        n.0 += 1;
        away(&mut g);
        g.cut_joint(k);
        let (mut burned, seams) = (false, g.joints.iter().filter(|j| j.alive && j.line == Line::Fuel).count());
        for _ in 0..(20.0 / DT) as i32 { away(&mut g); g.step(); burned |= !g.fires.is_empty() || g.ev.iter().any(|e| e.name == "boom" || e.name == "ignite"); g.ev.clear(); }
        if g.joints.iter().filter(|j| j.alive && j.line == Line::Fuel).count() < seams { n.1 += 1; }
        n.2 += burned as u32;
    }
    n
}
#[test] fn acid_on_a_live_fuel_joint_burns() { let (tried, opened, burned) = open_onto_fuel(false); println!("{tried} legs face fuel, {opened} opened a joint, {burned} burned"); assert!(tried >= 3 && opened >= 2 && burned >= 2); }
#[test] fn with_the_fuel_shut_and_purged_it_does_not() { let (tried, _, burned) = open_onto_fuel(true); assert!(tried >= 3 && burned == 0, "{burned} burned"); }
/// No slot is a trick: each dead leg points at a part the player can see it pointing at, less than six metres off. Measured from the end of the spout, half a metre out from the joint.
#[test] fn every_slot_points_at_something_near() {
    let g = fresh(6, 0);
    for k in legs(&g) { let (i, t) = g.lands(k).expect("a slot that faces nothing"); assert!((0.1..6.0).contains(&t), "{} at {t:.1} m", g.parts[i].name); }
    assert!(legs(&g).len() >= 8);
}
/// What the marker says a slot faces is what the acid spoils, also after that part has gone: nothing beside the path is caught by surprise.
#[test] fn no_slot_marker_lies() {
    let mut wrong = vec![];
    for t in 0..legs(&fresh(6, 4)).len() {
        for gone in 0..3 {
            let mut g = fresh(6, 4);
            make_safe(&mut g);
            let k = legs(&g)[t];
            for _ in 0..gone { if let Some((i, _)) = g.lands(k) { if !legs(&g).iter().any(|&q| g.joints[q].a == i || g.joints[q].b == i) { g.parts[i].alive = false; } } }
            let said = g.lands_all(k);
            let was: Vec<f32> = g.parts.iter().map(|p| p.value).collect();
            away(&mut g);
            g.cut_joint(k);
            for _ in 0..(20.0 / DT) as i32 { away(&mut g); g.acid_step(); }
            for i in 0..was.len() { if g.parts[i].alive && was[i] - g.parts[i].value > 1.0 && !said.contains(&i) { wrong.push(format!("leg {t}, {gone} gone: said {:?}, spoiled {} by {:.0}", said.iter().map(|&i| g.parts[i].name).collect::<Vec<_>>(), g.parts[i].name, was[i] - g.parts[i].value)); } }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
/// The dearest vessel is under the deck: none of its clamps can be cut from outside at the start of the shift.
#[test] fn the_catalyst_bed_is_sealed_in() {
    let g = fresh(6, 0);
    let bed = g.parts.iter().position(|p| p.name == "Catalyst bed").unwrap();
    let mut r = Rng(5);
    for k in (0..g.joints.len()).filter(|&k| g.joints[k].a == bed || g.joints[k].b == bed) {
        let t = g.jpos(k);
        for _ in 0..4000 { let d = r.dir(); let e = t + d * r.r(3.0, 9.0); if sdf(&g, e) < 0.4 || e.x.abs() < 2.5 && e.y.abs() < 2.5 { continue; } assert!(g.cast(e, -d, 20.0, false).hit != Hit::Joint(k), "clamp {k} is open to space from {e:?}"); }
    }
    assert!(g.parts.iter().all(|p| p.value <= g.parts[bed].value), "something else is dearer");
}
/// Every ring has to sit on a pipe or a valve, square to it. The purge port hangs under its pipe, so its ring is the one that cannot.
#[test] fn every_collar_holds_a_pipe() {
    let g = fresh(6, 0);
    let mut n = 0;
    for j in g.joints.iter().filter(|j| j.kind == Kind::Collar && ![j.a, j.b].iter().any(|&i| g.parts[i].role == Role::Purge)) {
        let on = [j.a, j.b].iter().any(|&i| { let p = &g.parts[i]; p.prims.iter().any(|q| {
            let (at, d) = (p.pos + p.rot.rot(q.pos), p.rot.rot(q.rot.rot(Z)));
            let l = j.pos - at;
            matches!(q.form, Form::Cone(..)) && (l - d * l.dot(d)).len() < 0.1 && l.dot(d).abs() < q.half.z + 0.25 && j.rot.rot(Z).dot(d).abs() > 0.86
        }) });
        assert!(on, "{} to {} at {:?}", g.parts[j.a].name, g.parts[j.b].name, j.pos);
        n += 1;
    }
    assert!(n > 40, "{n}");
}

/// No line from outside the hull reaches the clamps of the catalyst bed while the deck over it is there, whichever bilge and belly plates are gone.
#[test] fn the_bed_is_reached_from_the_deck() {
    let mut g = fresh(6, 4);
    let bed = (0..g.parts.len()).find(|&i| g.parts[i].name == "Catalyst bed").unwrap();
    let ks: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].a == bed || g.joints[k].b == bed).collect();
    assert_eq!(ks.len(), 2);
    let sees = |g: &Game| -> usize { let mut r = Rng(9); let mut n = 0; for &k in &ks { let t = g.jpos(k); for _ in 0..60000 { let d = r.dir(); let e = t + d * r.r(1.0, 9.0); if g.cast(e, -d, 20.0, false).hit == Hit::Joint(k) && sdf(g, e) > 0.45 && !(e.x.abs() < 1.5 && e.y > -1.95 && e.y < -0.7) { n += 1; } } } n };
    assert_eq!(sees(&g), 0, "seen in the whole ship");
    for i in 0..g.parts.len() { let p = &g.parts[i]; if ["Bilge plate", "Belly plate", "Side plate"].contains(&p.name) || p.name == "Fuel sphere" || p.name == "Sphere saddle" { g.parts[i].alive = false; } }
    assert_eq!(sees(&g), 0, "seen from below or beside with the plates gone");
    let deck = (0..g.parts.len()).filter(|&i| g.parts[i].name == "Deck plate" && g.parts[i].pos.z.abs() < 0.5).collect::<Vec<_>>();
    for i in deck { g.parts[i].alive = false; }
    assert!(sees(&g) > 0, "in view once the deck is gone");
}
/// The door to the pump room says that its air is what clears the acid pipes, and stops saying so once they are clear.
#[test] fn the_pump_room_door_warns() {
    let mut g = fresh(6, 0);
    let i = g.parts.iter().position(|p| p.name == "Pump room door").unwrap();
    let look = |g: &mut Game| { let t = g.ppos(i); g.eye = t + v(0.0, 0.0, -1.6); g.vel = ZERO; aim_at(g, t); g.step(); g.usable().map(|u| u.1).unwrap_or_default() };
    assert!(look(&mut g).ends_with("The pump room's air clears the acid pipes"), "{}", look(&mut g));
    for p in g.parts.iter_mut().filter(|p| p.role == Role::Acid) { p.content = 0.0; }
    assert!(look(&mut g).ends_with("kPa"), "{}", look(&mut g));
}
