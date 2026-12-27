# Progress

- [x] Rules core, six ships, hazards, scoring, unlocking by score (`src`)
- [x] Renderer, models, effects, screen-print interface (`web/src`)
- [x] Sound and music (`tools/audio`, `web/src/audio.js`)
- [x] Native tests, scripted player on all six ships, browser tests
- [x] README, CREDITS, design notes, pictures, `dist/` and the itch zip
- [ ] A person plays it on a real PC: frame rate, flight feel, sound, Firefox, Edge
- [ ] The owner sets their own pars (`PAR` in `src/ships/mod.rs`)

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
| A bounced cut splits the plate under the crosshair | `mirrors` |
| A mirror does not turn the blade over | `mirrors` |
| Plates beside a bounced cut are scored at the old angle | `mirrors` |
| A cut only hits you dead centre | `mirrors` |
| Curved glass bends the same both ways | `mirrors` |
| No warning before a bounce on to fuel | `mirrors` |
| The breaker or the hand fold does not name the mast | `careful` |
| The dashed line ends away from what the words name | `careful` |
| The words hide a seam met head on | `careful` |
| Mirrors show nothing | `browser-test.mjs ship5` |

## Known limits
- A piece takes four slanted cuts, then only straight ones.
- Real frame rate is untested. The browser tests use a software renderer.
- Nobody has listened to the sound. [AUDIO.md](AUDIO.md) has measurements only.
- Only Chromium has been tested.
