//! On a giant only what changed is written again. That must come to the same picture as writing everything.
use ship_wrecker::{math::*, render::*, ships::*, sim::*};

#[test]
fn a_part_written_frame_matches_a_whole_one() {
    let mut g = Game::new();
    g.early = true;
    g.save.ext.open = !0;
    g.start(VIGIL);
    assert!(g.big && g.parts.len() > 3000);
    let mut kept = Frame::default();
    let (mut r, mut most, mut wrote) = (Rng(5), 0, 0);
    for round in 0..160 {
        let live: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].alive).collect();
        let k = live[r.f() as usize % live.len().max(1) + (r.f() * (live.len() - 1) as f32) as usize];
        g.eye = g.seam_at(k, 0.0) + r.dir() * 2.0;
        match round % 5 { 0 | 1 => g.cut_joint(k), 2 => { let i = g.joints[k].a; let (p, q) = g.pose(i); if let Some(c) = g.split_at(i, q.rot(Y), p) { g.cut_part(i, c); } } _ => { g.input.laser = round % 2 == 0; } }
        if round == 80 { g.scan = true; }
        if round == 90 { g.scan = false; }
        for _ in 0..5 { g.suit = 100.0; g.step(); }
        kept.draw(&g);
        g.grid.moved.clear();
        g.grid.moved_seams.clear();
        if !kept.whole { most = most.max(kept.touched.len()); wrote += 1; }
        (kept.whole, _) = (false, kept.touched.clear());
        let mut all = Frame::default();
        all.draw(&g);
        assert_eq!(kept.ents.len(), all.ents.len());
        let nj = g.joints.len() * 2;
        let bad: Vec<_> = (0..kept.ents.len() / (TEXELS * 4)).filter(|&e| (0..TEXELS * 4).any(|c| { let (a, b) = (kept.ents[e * TEXELS * 4 + c], all.ents[e * TEXELS * 4 + c]); (a - b).abs() > 0.02 })).map(|e| { let c = (0..TEXELS * 4).find(|c| (kept.ents[e * TEXELS * 4 + c] - all.ents[e * TEXELS * 4 + c]).abs() > 0.02).unwrap(); (if e < nj { format!("seam of {}", g.parts[g.joints[e / 2].a].name) } else { g.parts[e - nj].name.into() }, c / 4, c % 4, kept.ents[e * TEXELS * 4 + c], all.ents[e * TEXELS * 4 + c]) }).collect();
        assert!(bad.is_empty(), "round {round}: {} rows differ, such as {:?}", bad.len(), &bad[..bad.len().min(4)]);
    }
    println!("{wrote} part-written frames, at most {most} of {} rows", kept.ents.len() / (TEXELS * 4));
    assert!(wrote > 140, "nearly every frame is written in part");
}
