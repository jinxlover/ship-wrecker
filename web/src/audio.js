// The game's sound. Everything it plays was rendered by tools/audio; this file decides what, where and how loud.
//
// Two ways to be heard. Air: full range, placed in space, with the room's echo. Body: what comes through hull, boots and
// glove, dull and close, the only way in vacuum. `atmos` blends them, and only for sources that share the player's room.

const MATS = ['paint', 'steel', 'steel', 'paint', 'tank', 'rubber', 'paint', 'glass', 'rubber', 'wood', 'glass'];   // same order as Mat in src/ships
const MATRATE = [1, 1, .84, .9, 1.08, 1, 1.35, 1, 1.25, 1, 1.12];
const LIMIT = { impact: 10, tool: 8, cutter: 4, ship: 4, machine: 7, hazard: 9, alarm: 3, suit: 6, breath: 4, ui: 6, sting: 2 };
const MIX = { music: 1.35, effects: 1, ambience: 1.25, interface: .83 };
const TOTAL = 40, SOFT = 34, LOOPS = 20;      // everything that sounds, music included; past SOFT the quietest make way
const LAYERS = { calm: ['mus_calm_drone', 'mus_calm_bow', 'mus_calm_pulse'], work: ['mus_work_perc', 'mus_work_bass'], danger: ['mus_danger'], menu: ['mus_menu'] };
const FIRST = ['click', 'hover', 'deny', 'ui_open', 'ui_close', 'suit', 'shot', 'reload', 'thruster', 'breath', 'puff', 'cut', 'hit_steel', 'hit_paint', 'bump', 'grab', 'tether', 'ir_'];

/* Game event -> what to play. m is the event's size, k its material, seam kind or bay. Each entry returns [bank, options]
   or a list of them. touch: carried by something the player holds or stands on, so it stays close in vacuum. */
const hitLevel = m => m > 55 ? 'h' : m > 16 ? 'm' : 'l';
export const EVENTS = {
  clank: (e) => [`hit_${MATS[e.k] || 'steel'}_${hitLevel(e.m)}`, { rate: (MATRATE[e.k] || 1) * Math.min(1.15, Math.max(.8, 1.18 - .1 * Math.log10(1 + e.m))), gain: Math.min(1.3, .55 + e.m / 90), size: .5 + e.m / 60 }],
  // a tight part letting go: a stay is a struck wire, a cover a sheet that whips. The player is on the same frame, so it carries
  spring: (e) => e.k === 1 ? [['tether_off', { touch: .9, rate: .7, gain: 1.15, size: 1.5 }], ['hit_steel_h', { touch: .7, rate: 1.3, gain: .9, creak: 1 }]] : e.k === 2 ? [['groan', { size: 3, touch: .8, gain: 1, rate: .8 }], ['latch', { touch: .8, gain: 1.1, rate: .6 }]] : [['hit_paint_h', { touch: .8, rate: .8, gain: 1.2, size: 2 }], ['groan', { touch: .6, rate: 1.5, gain: .7 }]],
  bump: (e) => [[e.m > 3 ? 'bump_hard' : 'bump_soft', { touch: 1, gain: Math.min(1.3, .45 + e.m / 6) }],
    [`hit_${MATS[e.k] || 'steel'}_l`, { touch: 1, gain: Math.min(.9, e.m / 9), rate: .85 * (MATRATE[e.k] || 1) }]],
  shot: (e, S) => ['shot', { touch: 1, tone: 6500, gain: S.rapid() * (e.m > 0 ? Math.min(1.25, 1.1 + .03 * e.m) : .92), rate: e.m > 0 ? .95 : 1.03 }],
  // one blade can part many seams at once: three are heard, a few hundredths apart and each quieter; the rest are the same crash
  // the cutter closing on a seam: a small tick, higher for a short seam
  focus: (e) => ['hover', { ui: 1, gain: .3, rate: Math.max(.8, 1.7 - e.m * .7) }],
  weld: (e, S) => ['cut_weld', { touch: 1, tinks: 2, gain: .6, at: .012, rate: .92 + S.random() * .12 }],
  cut: (e, S) => { const n = S.nth(e.pos); return n > 2 ? [] : [e.k >= 4 ? 'latch' : e.k >= 2 ? 'cut_plug' : 'cut_weld', { touch: 1, tinks: [4, 2, 1][n], duck: n ? 0 : .25, gain: [1, .62, .42][n], at: n ? .03 * n + S.random() * .03 : .012, creak: !n }]; },
  slice: (e) => [e.m > 260 ? 'slice_h' : 'slice_l', { touch: 1, tinks: 6, at: .02, creak: 1, gain: Math.min(1.25, .7 + e.m / 1500), rate: MATRATE[e.k] || 1, duck: .35 }],
  grab: (e) => [['grab', { touch: 1 }], [`hit_${MATS[e.k] || 'steel'}_l`, { gain: Math.min(.8, .25 + e.m / 4000) }]],
  tether: () => ['tether', { touch: 1 }],
  push: () => ['shove', { touch: 1 }],
  swallow: (e) => ['swallow', { suit: 1, duck: .5 }],
  pull: () => ['alarm_pull', { suit: 1, duck: .3 }],
  intake: (e) => e.m > 350 ? ['intake_big', { gain: Math.min(1.3, .7 + e.m / 2400), size: 7, duck: .3 }] : [['intake_press', 'intake_shop', 'intake_vault'][e.k] || 'intake_shop', { gain: Math.min(1.25, .75 + e.m / 6000), size: 3 }],
  boom: (e, S) => e.d > 45 ? ['boom_far', { gain: Math.min(1.3, .6 + e.m * .5), size: 12, duck: .5 }]
    : [['boom_near', { gain: Math.min(1.25, .6 + e.m * .5), size: 9, duck: .85, touch: e.d < 12 ? .8 : 0 }], ['boom_far', { gain: .5, size: 12, touch: .5 }]],
  groan: () => ['groan', { touch: .9, size: 2.4, rate: .8 }],
  lead: () => ['lead', { touch: .9 }],
  draw: () => ['draw', { touch: .9 }],
  tick: (e) => ['tick', { suit: 1, gain: .5 + Math.min(.6, e.m / 10) }],
  cook: (e) => e.m > .5 ? ['cook', { touch: .6, size: 1.2 }] : [],
  burst: () => ['burst', { size: 6, duck: .7, touch: .5 }],
  flash: (e) => [e.m > .95 ? 'pipe_burst' : 'flash', { gain: .55 + .65 * Math.min(1, e.m), size: 4, touch: .5, duck: .3 + .4 * Math.min(1, e.m) }],
  creak: (e) => ['pipe_tick', { gain: .5 + .6 * Math.min(1, e.m), size: 1.5, touch: .35, rate: .92 + .25 * Math.min(1, e.m) }],
  leak: (e) => ['leak_burst', { gain: Math.min(1.2, .45 + e.m * .7), size: 1.5, touch: .3 }],
  vent: (e, S) => [S.near(e.pos, S.s.emberPos, 6) ? 'coolant' : 'vent', { size: 1.8, touch: .3 }],
  coolant: () => ['coolant', { size: 1.8, touch: .3 }],
  ignite: () => ['ignite', { size: 2.5, duck: .3, touch: .2 }],
  spark: () => ['spark', { size: 1.2 }],
  zap: (e) => ['zap', { touch: 1, gain: .5 + .5 * e.m, duck: .3 }],
  charge: () => ['charge', { size: 2.5, touch: .25 }],
  arc: () => ['arc', { size: 3, duck: .3, touch: .25 }],
  surge: () => ['surge', { size: 3, touch: .7, duck: .45 }],
  valve: () => ['valve', { touch: .8 }],
  breaker: () => ['breaker', { touch: .8 }],
  dose: () => ['alarm_dose', { suit: 1, duck: .3 }],
  door: () => ['door', { touch: .6, size: 1.5 }],
  latch: () => ['latch', { touch: .8 }],
  // machines that still run; felt through the hull, so they carry even in rooms with no air
  hiss: (e) => ['mach_hiss', { size: 2.2, touch: .55, gain: Math.min(1.1, .6 + .5 * e.m) }], ram: (e) => ['mach_ram', { size: 3, touch: .45, rate: Math.min(1.25, Math.max(.7, 2.4 / Math.max(1, e.m))), gain: .8 }],
  snap: () => ['cut_plug', { touch: .8, rate: .8 }],  // a tether torn off by a turning cage
  brake_on: () => ['brake_on', { touch: .4, size: 1.5 }], brake_off: (e) => ['brake_off', { touch: .4, size: 1.5, gain: .5 + .5 * e.m }],
  burnout: () => ['burnout', { size: 2.5, touch: .8, duck: .5 }], lock_pin: () => ['pin', { size: 2.5, touch: .7, duck: .3 }],
  throw: (e) => ['throw', { size: 4, touch: .45, gain: .5 + .6 * Math.min(1, e.m), duck: .5 * Math.min(1, e.m) }],
  pierce: (e) => ['pierce', { touch: .9, size: 2, duck: .25, gain: Math.min(1.25, .8 + .2 * e.m) }],
  spatter: () => ['spatter', { size: 1.5, touch: .25 }],
  sizzle: () => ['sizzle', { suit: 1, duck: .35 }],
  plug: () => ['plug', { size: 1.2, touch: .5 }],
  set: () => ['set', { size: 2.2, touch: .5 }],
  glass: (e) => [['hit_glass_h', { touch: .7, gain: 1.1, size: 1, duck: .25 }], ['tink', { touch: .7, gain: .8, at: .05 }]],
  // a cut going off polish rings
  ring: () => ['hit_glass_l', { touch: 1, gain: .6, rate: 1.5, at: .015 }],
  door: () => ['door', { touch: .6, size: 1.5 }],
  // the shell on its springs: a crack as the holds let go, a long groan for the travel, and a heavy stop
  swing: (e, S) => !S.once('swing') ? [] : [['breaker', { touch: .7, gain: .8 }], ['groan', { touch: .7, size: 4, gain: 1.1, rate: 1.15 }], ['reel', { touch: .5, size: 3, gain: .8, at: .1, rate: .7 }], ['reel', { touch: .5, size: 3, gain: .7, at: .1 + num(e.m, 3) * .5, rate: .62 }]],
  stop: (e, S) => !S.once('stop') ? [] : [['hit_steel_h', { touch: .8, size: 3, gain: .9, rate: .75 }], ['latch', { touch: .8, at: .06 }]],
  wait: () => ['click', { ui: 1, gain: .6, rate: .7 }],
  mach_slam: (e) => ['mach_slam', { size: 5, touch: .7, gain: Math.min(1.25, .45 + .4 * e.m), rate: e.m > 1.8 ? .9 : 1.2, duck: .25 }], mach_seat: () => ['mach_seat', { size: 2.5, touch: .5 }],
  knock: () => ['mach_knock', { size: 3, touch: .8, duck: .2 }], lever: () => ['mach_lever', { touch: 1 }], pin: () => ['mach_pin', { touch: 1, duck: .2 }],
  struck: () => ['mach_struck', { touch: 1, duck: .5 }], tear: () => ['mach_tear', { size: 5, touch: .8, duck: .6 }],
  slam: (e) => ['mag_slam', { size: 4, duck: .5, touch: .6, gain: Math.min(1.25, .6 + e.m / 12) }],
  grip: (e) => ['mag_grip', { size: 2, touch: .25, gain: Math.min(1.2, .3 + e.m / 45) }],
  seat: () => ['mag_seat', { size: 2.5, touch: .7, duck: .2 }],
  slide: (e) => e.m > 6.5 ? ['mag_free', { size: 2, touch: .7 }] : ['mag_slide', { size: 1.5, touch: .8 }],
  alarm: (e, S) => [S.near(e.pos, S.s.emberPos, 6) ? 'alarm_ember' : S.s.fires && S.s.fires.length ? 'alarm_fire' : 'alarm_heat', { suit: 1, gain: .4 + .6 * Math.min(1, e.m), duck: .35 }],
  low: () => ['alarm_low', { suit: 1, duck: .4 }],
  air: () => ['refill', { suit: 1 }],                      // the sim sends "air" while a buoy is filling the suit
  hurt: () => ['hurt', { suit: 1, duck: .55 }],
  buy: () => ['buy', { ui: 1 }], pay: () => ['pay', { ui: 1, duck: .15 }], order: () => ['order', { ui: 1, duck: .45 }], done: () => ['done', { ui: 1 }],
  click: () => ['click', { ui: 1 }], deny: () => ['deny', { ui: 1 }],
  win: () => ['win', { ui: 1, duck: .9, hold: 6 }], fail: () => ['fail', { ui: 1, duck: .9, hold: 6 }],
};
const UI = { click: 'click', hover: 'hover', deny: 'deny', buy: 'buy', open: 'ui_open', close: 'ui_close', pay: 'pay', order: 'order' };

const clamp = (x, a = 0, b = 1) => x < a ? a : x > b ? b : x;
const num = (x, d = 0) => Number.isFinite(x) ? x : d;
const vec = p => Array.isArray(p) || ArrayBuffer.isView(p) ? p.length >= 3 && Number.isFinite(p[0] + p[1] + p[2]) : false;
const dist = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
const smooth = (a, b, x) => { x = clamp((x - a) / (b - a)); return x * x * (3 - 2 * x); };

export class Sound {
  /** load(name) -> Promise<ArrayBuffer> for a file in web/audio. opts.context lets a test render offline. */
  constructor(load, opts = {}) {
    this.load = load; this.given = opts.context || null; this.random = opts.random || Math.random; this.concurrency = opts.concurrency || 6;
    this.ctx = null; this.man = null; this.buf = new Map(); this.busyLoads = new Map(); this.missing = new Set();
    this.voices = []; this.loops = new Map(); this.stems = new Map(); this.last = {}; this.recent = {};
    this.vol = { master: .7, music: .8, effects: 1, ambience: .9, interface: .9 };
    this.s = {}; this.eye = [0, 0, 0]; this.now = 'menu'; this.paused = false; this.peak = 0;
    this.duckers = []; this.layer = {}; this.want = ''; this.musicLog = []; this.timers = [];
    this.breathAt = 0; this.breathIn = true; this.heartAt = 0; this.creakAt = 0; this.jets = false; this.held = 0; this.ties = 0; this.lastFrame = 0;
  }

  // ---------------------------------------------------------------- start and wiring
  async unlock() {
    if (!this.ctx) {
      const C = globalThis.AudioContext || globalThis.webkitAudioContext;
      if (!this.given && !C) return;
      try { this.ctx = this.given || new C({ latencyHint: 'interactive' }); } catch { return; }
      this.wire();
      if (typeof document !== 'undefined' && !this.given) {
        document.addEventListener('visibilitychange', () => { document.hidden ? this.ctx.suspend() : this.ctx.resume().catch(() => {}); });
      }
      this.ready = this.fetchAll();
    }
    if (!this.given && this.ctx.state !== 'running' && !(typeof document !== 'undefined' && document.hidden)) { try { await this.ctx.resume(); } catch { /* the next gesture tries again */ } }
  }
  gain(v, to) { const g = this.ctx.createGain(); g.gain.value = v; if (to) g.connect(to); return g; }
  filter(type, f, q, to, g = 0) { const b = this.ctx.createBiquadFilter(); b.type = type; b.frequency.value = f; b.Q.value = q; b.gain.value = g; if (to) b.connect(to); return b; }
  wire() {
    const c = this.ctx, v = this.vol;
    // master: volume -> gentle limiter -> soft ceiling that nothing can pass
    this.ceiling = c.createWaveShaper();
    const n = 4097, curve = new Float32Array(n), knee = .52, top = .84;
    for (let i = 0; i < n; i++) { const x = (i / (n - 1) * 2 - 1) * 2, a = Math.abs(x); curve[i] = Math.sign(x) * (a < knee ? a : knee + (top - knee) * Math.tanh((a - knee) / (top - knee))); }
    this.ceiling.curve = curve; this.ceiling.oversample = '4x';
    this.trim = this.gain(.5, this.ceiling);       // the curve covers plus and minus 2
    this.ceiling.connect(c.destination);
    this.comp = c.createDynamicsCompressor();
    this.comp.threshold.value = -9; this.comp.knee.value = 8; this.comp.ratio.value = 8; this.comp.attack.value = .003; this.comp.release.value = .18;
    this.comp.connect(this.gain(1 / makeup(-9, 8, 8), this.trim));   // undo the browser's hidden make-up gain
    this.level0 = 1.72;                            // sets the mix near -18 LUFS at the default volumes
    this.master = this.gain(v.master ** 1.6 * this.level0, this.comp);

    this.bus = {}; this.duck = {};
    for (const b of ['music', 'effects', 'ambience', 'interface']) {
      this.duck[b] = this.gain(1, this.master);
      this.bus[b] = this.gain(v[b] ** 1.6 * MIX[b], this.duck[b]);
    }
    this.fx = this.gain(1, this.bus.effects);     // closed while paused
    this.world = this.gain(1, this.fx);           // sound in air
    // hull and suit: dull, with the two humps a helmet and a ribcage put on everything
    this.body = this.filter('highpass', 28, .7, null);
    const h1 = this.filter('peaking', 165, 1.1, null, 5), h2 = this.filter('peaking', 520, 1.6, null, 3);
    this.body.connect(h1).connect(h2).connect(this.fx);
    this.helmet = this.gain(.35, null); h2.connect(this.helmet);
    this.suit = this.gain(1, this.fx); this.suitSend = this.gain(.22, this.helmet); this.suit.connect(this.suitSend);
    this.small = this.gain(0, null); this.hall = this.gain(0, null);
    this.rev = { small: this.gain(.5, this.fx), hall: this.gain(.6, this.fx) };
    this.amb = this.gain(1, this.bus.ambience);
    this.music = this.gain(0, this.bus.music); this.music.gain.setTargetAtTime(1, c.currentTime, .6);
  }
  convolver(name, input, output) {
    const b = this.buf.get(name); if (!b) return;
    const k = this.ctx.createConvolver(); k.normalize = false; k.buffer = b; input.connect(k); k.connect(this.gain(this.man.files[name].gain, output));   // the gain gives every room the same energy
  }
  /** Move a parameter without piling up automation: only when it really changed. */
  to(p, v, tau = .06, at) {
    if (Math.abs((p.want ?? p.value) - v) < 1e-4 + Math.abs(v) * .01) return;
    p.want = v; p.setTargetAtTime(v, at ?? this.ctx.currentTime, tau);
  }

  // ---------------------------------------------------------------- loading: never blocks, never throws
  async fetchAll() {
    try { const m = await this.load('manifest.json'); this.man = JSON.parse(new TextDecoder().decode(m)); } catch { this.man = null; return; }
    this.banks = {};
    for (const [n, f] of Object.entries(this.man.files)) (this.banks[f.of || n] ||= []).push(n);
    const rank = n => { const i = FIRST.findIndex(p => n.startsWith(p)); return i < 0 ? 99 : i; };
    const music = n => this.man.files[n].kind === 'stem';
    const names = Object.keys(this.man.files).sort((a, b) => rank(a) - rank(b));
    const queue = [...LAYERS[this.now === 'menu' ? 'menu' : 'calm'], ...names.filter(n => !music(n)), ...LAYERS.calm, ...LAYERS.work, ...LAYERS.danger, ...LAYERS.menu];
    const work = async () => { while (queue.length) await this.need(queue.shift()); };
    await Promise.all(Array.from({ length: this.concurrency }, work));
  }
  need(name) {
    if (this.buf.has(name) || this.missing.has(name)) return Promise.resolve();
    if (this.busyLoads.has(name)) return this.busyLoads.get(name);
    const f = this.man && this.man.files[name];
    if (!f) { this.missing.add(name); return Promise.resolve(); }
    const p = (async () => {
      try {
        const b = await this.ctx.decodeAudioData(await this.load(f.file)); if (f.loop) heal(b, f.loop); this.buf.set(name, b);
        if (name === 'ir_small') this.convolver(name, this.small, this.rev.small);
        if (name === 'ir_hall') this.convolver(name, this.hall, this.rev.hall);
        if (name === 'ir_helmet') this.convolver(name, this.helmet, this.fx);
      } catch { this.missing.add(name); }
      this.busyLoads.delete(name);
    })();
    this.busyLoads.set(name, p);
    return p;
  }

  // ---------------------------------------------------------------- voices
  /** A different take each time. */
  pick(bank) {
    const all = this.banks && this.banks[bank]; if (!all) return null;
    const have = all.filter(n => this.buf.has(n)); if (!have.length) return null;
    const fresh = have.filter(n => n !== this.last[bank]);
    const n = (fresh.length ? fresh : have)[Math.floor(this.random() * (fresh.length || have.length)) | 0];
    this.last[bank] = n; return n;
  }
  /** How a source at `pos` reaches the player: air level, body level, tone and echo. */
  path(pos, touch, size) {
    const s = this.s, at = clamp(num(s.atmos)), room = num(s.room), d = pos ? dist(pos, this.eye) : 0;
    const r = room > 0 ? Math.cbrt(room) * .9 : 0;                    // half-diagonal, roughly
    const inside = room > 0 ? 1 - .85 * smooth(r, r * 1.8, d) : 1;
    const air = at * inside;
    const ref = 2 + size * 1.5;
    const fall = 1 / (1 + Math.max(0, d - ref) / ref);
    const far = Math.max(touch, 1 / (1 + Math.max(0, d - ref) / (ref * 1.6)) * .62);
    return { air: air ** .7, body: (1 - .75 * air) * far, d, ref, fall, tone: Math.exp(lerp(Math.log(lerp(520, 2600, touch)), Math.log(18500), air ** .5)) };
  }
  level(v, t) { return v.g * v.near * (v.loop ? 1 : Math.max(.02, 1 - (t - v.t0) / v.dur) ** 1.5); }
  room4(cat, g) {
    const t = this.ctx.currentTime;
    this.sweep(t);
    const steal = list => {
      let q = null, ql = 1e9;
      for (const v of list) { const l = this.level(v, t); if (l < ql) { ql = l; q = v; } }
      if (!q || ql > g) return false;
      this.end(q, .012); return true;
    };
    const same = this.voices.filter(v => v.cat === cat && !v.dying);
    if (same.length >= (LIMIT[cat] || 6) && !steal(same)) return false;
    const live = this.voices.filter(v => !v.dying);
    if (live.length + this.loops.size + this.stems.size >= SOFT && !steal(live)) return false;
    return this.count() < TOTAL;                  // stolen voices need a moment to fade: until then, nothing new
  }
  count() { return this.voices.length + this.loops.size + this.stems.size; }
  end(v, tau) { if (v.dying) return; v.dying = true; const t = this.ctx.currentTime; v.out.gain.cancelScheduledValues(t); v.out.gain.setTargetAtTime(0, t, tau); v.t1 = Math.min(v.t1, t + tau * 6); try { v.src.stop(v.t1); } catch { /* already over */ } }
  sweep(t) { for (let i = this.voices.length - 1; i >= 0; i--) { const v = this.voices[i]; if (t >= v.t1) { for (const n of v.nodes) n.disconnect(); this.voices.splice(i, 1); } } }

  panner(pos, ref, important) {
    const p = this.ctx.createPanner();
    p.panningModel = important ? 'HRTF' : 'equalpower'; p.distanceModel = 'inverse'; p.refDistance = ref; p.rolloffFactor = 1; p.maxDistance = 400;
    this.place(p, pos); return p;
  }
  place(p, q) {
    if (p.positionX) { const t = this.ctx.currentTime; if (!p.at) { p.positionX.value = q[0]; p.positionY.value = q[1]; p.positionZ.value = q[2]; } else if (dist(p.at, q) > .02) { p.positionX.setTargetAtTime(q[0], t, .03); p.positionY.setTargetAtTime(q[1], t, .03); p.positionZ.setTargetAtTime(q[2], t, .03); } else return; }
    else p.setPosition(q[0], q[1], q[2]);
    p.at = [q[0], q[1], q[2]];
  }

  /** Play one take of a bank. o: pos, gain, rate, touch 0..1, size, ui, suit, at (seconds from now). */
  play(bank, o = {}) {
    if (!this.ctx || !this.man) return null;
    const name = this.pick(bank); if (!name) return null;
    const f = this.man.files[name], buf = this.buf.get(name), c = this.ctx, t = c.currentTime + (o.at || 0);
    const flat = o.ui || o.suit || !vec(o.pos);
    const vary = o.ui ? .3 : 1;
    const g = f.gain * (o.gain ?? 1) * 10 ** ((this.random() - .5) * 3 * vary / 20);
    const rate = (o.rate || 1) * 2 ** ((this.random() - .5) * (f.kind === 'sting' ? 0 : .16) * vary);
    const p = flat ? null : this.path(o.pos, o.touch || 0, o.size || 1); if (p && o.tone) p.tone = Math.max(p.tone, o.tone);
    const near = flat ? 1 : Math.max(p.air * p.fall, p.body);
    const heard = (o.gain ?? 1) * near * loud(f.cat);
    if (near < .004 || !this.room4(f.cat, heard)) return null;
    const src = c.createBufferSource(); src.buffer = buf; src.playbackRate.value = rate;
    const out = this.gain(g), nodes = [src, out];
    if (flat) { src.connect(out); out.connect(o.ui ? this.bus.interface : this.suit); }
    else {
      const lp = this.filter('lowpass', p.tone, .5, out); src.connect(lp); nodes.push(lp);
      if (p.air > .03) {
        const a = this.gain(p.air), pan = this.panner(o.pos, p.ref, p.d < 30 && p.d > .5 && this.voices.filter(v => v.hrtf).length < 10);
        out.connect(a).connect(pan).connect(this.world); nodes.push(a, pan);
        // echo does not fall off as fast as the direct sound: distance is mostly heard in the balance
        const e = this.gain(p.air * Math.sqrt(p.fall)); out.connect(e); e.connect(this.small); e.connect(this.hall); nodes.push(e);
        nodes.hrtf = pan.panningModel === 'HRTF';
      }
      if (p.body > .01) { const b = this.gain(p.body * .9), sp = this.side(o.pos, .45); out.connect(b).connect(sp).connect(this.body); nodes.push(b, sp); }
    }
    const dur = buf.duration / rate;
    src.start(t);
    const v = { src, out, nodes, cat: f.cat, name, g: (o.gain ?? 1) * loud(f.cat), near, t0: t, t1: t + dur + .05, dur, hrtf: !!nodes.hrtf };
    this.voices.push(v);
    this.peak = Math.max(this.peak, this.count());
    if (o.duck) this.press(o.duck * Math.min(1, near * 1.4), o.hold || dur * .45);
    return v;
  }
  /** Left or right as felt through the suit: only a hint. */
  side(pos, amount) {
    const p = this.ctx.createStereoPanner ? this.ctx.createStereoPanner() : this.gain(1);
    if (p.pan) p.pan.value = this.bearing(pos) * amount;
    return p;
  }
  bearing(pos) {
    const f = this.fwd || [0, 0, -1], u = this.up || [0, 1, 0], d = dist(pos, this.eye); if (d < .3) return 0;
    const r = [f[1] * u[2] - f[2] * u[1], f[2] * u[0] - f[0] * u[2], f[0] * u[1] - f[1] * u[0]];
    return clamp(((pos[0] - this.eye[0]) * r[0] + (pos[1] - this.eye[1]) * r[1] + (pos[2] - this.eye[2]) * r[2]) / d, -1, 1);
  }
  press(depth, hold) { this.duckers.push({ depth: clamp(depth), until: this.ctx.currentTime + hold }); }
  near(a, b, r) { return vec(a) && vec(b) && dist(a, b) < r; }

  // ---------------------------------------------------------------- game events and menus
  event(name, pos, m, k) {
    if (!this.ctx || !this.man || this.paused) return;
    const make = EVENTS[name]; if (!make) return;
    const t = this.ctx.currentTime, e = { m: num(m, 1), k: num(k) | 0, pos: vec(pos) ? pos : null }; e.d = e.pos ? dist(e.pos, this.eye) : 0;
    // the same thing twice within a few milliseconds is one thing
    const near = this.recent[name]; if (name !== 'cut' && name !== 'spring' && near && t - near.t < .035 && (!e.pos || !near.pos || dist(e.pos, near.pos) < 2.5)) return;
    this.recent[name] = { t, pos: e.pos };
    let list = make(e, this); if (typeof list[0] === 'string') list = [list];
    if (e.pos && /^(shot|cut|slice|grab)$/.test(name) && name !== 'shot') this.workAt = e.pos;
    for (const [bank, o] of list) {
      this.play(bank, { pos: e.pos, ...o });
      if (o.tinks && e.pos) for (let i = 0, at = .5; i < o.tinks; i++) { at += .15 + this.random() * .6 * (1 + i * .3); this.timers.push({ at: t + at, bank: 'tink', o: { pos: e.pos, touch: .8, gain: 1 - i * .08 } }); }
      // what is left has to take the load: now and then the hull answers
      if (o.creak && e.pos && this.random() < .45) this.timers.push({ at: t + .35 + this.random() * .8, bank: name === 'slice' ? 'groan' : 'creak', o: { pos: e.pos, touch: .8, size: 2, gain: .5 + .4 * this.random() } });
    }
    if (this.timers.length > 40) this.timers.splice(0, this.timers.length - 40);
  }
  /** A held trigger settles down over its first few shots, so a long run does not wear on the ear. */
  rapid() { const t = this.ctx.currentTime; this.run = t - (this.shotAt ?? -9) < .42 ? Math.min(4, this.run + 1) : 0; this.shotAt = t; return 1 - .08 * this.run; }
  /** True for the first of several events of one kind that come together. */
  once(k) { const t = this.ctx.currentTime, o = this.onces ||= {}, first = !(t - o[k] < .4); if (first) o[k] = t; return first; }
  /** How many seams have already parted in this same blow. */
  nth() { const t = this.ctx.currentTime, b = this.blow; if (b && t - b.t < .09) return ++b.n; this.blow = { t, n: 0 }; return 0; }
  ui(name) { const b = UI[name]; if (b) this.play(b, { ui: 1 }); }

  // ---------------------------------------------------------------- loops
  /** Keep a named loop at a level; it starts when wanted and stops itself when it has been silent a while. */
  hold(id, name, g, o = {}) {
    let l = this.loops.get(id); const t = this.ctx.currentTime;
    if (!l) {
      if (g < .003 || !this.buf.has(name) || this.loops.size >= LOOPS) return;
      if (!this.room4('loop', 9)) return;
      const f = this.man.files[name], src = this.ctx.createBufferSource(); src.buffer = this.buf.get(name); src.loop = true; [src.loopStart, src.loopEnd] = f.loop;
      const lp = this.filter('lowpass', 18000, .5, null), out = this.gain(0); src.connect(lp).connect(out);
      l = { src, lp, out, f, nodes: [src, lp, out], id };
      if (o.pos) {
        l.a = this.gain(0); l.pan = this.panner(o.pos, 2 + (o.size || 1) * 1.5, false); out.connect(l.a).connect(l.pan).connect(this.world);
        l.e = this.gain(0); out.connect(l.e); l.e.connect(this.small); l.e.connect(this.hall);
        l.b = this.gain(0); l.sp = this.side(o.pos, .5); out.connect(l.b).connect(l.sp).connect(this.body); l.nodes.push(l.a, l.pan, l.e, l.b, l.sp);
      } else if (o.pan !== undefined && this.ctx.createStereoPanner) { l.sp = this.ctx.createStereoPanner(); out.connect(l.sp).connect(o.bus || this.suit); l.nodes.push(l.sp); }
      else out.connect(o.bus || this.suit);
      src.start(t, f.loop[0] + this.random() * (f.loop[1] - f.loop[0]));
      this.loops.set(id, l); this.peak = Math.max(this.peak, this.count());
    }
    l.seen = this.tick; if (g >= .003) l.loud = t;
    if (o.pos) {
      const p = this.path(o.pos, o.touch || 0, o.size || 1); this.place(l.pan, o.pos);
      this.to(l.a.gain, p.air); this.to(l.b.gain, p.body * .9); this.to(l.e.gain, p.air * Math.sqrt(p.fall)); this.to(l.lp.frequency, p.tone, .1); if (l.sp.pan) this.to(l.sp.pan, this.bearing(o.pos) * .5);
    } else { if (o.tone) this.to(l.lp.frequency, o.tone, .1); if (l.sp && o.pan !== undefined) this.to(l.sp.pan, o.pan); }
    this.to(l.src.playbackRate, o.rate || 1, .12);
    this.to(l.out.gain, g < .003 ? 0 : g * l.f.gain, o.tau || .07);
  }
  tidyLoops(t) {
    for (const [id, l] of this.loops) {
      if (l.seen !== this.tick) this.to(l.out.gain, 0, .12);
      if (t - (l.loud || t) > (l.f.cat === 'ambience' ? 6 : 1.2) || (l.seen !== this.tick && t - (l.loud || 0) > 1.2)) { try { l.src.stop(); } catch { /* over */ } for (const n of l.nodes) n.disconnect(); this.loops.delete(id); }
    }
  }
  nearest(list, n, at = p => p) { return (Array.isArray(list) ? list : []).filter(p => vec(at(p))).map((p, i) => ({ p, i, d: dist(at(p), this.eye) })).sort((a, b) => a.d - b.d).slice(0, n); }

  // ---------------------------------------------------------------- every frame
  frame(s, dt = 1 / 60) {
    if (!this.ctx) return;
    dt = clamp(num(dt, 1 / 60), 0, .25); s = this.s = s || {}; const t = this.ctx.currentTime; this.tick = (this.tick || 0) + 1;
    if (vec(s.eye)) this.eye = [s.eye[0], s.eye[1], s.eye[2]];
    if (vec(s.fwd)) this.fwd = s.fwd; if (vec(s.up)) this.up = s.up;
    this.listen(); this.sweep(t);
    if (!this.man) return;
    this.duckNow(t); this.conduct(t);
    const play = this.now === 'play' && !this.paused, atmos = clamp(num(s.atmos)), room = num(s.room);
    // echo follows the size of the space and the air in it
    const big = smooth(60, 900, room), wet = room > 0 ? atmos : 0;
    this.to(this.small.gain, wet * (1 - big) * .55, .2); this.to(this.hall.gain, wet * big * .5, .3);
    if (this.now !== 'play') { this.hold('yard', 'yard', this.paused ? 0 : 1.5, { bus: this.amb, tau: .8 }); this.tidyLoops(t); return; }
    if (this.paused) { for (const l of this.loops.values()) l.seen = this.tick; return; }

    for (let i = this.timers.length - 1; i >= 0; i--) if (t >= this.timers[i].at) { const q = this.timers.splice(i, 1)[0]; this.play(q.bank, q.o); }

    // places
    this.hold('suit', 'suit', 1, { bus: this.amb, tau: .5 });
    (Array.isArray(s.cages) ? s.cages : []).forEach((c, i) => { // the pitch is the speed: a player can hear a cage come down
      const w = clamp(num(c[1])), at = [c[10], c[11], c[12]], up = clamp(w * 6); this.hold('cage' + i, 'cage', up * (.35 + .65 * w), { pos: at, size: 5, touch: .2, tau: .12, rate: (.42 + .7 * w) * (c[0] === 'Cage B' ? .89 : 1) });
      this.hold('whine' + i, 'retarder', c[7] ? .8 + .2 * clamp(num(c[5])) : 0, { pos: at, size: 2, touch: .6, tau: .08, rate: .55 + .75 * w }); this.hold('shake' + i, 'shake', clamp(num(c[6]) * 1.3), { pos: at, size: 4, touch: .45, tau: .1, rate: .9 + .3 * w }) });
    // named by the stream, so a loop never jumps to another hole; the second one is where the metal lands
    this.nearest(s.pours || [], 3).forEach(({ p: q }) => { const f = q[7], id = q[8];
      this.hold('pour' + id + f, 'pour', f ? 1.15 : .85, { pos: q, size: 2.5, touch: .3, tau: .08, rate: f ? .82 : .97 + .03 * (id % 4) });
      if (q[6] < 13.5) this.hold('land' + id + f, 'pour', .6, { pos: [q[0] + q[3] * q[6], q[1] + q[4] * q[6], q[2] + q[5] * q[6]], size: 1.5, touch: .2, tau: .12, rate: .68 }); });
    this.hold('room', 'room', Math.max(wet * .9, num(s.shell)), { bus: this.amb, tau: .5, rate: 1 + .12 * (1 - big), tone: 700 + 12000 * wet });
    this.hold('yard', 'yard', 1 - .8 * wet, { bus: this.amb, tau: .8 });
    this.hold('engine', 'engine', num(s.engine, room > 250 ? .6 * wet : 0), { bus: this.amb, tau: .5 });

    // the cutter: a tick when it is ready again. Held down, it fires the moment it is ready, so the tick stays out of the way
    const load = clamp(num(s.reload, 1)), heat = this.heat = clamp(num(s.heat));
    if (load < 1) { this.spent = true; this.readyFor = 0; } else if (this.spent && ++this.readyFor >= 2) { this.spent = false; this.play('reload', { suit: 1, rate: 1 + .06 * heat }); }
    // jets
    const th = vec(s.thrust) ? s.thrust : [0, 0, 0], push = clamp(Math.hypot(th[0], th[1], th[2])) || 0, jet = Math.max(push, s.brake ? .7 : 0);
    const live = jet > .06; if (live !== this.jets) { this.jets = live; this.play(live ? 'puff_on' : 'puff_off', { suit: 1, gain: .5 + .5 * Math.max(jet, this.jetWas || 0) }); } this.jetWas = jet;
    this.hold('jet', 'thruster', jet * .95, { tau: .05, pan: clamp(-num(th[0]) * .5, -.5, .5), rate: s.brake && !push ? .86 : .94 + .1 * jet, tone: 1700 + 9000 * atmos });
    // grapple, tethers
    const grab = clamp(num(s.grab)); if (!grab && this.held > 0) this.play('grab_off', { suit: 1 }); this.held = grab;
    const ties = num(s.tethers) | 0; if (ties < this.ties) this.play('tether_off', { suit: 1, gain: .8 }); this.ties = ties;
    this.hold('reel', 'reel', ties ? Math.min(1, .5 + .12 * ties) : 0, { tau: .2, tone: 1300 + 7000 * atmos });
    // metal about to go
    const creak = clamp(num(s.creak));
    this.hold('strain', 'strain', Math.max(creak ** 1.4, grab ** 2 * .45), { tau: .15, rate: .92 + .16 * creak, tone: 900 + 1500 * creak + 8000 * atmos });
    if (creak > .12 && t > this.creakAt) { this.play(creak > .7 && this.random() < .6 ? 'groan' : 'creak', { pos: this.workAt && dist(this.workAt, this.eye) < 25 ? this.workAt : this.eye, touch: .9, gain: .35 + .75 * creak, size: 2, rate: 1.05 - .12 * creak, duck: creak > .7 ? .2 : 0 }); this.creakAt = t + (.45 + this.random() * .7) * lerp(4, 1.1, creak); }

    this.lungs(t, s, dt);

    // machines and hazards
    const bays = Array.isArray(s.bays) ? s.bays : [];
    bays.slice(0, 3).forEach((b, i) => {
      if (!b || !vec(b.pos)) return; const n = ['press', 'shop', 'vault'][i], w = clamp(num(b.busy)), d = dist(b.pos, this.eye);
      this.hold(n + 'i', n + '_idle', d < 70 ? 1 - .4 * w : 0, { pos: b.pos, size: 4, touch: .12, tau: .3 });
      const pull = clamp(num(b.pull)); this.hold(n + 'f', 'field', d < 60 ? .16 * clamp(1 - d / 60) + 1.05 * pull : 0, { pos: b.pos, size: 9, touch: .15 + .6 * pull, rate: [.94, 1.06, 1][i] * (1 + .25 * pull), tau: .2 });
      this.hold(n + 'r', n + '_run', d < 110 ? w : 0, { pos: b.pos, size: 5, touch: .2, tau: .25 });
    });
    const core = clamp(num(s.core));
    if (vec(s.emberPos)) this.hold('ember', 'ember', .45 + .7 * core, { pos: s.emberPos, size: 3, touch: .25, rate: .86 + .5 * core, tau: .2 });
    this.nearest(s.coils, 2).forEach(q => this.hold('coil' + q.i, 'coil', .6 + (s.charging ? .5 : 0) + (s.arcing ? .3 : 0), { pos: q.p, size: 2.5, touch: .15, rate: s.charging ? 1.12 : 1, tau: .3 }));
    this.nearest(s.drains, 2).forEach(q => this.hold('drain' + q.i, 'coil', .6 * clamp(num(s.drain)), { pos: q.p, size: 2.5, touch: .15, rate: .6 + .4 * clamp(num(s.drain)), tau: .3 }));
    this.nearest(s.gears, 2).forEach(q => this.hold('mach' + q.i, q.i % 2 ? 'press_run' : 'shop_run', q.p[3] > .001 ? .75 * clamp(1.15 - q.d / 28) : 0, { pos: q.p, size: 4, touch: .4, rate: .62 + .07 * q.i, tau: .12 }));
    this.nearest(s.mags, 2).forEach(q => this.hold('mag' + q.p[9], 'magnet', .8, { pos: q.p, size: 3, touch: .1 + .5 * clamp(num(s.field)), rate: .94 + .05 * (q.p[9] % 5), tau: .3 }));
    // the suit's field meter clicks faster the closer the poles are
    if (num(s.field) > .04 && t > (this.tickAt || 0)) { const f = clamp(s.field); this.play('mag_tick', { suit: 1, gain: .4 + .5 * f }); this.tickAt = t + lerp(1.4, .28, Math.sqrt(f)) * (.8 + .4 * this.random()); }
    this.nearest(s.fires, 3).forEach((q, i) => this.hold('fire' + i, 'fire', 1, { pos: q.p, size: 2, touch: .12, tau: .15, rate: 1 - .06 * i }));
    this.nearest(s.leaks, 3).forEach((q, i) => this.hold('leak' + i, 'leak', clamp(num(q.p[3], .5) * 1.2, .1, 1), { pos: q.p, size: 1, touch: .15, tau: .1, rate: .85 + .3 * clamp(num(q.p[3], .5)) }));
    this.nearest(s.gas, 2).forEach((q, i) => this.hold('gas' + i, 'boiloff', clamp(num(q.p[3], .5) * 1.1, .15, 1), { pos: q.p, size: 2.5, touch: .2, tau: .25, rate: .9 + .2 * clamp(num(q.p[3], .5)) }));
    if (vec(s.simmer)) { const k = clamp(num(s.simmer[3])); this.hold('simmer', 'simmer', .25 + .85 * k, { pos: s.simmer, size: 1.5, touch: .4, tau: .2, rate: .85 + .5 * k }); }
    // the dose meter: one tick for each count, so its pace is the strength of the light you stand in
    const dose = num(s.dose); if (dose > .0004 && this.random() < Math.min(.6, 1 - Math.exp(-dt * 3 * (dose / .002) ** .6))) this.play('geiger', { suit: 1, gain: (.24 + .76 * clamp(Math.log10(dose / .0006) / 1.52)) * (.8 + .2 * this.random()) });
    this.tidyLoops(t);
  }
  listen() {
    const l = this.ctx.listener, e = this.eye, f = this.fwd || [0, 0, -1], u = this.up || [0, 1, 0], t = this.ctx.currentTime, w = [...e, ...f, ...u];
    if (this.ear && this.ear.every((x, i) => Math.abs(x - w[i]) < .002)) return; const first = !this.ear; this.ear = w;
    if (l.positionX) [l.positionX, l.positionY, l.positionZ, l.forwardX, l.forwardY, l.forwardZ, l.upX, l.upY, l.upZ].forEach((p, i) => first ? p.value = w[i] : p.setTargetAtTime(w[i], t, .02));
    else { l.setPosition(...e); l.setOrientation(...f, ...u); }
  }
  /** Breath and heart are single takes on a clock of their own, so they can speed up without changing pitch. */
  lungs(t, s, dt) {
    const air = clamp(num(s.air, 1)), secs = num(s.airSecs, 999), suit = clamp(num(s.suit, 100) / 100), work = Math.min(1, Math.hypot(...(vec(s.thrust) ? s.thrust : [0])) * .25);
    const fear = clamp(Math.max(smooth(.34, .04, air), smooth(45, 6, secs), smooth(.55, .1, suit) * .8, num(s.hurt) * .8, clamp(num(s.danger)) * .55, work));
    this.fear = (this.fear ?? 0) + (fear - (this.fear ?? 0)) * clamp(dt * (fear > (this.fear ?? 0) ? 1.6 : .22)); const x = this.fear;
    if (t >= this.breathAt) {
      const hard = x > .42, v = this.play((hard ? 'gasp_' : 'breath_') + (this.breathIn ? 'in' : 'out'), { suit: 1, gain: hard ? .55 + .6 * x : .75 + .5 * x, rate: hard ? .94 + .14 * x : .97 + .1 * x });
      const len = v ? v.dur : 1.4; this.breathAt = t + len + (this.breathIn ? .12 + .2 * (1 - x) : lerp(1.5, .08, Math.min(1, x * 1.6))) * (.85 + .3 * this.random()); this.breathIn = !this.breathIn;
    }
    if (t >= this.heartAt) { const bpm = lerp(58, 138, x); if (x > .16) this.play('heart', { suit: 1, gain: clamp((x - .1) * 1.7, 0, 1.4) }); this.heartAt = Math.max(t, this.heartAt + 60 / bpm); if (this.heartAt - t < .1) this.heartAt = t + 60 / bpm; }
  }
  duckNow(t) {
    let d = 0; this.duckers = this.duckers.filter(q => q.until > t); for (const q of this.duckers) d = Math.max(d, q.depth);
    const tau = d > (this.dk || 0) ? .03 : .6; this.dk = d;
    this.to(this.duck.music.gain, 1 - .8 * d, tau); this.to(this.duck.ambience.gain, 1 - .7 * d, tau);
  }

  // ---------------------------------------------------------------- music: stems share one clock, and mix changes wait for the bar line
  conduct(t) {
    const bar = this.man.bar;
    if (this.m0 === undefined) { if (![...LAYERS.menu, ...LAYERS.calm].some(n => this.buf.has(n))) return; this.m0 = t + .05; }
    const nextBar = this.m0 + Math.ceil((t + .02 - this.m0) / bar) * bar;
    const wants = this.wanted();
    for (const [layer, names] of Object.entries(LAYERS)) {
      const g = wants[layer], cur = this.layer[layer] || (this.layer[layer] = { g: 0, at: -9 });
      // stems start silent, on a bar line, at the place the whole piece has reached
      for (const n of names) if (!this.stems.has(n) && this.buf.has(n) && g > 0) this.stem(n, nextBar);
      for (const n of names) if (this.stems.has(n) && g === 0 && cur.g === 0 && t > cur.at + bar * 1.5) this.unstem(n);
      if (g === cur.g || t < cur.at || nextBar - t > .3) continue;              // decide just before the bar, on what is true then
      if (g < cur.g && layer !== 'menu' && this.now === 'play' && t < cur.at + bar * (layer === 'danger' ? 2 : 1)) continue;     // let a phrase breathe
      if (g > 0 && !names.some(n => this.stems.has(n))) continue;
      const len = g > cur.g ? (layer === 'danger' ? bar * .5 : bar) : bar;
      for (const n of names) { const st = this.stems.get(n); if (st) { st.out.gain.setValueAtTime(cur.g * st.f.gain, nextBar); st.out.gain.linearRampToValueAtTime(g * st.f.gain, nextBar + len); } }
      this.musicLog.push({ t: nextBar, bar: (nextBar - this.m0) / bar, layer, from: cur.g, to: g }); if (this.musicLog.length > 200) this.musicLog.shift();
      cur.g = g; cur.at = nextBar;
    }
  }
  wanted() {
    if (this.now === 'menu') return { menu: 1, calm: 0, work: 0, danger: 0 };
    if (this.now === 'done') return { menu: 0, calm: .8, work: 0, danger: 0 };
    const d = num(this.s.danger), b = num(this.s.busy);
    this.alarmed = d > (this.alarmed ? .28 : .5); this.working = b > (this.working ? .18 : .34);
    return { menu: 0, calm: this.alarmed ? .35 : this.working ? .75 : 1, work: this.alarmed ? .6 : this.working ? 1 : 0, danger: this.alarmed ? 1 : 0 };
  }
  stem(n, at) {
    const f = this.man.files[n], src = this.ctx.createBufferSource(); src.buffer = this.buf.get(n); src.loop = true; [src.loopStart, src.loopEnd] = f.loop;
    const out = this.gain(0, this.music); src.connect(out);
    const len = f.loop[1] - f.loop[0], into = (((at - this.m0) % len) + len) % len;
    src.start(at, f.loop[0] + (len - into < 1e-4 ? 0 : into)); this.stems.set(n, { src, out, f, at });
    const g = Object.entries(LAYERS).find(([, l]) => l.includes(n))[0], cur = this.layer[g];
    if (cur && cur.g > 0) { out.gain.setValueAtTime(0, at); out.gain.linearRampToValueAtTime(cur.g * f.gain, at + this.man.bar); }   // arrived late: join in
  }
  unstem(n) { const s = this.stems.get(n); try { s.src.stop(); } catch { /* over */ } s.src.disconnect(); s.out.disconnect(); this.stems.delete(n); }

  // ---------------------------------------------------------------- switches
  volumes(v = {}) {
    for (const k of Object.keys(this.vol)) if (Number.isFinite(v[k])) this.vol[k] = clamp(v[k]);
    if (!this.ctx) return;
    this.to(this.master.gain, this.vol.master ** 1.6 * this.level0, .05); for (const b in this.bus) this.to(this.bus[b].gain, this.vol[b] ** 1.6 * MIX[b], .05);
  }
  pause(on) {
    this.paused = !!on; if (!this.ctx) return;
    this.to(this.fx.gain, on ? 0 : 1, .08); this.to(this.amb.gain, on ? 0 : 1, .15); this.to(this.music.gain, on ? .4 : 1, .3);
  }
  mode(name) {
    if (name === this.now) return; this.now = name; this.timers.length = 0; this.ties = this.held = 0; this.jets = false; this.fear = 0; this.spent = false; this.workAt = null; this.alarmed = this.working = false; this.duckers.length = 0;
  }
  stats() {
    if (this.ctx) this.sweep(this.ctx.currentTime);
    return { voices: this.count(), loops: this.loops.size, stems: this.stems.size, 'peak voices': this.peak, peakVoices: this.peak,
      layers: Object.fromEntries(Object.entries(this.layer).map(([k, v]) => [k, v.g])), state: this.ctx ? this.ctx.state : 'locked', loaded: this.buf.size, missing: [...this.missing] };
  }
}
const lerp = (a, b, x) => a + (b - a) * x;
/** Loop files carry a little of themselves on both sides. The codec leaves the two copies a hair apart, so the last
    20 ms before the wrap blend into the copy that really leads into the start: the wrap is then one unbroken wave. */
function heal(b, [from, to]) {
  const w = Math.round(.02 * b.sampleRate), s = Math.round(from * b.sampleRate), e = Math.round(to * b.sampleRate);
  if (s < w || e > b.length) return;
  for (let c = 0; c < b.numberOfChannels; c++) { const x = b.getChannelData(c); for (let i = 0; i < w; i++) { const k = (i + 1) / w; x[e - w + i] += (x[s - w + i] - x[e - w + i]) * k; } }
}
const LOUD = { impact: 1, tool: 1.1, cutter: 1.5, ship: .8, machine: 1, hazard: 1.4, alarm: 1.6, suit: .8, breath: .45, ui: 2, sting: 3 };
const loud = c => LOUD[c] || 1;
/** Browsers add make-up gain to their compressor, by this fixed rule: (1 / gain at full scale) ^ 0.6. */
function makeup(thr, knee, ratio) {
  // output at 0 dB input, past the knee
  const over = -thr, out = over >= knee ? thr + kneeOut(knee, ratio) + (over - knee) / ratio : thr + kneeOut(over, ratio);
  return (1 / 10 ** (out / 20)) ** .6;
}
/** Exponential knee, as in the specification: how far the curve rises over the first `x` decibels. */
function kneeOut(x, ratio) {
  const f = (k, x) => { const a = 1, y = 10 ** (x / 20); return 20 * Math.log10(a + (1 - Math.exp(-k * (y - a))) / k); };
  let lo = .1, hi = 1e4; for (let i = 0; i < 20; i++) { const k = Math.sqrt(lo * hi); (f(k, x) - f(k, x - .01)) / .01 < 1 / ratio ? hi = k : lo = k; }
  return f(Math.sqrt(lo * hi), x);
}
