//! Lists the seams of a ship that are hardest to get a straight shot at: how many of 3000 directions are open. cargo run --release --example hidden -- 5
use ship_wrecker::{math::*, ships::*, sim::*};
fn main() {
    let s: usize = std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(5);
    let mut g = Game::new(); g.save.ext.open = 62; g.start(s);
    let mut r = Rng(7);
    let mut out: Vec<(usize, String)> = (0..g.joints.len()).map(|k| {
        let t = g.jpos(k);
        let n = (0..3000).filter(|_| { let d = r.dir(); let e = t + d * r.r(1.0, 6.0); g.cast(e, -d, 20.0, false).hit == Hit::Joint(k) && g.parts.iter().all(|p| (p.pos - e).len() > p.radius + 0.5 || p.sdf(e).0 > 0.5) }).count();
        (n, format!("{} / {} at {:.1} {:.1} {:.1}", g.parts[g.joints[k].a].name, g.parts[g.joints[k].b].name, t.x, t.y, t.z))
    }).collect();
    out.sort();
    for (n, w) in out.iter().take(45) { println!("{n:5} {w}"); }
}
