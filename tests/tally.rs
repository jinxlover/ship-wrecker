//! Brass Tally: the scanner sits on the outside of the lock, so the air and the coils have to be worked together.
mod common;
use common::*;
use ship_wrecker::{math::*, ships::*, sim::*};

const SHIP: usize = 5;
fn named(g: &Game, n: &str) -> usize { g.parts.iter().position(|p| p.name == n).unwrap_or_else(|| panic!("no {n}")) }
/// True if a player here is struck while the coils arc.
fn struck(e: V3) -> bool {
    let mut g = fresh(SHIP, 0);
    for r in &mut g.rooms { r.p = 0.0; }
    g.time = 4.0;
    let was = g.suit;
    for _ in 0..6 { g.eye = e; g.vel = ZERO; g.step(); }
    g.suit < was
}
/// The painted plate and the space ahead of the fenders are safe. The lock's own controls are not.
#[test] fn the_wait_plate_is_out_of_reach_and_the_lock_is_not() {
    let g = fresh(SHIP, 0);
    let w = &g.parts[named(&g, "Wait plate")];
    let (z0, z1) = (w.pos.z - w.half.z, w.pos.z + w.half.z);
    for x in [-1.3f32, -0.6, 0.0, 0.6, 1.3] { for y in [-0.2f32, 0.3, 0.8] { for t in [0.0f32, 0.5, 0.8] { let e = v(x, y, mix(z0, z1, t)); assert!(!struck(e), "hit on the plate at {e:?}"); } } }
    for x in [-1.2f32, 0.0, 1.2] { assert!(!struck(v(x, 0.3, -7.6)), "hit ahead of the fenders"); }
    for n in ["Outer door", "Bay valve"] { let p = g.ppos(named(&g, n)); assert!(struck(p + v(0.0, 0.0, if n == "Bay valve" { -0.7 } else { 0.7 })), "{n} is out of the coils' reach"); }
    assert!(struck(v(0.0, 0.3, -2.5)), "the middle of the bay is safe");
}
/// Every switch can be used from a place the coils cannot reach, and the coils' own breaker is behind the air.
#[test] fn each_step_can_be_done_from_safety() {
    let reach = |g: &mut Game, i: usize, e: V3, t: V3| { g.eye = e; g.vel = ZERO; aim_at(g, t); g.step(); g.usable().is_some_and(|u| u.0 == i) };
    let mut g = fresh(SHIP, 0);
    let (valve, front, inner) = (named(&g, "Bay valve"), named(&g, "Outer door"), named(&g, "Cabin door"));
    let out = v(0.7, 0.3, -8.4);
    assert!(!struck(out));
    for i in [valve, front] { let t = g.ppos(i); assert!(reach(&mut g, i, out, t), "cannot use the {} from outside", g.parts[i].name); g.press_use(); assert!(wait(&mut g, 9.0, |g| g.rooms[0].p < 0.02)); }
    wait(&mut g, 1.0, |_| false);
    let (sill, plate) = (v(-0.5, 0.3, 0.4), v(0.6, 0.3, 0.4));
    let t = g.ppos(front) + v(g.parts[front].half.x * 0.7, 0.0, 0.0);
    assert!(reach(&mut g, front, sill, t), "cannot shut the outer door from the door plate: {:?}", g.aim.part.map(|i| g.parts[i].name));
    let t = g.ppos(inner);
    assert!(reach(&mut g, inner, plate, t), "cannot open the cabin door from the plate");
    let b = roles(&g, Role::Breaker)[0];
    let r = g.rooms[1].clone();
    assert!(r.name == "duty cabin" && r.p > 0.95 && r.has(g.ppos(b)), "the breaker is not behind the air");
}
/// Open the cabin door from `from` with the front door open, and do nothing for a moment. How far back up the bay does the air throw you?
fn thrown(from: V3, push: bool) -> (f32, f32, bool) {
    let mut g = fresh(SHIP, 0);
    let (front, inner) = (named(&g, "Outer door"), named(&g, "Cabin door"));
    g.rooms[0].p = 0.0;
    let s = g.parts[front].slide;
    g.parts[front].on = true; g.parts[front].open = 1.0; g.parts[front].pos += s;
    g.eye = from;
    let t = g.ppos(inner);
    aim_at(&mut g, t);
    g.step();
    assert!(g.usable().is_some_and(|u| u.0 == inner), "the cabin door cannot be used from {from:?}");
    g.time = 0.0;
    let was = g.suit;
    g.key(0, push);
    g.press_use();
    let (mut far, mut inside) = (g.eye.z, 9.0f32);
    for k in 0..300 {
        // a player caught out needs about a second to see it and brake
        if k == 60 && !push { g.key(6, true); }
        g.step();
        far = far.min(g.eye.z);
        if g.room_at(g.eye) == Some(1) { inside = inside.min(k as f32 * DT); }
    }
    assert!(g.rooms[1].p < 0.05, "the cabin did not empty");
    (far, inside, g.suit < was)
}
/// The air alone does no harm and the coils alone can be waited out. Standing in the doorway brings the two together.
#[test] fn the_air_throws_you_into_the_coils_unless_you_stand_behind_the_shield() {
    // stand where the painted words are, so the words can never point at the wrong place
    let on = |n: &str, push| { let g = fresh(SHIP, 0); let p = g.ppos(named(&g, n)); thrown(v(p.x, 0.25, 0.4), push) };
    let (open, shield, pushed) = (on("Door plate", false), on("Wait plate", false), on("Door plate", true));
    println!("in front of the door: thrown to z {:.2}. Behind the shield: z {:.2}. Pushing in took {:.1} s", open.0, shield.0, pushed.1);
    assert!(open.0 < -1.5 && open.2, "standing in the doorway costs nothing: {open:?}");
    assert!(shield.0 > -0.3 && !shield.2, "the shield does not shelter: {shield:?}");
    assert!(pushed.1 < 3.6 && !pushed.2, "a player who pushes first cannot beat it: {pushed:?}");
}
/// Danger has to outlast the breaker: the arms and the racks were fitted under tension.
#[test] fn the_arms_and_racks_are_loaded_and_the_words_are_painted() {
    let g = fresh(SHIP, 0);
    for n in ["Docking arm", "Scanner rack"] { let l: Vec<_> = g.parts.iter().filter(|p| p.name == n).collect(); assert!(l.len() == 2 && l.iter().all(|p| p.load), "{n} is not loaded"); }
    for (n, w) in [("Wait plate", "WAIT HERE"), ("Door plate", "KEEP CLEAR"), ("Scanner sign", "ARC ZONE"), ("Shield wall", "STAND BEHIND")] { assert_eq!(g.parts[named(&g, n)].label, w); }
}
