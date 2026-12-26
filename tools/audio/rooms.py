"""Impulse responses: a box of image reflections, then a dense tail whose highs die first."""
from dsp import *

def room(name, size, t_low, t_high, sec, absorb, metal=0., early=1.):
    r = rng(name)
    n = N(sec)
    out = []
    size = np.array(size, float)
    src, base = size * [.31, .42, .63], size * [.56, .5, .37]
    order = 5
    for ch in (-1, 1):
        ear = base + [ch * .11, 0, 0]
        x = np.zeros(n)
        g = np.arange(-order, order + 1)
        for i in g:
            for j in g:
                for k in g:
                    m = np.array([i, j, k])
                    p = m * size + np.where(m % 2 == 0, src, size - src)
                    d = np.linalg.norm(p - ear)
                    s = int(d / 343 * SR)
                    b = abs(i) + abs(j) + abs(k)
                    if s < n and b: x[s] += absorb ** b / d * (1 if r.random() < .8 else -1)
        x = unit(lp(x, 9000, 1)) * early
        # tail in octave bands
        tail = np.zeros(n)
        for f in 125 * 2. ** np.arange(-1, 7):
            T = t_low / (1 + f / 900 * (t_low / t_high - 1) * .11)
            band = bp(noise(n, r), f / 1.42, min(f * 1.42, 22000), 2)
            tail += rms1(band) * decay(n, max(T, .05)) * (f / 500) ** -.12
        mix = np.linalg.norm(size) / 343
        tail *= np.clip(tt(n) / (mix * 2), 0, 1) ** 1.5
        y = x + unit(tail) * .35
        if metal:   # panels sing along
            f = np.sort(r.uniform(140, 2600, 46))
            y = y + metal * unit(resonate(np.r_[y[:N(.05)], np.zeros(n - N(.05))], f, r.normal(0, 1, 46), damp(f, t_low * 1.1, 2500)))
        out.append(hp(y, 60, 1))
    x = fade(np.array(out), .0005, sec * .2)
    return x / np.sqrt((x ** 2).sum() / 2)

def helmet():
    r = rng('helmet')
    n = N(.09)
    out = []
    for ch in range(2):
        x = np.zeros(n)
        for _ in range(26): x[N(.0006 + .012 * r.random() ** 1.6)] += r.normal() * .5
        f = np.array([310, 620, 890, 1240, 1710, 2380, 3150]) * r.uniform(.97, 1.03, 7)
        y = lp(x, 6000, 1) + .9 * unit(resonate(x, f, [1, .8, .7, .55, .4, .3, .2], damp(f, .055, 2500)))
        out.append(y * decay(n, .07))
    x = fade(np.array(out), .0003, .02)
    return x / np.sqrt((x ** 2).sum() / 2)

def small(): return room('small', [3.4, 2.4, 4.6], .85, .35, 1.1, .86, .5)
def hall(): return room('hall', [17, 11, 38], 4.2, 1.1, 4.2, .82, .25)
ALL = {'ir_small': small, 'ir_hall': hall, 'ir_helmet': helmet}
