# Audio

Every sound is synthesised by our own scripts, with fixed seeds. Nothing is downloaded or sampled, so there is nothing to license.
Nobody has listened to any of it: everything below is a measurement, not a judgement.

## What exists
- `tools/audio/dsp.py` synthesis kit: plate and shell modes, stick and slip, shaped noise, spectral tones, measuring.
- `tools/audio/sfx.py` one-shots, `loops.py` loops, `music.py` score, `rooms.py` impulse responses, `build.py` renders and encodes.
- `web/audio/` 478 Ogg Opus files (11.3 MB) and `manifest.json`: file, category, loop points, and the gain that brings each to its planned loudness.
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
- The mix was levelled at the default volumes: master .7, music .8, effects 1, ambience .9, interface .9 (the same as in `web/src/main.js`).

`load(name)` gets a file name in `web/audio` (`manifest.json` first) and must return a fresh `ArrayBuffer` each time, because decoding empties it.
`frame()` also takes an optional `engine` (0..1) for an engine room. Without it, pressurised rooms over 250 cubic metres get some engine rumble.
`frame()` reads `gas` and `simmer` (a place and a strength) for the cold ship: gas leaving a vent, and liquid climbing in a shut pipe. `pipe_burst` is a pipe bursting, `flash` one being cut wet; `pipe_tick` is the pipe knocking as its pressure climbs.
`frame()` reads `reload` (0..1, 1 = ready) and `heat` (0..1) for the cutter.
Patient Harrow adds `mag_grip`, `mag_seat`, `mag_slam`, `mag_slide`, `mag_free` and `mag_tick` (the field meter in the suit), and the loop `magnet`. `frame()` takes `field` (0..1) for the meter and `mags` for the open magnets.

Grave Courtesy adds `lead` (the plug coming off), `draw` (a charge sliding out), `tick` (a loose charge moving too fast) and `cook` (a warmed case). `frame()` takes `shell` (0..1), a faint hum through the hull in its airless rooms.

Slow Avalanche adds `hiss` (a machine is about to move), `ram`, `mach_slam` and `mach_seat` (it travels, strikes, settles), `lever`, `pin`, `knock` (its bottle is empty), `struck` and `tear`. `frame()` takes `gears`: a place and a speed for each running machine, and the nearest two are heard.

Evening Ropewalk adds the loops `cage` (its pitch is the speed of the cage), `retarder` (a brake that is on) and `shake`, and the shots `brake_on`, `brake_off`, `burnout`, `pin` (event `lock_pin`) and `throw`. `frame()` takes `cages`, in the order the core writes them.

Unrung Bell adds the loop `pour` (at the hole, and lower where the metal lands) and the shots `pierce`, `spatter`, `sizzle`, `plug` and `set`. `frame()` takes `pours`.

Careful Noon adds `glass` (a pane cracks), `ring` (a cut goes off polish), `swing` and `stop` (the shell folds) and `wait` (the cutter holds for a warning), and uses `creak` for a mirror that hangs by one clip. All use recordings that were already in the game.
`event()` also knows `latch` and `coolant`, which the game does not send yet. A `vent` within 6 m of the ember plays as coolant, and `alarm` picks its voice from where it is and whether anything burns.

## Rebuild and check
```
python3 tools/audio/build.py              # everything, one to two minutes; needs numpy, scipy, ffmpeg with libopus
python3 tools/audio/build.py cut_ creak   # only names starting with these
python3 tools/audio-check.py              # about a minute; needs Playwright; exits 1 on failure
python3 tools/audio/sheet.py out.png cut_weld_1 groan_2   # spectrograms (also needs Pillow)
```

## Measured
```

Files: 351, 9.84 MB (limit 14)
category    files  seconds  worst peak dBTP  worst DC
alarm          10      5.9             -1.7   0.00148
ambience        3     64.7             -1.5   0.00019
breath         24     23.5             -1.6   0.00078
calm            3    120.7             -1.9   0.00018
cutter         10      5.3             -1.7   0.00044
danger          1     30.2             -1.9   0.00004
fx             16    153.8             -1.2   0.00083
hazard         60    127.2             -1.2   0.00141
impact         72     58.2             -1.2   0.00167
ir              3      5.4             -2.4   0.00098
machine        35     70.7             -1.2   0.00131
menu            1     60.2             -2.1   0.00004
ship           11     30.0             -1.2   0.00025
sting           4     32.0             -1.8   0.00014
suit           32     15.2             -1.3   0.00051
tool           48     42.8             -1.2   0.00184
ui             31     22.8             -1.5   0.00186
work            2     90.5             -1.5   0.00037

Loop seams: jump at the wrap / largest jump elsewhere in the file (pass: at most 1)
loop               seconds   step  slope    rms  spectrum
boiloff               9.00   0.06   0.16   0.20      0.44
coil                  6.00   0.05   0.02   0.14      0.36
ember                12.00   0.14   0.38   0.60      0.42
engine               16.00   0.44   0.11   0.42      0.28
fire                 10.00   0.00   0.01   0.17      0.41
leak                  7.00   0.14   0.17   0.24      0.50
magnet                9.00   0.02   0.20   0.19      0.35
mus_calm_bow         45.00   0.00   0.00   0.04      0.63
mus_calm_drone       60.00   0.05   0.22   0.42      0.27
mus_calm_pulse       15.00   0.02   0.00   0.35      0.64
mus_danger           30.00   0.08   0.02   0.80      0.60
mus_menu             60.00   0.11   0.05   0.08      0.69
mus_work_bass        60.00   0.00   0.00   0.77      0.94
mus_work_perc        30.00   0.01   0.00   0.40      0.15
press_idle            8.00   0.01   0.00   0.22      0.09
press_run            10.00   0.04   0.03   0.03      0.18
reel                  6.00   0.23   0.09   0.26      0.37
room                 18.00   0.16   0.53   0.07      0.59
shop_idle             8.00   0.07   0.13   0.04      0.41
shop_run             10.00   0.17   0.10   0.05      0.26
simmer                8.00   0.01   0.02   0.33      0.75
strain               12.00   0.00   0.00   0.03      0.25
suit                 16.00   0.38   0.36   0.45      0.39
thruster              6.00   0.10   0.20   0.09      0.50
vault_idle           12.00   0.00   0.01   0.19      0.28
vault_run            10.00   0.01   0.00   0.54      0.08
yard                 30.00   0.11   0.30   0.56      0.53

Mixed scene, 60 s through the real engine: -18.4 LUFS (target -18 +/- 2), true peak -2.4 dBTP (limit -1), range 9.4 LU, at most 24 sounding at once
  ok    scene loudness
  ok    scene true peak
  ok    nothing is created or loaded before the first gesture
  ok    one gesture opens one context, 351 files decoded
  ok    all 34 event names in src make a sound, in vacuum and in air []
  ok    no take twice running in 110 banks
  ok    200 events in 1007 ms with every loop on: at most 40 sounding (limit 40), frame() 0.025 ms
  ok    cutter held down: 21 of 21 shots heard, no take twice running, at most 3 overlapping
  ok    reload tick: 0 while held, 1 on release
  ok    a blade through 7 seams and a plate is 5 voices, clamps starting at [0.012, 0.038, 0.086] s
  ok    18 music changes, furthest from a bar line 0 ms
  ok    scene layer changes on bar lines
  ok    pause closes effects and ambience and reopens them {'paused': [0, 0.009, 0.458], 'after': 1}
  ok    missing and broken fields are tolerated []
  ok    plays on with files missing [{'missing': 118, 'voices': 37}, {'missing': 351, 'voices': 0}]
  ok    limiter: quiet tone 0 dB, +18 dB tone comes out at -2.89 dB
  ok    no page errors []

PASS in 51 s
```
The scene covers quiet flight, single and held cutter fire, a blade through seven seams, impacts, a pressurised room, leak, fire, alarm, explosion and three deliveries.
Held at 0.28 s, the cutter is 32% quieter from the fifth shot on.
