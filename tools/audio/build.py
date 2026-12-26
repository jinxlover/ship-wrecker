#!/usr/bin/env python3
"""Render every sound, encode it and write web/audio/manifest.json.
   python3 tools/audio/build.py [name-prefix ...]     (no arguments: everything)"""
import os
os.environ.setdefault('OPENBLAS_NUM_THREADS', '1')
import json, subprocess, sys, time, tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from dsp import *
import sfx, loops, music, rooms

OUT = Path(__file__).resolve().parents[2] / 'web' / 'audio'
PEAK = -2.0      # decibels true peak before encoding
PAD = .12        # loops carry this much of themselves on each side, so the codec never sees an edge

def jobs():
    j = []
    for name, (fn, k, lufs, cat) in sfx.BANK.items(): j += [('shot', f'{name}_{v + 1}', name, v, lufs, cat) for v in range(k)]
    j += [('loop', n, n, 0, l, b) for n, (_, l, b) in loops.LOOPS.items()]
    j += [('stem', n, n, 0, l, layer) for n, (_, _, l, layer) in music.STEMS.items()]
    for n, (_, k, l) in music.STINGS.items(): j += [('sting', f'{n}_{v + 1}', n, v, l, 'sting') for v in range(k)]
    j += [('ir', n, n, 0, 0, 'ir') for n in rooms.ALL]
    return j

def encode(x, path, rate):
    x = np.atleast_2d(x)
    f = x.T.astype('<f4').tobytes()
    subprocess.run(['ffmpeg', '-v', 'error', '-y', '-f', 'f32le', '-ar', str(SR), '-ac', str(len(x)), '-i', '-', '-c:a', 'libopus', '-b:a', f'{rate}k', '-vbr', 'constrained',
                    '-application', 'audio', '-frame_duration', '20', '-map_metadata', '-1', '-fflags', '+bitexact', '-serial_offset', '1', str(path)], input=f, check=True)
def decode(path, ch):
    b = subprocess.run(['ffmpeg', '-v', 'error', '-i', str(path), '-f', 'f32le', '-ar', str(SR), '-ac', str(ch), '-'], capture_output=True, check=True).stdout
    return np.frombuffer(b, '<f4').reshape(-1, ch).T

def trim(x):
    """Cut the silent tail (72 dB down), and fade the last bit."""
    m = np.abs(np.atleast_2d(x)).max(0)
    i = np.nonzero(m > m.max() * db(-60))[0]
    x = x[..., :min(x.shape[-1], i[-1] + N(.03))]
    return fade(x, .0008, min(.12, x.shape[-1] / SR * .25))

def make(job):
    kind, file, name, v, lufs, cat = job
    r = rng(file)
    e = {'file': file + '.ogg', 'cat': cat, 'kind': kind}
    if kind == 'shot':
        x = np.r_[np.zeros(N(.004)), trim(hp(sfx.BANK[name][0](r, v), 22, 1))]; rate = 56 if len(x) > N(1) else 72
    elif kind == 'sting': x = music.STINGS[name][0](r); rate = 96
    elif kind == 'ir': x = rooms.ALL[name](); rate = 128
    else:
        x = loops.LOOPS[name][0](r) if kind == 'loop' else music.STEMS[name][0](r)
        x = np.atleast_2d(x)
        x = np.array([hp(c, 22, 1, True) for c in x])
        L = x.shape[1]
        e |= {'loop': [PAD, PAD + L / SR]}
        if kind == 'stem': e |= {'bars': music.STEMS[name][1]}
        p = N(PAD)
        x = np.concatenate([x[:, -p:], x, x[:, :p]], 1)
        rate = {1: 64, 2: 88}[len(x)] if kind == 'loop' else {1: 72, 2: 120}[len(x)]
    x = np.atleast_2d(x)
    if kind != 'ir': x = x - x.mean(1, keepdims=True) * (2 * np.hanning(x.shape[1]) if kind in ('shot', 'sting') else 1)   # no offset, and still zero at both ends
    if kind != 'ir': x = x * db(PEAK - truepeak(x))
    else: x = x / np.abs(x).max() * .7
    for _ in range(4):
        encode(x, OUT / e['file'], rate)
        d = decode(OUT / e['file'], len(x))
        over = truepeak(d) + 1.15
        if over <= 0: break
        x = x * db(-over - .15)
    e['ch'] = len(x)
    e['dur'] = round(d.shape[1] / SR, 3)
    e['gain'] = round(float((2 / (d ** 2).sum()) ** .5 if kind == 'ir' else db(lufs - loudest(d))), 4)
    if kind in ('shot', 'sting'): e['of'] = name
    return file, e

if __name__ == '__main__':
    t = time.time()
    OUT.mkdir(parents=True, exist_ok=True)
    want = sys.argv[1:]
    js = [j for j in jobs() if not want or any(j[1].startswith(w) for w in want)]
    path = OUT / 'manifest.json'
    old = json.loads(path.read_text())['files'] if want and path.exists() else {}
    js.sort(key=lambda j: {'stem': 0, 'loop': 1, 'sting': 2}.get(j[0], 3))
    with ProcessPoolExecutor(int(os.environ.get('JOBS', 4))) as ex: got = dict(ex.map(make, js))
    files = {k: v for k, v in {**old, **got}.items() if k in {j[1] for j in jobs()}}
    path.write_text(json.dumps({'bpm': music.BPM, 'bar': music.BAR, 'files': dict(sorted(files.items()))}, separators=(',', ':')).replace('},"', '},\n"') + '\n')
    if not want:
        for f in OUT.glob('*.ogg'):
            if f.stem not in files: f.unlink()
    size = sum(f.stat().st_size for f in OUT.iterdir())
    print(f'{len(got)} rendered, {len(files)} in the set, {size / 1e6:.2f} MB, {time.time() - t:.0f} s')
