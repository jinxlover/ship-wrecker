//! What must be true of a giant before anyone plays it: every seam lies on both its parts, nothing starts loose, no part
//! sits inside another, and every space inside can be reached from outside without cutting.
use ship_wrecker::{math::*, ships::*};

#[test]
fn seams_touch_both_parts() {
    for which in GIANTS {
        let s = build_big(which);
        let mut bad = vec![];
        for j in s.joints.iter().filter(|j| j.alive) {
            for i in [j.a, j.b] { let d = s.parts[i].sdf(j.pos).0; if d > 0.17 { bad.push(format!("{} / {}: {} is {d:.2} m away at {:?}", s.parts[j.a].name, s.parts[j.b].name, s.parts[i].name, j.pos)); } }
        }
        assert!(bad.is_empty(), "{} bad seams:\n{}", bad.len(), bad.join("\n"));
    }
}

#[test]
fn nothing_starts_loose() {
    for which in GIANTS {
        let s = build_big(which);
        let mut by = vec![vec![]; s.parts.len()];
        for j in s.joints.iter().filter(|j| j.alive) { by[j.a].push(j.b); by[j.b].push(j.a); }
        // from one anchor alone: the whole ship is one piece
        let mut seen = vec![false; s.parts.len()];
        let mut q = vec![s.parts.iter().position(|p| p.anchor).unwrap()];
        while let Some(i) = q.pop() { if !std::mem::replace(&mut seen[i], true) { q.extend(&by[i]); } }
        let loose: Vec<_> = (0..seen.len()).filter(|&i| !seen[i]).map(|i| (s.parts[i].name, s.parts[i].pos)).collect();
        assert!(loose.is_empty(), "{} loose: {loose:?}", loose.len());
    }
}

/// Cubes of space for finding parts near a point.
struct Near { m: std::collections::HashMap<(i32, i32, i32), Vec<usize>> }
impl Near {
    fn new(s: &Ship) -> Near {
        let mut m: std::collections::HashMap<_, Vec<usize>> = Default::default();
        for (i, p) in s.parts.iter().enumerate() {
            let (a, b) = (p.pos - v(p.radius, p.radius, p.radius), p.pos + v(p.radius, p.radius, p.radius));
            let f = |x: f32| (x / 3.0).floor() as i32;
            for x in f(a.x)..=f(b.x) { for y in f(a.y)..=f(b.y) { for z in f(a.z)..=f(b.z) {
                let c = v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5) * 3.0;
                if p.sdf(c).0 < 3.4 { m.entry((x, y, z)).or_default().push(i); }
            } } }
        }
        Near { m }
    }
    fn at(&self, p: V3) -> &[usize] { let f = |x: f32| (x / 3.0).floor() as i32; self.m.get(&(f(p.x), f(p.y), f(p.z))).map_or(&[], |l| l) }
}

#[test]
fn no_part_sits_inside_another() {
    for which in GIANTS {
        let s = build_big(which);
        let near = Near::new(&s);
        let mut bad = std::collections::BTreeMap::new();
        let mut pts = vec![];
        for (i, p) in s.parts.iter().enumerate() { for x in &p.prims { x.samples(&mut pts); for l in &pts {
            let w = p.pos + p.rot.rot(x.pos + x.rot.rot(*l));
            for &k in near.at(w) { if k != i { let d = -s.parts[k].sdf(w).0; if d > 0.12 { let e = bad.entry((p.name, s.parts[k].name)).or_insert((d, p.pos)); if d > e.0 { *e = (d, p.pos); } } } }
        } } }
        assert!(bad.is_empty(), "{} kinds of overlap:\n{}", bad.len(), bad.iter().map(|(k, d)| format!("{} is {:.2} m inside {} at {:?}", k.0, d.0, k.1, d.1)).collect::<Vec<_>>().join("\n"));
    }
}

/// A player 0.7 m across floats in from outside through whatever stands open or has a door. Nothing big enough to stand
/// in may stay out of reach.
#[test]
fn every_space_can_be_reached() {
    const C: f32 = 0.4;
    for which in GIANTS {
        let s = build_big(which);
        let near = Near::new(&s);
        let (lo, hi) = (v(-17.0, -14.0, -128.0), v(17.0, 24.0, 118.0));
        let n = [((hi.x - lo.x) / C) as usize, ((hi.y - lo.y) / C) as usize, ((hi.z - lo.z) / C) as usize];
        let at = |x: usize, y: usize, z: usize| x + n[0] * (y + n[1] * z);
        let mut free = vec![false; n[0] * n[1] * n[2]];
        for z in 0..n[2] { for y in 0..n[1] { for x in 0..n[0] {
            let p = lo + v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5) * C;
            free[at(x, y, z)] = near.at(p).iter().all(|&i| s.parts[i].name.ends_with(" door") || s.parts[i].sdf(p).0 > 0.35);
        } } }
        let flood = |from: usize, free: &mut Vec<bool>| {
            let mut q = vec![from];
            let mut got = vec![];
            while let Some(k) = q.pop() {
                if !std::mem::replace(&mut free[k], false) { continue; }
                got.push(k);
                let (x, y, z) = (k % n[0], k / n[0] % n[1], k / n[0] / n[1]);
                if x > 0 { q.push(k - 1); } if x + 1 < n[0] { q.push(k + 1); }
                if y > 0 { q.push(k - n[0]); } if y + 1 < n[1] { q.push(k + n[0]); }
                if z > 0 { q.push(k - n[0] * n[1]); } if z + 1 < n[2] { q.push(k + n[0] * n[1]); }
            }
            got
        };
        flood(at(0, 0, 0), &mut free);
        let mut shut = vec![];
        for k in 0..free.len() { if free[k] {
            let g = flood(k, &mut free);
            let m = g.iter().fold(ZERO, |a, &k| a + v((k % n[0]) as f32, (k / n[0] % n[1]) as f32, (k / n[0] / n[1]) as f32)) * (1.0 / g.len() as f32);
            // a hollow under a roof is no room: count only what a player could stand up in
            let tall = g.iter().filter(|&&k| k / n[0] % n[1] + 2 < n[1] && g.contains(&(k + n[0] * 2))).count();
            if tall > 12 { shut.push((g.len(), lo + (m + v(0.5, 0.5, 0.5)) * C)); }
        } }
        shut.sort_by_key(|x| std::cmp::Reverse(x.0));
        assert!(shut.is_empty(), "{} spaces with no way in: {:?}", shut.len(), &shut[..shut.len().min(40)]);
    }
}
