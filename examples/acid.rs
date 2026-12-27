//! What every dead leg's spout points at on Iron Laundry, first and once that is gone, with the time its seal lasts.
//! All three beads count: they fan out a little. `cargo run --release --example acid`
use ship_wrecker::{ships::*, sim::*};

fn main() {
    let mut g = Game::new();
    g.load_ship(std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(5));
    let mut rows = vec![];
    for k in 0..g.joints.len() {
        let Some(secs) = g.seal(k) else { continue };
        let mut names = vec![];
        for _ in 0..3 {
            let hit = g.lands_all(k);
            let mut n: Vec<String> = vec![];
            for &i in &hit { let s = format!("{}{}", g.parts[i].name, if g.spoils(i) { " *" } else { "" }); if !n.contains(&s) { n.push(s); } }
            names.push(if n.is_empty() { "open space".into() } else { n.join(", ") });
            for i in hit { g.parts[i].alive = false; }
        }
        for p in &mut g.parts { p.alive = true; }
        rows.push((secs as u32, names));
    }
    rows.sort();
    println!("| Seal goes at | Spout points at | Then | Then |\n|---|---|---|---|");
    for (t, n) in rows { println!("| {}:{:02} | {} | {} | {} |", t / 60, t % 60, n[0], n[1], n[2]); }
}
