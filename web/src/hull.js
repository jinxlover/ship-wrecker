// What people fixed to the outside of a giant so that they could live and work there: ladders, rails, small lit windows,
// vents, lamps, pipes, plates laid over plates. All of it is the size of a hand or a body, thick by the doors and joints and
// thin between. The same list makes the full model and the few flat pieces that stand for it from far off.
import { M, F, qrot, qaxis, qlook, rng } from './geo.js';
const X = [1, 0, 0], Y = [0, 1, 0], Z = [0, 0, 1], NZ = [0, 0, -1], srgb = h => [16, 8, 0].map(s => ((h >> s & 255) / 255) ** 2.2), shade = (c, k) => c.map(x => Math.min(1, x * k));
const WARM = [.34, .19, .075], DIM = [.02, .022, .026], IRON = srgb(0x3a3d42), STEEL = srgb(0x7d8287), LAMP = [.62, .42, .2], BLACK = [.008, .008, .009], SOOT = [.018, .015, .013];
/** Chances by section: for sides, roofs and floors. Each word is a maker below; the number is how many plates in ten have it. */
const SIDE = [
  { layer: 6, rail: 10, port: 5, ladder: 2, vent: 2 }, // the first bow
  { port: 9, rail: 10, drain: 4, ladder: 2, vent: 3, lamp: 2 }, // homes
  { port: 6, rail: 10, drain: 4, vent: 4, lamp: 3 }, // the long table
  { layer: 9, slit: 6, drain: 3, ladder: 2 }, // the chapel
  { pipes: 9, layer: 3, box: 5 }, // the waist
  { frame: 7, rail: 10, lamp: 4, ladder: 3, slit: 4 }, // the boat hall
  { pipes: 8, vent: 7, layer: 5, ladder: 2, lamp: 2 }, // the stokers' deck
  { layer: 6, pipes: 5, vent: 5 }, // the engine house
];
const ROOF = { walk: 10, vent: 4, light: 3, pipes: 4, box: 3, layer: 4 }, LOW = { pipes: 7, drain: 5, layer: 5, vent: 3, lamp: 1 };

/** What is on a plate. u runs up the side (or across the roof), z along the ship; both from the middle of the plate as it was built. */
function list(p, ow, ol) {
  const up = qrot(p.rot, X)[1], out = qrot(p.rot, Y)[1], flat = Math.abs(out) > .75, s = up < 0 ? -1 : 1, r = rng((p.look ?? p.src) * 31 + (p.name.length * 7 + (ow * 10 | 0)) + 3), L = [], has = flat ? out > 0 ? ROOF : LOW : SIDE[p.sec] || SIDE[5];
  const put = (k, u, z, w, l, more) => { if (Math.abs(u) + w > ow - .12 || Math.abs(z) + l > ol - .1) return false; if (L.some(q => Math.abs(q.u - u) < q.w + w + .05 && Math.abs(q.z - z) < q.l + l + .05)) return false; L.push({ k, u, x: u * s, z, w, l, s, r: r(), ...more }); return true }, long = Math.max(.3, ol - .14);
  const make = {
    // things that run on from plate to plate keep their height
    walk: () => { if (ow > .8) put('walk', 0, 0, .42, long) },
    rail: () => put('rail', -ow * .62, 0, .07, long),
    pipes: () => { const n = 1 + (r() * 3 | 0), u = (r() < .5 ? .55 : -.3) * ow; for (let i = 0; i < n; i++) put('pipe', u + i * .24, 0, .07 + r() * .04, long) },
    drain: () => { const z = r.r(-.8, .8) * ol; put('drain', 0, z, ow - .14, .09) },
    ladder: () => put('ladder', 0, (r() < .5 ? -1 : 1) * (ol - .7), ow - .13, .24),
    port: () => { const n = Math.floor(ol * 2 / 1.5), u = ow > 1.2 ? ow * .3 : 0; for (let i = 0; i < n; i++) if (r() < .72) put('port', u, -ol + .75 + (i + .5) * (ol * 2 - 1.5) / n, .24, .24, { lit: r() < .45 }) },
    slit: () => { const n = 1 + (r() * 3 | 0), z = r.r(-.5, .3) * ol; for (let i = 0; i < n; i++) put('slit', ow * .2, z + i * .62, .42, .13, { lit: r() < .5 }) },
    light: () => put('slit', ow * .4, r.r(-.6, .6) * ol, .3, .5, { lit: true }),
    vent: () => { const n = 1 + (r() * 2 | 0), z = r.r(-.6, .4) * ol, u = r.r(-.4, .6) * ow; for (let i = 0; i < n; i++) put('vent', u, z + i * .95, .3, .38) },
    lamp: () => put('lamp', ow * .72, r.r(-.7, .7) * ol, .1, .16),
    box: () => put('box', r.r(-.5, .5) * ow, r.r(-.6, .6) * ol, .22, .34),
    layer: () => { const n = 1 + (r() * 2 | 0); for (let i = 0; i < n; i++) { const w = r.r(.25, .55) * ow, l = r.r(.2, .5) * ol; put('layer', r.r(-1, 1) * (ow - w - .14), r.r(-1, 1) * (ol - l - .12), w, l, { t: r.r(.72, 1.22) }) } },
    frame: () => put('frame', 0, 0, ow * .62, ol * .8),
  };
  for (const k in has) if (r() * 10 < has[k]) make[k](); return L }
const flatbox = (g, w, h, l) => { // a box with no underside
  const P = (x, y, z) => [x * w, y ? h : 0, z * l]; g.quad(P(-1, 1, 1), P(1, 1, 1), P(1, 1, -1), P(-1, 1, -1)); g.quad(P(1, 0, 1), P(1, 0, -1), P(1, 1, -1), P(1, 1, 1)); g.quad(P(-1, 0, -1), P(-1, 0, 1), P(-1, 1, 1), P(-1, 1, -1)); g.quad(P(-1, 0, 1), P(1, 0, 1), P(1, 1, 1), P(-1, 1, 1)); g.quad(P(1, 0, -1), P(-1, 0, -1), P(-1, 1, -1), P(1, 1, -1)) };
const sheet = (g, w, l, y = .012) => g.quad([-w, y, l], [w, y, l], [w, y, -l], [-w, y, -l]);
/** Runs along z with a round top. */
const rod = (g, r, y, l, n = 8) => g.with([0, y, 0], null, () => g.cyl(r, -l, l, n, .004));
/** Dark streaks from where something leaks or blows, back along the ship. */
function streak(ctx) { const S = ctx.st; return S.map.streak || S.put('streak', 160, 40, (x, w, h) => { const r = rng(77); for (let i = 0; i < 46; i++) { const y = r() * h, a = r() * 14, l = (.25 + r() * r() * .75) * w * (1 - Math.abs(y / h - .5)); for (let k = 0; k < l; k += 2) if (r() < 1.1 - k / l) x.fillRect(a + k, y, 2, 1 + r()) } }) }
const FULL = {
  walk(g, q, t) { g.set(M.TREAD, STEEL, .6).with([0, .05, 0], null, () => g.box([q.w, .012, q.l], .004)); g.set(M.STEEL, IRON, .6); for (const x of [-1, 1]) g.with([x * (q.w - .03), .025, 0], null, () => g.box([.02, .025, q.l], .003)) },
  rail(g, q) { g.set(M.STEEL, STEEL, .5); rod(g, .019, .1, q.l); const n = Math.max(2, Math.round(q.l / .6)); g.set(M.STEEL, IRON, .6); for (let i = 0; i <= n; i++) g.with([0, .05, (-1 + 2 * i / n) * (q.l - .06)], null, () => g.box([.011, .05, .016], .003)) },
  pipe(g, q, t) { g.set(q.r < .4 ? M.COPPER : M.PAINT, q.r < .4 ? srgb(0x7a5c40) : shade(t, .7), .7); rod(g, q.w, q.w + .03, q.l); g.set(M.STEEL, IRON, .7); const n = Math.max(1, Math.round(q.l / 1.1)); for (let i = 0; i < n; i++) g.with([0, .06, -q.l + (i + .5) * q.l * 2 / n], null, () => g.box([q.w + .035, .06, .03], .006)) },
  drain(g, q, t) { g.set(M.STEEL, shade(t, .6), .7).with([0, .075, 0], qlook(X), () => g.cyl(.05, -q.w, q.w, 8, .004)); g.set(M.STEEL, IRON, .7); for (const x of [-.8, 0, .8]) g.with([x * q.w, .05, 0], null, () => g.box([.025, .05, .085], .005)) },
  ladder(g, q) { g.set(M.STEEL, srgb(0x9a8a5c), .55); for (const z of [-1, 1]) g.with([0, .13, z * q.l * .92], null, () => g.box([q.w, .016, .012], .003)); const n = Math.round(q.w * 2 / .3); for (let i = 0; i < n; i++) g.with([-q.w + (i + .5) * q.w * 2 / n, .13, 0], null, () => g.cyl(.013, -q.l * .92, q.l * .92, 6, .002)); g.set(M.STEEL, IRON); for (const x of [-.85, 0, .85]) for (const z of [-1, 1]) g.with([x * q.w, .065, z * q.l * .92], null, () => g.box([.02, .065, .012], .002)) },
  port(g, q, t) { g.with([0, 0, 0], qlook(Y), () => g.set(M.STEEL, STEEL, .55).lathe([[.15, .006], [.15, .035], [.17, .05], [.215, .045], [.225, 0]], 18, { crease: 1 })); g.set(M.LAMP, q.lit ? WARM : DIM, 0, F.CLEAN); sheet(g, .138, .138, .02); g.detail(() => { g.set(M.STEEL, IRON, .6); for (let i = 0; i < 6; i++) { const a = i * 1.047; g.bolt([Math.cos(a) * .195, .048, Math.sin(a) * .195], Y, .013) } }) },
  slit(g, q, t) { g.set(M.LAMP, q.lit ? WARM : DIM, 0, F.CLEAN); sheet(g, q.w - .03, q.l - .03, .014); g.set(M.STEEL, shade(t, .7), .6); for (const s of [-1, 1]) { g.with([s * (q.w - .02), .03, 0], null, () => g.box([.03, .03, q.l], .008)); g.with([0, .03, s * (q.l - .02)], null, () => g.box([q.w, .03, .03], .008)) } g.detail(() => g.with([0, .03, 0], null, () => g.box([.012, .02, q.l - .03], .003))) },
  vent(g, q, t) { g.set(M.DARK, BLACK, .3, 0, .4); sheet(g, q.w - .02, q.l - .02); g.set(M.PAINT, shade(t, .75), .7); for (const s of [-1, 1]) { g.with([s * (q.w - .03), .045, 0], null, () => g.box([.03, .045, q.l], .008)); g.with([0, .045, s * (q.l - .03)], null, () => g.box([q.w, .045, .03], .008)) } const n = Math.round(q.l * 2 / .11); g.set(M.STEEL, shade(t, .55), .7); for (let i = 1; i < n; i++) g.with([0, .045, -q.l + i * q.l * 2 / n], qaxis(X, .7), () => g.box([q.w - .05, .005, .045], .001, { flat: true })) },
  lamp(g, q) { g.set(M.STEEL, IRON, .6).with([0, .05, 0], null, () => g.box([.08, .05, .15], .012)); g.set(M.LAMP, LAMP, 0, F.CLEAN).with([-q.s * .09, .06, 0], null, () => g.box([.012, .03, .11], .004)) },
  box(g, q, t) { g.set(M.PAINT, shade(t, .8), .7, F.RIVET).with([0, .1, 0], null, () => g.box([q.w - .03, .1, q.l - .06], .018)); g.set(M.STEEL, IRON, .6).with([q.w * .3, .2, 0], null, () => g.box([.02, .02, .08], .006)) },
  layer(g, q, t) { g.set(M.PAINT, shade(t, q.t), .55, F.RIVET | F.TURN).with([0, .018, 0], null, () => g.box([q.w, .018, q.l], .008)) },
  frame(g, q, t) { g.set(M.PAINT, shade(t, .72), .5, F.TURN); sheet(g, q.w - .1, q.l - .1, .006); g.set(M.PAINT, shade(t, 1.12), .55, F.RIVET); for (const s of [-1, 1]) { g.with([s * (q.w - .06), .035, 0], null, () => g.box([.06, .035, q.l], .01)); g.with([0, .035, s * (q.l - .06)], null, () => g.box([q.w - .12, .035, .06], .01)) } const n = Math.max(1, Math.round(q.l / 1.4)); for (let i = 1; i < n; i++) g.with([0, .028, -q.l + i * q.l * 2 / n], null, () => g.box([q.w - .12, .028, .04], .008)) },
};
/** The same from forty metres and more: tops, and sides only where one would see them against the light. */
const FAR = {
  walk(g, q) { g.set(M.TREAD, STEEL, .6); sheet(g, q.w, q.l, .062) },
  rail(g, q) { g.set(M.STEEL, STEEL, .5); sheet(g, .022, q.l, .1) },
  pipe(g, q, t) { g.set(q.r < .4 ? M.COPPER : M.PAINT, q.r < .4 ? srgb(0x7a5c40) : shade(t, .7), .7); const w = q.w, y = q.w * 2 + .03; g.quad([-w, 0, q.l], [0, y, q.l], [0, y, -q.l], [-w, 0, -q.l]); g.quad([0, y, q.l], [w, 0, q.l], [w, 0, -q.l], [0, y, -q.l]) },
  drain(g, q, t) { g.set(M.STEEL, shade(t, .6), .7); sheet(g, q.w, .05, .11) },
  ladder(g, q) { g.set(M.STEEL, srgb(0x9a8a5c), .55); for (const z of [-1, 1]) g.with([0, 0, z * q.l * .92], null, () => sheet(g, q.w, .016, .14)); const n = Math.round(q.w * 2 / .6); for (let i = 0; i < n; i++) g.with([-q.w + (i + .5) * q.w * 2 / n, 0, 0], null, () => sheet(g, .018, q.l * .9, .13)) },
  port(g, q) { g.set(M.STEEL, STEEL, .55); sheet(g, .19, .19, .02); g.set(M.LAMP, q.lit ? WARM : DIM, 0, F.CLEAN); sheet(g, .135, .135, .034) },
  slit(g, q, t) { g.set(M.STEEL, shade(t, .7), .6); sheet(g, q.w, q.l, .02); g.set(M.LAMP, q.lit ? WARM : DIM, 0, F.CLEAN); sheet(g, q.w - .05, q.l - .05, .034) },
  vent(g, q, t) { g.set(M.PAINT, shade(t, .75), .7); sheet(g, q.w, q.l, .06); g.set(M.DARK, SOOT, .3); sheet(g, q.w - .06, q.l - .06, .075) },
  lamp(g, q) { g.set(M.LAMP, LAMP, 0, F.CLEAN); sheet(g, .035, .11, .06) },
  box(g, q, t) { g.set(M.PAINT, shade(t, .8), .7); flatbox(g, q.w - .03, .2, q.l - .06) },
  layer(g, q, t) { g.set(M.PAINT, shade(t, q.t), .55, F.TURN); sheet(g, q.w, q.l, .036) },
  frame(g, q, t) { g.set(M.PAINT, shade(t, 1.12), .55); sheet(g, q.w, q.l, .03); g.set(M.PAINT, shade(t, .72), .5); sheet(g, q.w - .12, q.l - .12, .045) },
};
const on = p => p.style === 0 && p.param[3] === 1 && p.prims.length === 1 && Math.max(p.half[0], p.half[2]) > .5;
/** Fix the fittings to a plate. o: the plate as built, before anything was cut off it. Only what is whole on this piece stays. */
export function trim(g, p, ctx, o, far) {
  if (!on(p)) return; const q = p.prims[0], h = q.slice(8, 11), e = q[0] === 1 ? q.slice(11, 15) : [-h[0], h[0], -h[0], h[0]], oh = o.h, oe = o.e || [-oh[0], oh[0], -oh[0], oh[0]], ow = Math.min(...oe.map(Math.abs)), m = (a, b, z) => a + (b - a) * (z / h[2] * .5 + .5);
  if (ow < .5 || oh[2] < .6) return; const mark = p.label ? { x: 0, z: 0, w: .95, l: 3.2 } : null;
  const fits = i => { for (const a of [-1, 1]) { const z = i.z - p.tex[2] + a * i.l; if (Math.abs(z) > h[2] - .04 || i.x - i.w - p.tex[0] < m(e[0], e[2], z) + .04 || i.x + i.w - p.tex[0] > m(e[1], e[3], z) - .04) return false } return !mark || Math.abs(i.x) > mark.w + i.w || Math.abs(i.z) > mark.l + i.l }, st = streak(ctx), keep = g.shift; g.shift = [0, 0, 0];
  for (const i of list(p, ow, oh[2])) { if (!fits(i)) continue; g.with([i.x - p.tex[0], h[1] + (far ? .004 : -.004), i.z - p.tex[2]], null, () => (far ? FAR : FULL)[i.k](g, i, p.tint));
    // what blows out of a vent or leaks at a drain is carried aft
    if (st && (i.k === 'vent' || i.k === 'drain' && i.r < .6)) { const a = i.k === 'vent' ? 1.1 : .8, z = i.z - p.tex[2] + i.l + a - .02; if (z + a < h[2] - .02) g.mark(st, [i.x - p.tex[0], h[1] + (far ? .01 : .002), z], Z, Y, i.k === 'vent' ? .55 : Math.min(.5, i.w), SOOT) } }
  g.shift = keep }

// ---- parts that stand on the hull ----
/** A pane in a box's side: d is the axis it faces, and a and b its corners on the other two. */
const lit = (g, d, s, at, u, y, w, h, on) => { const c = d ? [u, y, s * at] : [s * at, y, u]; g.set(M.LAMP, on ? WARM : DIM, 0, F.CLEAN).with(c, null, () => g.box(d ? [w, h, .004] : [.004, h, w], 0, { flat: true })) };
/** A cabin or a cab: boarded or plated walls, a row of panes on every free side, a roof that throws off the grit. */
const cabin = (cab, far, on = cab ? .3 : .75) => (g, p) => {
  const h = p.half, s = Math.sign(p.pos[0]) || 1, r = rng(p.look * 7 + (h[2] * 10 | 0)), t = .06, H = h[1], sill = cab ? -.05 : -.1, head = cab ? .78 : .62, W = [h[0] - .08, h[2] - .1]; g.set(M.PAINT, p.tint, .6, F.RIVET | F.LINES);
  if (far) g.box([W[0] + .02, H - .08, W[1] + .02], 0, { flat: true }); else { g.span([-W[0], -H + .1, -W[1]], [W[0], sill * H, W[1]], .02); g.span([-W[0], head * H, -W[1]], [W[0], H - .1, W[1]], .02) }
  if (!far) { g.set(M.PAINT, shade(p.tint, .7), .6); for (const x of [-1, 1]) for (const z of [-1, 1]) g.span([x * W[0] - (x > 0 ? .1 : 0), sill * H - .01, z * W[1] - (z > 0 ? .1 : 0)], [x * W[0] + (x < 0 ? .1 : 0), head * H + .01, z * W[1] + (z < 0 ? .1 : 0)], .01); g.set(M.DARK, BLACK, .3); g.span([-W[0] + .12, sill * H, -W[1] + .12], [W[0] - .12, head * H, W[1] - .12], 0) }
  g.set(M.STEEL, shade(p.tint, .45), .7); g.span([-h[0], H - .1, -h[2]], [h[0], H, h[2]], far ? 0 : .02, { flat: far }); g.span([-h[0], -H, -h[2] + .05], [h[0], -H + .1, h[2] - .05], far ? 0 : .02, { flat: far });
  const y = (sill + head) / 2 * H, hh = (head - sill) / 2 * H, row = (d, sg, half, at) => { const n = Math.max(1, Math.round(half * 2 / .8)), w = half / n; for (let i = 0; i < n; i++) { const u = -half + (2 * i + 1) * w; lit(g, d, sg, at, u, y, w - .05, hh - .04, r() < on); if (!far && i) { g.set(M.STEEL, IRON, .6); d ? g.span([u - w - .025, y - hh, sg * at - .03], [u - w + .025, y + hh, sg * at + .03], .005) : g.span([sg * at - .03, y - hh, u - w - .025], [sg * at + .03, y + hh, u - w + .025], .005) } } };
  const O = far ? .03 : -.02; row(0, s, W[1] - .1, W[0] + O); for (const z of [-1, 1]) row(1, z, W[0] - .1, W[1] + O); if (cab) row(0, -s, W[1] - .1, W[0] + O); if (far) return;
  g.detail(() => { g.set(M.STEEL, IRON, .6); const top = H * head + .1; for (const z of [-1, 1]) g.span([s * W[0] * .4 - .05, -H - .0, z * (W[1] - .25) - .04], [s * W[0] * .4 + .05, -H + .14, z * (W[1] - .25) + .04], .01); g.set(M.STEEL, STEEL, .5); g.with([s * (W[0] + .05), sill * H - .16, 0], null, () => g.cyl(.018, -W[1] * .8, W[1] * .8, 8)); for (const z of [-.7, 0, .7]) g.span([s * W[0] - .01, sill * H - .18, z * W[1] - .012], [s * (W[0] + .05) + .01, sill * H - .14, z * W[1] + .012], .003) }) };
/** A flue: plates rolled and riveted in lengths, each let into the one below, black where the heat comes out. */
const flue = far => (g, p) => { const q = p.prims[0], L = q[10], [a, b] = q.slice(11, 13), n = Math.max(2, Math.round(L * 2 / 1.7)), R = z => a + (b - a) * (z / L * .5 + .5), seg = far ? 8 : 18, whole = !p.burnt && Math.abs(p.tex[2]) < .01;
  for (let i = 0; i < (far ? 2 : n); i++) { const m = far ? 2 : n, z0 = -L + i * L * 2 / m, z1 = z0 + L * 2 / m, k = whole ? 1 - .75 * Math.max(0, (z1 / L - .35) / .65) : 1; g.set(i % 3 === 1 ? M.STEEL : M.COPPER, shade(i % 3 === 1 ? STEEL : p.tint, k), .75, F.RIVET | F.TURN).lathe([[R(z0) - (far ? 0 : .012), z0], [R(z1), z1]], seg, { crease: far ? undefined : 1 }); if (!far) g.set(M.STEEL, IRON, .7).lathe([[R(z1) - .02, z1 - .06], [R(z1) + .035, z1 - .05], [R(z1) + .035, z1 - .01], [R(z1) - .02, z1]], seg, { crease: 2 }) }
  g.set(M.DARK, SOOT, .5).lathe([[0, L - .02], [R(L), L - .02]].reverse(), seg); g.lathe([[0, L - .02], [R(L), L - .02]], seg); g.lathe([[0, -L], [R(-L), -L]].reverse(), seg) };
/** A trolley: three drawers, a tray of tools on top, a push bar and four castors. */
function trolley(g, p) { const h = p.half, r = rng(p.look + 5), y = h[1] - .14; g.set(M.PAINT, p.tint, .6, F.RIVET).span([-h[0] + .03, -h[1] + .13, -h[2] + .05], [h[0] - .03, y, h[2] - .05], .015); g.set(M.STEEL, shade(p.tint, .6), .7).with([0, y + .01, 0], null, () => g.box([h[0], .02, h[2]], .008));
  g.set(M.RUBBER, BLACK, .5); for (const x of [-1, 1]) for (const z of [-1, 1]) g.with([x * (h[0] - .06), -h[1] + .065, z * (h[2] - .1)], qlook(X), () => g.cyl(.065, -.022, .022, 12)); for (const z of [-1, 1]) g.set(M.STEEL, IRON, .5).span([-h[0], y + .02, z * h[2] - .008], [h[0], y + .06, z * h[2] + .008], .003);
  g.detail(() => { for (const s of [-1, 1]) for (let i = 0; i < 3; i++) { const c = -h[1] + .28 + i * (y + h[1] - .28) / 3; g.set(M.PAINT, shade(p.tint, 1.15), .5).with([s * (h[0] - .028), c, 0], null, () => g.box([.006, .1, h[2] - .1], .004)); g.set(M.STEEL, STEEL, .4).with([s * (h[0] - .012), c + .05, 0], null, () => g.box([.01, .01, h[2] * .5], .004)) }
    for (let i = 0; i < 8; i++) { const z = r.r(-.8, .8) * h[2], x = r.r(-.55, .55) * h[0], a = r.r(-.6, .6), l = r.r(.08, .17); g.with([x, y + .045, z], qaxis(Y, a), () => { g.set(i % 3 ? M.STEEL : M.COPPER, i % 3 ? STEEL : srgb(0x8a6a3c), .4).box([.014, .012, l], .004); g.with([0, 0, l], null, () => g.box([.034, .014, .03], .006)); if (i % 2) g.set(M.PAINT, srgb(0xb27a2b), .5).with([0, 0, -l * .5], null, () => g.box([.02, .018, l * .5], .006)) }) }
    g.set(M.STEEL, STEEL, .4).with([0, h[1] - .015, -h[2] + .015], qlook(X), () => g.cyl(.015, -h[0], h[0], 8)); for (const x of [-1, 1]) g.span([x * h[0] - .01, y, -h[2]], [x * h[0] + .01, h[1] - .01, -h[2] + .02], .004) }) }
export const standing = {
  'Tool trolley': trolley, 'Tug cab': cabin(true, false, 0), 'Lighter cab': cabin(true, false, 0), 'Bay cabin': cabin(false), 'Lookout cab': cabin(true), Flue: flue(false) }, standingFar = { 'Tug cab': cabin(true, true, 0), 'Lighter cab': cabin(true, true, 0), 'Bay cabin': cabin(false, true), 'Lookout cab': cabin(true, true), Flue: flue(true) };
