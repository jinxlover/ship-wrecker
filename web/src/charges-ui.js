// STAND-IN for what the page shows, plays and throws when a charge is involved. The rule itself is in src/charges.rs and
// belongs to Slate Cricket's branch, which had no page side yet when this was written. Take theirs in its place.
import { vmul } from './geo.js';
/** The line in the middle of the screen while the horn sounds: how long, and whether a bolt can see the player. */
export const hornText = s => s.horn > 0 ? `${Math.ceil(s.horn)}  ${s.open_to ? 'In sight of a bolt. Get behind steel' : 'Behind cover. Stay there'}` : '';
export const chargeRisk = b => b.risk === 5 ? 'Too close to a hot charge. This cut sets it off' : b.risk === 4 ? 'Too close to a charge' : '';
export const chargeSounds = {
  horn: () => ['alarm_heat', { suit: 1, gain: .9, duck: .3 }], lead: () => ['latch', { touch: .9 }], draw: () => ['shove', { touch: 1 }],
  cook: () => ['ignite', { size: 1, touch: .4, gain: .7 }], tick: () => ['click', { suit: 1 }],
  bolt: (e, S) => { const n = S.nth(e.pos); return n > 3 ? [] : [e.d > 45 ? 'boom_far' : 'boom_near', { size: 5, gain: [1, .6, .45, .35][n], rate: 1.25 - .06 * n, at: n * .035, duck: .5, touch: .5 }] },
};
export function chargeFx(fx, name, p, to) {
  if (name === 'cook') { fx.sparks(p, to, 6, 1.5, 1.5); fx.smoke(p, vmul(to, .3), 6, .25, .12) }
  if (name === 'bolt') { fx.flash = Math.max(fx.flash, .25); fx.shock = Math.max(fx.shock, 4); fx.glow(p, 5, [30, 16, 7], .35); fx.sparks(p, to, 46, 17, 5, 1.6); fx.smoke(p, [0, 0, 0], 10, .5, .1); fx.drops(p, to, 14, 5) }
}
