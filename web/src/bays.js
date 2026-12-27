// The three bays as machines: a great worn ring of riveted steel on a drum, each with its own gear round the mouth.
// Built for a bay of size 1 (mouth radius 9.5) with the mouth at z = 0 facing +z, then scaled.
import { Geo, M, F, rng, mix, vadd, vmul, unit, qrot, qmul, qlook, qaxis } from './geo.js';
import { C } from './models.js';
const X = [1, 0, 0], Y = [0, 1, 0], Z = [0, 0, 1], Q0 = [0, 0, 0, 1], TAU = Math.PI * 2;
export const BAY = [{ name: 'Press', mark: 'press', col: [1, .21, .12], glow: [1, .085, .035], paint: [.30, .075, .045], css: '#ff7a5c' }, { name: 'Workshop', mark: 'shop', col: [.08, .60, .78], glow: [.03, .46, .60], paint: [.035, .16, .22], css: '#54c8de' }, { name: 'Vault', mark: 'vault', col: [.95, .55, .09], glow: [1, .40, .035], paint: [.36, .21, .04], css: '#f2b84b' }];
const STEEL = [.16, .165, .17], GREY = [.24, .24, .235], DIRTY = [.105, .105, .105], N = 16, W = Math.tan(Math.PI / N);
const round = (g, n, f, off = 0) => { for (let i = 0; i < n; i++) g.with([0, 0, 0], qaxis(Z, (i + off) / n * TAU), () => f(i)) };

function shell(g, k, st, lamp) {
  const b = BAY[k], P = b.paint, r = rng(k * 7 + 3);
  g.set(M.PAINT, DIRTY, .8, F.LINES).lathe([[9.5, -1.3], [9.5, .2], [9.72, .5], [11.9, .4], [12.1, 0], [12.1, -5.8], [11.5, -6.4], [0, -6.5]], 64, { crease: 1.2 });
  g.set(M.DARK, [.01, .01, .01], .2).lathe([[0, -1.25], [9.56, -1.25]], 48, { edges: false }); // what the field hangs in front of
  round(g, N, i => {
    const wedge = (r0, r1, z0, z1, k = .96, opt) => g.solid((x, y, z) => { const q = y > 0 ? r1 : r0; return [x * q * W * k, q, z > 0 ? z1 : z0] }, .03, opt);
    g.set(M.HAZARD, C.yellow, .92).shift = [0, 0, 0]; wedge(9.56, 10.22, .3, .74, .985, { flat: 1 });
    g.set(M.PAINT, i % 4 === 1 ? GREY : P, i % 4 === 1 ? .9 : .78, F.RIVET | F.LINES); wedge(10.32, 11.72, .3, .66 + (i % 2) * .12);
    if (i % 2) { g.set(M.PAINT, STEEL, .8, F.RIVET); wedge(10.6, 11.3, .7, .92, .6); g.set(M.STEEL, C.steel, .7); for (const x of [-1, 1]) for (const y of [10.45, 11.55]) g.detail(() => g.bolt([x * 1.75, y, .78], Z, .1)) }
    // armour round the drum, with gaps that show the windings
    if (i % 2 === 0) { g.set(M.PAINT, i % 8 === 2 ? P : i % 4 ? GREY : STEEL, .82, F.RIVET | F.LINES).with([0, 12.22, -2.9], null, () => g.box([2.2, .2, 2.7], .05)); g.set(M.HAZARD, C.yellow, .95).with([0, 12.26, .02], null, () => g.box([2.2, .2, .16], .03)) }
    else {
      g.set(M.COPPER, C.copper, .55); for (let j = 0; j < 6; j++) g.with([0, 12.24, -.75 - j * .8], null, () => g.box([2.1, .17, .26], 0, { flat: 1 })); g.set(M.DARK, C.dark, .7, F.RIVET); for (const x of [-1.95, 1.95]) g.with([x, 12.3, -2.75], null, () => g.box([.2, .3, 2.5], .04));
    }
    g.with([0, 0, 0], qaxis(Z, Math.PI / N), () => { // ribs: thick plate, cut away towards the back
      g.set(M.PAINT, STEEL, .85, F.RIVET).solid((x, y, z) => [x * .13, y > 0 ? (z > 0 ? 12.62 : 12.4) : 11.4, z > 0 ? .45 : -6.3], .03);
      g.set(M.LAMP, b.col.map(v => .2 + v * .8), .3).with([0, 9.47, -.42], null, () => g.box([.42, .035, .06], 0, { flat: 1 })); g.detail(() => g.set(M.DARK, C.dark, .6).with([0, 9.49, -.42], null, () => g.box([.56, .03, .13], .015)));
    });
  });
  // pipes and cable round the back, and the gear that drives the field
  for (const [q, z, c, m] of [[12.75, -5.5, C.dark, M.DARK], [12.72, -5.05, C.copper, M.COPPER]]) { const t = m === M.DARK ? .2 : .11, pr = []; for (let i = 0; i <= 8; i++) pr.push([q + Math.cos(i / 8 * TAU) * t, z + Math.sin(i / 8 * TAU) * t]); g.set(m, c, .6).lathe(pr, 40, { from: -2.3 + Math.PI / 2, to: 2.3 + Math.PI / 2, edges: false }) }
  round(g, 6, i => { g.set(M.PAINT, i % 2 ? STEEL : P, .8, F.RIVET | F.LINES).with([0, 7.4, -6.7], null, () => g.box([1.5, 1.9, .55], .08)); g.set(M.STEEL, C.steel, .6).with([0, 7.4, -7.2], null, () => g.cyl(.9, 0, .22, 20)); g.detail(() => g.set(M.RUBBER, C.black, .5).tube([[1.2, 9, -6.8], [1.6, 10.4, -7.1], [2.0, 11.6, -6.2]], .15, 8, .6)) }, .25);
  g.set(M.STEEL, C.steel, .7, F.RIVET | F.LINES).with([0, 0, -6.5], [0, 1, 0, 0], () => g.lathe([[3.2, 0], [3.2, .7], [2.6, 1.0], [0, 1.0]], 32, { crease: 2 }));
  g.set(M.PAINT, STEEL, .85, F.RIVET).with([0, -12.5, -2.9], null, () => g.box([3.2, .75, 2.2], .08)); g.set(M.HAZARD, C.yellow, .9); for (const s of [-1, 1]) g.with([s * 2.9, -12.2, -.55], null, () => g.box([.3, .6, .12], .03)); // the saddle it stands on
  // sign: symbol and name, lit, above the mouth
  g.with([0, 14.7, -.3], null, () => {
    g.set(M.PAINT, [.02, .021, .024], .5, F.RIVET).box([6.1, 1.55, .26], .05); g.set(M.STEEL, C.steel, .8); for (const y of [-1.58, 1.58]) g.with([0, y, 0], null, () => g.box([6.25, .1, .36], .03)); g.set(M.PAINT, STEEL, .8); for (const x of [-4.6, 4.6]) { g.bar([x, -1.5, -.2], [x * .92, -2.9, -.6], .16, .14, .03); g.bar([x, 1.2, -.3], [x * .8, -2.4, -3.2], .1, .1, .02) }
    const word = st.text(b.name.toUpperCase()), hh = Math.min(2.05, 8.4 / word.aspect), wide = 2 + .55 + hh * word.aspect; g.mark(st.map[b.mark], [-wide / 2 + 1, 0, .27], X, Z, 2, b.col, M.DECAL); g.mark(word, [wide / 2 - hh * word.aspect / 2, 0, .27], X, Z, hh, C.white)
  });
  for (const x of [-1, 1]) { g.set(M.PAINT, STEEL, .7).bar([x * 7.6, 9.9, -.8], [x * 8.6, 13.2, -.3], .13, .13, .03); lamp(g, [x * 8.6, 13.4, -.2], [-x * .12, -.35, 1], .55) }
  for (const s of [-1, 1]) g.with([0, 0, 0], qaxis(Z, s * Math.PI / 2), () => g.mark(st.text('BAY ' + (k + 1)), [0, 12.43, -2.9], [0, 0, s], Y, 1.5, C.white));
}
/** Gear that is bolted on and does not move. */
const fixed = [
  g => round(g, 4, () => { g.set(M.PAINT, STEEL, .85, F.RIVET).with([0, 12.4, 1.15], null, () => g.box([2.5, .55, .7], .07)); g.set(M.DARK, C.dark, .7); for (const x of [-1.5, 0, 1.5]) g.with([x, 12.0, 1.35], qlook(Y), () => g.cyl(.42, 0, 1.7, 18, .05)); g.set(M.PAINT, C.yellow, .85).with([0, 13.55, 1.3], null, () => g.box([2.2, .16, .5], .04)); g.set(M.LAMP, [1, .16, .04], .3); for (const x of [-2.1, 2.1]) g.with([x, 12.4, 1.87], null, () => g.box([.16, .16, .03], .01)) }, .5),
  g => { for (const s of [-1, 1]) g.with([0, 0, 0], qaxis(Z, s * Math.PI / 2 * 1.02), () => { g.set(M.PAINT, STEEL, .75, F.RIVET); for (const y of [10.4, 11.5, 12.6]) g.with([0, y, 1.25], null, () => g.box([3.6, .06, .55], .02)); for (const x of [-3.5, 0, 3.5]) g.with([x, 11.5, 1.25], null, () => g.box([.07, 1.2, .5], .02)); const r = rng(s + 9); for (let j = 0; j < 2; j++) for (let i = 0; i < 6; i++) if (r() < .85) g.set(M.PAINT, r.pick([C.blue, C.bone, C.orange, C.dark, C.green]), .8, F.RIVET).with([-2.95 + i * 1.18, 10.85 + j * 1.1, 1.25], null, () => g.box([r.r(.35, .5), .38, r.r(.35, .5)], .04)) }); for (const s of [-1, 1]) g.set(M.PAINT, BAY[1].paint, .75, F.RIVET).with([s * 7.6, 8.1, 1.0], qaxis(Z, -s * .75), () => g.box([1.5, 1.1, .75], .08)) },
  g => { round(g, 12, () => { g.set(M.STEEL, C.steel, .6).with([0, 10.95, .7], null, () => g.cyl(.52, 0, .5, 14, .06)); g.set(M.PAINT, BAY[2].paint, .7).with([0, 10.95, 1.2], null, () => g.cyl(.3, 0, .16, 8, .03)) }); g.set(M.STEEL, C.steel, .75, F.LINES).lathe([[11.5, .85], [11.5, 1.12], [11.95, 1.12], [11.95, .8]], 72, { crease: 2 }); g.set(M.STEEL, C.steel, .85); round(g, 48, () => g.detail(() => g.with([0, 12.06, .96], null, () => g.box([.26, .16, .13], .02)))) },
];
const S = 2.5; // the arms are this much bigger than a person would need
/** Everything that moves, as [name, builder]. */
export const moving = st => [
  ...[0, 1, 2, 3].map(i => ['jaw' + i, g => { g.set(M.PAINT, BAY[0].paint, .85, F.RIVET | F.LINES).with([0, .75, 0], null, () => g.box([2.35, .75, .62], .08)); g.set(M.STEEL, C.steel, .95); for (let j = 0; j < 5; j++) g.solid((x, y, z) => [-1.84 + j * .92 + x * (y > 0 ? .42 : .1), y > 0 ? .05 : -.62, z * (y > 0 ? .56 : .3)], .03); g.set(M.STEEL, C.steel, .25); for (const x of [-1.5, 0, 1.5]) g.with([x, 1.4, .1], qlook(Y), () => g.cyl(.25, 0, 2.0, 16)); g.set(M.HAZARD, C.yellow, .9).with([0, 1.52, 0], null, () => g.box([2.35, .1, .63], .02)) }]),
  ...[0, 1].map(i => ['armA' + i, g => { g.set(M.PAINT, C.orange, .8, F.RIVET); g.with([0, 0, 0], null, () => g.cyl(.62 * S / 2, -.4, .7, 22, .06)); g.set(M.PAINT, C.orange, .8, F.RIVET | F.LINES).solid((x, y, z) => [x * (y > 0 ? .34 : .22) * S, y > 0 ? .3 : -2.5 * S, z * (y > 0 ? .34 : .2) * S], .08); g.set(M.DARK, C.dark, .6).with([0, -2.5 * S, 0], qlook(X), () => g.cyl(.34 * S, -.34 * S, .34 * S, 20, .05)); g.set(M.RUBBER, C.black, .4).tube([[.9, -.3, .3], [1.3, -3, .4], [.9, -6, .3]], .15, 8, 1) }]),
  ...[0, 1].map(i => ['armB' + i, g => { g.set(M.PAINT, C.orange, .8, F.RIVET).solid((x, y, z) => [x * (y > 0 ? .22 : .13) * S, y > 0 ? .1 * S : -2.2 * S, z * (y > 0 ? .22 : .13) * S], .06); g.set(M.DARK, C.dark, .6).with([0, -2.3 * S, 0], qlook(Y), () => g.cyl(.17 * S, -.2 * S, .2 * S, 16)); g.set(M.STEEL, C.steel, .85); for (const a of [0, 2.09, 4.19]) g.with([0, -2.5 * S, 0], qaxis(Y, a), () => g.tube([[.2, 0, 0], [.8, -.5, 0], [.35, -1.4, 0]], .12, 7, .3)); g.set(M.LAMP, [1, .7, .3], .2).with([0, -2.1 * S, .4], null, () => g.box([.12, .12, .04], .02)) }]),
  // iris blades: each hangs on a pin in the ring and swings its tip across the mouth behind whatever went in
  ...Array.from({ length: 12 }, (_, i) => ['leaf' + i, g => { g.set(M.STEEL, [.34, .30, .22], .7, F.LINES | F.RIVET); const n = 5, at = (j, y) => { const a = j / n * .92, q = y > 0 ? 11.35 - .5 * j / n : 9.75 + .35 * (j / n) * (1 - j / n) * 4 * .3; return [-Math.sin(a) * q, Math.cos(a) * q - 10.95] }; for (let j = 0; j < n; j++) g.solid((x, y, z) => [...at(j + (x > 0 ? 0 : 1), y), z * .055], .015); g.set(M.PAINT, BAY[2].paint, .85); for (let j = 1; j < n; j++) g.solid((x, y, z) => { const a = (j + .5 + x * .22) / n * .92, q = y > 0 ? 10.75 : 10.55; return [-Math.sin(a) * q, Math.cos(a) * q - 10.95, .06 + z * .03] }, .01) }]),
];
export const still = (k, st, lamp) => g => { shell(g, k, st, lamp); fixed[k](g, st) };
/** The same shape at another size: a bigger bay is built of bigger plates, with paint and wear at their true scale. */
export function scaled(g, s) { if (s === 1) return g; const o = Object.assign(new Geo(), g); for (const k of ['pos', 'edge']) o[k] = g[k].map(x => x * s); o.uv = g.uv.map((x, i) => g.info[(i >> 1) * 4] === M.DECAL ? x : x * s); return o }

/** Pose the moving gear. `put(name, k, p, q)` takes places in the bay's own frame at size 1. */
export function pose(put, act, shut, spin, t) {
  const a = act[0]; for (let i = 0; i < 4; i++) { const q = qaxis(Z, (i + .5) / 4 * TAU), bite = a * (.75 + .55 * Math.sin(t * 6 + i * Math.PI)); put('jaw' + i, 0, qrot(q, [0, 10.55 - bite, 1.15]), q) }
  const w = act[1]; let tip = null; for (let i = 0; i < 2; i++) { const s = i ? 1 : -1, ph = t * .5 + spin[1] * .4 + i * 2.2, base = [s * 7.9, 8.4, 2.1], q1 = qmul(qaxis(Z, s * (.62 + .12 * Math.sin(ph * .7) - .35 * w)), qaxis(X, -.42 - .25 * w * Math.sin(ph * 1.3))); put('armA' + i, 1, base, q1); const el = vadd(base, qrot(q1, [0, -2.5 * S, 0])), q2 = qmul(q1, qmul(qaxis(Z, -s * (1.15 + Math.sin(ph) * (.1 + .3 * w))), qaxis(X, .5 + .3 * w))); put('armB' + i, 1, el, qmul(q2, qaxis(Y, ph * .5))); if (!i) tip = vadd(el, qrot(q2, [0, -2.7 * S, 0])) }
  const c = shut; for (let i = 0; i < 12; i++) { const q = qaxis(Z, i / 12 * TAU); put('leaf' + i, 2, qrot(q, [0, 10.95, .60 + .012 * (i % 2)]), qmul(q, qaxis(Z, .02 + c * .5))) }
  return tip }
