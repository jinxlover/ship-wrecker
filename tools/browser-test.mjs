// Tests of the built page in headless Chromium.
//   node tools/browser-test.mjs            everything, a few jobs at a time
//   node tools/browser-test.mjs flow|zip|presets|ship0..ship5 [--keep]     one job (--keep saves pictures to docs/shots/after)
import { createRequire } from 'node:module'; import { dirname, join } from 'node:path'; import { fileURLToPath } from 'node:url';
import { spawn, execFileSync } from 'node:child_process'; import { mkdtempSync, mkdirSync, rmSync, readFileSync } from 'node:fs'; import { tmpdir } from 'node:os';
const me = fileURLToPath(import.meta.url), root = join(dirname(me), '..'), [job, ...rest] = process.argv.slice(2).filter(a => a !== '--keep'), keep = process.argv.includes('--keep');
const JOBS = ['flow', 'zip', 'presets', 'ship0', 'ship1', 'ship2', 'ship3', 'ship4', 'ship5'];
if (!job) {
  const left = [...JOBS]; let bad = 0; const one = () => new Promise(done => { const j = left.shift(); if (!j) return done(); const t = Date.now(), c = spawn(process.execPath, [me, j, ...(keep ? ['--keep'] : [])]); let out = ''; c.stdout.on('data', d => out += d); c.stderr.on('data', d => out += d); c.on('close', k => { if (k) bad++; console.log(`${k ? 'FAIL' : 'ok  '} ${j} (${((Date.now() - t) / 1000).toFixed(0)} s)\n${out.trim().replace(/^/gm, '     ')}`); one().then(done) }) });
  await Promise.all([one(), one(), one()]); console.log(bad ? `${bad} failed` : 'All browser tests passed'); process.exit(bad ? 1 : 0);
}
const require = createRequire(import.meta.url); let pw; try { pw = require('playwright') } catch { pw = require('/opt/node22/lib/node_modules/playwright') }
const errors = [], check = (ok, what) => { if (!ok) { console.log('FAILED: ' + what); process.exitCode = 1 } else console.log(what) };
let dir = join(root, 'dist'), tmp = null; if (job === 'zip') { tmp = mkdtempSync(join(tmpdir(), 'sw-zip-')); execFileSync('unzip', ['-q', join(root, 'dist/ship-wrecker-itch.zip'), '-d', tmp]); dir = tmp }
const b = await pw.chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist', '--autoplay-policy=user-gesture-required'] });
const cx = await b.newContext({ viewport: { width: 1280, height: 720 } }), p = await cx.newPage(); p.setDefaultTimeout(90000);
p.on('console', m => { if (m.type() === 'error' || m.type() === 'warning' && !/GPU stall|swiftshader|software/i.test(m.text())) errors.push(m.type() + ': ' + m.text().slice(0, 300)) }); p.on('pageerror', e => errors.push('page error: ' + e.message)); p.on('requestfailed', r => errors.push('missing file: ' + r.url().split('/').pop()));
const ready = async () => { await p.waitForFunction(() => (globalThis.SW?.ship && document.getElementById('load').classList.contains('off')) || !document.getElementById('bad').classList.contains('hide')); const m = await p.textContent('#badmsg'); if (m) throw new Error('page said: ' + m); await p.addScriptTag({ path: join(root, 'tools/scenes.js') }) };
const open = async q => { await p.goto(`file://${dir}/index.html?test&nodyn&${q}`); await ready() };
const seen = s => p.evaluate(s => { const e = document.querySelector(s); return !!e && getComputedStyle(e).display !== 'none' && e.getClientRects().length > 0 }, s);

if (job === 'flow' || job === 'zip') {
  // an old save: 900 marks, first upgrade once, the tug at 60%
  await p.goto(`file://${dir}/style.css`); await p.evaluate(() => { localStorage.clear(); localStorage.setItem('lw-qual', '0.25'); localStorage.setItem('lw-save', '900,1,0,0,0,0,0,60,0,0,0,0') }); await open('q=0');
  const s0 = await p.evaluate(() => ({ m: SW.S.money, u: SW.S.up, b: SW.S.best, open: [...document.querySelectorAll('#berths [data-i]')].map(b => !b.disabled), snd: !!SW.snd.ctx }));
  check(s0.m === 900 && s0.u[0] === 1 && s0.b[0] === 60, 'old save loads'); check(s0.open.join() === 'true,true,false,false,false,false', 'ships unlock in order'); check(!s0.snd, 'no sound before a click');
  await p.click('#shopb'); await p.click('#ups [data-u="1"]'); const s1 = await p.evaluate(() => SW.S.money); check(s1 < 900, `bought an upgrade, ${s1} marks left`); await p.click('#shopx');
  await p.click('#berths [data-i="0"]'); await p.waitForFunction(() => SW.S.ship === 0 && !SW.hold); await p.click('#go'); await p.waitForFunction(() => SW.S.phase === 1 && !SW.hold); check(await seen('#hud'), 'shift starts'); check(await p.evaluate(() => SW.snd.ctx?.state === 'running'), 'sound runs after a click');
  await p.keyboard.down('KeyW'); await p.waitForFunction(() => SW.S.speed > .5); await p.keyboard.up('KeyW'); check(true, 'W flies');
  // aim at a clamp, then shoot it with a real click
  await p.evaluate(() => { SW.go(.02, performance.now()); let k = 0; while (!T.find(T.seam(k), 3, s => s.aim?.kind === 'seam' && s.blade.seams > 0 && s.aimAt[3] < 5)) k++; globalThis.was = SW.S.shot }); await p.mouse.move(640, 360); await p.mouse.down(); await p.waitForFunction(() => SW.S.shot > was); await p.mouse.up(); check(true, 'a click fires the cutter');
  // free a crate, then tether it to its bay with F twice
  await p.evaluate(() => { SW.ship.joints.forEach((j, i) => SW.X.debug_cut(i)); globalThis.i = SW.ship.parts.findIndex(p => p.bay === 0 && p.name === 'Side plate'); const P = T.pos(SW.ship.joints.length * 2 + i); T.find(P, 4, s => s.aim?.name === 'Side plate' && s.aim.loose) });
  await p.keyboard.press('KeyF', { delay: 400 }); await p.waitForFunction(() => SW.S.pending); await p.evaluate(() => { const B = SW.ship.bays[0], P = B.slice(0, 3); T.look(P, [B[3] * 14, 1, B[5] * 14 + 1]) }); await p.waitForFunction(() => SW.S.aim?.kind === 'bay'); await p.keyboard.press('KeyF', { delay: 400 }); await p.waitForFunction(() => SW.S.tethers[0] > 0); check(true, 'F tethers a piece to a bay');
  await p.evaluate(() => { for (let i = 0; i < 40 && !SW.S.paid; i++) T.play(30) }); const paid = await p.evaluate(() => SW.S.paid); check(paid > 0, `the bay pays ${paid}`);
  await p.keyboard.press('Escape'); await p.waitForTimeout(300); if (!await seen('#pause')) { await p.evaluate(() => document.exitPointerLock()); await p.waitForFunction(() => getComputedStyle(document.getElementById('pause')).display !== 'none') } check(true, 'pause opens');
  await p.click('#endshift'); await p.waitForFunction(() => SW.S.phase === 2 && document.querySelector('#donecard button')); check((await p.textContent('#donecard')).includes('Score'), 'pay slip shows'); await p.click('#donecard button'); await p.waitForFunction(() => SW.S.phase === 0 && !SW.hold);
  const s2 = await p.evaluate(() => ({ m: SW.S.money, save: localStorage.getItem('lw-save'), sc: SW.S.scores[0] })); check(s2.sc > 0, `scored ${s2.sc}`); check(s2.m > s1, `marks went from ${s1} to ${s2.m}`); check(s2.save.split(',').length === 12, 'save keeps its 12 numbers'); await p.reload(); await ready(); check(await p.evaluate(() => SW.S.money) === s2.m, 'marks are still there after a reload'); check(await p.evaluate(() => SW.S.scores[0]) === s2.sc, 'the best score survives a reload');
  const size = []; for (const v of ['0', '1', '2', '3']) { await p.click('#opt'); await p.selectOption('#s-ui', v); await p.click('#resume'); size.push((await p.locator('#berths').boundingBox()).width) } check(size.every((w, i) => !i || w > size[i - 1]), `four UI sizes: ${size.map(Math.round).join(', ')} px`); await p.reload(); await ready(); check(await p.evaluate(() => SW.cfg.ui) === 3, 'the UI size is remembered');
} else if (job === 'presets') {
  for (const ship of [4, 5]) { await open('mute&frozen&q=0&ship=' + ship); for (const q of [0, 1, 2, 3]) { const r = await p.evaluate(q => { SW.hold = true; SW.setting('gfx', q); SW.go(.05, 1000); const n = q ? 4 : 12, t = []; for (let i = 0; i < n; i++) { SW.go(.05, 1050 + i * 50); t.push(SW.perf.tris) } return { ...SW.perf, tris: t.reduce((a, b) => a + b) / n, most: Math.max(...t), err: SW.E.g.gl.getError() } }, q); check(!r.err && r.draws > 0 && r.tris < [1.2e6, 1.8e6, 2.5e6, 3e6][q], `ship${ship} ${['Low', 'Medium', 'High', 'Ultra'][q]}: ${r.draws} draws, ${(r.tris / 1e6).toFixed(2)}M triangles a frame on average (most ${(r.most / 1e6).toFixed(2)}M), ${r.textureMB} MB textures`); } }
} else {
  const n = +job.slice(4), VIEW = [[[-9, 3, 9, 0, 0, 0], [0, .3, 3.4, 0, -.2, -4]], [[-16, 6, 16, 0, 0, 0], [0, .3, 3.6, 0, 0, -3]], [[-20, 8, 18, 0, 0, 0], [0, .2, -13.8, 0, -.2, -17]], [[-22, 8, 22, 0, 0, 0], [0, .4, -2.8, 0, -.2, -8]], [[-24, 10, 28, 0, 0, 0], [0, .6, 14.5, 0, -1.4, 8]], [[-15, 8, -22, 0, 0, 0], [4.4, .2, 2.6, 4.8, -.4, -4]]][n], shots = join(root, 'docs/shots/after');
  await p.addInitScript(() => { if (!localStorage.getItem('lw-save')) localStorage.setItem('lw-save', '0,0,0,0,0,0,0,95,95,95,95,0'); if (!localStorage.getItem('lw-ext')) localStorage.setItem('lw-ext', '1,0,0,0,0,0,0,0,0,0,0,0,0,0,63') }); await open(`mute&frozen&q=2&ship=${n}`); if (keep) mkdirSync(shots, { recursive: true });
  const snap = async (name, min = 60) => { const j = await p.screenshot({ type: 'jpeg', quality: 86, ...(keep ? { path: join(shots, `ship${n + 1}-${name}.jpg`) } : {}) }); check(j.length > min * 1024, `${name} picture has detail (${j.length >> 10} KB)`) };
  await p.evaluate(() => { SW.hold = true; document.getElementById('load').style.display = 'none'; SW.go(.05, 1000); SW.go(.05, 1050) }); await snap('menu'); await p.evaluate(async i => { await SW.begin(i); SW.hold = true }, n);
  for (const [w, h] of [[1280, 720], [1920, 1080]]) { await p.setViewportSize({ width: w, height: h }); for (const [k, v] of VIEW.entries()) { await p.evaluate(v => { SW.X.debug_view(...v); SW.go(.05, performance.now()); SW.X.debug_view(...v); SW.go(.05, performance.now()) }, v); await snap(`${k ? 'inside' : 'outside'}-${h}`) }
    const over = await p.evaluate(() => { const w = innerWidth, h = innerHeight, C = [w * .3, h * .2, w * .7, h * .8]; return ['tl', 'stat', 'top', 'keys', 'aim'].filter(i => { const r = document.getElementById(i)?.getBoundingClientRect(); return r && r.width && r.right > C[0] && r.left < C[2] && r.bottom > C[1] && r.top < C[3] }) }); check(!over.length, `nothing over the middle of the view at ${h}` + (over.length ? ': ' + over : '')) }
  const r = await p.evaluate(() => { for (let i = 0; i < 90; i++) SW.X.tick(1 / 60, 0); const t = performance.now(); for (let i = 0; i < 300; i++) SW.X.tick(1 / 60, 0); return { ...SW.perf, step: (performance.now() - t) / 300 } }); check(r.draws < 150 && r.tris < 3e6 && r.step < 4, `budget: ${JSON.stringify(r)}`);
  // the acid has to get all the way to the screen: loose beads, drips, the clock in the corner, and steel that looks eaten
  if (n === 5) {
    const r = await p.evaluate(() => {
      SW.X.start(5); T.play(2); const A = SW.S.acid, E = SW.E, kinds = () => { let c = 0; const f = E.card; E.card = function (k, ...a) { if (k === 9) c++; return f.call(this, k, ...a) }; SW.go(.05, performance.now()); E.card = f; return c };
      T.look([0, 0, -6], [0, 0, -9]); kinds(); const first = { beads: A.beads.length, legs: A.legs, weep: A.weep.length, next: A.next, drawn: kinds(), words: document.getElementById('tl').textContent };
      // open one dead leg from far off, and wait for it to land and bite
      const base = SW.ship.joints.length * 2, eaten = () => { const e = new Float32Array(SW.X.memory.buffer, SW.X.ents_ptr(), SW.X.ents_len()); return SW.ship.parts.filter((q, i) => e[(base + i) * 56 + 39] > .1).length }, was = eaten();
      let k = 0; SW.X.debug_view(0, 90, 0, 0, 0, 0); for (; k < SW.ship.joints.length && T.state().acid.legs === 14; k++) if (SW.ship.joints[k][1] === 4) SW.X.debug_cut(k);
      T.run(40); const loose = T.state().acid.beads.length; T.run(360); return { first, loose, was, eaten: eaten(), after: T.state().acid.legs };
    });
    const f = r.first; check(f.beads === 6 && f.legs === 14 && f.weep > 40 && f.next > 230 && f.next <= 240, `acid reaches the page: ${f.beads} beads, ${f.legs} dead legs, ${f.weep} wet joints, next in ${f.next} s`);
    check(f.drawn > f.beads, `${f.drawn} drops drawn`); check(/Dead legs 14. Next goes in [34]:..?, (over|under) the throat/.test(f.words), 'the corner says when the next seal goes'); check(r.loose > 6 && r.after === 13 && !r.was && r.eaten > 0, `opened joints let out acid (${r.loose} beads) and it eats ${r.eaten} parts`);
    // what the aim box says: a full pipe, the same pipe while its lever blows it clear, a full soda drum and a burst one
    const w = await p.evaluate(() => {
      const X = SW.X, says = () => { T.play(2); return document.getElementById('aim').innerText.replace(/\s+/g, ' ') }, J = SW.ship.joints.length * 2, pipe = [-3, 4.4, -5.5, -3, 2.75, -5.2]; X.start(5); T.play(2);
      X.debug_view(...pipe); const full = says(); X.debug_view(-2.6, 4.2, 1.2, -3, 2.8, 4.7); T.run(1); T.key(13); T.run(8); T.key(13, 0); X.debug_view(...pipe); const blowing = says();
      const e = new Float32Array(X.memory.buffer, X.ents_ptr(), X.ents_len()), k = (J + SW.ship.parts.findIndex(q => q.name === 'Soda drum')) * 56; T.find([e[k + 4], e[k + 5], e[k + 6]], 3, s => s.aim?.name === 'Soda drum'); const soda = says(); T.shoot(); T.play(30); const burst = says();
      return { full, blowing, soda, burst, aim: SW.S.aim?.name };
    });
    check(/Pull its blow lever first/i.test(w.full) && /blowing it clear/i.test(w.blowing) && !/blowing it clear/i.test(w.full), 'a pipe says pull the lever, then says wait');
    check(/dust kills acid/i.test(w.soda) && w.aim === 'Empty soda drum' && !/dust kills acid/i.test(w.burst), 'a full soda drum says shoot it, a burst one does not');
  }
}
check(!errors.length, errors.length ? errors.join('\n') : 'no console errors'); await b.close(); if (tmp) rmSync(tmp, { recursive: true, force: true });
