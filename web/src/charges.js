// STAND-IN for what Slate Cricket's branch will bring: how fitted charges look, sound and warn in the browser.
// The rule itself is in src/charges.rs. Drop this file when that branch has its own.
/** Sounds, made from ones the game already has. */
export const EVENTS = {
  lead: e => ['latch', { touch: .9, rate: e.m > .5 ? 1.15 : .95 }],
  draw: () => [['valve', { touch: 1, rate: .8 }], ['latch', { touch: .8, at: .18 }]],
  cook: () => [['spark', { size: 1.4 }], ['alarm_heat', { suit: 1, gain: .7 }]],
  tick: () => ['click', { suit: 1, rate: 1.5 }],
  horn: () => ['alarm_fire', { size: 6, touch: .4 }],
  bolt: () => [['boom_near', { size: 4, gain: .8, duck: .5, touch: .5 }], ['hit_steel_h', { size: 3 }]],
};
/** Line under the crosshair when the blade lies too close to a charge. */
export const risk = k => k === 5 ? 'Charge is hot. This cut sets it off' : k === 4 ? 'Too close to a charge' : '';
/** Smoke and flash. Returns true when it was ours. */
export function effect(fx, name, p, to) {
  if (name === 'cook') { fx.sparks(p, to, 10, 3, 1.4); fx.smoke(p, [0, .4, 0], 10, .3, .35, 3.2, .5); fx.glow(p, 1.1, [6, 2, .5], .5) }
  else if (name === 'bolt') { fx.sparks(p, to, 40, 11, 3); fx.glow(p, 2.4, [14, 7, 2], .3); fx.smoke(p, [0, 0, 0], 8, .5) }
  else if (name === 'tick') fx.glow(p, .5, [5, .8, .3], .12);
  else if (name === 'lead' || name === 'draw') fx.glow(p, .5, [.5, 2.4, 1.5], .3);
  else return false;
  return true;
}
