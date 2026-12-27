# Progress

- [x] Rules core, five ships, hazards, scoring, unlocking by score (`src`)
- [x] Renderer, models, effects, screen-print interface (`web/src`)
- [x] Sound and music (`tools/audio`, `web/src/audio.js`)
- [x] Native tests, scripted player on all five ships, browser tests
- [x] README, CREDITS, design notes, pictures, `dist/` and the itch zip
- [ ] A person plays it on a real PC: frame rate, flight feel, sound, Firefox, Edge
- [ ] The owner sets their own pars (`PAR` in `src/ships/mod.rs`)

## Patient Harrow (sixth ship, on its own branch)
- [x] Ship, magnets, sounds, native and browser tests. Design, sources and review log: [ships/patient-harrow.md](ships/patient-harrow.md)
- [x] Review 7. Pictures: [shots/ships/slow-abacus](shots/ships/slow-abacus)
- [ ] The owner decides whether it joins the game. `dist/` on this branch is still the five-ship build and is not committed on purpose: run `node build.mjs` first to play all six

## Slow Abacus (seventh ship, on its own branch)
- [x] Ship, native and browser tests. It uses the magnet rule of Patient Harrow. Design, sources and review log: [ships/slow-abacus.md](ships/slow-abacus.md)
- [x] Review 7. Pictures: [shots/ships/slow-abacus](shots/ships/slow-abacus)
- [ ] The owner decides whether it joins the game

## Tests
- `npm test`, or `cargo test --release` and `node tools/browser-test.mjs`
- `cargo run --release --example look -- 0 out.ppm` draws a ship's shapes without a browser. `--example names` lists every part.

## Proof that the tests can fail
Each rule was broken on purpose in a copy. A test failed every time.

| Broken rule | Caught by |
|---|---|
| Splitting a plate makes value | `cutting` |
| Air never leaves a vented room | `systems` |
| Fuel passes shut valves | `systems` |
| Coils never drain | `systems` |
| Loaded beams never spring | `systems` |
| Save fields in the wrong order | `systems` |
| Mishaps cost nothing | `score` |
| Time ignored | `score` |
| Two loose magnets push each other along | `magnets` |
| Steel is not pulled, or from too far, or never cracks a magnet | `magnets` |
| A keeper does not close a magnet, or seats through steel on the poles | `magnets` |
| The display's warnings: where steel goes, how hard, who is in the way, what closing a magnet throws, the last keeper | `magnets` |
| One crash charged again and again, or free | `magnets` |
| Heat never kills a magnet, a burned or open magnet pays in full | `magnets` |
| Sixth ship's save numbers swapped, dropped or cut off | `magnets`, `browser-test flow` |
| Sixth ship cannot be opened | `browser-test ship5` |
| No field dust, no pull line, no magnet lines on the page | `browser-test ship5` |
| A sound event with no sound | `audio-check.py` |

Not caught by any test, only by eye: the bare finish and FE stamp on steel.

## Known limits
- A piece takes four slanted cuts, then only straight ones.
- A tether between two loose pieces pushes the pair along by itself, on every ship.
- Real frame rate is untested. The browser tests use a software renderer.
- Nobody has listened to the sound. [AUDIO.md](AUDIO.md) has measurements only.
- Only Chromium has been tested.
