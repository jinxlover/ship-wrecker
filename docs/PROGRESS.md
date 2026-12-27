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
| Sun ignores steel in its way, or never dries a pipe | `cold` |
| A shut valve treated as open, or a vent that carries any length | `cold` |
| A burst that never comes, harms nobody, costs no safety or dents nothing | `cold` |
| Steel does not stop a burst, or several bursts hurt without limit | `cold` |
| A wet cut costs nothing, a wet pipe pays | `cold` |
| A drained tank fills the order | `cold` |
| Pressure lamps stay dark | `cold` |
| Gas slips past full pipes, a warning repeats or names the wrong pipe, a holed room fills | `cold` |
| Sixth ship open from the start, or shut to an old save that earned it | `cold` |
| A part without words, or a cold sound without a file | `cold` |

## Known limits
- A piece takes four slanted cuts, then only straight ones.
- Real frame rate is untested. The browser tests use a software renderer.
- Nobody has listened to the sound. [AUDIO.md](AUDIO.md) has measurements only.
- Only Chromium has been tested.
