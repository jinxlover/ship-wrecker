// Models for the livestock carrier, by part name. Galvanised farm gear: pressed ribs, tube rails, slats and big stencils.
// Each stays inside the convex pieces from the game core, like every other model.
import { C } from './models.js';
import { M, F, rng, qaxis, qlook, qrot, cross } from './geo.js';
const X = [1, 0, 0], Y = [0, 1, 0], Z = [0, 0, 1], NX = [-1, 0, 0];
const P = p => ({ form: p[0], pos: p.slice(1, 4), rot: p.slice(4, 8), h: p.slice(8, 11), e: p.slice(11, 15) });
const each = (g, p, f) => p.prims.forEach((q, i) => { const r = P(q); g.with(r.pos, r.rot, () => f(r, i)) });
const dim = (c, k) => c.map(x => Math.min(1, x * k));
const srgb = h => [16, 8, 0].map(s => ((h >> s & 255) / 255) ** 2.2), straw = srgb(0x8a7441), board = srgb(0x6e5a3c), zinc = srgb(0xa3a9ab);
const word = (g, ctx, t, at, along, n, h, w, tint) => { const k = t && ctx.st.text(t); if (k) g.mark(k, at, along, n, Math.min(h, w / k.aspect), ctx.light(tint)) };

/** Rolled sheet tube with a raised seam every so often and a bolted flange at each end. */
function sheet(g, q, tint, step = .55, seg = 24) {
  const [a, b] = q.e, L = q.h[2], R = z => a + (b - a) * (z / L * .5 + .5), n = Math.max(1, Math.round(L * 2 / step));
  g.set(M.PAINT, zinc, .3, F.LINES).lathe([[0, -L], [a * .95, -L], [b * .95, L], [0, L]], seg);
  for (let i = 0; i <= n; i++) { const z = -L + .03 + i * (L * 2 - .06) / n, r = R(z), end = !i || i === n, w = end ? .025 : .012, k = end ? 1 : .985; g.set(end ? M.STEEL : M.PAINT, end ? C.steel : dim(zinc, .8), .35).lathe([[r * .94, z - w], [r * k, z - w * .8], [r * k, z + w * .8], [r * .94, z + w]], seg, { crease: 2 }) }
}
/** Boards across a ramp with a cleat on every one. Long side along `z`. */
function ramp(g, h) {
  const n = Math.max(4, Math.round(h[2] * 2 / .26)), s = h[2] * 2 / n; g.set(M.STEEL, C.dark, .7); for (const x of [-1, 1]) g.with([x * (h[0] - .03), 0, 0], null, () => g.box([.03, h[1], h[2]], .008));
  for (let i = 0; i < n; i++) { const z = -h[2] + (i + .5) * s; g.set(M.WOOD, dim(board, .8 + (i * 7 % 5) * .1), .8).with([0, -h[1] * .2, z], null, () => g.box([h[0] - .06, h[1] * .5, s * .5 - .008], .006)); g.set(M.STEEL, C.steel, .8).with([0, h[1] * .55, z], null, () => g.box([h[0] - .07, h[1] * .3, .022], .006)) }
}
const I = [0, 0, 0, 1], turn = (p, q, d) => qrot(p.rot || I, qrot(q ? q.rot : I, d)), NZ = [0, 0, -1], NY = [0, -1, 0];
/** A word along a round or square part, on four sides, the right way up on each. */
const around = (g, p, ctx, q, t, r, h, w, tint, z = 0) => { for (const n of [X, NX, Y, NY]) { const up = turn(p, q, cross(n, Z))[1]; word(g, ctx, t, [n[0] * r, n[1] * r, z], up >= -.01 ? Z : NZ, n, h, w, tint) } };
const gate = (g, p, ctx, make) => {
  const h = p.half, t = p.tint, y0 = -.34 * h[1]; make.Door(g, { ...p, name: '' }, ctx);
  for (const s of [-1, 1]) g.with([0, 0, s * h[2] * .75], qlook([0, 0, s]), () => { g.set(M.STEEL, C.steel, .7); for (const y of [-.74, -.6]) g.with([0, y * h[1], .014], null, () => g.box([h[0] * .9, .035, .014], .01)); g.set(M.PAINT, C.bone, .6).with([0, y0, .016], null, () => g.box([h[0] * .88, .115, .01], .003)); word(g, ctx, p.label, [0, y0, .026], X, Z, .19, h[0] * 1.62, C.bone) })
};
const long = (g, h, f) => h[0] >= h[1] ? g.with([0, 0, 0], qaxis(Y, Math.PI / 2), () => f([h[2], h[1], h[0]])) : g.with([0, 0, 0], qaxis(X, -Math.PI / 2), () => f([h[0], h[2], h[1]]));

export const stock = {
  'Pen gate': gate, 'Race door': gate, 'Cab door'(g, p, ctx, make) { return p.label ? gate(g, p, ctx, make) : make.Door(g, p, ctx) },
  /** A kick plate with rails over it. "Up" is towards the bow. */
  'Stall end'(g, p) { stock['Stall rail'](g, p) },
  'Stall rail'(g, p) {
    each(g, p, q => { const a = q.h[0] >= q.h[1] ? 0 : 1, L = q.h[a], H = q.h[2], at = (l, z) => a ? [0, l, z] : [l, 0, z], r = .026, n = Math.max(2, Math.round(L * 2 / 1.1));
      g.set(M.PAINT, zinc, .35, F.RIVET).with([0, 0, H * .45], null, () => g.box(a ? [.012, L - .02, H * .5] : [L - .02, .012, H * .5], .006)); g.set(M.STEEL, C.silver, .35);
      for (let i = 0; i <= n; i++) { const l = -L + .045 + i * (L * 2 - .09) / n; g.rod(at(l, H), at(l, -H), .034, 10); g.set(M.DARK, C.dark, .7).with(at(l, H - .012), null, () => g.box([.048, .048, .012], .004)); g.set(M.STEEL, C.silver, .35) }
      for (const z of [-.94, -.62, -.3]) g.rod(at(-L + .02, z * H), at(L - .02, z * H), r, 10) }) },
  'Feed trough'(g, p) {
    const [w, d, H] = p.half; g.set(M.STEEL, p.tint, .7, F.RIVET); for (const y of [-1, 1]) g.with([0, y * (d - .03), 0], null, () => g.box([w, .02, H], .008)); for (const x of [-1, 1]) g.with([x * (w - .02), 0, 0], null, () => g.box([.02, d - .05, H], .008)); g.set(M.STEEL, C.steel, .9, 0, .7).with([0, 0, H * .4], null, () => g.box([w - .04, d - .05, H * .6], .01));
    g.set(M.STEEL, p.tint, .8); const n = Math.round(w * 2 / .45); for (let i = 1; i < n; i++) g.rod([-w + i * w * 2 / n, -d + .03, -H + .02], [-w + i * w * 2 / n, d - .03, -H + .02], .016, 8); for (const y of [-1, 1]) g.rod([-w, y * (d - .03), -H + .025], [w, y * (d - .03), -H + .025], .025, 10);
    const r = rng(p.src * 5 + 1); g.detail(() => { for (let i = 0; i < 26; i++) g.set(M.CLOTH, dim(straw, r.r(.5, 1.1)), .5, 0, .7).with([r.r(-.9, .9) * w, r.r(-.75, .75) * d, -H * .21], qaxis(Z, r() * 3), () => g.box([.05, .006, .003], .001, { flat: true })) }) },
  'Stock ramp'(g, p) { long(g, p.half, h => g.with([0, 0, 0], qaxis(Z, Math.PI / 2), () => ramp(g, [h[0], h[1], h[2]]))) },
  'Loading ramp'(g, p) { each(g, p, q => ramp(g, q.h)) },
  /** Open at the outer end, with eight blades behind a guard. */
  'Fan drum'(g, p, ctx) { each(g, p, q => { const r = q.e[0], L = q.h[2]; g.set(M.PAINT, zinc, .3, F.LINES).lathe([[0, -L], [r * .97, -L], [r * .97, L * .96]], 40); g.set(M.DARK, C.dark, .6, 0, .7).lathe([[r * .93, -L * .2], [r * .93, L]], 40, { inside: true }); g.set(M.PAINT, C.yellow, .7).lathe([[r * .93, L], [r, L], [r, L * .9], [r * .96, L * .88]], 40, { crease: 2 });
    g.set(M.PAINT, dim(zinc, .75), .35); for (const z of [-.95, -.45, .1, .55]) g.lathe([[r * .96, z * L - .03], [r, z * L - .024], [r, z * L + .024], [r * .96, z * L + .03]], 40, { crease: 2 }); g.set(M.HOLE, C.black, .5, 0, .25).lathe([[0, -L * .18], [r * .93, -L * .2]], 32);
    g.set(M.STEEL, C.steel, .6).lathe([[0, L * .5], [r * .16, L * .46], [r * .2, L * .3], [r * .2, -L * .15]], 24); for (let i = 0; i < 8; i++) g.with([0, 0, L * .2], qaxis(Z, i * Math.PI / 4), () => g.with([r * .55, 0, 0], qaxis(X, .7), () => g.box([r * .36, .16, .012], .006)));
    g.detail(() => { g.set(M.STEEL, C.silver, .6); for (const k of [.25, .42, .59, .76]) g.lathe([[r * k - .012, L * .86], [r * k, L * .87], [r * k + .012, L * .86], [r * k, L * .85]], 36, { crease: 2 }); for (let i = 0; i < 6; i++) { const a = i / 6 * Math.PI * 2, c = Math.cos(a), s = Math.sin(a); g.bar([c * r * .12, s * r * .12, L * .84], [c * r * .95, s * r * .95, L * .84], .014, .02, .004) } });
    around(g, p, ctx, q, p.label, r * .972, .4, L * 1.2, p.tint, -L * .16) }) },
  'Air duct'(g, p) { each(g, p, q => sheet(g, q, p.tint, .8)) }, 'Feed chute'(g, p) { each(g, p, q => sheet(g, q, p.tint, 1.1, 18)) }, 'Feed spout'(g, p) { each(g, p, q => sheet(g, q, p.tint, .6, 16)) },
  'Feed hopper'(g, p, ctx) { each(g, p, q => { const L = q.h[2], [a, b] = q.e; sheet(g, q, p.tint, .7, 28); g.set(M.PAINT, dim(zinc, .75), .4); for (let i = 0; i < 8; i++) { const t = i / 8 * Math.PI * 2 + .2, c = Math.cos(t), s = Math.sin(t); g.bar([c * a * .955, s * a * .955, -L + .06], [c * b * .96, s * b * .96, L - .06], .022, .022, .005) } g.set(M.PAINT, C.yellow, .7).with([0, 0, -L + .02], null, () => g.lathe([[a * .5, -.03], [a * .56, -.03], [a * .56, .02], [a * .5, .02]], 24)); word(g, ctx, p.label, [0, 0, -L], NX, [0, 0, -1], .4, 1.1, p.tint) }) },
  /** Square boot with a hand quadrant, wound shut. */
  'Duct boot'(g, p, ctx) { const [w, a, b] = p.half; g.set(M.PAINT, zinc, .35, F.RIVET).box([w, a * .93, b * .93], .02); g.set(M.DARK, C.dark, .7); for (const x of [-1, 1]) g.with([x * (w - .025), 0, 0], null, () => g.box([.025, a, b], .006));
    g.set(M.PAINT, C.red, .7).with([w * .15, a * .93, 0], qlook(Y), () => { g.cyl(.03, 0, .07, 10); g.with([0, .08, .055], null, () => g.box([.022, .12, .012], .005)) }); word(g, ctx, p.label, [-w * .35, a * .93, 0], [0, 0, -1], Y, .2, b * 1.7, p.tint) },
  'Shearing stand'(g, p) { const [w, d, H] = p.half; g.set(M.STEEL, p.tint, .7); for (const x of [-1, 1]) for (const y of [-1, 1]) g.rod([x * (w - .05), y * (d - .05), H], [x * (w - .05), y * (d - .05), -H * .1], .035, 10); g.set(M.TREAD, C.steel, .8).with([0, 0, -H * .1], null, () => g.box([w, d, .03], .008)); g.set(M.STEEL, C.silver, .35); g.rod([w - .06, 0, 0], [w - .06, 0, -H], .04, 10); g.set(M.PAINT, C.yellow, .7); for (const y of [-1, 1]) g.rod([w - .06, y * .1, -H + .1], [w - .3, y * .16, -H + .1], .02, 8); g.set(M.RUBBER, C.rubber, .6).tube([[w - .06, .05, -H + .04], [w * .2, .3, -H * .6], [-w * .3, d - .1, -H * .16]], .016, 8, .1); g.set(M.STEEL, C.silver, .5).with([-w * .3, d - .12, -H * .18], null, () => g.box([.09, .04, .035], .01)) },
  'Hose reel'(g, p) { each(g, p, q => { const r = q.e[0], L = q.h[2]; g.set(M.PAINT, p.tint, .7); for (const s of [-1, 1]) { g.with([0, 0, s * (L - .03)], null, () => g.lathe([[r * .82, -.02], [r, -.02], [r, .02], [r * .82, .02]], 28, { crease: 2 })); for (let i = 0; i < 5; i++) { const a = i / 5 * Math.PI * 2, c = Math.cos(a), k = Math.sin(a); g.bar([c * .06, k * .06, s * (L - .03)], [c * r * .85, k * r * .85, s * (L - .03)], .02, .014, .004) } } g.set(M.DARK, C.dark, .6).cyl(.07, -L, L, 12); const n = Math.round(L * 1.7 / .075); for (const [k, m] of [[.72, 0], [.6, .5]]) for (let i = 0; i < n; i++) { const z = -L * .85 + (i + m) * .075; g.set(M.RUBBER, i % 9 ? C.rubber : C.red, .6).lathe([[r * k - .034, z], [r * k, z + .032], [r * k + .034, z], [r * k, z - .032]], 24) } }) },
  'Calving box'(g, p, ctx) { const [w, d, H] = p.half; g.set(M.STEEL, C.dark, .7); for (const x of [-1, 1]) for (const y of [-1, 1]) g.with([x * (w - .04), y * (d - .04), 0], null, () => g.box([.04, .04, H], .008)); g.set(M.HOLE, C.black, .5, 0, .3).box([w - .07, d - .07, H - .04], .01); const n = 5, s = H * 2 / n; for (let i = 0; i < n; i++) { const z = -H + (i + .5) * s; g.set(M.PAINT, dim(p.tint, .85 + (i % 3) * .08), .75); for (const y of [-1, 1]) g.with([0, y * (d - .02), z], null, () => g.box([w - .06, .016, s * .4], .006)); for (const x of [-1, 1]) g.with([x * (w - .02), 0, z], null, () => g.box([.016, d - .06, s * .4], .006)) } g.set(M.RUBBER, C.rubber, .8).with([0, 0, H - .03], null, () => g.box([w - .05, d - .05, .025], .01)); g.set(M.STEEL, C.steel, .7); for (let i = 0; i < 6; i++) { const x = (w - .08) * (i / 2.5 - 1); g.rod([x, -d + .05, -H + .03], [x, d - .05, -H + .03], .022, 8) } for (const y of [-1, 1]) word(g, ctx, p.label, [0, y * (d - .004), -H + s * .5], y > 0 ? NX : X, [0, y, 0], .16, 1, p.tint) },
  /** Burner tube: the fuel pipe of every ship, under a bent reflector. */
  'Tube heater'(g, p, ctx, make) { make.Pipe(g, p, ctx); const q = P(p.prims[0]), r = q.e[0]; g.with(q.pos, q.rot, () => { const L = q.h[2]; g.set(M.STEEL, C.silver, .5); for (let i = 0; i < 4; i++) { const z = -L + (i + .5) * L / 2; g.with([-r * 1.25, 0, z], null, () => g.box([.008, r * 1.5, L / 4 - .02], .003)) } }) },
  /** The piece the yard's clamps are on: a yellow band and the words on two sides. */
  'Held post'(g, p, ctx, make) { make.Beam(g, p, ctx); each(g, p, q => { const r = q.e[0] || Math.min(q.h[0], q.h[1]), k = r + .012; for (const z of [-.62, .62]) g.set(M.HAZARD, C.yellow, .5).with([0, 0, z], null, () => g.box([k, k, .07], .008)); g.set(M.PAINT, C.yellow, .6).with([0, 0, 0], null, () => g.box([k, k, .55], .008)); for (const [a, n] of [[[0, 0, -1], X], [Z, NX], [Z, Y], [Z, [0, -1, 0]]]) word(g, ctx, p.label, n.map(x => x * (k + .002)), a, n, .16, 1.02, C.yellow) }) },
  'Wash tank'(g, p, ctx, make) { make.Tank(g, p, ctx); each(g, p, q => around(g, p, ctx, q, p.label, q.e[0] * .985, .26, q.h[2] * 1.3, p.tint)) },
  'Waste tank'(g, p, ctx, make) { stock['Wash tank'](g, p, ctx, make) },
  'Engine mount'(g, p, ctx, make) { make.Beam(g, p, ctx); const h = p.half; if (ctx.which === 5) for (const x of [-1, 1]) { word(g, ctx, p.label, [x * h[0], 0, 0], x > 0 ? NZ : Z, [x, 0, 0], .24, h[2] * 1.7, p.tint); word(g, ctx, p.label, [0, x * h[1], 0], X, [0, x, 0], .24, 1.4, p.tint) } },
  /** A metre-high pen number painted on the lining, inside. */
  'Pen side'(g, p, ctx, make) { make.Skin(g, p, ctx); const z = ctx.home(p)[2], n = z < -3.3 ? '1' : z < 0 ? '2' : '3', q = P(p.prims[0]); if (p.burnt || q.form !== 1) return; const k = ctx.st.text(n, 100), up = turn(p, null, X)[1]; if (k) g.mark(k, [0, q.h[1] - .072, 0], up > 0 ? NZ : Z, NY, 1, [.12, .13, .13]) },
  /** The ceiling of pen 2 says what the blue wheel beside it is for. */
  'Pen floor'(g, p, ctx, make) { make.Bulkhead(g, p, ctx); const z = ctx.home(p)[2]; if (z > -2 || p.burnt) return; g.with([0, 0, 0], p.rot && [-p.rot[0], -p.rot[1], -p.rot[2], p.rot[3]], () => { g.set(M.PAINT, C.bone, .5).with([-1.08, -.36, .092], null, () => g.box([.72, .13, .012], .004)); word(g, ctx, 'DUMP VALVE', [-1.08, -.36, .105], X, Z, .2, 1.3, C.bone) }) },
  'Blower'(g, p, ctx, make) { make.Pump(g, p, ctx); const h = p.half; g.with([h[0] * .2, 0, -h[2]], null, () => { g.set(M.DARK, C.dark, .6).lathe([[h[0] * .3, 0], [h[0] * .62, 0], [h[0] * .62, .03], [h[0] * .3, .03]], 24); g.set(M.HOLE, C.black, .5, 0, .2).with([0, 0, .001], qlook([0, 0, -1]), () => g.lathe([[0, 0], [h[0] * .55, 0]], 20)) }) },
};
