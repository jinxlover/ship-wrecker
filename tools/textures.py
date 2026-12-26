"""Makes every surface texture in the game from noise. No outside images. Run: python3 tools/textures.py
Each layer becomes one grey image holding six maps side by side: shade, roughness, mask, height, normal x, normal y.
All maps tile."""
import sys, numpy as np
from multiprocessing import Pool
from PIL import Image, ImageDraw
from scipy import ndimage as nd
from scipy.spatial import cKDTree
N = 1024
OUT = 'web/tex/'
g = lambda a, s: nd.gaussian_filter(a, s, mode='wrap')
def norm(a, lo=0.5, hi=99.5):
    p, q = np.percentile(a, [lo, hi]); return np.clip((a - p) / (q - p + 1e-9), 0, 1)
def noise(rng, beta, lo=1, hi=512, aniso=(1, 1)):
    """Spectral noise that tiles. beta sets the slope; lo and hi are cycles per tile."""
    fy, fx = np.meshgrid(np.fft.fftfreq(N, 1 / N) * aniso[1], np.fft.fftfreq(N, 1 / N) * aniso[0], indexing='ij')
    f = np.hypot(fx, fy); amp = np.where((f >= lo) & (f <= hi), np.maximum(f, 1e-6) ** -beta, 0)
    return norm(np.fft.ifft2(np.fft.fft2(rng.standard_normal((N, N))) * amp).real)
def cells(rng, n, k=2):
    p = rng.random((n, 2)) * N
    q = np.concatenate([p + np.array([dx, dy]) * N for dx in (-1, 0, 1) for dy in (-1, 0, 1)])
    y, x = np.mgrid[0:N, 0:N]
    d, i = cKDTree(q).query(np.stack([y.ravel(), x.ravel()], 1), k=k)
    return d.reshape(N, N, k), (i % n).reshape(N, N, k)
def strokes(rng, n, length, width, angle=None, spread=0.2, dark=(60, 255)):
    im = Image.new('L', (N, N)); d = ImageDraw.Draw(im)
    for _ in range(n):
        x, y = rng.random(2) * N; l = rng.uniform(*length); a = rng.uniform(0, np.pi) if angle is None else angle + rng.normal() * spread
        c = rng.normal() * 0.15; pts = [(x + np.cos(a + c * t) * l * t, y + np.sin(a + c * t) * l * t) for t in np.linspace(0, 1, 8)]
        v = int(rng.uniform(*dark))
        for ox in (-N, 0, N):
            for oy in (-N, 0, N): d.line([(px + ox, py + oy) for px, py in pts], fill=v, width=int(rng.integers(width[0], width[1] + 1)))
    return np.asarray(im) / 255.0
def warp(a, u, w, s):
    y, x = np.mgrid[0:N, 0:N]
    return nd.map_coordinates(a, [y + (u - .5) * s, x + (w - .5) * s], order=1, mode='wrap')
def save(name, shade, rough, mask, height, depth):
    # slope of the surface; depth is the relief in texels
    h = height * depth
    dx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * .5; dy = (np.roll(h, -1, 0) - np.roll(h, 1, 0)) * .5
    l = np.sqrt(dx * dx + dy * dy + 1)
    maps = [shade, rough, mask, height, -dx / l * .5 + .5, -dy / l * .5 + .5]
    im = np.concatenate([np.concatenate(maps[:3], 1), np.concatenate(maps[3:], 1)], 0)
    Image.fromarray((np.clip(im, 0, 1) * 255 + .5).astype(np.uint8)).convert('RGB').save(f'{OUT}{name}.webp', quality=76, method=6)
    print(name, flush=True)

def paint():
    r = np.random.default_rng(1)
    peel = noise(r, .6, 40, 200); dents = noise(r, 2.2, 2, 14); mott = noise(r, 1.3, 3, 120); fine = noise(r, .9, 20, 400)
    # chips: hard-edged islands that grow as wear rises
    chip = norm(warp(noise(r, 1.5, 6, 420), noise(r, 1, 8, 200), noise(r, 1, 8, 200), 22) * .75 + .25 * noise(r, .7, 60, 500))
    scr = g(strokes(r, 260, (20, 260), (1, 2)), .6)
    chip = np.clip(chip * .86 + scr * .3, 0, 1)
    chip = nd.rankdata(chip.ravel()).reshape(N, N) / N / N if hasattr(nd, 'rankdata') else np.argsort(np.argsort(chip.ravel())).reshape(N, N) / N / N
    edge = norm(g(chip, 1.2))
    save('paint', .5 + (mott - .5) * .5 + (fine - .5) * .22 - scr * .12, .5 + (mott - .5) * .45 + (fine - .5) * .3 + scr * .25, chip, np.clip(dents * .62 + peel * .035 + (1 - edge ** 6) * .1 - scr * .02, 0, 1), 26)
def steel():
    r = np.random.default_rng(2)
    brush = noise(r, .55, 2, 512, (1, 14)); brush2 = noise(r, .9, 2, 400, (1, 5)); smudge = noise(r, 1.7, 2, 40); roll = noise(r, 1.1, 2, 60, (.25, 3))
    scr = g(strokes(r, 420, (30, 420), (1, 2), 0, .25), .5); deep = g(strokes(r, 60, (40, 300), (2, 3)), .8)
    save('steel', .5 + (brush - .5) * .3 + (smudge - .5) * .3 + (roll - .5) * .2 + scr * .1 - deep * .16, .42 + (brush - .5) * .4 + (smudge - .5) * .55 + deep * .2, np.clip(norm(smudge * .6 + brush2 * .4) , 0, 1), np.clip(.6 + (brush - .5) * .1 + (brush2 - .5) * .1 - scr * .12 - deep * .35, 0, 1), 7)
def rust():
    r = np.random.default_rng(3)
    big = warp(noise(r, 1.6, 2, 200), noise(r, 1.2, 4, 90), noise(r, 1.2, 4, 90), 46); pit = noise(r, .5, 50, 400); mid = noise(r, 1.1, 12, 300)
    d, i = cells(r, 900, 2); flake = norm(warp(d[..., 1] - d[..., 0], mid, noise(r, 1, 10, 200), 26)); lift = np.random.default_rng(9).random(900)[i[..., 0]]
    pits = np.clip((pit - .68) * 5, 0, 1); pits = g(pits, .8)
    save('rust', np.clip(.5 + (big - .5) * .8 + (mid - .5) * .5 - pits * .25 + (lift - .5) * .16, 0, 1), np.clip(.8 + (mid - .5) * .3 + pits * .1, 0, 1), big, np.clip(mid * .4 + lift * .16 * np.clip(flake * 4, 0, 1) + big * .3 - pits * .3 + .1, 0, 1), 20)
def grime():
    r = np.random.default_rng(4)
    # runs of dirt that start at a spot and fade downwards (+y)
    src = np.clip((noise(r, .8, 10, 160) - .72) * 6, 0, 1); acc = np.zeros((N, N)); row = np.zeros(N); jit = noise(r, 1.5, 2, 40)
    for k in range(3 * N):
        y = k % N; row = np.maximum(row * .9935, src[y] * (.4 + .6 * jit[y])); row = nd.gaussian_filter1d(row, .35, mode='wrap')
        if k >= N: acc[y] = np.maximum(acc[y], row)
    acc = warp(g(acc, (.8, 1.6)), noise(r, 1.4, 3, 60), noise(r, 1.4, 3, 90), 26); runs = norm(acc * (.6 + .4 * noise(r, .6, 8, 400, (6, .5))))
    blot = warp(noise(r, 1.6, 2, 260), noise(r, 1.2, 3, 80), noise(r, 1.2, 3, 80), 60); dust = noise(r, .5, 30, 512)
    spots = np.zeros((N, N)); d, i = cells(r, 170, 1); rad = r.uniform(2, 26, 170) * (r.random(170) < .55); spots = np.clip((rad[i[..., 0]] - d[..., 0] - (dust - .5) * 9) / 5, 0, 1)
    save('grime', np.clip(blot * .75 + dust * .25, 0, 1), np.clip(spots * .9 + (blot - .5) * .15, 0, 1), runs, np.clip(.5 + (dust - .5) * .3 + blot * .2, 0, 1), 5)
def foil():
    r = np.random.default_rng(5)
    h = np.zeros((N, N)); sh = np.zeros((N, N))
    for n, a in ((26, 1.), (90, .5), (300, .22), (1100, .07)):
        d, i = cells(r, n, 2); tilt = r.normal(size=(n, 2)); y, x = np.mgrid[0:N, 0:N]; rnd = r.random(n)
        crease = np.minimum((d[..., 1] - d[..., 0]) / (60 * a + 4), 1); h += a * (crease ** .6 * .7 + rnd[i[..., 0]] * .5); sh += a * rnd[i[..., 0]]
    h = norm(g(warp(h, noise(r, 1.3, 3, 60), noise(r, 1.3, 3, 60), 24), .9)); f = noise(r, 1, 5, 300)
    save('foil', .45 + norm(sh) * .3 + (f - .5) * .2, .28 + (f - .5) * .3 + (1 - h) * .15, norm(1 - h), h, 70)
def rubber():
    r = np.random.default_rng(6)
    grain = noise(r, .25, 90, 512); w = noise(r, 1.5, 2, 90); scr = g(strokes(r, 150, (20, 200), (1, 4)), 1.1); d, i = cells(r, 5200, 2); pebble = norm(d[..., 1] - d[..., 0])
    save('rubber', np.clip(.45 + (w - .5) * .35 + (grain - .5) * .2 + scr * .25, 0, 1), np.clip(.78 + (w - .5) * .25 - scr * .15 + (grain - .5) * .15, 0, 1), w, np.clip(.5 + pebble * .3 + (grain - .5) * .15 - scr * .12, 0, 1), 7)
def slag():
    r = np.random.default_rng(7)
    h = np.zeros((N, N))
    for n, a in ((240, 1.), (900, .5), (3000, .28)):
        d, i = cells(r, n, 1); rad = N / np.sqrt(n) * r.uniform(.35, .8, n); h = np.maximum(h, a * np.sqrt(np.clip(1 - (d[..., 0] / rad[i[..., 0]]) ** 2, 0, 1)))
    flow = noise(r, 1.4, 3, 200, (3, 1)); h = norm(g(h, 1.4) * .7 + flow * .5); f = noise(r, .8, 20, 400); crack = np.clip((noise(r, 1.2, 8, 200) - .7) * 4, 0, 1)
    save('slag', np.clip(.35 + h * .35 + (f - .5) * .4, 0, 1), np.clip(.62 + (f - .5) * .5 - h * .2, 0, 1), np.clip(norm(flow) * .7 + crack * .3, 0, 1), h, 42)
def tread():
    r = np.random.default_rng(8)
    y, x = np.mgrid[0:N, 0:N]; h = np.zeros((N, N)); c = N // 16
    for k in range(2):
        for a in (0, 1):
            u = ((x + (k + a) * c) % (2 * c)) - c; w = ((y + k * c + a * c * 0) % (2 * c)) - c
            if (k + a) % 2: u, w = u, w
            ang = np.pi / 4 if a == 0 else -np.pi / 4
            ox, oy = ((x + (0 if a == 0 else c)) % (2 * c)) - c, ((y + (k * c)) % (2 * c)) - c
            ox = ((x + (a * c) + k * c) % (2 * c)) - c
            p = ox * np.cos(ang) + oy * np.sin(ang); q = -ox * np.sin(ang) + oy * np.cos(ang)
            h = np.maximum(h, np.sqrt(np.clip(1 - (p / (c * .5)) ** 2 - (q / (c * .14)) ** 2, 0, 1)))
    h = np.clip(h * 1.5, 0, 1); f = noise(r, .9, 10, 400); w = noise(r, 1.6, 2, 60); scr = g(strokes(r, 300, (20, 200), (1, 2)), .6); wear = np.clip(h * (.5 + w), 0, 1)
    save('tread', np.clip(.42 + (f - .5) * .3 + wear * .3 + (w - .5) * .3, 0, 1), np.clip(.62 + (f - .5) * .3 - wear * .28 + (w - .5) * .3, 0, 1), wear, np.clip(.25 + h * .6 + (f - .5) * .08 - scr * .06, 0, 1), 13)
ALL = [paint, steel, rust, grime, foil, rubber, slag, tread]
def go(i): ALL[i]()
if __name__ == '__main__':
    want = sys.argv[1:]
    with Pool(4) as p: p.map(go, [i for i, f in enumerate(ALL) if not want or f.__name__ in want], chunksize=1)
