// Models for Slow Quarry: cut stone, wire stays, tie rods, spars and the spine.
import { M, F, vadd, vmul, qlook, qaxis, rng, mix } from './geo.js';
const X = [1, 0, 0], Y = [0, 1, 0], Z = [0, 0, 1], TAU = Math.PI * 2;
const INK = [.02, .018, .016];
/** The load, painted on a plate clamped to the rope. Two plates back to back twice over, so it reads from any side. */
function tag(g, ctx, C, text, r, z, k = 1) {
  const t = ctx.st.text(text, 72), w = .19 * k, h = .125 * k; if (!t) return;
  g.set(M.STEEL, C.steel, .7).with([0, 0, z], null, () => { g.lathe([[r, -.055], [r + .03, -.05], [r + .03, .05], [r, .055]], 8); for (let i = 0; i < 2; i++) g.with([0, 0, 0], qaxis(Z, i * Math.PI / 2), () => {
    for (const s of [1, -1]) { const o = r + .035 + h; g.set(M.STEEL, C.steel, .6).span([-.008, s * (r + .02), -.03], [.008, s * (r + .05), .03], .001, { flat: true }); g.set(M.PAINT, C.yellow, .35).with([0, s * o, 0], null, () => g.box([.007, h, w], .002, { flat: true })); for (const f of [1, -1]) g.mark(t, [f * .0075, s * o, 0], [0, 0, -f], [f, 0, 0], Math.min(h * 1.7, w * 1.85 / t.aspect), INK) } }) }) }
/** Laid wire: strands that wind round a core. */
function wire(g, C, r, a, b, turn = 0) {
  const n = 6, l = b - a, step = .33, k = Math.max(1, Math.round(l / step)); g.set(M.STEEL, C.steel, .75, 0, .8).with([0, 0, 0], null, () => g.lathe([[r * .86, a], [r * .86, b]], 8));
  g.detail(() => { for (let i = 0; i < n; i++) { const p = []; for (let j = 0; j <= k; j++) { const z = a + l * j / k, w = i / n * TAU + (z + turn) * 3.4; p.push([Math.cos(w) * r * .66, Math.sin(w) * r * .66, z]) } g.set(M.STEEL, i % 3 ? C.steel : C.silver, .7).tube(p, r * .38, 3, .001) } }) }
/** Forged socket and pin where a rope ends. */
function socket(g, C, r, z, s) { g.set(M.DARK, C.dark, .6).with([0, 0, z], s > 0 ? null : qaxis(X, Math.PI), () => g.lathe([[0, -.02], [r * 2, -.02], [r * 2.1, .06], [r * 1.5, .34], [r * 1.12, .42], [r * .9, .42]], 16, { crease: .9 })); g.detail(() => g.set(M.STEEL, C.steel, .7).with([0, 0, z + s * .06], qlook(X), () => { g.cyl(r * .5, -r * 2.5, r * 2.5, 12, .01); for (const e of [-1, 1]) g.bolt([0, 0, e * r * 2.4], [0, 0, e], r * .4) })) }
/** Tightening screw, seized solid. Two bars and the threads between them. */
function screw(g, C, r, z) { for (const s of [1, -1]) g.set(M.PAINT, C.red, .8).with([s * r * 1.45, 0, z], null, () => g.box([r * .32, r * .75, .42], .012)); for (const e of [-1, 1]) { g.set(M.DARK, C.dark, .7).with([0, 0, z + e * .43], null, () => g.box([r * 1.85, r * .95, .07], .014)); g.detail(() => { g.set(M.RUST, C.steel, .9); for (let i = 0; i < 9; i++) g.with([0, 0, z + e * (.1 + i * .032)], null, () => g.cyl(r * (i % 2 ? .78 : .9), -.016, .016, 10, .004)) }) } }

export const works = ({ each, long, ibeam, truss, boltRow, handle, C, shade }) => ({
  Stone(g, p, ctx) { const r = rng(p.src * 17 + 3), t = p.tint; each(g, p, q => {
    g.shift = [r.r(0, 3), r.r(0, 3), r.r(0, 3)];
    if (q.form === 2) { const R = q.e[0], L = q.h[2]; g.set(M.STONE, t, .5).lathe([[0, -L], [R - .03, -L], [R, -L + .03], [R, L - .03], [R - .03, L], [0, L]], 34); g.detail(() => { g.set(M.HOLE, C.black, .5, 0, .3); for (const s of [1, -1]) { g.with([0, 0, s * (L + .001)], s > 0 ? null : qaxis(X, Math.PI), () => g.lathe([[0, 0], [.055, 0]], 12)) } });
      const k = ctx.st.text(p.name === 'Stone drum' ? 'C' + (1 + p.src % 6) : p.label || 'C'); for (const a of [0, Math.PI * .67, Math.PI * 1.33]) if (k) { const n = [Math.cos(a), Math.sin(a), 0]; g.set(M.STONE, t, .5); g.mark(k, vadd(vmul(n, R + .004), [0, 0, -L * .55]), [-n[1], n[0], 0], n, .32, [.35, .06, .03]) }
      // rubber rings keep one drum off the next
      for (const z of [-L * .72, L * .72]) g.set(M.RUBBER, C.rubber, .7).lathe([[R, z - .06], [R + .022, z - .05], [R + .022, z + .05], [R, z + .06]], 30); g.shift = [0, 0, 0]; return }
    const h = q.h, a = h.indexOf(Math.max(...h)), n = a === 0 ? [1, 2] : a === 1 ? [0, 2] : [0, 1]; g.set(M.STONE, t, .55).box(h, .028);
    // half-round drill marks along two edges, where the block was split off the quarry face
    g.detail(() => { g.set(M.HOLE, C.black, .5, 0, .35); const L = h[a], u = n[0], w = n[1], s = r() < .5 ? 1 : -1, m = Math.floor(L * 2 / .24); for (let i = 1; i < m; i++) { const c = [0, 0, 0]; c[a] = -L + i * L * 2 / m; c[u] = s * (h[u] + .0015); c[w] = h[w] * .99 - .17; const e = [.0015, .0015, .0015]; e[a] = .017; e[w] = .15; g.with(c, null, () => g.box(e, .0005, { flat: true })) } });
    const name = p.label || (p.name === 'Stone slab' ? 'B' + (1 + p.src % 12) : p.name === 'Kerb stone' ? 'K' : ''), k = name && ctx.st.text(name); if (k) for (const s of [1, -1]) { const u = n[0], c = [0, 0, 0], N = [0, 0, 0], al = [0, 0, 0]; c[u] = s * h[u]; N[u] = s; al[a] = 1; c[a] = h[a] * .4 * s; g.mark(k, c, al, N, Math.min(.4, h[n[1]] * 1.1), [.35, .06, .03]); const c2 = [0, 0, 0], N2 = [0, 0, 0]; c2[n[1]] = s * h[n[1]]; N2[n[1]] = s; c2[a] = -h[a] * .4 * s; g.mark(k, c2, al, N2, Math.min(.4, h[u] * 1.1), [.35, .06, .03]) }
    g.shift = [0, 0, 0] }) },
  Stay(g, p, ctx) { const slack = p.prims.length > 1, [load, a, b] = p.param; p.prims.length && each(g, p, (q, i) => { const r = q.e[0] * .92, L = q.h[2]; wire(g, C, r, -L, L, i * L * 2);
    if (slack) { if (i === 0 || i === p.prims.length - 1) socket(g, C, r, i ? L : -L, i ? -1 : 1); if (i === 5) tag(g, ctx, C, p.label, r, 0); return }
    socket(g, C, r, -L, 1); socket(g, C, r, L, -1); const at = a ? -L + 1.15 : b ? L - 1.15 : 0; if (a || b) screw(g, C, r, at);
    // painted bands, close enough to follow the wire by eye
    const m = Math.floor(L * 2 / 1.15); for (let k = 1; k < m; k++) { const z = -L + k * L * 2 / m; if ((a || b) && Math.abs(z - at) < .6) continue; g.set(M.PAINT, k % 2 ? C.yellow : C.red, .55).with([0, 0, z], null, () => g.lathe([[r, -.11], [r * 1.28, -.1], [r * 1.28, .1], [r, .11]], 8)) }
    for (const z of a ? [-L + 1.95, L * .45] : b ? [L - 1.95, -L * .3] : [-L * .45, L * .45]) tag(g, ctx, C, p.label, r, z, 1.15) }) },
  Tie(g, p, ctx) { each(g, p, q => { const r = q.e[0], L = q.h[2], broke = p.name === 'Parted tie'; g.set(broke ? M.RUST : M.STEEL, broke ? p.tint : C.steel, .7).cyl(r * .82, -L, L - (broke ? .1 : 0), 14, .008); if (broke) { g.set(M.CUT, C.steel, 1).with([0, 0, L - .1], null, () => g.lathe([[r * .82, 0], [r * .5, .07], [r * .2, .1], [0, .06]], 9, { crease: 2 })) }
    for (const s of broke ? [-1] : [-1, 1]) { g.set(M.DARK, C.dark, .7).with([0, 0, s * (L - .1)], null, () => g.lathe([[r, -.07], [r * 1.95, -.07], [r * 1.95, .05], [r, .05]], 6, { crease: 2 })); g.detail(() => { g.set(M.STEEL, C.steel, .8); for (let i = 0; i < 7; i++) g.with([0, 0, s * (L - .2 - i * .035)], null, () => g.cyl(r * .95, -.008, .008, 12, .003)) }) }
    if (!broke) { for (const z of [-L * .5, L * .5]) g.set(M.PAINT, C.yellow, .5).with([0, 0, z], null, () => g.lathe([[r * .8, -.12], [r * 1.06, -.11], [r * 1.06, .11], [r * .8, .12]], 14)); if (p.label) for (const z of L > 1.4 ? [-L * .32, L * .32] : [0]) tag(g, ctx, C, p.label, r, z, L > 1.4 ? 1 : .8) } }) },
  Spar(g, p, ctx) { each(g, p, (q, i) => { const h = q.h; if (i === 0) { truss(g, h, p.tint); g.set(M.PAINT, shade(p.tint, .8), .7, F.RIVET).with([0, 0, -h[2] + .5], null, () => g.box([h[0] * .96, h[1] * .96, .5], .02)); g.with([0, 0, h[2] - .45], null, () => g.box([h[0] * .96, h[1] * .96, .45], .02));
      g.set(M.HAZARD, C.yellow, .6).with([0, 0, h[2] - 1.05], null, () => g.box([h[0] * 1.04, h[1] * 1.04, .14], .01)); const k = p.label && ctx.st.text(p.label); if (k) for (const s of [1, -1]) { g.set(M.PAINT, C.yellow, .5).with([0, s * (h[1] + .012), h[2] - 2.6], null, () => g.box([h[0] * .95, .01, 1.05], .004)); g.mark(k, [0, s * (h[1] + .023), h[2] - 2.6], [0, 0, 1], [0, s, 0], Math.min(.24, 1.95 / k.aspect), INK) } return }
    g.set(M.PAINT, p.tint, .65, F.RIVET); if (i === 1) { g.box(h, .02); g.fine(() => { for (const x of [-1, 1]) for (const y of [-1, 1]) g.bolt([x * h[0] * .8, y * h[1] * .8, h[2]], Z, .035) }) } else long(g, h, k => ibeam(g, k, M.PAINT, p.tint, .7)); if (i === 2) for (const x of [-1, 1]) g.set(M.STEEL, C.steel, .8).with([x, 0, h[2]], qlook(Y), () => g.lathe([[.1, -.13], [.17, -.12], [.13, -.05], [.13, .05], [.17, .12], [.1, .13]], 16, { from: 0, to: Math.PI })) }) },
  Spine(g, p, ctx) { each(g, p, (q, i) => { const h = q.h; if (i) { g.set(M.PAINT, shade(p.tint, .8), .8, F.RIVET).box(h, .015); g.fine(() => { for (const s of [1, -1]) for (let k = -2; k <= 2; k++) for (const y of [-1, 1]) g.set(M.STEEL, C.steel, .7).bolt([k * h[0] * .38, y * h[1] * .88, s * h[2]], [0, 0, s], .026) }); return }
    g.shift = [...p.tex]; g.set(M.PAINT, p.tint, .7, F.RIVET | F.LINES).box([h[0], h[1], h[2]], .06); const n = Math.round(h[2] / .8); g.detail(() => { for (let k = 0; k <= n; k++) g.set(M.PAINT, shade(p.tint, .75), .8).with([0, 0, mix(-h[2] + .2, h[2] - .2, k / n)], null, () => g.box([h[0] + .018, h[1] + .018, .045], .008)) });
    const m = ctx.st.text('SPINE IS SQUEEZED BY THE STAYS'); if (m) for (const s of [1, -1]) g.mark(m, [s * h[0], h[1] * .45, 0], [0, 0, -s], [s, 0, 0], .13, [.7, .62, .45]); g.shift = [0, 0, 0] }) },
});
/** What the lining is like: a working tug and a riggers' hut. */
export const quarryLining = (z, r, srgb) => z < -13 ? [M.WOOD, r() < .5 ? srgb(0x6e5638) : srgb(0x7c6342), .4, 0, .85] : z < -9 ? [M.PAINT, r() < .2 ? srgb(0x3f5a52) : srgb(0x6f8478), .7, F.RIVET | F.LINES, .8] : [M.CLOTH, r() < .3 ? srgb(0x7a4a2c) : srgb(0x9a8f74), .5, 0, .85];
