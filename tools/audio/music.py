"""Original score. 64 bpm, 4/4, D minor, so one bar is 3.75 s and every stem is a whole number of bars.

Harmony over 16 bars, four bars each: Dm, B flat, Gm, D(9). A D pedal holds it together, and the bowed stem uses only
notes that sit on all four, so stems of 4, 8, 12 and 16 bars can drift past each other and stay in tune."""
from dsp import *
from rooms import hall
from sfx import bar as chime, strain as groaning, clunk

BPM = 64
BEAT = 60 / BPM
BAR = 4 * BEAT
HZ = lambda m: 440 * 2 ** ((m - 69) / 12)
D1, D2, D3 = 26, 38, 50

def swell(n, at, dur, up, down, r=None):
    """Envelope on the ring: rise, hold, fall."""
    t = (tt(n) - at) % (n / SR)
    return np.interp(t, [0, up, max(up, dur - down), dur], [0, 1, 1, 0], right=0) ** 1.4
def wet(x, dry, amount, circ=True, cut=5200):
    """The yard hall around everything. x is stereo."""
    ir = hall()
    return np.array([dry * x[c] + amount * lp(conv(x[c], ir[c], circ), cut, 1, circ) for c in (0, 1)])
def norm(x): return x / np.abs(x).max()
def pan(x, p): return np.array([x * np.cos((p + 1) * np.pi / 4), x * np.sin((p + 1) * np.pi / 4)])

IRON = [(1, 1), (2.004, .55), (3.012, .42), (4.03, .2), (5.07, .16), (6.13, .1), (8.3, .05), (10.6, .03)]
BOW = [(1, 1), (2.01, .5), (3.03, .5), (4.07, .26), (5.13, .24), (6.2, .14), (7.3, .1), (9.6, .06), (12.1, .035)]
SUB = [(1, 1), (2, .35), (3, .12)]
def tone2(n, r, note, parts, cents):
    a, b, m = (spectral(n, r, HZ(note), parts, cents) for _ in range(3))
    return np.array([.7 * m + .7 * a, .7 * m + .7 * b])

CHORDS = [[38, 45, 53], [38, 46, 53], [38, 43, 58], [38, 45, 52]]
def calm_drone(r):
    n = N(16 * BAR)
    y = np.zeros((2, n))
    for i, ch in enumerate(CHORDS):
        for j, note in enumerate(ch):
            e = swell(n, (i * 4 - .5) * BAR, 5 * BAR, 1.2 * BAR, 1.2 * BAR)
            y += tone2(n, r, note, IRON, 11) * e * [.8, .6, .34][j]
    y += .55 * tone2(n, r, D1, SUB, 5) * wander(n, r, .15, .6, 1)
    y = np.array([lp(c * wander(n, r, .4, .75, 1.05), 1500, 1, True) for c in y])
    air = np.array([bp(tilt(n, r, 4), 300, 2600, 1, True) * wander(n, r, .25, .1, 1) for _ in (0, 1)])
    y = norm(np.tanh(1.3 * norm(y))) + .035 * air
    return wet(y, .75, .5)
def calm_bow(r):
    """A sheet of steel played with a bow, far down the hall."""
    n = N(12 * BAR)
    y = np.zeros((2, n))
    for at, d, note, g, p in [(0, 3, 57, 1, -.3), (3.5, 3, 62, .8, .35), (7, 2.6, 53, .9, -.1), (9.5, 2.2, 69, .4, .5)]:
        e = swell(n, at * BAR, d * BAR, 1.3 * BAR, 1.1 * BAR)
        s = spectral(n, r, HZ(note), BOW, 9) * (1 + .18 * wander(n, r, 5))
        rosin = resonate(noise(n, r), HZ(note) * np.array([2.01, 3.03, 5.13, 7.3, 9.6]), [1, 1, .8, .6, .5], .06, True, True)
        y += pan((unit(s) + .16 * unit(rosin)) * e * g, p)
    return wet(norm(y), .35, .9)
def calm_pulse(r):
    n = N(4 * BAR)
    y = np.zeros((2, n))
    for b in range(4):
        for beat, g in [(0, 1), (2.5, .35 if b % 2 else 0)]:
            m = N(1.6)
            f = 36.7 * (1 + .5 * np.exp(-tt(m) / .03))
            k = np.sin(2 * np.pi * np.cumsum(f) / SR) * decay(m, 1.1) * np.clip(tt(m) / .006, 0, 1)
            fr, a = plate(r, 1.6, .9, .02, 40, 1600)
            tap = unit(resonate(pulse(m, .004), fr, a, damp(fr, 1.0, 400)))
            add(y, pan(k + .22 * tap, 0), (b * 4 + beat) * BEAT + .004, g, True)
    return wet(norm(y), .8, .3)

def drum(r, kind):
    m = N(2.6)
    if kind == 'tank':       # empty tank, felt mallet
        f0 = r.uniform(57, 60)
        y = resonate(pulse(m, .006), f0 * np.array([1, 1.59, 2.14, 2.3, 2.65, 2.92, 3.6]), [1, .6, .45, .3, .3, .2, .15], [1.3, .9, .7, .6, .5, .4, .3])
        return sat(unit(unit(y) + .5 * clunk(r, m, 0, .5, .003, 50, .3)), 1.8)
    if kind == 'plate':
        f, a = plate(r, 1.3, .8, .010, 110)
        return sat(unit(resonate(pulse(m, .0012) + pulse(m, .001, .021, .4), f, a, damp(f, 1.1, 1300))), 1.5)
    if kind == 'pipe':
        f = r.uniform(212, 218) * np.array([1, 2.756, 5.404, 8.93])
        return unit(resonate(pulse(m, .0007), f, [1, .7, .4, .2], damp(f, .9, 2500)))
    if kind == 'chain':
        x = np.zeros(m)
        for q in np.sort(r.uniform(0, .22, 11)): x += pulse(m, .0003, q, r.uniform(.2, 1))
        return unit(resonate(x, r.uniform(1400, 6500, 16), 1, .06))
    if kind == 'brush': return unit(bp(noise(m, r), 2200, 8000, 1) * decay(m, .16, .004) * np.clip(tt(m) / .02, 0, 1))
def pattern(r, bars, hits, gain, wetness):
    """hits: (bar, sixteenth, drum, level, pan). People are never exactly on the grid."""
    n = N(bars * BAR)
    y = np.zeros((2, n))
    kit = {}
    for i, (b, s, k, g, p) in enumerate(hits):
        kit.setdefault(k, [drum(r, k) for _ in range(4)])
        late = abs(r.normal(0, .006)) + .002
        add(y, pan(kit[k][i % 4], p), b * BAR + s * BEAT / 4 + late, g * r.uniform(.82, 1.08), True)
    return wet(norm(y), .8, wetness)
def work_perc(r):
    h = []
    for b in range(8):
        h += [(b, 0, 'tank', 1, 0), (b, 8, 'plate', .5, .2), (b, 6 if b % 2 else 10, 'tank', .55, -.1)]
        h += [(b, s, 'brush', .13 if s % 4 else .2, .35) for s in range(2, 16, 2)]
        if b % 2: h += [(b, 13, 'pipe', .22, -.5), (b, 15, 'pipe', .14, -.4)]
        if b % 4 == 3: h += [(b, 12, 'plate', .35, -.3), (b, 14, 'tank', .6, .1)]
        if b % 4 == 1: h += [(b, 4, 'chain', .22, .6)]
    return pattern(r, 8, h, 1, .28)
def work_bass(r):
    n = N(16 * BAR)
    y = np.zeros(n)
    roots = [26, 26, 26, 29, 22, 22, 22, 29, 31, 31, 31, 34, 26, 26, 33, 28]
    for b, root in enumerate(roots):
        for s, d, g in [(0, 3, 1), (3, 1.6, .6), (6, 3, .85), (10, 1.6, .6), (12, 2.4, .75)]:
            m = N(d * BEAT / 4 + .25)
            f = HZ(root + 12)
            ph = 2 * np.pi * f * tt(m)
            br = 5 + 9 * (.5 + .5 * np.sin(2 * np.pi * (b + s / 16) / 8))
            k = np.arange(1, 24)
            x = (np.sin(ph[:, None] * k + k * .7) / k ** .9 * np.exp(-k / br * (1 + 3 * np.minimum(tt(m) / .4, 1))[:, None])).sum(1)
            x += .8 * np.sin(ph / 2)
            x *= env(m, (0, 0), (.012, 1), (d * BEAT / 4, .55), (d * BEAT / 4 + .2, 0))
            add(y, x + .06 * unit(bp(noise(m, r), 400, 2500) * decay(m, .06)), b * BAR + s * BEAT / 4 + .003, g, True)
    y = sat(norm(y), 2.2)
    return y[None]
def danger(r):
    """Semitone rub over a galloping tank, with a slow metal roar every four bars."""
    n = N(8 * BAR)
    trem = np.zeros(n)
    m = N(BEAT / 2)
    for i in range(64): add(trem, env(m, (0, 0), (.03, 1), (BEAT / 4, .45), (BEAT / 2, 0)), i * BEAT / 2, 1 if i % 4 == 0 else .62, True)
    y = np.zeros((2, n))
    for note, g in [(50, .8), (51, .55), (57, .5), (63, .28), (62, .22)]:
        y += tone2(n, r, note, BOW, 16) * g * (.25 + .75 * trem) * wander(n, r, .3, .6, 1)
    y = norm(y) * .55
    for at, note in [(0, 26), (4, 27)]:
        x = spectral(n, r, HZ(note), [(k, 1 / k ** .6) for k in range(1, 30)], 14) * swell(n, at * BAR, 3 * BAR, .5, 2.3 * BAR)
        x = np.array([lp(np.tanh(2.5 * unit(x)), c, 2, True) for c in (700, 760)])
        y += .6 * norm(x)
    h = []
    for b in range(8):
        h += [(b, s, 'tank', g, 0) for s, g in [(0, .9), (2, .4), (3, .5), (6, .55), (8, .8), (10, .4), (11, .5), (14, .6)]]
        h += [(b, s, 'pipe', .10 if s % 4 else .17, .55 if s % 2 else -.55) for s in range(0, 16)]
        if b % 2: h += [(b, 12, 'plate', .4, .2)]
        if b % 4 == 3: h += [(b, 15, 'chain', .3, -.4)]
    return norm(y + .8 * pattern(r, 8, h, 1, .2))
def menu(r):
    """Title: the calm chords, a struck-bar line, and the yard's own metal turning over at the edges."""
    n = N(16 * BAR)
    y = np.zeros((2, n))
    for i, ch in enumerate(CHORDS):
        for j, note in enumerate(ch + [[69, 65, 62, 64][i]]):
            y += tone2(n, r, note, IRON, 12) * swell(n, (i * 4 - .5) * BAR, 5 * BAR, 1.4 * BAR, 1.3 * BAR) * [.8, .55, .4, .13][j]
    y = norm(np.array([lp(c, 1900, 1, True) for c in y])) * .62
    mel = [(0, 0, 62, 1), (0, 2, 69, .8), (1, 1, 65, .8), (2, 0, 64, .7), (4, 0, 62, .9), (4, 2, 70, .8), (5, 1, 69, .7), (6, 0, 65, .8), (8, 0, 67, .9), (8, 2, 74, .7),
           (9, 1, 70, .7), (10, 0, 69, .6), (12, 0, 64, .9), (12, 2, 69, .7), (13, 1, 72, .7), (14, 0, 69, .6), (14, 3, 57, .5)]
    for i, (b, q, note, g) in enumerate(mel):
        m = N(5)
        x = unit(chime(m, r, HZ(note), .004, 3.6, .003) + .25 * chime(m, r, HZ(note - 12), .004, 3.2, .005))
        add(y, pan(x, .3 * (-1) ** i), b * BAR + q * BEAT, .3 * g, True)
    for at in (3, 7, 11, 15):
        m = N(4.5)
        e = env(m, (0, 0), (1.2, 1), (2.6, .5), (3.2, 0))
        add(y, pan(unit(lp(groaning(r, m, r.uniform(26, 34), r.uniform(34, 46), 3, .016, e, 2), 700)), r.uniform(-.7, .7)), at * BAR, .13, True)
        k = drum(r, 'tank')
        add(y, pan(lp(k, 400), 0), at * BAR + 2 * BEAT, .22, True)
    return norm(wet(norm(y), .7, .55))
def sting(r, notes, tail, bad):
    n = N(8)
    y = np.zeros((2, n))
    for at, note, g in notes:
        m = N(6)
        x = chime(m, r, HZ(note), .004, 3.2, .0025)
        add(y, pan(unit(x), r.uniform(-.4, .4)), at * BEAT, .45 * g)
    for note, g in tail:
        y += .3 * g * norm(tone2(n, r, note, IRON, 12)) * env(n, (0, 0), (.9 if not bad else .3, 1), (3.5, .6), (7, 0))
    k = drum(r, 'tank')
    add(y, pan(k, 0), .004, .9)
    if bad:
        m = N(4)
        add(y, pan(unit(groaning(r, m, 40, 21, 3.4, .018, env(m, (0, .4), (.6, 1), (3, 0)), 2)), 0), .2, .45)
    else: add(y, pan(drum(r, 'plate'), .2), 2 * BEAT, .3)
    return fade(norm(wet(norm(y), .75, .5, False)), .001, 1.5)
def win(r): return sting(r, [(0, 62, 1), (.5, 69, .8), (1, 74, .9), (2, 78, .8), (2, 69, .5)], [(38, 1), (45, .8), (54, .55), (57, .4)], False)
def fail(r): return sting(r, [(0, 62, .8), (1, 58, .7), (2, 57, .7), (3, 51, .8)], [(26, 1), (38, .9), (39, .5), (45, .5)], True)

# name -> (function, bars, target loudness in LUFS, layer)
STEMS = {'mus_calm_drone': (calm_drone, 16, -29, 'calm'), 'mus_calm_bow': (calm_bow, 12, -29, 'calm'), 'mus_calm_pulse': (calm_pulse, 4, -31, 'calm'),
         'mus_work_perc': (work_perc, 8, -25, 'work'), 'mus_work_bass': (work_bass, 16, -28, 'work'), 'mus_danger': (danger, 8, -22, 'danger'), 'mus_menu': (menu, 16, -21, 'menu')}
STINGS = {'win': (win, 2, -17), 'fail': (fail, 2, -17)}
