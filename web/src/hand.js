// Hand lettering for boards and notes. Every letter is a few strokes, written here for this game, and no two come out alike.
// A stroke is pairs of digits, x then y: 0 is the top of a capital, 2 the top of a small letter, 6 the line, 8 the lowest tail.
import { rng } from './geo.js';
const G = { A: '0620 2046 1434', B: '0006 0020312203 0323353606', C: '31201001041626 2635', D: '0006 002032342606', E: '0006 0030 0323 0636', F: '0006 0030 0323', G: '31201001041626353323', H: '0006 3036 0333', I: '0006', J: '3035261605', K: '0006 3003 1336', L: '0006 0636', M: '0600 0024 2440 4046', N: '0600 0036 3630', O: '201001041626353120', P: '0006 0020312203', Q: '201001041626353120 2437', R: '0006 0020312203 1336', S: '31201001132334261605', T: '0040 2026', U: '000416263530', V: '0026 2640', W: '0016 1622 2236 3640', X: '0036 3006', Y: '0023 4023 2326', Z: '0030 3006 0636',
  a: '332203051635 3236', b: '0006 031232351605', c: '3222120305162635', d: '332203051635 3036', e: '0434321203051635', f: '30201116 0222', g: '332203051635 3237281807', h: '0006 0422323336', i: '0206 0000', j: '12171808 1010', k: '0006 3204 1336', l: '000516', m: '0206 0412222326 2432424346', n: '0206 0422323336', o: '2212030516263532 3222', p: '0208 031232351605', q: '332203051635 3238', r: '0206 04122232', s: '3212031424352606', t: '10151626 0222', u: '0205162635 3236', v: '0216 1632', w: '0216 1623 2336 3642', x: '0236 3206', y: '0225 3208', z: '0232 3206 0636',
  0: '201001041626353120', 1: '0110 1016', 2: '0110203132 3206 0636', 3: '0110203122 2213 1323342616', 4: '2004 0434 2026', 5: '3000 0002 02132334261605', 6: '30110204162634231304', 7: '0030 3016', 8: '20100113233426160413223120', 9: '32221201102031 3236', '.': '0606', ',': '0607', "'": '0001', '?': '0110203122 2224 2626', '-': '0323' };
const strokes = c => (G[c] || '').split(' ').filter(Boolean).map(s => s.match(/../g).map(p => [+p[0], +p[1]]));
/** One line written by hand. `chalk` leaves gaps where the board shows through. Returns its place on the sheet. */
export function hand(st, t, px, seed, chalk) {
  const key = 'hand|' + t + '|' + px + (chalk ? '|c' : ''); if (key in st.map) return st.map[key];
  const u = px / 9, r = rng(seed + t.length * 31), put = []; let x = 1.2;
  for (const c of t) {
    if (c === ' ') { x += 2.6 + r.r(-.3, .3); continue }
    const S = strokes(c); if (!S.length) continue;
    const w = Math.max(...S.flat().map(p => p[0])), k = r.r(.9, 1.08), up = r.r(-.28, .28), lean = r.r(.03, .13), j = () => r.r(-.16, .16);
    put.push(S.map(s => s.map(([a, b]) => [x + a * .92 * k + (6 - b) * lean + j(), 1 + up + 6 + (b - 6) * k + j()]))); x += w * .92 * k + 1.15 + r.r(-.15, .2) }
  return st.put(key, Math.min(Math.ceil((x + .8) * u), st.size - 12), Math.ceil(px * 1.08), (g, w, h) => {
    g.scale(Math.min(1, w / ((x + .8) * u)) * u, u); g.lineCap = g.lineJoin = 'round';
    for (const S of put) for (const s of S) { g.lineWidth = (chalk ? .74 : .5) * r.r(.88, 1.12); g.beginPath(); g.moveTo(...s[0]); if (s.length < 3) g.lineTo(s[1][0] + .01, s[1][1]); else { for (let i = 1; i < s.length - 1; i++) { const n = i === s.length - 2 ? s[i + 1] : [(s[i][0] + s[i + 1][0]) / 2, (s[i][1] + s[i + 1][1]) / 2]; g.quadraticCurveTo(...s[i], ...n) } } g.stroke() }
    if (chalk) { g.fillStyle = '#000'; for (let i = 0, n = x * 9; i < n; i++) { g.globalAlpha = r.r(.2, .75); g.fillRect(r.r(0, x), r.r(0, 9), r.r(.08, .3), r.r(.06, .2)) } g.globalAlpha = 1 } })
}
