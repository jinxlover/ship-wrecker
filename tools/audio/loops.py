"""Seamless loops. Every step works on a ring, so the end already leads into the start."""
from dsp import *
from sfx import buzz

def cyc(n, hz): return round(hz * n / SR) * SR / n        # nearest rate that fits the ring
def lfo(n, hz, ph=0.): return np.sin(2 * np.pi * cyc(n, hz) * tt(n) + ph)
def hum(n, r, f, parts, cents=6, drive=1.6): return sat(unit(spectral(n, r, f, parts, cents)), drive)
def harm(k, p=1.): return [(i, 1 / i ** p) for i in range(1, k + 1)]
def ring_hits(n, r, times, f, a, t60, w=.0008, amps=None):
    x = np.zeros(n)
    p = pulse(N(.05), w)
    for i, q in enumerate(times): add(x, p, q % (n / SR), 1 if amps is None else amps[i], True)
    return resonate(x, f, a, t60, True)

def laser_idle(r):
    n = N(6)
    y = hum(n, r, 100, [(1, .5), (2, 1), (3, .3), (4, .5), (6, .3), (8, .2), (12, .12)], 3) * .7
    fan = bp(tilt(n, r, 3), 200, 2600, 1, True)
    return unit(y + .5 * unit(fan) * (1 + .1 * lfo(n, 9)) + .12 * unit(spectral(n, r, 1370, [(1, 1), (1.51, .5), (2.24, .3)], 10)))
def _torch(r, n, bright):
    """Plasma column on metal: roaring gas, ragged current, droplets of slag leaving."""
    roar = bp(tilt(n, r, 2.5), 120, 2800 * bright, 1, True) * wander(n, r, 26, .6, 1.2)
    cur = bp(buzz(n, r, 120, .15, True), 700, 9000, 1, True) * wander(n, r, 11, .4, 1.2)
    slag = crackle(n, r, 130, .05, 1, .0005, True)
    return roar, cur, slag
def laser_seam(r):
    n = N(8)
    a, b, c = _torch(r, n, 1.4)
    y = .5 * unit(a) + .55 * unit(b) + .8 * unit(c)
    y += .28 * hum(n, r, 120, harm(24, .55), 10, 2.5) * wander(n, r, 9, .3, 1.1)
    y *= wander(n, r, 3.5, .62, 1.1)
    y += .3 * unit(resonate(a + b, [610, 940, 1530, 2480], [1, .8, .8, .5], .03, True, True))
    return sat(unit(y), 1.7)
def laser_plate(r):
    n = N(8)
    a, b, c = _torch(r, n, .8)
    f, g = plate(r, 1.8, 1.2, .008, 80)
    y = .8 * unit(a) + .4 * unit(b) + .55 * unit(c) + .5 * unit(resonate(a * wander(n, r, 5, .3, 1), f, g, damp(f, .5, 800), True, True))
    y = y * wander(n, r, 2.5, .6, 1.1) + .3 * hum(n, r, 60, harm(30, .5), 12, 2.5) * wander(n, r, 7, .3, 1.1)
    return sat(unit(y + .4 * unit(lp(tilt(n, r, 6), 110, 2, True))), 1.8)
def _body(r, n, size, h, f0):
    """The same cut felt through glove and bone: only what the metal carries."""
    a, b, _ = _torch(r, n, .5)
    f, g = plate(r, size, size * .66, h, 60, 1500)
    y = unit(resonate(lp(a, 900, 1, True) + .4 * lp(b, 1200, 1, True), f, g, damp(f, .35, 500), True, True))
    y += .6 * hum(n, r, f0, harm(9, .9), 16) * wander(n, r, 13, .6, 1.1)
    f = r.uniform(500, 1500, 8)
    return sat(unit(lp(y + .3 * unit(ring_hits(n, r, r.uniform(0, n / SR, int(n / SR * 7)), f, 1, .05)), 1900, 1, True)), 1.8)
def laser_seam_body(r): return _body(r, N(8), .9, .012, 120)
def laser_plate_body(r): return _body(r, N(8), 2.0, .010, 60)
def thruster(r):
    n = N(6)
    x = tilt(n, r, 1.5)
    y = unit(bp(x, 260, 6500, 1, True)) * wander(n, r, 30, .75, 1.1)
    y += .45 * unit(resonate(x, [410, 1230, 2050, 2900], [1, .7, .5, .3], .012, True, True))
    return unit(y + .5 * unit(lp(tilt(n, r, 5), 160, 2, True)))
def reel(r):
    """Tether winch: ratchet pawl over a loaded drum, line rasping through the guide."""
    n = N(6)
    k = int(cyc(n, 13) * 6)
    f, a = plate(r, .22, .16, .006, 40)
    y = unit(ring_hits(n, r, np.arange(k) * 6 / k + r.normal(0, .003, k), f, a, damp(f, .07, 2500), .0005, r.uniform(.5, 1, k)))
    w = hum(n, r, 172, harm(12, .8), 22) * wander(n, r, 7, .7, 1)
    rasp = bp(noise(n, r), 900, 5000, 1, True) * wander(n, r, 40, .2, 1)
    return sat(unit(.7 * y + .5 * w + .3 * unit(rasp)), 1.3)
def strain(r):
    """Metal under load, always about to move."""
    n = N(12)
    amp = wander(n, r, 1.6) ** 2.2
    x = stick(n, r, 22 + 46 * wander(n, r, .8), .12, amp, True) + .01 * noise(n, r) * amp
    f, a = plate(r, 2.6, 1.7, .014, 150, 10000)
    a = a / (1 + (f / 1800) ** 2)
    y = unit(resonate(lp(x, 1800, 1, True), f, a, damp(f, 1.3, 420), True))
    return sat(unit(y + .4 * unit(resonate(x, [213, 388, 655], [1, .6, .35], .1, True))), 1.9)

def _st(fn): return np.array([fn(0), fn(1)])
def suit(r):
    """Inside the helmet: pump, fan, the thin hiss of supply air, a tick from the regulator."""
    n = N(16)
    pump = spectral(n, r, 74, harm(8, 1.3), 9) * (1 + .25 * lfo(n, 2.25))
    pm = bp(noise(n, r), 180, 700, 1, True) * np.clip(lfo(n, 2.25), 0, 1) ** 2
    def ch(c):
        fan = bp(tilt(n, r, 4), 90, 3000, 1, True)
        y = .45 * unit(pump) + .8 * unit(fan) + .12 * unit(pm) + .1 * unit(hp(noise(n, r), 3500, 1, True)) * wander(n, r, .7, .6, 1)
        return y + .06 * unit(ring_hits(n, r, r.uniform(0, 16, 6), r.uniform(1100, 3000, 6), 1, .03))
    return _st(ch)
def room(r):
    """Pressurised compartment: ducts, transformer in the wall, loose fittings now and then."""
    n = N(18)
    h = spectral(n, r, 50, [(1, .5), (2, 1), (3, .35), (4, .5), (6, .25), (10, .1)], 4)
    def ch(c):
        d = resonate(tilt(n, r, 5), [61, 97, 148, 233, 371, 590], [1, 1, .8, .6, .4, .25], .12, True, True) * wander(n, r, .5, .7, 1.1)
        f, a = plate(r, .6, .4, .004, 30)
        k = ring_hits(n, r, r.uniform(0, 18, 7), f, a, damp(f, .35, 1100), .0012, r.uniform(.2, 1, 7))
        return .9 * unit(d) + .3 * unit(h) + .22 * unit(bp(tilt(n, r, 3), 300, 4500, 1, True)) + .1 * unit(k)
    return _st(ch)
def yard(r):
    """The breaking yard far off: engines, a hammer somewhere, plate dropped a kilometre away, all carried by the frame."""
    n = N(30)
    from rooms import hall
    ir = hall()
    eng = spectral(n, r, 33, harm(12, .7), 12) * wander(n, r, .3, .5, 1)
    hits = np.zeros(n)
    for g, k in [(1, 5), (.5, 9)]:
        for q in r.uniform(0, 30, k):
            f, a = plate(r, r.uniform(1.2, 3), 1.2, .012, 50, 1800)
            m = N(4)
            add(hits, unit(resonate(pulse(m, .006), f, a, damp(f, 2.4, 350))), q, g * r.uniform(.4, 1), True)
    base = 11.4
    f, a = plate(r, .8, .5, .02, 40, 2200)
    for k in range(9): add(hits, unit(resonate(pulse(N(1.5), .003), f, a, damp(f, .9, 500))), base + k * .52 + r.normal(0, .015), .3 * r.uniform(.7, 1), True)
    def ch(c):
        w = lp(conv(hits, ir[c], True), 900, 1, True)
        return .7 * unit(lp(tilt(n, r, 6), 260, 1, True) * wander(n, r, .4, .6, 1.1)) + .4 * unit(eng) + .7 * unit(w)
    return _st(ch)

def press_idle(r):
    n = N(8)
    y = .8 * hum(n, r, 49, harm(16, .8), 7) + .3 * unit(spectral(n, r, 392, [(1, 1), (2, .5), (3.02, .3)], 14)) * wander(n, r, 6, .6, 1)
    valve = bp(noise(n, r), 500, 4000, 1, True) * np.clip(lfo(n, .5) - .72, 0, 1) * 3
    return sat(unit(y + .4 * unit(lp(tilt(n, r, 5), 200, 1, True)) + .25 * unit(valve)), 1.4)
def press_run(r):
    n = N(10)
    f, a = plate(r, 1.9, 1.1, .012, 130, 12000)
    a = a / (1 + (f / 2400) ** 2)
    x = stick(n, r, 34 + 18 * wander(n, r, 1.5), .2, wander(n, r, 4, .3, 1), True)
    grind = resonate(x + .03 * noise(n, r), f, a, damp(f, .4, 500), True)
    y = .9 * unit(grind) + .5 * hum(n, r, 43, harm(18, .7), 14) * wander(n, r, 3, .6, 1)
    for _ in range(26):
        ff, aa = plate(r, r.uniform(.4, 1.5), .6, .006, 40)
        m = N(.9)
        add(y, unit(resonate(pulse(m, .0014), ff, aa, damp(ff, .4, 800))), r.uniform(0, 10), r.uniform(.12, .45), True)
    return sat(unit(y), 2.1)
def shop_idle(r):
    n = N(8)
    k = 44
    f, a = plate(r, .3, .1, .004, 30)
    y = .22 * unit(ring_hits(n, r, np.arange(k) * 8 / k + r.normal(0, .006, k), f, a, damp(f, .06, 1500), .001, r.uniform(.3, 1, k)))
    return unit(y + .6 * hum(n, r, 58, harm(10), 8) + .4 * unit(bp(tilt(n, r, 3), 250, 2400, 1, True)))
def shop_run(r):
    n = N(10)
    k = 104
    f, a = plate(r, .55, .14, .005, 50)
    y = .6 * unit(ring_hits(n, r, np.arange(k) * 10 / k + r.normal(0, .006, k), f, a, damp(f, .12, 1500), .0011, np.tile(r.uniform(.35, 1, 8), 13)))
    # servos: three arms with their own moves
    for j in range(3):
        f0 = [180, 290, 420][j]
        c = wander(n, r, .9)
        fr = f0 * (1 + 1.1 * c)
        ph = np.cumsum(fr) / SR; ph *= round(ph[-1]) / ph[-1]
        amp = np.clip(np.abs(np.gradient(lp(c, 6, 1, True))) * SR * .8, 0, 1)
        s = sum(np.sin(2 * np.pi * q * ph) * g for q, g in [(1, 1), (2, .5), (3, .4), (6, .2), (9, .12)])
        y += .2 * unit(s * amp * (1 + .3 * lp(noise(n, r), 150, 2, True) * 6))
    return sat(unit(y + .4 * unit(bp(tilt(n, r, 2), 300, 4500, 1, True)) + .35 * hum(n, r, 58, harm(12, .8), 10)), 1.4)
def vault_idle(r):
    n = N(12)
    sigh = bp(noise(n, r), 220, 2000, 1, True) * np.clip(lfo(n, 1 / 6), 0, 1) ** 3
    return unit(.6 * hum(n, r, 41, harm(7, 1.2), 8, 1.2) + .45 * unit(lp(tilt(n, r, 5), 320, 1, True)) + .35 * unit(sigh))
def vault_run(r):
    n = N(10)
    k = 9
    y = .6 * unit(ring_hits(n, r, np.arange(k) * 10 / k, [47, 83, 139, 260], [1, .7, .4, .2], [.2, .15, .1, .06], .009, r.uniform(.7, 1, k)))
    p = np.zeros(n)
    m = N(.5)
    for q in range(k): add(p, bp(noise(m, r), 300, 3600, 1) * env(m, (0, 0), (.02, 1), (.12, .4), (.5, 0)), q * 10 / k + .1, r.uniform(.6, 1), True)
    return unit(y + .4 * unit(p) + .5 * hum(n, r, 61, harm(8, 1.1), 12, 1.2) * wander(n, r, 1, .7, 1))
def ember(r):
    """Reactor heart: a slow beating chord of iron with something granular burning inside."""
    n = N(12)
    y = spectral(n, r, 55, [(1, 1), (1.5, .5), (2.02, .7), (2.97, .35), (4.1, .3), (5.4, .2), (7.3, .12)], 12)
    y = sat(unit(y), 2.2) * (.75 + .25 * lfo(n, 1.5))
    gr = resonate(crackle(n, r, 60, .05, 1, .002, True), [310, 720, 1180], [1, .6, .4], .05, True)
    return unit(y + .22 * unit(gr) + .25 * unit(bp(tilt(n, r, 4), 100, 1500, 1, True)) * wander(n, r, 5, .5, 1))
def coil(r):
    n = N(6)
    y = hum(n, r, 100, [(1, .7), (2, 1), (3, .5), (4, .6), (5, .3), (6, .4), (8, .25), (10, .2), (14, .12), (18, .08)], 4, 2.5)
    cor = bp(buzz(n, r, 100, .6, True), 2000, 9000, 1, True)
    return unit(y + .16 * unit(cor) * wander(n, r, 5, .4, 1))
def engine(r):
    """Ship's engine room still idling: big slow machine, pipes knocking."""
    n = N(16)
    y = hum(n, r, 27.5, harm(24, .55), 14, 2) * (1 + .3 * lfo(n, 4.5))
    f, a = plate(r, 1.4, .5, .009, 50, 2500)
    k = 9
    y += .3 * unit(ring_hits(n, r, r.uniform(0, 16, k), f, a, damp(f, .6, 700), .002, r.uniform(.3, 1, k)))
    return sat(unit(unit(y) + .5 * unit(lp(tilt(n, r, 5), 420, 1, True))), 1.3)
def fire(r):
    n = N(10)
    low = lp(tilt(n, r, 5), 420, 1, True) * wander(n, r, 7, .35, 1.2)
    mid = bp(noise(n, r), 350, 4200, 1, True) * wander(n, r, 13, .1, 1) ** 2
    pop = crackle(n, r, 16, .05, 1, .0014, True)
    return sat(unit(.9 * unit(low) + .5 * unit(mid) + .55 * unit(pop)), 1.5)
def leak(r):
    n = N(7)
    x = hp(noise(n, r), 1100, 1, True) * wander(n, r, 25, .7, 1.1)
    w = resonate(noise(n, r), [1830, 2790, 4300], [1, .6, .5], [.03, .02, .015], True, True) * wander(n, r, 3, .2, 1)
    return unit(unit(x) + .35 * unit(w) + .3 * unit(bp(tilt(n, r, 3), 200, 900, 1, True)))

# name -> (function, target loudness in LUFS, bus)
LOOPS = {f.__name__: (f, l, b) for f, l, b in [
    (laser_idle, -34, 'fx'), (laser_seam, -20, 'fx'), (laser_plate, -19, 'fx'), (laser_seam_body, -22, 'fx'), (laser_plate_body, -21, 'fx'), (thruster, -26, 'fx'), (reel, -28, 'fx'),
    (strain, -23, 'fx'), (suit, -39, 'ambience'), (room, -31, 'ambience'), (yard, -33, 'ambience'), (press_idle, -25, 'fx'), (press_run, -17, 'fx'), (shop_idle, -27, 'fx'),
    (shop_run, -20, 'fx'), (vault_idle, -29, 'fx'), (vault_run, -22, 'fx'), (ember, -21, 'fx'), (coil, -24, 'fx'), (engine, -24, 'fx'), (fire, -20, 'fx'), (leak, -22, 'fx')]}
