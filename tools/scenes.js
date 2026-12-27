// Set-ups for pictures and browser tests. Loaded into the page by tools/shot.mjs.
globalThis.T = {
  pos(k) { const e = new Float32Array(SW.X.memory.buffer, SW.X.ents_ptr(), SW.X.ents_len()); return [e[k * 56], e[k * 56 + 1], e[k * 56 + 2]] },
  seam(i) { return this.pos(i * 2) }, part(n, k = 0) { const j = SW.ship.joints.length * 2, a = SW.ship.parts.map((p, i) => p.name === n ? i : -1).filter(i => i >= 0); return this.pos(j + a[k]) },
  /** Look at a point from a spot beside it. */
  look(p, d) { SW.X.debug_view(p[0] + d[0], p[1] + d[1], p[2] + d[2], ...p) },
  run(n, dt = 1 / 30) { for (let i = 0; i < n; i++) { SW.X.tick(dt, 0); } },
  play(n, dt = 1 / 30) { if (!SW.E.vp) SW.go(.02, 0); const e = SW.E, f = e.frame; e.frame = () => { }; const c = e.card; e.card = () => { }; for (let i = 0; i < n; i++) SW.go(dt, performance.now()); e.frame = f; e.card = c },
  key(k, d = 1) { SW.X.key(k, d) } };
T.state = () => { const x = SW.X; x.tick(.017, 0); return JSON.parse(new TextDecoder().decode(new Uint8Array(x.memory.buffer, x.json_ptr(), x.json_len()))) };
/** Move to a spot `r` metres from a point from which `ok(state)` holds. */
T.find = (P, r, ok, up = 0) => { for (let i = 0; i < 260; i++) { const y = 1 - 2 * (i + .5) / 260, a = i * 2.39996, s = Math.sqrt(1 - y * y), d = [Math.cos(a) * s * r, (y + up) * r, Math.sin(a) * s * r]; T.look(P, d); if (ok(T.state())) return d } console.error('no clear view'); return null };
T.shoot = (n = 1) => { for (let i = 0; i < n; i++) { T.key(7); T.play(1); T.key(7, 0); if (i < n - 1) T.play(24) } };
/** Where a part really is, by name. (`T.pos` reads the first texel, which holds the rotation, so it is only good near the middle of the yard.) */
T.at = (n, k = 0) => { const a = SW.ship.parts.map((p, i) => p.name === n ? i : -1).filter(i => i >= 0), o = (SW.ship.joints.length * 2 + a[k]) * 56 + 4; return [...new Float32Array(SW.X.memory.buffer, SW.X.ents_ptr(), SW.X.ents_len()).slice(o, o + 3)] };
/** Where a seam really is. */
T.seamAt = k => { const o = k * 2 * 56 + 4; return [...new Float32Array(SW.X.memory.buffer, SW.X.ents_ptr(), SW.X.ents_len()).slice(o, o + 3)] };
/** Shoot every seam of the parts called `n` within `r` metres of a point, from wherever each can be seen. */
T.free = (n, P, r, up = 0) => { for (let k = 0; k < SW.ship.joints.length; k++) { const Q = T.seamAt(k); if (Math.hypot(...Q.map((x, i) => x - P[i])) > r) continue; if (T.find(Q, 2.2, s => s.aim && s.aim.kind === 'seam' && s.aim.name.includes(n), up)) { T.shoot(); T.play(12) } } };
