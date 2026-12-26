# Audio

Every sound is synthesised by our own scripts, with fixed seeds. Nothing is downloaded or sampled, so there is nothing to license.
Nobody has listened to any of it: everything below is a measurement, not a judgement.

## What exists
- `tools/audio/dsp.py` synthesis kit: plate and shell modes, stick and slip, shaped noise, spectral tones, measuring.
- `tools/audio/sfx.py` one-shots, `loops.py` loops, `music.py` score, `rooms.py` impulse responses, `build.py` renders and encodes.
- `web/audio/` 335 Ogg Opus files (9.5 MB) and `manifest.json`: file, category, loop points, and the gain that brings each to its planned loudness.
- `web/src/audio.js` the engine, class `Sound`. No dependencies.

Struck metal is the bending modes of a real plate size and thickness, hit at a different point for each take; damping follows the material. Creaks and groans are stick-slip through those same modes. Loops and music are computed on a ring, so the end already leads into the start.

Breath and heartbeat are single takes that the engine places one after another, not loops, so they can speed up without changing pitch.

**Music:** 64 bpm, D minor, 3.75 s to the bar. Calm (drone 16 bars, bowed steel 12, pulse 4), working (percussion 8, bass 16), danger (8), menu (16), two win and two fail stings. The different lengths line up again only after 48 bars, so it repeats less.

## How it behaves
- **Two paths.** Air: full range, positioned, with room echo. Body: dull and close, the only path in vacuum. `atmos` blends them, and only for a source inside the player's room. Things the player touches stay closer and clearer.
- **Buses:** music, effects, ambience, interface, then a gentle limiter and a soft ceiling that nothing can pass.
- **Limits:** 40 sounding at once in total, loops and music included, plus a limit per category. The quietest gives way.
- **Cutter:** `shot` has six takes, each 0.75 s or less: crack, thump, short sizzle. Most of a take is over within 0.2 s, so fire at 0.28 s stays separate. A blade that parts many seams plays at most three clamps, 0.01 to 0.09 s apart and each quieter. The `reload` tick waits two frames, so it is silent while the trigger is held.
- After a cut the hull sometimes answers with a creak or groan.
- **Music** decides 0.3 s before each bar line and changes only on it. Alarms, blasts and stings duck music and ambience.
- A missing or broken file is skipped; the rest plays on.
- The mix was levelled at the default volumes: master .8, music .7, effects 1, ambience .8, interface .8.

`load(name)` gets a file name in `web/audio` (`manifest.json` first) and must return a fresh `ArrayBuffer` each time, because decoding empties it.
`frame()` also takes an optional `engine` (0..1) for an engine room. Without it, pressurised rooms over 250 cubic metres get some engine rumble.
`frame()` reads `reload` (0..1, 1 = ready) and `heat` (0..1) for the cutter.
`event()` also knows `latch` and `coolant`, which the game does not send yet. A `vent` within 6 m of the ember plays as coolant, and `alarm` picks its voice from where it is and whether anything burns.

## Rebuild and check
```
python3 tools/audio/build.py              # everything, one to two minutes; needs numpy, scipy, ffmpeg with libopus
python3 tools/audio/build.py cut_ creak   # only names starting with these
python3 tools/audio-check.py              # about a minute; needs Playwright; exits 1 on failure
python3 tools/audio/sheet.py out.png cut_weld_1 groan_2   # spectrograms (also needs Pillow)
```

## Measured
