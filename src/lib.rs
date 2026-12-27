//! Ship Wrecker: everything the browser page calls.
pub mod bays;
pub mod charges;
pub mod cold;
pub mod grid;
pub mod hot;
pub mod pairs;
pub mod weld;
pub mod wreck;
pub mod light;
pub mod machines;
pub mod spin;
pub mod magnets;
pub mod melt;
pub mod mirrors;
pub mod math;
pub mod rays;
pub mod render;
pub mod shape;
pub mod ships;
pub mod sim;
pub mod systems;

use ships::{CAPITALS, ORDER, SHIPS};
use sim::*;
use std::cell::RefCell;
use std::fmt::Write;

struct App { g: Game, f: render::Frame, vol: light::Volume, far: light::Volume, lit: Option<(usize, String)>, cam: [f32; 16], json: String, inbuf: Vec<u8> }
thread_local!(static APP: RefCell<Option<App>> = const { RefCell::new(None) });
fn with<R>(f: impl FnOnce(&mut App) -> R) -> R { APP.with(|a| f(a.borrow_mut().as_mut().expect("init first"))) }

#[no_mangle] pub extern "C" fn init() {
    let app = App { g: Game::new(), f: Default::default(), vol: Default::default(), far: Default::default(), lit: None, cam: [0.0; 16], json: String::new(), inbuf: vec![0; SAVE_ROOM] };
    APP.with(|a| *a.borrow_mut() = Some(app));
}
#[no_mangle] pub extern "C" fn in_ptr() -> *const u8 { with(|a| a.inbuf.as_ptr()) }
#[no_mangle] pub extern "C" fn load_save(n: usize) {
    with(|a| { let s = String::from_utf8_lossy(&a.inbuf[..n.min(SAVE_ROOM)]).to_string(); apply_save(&mut a.g, &s); })
}
#[no_mangle] pub extern "C" fn load_ext(n: usize) {
    with(|a| { let s = String::from_utf8_lossy(&a.inbuf[..n.min(SAVE_ROOM)]).to_string(); apply_ext(&mut a.g, &s); })
}
/// What is kept of the capital ships, under a key of its own: version, then score, salvage and work orders for each.
#[no_mangle] pub extern "C" fn load_caps(n: usize) {
    with(|a| { let s = String::from_utf8_lossy(&a.inbuf[..n.min(SAVE_ROOM)]).to_string(); apply_caps(&mut a.g, &s); })
}
pub fn apply_caps(g: &mut Game, s: &str) {
    let n: Vec<u32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    g.save.caps = Default::default();
    if n.first() != Some(&1) { return; }
    for (c, x) in g.save.caps.iter_mut().zip(n[1..].chunks_exact(3)) { *c = Cap { score: x[0].min(1000) as u16, best: x[1].min(100) as u8, orders: (x[2] & 7) as u8 }; }
}
pub fn save_caps(g: &Game) -> String { let mut s = "1".to_string(); for c in &g.save.caps { let _ = write!(s, ",{},{},{}", c.score, c.best, c.orders); } s }
/// How much text a save may be: twenty ships need about 400 characters.
const SAVE_ROOM: usize = 1024;
/// Later additions, under their own key: version, shifts, marks earned, five work order marks, hints seen, five best scores, which of the first five ships are open, then four numbers for each ship after the fifth: work orders, best score, best salvage, open.
pub fn apply_ext(g: &mut Game, s: &str) {
    let n: Vec<u32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    if n.len() < 9 || n[0] < 1 { return; }
    let at = |i: usize| n.get(i).copied().unwrap_or(0);
    // four numbers a ship, all of them or none: a save cut off halfway counts as from before that ship
    let late = |i: usize, k: usize| if n.len() >= 19 + (i - 5) * 4 { at(15 + (i - 5) * 4 + k) } else { 0 };
    g.save.ext = Ext {
        shifts: n[1], earned: n[2], taught: (n[8] & 255) as u8,
        orders: std::array::from_fn(|i| (if i < 5 { n[3 + i] } else { late(i, 0) } & 7) as u8),
        score: std::array::from_fn(|i| if i < 5 { at(9 + i) } else { late(i, 1) }.min(1000) as u16),
        open: n.get(14).map_or(g.save.ext.open, |&o| o & 31) | (5..SHIPS.len()).fold(0, |o, i| o | late(i, 3).min(1) << i),
    };
    for i in 5..SHIPS.len() { g.save.best[i] = late(i, 2).min(100) as u8; }
    g.open_ships();
}
pub fn save_ext(g: &Game) -> String {
    let e = &g.save.ext;
    let mut s = format!("1,{},{}", e.shifts, e.earned);
    for x in &e.orders[..5] { let _ = write!(s, ",{x}"); }
    let _ = write!(s, ",{}", e.taught);
    for x in &e.score[..5] { let _ = write!(s, ",{x}"); }
    let _ = write!(s, ",{}", e.open & 31);
    // ships with nothing to keep yet are left off the end, so older saves come back the same
    let last = (5..SHIPS.len()).rev().find(|&i| e.open >> i & 1 == 1 || e.score[i] > 0 || g.save.best[i] > 0 || e.orders[i] > 0).unwrap_or(4);
    for i in 5..=last { let _ = write!(s, ",{},{},{},{}", e.orders[i], e.score[i], g.save.best[i], e.open >> i & 1); }
    s
}
pub fn save_text(g: &Game) -> String { let mut s = g.save.money.to_string(); for x in g.save.up.iter().chain(g.save.best[..5].iter()) { let _ = write!(s, ",{x}"); } s }
/// Save format: money, six upgrade levels, five best salvage percentages, comma separated. Never changed, so old and new builds share it.
pub fn apply_save(g: &mut Game, s: &str) {
    let n: Vec<u32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    if n.len() != 12 { return; }
    g.save.money = n[0].min(9_999_999);
    for i in 0..6 { g.save.up[i] = n[1 + i].min(4) as u8; }
    for i in 0..5 { g.save.best[i] = n[7 + i].min(100) as u8; }
    // ships used to open at half of the one before; a save from then keeps them. `apply_ext` runs next and has the last word.
    g.save.ext.open = (0..4).filter(|&i| g.save.best[i] >= 50).fold(0, |a, i| a | 2 << i);
    g.open_ships();
}
#[no_mangle] pub extern "C" fn key(k: u32, down: u32) { with(|a| a.g.key(k, down != 0)) }
#[no_mangle] pub extern "C" fn release_all() { with(|a| a.g.input = Input::default()) }
#[no_mangle] pub extern "C" fn look(dx: f32, dy: f32) {
    with(|a| if a.g.phase == Phase::Play { a.g.look(dx, dy); })
}
#[no_mangle] pub extern "C" fn wheel(d: f32) { with(|a| if let Some(g) = &mut a.g.grab { g.2 = (g.2 + d).clamp(2.5, 18.0); }) }
/// Build a giant ship piece by piece before `start` or `menu` asks for it. 1 while there is more to do.
#[no_mangle] pub extern "C" fn prepare(i: usize) -> u32 { with(|a| a.g.prepare(i) as u32) }
#[no_mangle] pub extern "C" fn start(i: usize) { with(|a| a.g.start(i)) }
#[no_mangle] pub extern "C" fn menu(i: usize) { with(|a| a.g.menu(i)) }
#[no_mangle] pub extern "C" fn finish() { with(|a| a.g.finish("")) }
#[no_mangle] pub extern "C" fn release() { with(|a| a.g.release()) }
/// Which section of a giant the shift stands beside.
#[no_mangle] pub extern "C" fn front(k: u32) { with(|a| a.g.set_front(k.min(200) as u8)) }
/// A number that picks the story of the next whole giant.
#[no_mangle] pub extern "C" fn fate(n: u32) { with(|a| a.g.fate = n & 0xff_ffff) }
/// Room for the record of a wreck, and handing it over before the ship is loaded.
#[no_mangle] pub extern "C" fn wreck_room(n: usize) -> *const u8 { with(|a| { a.inbuf.resize(n.clamp(SAVE_ROOM, 4 << 20), 0); a.inbuf.as_ptr() }) }
#[no_mangle] pub extern "C" fn load_wreck(n: usize) { with(|a| a.g.kept = String::from_utf8_lossy(&a.inbuf[..n.min(a.inbuf.len())]).to_string()) }
/// A number that differs when the record of the wreck does.
#[no_mangle] pub extern "C" fn kept_sum() -> u32 { with(|a| a.g.kept.bytes().fold(7u32, |h, x| (h ^ x as u32).wrapping_mul(0x0100_0193))) }
/// The record of the wreck as it stands now, or as it was left. Empty when there is none to keep.
#[no_mangle] pub extern "C" fn wreck_text() { with(|a| { a.json = if a.g.big && a.g.phase == Phase::Play { a.g.record() } else { a.g.kept.clone() } }) }
#[no_mangle] pub extern "C" fn buy(i: usize) -> u32 { with(|a| a.g.buy(i) as u32) }
#[no_mangle] pub extern "C" fn ents_ptr() -> *const f32 { with(|a| a.f.ents.as_ptr()) }
#[no_mangle] pub extern "C" fn ents_len() -> usize { with(|a| a.f.ents.len()) }
/// Which entities were written this frame, on a giant ship. Nothing means all of them.
#[no_mangle] pub extern "C" fn touched_ptr() -> *const u32 { with(|a| a.f.touched.as_ptr()) }
/// How many entities were written since the last look; -1 for all of them.
#[no_mangle] pub extern "C" fn touched_len() -> i32 { with(|a| if a.f.whole { -1 } else { a.f.touched.len() as i32 }) }
/// The page has taken them.
#[no_mangle] pub extern "C" fn touched_done() { with(|a| { a.f.whole = false; a.f.touched.clear(); }) }
#[no_mangle] pub extern "C" fn cuts_ptr() -> *const f32 { with(|a| a.f.cuts.as_ptr()) }
#[no_mangle] pub extern "C" fn lamps_ptr() -> *const f32 { with(|a| a.f.lamps.as_ptr()) }
#[no_mangle] pub extern "C" fn lamps_len() -> usize { with(|a| a.f.lamps.len()) }
#[no_mangle] pub extern "C" fn vol_ptr(k: usize) -> *const u8 { with(|a| [&a.vol.a, &a.vol.b, &a.far.a, &a.far.b][k].as_ptr()) }
#[no_mangle] pub extern "C" fn vol_version() -> u32 { with(|a| a.vol.version) }
#[no_mangle] pub extern "C" fn far_version() -> u32 { with(|a| a.far.version) }
/// The corner of the light volume, which moves on a giant.
#[no_mangle] pub extern "C" fn vol_lo() -> *const math::V3 { with(|a| &a.vol.lo as *const _) }
/// Let the capital ships be flown before they are earned.
#[no_mangle] pub extern "C" fn early(on: u32) { with(|a| a.g.early = on != 0) }
#[no_mangle] pub extern "C" fn cam_ptr() -> *const f32 { with(|a| a.cam.as_ptr()) }
#[no_mangle] pub extern "C" fn json_ptr() -> *const u8 { with(|a| a.json.as_ptr()) }
#[no_mangle] pub extern "C" fn json_len() -> usize { with(|a| a.json.len()) }
#[no_mangle] pub extern "C" fn tick(dt: f32, paused: u32) {
    with(|a| {
        if paused == 0 { a.g.tick(dt); }
        if a.g.big { a.far.tick(&a.g, 1); a.vol.follow(&a.g, &a.far); }
        a.vol.tick(&a.g, 1);
        a.f.draw(&a.g);
        let g = &mut a.g;
        g.grid.moved.clear(); g.grid.moved_seams.clear();
        a.cam = if g.phase == Phase::Menu {
            // the Lean Almanac opens on its tail, where the hot source glows
            let t = (g.time * 0.11).sin() * 0.24 + match g.which { ships::BURDOCK => 2.65, ships::SHADE => -0.75, ships::ALMANAC => 5.6, _ => 0.85 };
            // a ship on its engines is as tall as others are long, and its furnace, not its middle, is what to look at
            let d = if g.big { 150.0 } else { 7.0 + if g.upright { g.rear.max(g.bodies[0].radius * 0.95) } else { g.rear } * 1.5 };
            let e = math::v(t.sin() * d, d * (0.2 + 0.06 * (g.time * 0.07).sin()), t.cos() * d);
            let f = (math::v(0.0, if g.upright { 1.2 } else { 0.8 }, 0.0) - e).norm();
            [e.x, e.y, e.z, f.x, f.y, f.z, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
        } else {
            let j = g.rng.dir() * (g.shake * g.shake * 0.05);
            let (f, u) = (g.fwd(), g.up());
            [g.eye.x, g.eye.y, g.eye.z, f.x, f.y, f.z, g.hurt, g.shake, u.x, u.y, u.z, 0.0, j.x, j.y, j.z, 0.0]
        };
        a.json.clear();
        state(g, &mut a.json);
    })
}
/// Shapes of the loaded ship, for building models. Also lights the ship from scratch.
#[no_mangle] pub extern "C" fn ship_json() {
    with(|a| {
        a.vol.reset(&a.g);
        // the ship in the menu is the one the shift starts on, so what was worked out for it still holds
        if a.g.big { let now = Some((a.g.which, a.g.kept.clone())); if a.lit != now { a.far.reset_far(&a.g); } a.lit = if a.g.phase == Phase::Play { None } else { now }; } else { a.lit = None; }
        a.g.dirty.clear();
        let (g, s) = (&a.g, &mut a.json);
        s.clear();
        s.push_str("{\"parts\":[");
        for i in 0..g.parts.len() { if i > 0 { s.push(','); } part(g, i, s); }
        s.push_str("],\"joints\":[");
        for (i, j) in g.joints.iter().enumerate() { let _ = write!(s, "{}[{},{},{},{:.3},{:.3},{:.3}]", if i > 0 { "," } else { "" }, j.kind as i32, j.line as i32, j.seal as i32, j.half.x, j.half.y, j.half.z); }
        let v = &a.vol;
        let _ = write!(s, "],\"vol\":{{\"dim\":{:?},\"lo\":[{},{},{}],\"cell\":{}}}", v.dim, v.lo.x, v.lo.y, v.lo.z, v.cell);
        if g.big {
            let v = &a.far;
            let _ = write!(s, ",\"big\":true,\"far\":{{\"dim\":{:?},\"lo\":[{},{},{}],\"cell\":{}}},\"sections\":[", v.dim, v.lo.x, v.lo.y, v.lo.z, v.cell);
            for (i, x) in g.sections.iter().enumerate() { let _ = write!(s, "{}[{:?},{:.1},{:.1}]", if i > 0 { "," } else { "" }, x.name, x.lo.z, x.hi.z); }
            s.push(']');
        }
        let _ = write!(s, ",\"radius\":{:.2},\"bays\":[", g.bodies[0].radius);
        for (i, b) in g.bays.iter().enumerate() { let _ = write!(s, "{}[{:.3},{:.3},{:.3},{},{},{},{:.3}]", if i > 0 { "," } else { "" }, b.pos.x, b.pos.y, b.pos.z, b.dir.x, b.dir.y, b.dir.z, b.size); }
        s.push(']');
        list(s, "yard", g.yard.iter().flat_map(|&(c, h)| [c, h]));
        s.push('}');
    })
}
/// One slice of a giant's first lighting. 0 when it is all done.
#[no_mangle] pub extern "C" fn light_work() -> u32 { with(|a| a.vol.first(&mut a.far, a.g.phase == Phase::Play) as u32) }
/// The shape of one part, after a cut has changed it.
#[no_mangle] pub extern "C" fn part_json(i: usize) { with(|a| { a.json.clear(); if i < a.g.parts.len() { part(&a.g, i, &mut a.json); } else { a.json.push_str("null"); } }) }
fn part(g: &Game, i: usize, s: &mut String) {
    let p = &g.parts[i];
    let _ = write!(s, "{{\"name\":{:?},\"label\":{:?},\"style\":{},\"mat\":{},\"role\":{},\"bay\":{},\"src\":{},\"sec\":{},\"burnt\":{},\"tint\":[{:.4},{:.4},{:.4}],\"load\":{},\"on\":{},\"half\":[{:.3},{:.3},{:.3}],\"tex\":[{:.3},{:.3},{:.3}],\"param\":[{},{},{},{}],\"pos\":[{:.3},{:.3},{:.3}],\"rot\":[{:.5},{:.5},{:.5},{:.5}],\"prims\":[",
        p.name, p.label, p.style as i32, p.mat as i32, p.role as i32, p.bay as i32, p.src, p.sec, p.burnt.iter().enumerate().fold(0, |a, (k, &b)| a | ((b as u32) << k)), p.tint.x, p.tint.y, p.tint.z, p.load, p.on, p.half.x, p.half.y, p.half.z, p.tex.x, p.tex.y, p.tex.z, p.param[0], p.param[1], p.param[2], p.param[3],
        p.pos.x, p.pos.y, p.pos.z, p.rot.x, p.rot.y, p.rot.z, p.rot.w);
    for (k, q) in p.prims.iter().enumerate() {
        let (f, e) = match q.form { shape::Form::Box => (0, [0.0; 4]), shape::Form::Plate(e) => (1, e), shape::Form::Cone(a, b) => (2, [a, b, 0.0, 0.0]), shape::Form::Ball => (3, [0.0; 4]) };
        let _ = write!(s, "{}[{f},{:.4},{:.4},{:.4},{:.5},{:.5},{:.5},{:.5},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4}", if k > 0 { "," } else { "" }, q.pos.x, q.pos.y, q.pos.z, q.rot.x, q.rot.y, q.rot.z, q.rot.w, q.half.x, q.half.y, q.half.z, e[0], e[1], e[2], e[3]);
        for c in q.clips() { let _ = write!(s, ",{:.5},{:.5},{:.4}", c[0], c[1], c[2]); }
        s.push(']');
    }
    s.push(']');
    if !p.holes.is_empty() { s.push_str(",\"holes\":["); for (k, h) in p.holes.iter().enumerate() { let _ = write!(s, "{}[{:.3},{:.3},{:.3},{:.3},{:.3},{:.3}]", if k > 0 { "," } else { "" }, h[0].x, h[0].y, h[0].z, h[1].x, h[1].y, h[1].z); } s.push(']'); }
    s.push('}');
}

fn list(s: &mut String, name: &str, it: impl Iterator<Item = math::V3>) {
    let _ = write!(s, ",\"{name}\":[");
    for (i, p) in it.enumerate() { let _ = write!(s, "{}[{:.2},{:.2},{:.2}]", if i > 0 { "," } else { "" }, p.x, p.y, p.z); }
    s.push(']');
}
/// Molten metal. Streams: where from, which way, how long, how wide. Hot: anything that glows with liquid metal. Vats: what the display warns about.
fn molten(g: &Game, s: &mut String) {
    // with two circuits, say which one is still live
    let on: Vec<&str> = g.parts.iter().enumerate().filter(|(i, p)| p.alive && p.role == ships::Role::Breaker && g.powered(*i)).map(|(_, p)| p.name).collect();
    if on.len() == 1 { if let Some(n) = on[0].strip_suffix(" breaker") { let _ = write!(s, ",\"liveOf\":{n:?}"); } }
    s.push_str(",\"pours\":[");
    for (i, x) in g.streams.iter().enumerate() { let (o, d) = g.jet(x); let _ = write!(s, "{}[{:.2},{:.2},{:.2},{:.3},{:.3},{:.3},{:.2},{},{}]", if i > 0 { "," } else { "" }, o.x, o.y, o.z, d.x, d.y, d.z, x.len, x.flood as i32, x.id); }
    s.push_str("],\"hot\":[");
    let mut n = 0;
    for m in &g.melts { let i = m.body(); if m.amount > 0.5 && m.set < 1.0 && g.parts[i].alive { let p = g.world(i, g.parts[i].prims[0].pos); let _ = write!(s, "{}[{:.2},{:.2},{:.2},{:.2},{}]", if n > 0 { "," } else { "" }, p.x, p.y, p.z, (1.0 - m.set) * (0.4 + 0.6 * m.amount / m.cap), (m.kind == melt::Hold::Vessel) as i32); n += 1; } }
    s.push_str("],\"vats\":[");
    n = 0;
    for (k, m) in g.melts.iter().enumerate() { if m.kind == melt::Hold::Vessel && m.liquid() > 0.0 && g.parts[m.part].alive { let _ = write!(s, "{}[{:?},{:.2},{},{}]", if n > 0 { "," } else { "" }, g.parts[m.part].name, m.set, g.heated(k), g.taps(k)); n += 1; } }
    s.push(']');
}
fn vec3(s: &mut String, name: &str, p: math::V3) { let _ = write!(s, ",\"{name}\":[{:.3},{:.3},{:.3}]", p.x, p.y, p.z); }
/// Which magnet would take this piece if it came loose, where its poles are, and whether it would land hard.
fn pulled(g: &mut Game, s: &mut String, i: usize) {
    let Some(f) = g.threat(i) else { return };
    fated(g, s, i, f);
}
fn fated(g: &Game, s: &mut String, i: usize, f: magnets::Fate) {
    let (m, hard) = (f.magnet, f.hard);
    let o = g.poles(m).0;
    let _ = write!(s, ",\"seats\":{},\"way\":{},\"iron\":{},\"to\":{:?},\"what\":{:?},\"hard\":{hard},\"pole\":[{:.2},{:.2},{:.2}]", f.seat, f.way, magnets::steel(&g.parts[i]), g.magnet_name(m), g.parts[i].name, o.x, o.y, o.z);
}
/// Everything the page is told after each step.
/// Turning cages still on the ship: speed, the band where it shakes, how far the brake can take it, heat, shake, and where it is.
fn turning(g: &Game, s: &mut String) {
    s.push_str(",\"cages\":[");
    let mut n = 0;
    for (k, r) in g.rotors.iter().enumerate() {
        if !g.caged(k) { continue; }
        let brake = g.fitting(k, ships::Role::Brake);
        let _ = write!(s, "{}[{:?},{:.3},{:.2},{:.2},{:.3},{:.3},{:.3},{},{},{},{:.2},{:.2},{:.2},{:.2},{},{},{}]", if n > 0 { "," } else { "" }, r.name, r.w, r.lo, r.hi, r.reach(), r.heat, r.shake.max(0.0), r.on, r.burnt, g.locked(k), r.centre.x, r.centre.y, r.centre.z, brake.map_or(r.centre.z, |i| g.ppos(i).z), r.pinning, g.fitting(k, ships::Role::Lock).is_some(), brake.is_some_and(|i| g.powered(i)));
        n += 1;
    }
    s.push(']');
}
/// Machines still running: how many to pin and bleed, whose reach the player floats in, where each one is, and the pointers on their handles and pins.
fn running(g: &Game, s: &mut String, play: bool) {
    let _ = write!(s, ",\"mach\":{:?},\"moving\":{},\"inreach\":{:?},\"topin\":{:?}", g.machine_count(), g.machines.iter().any(|m| m.moving()), if play { g.machine_near() } else { String::new() }, g.to_pin());
    s.push_str(",\"gears\":[");
    for (i, m) in g.machines.iter().enumerate() { let p = g.ppos(m.plan.movers[0]); let _ = write!(s, "{}[{:.2},{:.2},{:.2},{:.3}]", if i > 0 { "," } else { "" }, p.x, p.y, p.z, if m.run == machines::Run::Wrecked { 0.0 } else { m.plan.speed(m.t) * m.rate }); }
    s.push_str("],\"dials\":[");
    let mut n = 0;
    for m in &g.machines { for (i, c, r) in [(m.plan.stop, math::v(0.0, 0.12, 0.03), 0.02), (m.plan.pin, math::v(0.0, 0.0, 0.03), 0.085)] {
        if !g.parts[i].alive || m.run == machines::Run::Wrecked { continue; }
        let a = ((m.place() - m.plan.mark) * m.plan.path.len() / m.plan.notch * 0.8).clamp(-2.9, 2.9);
        let d = math::v(a.sin(), a.cos(), 0.0);
        let (x, y) = (g.world(i, c + d * r), g.world(i, c + d * 0.125));
        let _ = write!(s, "{}[{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{}]", if n > 0 { "," } else { "" }, x.x, x.y, x.z, y.x, y.y, y.z, m.lined_up() as i32);
        n += 1;
    } }
    s.push(']');
}
pub fn state(g: &mut Game, s: &mut String) {
    let sv = &g.save.clone();
    let play = g.phase == Phase::Play;
    let _ = write!(s, "{{\"phase\":{},\"ship\":{},\"time\":{:.3},\"money\":{},\"up\":{:?},\"best\":{:?},\"open\":{:?},\"suit\":{:.1},\"pct\":{}",
        g.phase as i32, g.which, g.time, sv.money, sv.up, sv.best.iter().copied().chain(sv.caps.iter().map(|c| c.best)).collect::<Vec<_>>(), (0..SHIPS.len() + CAPITALS.len()).map(|i| g.unlocked(i)).collect::<Vec<_>>(), g.suit, g.pct());
    let _ = write!(s, ",\"paid\":{},\"lost\":{},\"burned\":{},\"total\":{},\"fee\":{},\"old\":{},\"towed\":{:?},\"tut\":{},\"tethers\":[{},{}],\"pending\":{},\"scan\":{},\"left\":{}",
        g.paid.round() as u32, (g.lost - g.burned).max(0.0).round() as u32, g.burned.round() as u32, g.total.round() as u32, g.fee, g.old_open, g.towed, g.tut, g.tethers.len(), g.tether_max(), g.pending.is_some(), g.scan, g.grid.by.iter().map(|b| b.len()).sum::<usize>());
    let _ = write!(s, ",\"has\":{:?},\"core\":{:.3},\"loose\":{},\"soak\":{:.1},\"arc\":{},\"charge\":{},\"laser\":{},\"tool\":{:.3},\"speed\":{:.2},\"brake\":{},\"purge\":{},\"drain\":{:.2},\"changed\":{},\"ext\":{{\"shifts\":{},\"earned\":{},\"orders\":{:?},\"taught\":{}}}",
        g.has, g.core, g.core_loose, g.soak, play && g.arcing() && g.coil_near(), play && g.charging() && g.coil_near(), g.reload > 0.0 && play, g.tool, g.vel.len(), g.input.brake, g.purge > 0.0, g.of(ships::Role::Coil).iter().filter(|&&i| !g.powered(i)).map(|&i| g.charge(i)).fold(0.0, f32::max), g.changed, sv.ext.shifts, sv.ext.earned, sv.ext.orders.iter().copied().chain(sv.caps.iter().map(|c| c.orders)).collect::<Vec<_>>(), sv.ext.taught);
    let sc = g.score();
    let _ = write!(s, ",\"score\":{:?},\"scores\":{:?},\"oldScore\":{},\"clock\":{:.1},\"par\":{},\"safety\":{},\"slips\":[", sc, sv.ext.score.iter().copied().chain(sv.caps.iter().map(|c| c.score)).collect::<Vec<_>>(), g.old_score, g.clock, g.par(), g.safety());
    for (i, x) in g.slips.iter().enumerate() { let _ = write!(s, "{}[{:?},{},{}]", if i > 0 { "," } else { "" }, x.name, x.count, x.cost); }
    s.push(']');
    if g.big && g.scan { let (p, (d, f)) = (g.eye, ships::giant::place(g.eye)); if let Some(k) = g.sections.iter().rposition(|x| x.lo.z <= p.z).filter(|&k| p.z < g.sections[k].hi.z) { let x = &g.sections[k]; let _ = write!(s, ",\"place\":[{k},{d},{f},{},{:.1}]", p.x > x.lo.x && p.x < x.hi.x && p.y > x.lo.y && p.y < x.hi.y, p.z); } }
    if g.big { let w = &g.wreck; let _ = write!(s, ",\"wreck\":{{\"shift\":{},\"front\":{},\"goal\":{},\"got\":{},\"met\":{},\"clock\":{:.1},\"kept\":{}}}", w.shift + 1, w.front, w.goal.round(), g.shift_paid().round(), w.met, g.clock - w.clock, !g.kept.is_empty()); }
    let fuel = g.of(ships::Role::FuelLine).iter().map(|&i| &g.parts[i]).filter(|p| p.alive).map(|p| p.content).fold(0.0, f32::max);
    let open = g.of(ships::Role::FuelValve).iter().filter(|&&i| g.tank_valve_open(i)).count();
    let live = [ships::Role::Coil, ships::Role::Wire].iter().any(|&r| g.of(r).iter().any(|&i| g.parts[i].alive && g.powered(i)));
    if g.icy {
        let _ = write!(s, ",\"cold\":{:.0},\"gas\":[", g.cold_alarm());
        for (i, (p, d, f)) in g.gas.iter().enumerate() { let _ = write!(s, "{}[{:.2},{:.2},{:.2},{f:.2},{:.2},{:.2},{:.2}]", if i > 0 { "," } else { "" }, p.x, p.y, p.z, d.x, d.y, d.z); }
        s.push(']');
        if let Some(i) = g.draining { let p = &g.parts[i]; let _ = write!(s, ",\"drainTank\":[{},{:.0}]", p.param[0], (p.content * 100.0).ceil()); }
        if let Some((n, _, h)) = g.cold_worst() { let _ = write!(s, ",\"coldAt\":[{n:?},{h:?}]"); }
        s.push_str(",\"weep\":[");
        for (k, (p, f)) in g.weeping().into_iter().enumerate() { let _ = write!(s, "{}[{:.2},{:.2},{:.2},{f:.2}]", if k > 0 { "," } else { "" }, p.x, p.y, p.z); }
        s.push(']');
        if let Some((p, k)) = g.simmer() { let _ = write!(s, ",\"simmer\":[{:.2},{:.2},{:.2},{k:.3}]", p.x, p.y, p.z); }
    }
    let _ = write!(s, ",\"fuel\":[{open},{fuel:.2}],\"live\":{live},\"atmos\":{:.3},\"here\":{}", g.atmos(), g.room_at(g.eye).map_or(-1, |r| r as i32));
    s.push_str(",\"rooms\":[");
    for (i, r) in g.rooms.iter().enumerate() { let _ = write!(s, "{}[{:?},{:.3},{:.1},{}]", if i > 0 { "," } else { "" }, r.name, r.p, r.vol(), g.venting[i]); }
    s.push(']');
    if let Some(p) = g.procedure() { let _ = write!(s, ",\"steps\":{p:?}"); }
    s.push_str(",\"jobs\":[");
    for (i, j) in ships::jobs(g.which).iter().enumerate() { let _ = write!(s, "{}[{:?},{},{},{}]", if i > 0 { "," } else { "" }, j.text, g.jobs[i], j.need, j.pay); }
    s.push(']');
    list(s, "bays", g.bays.iter().map(|b| b.pos + math::v(0.0, 15.6 * b.size, 0.0)));
    if g.lit() && play {
        let _ = write!(s, ",\"rad\":[{:.4},{:.5},{:?},{}],\"motes\":[", g.rad.dose, g.rad.rate, g.brightest(g.eye).1, g.rad.shade);
        for (i, m) in g.rad.motes.iter().enumerate() { let _ = write!(s, "{}[{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.4},{}]", if i > 0 { "," } else { "" }, m.p.x, m.p.y, m.p.z, m.d.x, m.d.y, m.d.z, m.rate, m.ghost as i32); }
        s.push(']');
    }
    list(s, "fires", g.fires.iter().map(|f| g.fire_pos(f)));
    let _ = write!(s, ",\"near\":{}", g.fire_near());
    let _ = write!(s, ",\"cook\":{}", g.fires.iter().any(|f| g.parts[f.part].role == ships::Role::Tank));
    // charges still aboard or adrift, how many of them are loose, and how many are warm
    let live = g.charge_ids();
    if !live.is_empty() { let _ = write!(s, ",\"charges\":[{},{},{}]", live.len(), live.iter().filter(|&&i| !g.fitted(i)).count(), live.iter().filter(|&&i| g.parts[i].open > 0.5).count()); }
    if let Some(t) = g.strain.iter().min_by(|a, b| a.1.total_cmp(&b.1)) { let p = g.strained(t.0); let _ = write!(s, ",\"strain\":[{:?},{},{:.2},{:.2},{:.2},{}]", g.parts[t.0].label, t.1.ceil(), p.x, p.y, p.z, (g.parts[t.0].role == ships::Role::Mirror) as i32); }
    if !g.rotors.is_empty() { turning(g, s); }
    if !g.melts.is_empty() { molten(g, s); }
    if !g.machines.is_empty() { running(g, s, play); }
    list(s, "sparks", g.arcs.iter().map(|a| g.world(a.part, a.at)));
    if play {
        list(s, "coils", g.of(ships::Role::Coil).iter().filter(|&&i| g.parts[i].alive && g.powered(i)).map(|&i| g.ppos(i)));
        list(s, "drains", g.draining().map(|i| g.ppos(i)));
        if let Some(i) = g.of(ships::Role::Ember).iter().copied().find(|&i| g.parts[i].alive) { vec3(s, "ember", g.ppos(i)); }
        s.push_str(",\"leaks\":[");
        let mut n = 0;
        for l in &g.leaks { let r = &g.rooms[l.room as usize]; let o = if l.to == ships::NOROOM { 0.0 } else { g.rooms[l.to as usize].p }; let f = (r.p - o).abs() * l.area.min(2.0); if f > 0.002 { let d = (l.pos - r.mid()).norm(); let _ = write!(s, "{}[{:.2},{:.2},{:.2},{:.3},{:.2},{:.2},{:.2}]", if n > 0 { "," } else { "" }, l.pos.x, l.pos.y, l.pos.z, f, d.x, d.y, d.z); n += 1; } }
        // lines emptying through a cut end
        for &i in &g.drip { let (p, f) = (g.world(i, g.parts[i].prims[0].pos), g.parts[i].content * 0.3); let _ = write!(s, "{}[{:.2},{:.2},{:.2},{f:.3},0,1,0]", if n > 0 { "," } else { "" }, p.x, p.y, p.z); n += 1; }
        s.push(']');
        if !g.magnets().is_empty() {
            let _ = write!(s, ",\"field\":{:.3},\"incoming\":{},\"mags\":[", g.mag.field, g.incoming());
            for (n, m) in g.magnets().into_iter().filter(|&m| g.pulls(m)).enumerate() { let ((p, d), q) = (g.poles(m), g.pose(m).1); let x = q.rot(math::v(1.0, 0.0, 0.0)); let _ = write!(s, "{}[{:.2},{:.2},{:.2},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{m}]", if n > 0 { "," } else { "" }, p.x, p.y, p.z, d.x, d.y, d.z, x.x, x.y, x.z); }
            s.push(']');
        }
        vec3(s, "vel", g.vel);
        vec3(s, "push", g.pushing);
        let mut prog = 0.0;
        match g.aim.hit {
            Hit::Joint(k) if g.aim.t < 30.0 => {
                let j = g.joints[k].clone();
                                let line = match j.line { ships::Line::None => 0, ships::Line::Fuel => if [j.a, j.b].iter().any(|&i| g.volatile(i)) { 2 } else { 1 }, ships::Line::Power => if g.powered(j.a) && g.powered(j.b) { 4 } else { 3 }, ships::Line::Coolant => 5, ships::Line::Cold => if g.cold_before(k).is_some() { 7 } else { 6 }, ships::Line::Lead => 8, ships::Line::Gas => if [j.a, j.b].iter().any(|&i| g.charged(i).is_some()) { 10 } else { 9 } };
                let coil = [j.a, j.b].iter().any(|&i| g.parts[i].role == ships::Role::Coil && g.charge(i) > 0.05);
                let mut kpa = -1.0f32;
                if j.seal { for i in [j.a, j.b] { let r = g.parts[i].rooms[0]; if r != ships::NOROOM { kpa = kpa.max(g.rooms[r as usize].p * systems::KPA); } } }
                let _ = write!(s, ",\"aim\":{{\"kind\":\"seam\",\"name\":{:?},\"far\":{},\"line\":{},\"kpa\":{:.0}}}", format!("{} / {}", g.parts[j.a].name, g.parts[j.b].name), g.aim.t > LASER_RANGE, if coil { 4 } else { line }, kpa);
                s.pop();
                if let (true, Some(&m)) = ([j.a, j.b].iter().any(|&i| g.parts[i].role == ships::Role::Shield), [j.a, j.b].iter().find(|&&i| g.parts[i].role == ships::Role::Magnet)) { let _ = write!(s, ",\"opens\":{:?}", g.magnet_name(m)); }
                let i = g.leaves(k);
                pulled(g, s, i);
                s.push('}');
            }
            Hit::Part(i) if g.aim.t < 40.0 => {
                let p = &g.parts[i].clone();
                let loose = g.loose(i);
                let mixed = loose && g.grid.by[p.body].iter().any(|&q| g.parts[q].bay != p.bay);
                if g.volatile(i) || p.role == ships::Role::Magnet && p.content > 0.0 { prog = p.heat; }
                let mut kpa = -1.0f32;
                if Game::seals(p) && !loose { for r in p.rooms { if r != ships::NOROOM { kpa = kpa.max(g.rooms[r as usize].p * systems::KPA); } } }
                let _ = write!(s, ",\"aim\":{{\"kind\":\"part\",\"name\":{:?},\"bay\":{},\"value\":{},\"spoilt\":{:.0},\"seams\":{},\"mass\":{},\"loose\":{loose},\"mixed\":{mixed},\"hot\":{},\"clamps\":{},\"cut\":{},\"kpa\":{kpa:.0},\"fuel\":{},\"load\":{}}}",
                    p.name, p.bay as i32, p.value.round().max(1.0), p.spoilt, g.seams_on(i).count(), if loose { g.bodies[p.body].mass } else { p.mass } as u32, loose && g.hot_load(p.body), g.clamps_on(i), g.split_at(i, g.aim.n, g.aim.p).is_some(), g.volatile(i), p.load);
                if mixed { let k = g.best_bay(i); let w = g.worth(p.body, k); s.pop(); let _ = write!(s, ",\"best\":{k},\"pays\":{:.0},\"loses\":{:.0}}}", w.0, w.1); }
                // 1: a loose piece with a charge still on it. 2: a charge that has been pulled out
                let armed = if !loose { 0 } else if p.role == ships::Role::Charge && p.content > 0.0 && !g.fitted(i) { 2 } else { g.charge_ids().iter().any(|&c| g.parts[c].body == p.body) as i32 };
                if armed > 0 { s.pop(); let _ = write!(s, ",\"armed\":{armed}}}"); }
                if let Some(n) = g.cold_note(i).or_else(|| Some(ships::avalanche::how_long(g, g.machine_note(i))).filter(|n| !n.is_empty())) { s.pop(); let _ = write!(s, ",\"note\":{n:?}}}"); }
                if !g.melts.is_empty() {
                    s.pop();
                    let wet = g.liquid(i) > 0.3;
                    let _ = if g.parts[i].role != ships::Role::Vessel { write!(s, ",\"soft\":{wet}}}") } else if wet { let (t, ok) = g.outlook(i, g.aim.p, g.aim.n); write!(s, ",\"tap\":{t:?},\"tapOk\":{ok}}}") } else { write!(s, ",\"dry\":{:?}}}", if g.melt_in(i).is_some() { "Set solid. Safe to cut" } else { "Empty. Safe to cut" }) };
                }
                // what the magnets make of it
                s.pop();
                if p.role == ships::Role::Magnet { let _ = write!(s, ",\"poles\":{}", if p.content <= 0.0 { 0 } else if g.shielded(i) { 4 } else if g.closed(i) { 1 } else if g.blocked(i) { 2 } else if g.hung(i) { 5 } else { 3 }); if let Some((k, f)) = g.sends(i) { fated(g, s, k, f); } }
                else if let Some(h) = g.held(p.body) { let _ = write!(s, ",\"held\":{:?},\"seat\":{}", g.magnet_name(h.magnet), h.seat); pulled(g, s, i); }
                else { pulled(g, s, i); }
                s.push('}');
            }
            Hit::Bay(k) => { let _ = write!(s, ",\"aim\":{{\"kind\":\"bay\",\"bay\":{k}}}"); }
            _ => {}
        }
        let _ = write!(s, ",\"prog\":{prog:.3},\"aimAt\":[{:.3},{:.3},{:.3},{:.3}]", g.aim.p.x, g.aim.p.y, g.aim.p.z, g.aim.t);
        vec3(s, "aimN", g.aim.n);
        // anything on the blade's line that would bite back
        let risk = g.marked.iter().filter(|&&k| g.joints[k].alive).map(|&k| { let j = &g.joints[k]; let coil = g.charge(j.a).max(g.charge(j.b)) > 0.05; match j.line { ships::Line::Power if g.powered(j.a) && g.powered(j.b) => 2, _ if g.wet_seam(k) => if [j.a, j.b].iter().any(|&i| g.parts[i].role == ships::Role::Vessel && g.liquid(i) > 0.3) { 12 } else { 13 }, _ if coil => 3, ships::Line::Fuel if g.volatile(j.a) || g.volatile(j.b) => 1, ships::Line::Cold if g.cold_before(k).is_some() => 4, _ => match g.cage_risk(k) { 0 => 0, n => n as u8 + 5 } } }).max().unwrap_or(0);
        // a charge the next shot would heat comes before everything else
        let risk = match g.hot_charge { Some(i) => if g.parts[i].alive && g.parts[i].open > 0.5 { 6 } else { 5 }, None => risk };
        // a seam or a plate that holds a machine still running
        let split = || g.aim.part.filter(|_| g.marked.is_empty() && matches!(g.aim.hit, Hit::Part(_))).filter(|&i| g.split_at(i, g.aim.n, g.aim.p).is_some()).and_then(|i| g.carries(i)).map(|m| (7, format!("This plate carries a live handle. {}", g.standing(m))));
        let live = g.marked.iter().find(|&&k| { let j = &g.joints[k]; risk == 2 && j.line == ships::Line::Power && g.powered(j.a) && g.powered(j.b) }).map_or(String::new(), |&k| format!("Live power on this line. Open the {}", g.fuse(k)));
        let (risk, why) = match g.machine_risk(&g.marked).or_else(split) { Some((r, w)) => (r, ships::avalanche::how_long(g, w)), None => (risk, match risk { 9 => "This cage is turning. Brake it, then pin it", 10 => "This cage is not pinned. It will kick", 11 => "This holds the lock pin. Take the bobbins off first", 12 => "Full of liquid metal. Shoot its side to drain it", 13 => "Casting still liquid inside. Leave it to set", 2 if g.loose_cage() => "Live power. Leave it until the cages are pinned", 2 if !g.hinges.is_empty() => &live, _ => "" }.to_string()) };
        let kpa = g.marked.iter().filter(|&&k| g.joints[k].alive && g.joints[k].seal).flat_map(|&k| [g.joints[k].a, g.joints[k].b]).filter_map(|i| g.rooms.get(g.parts[i].rooms[0] as usize)).map(|r| r.p * systems::KPA).fold(0.0f32, f32::max);
        let _ = write!(s, ",\"blade\":{{\"half\":{:.2},\"turned\":{},\"seams\":{},\"risk\":{risk},\"kpa\":{kpa:.0},\"load\":{:.2},\"spring\":{}{}}}", g.blade(), g.turned, g.marked.len(), 1.0 - g.reload / sim::RELOAD[sv.up[0] as usize], g.springing(), if risk == 4 { g.marked.iter().find_map(|&k| g.cold_seam(k)).map_or(String::new(), |n| format!(",\"wet\":{n:?}")) } else { String::new() });
        if !why.is_empty() { s.pop(); let _ = write!(s, ",\"why\":{why:?}}}"); }
        // where the blade has closed on a seam, and how many shots that seam still needs
        if let Some((k, c, w)) = g.focus { s.pop(); let (a, b) = (g.seam_at(k, c - w), g.seam_at(k, c + w)); let _ = write!(s, ",\"on\":[{:.3},{:.3},{:.3},{:.3},{:.3},{:.3}],\"kind\":{},\"shots\":{}}}", a.x, a.y, a.z, b.x, b.y, b.z, g.joints[k].kind as i32, g.joints[k].shots(g.blade())); }
        if let Some(w) = &g.shown {
            let _ = write!(s, ",\"bounce\":{{\"word\":{:?},\"bad\":{},\"paths\":[", w.word, w.bad);
            for (i, b) in w.paths.iter().enumerate() { if i > 0 { s.push(','); } let _ = write!(s, "{{\"bad\":{}", b.bad); list(s, "path", b.path.iter().copied()); list(s, "land", b.land.iter().copied()); s.push('}'); }
            s.push(']'); list(s, "crack", w.cracks.iter().copied()); s.push('}');
        }
        let _ = write!(s, ",\"shot\":{},\"shotOn\":{}", g.shot.n, g.shot.on);
        if g.shot.age < 0.1 { list(s, "line", g.shot.line.iter().copied()); }
        if let Some((i, l, d)) = g.grab { vec3(s, "grab", g.end_pos(End::Part(i, l))); let _ = write!(s, ",\"reach\":{d:.2}"); }
        if let Some(e) = g.pending { vec3(s, "from", g.end_pos(e)); }
        // the bay that pays for the piece in hand
        if let Some(i) = match g.pending { Some(crate::sim::End::Part(i, _)) => Some(i), _ => g.grab.map(|x| x.0) } {
            // on a giant most big sections are mixed, so the bay that pays most for one is the one to send it to
            let (b, k) = (g.parts[i].body, if g.big { g.best_bay(i) } else { g.parts[i].bay as usize });
            let w = [0, 1, 2].map(|k| g.worth(b, k));
            let _ = write!(s, ",\"want\":{k},\"mixed\":{},\"pays\":[{:.0},{:.0},{:.0}],\"whole\":{:.0}", !g.big && !g.bodies[b].fixed && g.mixed(b, k), w[0].0, w[1].0, w[2].0, w[0].0 + w[0].1);
        }
        s.push_str(",\"lines\":[");
        for (i, t) in g.tethers.iter().enumerate() { let (a, b) = (g.end_pos(t.a), g.end_pos(t.b)); let w = g.bend(a + (b - a).limit(4.0)); let _ = write!(s, "{}[{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{},{:.2},{:.2},{:.2}]", if i > 0 { "," } else { "" }, a.x, a.y, a.z, b.x, b.y, b.z, (t.detour > 0.0) as i32, w.x, w.y, w.z); }
        s.push(']');
        if let Some((_, u)) = g.usable() { let _ = write!(s, ",\"use\":{u:?}"); }
    }
    if g.phase == Phase::Play { let p = &g.pull; let _ = write!(s, ",\"pull\":[{},{:.3},{}]", p.bay, p.level, p.warn > 0.0); }
    s.push_str(",\"intake\":[");
    for (i, n) in g.intake.iter().enumerate() { let _ = write!(s, "{}[{},{:.3}]", if i > 0 { "," } else { "" }, n.bay, n.t / n.dur); }
    let _ = write!(s, "],\"dirty\":{:?},\"ev\":[", g.dirty);
    for (i, e) in g.ev.iter().enumerate() { let _ = write!(s, "{}[{:?},{:.2},{:.2},{:.2},{:.2},{}]", if i > 0 { "," } else { "" }, e.name, e.p.x, e.p.y, e.p.z, e.m, e.k); }
    s.push_str("],\"msgs\":[");
    for (i, (m, k)) in g.msgs.iter().enumerate() { let _ = write!(s, "{}[{m:?},{k}]", if i > 0 { "," } else { "" }); }
    let _ = write!(s, "],\"save\":\"{}\",\"saveExt\":\"{}\",\"saveCaps\":\"{}\"}}", save_text(g), save_ext(g), save_caps(g));
    g.ev.clear();
    g.msgs.clear();
    g.dirty.clear();
}
/// For the browser tests and photo views: put the player somewhere, looking somewhere.
#[no_mangle] pub extern "C" fn debug_view(x: f32, y: f32, z: f32, tx: f32, ty: f32, tz: f32) {
    with(|a| { let g = &mut a.g; g.eye = math::v(x, y, z); g.vel = math::ZERO; g.view = math::QI; let d = (math::v(tx, ty, tz) - g.eye).norm(); g.look(d.x.atan2(-d.z), -d.y.asin()); })
}
/// Put the body of the `k`th part named in the ship list somewhere, moving, as if thrown at bay `bay`.
#[no_mangle] pub extern "C" fn debug_throw(k: usize, x: f32, y: f32, z: f32, vx: f32, vy: f32, vz: f32, bay: usize) {
    with(|a| if let Some(b) = a.g.parts.get(k).map(|p| p.body) { let o = &mut a.g.bodies[b]; o.pos = math::v(x, y, z); o.vel = math::v(vx, vy, vz); o.sent = Some(bay); })
}
#[no_mangle] pub extern "C" fn debug_cut(k: usize) { with(|a| if k < a.g.joints.len() && a.g.joints[k].alive { a.g.cut_joint(k) }) }

/// Static facts the menus need: ships and prices.
#[no_mangle] pub extern "C" fn info() {
    with(|a| {
        a.json.clear();
        let s = &mut a.json;
        s.push_str("{\"ships\":[");
        for (i, x) in SHIPS.iter().chain(CAPITALS).enumerate() {
            let _ = write!(s, "{}{{\"name\":{:?},\"kind\":{:?},\"blurb\":{:?},\"warn\":{:?},\"worth\":{},\"par\":{},\"opens\":{}}}", if i > 0 { "," } else { "" }, x.name, x.kind, x.blurb, x.warn, x.worth, x.par, if i >= SHIPS.len() { 0 } else { sim::opens(i).unwrap_or(0) });
        }
        let _ = write!(s, "],\"order\":{ORDER:?},\"capital\":{:?},\"opensCapital\":{},\"costs\":{COSTS:?}}}", (SHIPS.len()..SHIPS.len() + CAPITALS.len()).collect::<Vec<_>>(), sim::OPENS_CAPITALS);
    })
}
