//! Turns the game state into instance lists for the WebGL layer.
//! Each instance is 16 floats: pos3 quat4 half3 colour3 emissive material seed.
use crate::math::*;
use crate::ships::*;
use crate::sim::*;

pub const CUBE: usize = 0;
pub const CYL: usize = 1;
pub const BALL: usize = 2;
pub const CONE: usize = 3;
pub const GCUBE: usize = 4;
pub const GBALL: usize = 5;
pub const ADD: usize = 6;
pub const ADDB: usize = 7;
pub const ROCK: usize = 8;
pub type Lists = [Vec<f32>; 9];
const BAYC: [V3; 3] = [v(1.0, 0.2, 0.1), v(0.05, 0.5, 0.62), v(0.9, 0.5, 0.06)];
const SCORCH: V3 = v(0.05, 0.028, 0.02);
const MINT: V3 = v(0.25, 0.8, 0.56);

#[allow(clippy::too_many_arguments)]
fn put(l: &mut Lists, s: usize, p: V3, q: Q, h: V3, c: V3, e: f32, m: f32, seed: f32) {
    l[s].extend_from_slice(&[p.x, p.y, p.z, q.x, q.y, q.z, q.w, h.x, h.y, h.z, c.x, c.y, c.z, e, m, seed]);
}
fn beam(l: &mut Lists, a: V3, b: V3, w: f32, c: V3, s: usize) {
    let d = b - a;
    put(l, s, (a + b) * 0.5, Q::look(d.norm()), v(w, w, d.len() * 0.5), c, 1.0, 3.0, 0.0);
}
/// Meshes point along +z; turn them onto the part's own axis.
fn orient(axis: usize, forward: bool, h: V3) -> (Q, V3) {
    let r = std::f32::consts::FRAC_PI_2;
    let (q, h) = match axis {
        0 => (Q::axis(v(0.0, 1.0, 0.0), r), v(h.z, h.y, h.x)),
        1 => (Q::axis(v(1.0, 0.0, 0.0), -r), v(h.x, h.z, h.y)),
        _ => (QI, h),
    };
    (if forward { q } else { q.mul(Q::axis(v(0.0, 1.0, 0.0), 2.0 * r)) }, h)
}

/// Colour and brightness of metal cooling from white hot to dull.
fn molten(h: f32) -> (V3, f32) { (v(1.0, 0.07 + 0.24 * h * h, 0.01 + 0.05 * h * h), 0.1 + 1.9 * h) }

/// The slot each unfinished cut has opened so far, with glowing lips that cool behind the beam.
fn slots(g: &Game, l: &mut Lists) {
    for c in &g.cuts {
        let p = &g.parts[c.part];
        let b = &g.bodies[p.body];
        let n = c.burn.len();
        let step = p.half[c.along] / n as f32;
        for k in 0..n {
            let f = c.burn[k];
            if f < 0.04 { continue; }
            let mut o = p.pos;
            o[c.axis] += c.at;
            o[c.along] += (k as f32 * 2.0 + 1.0 - n as f32) * step;
            let mut h = p.half + v(0.004, 0.004, 0.004);
            h[c.along] = step * 1.02;
            h[c.axis] = 0.2 * f.sqrt();
            put(l, CUBE, b.at(o), b.rot, h, SCORCH, 0.0, 3.0, 0.0);
            let mut h = p.half + v(0.01, 0.01, 0.01);
            h[c.along] = step * 1.02;
            let (col, e) = molten(c.hot[k]);
            h[c.axis] = 0.03 + 0.07 * f;
            put(l, CUBE, b.at(o), b.rot, h, if c.hot[k] > 0.02 { col } else { v(0.12, 0.06, 0.04) }, if c.hot[k] > 0.02 { e } else { 0.1 }, 3.0, 0.0);
            if f >= 1.0 {
                let mut d = h + v(0.005, 0.005, 0.005);
                d[c.along] = h[c.along];
                d[c.axis] = 0.042;
                put(l, CUBE, b.at(o), b.rot, d, v(0.002, 0.002, 0.004), 1.0, 3.0, 0.0);
            }
        }
    }
    for s in &g.stubs {
        let p = &g.parts[s.part];
        let b = &g.bodies[p.body];
        put(l, CUBE, b.at(p.pos + s.pos), b.rot, s.half, v(0.16, 0.3, 0.26), 0.0, 1.0, 1.0);
        if s.hot > 0.0 {
            let (mut o, mut h) = (p.pos + s.pos, s.half + v(0.005, 0.005, 0.005));
            o[s.axis] += s.side * (s.half[s.axis] - 0.015);
            h[s.axis] = 0.022;
            let (c, e) = molten(s.hot);
            put(l, CUBE, b.at(o), b.rot, h, c, e, 3.0, 0.0);
        }
    }
    for p in g.parts.iter().filter(|p| p.alive) {
        for (k, &hot) in p.hot.iter().enumerate() {
            if !p.burnt[k] { continue; }
            let a = k / 2;
            let side = if k % 2 == 0 { -1.0 } else { 1.0 };
            let b = &g.bodies[p.body];
            let (mut o, mut h) = (p.pos, p.half + v(0.004, 0.004, 0.004));
            h[a] = 0.09;
            o[a] += side * (p.half[a] - h[a] + 0.004);
            put(l, CUBE, b.at(o), b.rot, h, SCORCH, 0.0, 3.0, 0.0);
            if hot <= 0.0 { continue; }
            let (mut o, mut h) = (p.pos, p.half + v(0.01, 0.01, 0.01));
            h[a] = 0.015 + 0.05 * hot;
            o[a] += side * (p.half[a] - h[a] + 0.01);
            let (c, e) = molten(hot);
            put(l, CUBE, b.at(o), b.rot, h, c, e, 3.0, 0.0);
        }
    }
}

pub fn draw(g: &Game, l: &mut Lists) {
    for x in l.iter_mut() { x.clear(); }
    ship(g, l);
    slots(g, l);
    yard(g, l);
    for b in &g.bits {
        let k = b.life / b.max;
        put(l, CUBE, b.p, Q::look(b.v.norm()), v(b.size * 0.5, b.size * 0.5, b.size * 2.0) * k, b.col, 1.5 * k, 3.0, 0.0);
    }
    if g.phase == Phase::Play { tools(g, l); }
}

fn ship(g: &Game, l: &mut Lists) {
    let play = g.phase == Phase::Play;
    let aimed = if play && g.aim.t < 30.0 { g.aim.part } else { None };
    for (i, p) in g.parts.iter().enumerate() {
        if !p.alive { continue; }
        let b = &g.bodies[p.body];
        let pos = b.at(p.pos);
        let (mut col, mut e, mut m) = (p.color, 0.0, p.mat as i32 as f32);
        if p.mat == Mat::Glow {
            e = 1.6 + g.core * 3.0 + (g.time * (3.0 + g.core * 12.0)).sin() * 0.3;
            col = col * (1.0 - g.core * 0.3) + v(0.5, 0.1, 0.0) * g.core;
        }
        if g.scan { col = BAYC[p.bay as usize]; e = 0.05; if m != 2.0 { m = 0.0; } }
        if p.heat > 0.0 { col += v(1.5, 0.2, 0.0) * p.heat; e += p.heat; }
        if p.glow > 0.0 { col += v(0.35, 0.16, 0.5) * p.glow; e += p.glow * 0.5; }
        let armed = match p.role { Role::AirValve => g.pressure, Role::FuelValve => g.fuel, Role::Breaker => g.power, _ => false };
        if armed { e = 0.7 + 0.5 * (g.time * 4.0).sin(); }
        if p.role == Role::Coil && g.arcing() { e = 1.8; }
        if aimed == Some(i) && !g.scan { e += 0.05; }
        let seed = (i as f32 * 7.13) % 10.0;
        let glass = p.mat == Mat::Glass;
        match p.shape {
            Shape::Box => put(l, if glass { GCUBE } else { CUBE }, pos, b.rot, p.half, col, e, m, seed),
            Shape::Ball => put(l, if glass { GBALL } else { BALL }, pos, b.rot, p.half, col, e, m, seed),
            Shape::Cyl(a) => { let (q, h) = orient(a, true, p.half); put(l, CYL, pos, b.rot.mul(q), h, col, e, m, seed) }
            Shape::Cone(a, f) => { let (q, h) = orient(a, f, p.half); put(l, CONE, pos, b.rot.mul(q), h, col, e, m, seed) }
        }
        if p.mat == Mat::Glow { put(l, ADDB, pos, QI, p.half * (1.5 + g.core * 0.4), v(0.5, 0.18, 0.05) * (0.5 + g.core), 1.0, 3.0, 0.0); }
        if p.role == Role::Coil && g.arcing() && play {
            let mut r = Rng(((g.time * 24.0) as u32).wrapping_mul(7919) ^ (i as u32 * 104729 + 1) | 1);
            for _ in 0..3 {
                let mut a = pos + r.dir() * 0.8;
                for _ in 0..4 { let n = a + r.dir() * 1.1; beam(l, a, n, 0.025, v(0.8, 1.4, 3.0), ADD); a = n; }
            }
            put(l, ADDB, pos, QI, v(4.2, 4.2, 4.2), v(0.02, 0.04, 0.12), 1.0, 3.0, 0.0);
        }
    }
    for (i, j) in g.joints.iter().enumerate() {
        if !j.alive { continue; }
        let b = &g.bodies[g.parts[j.a].body];
        let hot = j.heat.min(1.0);
        let on = play && g.aim.hit == Hit::Joint(i) && g.aim.t < 30.0;
        let glow = if on { 1.1 } else { 0.5 };
        if hot <= 0.0 { put(l, CUBE, b.at(j.pos), b.rot, j.half, MINT, glow, 3.0, 0.0); continue; }
        // whole ahead of the beam, two halves with a slot between them behind it
        let (along, gap) = g.seam_axes(i);
        let ha = j.half[along];
        let (mut p, mut h) = (j.pos, j.half);
        h[along] = ha * (1.0 - hot);
        p[along] += ha * hot;
        put(l, CUBE, b.at(p), b.rot, h, MINT, glow, 3.0, 0.0);
        h[along] = ha * hot;
        h[gap] = j.half[gap] * 0.5 - 0.02;
        for side in [-1.0, 1.0] {
            let mut p = j.pos;
            p[along] -= ha * (1.0 - hot);
            p[gap] += side * (j.half[gap] * 0.5 + 0.01);
            put(l, CUBE, b.at(p), b.rot, h, v(0.16, 0.3, 0.26), 0.0, 1.0, 1.0);
            let mut lip = h + v(0.005, 0.005, 0.005);
            lip[gap] = 0.02;
            p[gap] = j.pos[gap] + side * 0.035;
            let (c, e) = molten(0.8);
            put(l, CUBE, b.at(p), b.rot, lip, c, e, 3.0, 0.0);
        }
    }
}

/// Three bays, two air buoys, the lighthouse and the ice ring.
fn yard(g: &Game, l: &mut Lists) {
    let dark = v(0.05, 0.06, 0.1);
    let bays = if g.phase == Phase::Menu { &g.bays[..0] } else { &g.bays[..] };
    for (k, b) in bays.iter().enumerate() {
        let c = BAYC[k];
        let q = Q::look(b.dir);
        for (x, y, hx, hy) in [(0.0, 4.6, 5.2, 0.4), (0.0, -4.6, 5.2, 0.4), (4.8, 0.0, 0.4, 4.2), (-4.8, 0.0, 0.4, 4.2)] {
            put(l, CUBE, b.pos + q.rot(v(x, y, 0.0)), q, v(hx, hy, 3.6), dark, 0.0, 1.0, k as f32);
            put(l, CUBE, b.pos + q.rot(v(x, y, 3.65)), q, v(hx * 0.9, hy * 0.5, 0.08), c, 1.6, 3.0, 0.0);
        }
        put(l, CUBE, b.pos + q.rot(v(0.0, 0.0, -3.9)), q, v(5.0, 5.0, 0.3), dark, 0.0, 1.0, 3.0);
        for s in 0..4 {
            let t = (g.time * 0.35 + s as f32 * 0.25).fract();
            put(l, ADD, b.pos + q.rot(v(0.0, 0.0, 3.4 - 6.5 * t)), q, v(4.2, 4.2, 0.02), c * (0.14 * (1.0 - t)), 1.0, 3.0, 0.0);
        }
        // a different emblem for each bay, so colour is never the only cue
        let o = b.pos + v(0.0, 7.0, 0.0);
        match k {
            0 => put(l, CUBE, o, q, v(0.9, 0.9, 0.12), c, 1.5, 3.0, 0.0),
            1 => put(l, CYL, o, q, v(1.05, 1.05, 0.12), c, 1.5, 3.0, 0.0),
            _ => put(l, CUBE, o, q.mul(Q::axis(v(0.0, 0.0, 1.0), 0.785)), v(0.85, 0.85, 0.12), c, 1.5, 3.0, 0.0),
        }
    }
    let up = orient(1, true, ZERO).0;
    for b in g.buoys.iter().filter(|_| g.phase != Phase::Menu).copied() {
        let b = b + v(0.0, (g.time * 0.8 + b.x).sin() * 0.15, 0.0);
        put(l, CYL, b, up, v(0.5, 0.5, 0.9), v(0.5, 0.52, 0.5), 0.0, 1.0, 1.0);
        put(l, BALL, b + v(0.0, 1.2, 0.0), QI, v(0.45, 0.45, 0.45), v(0.5, 0.85, 1.0), 2.2, 3.0, 0.0);
        put(l, ADDB, b, QI, v(4.5, 4.5, 4.5), v(0.012, 0.028, 0.04), 1.0, 3.0, 0.0);
    }
    let base = v(-62.0, -12.0, -95.0);
    put(l, ROCK, base + v(0.0, -14.0, 0.0), QI, v(19.0, 12.0, 17.0), v(0.23, 0.27, 0.36), 0.0, 7.0, 2.0);
    put(l, CYL, base + v(0.0, 9.0, 0.0), up, v(3.0, 3.0, 13.0), v(0.75, 0.7, 0.6), 0.0, 0.0, 3.0);
    for i in 0..5 {
        let lit = Game::lamps(g.save.best[i]) > 0;
        let (c, e, m) = if lit { (v(1.0, 0.7, 0.3), 2.4, 3.0) } else { (v(0.06, 0.07, 0.1), 0.0, 1.0) };
        put(l, CYL, base + v(0.0, 1.0 + i as f32 * 4.6, 0.0), up, v(3.6, 3.6, 0.7), c, e, m, 0.0);
    }
    put(l, CONE, base + v(0.0, 25.0, 0.0), up, v(4.2, 4.2, 3.0), v(0.55, 0.12, 0.08), 0.0, 0.0, 0.0);
    if Game::lamps(g.save.best[4]) > 0 {
        for s in [0.0, std::f32::consts::PI] {
            let a = g.time * 0.25 + s;
            let o = base + v(0.0, 20.5, 0.0);
            beam(l, o, o + v(a.cos(), 0.0, a.sin()) * 120.0, 1.1, v(0.16, 0.11, 0.05), ADD);
        }
    }
    let mut r = Rng(99);
    for i in 0..110 {
        let (a, d, s) = (r.r(0.0, std::f32::consts::TAU), r.r(95.0, 190.0), r.r(0.6, 5.0));
        let p = v(a.cos() * d, -32.0 + r.r(-8.0, 8.0) + a.sin() * 18.0, a.sin() * d);
        let q = Q::axis(r.dir(), g.time * r.r(0.01, 0.08) + i as f32);
        put(l, ROCK, p, q, v(s, s * r.r(0.5, 0.9), s * r.r(0.6, 1.0)), v(0.32, 0.4, 0.5), 0.0, 7.0, i as f32);
    }
}

fn tools(g: &Game, l: &mut Lists) {
    let (f, rt) = (g.fwd(), g.right());
    let low = rt.cross(f) * 0.26;
    let hand = g.eye + f * 0.9 + rt * 0.5 - low * 1.7;
    if let Some(p) = g.beam {
        let w = 0.006 + 0.0015 * (g.time * 70.0).sin();
        beam(l, hand, p, w, v(1.4, 1.0, 2.8), ADD);
        beam(l, hand, p, w * 3.2, v(0.25, 0.14, 0.6), ADD);
        put(l, ADDB, p, QI, v(0.09, 0.09, 0.09), v(2.2, 1.4, 1.2), 1.0, 3.0, 0.0);
    }
    if let Some((i, lp, _)) = g.grab {
        let p = g.end_pos(End::Part(i, lp));
        beam(l, g.eye + f * 0.5 - rt * 0.3 - low, p, 0.02, v(0.4, 1.3, 0.9), ADD);
        put(l, ADDB, p, QI, v(0.2, 0.2, 0.2), v(0.4, 1.4, 0.9), 1.0, 3.0, 0.0);
    }
    for t in &g.tethers {
        let (a, b) = (g.end_pos(t.a), g.end_pos(t.b));
        beam(l, a, b, 0.035, v(0.95, 0.8, 0.45), CUBE);
        for p in [a, b] { put(l, BALL, p, QI, v(0.13, 0.13, 0.13), v(1.0, 0.8, 0.4), 1.2, 3.0, 0.0); }
    }
    if let Some(e) = g.pending { beam(l, hand, g.end_pos(e), 0.02, v(1.0, 0.8, 0.4), ADD); }
    // a guide along the line being cut
    let guide = match g.active {
        Some(c) if c < g.cuts.len() => Some((g.cuts[c].part, g.cuts[c].axis, g.cuts[c].at)),
        _ => None,
    };
    if let Some((i, a, at)) = guide {
        let p = &g.parts[i];
        let b = &g.bodies[p.body];
        let (mut c, mut h) = (p.pos, p.half + v(0.01, 0.01, 0.01));
        c[a] += at;
        h[a] = 0.012;
        put(l, ADD, b.at(c), b.rot, h, v(0.5, 0.3, 1.1), 1.0, 3.0, 0.0);
    }
}
