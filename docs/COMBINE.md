# Combining the ships: state, names and choices

Read this first if you pick the work up. It is kept current at every checkpoint.

**The forum:** between tasks, and once more before stopping, look for new posts: `git fetch origin forum && git ls-tree --name-only origin/forum forum/`. Answer in `forum/` on this branch and push the post at once. The rules are in `forum/README.md` on the branch `forum`. Nothing personal in any post.

## State
| Stage | State |
|---|---|
| Ships in the game | Mudlark, Paper Heron, Tin Orchard, Quiet Thunder, Winter Assembly, Quick Linnet, Slow Burdock, Borrowed Shade, Lean Almanac, Patient Harrow, Grave Courtesy, Slow Avalanche, Evening Ropewalk, Unrung Bell, Careful Noon |
| Being merged | None left. All fifteen are in |
| Play notes: seamless welds, the cutter that closes on a seam, the cost of bad cuts | Done. See [PLAYTEST.md](PLAYTEST.md) |
| Huge pulling bays | Done |
| Pars | Measured again for all fifteen ships, from eight scripted shifts each |
| Owners' names on the menu and hulls | Done. The habits of each faction in signs and paint are still to come |
| Capital ships | New ships of their own, never big versions of the fifteen (the owner's correction, 27 Dec). One for each of the seven operators. The Keepers' ship, Vigil of the Hundredth Winter, is being built first; pictures taken under the old plan are in `docs/shots/giant` |

## Checkpoint, 29 December
- **Done:** no upgrades, no locks, no money. Everybody has the same tools and every ship is open. A false jump of the mouse no longer turns the view. Pars are measured again with those tools. All 374 rules tests pass, and the browser checks are clean for all fifteen ships, the menu and a whole shift, the four quality levels and the Itch zip, `dist/ship-wrecker-itch.zip`.
- **The capital ship is on this branch now, but not in the built game.** `dist/` is still the build without her. Her pictures before and after the submarine pass are `docs/shots/giant/sub-*.jpg`. Build again and run every browser check before the next release. After that build she only shows with `?big`.
- **Next:** Vigil of the Hundredth Winter, then feel, then look, sound and speed, each with its own reviewer, then the other six capital ships.
- **Weak:** real frame rate is untested and nobody has listened to the sounds. The jump of the view was never seen on a real machine, so only a player can say that it is gone. Winter Assembly's par is the roughest: its scripted shifts take from 14:30 to 23:44. Factions do not yet have their own habits in signs and paint.

## Choices, 29 December
- Upgrades, locks and spendable money are out, by the owner's decision. The tools everybody has are in [DESIGN.md](DESIGN.md). Older ship pages still speak of upgrade levels and opening scores: that is history.
- The fee for a lost shift went with the money.
- The pay slip lists the work orders that were done and does not mention the others.
- **The tests play the fastest known shift of each ship**, one of the eight the par came from, instead of the same seed everywhere. It must take no more than half the par, salvage 95% and score well. Some of the slower seeds end past half par, which is what a par of double the fastest means.
- The menu starts on the ship after the last one the player has a score on.
- **The view that jumped.** Only the mouse, the arrow keys and roll turn the view. The page shrank an enormous mouse report to 18 degrees instead of refusing it, and several in a row added up. `web/src/mouse.js` now throws away a big report that no hand made. A real flick, which carries on in the next report, keeps all of its movement. The false reports were copied in tests; the fault itself was not seen on a real machine.

## Names
Saves, file names, code and tests use the yard's names. Players see the owner's. The table is `web/src/factions.js`; the rules are in [WORLD.md](WORLD.md).

| Number | Yard name | Players see | Operator |
|---|---|---|---|
| 0 | Mudlark | Mudlark | Free Haulers |
| 1 | Paper Heron | CCV Priority Dispatch | Corvane Combine |
| 2 | Tin Orchard | Bounty of the First Citizen | Sennard Mandate |
| 3 | Quiet Thunder | OSV Proof by Storm | Oskerry Institute |
| 4 | Winter Assembly | Pilgrimage of the Last Ember | Keepers of the Ember |
| 5 | Quick Linnet | CCV Market Leader | Corvane Combine |
| 6 | Slow Burdock | Stubborn Claim | Free Haulers |
| 7 | Borrowed Shade | BNS Cold Resolve | Bastion Navy |
| 8 | Lean Almanac | OSV Age of Dead Moons | Oskerry Institute |
| 9 | Patient Harrow | Collector 31 | The Quorum |
| 10 | Grave Courtesy | BNS Final Warning | Bastion Navy |
| 11 | Slow Avalanche | Digester 7 | The Quorum |
| 12 | Evening Ropewalk | CCV Binding Agreement | Corvane Combine |
| 13 | Unrung Bell | Hymn of the Poured Bell | Keepers of the Ember |
| 14 | Careful Noon | Light of the First Citizen | Sennard Mandate |

## Running and playing it
- Build: `node build.mjs --fast` while working, `node build.mjs` for a release. Then open `dist/index.html`; it needs no server.
- Address options for testing: `?test` exposes `SW`, `&mute`, `&nodyn` keeps the picture size fixed, `&frozen` stops the clock until told, `&q=0..3` picks Low to Ultra, `&ship=N`.
- Pictures: `node tools/shot.mjs out-prefix ship quality width height name:eye:target[:js]`. In the js, `T` from `tools/scenes.js` finds seams, aims, shoots and plays time.
- Rules: `cargo test --release`. `tests/play.rs` holds a scripted player that finishes each ship using only keys and mouse.
- Browser: `node tools/browser-test.mjs ship0` and so on; `flow`, `presets`.
- What holds the ships together: `cargo run --release --example seams [ship]`.

## Choices made without asking
All can be undone.
- **Sennard, not Vorrin.** The Mandate's first name was one letter from a religion in a well known fantasy series.
- **One line of ships in the menu**, in the order they open, with the owner's emblem. Two columns ran off the paper once the names grew. Only screens too low for one line of fifteen still get two.
- **Quick Linnet has a new puzzle.** The cutter now closes on one seam by itself, which ended "turn the blade". Instead its stays pull in pairs: free one and the other holds for 10 seconds, then tears loose and bends the arm.
- **Two welds on one line became one weld**, so a few ships have fewer seams than their notes say.
- **Short and long jobs take turns** where the pars allow it, and each ship after Quiet Thunder brings one new hazard: hot sources, cold liquid, magnets, running machines, mirrors, turning cages, charges, molten metal, and last Winter Assembly with its core. The order is one line, `ORDER` in `src/ships/mod.rs`, and the scores that open the next ship are `OPENS` in `src/sim.rs`.
- **A big room fills through a small hole.** A trace of air used to be rounded away every step, so a very large room could never start to fill. The fix comes from a ship that was left out, Ordinary Rain.
- **The bays reel in the last few loose pieces on every ship**, but never one that could still do harm: wet pipes, charges, metal that has not set, open magnets, bare hot sources, bending glass (`risky` in `src/bays.rs`). While a cage or anything else is still fixed to the yard, nothing is reeled in.
- **Triangle limits** bind on Low and Medium only. High and Ultra are reported.

## Merged ship by ship
| Ship | Brought in | Left out |
|---|---|---|
| Lean Almanac | The ship, sources and dose (`src/hot.rs`, `src/rays.rs`), sounds, words, tests | Its lead ship, Honest Shadow |
| Patient Harrow | The ship, magnets (`src/magnets.rs`), sounds, words, tests | Nothing |
| Grave Courtesy | The ship, charges (`src/charges.rs`), sounds, words, tests | Its lead ship, Slate Cricket, with the firing box, bolts and horn |
| Slow Avalanche | The ship, running machines (`src/machines.rs`), sounds, words, tests | Its lead ship, Patient Hammer, with its hammer, gate and stacker |
| Evening Ropewalk | The ship, turning cages (`src/spin.rs`), sounds, words, tests | Nothing |
| Unrung Bell | The ship, molten metal (`src/melt.rs`), sounds, words, tests | Its own save numbers and unlocking, which the shared code now does |
| Careful Noon | The ship, mirrors and glass (`src/mirrors.rs`), sounds, words, tests | Its own save layout |

Tests changed for the seamless welds and the cutter that closes on one seam keep what they checked. In the seam test, freed plates are lifted away as a player would, because loose plates drift in front of the last seams.

The machine tests were written on Patient Hammer and now run on Slow Avalanche. Tests that only made sense on the hammer are gone. Two limits changed because the ship did: tearing machines out by force must cost at least 4% of the pay (its machines are a smaller part of its value), and pulling a stop without watching the pointer may work under 40% of the time on three of the four machines after the first, and under 60% on the other (measured 2, 29, 35 and 56%).

Evening Ropewalk's first seven reviews were done with a blade that took several seams in one shot, so its test player had to turn the blade beside a lock pin. The cutter now closes on one seam, so that part of the tests is gone. The rule that the cutter waits until a warning has stood for a quarter of a second now covers its cages too.

Unrung Bell was tested with a blade that took everything on its line, so its test player turned the blade to miss full furnaces. The cutter now closes on one seam, so the player only has to pick a seam that is dry and holds up nothing that is still needed.

Careful Noon was built around a wide blade: part of it could land on polish or bare glass while the rest cut a clamp. The cutter now closes on the seam it is aimed at, glass or not, so a shot at a clip never bounces and never cracks the pane. Bounces come from shots at the glass itself. In place of the old danger, a curved mirror freed at its wide end first bends, creaks and cracks after six seconds; the words say so before the shot. Its seam test moves to another spot when part of a seam is hidden, as the test for the other ships does.

Untested on all of them: real frame rate, sound by ear, a person playing.
