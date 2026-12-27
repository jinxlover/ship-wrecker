//! What a person sees when they look at a part or a stream's path. `cargo run --release --example reach -- 6 "Fuel valve"`
use ship_wrecker::{math::*, sim::*};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut g = Game::new();
    g.save.ext.open = 127;
    g.start(a[1].parse().unwrap());
    for i in 0..g.parts.len() {
        if g.parts[i].name != a[2] { continue; }
        let t = g.world(i, g.parts[i].prims[0].pos);
        let (mut r, mut m) = (Rng(5), std::collections::BTreeMap::new());
        for _ in 0..2000 {
            let d = r.dir();
            let e = t + d * r.r(1.0, 6.0);
            let near = g.parts.iter().filter(|p| p.alive).map(|p| { let l = g.bodies[p.body].rot.inv(e - g.bodies[p.body].pos); (p.sdf(l).0, p.name) }).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
            let k = match g.cast(e, -d, 20.0, false).hit { Hit::Part(k) if k == i => if near.0 > 0.5 { "seen".into() } else { format!("seen, no room by {}", near.1) }, Hit::Part(k) => format!("part {}", g.parts[k].name), Hit::Joint(k) => format!("seam {} / {}", g.parts[g.joints[k].a].name, g.parts[g.joints[k].b].name), _ => "other".into() };
            *m.entry(k).or_insert(0) += 1;
        }
        let mut m: Vec<_> = m.into_iter().collect();
        m.sort_by_key(|x| -x.1);
        println!("{i} {} at {t:?}: {:?}", a[2], &m[..m.len().min(9)]);
    }
}
