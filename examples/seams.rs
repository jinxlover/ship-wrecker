// What holds every ship together: cargo run --release --example seams [ship number, to list the clamps]
use ship_wrecker::ships::*;
fn main() {
    let only: Option<usize> = std::env::args().nth(1).and_then(|a| a.parse().ok());
    for s in 0..SHIPS.len() {
        if only.is_some_and(|o| o != s) { continue; }
        let b = build(s);
        let js: Vec<&Joint> = b.joints.iter().filter(|j| j.alive).collect();
        let n = |k: Kind| js.iter().filter(|j| j.kind == k).count();
        let len: f32 = js.iter().filter(|j| j.n > 1).map(|j| j.half.x * 2.0).sum();
        println!("{:16} {:3} parts {:3} joints  weld {:3} clamp {:2} collar {:2} plug {:2} latch {:2}  {:3.0} m of weld, longest {:.1}, {} shorter than 0.25", SHIPS[s].name, b.parts.len(), js.len(), n(Kind::Weld), n(Kind::Clamp), n(Kind::Collar), n(Kind::Plug), n(Kind::Latch), len, js.iter().map(|j| j.half.x * 2.0).fold(0.0, f32::max), js.iter().filter(|j| j.kind == Kind::Weld && j.half.x < 0.125).count());
        if only.is_some() { for j in js { let (a, b) = (&b.parts[j.a], &b.parts[j.b]); if j.kind == Kind::Clamp || std::env::args().count() > 2 { println!("  {:?} {} / {}  {:.2} m, {:.0} and {:.0} kg", j.kind, a.name, b.name, j.half.x * 2.0, a.mass, b.mass); } } }
    }
}
