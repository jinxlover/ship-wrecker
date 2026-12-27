//! Native timing of a step, a frame export and the light volume for each ship, and of a made-up hull of 5,000 parts.
use ship_wrecker::{light::*, math::*, render::*, ships::*, sim::*};
use std::time::Instant;
/// Rows of plain rooms, ten wide, four high and twenty-five long: 50 by 13 by 125 m.
fn hull() -> Ship {
    let mut b = Builder::new(4);
    let (nx, ny, nz) = (10, 4, 25);
    let grey = c(0x8890a0);
    let mut floor = vec![];
    for z in 0..nz { if z % 5 == 0 { b.section(["one", "two", "three", "four", "five"][z / 5]); } for y in 0..ny { for x in 0..nx {
        let p = v((x as f32 - 4.5) * 5.0, y as f32 * 3.2 - 6.0, (z as f32 - 12.0) * 5.0);
        let f = b.bx("Deck", Style::Deck, Bay::Press, Mat::Steel, grey, p, v(2.48, 0.08, 2.48));
        let w = b.bx("Wall", Style::Bulkhead, Bay::Press, Mat::Paint, grey, p + v(-2.4, 1.6, 0.0), v(0.08, 1.52, 2.4));
        let e = b.bx("Wall", Style::Bulkhead, Bay::Press, Mat::Paint, grey, p + v(0.4, 1.6, -2.4), v(1.4, 1.52, 0.08));
        let k = b.crate_("Crate", grey, p + v(1.0, 0.58, 0.8), v(0.5, 0.5, 0.5));
        let r = b.rod("Pipe", Style::Pipe, Bay::Workshop, Mat::Steel, grey, p + v(-2.26, 2.4, -2.0), p + v(-2.26, 2.4, 2.0), 0.06, 0.06);
        b.join(w, f, p + v(-2.0, 0.3, 0.0)); b.join(e, f, p + v(0.4, 0.3, -2.0)); b.join(k, f, p + v(1.0, 0.1, 1.5)); b.join_as(r, w, p + v(-2.0, 2.4, 0.0), Kind::Collar, Line::None);
        if x > 0 { b.join(f, floor[floor.len() - 1], p + v(-2.5, 0.5, 0.0)); }
        if z > 0 { b.join(f, floor[floor.len() - nx * ny], p + v(0.0, 0.5, -2.5)); }
        if y > 0 { let q: usize = floor[floor.len() - nx]; b.join(f, q + 1, p + v(-2.0, -0.4, 0.0)); }
        floor.push(f);
    } } }
    b.parts[floor[5]].anchor = true;
    b.finish(4, v(0.0, 0.0, 90.0))
}
fn giant() {
    let t = Instant::now(); let mut s = hull(); ship_wrecker::weld::fit(&mut s); let tb = t.elapsed();
    let mut g = Game::new();
    g.save.ext.open = !0; g.start(VIGIL); g.big = true;
    let t = Instant::now(); g.take_ship(4, s); let tl = t.elapsed();
    println!("made-up hull: {} parts, {} seams, laid in {tb:?}, loaded in {tl:?}", g.parts.len(), g.joints.iter().filter(|j| j.alive).count());
    g.eye = v(0.0, 2.0, 10.0);
    // free thirty things around the player, then keep flying, looking and shooting among them
    let mut r = Rng(5);
    let mut worst = std::time::Duration::ZERO;
    while g.grid.loose.len() < 30 { let l = g.seams_near(g.eye, 14.0); let k = l[(r.f() * l.len() as f32) as usize % l.len()]; let t = Instant::now(); g.cut_joint(k); worst = worst.max(t.elapsed()); }
    let mut f = Frame::default();
    let (t, mut top) = (Instant::now(), std::time::Duration::ZERO);
    for n in 0..1200 { g.look(0.03, 0.004 * ((n / 60 % 2) as f32 - 0.5)); g.key((n / 120) % 4, n % 120 < 60); g.input.laser = true; g.suit = 100.0; let t = Instant::now(); g.step(); top = top.max(t.elapsed()); }
    let ts = t.elapsed() / 1200;
    let t = Instant::now(); for _ in 0..60 { f.draw(&g); } let tf = t.elapsed() / 60;
    println!("  {} loose: step {ts:?} (longest {top:?}), one cut at most {worst:?}, frame {tf:?}", g.grid.loose.len());
}
fn main() {
    giant();
    if std::env::args().any(|a| a == "giant") { return; }
    for s in 0..SHIPS.len() {
        let mut g = Game::new();
        g.save.ext.open = (1 << SHIPS.len()) - 1;
        g.start(s);
        let mut vol = Volume::default();
        let t = Instant::now(); vol.reset(&g); let tv = t.elapsed();
        let mut f = Frame::default();
        let t = Instant::now(); for _ in 0..600 { g.step(); } let ts = t.elapsed() / 600;
        let t = Instant::now(); for _ in 0..100 { f.draw(&g); } let tf = t.elapsed() / 100;
        for r in &mut g.rooms { r.p = 0.0; } for p in &mut g.parts { p.on = false; if p.role != Role::Magnet { p.content = 0.0; } } g.nets();
        while let Some(k) = (0..g.joints.len()).find(|&k| g.joints[k].alive) { g.cut_joint(k); }
        let t = Instant::now(); for _ in 0..300 { g.step(); g.core = 0.0; } let tl = t.elapsed() / 300;
        println!("{}: step {ts:?}, all loose {tl:?}, frame {tf:?}, light {tv:?} for {:?} cells of {:.2} m", SHIPS[s].name, vol.dim, vol.cell);
    }
}
