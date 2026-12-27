"""One-shot sounds. Each function takes (r, v) = random stream and variant index, and returns mono audio."""
from dsp import *

# ---------------------------------------------------------------- struck things
def strike(r, n, f, a, t60, width, chatter=0, spread=.05, skin=.25, skinband=(700, 6000)):
    """Something lands: main contact, optional chatter as it settles, and the scuff of the touching skins."""
    x = pulse(n, width, .002)
    for k in range(chatter):
        x += pulse(n, width * r.uniform(.6, 1.1), .002 + spread * (1 - .62 ** (k + 1)) / .38 * r.uniform(.8, 1.2), .55 ** (k + 1) * r.uniform(.5, 1.2))
    y = unit(resonate(x, f, a, t60))
    s = bp(noise(n, r), *skinband) * S.lfilter([1], [1, -np.exp(-1 / (.006 * SR))], x)
    return y + skin * unit(s)

LV = {'l': 0, 'm': 1, 'h': 2}
def metal_hit(r, lv, base, knee, h, size, wmul=1., rattle=.0, drive=1.5):
    dur = [.9, 1.7, 3.1][lv]
    size = size * [.42, .75, 1][lv]
    n = N(dur)
    f, a = plate(r, size * r.uniform(.9, 1.1), size * r.uniform(.55, .75), h * r.uniform(.92, 1.08), [70, 120, 170][lv])
    t = damp(f, base * [.5, .8, 1.15][lv], knee) * r.uniform(.6, 1.3, len(f))
    y = strike(r, n, f, a, t, [.0006, .0011, .0021][lv] * wmul, [1, 2, 4][lv], [.03, .05, .09][lv], [.3, .25, .2][lv])
    if lv:  # weight: the whole body jolts
        lo = resonate(pulse(n, .007, .002), [r.uniform(46, 62), r.uniform(84, 118), r.uniform(140, 190)], [1, .8, .5], [.22, .3, .25])
        y += unit(lo) * [0, .5, .9][lv]
    if rattle and lv:
        ff, aa = plate(r, .5, .3, .003, 40)
        x = np.zeros(n)
        for q in r.uniform(.03, .45, 5 * lv): x += pulse(n, .0005, q, r.uniform(.1, .6) * np.exp(-q * 4))
        y += rattle * unit(resonate(x, ff, aa, damp(ff, .16, 2500)))
    return sat(unit(y), drive)
def hit_paint(r, v, lv): return metal_hit(r, lv, .55, 900, .005, 1.5, 1.7, .25)
def hit_steel(r, v, lv): return metal_hit(r, lv, 2.6, 1900, .011, 1.9, .9, .12)
def hit_tank(r, v, lv):
    """A shell with air inside: plate modes over a few slow, booming cavity modes."""
    y = metal_hit(r, lv, 2.0, 1100, .006, 1.7, 1.2, 0, 1.2)
    n = len(y)
    f0 = r.uniform(92, 124) * [1.7, 1.2, 1][lv]
    f = f0 * np.array([1, 1.73, 2.31, 2.9, 3.74, 4.6, 5.3]) * r.uniform(.985, 1.015, 7)
    c = resonate(pulse(n, .0028, .002) + .02 * noise(n, r) * decay(n, .05), f, [1, .9, .7, .6, .4, .3, .2], damp(f, [.7, 1.3, 2.4][lv], 700))
    return sat(unit(.55 * y + .95 * unit(c)), 1.3)
def hit_glass(r, v, lv):
    n = N([.5, .9, 1.7][lv])
    f = np.sort(r.uniform(1100, 1500) * np.array([1, 1.59, 2.14, 2.65, 2.92, 3.5, 4.2, 5.1, 5.9, 6.8]) * r.uniform(.97, 1.03, 10))
    y = strike(r, n, f, r.uniform(.3, 1, 10) * np.linspace(1, .25, 10), damp(f, .5, 3000), .0005, 1, .02, .2, (2500, 11000))
    y += .5 * unit(resonate(pulse(n, .003, .002), r.uniform(230, 420, 4), 1, .07))
    if lv:
        g = np.zeros(n)
        for q in .012 + r.exponential([0, .12, .26][lv], [0, 9, 46][lv]):
            m = N(.12)
            ff = r.uniform(2200, 9500, 4)
            add(g, resonate(pulse(m, .0003), ff, r.uniform(.2, 1, 4), r.uniform(.015, .09, 4)), q, r.uniform(.1, 1) ** 2)
        crash = bp(noise(n, r), 1800, 12000) * decay(n, .16 * lv, .003) + .6 * crackle(n, r, 260, t=.0005) * decay(n, .5 * lv, .003)
        y = y * .6 + unit(g) * .55 + unit(crash) * .45 * lv / 2
    return unit(y)
def hit_rubber(r, v, lv):
    n = N([.28, .4, .6][lv])
    f = r.uniform([95, 72, 50][lv], [130, 95, 66][lv]) * np.array([1, 1.62, 2.4, 3.7])
    y = resonate(pulse(n, [.005, .008, .012][lv], .002), f, [1, .6, .35, .15], [.12, .08, .05, .03])
    s = lp(noise(n, r), [1500, 1100, 800][lv]) * decay(n, .09) * np.minimum(tt(n) / .004, 1)
    return sat(unit(unit(y) + .3 * unit(s)), 1.6)
def hit_wood(r, v, lv):
    n = N([.35, .55, .95][lv])
    f = r.uniform(170, 240) * [1.5, 1.1, .85][lv] * np.array([1, 1.71, 2.45, 3.3, 4.1, 5.2, 6.7, 8.3, 10.1]) * r.uniform(.96, 1.04, 9)
    y = strike(r, n, f, np.linspace(1, .15, 9) * r.uniform(.6, 1.2, 9), damp(f, .17, 900), .0014, 1 + lv, .035, .22, (500, 3500))
    x = np.zeros(n)
    for q in r.uniform(.03, .3, 3 + 5 * lv): x += pulse(n, .001, q, r.uniform(.1, .5))
    y += (.22 + .15 * lv) * unit(resonate(x, r.uniform(300, 1900, 9), 1, .05))   # the load inside shifts
    if lv == 2: y += .35 * unit(crackle(n, r, 60, t=.0015) * decay(n, .4))
    return sat(unit(y), 1.4)

def bump_soft(r, v):
    """Glove or boot against the hull, heard from inside the suit."""
    n = N(.45)
    y = unit(resonate(pulse(n, .009, .002), [r.uniform(58, 75), r.uniform(110, 150), 260], [1, .6, .2], [.12, .09, .05]))
    cloth = bp(noise(n, r), 300, 2600) * env(n, (0, 0), (.006, 1), (.05, .3), (.2, 0))
    return sat(unit(y + .22 * unit(cloth)), 1.5)
def bump_hard(r, v):
    n = N(1.1)
    y = bump_soft(r, v)
    out = np.zeros(n); add(out, y)
    f, a = plate(r, 1.6, 1.1, .007, 70)
    out += .55 * unit(resonate(pulse(n, .0022, .002) + pulse(n, .001, .05, .3), f, a, damp(f, .7, 900)))
    f = r.uniform(900, 3000, 7)
    out += .2 * unit(resonate(pulse(n, .0008, .012) + pulse(n, .0008, .07, .5), f, 1, .05))   # buckles and tank valve
    return sat(unit(out), 1.6)
def hurt(r, v):
    n = N(1.0)
    y = np.zeros(n); add(y, bump_hard(r, v), 0, .8)
    grunt = stick(n, r, np.linspace(118, 82, n) * r.uniform(.94, 1.06), .05)
    form = resonate(lp(grunt, 900) + .1 * noise(n, r), [430, 880, 2350], [1, .6, .15], [.018, .015, .01], drive=True)
    y += .5 * unit(lp(form, 2600) * env(n, (0, 0), (.05, 0), (.08, 1), (.2, .6), (.36, 0)))
    hiss = bp(noise(n, r), 1800, 7000) * env(n, (0, 0), (.02, .7), (.12, .3), (.9, 0))
    return sat(unit(y + .16 * unit(hiss)), 1.5)

# ---------------------------------------------------------------- cutting
def shot(r, v):
    """The cutter fires one flat blade: current dumps in a hard crack, the housing kicks the glove, slag sizzles out.
    The bite sits below 4 kHz and the tail falls fast, so shots 0.28 s apart stay separate and do not grate."""
    n = N(.8)
    # crack: capacitor bank through an arc gap, three uneven strikes inside 14 ms
    e = decay(n, .035, .002) + .55 * decay(n, .05, .002 + r.uniform(.004, .007)) + .35 * decay(n, .06, .002 + r.uniform(.010, .014))
    gap = resonate(bp(noise(n, r), 350, 7500, 1) * e, r.uniform(.94, 1.06) * np.array([640, 1130, 1720, 2650]), [1, .9, .7, .4], [.022, .018, .014, .010], drive=True)
    crack = unit(gap) + .5 * unit(bp(noise(n, r), 700, 6500, 1) * e)
    # thump: recoil in a heavy housing, pitch sagging as the coil empties
    f = r.uniform(48, 54) * (1 + 1.5 * np.exp(-tt(n) / .016))
    t = np.clip((tt(n) - .002) / .003, 0, 1)
    thump = np.sin(2 * np.pi * np.cumsum(f) / SR) * decay(n, .26, .002) * t
    ff, aa = plate(r, .34, .2, .009, 36, 4500)
    case = resonate(pulse(n, .0016, .003), ff, aa, damp(ff, .16, 1100))
    # discharge: a buzz that drops as the charge drains
    q = np.cumsum(np.exp(-tt(n) / .09) * r.uniform(330, 390) + 70) / SR
    drain = sat(np.sin(2 * np.pi * q) + .5 * np.sin(4 * np.pi * q + 1), 3) * (1 + .5 * lp(noise(n, r), 500) * 3) * decay(n, .19, .002) * t
    # tail: slag and cooling edge
    s = env(n, (0, 0), (.015, .3), (.05, 1), (.16, .45), (.42, .1), (.72, 0))
    sizzle = unit(crackle(n, r, 420, .05, 1, .0006) * s) + .5 * unit(bp(noise(n, r), 1400, 6000, 1) * s * (.3 + wander(n, r, 40)))
    y = 1.1 * unit(crack) + .72 * thump + .4 * unit(case) + .32 * unit(lp(drain, 2400, 1)) + .24 * unit(sizzle)
    return sat(unit(lp(y, 9000, 1)), 1.9)
def reload(r, v):
    """Ready again: a coil whine running up into a small detent."""
    n = N(.24)
    c = np.clip(tt(n) / .12, 0, 1)
    y = .35 * unit(servo(r, n, 520, 1050 * r.uniform(.96, 1.04), c ** .7) * env(n, (0, 0), (.03, .4), (.11, 1), (.13, 0)))
    return unit(lp(y + .8 * clunk(r, n, .125, .07, .0004, 175, .04), 5000, 1))
def tink(r, v):
    """Hot metal shrinking: one or two dry ticks with a tiny ring."""
    n = N(.4)
    f = np.sort(r.uniform(1500, 6500, 7))
    x = pulse(n, .0002, .002)
    if v % 2: x += pulse(n, .0002, r.uniform(.05, .13), r.uniform(.3, .8))
    return unit(resonate(x, f, r.uniform(.3, 1, 7), r.uniform(.03, .22, 7)))
def cut_weld(r, v):
    """A clamp lets go: a sharp crack, the bracket's clang, stored strain dumping into the plate, a hiss of cooling."""
    n = N(1.9)
    f, a = plate(r, .42, .2, .012, 60)
    y = strike(r, n, f, a, damp(f, .8, 2600), .0005, 3, .07, .4, (1200, 9000))
    f2, a2 = plate(r, 2.1, 1.4, .009, 120)
    y = unit(y) + .8 * unit(resonate(pulse(n, .003, .004), f2, a2, damp(f2, 1.3, 1000)))
    y += .9 * unit(resonate(pulse(n, .008, .003), [54, 97, 151], [1, .7, .4], [.25, .2, .15]))
    y += .35 * unit(crackle(n, r, 160, t=.0004) * decay(n, .35, .004))
    y += .1 * unit(hp(noise(n, r), 3000) * env(n, (0, 0), (.02, 1), (.3, .35), (1.3, 0)))
    return sat(unit(y), 1.9)
def cut_plug(r, v):
    """A collar or plug parts: ratchet teeth, a short breath of pressure, a heavy ring dropping free."""
    n = N(1.3)
    y = np.zeros(n)
    f, a = plate(r, .22, .16, .01, 40)
    x = np.zeros(n)
    for k in range(4): x += pulse(n, .0004, .002 + k * r.uniform(.022, .032), .4 + .2 * k)
    y += .8 * unit(resonate(x, f, a, damp(f, .22, 3000)))
    at = .13
    ring = r.uniform(300, 380) * np.array([1, 2.71, 5.15, 8.3, 12.1])
    y += unit(resonate(pulse(n, .0009, at) + pulse(n, .0008, at + .11, .35) + pulse(n, .0008, at + .17, .2), ring, [1, .9, .6, .4, .2], damp(ring, .9, 2500)))
    y += .7 * unit(resonate(pulse(n, .007, at), [70, 128], [1, .5], [.2, .12]))
    y += .28 * unit(bp(noise(n, r), 900, 7000) * env(n, (0, 0), (at, 0), (at + .01, 1), (at + .12, .25), (at + .5, 0)))
    return sat(unit(y), 1.6)

def strain(r, n, r0, r1, size, thick, amp, ring=1.4, rough=.3, count=120):
    """Loaded plate giving way: stick-slip at a gliding rate, sung through the plate's own modes."""
    t = np.linspace(0, 1, n)
    rate = r0 * (r1 / r0) ** t * (1 + .22 * (wander(n, r, 1.7) - .5) + .1 * (wander(n, r, 7) - .5))
    x = stick(n, r, rate, .09, amp)
    x = x + rough * .03 * noise(n, r) * amp * (.3 + S.lfilter([1], [1, -np.exp(-1 / (.004 * SR))], x))
    f, a = plate(r, size, size * .62, thick, count, 12000)
    y = resonate(lp(x, 2200, 1), f, a / (1 + (f / 2600) ** 2), damp(f, ring, 420))
    horn = r.uniform(170, 420, 3) * np.array([1, 2.1, 3.7])   # a few modes dominate, which gives each groan its voice
    y = unit(y) + .5 * unit(resonate(lp(x, 1500, 1), horn, [1, .5, .25], [.12, .09, .05]))
    return y
def creak(r, v):
    d = r.uniform(1.0, 2.0)
    n = N(d + .7)
    amp = env(n, (0, 0), (d * .15, .5), (d * .55, 1), (d * .8, .5), (d, 0)) * (.4 + .6 * wander(n, r, 6))
    a, b = r.uniform(28, 60), r.uniform(60, 150)
    if v % 2: a, b = b, a
    return sat(unit(hp(strain(r, n, a, b, 1.5, .012, amp, .5), 70)), 2.)
def groan(r, v):
    d = r.uniform(2.6, 3.8)
    n = N(d + 1.6)
    amp = env(n, (0, 0), (d * .3, .7), (d * .6, 1), (d, 0)) * (.55 + .45 * wander(n, r, 2.5))
    y = strain(r, n, r.uniform(30, 44), r.uniform(20, 30) if v % 2 else r.uniform(48, 70), 3.4, .016, amp, 2.0, .2, 160)
    low = spectral(n, r, r.uniform(41, 55), [(1, 1), (2.03, .6), (3.1, .4), (4.4, .25)], 45) * amp
    return sat(unit(hp(unit(y) + .4 * unit(low), 35)), 2.2)
def slice_(r, heavy):
    """A plate comes apart: tearing crack, long groan, then the freed sheet rings."""
    n = N(4.4 if heavy else 2.6)
    s = 2.8 if heavy else 1.5
    f, a = plate(r, s, s * .6, .010 if heavy else .006, 170)
    y = unit(resonate(pulse(n, .0016, .002) + pulse(n, .001, .05, .5) + pulse(n, .001, .085, .3), f, a, damp(f, 3.4 if heavy else 1.6, 1100)))
    d, g = (1.9, N(3.6)) if heavy else (.8, N(1.7))
    amp = env(g, (0, .6), (.2, 1), (d * .8, .45), (d, 0))
    add(y, fade(unit(strain(r, g, r.uniform(80, 110), r.uniform(20, 28), s, .012, amp, 1.4)), .001, .4), .03, .8)
    tear = bp(noise(n, r) * (.3 + crackle(n, r, 500, .2, 1, .002) ** 2), 500, 7000) * decay(n, .45 if heavy else .25, .002)
    y += .45 * unit(tear)
    y += (.9 if heavy else .5) * unit(resonate(pulse(n, .011, .003), [43, 71, 118], [1, .8, .4], [.5, .35, .2]))
    # sheet wobble: the ring sways as the plate flexes
    y *= 1 + .25 * np.sin(2 * np.pi * r.uniform(3, 5) * tt(n)) * np.clip(tt(n) * 2, 0, 1)
    return sat(unit(y), 1.9)
def slice_l(r, v): return slice_(r, False)
def slice_h(r, v): return slice_(r, True)

# ---------------------------------------------------------------- handling
def servo(r, n, f0, f1, curve=None, grit=.4):
    """Small geared motor: whine locked to a buzzing gear mesh, never quite steady."""
    c = np.linspace(0, 1, n) if curve is None else curve
    f = (f0 + (f1 - f0) * c) * (1 + .012 * (wander(n, r, 30) - .5))
    ph = 2 * np.pi * np.cumsum(f) / SR
    y = sum(g * np.sin(k * ph + r.uniform(0, 6)) for k, g in [(1, 1), (2, .5), (3, .42), (5, .2), (7.03, .16), (11.1, .1)])
    y *= 1 + grit * lp(noise(n, r), 180) * 6
    return bp(y + .5 * bp(noise(n, r), 1500, 5000) * (1 + .6 * np.sin(ph / 4)), 180, 6500, 1)
def clunk(r, n, at, size=.3, w=.0014, low=80, ring=.25):
    f, a = plate(r, size, size * .7, .012, 45)
    x = pulse(n, w, at)
    return unit(resonate(x, f, a, damp(f, ring, 1800))) + .8 * unit(resonate(pulse(n, .006, at), [low, low * 1.83], [1, .5], [.14, .1]))
def grab(r, v):
    """Magnetic grapple bites: coil snap, plate thud, brief hum as the field takes hold."""
    n = N(.95)
    y = clunk(r, n, .012, .35, .0011, 74) + .35 * unit(crackle(n, r, 300, t=.0003) * decay(n, .05))
    hum = sat(spectral(n, r, 98, [(k, 1 / k) for k in range(1, 14)], 8), 1.5) * env(n, (0, 0), (.02, 1), (.2, .5), (.8, 0))
    return sat(unit(y + .3 * unit(hum) + .1 * unit(servo(r, n, 500, 900) * env(n, (0, 0), (.03, 1), (.22, 0)))), 1.6)
def grab_off(r, v):
    n = N(.6)
    y = clunk(r, n, .004, .22, .0009, 105, .16)
    hum = spectral(n, r, 82, [(k, 1 / k) for k in range(1, 10)], 20) * decay(n, .2)
    return sat(unit(.8 * y + .4 * unit(hum)), 1.4)
def tether(r, v):
    """Harpoon line: gas pop, line whipping out, hook clang, then the wire twangs taut."""
    n = N(1.5)
    y = .6 * unit(bp(noise(n, r), 250, 5000) * decay(n, .07, .002))
    y += .5 * unit(bp(noise(n, r) * (1 + np.sign(np.sin(2 * np.pi * np.cumsum(np.linspace(210, 90, n)) / SR))), 1200, 6000) * env(n, (0, 0), (.01, .8), (.16, .5), (.19, 0)))
    at = .19 + r.uniform(0, .03)
    y += .9 * clunk(r, n, at, .24, .0006, 95, .5)
    w = r.uniform(118, 150)
    k = np.arange(1, 22)
    x = pulse(n, .0009, at + .02) + .5 * pulse(n, .0008, at + .055)
    y += .55 * unit(resonate(x, w * k * np.sqrt(1 + .0016 * k * k), 1 / k ** .7, .75 / (1 + k * .12)))
    return sat(unit(y), 1.6)
def tether_off(r, v):
    n = N(.8)
    k = np.arange(1, 18)
    y = clunk(r, n, .003, .16, .0005, 120, .2) * .8
    y += .5 * unit(resonate(pulse(n, .0008, .004), r.uniform(150, 190) * k * np.sqrt(1 + .002 * k * k), 1 / k, .3 / (1 + k * .15)))
    y += .35 * unit(bp(noise(n, r), 900, 5000) * env(n, (0, 0), (.03, 0), (.08, 1), (.4, 0)) * (1 + .7 * np.sign(np.sin(2 * np.pi * np.cumsum(np.linspace(40, 130, n)) / SR))))
    return sat(unit(y), 1.4)
def shove(r, v):
    n = N(.7)
    y = unit(resonate(pulse(n, .014, .004), [r.uniform(44, 52), 83, 140], [1, .6, .3], [.24, .15, .1]))
    y += .4 * unit(bp(noise(n, r), 220, 2200) * env(n, (0, 0), (.02, 1), (.09, .4), (.45, 0)))
    f, a = plate(r, 1.2, .8, .009, 50)
    return sat(unit(y + .25 * unit(resonate(pulse(n, .003, .01), f, a, damp(f, .4, 700)))), 1.7)
def puff_on(r, v):
    """Cold-gas jet opens: solenoid tick, then the nozzle fills."""
    n = N(.42)
    y = bp(noise(n, r), 350, 7500, 1) * env(n, (0, 0), (.006, 0), (.014, 1), (.06, .55), (.4, 0))
    y = unit(y + .5 * peak(y, r.uniform(1100, 1700), 3, 8))
    return unit(y + .5 * clunk(r, n, .003, .08, .0003, 170, .04))
def puff_off(r, v):
    n = N(.35)
    y = bp(noise(n, r), 500, 5000, 1) * env(n, (0, .7), (.02, .45), (.12, .12), (.33, 0))
    return unit(unit(y) * .7 + .6 * clunk(r, n, .004, .07, .0003, 190, .035))

# ---------------------------------------------------------------- switches
def valve(r, v):
    """Hand wheel: three stiff quarter-turns squealing on a dry thread, then the gate seats."""
    n = N(1.5)
    amp = np.zeros(n)
    for k in range(3): amp += np.exp(-((tt(n) - .14 - k * .3) / .085) ** 2) * (1 - .2 * k)
    sq = stick(n, r, r.uniform(190, 260) * (1 + .5 * amp), .04, amp)
    f = r.uniform(700, 2600, 8)
    y = .45 * unit(resonate(sq, f, r.uniform(.3, 1, 8), .035)) + .25 * unit(bp(noise(n, r), 400, 3500) * amp)
    return sat(unit(y + clunk(r, n, 1.0, .26, .0012, 88, .45)), 1.5)
def breaker(r, v):
    """Knife switch the size of an arm: spring load, slam, contact snap, panel rattle."""
    n = N(1.3)
    y = .3 * clunk(r, n, .004, .12, .0006, 150, .06)
    at = .15
    y += clunk(r, n, at, .4, .0008, 66, .4) + .5 * clunk(r, n, at + .034, .2, .0006, 110, .2)
    y += .35 * unit(crackle(n, r, 900, t=.0003) * env(n, (0, 0), (at, 0), (at + .002, 1), (at + .06, 0)))
    y += .3 * unit(spectral(n, r, 100, [(k, 1 / k ** .8) for k in range(1, 20)], 6) * env(n, (0, 0), (at, 0), (at + .01, 1), (at + .3, .15), (1.25, 0)))
    f, a = plate(r, .9, .6, .003, 60)
    x = sum(pulse(n, .0008, at + q, .5) for q in r.uniform(.02, .2, 5))
    return sat(unit(y + .3 * unit(resonate(x, f, a, damp(f, .3, 900)))), 1.8)
def geiger(r, v):
    """One count on a dose meter: a dry tick from a paper cone the size of a coin."""
    n = N(.05)
    return unit(resonate(pulse(n, .00022, .002), [r.uniform(1750, 1950), r.uniform(3100, 3500), 5200], [1, .7, .35], [.006, .004, .002]))
def door(r, v):
    """Pressure door: latch, laboured servo with rolling track, end stop."""
    n = N(1.9)
    y = .7 * clunk(r, n, .004, .2, .0008, 105, .15)
    c = env(n, (0, 0), (.25, .85), (1.0, 1), (1.25, .2), (1.9, 0))
    amp = env(n, (0, 0), (.08, 0), (.16, 1), (1.1, .85), (1.22, 0))
    y += .33 * unit(servo(r, n, 130, 330, c) * amp)
    f, a = plate(r, 2, 1.1, .01, 90)
    roll = lp(noise(n, r), 300) * (.5 + wander(n, r, 14)) + .3 * stick(n, r, 21, .2)
    y += .45 * unit(resonate(roll * amp, f, a, damp(f, .3, 500)))
    y += clunk(r, n, 1.22, .5, .002, 62, .5)
    y += .16 * unit(bp(noise(n, r), 1500, 8000) * env(n, (0, 0), (1.22, 0), (1.24, 1), (1.7, 0)))
    return sat(unit(y), 1.6)
def latch(r, v):
    n = N(.6)
    y = .5 * clunk(r, n, .003, .1, .0004, 160, .08) + clunk(r, n, .07 + r.uniform(0, .02), .2, .0007, 98, .22)
    return sat(unit(y), 1.5)

# ---------------------------------------------------------------- air, fuel, power
def pipe(r, x, f0, sec, mix=.5):
    """The pipe the gas leaves through colours it."""
    k = np.arange(1, 9)
    return unit(x) + mix * unit(resonate(x, f0 * (2 * k - 1) * r.uniform(.98, 1.02, 8), 1 / k ** .5, sec / k ** .5, drive=True))
def vent(r, v):
    n = N(3.2)
    e = env(n, (0, 0), (.05, 0), (.075, 1), (.5, .75), (1.8, .3), (3.2, 0)) ** 1.3
    x = bp(noise(n, r), 250, 9000, 1) * e * (.75 + .5 * wander(n, r, 22))
    y = pipe(r, x, r.uniform(130, 210), .02, .7) + .25 * unit(lp(noise(n, r), 130) * e)
    return sat(unit(y + .8 * clunk(r, n, .04, .16, .0006, 100, .2)), 1.3)
def leak_burst(r, v):
    """A seam starts to pass air: spit, whistle, hiss."""
    n = N(1.8)
    e = env(n, (0, 0), (.004, 1), (.12, .5), (1.8, 0))
    x = hp(noise(n, r), 900, 1) * e
    w = r.uniform(1500, 2500)
    wh = resonate(noise(n, r) * e, [w, w * 1.52, w * 2.3], [1, .5, .3], [.03, .02, .02], drive=True)
    return unit(unit(x) + .4 * unit(wh * (.5 + wander(n, r, 9))) + .4 * unit(lp(noise(n, r), 300) * decay(n, .2)))
def burst(r, v):
    """Explosive decompression: panel crack, the room's air leaving in one long falling rush, things carried with it."""
    n = N(4.2)
    f, a = plate(r, 2.6, 1.7, .008, 150)
    y = .8 * unit(resonate(pulse(n, .0014, .002) + pulse(n, .001, .03, .6), f, a, damp(f, 1.4, 900)))
    rush = np.zeros(n)
    for lo, hi, T, g in [(40, 160, 2.6, 1), (160, 600, 2.0, .9), (600, 2200, 1.3, .8), (2200, 9000, .8, .7)]:
        rush += g * rms1(bp(noise(n, r), lo, hi)) * decay(n, T, .002) * (.7 + .6 * wander(n, r, 11))
    y += 1.1 * unit(rush) * np.clip(tt(n) / .012, 0, 1)
    y += .9 * unit(resonate(pulse(n, .016, .002), [31, 47, 78], [1, .9, .5], [.7, .5, .3]))
    for _ in range(9):
        q = r.uniform(.1, 1.4)
        m = N(.7); ff, aa = plate(r, r.uniform(.15, .5), .2, .006, 25)
        add(y, unit(resonate(pulse(m, .0008), ff, aa, damp(ff, .5, 2000))), q, r.uniform(.08, .28) * np.exp(-q * .8))
    return sat(unit(y), 2.2)
def ignite(r, v):
    """Fuel catches: a tick, a soft whump, then flame gulping air."""
    n = N(2.0)
    y = .3 * unit(crackle(n, r, 700, t=.0003) * decay(n, .09))
    at = .05
    e = env(n, (0, 0), (at, 0), (at + .07, 1), (.35, .5), (1.2, .18), (2, 0))
    y += unit(lp(tilt(n, r, 4), 520, 1) * e) * 1.0
    y += .45 * unit(bp(noise(n, r), 300, 3500, 1) * e ** 1.5 * (.3 + wander(n, r, 16)))
    return sat(unit(y + .8 * unit(resonate(pulse(n, .03, at), [38, 57], [1, .6], [.35, .25]))), 1.8)
def explosion(r, near):
    n = N(5.2)
    y = np.zeros(n)
    for lo, hi, T, g, a in [(24, 70, 4.2, 1.1, .004), (70, 200, 3.0, 1.0, .003), (200, 700, 1.6, .9, .002), (700, 2500, .8, .75, .001), (2500, 11000, .42, .6, .0005)]:
        if not near: g, a, T = g * (300 / max(300, lo * 1.3)) ** 1.7, a * 22 + .02, T * 1.15
        b = rms1(bp(noise(n, r), lo, hi, 2)) * decay(n, T, .002) * np.clip((tt(n) - .002) / a, 0, 1)
        # second pressure wave and turbulence
        b *= .6 + .8 * wander(n, r, 9)
        y += g * b + g * .4 * np.roll(b, N(.11)) * (tt(n) > .11)
    t = tt(n)
    f = 30 + 62 * np.exp(-t / .07)
    y = unit(y) + (.9 if near else .5) * np.sin(2 * np.pi * np.cumsum(f) / SR) * decay(n, 1.1, 0) * np.clip(t / .004, 0, 1)
    if near:
        y[:N(.02)] += noise(N(.02), r) * decay(N(.02), .02) * .8
        y = sat(unit(y), 4.5)
        for _ in range(20):   # wreckage
            q = .25 + r.exponential(.7)
            m = N(.9); ff, aa = plate(r, r.uniform(.15, .8), .3, .006, 30)
            add(y, unit(resonate(pulse(m, .0011), ff, aa, damp(ff, .7, 1500))), q, r.uniform(.05, .22) * np.exp(-q * .5))
    else: y = sat(unit(lp(y, 900, 1)), 1.8)
    return unit(hp(y, 24))
def boom_near(r, v): return explosion(r, True)
def boom_far(r, v): return explosion(r, False)

def buzz(n, r, f=100, gate=.5, circ=False):
    """Mains-driven arc: strikes twice a cycle and dies at every zero crossing, never the same twice."""
    t = tt(n)
    k = round(f * n / SR) * SR / n if circ else f
    s = np.abs(np.sin(np.pi * k * t + .4 * (wander(n, r, 40) if circ else lp(noise(n, r), 30) * 5)))
    g = np.clip((s - gate) / (1 - gate), 0, 1) ** .7
    i = np.minimum((t * k).astype(int), int(k * n / SR))
    return noise(n, r) * g * r.lognormal(0, .5, i.max() + 1)[i]
def arcy(n, r, e, body=1.):
    y = unit(bp(buzz(n, r, 100, .45) * e, 500, 9000, 1)) + .7 * unit(crackle(n, r, 420, t=.0003) * e)
    y += body * .5 * unit(lp(spectral(n, r, 100, [(k, 1 / k ** .6) for k in range(1, 26)], 7), 2500, 1) * e)
    return sat(unit(y), 1.8)
def spark(r, v):
    n = N(.6)
    e = np.zeros(n)
    for q in np.r_[.002, .002 + np.sort(r.uniform(.02, .32, 2 + v % 3))]: e += decay(n, r.uniform(.03, .12), q) * r.uniform(.4, 1)
    y = .8 * unit(crackle(n, r, 1500, t=.00022) * e) + arcy(n, r, np.minimum(e, 1), .6) + .7 * unit(resonate(pulse(n, .0003, .002), r.uniform(1800, 5200, 5), 1, .03))
    return unit(y)
def zap(r, v):
    """Shock through the suit: closer and thicker than a spark."""
    n = N(.8)
    e = env(n, (0, 0), (.003, 1), (.16, .7), (.3, .15), (.7, 0)) * (.4 + .6 * (wander(n, r, 26) > .35))
    return sat(unit(arcy(n, r, e, 1.4) + .7 * unit(resonate(pulse(n, .006, .002), [62, 124], [1, .5], [.2, .15]))), 1.8)
def charge(r, v):
    """The coil winds up for 1.2 s: rising hum, cores ringing, corona starting to spit."""
    n = N(1.3)
    c = np.clip(tt(n) / 1.2, 0, 1)
    e = c ** 1.6 * env(n, (0, 1), (1.2, 1), (1.24, 0), (1.3, 0))
    f = 62 * 2 ** (c * 1.9 + .02 * (wander(n, r, 12) - .5))
    ph = 2 * np.pi * np.cumsum(f) / SR
    y = sum(np.sin(k * ph + r.uniform(0, 6)) / k ** .75 * (1 + .5 * wander(n, r, 9)) for k in range(1, 18))
    y = resonate(unit(y) + .04 * noise(n, r), [240, 510, 905, 1430, 2250], [1, 1, .8, .5, .3], [.04, .04, .03, .03, .02], drive=True) + 0
    y = unit(sat(unit(y), 2.5) * e) + .4 * unit(crackle(n, r, 500, t=.00025) * c ** 4 * e)
    return unit(y)
def arc(r, v):
    """Coil discharge for 1.4 s: a rip, then a thrashing ribbon of current."""
    n = N(1.7)
    e = env(n, (0, 0), (.002, 1), (.08, .75), (1.3, .6), (1.42, .1), (1.7, 0)) * (.45 + .55 * wander(n, r, 13))
    y = arcy(n, r, e, 1.3)
    ph = np.cumsum(100 * (1 + .5 * (wander(n, r, 8) - .5))) / SR
    y += .6 * unit(sat(np.sin(2 * np.pi * ph) + .6 * np.sin(4 * np.pi * ph + 1), 6) * lp(noise(n, r), 900) * e)
    y += .9 * unit(resonate(pulse(n, .005, .002), [44, 88, 141], [1, .7, .4], [.4, .3, .2])) + .6 * unit(bp(noise(n, r), 800, 11000) * decay(n, .09, .002))
    return sat(unit(y), 2.)
def surge(r, v):
    """Live line cut: slam of current, breaker groan, falling whine as the circuit browns out."""
    n = N(2.3)
    y = np.zeros(n); add(y, arc(r, v)[:N(.7)] * decay(N(.7), .6), 0, 1.)
    c = np.exp(-tt(n) / .7)
    f = 45 + 130 * c
    ph = 2 * np.pi * np.cumsum(f * (1 + .02 * lp(noise(n, r), 20) * 8)) / SR
    y += .55 * unit(sat(sum(np.sin(k * ph + k) / k for k in range(1, 14)), 2) * env(n, (0, 0), (.02, 1), (1.2, .4), (2.3, 0)))
    return sat(unit(y + clunk(r, n, .004, .5, .001, 58, .5)), 1.8)
def coolant(r, v):
    """Cold liquid flooding a hot jacket: valve, gurgling rush, bubbling boil, ticking metal."""
    n = N(3.0)
    e = env(n, (0, 0), (.08, 0), (.25, 1), (1.7, .7), (3, 0))
    y = .6 * unit(bp(noise(n, r), 300, 3800, 1) * e * (.5 + wander(n, r, 18)))
    g = np.zeros(n)
    for q in np.sort(r.uniform(.15, 2.7, 130)):   # bubbles: short rising chirps
        m = N(r.uniform(.018, .06)); f0 = r.uniform(220, 1300)
        t = tt(m)
        add(g, np.sin(2 * np.pi * (f0 * t + f0 * 3.5 * t * t)) * np.exp(-t * 70) * np.clip(t / .002, 0, 1), q, r.uniform(.1, 1) ** 2)
    y += .7 * unit(g * e) + .6 * clunk(r, n, .02, .2, .0008, 92, .25)
    f = r.uniform(1200, 5200, 14)
    x = np.zeros(n)
    for q in r.uniform(.4, 2.8, 9): x += pulse(n, .0002, q, r.uniform(.2, 1))
    return sat(unit(y + .22 * unit(resonate(x, f, 1, .08))), 1.3)

def flash(r, v):
    """Cold liquid let out of a pipe: crack of the pipe letting go, a hard wide roar of boiling, spatter, then thinning hiss."""
    n = N(2.6)
    e = env(n, (0, 0), (.004, 1), (.35, .7), (1.2, .22), (2.6, 0))
    x = bp(noise(n, r), 180, 11000, 1) * e * (.6 + .7 * wander(n, r, 30))
    y = unit(x) + .6 * unit(lp(noise(n, r), 210) * decay(n, .7))
    y += .7 * clunk(r, n, .002, .18, .0006, 210, .25)
    for q in np.sort(r.exponential(.45, 60)):   # drops that hit something and skate on their own gas
        if q > 2.3: continue
        m = N(r.uniform(.02, .07)); add(y, bp(noise(m, r), 1800, 9000, 1) * np.hanning(m), q, r.uniform(.05, .5))
    return sat(unit(y), 1.6)
def pipe_burst(r, v):
    """A shut pipe lets go: one hard crack, a deep push of gas, the torn steel ringing, and the roar of all of it boiling at once."""
    n = N(3.4)
    y = 1.1 * unit(bp(noise(n, r), 900, 12000) * decay(n, .035, .0005)) + 1.0 * unit(lp(noise(n, r), 120) * env(n, (0, 0), (.012, 1), (.18, .5), (.7, 0), (3.4, 0)))
    e = env(n, (0, 0), (.02, .8), (.12, 1), (.8, .55), (2.0, .15), (3.4, 0))
    y += .75 * unit(bp(noise(n, r), 150, 7000, 1) * e * (.55 + .8 * wander(n, r, 22)))
    f0 = r.uniform(150, 210)
    y += .45 * unit(resonate(pulse(n, .0008) + pulse(n, .0006, r.uniform(.04, .09), .6), f0 * np.array([1, 2.31, 3.9, 5.2, 7.7]), [1, .8, .6, .5, .3], [.5, .35, .25, .16, .1]))
    for q in r.uniform(.25, 1.6, 5): m = N(.5); add(y, clunk(r, m, .0008, .16, .0004, r.uniform(500, 1400), .2) * .22, q, r.uniform(.3, 1))
    return sat(unit(y), 1.9)
def pipe_tick(r, v):
    """A thin steel pipe under rising pressure: one or two dry ticks, then the pipe's own thin ring, bending up a little."""
    n = N(1.1)
    x = pulse(n, .0003, .004) + sum(pulse(n, .0003, q, r.uniform(.3, .8)) for q in r.uniform(.05, .32, 1 + v % 3))
    f0 = r.uniform(310, 460)
    f = f0 * np.array([1, 2.76, 5.40, 8.93, 13.3])   # bending modes of a free tube
    y = resonate(x, f, [1, .8, .6, .4, .25], [.42, .3, .2, .12, .08])
    return sat(unit(unit(y) + .3 * unit(hp(x, 2500, 1))), 1.4)

# ---------------------------------------------------------------- bays
def intake_press(r, v):
    """Rollers take the piece, the ram comes down, plate folds and gives."""
    n = N(4.2)
    e = env(n, (0, 0), (.3, .7), (2.4, 1), (3.4, .3), (4.2, 0))
    y = .55 * unit(strain(r, n, r.uniform(26, 34), r.uniform(60, 90), 2.2, .012, e * (.4 + .6 * wander(n, r, 5)), .7, .5))
    for q in np.sort(r.uniform(.25, 3.0, 13)):
        m = N(1.1); f, a = plate(r, r.uniform(.6, 1.7), .7, .006, 60)
        add(y, unit(resonate(pulse(m, .0018) + pulse(m, .001, .03, .5), f, a, damp(f, .45, 700))), q, r.uniform(.2, .6))
    ram = resonate(pulse(n, .02, .55) + .8 * pulse(n, .02, 1.75), [36, 59, 93], [1, .8, .5], [.6, .4, .25])
    y += .9 * unit(ram) + .22 * unit(servo(r, n, 95, 60) * e) + .12 * unit(bp(noise(n, r), 1200, 6000) * env(n, (0, 0), (2.9, 0), (3, 1), (3.8, 0)))
    return sat(unit(y), 2.3)
def intake_shop(r, v):
    n = N(3.0)
    y = clunk(r, n, .05, .5, .0016, 72, .4) + .5 * clunk(r, n, .42, .24, .0009, 110, .2)
    c = .5 + .5 * np.sin(np.linspace(-1.5, 4.2, n))
    y += .3 * unit(servo(r, n, 210, 620, c) * env(n, (0, 0), (.45, 0), (.55, 1), (1.5, .7), (1.6, 0)))
    x = np.zeros(n)
    for q in np.arange(.6, 2.5, .115): x += pulse(n, .0012, q + r.normal(0, .006), r.uniform(.4, 1))
    f, a = plate(r, .8, .3, .005, 60)
    y += .5 * unit(resonate(x, f, a, damp(f, .16, 1100)))
    return sat(unit(y + .7 * clunk(r, n, 2.45, .3, .001, 90, .3)), 1.6)
def intake_vault(r, v):
    """Soft jaws, a sigh of air, a thick door closing and three bolts."""
    n = N(3.4)
    y = .5 * unit(bp(noise(n, r), 200, 3200, 1) * env(n, (0, 0), (.02, .8), (.3, .4), (.9, 0)))
    y += .3 * unit(lp(servo(r, n, 90, 150) * env(n, (0, 0), (.6, 0), (.8, 1), (1.7, .8), (1.85, 0)), 900))
    y += 1.1 * clunk(r, n, 1.85, .9, .006, 48, .5)
    for k in range(3): y += .4 * clunk(r, n, 2.2 + .17 * k, .18, .0009, 105, .12)
    y += .2 * unit(bp(noise(n, r), 900, 5000, 1) * env(n, (0, 0), (1.86, 0), (1.9, 1), (2.7, 0)))
    return sat(unit(lp(y, 6500, 1)), 1.5)
def intake_big(r, v):
    """A great piece going through: the field sags under it, tears, then the whole ring takes the load."""
    n = N(4.6)
    k = env(n, (0, 0), (.5, 1), (.95, .5), (4.6, 0))
    rush = bp(noise(n, r), 140, 1500, 1) * env(n, (0, 0), (.1, .15), (.7, 1), (.9, .25), (2.2, .1), (4, 0)) * (.6 + .4 * wander(n, r, 14))
    f = r.uniform(58, 70) * (1 - .45 * np.clip(tt(n) / 1.1, 0, 1))
    sag = np.sin(2 * np.pi * np.cumsum(f) / SR) * k
    y = .8 * unit(rush) + .45 * unit(sag)
    q = r.uniform(.78, .92)
    ram = resonate(pulse(n, .02, q) + .5 * pulse(n, .012, q + r.uniform(.09, .16)), [31, 47, 74, 118], [1, .9, .6, .3], [1.3, .9, .6, .35])
    y += .8 * unit(ram) + .7 * unit(strain(r, n, r.uniform(20, 28), r.uniform(70, 110), 2.6, .012, env(n, (0, 0), (q, .2), (q + .3, 1), (3.4, .3), (4.4, 0)), .7, .5))
    for a in np.sort(r.uniform(q + .1, 3.0, 8)):
        m = N(1.4); g, h = plate(r, r.uniform(1.4, 2.6), 1.1, .012, 60)
        add(y, unit(resonate(pulse(m, .0022), g, h, damp(g, .6, 700))), a, r.uniform(.3, .75))
    return sat(unit(y), 2.0)
def swallow(r, v):
    """The player through the field: a hard inward rush, a blow on the suit, then ringing."""
    n = N(2.4)
    y = .8 * unit(bp(noise(n, r), 120, 2600, 1) * env(n, (0, 0), (.16, 1), (.22, .2), (1.4, .05), (2.2, 0)))
    y += 1.2 * unit(resonate(pulse(n, .012, .17), [42, 68, 117, 190], [1, .8, .5, .3], [.7, .5, .3, .2]))
    y += .22 * unit(resonate(pulse(n, .0008, .18), [742, 1190, 1930, 2710], [1, .7, .5, .3], [1.5, 1.1, .8, .5]))
    return sat(unit(y), 2.2)

# ---------------------------------------------------------------- suit
def horn(y, r): return resonate(y, [480, 790, 1250, 1900, 2700], [.8, 1, .8, .5, .25], [.012, .012, .01, .008, .006], drive=True)
def tone(r, n, f, drive=2.5):
    """An alarm voice: a driven reed behind a small steel cone, not a sine."""
    f = np.broadcast_to(f, n) * (1 + .004 * (wander(n, r, 20) - .5))
    ph = 2 * np.pi * np.cumsum(f) / SR
    x = sat(np.sin(ph) + .35 * np.sin(2.006 * ph) + .06 * noise(n, r), drive)
    return lp(unit(horn(x, r)) + .25 * x, 3400, 1)
def notes(r, n, seq, f=None):
    y = np.zeros(n)
    for at, d, hz in seq:
        m = N(d + .09)
        add(y, tone(r, m, hz) * env(m, (0, 0), (.007, 1), (d, .75), (d + .08, 0)), at)
    return unit(y)
def alarm_low(r, v): return notes(r, N(1.0), [(.003, .22, 622), (.3, .34, 466)])             # air running low
def alarm_air(r, v): return notes(r, N(.8), [(.003, .09, 540), (.13, .09, 540), (.26, .2, 720)])
def alarm_heat(r, v): return notes(r, N(.45), [(.003, .07, 587), (.11, .07, 587), (.22, .1, 587)])
def alarm_dose(r, v):
    """The dose meter's own warning: two falling notes, a burst of its ticks between them."""
    n = N(.62)
    y = notes(r, n, [(.003, .12, 784), (.34, .2, 523)])
    for k in range(7):
        t, g = geiger(r, v), N(.15 + k * .024)
        y[g:g + len(t)] += .5 * t
    return unit(y)
def alarm_fire(r, v): return notes(r, N(.5), [(.003, .17, 494), (.19, .2, 659)])
def alarm_pull(r, v): return notes(r, N(.7), [(.003, .15, 440), (.17, .15, 392), (.34, .22, 330)])             # a bay has hold of you: three notes falling
def alarm_ember(r, v):
    n = N(.8)
    f = 150 + 95 * np.sin(np.pi * np.clip(tt(n) / .55, 0, 1))
    return unit(tone(r, n, f, 6) * env(n, (0, 0), (.02, 1), (.42, .9), (.62, 0)))
def refill(r, v):
    """Buoy coupling: bayonet click and a rising fill."""
    n = N(.75)
    c = np.linspace(0, 1, n)
    x = noise(n, r) * env(n, (0, 0), (.03, .8), (.45, 1), (.7, 0))
    y = np.zeros(n)
    for k in range(6):
        w = np.exp(-((c * 5 - k) / .8) ** 2)
        f0 = 420 * 1.17 ** k
        y += resonate(x * w, [f0, f0 * 2.4, f0 * 4.1], [1, .6, .35], .008, drive=True)
    return unit(unit(y) + .5 * unit(hp(x, 2500)) + .5 * clunk(r, n, .004, .08, .0004, 170, .06))
def breath(r, d, lo, hi, strain, inhale):
    n = N(d + .15)
    t = tt(n) / d
    e = np.clip(t, 0, 1) ** (.5 if inhale else .22) * np.clip(1 - t, 0, 1) ** (.7 if inhale else 1.5)
    x = tilt(n, r, 3) * e * (.8 + .4 * wander(n, r, 14))
    g = 1 + .16 * np.sin(np.pi * np.clip(t, 0, 1))
    f = np.array([lo, lo * 2.6, hi, hi * 1.7]) * r.uniform(.95, 1.05, 4)
    y = resonate(x, f, [1, .8, .7, .35], [.012, .009, .006, .004], drive=True)
    y2 = resonate(x, f * 1.16, [1, .8, .7, .35], [.012, .009, .006, .004], drive=True)
    m = (g - 1) / .16
    y = unit(y * (1 - m) + y2 * m) + .22 * unit(bp(x, 2500, 8500, 1))
    if strain:   # throat rasp
        y += .28 * unit(resonate(stick(n, r, np.linspace(62, 88, n), .16, e), [520, 1150, 2400], [1, .7, .3], .009))
    if inhale:   # demand valve cracks open, hisses, shuts
        y += .16 * unit(pipe(r, bp(noise(n, r), 1300, 7000, 1) * e, 310, .01)) + .2 * unit(resonate(pulse(n, .0006, .01) + .6 * pulse(n, .0006, d * .95), r.uniform(900, 2600, 5), 1, .025))
    return unit(y)
def breath_in(r, v): return breath(r, r.uniform(1.15, 1.45), 420, 1900, 0, True)
def breath_out(r, v): return breath(r, r.uniform(1.5, 1.9), 340, 1400, 0, False)
def gasp_in(r, v): return breath(r, r.uniform(.55, .72), 520, 2200, 1, True)
def gasp_out(r, v): return breath(r, r.uniform(.6, .8), 430, 1650, 1, False)
def heart(r, v):
    n = N(.62)
    y = np.zeros(n)
    for at, g, f in [(.004, 1, 43), (.23, .72, 57)]:
        y += g * resonate(pulse(n, .02, at, r.uniform(.9, 1.1)), np.array([f, f * 1.7, f * 2.8]) * r.uniform(.97, 1.03), [1, .55, .22], [.13, .09, .06])
    return sat(unit(y + .03 * unit(lp(noise(n, r), 220) * decay(n, .4))), 1.6)

# ---------------------------------------------------------------- interface: small relays, stamps and counters
def click(r, v):
    n = N(.12)
    return unit(clunk(r, n, .002, .05, .00025, 210, .025) + .3 * clunk(r, n, .026, .04, .0002, 260, .015))
def hover(r, v):
    n = N(.07)
    return unit(resonate(pulse(n, .0004, .002), r.uniform(900, 3600, 6), r.uniform(.3, 1, 6), .012) + .4 * resonate(pulse(n, .003, .002), 240, 1, .02))
# ---------------------------------------------------------------- charges
def lead(r, v):
    """A plug with a spring collar, pushed on or pulled off."""
    n = N(.45)
    y = .5 * clunk(r, n, .003, .05, .0003, 420, .05) + clunk(r, n, .085 + r.uniform(0, .015), .08, .0004, 260, .09)
    return sat(unit(y + .12 * unit(bp(noise(n, r), 1800, 7000) * env(n, (0, 0), (.02, .6), (.08, .2), (.16, 0)))), 1.4)
def draw(r, v):
    """A greased steel case sliding out of its tube."""
    n = N(1.1)
    amp = env(n, (0, 0), (.1, .8), (.7, 1), (.85, 0))
    f, a = plate(r, .5, .3, .006, 40)
    y = .8 * unit(resonate(bp(noise(n, r), 200, 2600) * amp * (.6 + wander(n, r, 11)), f, a, damp(f, .12, 900)))
    return sat(unit(y + .7 * clunk(r, n, .82, .15, .0007, 130, .16)), 1.4)
def tick(r, v):
    """A case on the move: two hard taps of the pin in its tube, small and bright."""
    n = N(.22)
    f, a = r.uniform(.92, 1.08) * np.array([1150, 1870, 2950, 4300, 6100]), r.uniform(.5, 1, 5) * np.array([1, .9, .7, .5, .3])
    x = pulse(n, .0003, .002) + pulse(n, .0003, r.uniform(.05, .075), .6)
    return unit(resonate(x, f, a, damp(f, .06, 2500)) + .1 * resonate(x, 420 * r.uniform(.9, 1.1), 1, .03))
def cook(r, v):
    """Hot case: a creak of steel and a thin hiss."""
    n = N(1.4)
    y = unit(bp(noise(n, r), 2600, 9000) * env(n, (0, 0), (.06, 1), (.4, .5), (1.35, 0)))
    f, a = plate(r, .2, .15, .006, 24)
    x = sum(pulse(n, .0005, q, .6) for q in r.uniform(.01, .7, 7))
    return unit(y * .6 + unit(resonate(x, f, a, damp(f, .12, 1800))))

def ui_open(r, v):
    n = N(.5)
    return unit(.6 * clunk(r, n, .003, .07, .0004, 180, .04) + .3 * unit(bp(noise(n, r), 600, 3500, 1) * env(n, (0, 0), (.02, .5), (.16, 1), (.24, 0))) + .9 * clunk(r, n, .24, .1, .0006, 130, .08))
def ui_close(r, v):
    n = N(.42)
    return unit(.3 * unit(bp(noise(n, r), 500, 2600, 1) * env(n, (0, 0), (.01, 1), (.13, .3), (.17, 0))) + clunk(r, n, .16, .13, .0008, 105, .07))
def deny(r, v):
    n = N(.45)
    y = sum(clunk(r, n, q, .12, .0016, 88, .06) for q in (.003, .13))
    b = sat(spectral(n, r, 92, [(k, 1 / k ** .7) for k in range(1, 16)], 9), 2) * (env(n, (0, 0), (.004, 1), (.09, .7), (.11, 0), (.13, 0), (.134, 1), (.27, .6), (.31, 0)))
    return hp(sat(unit(y + .5 * unit(lp(b, 1300))), 1.4), 55)
def bar(n, r, f, at, t60=1.6, w=.0012):
    """Struck steel bar, tuned like a chime plate."""
    p = f * np.array([1, 2.756, 4.07, 5.404, 8.93]) * np.r_[1, r.uniform(.997, 1.003, 4)]
    return resonate(pulse(n, w, at), np.r_[p, f * 1.0025], [1, .42, .12, .22, .1, .6], damp(np.r_[p, f], t60, 1800))
def buy(r, v):
    n = N(1.5)
    y = clunk(r, n, .003, .14, .0006, 120, .1)
    x = sum(pulse(n, .0004, .08 + k * .034 + r.normal(0, .002), .6) for k in range(5))
    y += .5 * unit(resonate(x, r.uniform(1100, 4200, 9), 1, .03)) + .9 * clunk(r, n, .3, .22, .0009, 84, .25)
    return sat(unit(y + .3 * unit(bar(n, r, 293.7, .3) + .6 * bar(n, r, 440, .3))), 1.4)
def pay(r, v):
    """Yard counter running up, then the drawer weight."""
    n = N(1.4)
    x = np.zeros(n)
    q = .003
    for k in range(9): x += pulse(n, .0004, q, .5 + .05 * k); q += .062 * .92 ** k * r.uniform(.93, 1.07)
    y = .7 * unit(resonate(x, np.r_[r.uniform(1000, 3800, 8), 420], 1, .028)) + .8 * clunk(r, n, q + .02, .2, .0008, 96, .2)
    return sat(unit(y + .32 * unit(bar(n, r, 349.2, q + .02, 1.1) + .5 * bar(n, r, 587.3, q + .02, 1.))), 1.3)
def order(r, v):
    """Work order stamped, then two plates struck: a small ceremony."""
    n = N(2.6)
    y = clunk(r, n, .003, .4, .002, 62, .25)
    return sat(unit(y + .55 * unit(bar(n, r, 220, .28, 2.4) + bar(n, r, 329.6, .28, 2.2) * .7 + bar(n, r, 440, .56, 2.4))), 1.3)
def done(r, v):
    """Lines purged or room empty: a gauge needle settling and a solenoid release."""
    n = N(1.0)
    return unit(clunk(r, n, .003, .12, .0006, 125, .1) + .45 * unit(bar(n, r, 392, .09, .9) + .5 * bar(n, r, 587.3, .09, .8)))

# name -> (function, variants, target loudness in LUFS (loudest 400 ms), category)
# ---------------------------------------------------------------- molten metal
def glug(n, r, rate, size=1., amt=1.):
    """Heavy liquid: fat bubbles, each a falling-damped tone that slides up as it closes."""
    y = np.zeros(n)
    q = 0.
    while q < n / SR - .1:
        m = N(r.uniform(.05, .13) * size)
        f = r.uniform(70, 260) / size * (1 + .55 * np.linspace(0, 1, m) ** 2)
        add(y, np.sin(2 * np.pi * np.cumsum(f) / SR) * decay(m, .06 * size, .004), q, r.uniform(.3, 1) * amt)
        q += r.exponential(1 / rate)
    return y
def pierce(r, v):
    """The shot goes through shell and lining: a punch, bricks cracking, then the metal bursts out."""
    n = N(1.5)
    f, a = plate(r, .9, .8, .02, 70)
    y = unit(strike(r, n, f, a, damp(f, .5, 1200), .0012, 2, .04, .3, (500, 5000)))
    y += .9 * unit(resonate(pulse(n, .009, .002), [47, 82, 131], [1, .8, .4], [.3, .22, .12]))
    y += .5 * unit(crackle(n, r, 220, t=.0012) * decay(n, .16, .01))
    rush = bp(noise(n, r), 140, 1800, 1) * env(n, (0, 0), (.04, 0), (.1, 1), (.5, .5), (1.4, 0))
    return sat(unit(unit(y) + .55 * unit(rush) + .5 * unit(glug(n, r, 22, 1.2) * env(n, (0, 0), (.08, 1), (1.4, 0)))), 1.8)
def spatter(r, v):
    """Metal hits cold plate and flies apart in beads."""
    n = N(.8)
    f, a = plate(r, .5, .4, .008, 50)
    x = np.zeros(n)
    for q in np.sort(r.exponential(.12, 22)): x += pulse(n, .0011, min(.6, q + .002), r.uniform(.15, 1) * np.exp(-q * 4))
    y = unit(resonate(x, f, a, damp(f, .05, 2600))) + 1.1 * unit(bp(noise(n, r), 1800, 9000) * decay(n, .16, .003)) + 1.2 * unit(crackle(n, r, 260, t=.0006) * decay(n, .3, .004))
    return sat(unit(y + .3 * unit(glug(n, r, 30, .6) * decay(n, .3))), 1.4)
def sizzle(r, v):
    """Metal on the suit: a slap, then cloth and resin frying, close to the ear."""
    n = N(1.6)
    fry = crackle(n, r, 520, .04, 1, .0007) * env(n, (0, 0), (.02, 1), (.5, .6), (1.5, 0)) * (.4 + wander(n, r, 9))
    hiss = bp(noise(n, r), 2200, 8500, 1) * env(n, (0, 0), (.015, 1), (.3, .45), (1.5, 0)) * wander(n, r, 18, .4, 1)
    return sat(unit(.9 * unit(fry) + .6 * unit(hiss) + .8 * unit(resonate(pulse(n, .008, .002), [88, 143], [1, .5], [.1, .07]))), 1.5)
def plug(r, v):
    """The hole freezes shut: the run gulps, thins and stops with a tick."""
    n = N(.9)
    y = unit(glug(n, r, 16, .9) * env(n, (0, 1), (.3, .5), (.42, 0))) + .4 * unit(bp(noise(n, r), 300, 2200, 1) * env(n, (0, .7), (.35, 0)))
    f = np.sort(r.uniform(700, 3600, 8))
    return unit(y + .5 * unit(resonate(pulse(n, .0005, .44) + pulse(n, .0004, .52 + r.uniform(0, .1), .5), f, r.uniform(.3, 1, 8), r.uniform(.04, .2, 8))))
def set_(r, v):
    """A casting goes solid: it shrinks off the mould with a run of ticks and one dull ring."""
    n = N(2.2)
    f, a = plate(r, .7, .6, .05, 40, 6000)
    x = np.zeros(n)
    for q in np.cumsum(r.exponential(.11, 9)): x += pulse(n, .0004, min(1.5, q), r.uniform(.15, .5))
    y = 1.2 * unit(resonate(x, r.uniform(1100, 4200, 10), 1, r.uniform(.03, .16, 10)))
    y += unit(resonate(pulse(n, .0018, .35) + pulse(n, .001, .47, .3), f, a, damp(f, 1.1, 900)))
    return sat(unit(y + .5 * unit(resonate(pulse(n, .008, .35), [66, 104], [1, .5], [.3, .2]))), 1.3)


BANK = {}
for mat, fn in dict(paint=hit_paint, steel=hit_steel, tank=hit_tank, glass=hit_glass, rubber=hit_rubber, wood=hit_wood).items():
    for lv, i in LV.items():
        BANK[f'hit_{mat}_{lv}'] = ((lambda fn, i: lambda r, v: fn(r, v, i))(fn, i), 4, [-25, -20, -15][i], 'impact')
# ---------------------------------------------------------------- old machines on a cycle
def mach_hiss(r, v):
    """A valve opens and a cylinder takes up its load: click, rising gas, a tired squeak of the seal. Warns just before a machine moves."""
    n = N(1.0)
    e = env(n, (0, 0), (.03, 0), (.06, .5), (.55, 1), (.8, .7), (1.0, 0))
    x = bp(noise(n, r), 500, 7000, 1) * e
    y = pipe(r, x, r.uniform(240, 300), .02, .8) + .3 * unit(resonate(stick(n, r, r.uniform(95, 130), .1, e), r.uniform(500, 1700, 6), 1, .04))
    return sat(unit(y) + .9 * clunk(r, n, .03, .14, .0006, 140, .12), 1.4)
def mach_ram(r, v):
    """A heavy slide travelling under gas: low rush, rail grind, chatter of loose guides."""
    n = N(2.6)
    e = env(n, (0, 0), (.2, 1), (1.7, .9), (2.6, 0))
    f, a = plate(r, 1.8, .5, .02, 80)
    grind = resonate(stick(n, r, r.uniform(30, 44), .25, e) + .06 * noise(n, r) * e, f, a, damp(f, .25, 700))
    y = unit(grind) + .8 * unit(bp(noise(n, r), 60, 600) * e * (.7 + .5 * wander(n, r, 8))) + .22 * unit(bp(noise(n, r), 900, 4500) * e)
    return sat(unit(y), 1.5)
def mach_slam(r, v):
    """Tonnes stopped dead: a deep blow, the frame ringing, gas thrown off afterwards."""
    n = N(3.0)
    f, a = plate(r, 2.4, 1.6, .06, 110)
    y = unit(resonate(pulse(n, .003, .003), f, a, damp(f, 1.1, 700)))
    y += 1.5 * unit(resonate(pulse(n, .018, .003), [r.uniform(33, 38), 61, 97], [1, .7, .4], [.6, .4, .25]))
    y += .3 * unit(pipe(r, bp(noise(n, r), 400, 6000, 1) * env(n, (0, 0), (.12, 0), (.18, 1), (.9, .25), (1.8, 0)), 170, .02))
    for q in r.uniform(.05, .4, 6): y += .12 * clunk(r, n, q, .2, .0006, 130, .15)
    return sat(unit(y), 2.)
def mach_seat(r, v):
    """A slide reaches the end of its travel and settles."""
    n = N(1.1)
    return sat(unit(clunk(r, n, .004, .5, .0022, 70, .4) + .4 * clunk(r, n, .09 + r.uniform(0, .02), .3, .0012, 95, .2)), 1.5)
def mach_knock(r, v):
    """The bottle is empty: one dull knock as a dead machine drops against its pin."""
    n = N(1.4)
    y = clunk(r, n, .02, .6, .0035, 48, .3) + .5 * clunk(r, n, .16, .3, .002, 72, .2)
    return sat(unit(y + .12 * unit(bp(noise(n, r), 300, 2500) * decay(n, .5, .02))), 1.4)
def mach_lever(r, v):
    """Stop handle: spring, throw, stop, and the valve choking off."""
    n = N(1.2)
    y = .4 * clunk(r, n, .004, .1, .0005, 170, .08) + clunk(r, n, .12, .3, .001, 84, .3)
    return sat(unit(y + .35 * unit(pipe(r, bp(noise(n, r), 600, 8000, 1) * env(n, (0, 0), (.12, 0), (.14, 1), (.8, .1), (1.2, 0)), 260, .02))), 1.6)
def mach_pin(r, v):
    """Steel pin driven home by hand: slide, bite, ring."""
    n = N(1.6)
    e = env(n, (0, 0), (.01, 1), (.13, 1), (.15, 0))
    y = .4 * unit(resonate(noise(n, r) * e, r.uniform(1500, 5200, 9), 1, .03)) + 1.2 * clunk(r, n, .15, .35, .0009, 78, .5)
    return sat(unit(y + .35 * unit(bar(n, r, r.uniform(520, 560), .15, 1.3))), 1.6)
def mach_struck(r, v):
    """A machine hits the suit: hard shell, body, breath of the frame."""
    n = N(1.2)
    y = 1.3 * unit(resonate(pulse(n, .011, .003), [58, 101, 170], [1, .7, .5], [.2, .14, .1])) + .6 * clunk(r, n, .004, .3, .0012, 120, .15)
    return sat(unit(y + .3 * unit(bp(noise(n, r), 200, 3000) * decay(n, .14, .003))), 2.2)
def mach_tear(r, v):
    """A live machine rips its fixings out: groaning steel, bolts going one after another, gas."""
    n = N(3.4)
    e = env(n, (0, 0), (.05, 1), (1.1, .8), (3.4, 0))
    f, a = plate(r, 2.2, .9, .012, 120)
    y = unit(resonate(stick(n, r, r.uniform(60, 80) * (1 + .6 * wander(n, r, 3)), .3, e), f, a, damp(f, .8, 900)))
    q = .02
    for k in range(8): y += (1 - .07 * k) * clunk(r, n, q, .35, .001, r.uniform(60, 110), .3); q += r.uniform(.05, .19)
    y += .5 * unit(bp(noise(n, r), 150, 7000, 1) * decay(n, 1.2, .02))
    return sat(unit(y), 2.)

# ---------------------------------------------------------------- magnets
def mag_slam(r, v):
    """Tonnes of pull stop dead: a huge flat clap of plate on plate, a crack, then the block rings."""
    n = N(2.6)
    y = metal_hit(r, 2, 2.2, 1500, .04, 1.9, 1.6, .2, 2.2)
    y = np.r_[y, np.zeros(max(0, n - len(y)))][:n]
    # the magnet is brittle: a hard bright snap on top of the blow, then chips let go for half a second
    crack = unit(hp(crackle(n, r, 900, t=.0004), 1800) * decay(n, .16))
    chips = unit(hp(crackle(n, r, 60, t=.0006), 2200) * env(n, (0, 0), (.06, 0), (.09, 1), (.35, .4), (.8, 0)))
    low = unit(resonate(pulse(n, .009, .003), [38, 61, 97], [1, .8, .4], [.4, .3, .2]))
    return unit(sat(unit(unit(y) + 1.1 * low), 2) * .32 + 1.5 * crack + .8 * chips)
def mag_grip(r, v):
    """Loose steel snaps on and shuffles flat."""
    n = N(1.1)
    y = clunk(r, n, .004, .5, .0012, 66, .35)
    for k in range(3): y += .5 ** (k + 1) * clunk(r, n, .05 + .045 * k + r.uniform(0, .02), .3, .0008, 90, .2)
    return sat(unit(y), 1.7)
def mag_seat(r, v):
    """The keeper drops on to both poles at once, and the pull goes quiet."""
    n = N(1.8)
    y = 1.1 * clunk(r, n, .004, .7, .0018, 52, .8) + .8 * clunk(r, n, .034, .7, .0018, 58, .7)
    fall = spectral(n, r, 100, [(k, 1 / k) for k in range(1, 9)], 10) * decay(n, .22)
    return sat(unit(unit(y) + .35 * unit(fall)), 1.6)
def mag_slide(r, v):
    """Steel creeping along a pole face, held down hard."""
    n = N(.42)
    lo, a, b = r.uniform(320, 900), r.uniform(38, 75), r.uniform(80, 150)
    return sat(unit(bp(noise(n, r), lo, lo * r.uniform(4, 7)) * env(n, (0, 0), (.06, .8), (r.uniform(.14, .22), 1), (.38, 0)) * (1 + .6 * np.sign(np.sin(2 * np.pi * np.cumsum(np.linspace(a, b, n)) / SR)))), 1.5)
def mag_free(r, v):
    """The edge lets go: one short scrape and a clunk, and the plate rings free."""
    n = N(.8)
    scrape = bp(noise(n, r), 600, 4200) * env(n, (0, 0), (.02, 1), (.1, .6), (.14, 0))
    return sat(unit(.7 * unit(scrape) + clunk(r, n, .1, .3, .0009, 100, .25)), 1.5)
def mag_tick(r, v):
    """Field meter in the suit: one dry click of a small relay."""
    n = N(.05)
    f = r.uniform(1500, 1700)
    return unit(resonate(pulse(n, .0004, .001), [f, f * 1.9, f * 3.1], [1, .5, .25], [.005, .004, .003]))
def _b(fn, k, lufs, cat, name=None): BANK[name or fn.__name__.rstrip('_')] = (fn, k, lufs, cat)
def brake_on(r, v):
    """A contactor slams, then the magnets take hold."""
    n = N(1.1)
    f, a = plate(r, .35, .22, .008, 60)
    y = strike(r, n, f, a, damp(f, .14, 1800), .0008, 2, .02)
    t = tt(n)
    grip = sum(np.sin(2 * np.pi * q * np.cumsum(128 + 40 * np.exp(-t * 7)) / SR) / q for q in (1, 2, 3, 4)) * env(n, (0, 0), (.03, 0), (.09, 1), (.4, .5), (1.1, 0))
    return sat(unit(y + .7 * unit(grip)), 1.7)
def brake_off(r, v):
    n = N(.7)
    f, a = plate(r, .35, .22, .008, 60)
    y = strike(r, n, f, a, damp(f, .11, 1600), .001, 1, .03)
    return sat(unit(y + .35 * unit(bp(noise(n, r), 700, 4200, 1) * decay(n, .14))), 1.4)
def burnout(r, v):
    """The windings let go: a thump through the frame, a crack, a spitting short, then the hiss of varnish."""
    n = N(2.4)
    y = unit(resonate(pulse(n, .0012), r.uniform(180, 900, 5), 1, .09)) + .8 * unit(hp(noise(n, r), 900) * decay(n, .05))
    s = crackle(n, r, 120, .03) * env(n, (0, 1), (.7, .6), (1.3, 0), (2.4, 0))
    low = unit(resonate(pulse(n, .004), [92, 148, 231, 387], [1, .9, .7, .4], [.35, .3, .22, .15]))
    return sat(unit(1.6 * low + y + .5 * unit(bp(s, 600, 8000, 1)) + .3 * unit(bp(noise(n, r), 1200, 6000, 1) * env(n, (0, 0), (.1, 1), (2.4, 0)))), 1.8)
def pin(r, v):
    """A steel bolt as thick as an arm finds its hole, and the cage rocks once against it."""
    n = N(2.8)
    f, a = plate(r, 1.7, .6, .016, 80)
    y = strike(r, n, f, a, damp(f, 1.1, 1300), .0016, 0, .05)
    z = np.zeros(n)
    m = N(1.6)
    add(z, unit(resonate(pulse(m, .004), [58, 97, 171, 268], [1, .8, .5, .3], [.4, .3, .2, .15])), .012, 1)
    add(z, unit(resonate(pulse(m, .003), f, a, damp(f, .5, 900))), .2 + r.uniform(0, .05), .3)
    return sat(unit(y + z), 1.7)
def throw(r, v):
    """A bobbin tears out of its cradle: brackets part, then the heave as the load is gone."""
    n = N(3)
    y = metal_hit(r, 2, .9, 900, .014, 2, 1.4, .3, 2)
    y = np.r_[y, np.zeros(max(0, n - len(y)))][:n]
    z = np.zeros(n)
    for k in range(3):
        m = N(1.2)
        f, a = plate(r, r.uniform(.4, .9), .4, .01, 50)
        add(z, unit(resonate(pulse(m, .0009), f, a, damp(f, .3, 1500))), .02 + .07 * k + r.uniform(0, .03), .8 - .2 * k)
    t = tt(n)
    whoosh = bp(noise(n, r), 120, 900, 1) * env(n, (0, 0), (.12, .2), (.4, 1), (1.3, 0), (3, 0))
    return sat(unit(y + .7 * z + .45 * unit(whoosh)), 1.8)


for a in [(bump_soft, 4, -23, 'suit'), (bump_hard, 4, -18, 'suit'), (hurt, 4, -16, 'suit'), (shot, 6, -19, 'cutter'), (reload, 4, -34, 'cutter'), (tink, 6, -34, 'tool'), (cut_weld, 6, -16, 'tool'), (cut_plug, 4, -17, 'tool'),
          (slice_l, 4, -17, 'tool'), (slice_h, 4, -14, 'tool'), (creak, 6, -24, 'ship'), (groan, 5, -19, 'ship'), (grab, 4, -21, 'tool'), (grab_off, 4, -25, 'tool'),
          (tether, 4, -20, 'tool'), (tether_off, 4, -24, 'tool'), (shove, 4, -20, 'suit'), (puff_on, 4, -28, 'suit'), (puff_off, 4, -31, 'suit'),
          (valve, 4, -21, 'machine'), (breaker, 4, -17, 'machine'), (door, 4, -20, 'machine'), (geiger, 6, -36, 'suit'), (latch, 4, -22, 'machine'), (vent, 4, -20, 'hazard'), (leak_burst, 4, -21, 'hazard'), (flash, 4, -14, 'hazard'), (pipe_burst, 4, -11, 'hazard'), (pipe_tick, 6, -22, 'hazard'),
          (burst, 4, -12, 'hazard'), (ignite, 4, -17, 'hazard'), (boom_near, 4, -9, 'hazard'), (boom_far, 4, -14, 'hazard'), (spark, 6, -23, 'hazard'), (zap, 4, -17, 'hazard'),
          (charge, 4, -21, 'hazard'), (arc, 4, -15, 'hazard'), (surge, 4, -15, 'hazard'), (coolant, 4, -20, 'machine'), (intake_press, 4, -15, 'machine'),
          (intake_shop, 4, -18, 'machine'), (intake_vault, 4, -19, 'machine'), (intake_big, 4, -13, 'machine'), (swallow, 3, -13, 'hazard'), (alarm_pull, 2, -20, 'alarm'), (alarm_low, 2, -21, 'alarm'), (alarm_air, 2, -20, 'alarm'), (alarm_heat, 2, -20, 'alarm'), (alarm_dose, 2, -20, 'alarm'),
          (alarm_fire, 2, -20, 'alarm'), (alarm_ember, 2, -19, 'alarm'), (refill, 4, -25, 'suit'), (breath_in, 5, -28, 'breath'), (breath_out, 5, -29.5, 'breath'),
          (gasp_in, 5, -24, 'breath'), (gasp_out, 5, -25, 'breath'), (heart, 4, -25, 'breath'), (click, 4, -27, 'ui'), (hover, 4, -36, 'ui'), (ui_open, 3, -27, 'ui'),
          (lead, 4, -21, 'machine'), (draw, 3, -20, 'machine'), (tick, 4, -23, 'alarm'), (cook, 3, -20, 'hazard'), (ui_close, 3, -27, 'ui'), (deny, 4, -22, 'ui'), (buy, 3, -21, 'ui'), (pay, 4, -21, 'ui'), (order, 3, -19, 'ui'), (done, 3, -24, 'ui'),
          (mag_slam, 3, -12, 'hazard'), (mag_grip, 4, -19, 'hazard'), (mag_seat, 3, -16, 'machine'), (mag_slide, 5, -23, 'tool'), (mag_free, 3, -20, 'tool'), (mag_tick, 4, -46, 'suit'),
          (brake_on, 3, -19, 'fx'), (brake_off, 3, -22, 'fx'), (burnout, 3, -16, 'fx'), (pin, 3, -15, 'fx'), (throw, 3, -13, 'fx'),
          (mach_hiss, 4, -21, 'machine'), (mach_ram, 4, -20, 'machine'), (mach_slam, 4, -12, 'machine'), (mach_seat, 4, -19, 'machine'), (mach_knock, 3, -17, 'machine'), (mach_lever, 4, -18, 'machine'),
          (mach_pin, 4, -17, 'machine'), (mach_struck, 4, -13, 'hazard'), (mach_tear, 3, -12, 'hazard'),
          (pierce, 4, -16, 'hazard'), (spatter, 4, -23, 'hazard'), (sizzle, 3, -17, 'suit'), (plug, 4, -24, 'hazard'), (set_, 4, -24, 'hazard')]: _b(*a)
