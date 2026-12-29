// How the skin of a giant is laid: real plates in uneven sizes with a dark joint between them, each section in the way of
// its own time, and on it only what the rooms below have a use for.
import { M, F } from './geo.js';
const shade = (c, k) => c.map(x => Math.min(1, x * k));

/** By section of the ship: widest and longest plate, riveted or welded, how far the shades differ, ribs on the outside, and fittings. */
const MADE = [
  { w: 1.9, l: 2.8, rivet: true, vary: .2, has: ['rail', 'tie', 'patch'], most: 2 }, // the first bow
  { w: 2.4, l: 6.5, vary: .07, has: ['rail', 'vent', 'tie'], most: 1 }, // homes
  { w: 2.4, l: 6.5, vary: .07, has: ['vent', 'rail', 'hatch'], most: 1 }, // the long table
  { w: 2.7, l: 3.3, rivet: true, vary: .2, has: ['patch', 'patch', 'tie', 'patch'], most: 3 }, // the chapel
  { w: 2.2, l: 3.2, vary: .1, ribs: 1.5, has: ['duct', 'box', 'duct'], most: 2 }, // the waist
  { w: 3.6, l: 8, vary: .05, has: ['tie', 'hatch', 'box'], most: 1 }, // the boat hall
  { w: 2.6, l: 3.4, rivet: true, vary: .14, ribs: 3, has: ['vent', 'duct', 'patch', 'vent'], most: 2 }, // the stokers' deck
  { w: 2, l: 3, rivet: true, vary: .12, has: ['duct', 'box', 'vent'], most: 2 }, // the engine house
];
export const made = sec => MADE[sec] || MADE[5];

/** Cover the top of a panel. e, h: the piece as it is. oe, oh, off: the whole panel, and where the piece lies on it, so a cut moves no joint. */
export function plates(g, sec, tint, e, h, oe, oh, off, r, top) {
  const k = made(sec), W = Math.max(...oe.map(Math.abs)), list = [], gap = .011, z0 = -h[2], z1 = h[2], L = z => e[0] + (e[2] - e[0]) * (z / h[2] * .5 + .5), R = z => e[1] + (e[3] - e[1]) * (z / h[2] * .5 + .5);
  const split = (x0, x1, a, b, deep) => { const w = x1 - x0, l = b - a; if (deep > 6 || w <= k.w && l <= k.l) { list.push([x0, x1, a, b]); return } const c = .36 + r() * .28; if (w / k.w > l / k.l) { split(x0, x0 + w * c, a, b, deep + 1); split(x0 + w * c, x1, a, b, deep + 1) } else { split(x0, x1, a, a + l * c, deep + 1); split(x0, x1, a + l * c, b, deep + 1) } };
  split(-W, W, -oh[2], oh[2], 0);
  for (const [x0, x1, a, b] of list) {
    const t = shade(tint, 1 + (r() - .5) * 2 * k.vary), wear = .18 + r() * r() * .4, y = top - r() * .006, A = Math.max(a - off[2] + gap, z0 + .004), B = Math.min(b - off[2] - gap, z1 - .004); if (B - A < .05) continue;
    const l = z => Math.max(x0 - off[0] + gap, L(z) + .004), q = z => Math.min(x1 - off[0] - gap, R(z) - .004), P = [l(A), q(A), l(B), q(B)]; if (P[1] - P[0] < .05 || P[3] - P[2] < .05) continue;
    g.set(M.PAINT, t, wear, k.rivet ? F.RIVET | F.TURN : F.TURN).quad([P[2], y, B], [P[3], y, B], [P[1], y, A], [P[0], y, A], true) }
  if (k.ribs) for (let z = -oh[2] + k.ribs / 2; z < oh[2]; z += k.ribs) { const c = z - off[2]; if (c < z0 + .06 || c > z1 - .06) continue; g.set(M.PAINT, shade(tint, .8), .7).with([(L(c) + R(c)) / 2, top + .02, c], null, () => g.box([(R(c) - L(c)) / 2 - .01, .024, .035], .006, { flat: true })) }
}
