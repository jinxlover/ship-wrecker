//! Ship Wrecker: everything the browser page calls.
pub mod math;
pub mod render;
pub mod ships;
pub mod sim;

use ships::SHIPS;
use sim::*;
use std::cell::RefCell;
use std::fmt::Write;

struct App { g: Game, lists: render::Lists, cam: [f32; 12], json: String, inbuf: Vec<u8> }
thread_local!(static APP: RefCell<Option<App>> = const { RefCell::new(None) });
fn with<R>(f: impl FnOnce(&mut App) -> R) -> R { APP.with(|a| f(a.borrow_mut().as_mut().expect("init first"))) }

#[no_mangle] pub extern "C" fn init() {
    let app = App { g: Game::new(), lists: Default::default(), cam: [0.0; 12], json: String::new(), inbuf: vec![0; 256] };
    APP.with(|a| *a.borrow_mut() = Some(app));
}
#[no_mangle] pub extern "C" fn in_ptr() -> *const u8 { with(|a| a.inbuf.as_ptr()) }
#[no_mangle] pub extern "C" fn load_save(n: usize) {
    with(|a| { let s = String::from_utf8_lossy(&a.inbuf[..n.min(256)]).to_string(); apply_save(&mut a.g, &s); })
}
/// Save format: money, six upgrade levels, five best scores, comma separated.
pub fn apply_save(g: &mut Game, s: &str) {
    let n: Vec<u32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    if n.len() != 12 { return; }
    g.save.money = n[0].min(9_999_999);
    for i in 0..6 { g.save.up[i] = n[1 + i].min(4) as u8; }
    for i in 0..5 { g.save.best[i] = n[7 + i].min(100) as u8; }
}
#[no_mangle] pub extern "C" fn key(k: u32, down: u32) {
    with(|a| {
        let d = down != 0;
        let i = &mut a.g.input;
        match k { 0 => i.f = d, 1 => i.b = d, 2 => i.l = d, 3 => i.r = d, 4 => i.up = d, 5 => i.down = d, 6 => i.brake = d, 16 => i.roll_l = d, 17 => i.roll_r = d, 7 => i.laser = d, 8 => i.grab = d, _ => {} }
        if !d || a.g.phase != Phase::Play { return; }
        match k { 10 => a.g.press_tether(), 11 => a.g.press_release(), 12 => a.g.press_push(), 13 => a.g.press_use(), 15 => a.g.scan = !a.g.scan, _ => {} }
    })
}
#[no_mangle] pub extern "C" fn release_all() { with(|a| a.g.input = Input::default()) }
#[no_mangle] pub extern "C" fn look(dx: f32, dy: f32) {
    with(|a| if a.g.phase == Phase::Play { a.g.look(dx, dy); })
}
#[no_mangle] pub extern "C" fn wheel(d: f32) { with(|a| if let Some(g) = &mut a.g.grab { g.2 = (g.2 + d).clamp(2.5, 18.0); }) }
#[no_mangle] pub extern "C" fn start(i: usize) { with(|a| a.g.start(i)) }
#[no_mangle] pub extern "C" fn menu(i: usize) { with(|a| a.g.menu(i)) }
#[no_mangle] pub extern "C" fn finish() { with(|a| a.g.finish("")) }
#[no_mangle] pub extern "C" fn buy(i: usize) -> u32 { with(|a| a.g.buy(i) as u32) }
#[no_mangle] pub extern "C" fn inst_ptr(i: usize) -> *const f32 { with(|a| a.lists[i].as_ptr()) }
#[no_mangle] pub extern "C" fn inst_len(i: usize) -> usize { with(|a| a.lists[i].len()) }
#[no_mangle] pub extern "C" fn cam_ptr() -> *const f32 { with(|a| a.cam.as_ptr()) }
#[no_mangle] pub extern "C" fn json_ptr() -> *const u8 { with(|a| a.json.as_ptr()) }
#[no_mangle] pub extern "C" fn json_len() -> usize { with(|a| a.json.len()) }
#[no_mangle] pub extern "C" fn tick(dt: f32, paused: u32) {
    with(|a| {
        if paused == 0 { a.g.tick(dt); }
        render::draw(&a.g, &mut a.lists);
        let g = &mut a.g;
        a.cam = if g.phase == Phase::Menu {
            let t = g.time * 0.12 + 0.7;
            let d = 11.0 + (g.bays[2].pos.z - 23.0) * 1.35;
            let e = math::v(t.sin() * d, d * 0.28, t.cos() * d);
            let f = (-e).norm();
            [e.x, e.y, e.z, f.x, f.y, f.z, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0]
        } else {
            let j = g.rng.dir() * (g.shake * g.shake * 0.05);
            let (f, u) = ((g.fwd() + j).norm(), g.up());
            [g.eye.x, g.eye.y, g.eye.z, f.x, f.y, f.z, g.hurt, g.shake, u.x, u.y, u.z, 0.0]
        };
        a.json.clear();
        state(g, &mut a.json);
    })
}

fn list(s: &mut String, name: &str, it: impl Iterator<Item = math::V3>) {
    let _ = write!(s, ",\"{name}\":[");
    for (i, p) in it.enumerate() { let _ = write!(s, "{}[{:.1},{:.1},{:.1}]", if i > 0 { "," } else { "" }, p.x, p.y, p.z); }
    s.push(']');
}
fn state(g: &mut Game, s: &mut String) {
    let sv = &g.save;
    let _ = write!(s, "{{\"phase\":{},\"ship\":{},\"money\":{},\"up\":{:?},\"best\":{:?},\"air\":{:.2},\"airMax\":{},\"suit\":{:.1},\"pct\":{}",
        g.phase as i32, g.which, sv.money, sv.up, sv.best, g.air, g.air_max(), g.suit, g.pct());
    let _ = write!(s, ",\"paid\":{},\"lost\":{},\"total\":{},\"fee\":{},\"old\":{},\"towed\":{:?},\"tut\":{},\"tethers\":[{},{}],\"pending\":{},\"scan\":{},\"grab\":{},\"left\":{}",
        g.paid.round() as u32, g.lost.round() as u32, g.total.round() as u32, g.fee, g.old_best, g.towed, g.tut, g.tethers.len(), g.tether_max(), g.pending.is_some(), g.scan, g.grab.is_some(), g.parts.iter().filter(|p| p.alive).count());
    let _ = write!(s, ",\"haz\":[{},{},{}],\"has\":{:?},\"core\":{:.3},\"loose\":{},\"arc\":{},\"laser\":{}", g.pressure, g.fuel, g.power, g.has, g.core, g.core_loose, g.arcing(), g.input.laser && g.phase == Phase::Play);
    s.push_str(",\"jobs\":[");
    for (i, j) in ships::JOBS[g.which].iter().enumerate() { let _ = write!(s, "{}[{:?},{},{},{}]", if i > 0 { "," } else { "" }, j.text, g.jobs[i], j.need, j.pay); }
    s.push(']');
    list(s, "bays", g.bays.iter().map(|b| b.pos + math::v(0.0, 7.0, 0.0)));
    list(s, "buoys", g.buoys.iter().map(|b| *b + math::v(0.0, 1.2, 0.0)));
    if g.phase == Phase::Play {
        let mut prog = 0.0;
        match g.aim.hit {
            Hit::Joint(k) if g.aim.t < 30.0 => {
                let j = &g.joints[k];
                prog = j.heat;
                let _ = write!(s, ",\"aim\":{{\"kind\":\"seam\",\"name\":{:?},\"far\":{}}}", format!("{} / {}", g.parts[j.a].name, g.parts[j.b].name), g.aim.t > LASER_RANGE);
            }
            Hit::Part(i) if g.aim.t < 40.0 => {
                let p = &g.parts[i];
                let loose = g.loose(i);
                let mixed = loose && g.parts.iter().any(|q| q.alive && q.body == p.body && q.bay != p.bay);
                if p.role == ships::Role::Fuel && g.fuel { prog = p.heat; }
                let _ = write!(s, ",\"aim\":{{\"kind\":\"part\",\"name\":{:?},\"bay\":{},\"value\":{},\"mass\":{},\"loose\":{loose},\"mixed\":{mixed},\"cut\":{}}}",
                    p.name, p.bay as i32, p.value.round().max(1.0), if loose { g.bodies[p.body].mass } else { p.mass } as u32, g.slice_axis(i, g.aim.n).is_some());
            }
            Hit::Bay(k) => { let _ = write!(s, ",\"aim\":{{\"kind\":\"bay\",\"bay\":{k}}}"); }
            _ => {}
        }
        if let Some(c) = g.active.and_then(|c| g.cuts.get(c)) { prog = c.done(); }
        let _ = write!(s, ",\"prog\":{prog:.3}");
        if let Some((_, u)) = g.usable() { let _ = write!(s, ",\"use\":{u:?}"); }
    }
    let _ = write!(s, ",\"ev\":{:?},\"msgs\":[", g.ev);
    for (i, (m, k)) in g.msgs.iter().enumerate() { let _ = write!(s, "{}[{m:?},{k}]", if i > 0 { "," } else { "" }); }
    let _ = write!(s, "],\"save\":\"{}", sv.money);
    for x in sv.up.iter().chain(sv.best.iter()) { let _ = write!(s, ",{x}"); }
    s.push_str("\"}");
    g.ev.clear();
    g.msgs.clear();
}

/// Static facts the menus need: ships and prices.
#[no_mangle] pub extern "C" fn info() {
    with(|a| {
        a.json.clear();
        let s = &mut a.json;
        s.push_str("{\"ships\":[");
        for (i, x) in SHIPS.iter().enumerate() {
            let n = ships::build(i).parts.len();
            let _ = write!(s, "{}{{\"name\":{:?},\"kind\":{:?},\"blurb\":{:?},\"warn\":{:?},\"worth\":{},\"parts\":{n}}}", if i > 0 { "," } else { "" }, x.name, x.kind, x.blurb, x.warn, x.worth);
        }
        let _ = write!(s, "],\"costs\":{COSTS:?}}}");
    })
}
