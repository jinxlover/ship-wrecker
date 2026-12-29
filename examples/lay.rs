//! How long the giant takes to put together, step by step.
fn main() {
    use std::time::Instant;
    for _ in 0..3 {
        let t = Instant::now();
        let mut s = ship_wrecker::ships::giant::vigil(ship_wrecker::ships::Builder::new(ship_wrecker::ships::VIGIL), 0);
        let a = t.elapsed();
        ship_wrecker::weld::fit(&mut s);
        println!("drawn up in {:.0} ms, seams laid in {:.0} ms", a.as_secs_f32() * 1e3, (t.elapsed() - a).as_secs_f32() * 1e3);
    }
}
