// Models only the Slow Burdock uses: the claw, the drill and the things its hirer repaired.
// Each entry draws one part by name, inside the convex pieces the game core gives it.
import { M, F, rng, mix, vadd, vsub, vmul, unit, qrot, qlook, qaxis } from './geo.js';
const X = [1, 0, 0], Y = [0, 1, 0], Z = [0, 0, 1], NZ = [0, 0, -1], TAU = Math.PI * 2;
const conj = q => [-q[0], -q[1], -q[2], q[3]], rust = [.13, .035, .012], primer = [.21, .07, .035];
const ring = (g, r0, r1, a, b, n = 20) => g.lathe([[r0, a], [r1, a], [r1, b], [r0, b], [r0, a]], n, { crease: 2 });
const bolts = (g, n, r, z, s, k) => g.fine(() => { for (let i = 0; i < n; i++) { const a = (i + .5) / n * TAU; g.bolt([Math.cos(a) * r, Math.sin(a) * r, z], [0, 0, s], k) } });
/** Wire wound round z. */
function coil(g, r, w, z0, z1, turns) { const pts = [], n = Math.round(turns * 12); for (let i = 0; i <= n; i++) { const a = i / 12 * TAU; pts.push([Math.cos(a) * r, Math.sin(a) * r, mix(z0, z1, i / n)]) } g.tube(pts, w, 6, .001) }
/** Hollow drill steel: a plain pipe with a thicker joint and wrench flats at each end, open right through. */
function pipe(g, C, r, L) {
  g.set(M.STEEL, C.steel, .75).lathe([[r * .84, -L], [r * .84, L]], 14); g.set(M.STEEL, C.dark, .6);
  for (const s of [-1, 1]) { const [a, b] = [s * L, s * (L - .2)].sort((p, q) => p - q); ring(g, r * .5, r, a, b, 14); g.set(M.STEEL, C.silver, .3); const [c, d] = [s * (L - .012), s * (L - .03)].sort((p, q) => p - q); ring(g, r * .9, r * 1.015, c, d, 14); g.set(M.STEEL, C.dark, .6); g.detail(() => { for (const y of [-1, 1]) g.with([0, y * r * .93, s * (L - .12)], null, () => g.box([r * .5, r * .09, .045], .003)) }) }
  g.set(M.HOLE, C.black, .5, 0, .2); for (const s of [-1, 1]) g.with([0, 0, s * (L - .06)], qlook([0, 0, s]), () => g.lathe([[0, 0], [r * .52, 0]].reverse(), 14).lathe([[0, 0], [r * .52, 0]], 14)) }
/** Tapered box finger along z from half-size a to b, back plate up (+y), gripping side down. */
function finger(g, C, tint, a, b, L, tip) {
  const w = z => mix(a, b, (z / L + 1) / 2), box = (z0, z1, kx, y0, y1, bev = .006) => g.solid((x, y, z) => { const zz = z < 0 ? z0 : z1, r = w(zz); return [x * kx * r, (y < 0 ? y0 : y1) * r, zz] }, bev), end = tip ? L - .42 : L - .02;
  g.set(M.PAINT, tint, .85, F.RIVET); for (const s of [-1, 1]) g.solid((x, y, z) => { const zz = z < 0 ? -L : end, r = w(zz); return [s * .62 * r + x * .014, y * .74 * r, zz] }, .004);
  box(-L, end, .74, .74, .86); box(-L, end, .74, -.86, -.74); g.set(M.DARK, C.dark, .7, 0, .6); box(-L + .03, end - .03, .3, -.72, .72);
  g.set(M.PAINT, tint.map(c => c * .8), .85); const n = Math.max(3, Math.round(L * 2 / .42)); for (let i = 0; i <= n; i++) { const z = mix(-L + .03, end - .03, i / n), r = w(z); g.with([0, 0, z], null, () => g.box([.7 * r, .8 * r, .014], .004)) }
  for (const s of [-1, 1]) for (const y of [-.8, .8]) g.fine(() => { g.set(M.STEEL, C.steel, .8); const k = Math.round(L * 2 / .16); for (let i = 1; i < k; i++) { const z = mix(-L, end, i / k), r = w(z); g.bolt([s * .5 * r, Math.sign(y) * .86 * r, z], [0, Math.sign(y), 0], .012) } });
  // where it rubs on rock the paint is gone
  g.set(M.STEEL, C.silver, .3); if (tip) { g.solid((x, y, z) => { const zz = z < 0 ? end - .03 : L, r = w(zz) * (z < 0 ? 1 : .75); return [x * .8 * r, y * .9 * r, zz] }, .01) }
  const from = tip ? -L * .35 : L * .1, m = tip ? 6 : 4; for (let i = 0; i < m; i++) { const z = mix(from, L - .08, i / (m - 1)), r = w(z); g.solid((x, y, z1) => [x * .62 * r * (y < 0 ? .6 : 1), y < 0 ? -1.02 * r - .055 : -.8 * r, z + (y < 0 ? .03 + z1 * .008 : z1 * .045)], .003) } }

export const own = {
  'Grab leg'(g, p, ctx, k) {
    const { P, C, truss, long } = k, home = ctx.home(p), out = unit([home[0], home[1], 0]);
    p.prims.forEach((a, i) => { const q = P(a), L = q.h[2]; g.with(q.pos, q.rot, () => {
      if (q.form !== 2) { long(g, q.h, h => { truss(g, h, p.tint); g.set(M.STEEL, C.dark, .7); for (const s of [-1, 1]) g.with([0, 0, s * (h[2] - .12)], null, () => g.box([h[0] * 1.02, h[1] * 1.02, .05], .008)) }); return }
      if (i === 2 || i === 3) { g.with([0, 0, 0], qlook(Z, qrot(conj(q.rot), out)), () => finger(g, C, p.tint, q.e[0], q.e[1], L, q.e[1] < .1)); return }
      const r = q.e[0]; g.set(M.PAINT, p.tint, .7); g.cyl(r < .27 ? r * .5 : r * .8, -L + .03, L - .03, 20, .01); g.set(M.STEEL, C.dark, .7); for (const s of [-1, 1]) { const [z0, z1] = [s * (L - .1), s * (L - .02)].sort((x, y) => x - y); ring(g, 0, r, z0, z1, 24) }
      g.set(M.STEEL, C.steel, .8); for (const s of [-1, 1]) g.with([0, 0, s * (L - .02)], qlook([0, 0, s]), () => { g.lathe([[r * .42, 0], [r * .42, .05], [r * .36, .06], [0, .06]], 6, { crease: 2 }); if (r > .35 && p.label) g.mark(ctx.st.text(p.label.slice(-1)), [0, r * .7, 0], [s, 0, 0].map(v => v * s), Z, r * .45, ctx.light(C.dark)) });
      bolts(g, 10, r * .85, L - .02, 1, .016); bolts(g, 10, r * .85, -L + .02, -1, .016);
      // the hip spring, wound shut, with its tail along the thigh
      if (r < .27) for (const s of [-1, 1]) { g.set(M.PAINT, C.orange, .25); coil(g, r * .82, .026, s * .37, s * (L - .12), 3) } }) }) },
  'Hip block'(g, p, ctx, { C }) {
    const h = p.half; g.set(M.PAINT, p.tint, .7, F.RIVET).box(h, .03); g.set(M.PAINT, p.tint, .8);
    // two lugs carry the pin, forward of the block
    for (const s of [-1, 1]) { g.solid((x, y, z) => [s * .305 + x * .02, y < 0 ? (z < 0 ? .02 : -.18) : (z < 0 ? .28 : .19), z < 0 ? -.56 : .1], .008); g.set(M.STEEL, C.steel, .8).with([s * .305, .14, -.38], qlook([s, 0, 0]), () => ring(g, .1, .17, -.035, .035, 18)); g.set(M.PAINT, p.tint, .8) }
    g.fine(() => { g.set(M.STEEL, C.steel, .8); for (const x of [-.7, 0, .7]) for (const z of [-.6, .6]) g.bolt([x * h[0], h[1], z * h[2]], Y, .022) }) },
  'Leg ram'(g, p, ctx, { P, C }) {
    p.prims.forEach((a, i) => { const q = P(a), r = q.e[0], L = q.h[2]; g.with(q.pos, q.rot, () => {
      if (r > .1) { g.set(M.PAINT, p.tint, .8).cyl(r * .86, -L, L - .08, 18, .01); g.set(M.STEEL, C.steel, .7); ring(g, r * .8, r, -L, -L + .09); ring(g, r * .4, r * .98, L - .14, L); bolts(g, 8, r * .8, L, 1, .012); g.detail(() => { g.set(M.COPPER, C.copper, .6).tube([[r * .85, 0, -L + .12], [r * 1.12, 0, -L + .16], [r * 1.12, 0, L - .24], [r * .85, 0, L - .18]], .014, 6, .04); g.mark(ctx.st.map.flame, [0, r * .87, 0], Z, Y, .11, C.black) }) }
      else { g.set(M.STEEL, C.silver, .3).cyl(r * .85, -L, L - .1, 14, .004); g.set(M.RUBBER, C.black, .5); ring(g, r * .7, r * 1.25, -L + .02, -L + .07); g.set(M.STEEL, C.dark, .8); for (const s of [-1, 1]) g.with([s * r * .75, 0, L - .06], null, () => g.box([.02, r * 1.2, .1], .006)); g.with([0, 0, L - .04], qlook(X), () => g.cyl(.03, -r * 1.2, r * 1.2, 10)) } }) }) },
  'Drill rod'(g, p, ctx, { P, C }) { const q = P(p.prims[0]); g.with(q.pos, q.rot, () => pipe(g, C, q.e[0], q.h[2])) },
  'Feed screw'(g, p, ctx, { P, C }) { const q = P(p.prims[0]), r = q.e[0], L = q.h[2]; g.with(q.pos, q.rot, () => { g.set(M.STEEL, C.steel, .6).cyl(r * .72, -L, L, 12, .004); g.set(M.STEEL, C.silver, .3); coil(g, r * .8, r * .24, -L + .12, L - .12, (L * 2 - .24) / .085); g.set(M.STEEL, C.dark, .7); for (const s of [-1, 1]) g.with([0, 0, s * (L - .05)], null, () => g.box([r * 1.4, r * 1.4, .05], .01)) }) },
  'Core tube'(g, p, ctx, { P, C }) { const q = P(p.prims[0]), r = q.e[0], L = q.h[2]; g.with(q.pos, q.rot, () => { g.set(M.PAINT, C.bone, .85).lathe([[r * .86, -L], [r * .86, L]], 18); g.set(M.STEEL, C.steel, .7); for (const z of [-L, L * .1, L - .06]) ring(g, r * .7, r * 1.06, z, z + .06); g.set(M.HOLE, C.black, .5, 0, .2); for (const s of [-1, 1]) g.with([0, 0, s * (L - .03)], qlook([0, 0, s]), () => g.lathe([[r * .72, 0], [0, 0]], 16)); bolts(g, 8, r * .95, L, 1, .01) }) },
  'Core barrel'(g, p, ctx, { P, C }) { const q = P(p.prims[0]), r = q.e[0], L = q.h[2]; g.with(q.pos, q.rot, () => { g.set(M.STEEL, C.silver, .6).cyl(r * .85, -L + .05, L - .12, 16, .004); g.set(M.STEEL, C.dark, .7); for (const z of [-L, -L * .1, L - .16]) ring(g, r * .7, r, z, z + .05); g.set(M.STEEL, C.steel, .7).cyl(r * .5, L - .13, L - .06, 12, .01); g.tube([[-r * .4, 0, L - .08], [-r * .4, 0, L], [r * .4, 0, L], [r * .4, 0, L - .08]], .014, 6, .04) }) },
  'Drill head'(g, p, ctx, { P, C }) {
    p.prims.forEach((a, i) => { const q = P(a), L = q.h[2], r = q.e[0]; g.with(q.pos, q.rot, () => {
      if (q.form !== 2) { const h = q.h; g.set(M.PAINT, C.dark, .7).box([h[0] * .9, h[1] * .6, h[2]], .02); g.set(M.PAINT, p.tint, .8).with([0, h[1] * .15, 0], null, () => { g.cyl(h[0] * .85, -h[2] * .8, h[2] * .8, 16, .02); g.set(M.DARK, C.dark, .6); for (let z = -.5; z <= .5; z += .25) ring(g, h[0] * .8, h[0] * .97, z * h[2] - .012, z * h[2] + .012, 16) }); return }
      if (r > .3) { g.set(M.PAINT, p.tint, .85).cyl(r * .86, -L, L, 28, .02); for (let z = -L + .16; z < L - .1; z += .12) ring(g, r * .84, r * .95, z - .014, z + .014, 28); g.set(M.STEEL, C.dark, .8); for (const s of [-1, 1]) { const [z0, z1] = [s * L, s * (L - .06)].sort((x, y) => x - y); ring(g, .1, r, z0, z1, 28); bolts(g, 14, r * .92, s * L, s, .018) } g.set(M.STEEL, C.dark, .6); for (const s of [-1, 1]) g.with([0, 0, s * (L - .012)], qlook([0, 0, s]), () => g.lathe([[r * .9, 0], [0, 0]], 24)); return }
      if (q.pos[2] < 0) { g.set(M.STEEL, C.steel, .8).cyl(r, -L, L, 18, .02, q.e[1]); g.set(M.STEEL, C.silver, .3); for (let i = 0; i < 3; i++) g.with([0, 0, 0], qaxis(Z, i / 3 * TAU), () => g.span([-.035, r * .7, -L], [.035, r * 1.05, L * .6], .008)) }
      else { g.set(M.STEEL, C.steel, .7).cyl(r * .85, -L, L, 18, .01); g.set(M.COPPER, C.copper, .6); ring(g, r * .8, r, -L * .3, L * .3, 18) } }) }) },
  'Core bit'(g, p, ctx, { P, C }) {
    p.prims.forEach((a, i) => { const q = P(a), L = q.h[2], [r0, r1] = q.e, crown = r0 < r1; g.with(q.pos, q.rot, () => {
      g.set(M.STEEL, crown ? C.silver : C.dark, .6).lathe([[.105, -L], [r0, -L], [r1, L], [.105, L]], 20, { crease: 2 }); if (!crown) return;
      g.lathe([[.105, L], [.105, -L]], 20); g.set(M.HOLE, C.black, .5, 0, .15).with([0, 0, L * .6], qlook(NZ), () => g.lathe([[.106, 0], [0, 0]], 16));
      // cutting teeth, with a water slot between each pair
      for (let i = 0; i < 10; i++) g.with([0, 0, 0], qaxis(Z, i / 10 * TAU), () => { g.set(M.STEEL, i % 2 ? C.silver : C.copper, .3).span([-.03, .11, -L - .045], [.03, r0 * 1.04, -L + .02], .006); g.set(M.DARK, C.black, .5).span([.042, r0 * .8, -L + .005], [.056, r1 * 1.01, L * .7], .002) }) }) }) },
  'Hour meter'(g, p, ctx, { C }) {
    const h = p.half, z = h[2]; g.set(M.PAINT, p.tint, .75, F.RIVET).box(h, .02); g.set(M.STEEL, C.dark, .7).span([-h[0] * .82, -.02, z - .01], [h[0] * .82, .11, z + .014], .006); g.set(M.DARK, C.black, .3).span([-h[0] * .74, 0, z], [h[0] * .74, .09, z + .017], .003);
    '041877'.split('').forEach((d, i) => { const x = (i - 2.5) * h[0] * .245; g.set(i > 4 ? M.PAINT : M.DARK, i > 4 ? C.red : C.black, .3).with([x, .045, z + .016], qlook(X), () => g.cyl(.038, -h[0] * .11, h[0] * .11, 14, .002)); g.mark(ctx.st.text(d), [x, .045, z + .056], X, Z, .058, C.white) });
    g.mark(ctx.st.text(p.label || 'HOURS'), [0, .17, z], X, Z, .07, ctx.light(p.tint)); g.set(M.STEEL, C.steel, .7).with([0, -.13, z], null, () => g.cyl(.045, 0, .02, 14)); g.set(M.HOLE, C.black, .3).with([0, -.13, z + .021], null, () => g.box([.006, .02, .001], .0005, { flat: true })); g.detail(() => g.set(M.RUBBER, C.black, .5).tube([[.1, -h[1], 0], [.1, -h[1] - .12, 0], [.1, -h[1] - .14, -z]], .016, 6)) },
  "Driller's seat"(g, p, ctx, { C }) {
    const h = p.half; g.set(M.STEEL, C.dark, .7).span([-h[0] * .22, -h[1], -h[2] * .22], [h[0] * .22, -h[1] * .3, h[2] * .22], .012); g.span([-h[0] * .7, -h[1], -h[2] * .6], [h[0] * .7, -h[1] + .03, h[2] * .6], .008); g.span([-h[0] * .96, -h[1] * .42, -h[2] * .7], [h[0] * .96, -h[1] * .32, h[2] * .85], .01);
    g.set(M.CLOTH, [.09, .06, .04], .9).span([-h[0] * .9, -h[1] * .34, -h[2] * .85], [h[0] * .9, -h[1] * .08, h[2] * .7], .05); g.span([-h[0] * .82, -h[1] * .12, h[2] * .45], [h[0] * .82, h[1] * .7, h[2] * .9], .06); g.span([-h[0] * .42, h[1] * .76, h[2] * .5], [h[0] * .42, h[1], h[2] * .86], .04);
    g.set(M.STEEL, C.steel, .7); for (const x of [-.22, .22]) g.rod([x * h[0], h[1] * .6, h[2] * .68], [x * h[0], h[1] * .82, h[2] * .68], .013); g.set(M.STEEL, C.dark, .7); for (const s of [-1, 1]) { g.span([s * h[0] * .92 - .025, h[1] * .14, -h[2] * .55], [s * h[0] * .92 + .025, h[1] * .22, h[2] * .6], .012); g.span([s * h[0] * .92 - .018, -h[1] * .4, h[2] * .1], [s * h[0] * .92 + .018, h[1] * .16, h[2] * .26], .006) }
    g.detail(() => { g.set(M.CLOTH, C.orange, .6); for (const x of [-.35, .35]) g.bar([x * h[0], h[1] * .66, h[2] * .43], [x * h[0], -h[1] * .04, h[2] * .25], .025, .005, .001); g.set(M.RUBBER, C.silver, .6).with([-h[0] * .4, -h[1] * .075, -h[2] * .1], null, () => g.box([.1, .004, .06], .001)) }) },
  'Rock shield'(g, p, ctx, { C }) {
    const h = p.half, r = rng(9); g.set(M.PAINT, p.tint, .9, F.RIVET).box([h[0], h[1], h[2] * .3], .006); g.set(M.STEEL, C.dark, .8); for (const s of [-1, 1]) { g.with([s * (h[0] - .03), 0, 0], null, () => g.box([.03, h[1], h[2]], .006)); g.with([0, s * (h[1] - .03), 0], null, () => g.box([h[0], .03, h[2]], .006)); g.with([s * h[0] * .33, 0, h[2] * .6], null, () => g.box([.02, h[1] - .05, h[2] * .4], .004)) }
    // the bow side has been sanded by drill chips
    for (let i = 0; i < 16; i++) { const s = r.r(.03, .11), x = r.r(-.8, .8) * (h[0] - s), y = r.r(-.8, .8) * (h[1] - s); g.set(i % 3 ? M.STEEL : M.RUST, i % 3 ? C.steel : rust, 1).with([x, y, -h[2] * .3 - .001 - i * .0004], qlook(NZ), () => g.lathe([[s, 0], [s * .55, .003 + s * .04], [0, .002]], 7, { crease: 2 })) } },
  'Leg splint'(g, p, ctx, { P, C, long }) { const q = P(p.prims[0]); g.with(q.pos, q.rot, () => long(g, q.h, h => { g.set(M.STEEL, C.steel, .85).box(h, .008); const n = Math.max(1, Math.round(h[2] * 2 / .38)); for (let i = 0; i < n; i++) { const z = -h[2] + (i + .5) * h[2] * 2 / n, w = h[0] * 1.6; g.set(M.STEEL, C.dark, .8).with([0, 0, z], null, () => g.box([w, h[1] * 1.5, .035], .006)); g.set(M.STEEL, C.steel, .7); for (const s of [-1, 1]) for (const y of [-1, 1]) g.bolt([s * w * .8, y * h[1] * 1.5, z], [0, y, 0], .02) } })) },
  'Drill tank'(g, p, ctx, { P, C, make }) { make.Tank(g, p, ctx); const q = P(p.prims[0]), r = q.e[0], t = ctx.st.text(p.label || 'DRILL TANK'); g.with(q.pos, q.rot, () => { for (const s of [-1, 1]) { g.mark(t, [s * r * .985, .02, 0], [0, 0, -s], [s, 0, 0], .15, ctx.light(p.tint)); g.mark(ctx.st.map.flame, [s * r * .985, .02, q.h[2] * .62], [0, 0, -s], [s, 0, 0], .16, C.yellow) } }) },
  'Fuel valve'(g, p, ctx, { C, make }) {
    make.Valve(g, p, ctx); if (!p.label) return; const h = p.half, s = Math.sign(p.pos[0]) || 1, t = ctx.st.text(p.label), w = .045 * t.aspect + .03; // a tag on a wire, in yellow with black letters
    g.set(M.STEEL, C.steel, .7).tube([[s * h[0] * .3, -h[1] * .5, 0], [s * h[0] * 1.02, -h[1] * .8, 0], [s * h[0] * 1.02, -h[1] - .05, 0]], .008, 5, .03); g.set(M.PAINT, C.yellow, .7).with([s * h[0] * 1.02, -h[1] - .1, 0], null, () => g.box([.007, .065, w], .003)); for (const k of [-1, 1]) g.mark(t, [s * h[0] * 1.02 + k * .007, -h[1] - .1, 0], [0, 0, -k], [k, 0, 0], .09, C.black) },
  'Patch plate'(g, p, ctx, { P, C, bolt }) {
    const q = P(p.prims[0]), h = q.h; if (q.form !== 1) return false; const e = q.e; g.set(M.PAINT, p.tint, .8, F.RIVET).plate(e, h, .008, { '-y': [M.PAINT, primer, .8, 0, .7] });
    // a run of sealant squeezed out all round, and more bolts than it needs
    g.set(M.STEEL, C.silver, .5); const x0 = Math.min(e[0], e[2]), x1 = Math.max(e[1], e[3]), y = -h[1] + .008; for (const [a, b] of [[[x0, y, -h[2]], [x1, y, -h[2]]], [[x1, y, -h[2]], [x1, y, h[2]]], [[x1, y, h[2]], [x0, y, h[2]]], [[x0, y, h[2]], [x0, y, -h[2]]]]) g.rod(a, b, .026, 6);
    if (p.label === 'R4' || p.label === 'R12') g.set(M.PAINT, primer, .9).with([x1 * .62, h[1] + .012, -h[2] * .55], qaxis(Y, .12), () => { g.box([x1 * .42, .012, h[2] * .36], .005); g.set(M.STEEL, C.steel, .8); for (const x of [-1, 1]) for (const z of [-1, 0, 1]) g.bolt([x * x1 * .35, .012, z * h[2] * .29], Y, .024) });
    g.detail(() => { g.set(M.STEEL, C.steel, .8); for (let z = -h[2] + .06; z <= h[2] - .05; z += (h[2] * 2 - .12) / 7) for (const x of [x0 + .05, x1 - .05]) g.bolt([x, h[1], z], Y, .026) });
    if (p.label && !p.burnt) { const t = ctx.st.text(p.label), a = ctx.up(p) > 0 ? NZ : Z; g.mark(t, [0, h[1], 0], a, Y, .36, ctx.light(p.tint)) } },
};
own['Spare rod'] = own['Drill rod']; own['Cross valve'] = own['Fuel valve'];

/** Things that sit on a hull panel, in the panel's own frame: [x, z, half x, half z, is a patch]. Fittings keep clear of them. */
export function covers(p, ctx) {
  const at = ctx.home(p), c = conj(p.rot), out = [];
  for (const q of ctx.parts || []) { if (!/^(Patch plate|Radiator|Gas thruster|Hip block)$/.test(q.name)) continue; const l = qrot(c, vsub(q.pos, at)); if (l[1] < 0 || l[1] > .4 || Math.abs(l[0]) > p.half[0] + .4 || Math.abs(l[2]) > p.half[2] + .4) continue; const patch = q.name === 'Patch plate', m = Math.max(q.half[0], q.half[2]); out.push([l[0], l[2], patch ? q.half[0] : m, patch ? q.half[2] : m, patch]) } return out }
/** The hole a patch was put on for. */
export function hole(g, x, z, y, seed, C) { const r = rng(seed), n = 11, R = Array.from({ length: n + 1 }, () => r.r(.1, .2)); R[n] = R[0]; g.with([x, y, z], null, () => { const pt = (i, k) => { const a = i / n * TAU; return [Math.cos(a) * R[i % n] * k * 1.35, 0, Math.sin(a) * R[i % n] * k] }; for (let i = 0; i < n; i++) { g.set(M.HOLE, C.black, .4, 0, .2); const a = pt(i, 1), b = pt(i + 1, 1); g.quad(vadd([0, .0015, 0], [0, 0, 0]), vadd(b, [0, .0015, 0]), vadd(a, [0, .0015, 0]), vadd(vmul(a, .5), [0, .0015, 0])); g.set(M.DARK, rust, .9); const c = pt(i, 1.22), d = pt(i + 1, 1.22); g.quad(vadd(a, [0, .003, 0]), vadd(b, [0, .003, 0]), vadd(d, [0, .001, 0]), vadd(c, [0, .001, 0])) } }) }
