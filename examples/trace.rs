//! One number for each ship that sums up a long scripted muddle: rays, shots, cuts, tethers and flying about.
//! Run it before and after changing how things are looked up; the numbers must not move.
use ship_wrecker::{math::*, ships::*, sim::*};
fn main() {
    let only: Option<usize> = std::env::args().nth(1).and_then(|a| a.parse().ok());
    for s in 0..SHIPS.len() {
        if only.is_some_and(|o| o != s) { continue; }
        let mut g = Game::new();
        g.save.ext.open = !0;
        g.save.up = [2; 6];
        g.start(s);
        let (mut r, mut h) = (Rng(77 + s as u32), 0xcbf29ce484222325u64);
        let mut mix = |x: f32| h = (h ^ x.to_bits() as u64).wrapping_mul(0x100000001b3);
        let (mut cuts, mut hits) = (0, 0);
        for round in 0..260 {
            // look at a part that is still there, from close by, and shoot at it a few times
            let live: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].alive).collect();
            if live.is_empty() || g.phase != Phase::Play { break; }
            let to = g.ppos(live[(r.f() * live.len() as f32) as usize % live.len()]);
            if round % 5 == 0 { g.eye = to + r.dir() * r.r(2.0, 9.0); g.vel = ZERO; }
            for _ in 0..40 { let (o, d) = (g.eye + r.dir() * r.r(0.0, 6.0), r.dir()); let a = g.cast(o, d, 60.0, true); mix(a.t); mix(a.n.x); mix(match a.hit { Hit::Part(i) => i as f32, Hit::Joint(k) => 1e4 + k as f32, _ => -1.0 }); hits += (a.hit != Hit::None) as u32; }
            let d = (to - g.eye).norm(); g.view = QI; g.look(d.x.atan2(-d.z), -d.y.asin());
            let k = (r.f() * 9.0) as u32;
            g.key(k, true);
            g.input.laser = round % 3 != 0;
            g.input.grab = round % 7 == 3;
            if round % 4 == 1 { let j: Vec<usize> = (0..g.joints.len()).filter(|&k| g.joints[k].alive).collect(); if !j.is_empty() { g.cut_joint(j[(r.f() * j.len() as f32) as usize % j.len()]); cuts += 1; } }
            if round % 6 == 2 { let l: Vec<usize> = (0..g.parts.len()).filter(|&i| g.parts[i].alive && g.loose(i)).collect(); if !l.is_empty() { let i = l[(r.f() * l.len() as f32) as usize % l.len()]; g.tethers.push(Tether::new(End::Part(i, ZERO), End::Bay(g.parts[i].bay as usize))); } }
            if round % 11 == 0 { g.aim = g.cast(g.eye, g.fwd(), 80.0, true); g.press_use(); }
            for _ in 0..40 { g.suit = 100.0; g.step(); if let Some(f) = g.focus { mix(f.0 as f32); mix(f.1); } }
            g.key(k, false);
            mix(g.eye.x); mix(g.vel.y); mix(g.paid); mix(g.lost); mix(g.burned); mix(g.suit);
            for b in g.bodies.iter().filter(|b| b.alive) { mix(b.pos.x); mix(b.pos.y); mix(b.vel.z); mix(b.rot.w); mix(b.mass); }
            for p in &g.parts { mix(p.pos.x + p.glow + p.heat + p.hot[0] + p.content + p.open); mix(p.value); }
            for j in &g.joints { mix(j.pos.y + j.hot); mix(j.left as f32); }
            if only.is_some() {
                let sum = |f: &dyn Fn(&Part) -> f32| g.parts.iter().map(f).sum::<f32>();
                println!("{round} eye {:?} paid {} lost {} bodies {} pos {} glow {} heat {} hot {} content {} open {} value {} joints {} hot {} left {} aim {:?} {}", g.eye, g.paid, g.lost, g.bodies.iter().filter(|b| b.alive).map(|b| b.pos.x + b.pos.y + b.vel.z).sum::<f32>(), sum(&|p| p.pos.x), sum(&|p| p.glow), sum(&|p| p.heat), sum(&|p| p.hot.iter().sum()), sum(&|p| p.content), sum(&|p| p.open), sum(&|p| p.value), g.joints.iter().map(|j| j.pos.y).sum::<f32>(), g.joints.iter().map(|j| j.hot).sum::<f32>(), g.joints.iter().map(|j| j.left as f32).sum::<f32>(), g.aim.hit, g.aim.t);
            }
            g.ev.clear(); g.msgs.clear();
        }
        println!("{:16} {h:016x}  {cuts} seams cut, {hits} rays met something, {} parts, {}% paid", SHIPS[s].name, g.parts.len(), g.pct());
    }
}
