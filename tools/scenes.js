// Set-ups for pictures and browser tests. Loaded into the page by tools/shot.mjs.
globalThis.T = {
  pos(k) { const e = new Float32Array(SW.X.memory.buffer, SW.X.ents_ptr(), SW.X.ents_len()); return [e[k * 40], e[k * 40 + 1], e[k * 40 + 2]] },
  seam(i) { return this.pos(i * 2) }, part(n, k = 0) { const j = SW.ship.joints.length * 2, a = SW.ship.parts.map((p, i) => p.name === n ? i : -1).filter(i => i >= 0); return this.pos(j + a[k]) },
  /** Look at a point from a spot beside it. */
  look(p, d) { SW.X.debug_view(p[0] + d[0], p[1] + d[1], p[2] + d[2], ...p) },
  run(n, dt = 1 / 30) { for (let i = 0; i < n; i++) { SW.X.tick(dt, 0); } },
  play(n, dt = 1 / 30) { if (!SW.E.vp) SW.go(.02, 0); const e = SW.E, f = e.frame; e.frame = () => { }; const c = e.card; e.card = () => { }; for (let i = 0; i < n; i++) SW.go(dt, performance.now()); e.frame = f; e.card = c },
  key(k, d = 1) { SW.X.key(k, d) } };
