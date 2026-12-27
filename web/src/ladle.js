// Models that only the Cloud Ladle has: process vessels with work platforms, grit screens, hanging tags and the stains under old flanges.
import { M, F, rng, vadd, vmul, unit, cross, qrot, qlook } from './geo.js';
import { C } from './models.js';
/** Where this ship is in the list. */
export const LADLE = 6;
const srgb = h => [16, 8, 0].map(s => ((h >> s & 255) / 255) ** 2.2), Y = [0, 1, 0], NY = [0, -1, 0], Z = [0, 0, 1], NZ = [0, 0, -1];
const rust = srgb(0x5b3015), soot = srgb(0x2a2622), enamel = srgb(0xd9d3c0);
const P = p => ({ form: p[0], pos: p.slice(1, 4), rot: p.slice(4, 8), h: p.slice(8, 11), e: p.slice(11, 15) });
/** Streaks that ran down from a leak and dried. Drawn once into the stencil sheet. */
const drip = (st, k) => st.map['drip' + k] || st.put('drip' + k, 72, 110, (x, w, h) => { x.beginPath(); x.moveTo(0, 0); x.lineTo(w, 0); for (let i = 12; i >= 0; i--) x.lineTo(i / 12 * w, 3 + 9 * Math.abs(Math.sin(i * 2.7 + k))); x.fill(); const r = rng(k * 7 + 3); for (let i = 0; i < 26; i++) { const a = 5 + r() * 62, b = .5 + r() * r() * 2.6, l = h * (.12 + r() * r() * .86); x.beginPath(); x.moveTo(a - b, 0); x.lineTo(a + b, 0); x.lineTo(a + b * .25, l); x.lineTo(a - b * .25, l); x.fill() } });

/** What the inside of the hull is covered with: bare scoured steel, rubber against the acid, foil blanket, then enamel where people sat. */
export function lining(z, r) {
  if (z < -6.6) return [M.STEEL, r() < .5 ? srgb(0x7c7a76) : srgb(0x8a8780), .45, F.LINES, .8];
  if (z < -2.2) return [M.RUBBER, r() < .3 ? srgb(0x626b63) : srgb(0x545c56), .75, F.LINES, .85];
  if (z < 2.4) return [M.FOIL, r() < .6 ? C.foil : C.silver, .6, 0, .8];
  return [M.PAINT, r() < .25 ? srgb(0xb9b08f) : srgb(0xcbc4aa), .3, F.RIVET | F.LINES, .85];
}
/** A standing vessel: clad body with weld bands, dished ends, ring platforms with rails, a ladder and its number. */
function vessel(g, p, ctx) {
  const Q = p.prims.map(P), body = Q[0], r = body.e[0], L = body.h[2];
  g.set(M.PAINT, p.tint, .6, F.LINES).lathe([[r * .5, -L], [r * .97, -L + .04], [r * .97, L - .04], [r * .5, L]], 32);
  g.set(M.STEEL, C.steel, .75); const n = Math.max(2, Math.round(L / .5)); for (let i = 0; i <= n; i++) { const z = -L + .07 + i * (L * 2 - .14) / n; g.lathe([[r * .96, z - .035], [r, z - .03], [r, z + .03], [r * .96, z + .035]], 32, { crease: 2 }) }
  for (const q of Q.slice(1)) g.with(q.pos, q.rot, () => {
    const [a, b] = q.e, h = q.h[2]; if (h > .07) { g.set(M.PAINT, p.tint, .6).lathe([[a * .97, -h], [a * .96, -h * .2], [b, h], [0, h]], 32); return }
    g.set(M.TREAD, C.dark, .7).lathe([[r * .9, h], [r * .9, -h], [a, -h], [a, h], [r * .9, h]], 32, { crease: 2 }); // floor
    g.detail(() => { g.set(M.PAINT, C.yellow, .8); const k = 12, at = (i, z) => [Math.cos(i / k * 6.283) * (a - .03), Math.sin(i / k * 6.283) * (a - .03), z]; for (const z of [.36, .66]) for (let i = 0; i < k; i++) if (i !== 3) g.rod(at(i, z), at(i + 1, z), .014, 5, false); for (let i = 0; i < k; i++) g.rod(at(i, h), at(i, .67), .016, 5, false) }) });
  // ladder up the side, in the gap of the rails
  g.detail(() => { g.set(M.STEEL, C.steel, .75); const a = 3.5 / 12 * 6.283, c = [Math.cos(a), Math.sin(a), 0], s = [-c[1], c[0], 0], at = (d, z) => vadd(vadd(vmul(c, r + .09), vmul(s, d)), [0, 0, z]); for (const d of [-.17, .17]) g.rod(at(d, -L + .05), at(d, L - .1), .016, 6); for (let z = -L + .2; z < L - .15; z += .3) g.rod(at(-.17, z), at(.17, z), .012, 5, false) });
  if (p.label) for (const s of [-1, 1]) { const m = ctx.st.text(p.label), a = [s, 0, 0]; wrap(g, m, Math.min(.42, r * 1.5 / (m?.aspect || 3)), (u, v) => { const t = (s > 0 ? 0 : Math.PI) + u / r; return [Math.cos(t) * r * .985, Math.sin(t) * r * .985, L * .1 + v] }, 10, 1, C.black) }
  const R = rng(p.src * 13 + 1); g.detail(() => { for (let i = 0; i < 4; i++) { const a = R() * 6.283, d = [Math.cos(a), Math.sin(a), 0], w = R.r(.3, .55); g.mark(drip(ctx.st, i % 3), vadd(vmul(d, r * .985), [0, 0, R.r(-.5, .6) * L]), cross(Z, d), d, w, i % 2 ? rust : soot) } });
}
function screen(g, p) { // bars across the throat, with what they caught
  const h = p.half, t = .05; g.set(M.PAINT, p.tint, .8, F.RIVET); for (const s of [-1, 1]) { g.span([s * h[0] - (s > 0 ? t : 0), -h[1], -h[2]], [s * h[0] + (s > 0 ? 0 : t), h[1], h[2]], .01); g.span([-h[0] + t, s * h[1] - (s > 0 ? t : 0), -h[2]], [h[0] - t, s * h[1] + (s > 0 ? 0 : t), h[2]], .01) }
  g.set(M.STEEL, srgb(0x77706a), .8); const n = Math.round(h[0] * 2 / .13); for (let i = 1; i < n; i++) g.bar([-h[0] + i * h[0] * 2 / n, -h[1] + t, 0], [-h[0] + i * h[0] * 2 / n, h[1] - t, 0], .012, .035, .003);
  for (const y of [-.5, 0, .5]) g.span([-h[0] + t, y * h[1] - .02, -.02], [h[0] - t, y * h[1] + .02, .02], .004);
  const r = rng(p.src); g.detail(() => { g.set(M.RUST, srgb(0x6b5a45), .7); for (let i = 0; i < 16; i++) { const s = r.r(.03, .08); g.with([r.r(-.9, .9) * h[0], r.r(-.95, .4) * h[1], -.03], null, () => g.ball([s, s * r.r(.6, 1), .04], 7)) } });
}
/** A fat pipe whose first end is an open mouth. */
function duct(g, p) {
  const Q = p.prims.map(P), r = Q[0].e[0], n = Q.length; g.set(M.STEEL, p.tint, .6, F.LINES);
  Q.forEach((q, i) => g.with(q.pos, q.rot, () => { const L = q.h[2] - r * .6, a = i ? -L : -L - r * .2, b = i < n - 1 ? L : L + r * .3; g.set(M.PAINT, p.tint, .65, F.LINES).lathe([[r * .86, a], [r * .86, b]], 28); g.set(M.STEEL, C.steel, .75); for (let z = a + .12; z < b; z += .55) g.lathe([[r * .84, z - .03], [r * .95, z - .025], [r * .95, z + .025], [r * .84, z + .03]], 28, { crease: 2 });
    if (!i) { g.set(M.STEEL, C.steel, .7).lathe([[r * .84, a + .1], [r, a + .02], [r, a], [r * .78, a]], 28, { crease: 2 }); g.set(M.HOLE, C.black, .5, 0, .25).lathe([[r * .78, a], [r * .78, a + 1.1], [0, a + 1.1]].reverse(), 28, { inside: false }) }
    if (i < n - 1) g.set(M.PAINT, p.tint, .65).with([0, 0, L], null, () => g.ball([r * .86, r * .86, r * .86], 24)) }));
}
/** Lettering bent round a surface: `fn(u, v)` gives the point `u` metres along the line of text and `v` metres up from its middle. */
function wrap(g, m, h, fn, nx, ny, tint) {
  if (!m) return; const w = h * m.aspect, keep = [g.mat, g.col, g.wear, g.flags, g.ao]; g.set(M.DECAL, tint, .6);
  const U = i => m.u0 + (m.u1 - m.u0) * i / nx, V = j => m.v0 + (m.v1 - m.v0) * j / ny, A = (i, j) => fn((i / nx - .5) * w, (j / ny - .5) * h);
  for (let i = 0; i < nx; i++) for (let j = 0; j < ny; j++) g.quad(A(i, j), A(i + 1, j), A(i + 1, j + 1), A(i, j + 1), false, [[U(i), V(j)], [U(i + 1), V(j)], [U(i + 1), V(j + 1)], [U(i), V(j + 1)]]);
  [g.mat, g.col, g.wear, g.flags, g.ao] = keep;
}
const mix = (a, x, b, y, c, z) => [0, 1, 2].map(i => a[i] * x + b[i] * y + c[i] * z);
/** The word on both sides of a drum that lies down, bent to its side and the right way up. */
function name(g, p, ctx, r, tint, h = r * .62, at = 0) {
  const m = ctx.st.text(p.label), up = [-p.rot[0], -p.rot[1], -p.rot[2], p.rot[3]], A = qrot(p.rot, qrot(p.prims[0].slice(4, 8), Z)), hh = Math.min(h, p.prims[0][10] * 1.5 / (m ? m.aspect : 3));
  g.detail(() => g.with([0, 0, 0], up, () => { for (const s of [-1, 1]) { const N = vmul(cross(A, Y), s), along = cross(Y, N); wrap(g, m, hh, (u, v) => vadd(vmul(A, at), mix(along, u, N, r * Math.cos(v / r), Y, r * Math.sin(v / r))), 1, 6, tint) } }));
}
/** A lying drum: dished ends, two straps, a filler neck and its name. */
function drum(g, p, ctx) {
  const q = P(p.prims[0]), r = q.e[0], L = q.h[2], pale = p.tint[0] + p.tint[1] + p.tint[2] > .9;
  g.set(M.PAINT, p.tint, .6, F.LINES).lathe([[0, -L], [r * .6, -L + r * .12], [r * .92, -L + r * .4], [r * .97, -L + r * .7], [r * .97, L - r * .7], [r * .92, L - r * .4], [r * .6, L - r * .12], [0, L]], 32);
  g.set(M.STEEL, C.steel, .75); for (const z of [-.62, .62]) g.lathe([[r * .96, z * L - .04], [r, z * L - .035], [r, z * L + .035], [r * .96, z * L + .04]], 32, { crease: 2 });
  g.fine(() => { for (const s of [-1, 1]) for (let i = 0; i < 8; i++) { const a = i / 8 * 6.283; g.bolt([Math.cos(a) * r * .5, Math.sin(a) * r * .5, s * (L - r * .09)], [0, 0, s], .014) } });
  name(g, p, ctx, r * .98, pale ? C.black : C.white);
}
/** The catalyst bed: a finned core in a cage of tie rods between two bolted flanges, with sight glasses on the pellets. */
function bed(g, p, ctx) {
  const q = P(p.prims[0]), r = q.e[0], L = q.h[2], brass = srgb(0xb98b4a);
  g.set(M.DARK, C.dark, .6).cyl(r * .7, -L + .12, L - .12, 28, .01);
  for (const s of [-1, 1]) { g.set(M.PAINT, C.yellow, .55).lathe((s > 0 ? [[r * .7, L - .2], [r, L - .2], [r, L - .1], [r * .8, L - .1], [r * .55, L - .02], [0, L]] : [[0, -L], [r * .55, -L + .02], [r * .8, -L + .1], [r, -L + .1], [r, -L + .2], [r * .7, -L + .2]]), 32, { crease: 2 });
    g.set(M.STEEL, C.steel, .7).lathe([[r * .7, s * 1.0 - .09], [r, s * 1.0 - .08], [r, s * 1.0 + .08], [r * .7, s * 1.0 + .09]], 32, { crease: 2 }); // where the clamps grip
    g.fine(() => { for (let i = 0; i < 12; i++) { const a = i / 12 * 6.283; g.bolt([Math.cos(a) * r * .9, Math.sin(a) * r * .9, s * (L - .1)], [0, 0, s], .016) } }) }
  g.set(M.COPPER, brass, .45); for (let z = -L + .3; z < L - .25; z += .085) if (Math.abs(z) > .42 && Math.abs(Math.abs(z) - 1) > .12) g.lathe([[r * .7, z - .008], [r * .88, z - .008], [r * .88, z + .008], [r * .7, z + .008]], 28, { crease: 2 });
  g.set(M.STEEL, C.steel, .5); for (let i = 0; i < 8; i++) { const a = (i + .5) / 8 * 6.283, c = [Math.cos(a) * r * .94, Math.sin(a) * r * .94]; g.rod([...c, -L + .15], [...c, L - .15], .014, 6, false) }
  g.set(M.PAINT, enamel, .35).lathe([[r * .7, -.38], [r * .97, -.36], [r * .97, .36], [r * .7, .38]], 32, { crease: 2 });
  g.with([0, 0, 0], [-p.rot[0], -p.rot[1], -p.rot[2], p.rot[3]], () => { for (const z of [-.7, .7]) { g.set(M.COPPER, brass, .4).with([0, r * .7, z], qlook(Y), () => { g.lathe([[.1, 0], [.1, r * .27], [.075, r * .27], [.075, r * .1]], 18, { crease: 2 }); g.set(M.TELL, srgb(0xffb45e), .3, F.LIT); const R = rng(9); for (let i = 0; i < 14; i++) g.with([R.r(-.05, .05), R.r(-.05, .05), r * .2], null, () => g.ball([.018, .018, .018], 6)) }) } });
  name(g, p, ctx, r * .975, C.black, .14);
}
/** A fuel sphere with its name bent to it, above the belt. */
function sphere(g, p, ctx) {
  const R = P(p.prims[0]).h[0], X = [1, 0, 0]; g.set(M.PAINT, p.tint, .55, F.LINES).ball([R * .985, R * .985, R * .985], 40); g.set(M.STEEL, C.steel, .7); for (const a of [X, Y]) g.with([0, 0, 0], qlook(a), () => g.lathe([[R * .98, -.05], [R * 1.002, -.045], [R * 1.002, .045], [R * .98, .05]], 40, { crease: 2 }));
  g.set(M.HAZARD, C.yellow, .6).with([0, R * .8, 0], qlook(Y), () => g.lathe([[R * .575, -.09], [R * .605, -.08], [R * .42, .09]], 28)); g.set(M.DARK, C.dark, .7).with([0, R * .96, 0], qlook(Y), () => g.cyl(R * .16, 0, .09, 14));
  g.detail(() => { for (const s of [-1, 1]) { const N = [s, 0, 0], along = [0, 0, -s], on = lat0 => (u, v) => { const a = v / R + lat0, b = u / R / Math.cos(lat0); return vmul(mix(N, Math.cos(a) * Math.cos(b), along, Math.cos(a) * Math.sin(b), Y, Math.sin(a)), R * .993) };
    wrap(g, ctx.st.text('FUEL'), R * .3, on(.28), 12, 5, C.black); wrap(g, ctx.st.map.flame, R * .26, on(-.24), 4, 4, C.yellow) }
    for (let i = 0; i < 10; i++) { const a = i / 10 * 6.283; g.set(M.STEEL, C.steel).bolt([Math.cos(a) * R * .13, R * .985 + .03, Math.sin(a) * R * .13], Y, .014) } });
}
/** A steel bench with a rack of dip samples. */
function bench(g, p) {
  const h = p.half; g.set(M.STEEL, C.steel, .6).span([-h[0], h[1] - .05, -h[2]], [h[0], h[1], h[2]], .01); g.set(M.PAINT, C.dark, .7); for (const x of [-1, 1]) for (const z of [-1, 1]) g.span([x * (h[0] - .03) - .025, -h[1], z * (h[2] - .06) - .025], [x * (h[0] - .03) + .025, h[1] - .05, z * (h[2] - .06) + .025], .004);
  g.span([-h[0] + .03, -h[1] * .5, -h[2] + .06], [h[0] - .03, -h[1] * .5 + .03, h[2] - .06], .004); const R = rng(5);
  g.detail(() => { for (const [y, n] of [[h[1], 9], [-h[1] * .5 + .03, 5]]) { g.set(M.PAINT, C.black, .6).span([-.11, y, -h[2] * .85], [.11, y + .05, h[2] * .85], .006); for (let i = 0; i < n; i++) { if (R() < .15) continue; const z = (i / (n - 1) - .5) * h[2] * 1.5, t = R.r(.12, .2); g.set(M.PAINT, [srgb(0xc9b45a), srgb(0x7d6a2c), srgb(0xb8bfa8), srgb(0x4a4326)][i % 4], .15).with([0, y + .03, z], qlook(Y), () => { g.cyl(.045, 0, t, 14, .008); g.set(M.DARK, C.black, .6).cyl(.03, t, t + .035, 12, .004) }) } } });
}
/** Bare plate with a polished leading edge. */
function blade(g, p) { const q = P(p.prims[0]), h = q.h, e = q.form === 1 ? q.e : [-h[0], h[0], -h[0], h[0]], b = p.burnt, hot = [M.CUT, C.steel, 1, 0], side = {}; ['-x', '+x', , , '-z', '+z'].forEach((k, i) => { if (b >> i & 1) side[k] = hot }); g.shift = [...p.tex]; g.set(M.STEEL, p.tint, .55, F.LINES).plate(e, h, .015, side); g.shift = [0, 0, 0] }
function hopper(g, p) { const [a, b] = P(p.prims[0]).e, L = p.prims[0][10]; g.set(M.STEEL, p.tint, .6, F.RIVET).lathe([[0, -L], [a * .9, -L], [a, -L + .03], [b, L * .3], [b, L - .04], [b * .94, L], [0, L]], 24); g.set(M.PAINT, C.white, .6).with([0, 0, L], null, () => g.cyl(b * .5, -.02, .03, 18)); g.detail(() => g.set(M.PAINT, C.white, .9).with([0, 0, -L + .04], null, () => g.lathe([[a * 1.15, 0], [a * 1.02, .05]], 18))) }
/** A plate on a wire: a word and a number, so the name of a line never depends on its colour. */
function tag(g, p, ctx, at, n, drop) {
  const k = ctx.st.text(p.label), hh = .15, w = hh * (k ? k.aspect : 2) / 2 + .03, c = vadd(at, vmul(Y, -drop - .11)), s = unit(cross(Y, n));
  g.set(M.STEEL, C.steel, .6); for (const x of [-1, 1]) g.rod(vadd(at, vmul(s, x * .03)), vadd(c, vadd(vmul(s, x * w * .7), vmul(Y, .1))), .007, 5, false);
  g.with(c, qlook(n), () => { const flip = Math.abs(qrot(qlook(n), Y)[1]) < .5; g.set(M.PAINT, C.black, .5).box(flip ? [.11, w, .01] : [w, .11, .01], .004); g.set(M.PAINT, enamel, .4).box(flip ? [.095, w - .015, .012] : [w - .015, .095, .012], .003) });
  for (const f of [1, -1]) g.mark(k, vadd(c, vmul(n, f * .013)), vmul(s, f), vmul(n, f), hh, C.black);
}
const OWN = { 'Wash tower': vessel, 'Splitter': vessel, 'Splitter head': vessel, 'Grit screen': screen, 'Salt hopper': hopper, 'Gas duct': duct, 'Guide vane': blade, 'Scoop edge': blade, 'Acid drum': drum, 'Slop drum': drum, 'Sump': drum, 'Spare air flask': drum, 'Catalyst bed': bed, 'Fuel sphere': sphere, 'Sample bench': bench };
/** Draws the part if this ship has its own model for it. */
export function own(g, p, ctx) { const f = OWN[p.name]; if (f) f(g, p, ctx); return !!f }
/** What is added to a part that the common models have already drawn. */
export function extras(g, p, ctx) {
  const up = [-p.rot[0], -p.rot[1], -p.rot[2], p.rot[3]];
  if (p.name === 'Blow lever') { // a plate on a post, tipped back so it reads from above and from aft
    g.with([0, 0, 0], up, () => { const n = unit([0, .6, .8]), c = [0, .56, -.12], k = ctx.st.text(p.label), w = .3; g.set(M.STEEL, C.steel, .6).rod([0, .15, -.12], c, .02, 6, false); g.with(c, qlook(n), () => { g.set(M.PAINT, C.black, .5).box([w + .03, .125, .012], .004); g.set(M.PAINT, enamel, .4).box([w + .012, .108, .014], .003) }); g.mark(k, vadd(c, vmul(n, .016)), [1, 0, 0], n, Math.min(.17, w * 1.9 / (k ? k.aspect : 4)), C.black) }); return }
  if (p.name === 'Purge port') { const h = p.half, k = ctx.st.text(p.label), w = .27; // its word, on the side you come from and on the side the hoop is
    g.detail(() => g.with([0, 0, 0], up, () => { for (const n of [[1, 0, 0], NZ]) { const c = vadd(vmul(n, (n[0] ? h[0] : h[2]) + .012), [0, -h[1] * .55, 0]); g.with(c, qlook(n), () => { const f = Math.abs(qrot(qlook(n), Y)[1]) < .5, b = (x, y, z) => f ? [y, x, z] : [x, y, z]; g.set(M.PAINT, C.black, .5).box(b(w + .03, .115, .012), .004); g.set(M.PAINT, enamel, .4).box(b(w + .012, .098, .015), .003) }); g.mark(k, vadd(c, vmul(n, .017)), cross(Y, n), n, Math.min(.16, w * 1.8 / (k ? k.aspect : 4)), C.black) } })); return }
  if (p.name === 'Sphere saddle') { // flanges and webs under the arm, a knee between arm and pad, bolts through the pad
    const [a, b] = p.prims.map(P), s = Math.sign(b.pos[0] - a.pos[0]), y = b.pos[1] - b.h[1], x0 = a.pos[0] + s * a.h[0], x1 = b.pos[0] + s * b.h[0];
    g.set(M.PAINT, p.tint, .7, F.RIVET); for (const z of [-.3, 0, .3]) g.span([Math.min(x0, x1) + .04, y - .07, z - .015], [Math.max(x0, x1) - .04, y + .01, z + .015], .004); for (const t of [.02, .5, .98]) { const x = x0 + (x1 - x0) * t; g.span([x - .02, y - .075, -b.h[2]], [x + .02, y + .01, b.h[2]], .004) }
    g.set(M.HAZARD, C.yellow, .6).span([Math.min(x1, x1 + s * .012), b.pos[1] - b.h[1], -b.h[2]], [Math.max(x1, x1 + s * .012), b.pos[1] + b.h[1], b.h[2]], .003);
    g.set(M.STEEL, C.steel, .7); for (const z of [-.3, .3]) g.rod([x0, b.pos[1] + b.h[1] + .55, z], [x0 + s * .75, b.pos[1] + b.h[1], z], .035, 8);
    g.detail(() => { g.set(M.STEEL, C.steel, .7); for (const z of [-.45, .45]) for (let i = 0; i < 6; i++) g.bolt([x0, a.pos[1] - a.h[1] * .85 + i * a.h[1] * .34, z], [s, 0, 0], .022) }); return }
  if (p.name === 'Belly plate' || p.name === 'Bilge plate') { const o = ctx.origin(p), h = o.h, y = P(p.prims[0]).h[1], r = rng(p.src * 3 + 1), at = (x, z) => [x - p.tex[0], y, z - p.tex[2]]; // rubbing strips, and a drain with a screwed cap
    g.detail(() => { g.set(M.STEEL, rust, .85); for (const t of [-.5, .5]) { const c = at(t * h[0], 0); g.span([c[0] - .035, y - .004, -h[2] * .86 - p.tex[2]], [c[0] + .035, y + .02, h[2] * .86 - p.tex[2]], .006) }
      const c = at(0, (r() < .5 ? -1 : 1) * h[2] * .45); g.with(c, qlook(Y), () => { g.set(M.STEEL, C.steel, .7).cyl(.17, 0, .03, 24, .006); g.set(M.PAINT, C.yellow, .7).cyl(.1, .03, .06, 6, .006); g.set(M.STEEL, C.dark, .7); for (let i = 0; i < 8; i++) { const a = i / 8 * 6.283; g.bolt([Math.cos(a) * .14, Math.sin(a) * .14, .03], [0, 0, 1], .012) } });
      g.mark(ctx.st.text('DRAIN'), vadd(c, [0, .001, .27]), [1, 0, 0], Y, .1, C.white) }); }
  if (p.label && p.role !== 7 && S_PIPE.has(p.style)) g.detail(() => g.with([0, 0, 0], up, () => { // from here on the axes are the ship's
    const Q = p.prims.map(P).sort((a, b) => b.h[2] - a.h[2])[0], d = qrot(p.rot, qrot(Q.rot, Z)), steep = Math.abs(d[1]) > .75, x = Math.sign(p.pos[0]) || 1, r = Math.max(Q.e[0], Q.e[1]);
    const n = steep || Math.abs(d[0]) > Math.abs(d[2]) ? NZ : [x, 0, 0], at = qrot(p.rot, Q.pos); const k = ctx.st.text(p.label), w = .15 * (k ? k.aspect : 2) / 2 + .03; tag(g, p, ctx, steep ? vadd(at, [x * (r + w + .03), 0, 0]) : at, n, steep ? 0 : r) }));
  if (p.style === 0 && p.half[0] > .4) { // stains on the flanks, below where the pipes run
    const q = P(p.prims[0]), h = q.h, e = q.form === 1 ? q.e : [-h[0], h[0], -h[0], h[0]], o = ctx.origin(p), r = rng(p.src * 5 + 2), nY = qrot(p.rot, Y), dir = ctx.up(p) > 0 ? NZ : Z; if (Math.abs(nY[1]) > .9) return;
    g.detail(() => { const n = Math.min(4, Math.round(o.h[2] * 1.2)); for (let i = 0; i < n; i++) { const hh = r.r(.5, Math.min(1.1, o.h[0] * 1.5)), w = hh * 72 / 110 / 2, sx = (dir === NZ ? -1 : 1) * (o.h[0] - hh / 2 - .06), x = sx - p.tex[0], z = r.r(-.8, .8) * o.h[2] - p.tex[2], a = Math.max(e[0], e[2]), b = Math.min(e[1], e[3]); if (x - hh / 2 < a + .05 || x + hh / 2 > b - .05 || Math.abs(z) + w > h[2] - .05) continue; g.mark(drip(ctx.st, r() * 5 | 0), [x, h[1] - .002, z], dir, Y, hh, i % 3 === 2 ? srgb(0x4a3a22) : srgb(0x6e4419)) } });
  }
}
/** Pipes and valves. */
const S_PIPE = new Set([9, 11]);
