// How a giant is drawn. Parts that look alike share one mesh and are drawn many at a time. Parts that stay put are kept in
// blocks of space, so a whole block can be passed over when it is out of view, or behind something: the graphics card is
// asked about each block, and answers a frame or two later. What is far off is drawn as plain plates, a whole block of them
// at once: the plain shapes of a block lie one after another in one mesh, smallest part first, so how much of it is used can
// follow the distance.
import { trim, standingFar } from './hull.js';
import { Batch, PER_ROW, TEXELS } from './gl.js';
import { M, F, Geo, qrot } from './geo.js';
import { model, seam, slant } from './models.js';
import { pane as far } from './vigil.js';

const W = TEXELS * 4, BLOCK = [9, 6, 9], NEAR = 8, WELD = '0weld';

/** Meshes by key, each drawn wherever an entity uses it. */
export class Stream extends Batch {
  constructor(g, name, entities, from) {
    super(g, name, from ? PER_ROW : entities, 1 << 18, 1 << 19); if (from) { g.gl.deleteTexture(this.tex.t); delete g.bytes[name + ' poses']; this.tex = from.tex; this.data = from.data }
    this.n = entities; this.of = from || this; this.mesh = new Int32Array(entities).fill(-1); this.list = []; this.runs = []; this.keys = new Map(); this.free = [[], []]; this.radius = new Float32Array(entities); const gl = g.gl;
    this.ids = gl.createBuffer(); this.idn = 0; this.vis = new Int32Array(entities); this.slot = new Int32Array(entities); this.off = new Int32Array(entities); if (!from) { this.blocks = new Map(); this.block = new Array(entities); this.moving = new Set(); this.live = 0; this.box = null } this.bind() }
  bind() { super.bind(); if (!this.ids) return; const gl = this.g.gl; gl.bindVertexArray(this.vao); gl.bindBuffer(gl.ARRAY_BUFFER, this.ids); gl.enableVertexAttribArray(7); gl.vertexAttribIPointer(7, 1, gl.INT, 4, 0); gl.vertexAttribDivisor(7, 1); gl.bindVertexArray(null) }
  /** Room for `n` vertices or indices: a gap left by something gone, or the end. */
  room(k, n) { const f = this.free[k]; let b = -1; for (let i = 0; i < f.length; i++) if (f[i][1] >= n && (b < 0 || f[i][1] < f[b][1])) b = i; if (b >= 0) { const at = f[b][0]; f[b][0] += n; f[b][1] -= n; if (!f[b][1]) f.splice(b, 1); return at } this.grow(k ? 0 : n, k ? n : 0); const at = this.used[k]; this.used[k] += n; return at }
  give(k, at, n) { if (!n) return; const f = this.free[k]; f.push([at, n]); f.sort((a, b) => a[0] - b[0]); for (let i = f.length - 1; i > 0; i--) if (f[i - 1][0] + f[i - 1][1] === f[i][0]) { f[i - 1][1] += f[i][1]; f.splice(i, 1) } }
  /** Show entity `e` as the mesh called `key`, building it with `make` if it is new. A null key shows nothing. */
  show(e, key, make) {
    const was = this.mesh[e]; let m = -1; if (key !== null) { m = this.keys.get(key) ?? -1; if (m < 0) { const g = make(); if (g.count) m = this.build(key, g) } } if (m >= 0) this.list[m].users++; if (m !== was && this.of.block[e]) this.of.block[e].old = true; this.mesh[e] = m; this.radius[e] = m < 0 ? 0 : this.list[m].r; if (this.of.block[e]) this.of.block[e].dirty = true;
    if (was >= 0 && !--this.list[was].users) { const o = this.list[was]; this.give(0, o.v, o.nv); this.give(1, o.i, o.ni); this.keys.delete(o.key); this.list[was] = null; (this.gone ||= []).push(was) } }
  build(key, g) {
    const p = g.plain, G = p ? [p, g] : [g], nv = G.reduce((a, x) => a + x.count, 0), ni = G.reduce((a, x) => a + x.idx.reduce((s, l) => s + l.length, 0), 0), v = this.room(0, nv), i = this.room(1, ni), c = [], keep = [this.used, this.ranges, this.radius]; let r = 0;
    // `add` writes at the end of what is used; here that end is the gap found
    for (let k = 0, a = v, b = i; k < G.length; k++) { this.used = [a, b]; this.ranges = new Int32Array(4); this.radius = [0]; this.add([[0, G[k]]]); if (k === G.length - 1) { c.push(b, ...this.ranges.subarray(1, 4)); r = this.radius[0] } else c.push(b, this.ranges[3]); [a, b] = this.used } [this.used, this.ranges, this.radius] = keep; if (!p) c.unshift(c[0], c[1]);
    const id = this.gone?.pop() ?? this.list.length; this.list[id] = { key, v, nv, i, ni, first: [c[0], c[2], c[2], c[2]], count: [c[1], c[3], c[4], c[5]], r, users: 0, plain: p }; this.keys.set(key, id); return id }
  /** One mesh of the plain shapes of everything that stays put in a block. */
  join(b) {
    b.old = false; if (b.join) { this.give(0, b.join.v, b.join.nv); this.give(1, b.join.i, b.join.ni); b.join = null } const es = [...b.e].filter(e => e >= this.seams && this.mesh[e] >= 0 && this.list[this.mesh[e]].plain?.count).sort((x, y) => this.radius[x] - this.radius[y]); if (es.length < 3) return;
    const G = es.map(e => [e, this.list[this.mesh[e]].plain]), nv = G.reduce((a, x) => a + x[1].count, 0), ni = G.reduce((a, x) => a + x[1].idx.reduce((s, l) => s + l.length, 0), 0), v = this.room(0, nv), i = this.room(1, ni), keep = [this.used, this.ranges, this.radius];
    this.spare ||= [new Int32Array(this.n * 4), new Float32Array(this.n)]; this.used = [v, i]; [this.ranges, this.radius] = this.spare; this.add(G); const upto = new Int32Array(es.length + 1); es.forEach((e, k) => { upto[k + 1] = this.ranges[e * 4] + this.ranges[e * 4 + 3] - i }); [this.used, this.ranges, this.radius] = keep;
    const inn = new Set(es); b.join = { v, nv, i, ni, upto, r: Float32Array.from(es, e => this.radius[e]), es: Int32Array.from(es), rest: Int32Array.from([...b.e].filter(e => !inn.has(e))) } }
  grow(v, i) { if (this.used[0] + v > this.cap[0] || this.used[1] + i > this.cap[1]) super.grow(v, i) }
  /** Put an entity in the block of space it stands in, or among the things that move. */
  place(e, moves) {
    const d = this.data, o = e * W, was = this.block[e]; if (moves) { if (was) { was.dirty = was.old = true; was.e.delete(e); this.block[e] = null } this.moving.add(e); return } this.moving.delete(e); const k = [0, 1, 2].map(i => Math.floor(d[o + 4 + i] / BLOCK[i])).join(); let b = this.blocks.get(k); if (!b) this.blocks.set(k, b = { e: new Set(), dirty: true, old: true, join: null, seen: true, q: null, asked: -9, inn: -9 }); if (was !== b) { if (was) { was.dirty = was.old = true; was.e.delete(e) } b.e.add(e); b.old = true; this.block[e] = b } b.dirty = true }
  /** Boxes and balls around the blocks that have changed. */
  settle() { const d = this.data; for (const [k, b] of this.blocks) { if (!b.dirty) continue; b.dirty = false; if (!b.e.size) { this.blocks.delete(k); if (b.q) this.g.gl.deleteQuery(b.q); if (b.join) { this.give(0, b.join.v, b.join.nv); this.give(1, b.join.i, b.join.ni) } continue } const lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9]; for (const e of b.e) { const r = this.radius[e]; for (let i = 0; i < 3; i++) { const x = d[e * W + 4 + i]; lo[i] = Math.min(lo[i], x - r); hi[i] = Math.max(hi[i], x + r) } } b.lo = lo; b.hi = hi; b.c = lo.map((x, i) => (x + hi[i]) / 2); b.r = Math.hypot(...lo.map((x, i) => hi[i] - x)) / 2; b.list = Int32Array.from(b.e) } }
  /** Send the rows that were written. `list` has the top bit set on things that move. */
  touch(src, list) {
    const gl = this.g.gl, d = this.data, rows = new Map(); for (const x of list) { const e = x & 0x7fffffff, o = e * W; d.set(src.subarray(o, o + W), o); this.place(e, x >>> 31); const r = Math.floor(e / PER_ROW), c = e % PER_ROW, a = rows.get(r); if (a) { a[0] = Math.min(a[0], c); a[1] = Math.max(a[1], c) } else rows.set(r, [c, c]) }
    gl.bindTexture(gl.TEXTURE_2D, this.tex.t); gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false); for (const [r, [a, b]] of rows) gl.texSubImage2D(gl.TEXTURE_2D, 0, a * TEXELS, r, (b - a + 1) * TEXELS, 1, gl.RGBA, gl.FLOAT, d, (r * PER_ROW + a) * W); this.settle() }
  upload(src, len) { super.upload(src, len) }
  all(src, len) { super.upload(src, len); for (let e = 0; e < this.live; e++) this.place(e, false); this.settle() }
  /** Draw what `keep(x, y, z, r)` lets through. `how` says for whom: 'eye', 'pre' (the depth pass) and 'lamp' pass
      over blocks found hidden; 'near' and 'sun' are the sun's shadows. Seams are left out where nobody could see them. */
  draw(keep, how = 'eye') {
    const T = this.of, d = this.data, mesh = this.mesh, R = this.radius, L = this.list, vis = this.vis, slot = this.slot, eye = T.eye, seen = how === 'eye' || how === 'pre' || how === 'lamp', px = how === 'sun' || how !== 'eye' && (T.low || T.rough && how !== 'pre') ? 9 : how === 'eye' ? T.plain : T.plain * 2, n0 = L.length * 4; const far = this.runs; far.length = 0; if (T === this && (this.farC?.length || 0) < this.blocks.size) { this.farC = new Int32Array(this.blocks.size * 2); this.farO = new Int32Array(this.blocks.size * 2) } let n = 0; if (!this.sum || this.sum.length < n0 + 1) this.sum = new Int32Array(n0 + 4096); const S = this.sum.fill(0, 0, n0 + 1);
    const one = e => { const m = mesh[e]; if (m < 0) return; const o = e * W; if (d[o + 7] < .5) return; const x = d[o + 4], y = d[o + 5], z = d[o + 6], r = R[e]; if (e < T.seams) { if (how !== 'eye' && how !== 'pre') return; const D = Math.hypot(x - eye[0], y - eye[1], z - eye[2]); if (D > T.far + r) return } let l = keep(x, y, z, r); if (l < 0) return; { const D = Math.hypot(x - eye[0], y - eye[1], z - eye[2]) - r; if (px > 1 || r < D * px) { if (T !== this) return; l = -1 } } const s = m * 4 + l + 1; vis[n] = e; slot[n++] = s; S[s]++ };
    for (const b of T.blocks.values()) { if (seen && !b.seen) continue; if (!b.list || keep(b.c[0], b.c[1], b.c[2], b.r) < 0) continue; const J = T === this && !b.old && b.join; if (!J) { const l = b.list; for (let i = 0; i < l.length; i++) one(l[i]); continue }
      // the small ones, as far as the distance allows, in one go
      let k = J.r.length; if (px < 1) { let D = 0; for (let i = 0; i < 3; i++) { const x = Math.max(b.lo[i] - eye[i], eye[i] - b.hi[i], 0); D += x * x } D = Math.sqrt(D) * px; k = 0; while (k < J.r.length && J.r[k] < D) k++ } if (k) far.push(J.i, J.upto[k]); for (let i = k; i < J.es.length; i++) one(J.es[i]); for (let i = 0; i < J.rest.length; i++) one(J.rest[i]) } for (const e of T.moving) one(e); if (far.length) { const gl = this.g.gl; gl.bindVertexArray(this.vao); gl.disableVertexAttribArray(7); const m = far.length / 2; let sum = 0; for (let i = 0; i < m; i++) { this.farO[i] = far[i * 2] * 4; sum += this.farC[i] = far[i * 2 + 1] } if (this.g.multi) { this.g.multi.multiDrawElementsWEBGL(gl.TRIANGLES, this.farC, 0, gl.UNSIGNED_INT, this.farO, 0, m); this.g.draws++ } else { for (let i = 0; i < m; i++) gl.drawElements(gl.TRIANGLES, this.farC[i], gl.UNSIGNED_INT, this.farO[i]); this.g.draws += m } gl.enableVertexAttribArray(7); this.g.tris += sum / 3 } if (!n) return;
    const gl = this.g.gl, off = this.off; let a = 0; const use = []; for (let s = 0; s < n0; s++) if (S[s]) { use.push(s, a, S[s]); const c = S[s]; S[s] = a; a += c } for (let i = 0; i < n; i++) { const s = slot[i]; off[S[s]++] = vis[i] } for (let i = 0; i < use.length; i += 3) { const a = use[i + 1], c = use[i + 2]; for (let k = 0; k < c; k++) off[a + k] -= k }
    gl.bindVertexArray(this.vao); gl.bindBuffer(gl.ARRAY_BUFFER, this.ids); if (this.idn < n) { this.idn = n * 2; } gl.bufferData(gl.ARRAY_BUFFER, this.idn * 4, gl.STREAM_DRAW); gl.bufferSubData(gl.ARRAY_BUFFER, 0, off, 0, n); let tris = 0;
    for (let i = 0; i < use.length; i += 3) { const s = use[i], m = L[s >> 2], l = s & 3, c = m.count[l]; if (!c) continue; gl.vertexAttribIPointer(7, 1, gl.INT, 4, use[i + 1] * 4); gl.drawElementsInstanced(gl.TRIANGLES, c, gl.UNSIGNED_INT, m.first[l] * 4, use[i + 2]); tris += c * use[i + 2]; this.g.draws++ } this.g.tris += tris / 3 }
  /** After the depth of what was seen is down: ask which blocks would show. */
  ask(prog, vp, inside, frame) {
    const g = this.g, gl = g.gl, eye = this.eye; if (!this.box) { this.box = gl.createVertexArray(); gl.bindVertexArray(this.box); const b = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, b); const c = (x, y, z) => [x, y, z], q = []; for (const [a, b, d] of [[0, 1, 2], [1, 2, 0], [2, 0, 1]]) for (const s of [0, 1]) for (const [u, v] of [[0, 0], [1, 0], [1, 1], [0, 0], [1, 1], [0, 1]]) { const p = [0, 0, 0]; p[a] = u; p[b] = v; p[d] = s; q.push(...c(...p)) } gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(q), gl.STATIC_DRAW); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 0, 0) }
    const jump = !this.from || Math.hypot(...eye.map((x, i) => x - this.from[i])) > 2; this.from = [...eye]; let shown = 0, hid = 0, on = false; for (const b of this.blocks.values()) {
      if (!b.lo) continue; if (b.q && b.wait && gl.getQueryParameter(b.q, gl.QUERY_RESULT_AVAILABLE)) { const y = !!gl.getQueryParameter(b.q, gl.QUERY_RESULT); if (!b.stale) b.seen = y; b.wait = b.stale = false }
      let D = 0; for (let i = 0; i < 3; i++) { const x = Math.max(b.lo[i] - eye[i], eye[i] - b.hi[i], 0); D += x * x } if (D < NEAR * NEAR) { b.seen = true; b.inn = frame; shown++; continue } if (!inside(b.c[0], b.c[1], b.c[2], b.r)) continue;
      // something that was out of view is shown until a new answer is in; an old one no longer counts
      if (jump || b.inn < frame - 1) { b.seen = true; b.stale = b.wait } b.inn = frame; b.seen ? shown++ : hid++; if (b.wait || (b.seen && frame - b.asked < 4)) continue; b.q ||= gl.createQuery(); if (!on) { on = true; gl.depthMask(false); gl.colorMask(false, false, false, false); g.use(prog, { vp }); gl.bindVertexArray(this.box) }
      g.set({ lo: b.lo.map(x => x - .6), hi: b.hi.map(x => x + .6) }); gl.beginQuery(gl.ANY_SAMPLES_PASSED_CONSERVATIVE, b.q); gl.drawArrays(gl.TRIANGLES, 0, 36); gl.endQuery(gl.ANY_SAMPLES_PASSED_CONSERVATIVE); b.wait = true; b.asked = frame } if (on) { gl.colorMask(true, true, true, true); gl.depthMask(true) } this.count = [shown, hid] }
  free_() { const gl = this.g.gl; gl.deleteBuffer(this.vb); gl.deleteBuffer(this.ib); gl.deleteBuffer(this.ids); gl.deleteVertexArray(this.vao); if (this.of === this) { this.g.drop(this.tex); for (const b of this.blocks.values()) if (b.q) gl.deleteQuery(b.q) } }
}

/** The part's bare pieces in one colour, for when it is only a few dozen pixels across. */
function plain(p) {
  const g = new Geo(), pane = p.mat === 7, m = [M.PAINT, M.STEEL, M.DARK, M.RUST, M.COPPER, M.RUBBER, M.FOIL, M.GLASS, M.LEAF, M.WOOD, M.GLOW][p.mat] ?? M.PAINT; g.set(p.role === 11 ? M.EMBER : pane ? M.DARK : m, pane ? [.05, .07, .09] : p.tint, pane ? .1 : .5, p.role === 11 ? F.LIT : 0);
  if (pane && far(g, p)) return g; for (const q of p.prims) { const h = q.slice(8, 11), e = q.slice(11, 15); g.with(q.slice(1, 4), q.slice(4, 8), () => { if (q[0] === 1) g.plate(e, h, 0, { flat: true }); else if (q[0] === 2) g.lathe([[0, -h[2]], [e[0], -h[2]], [e[1], h[2]], [0, h[2]]], 12, { crease: 1 }); else if (q[0] === 3) g.ball(h, 12); else g.box(h, 0, { flat: true }) }) } return g }

/** Give a bare shape the colours of the full one, side by side of it, so that nothing changes colour as one takes over from the other. */
function match(f, g, p) {
  if (p.mat === 7 || p.role === 11 || !g.count) return f; const P = g.pos, I = g.idx[0], lo = [9e9, 9e9, 9e9], hi = [-9e9, -9e9, -9e9]; for (const i of I) for (let k = 0; k < 3; k++) { const x = P[i * 3 + k]; if (x < lo[k]) lo[k] = x; if (x > hi[k]) hi[k] = x }
  const S = [0, 1, 2, 3, 4, 5].map(() => ({ by: new Map(), a: 0 })), bare = new Set([M.DECAL, M.LAMP, M.EMBER, M.HOLE]);
  for (let t = 0; t < I.length; t += 3) { const [a, b, c] = [I[t], I[t + 1], I[t + 2]], m = g.info[a * 4]; if (bare.has(m)) continue; const u = [0, 1, 2].map(k => P[b * 3 + k] - P[a * 3 + k]), v = [0, 1, 2].map(k => P[c * 3 + k] - P[a * 3 + k]), n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    for (let k = 0; k < 3; k++) { const s = n[k] > 0 ? 1 : 0, w = Math.abs(n[k]), x = (P[a * 3 + k] + P[b * 3 + k] + P[c * 3 + k]) / 3; if (w < 1e-7 || (s ? hi[k] - x : x - lo[k]) > (hi[k] - lo[k]) * .35 + .02) continue; const o = S[k * 2 + s]; let e = o.by.get(m); if (!e) o.by.set(m, e = [0, 0, 0, 0, 0, 0]); o.a += w; e[0] += w; for (let i = 0; i < 3; i++) e[1 + i] += w * (g.tint[a * 4 + i] / 255) ** 2; e[4] += w * g.info[a * 4 + 1]; e[5] += w * g.info[a * 4 + 2] } }
  const all = S.reduce((a, o) => o.a > a.a ? o : a, S[0]); if (!all.a) return f;
  const look = S.map(o => { const s = o.a > all.a * .02 ? o : all, L = [...s.by.entries()], [m, top] = L.reduce((a, b) => b[1][0] > a[1][0] ? b : a), c = [1, 2, 3].map(i => Math.sqrt(L.reduce((x, e) => x + e[1][i], 0) / s.a) * 255); return [m, p.style === 5 ? c.map(x => x * .86) : c, top[4] / top[0], top[5] / top[0]] });
  for (let i = 0; i < f.count; i++) { const n = f.nrm.slice(i * 3, i * 3 + 3), k = n.reduce((a, x, j) => Math.abs(x) > Math.abs(n[a]) ? j : a, 0), [m, c, w, o] = look[k * 2 + (n[k] > 0 ? 1 : 0)]; f.info[i * 4] = m; f.info[i * 4 + 1] = w; f.info[i * 4 + 2] = o; f.tint.splice(i * 4, 3, ...c) } return f }

/** Which lining each section has, by where that lining is on the ship's present size. */
const LINED = [0, -5, -9, -9, 0, 0, 6, 6];
/** Builds and swaps the meshes of one giant. */
export class Giant {
  constructor(E, ctx, ship) { this.E = E; this.ctx = ctx; this.ship = ship; this.nj = ship.joints.length * 2; this.at = 0; E.giant(this.nj + ship.parts.length + 3000, ship.far); this.S = E.ship; this.G = E.glass; this.S.seams = this.nj; this.S.far = 34 }
  /** One entity's mesh. What the builders look at is boiled down first, so parts that would come out the same share. */
  part(i, p) {
    const x = this.ctx, e = this.nj + i, whole = p.src === i; x.known(p); const o = x.origin(p), side = Math.sign(x.home(p)[0]) || 1, zone = LINED[p.sec] ?? 0, q = { ...p, pos: [side, 0, 0], src: whole ? p.src % 3 : p.src, look: p.src % 3, on: false }, keep = x.home, from = x.origin;
    const key = [p.name, p.label, p.style, p.mat, p.role, p.tint, p.half, p.tex, p.param, p.burnt, p.load, q.src, q.look, p.style === 0 ? p.sec : 0, side, p.rot.map(v => v.toFixed(2)), p.style === 0 ? zone : 0, p.prims.flat(), o.h, o.e].join(); let c = null;
    const make = () => { const g = new Geo(); c = new Geo(); x.glass = c; x.home = () => [side, 0, zone]; x.origin = () => o; model(g, q, x); slant(q, g, c); x.home = keep; x.origin = from; if (q.role !== 11 && !/banner|flag/i.test(q.name)) { g.plain = match(plain(q), g, q); if (q.style === 0) trim(g.plain, q, x, o, true); const f = whole && standingFar[q.name]; if (f) f(g.plain = new Geo(), q) } return g };
    this.S.show(e, key, make); if (c && c.count) this.clear.add(key); const has = this.clear.has(key); this.G.show(e, has ? key : null, () => c || (make(), c)); if (has && !this.S.mesh[e]) this.S.radius[e] = this.G.radius[e] }
  clear = new Set();
  /** All seams, then all parts, a slice of time at a time. */
  async load(slow, wait) {
    const { ship, S } = this; let t = performance.now(); ship.joints.forEach((j, i) => { for (const s of [0, 1]) { if (!j[3]) continue; S.show(i * 2 + s, j[0] ? [j[0], j[1], j[3], j[4], j[5], s].join() : WELD + s, () => { const g = new Geo(); seam(g, j, s ? -1 : 1); return g }); if (!j[0]) S.radius[i * 2 + s] = j[3] + .1 } });
    for (let i = 0; i < ship.parts.length; i++) { this.part(i, ship.parts[i]); if (performance.now() - t > 40) { if (slow) await wait(); t = performance.now() } } }
  all(src) { this.S.all(src, src.length) }
  /** Once everything has its place: join what is far off, all of it behind the loading screen, then one changed block a frame. */
  async far(slow, wait) { let t = performance.now(); for (const b of [...this.S.blocks.values()]) { if (b.old) this.S.join(b); if (performance.now() - t > 40) { if (slow) await wait(); t = performance.now() } } }
  tidy() { for (const b of this.S.blocks.values()) if (b.old) { this.S.join(b); return } }
}
