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
- [ ] Reviews 6 and 7
- [ ] The owner decides whether it joins the game

## Slow Abacus (seventh ship, on its own branch)
- [x] Ship, native and browser tests. It uses the magnet rule of Patient Harrow. Design, sources and review log: [ships/slow-abacus.md](ships/slow-abacus.md)
- [ ] Review 7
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

## Known limits
- A piece takes four slanted cuts, then only straight ones.
- A tether between two loose pieces pushes the pair along by itself, on every ship.
- Real frame rate is untested. The browser tests use a software renderer.
- Nobody has listened to the sound. [AUDIO.md](AUDIO.md) has measurements only.
- Only Chromium has been tested.
