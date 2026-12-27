// A thin layer over WebGL2: programs, targets, and vertex batches whose parts are placed by a texture.
export const TEXELS = 14, PER_ROW = 100, STRIDE = 44;
const f32 = new Float32Array(1), u32 = new Uint32Array(f32.buffer);
const half = x => { f32[0] = x; const b = u32[0], s = b >>> 16 & 0x8000, e = (b >>> 23 & 255) - 112; return e <= 0 ? s : e > 30 ? s | 0x7bff : s | e << 10 | b >>> 13 & 1023 };

export class GL {
  constructor(canvas) {
    const gl = this.gl = canvas.getContext('webgl2', { antialias: false, alpha: false, depth: false, powerPreference: 'high-performance', preserveDrawingBuffer: false });
    if (!gl) throw new Error('This game needs WebGL 2. Try a current version of Chrome, Edge or Firefox, with hardware acceleration on.');
    if (!gl.getExtension('EXT_color_buffer_float') && !gl.getExtension('EXT_color_buffer_half_float')) throw new Error('This graphics driver cannot draw to high-range targets, which the game needs.');
    gl.getExtension('OES_texture_float_linear'); this.multi = gl.getExtension('WEBGL_multi_draw'); this.aniso = gl.getExtension('EXT_texture_filter_anisotropic'); this.timer = gl.getExtension('EXT_disjoint_timer_query_webgl2');
    this.draws = 0; this.tris = 0; this.bytes = {}; this.unit = 0; this.empty = gl.createVertexArray(); this.programs = [];
  }
  program(name, vs, fs, defs = '') {
    const gl = this.gl, p = gl.createProgram(), sh = (t, src) => { const s = gl.createShader(t); gl.shaderSource(s, '#version 300 es\n' + defs + src); gl.compileShader(s); gl.attachShader(p, s); return s }; const a = sh(gl.VERTEX_SHADER, vs), b = sh(gl.FRAGMENT_SHADER, fs);
    gl.linkProgram(p); const o = { name, p, a, b, u: null, tex: {} }; this.programs.push(o); return o }
  /** Finish linking; compile errors surface here so all programs can build side by side first. */
  ready(o) {
    const gl = this.gl; if (o.u) return o; if (!gl.getProgramParameter(o.p, gl.LINK_STATUS)) { const m = gl.getShaderInfoLog(o.a) || gl.getShaderInfoLog(o.b) || gl.getProgramInfoLog(o.p); throw new Error('Shader ' + o.name + ': ' + (m || 'link failed')) }
    o.u = {}; const n = gl.getProgramParameter(o.p, gl.ACTIVE_UNIFORMS); let unit = 0; gl.useProgram(o.p);
    for (let i = 0; i < n; i++) { const u = gl.getActiveUniform(o.p, i), k = u.name.replace('[0]', ''), l = gl.getUniformLocation(o.p, u.name), t = u.type; const samp = [gl.SAMPLER_2D, gl.SAMPLER_3D, gl.SAMPLER_CUBE, gl.SAMPLER_2D_ARRAY, gl.SAMPLER_2D_SHADOW, gl.SAMPLER_2D_ARRAY_SHADOW].includes(t); if (samp) { gl.uniform1i(l, unit); o.u[k] = { tex: unit++ } } else o.u[k] = { l, f: { [gl.FLOAT]: 'uniform1fv', [gl.FLOAT_VEC2]: 'uniform2fv', [gl.FLOAT_VEC3]: 'uniform3fv', [gl.FLOAT_VEC4]: 'uniform4fv', [gl.INT]: 'uniform1iv', [gl.FLOAT_MAT4]: 'm4', [gl.FLOAT_MAT3]: 'm3' }[t] } }
    gl.deleteShader(o.a); gl.deleteShader(o.b); return o }
  use(o, vals) { const gl = this.gl; this.ready(o); gl.useProgram(o.p); this.cur = o; if (vals) this.set(vals) }
  set(vals) {
    const gl = this.gl, us = this.cur.u; for (const k in vals) { const u = us[k]; if (!u) continue; const v = vals[k]; if (u.tex !== undefined) { gl.activeTexture(gl.TEXTURE0 + u.tex); gl.bindTexture(v.target, v.t) } else if (u.f === 'm4') gl.uniformMatrix4fv(u.l, false, v); else if (u.f === 'm3') gl.uniformMatrix3fv(u.l, false, v); else gl[u.f](u.l, typeof v === 'number' ? [v] : v) } }
  /** Create a texture. o: { target, w, h, d, fmt, mips, filter, wrap, cmp, data } */
  tex(name, o) {
    const gl = this.gl, target = gl[o.target || 'TEXTURE_2D'], t = gl.createTexture(), levels = o.mips ? (o.mips === true ? Math.floor(Math.log2(Math.max(o.w, o.h))) + 1 : o.mips) : 1, f = gl[o.fmt || 'RGBA8']; gl.bindTexture(target, t);
    if (target === gl.TEXTURE_3D || target === gl.TEXTURE_2D_ARRAY) gl.texStorage3D(target, levels, f, o.w, o.h, o.d); else gl.texStorage2D(target, levels, f, o.w, o.h);
    const lin = o.filter !== 'near'; gl.texParameteri(target, gl.TEXTURE_MAG_FILTER, lin ? gl.LINEAR : gl.NEAREST); gl.texParameteri(target, gl.TEXTURE_MIN_FILTER, levels > 1 ? gl.LINEAR_MIPMAP_LINEAR : lin ? gl.LINEAR : gl.NEAREST);
    const w = o.wrap ? gl.REPEAT : gl.CLAMP_TO_EDGE; gl.texParameteri(target, gl.TEXTURE_WRAP_S, w); gl.texParameteri(target, gl.TEXTURE_WRAP_T, w); gl.texParameteri(target, gl.TEXTURE_WRAP_R, w); if (o.cmp) { gl.texParameteri(target, gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE); gl.texParameteri(target, gl.TEXTURE_COMPARE_FUNC, gl.LEQUAL) }
    const bpp = { RGBA8: 4, RGBA16F: 8, RGBA32F: 16, RG32F: 8, RG16F: 4, R8: 1, RG8: 2, R16F: 2, R11F_G11F_B10F: 4, DEPTH_COMPONENT24: 4, DEPTH_COMPONENT16: 2, DEPTH_COMPONENT32F: 4, SRGB8_ALPHA8: 4 }[o.fmt || 'RGBA8']; this.bytes[name] = o.w * o.h * (o.d || 1) * (target === gl.TEXTURE_CUBE_MAP ? 6 : 1) * bpp * (levels > 1 ? 1.33 : 1); return { t, target, w: o.w, h: o.h, d: o.d, levels, name } }
  drop(t) { if (t) { this.gl.deleteTexture(t.t); delete this.bytes[t.name] } }
  fbo(color, depth, layer, level = 0) {
    const gl = this.gl, f = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, f); const at = (p, t) => { if (t.rb) gl.framebufferRenderbuffer(gl.FRAMEBUFFER, p, gl.RENDERBUFFER, t.rb); else if (t.target === gl.TEXTURE_2D_ARRAY) gl.framebufferTextureLayer(gl.FRAMEBUFFER, p, t.t, level, layer); else if (t.target === gl.TEXTURE_CUBE_MAP) gl.framebufferTexture2D(gl.FRAMEBUFFER, p, gl.TEXTURE_CUBE_MAP_POSITIVE_X + layer, t.t, level); else gl.framebufferTexture2D(gl.FRAMEBUFFER, p, t.target, t.t, level) };
    if (color) at(gl.COLOR_ATTACHMENT0, color); else { gl.drawBuffers([gl.NONE]); gl.readBuffer(gl.NONE) } if (depth) at(gl.DEPTH_ATTACHMENT, depth); return f }
  rb(name, w, h, fmt, samples) { const gl = this.gl, rb = gl.createRenderbuffer(); gl.bindRenderbuffer(gl.RENDERBUFFER, rb); gl.renderbufferStorageMultisample(gl.RENDERBUFFER, samples, gl[fmt], w, h); this.bytes[name] = w * h * Math.max(1, samples) * (fmt === 'RGBA16F' ? 8 : 4); return { rb, name } }
  into(f, w, h) { const gl = this.gl; gl.bindFramebuffer(gl.FRAMEBUFFER, f); gl.viewport(0, 0, w, h) }
  full() { const gl = this.gl; gl.bindVertexArray(this.empty); gl.drawArrays(gl.TRIANGLES, 0, 3); this.draws++; this.tris++ }
}

/** Many models in one vertex buffer. Each vertex names its owner; owners are placed by a texture. */
export class Batch {
  constructor(g, name, entities, verts = 1 << 18, inds = 1 << 19) {
    this.g = g; this.name = name; this.cap = [verts, inds]; this.used = [0, 0]; this.slots = new Map(); /* owner: first vertex, first index, counts */ const gl = g.gl; this.n = entities; this.rows = Math.ceil(entities / PER_ROW); this.data = new Float32Array(PER_ROW * TEXELS * this.rows * 4); this.tex = g.tex(name + ' poses', { w: PER_ROW * TEXELS, h: this.rows, fmt: 'RGBA32F', filter: 'near' });
    this.ranges = new Int32Array(entities * 4); /* first index, count at lod 0, 0-1, 0-2 */ this.radius = new Float32Array(entities); this.vb = this.buf(gl.ARRAY_BUFFER, verts * STRIDE); this.ib = this.buf(gl.ELEMENT_ARRAY_BUFFER, inds * 4); this.bind(); this.counts = new Int32Array(entities); this.offs = new Int32Array(entities) }
  buf(t, n) { const gl = this.g.gl, b = gl.createBuffer(); gl.bindVertexArray(null); gl.bindBuffer(t, b); gl.bufferData(t, n, gl.STATIC_DRAW); return b }
  bind() {
    const gl = this.g.gl; if (this.vao) gl.deleteVertexArray(this.vao); this.vao = gl.createVertexArray(); gl.bindVertexArray(this.vao); gl.bindBuffer(gl.ARRAY_BUFFER, this.vb); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, this.ib);
    const A = (i, n, t, norm, off) => { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, n, t, norm, STRIDE, off) }; A(0, 3, gl.FLOAT, false, 0); A(1, 4, gl.BYTE, true, 12); A(2, 2, gl.FLOAT, false, 16); A(3, 4, gl.HALF_FLOAT, false, 24); A(4, 4, gl.UNSIGNED_BYTE, false, 32); A(5, 4, gl.UNSIGNED_BYTE, true, 36); gl.enableVertexAttribArray(6); gl.vertexAttribIPointer(6, 1, gl.UNSIGNED_INT, STRIDE, 40); gl.bindVertexArray(null); this.g.bytes[this.name + ' mesh'] = 0; this.meshBytes = this.cap[0] * STRIDE + this.cap[1] * 4 }
  clear() { this.used = [0, 0]; this.ranges.fill(0); this.slots = new Map() }
  grow(v, i) {
    const gl = this.g.gl, need = [this.used[0] + v, this.used[1] + i]; if (need[0] <= this.cap[0] && need[1] <= this.cap[1]) return; const cap = [Math.max(this.cap[0], Math.ceil(need[0] * 1.35)), Math.max(this.cap[1], Math.ceil(need[1] * 1.35))];
    const move = (old, used, size, t) => { const b = this.buf(t, size); gl.bindVertexArray(null); gl.bindBuffer(gl.COPY_READ_BUFFER, old); gl.bindBuffer(gl.COPY_WRITE_BUFFER, b); if (used) gl.copyBufferSubData(gl.COPY_READ_BUFFER, gl.COPY_WRITE_BUFFER, 0, 0, used); gl.deleteBuffer(old); return b };
    // index buffers may not be mixed with other kinds, so they are copied through the same target
    const ni = () => { const b = gl.createBuffer(); const keep = new Uint8Array(this.used[1] * 4); gl.bindVertexArray(null); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, this.ib); if (keep.length) gl.getBufferSubData(gl.ELEMENT_ARRAY_BUFFER, 0, keep); gl.deleteBuffer(this.ib); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, b); gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, cap[1] * 4, gl.STATIC_DRAW); if (keep.length) gl.bufferSubData(gl.ELEMENT_ARRAY_BUFFER, 0, keep); return b };
    if (cap[0] !== this.cap[0]) this.vb = move(this.vb, this.used[0] * STRIDE, cap[0] * STRIDE, gl.ARRAY_BUFFER); if (cap[1] !== this.cap[1]) this.ib = ni(); this.cap = cap; this.bind() }
  /** Upload meshes: a list of [entity, Geo]. One the same size as its owner's last goes in the same place, so a part that moves many times takes no more memory. */
  add(list) {
    const size = m => [m.count, m.idx[0].length + m.idx[1].length + m.idx[2].length], fresh = []; let nv = 0, ni = 0;
    for (const x of list) { const s = this.slots.get(x[0]), [v, i] = size(x[1]); if (s && v && s[2] === v && s[3] === i) this.write([x], s[0], s[1], v, i); else { fresh.push(x); nv += v; ni += i } }
    if (!nv) return; this.grow(nv, ni); const [v0, i0] = this.used; this.write(fresh, v0, i0, nv, ni); let v = v0, i = i0; for (const [e, m] of fresh) { const [a, b] = size(m); this.slots.set(e, [v, i, a, b]); v += a; i += b } this.used = [v, i] }
  write(list, v0, i0, nv, ni) {
    const gl = this.g.gl;
    const buf = new ArrayBuffer(nv * STRIDE), F = new Float32Array(buf), B = new Int8Array(buf), U = new Uint8Array(buf), H = new Uint16Array(buf), I = new Uint32Array(buf), ix = new Uint32Array(ni); let v = 0, k = 0;
    for (const [e, m] of list) {
      const base = v0 + v; let far = 0; for (let i = 0; i < m.count; i++, v++) { const f = v * 11, b = v * STRIDE, h = v * 22 + 12; const x = m.pos[i * 3], y = m.pos[i * 3 + 1], z = m.pos[i * 3 + 2]; F[f] = x; F[f + 1] = y; F[f + 2] = z; far = Math.max(far, x * x + y * y + z * z); for (let c = 0; c < 3; c++) B[b + 12 + c] = Math.max(-127, Math.min(127, Math.round(m.nrm[i * 3 + c] * 127))); F[f + 4] = m.uv[i * 2]; F[f + 5] = m.uv[i * 2 + 1]; for (let c = 0; c < 4; c++) { H[h + c] = half(m.edge[i * 4 + c]); U[b + 32 + c] = m.info[i * 4 + c]; U[b + 36 + c] = Math.min(255, m.tint[i * 4 + c]) } I[f + 10] = e }
      const r = e * 4; this.ranges[r] = i0 + k; for (let l = 0; l < 3; l++) { const a = m.idx[l]; for (let i = 0; i < a.length; i++) ix[k++] = a[i] + base; this.ranges[r + 1 + l] = i0 + k - this.ranges[r] } this.radius[e] = Math.sqrt(far)
    }
    gl.bindVertexArray(null); gl.bindBuffer(gl.ARRAY_BUFFER, this.vb); gl.bufferSubData(gl.ARRAY_BUFFER, v0 * STRIDE, new Uint8Array(buf)); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, this.ib); gl.bufferSubData(gl.ELEMENT_ARRAY_BUFFER, i0 * 4, ix) }
  upload(src, len) { const gl = this.g.gl, w = PER_ROW * TEXELS; if (src) this.data.set(len ? src.subarray(0, len) : src); this.live = Math.floor((len || this.data.length) / (TEXELS * 4)); const rows = Math.min(this.rows, Math.ceil(this.live / PER_ROW)); gl.bindTexture(gl.TEXTURE_2D, this.tex.t); gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false); gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, w, rows, gl.RGBA, gl.FLOAT, this.data, 0) }
  put(e, q, p, seen = 1, more) { const o = e * TEXELS * 4, d = this.data; d[o] = q[0]; d[o + 1] = q[1]; d[o + 2] = q[2]; d[o + 3] = q[3]; d[o + 4] = p[0]; d[o + 5] = p[1]; d[o + 6] = p[2]; d[o + 7] = seen; if (more) for (const k in more) d[o + +k] = more[k] }
  /** Draw what `keep(x, y, z, r)` lets through: it gives back how many detail levels to use, or -1 for none. */
  draw(keep, from = 0, to = this.live) {
    const gl = this.g.gl, d = this.data, R = this.ranges, C = this.counts, O = this.offs; let n = 0, end = -1, tris = 0; for (let e = from; e < to; e++) { const o = e * TEXELS * 4; if (d[o + 7] < .5 || !R[e * 4 + 3]) continue; const l = keep(d[o + 4], d[o + 5], d[o + 6], this.radius[e]); if (l < 0) continue; const c = R[e * 4 + 1 + l], s = R[e * 4]; if (!c) continue; tris += c; if (s === end) C[n - 1] += c; else { C[n] = c; O[n] = s * 4; n++ } end = s + c }
    if (!n) return; gl.bindVertexArray(this.vao); if (this.g.multi) { this.g.multi.multiDrawElementsWEBGL(gl.TRIANGLES, C, 0, gl.UNSIGNED_INT, O, 0, n); this.g.draws++ } else { for (let i = 0; i < n; i++) gl.drawElements(gl.TRIANGLES, C[i], gl.UNSIGNED_INT, O[i]); this.g.draws += n } this.g.tris += tris / 3 }
  /** Draw one model at `count` places; owners must follow each other from `e`. */
  many(e, count, lod = 2) { const gl = this.g.gl, r = e * 4, c = this.ranges[r + 1 + lod]; if (!c || !count) return; gl.bindVertexArray(this.vao); gl.drawElementsInstanced(gl.TRIANGLES, c, gl.UNSIGNED_INT, this.ranges[r] * 4, count); this.g.draws++; this.g.tris += c / 3 * count }
}

// ---- matrices, stored by column ----
export const mat = {
  mul(a, b) { const o = new Float32Array(16); for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++) o[c * 4 + r] = a[r] * b[c * 4] + a[4 + r] * b[c * 4 + 1] + a[8 + r] * b[c * 4 + 2] + a[12 + r] * b[c * 4 + 3]; return o },
  persp(fov, asp, n, f) { const t = 1 / Math.tan(fov / 2); return new Float32Array([t / asp, 0, 0, 0, 0, t, 0, 0, 0, 0, (f + n) / (n - f), -1, 0, 0, 2 * f * n / (n - f), 0]) },
  ortho(w, h, n, f) { return new Float32Array([1 / w, 0, 0, 0, 0, 1 / h, 0, 0, 0, 0, -2 / (f - n), 0, 0, 0, -(f + n) / (f - n), 1]) },
  view(e, f, u) { const l = Math.hypot(...f), z = f.map(x => -x / l); let x = [u[1] * z[2] - u[2] * z[1], u[2] * z[0] - u[0] * z[2], u[0] * z[1] - u[1] * z[0]]; const k = Math.hypot(...x); x = x.map(a => a / k); const y = [z[1] * x[2] - z[2] * x[1], z[2] * x[0] - z[0] * x[2], z[0] * x[1] - z[1] * x[0]], d = a => -(a[0] * e[0] + a[1] * e[1] + a[2] * e[2]); return new Float32Array([x[0], y[0], z[0], 0, x[1], y[1], z[1], 0, x[2], y[2], z[2], 0, d(x), d(y), d(z), 1]) },
  inv(m) { const o = new Float32Array(16), a = m; const s0 = a[0] * a[5] - a[4] * a[1], s1 = a[0] * a[6] - a[4] * a[2], s2 = a[0] * a[7] - a[4] * a[3], s3 = a[1] * a[6] - a[5] * a[2], s4 = a[1] * a[7] - a[5] * a[3], s5 = a[2] * a[7] - a[6] * a[3], c5 = a[10] * a[15] - a[14] * a[11], c4 = a[9] * a[15] - a[13] * a[11], c3 = a[9] * a[14] - a[13] * a[10], c2 = a[8] * a[15] - a[12] * a[11], c1 = a[8] * a[14] - a[12] * a[10], c0 = a[8] * a[13] - a[12] * a[9], i = 1 / (s0 * c5 - s1 * c4 + s2 * c3 + s3 * c2 - s4 * c1 + s5 * c0);
    o[0] = (a[5] * c5 - a[6] * c4 + a[7] * c3) * i; o[1] = (-a[1] * c5 + a[2] * c4 - a[3] * c3) * i; o[2] = (a[13] * s5 - a[14] * s4 + a[15] * s3) * i; o[3] = (-a[9] * s5 + a[10] * s4 - a[11] * s3) * i; o[4] = (-a[4] * c5 + a[6] * c2 - a[7] * c1) * i; o[5] = (a[0] * c5 - a[2] * c2 + a[3] * c1) * i; o[6] = (-a[12] * s5 + a[14] * s2 - a[15] * s1) * i; o[7] = (a[8] * s5 - a[10] * s2 + a[11] * s1) * i; o[8] = (a[4] * c4 - a[5] * c2 + a[7] * c0) * i; o[9] = (-a[0] * c4 + a[1] * c2 - a[3] * c0) * i; o[10] = (a[12] * s4 - a[13] * s2 + a[15] * s0) * i; o[11] = (-a[8] * s4 + a[9] * s2 - a[11] * s0) * i; o[12] = (-a[4] * c3 + a[5] * c1 - a[6] * c0) * i; o[13] = (a[0] * c3 - a[1] * c1 + a[2] * c0) * i; o[14] = (-a[12] * s3 + a[13] * s1 - a[14] * s0) * i; o[15] = (a[8] * s3 - a[9] * s1 + a[10] * s0) * i; return o },
  at(m, p) { const w = m[3] * p[0] + m[7] * p[1] + m[11] * p[2] + m[15]; return [(m[0] * p[0] + m[4] * p[1] + m[8] * p[2] + m[12]) / w, (m[1] * p[0] + m[5] * p[1] + m[9] * p[2] + m[13]) / w, (m[2] * p[0] + m[6] * p[1] + m[10] * p[2] + m[14]) / w, w] },
};
/** Six planes of a view, as a test for spheres. */
export function planes(m) { const P = []; for (const [i, s] of [[0, 1], [0, -1], [1, 1], [1, -1], [2, 1], [2, -1]]) { const p = [0, 1, 2, 3].map(c => m[c * 4 + 3] + s * m[c * 4 + i]), l = Math.hypot(p[0], p[1], p[2]); P.push(p.map(x => x / l)) } return (x, y, z, r) => { for (const p of P) if (p[0] * x + p[1] * y + p[2] * z + p[3] < -r) return false; return true } }
