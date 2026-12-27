// Mesh building kit. Everything in the world is written through this, so every surface carries
// real-size texture coordinates, distances to its panel edges, a material and an owner.
export const M = { PAINT: 0, STEEL: 1, DARK: 2, RUST: 3, COPPER: 4, RUBBER: 5, FOIL: 6, GLASS: 7, LEAF: 8, WOOD: 9, GLOW: 10, TREAD: 11, CUT: 12, LAMP: 13, DECAL: 14, HAZARD: 15, SCREEN: 16, SEAM: 17, SOIL: 18, ROCK: 19, HOLE: 20, EMBER: 21, TELL: 22, SKINDECAL: 23, CLOTH: 24, CELL: 25, WELD: 26, MELT: 27, MIRROR: 28 };
// flags: rivets along the edges, panel lines, streaks run along v, faces its owner's lit state
export const F = { RIVET: 1, LINES: 2, TURN: 4, LIT: 8, CLEAN: 16, QUILT: 32 };
export const vadd = (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]], vsub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], vmul = (a, k) => [a[0] * k, a[1] * k, a[2] * k];
export const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
export const len = a => Math.hypot(a[0], a[1], a[2]), unit = a => { const l = len(a) || 1; return [a[0] / l, a[1] / l, a[2] / l] }, mix = (a, b, t) => a + (b - a) * t, vmix = (a, b, t) => [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)];
export const qrot = (q, p) => { const [x, y, z, w] = q, tx = 2 * (y * p[2] - z * p[1]), ty = 2 * (z * p[0] - x * p[2]), tz = 2 * (x * p[1] - y * p[0]); return [p[0] + w * tx + y * tz - z * ty, p[1] + w * ty + z * tx - x * tz, p[2] + w * tz + x * ty - y * tx] };
export const qmul = (a, b) => [a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1], a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0], a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3], a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2]];
export const qaxis = (a, t) => { const s = Math.sin(t / 2); return [a[0] * s, a[1] * s, a[2] * s, Math.cos(t / 2)] };
export const qlook = (d, up = [0, 1, 0]) => { // local z onto d
  const z = unit(d); let x = cross(up, z); if (len(x) < 1e-3) x = cross([1, 0, 0], z); if (len(x) < 1e-3) x = cross([0, 0, 1], z); x = unit(x); const y = cross(z, x);
  const t = x[0] + y[1] + z[2]; let q;
  if (t > 0) { const s = Math.sqrt(t + 1) * 2; q = [(y[2] - z[1]) / s, (z[0] - x[2]) / s, (x[1] - y[0]) / s, s / 4] }
  else if (x[0] > y[1] && x[0] > z[2]) { const s = Math.sqrt(1 + x[0] - y[1] - z[2]) * 2; q = [s / 4, (y[0] + x[1]) / s, (z[0] + x[2]) / s, (y[2] - z[1]) / s] }
  else if (y[1] > z[2]) { const s = Math.sqrt(1 + y[1] - x[0] - z[2]) * 2; q = [(y[0] + x[1]) / s, s / 4, (z[1] + y[2]) / s, (z[0] - x[2]) / s] }
  else { const s = Math.sqrt(1 + z[2] - x[0] - y[1]) * 2; q = [(z[0] + x[2]) / s, (z[1] + y[2]) / s, s / 4, (x[1] - y[0]) / s] } return q };
export const rng = s => { s = (s * 2654435761 >>> 0) || 7; const f = () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return (s >>> 8) / 16777216 }; for (let i = 0; i < 4; i++) f(); f.r = (a, b) => a + (b - a) * f(); f.pick = a => a[Math.floor(f() * a.length)]; return f };
const FAR = 9;

export class Geo {
  constructor() { this.pos = []; this.nrm = []; this.uv = []; this.edge = []; this.info = []; this.tint = []; this.idx = [[], [], []]; this.lod = 0; this.q = [0, 0, 0, 1]; this.p = [0, 0, 0]; this.stack = []; this.shift = [0, 0, 0]; /* share of the wear that shows: below 1 on a ship that was looked after */ this.keep = 1; this.set(M.PAINT, [.5, .5, .5]) }
  get count() { return this.pos.length / 3 }
  /** Material, colour (linear), wear 0-1, flags and baked shade 0-1 for what follows. */
  set(mat, tint, wear = .5, flags = 0, ao = 1) { this.mat = mat; if (tint) this.col = tint; this.wear = wear; this.flags = flags; this.ao = ao; return this }
  push(p, q) { this.stack.push([this.p, this.q]); this.p = vadd(this.p, qrot(this.q, p)); if (q) this.q = qmul(this.q, q); return this }
  pop() { [this.p, this.q] = this.stack.pop(); return this }
  with(p, q, f) { this.push(p, q); f(this); this.pop(); return this }
  detail(f) { const l = this.lod; this.lod = Math.max(l, 1); f(this); this.lod = l; return this }
  fine(f) { const l = this.lod; this.lod = 2; f(this); this.lod = l; return this }
  vert(p, n, uv, e) {
    const w = vadd(this.p, qrot(this.q, p)), m = qrot(this.q, n);
    this.pos.push(w[0], w[1], w[2]); this.nrm.push(m[0], m[1], m[2]); this.uv.push(uv[0], uv[1]); this.edge.push(e ? e[0] : FAR, e ? e[1] : FAR, e ? e[2] : FAR, e ? e[3] : FAR);
    this.info.push(this.mat, this.wear * this.keep * 255, this.ao * 255, this.flags | (this.keep < 1 ? F.CLEAN : 0)); const c = this.col; this.tint.push(Math.sqrt(c[0]) * 255, Math.sqrt(c[1]) * 255, Math.sqrt(c[2]) * 255, 255); return this.count - 1
  }
  tri(a, b, c) { this.idx[this.lod].push(a, b, c) }
  /** Flat four-sided face, corners in order. `edges` turns on distances to its sides; `uv` overrides the pattern. */
  quad(a, b, c, d, edges = false, uv = null) {
    const n = unit(cross(vsub(c, a), vsub(d, b))), P = [a, b, c, d], ax = Math.abs(n[0]) > .6 ? 0 : Math.abs(n[1]) > .6 ? 1 : 2, s = this.shift;
    const U = uv || P.map(p => { const x = p[0] + s[0], y = p[1] + s[1], z = p[2] + s[2]; return ax === 0 ? [y, z] : ax === 1 ? [x, z] : [x, y] });
    let E = null;
    if (edges) { // sides: d-a, b-c, a-b, c-d
      const D = (p, u, v) => { const l = vsub(v, u), k = len(l); return k < 1e-5 ? FAR : len(cross(l, vsub(p, u))) / k }; E = P.map(p => [D(p, d, a), D(p, b, c), D(p, a, b), D(p, c, d)]) }
    const i = P.map((p, k) => this.vert(p, n, U[k], E && E[k])); this.tri(i[0], i[1], i[2]); this.tri(i[0], i[2], i[3]); return this
  }
  /** Six-sided solid from a corner function (x, y, z each -1 or 1), with rounded edges. `skip` leaves out faces by letter. */
  solid(f, bev = .015, opt = {}) {
    const S = [-1, 1], C = {}, key = (x, y, z) => x + ',' + y + ',' + z; for (const x of S) for (const y of S) for (const z of S) C[key(x, y, z)] = f(x, y, z);
    const c = (x, y, z) => C[key(x, y, z)], inset = (x, y, z, axis) => { // corner of the face on `axis`, pulled in along the other two
      const o = c(x, y, z), nb = [c(-x, y, z), c(x, -y, z), c(x, y, -z)]; let p = o; for (let k = 0; k < 3; k++) if (k !== axis) { const d = vsub(nb[k], o), l = len(d); p = vadd(p, vmul(d, Math.min(bev, l * .45) / (l || 1))) } return p };
    const I = [0, 1, 2].map(a => { const o = {}; for (const x of S) for (const y of S) for (const z of S) o[key(x, y, z)] = inset(x, y, z, a); return o });
    const skip = opt.skip || '', name = ['x', 'y', 'z'], face = (a, s) => { const o = (a + 1) % 3, t = (a + 2) % 3, g = (u, v) => { const k = [0, 0, 0]; k[a] = s; k[o] = u; k[t] = v; return I[a][key(...k)] }; return s > 0 ? [g(-1, -1), g(1, -1), g(1, 1), g(-1, 1)] : [g(-1, -1), g(-1, 1), g(1, 1), g(1, -1)] };
    const N = {}; const save = [this.mat, this.col, this.wear, this.flags, this.ao];
    for (let a = 0; a < 3; a++) for (const s of S) { const q = face(a, s); const n = unit(cross(vsub(q[2], q[0]), vsub(q[3], q[1]))); N[a + ',' + s] = n; const id = (s > 0 ? '+' : '-') + name[a]; if (skip.includes(id)) continue; const o = opt[id]; if (o) this.set(...o); this.quad(...q, true); if (o) this.set(...save) }
    if (opt.flat || !bev) { [this.mat, this.col, this.wear, this.flags, this.ao] = save; return this }
    this.wear = Math.min(1, save[2] + .25);
    const E0 = [0, 0, 0, 0];
    for (let a = 0; a < 3; a++) { const b = (a + 1) % 3, t = (a + 2) % 3; // edges that run along t
      for (const s of S) for (const u of S) { if (skip.includes((s > 0 ? '+' : '-') + name[a]) || skip.includes((u > 0 ? '+' : '-') + name[b])) continue; const k = (v) => { const r = [0, 0, 0]; r[a] = s; r[b] = u; r[t] = v; return key(...r) }; const na = N[a + ',' + s], nb = N[b + ',' + u];
        const p = [I[a][k(-1)], I[a][k(1)], I[b][k(1)], I[b][k(-1)]], uv = q => [q[t] + this.shift[t], q[a] + q[b]]; const i = [this.vert(p[0], na, uv(p[0]), E0), this.vert(p[1], na, uv(p[1]), E0), this.vert(p[2], nb, uv(p[2]), E0), this.vert(p[3], nb, uv(p[3]), E0)];
        if (dot(cross(vsub(p[1], p[0]), vsub(p[2], p[0])), vadd(na, nb)) > 0) { this.tri(i[0], i[1], i[2]); this.tri(i[0], i[2], i[3]) } else { this.tri(i[0], i[2], i[1]); this.tri(i[0], i[3], i[2]) } } }
    for (const x of S) for (const y of S) for (const z of S) { if (skip) break; const k = key(x, y, z), p = [I[0][k], I[1][k], I[2][k]], n = [N['0,' + x], N['1,' + y], N['2,' + z]], i = p.map((q, j) => this.vert(q, n[j], [q[0], q[1]], E0)); x * y * z > 0 ? this.tri(...i) : this.tri(i[0], i[2], i[1]) }
    [this.mat, this.col, this.wear, this.flags, this.ao] = save; return this
  }
  box(h, bev = Math.min(.018, Math.min(...h) * .35), opt) { return this.solid((x, y, z) => [x * h[0], y * h[1], z * h[2]], bev, opt) }
  /** Box between two opposite corners. */
  span(a, b, bev, opt) { const h = [0, 1, 2].map(i => Math.abs(b[i] - a[i]) / 2); return this.with(vmul(vadd(a, b), .5), null, () => this.box(h, bev, opt)) }
  plate(e, h, bev = .015, opt) { return this.solid((x, y, z) => [x < 0 ? (z < 0 ? e[0] : e[2]) : (z < 0 ? e[1] : e[3]), y * h[1], z * h[2]], bev, opt) }
  /** Spin a profile of [radius, z] points around z. Sharp corners keep their edge. */
  lathe(pr, seg = 20, opt = {}) {
    const a0 = opt.from || 0, a1 = opt.to || Math.PI * 2; let v0 = 0; const inside = opt.inside ? -1 : 1;
    for (let k = 0; k < pr.length - 1; k++) {
      const [r0, z0] = pr[k], [r1, z1] = pr[k + 1], l = Math.hypot(r1 - r0, z1 - z0); if (l < 1e-6) continue;
      const nrm = (i) => { if (i < 0 || i >= pr.length - 1) return null; const [p, q] = [pr[i], pr[i + 1]], d = [q[0] - p[0], q[1] - p[1]], m = Math.hypot(...d) || 1; return [d[1] / m, -d[0] / m] }, me = nrm(k), join = o => o && o[0] * me[0] + o[1] * me[1] > (opt.crease ?? .8) ? unit([o[0] + me[0], o[1] + me[1], 0]) : me, n0 = join(nrm(k - 1)), n1 = join(nrm(k + 1)); const R = Math.max(r0, r1, .02), base = this.count;
      for (let i = 0; i <= seg; i++) { const a = mix(a0, a1, i / seg), c = Math.cos(a), s = Math.sin(a), u = a * R; for (const [r, z, n, v, e] of [[r0, z0, n0, v0, [FAR, FAR, 0, l]], [r1, z1, n1, v0 + l, [FAR, FAR, l, 0]]]) this.vert([c * r, s * r, z], [c * n[0] * inside, s * n[0] * inside, n[1] * inside], [u, v + this.shift[2]], opt.edges === false ? null : e) }
      for (let i = 0; i < seg; i++) { const b = base + i * 2; if (inside > 0) { if (r0 > 1e-5) this.tri(b, b + 2, b + 1); if (r1 > 1e-5) this.tri(b + 1, b + 2, b + 3) } else { if (r0 > 1e-5) this.tri(b, b + 1, b + 2); if (r1 > 1e-5) this.tri(b + 1, b + 3, b + 2) } } v0 += l } return this
  }
  cyl(r, z0, z1, seg = 16, bev = Math.min(.015, r * .3), r2 = r) { return this.lathe([[0, z0], [r - bev, z0], [r, z0 + bev], [r2, z1 - bev], [r2 - bev, z1], [0, z1]], seg) }
  ball(h, seg = 20) { const pr = [], n = seg >> 1; for (let i = 0; i <= n; i++) { const a = -Math.PI / 2 + Math.PI * i / n; pr.push([Math.cos(a), Math.sin(a)]) } const base = this.count; const s = this.stack.length; this.lathe(pr, seg, { edges: false }); for (let i = base; i < this.count; i++) { // squash about this frame
        const w = [this.pos[i * 3], this.pos[i * 3 + 1], this.pos[i * 3 + 2]], c = [-this.q[0], -this.q[1], -this.q[2], this.q[3]], l = qrot(c, vsub(w, this.p)), k = vadd(this.p, qrot(this.q, [l[0] * h[0], l[1] * h[1], l[2] * h[2]])), m = qrot(this.q, unit([l[0] / h[0], l[1] / h[1], l[2] / h[2]])); this.pos[i * 3] = k[0]; this.pos[i * 3 + 1] = k[1]; this.pos[i * 3 + 2] = k[2]; this.nrm[i * 3] = m[0]; this.nrm[i * 3 + 1] = m[1]; this.nrm[i * 3 + 2] = m[2]; this.uv[i * 2] *= h[0]; this.uv[i * 2 + 1] *= h[2] } return this }
  /** Round rod between two points. */
  rod(a, b, r, seg = 8, caps = true, r2 = r) { const d = vsub(b, a), l = len(d); return this.with(a, qlook(d), () => this.lathe(caps ? [[0, 0], [r, 0], [r2, l], [0, l]] : [[r, 0], [r2, l]], seg)) }
  bar(a, b, w, h, bev, up) { const d = vsub(b, a); return this.with(vmul(vadd(a, b), .5), qlook(d, up), () => this.box([w, h, len(d) / 2], bev)) }
  /** Bent tube through points, with rounded corners. */
  tube(pts, r, seg = 8, bend = r * 2.5) {
    const path = [pts[0]]; for (let i = 1; i < pts.length - 1; i++) { const a = vsub(pts[i - 1], pts[i]), b = vsub(pts[i + 1], pts[i]), k = Math.min(bend, len(a) * .45, len(b) * .45), p = vadd(pts[i], vmul(unit(a), k)), q = vadd(pts[i], vmul(unit(b), k)); for (let t = 0; t <= 4; t++) { const u = t / 4; path.push(vmix(vmix(p, pts[i], u), vmix(pts[i], q, u), u)) } } path.push(pts[pts.length - 1]);
    let up = Math.abs(unit(vsub(path[1], path[0]))[1]) > .9 ? [1, 0, 0] : [0, 1, 0], v = 0; const base = this.count;
    path.forEach((p, i) => { const d = unit(vsub(path[Math.min(i + 1, path.length - 1)], path[Math.max(i - 1, 0)])), x = unit(cross(up, d)), y = cross(d, x); up = y; if (i) v += len(vsub(p, path[i - 1])); for (let k = 0; k <= seg; k++) { const a = k / seg * Math.PI * 2, n = vadd(vmul(x, Math.cos(a)), vmul(y, Math.sin(a))); this.vert(vadd(p, vmul(n, r)), n, [a * r, v]) } });
    for (let i = 0; i < path.length - 1; i++) for (let k = 0; k < seg; k++) { const a = base + i * (seg + 1) + k, b = a + seg + 1; this.tri(a, a + 1, b); this.tri(b, a + 1, b + 1) } return this }
  /** Slice everything along a line across x and z and drop what lies past it. */
  clip(nx, nz, d) {
    const P = this.pos, far = i => P[i * 3] * nx + P[i * 3 + 2] * nz - d, made = new Map(), S = [[this.pos, 3], [this.nrm, 3], [this.uv, 2], [this.edge, 4], [this.info, 4], [this.tint, 4]];
    const mid = (a, b) => { if (a > b) [a, b] = [b, a]; const k = a * 1e6 + b; let r = made.get(k); if (r === undefined) { const x = far(a), t = x / (x - far(b)); r = this.count; for (const [l, n] of S) for (let c = 0; c < n; c++) l.push(l === this.info ? l[a * n + c] : mix(l[a * n + c], l[b * n + c], t)); made.set(k, r) } return r };
    this.idx = this.idx.map(I => { const o = []; for (let k = 0; k < I.length; k += 3) { const T = [I[k], I[k + 1], I[k + 2]], s = T.map(i => far(i) > 0); if (!s[0] && !s[1] && !s[2]) { o.push(...T); continue } if (s[0] && s[1] && s[2]) continue; const q = []; for (let i = 0; i < 3; i++) { const j = (i + 1) % 3; if (!s[i]) q.push(T[i]); if (s[i] !== s[j]) q.push(mid(T[i], T[j])) } for (let i = 2; i < q.length; i++) o.push(q[0], q[i - 1], q[i]) } return o }); return this }
  /** Hex bolt head standing on z. */
  bolt(p, n, r = .018) { return this.with(p, qlook(n), () => this.lathe([[r * 1.5, 0], [r * 1.5, r * .25], [r, r * .25], [r, r], [0, r]], 6, { crease: 2 })) }
  /** Text or a mark from the stencil sheet, laid flat on a surface. `along` is the reading direction, `n` the face. */
  mark(r, p, along, n, h, tint, on = M.DECAL) { if (!r) return this; const w = h * r.aspect, x = unit(along), y = cross(n, x), o = vadd(p, vmul(n, .004)), P = (a, b) => vadd(o, vadd(vmul(x, a * w / 2), vmul(y, b * h / 2))); const s = [this.mat, this.col, this.wear, this.flags, this.ao]; this.set(on, tint || [.8, .8, .78], .6); this.quad(P(-1, -1), P(1, -1), P(1, 1), P(-1, 1), false, [[r.u0, r.v0], [r.u1, r.v0], [r.u1, r.v1], [r.u0, r.v1]]);[this.mat, this.col, this.wear, this.flags, this.ao] = s; return this }
  /** The same on a ball of radius R: s is the side (1 or -1 along x), y how far up its middle sits. */
  markBall(r, R, s, y, h, tint) { if (!r) return this; const w = h * r.aspect, N = 12, V = 4, lat = Math.asin(y / R), q = (i, k) => { const a = (i / N - .5) * w / (R * Math.cos(lat)) * -s, b = lat + (k / V - .5) * h / R, d = R + .004; return [s * Math.cos(b) * Math.cos(a) * d, Math.sin(b) * d, Math.cos(b) * Math.sin(a) * d] }, uv = (i, k) => [r.u0 + (r.u1 - r.u0) * i / N, r.v0 + (r.v1 - r.v0) * k / V]; const o = [this.mat, this.col, this.wear, this.flags, this.ao]; this.set(M.DECAL, tint, .6); for (let i = 0; i < N; i++) for (let k = 0; k < V; k++) this.quad(q(i, k), q(i + 1, k), q(i + 1, k + 1), q(i, k + 1), false, [uv(i, k), uv(i + 1, k), uv(i + 1, k + 1), uv(i, k + 1)]);[this.mat, this.col, this.wear, this.flags, this.ao] = o; return this }
}

/** Stencil sheet: every word the ships need, drawn once into one texture. */
export class Stencils {
  constructor(size = 1024) { this.c = document.createElement('canvas'); this.c.width = this.c.height = size; this.x = this.c.getContext('2d', { willReadFrequently: true }); this.x.fillStyle = '#000'; this.x.fillRect(0, 0, size, size); this.at = [4, 4]; this.row = 0; this.map = {}; this.size = size; this.changed = true; this.symbols() }
  put(key, w, h, draw) { const s = this.size; if (this.at[0] + w + 8 > s) { this.at = [4, this.at[1] + this.row + 8]; this.row = 0 } if (this.at[1] + h > s) return null; const [x, y] = this.at; this.x.save(); this.x.translate(x, y); this.x.fillStyle = this.x.strokeStyle = '#fff'; draw(this.x, w, h); this.x.restore(); this.at[0] += w + 8; this.row = Math.max(this.row, h); this.changed = true; return this.map[key] = { u0: x / s, u1: (x + w) / s, v0: 1 - (y + h) / s, v1: 1 - y / s, aspect: w / h } }
  text(t, px = 56) { const plain = this.plain, k = t + '|' + px + (plain ? '|p' : ''); if (k in this.map) return this.map[k]; const f = `800 ${px}px "Bahnschrift","DIN Alternate","Roboto Condensed","Arial Narrow","Liberation Sans Narrow",Impact,sans-serif`; this.x.font = f; const w = Math.min(Math.ceil(this.x.measureText(t).width) + 12, this.size - 12); return this.put(k, w, Math.round(px * 1.05), (x, w, h) => { x.font = f; x.textBaseline = 'middle'; x.textAlign = 'center'; x.fillText(t, w / 2, h / 2 + px * .04, w - 8); if (plain) return; x.fillStyle = '#000'; if (/^R?\d+$/.test(t)) return; x.textAlign = 'left'; let at = (w - x.measureText(t).width) / 2, next = 0; for (const c of t) { const l = x.measureText(c).width, m = at + l / 2; if (m >= next && !' I1.-'.includes(c)) { x.fillRect(m, 0, Math.max(1.5, px * .035), h); next = m + px * .9 } at += l } }) } // stencil bridges, through the middle of wide letters only
  symbols() {
    this.put('arrow', 64, 64, (x) => { x.beginPath(); x.moveTo(32, 4); x.lineTo(60, 34); x.lineTo(42, 34); x.lineTo(42, 60); x.lineTo(22, 60); x.lineTo(22, 34); x.lineTo(4, 34); x.fill() });
    this.put('volt', 64, 64, (x) => { x.lineWidth = 5; x.beginPath(); x.moveTo(32, 5); x.lineTo(60, 58); x.lineTo(4, 58); x.closePath(); x.stroke(); x.beginPath(); x.moveTo(35, 20); x.lineTo(22, 42); x.lineTo(31, 42); x.lineTo(28, 54); x.lineTo(42, 35); x.lineTo(33, 35); x.fill() });
    this.put('flame', 64, 64, (x) => { x.lineWidth = 5; x.beginPath(); x.moveTo(32, 5); x.lineTo(60, 58); x.lineTo(4, 58); x.closePath(); x.stroke(); x.beginPath(); x.moveTo(33, 20); x.quadraticCurveTo(46, 36, 40, 46); x.quadraticCurveTo(32, 58, 24, 46); x.quadraticCurveTo(20, 38, 28, 32); x.quadraticCurveTo(29, 38, 33, 36); x.fill() });
    this.put('lift', 64, 64, (x) => { x.lineWidth = 6; x.strokeRect(6, 6, 52, 52); x.beginPath(); x.moveTo(32, 14); x.lineTo(48, 32); x.lineTo(37, 32); x.lineTo(37, 50); x.lineTo(27, 50); x.lineTo(27, 32); x.lineTo(16, 32); x.fill() });
    this.put('bars', 128, 32, (x) => { for (let i = 0, p = 2; p < 122; i++) { const w = 1 + (i * 7 % 5); x.fillRect(p, 0, w, 32); p += w + 1 + (i * 3 % 4) } });
    this.put('press', 64, 64, x => x.fillRect(8, 8, 48, 48)); this.put('shop', 64, 64, x => { x.beginPath(); x.arc(32, 32, 27, 0, 7); x.fill() }); this.put('vault', 64, 64, x => { x.beginPath(); x.moveTo(32, 2); x.lineTo(62, 32); x.lineTo(32, 62); x.lineTo(2, 32); x.fill() });
    this.put('trefoil', 96, 96, x => { x.beginPath(); x.arc(48, 48, 8, 0, 7); x.fill(); for (let i = 0; i < 3; i++) { const a = i * Math.PI * 2 / 3 - Math.PI / 2 - Math.PI / 6 + Math.PI / 3; x.beginPath(); x.arc(48, 48, 44, a, a + Math.PI / 3); x.arc(48, 48, 14, a + Math.PI / 3, a, true); x.fill() } });
    this.put('ring', 64, 64, x => { x.lineWidth = 5; x.beginPath(); x.arc(32, 32, 27, 0, 7); x.stroke() });
  }
}
