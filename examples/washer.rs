//! Where every acid slot on a ship points, and what the acid would land on. `cargo run --release --example washer -- 6`
use ship_wrecker::{acid::EATS, ships::*, sim::*};
fn main() {
    let s: usize = std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(6);
    let mut g = Game::new();
    g.save.ext.open = 255;
    g.start(s);
    println!("{} parts, {} seams, beads eat for {EATS} s", g.parts.len(), g.joints.len());
    for (k, j) in g.joints.iter().enumerate().filter(|(_, j)| j.line == Line::Acid) {
        let (p, d) = g.slot(k);
        let to = g.lands(k).map_or("open space".into(), |(i, t)| format!("{}{} worth {:.0}, {t:.1} m off", if g.spoils(i) { "GOOD " } else { "" }, g.parts[i].name, g.parts[i].value));
        println!("{:14} / {:14} at {:5.1} {:5.1} {:5.1} facing {:4.1} {:4.1} {:4.1}: {to}", g.parts[j.a].name, g.parts[j.b].name, p.x, p.y, p.z, d.x, d.y, d.z);
    }
}
