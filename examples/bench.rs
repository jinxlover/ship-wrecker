//! Native timing of a step, a frame export and the light volume for each ship.
use ship_wrecker::{light::*, render::*, ships::*, sim::*};
use std::time::Instant;
fn main() {
    for s in 0..6 {
        let mut g = Game::new();
        g.save.ext.open = 62;
        g.start(s);
        let mut vol = Volume::default();
        let t = Instant::now(); vol.reset(&g); let tv = t.elapsed();
        let mut f = Frame::default();
        let t = Instant::now(); for _ in 0..600 { g.step(); } let ts = t.elapsed() / 600;
        let t = Instant::now(); for _ in 0..100 { f.draw(&g); } let tf = t.elapsed() / 100;
        for r in &mut g.rooms { r.p = 0.0; } for p in &mut g.parts { p.on = false; p.content = 0.0; } g.nets();
        // the middle of a shift: every third clamp cut
        for k in (0..g.joints.len()).step_by(3) { if g.joints[k].alive { g.cut_joint(k); } }
        let t = Instant::now(); for _ in 0..300 { g.step(); g.core = 0.0; } let tm = t.elapsed() / 300;
        while let Some(k) = (0..g.joints.len()).find(|&k| g.joints[k].alive) { g.cut_joint(k); }
        let t = Instant::now(); for _ in 0..300 { g.step(); g.core = 0.0; } let tl = t.elapsed() / 300;
        println!("{}: step {ts:?}, a third cut {tm:?}, all loose {tl:?}, frame {tf:?}, light {tv:?} for {:?} cells of {:.2} m", SHIPS[s].name, vol.dim, vol.cell);
    }
}
