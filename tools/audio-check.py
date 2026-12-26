#!/usr/bin/env python3
"""Measure the sound set and the engine. Exit code 1 if anything is out of bounds. About a minute.
   python3 tools/audio-check.py            everything
   python3 tools/audio-check.py files      only the rendered files
   python3 tools/audio-check.py engine     only the browser part (scene loudness and rules)"""
import json, re, subprocess, sys, tempfile, time
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'tools' / 'audio'))
from dsp import *
from build import decode, OUT

def ebur(path):
    t = subprocess.run(['ffmpeg', '-nostats', '-i', str(path), '-af', 'ebur128=peak=true:framelog=quiet', '-f', 'null', '-'], capture_output=True, text=True).stderr
    t = t[t.rindex('Summary:'):]
    g = lambda k: float(re.search(k + r':\s+(-?[\d.]+|-inf|nan)', t).group(1))
    return {'lufs': g('I'), 'peak': g('Peak'), 'lra': g('LRA')}

def seam(x, s, e):
    """How the jump over the wrap ranks beside ordinary moments of the same file. 1 = as large as the largest elsewhere."""
    body = x[s:e]
    y = np.r_[body[-9600:], body[:9600]]
    c = 9600
    d1, d2 = np.abs(np.diff(body)), np.abs(np.diff(body, 2))
    out = {'step': abs(y[c] - y[c - 1]) / d1.max(), 'slope': max(abs(y[c + 1] - 2 * y[c] + y[c - 1]), abs(y[c] - 2 * y[c - 1] + y[c - 2])) / d2.max()}
    w = 2048
    cs = np.r_[0, np.cumsum(body ** 2)]
    lv = 20 * np.log10(np.sqrt(np.maximum(cs[w:] - cs[:-w], 0) / w) + 1e-5)
    jump = np.abs(lv[w:] - lv[:-w])          # level step at every single place in the file
    order = np.argsort(-jump[::97])[:150] * 97 + w
    at = np.r_[order, rng('seam').integers(w, len(body) - w, 300)]   # the biggest onsets, and 300 anywhere
    win = np.hanning(w)
    lev = lambda z, i: np.array([20 * np.log10(np.sqrt(np.mean(z[i - w:i] ** 2)) + 1e-5), 20 * np.log10(np.sqrt(np.mean(z[i:i + w] ** 2)) + 1e-5)])
    def spec(z, i):
        a, b = (np.abs(np.fft.rfft(q * win)) for q in (z[i - w:i], z[i:i + w]))
        k = np.unique(np.geomspace(2, w // 2, 24).astype(int))
        A, B = (10 * np.log10(np.add.reduceat(q ** 2, k) + 1e-6) for q in (a, b))
        return np.sqrt(np.mean((A - B) ** 2))
    out['rms'] = abs(np.diff(lev(y, c))[0]) / jump.max()
    out['spectrum'] = spec(y, c) / max(spec(body, i) for i in at)
    return {k: round(float(v), 3) for k, v in out.items()}

def check(item):
    name, f = item
    p = OUT / f['file']
    bad = []
    x = decode(p, f['ch'])
    r = {'name': name, 'cat': f['cat'], 'kind': f['kind'], 'sec': x.shape[1] / SR, 'peak': ebur(p)['peak'], 'dc': float(np.abs(x.mean(1)).max())}
    if r['peak'] > -1: bad.append(f"true peak {r['peak']}")
    if r['dc'] > .002 and f['kind'] != 'ir': bad.append(f"dc {r['dc']:.4f}")
    m = np.abs(x)
    flat = (m[:, 2:] > .985 * m.max()) & (np.diff(x, 1)[:, 1:] == 0) & (np.diff(x, 1)[:, :-1] == 0)
    if flat.any(): bad.append('flat tops (clipping)')
    if abs(r['sec'] - f['dur']) > .03: bad.append('length changed since the manifest')
    if 'loop' in f:
        s, e = (int(round(q * SR)) for q in f['loop'])
        if 'bars' in f and abs((e - s) / SR - f['bars'] * BARSEC) > 1e-6: bad.append('not a whole number of bars')
        if x.shape[1] < e: bad.append('file ends before its loop point')
        r['seam'] = {}
        w = N(.02)     # the engine does this blend when it decodes a loop (heal in web/src/audio.js)
        x = x.copy()
        x[:, e - w:e] += (x[:, s - w:s] - x[:, e - w:e]) * (np.arange(w) + 1) / w
        for c in x:
            for k, v in seam(c, s, e).items(): r['seam'][k] = max(v, r['seam'].get(k, 0))
        if max(r['seam'].values()) > 1: bad.append(f"seam {r['seam']}")
    elif f['kind'] != 'ir':
        ends = np.abs(x[:, [0, -1]]).max()
        if ends > .02: bad.append(f'starts or ends off zero ({ends:.3f})')
    r['bad'] = bad
    return r

MAN = json.loads((OUT / 'manifest.json').read_text())
BARSEC = MAN['bar']

def files():
    with ProcessPoolExecutor(4) as ex: rs = list(ex.map(check, MAN['files'].items(), chunksize=4))
    size = sum(f.stat().st_size for f in OUT.iterdir()) / 1e6
    print(f'\nFiles: {len(rs)}, {size:.2f} MB (limit 14)\n{"category":<11}{"files":>6}{"seconds":>9}{"worst peak dBTP":>17}{"worst DC":>10}')
    for c in sorted({r['cat'] for r in rs}):
        g = [r for r in rs if r['cat'] == c]
        print(f"{c:<11}{len(g):>6}{sum(r['sec'] for r in g):>9.1f}{max(r['peak'] for r in g):>17.1f}{max(r['dc'] for r in g):>10.5f}")
    print(f'\nLoop seams: jump at the wrap / largest jump elsewhere in the file (pass: at most 1)\n{"loop":<18}{"seconds":>8}{"step":>7}{"slope":>7}{"rms":>7}{"spectrum":>10}')
    for r in rs:
        if 'seam' in r: q = r['seam']; print(f"{r['name']:<18}{MAN['files'][r['name']]['loop'][1] - MAN['files'][r['name']]['loop'][0]:>8.2f}{q['step']:>7.2f}{q['slope']:>7.2f}{q['rms']:>7.2f}{q['spectrum']:>10.2f}")
    bad = [f"{r['name']}: {b}" for r in rs for b in r['bad']] + ([f'{size:.1f} MB is over 14'] if size > 14 else [])
    few = {}
    for n, f in MAN['files'].items():
        if 'of' in f: few[f['of']] = few.get(f['of'], 0) + 1
    bad += [f'{n}: only {k} take' for n, k in few.items() if k < 2]
    # prove the seam test can fail: end two loops in the wrong place
    for n in ('thruster', 'mus_calm_drone', 'ember'):
        x = decode(OUT / MAN['files'][n]['file'], MAN['files'][n]['ch'])[0]
        s, e = (int(q * SR) for q in MAN['files'][n]['loop'])
        z = x.copy(); z[e - N(.6):e] *= np.linspace(1, .05, N(.6))      # sinks away, then jumps back
        if max(seam(z, s, e).values()) <= 1: bad.append(f'the seam test did not notice a broken {n}')
    return bad

def engine():
    bad = []
    with tempfile.TemporaryDirectory() as d:
        w = f'{d}/scene.wav'
        p = subprocess.run(['node', str(ROOT / 'tools' / 'audio-check.mjs'), w], capture_output=True, text=True, timeout=300)
        if p.returncode: return ['browser run failed: ' + p.stderr[-800:]]
        o = json.loads(p.stdout.strip().splitlines()[-1])
        s = ebur(w)
    print(f"\nMixed scene, 60 s through the real engine: {s['lufs']} LUFS (target -18 +/- 2), true peak {s['peak']} dBTP (limit -1), range {s['lra']} LU, at most {o['scene']['peakVoices']} sounding at once")
    ok = lambda c, t: (print(('  ok    ' if c else '  FAIL  ') + t), None if c else bad.append(t))
    ok(-20 <= s['lufs'] <= -16, 'scene loudness'); ok(s['peak'] <= -1, 'scene true peak')
    ok(o['locked'] == {'contexts': 0, 'loads': 0, 'state': 'locked'}, 'nothing is created or loaded before the first gesture')
    ok(o['opened']['contexts'] == 1 and o['opened']['state'] == 'running' and not o['opened']['missing'], f"one gesture opens one context, {o['opened']['loaded']} files decoded")
    ok(not o['events']['unknown'] and not o['events']['silent'], f"all {o['events']['names']} event names in src make a sound, in vacuum and in air {o['events']['unknown'] + o['events']['silent']}")
    ok(o['takes']['sameTwice'] == 0, f"no take twice running in {o['takes']['banks']} banks")
    ok(o['flood']['peak'] <= 40, f"200 events in {o['flood']['ms']} ms with every loop on: at most {o['flood']['peak']} sounding (limit 40), frame() {o['flood']['frameMs']} ms")
    c = o['cutter']
    ok(c['heard'] == c['fired'] and not c['same'] and c['mostAtOnce'] <= 4, f"cutter held down: {c['heard']} of {c['fired']} shots heard, no take twice running, at most {c['mostAtOnce']} overlapping")
    ok(c['heldTicks'] == 0 and c['ticks'] == 1, f"reload tick: {c['heldTicks']} while held, {c['ticks']} on release")
    ok(c['blow'] <= 5 and len(set(c['cutStarts'])) == 3, f"a blade through 7 seams and a plate is {c['blow']} voices, clamps starting at {c['cutStarts']} s")
    m = o['music']
    ok(m['changes'] > 8 and m['worstMs'] < .5 and not m['offBar'], f"{m['changes']} music changes, furthest from a bar line {m['worstMs']} ms")
    ok(all(abs(q['bar'] - round(q['bar'])) < 1e-6 for q in o['scene']['layers']), 'scene layer changes on bar lines')
    ok(o['pause']['paused'][0] < .02 and o['pause']['after'] > .95, f"pause closes effects and ambience and reopens them {o['pause']}")
    ok(not o['junk'], f"missing and broken fields are tolerated {o['junk']}")
    ok(o['holes'][0]['voices'] > 0, f"plays on with files missing {o['holes']}")
    ok(abs(o['limiter']['quiet']) < .3 and o['limiter']['huge'] <= -1, f"limiter: quiet tone {o['limiter']['quiet']} dB, +18 dB tone comes out at {o['limiter']['huge']} dB")
    ok(not o['errors'], f"no page errors {o['errors'][:3]}")
    return bad

if __name__ == '__main__':
    t, what = time.time(), sys.argv[1:] or ['files', 'engine']
    bad = (files() if 'files' in what else []) + (engine() if 'engine' in what else [])
    print(f'\n{"PASS" if not bad else "FAIL"} in {time.time() - t:.0f} s'); [print('  -', b) for b in bad]
    sys.exit(bool(bad))
