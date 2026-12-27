// The words a player reads about each part.
use ship_wrecker::ships::*;

/// Every part on every ship has one line in the V view, and no name is there twice.
#[test] fn every_part_has_one_line() {
    let t = include_str!("../web/src/parts.js").replace("\\'", "\u{1}");
    let table = &t[..t.find("const MAP").unwrap()];
    let keys: Vec<String> = table.lines().filter_map(|l| l.trim_start().strip_prefix('\'')?.split_once("': ").map(|k| k.0)).flat_map(|k| k.split('|')).map(|k| k.replace('\u{1}', "'")).collect();
    for (i, k) in keys.iter().enumerate() { assert!(!keys[..i].contains(k), "{k} is in the list twice"); }
    for s in 0..SHIPS.len() { for p in build(s).parts { assert!(keys.iter().any(|k| k == p.name), "{}: {} has no line in parts.js", SHIPS[s].name, p.name); } }
    for w in SHIPS.len()..SHIPS.len() + CAPITALS.len() { for story in 0..STORIES { for p in build_big(w, story).parts { assert!(keys.iter().any(|k| k == p.name), "giant {}, story {story}: {} has no line in parts.js", SHIPS[w].name, p.name); } } }
    assert!(keys.iter().any(|k| k == "Burst pipe"));
}
