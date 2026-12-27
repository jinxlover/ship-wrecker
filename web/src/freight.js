// Models for Slow Abacus and its load: one freight box, repeated, and the magnets that hold it.
// Everything stays inside the convex pieces the game core cuts and collides with.
import { M, F, rng, mix, vadd, vmul, qlook, qaxis } from './geo.js';
const srgb = h => [16, 8, 0].map(s => ((h >> s & 255) / 255) ** 2.2), X = [1, 0, 0], Y = [0, 1, 0], Z = [0, 0, 1], NZ = [0, 0, -1], NX = [-1, 0, 0], ZINC = srgb(0x9aa0a4), FELT = srgb(0x77797b), PLY = srgb(0x8a6a45);

export const freight = ({ C, P, each, handle, shade, LEFT, RIGHT }) => {
  const hot = [M.CUT, C.steel, 1, 0], number = p => 'UUF ' + String(4100 + (p.src * 137) % 5800);
  /** A painted label keeps its colour on bare steel. */
  const sign = (g, t, w) => Object.getPrototypeOf(g).set.call(g, M.PAINT, t, w);
  /** Folded sheet facing +z with its folds upright: half width W, half height H, `d` deep. `flat` lists [centre, half width] left smooth for lettering. */
  function sheet(g, W, H, d, flat = []) {
    const at = [], pitch = .31, n = Math.max(1, Math.round(W * 2 / pitch)), s = W * 2 / n; for (let i = 0; i < n; i++) { const x = -W + i * s; at.push([x, 0], [x + s * .36, 0], [x + s * .5, -d], [x + s * .86, -d]) } at.push([W, 0]);
    const isFlat = x => flat.some(f => Math.abs(x - f[0]) < f[1] + s * .5), pts = at.map(([x, z]) => [x, isFlat(x) ? 0 : z]);
    for (let i = 0; i < pts.length - 1; i++) { const [a, z0] = pts[i], [b, z1] = pts[i + 1]; g.quad([a, -H, z0], [b, -H, z1], [b, H, z1], [a, H, z0]) }
  }
  /** The plate every box carries in the same corner: number, bars, and what it may weigh. */
  function plate(g, x, y, z, no, ctx) { sign(g, C.white, .35).with([x, y, z + .006], null, () => g.box([.36, .17, .006], .004)); g.mark(ctx.st.map.bars, [x, y - .055, z + .012], X, Z, .1, C.black); g.fine(() => g.mark(ctx.st.text(no, 36), [x, y + .075, z + .012], X, Z, .11, C.black)) }
  function castings(g, h, r = .1) { g.set(M.STEEL, shade(ZINC, .8), .5); for (const x of [-1, 1]) for (const y of [-1, 1]) for (const z of [-1, 1]) g.with([x * (h[0] - r), y * (h[1] - r), z * (h[2] - r)], null, () => { g.box([r, r, r], .014); g.detail(() => { g.set(M.HOLE, C.black, .4, 0, .3); for (const d of [[x, 0, 0], [0, y, 0], [0, 0, z]]) g.with(vmul(d, r + .001), qlook(d), () => g.lathe([[0, 0], [r * .5, 0]], 10)); g.set(M.STEEL, shade(ZINC, .8), .5) }) }) }
  function edges(g, h, tint) { g.set(M.PAINT, tint, .55); const r = .07; for (const a of [-1, 1]) for (const b of [-1, 1]) { g.with([a * (h[0] - r), 0, b * (h[2] - r)], null, () => g.box([r, h[1] - .18, r], .012)); g.with([a * (h[0] - r), b * (h[1] - r), 0], null, () => g.box([r, r, h[2] - .18], .012)); g.with([0, a * (h[1] - r), b * (h[2] - r)], null, () => g.box([h[0] - .18, r, r], .012)) } }
  /** A sealed freight box: folded steel, or smooth and thick with a steel plate on each face if it keeps things cold. */
  function box(g, p, ctx) {
    const cold = p.name.startsWith('Cold'), h = [1.5, 1.5, 2.35], t = p.tint, no = number(p); castings(g, h); edges(g, h, cold ? ZINC : t);
    const face = (d, W, H, f) => g.with([d[0] * (h[0] - .03), d[1] * (h[1] - .03), d[2] * (h[2] - .03)], qlook(d), () => { g.set(cold ? M.PAINT : M.RUST, t, cold ? .3 : .6, cold ? F.RIVET | F.LINES : 0); f(W, H) });
    for (const s of [-1, 1]) {
      face([s, 0, 0], h[2] - .12, h[1] - .12, (W, H) => {
        if (cold) { g.quad([-W, -H, 0], [W, -H, 0], [W, H, 0], [-W, H, 0], true); g.set(M.STEEL, C.steel, .35, F.RIVET).with([0, -.35, .008], null, () => g.box([1.15, .6, .008], .005)); g.mark(ctx.st.text(p.label), [0, .82, .002], X, Z, .52, ctx.light(t)); g.detail(() => g.mark(ctx.st.text('STEEL PLATE'), [0, -.35, .018], X, Z, .14, C.black)) }
        else { sheet(g, W, H, .055, [[0, 1.12], [W - .55, .42]]); g.mark(ctx.st.text(p.label), [0, .1, .002], X, Z, .62, ctx.light(t)); g.mark(ctx.st.text('FE'), [0, -.52, .002], X, Z, .26, C.white) }
        plate(g, W - .55, H - .3, .002, no, ctx); g.detail(() => { g.set(M.PAINT, shade(t, .55), .8); for (const x of [-.7, .7]) g.with([x, -H + .05, .012], null, () => g.box([.18, .05, .012], .004)) }) });
      face([0, s, 0], h[2] - .12, h[0] - .12, (W, H) => { if (cold) { g.quad([-W, -H, 0], [W, -H, 0], [W, H, 0], [-W, H, 0], true); g.set(M.STEEL, C.steel, .35, F.RIVET).with([0, 0, .008], null, () => g.box([.6, 1.1, .008], .005)) } else { sheet(g, W, H, .035, [[0, .12]]); g.mark(ctx.st.text('FE'), [0, 0, .002], X, Z, .24, C.white) } });
    }
    face(NZ, h[0] - .12, h[1] - .12, (W, H) => { if (cold) g.quad([-W, -H, 0], [W, -H, 0], [W, H, 0], [-W, H, 0], true); else sheet(g, W, H, .055, [[W - .5, .4]]); plate(g, W - .5, H - .3, .002, no, ctx) });
    if (cold) return g.with([0, 0, 1.76], null, () => { g.set(M.DARK, C.dark, .6).quad([-1.4, -1.4, 0], [1.4, -1.4, 0], [1.4, 1.4, 0], [-1.4, 1.4, 0], true) });
    // two door leaves with lock rods
    face(Z, h[0] - .12, h[1] - .12, (W, H) => { for (const s of [-1, 1]) { g.with([s * W / 2, 0, -.02], null, () => { g.set(M.PAINT, shade(t, .92), .5, F.RIVET | F.LINES).box([W / 2 - .012, H, .02], .006); g.set(M.PAINT, shade(t, .7), .8); for (const y of [-.62, 0, .62]) g.with([0, y * H, .024], null, () => g.box([W / 2 - .1, .05, .008], .004)) });
      for (const x of [.24, .92]) { g.set(M.STEEL, C.steel, .8).with([s * x * W, 0, .018], qaxis(X, -Math.PI / 2), () => g.cyl(.022, -H + .02, H - .02, 8)); g.set(M.STEEL, C.dark, .8); for (const y of [-.98, -.45, .45, .98]) g.with([s * x * W, y * (H - .06), .014], null, () => g.box([.06, .045, .014], .005)); g.detail(() => { g.set(M.STEEL, C.steel, .7).bar([s * x * W, -.25, .022], [s * (x * W - .3), -.25, .022], .018, .006, .003) }) }
      g.detail(() => { g.set(M.STEEL, C.dark, .8); for (const y of [-.8, -.3, .3, .8]) g.with([s * (W - .03), y * H, .01], null, () => g.box([.06, .07, .018], .005)) }) }
      plate(g, W * .52, H - .3, .01, no, ctx); g.detail(() => g.mark(ctx.st.text('EMPTY'), [-W * .5, .35, .004], X, Z, .22, ctx.light(t))) });
  }
  /** One plate of a box the crew live or work in: folded sheet outside, lining inside. It can be cut anywhere. */
  function wall(g, p, ctx) {
    const q = P(p.prims[0]), h = q.h, e = q.form === 1 ? q.e : [-h[0], h[0], -h[0], h[0]], o = ctx.origin(p), ow = Math.max(...o.e.map(Math.abs)), cut = b => p.burnt >> b & 1, z0 = -h[2], z1 = h[2], d = .045, home = ctx.home(p), r = rng(p.src * 31 + 5);
    g.shift = [...p.tex]; const inner = home[2] > 9 ? home[1] < -1.7 ? [M.FOIL, r() < .5 ? C.foil : C.silver, .5, 0, .8] : [M.CLOTH, r() < .3 ? srgb(0x6b6d70) : FELT, .4, 0, .85] : home[1] < -2.9 ? [M.WOOD, PLY, .6, 0, .8] : [M.PAINT, shade(p.tint, .8), .8, F.LINES, .75];
    g.set(M.PAINT, p.tint, .5); g.with([0, h[1] - d - .012, 0], null, () => g.plate(e, [0, .012, h[2]], .004, { '-x': cut(0) ? hot : null, '+x': cut(1) ? hot : null, '-z': cut(4) ? hot : null, '+z': cut(5) ? hot : null }));
    // folds keep their place in the uncut plate
    const n = Math.max(1, Math.round(ow * 2 / .31)), s = ow * 2 / n, sign = p.label ? .3 : 0; for (let i = 0; i < n; i++) { const x = -ow + (i + .5) * s - p.tex[0]; let a = z0, b = z1; const k = 24, st = (z1 - z0) / k, w = s * .3; while (a < b && (x - w < LEFT(e, h, a) || x + w > RIGHT(e, h, a))) a += st; while (b > a && (x - w < LEFT(e, h, b) || x + w > RIGHT(e, h, b))) b -= st; if (b - a < .08) continue;
      const y0 = h[1] - d, y1 = h[1] - .004, c = (a + b) / 2, L = (b - a) / 2 - .02; g.set(M.PAINT, p.tint, .5).with([x, 0, c], null, () => g.solid((u, v, t) => [u * (v > 0 ? s * .19 : s * .31), v > 0 ? y1 : y0, t * L], .005, { skip: '-y' })) }
    if (p.label && !p.burnt) { const k = ctx.st.text(p.label), H = p.label.length > 3 ? .4 : p.label === 'FE' ? .3 : .85, dir = ctx.up(p), al = ctx.tall(p); const across = Math.abs(al) > 0; g.set(M.PAINT, p.tint, .7); const w = H * (k ? k.aspect : 1) / 2 + .08, lo = across ? [w, H / 2 + .06] : [H / 2 + .06, w]; g.with([0, h[1] - .006, .1], null, () => g.box([lo[0], .005, lo[1]], .002)); g.mark(k, [0, h[1] - .001, .1], across ? al > 0 ? [-1, 0, 0] : X : dir > 0 ? NZ : Z, Y, H, ctx.light(p.tint)) }
    const yb = h[1] - d - .03; if (h[1] * 2 > .06) { const y = -h[1] + .004; g.set(...inner).quad([e[0] + .02, y, z0 + .02], [e[1] - .02, y, z0 + .02], [e[3] - .02, y, z1 - .02], [e[2] + .02, y, z1 - .02], true); g.set(M.PAINT, shade(p.tint, .7), .7, 0, .8); for (const [a, b, c] of [[[e[0], z0], [e[1], z0], 4], [[e[2], z1], [e[3], z1], 5], [[e[0], z0], [e[2], z1], 0], [[e[1], z0], [e[3], z1], 1]]) { if (cut(c)) continue; const m = [(a[0] + b[0]) / 2, 0, (a[1] + b[1]) / 2], l = Math.hypot(b[0] - a[0], b[1] - a[1]) / 2, k = [m[0] - Math.sign(m[0]) * (c < 2 ? .012 : 0), (yb - h[1]) / 2, m[2] - Math.sign(m[2]) * (c > 3 ? .012 : 0)]; g.with(k, qlook([b[0] - a[0], 0, b[1] - a[1]]), () => g.box([.011, (yb + h[1]) / 2, l - .015], .003)) } }
    // the felt is sewn down in strips, with orange webbing to hold on to
    if (inner[0] === M.CLOTH) g.detail(() => { const y = -h[1] + .002, m = Math.max(1, Math.round(ow * 2 / .62)), w = ow * 2 / m; for (let i = 1; i < m; i++) { const x = -ow + i * w - p.tex[0], strap = i % 2 === 1; if (x - .04 < Math.max(e[0], e[2]) || x + .04 > Math.min(e[1], e[3])) continue; const L = (z1 - z0) / 2 - .05; if (strap) { g.set(M.CLOTH, C.orange, .5).with([x, y - .001, 0], null, () => g.box([.022, .005, L], .003)); g.set(M.STEEL, C.steel, .5); for (let k = -L + .1; k < L; k += .55) g.with([x, y - .004, k], null, () => g.box([.03, .005, .02], .003)) } else g.set(M.DARK, C.dark, .4).with([x, y, 0], null, () => g.box([.006, .003, L], .002)) } });
    g.shift = [0, 0, 0];
  }
  /** Square steel bars, galvanised, with a casting wherever a piece is a cube. */
  function cage(g, p, ctx) {
    each(g, p, q => { const h = q.h; if (Math.max(...h) - Math.min(...h) < .01) { castings(g, h, h[0]); g.set(M.STEEL, shade(ZINC, .7), .9).box(h.map(v => v * .97), .02); return }
      g.set(M.PAINT, p.tint, .5, F.LINES).box(h, .014); const a = h.indexOf(Math.max(...h)); if (h[a] > .6) g.detail(() => { g.set(M.HOLE, C.black, .5, 0, .35); const b = (a + 1) % 3, c = (a + 2) % 3, n = Math.floor(h[a] / .45); for (let i = -n; i <= n; i++) for (const s of [-1, 1]) for (const k of [b, c]) if (h[k === b ? c : b] > .07) { const o = [0, 0, 0], d = [0, 0, 0]; o[a] = i * .45 * h[a] / (n * .45 + .25); o[k] = s * (h[k] + .001); d[k] = s; g.with(o, qlook(d), () => g.lathe([[0, 0], [.032, 0]], 8)) } }) });
    if (p.name === 'Bow cover') g.mark(ctx.st.text('BOW'), [0, 1.4, -.046], NX, NZ, .8, C.bone);
    if (!p.label) return;
    // the number of the place, on every arm head
    if (p.name === 'Box arm' || p.prims.length > 8) for (const r of p.prims) { const q = P(r); if (Math.abs(q.h[1] - .62) > .01 || Math.abs(q.h[0] - .16) > .01) continue; const one = p.name === 'Box arm', s = Math.sign(one ? p.pos[0] : q.pos[0]); g.with(vadd(q.pos, [s * (q.h[0] + .003), 0, 0]), qlook([s, 0, 0]), () => { const n = +(one ? p.label : s < 0 ? '03' : '04'), up = ((n - 1) >> 1) * 4 + (n - 1) % 2 + 1; for (const e of [1, -1]) g.with([0, e * .36, 0], null, () => { sign(g, C.white, .4).box([.11, .15, .004], .002); g.mark(ctx.st.text(String(e > 0 ? up : up + 2).padStart(2, '0')), [0, .03, .004], X, Z, .17, C.black); g.mark(ctx.st.map.bars, [0, -.1, .004], X, Z, .05, C.black) }) }) }
    if (p.name !== 'Box arm') for (const s of [-1, 1]) g.mark(ctx.st.text(p.label), [0, 1.84, s * .251], [s, 0, 0], [0, 0, s], .1, C.black);
  }
  /** Electromagnet: windings round three poles, pole faces towards the box. */
  function clamp(g, p, ctx) {
    const h = p.half, s = Math.sign(p.pos[0]) || 1; g.with([0, 0, 0], qlook([s, 0, 0]), () => { const W = h[2], H = h[1], D = h[0]; // z towards the box, x along the ship
      g.set(M.PAINT, C.dark, .7, F.RIVET).with([0, 0, -D * .72], null, () => g.box([W, H, D * .28], .012)); g.set(M.HAZARD, C.yellow, .7); for (const y of [-1, 1]) g.with([0, y * (H - .05), 0], null, () => g.box([W, .05, D * .7], .01)); for (const x of [-1, 1]) g.with([x * (W - .04), 0, 0], null, () => g.box([.04, H - .1, D * .7], .01));
      const n = 3, w = (W - .12) / n; for (let i = 0; i < n; i++) { const x = -W + .12 + w * (2 * i + 1) - .0; g.set(M.STEEL, C.steel, .4).with([x, 0, D * .3], null, () => g.box([w * .42, H - .32, D * .68], .02)); g.set(M.COPPER, C.copper, .35); for (let k = 0; k < 3; k++) { const o = .035 + k * .045; for (const a of [-1, 1]) { g.with([x + a * (w * .42 + o), 0, D * .18], null, () => g.box([.017, H - .3 + o, D * .42], .008)); g.with([x, a * (H - .32 + o), D * .18], null, () => g.box([w * .42 + o, .017, D * .42], .008)) } } }
      g.set(M.DARK, C.black, .5).with([0, 0, -D * .3], null, () => g.box([W - .08, H - .1, D * .2], .01)); g.set(M.TELL, [.35, .55, 1], .3, F.LIT); for (const y of [-1, 1]) g.with([0, y * (H - .05), D * .72], null, () => g.box([W * .5, .018, .006], .003));
      // three windows on the side you cut it from: they go out one by one as the charge drains
      g.with([0, 0, -D], [0, 1, 0, 0], () => { for (const e of [-1, 1]) { g.set(M.DARK, C.black, .5).with([e * W * .62, 0, .004], null, () => g.box([.36, .09, .004], .003)); for (let i = 0; i < 3; i++) g.set(M.TELL, [.45, .65, 1], .012 + .055 * i, F.LIT).with([e * W * .62 + (i - 1) * .22, 0, .01], null, () => g.box([.085, .055, .004], .002)) } });
      g.detail(() => { g.with([0, 0, -D], [0, 1, 0, 0], () => { for (const e of [-1, 1]) { g.mark(ctx.st.map.volt, [e * W * .62, H * .45, .002], X, Z, .26, C.yellow); g.mark(ctx.st.text('MAGNET'), [e * W * .62, -H * .32, .002], X, Z, .16, C.white) } }) }) });
  }
  /** Rolled sheet steel, strapped. */
  function roll(g, p, ctx) { each(g, p, q => { const r = q.e[0], L = q.h[2], b = r * .36; g.set(M.STEEL, C.steel, .45, F.LINES).lathe([[r * .985, -L], [r * .985, L]], 40); g.set(M.DARK, C.dark, .7).lathe([[b, -L], [b, L]], 24, { inside: true }); for (const s of [-1, 1]) for (let i = 0; i < 9; i++) { const a = mix(b, r * .985, i / 9), c = mix(b, r * .985, (i + 1) / 9), z = s * (L - (i * 7 % 4) * .012); g.set(M.STEEL, shade(C.steel, i % 2 ? .8 : 1), .6, 0, .9).lathe(s > 0 ? [[c, z], [a, z]] : [[a, z], [c, z]], 40, { crease: 2 }) } g.set(M.DARK, C.dark, .6); for (const z of [-.6, 0, .6]) g.lathe([[r * .985, z * L - .03], [r, z * L - .028], [r, z * L + .028], [r * .985, z * L + .03]], 40, { crease: 2 }); g.detail(() => { g.with([0, r, .3 * L], qlook(Y), () => { sign(g, C.white, .3).with([0, 0, -.004], null, () => g.box([.2, .14, .004], .002)); g.mark(ctx.st.map.bars, [0, 0, .001], X, Z, .09, C.black) }) }) }) }
  /** Wall fittings of the crew boxes, front towards the room: a rack of radio drawers, or a galley with its oven and bins. */
  function fitting(g, p, ctx) {
    const h = p.half, s = -Math.sign(p.pos[0]) || 1, W = h[2], H = h[1], D = h[0], put = (x, y, z, b, r = .006) => g.with([x, y, z], null, () => g.box(b, r));
    g.with([0, 0, 0], qlook([s, 0, 0]), () => {
      g.set(M.PAINT, p.tint, .5, F.RIVET); put(0, 0, -.03, [W, H, D - .03], .012); const f = D - .06;
      if (p.name === 'Radio rack') {
        g.set(M.STEEL, C.steel, .5); for (const x of [-1, 1]) put(x * (W - .025), 0, f + .02, [.025, H, .02], .004);
        const rows = [.1, .16, .08, .12, .09], k = (H - .02) / rows.reduce((a, b) => a + b); let y = H - .01; rows.forEach((r, i) => { const a = r * k; y -= a; g.set(M.DARK, i % 2 ? C.dark : shade(C.dark, 1.7), .12); put(0, y, f + .01, [W - .055, a - .006, .012], .004);
          if (i === 1) { g.set(M.SCREEN, [.25, .8, .55], .4); put(-W * .3, y, f + .024, [W * .4, a * .62, .003], .002) }
          g.detail(() => { g.set(M.STEEL, C.silver, .4); for (const x of [-1, 1]) g.bar([x * (W - .09), y - a * .5, f + .045], [x * (W - .09), y + a * .5, f + .045], .008, .008, .003); const n = i === 1 ? 2 : i % 2 ? 3 : 5; for (let j = 0; j < n; j++) { const x = i === 1 ? W * (.3 + j * .28) : -W * .55 + j * W * 1.1 / (n - 1); g.set(M.DARK, i % 2 ? C.black : C.steel, .1).with([x, y, f + .022], null, () => g.cyl(i % 2 ? .026 : .014, 0, .022, 12, .003)) } });
          y -= a });
        g.detail(() => { g.set(M.RUBBER, C.black, .1); for (const x of [-.3, .1]) g.tube([[x * W, -H + .06, f + .03], [x * W + .05, -H * .72, f + .05], [x * W + .16, -H * .4, f + .03]], .009, 6, .03) });
        return;
      }
      // galley: two bins above, oven and tap in the middle, tray slots below
      const t = shade(p.tint, .85); g.set(M.STEEL, C.silver, .35); put(0, -H * .12, f + .025, [W - .03, .015, .025], .004);
      for (const x of [-1, 1]) { g.set(M.PAINT, t, .6); put(x * W * .5, H * .7, f + .012, [W * .5 - .025, H * .3 - .025, .014]); g.set(M.STEEL, C.steel, .6); put(x * W * .5, H * .47, f + .034, [.09, .012, .012], .004) }
      g.set(M.STEEL, C.silver, .4); put(-W * .42, H * .15, f + .012, [W * .5, H * .24, .014]); g.set(M.HOLE, C.black, .3, 0, .4); put(-W * .42, H * .17, f + .027, [W * .36, H * .14, .003], .002); g.set(M.STEEL, C.dark, .6); put(-W * .42, H * .36, f + .038, [W * .36, .012, .012], .004);
      g.set(M.DARK, C.dark, .5); put(W * .54, H * .15, f + .006, [W * .38, H * .24, .008]);
      for (let i = 0; i < 6; i++) { const y = -H * .22 - i * H * .125; g.set(M.PAINT, i % 3 ? t : srgb(0xc96a2a), .6); put(0, y - .02, f + .01, [W - .06, H * .055, .012], .004) }
      g.detail(() => { g.set(M.STEEL, C.silver, .3).tube([[W * .54, H * .02, f + .02], [W * .54, H * .22, f + .02], [W * .54, H * .27, f + .035], [W * .54, H * .18, f + .05]], .012, 8, .02); g.set(M.LAMP, C.cold, .3); put(W * .75, H * .3, f + .017, [.02, .008, .003], .001) });
    });
  }
  return { Freight: box, Corrugate: wall, Cage: cage, Clamp: clamp, Roll: roll, Fitting: fitting };
};
