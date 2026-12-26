//! Draws a ship's collision shapes without a browser. `cargo run --release --example look -- 0 out.ppm`
//! Top row: side, top, front (flat outlines with shading). Bottom: three-quarter view, and a cut-away from the side.
use ship_wrecker::{math::*, shape::*, sim::*, ships::*};
use std::io::Write;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let s: usize = a[1].parse().unwrap();
    let mut g = Game::new();
    g.load_ship(s);
    let r = g.parts.iter().map(|p| p.pos.len() + p.radius).fold(0.0, f32::max) * 1.05;
    let (w, h) = (1500usize, 1000usize);
    let mut px = vec![18u8; w * h * 3];
    // (x0, y0, w, h, view direction, up, cut-away)
    let views = [(0, 0, 500, 500, v(-1.0, 0.0, 0.0), false), (500, 0, 500, 500, v(0.0, -1.0, 0.0), false), (1000, 0, 500, 500, v(0.0, 0.0, 1.0), false), (0, 500, 750, 500, v(-0.62, -0.42, 0.66).norm(), false), (750, 500, 750, 500, v(-1.0, 0.0, 0.0), true)];
    let sun = v(0.5, 0.8, -0.35).norm();
    for (x0, y0, vw, vh, d, cut) in views {
        let up = if d.y < -0.9 { v(0.0, 0.0, -1.0) } else { v(0.0, 1.0, 0.0) };
        let rt = d.cross(up).norm();
        let u = rt.cross(d);
        let k = r / (vw.min(vh) as f32 * 0.5) / if vw > vh { 1.25 } else { 1.0 };
        for y in 0..vh { for x in 0..vw {
            let o = rt * ((x as f32 - vw as f32 * 0.5) * k) - u * ((y as f32 - vh as f32 * 0.5) * k) - d * if cut { 0.0 } else { r * 2.0 };
            let o = if cut { o + v(0.25, 0.0, 0.0) } else { o };
            let hit = g.cast(o, d, r * 4.0, false);
            let i = (y0 + y) * w * 3 + (x0 + x) * 3;
            let col = match hit.hit {
                Hit::Joint(j) => { let c = [v(0.2, 1.0, 0.7), v(1.0, 0.9, 0.2), v(1.0, 0.3, 0.2), v(0.3, 0.6, 1.0), v(1.0, 0.4, 1.0)][g.joints[j].kind as usize]; c }
                Hit::Part(p) => { let q = &g.parts[p]; let t = match q.bay { Bay::Press => v(0.75, 0.5, 0.45), Bay::Workshop => v(0.4, 0.65, 0.75), Bay::Vault => v(0.85, 0.7, 0.3) }; let e = ((p * 37) % 17) as f32 / 60.0; t * (0.3 + 0.6 * hit.n.dot(sun).max(0.0) + e) }
                _ => continue,
            };
            for c in 0..3 { px[i + c] = (col[c].clamp(0.0, 1.0) * 255.0) as u8; }
        } }
    }
    let mut f = std::fs::File::create(&a[2]).unwrap();
    write!(f, "P6\n{w} {h}\n255\n").unwrap();
    f.write_all(&px).unwrap();
    let hull: Vec<&Part> = g.parts.iter().collect();
    println!("{}: {} parts, {} seams, {} rooms, reach {:.1} m", SHIPS[s].name, hull.len(), g.joints.len(), g.rooms.len(), r);
    let _ = Form::Ball;
}
