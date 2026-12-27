//! Native timing of a step, a frame export and the light volume for each ship.
use ship_wrecker::{light::*, render::*, ships::*, sim::*};
use std::time::Instant;
fn main() {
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
        let mut worst = std::time::Duration::ZERO;
        let t = Instant::now(); for _ in 0..300 { let u = Instant::now(); g.step(); g.core = 0.0; worst = worst.max(u.elapsed()); } let tl = t.elapsed() / 300;
        println!("{}: step {ts:?}, all loose {tl:?}, worst {worst:?}, frame {tf:?}, light {tv:?} for {:?} cells of {:.2} m", SHIPS[s].name, vol.dim, vol.cell);
    }
}
