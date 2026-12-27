// Runs the real engine in headless Chromium. Called by tools/audio-check.py; prints one JSON object.
//   node tools/audio-check.mjs scene.wav [scene|rules]
import { createServer } from 'node:http';
import { readFileSync, readdirSync, writeFileSync, existsSync } from 'node:fs';
import { createRequire } from 'node:module';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
const root = join(dirname(fileURLToPath(import.meta.url)), '..'), [, , wav, part = 'all'] = process.argv;
const require = createRequire(import.meta.url);
const { chromium } = require(existsSync('/opt/node22/lib/node_modules/playwright') ? '/opt/node22/lib/node_modules/playwright' : 'playwright');

const names = new Set(['shot']);
for (const f of readdirSync(join(root, 'src')).filter(f => f.endsWith('.rs')))
  for (const line of readFileSync(join(root, 'src', f), 'utf8').split('\n'))
    for (const m of line.matchAll(/\b(?:emit|emit_k|beep|beep_at_eye)\(([^;]*)/g)) for (const q of m[1].split(/,/)[0].matchAll(/"([a-z_]+)"/g)) names.add(q[1]);

const srv = createServer((q, r) => {
  if (q.method === 'POST') { const b = []; q.on('data', d => b.push(d)).on('end', () => { writeFileSync(wav, Buffer.concat(b)); r.end(); }); return; }
  const f = q.url === '/' ? null : join(root, 'web', q.url.slice(1));
  if (!f) { r.setHeader('content-type', 'text/html'); return r.end('<button id=b>start</button>'); }
  try { r.setHeader('content-type', f.endsWith('.js') ? 'text/javascript' : 'application/octet-stream'); r.end(readFileSync(f)); } catch { r.statusCode = 404; r.end(); }
}).listen(0);
const url = `http://127.0.0.1:${srv.address().port}/`;
const errors = [], said = {};
const out = new Proxy(said, { set(o, k, v) { o[k] = v; if (process.env.LOUD) console.error(k, Math.round(performance.now())); return true; } });   // LOUD=1 shows progress
// a browser each: two pages in one browser can stall, because only one is in front
const open = async () => { const p = await (await chromium.launch()).newPage(); p.setDefaultTimeout(60000); p.on('pageerror', e => errors.push(String(e))); p.on('console', m => m.type() === 'error' && !/404/.test(m.text()) && errors.push(m.text())); await p.goto(url); return p; };

async function scene(tries = 3) {
  const page = await open();
  out.scene = await page.evaluate(async () => {
    const { Sound } = await import('/src/audio.js');
    const SEC = 60, HZ = 30, SR = 48000, ctx = new OfflineAudioContext(2, SEC * SR, SR);
    let seed = 7; const random = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
    const S = new Sound(n => fetch('/audio/' + n).then(r => { if (!r.ok) throw 0; return r.arrayBuffer(); }), { context: ctx, random });
    S.mode('play'); await S.unlock(); await S.ready;
    const at = [], ev = (t, ...a) => at.push([t, () => S.event(...a)]);
    const bays = [[-30, 0, -20], [0, 0, -40], [30, 0, -20]];
    // vacuum: fly, fire the cutter singly and held down, part seams, split a plate, catch it
    const shots = []; for (const t of [10, 11.2, 12.1, 13, 14, 15, 16.6, 20, 21.8, 24.5]) shots.push([t, 0]); for (let t = 17.5; t < 19.7; t += .28) shots.push([t, 0]);
    for (const q of shots) { q[1] = { 15: 2, 20: 7, 24.5: 1 }[q[0]] || 0; ev(q[0], 'shot', [.2, -.2, -.5], q[1], 0); }
    ev(15, 'cut', [.4, .3, -5], 1, 1); for (let i = 0; i < 7; i++) ev(20, 'cut', [i * .7 - 2, .5, -5], 1, i % 5);
    ev(3, 'push', [0, 0, 0], 1); ev(5, 'bump', [0, 0, -1], 2.2, 0);
    ev(15, 'cut', [1, 0, -5], 1, 0); ev(24.5, 'slice', [0, 1, -6], 420, 0);
    ev(16, 'clank', [3, 0, -9], 30, 1); ev(21, 'clank', [-3, 1, -8], 70, 4); ev(25.6, 'clank', [2, 2, -10], 110, 0); ev(26.5, 'grab', [0, 1, -6], 900, 0); ev(28, 'tether', [0, 1, -6], 1);
    // inside, under pressure
    ev(30, 'door', [2, 0, -3], 1); ev(32, 'valve', [1, 0, -2], 1); ev(33.5, 'clank', [2, -1, -3], 12, 9); ev(34.2, 'clank', [2, -1, -3], 45, 7); ev(35, 'breaker', [-1, 0, -2], 1);
    // it goes wrong
    ev(37, 'leak', [3, 0, -4], .8); ev(38, 'spark', [2, 0, -4], 1); ev(39, 'ignite', [4, 0, -6], 1);
    for (let t = 39.5; t < 45; t += .5) ev(t, 'alarm', [4, 0, -6], .8);
    ev(43, 'boom', [6, 0, -12], 1); ev(43.05, 'hurt', [0, 0, 0], 1); ev(43.4, 'burst', [3, 0, -4], .9); ev(44, 'clank', [4, 2, -9], 90, 1); ev(44.6, 'clank', [-4, 2, -9], 60, 0);
    // delivery
    ev(48, 'intake', bays[0], 1800, 0); ev(48.05, 'pay', [0, 0, 0], 1); ev(50, 'intake', bays[1], 300, 1); ev(50.05, 'pay', [0, 0, 0], 1); ev(50.6, 'order', [0, 0, 0], 1); ev(53, 'intake', bays[2], 120, 2); ev(53.05, 'pay', [0, 0, 0], 1);
    const inn = (t, a, b) => t >= a && t < b;
    let next = 0; at.sort((a, b) => a[0] - b[0]);
    const step = t => {
      while (next < at.length && at[next][0] <= t) at[next++][1]();
      const last = shots.reduce((a, q) => q[0] <= t && q[0] > a ? q[0] : a, -9), indoor = inn(t, 29, 43.3), bad = inn(t, 37, 47);
      S.frame({ eye: [0, 0, 0], fwd: [0, 0, -1], up: [0, 1, 0], atmos: indoor ? 1 : 0, room: indoor ? 90 : 0, air: 1 - t / 90, airSecs: 200, suit: t > 43 ? 62 : 95, hurt: inn(t, 43, 45) ? 1 - (t - 43) / 2 : 0,
        reload: Math.min(1, (t - last) / .28), heat: inn(t, 17.5, 21) ? .7 : .1, thrust: inn(t, 1, 4) || inn(t, 7, 9) || inn(t, 45, 49) ? [0, .1, .8] : [0, 0, 0], brake: inn(t, 9, 10), grab: inn(t, 26.5, 29) ? .5 : 0, tethers: inn(t, 28, 48) ? 1 : 0,
        core: 0, emberPos: null, coils: [], fires: inn(t, 39.4, 47) ? [[4, 0, -6]] : [], leaks: inn(t, 37, 43.3) ? [[3, 0, -4, .7]] : [], bays: bays.map((pos, i) => ({ pos, busy: inn(t, [48, 50, 53][i], [51, 53, 56][i]) ? 1 : 0 })), creak: inn(t, 26.5, 28) ? .5 : 0,
        danger: bad ? .8 : 0, busy: inn(t, 11, 36) || inn(t, 46, 54) ? .8 : 0 }, 1 / HZ);
    };
    step(0);
    let beat = performance.now();
    const stop = i => { if (i < SEC * HZ) ctx.suspend(i / HZ).then(() => { step(i / HZ); beat = performance.now(); stop(i + 1); ctx.resume(); }); };
    stop(1);
    // under load Chromium's offline renderer now and then loses a resume() for good: notice it, and let the caller start again
    let dog; const stuck = new Promise(r => { dog = setInterval(() => { if (performance.now() - beat > 4000 && ctx.currentTime < SEC - 2 / HZ) r(null); }, 500); });
    const b = await Promise.race([ctx.startRendering(), stuck]); clearInterval(dog); if (!b) return null;
    const L = b.getChannelData(0), R = b.getChannelData(1);
    const h = new ArrayBuffer(44 + L.length * 8), d = new DataView(h), str = (o, s) => [...s].forEach((c, i) => d.setUint8(o + i, c.charCodeAt(0)));
    str(0, 'RIFF'); d.setUint32(4, 36 + L.length * 8, true); str(8, 'WAVEfmt '); d.setUint32(16, 16, true); d.setUint16(20, 3, true); d.setUint16(22, 2, true); d.setUint32(24, SR, true); d.setUint32(28, SR * 8, true); d.setUint16(32, 8, true); d.setUint16(34, 32, true); str(36, 'data'); d.setUint32(40, L.length * 8, true);
    const f = new Float32Array(h, 44); for (let i = 0; i < L.length; i++) { f[2 * i] = L[i]; f[2 * i + 1] = R[i]; }
    await fetch('/wav', { method: 'POST', body: h });
    return { peakVoices: S.stats().peakVoices, missing: S.stats().missing, layers: S.musicLog };
  });
  await page.context().browser().close();
  if (!out.scene && tries > 1) return scene(tries - 1);
}

async function rules() {
  const page = await open();
  await page.evaluate(() => {
    window.made = 0; const A = AudioContext; window.AudioContext = class extends A { constructor(o) { super(o); window.made++; } };
    // write down when every gain change on a music stem is due
    window.changes = [];
    for (const m of ['setValueAtTime', 'linearRampToValueAtTime', 'setTargetAtTime']) { const f = AudioParam.prototype[m]; AudioParam.prototype[m] = function (v, t, x) { window.changes.push([this, m, v, t]); return f.call(this, v, t, x); }; }
  });
  out.locked = await page.evaluate(async () => {
    const { Sound, EVENTS } = await import('/src/audio.js'); window.EVENTS = EVENTS;
    window.load = n => fetch('/audio/' + n).then(r => { if (!r.ok) throw 0; return r.arrayBuffer(); });
    const S = window.S = new Sound(window.load); window.asked = 0; const l = S.load; S.load = n => { window.asked++; return l(n); };
    S.event('boom', [0, 0, -3], 1, 0); S.ui('click'); S.frame({}, .016); S.mode('play'); S.volumes({ master: .7 }); S.pause(false); await new Promise(r => setTimeout(r, 150));
    document.getElementById('b').onclick = () => { S.unlock(); S.unlock(); };
    return { contexts: window.made, loads: window.asked, state: S.stats().state };
  });
  await page.click('#b');
  await page.waitForFunction(() => window.S.ready, null, { polling: 100 }); await page.evaluate(() => window.S.ready);
  out.opened = await page.evaluate(() => ({ contexts: window.made, ...window.S.stats() }));

  // every event name makes at least one voice; 
  out.events = await page.evaluate(async names => {
    const silent = [], unknown = [], wait = ms => new Promise(r => setTimeout(r, ms));
    for (const n of names) {
      if (!EVENTS[n]) { unknown.push(n); continue; }
      for (const at of [0, 1]) for (let k = 0; k < (n === 'intake' ? 3 : /clank|bump|slice|grab/.test(n) ? 11 : n === 'cut' ? 5 : 1); k++) {
        S.frame({ eye: [0, 0, 0], atmos: at, room: at ? 80 : 0 }, .016);
        const before = S.voices.length; S.recent = {}; S.blow = null; S.voices.forEach(v => S.end(v, .001)); await wait(12); S.sweep(S.ctx.currentTime + 1);
        S.event(n, [1, 0, -4], n === 'clank' ? 40 : 1, k); if (!S.voices.some(v => !v.dying)) silent.push(`${n}/${k}/${at}`);
      }
    }
    return { names: names.length, unknown, silent };
  }, [...names]);

  out.takes = await page.evaluate(() => { let same = 0, last = {}; for (const b of Object.keys(S.banks)) for (let i = 0; i < 40; i++) { const n = S.pick(b); if (n === last[b] && S.banks[b].length > 1) same++; last[b] = n; } return { banks: Object.keys(S.banks).length, sameTwice: same }; });

  // 200 events in one second, with every loop running
  out.flood = await page.evaluate(async names => {
    let most = 0; S.peak = 0; const p = (i, r) => [Math.sin(i) * r, 0, -Math.cos(i) * r], t0 = performance.now();
    const s = { eye: [0, 0, 0], atmos: .8, room: 500, air: .1, airSecs: 9, suit: 20, reload: 0, heat: 1, thrust: [0, 0, 1], grab: 1, tethers: 5, core: 1, emberPos: [0, 0, -9], coils: [p(1, 5), p(2, 6)], fires: [1, 2, 3, 4, 5, 6].map(i => p(i, i + 3)), leaks: [1, 2, 3, 4].map(i => [...p(i, i + 2), .8]), bays: [1, 2, 3].map(i => ({ pos: p(i, 20), busy: 1 })), creak: 1, danger: 1, busy: 1, beats: [1, 2], walls: [0, 1], tones: [0, 3.3] };
    let sent = 0; while (sent < 200) { const due = Math.min(200, (performance.now() - t0) / 5); while (sent < due) { S.event(names[sent % names.length], p(sent * 1.7, 2 + sent % 25), 1 + sent % 90, sent % 11); sent++; } S.frame(s, .016); most = Math.max(most, S.stats().voices); await new Promise(r => setTimeout(r, 8)); }
    const dt = performance.now() - t0; let c = 0; const q0 = performance.now(); for (let i = 0; i < 200; i++) { S.frame(s, .016); c++; }
    return { ms: Math.round(dt), most, peak: S.stats().peakVoices, frameMs: +((performance.now() - q0) / c).toFixed(3) };
  }, [...names]);

  // held trigger for 6 s: every shot heard, never two takes the same in a row, a blade through 7 seams stays small
  out.cutter = await page.evaluate(async () => {
    const wait = ms => new Promise(r => setTimeout(r, ms)), p = [.2, -.2, -.5]; S.voices.slice().forEach(v => S.end(v, .001)); S.timers.length = 0; await wait(60);
    let heard = 0, same = 0, last = '', most = 0, ticks = 0; const play = S.play; S.play = function (b, o) { const v = play.call(S, b, o); if (b === 'shot' && v) { heard++; same += v.name === last; last = v.name; } if (b === 'reload' && v) ticks++; return v; };
    for (let i = 0; i < 21; i++) { S.event('shot', p, 0, 0); for (let k = 0; k < 14; k++) { S.frame({ eye: [0, 0, 0], reload: Math.min(1, k / 13), heat: .5 }, .02); most = Math.max(most, S.voices.filter(v => v.cat === 'cutter').length); await wait(20); } }
    const heldTicks = ticks, held = heard; for (let k = 0; k < 4; k++) { S.frame({ eye: [0, 0, 0], reload: 1 }, .02); await wait(20); }
    await wait(900); S.sweep(S.ctx.currentTime); S.voices.slice().forEach(v => S.end(v, .001)); await wait(60); S.sweep(S.ctx.currentTime); S.blow = null;
    S.event('shot', p, 7, 0); for (let i = 0; i < 7; i++) S.event('cut', [i, 0, -4], 1, i % 5); S.event('slice', [0, 0, -4], 400, 0);
    const at = S.voices.filter(v => v.name.startsWith('cut')).map(v => +(v.t0 - S.ctx.currentTime).toFixed(3)), n = S.voices.length; S.play = play;
    return { fired: 21, heard: held, same, mostAtOnce: most, heldTicks, ticks, blow: n, cutStarts: at };
  });

  out.junk = await page.evaluate(() => {
    let threw = []; const bad = [undefined, {}, { eye: null, reload: null, bays: [null, {}], fires: [[NaN, 0, 0], null], leaks: 3, thrust: [NaN, 0, 0], room: NaN, suit: undefined }, { reload: NaN, heat: 'x', coils: 'x', emberPos: [1], creak: 9 }];
    for (const b of bad) try { S.frame(b, NaN); S.frame(b); } catch (e) { threw.push(String(e)); }
    for (const a of [['nope'], ['clank'], ['clank', null, NaN, 99], ['boom', [NaN, 0, 0], undefined], ['vent', [0, 0, 0]]]) try { S.event(...a); S.ui('nope'); } catch (e) { threw.push(String(e)); }
    S.fear = 0; return threw;
  });

  // music: change danger and busy at odd moments for a while, then look at when gains moved
  out.music = await page.evaluate(async () => {
    window.changes.length = 0; S.fear = 0; const stems = new Map(), t0 = S.ctx.currentTime; let i = 0;
    const plan = [[0, 0], [0, 1], [1, 1], [0, 0], [1, 0], [0, 1]];
    while (S.ctx.currentTime - t0 < 24) { const [danger, busy] = plan[Math.floor((S.ctx.currentTime - t0) / 2.3) % 6]; S.frame({ eye: [0, 0, 0], danger, busy }, .02); for (const [n, x] of S.stems) stems.set(x.out.gain, n); i++; await new Promise(r => setTimeout(r, 20)); }
    const bar = S.man.bar, off = t => Math.abs((t - S.m0) / bar - Math.round((t - S.m0) / bar)) * bar;
    const starts = window.changes.filter(c => stems.has(c[0]) && c[1] === 'setValueAtTime'), other = window.changes.filter(c => stems.has(c[0]) && c[1] === 'setTargetAtTime').length;
    return { changes: starts.length, worstMs: +(Math.max(0, ...starts.map(c => off(c[3]))) * 1000).toFixed(4), offBar: other, log: S.musicLog.slice(-8) };
  });
  out.pause = await page.evaluate(async () => { S.pause(true); await new Promise(r => setTimeout(r, 700)); const g = [S.fx.gain.value, S.amb.gain.value, S.music.gain.value]; S.pause(false); await new Promise(r => setTimeout(r, 700)); return { paused: g.map(x => +x.toFixed(3)), after: +S.fx.gain.value.toFixed(3) }; });

  // a third of the files gone, and then all of them
  out.holes = await page.evaluate(async names => {
    const { Sound } = await import('/src/audio.js'), res = [];
    for (const cut of [3, 1]) { const S = new Sound(n => { if (n !== 'manifest.json' && [...n].reduce((a, c) => a + c.charCodeAt(0), 0) % cut === 0) return Promise.reject(new Error('gone')); return window.load(n); }); await S.unlock(); await S.ready; S.mode('play'); let n = 0; for (const e of names) { S.event(e, [0, 0, -4], 20, 0); S.frame({ eye: [0, 0, 0], reload: 0 }, .016); n = Math.max(n, S.voices.length); } res.push({ missing: S.missing.size, voices: n }); S.ctx.close(); }
    const S = new Sound(() => Promise.reject(new Error('no manifest'))); await S.unlock(); await S.ready; S.event('boom', [0, 0, 0], 1, 0); S.frame({}, .016); S.ctx.close(); return res;
  }, [...names]);

  // the limiter leaves quiet sound alone, and the ceiling holds against anything
  out.limiter = await page.evaluate(async () => {
    const { Sound } = await import('/src/audio.js'), db = x => +(20 * Math.log10(x)).toFixed(2), r = {};
    for (const [n, a] of [['quiet', .02], ['huge', 8]]) { const c = new OfflineAudioContext(1, 48000, 48000), S = new Sound(() => Promise.reject(0), { context: c }); await S.unlock(); S.volumes({ master: 1 }); S.comp && 0; const o = c.createOscillator(), g = c.createGain(); g.gain.value = a; o.frequency.value = 997; o.connect(g).connect(S.comp); o.start(); const d = (await c.startRendering()).getChannelData(0).subarray(24000); r[n] = n === 'quiet' ? db(Math.max(...d) / a) : db(Math.max(...d)); }
    return r;
  });
  await page.context().browser().close();
}
await Promise.all([part !== 'rules' && scene(), part !== 'scene' && rules()]);
srv.closeAllConnections(); srv.close();
out.errors = errors;
console.log(JSON.stringify(said));
process.exit(0);
