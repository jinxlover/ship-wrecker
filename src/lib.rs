//! Ship Wrecker: everything the browser page calls.
pub mod burner;
pub mod light;
pub mod math;
pub mod melt;
pub mod render;
pub mod shape;
pub mod ships;
pub mod sim;
pub mod systems;

use ships::SHIPS;
use sim::*;
use std::cell::RefCell;
use std::fmt::Write;

struct App { g: Game, f: render::Frame, vol: light::Volume, cam: [f32; 16], json: String, inbuf: Vec<u8> }
thread_local!(static APP: RefCell<Option<App>> = const { RefCell::new(None) });
fn with<R>(f: impl FnOnce(&mut App) -> R) -> R { APP.with(|a| f(a.borrow_mut().as_mut().expect("init first"))) }

#[no_mangle] pub extern "C" fn init() {
    let app = App { g: Game::new(), f: Default::default(), vol: Default::default(), cam: [0.0; 16], json: String::new(), inbuf: vec![0; 256] };
    APP.with(|a| *a.borrow_mut() = Some(app));
}
#[no_mangle] pub extern "C" fn in_ptr() -> *const u8 { with(|a| a.inbuf.as_ptr()) }
#[no_mangle] pub extern "C" fn load_save(n: usize) {
    with(|a| { let s = String::from_utf8_lossy(&a.inbuf[..n.min(256)]).to_string(); apply_save(&mut a.g, &s); })
}
#[no_mangle] pub extern "C" fn load_ext(n: usize) {
    with(|a| { let s = String::from_utf8_lossy(&a.inbuf[..n.min(256)]).to_string(); apply_ext(&mut a.g, &s); })
}
/// Later additions, under their own key: version, shifts, marks earned, five work order marks, hints seen, five best scores, which ships are open. Then, for the sixth ship: order marks, score, best salvage.
pub fn apply_ext(g: &mut Game, s: &str) {
    let n: Vec<u32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    if n.len() < 9 || n[0] < 1 { return; }
    g.save.ext = Ext { shifts: n[1], earned: n[2], orders: [3, 4, 5, 6, 7, 15, 18].map(|i| (n.get(i).copied().unwrap_or(0) & 7) as u8), taught: (n[8] & 255) as u8, score: [9, 10, 11, 12, 13, 16, 19].map(|i| n.get(i).copied().unwrap_or(0).min(1000) as u16), open: n.get(14).map_or(g.save.ext.open, |&o| (o & 127) as u8) };
    g.save.best[5] = n.get(17).copied().unwrap_or(0).min(100) as u8;
    // a score from before the sixth ship was built still opens it
    if g.save.ext.score[4] as u32 >= OPENS[4] { g.save.ext.open |= 32; }
    g.save.best[6] = n.get(20).copied().unwrap_or(0).min(100) as u8;
    if g.save.ext.score[5] as u32 >= OPENS[5] { g.save.ext.open |= 64; }
}
pub fn save_ext(g: &Game) -> String { let e = &g.save.ext; let mut s = format!("1,{},{},{},{},{},{},{},{}", e.shifts, e.earned, e.orders[0], e.orders[1], e.orders[2], e.orders[3], e.orders[4], e.taught); for x in &e.score[..5] { let _ = write!(s, ",{x}"); } let _ = write!(s, ",{}", e.open);
    // the sixth ship's order marks, score and best salvage, only once there is something to write
    // and the seventh's after them
    let seven = e.orders[6] as u16 + e.score[6] + g.save.best[6] as u16 > 0;
    if seven || e.orders[5] as u16 + e.score[5] + g.save.best[5] as u16 > 0 { let _ = write!(s, ",{},{},{}", e.orders[5], e.score[5], g.save.best[5]); }
    if seven { let _ = write!(s, ",{},{},{}", e.orders[6], e.score[6], g.save.best[6]); } s }
pub fn save_text(g: &Game) -> String { let mut s = g.save.money.to_string(); for x in g.save.up.iter().chain(&g.save.best[..5]) { let _ = write!(s, ",{x}"); } s }
/// Save format: money, six upgrade levels, best salvage percentages of the first five ships, comma separated. Never changed, so old and new builds share it.
pub fn apply_save(g: &mut Game, s: &str) {
    let n: Vec<u32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    if n.len() != 12 { return; }
    g.save.money = n[0].min(9_999_999);
    for i in 0..6 { g.save.up[i] = n[1 + i].min(4) as u8; }
    for i in 0..5 { g.save.best[i] = n[7 + i].min(100) as u8; }
    // ships used to open at half of the one before; a save from then keeps them. `apply_ext` runs next and has the last word.
    g.save.ext.open = (0..4).filter(|&i| g.save.best[i] >= 50).fold(0, |a, i| a | 2 << i);
}
#[no_mangle] pub extern "C" fn key(k: u32, down: u32) { with(|a| a.g.key(k, down != 0)) }
#[no_mangle] pub extern "C" fn release_all() { with(|a| a.g.input = Input::default()) }
#[no_mangle] pub extern "C" fn look(dx: f32, dy: f32) {
    with(|a| if a.g.phase == Phase::Play { a.g.look(dx, dy); })
}
#[no_mangle] pub extern "C" fn wheel(d: f32) { with(|a| if let Some(g) = &mut a.g.grab { g.2 = (g.2 + d).clamp(2.5, 18.0); }) }
#[no_mangle] pub extern "C" fn start(i: usize) { with(|a| a.g.start(i)) }
#[no_mangle] pub extern "C" fn menu(i: usize) { with(|a| a.g.menu(i)) }
#[no_mangle] pub extern "C" fn finish() { with(|a| a.g.finish("")) }
#[no_mangle] pub extern "C" fn buy(i: usize) -> u32 { with(|a| a.g.buy(i) as u32) }
#[no_mangle] pub extern "C" fn ents_ptr() -> *const f32 { with(|a| a.f.ents.as_ptr()) }
#[no_mangle] pub extern "C" fn ents_len() -> usize { with(|a| a.f.ents.len()) }
#[no_mangle] pub extern "C" fn cuts_ptr() -> *const f32 { with(|a| a.f.cuts.as_ptr()) }
#[no_mangle] pub extern "C" fn lamps_ptr() -> *const f32 { with(|a| a.f.lamps.as_ptr()) }
#[no_mangle] pub extern "C" fn lamps_len() -> usize { with(|a| a.f.lamps.len()) }
#[no_mangle] pub extern "C" fn vol_ptr(k: usize) -> *const u8 { with(|a| if k == 0 { a.vol.a.as_ptr() } else { a.vol.b.as_ptr() }) }
#[no_mangle] pub extern "C" fn vol_version() -> u32 { with(|a| a.vol.version) }
#[no_mangle] pub extern "C" fn cam_ptr() -> *const f32 { with(|a| a.cam.as_ptr()) }
#[no_mangle] pub extern "C" fn json_ptr() -> *const u8 { with(|a| a.json.as_ptr()) }
#[no_mangle] pub extern "C" fn json_len() -> usize { with(|a| a.json.len()) }
#[no_mangle] pub extern "C" fn tick(dt: f32, paused: u32) {
    with(|a| {
        if paused == 0 { a.g.tick(dt); }
        a.vol.tick(&a.g, 1);
        a.f.draw(&a.g);
        let g = &mut a.g;
        a.cam = if g.phase == Phase::Menu {
            // the smelter shows its furnaces and its funnel from the other side
            let t = g.time * 0.05 + if g.which == 6 { 4.1 } else { 0.85 };
            // a ship on its engines is as tall as others are long
            let d = 7.0 + (g.bays[2].pos.z - 23.0).max(if g.upright { g.bodies[0].radius * 0.95 } else { 0.0 }) * 1.5;
            let e = math::v(t.sin() * d, d * (0.2 + 0.06 * (g.time * 0.07).sin()), t.cos() * d);
            // and its furnace, not its middle, is what to look at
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
        a.g.dirty.clear();
        let (g, s) = (&a.g, &mut a.json);
        s.clear();
        s.push_str("{\"parts\":[");
        for i in 0..g.parts.len() { if i > 0 { s.push(','); } part(g, i, s); }
        s.push_str("],\"joints\":[");
        for (i, j) in g.joints.iter().enumerate() { let _ = write!(s, "{}[{},{},{},{:.3},{:.3},{:.3}]", if i > 0 { "," } else { "" }, j.kind as i32, j.line as i32, j.seal as i32, j.half.x, j.half.y, j.half.z); }
        let v = &a.vol;
        let _ = write!(s, "],\"vol\":{{\"dim\":{:?},\"lo\":[{},{},{}],\"cell\":{}}}", v.dim, v.lo.x, v.lo.y, v.lo.z, v.cell);
        let _ = write!(s, ",\"radius\":{:.2},\"bays\":[", g.bodies[0].radius);
        for (i, b) in g.bays.iter().enumerate() { let _ = write!(s, "{}[{:.3},{:.3},{:.3},{},{},{}]", if i > 0 { "," } else { "" }, b.pos.x, b.pos.y, b.pos.z, b.dir.x, b.dir.y, b.dir.z); }
        s.push(']');
        list(s, "yard", g.yard.iter().flat_map(|&(c, h)| [c, h]));
        s.push('}');
    })
}
/// The shape of one part, after a cut has changed it.
#[no_mangle] pub extern "C" fn part_json(i: usize) { with(|a| { a.json.clear(); if i < a.g.parts.len() { part(&a.g, i, &mut a.json); } else { a.json.push_str("null"); } }) }
fn part(g: &Game, i: usize, s: &mut String) {
    let p = &g.parts[i];
    let _ = write!(s, "{{\"name\":{:?},\"label\":{:?},\"style\":{},\"mat\":{},\"role\":{},\"bay\":{},\"src\":{},\"burnt\":{},\"tint\":[{:.4},{:.4},{:.4}],\"load\":{},\"half\":[{:.3},{:.3},{:.3}],\"tex\":[{:.3},{:.3},{:.3}],\"param\":[{},{},{},{}],\"pos\":[{:.3},{:.3},{:.3}],\"rot\":[{:.5},{:.5},{:.5},{:.5}],\"prims\":[",
        p.name, p.label, p.style as i32, p.mat as i32, p.role as i32, p.bay as i32, p.src, p.burnt.iter().enumerate().fold(0, |a, (k, &b)| a | ((b as u32) << k)), p.tint.x, p.tint.y, p.tint.z, p.load, p.half.x, p.half.y, p.half.z, p.tex.x, p.tex.y, p.tex.z, p.param[0], p.param[1], p.param[2], p.param[3],
        p.pos.x, p.pos.y, p.pos.z, p.rot.x, p.rot.y, p.rot.z, p.rot.w);
    for (k, q) in p.prims.iter().enumerate() {
        let (f, e) = match q.form { shape::Form::Box => (0, [0.0; 4]), shape::Form::Plate(e) => (1, e), shape::Form::Cone(a, b) => (2, [a, b, 0.0, 0.0]), shape::Form::Ball => (3, [0.0; 4]) };
        let _ = write!(s, "{}[{f},{:.4},{:.4},{:.4},{:.5},{:.5},{:.5},{:.5},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4}", if k > 0 { "," } else { "" }, q.pos.x, q.pos.y, q.pos.z, q.rot.x, q.rot.y, q.rot.z, q.rot.w, q.half.x, q.half.y, q.half.z, e[0], e[1], e[2], e[3]);
        for c in q.clips() { let _ = write!(s, ",{:.5},{:.5},{:.4}", c[0], c[1], c[2]); }
        s.push(']');
    }
    s.push_str("],\"holes\":[");
    for (k, h) in p.holes.iter().enumerate() { let _ = write!(s, "{}[{:.3},{:.3},{:.3},{:.3},{:.3},{:.3}]", if k > 0 { "," } else { "" }, h[0].x, h[0].y, h[0].z, h[1].x, h[1].y, h[1].z); }
    s.push_str("]}");
}

fn list(s: &mut String, name: &str, it: impl Iterator<Item = math::V3>) {
    let _ = write!(s, ",\"{name}\":[");
    for (i, p) in it.enumerate() { let _ = write!(s, "{}[{:.2},{:.2},{:.2}]", if i > 0 { "," } else { "" }, p.x, p.y, p.z); }
    s.push(']');
}
fn vec3(s: &mut String, name: &str, p: math::V3) { let _ = write!(s, ",\"{name}\":[{:.3},{:.3},{:.3}]", p.x, p.y, p.z); }
fn state(g: &mut Game, s: &mut String) {
    let sv = &g.save;
    let play = g.phase == Phase::Play;
    let _ = write!(s, "{{\"phase\":{},\"ship\":{},\"time\":{:.3},\"money\":{},\"up\":{:?},\"best\":{:?},\"open\":{:?},\"suit\":{:.1},\"pct\":{}",
        g.phase as i32, g.which, g.time, sv.money, sv.up, sv.best, [0, 1, 2, 3, 4, 5, 6].map(|i| g.unlocked(i)), g.suit, g.pct());
    let _ = write!(s, ",\"paid\":{},\"lost\":{},\"total\":{},\"fee\":{},\"old\":{},\"towed\":{:?},\"tut\":{},\"tethers\":[{},{}],\"pending\":{},\"scan\":{},\"left\":{}",
        g.paid.round() as u32, g.lost.round() as u32, g.total.round() as u32, g.fee, g.old_open, g.towed, g.tut, g.tethers.len(), g.tether_max(), g.pending.is_some(), g.scan, g.parts.iter().filter(|p| p.alive).count());
    let _ = write!(s, ",\"has\":{:?},\"core\":{:.3},\"loose\":{},\"soak\":{:.1},\"arc\":{},\"charge\":{},\"laser\":{},\"tool\":{:.3},\"speed\":{:.2},\"brake\":{},\"purge\":{},\"drain\":{:.2},\"changed\":{},\"ext\":{{\"shifts\":{},\"earned\":{},\"orders\":{:?},\"taught\":{}}}",
        g.has, g.core, g.core_loose, g.soak, play && g.arcing(), play && g.charging(), g.reload > 0.0 && play, g.tool, g.vel.len(), g.input.brake, g.purge > 0.0, (0..g.parts.len()).filter(|&i| !g.powered(i)).map(|i| g.charge(i)).fold(0.0, f32::max), g.changed, sv.ext.shifts, sv.ext.earned, sv.ext.orders, sv.ext.taught);
    let sc = g.score();
    let _ = write!(s, ",\"score\":{:?},\"scores\":{:?},\"oldScore\":{},\"clock\":{:.1},\"par\":{},\"safety\":{},\"slips\":[", sc, sv.ext.score, g.old_score, g.clock, ships::SHIPS[g.which].par, g.safety());
    for (i, x) in g.slips.iter().enumerate() { let _ = write!(s, "{}[{:?},{},{}]", if i > 0 { "," } else { "" }, x.name, x.count, x.cost); }
    s.push(']');
    let fuel = g.parts.iter().filter(|p| p.alive && p.role == ships::Role::FuelLine).map(|p| p.content).fold(0.0, f32::max);
    let open = g.parts.iter().enumerate().filter(|(i, p)| p.alive && p.role == ships::Role::FuelValve && p.on && g.fed[*i]).count();
    let live = g.parts.iter().enumerate().any(|(i, p)| p.alive && g.powered(i) && matches!(p.role, ships::Role::Coil | ships::Role::Wire));
    if let Some(f) = g.fires.first() { if let Some(n) = g.stop_fire(f.part) { let _ = write!(s, ",\"stop\":{:?}", format!("Fire on the {}. {n}", g.parts[f.part].name.to_lowercase())); } }
    let full = g.full_pipes();
    if open == 0 && !full.is_empty() { let _ = write!(s, ",\"wet\":{:?}", full.join(", ")); }
    // with two circuits, say which one is still live
    let on: Vec<&str> = g.parts.iter().enumerate().filter(|(i, p)| p.alive && p.role == ships::Role::Breaker && g.powered(*i)).map(|(_, p)| p.name).collect();
    if on.len() == 1 { if let Some(n) = on[0].strip_suffix(" breaker") { let _ = write!(s, ",\"liveOf\":{n:?}"); } }
    let _ = write!(s, ",\"fuel\":[{open},{fuel:.2}],\"live\":{live},\"atmos\":{:.3},\"here\":{}", g.atmos(), g.room_at(g.eye).map_or(-1, |r| r as i32));
    s.push_str(",\"rooms\":[");
    for (i, r) in g.rooms.iter().enumerate() { let _ = write!(s, "{}[{:?},{:.3},{:.1},{}]", if i > 0 { "," } else { "" }, r.name, r.p, r.vol(), g.venting[i]); }
    s.push(']');
    if let Some(p) = g.procedure() { let _ = write!(s, ",\"steps\":{p:?}"); }
    s.push_str(",\"jobs\":[");
    for (i, j) in ships::JOBS[g.which].iter().enumerate() { let _ = write!(s, "{}[{:?},{},{},{}]", if i > 0 { "," } else { "" }, j.text, g.jobs[i], j.need, j.pay); }
    s.push(']');
    list(s, "bays", g.bays.iter().map(|b| b.pos + math::v(0.0, 7.4, 0.0)));
    list(s, "fires", g.fires.iter().map(|f| g.fire_pos(f)));
    list(s, "sparks", g.arcs.iter().map(|a| g.world(a.part, a.at)));
    if play {
        list(s, "coils", g.parts.iter().enumerate().filter(|(i, p)| p.alive && p.role == ships::Role::Coil && g.powered(*i)).map(|(i, _)| g.ppos(i)));
        if let Some(i) = (0..g.parts.len()).find(|&i| g.parts[i].alive && g.parts[i].role == ships::Role::Ember) { vec3(s, "ember", g.ppos(i)); }
        s.push_str(",\"leaks\":[");
        let mut n = 0;
        for l in &g.leaks { let r = &g.rooms[l.room as usize]; let o = if l.to == ships::NOROOM { 0.0 } else { g.rooms[l.to as usize].p }; let f = (r.p - o).abs() * l.area.min(2.0); if f > 0.002 { let d = (l.pos - r.mid()).norm(); let _ = write!(s, "{}[{:.2},{:.2},{:.2},{:.3},{:.2},{:.2},{:.2}]", if n > 0 { "," } else { "" }, l.pos.x, l.pos.y, l.pos.z, f, d.x, d.y, d.z); n += 1; } }
        s.push(']');
        vec3(s, "vel", g.vel);
        vec3(s, "push", g.pushing);
        let mut prog = 0.0;
        match g.aim.hit {
            Hit::Joint(k) if g.aim.t < 30.0 => {
                let j = &g.joints[k];
                                let line = match j.line { ships::Line::None => 0, ships::Line::Fuel => if [j.a, j.b].iter().any(|&i| g.volatile(i)) { 2 } else { 1 }, ships::Line::Power => if g.powered(j.a) && g.powered(j.b) { 4 } else { 3 }, ships::Line::Coolant => 5 };
                let coil = [j.a, j.b].iter().any(|&i| g.parts[i].role == ships::Role::Coil && g.charge(i) > 0.05);
                let mut kpa = -1.0f32;
                if j.seal { for i in [j.a, j.b] { let r = g.parts[i].rooms[0]; if r != ships::NOROOM { kpa = kpa.max(g.rooms[r as usize].p * systems::KPA); } } }
                let _ = write!(s, ",\"aim\":{{\"kind\":\"seam\",\"name\":{:?},\"far\":{},\"line\":{},\"kpa\":{:.0}}}", format!("{} / {}", g.parts[j.a].name, g.parts[j.b].name), g.aim.t > LASER_RANGE, if coil { 4 } else { line }, kpa);
            }
            Hit::Part(i) if g.aim.t < 40.0 => {
                let wet = g.liquid(i) > 0.3;
                let tap = if wet && g.parts[i].role == ships::Role::Vessel { let (t, ok) = g.outlook(i, g.aim.p, g.aim.n); format!(",\"tap\":{t:?},\"tapOk\":{ok}") } else if g.parts[i].role == ships::Role::Vessel { format!(",\"dry\":{:?}", if g.melt_in(i).is_some() { "Set solid. Safe to cut" } else { "Empty. Safe to cut" }) } else { format!(",\"soft\":{wet}") };
                let p = &g.parts[i];
                let loose = g.loose(i);
                let mixed = loose && g.parts.iter().any(|q| q.alive && q.body == p.body && q.bay != p.bay);
                if g.volatile(i) { prog = p.heat; }
                let mut kpa = -1.0f32;
                if Game::seals(p) && !loose { for r in p.rooms { if r != ships::NOROOM { kpa = kpa.max(g.rooms[r as usize].p * systems::KPA); } } }
                let _ = write!(s, ",\"aim\":{{\"kind\":\"part\",\"name\":{:?},\"bay\":{},\"value\":{},\"mass\":{},\"loose\":{loose},\"mixed\":{mixed},\"cut\":{},\"kpa\":{kpa:.0},\"fuel\":{},\"load\":{}{tap}{}}}",
                    if p.role == ships::Role::Vessel { format!("{} {}", p.name, p.label).trim_end().to_string() } else { p.name.to_string() }, p.bay as i32, p.value.round().max(1.0), if loose { g.bodies[p.body].mass } else { p.mass } as u32, g.split_at(i, g.aim.n, g.aim.p).is_some(), g.volatile(i), p.load, if g.volatile(i) { g.advice(i).map_or(String::new(), |n| format!(",\"note\":{n:?}")) } else { String::new() });
            }
            Hit::Bay(k) => { let _ = write!(s, ",\"aim\":{{\"kind\":\"bay\",\"bay\":{k}}}"); }
            _ => {}
        }
        let _ = write!(s, ",\"prog\":{prog:.3},\"aimAt\":[{:.3},{:.3},{:.3},{:.3}]", g.aim.p.x, g.aim.p.y, g.aim.p.z, g.aim.t);
        vec3(s, "aimN", g.aim.n);
        // anything on the blade's line that would bite back
        let risk = g.risk();
        let kpa = g.marked.iter().filter(|&&k| g.joints[k].alive && g.joints[k].seal).flat_map(|&k| [g.joints[k].a, g.joints[k].b]).filter_map(|i| g.rooms.get(g.parts[i].rooms[0] as usize)).map(|r| r.p * systems::KPA).fold(0.0f32, f32::max);
        let _ = write!(s, ",\"blade\":{{\"half\":{:.2},\"turned\":{},\"seams\":{},\"risk\":{risk},\"kpa\":{kpa:.0},\"load\":{:.2}}}", g.blade(), g.turned, g.marked.len(), 1.0 - g.reload / sim::RELOAD[sv.up[0] as usize]);
        let note = g.usable().and_then(|u| g.valve_cost(u.0)).or_else(|| if matches!(risk, 1 | 4 | 5) { g.culprit() } else { None });
        if let Some(n) = note { let _ = write!(s, ",\"note\":{n:?}"); }
        let _ = write!(s, ",\"shot\":{}", g.shot.n);
        if g.shot.age < 0.1 { list(s, "line", g.shot.line.iter().copied()); }
        if let Some((i, l, d)) = g.grab { vec3(s, "grab", g.end_pos(End::Part(i, l))); let _ = write!(s, ",\"reach\":{d:.2}"); }
        if let Some(e) = g.pending { vec3(s, "from", g.end_pos(e)); }
        s.push_str(",\"lines\":[");
        for (i, t) in g.tethers.iter().enumerate() { let (a, b) = (g.end_pos(t.a), g.end_pos(t.b)); let _ = write!(s, "{}[{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{}]", if i > 0 { "," } else { "" }, a.x, a.y, a.z, b.x, b.y, b.z, (t.detour > 0.0) as i32); }
        s.push(']');
        if let Some((_, u)) = g.usable() { let _ = write!(s, ",\"use\":{u:?}"); }
    }
    // streams: where from, which way, how long, how wide; hot: anything that glows with liquid metal; vats: what the display warns about
    s.push_str(",\"pours\":[");
    for (i, x) in g.streams.iter().enumerate() { let (o, d) = g.jet(x); let _ = write!(s, "{}[{:.2},{:.2},{:.2},{:.3},{:.3},{:.3},{:.2},{},{}]", if i > 0 { "," } else { "" }, o.x, o.y, o.z, d.x, d.y, d.z, x.len, x.flood as i32, x.id); }
    s.push_str("],\"hot\":[");
    let mut n = 0;
    for m in &g.melts { let i = m.body(); if m.amount > 0.5 && m.set < 1.0 && g.parts[i].alive { let p = g.world(i, g.parts[i].prims[0].pos); let _ = write!(s, "{}[{:.2},{:.2},{:.2},{:.2},{}]", if n > 0 { "," } else { "" }, p.x, p.y, p.z, (1.0 - m.set) * (0.4 + 0.6 * m.amount / m.cap), (m.kind == melt::Hold::Vessel) as i32); n += 1; } }
    s.push_str("],\"vats\":[");
    n = 0;
    for (k, m) in g.melts.iter().enumerate() { if m.kind == melt::Hold::Vessel && m.liquid() > 0.0 && g.parts[m.part].alive { let _ = write!(s, "{}[{:?},{:.2},{},{}]", if n > 0 { "," } else { "" }, format!("{} {}", g.parts[m.part].name, g.parts[m.part].label).trim_end(), m.set, g.heated(k), g.taps(k)); n += 1; } }
    s.push_str("],\"flames\":[");
    n = 0;
    for i in 0..g.parts.len() { if g.flame(i) { let p = g.world(i, g.parts[i].prims[0].pos); let _ = write!(s, "{}[{:.2},{:.2},{:.2},{:.2},{i}]", if n > 0 { "," } else { "" }, p.x, p.y, p.z, g.parts[i].content); n += 1; } }
    s.push(']');
    s.push_str(",\"intake\":[");
    for (i, n) in g.intake.iter().enumerate() { let _ = write!(s, "{}[{},{:.3}]", if i > 0 { "," } else { "" }, n.bay, n.t / n.dur); }
    let _ = write!(s, "],\"dirty\":{:?},\"ev\":[", g.dirty);
    for (i, e) in g.ev.iter().enumerate() { let _ = write!(s, "{}[{:?},{:.2},{:.2},{:.2},{:.2},{}]", if i > 0 { "," } else { "" }, e.name, e.p.x, e.p.y, e.p.z, e.m, e.k); }
    s.push_str("],\"msgs\":[");
    for (i, (m, k)) in g.msgs.iter().enumerate() { let _ = write!(s, "{}[{m:?},{k}]", if i > 0 { "," } else { "" }); }
    let _ = write!(s, "],\"save\":\"{}\",\"saveExt\":\"{}\"}}", save_text(g), save_ext(g));
    g.ev.clear();
    g.msgs.clear();
    g.dirty.clear();
}
/// For the browser tests and photo views: put the player somewhere, looking somewhere.
#[no_mangle] pub extern "C" fn debug_view(x: f32, y: f32, z: f32, tx: f32, ty: f32, tz: f32) {
    with(|a| { let g = &mut a.g; g.eye = math::v(x, y, z); g.vel = math::ZERO; g.view = math::QI; let d = (math::v(tx, ty, tz) - g.eye).norm(); g.look(d.x.atan2(-d.z), -d.y.asin()); })
}
#[no_mangle] pub extern "C" fn debug_cut(k: usize) { with(|a| if k < a.g.joints.len() && a.g.joints[k].alive { a.g.cut_joint(k) }) }

/// Static facts the menus need: ships and prices.
#[no_mangle] pub extern "C" fn info() {
    with(|a| {
        a.json.clear();
        let s = &mut a.json;
        s.push_str("{\"ships\":[");
        for (i, x) in SHIPS.iter().enumerate() {
            let n = ships::build(i).parts.len();
            let _ = write!(s, "{}{{\"name\":{:?},\"kind\":{:?},\"blurb\":{:?},\"warn\":{:?},\"worth\":{},\"parts\":{n},\"par\":{},\"opens\":{}}}", if i > 0 { "," } else { "" }, x.name, x.kind, x.blurb, x.warn, x.worth, x.par, sim::OPENS.get(i).copied().unwrap_or(0));
        }
        let _ = write!(s, "],\"costs\":{COSTS:?}}}");
    })
}
