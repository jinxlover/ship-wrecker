// STAND-IN. The acid rule belongs to the Iron Laundry branch (`src/acid.rs`). That branch had no drawing for it when this was written.
// When it has one, delete this file and its calls in main.js and ui.js, and use theirs.
import { vadd, vmul, vsub, len } from './geo.js';
const WET = [.42, .40, .035], SHINE = [.55, .6, .16];
/** Loose beads, beads that sit and eat, and the drip at every joint that still has acid behind it. The drip shows which way the slot points. */
export function acid(s, fx, cam, dt, t) {
  if (!s.acid) return; const e = fx.e;
  const blob = (p, r, i, k = 1) => { const w = .12 * Math.sin(t * 2.3 + i * 1.7), d = [r * (.18 + w), r * (.1 - w), r * w]; e.card(4, vsub(p, d), r * (1 - w * .4), vadd(p, d), r * (1 + w * .4), vmul(WET, k), 1, 0, 1); const q = vadd(p, vmul(vsub(cam.eye, p), r * 1.05 / Math.max(.3, len(vsub(cam.eye, p))))); e.card(3, vadd(q, vmul(cam.up, r * .4)), r * .45, vadd(q, vmul(cam.up, r * .4)), r * .45, SHINE) };
  s.acid.beads.forEach(([x, y, z, r, on], i) => { const p = [x, y, z]; if (on < 0) { blob(p, r, i); return } blob(p, r * (1 - on * .75), i, 1 - on * .6); if (fx.every('ac' + i, 9, dt)) fx.smoke(p, [0, .12, 0], 1, .16, .5, 1.5, .4) });
  if (!s.menu) for (const [i, w] of s.acid.weep.entries()) { const p = w.slice(0, 3), d = w.slice(3, 6); if (len(vsub(p, cam.eye)) > 22) continue; const u = (t * .32 + i * .37) % 1, k = Math.min(1, u * 1.7), out = Math.max(0, u - .6) * 1.6; const c = vadd(p, vmul(d, -.02 + out)); blob(c, .05 * Math.sqrt(k) * (1 - out * .9), i); if (w[6]) blob(vadd(p, vmul(d, -.04)), .045, i + 3) }
}
/** What acid sounds and looks like, in terms the page already has. */
export function acidEvent(ev, fx) {
  const [n, x, y, z, m] = ev, p = [x, y, z]; if (n === 'soda') { fx.smoke(p, [0, 0, 0], 40, .9, .85, 3, .6); return ['burst', x, y, z, .4, 0] }
  if (n === 'spray') { fx.smoke(p, [0, 0, 0], 6, .2, .5, 1, .3); return ['leak', x, y, z, m, 0] } if (n === 'acid') { fx.smoke(p, [0, 0, 0], 3, .16, .55, 1.4, .4); return ['leak', x, y, z, .3, 0] }
  if (n === 'blow') return ['vent', x, y, z, 1, 0]; if (n === 'splash') return ['hurt', x, y, z, 1, 0]; return ev
}
/** Lines for the display: what is still full, and what the blade would open. */
export const acidLeft = s => !s.acid ? [] : [...['top', 'bottom'].map((n, i) => s.acid.pipes[i] ? [`Acid in the ${n} pipes`] : 0), s.acid.legs ? [`Dead legs still full: ${s.acid.legs}`] : 0].filter(Boolean);
export const acidRisk = r => r === 5 ? 'Full acid pipe. Blow it clear first' : r === 4 ? 'Dead leg, still full. Mind where the slot points' : '';
export const acidWarn = s => s.acid && s.acid.burn > 0 ? 'Acid on your suit. Get clear of it' : '';
