"""Small synthesis kit shared by every sound script. All randomness is seeded by name, so a rebuild is identical.

Anything with circ=True treats the buffer as a ring: filters and echoes that run off the end come back in at
the start, so a loop has no seam to hide."""
import zlib
import numpy as np
from scipy import signal as S

SR = 48000

def rng(name): return np.random.default_rng(zlib.crc32(name.encode()))
def N(sec): return int(round(sec * SR))
def tt(n): return np.arange(n) / SR
def db(x): return 10 ** (x / 20)
def noise(n, r): return r.standard_normal(n)

def _circ_sos(x, sos):
    n = len(x)
    w = np.linspace(0, np.pi, n // 2 + 1)
    _, h = S.sosfreqz(sos, w)
    return np.fft.irfft(np.fft.rfft(x) * h, n)

def _band(kind, f, order):
    f = np.clip(np.asarray(f, float), 5, SR / 2 * .98)
    return S.butter(order, f, kind, fs=SR, output='sos')
def _run(x, sos, circ): return _circ_sos(x, sos) if circ else S.sosfilt(sos, x)
def lp(x, f, order=2, circ=False): return _run(x, _band('low', f, order), circ)
def hp(x, f, order=2, circ=False): return _run(x, _band('high', f, order), circ)
def bp(x, lo, hi, order=2, circ=False): return _run(x, _band('band', [lo, hi], order), circ)
def peak(x, f, q, gain_db, circ=False):
    A, w = db(gain_db / 2), 2 * np.pi * f / SR
    al, c = np.sin(w) / (2 * q), np.cos(w)
    b, a = np.array([1 + al * A, -2 * c, 1 - al * A]), np.array([1 + al / A, -2 * c, 1 - al / A])
    return _run(x, np.concatenate([b, a])[None] / a[0], circ)

def tilt(n, r, slope):
    """Ring of noise whose spectrum falls by `slope` dB per octave above 40 Hz."""
    X = np.fft.rfft(noise(n, r))
    f = np.fft.rfftfreq(n, 1 / SR)
    X *= (np.maximum(f, 40) / 1000) ** (-slope / 6.02) * (f / 20) ** 2 / (1 + (f / 20) ** 2)
    x = np.fft.irfft(X, n)
    return x / x.std()

def wander(n, r, rate, lo=0., hi=1.):
    """Smooth random control curve on a ring, moving about `rate` times a second."""
    k = max(4, int(round(n / SR * rate)))
    p = r.random(k)
    x = np.arange(n) * k / n
    i = x.astype(int)
    u = x - i
    g = lambda j: p[(i + j) % k]
    a, b, c, d = g(-1), g(0), g(1), g(2)
    y = b + .5 * u * (c - a + u * (2 * a - 5 * b + 4 * c - d + u * (3 * (b - c) + d - a)))
    return lo + (hi - lo) * np.clip(y, 0, 1)

def resonate(x, f, a, t60, circ=False, drive=False):
    """Drive a bank of ringing modes with any excitation. drive=True levels each mode for sustained input."""
    f, a, t60 = (np.broadcast_to(np.asarray(v, float), np.shape(f)) for v in (f, a, t60))
    ok = (f > 15) & (f < SR * .45)
    f, a, t60 = f[ok], a[ok], t60[ok]
    r = 10 ** (-3 / (np.maximum(t60, .002) * SR))
    th = 2 * np.pi * f / SR
    b = a * np.sin(th) * (np.sqrt(1 - r) if drive else 1)
    if circ:
        n = len(x)
        z = np.exp(-1j * np.linspace(0, np.pi, n // 2 + 1))
        H = np.zeros(len(z), complex)
        for q, w, g in zip(r, th, b): H += g / (1 - 2 * q * np.cos(w) * z + q * q * z * z)
        return np.fft.irfft(np.fft.rfft(x) * H, n)
    y = np.zeros(len(x))
    for q, w, g in zip(r, th, b): y += S.lfilter([g], [1, -2 * q * np.cos(w), q * q], x)
    return y

def plate(r, a, b, h, count=140, top=11000, hit=None, c=5050.):
    """Bending modes of an a by b metre plate, h thick, struck at one point: (frequency, strength)."""
    k = .453 * c * h
    m = np.arange(1, 60)
    M, K = np.meshgrid(m, m)
    f = k * ((M / a) ** 2 + (K / b) ** 2)
    x, y = hit if hit is not None else r.uniform(.12, .46, 2)
    g = np.sin(M * np.pi * x) * np.sin(K * np.pi * y)
    f, g = f.ravel(), g.ravel()
    s = (f > 38) & (f < top)
    f, g = f[s], g[s]
    # free edges, welds and stiffeners smear the ideal ratios
    f = f * (1 + r.normal(0, .02, len(f)))
    g = g * (f / 400) ** .25 / (1 + (f / 5200) ** 2)
    keep = np.argsort(-np.abs(g) * r.uniform(.4, 1, len(g)) * (f / 300) ** -.3)[:count]
    return f[keep], g[keep]

def damp(f, base, k):
    """Ring time falling with frequency: `base` seconds at the bottom, halved at `k` hertz."""
    return base / (1 + np.asarray(f) / k)

def pulse(n, width, at=0, amp=1.):
    """Contact force: a raised-cosine push `width` seconds long. Harder things touch for less time."""
    x = np.zeros(n)
    w = max(3, N(width))
    s = N(at)
    p = amp * (.5 - .5 * np.cos(2 * np.pi * np.arange(w) / w)) / w * 24
    e = min(n, s + w)
    if s < n: x[s:e] += p[:e - s]
    return x

def env(n, *pts):
    """Straight-line envelope in decibel-free amplitude: pairs of (seconds, level)."""
    t, v = zip(*pts)
    return np.interp(tt(n), t, v)
def decay(n, t60, at=0.):
    t = tt(n) - at
    return np.where(t >= 0, 10 ** (-3 * np.maximum(t, 0) / t60), 0)

def sat(x, d=1.): return np.tanh(x * d) / np.tanh(d)
def unit(x):
    m = np.abs(x).max()
    return x / m if m > 0 else x
def rms1(x): return x / (np.sqrt(np.mean(x * x)) + 1e-12)
def fade(x, a=.002, b=.05):
    n = x.shape[-1]
    i, o = max(1, N(a)), min(n, max(1, N(b)))
    x = x.copy()
    x[..., :i] *= .5 - .5 * np.cos(np.pi * np.arange(i) / i)
    x[..., n - o:] *= .5 + .5 * np.cos(np.pi * np.arange(o) / o)
    return x
def add(y, x, at=0., g=1., circ=False):
    """Mix x into y at a time in seconds; on a ring it wraps."""
    s, n = N(at), y.shape[-1]
    if circ:
        i = (s + np.arange(x.shape[-1])) % n
        if x.ndim == 1: np.add.at(y, i, x * g)
        else:
            for c in range(x.shape[0]): np.add.at(y[c], i, x[c] * g)
    elif s < n:
        e = min(n, s + x.shape[-1])
        y[..., s:e] += x[..., :e - s] * g
    return y

def conv(x, ir, circ=False):
    if not circ: return S.fftconvolve(x, ir)[:len(x)]
    n = len(x)
    k = np.zeros(n)
    np.add.at(k, np.arange(len(ir)) % n, ir)
    return np.fft.irfft(np.fft.rfft(x) * np.fft.rfft(k), n)

def poisson(n, r, rate):
    k = r.poisson(rate * n / SR)
    return np.sort(r.integers(0, n, k))
def crackle(n, r, rate, lo=.05, hi=1., t=.0008, circ=False):
    """Random sharp ticks with a heavy-tailed size, each a tiny burst of noise."""
    x = np.zeros(n)
    at = poisson(n, r, rate)
    x[at] = r.choice([-1, 1], len(at)) * (lo * (hi / lo) ** (r.random(len(at)) ** 2.2))
    ln = N(t * 8)
    k = noise(ln, r) * np.exp(-np.arange(ln) / (t * SR))
    return conv(x, k, True) if circ else S.fftconvolve(x, k)[:n]

def stick(n, r, rate, jitter=.12, amp=None, circ=False):
    """Stick and slip: a train of slips at a moving rate, each a little late or early and stronger or weaker."""
    rate = np.broadcast_to(rate, n)
    ph = np.cumsum(rate) / SR
    if circ: ph *= max(1, round(ph[-1])) / ph[-1]
    j = np.interp(ph, np.arange(int(ph[-1]) + 3), r.normal(0, jitter, int(ph[-1]) + 3))
    if circ: j[-N(.05):] *= np.linspace(1, 0, N(.05)); j[:N(.05)] *= np.linspace(0, 1, N(.05))
    q = np.floor(ph + j)
    hit = np.nonzero(np.diff(q, prepend=q[0]) > 0)[0]
    x = np.zeros(n)
    x[hit] = r.lognormal(0, .45, len(hit))
    if amp is not None: x *= amp
    return x

def spectral(n, r, f0, parts, cents=14., grow=.6):
    """Sustained tone built as many narrow noise bands (one per partial). Beats and breathes; rings perfectly."""
    f = np.fft.rfftfreq(n, 1 / SR)
    X = np.zeros(len(f), complex)
    for k, g in parts:
        c = f0 * k
        if c > 15000: continue
        w = c * (2 ** (cents / 1200) - 1) * k ** (grow - 1) + .06
        i0, i1 = np.searchsorted(f, [c - 5 * w, c + 5 * w])
        if i1 <= i0: i1 = i0 + 1
        d = (f[i0:i1] - c) / w
        X[i0:i1] += g / np.sqrt(w) * np.exp(-d * d / 2) * (r.standard_normal(i1 - i0) + 1j * r.standard_normal(i1 - i0))
    x = np.fft.irfft(X, n)
    return x / (x.std() + 1e-12)

# ---- measuring ----
_K = [np.array([[1.53512485958697, -2.69169618940638, 1.19839281085285, 1, -1.69065929318241, .73248077421585]]),
      np.array([[1., -2., 1., 1, -1.99004745483398, .99007225036621]])]
def loudest(x, win=.4):
    """Highest momentary loudness (BS.1770 weighting, 400 ms), in LUFS."""
    x = np.atleast_2d(x)
    w = N(win)
    p = 0
    for c in x:
        y = np.concatenate([np.zeros(w), c, np.zeros(w)])
        for s in _K: y = S.sosfilt(s, y)
        cs = np.cumsum(y * y)
        p = p + (cs[w:] - cs[:-w]) / w
    return -.691 + 10 * np.log10(p.max() + 1e-12)
def truepeak(x):
    x = np.atleast_2d(x)
    return max(20 * np.log10(np.abs(S.resample_poly(c, 4, 1)).max() + 1e-9) for c in x)
