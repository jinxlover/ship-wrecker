//! Where every dead leg's slot points on Iron Laundry: the first thing its acid would land on, and the next once that is gone.
//! `cargo run --release --example acid`
use ship_wrecker::{ships::*, sim::*};

fn main() {
    let mut g = Game::new();
    g.load_ship(std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(5));
    println!("| Slot at | Faces | Lands on | After | Then |\n|---|---|---|---|---|");
    for k in 0..g.joints.len() {
        let j = &g.joints[k];
        if ![j.a, j.b].iter().any(|&i| g.parts[i].role == Role::Trap) { continue; }
        let (p, d) = g.slot(k);
        let a = g.lands(k);
        if let Some((i, _)) = a { g.parts[i].alive = false; }
        let b = g.lands(k);
        if let Some((i, _)) = a { g.parts[i].alive = true; }
        let name = |x: Option<(usize, f32)>| x.map_or("space".into(), |(i, _)| g.parts[i].name.to_string());
        println!("| {:.1}, {:.1}, {:.1} | {:.2}, {:.2}, {:.2} | {} | {} | {} |", p.x, p.y, p.z, d.x, d.y, d.z, name(a), a.map_or("-".into(), |a| format!("{:.1} m", a.1)), name(b));
    }
}
