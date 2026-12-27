//! Lists where each full vessel can be tapped and what stands in the way.
#[path = "../tests/common/mod.rs"] mod common;
use common::*;
use ship_wrecker::math::*;
fn main() {
    let g = fresh(ship_wrecker::ships::UNRUNG, 4);
    let u = v(0.0, 1.0, 0.0);
    for (i, p, n, l) in pours(&g) {
        println!("{} at {p:?} facing {n:?}: {l:?} {}", g.parts[i].name, g.outlook(i, p, n).0);
        // how much of the wall round it gives a clean pour
        let s = n.cross(u).norm();
        for y in -8..9 { println!("  {}", (-8..9).map(|x| { let q = p + s * (x as f32 * 0.05) - u * (y as f32 * 0.075); match g.outlook(i, q, n) { (_, true) => 'O', (t, _) if t.contains("space") => ' ', _ => 'x' } }).collect::<String>()); }
        let mut views = 0;
        for k in 0..400 { let mut r = Rng(k * 7 + 1); r.dir(); let d = r.dir(); let e = p + d * r.r(1.2, 6.0); let a = g.cast(e, -d, 20.0, false); if a.hit == ship_wrecker::sim::Hit::Part(i) && sdf(&g, e) > 0.5 { views += 1; } }
        println!("  seen from {views} of 400 places");
    }
}
