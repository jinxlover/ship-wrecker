//! Every part a player can point at says what it is.
use ship_wrecker::ships::*;

#[test] fn every_part_name_has_a_line() {
    let page = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/web/src/parts.js")).unwrap();
    let mut keys = std::collections::HashSet::new();
    for l in page.lines().filter(|l| l.starts_with("  '")) { let k = l[3..].split("': ").next().unwrap(); if l.split("': '").nth(1).is_some_and(|t| t.trim_end_matches("',").len() > 9) { keys.extend(k.split('|').map(str::to_string)); } }
    let mut bare: Vec<String> = (0..SHIPS.len()).flat_map(|s| build(s).parts.into_iter().map(move |p| (s, p.name))).filter(|(_, n)| !keys.contains(*n)).map(|(s, n)| format!("{}: {n}", SHIPS[s].name)).collect();
    bare.sort(); bare.dedup();
    assert!(keys.len() > 150 && bare.is_empty(), "no line for {bare:?}");
}

/// The page draws a part by the number of its style, so both lists have to run in the same order.
#[test] fn the_page_and_the_core_agree_on_styles() {
    let read = |p: &str| std::fs::read_to_string(format!("{}/{p}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let core = read("src/ships/mod.rs"); let core = core.split("pub enum Style {").nth(1).unwrap().split('}').next().unwrap().replace("= 0", "");
    let page = read("web/src/models.js"); let page = page.split("const S = [").nth(1).unwrap().split(']').next().unwrap().replace('\'', "");
    let list = |s: &str| s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect::<Vec<_>>();
    assert_eq!(list(&core), list(&page));
}
#[test] fn the_signs_that_guide_the_player_are_there() {
    let s = build(5);
    let sign = |part: &str, text: &str| assert!(s.parts.iter().any(|p| p.name == part && p.label == text), "{part} does not say {text}");
    for (p, t) in [("Porch plate", "BOW BREAKER"), ("Bow hatch", "UNDER LOAD"), ("Workshop door", "WORKSHOP BREAKER"), ("Engine room door", "STERN LIGHT LIVE"), ("Stern plate", "STERN LIGHT LIVE"), ("Stern battery", "NO BREAKER"), ("Crane boom", "STAYS UNDER LOAD")] { sign(p, t); }
    // each battery stands in the room its name says, beside the breaker of the same name
    let z = |n: &str| s.parts.iter().find(|p| p.name == n).unwrap().pos.z;
    assert!(z("Bow battery") < -10.0 && z("Bow breaker") < -10.0 && (0.0..9.0).contains(&z("Workshop battery")) && (0.0..9.0).contains(&z("Workshop breaker")) && z("Stern battery") > 12.0);
}
#[test] fn no_ship_is_out_of_line_on_pay() {
    // worth climbs with the work: pay for each seam stays within a band across the six
    let rate: Vec<f32> = (0..SHIPS.len()).map(|i| SHIPS[i].worth / build(i).joints.len() as f32).collect();
    assert!(SHIPS[5].worth < SHIPS[4].worth && rate[5] < rate[4] && rate[5] > rate[2] * 0.7, "{rate:?}");
}
