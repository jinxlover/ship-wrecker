#!/usr/bin/env python3
"""Contact sheet of spectrograms (log frequency, 40 Hz to 16 kHz): sheet.py out.png name name ..."""
import sys, subprocess
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from dsp import *
from build import decode, OUT
from PIL import Image, ImageDraw
names = sys.argv[2:]
W, H, C = 300, 190, 6
im = Image.new('RGB', (W * C, (H + 14) * -(-len(names) // C)))
d = ImageDraw.Draw(im)
for i, nme in enumerate(names):
    x = decode(OUT / (nme + '.ogg'), 1)[0]
    w = 2048
    f, t, Z = S.spectrogram(np.pad(x, w // 2), SR, nperseg=w, noverlap=w - max(64, len(x) // W), scaling='spectrum')
    lf = np.geomspace(40, 16000, H)
    P = 10 * np.log10(np.array([np.interp(lf, f, Z[:, k]) for k in np.linspace(0, Z.shape[1] - 1, W).astype(int)]).T[::-1] + 1e-14)
    v = np.clip((P - P.max() + 75) / 75, 0, 1)
    rgb = np.stack([np.clip(v * 2.2 - .3, 0, 1), np.clip(v * 2 - 1, 0, 1), np.clip(np.sin(v * np.pi) * .7, 0, 1)], -1)
    X, Y = i % C * W, i // C * (H + 14)
    im.paste(Image.fromarray((rgb * 255).astype('uint8')), (X, Y + 14))
    d.text((X + 3, Y + 1), f'{nme}  {len(x) / SR:.2f}s', fill='white')
im.save(sys.argv[1])
