// Models for Slow Abacus and its load: one freight box, repeated, and the magnets that hold it.
// Everything stays inside the convex pieces the game core cuts and collides with.
import { M, F, rng, mix, vadd, vmul, qlook, qaxis } from './geo.js';
const srgb = h => [16, 8, 0].map(s => ((h >> s & 255) / 255) ** 2.2), X = [1, 0, 0], Y = [0, 1, 0], Z = [0, 0, 1], NZ = [0, 0, -1], ZINC = srgb(0x9aa0a4), FELT = srgb(0x77797b), PLY = srgb(0x8a6a45);

export const freight = ({ C, P, each, handle, shade, LEFT, RIGHT }) => {
  const hot = [M.CUT, C.steel, 1, 0], number = p => 'CUF ' + String(4100 + (p.src * 137) % 5800);
  /** Folded sheet facing +z with its folds upright: half width W, half height H, `d` deep. `flat` lists [centre, half width] left smooth for lettering. */
  function sheet(g, W, H, d, flat = []) {
    const at = [], pitch = .31, n = Math.max(1, Math.round(W * 2 / pitch)), s = W * 2 / n; for (let i = 0; i < n; i++) { const x = -W + i * s; at.push([x, 0], [x + s * .36, 0], [x + s * .5, -d], [x + s * .86, -d]) } at.push([W, 0]);
    const isFlat = x => flat.some(f => Math.abs(x - f[0]) < f[1] + s * .5), pts = at.map(([x, z]) => [x, isFlat(x) ? 0 : z]);
    for (let i = 0; i < pts.length - 1; i++) { const [a, z0] = pts[i], [b, z1] = pts[i + 1]; g.quad([a, -H, z0], [b, -H, z1], [b, H, z1], [a, H, z0]) }
  }
  /** The plate every box carries in the same corner: number, bars, and what it may weigh. */
  function plate(g, x, y, z, no, ctx) { g.set(M.PAINT, C.white, .35).with([x, y, z + .006], null, () => g.box([.36, .17, .006], .004)); g.mark(ctx.st.map.bars, [x, y - .055, z + .012], X, Z, .1, C.black); g.fine(() => g.mark(ctx.st.text(no, 36), [x, y + .075, z + .012], X, Z, .11, C.black)) }
  function castings(g, h, r = .1) { g.set(M.STEEL, shade(ZINC, .8), .5); for (const x of [-1, 1]) for (const y of [-1, 1]) for (const z of [-1, 1]) g.with([x * (h[0] - r), y * (h[1] - r), z * (h[2] - r)], null, () => { g.box([r, r, r], .014); g.detail(() => { g.set(M.HOLE, C.black, .4, 0, .3); for (const d of [[x, 0, 0], [0, y, 0], [0, 0, z]]) g.with(vmul(d, r + .001), qlook(d), () => g.lathe([[0, 0], [r * .5, 0]], 10)); g.set(M.STEEL, shade(ZINC, .8), .5) }) }) }
  function edges(g, h, tint) { g.set(M.PAINT, tint, .55); const r = .07; for (const a of [-1, 1]) for (const b of [-1, 1]) { g.with([a * (h[0] - r), 0, b * (h[2] - r)], null, () => g.box([r, h[1] - .18, r], .012)); g.with([a * (h[0] - r), b * (h[1] - r), 0], null, () => g.box([r, r, h[2] - .18], .012)); g.with([0, a * (h[1] - r), b * (h[2] - r)], null, () => g.box([h[0] - .18, r, r], .012)) } }
  /** A sealed freight box: folded steel, or smooth and thick with a steel plate on each face if it keeps things cold. */
  function box(g, p, ctx) {
    const cold = p.name.startsWith('Cold'), h = [1.5, 1.5, 2.35], t = p.tint, no = number(p); castings(g, h); edges(g, h, cold ? ZINC : t);
    const face = (d, W, H, f) => g.with([d[0] * (h[0] - .03), d[1] * (h[1] - .03), d[2] * (h[2] - .03)], qlook(d), () => { g.set(M.PAINT, t, cold ? .3 : .5, cold ? F.RIVET | F.LINES : 0); f(W, H) });
    for (const s of [-1, 1]) {
      face([s, 0, 0], h[2] - .12, h[1] - .12, (W, H) => {
        if (cold) { g.quad([-W, -H, 0], [W, -H, 0], [W, H, 0], [-W, H, 0], true); g.set(M.STEEL, C.steel, .35, F.RIVET).with([0, -.35, .008], null, () => g.box([1.15, .6, .008], .005)); g.mark(ctx.st.text(p.label), [0, .82, .002], X, Z, .52, ctx.light(t)); g.detail(() => g.mark(ctx.st.text('STEEL PLATE'), [0, -.35, .018], X, Z, .14, C.black)) }
        else { sheet(g, W, H, .055, [[0, 1.12], [W - .55, .42]]); g.mark(ctx.st.text(p.label), [0, .1, .002], X, Z, .62, ctx.light(t)) }
        plate(g, W - .55, H - .3, .002, no, ctx); g.detail(() => { g.set(M.PAINT, shade(t, .55), .8); for (const x of [-.7, .7]) g.with([x, -H + .05, .012], null, () => g.box([.18, .05, .012], .004)) }) });
      face([0, s, 0], h[2] - .12, h[0] - .12, (W, H) => { if (cold) { g.quad([-W, -H, 0], [W, -H, 0], [W, H, 0], [-W, H, 0], true); g.set(M.STEEL, C.steel, .35, F.RIVET).with([0, 0, .008], null, () => g.box([.6, 1.1, .008], .005)) } else sheet(g, W, H, .035) });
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
    if (p.label && !p.burnt) { const k = ctx.st.text(p.label), H = p.label.length > 3 ? .5 : .85, dir = ctx.up(p), al = ctx.tall(p); const across = Math.abs(al) > 0; g.set(M.PAINT, p.tint, .7); const w = H * (k ? k.aspect : 1) / 2 + .08, lo = across ? [w, H / 2 + .06] : [H / 2 + .06, w]; g.with([0, h[1] - .006, .1], null, () => g.box([lo[0], .005, lo[1]], .002)); g.mark(k, [0, h[1] - .001, .1], across ? al > 0 ? [-1, 0, 0] : X : dir > 0 ? NZ : Z, Y, H, ctx.light(p.tint)) }
    const yb = h[1] - d - .03; if (h[1] * 2 > .06) { const y = -h[1] + .004; g.set(...inner).quad([e[0] + .02, y, z0 + .02], [e[1] - .02, y, z0 + .02], [e[3] - .02, y, z1 - .02], [e[2] + .02, y, z1 - .02], true); g.set(M.PAINT, shade(p.tint, .7), .7, 0, .8); for (const [a, b, c] of [[[e[0], z0], [e[1], z0], 4], [[e[2], z1], [e[3], z1], 5], [[e[0], z0], [e[2], z1], 0], [[e[1], z0], [e[3], z1], 1]]) { if (cut(c)) continue; const m = [(a[0] + b[0]) / 2, 0, (a[1] + b[1]) / 2], l = Math.hypot(b[0] - a[0], b[1] - a[1]) / 2, k = [m[0] - Math.sign(m[0]) * (c < 2 ? .012 : 0), (yb - h[1]) / 2, m[2] - Math.sign(m[2]) * (c > 3 ? .012 : 0)]; g.with(k, qlook([b[0] - a[0], 0, b[1] - a[1]]), () => g.box([.011, (yb + h[1]) / 2, l - .015], .003)) } }
    g.shift = [0, 0, 0];
  }
  /** Square steel bars, galvanised, with a casting wherever a piece is a cube. */
  function cage(g, p, ctx) {
    each(g, p, q => { const h = q.h; if (Math.max(...h) - Math.min(...h) < .01) { castings(g, h, h[0]); g.set(M.STEEL, shade(ZINC, .7), .9).box(h.map(v => v * .97), .02); return }
      g.set(M.PAINT, p.tint, .5, F.LINES).box(h, .014); const a = h.indexOf(Math.max(...h)); if (h[a] > .6) g.detail(() => { g.set(M.HOLE, C.black, .5, 0, .35); const b = (a + 1) % 3, c = (a + 2) % 3, n = Math.floor(h[a] / .45); for (let i = -n; i <= n; i++) for (const s of [-1, 1]) for (const k of [b, c]) if (h[k === b ? c : b] > .07) { const o = [0, 0, 0], d = [0, 0, 0]; o[a] = i * .45 * h[a] / (n * .45 + .25); o[k] = s * (h[k] + .001); d[k] = s; g.with(o, qlook(d), () => g.lathe([[0, 0], [.032, 0]], 8)) } }) });
    if (!p.label) return;
    if (p.name === 'Box arm') { const s = Math.sign(p.pos[0]), q = P(p.prims[1]), k = ctx.st.text(p.label); g.with(vadd(q.pos, [s * (q.h[0] + .003), 0, 0]), qlook([s, 0, 0]), () => { g.set(M.PAINT, C.white, .4).box([.1, .2, .004], .002); g.mark(k, [0, .06, .004], X, Z, .15, C.black); g.mark(ctx.st.map.bars, [0, -.1, .004], Y, Z, .05, C.black) }) }
    else for (const s of [-1, 1]) g.mark(ctx.st.text(p.label), [0, 1.84, s * .251], [s, 0, 0], [0, 0, s], .1, C.black);
  }
  /** Electromagnet: windings round three poles, pole faces towards the box. */
  function clamp(g, p, ctx) {
    const h = p.half, s = Math.sign(p.pos[0]) || 1; g.with([0, 0, 0], qlook([s, 0, 0]), () => { const W = h[2], H = h[1], D = h[0]; // z towards the box, x along the ship
      g.set(M.PAINT, C.dark, .7, F.RIVET).with([0, 0, -D * .72], null, () => g.box([W, H, D * .28], .012)); g.set(M.HAZARD, C.yellow, .7); for (const y of [-1, 1]) g.with([0, y * (H - .05), 0], null, () => g.box([W, .05, D * .7], .01)); for (const x of [-1, 1]) g.with([x * (W - .04), 0, 0], null, () => g.box([.04, H - .1, D * .7], .01));
      const n = 3, w = (W - .12) / n; for (let i = 0; i < n; i++) { const x = -W + .12 + w * (2 * i + 1) - .0; g.set(M.STEEL, C.steel, .4).with([x, 0, D * .3], null, () => g.box([w * .42, H - .32, D * .68], .02)); g.set(M.COPPER, C.copper, .35); for (let k = 0; k < 3; k++) { const o = .035 + k * .045; for (const a of [-1, 1]) { g.with([x + a * (w * .42 + o), 0, D * .18], null, () => g.box([.017, H - .3 + o, D * .42], .008)); g.with([x, a * (H - .32 + o), D * .18], null, () => g.box([w * .42 + o, .017, D * .42], .008)) } } }
      g.set(M.DARK, C.black, .5).with([0, 0, -D * .3], null, () => g.box([W - .08, H - .1, D * .2], .01)); g.set(M.TELL, [.35, .55, 1], .3, F.LIT); for (const y of [-1, 1]) g.with([0, y * (H - .05), D * .72], null, () => g.box([W * .5, .018, .006], .003));
      g.detail(() => { g.with([0, 0, -D], [0, 1, 0, 0], () => { g.mark(ctx.st.map.volt, [W * .5, 0, .002], X, Z, .3, C.yellow); g.mark(ctx.st.text('MAGNET'), [-W * .25, 0, .002], X, Z, .16, C.white) }) }) });
  }
  /** Permanent magnet on top of a station: a thick disc of ring poles with no cable to it. */
  function guide(g, p, ctx) {
    each(g, p, q => { const r = q.e[0], L = q.h[2]; g.set(M.DARK, C.dark, .8).lathe([[0, -L], [r * .5, -L], [r * .9, -L * .5], [r * .97, -L * .4]], 40); g.set(M.HAZARD, C.yellow, .7).lathe([[r * .97, -L * .4], [r, -L * .36], [r, L * .5], [r * .97, L * .54]], 40); g.set(M.STEEL, C.steel, .8).lathe([[r * .97, L * .54], [r * .97, L * .9], [r * .94, L], [r * .74, L], [r * .74, L * .8]], 40, { crease: 2 }); g.set(M.PAINT, C.red, .6).lathe([[r * .74, L * .8], [r * .52, L * .8], [r * .52, L]], 40, { crease: 2 }); g.set(M.STEEL, C.steel, .8).lathe([[r * .52, L], [r * .3, L], [r * .3, L * .8]], 40, { crease: 2 }); g.set(M.PAINT, C.red, .6).lathe([[r * .3, L * .8], [0, L * .8]], 30);
      g.detail(() => { for (let i = 0; i < 12; i++) { const a = i / 12 * 6.283; g.set(M.STEEL, C.dark).bolt([Math.cos(a) * r * .84, Math.sin(a) * r * .84, L], Z, .022) } const k = ctx.st.text('NO SWITCH'); for (let i = 0; i < 3; i++) { const a = i / 3 * 6.283 + .3, d = [Math.cos(a), Math.sin(a), 0]; g.set(M.PAINT, C.black, .5).with(vadd(vmul(d, r * .985), [0, 0, L * .07]), qlook(d, Z), () => { g.box([.42, L * .3, .03], .006); g.mark(k, [0, 0, .031], X, Z, L * .42, C.yellow) }) } }) })
  }
  /** Rolled sheet steel, strapped. */
  function roll(g, p, ctx) { each(g, p, q => { const r = q.e[0], L = q.h[2], b = r * .36; g.set(M.STEEL, C.steel, .45, F.LINES).lathe([[r * .985, -L], [r * .985, L]], 40); g.set(M.DARK, C.dark, .7).lathe([[b, -L], [b, L]], 24, { inside: true }); for (const s of [-1, 1]) for (let i = 0; i < 9; i++) { const a = mix(b, r * .985, i / 9), c = mix(b, r * .985, (i + 1) / 9), z = s * (L - (i * 7 % 4) * .012); g.set(M.STEEL, shade(C.steel, i % 2 ? .8 : 1), .6, 0, .9).lathe(s > 0 ? [[c, z], [a, z]] : [[a, z], [c, z]], 40, { crease: 2 }) } g.set(M.DARK, C.dark, .6); for (const z of [-.6, 0, .6]) g.lathe([[r * .985, z * L - .03], [r, z * L - .028], [r, z * L + .028], [r * .985, z * L + .03]], 40, { crease: 2 }); g.detail(() => { g.with([0, r, .3 * L], qlook(Y), () => { g.set(M.PAINT, C.white, .3).with([0, 0, -.004], null, () => g.box([.2, .14, .004], .002)); g.mark(ctx.st.map.bars, [0, 0, .001], X, Z, .09, C.black) }) }) }) }
  return { Freight: box, Corrugate: wall, Cage: cage, Clamp: clamp, Guide: guide, Roll: roll };
};
