// Models that only the Grave Courtesy has: machined armour, empty gun drums, brass serial plates.
// `own` is asked first for every part of that ship; whatever it does not know is drawn like on any other ship.
import { M, F, mix, vadd, vsub, vmul, unit, len, cross, qrot, qmul, qaxis, qlook, rng } from './geo.js';
import { COURTESY } from './ships.js';
const srgb = h => [16, 8, 0].map(s => ((h >> s & 255) / 255) ** 2.2);
const K = { sage: srgb(0xaab39d), deep: srgb(0x8d977f), steel: srgb(0x9aa0a6), bright: srgb(0xc3c7c8), dark: srgb(0x33373a), black: srgb(0x17191b), brass: srgb(0xb8913c), lead: srgb(0x8a3a26), white: srgb(0xe6e2d3), edge: srgb(0xa8391f), wood: srgb(0x7a5230), rubber: srgb(0x202224), egg: srgb(0xa9c0bd), glow: srgb(0xe8b25a) };
const X = [1, 0, 0], Y = [0, 1, 0], Z = [0, 0, 1], NZ = [0, 0, -1];
const P = p => ({ form: p[0], pos: p.slice(1, 4), rot: p.slice(4, 8), h: p.slice(8, 11), e: p.slice(11, 15) });
const back = q => [-q[0], -q[1], -q[2], q[3]];
const each = (g, p, f) => p.prims.forEach((q, i) => { const r = P(q); g.with(r.pos, r.rot, () => f(r, i)) });
/** Level reading direction on a face, in the frame of a piece turned by `q`. */
const level = (q, n) => { const w = qrot(q, n), l = cross(Y, w); return len(l) < .2 ? null : qrot(back(q), unit(l)) };

/** What each room is lined with. Upper hull: enamel, quilted cloth, foil. Lower hull: dark enamel, wood, foil. */
export function room(home, r) {
  const [, y, z] = home, k = r();
  if (z > 2.4) return [M.FOIL, k < .6 ? srgb(0xb9b39c) : srgb(0xb8bcc0), .5, 0, .8];
  if (z > -2.4) return y > 0 ? [M.CLOTH, k < .3 ? srgb(0x5d6c78) : srgb(0x4c5b68), .35, 0, .9] : [M.WOOD, k < .5 ? srgb(0x86603a) : srgb(0x75512f), .25, 0, .9];
  return y > 0 ? [M.PAINT, k < .2 ? srgb(0x93aeac) : srgb(0xa9c0bd), .25, F.RIVET | F.LINES, .9] : [M.PAINT, k < .2 ? srgb(0x3d5c4e) : srgb(0x2f4a3f), .25, F.RIVET | F.LINES, .95];
}
/** Brass plate with a number and four screws, standing on a face with normal `n`. */
function serial(g, ctx, p, at, along, n, w) {
  const h = w * .5, y = cross(n, along), k = ctx.st.text(`OO ${String(6200 + p.src * 7).padStart(4, '0')}`, 40); const to = (a, b, c) => vadd(at, vadd(vadd(vmul(along, a * w), vmul(y, b * h)), vmul(n, c)));
  g.with(at, qlook(n, y), () => { g.set(M.COPPER, K.brass, .35).with([0, 0, .006], null, () => g.box([w, h, .007], .003)) });
  g.mark(k, to(0, .1, .014), along, n, h * .95, K.black); g.detail(() => { g.set(M.STEEL, K.bright, .6); for (const a of [-.86, .86]) for (const b of [-.72, .72]) g.bolt(to(a, b, .012), n, w * .045) });
}
/** The pull on a charge's lead. */
function pull(g, p, r, z) { const c = [], b = p.on ? [0, 0, z + .13] : [r * .78, 0, z + .03]; g.set(M.PAINT, p.on ? srgb(0xe0a21c) : K.white, .3).rod(p.on ? [0, 0, z] : [-r * .1, 0, z + .03], b, .016, 8); for (let i = 0; i <= 14; i++) { const w = i / 14 * 6.2832; c.push(p.on ? [Math.cos(w) * .036, 0, b[2] + .03 + Math.sin(w) * .036] : [b[0] + .03 + Math.cos(w) * .036, Math.sin(w) * .036, b[2]]) } g.tube(c, .011, 6, .001) }
const stud = (g, at, r) => { g.set(M.STEEL, K.bright, .6).with(at, qlook(Y), () => g.cyl(r * 1.7, 0, .014, 20, .004)); g.set(M.STEEL, K.steel, .7).bolt(vadd(at, [0, .012, 0]), Y, r) };
/** One leaf of a slab: three milled steps, the top one painted. */
function leaf(g, q, tint, cut = .07) {
  const h = q.h, e = q.form === 1 ? q.e : [-h[0], h[0], -h[0], h[0]], t = h[1], lay = (y0, y1, d, mat, col, wear, bev) => g.with([0, (y0 + y1) / 2, 0], null, () => { g.set(mat, col, wear, mat === M.PAINT ? 0 : F.TURN); g.plate([e[0] + d, e[1] - d, e[2] + d, e[3] - d], [0, (y1 - y0) / 2, h[2] - d], bev) });
  lay(-t, t * .1, 0, M.PAINT, K.dark, .6, .01); lay(t * .1, t * .55, cut * .45, M.STEEL, K.bright, .35, .018); lay(t * .55, t, cut, M.PAINT, tint, .5, .022);
  return e;
}
function slab(g, p, ctx) {
  const big = p.name === 'Roof slab', bow = p.name === 'Bow slab', text = big ? '' : bow ? 'F-62' : p.param[1] === 3 ? 'OLLERBY ORDNANCE' : `SLAB ${String(p.param[3]).padStart(2, '0')}`;
  each(g, p, (q, i) => {
    // the roof slab's skirts: striped along the foot, and they say what is behind them
    if (i > 1) { const h = q.h, s = Math.sign(q.pos[0]); g.set(M.PAINT, K.edge, .3).box([h[0] * .8, h[1], h[2]], .01); g.set(M.HAZARD, srgb(0xc98f1e), .5).with([0, -h[1] * .72, 0], null, () => g.box([h[0], h[1] * .26, h[2] * .995], .006)); g.mark(ctx.st.text('CHARGE BELOW', 72), [s * h[0] * .82, h[1] * .28, 0], [0, 0, -s], [s, 0, 0], h[1] * .95, K.white); return }
    const e = leaf(g, q, i % 2 && !big ? K.deep : K.sage), h = q.h, a = level(q.rot, Y) || Z, up = cross(Y, a), mid = z => (mix(e[0], e[2], z / h[2] * .5 + .5) + mix(e[1], e[3], z / h[2] * .5 + .5)) / 2, wide = z => (mix(e[1], e[3], z / h[2] * .5 + .5) - mix(e[0], e[2], z / h[2] * .5 + .5)) / 2;
    for (const s of [-1, 1]) for (const k of [-.62, .62]) { const z = s * (h[2] - .24); stud(g, [mid(z) + k * wide(z), h[1], z], .038) }
    const upper = !big && qrot(q.rot, Y)[1] > 0;
    if (text && i === 0) { const k = ctx.st.text(text, 72), hh = Math.min(.42, h[2] * 1.5 / k.aspect, h[0] * .8); if (upper) g.mark(k, [mid(0), h[1], 0], a, Y, hh, bow ? K.white : [.03, .035, .03]) }
    if (i === (big ? 0 : 1)) { const z = -h[2] * .35; serial(g, ctx, p, [mid(z), h[1], z], a, Y, .2) }
    // lifting eyes and a milled slot with a witness line
    g.detail(() => { for (const z of [.24 - h[2], h[2] - .24]) { g.set(M.STEEL, K.dark, .7).tube([[mid(z) - .07 * up[0], h[1], z - .07 * up[2]], [mid(z) - .07 * up[0], h[1] + .075, z - .07 * up[2]], [mid(z) + .07 * up[0], h[1] + .075, z + .07 * up[2]], [mid(z) + .07 * up[0], h[1], z + .07 * up[2]]], .016, 6, .05) } g.set(M.HOLE, K.black, .5, 0, .3); for (const s of [-1, 1]) g.with([mid(0) + s * wide(0) * .8, h[1] + .001, 0], null, () => g.box([.012, .002, h[2] * .5], .001, { flat: true })) });
  });
}
const own = {
  'Armour slab': slab, 'Bow slab': slab, 'Roof slab': slab,
  'Slot frame'(g, p, ctx) { each(g, p, (q, i) => { const h = q.h; g.set(M.STEEL, K.bright, .4, F.TURN).box(h, .025); g.set(M.PAINT, K.edge, .6); const inw = i < 2 ? [Math.sign(-q.pos[0]), 0, 0] : [0, 0, Math.sign(-q.pos[2])]; g.with(vadd(vmul(inw, i < 2 ? h[0] : h[2]), [0, 0, 0]), null, () => g.box(i < 2 ? [.006, h[1] * .7, h[2] * .78] : [h[0] * .96, h[1] * .7, .006], .003)); for (const s of [-1, 1]) { const n = 5; for (let k = 0; k < n; k++) { const u = (k / (n - 1) - .5) * 1.7, at = i < 2 ? [0, s * h[1], u * h[2]] : [u * h[0], s * h[1], 0]; g.set(M.STEEL, K.steel, .6).bolt(at, [0, s, 0], .028) } } }) },
  'Drum wall'(g, p, ctx) { each(g, p, (q, i) => { const h = q.h; g.with([0, h[1] * .3, 0], null, () => g.set(M.PAINT, K.sage, .55, F.RIVET).box([h[0], h[1] * .7, h[2]], .012)); g.with([0, -h[1] * .7, 0], null, () => g.set(M.PAINT, K.white, .7, F.LINES).box([h[0] - .02, h[1] * .3, h[2] - .02], .006)); g.set(M.STEEL, K.bright, .4); for (const s of [-1, 1]) g.with([0, h[1], s * (h[2] - .07)], null, () => g.box([h[0], .012, .05], .006)); for (const s of [-1, 1]) for (const x of [-.6, .6]) g.bolt([x * h[0], h[1] + .012, s * (h[2] - .07)], Y, .022);
      if (i === 1) { const a = level(q.rot, Y) || X; g.mark(ctx.st.text(p.pos[2] < 0 ? 'GUN 1' : 'GUN 2', 72), [0, h[1], .0], a, Y, .19, K.black); serial(g, ctx, p, vadd([0, h[1], 0], vmul(cross(Y, a), -.45)), a, Y, .16) } }) },
  'Gun ring'(g, p) { const q = P(p.prims[0]), r = q.e[0], L = q.h[2]; for (const s of [-1, 1]) { g.set(M.STEEL, K.bright, .35, F.LINES).lathe(s > 0 ? [[r * .78, L * .2], [r * .78, L], [r * .96, L], [r, L * .7]] : [[r, -L * .7], [r * .96, -L], [r * .78, -L], [r * .78, -L * .2]], 48, { crease: 2 }); g.set(M.DARK, K.dark, .5).lathe(s > 0 ? [[r * .78, L * .2], [0, L * .2]] : [[0, -L * .2], [r * .78, -L * .2]], 40) }
    g.set(M.COPPER, K.brass, .4).lathe([[r, -L * .7], [r * 1.0, -L * .25], [r * .94, -L * .2], [r * .94, L * .2], [r, L * .25], [r, L * .7]], 48, { crease: 2 });
    g.detail(() => { for (let i = 0; i < 36; i++) { const a = i / 36 * 6.2832, c = Math.cos(a), s = Math.sin(a); g.set(M.STEEL, K.steel, .6); for (const e of [-1, 1]) g.with([c * r * .755, s * r * .755, e * L * .6], qaxis(Z, a), () => g.box([.03, .03, L * .36], .006)); if (i % 3 === 0) for (const e of [-1, 1]) g.bolt([c * r * .88, s * r * .88, e * L], [0, 0, e], .024) } }); g.set(M.HOLE, K.black, .5, 0, .2); for (const s of [-1, 1]) g.with([0, 0, s * L * .21], null, () => g.cyl(r * .2, -.005, .005, 20, .001)) },
  'Gun cradle'(g, p, ctx) { each(g, p, (q, i) => { const h = q.h; if (i === 0) { g.set(M.PAINT, K.deep, .6, F.LINES).cyl(q.e[0], -h[2], h[2], 28, .03, q.e[1]); return g.fine(() => { for (let k = 0; k < 10; k++) { const a = k / 10 * 6.2832; g.set(M.STEEL, K.bright, .5).bolt([Math.cos(a) * .4, Math.sin(a) * .4, h[2]], Z, .022) } }) }
      // a cheek with its bearing open: the gun is gone
      const s = Math.sign(q.pos[2]); g.set(M.PAINT, K.deep, .6); g.span([-h[0], -h[1], -h[2]], [h[0], h[1] * .1, h[2]], .02); for (const x of [-1, 1]) g.solid((a, b, c) => [x > 0 ? (a < 0 ? .17 : b > 0 ? h[0] * .7 : h[0]) : (a > 0 ? -.17 : b > 0 ? -h[0] * .7 : -h[0]), b > 0 ? h[1] : h[1] * .1, c * h[2]], .015); g.set(M.COPPER, K.brass, .3).with([0, h[1] * .62, 0], null, () => g.lathe([[.17, -h[2] * 1.05], [.17, h[2] * 1.05]], 20, { inside: true, from: Math.PI, to: 6.2832 })); g.set(M.STEEL, K.bright, .5); for (const x of [-1, 1]) g.bolt([x * .2, h[1], 0], Y, .024); if (s > 0) serial(g, ctx, p, [0, -h[1] * .55, h[2]], X, Z, .13) }) },
  'Drum tie'(g, p) { const q = P(p.prims[0]), r = q.e[0], L = q.h[2]; g.with(q.pos, q.rot, () => {
    // a forged foot at each end, flat on the hull and reaching in over the frame
    const inw = qrot(back(qmul(p.rot, q.rot)), [-Math.sign(p.pos[0]), 0, 0]); for (const s of [-1, 1]) { g.set(M.STEEL, K.steel, .7, F.TURN); g.with(vadd(vmul(inw, .1), [0, 0, s * (L + .012)]), qlook(Z, inw), () => g.box([.13, .24, .024], .01)); g.with(vadd(vmul(inw, .15), [0, 0, s * (L - .09)]), qlook(Z, inw), () => g.box([.022, .14, .09], .008)); g.set(M.STEEL, K.bright, .5); for (const u of [.12, .28]) for (const w of [-1, 1]) g.bolt(vadd(vadd(vmul(inw, u), vmul(cross(Z, inw), w * .085)), [0, 0, s * (L - .012)]), [0, 0, -s], .02) }
 g.set(M.STEEL, K.bright, .35, F.LINES).cyl(r * .62, -L, L, 18, .01); for (const s of [-1, 1]) { g.set(M.STEEL, K.steel, .7).lathe(s > 0 ? [[r * .6, L * .72], [r * .95, L * .74], [r * .95, L * .99], [r * .6, L]] : [[r * .6, -L], [r * .95, -L * .99], [r * .95, -L * .74], [r * .6, -L * .72]], 6, { crease: 2 }) } g.detail(() => { g.set(M.STEEL, K.dark, .5); for (let i = -9; i <= 9; i++) if (Math.abs(i) > 3) g.with([0, 0, i * L * .062], null, () => g.lathe([[r * .62, -.012], [r * .7, 0], [r * .62, .012]], 14)) }) }) },
  'Charge board'(g, p, ctx) { const h = p.half; g.set(M.PAINT, K.dark, .5).box(h, .02); g.set(M.STEEL, K.bright, .4).with([0, 0, -h[2]], null, () => g.box([h[0] * .94, h[1] * .94, .008], .004)); g.mark(ctx.st.text('6 FITTED', 72), [0, h[1] * .66, -h[2] - .008], [-1, 0, 0], NZ, h[1] * .46, K.edge); for (const [k, t] of ['DRUMS 2', 'ROOF 1', 'STORE 1', 'DECKS 2'].entries()) { const m = ctx.st.text(t, 60), w = h[1] * .23; g.mark(m, [h[0] * .86 - w * m.aspect / 2, h[1] * (.22 - .34 * k), -h[2] - .008], [-1, 0, 0], NZ, w, K.white) } for (let i = 0; i < 6; i++) { const r = [0, 0, 1, 2, 3, 3][i], x = -.13 - (i === 1 || i === 5 ? .09 : 0), y = h[1] * (.22 - .34 * r); g.set(M.COPPER, K.brass, .4).with([x, y, -h[2] - .008], qlook(NZ), () => g.cyl(.03, 0, .02, 18, .006)); g.set(M.DARK, srgb(0x4a1c14), .2).with([x, y, -h[2] - .026], qlook(NZ), () => g.cyl(.018, 0, .02, 14, .006)) } },
  'Sight glass'(g, p, ctx) { const h = p.half; g.set(M.PAINT, K.sage, .5).box([h[0], h[1], h[2] * .82], .04); g.with([0, 0, -h[2] * .82], qlook(NZ), () => { g.set(M.COPPER, K.brass, .35).lathe([[h[0] * .86, 0], [h[0] * .9, .05], [h[0] * .72, .06], [h[0] * .7, .0]], 32, { crease: 2 }); g.set(M.DARK, K.black, .2).lathe([[h[0] * .7, .01], [0, -.05]], 28); g.set(M.SCREEN, [.10, .18, .22], .1).with([0, 0, -.0], null, () => g.ball([h[0] * .68, h[0] * .68, .035], 24)) }); g.set(M.STEEL, K.bright, .5); for (const x of [-1, 1]) for (const y of [-1, 1]) g.bolt([x * h[0] * .8, y * h[1] * .8, -h[2] * .82], NZ, .02); serial(g, ctx, p, [0, 0, h[2] * .82], X, Z, .14) },
  'Sight bar'(g, p) { const q = P(p.prims[0]), r = q.e[0], L = q.h[2]; g.with(q.pos, q.rot, () => { g.set(M.PAINT, K.sage, .5, F.LINES).cyl(r * .9, -L, L, 24, .02); g.set(M.STEEL, K.bright, .4); for (const z of [-.93, -.45, -.14, .14, .45, .93]) g.lathe([[r * .88, z * L - .06], [r, z * L - .05], [r, z * L + .05], [r * .88, z * L + .06]], 24, { crease: 2 }); g.set(M.PAINT, K.edge, .4); for (const z of [-.7, .7]) g.lathe([[r * .905, z * L - .1], [r * .905, z * L + .1]], 24) }) },
  'Shell rack'(g, p) { const h = p.half, n = 5; g.set(M.WOOD, K.wood, .5); for (const y of [-1, -.02, 1]) g.with([0, y * (h[1] - .035), 0], null, () => g.box([h[0], .035, h[2]], .008)); for (const z of [-1, 1]) g.with([0, 0, z * (h[2] - .035)], null, () => g.box([h[0], h[1] - .07, .035], .008)); g.with([h[0] - .02, 0, 0], null, () => g.box([.02, h[1] - .07, h[2] - .07], .004));
    // felted cups, all empty
    for (const y of [-1, 0]) for (let i = 0; i < n; i++) { const z = (i - (n - 1) / 2) * (h[2] * 1.76 / n); g.with([-h[0] * .05, y * (h[1] - .07) + (y ? .035 : .02), z], qlook(Y), () => { g.set(M.COPPER, K.brass, .5).lathe([[.13, 0], [.14, 0], [.14, .1], [.125, .1], [.125, .012], [0, .012]], 18, { crease: 2 }); g.set(M.CLOTH, srgb(0x51302a), .4).with([0, 0, .013], null, () => g.cyl(.12, 0, .006, 16, .002)) }) } g.set(M.CLOTH, srgb(0x9a8a66), .5); for (const y of [-.5, .45]) g.bar([-h[0] - .008, y * h[1], -h[2] * .97], [-h[0] - .008, y * h[1], h[2] * .97], .006, .03, .002) },
  'Release charge'(g, p, ctx) { const q = P(p.prims[0]), r = q.e[0], L = q.h[2]; g.with(q.pos, q.rot, () => {
    g.set(M.PAINT, K.edge, .45, F.LINES).lathe([[r * .9, -L * .72], [r, -L * .68], [r, L * .5], [r * .9, L * .54]], 28, { crease: 2 });
    g.set(M.STEEL, K.bright, .4).lathe([[0, -L], [r * .62, -L], [r * .7, -L * .94], [r * .7, -L * .74], [r * .9, -L * .72]], 28, { crease: 2 });
    g.set(M.COPPER, K.brass, .35).lathe([[r * .9, L * .54], [r * .8, L * .58], [r * .8, L * .8], [r * .55, L * .86], [0, L * .86]], 6, { crease: 2 });
    g.set(M.PAINT, K.white, .35).lathe([[r * 1.005, -L * .68], [r * 1.005, -L * .57]], 28);
    // the grip it is drawn by
    g.set(M.STEEL, K.bright, .5).tube([[-r * .5, 0, L * .84], [-r * .5, 0, L], [r * .5, 0, L], [r * .5, 0, L * .84]], .013, 7, .03);
    const k = ctx.st.text('CHARGE', 60); for (let i = 0; i < 5; i++) g.with([0, 0, -L * .03], qaxis(Z, i * Math.PI * .4), () => g.mark(k, [0, r * 1.012, 0], Z, Y, Math.min(r * .5, L * .96 / k.aspect), K.white));
    pull(g, p, r, L * .84); // up with a yellow ring while the lead is on, folded over when it is off
    g.detail(() => { for (let i = 0; i < 6; i++) { const a = i / 6 * 6.2832; g.set(M.STEEL, K.dark, .6).bolt([Math.cos(a) * r * .5, Math.sin(a) * r * .5, -L], NZ, .012) } }) }) },
  'Charge cable'(g, p) { const r = P(p.prims[0]).e[0]; each(g, p, q => { const L = q.h[2], n = Math.max(1, Math.round(L * 2 / .32)); g.set(M.RUBBER, K.rubber, .5).cyl(r * .8, -L, L, 14, .01); g.set(M.PAINT, K.white, .3); for (let i = 0; i < n; i++) { const z = -L + (i + .5) * L * 2 / n; g.lathe([[r * .84, z - .055], [r * .84, z + .055]], 14) } g.detail(() => { g.set(M.STEEL, K.steel, .6); for (let i = 0; i <= n; i++) { const z = -L * .97 + i * L * 1.94 / n; g.lathe([[r * .8, z - .014], [r, z - .012], [r, z + .012], [r * .8, z + .014]], 12, { crease: 2 }) } }) }) },
  'Clamp lug'(g, p, ctx) { const h = p.half; g.set(M.STEEL, K.bright, .5, F.TURN).box(h, .04); g.set(M.HAZARD, srgb(0xc98f1e), .6).with([0, h[1] * .1, 0], null, () => g.box([h[0] * 1.02, .05, h[2] * 1.02], .01)) },
  'Slab post'(g, p) { const h = p.half; g.set(M.PAINT, K.deep, .6); for (const x of [-1, 0, 1]) g.with([x * (h[0] - .09), 0, 0], null, () => g.box([.09, h[1], h[2]], .02)); for (const y of [-1, 1]) g.with([0, y * (h[1] - .035), 0], null, () => g.box([h[0], .035, h[2] * .96], .01)); g.set(M.PAINT, K.dark, .6).box([h[0] * .96, h[1] * .9, .02], .005) },
};
/** Serial plates for parts that keep the shared model. */
const plates = {
  // a deck with a charge under it says so, on the clear side, to someone coming in by the door
  'Deck plate': (g, p, c) => { if (!p.label) return; const h = p.half; const aft = p.pos[2] > 0, d = aft ? -1 : 1, k = c.st.text(p.label, 72), at = [-h[0] * .34, h[1] + .012, aft ? -h[2] + .24 : h[2] * .2]; for (const s of [-1, 1]) g.set(M.HAZARD, srgb(0xc98f1e), .5).with([at[0], h[1] + .004, at[2] + s * .15], null, () => g.box([.62, .004, .025], .001)); g.mark(k, at, [d, 0, 0], Y, Math.min(.2, 1.02 / k.aspect), K.white) }, 'Frigate engine': (g, p, c) => { const q = P(p.prims[0]); for (const s of [-1, 1]) g.with(q.pos, q.rot, () => { const n = qrot(back(q.rot), [s, 0, 0]), a = qrot(back(qmul(p.rot, q.rot)), [0, 0, -s]); serial(g, c, p, vadd(vmul(n, q.e[0] * .985), [0, 0, q.h[2] * .1]), a, n, .3) }) },
  'Stern plate': (g, p, c) => { serial(g, c, p, [.95, .98, .1], X, Z, .2); g.mark(c.st.text('F-62', 72), [-.95, .98, .1], X, Z, .26, K.white) },
  'Gun desk': (g, p, c) => serial(g, c, p, [0, -p.half[1] * .3, p.half[2] * .75], X, Z, .13),
  'Slot hatch': (g, p, c) => { for (const s of [-1, 1]) serial(g, c, p, [0, -.34, s * (p.half[2] + .008)], [s, 0, 0], [0, 0, s], .16) },
  'Fuel pump': (g, p, c) => { const n = qrot(back(p.rot), [-1, 0, 0]), a = qrot(back(p.rot), Z); serial(g, c, p, vadd(vmul(n, .4), qrot(back(p.rot), [0, -.1, 0])), a, n, .12) },
  // lettering that has to dodge a drum, a charge or a cable
  'Belly plate': (g, p, c) => { if (!moved(p)) return; const h = P(p.prims[0]).h, q = back(p.rot), x = qrot(q, X), z = qrot(q, Z); const k = c.st.text('CHARGE INSIDE', 72); g.mark(k, vadd([0, h[1], 0], vmul(z, .42)), x, Y, Math.min(.3, 2 / k.aspect), K.white) },
  'Escape panel': (g, p, c) => { const h = P(p.prims[0]).h, q = back(p.rot), x = qrot(q, X), z = qrot(q, Z), k = c.st.text('ESCAPE PANEL', 72); for (const s of [-1, 1]) g.mark(k, vadd([0, h[1], 0], vmul(x, s * .7)), vmul(z, -1), Y, .3, K.white) },
  'Sight window': (g, p) => { const q = P(p.prims[0]), h = q.h, e = q.e, n = 9; g.set(M.PAINT, K.dark, .5); for (let i = 1; i < n; i++) { const z = -h[2] + i * h[2] * 2 / n, u = i / n; g.with([(mix(e[0], e[2], u) + mix(e[1], e[3], u)) / 2, h[1] + .03, z], qaxis(X, .6), () => g.box([(mix(e[1], e[3], u) - mix(e[0], e[2], u)) / 2 - .03, .008, h[2] / n * .85], .003)) } } };
/** The word on this plate is placed here and not by the shared model. */
export const moved = p => p.name === 'Escape panel' || p.name === 'Belly plate' && !!p.label && p.pos[2] > 0;
/** Draws the part if it belongs to this ship alone. Returns true when nothing else has to. */
export function own_(g, p, ctx) { if (ctx.which !== COURTESY) return false; const f = own[p.name]; if (f) f(g, p, ctx); return !!f }
export function after(g, p, ctx) { if (ctx.which === COURTESY) plates[p.name]?.(g, p, ctx) }
