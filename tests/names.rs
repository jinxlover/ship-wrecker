//! Every part a player can point at says what it is.
use ship_wrecker::ships::*;

#[test] fn every_part_name_has_a_line() {
    let page = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/web/src/parts.js")).unwrap();
    let mut keys = std::collections::HashSet::new();
    for l in page.lines().filter(|l| l.starts_with("  '")) { let k = l[3..].split("': ").next().unwrap(); keys.extend(k.split('|').map(str::to_string)); }
    let mut bare: Vec<String> = (0..SHIPS.len()).flat_map(|s| build(s).parts.into_iter().map(move |p| (s, p.name))).filter(|(_, n)| !keys.contains(*n)).map(|(s, n)| format!("{}: {n}", SHIPS[s].name)).collect();
    bare.sort(); bare.dedup();
    assert!(keys.len() > 150 && bare.is_empty(), "no line for {bare:?}");
}
