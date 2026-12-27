//! Lists what each ship is made of: part names, how many, what they do and what is written on them.
use ship_wrecker::ships::*;
fn main() {
    for s in 0..SHIPS.len() {
        let ship = build(s);
        let mut n: Vec<(String, usize)> = vec![];
        for p in &ship.parts { let k = format!("{}{}{}", p.name, if p.role != Role::Plain { format!(" <{:?}>", p.role) } else { String::new() }, if p.label.is_empty() { String::new() } else { format!(" \"{}\"", p.label) }); match n.iter_mut().find(|x| x.0 == k) { Some(x) => x.1 += 1, None => n.push((k, 1)) } }
        println!("{} rooms {:?}\n  {}", SHIPS[s].name, ship.rooms.iter().map(|r| r.name).collect::<Vec<_>>(), n.iter().map(|(a, c)| if *c > 1 { format!("{a} x{c}") } else { a.clone() }).collect::<Vec<_>>().join("; "));
    }
}
