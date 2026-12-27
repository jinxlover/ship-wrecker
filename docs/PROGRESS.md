# Progress

- [x] Rules core, six ships, hazards, scoring, unlocking by score (`src`)
- [x] Renderer, models, effects, screen-print interface (`web/src`)
- [x] Sound and music (`tools/audio`, `web/src/audio.js`)
- [x] Native tests, scripted player on all six ships, browser tests
- [x] README, CREDITS, design notes, pictures, `dist/` and the itch zip
- [ ] A person plays it on a real PC: frame rate, flight feel, sound, Firefox, Edge
- [ ] The owner sets their own pars (`PAR` in `src/ships/mod.rs`)

## Patient Harrow
- [x] Ship, magnets, sounds, native and browser tests. Design, sources and review log: [ships/patient-harrow.md](ships/patient-harrow.md)
- [x] Seven reviews
- [ ] A person plays it: is the last keeper easy to find, is the carrying fun, how does it sound

## Grave Courtesy
- [x] Ship, charges, sounds, native and browser tests. Design, sources and review log: [ships/grave-courtesy.md](ships/grave-courtesy.md)
- [x] Seven reviews
- [ ] A person plays it: are the under-deck charges findable, how does it sound

## Slow Avalanche
- [x] Ship, running machines, sounds, native and browser tests. Design, sources and review log: [ships/slow-avalanche.md](ships/slow-avalanche.md)
- [x] Seven reviews
- [ ] A person plays it: is stopping a machine on its mark fun the fifth time, how does it sound

## Evening Ropewalk
- [x] Ship, turning cages, sounds, native and browser tests. Design, sources and review log: [ships/evening-ropewalk.md](ships/evening-ropewalk.md)
- [x] Seven reviews
- [ ] A person plays it: is braking in pulls clear and fun, how does it sound

## Unrung Bell
- [x] Ship, molten metal, sounds, native and browser tests. Design, sources and review log: [ships/unrung-bell.md](ships/unrung-bell.md)
- [x] Seven reviews
- [ ] A person plays it: is it clear where metal will run, how does it sound

## Careful Noon
- [x] Ship, mirrors, sounds, native and browser tests. Design, sources and review log: [ships/careful-noon.md](ships/careful-noon.md)
- [x] Seven reviews
- [ ] A person plays it: is the dashed line clear, are the mirrors worth using, how does it sound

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
| Two loose magnets push each other along | `magnets` |
| Steel is not pulled, or from too far, or never cracks a magnet | `magnets` |
| A keeper does not close a magnet, or seats through steel on the poles | `magnets` |
| The display's warnings: where steel goes, how hard, who is in the way, what closing a magnet throws, the last keeper | `magnets` |
| One crash charged again and again, or free | `magnets` |
| Heat never kills a magnet, a burned or open magnet pays in full | `magnets` |
| No field dust, no pull line, no magnet lines on the page | `browser-test ship9` |
| A sound event with no sound | `audio-check.py` |

Not caught by any test, only by eye: the bare finish and FE stamp on steel.

## Known limits
- A piece takes four slanted cuts, then only straight ones.
- A tether between two loose pieces pushes the pair along by itself, on every ship.
- Real frame rate is untested. The browser tests use a software renderer.
- Nobody has listened to the sound. [AUDIO.md](AUDIO.md) has measurements only.
- Only Chromium has been tested.
