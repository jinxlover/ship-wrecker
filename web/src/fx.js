// Sparks, molten drops, smoke, gas, fire, arcs, beams and cables, all drawn as cards.
import { vadd, vsub, vmul, unit, len, cross } from './geo.js';
const N = 1500, R = Math.random, rr = (a, b) => a + (b - a) * R(), rdir = () => { let v; do v = [rr(-1, 1), rr(-1, 1), rr(-1, 1)]; while (len(v) > 1 || len(v) < .05); return unit(v) };
const SPARK = 0, DROP = 1, SMOKE = 2, GAS = 3, FIRE = 4;
/** Most of a pulled cable's bend sits near the piece it is tied to. */
const bow = u => 5.8 * u * Math.pow(1 - u, 2);
export class Fx {
  constructor(e) { this.e = e; this.p = []; this.flash = 0; this.shock = 0; this.rings = []; this.glows = []; this.shots = []; this.shotN = 0; this.lights = []; this.acc = {}; this.calm = false }
  fire(s, cam, yard, eye) {
    this.shotN = s.shot; const edge = s.blade.turned ? cam.up : cam.right, pts = s.line, far = pts.length ? len(vsub(pts[pts.length >> 1], eye)) : 14; this.shots.push({ t: 0, from: [...yard.muzzle], to: vadd(eye, vmul(cam.fwd, far)), edge: [...edge], half: s.blade.half, pts });
    const back = vmul(cam.fwd, -1); for (let i = 0; i < pts.length; i += 2) { this.sparks(pts[i], back, 5, 5.5, 1.1); if (i % 6 === 0) this.drops(pts[i], back, 2, 1.1); if (s.atmos > .08 && i % 8 === 0) this.smoke(pts[i], [0, 0, 0], 1, .2, .2, 1.8, .35 * s.atmos) } }
  reset() { this.p.length = 0; this.shots.length = 0; this.shotN = 0; this.rings.length = 0; this.glows.length = 0; this.flash = this.shock = 0 }
  add(k, p, v, life, size, col, drag = 0) { if (this.p.length < N) this.p.push({ k, p: [...p], v, t: 0, life, size, col, drag, seed: R() * 9 }) }
  sparks(p, n, count, speed = 5, spread = 1, size = 1) { for (let i = 0; i < count; i++) { const d = unit(vadd(n, vmul(rdir(), spread))); this.add(SPARK, p, vmul(d, speed * rr(.25, 1.5)), rr(.15, .75), size * rr(.004, .010), [9, rr(3.4, 5.5), rr(.9, 1.8)], 1.1) } }
  drops(p, n, count, speed = 1) { for (let i = 0; i < count; i++) this.add(DROP, p, vmul(unit(vadd(n, vmul(rdir(), .9))), speed * rr(.2, 1)), rr(1.2, 3.4), rr(.008, .02), [6, 2, .4], .25) }
  smoke(p, v, count, size, dark = .3, life = 2.4, cover = .5) { for (let i = 0; i < count; i++) this.add(SMOKE, p, vadd(v, vmul(rdir(), .3)), life * rr(.6, 1.3), size * rr(.6, 1.3), [dark, dark, dark * 1.02, cover], .9) }
  gas(p, d, count, speed, size, cover = .16) { for (let i = 0; i < count; i++) this.add(GAS, vadd(p, vmul(rdir(), size * .4)), vmul(unit(vadd(d, vmul(rdir(), .32))), speed * rr(.5, 1.2)), rr(.35, .95), size * rr(.5, 1.2), [.62, .68, .74, cover], 1.6) }
  glow(p, r, col, life) { this.glows.push({ p, r, col, t: 0, life }) }
  event([name, x, y, z, m, k], s, cam) {
    const p = [x, y, z], to = unit(vsub(cam.eye, p)), air = s.atmos;
    if (name === 'cut') { this.sparks(p, to, 14, 5, 1.3); this.drops(p, to, 4, 1.1); this.glow(p, .9, [5, 2.2, .8], .3); if (air > .1) this.smoke(p, [0, 0, 0], 4, .25) }
    else if (name === 'slice') { this.sparks(p, to, 24, 6, 1.6); this.drops(p, to, 12, 1.2); this.glow(p, 1.6, [6, 2.6, .9], .4) }
    else if (name === 'clank' && m > 14) this.sparks(p, to, Math.min(26, m / 4 | 0), 3 + Math.min(4, m / 40), 1.8, .8);
    else if (name === 'bump' && m > 3.5) this.sparks(p, to, m * 1.5 | 0, 2, 1.8, .7);
    else if (name === 'slam') { this.flash = Math.max(this.flash, .1); this.sparks(p, to, 60, 7, 6, 1.4); this.drops(p, to, 10, 2); this.glow(p, 2.2, [7, 4, 2], .35); this.rings.push({ p, t: 0, life: .4, r: 4.5, col: [1.4, 1.1, .7] }) }
    else if (name === 'grip') this.sparks(p, to, Math.min(16, m / 3 | 0), 2.5, 2, .8);
    else if (name === 'slide') this.sparks(p, to, 12, 3, 1.2, .7);
    else if (name === 'seat') { this.sparks(p, to, 14, 2.5, 3, .8); this.rings.push({ p, t: 0, life: .7, r: 3, col: [.3, 1.3, .8] }) }
    else if (name === 'boom') { this.flash = Math.max(this.flash, m); this.shock = 6; for (let i = 0; i < 46; i++) this.add(FIRE, p, vmul(rdir(), rr(1, 9) * m), rr(.35, 1.1), rr(.5, 1.5) * m, [7, 3, .9], 2.6); for (let i = 0; i < 34; i++) { const d = rdir(); this.smoke(vadd(p, vmul(d, rr(.3, 2.4) * m)), vmul(d, rr(.6, 3)), 1, rr(.5, 1.7) * m, rr(.05, .2), 3.6, .38) } this.sparks(p, to, 160, 15, 9, 1.8); this.drops(p, to, 50, 7); this.glow(p, 14 * m, [30, 14, 5], .5); this.rings.push({ p, t: 0, life: .55, r: 11 * m, col: [2.4, 1.6, 1] }) }
    else if (name === 'burst') { this.flash = Math.max(this.flash, .12); this.shock = 4; const d = to; for (let i = 0; i < 70; i++) this.gas(p, rdir(), 1, rr(3, 13), rr(.3, .9), .3); this.sparks(p, d, 24, 8, 4); this.rings.push({ p, t: 0, life: .45, r: 6, col: [.6, .75, .9] }) }
    else if (name === 'leak') this.gas(p, to, 14, 6, .22);
    else if (name === 'vent') this.gas(p, to, 26, 5, .3, .22);
    else if (name === 'ignite') { this.glow(p, 2.6, [14, 6, 1.6], .5); for (let i = 0; i < 9; i++) this.add(FIRE, p, vmul(rdir(), rr(.4, 2)), rr(.3, .7), rr(.2, .5), [6, 3, 1], 2) }
    else if (name === 'zap' || name === 'arc' || name === 'spark' || name === 'surge') { const big = name === 'spark' ? .5 : 1.5; this.sparks(p, to, 12 * big + 6 | 0, 5, 2.4); this.glow(p, 1.4 * big, [4, 6, 13], .22); if (name === 'surge') { this.flash = Math.max(this.flash, .25); this.rings.push({ p, t: 0, life: .6, r: 7, col: [3, 1.2, .4] }) } }
    else if (name === 'intake') this.glow(p, 3, [2, 1.6, 1.1], .5);
    else if (name === 'push') this.rings.push({ p: vadd(cam.eye, vmul(cam.fwd, 1.4)), t: 0, life: .3, r: .7, col: [.25, .5, .7] });
    else if (name === 'done' || name === 'valve') this.glow(p, .7, [.5, 2.4, 1.5], .5) }
  every(k, rate, dt) { const v = (this.acc[k] || 0) + rate * dt, n = Math.floor(v); this.acc[k] = v - n; return Math.min(n, 30) }
  jag(a, b, r, col, w = .02) { const d = vsub(b, a), l = len(d), n = Math.max(3, Math.min(9, l / .35 | 0)); let p = a; for (let i = 1; i <= n; i++) { const q = i === n ? b : vadd(vadd(a, vmul(d, i / n)), vmul(rdir(), r * l * .16)); this.e.card(5, p, w, q, w, col); p = q } }
  cable(a, b, col, r, slack = .06, t = 0, w = [0, 0, 0]) { const n = 10, l = len(vsub(a, b)); let p = a; for (let i = 1; i <= n; i++) { const u = i / n, k = 4 * u * (1 - u) * slack * l, q = vadd(vadd(vmul(a, 1 - u), vmul(b, u)), [Math.sin(t * .8) * k * .3 + w[0] * bow(u), -k + w[1] * bow(u), Math.cos(t * .7) * k * .3 + w[2] * bow(u)]); this.e.card(4, p, r, q, r, col, 1, 0, 1); p = q } }
  /** An open magnet: steel dust hangs in arcs from pole to pole and creeps towards it, and filings stand on the pole edges. */
  field(m, eye, t) { const e = this.e, o = m.slice(0, 3), n = m.slice(3, 6), x = m.slice(6, 9), y = cross(n, x), d = len(vsub(o, eye)); if (d > 44) return; const k = Math.min(1, (44 - d) / 14), fat = Math.max(1, d / 9), P = (a, b, c) => vadd(vadd(vadd(o, vmul(x, a)), vmul(y, b)), vmul(n, c)), h1 = v => { const s = Math.sin(v * 127.1 + m[9] * 3.7) * 43758.5; return s - Math.floor(s) };
    // nothing is drawn right in front of the visor
    const grain = (p, dir, l, w, col, b) => { const near = len(vsub(p, eye)), f = Math.min(1, (near - .9) / 1.4); if (f > 0) e.card(2, p, w * fat, vadd(p, vmul(dir, l)), w * fat, vmul(col, b * f)) };
    const N = d < 14 ? 15 : 9; for (let a = 0; a < 15; a++) { const j = a % 5 - 2, q = (a / 5 | 0) + 1, h = .3 + .42 * q, w = .42 + .16 * q, c = Math.cos(j * .42), s = Math.sin(j * .42), at = u => P(-Math.cos(u) * w, j * .14 + s * (Math.sin(u) * h), c * Math.sin(u) * h + .02); for (let i = 0; i < N; i++) { const u = (i + .5 + .35 * Math.sin(a * 5.1 + i * 2.3)) / N * Math.PI, p = at(u), z = at(u + .02); grain(p, unit(vsub(z, p)), .035 + .03 * h1(a * 20 + i), .007, [.66, .6, .5], k * (.45 + .4 * Math.sin(t * 1.3 + a * 2.1 + i * .7) ** 2)) } }
    for (let i = 0; i < 18; i++) { const s1 = (i * .754877) % 1, s2 = (i * .56984) % 1, u = (t * .1 + i * .618034) % 1, c = s1 * 2 - 1, r = Math.sqrt(1 - c * c), dir = [Math.cos(s2 * 6.283) * r, c, Math.sin(s2 * 6.283) * r], f = dir[0] * n[0] + dir[1] * n[1] + dir[2] * n[2], v = f < 0 ? vsub(dir, vmul(n, 2 * f)) : dir, R0 = 8 * Math.pow(1 - u, .55) + .5; grain(vadd(o, vmul(v, R0)), v, .03 + .1 * u * u, .006, [.75, .68, .55], k * Math.min(1, u * 5) * (.25 + .5 * u)) }
    if (d < 15) for (let i = 0; i < 70; i++) { const s = i % 2 ? 1 : -1, edge = h1(i) < .55, a = s * (edge ? .19 + .1 * h1(i + 90) : .2 + .88 * h1(i + 90)), b = edge ? h1(i + 200) - .5 : (h1(i + 200) < .5 ? -.5 : .5) * (.8 + .2 * h1(i + 300)), l = .04 + (edge ? .13 : .08) * h1(i + 400), p = P(a, b, -.005); if (len(vsub(p, eye)) > .5) e.card(4, p, .008, vadd(p, vadd(vmul(n, l), vmul(x, -s * l * (edge ? .6 : .1)))), .002, [.035, .035, .04], 1, 0, 1) } }
  /** The way a piece will fly if it is let go: marks running to the poles. Closer together and thicker when it will land hard. */
  pull(a, b, hard, t) { const d = vsub(b, a), l = len(d); if (l < .5) return; const v = vmul(d, 1 / l), gap = hard ? .34 : .6, w = hard ? .028 : .014, c = hard ? [5, 1.1, .3] : [2.4, 1.5, .4]; for (let z = (t * (hard ? 2.4 : 1.1)) % gap; z < l - .15; z += gap) { const p = vadd(vadd(a, vmul(v, z)), [0, 0, 0]); this.e.card(2, p, w, vadd(p, vmul(v, Math.min(gap * .5, l - z))), w * .4, c) } this.e.card(3, b, .4, b, .4, vmul(c, .5)) }
  /** Queue this frame's cards. Gives back lights that come from beams, fires and arcs. */
  draw(s, cam, yard, dt, t, playing) {
    const e = this.e, L = [], fl = this.calm ? .35 : 1, eye = cam.eye; this.flash = Math.max(0, this.flash - dt * 2.6); this.shock = Math.max(0, this.shock - dt * 9);
    if (playing && s.line && s.shot !== this.shotN) this.fire(s, cam, yard, eye);
    this.shots = this.shots.filter(q => { q.t += dt; const u = q.t / .11; if (q.t > .5) return false;
      // the blade itself: a flat bar that crosses the gap in a blink, widening as it goes, with a fading wake
      if (u < 1) for (let i = 0; i < 4; i++) { const v = u - i * .13; if (v < 0) continue; const w = q.half * Math.min(1, .12 + v * 1.25), c = vadd(q.from, vmul(vsub(q.to, q.from), v)), k = (1 - i * .24) * fl; e.card(2, vsub(c, vmul(q.edge, w)), .075, vadd(c, vmul(q.edge, w)), .075, vmul([26, 13, 4.2], k)); e.card(2, vsub(c, vmul(q.edge, w * .96)), .022, vadd(c, vmul(q.edge, w * .96)), .022, vmul([70, 58, 40], k)) }
      const f = Math.max(0, 1 - q.t / .5), m = yard.muzzle; if (q.t < .09) { e.card(3, m, .5, m, .5, vmul([40, 20, 7], fl)); e.card(2, vsub(m, vmul(q.edge, .13)), .02, vadd(m, vmul(q.edge, .13)), .02, [60, 46, 26]); L.push({ p: vadd(m, vmul(cam.fwd, .3)), r: 9, c: vmul([20, 11, 4.5], fl), pri: 45 }) }
      // the line it leaves, white-hot and cooling
      const hot = [30 * f * f, 11 * f * f * f, 3 * f ** 5]; for (let i = 1; i < q.pts.length; i++) if (len(vsub(q.pts[i], q.pts[i - 1])) < .35) e.card(2, q.pts[i - 1], .035, q.pts[i], .035, hot); if (q.pts.length) L.push({ p: vsub(q.pts[q.pts.length >> 1], vmul(cam.fwd, .3)), r: 7, c: vmul([26, 13, 5], f * f * fl), pri: 40 }); return true });
    if (playing && s.grab) { const a = yard.wrist, b = s.grab; e.card(2, a, .02, b, .02, [.5, 1.5, 2.6]); e.card(3, b, .28, b, .28, [.5, 1.6, 2.8]); for (let i = 0; i < 3; i++) { const u = (t * 1.7 + i / 3) % 1, p = vadd(vmul(b, 1 - u), vmul(a, u)); e.card(3, p, .06, p, .06, [1.2, 3, 5]) } }
    if (playing && s.from) { this.cable(yard.wrist, s.from, [.10, .11, .12], .012, .03, t); e.card(3, s.from, .2, s.from, .2, [2, 1.3, .3]) }
    for (const l of s.lines || []) { const a = l.slice(0, 3), b = l.slice(3, 6); this.cable(a, b, [.085, .09, .10], .022, l[6] ? .12 : .008, t, l.slice(7)); for (let i = 0; i < 4; i++) { const u = (t * .45 + i / 4) % 1, p = vadd(vadd(vmul(a, 1 - u), vmul(b, u)), vmul(l.slice(7), bow(u))); e.card(3, p, .10, p, .10, l[6] ? [3, 1, .3] : [2.1, 1.4, .4]) } e.card(3, a, .22, a, .22, [2.4, 1.5, .35]) }
    if (playing) for (const m of s.mags || []) this.field(m, eye, t);
    if (playing && s.aim && s.aim.to && s.aimAt && s.aimAt[3] < 24) this.pull(s.aimAt.slice(0, 3), s.aim.pole, s.aim.hard, t);
    if (!s.menu) for (const [i, l] of (s.leaks || []).entries()) { const f = Math.min(1.6, l[3] * 3), d = l.slice(4, 7); this.gas(l, d, this.every('lk' + i, 34 * f + 3, dt), 3 + 7 * f, .05 + .16 * Math.min(1, f), .13) }
    s.fires.forEach((p, i) => { e.card(7, p, .55, p, .55, [6, 3, 1], .3, i * 3); e.card(3, p, 1.7, p, 1.7, [3.6, 1.5, .4]); L.push({ p, r: 11, c: vmul([34, 15, 4.6], .8 + .2 * Math.sin(t * 31 + i)), pri: 30 }); this.sparks(p, rdir(), this.every('fi' + i, 26, dt), 2.6, 2); this.smoke(p, rdir(), this.every('fs' + i, 9, dt), .3, .05, 2.6, .5); if (this.every('ff' + i, 16, dt)) this.add(FIRE, p, vmul(rdir(), 1.1), .5, .3, [5, 2.2, .7], 1) });
    s.sparks.forEach((p, i) => { const on = Math.sin(t * 47 + i * 5) + Math.sin(t * 31) > (this.calm ? 1.2 : -.2); if (on) { for (let k = 0; k < 3; k++) this.jag(p, vadd(p, vmul(rdir(), rr(.2, .75))), 1, vmul([5, 8, 18], fl), .016); e.card(3, p, .6, p, .6, vmul([2.4, 4, 9], fl)); L.push({ p, r: 7, c: vmul([7, 11, 24], fl), pri: 25 }) } this.sparks(p, rdir(), this.every('as' + i, 20, dt), 3, 2) });
    (s.coils || []).map(c => c.slice(0, 3)).forEach((p, i, A) => { const g = s.arc ? 1 : s.charge ? .45 : .1; e.card(3, p, 1.5 + g, p, 1.5 + g, vmul([.5, .8, 2.1], g * fl)); if (s.arc) { const q = A[(i + 1) % A.length]; if (R() < .75) this.jag(p, len(vsub(p, q)) < 12 && R() < .6 ? q : vadd(p, vmul(rdir(), rr(1.2, 3.6))), 1.2, vmul([6, 9, 20], fl), .035); L.push({ p, r: 14, c: vmul([12, 18, 42], fl), pri: 10 }) } else if (s.charge && R() < .3) this.jag(p, vadd(p, vmul(rdir(), rr(.5, 1.1))), 1, vmul([2, 3, 7], fl), .014) });
    if (s.ember) { const k = .2 + s.core * s.core * 1.6, f = .94 + .06 * Math.sin(t * 7); e.card(3, s.ember, 1.2 + 2 * k, s.ember, 1.2 + 2 * k, vmul([5, 1.5, .3], k * f)); L.push({ p: s.ember, r: 11, c: vmul([38, 11, 2.4], k * f), pri: 12 }) }
    if (yard.weld && R() < .6) { this.sparks(yard.weld, [0, 1, 0], 3, 4, 1.4); e.card(3, yard.weld, .5, yard.weld, .5, [6, 8, 14]) }
    if (playing && s.push && len(s.push) > .1) { const n = this.every('th', 40, dt), v = vmul(s.push, -1); for (let i = 0; i < n; i++) { const sd = R() < .5 ? -1 : 1, p = vadd(vadd(eye, vmul(cam.right, sd * rr(.42, .6))), vadd(vmul(cam.up, rr(-.5, -.3)), vmul(cam.fwd, rr(.35, .6)))); this.add(GAS, p, vadd(vmul(v, 5), s.vel || [0, 0, 0]), .16, .035, [.5, .56, .62, .07], .5) } }
    // fixed glows: work lamps
    for (const l of yard.glows || []) { const d = unit(vsub(eye, l.p)), f = l.d ? Math.max(0, d[0] * l.d[0] + d[1] * l.d[1] + d[2] * l.d[2]) : 1; if (f > .03) { const k = Math.pow(f, 3); e.card(3, vadd(l.p, vmul(d, .12)), l.r, vadd(l.p, vmul(d, .12)), l.r, vmul(l.c, k)) } }
    // particles
    const P = this.p; let w = 0; for (let i = 0; i < P.length; i++) { const q = P[i]; q.t += dt; if (q.t >= q.life) continue; const k = 1 - q.drag * dt; q.v[0] *= k; q.v[1] *= k; q.v[2] *= k; q.p[0] += q.v[0] * dt; q.p[1] += q.v[1] * dt; q.p[2] += q.v[2] * dt; P[w++] = q; const u = q.t / q.life;
      if (q.k === SPARK) { const f = (1 - u) * (1 - u * .4), b = vsub(q.p, vmul(q.v, Math.min(.028, q.t))); e.card(0, b, q.size * .5, q.p, q.size, [q.col[0] * f, q.col[1] * f * f, q.col[2] * f * f * f]) }
      else if (q.k === DROP) { const f = Math.pow(1 - u, 1.6); e.card(0, q.p, q.size * 1.6, q.p, q.size * 1.6, [q.col[0] * f + .02, q.col[1] * f * f + .015, q.col[2] * f * f * f + .012]) }
      else if (q.k === FIRE) { const f = 1 - u; e.card(7, q.p, q.size * (.5 + u), q.p, q.size * (.5 + u), vmul(q.col, f * f), .3, q.seed) }
      else { const g = q.k === GAS, sz = q.size * (g ? .4 + 2.6 * u : .5 + 2.2 * Math.sqrt(u)), a = q.col[3] * Math.min(1, u * 8) * (1 - u) * (1 - u); e.card(1, q.p, sz, q.p, sz, q.col, a, q.seed) } } P.length = w;
    this.glows = this.glows.filter(g => { g.t += dt; const u = 1 - g.t / g.life; if (u <= 0) return false; e.card(3, g.p, g.r * (1.2 - u * .3), g.p, g.r * (1.2 - u * .3), vmul(g.col, u * u * fl)); L.push({ p: g.p, r: g.r * 5, c: vmul(g.col, u * u * 3 * fl), pri: 15 }); return true });
    this.rings = this.rings.filter(g => { g.t += dt; const u = g.t / g.life; if (u >= 1) return false; const r = g.r * Math.sqrt(u); e.card(6, g.p, r, g.p, r, vmul(g.col, (1 - u) * (1 - u) * fl)); return true });
    return L }
}
