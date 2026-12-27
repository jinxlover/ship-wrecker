//! What the giant is made of: parts, seams, sections, and anything that is not held or not reachable.
use ship_wrecker::{math::*, ships::*, sim::*};
use std::collections::BTreeMap;
fn main() {
    let t = std::time::Instant::now();
    let s = build_big(VIGIL, std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(0));
    println!("{} parts, {} seams, {} lamps, laid in {:.2} s; wide {:.1} rear {:.1}", s.parts.len(), s.joints.iter().filter(|j| j.alive).count(), s.lamps.len(), t.elapsed().as_secs_f32(), s.wide, s.rear);
    for (n, x) in s.sections.iter().enumerate() { println!("  {:14} {:4} parts  z {:.0} to {:.0}", x.name, s.parts.iter().filter(|p| p.sec as usize == n).count(), x.lo.z, x.hi.z); }
    // is everything joined to an anchor?
    let mut g: Vec<usize> = (0..s.parts.len()).collect();
    fn root(g: &mut [usize], mut i: usize) -> usize { while g[i] != i { g[i] = g[g[i]]; i = g[i]; } i }
    for j in s.joints.iter().filter(|j| j.alive) { let (a, b) = (root(&mut g, j.a), root(&mut g, j.b)); g[a] = b; }
    let held: Vec<usize> = (0..s.parts.len()).filter(|&i| s.parts[i].anchor).map(|i| root(&mut g, i)).collect();
    let mut names: BTreeMap<&str, (usize, usize, usize, V3)> = BTreeMap::new();
    let mut seams = vec![0; s.parts.len()];
    for j in s.joints.iter().filter(|j| j.alive) { seams[j.a] += 1; seams[j.b] += 1; }
    for i in 0..s.parts.len() { let r = root(&mut g, i); let e = names.entry(s.parts[i].name).or_insert((0, 0, 0, ZERO)); e.0 += 1; if !held.contains(&r) { e.1 += 1; e.3 = s.parts[i].pos; } if seams[i] == 0 { e.2 += 1; } }
    println!("{} anchors", held.len());
    for (n, e) in &names { println!("  {:4} {n}{}", e.0, if e.1 > 0 { format!("   LOOSE {} (no seam {}) at {:?}", e.1, e.2, e.3) } else { String::new() }); }
    let kinds = |k: Kind| s.joints.iter().filter(|j| j.alive && j.kind == k).count();
    println!("welds {} clamps {} collars {} plugs {} latches {}", kinds(Kind::Weld), kinds(Kind::Clamp), kinds(Kind::Collar), kinds(Kind::Plug), kinds(Kind::Latch));
    // seams whose line does not lie on both parts
    let mut off: BTreeMap<(&str, &str), (usize, f32)> = BTreeMap::new();
    for j in s.joints.iter().filter(|j| j.alive) { let d = s.parts[j.a].sdf(j.pos).0.max(s.parts[j.b].sdf(j.pos).0); if d > 0.06 { let e = off.entry((s.parts[j.a].name, s.parts[j.b].name)).or_insert((0, 0.0)); e.0 += 1; e.1 = e.1.max(d); } }
    println!("seams off their parts: {off:?}");
    if std::env::args().any(|a| a == "off") { for j in s.joints.iter().filter(|j| j.alive) { let (a, b) = (&s.parts[j.a], &s.parts[j.b]); let d = (a.sdf(j.pos).0, b.sdf(j.pos).0); if d.0.max(d.1) > 0.16 { println!("{} {:?} / {} {:?}: at {:?} off {:.2} {:.2}", a.name, a.pos, b.name, b.pos, j.pos, d.0, d.1); } } }
    let short: BTreeMap<(&str, &str), usize> = s.joints.iter().filter(|j| j.alive && j.kind == Kind::Weld && j.half.x < 0.17).fold(BTreeMap::new(), |mut m, j| { *m.entry((s.parts[j.a].name, s.parts[j.b].name)).or_insert(0) += 1; m });
    println!("short seams: {short:?}");
    let mut g = Game::new();
    g.early = true; g.save.ext.open = !0;
    let t = std::time::Instant::now();
    g.start(VIGIL);
    println!("loaded in {:.2} s", t.elapsed().as_secs_f32());
    let t = std::time::Instant::now();
    for _ in 0..600 { g.step(); }
    println!("a step takes {:.3} ms", t.elapsed().as_secs_f32() / 0.6);
}
