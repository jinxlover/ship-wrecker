# Lean Almanac

Science cruiser. **Oskerry Institute**. Hazards: **radiation** (new, rule by the lead agent) and **power** (original: breaker, live runs, coils that hold charge). Large, about the size of Quiet Thunder. File: `src/ships/almanac.rs`. Status is at the bottom.

## Job
Tells how old dead moons are. It maps a moon's magnetism from above, lowers a drill, brings up rock cores, fires neutrons through them and counts what comes back. That count gives the age. Firing neutrons through rock makes the rock radioactive, so the ship carries hot rock home in lead casks. Buyers of the numbers: miners who want to know which moons are worth a claim.

## Who built it
The Oskerry Institute lives on grants. A grant pays for an instrument, never for a hull. So:
- The hull is three second-hand sections that never matched: an old eight-sided tank, a square cargo box and a short six-sided locker, in three faded paints, bolted in a row on one new keel.
- Between any two things there is an **adapter ring** or an **adapter plate**, because nothing was made to fit anything else.
- The instruments are chalk white with one plum band and a stock number. They are the only clean, straight, expensive things aboard, and worth far more than their weight.
- Lettering is stock-keeping and plain orders: `OI 0371`, `OI 0372`, `TEST BY 09`, `HOT SOURCE`, `STAY BEHIND THE LEAD`. The hull sections carry their old owners' numbers, painted out.

## Drive and shape
Seen from above it is a **Y**, and from ahead a wide **V**. Each leg ends in something that must be far from the other two.
- **Stem, aft:** the hot source that powers the ship, on a 5 m stem behind a small lead shield. The shield is close to the source, so a 2.7 m square throws a shadow big enough for the whole ship.
- **Two arms, forward and up:** the tips are 11 m out and 5.7 m up. The field probe on one tip would only hear the ship's own magnets if it sat on the hull. The ray counter on the other would only count the ship's own hot source.
- **The crotch:** people, in the three hull sections.
- **The drive:** two ion engines, a gentle push for months. Arms this long would snap under a hard one. The engines sit wide so their exhaust passes either side of the stem. Two tanks of xenon lie on the store roof.
- **The king post:** a mast on the living box with a stay to each leg. A second stay runs from each arm down to the hull, so the arms are held from above and below.
- **The drill** hangs under the bow section, clear of the keel.

None of the other ships is a Y, has unequal hull sections, or is held up by wire.

Bow is -z. Metres. Everything stands on one keel; every hull stops at its own ring, and the rings bolt to three adapter plates.

| Part | Where | Hangs off |
|---|---|---|
| Keel, three lengths | top at y -1.98, z -5.6 to 7.8 | the yard clamps |
| Adapter plates, 5.3 wide, 4.8 high, 0.16 thick, each with a door | z -3.4, 1.8 and 6.9 | keel |
| Counting room, 8 sides, radius 2.3 | z -8.5 to -3.6, centre y 0.4 | keel, first plate |
| Living box, 4.4 wide, 3.6 high | z -3.2 to 1.6, centre y -0.1 | keel, both plates |
| Core store, 6 sides, radius 2.2 | z 2.0 to 6.7, centre y 0.3 | keel, both plates |
| Stem, two trusses, axis at y 0.45 | z 7.0 to 11.7 | stern plate |
| End frame, 3 m square | z 11.78 | stem |
| Lead, two layers of two slabs, the joints 45 cm apart (crossed joints left a pinhole; a test found it) | z 11.88 to 12.21 | end frame |
| Four struts outside the lead, then the housing frame | corners at 1.52 out, z 11.9 to 12.6 | end frame |
| Hot source housing, three closed sides and three open, six fins, open aft | z 12.7 to 14.9 | housing frame |
| Hot source | z 13.05 to 14.75 | housing, two latches and one plug |
| Breaker box | on top of the stem, z 8.5; its cable goes round the lead on the port side | stem, end frame |
| Arms: foot, inner truss, hinge, outer truss | (2.9, 1.8, -3.4) to (7.1, 3.8, -7.0) to (11.3, 5.8, -10.5), both sides | first plate, stays |
| Engines, each on four struts | x 4.7 each side, z 3.2 to 8.7, bells last | store plates |
| King post | z -1.1, top at y 7.9, with a leg inside down to the deck | ring frame, deck |
| Core drill | z -6.2, down to y -7.5 | counting room belly |

The shadow: from the middle of the source to the cold face of the lead is 2.0 m, half the lead is 1.35 m, so the shadow opens 0.67 m sideways per metre. The arm tips need 0.46, the post top 0.51 and the hull 0.29, so all are dark. The engine bells need 0.86 on their centres, so they stand in the light. They do not mind. The person cutting them does.

The player starts forward of the bow, off to one side, in the shadow. Menu warning: "A hot source on the tail. Stay behind its lead, open the breaker, then cut."

## Rooms
All three were pumped down by the yard before the shift: no air hazard here. A line of sliding doors, never in line with each other, runs from the living box to the stern. Every room is 2.7 m high or more, with a lane at least 0.95 m wide.
- **Counting room.** White panels, the best room aboard. Window in the bow, a loading hatch in the starboard side. A rock tester (two bending magnets with a flight tube between them), a microscope on a desk, and the **counter**: a bench with one bare hot core clipped to it under a lead cover.
- **Living box.** Old cloth and plywood. Bunks, a table, a locker, notebook cases, and the water tank stood against the aft wall, because water stops radiation and the store is next door.
- **Core store.** Lead sheet walls. The **neutron oven**, the machine that makes the rock hot. Three floor-standing lead casks with hot cores in them, and trays of cold cores.

## The hazards together
The hot source is the ship's power supply, so the two hazards are one machine: `Role::Source` is the source itself. Take it away and the ship is dead. Take it away while the breaker is closed and you are cutting its live plug, at arm's length, in its light.

1. **Power.** Until the breaker opens, the two bending magnets and the two engine coils arc every few seconds, and the plug on the source is live. Then the coils take 14 s to drain, or 5 s with the best kit. The breaker box is on the cold side of the shield; its cable goes round the edge to the hot side, as pipes do on real shadow shields. Box and cable are one part, so an open breaker makes the plug on the source dead. The way there is down the stem, in a shadow that gets narrower as you near the shield.
2. **The hot source.** Strong. Held in its housing by two latches and the power plug, on three sides of the tube, each seen only through the gap between two fins. So no single spot sees all three, and none is in the shade. Ways to do it: from far out, slowly, moving round the ship; close and quick; or with the **hand shield**, a loose lead plate clipped to the stem, parked in front of you. Then it has to be towed to the Vault, straight aft. While it moves its light sweeps, and the shield stays behind. Straight ahead of the lead stays dark, the arms and engines light up. Choose where to be before you send it.
3. **The counter.** The cover stands on the bench on two blocks with a hand's width of gap under it, so light already shows along the bench top. Written on it: `HOT CORE UNDER`. Lift the cover and the core is bare in a small room. Think of the way out first: the loading hatch is right beside the bench. Take it off, uncover the core from outside, cut its clip, and send it out sideways and round, not back through the ship.
4. **The casks.** Two are shut: cut the floor clamps and send them whole. The third lies tipped on a block with half its lid gone, and its beam crosses the way through the store. Come at it from its ends or from behind. Loose, it turns, and the beam turns with it.
5. **The shield.** Lead is worth money. Cut a slab while the source is there and there is a lit hole down the length of the ship.
6. **The stays.** The arms and the stem hang on steel cable pulled tight, banded yellow and black. Freed, a cable whips outward: stand to one side. The drill pipe is still pressed into its drill and does the same. These come late, when the rest is clean-up.

### Dose, by distance
Target: the whole limit is spent after this long in the open. Fitted to the lead agent's rule: `HEAT` and `CORE` in `almanac.rs` are set against its `STAY`, so this ship keeps its own strength when the lead tunes that.

| Distance | Hot source | Bare core |
|---|---|---|
| 1.5 m | 1.5 s | 20 s |
| 3 m | 6 s | 80 s |
| 6 m | 24 s | 5 min |
| 12 m | 96 s | |
| 14 m (cutter's reach) | 2 min | |
| 24 m (tether's reach) | 6 min | |

Lead lets one part in a hundred through. The big shield is two layers thick, so behind it there is nothing worth counting.

An expert who flies round at 6 to 12 m and never stops spends 13 to 21 % on the three clamps and 16 to 24 % by the time the source is gone, and 20 to 40 % by the end of the shift. Every 5 % costs 5 safety points. Slow hands spend more. The hand shield is for them: parked between, with its slot on the line to the clamp, it cuts the light a hundredfold while you aim. It does not help while you fly.

### Short cuts, and why they do not pay
- **Cut the whole stem off at the hull and send it.** The bay pays nothing for a source that comes in with other metal on it: a mishap, and everything on the stem is lost, about a ninth of the ship. The test suite must show it scores less than the proper way.
- **Send the bench with core and cover on it.** The same.
- **Open the lids of the good casks.** No gain, and the store is lit.
- **Skip the breaker.** The plug shocks you in the light, and the magnets keep arcing until the source has gone.

Everything else is ordinary salvage once this is done, or done in the shade before it.

**Not a copy of Honest Shadow.** There the source is wound home inside the ship by a machine, and the ship goes dark. Here nothing can be switched off or wound in. Every source leaves the ship by your hand, so the skill is moving a light: the way out, where you stand, and what is between. Quiet Thunder's breaker is one key press; here the wait for the coils is time to spend in the shade.

## Real practice
- Power sources on one boom, magnetometer on another, on the opposite side: Voyager. [NASA instruments page](https://science.nasa.gov/mission/voyager/spacecraft), [1977 design paper](https://ntrs.nasa.gov/citations/19790013187)
- Small shield near the source plus a boom: [SP-100 reference design](https://www.osti.gov/servlets/purl/10184673). Pipes bent round the shield edge: [Prometheus shielding study](https://www.osti.gov/servlets/purl/883444)
- Firing neutrons at rock and counting: [USGS neutron activation](https://www.usgs.gov/usgs-triga-reactor/neutron-activation-analysis)
- A lead box round a counter is ordinary laboratory kit, called a castle. The game calls it a lead cover.

Read as search extracts, not in full.

## Names
Searched the web 27 December 2026: "Lean Almanac" with ship, spaceship, game, Steam, tabletop, book, company, brand, novel: no exact match came back, near names are books on lean management and the board games Almanac: The Dragon Road and The Crystal Peaks. "Threadbare Almanac" was the spare. "Oskerry Institute" and "Oskerry" with research, company, game: nothing. "Vellmoor Institute" was dropped, because a page for a Valdermoor Institute exists. A search does not prove a name is unused.

## Shared lines touched
- `src/ships/mod.rs`: styles, one line each in `PAR`, `SHIPS` and `JOBS`, one arm in `build`.
- `src/sim.rs`: `OPENS`, array sizes from `SHIPS.len()`, `open` wide enough for more than eight ships, three lines in `deliver` for a source sent with metal on it.
- `src/lib.rs`: four save numbers for every ship after the fifth, laid out as the lead agent did for its own; 1024 characters read instead of 256, since twenty ships would not have fitted.
- `src/rays.rs`: `dose_at` adds the light of sources that are parts (`src/hot.rs`); casks count as lead, the oven as heavy machinery. Nothing changes on ships without them.
- `web/src`: models, part lines, stencils, one accent colour. The menu list has no fixed length now.
- `src/sim.rs` again: one call after `physics` (`rails` in `src/hot.rs`). `src/rays.rs`: a hot source left on the ship costs what the lead's costs. `src/systems.rs`: a loaded part rings by its own material.
- `src/lib.rs` again: where this ship's menu camera starts, and a list of coils still draining for the sound.
- `src/systems.rs` again: a breaker is switched within 1.2 m of its box, on every ship. `src/sim.rs` again: one line that counts the sources left. `web/src/ui.js` again: a live-power warning shows above the switch prompt.
- `web/src/ui.js`: which source lights you, the dose line stays up in the dark on a ship with loose sources, a warning on a piece that holds one. `README.md`, `docs/PROGRESS.md`, `docs/DESIGN.md`: rows and counts. `examples/bench.rs`: opens every ship.
- `web/src/geo.js`: stencil gaps, on every ship. `web/src/models.js`: doors, engines, pods, coils and pumps have an extra look on this ship only. `web/src/audio.js`: draining coils.
- Tests and tools: loops run over `SHIPS.len()`. `plate()` in `tests/cutting.rs` skips views along a plate, where the blade rightly takes the seams at its ends first.

## Lead's rule
Lead branch: `claude/modest-mayer-a1j0zp` (Honest Shadow). Merged: 7425843, 4d9ec31, d84b805, 67c2151 and 6feea3e. Its rule, meter, light specks and ticking are used as they are. It has one source, this ship has three, so `src/hot.rs` adds sources that are parts, by the same sum.

## Review log
**Review 1, the idea.** Ten faults, all taken in some form.
1. Cutting the whole stem off in the shade beat the hazard. The bay now pays nothing for a source with other metal on it, and a test must prove the cheat scores less.
2. Three shots from 12 m were nearly free. The latches now sit on three sides between the fins, and there is a dose table. Working from far out stays possible: distance is a real method.
3. It was not said what happens to the power when the source goes. The source is now the supply itself, and its plug is live until the breaker opens.
4. The lead cover hid its trap. It now stands on blocks with a lit gap and a label, and the core has a clip.
5. The engine bells were in the shade by the design's own numbers. Engines moved out to x 4.6.
6. The machine that makes the rock hot was missing. Added the neutron oven.
7. The casks were no hazard. One has now lost half its lid.
8. Too close to Honest Shadow. Moving a source by hand is now the skill, and the text says so.
9. No start position. It is forward, in the shade.
10. Labels read as a joke about a poor institute. Dropped `GRANT 114`, `ON LOAN`, `RETURN TO STORES`, `CAL DUE`. Plain names for converter, castle and spectrometer.

**Review 2, the engineering.** Ten faults.
1. Opening the breaker would never have made the source plug safe, because a separate cable stays live. Breaker and cable are now one part.
2. "Behind the lead: over an hour" was false by the lead agent's own numbers. The big shield is now two layers; the hand shield has true numbers.
3. Nothing held the housing or the source. Added an end frame, four struts outside the lead and a housing frame. The lead joints cross, so no joint is a line of light.
4. The three hull shapes did not meet. Each now ends in its own ring on a flat adapter plate.
5. No doors, and the core left by the bow while the Vault is aft. Doors in all three plates, and a loading hatch in the side.
6. The core store was too small. Longer and wider.
7. The arms, post and engines landed on thin plate. Arms now stand on the adapter plate and are held by stays above and below; the post stands on a ring frame with a leg to the deck; four struts to each engine.
8. Keel, drill and yard clamp clashed. Keel shortened forward, drill moved ahead of it, clamps land on the keel.
9. The Y did not show from the menu camera. Arms and post raised.
10. No gas, no thrusters, no dish, and a false claim about shade while towing. All added or corrected.

Not taken: pylons to two store frames were tried as struts to the store plates beside the frames, because a strut to a ring is hidden under the skin and cannot be cut from outside.

**Review 3, first one ready to cut.** Eleven faults. Nine fixed, one half fixed, one left for a person.
1. One shot from open space freed the hot source. Each clamp now sits in its own slot, shut before and behind, with webs between. Tested over 60,000 places per clamp with the widest blade at every roll: no shot takes all three. Fewer than one place in fifty sees two of them, past the rim; a tighter rim jammed the source in its housing, which is far worse.
2. The clamps could be cut from the shade. Now no place that sees one lets you stay longer than 200 s. Tested.
3. The cores cost more than the hot source. Measured again over eight seeds: the hot source takes 22 to 40 % of the limit when rushed without the shield, the cores usually 5 to 15 % after it.
4. The magnets struck through the hull. A coil inside a room now strikes only inside that room. No other ship has one there. Tested.
5. Nobody was told to send a source bare. Aiming at a loose load with a source in it says "Holds a source. Cut it free first", and the menu says to send each one off alone.
6. Leaving the source cost less than a mishap. It is worth five times as much now, about 5 % of the ship. Tested.
7. "HOT CORE UNDER" on the open-topped cask was wrong. It says "OPEN TOP".
8. The warning named the wrong thing and came late for the cores. It names what lights you, and comes at half the strength for a core.
9. The dose vanished in the shade. It stays on the same line while a source is aboard.
10. The edge of the shadow is sharp. That is what a shadow does. The lead now says "HOT SOURCE BEHIND", the light specks show the lit air, and at the edge there are 7 to 13 s to turn back. **Whether a new player reads that in time needs a person.** Not tested.
11. The short-cut test typed in its clocks. It stays, and tests for 1, 2 and 6 stand beside it.

**Review 4, the whole shift.** Twelve faults. Ten taken, one put to the owner, one refused in part.
1. The danger was over in the first tenth. Now the tipped cask, the cores and the loaded cables come later: in eight scripted shifts the first dose mishap fell anywhere from 67 to 336 s, and loaded beams struck at 72 and 373 s.
2. The stays promised tension and did nothing. They are loaded now, and so is the drill pipe. Eleven pieces instead of fifteen.
3. The hand shield did not do what it said. It has a slot now: a test cuts all three clamps through it with the light cut at least fortyfold. The words and this paper say what it is for.
4. The cores and instruments were nearly worthless. Raised two to eight times.
5. **Last in the list, but smaller than the two before it.** The brief says it goes after Honest Shadow, so it does. Where it belongs once all the new ships are in is the owner's choice; by size it fits after Quiet Thunder.
6. The broken cask asked nothing. It lies tipped now, with its beam across the lane.
7. Oven and arms are plain cargo. The drill pipe and stays got a job. The oven stays plain: a third system in that room would be clutter.
8. Every scripted shift took the quarter-dose mishap. The hot source is a third weaker now. The scripted player still never uses the shield. (Since the lead's d84b805 there is no quarter mark: every twentieth costs 5 points.)
9. The paper's 14 s wait is 5 s with the best kit. Corrected.
10. The post leg stood between the two doors. It leans to starboard now. The lamps also stopped short of the side walls, so those were black; they are lit now.
11. Par is 16:40 now that pieces find their own bay (fastest of eight 501 s). Before that it was 26:50, double the fastest of eight scripted shifts (804 s) with the seamless welds and the pulling bays. It was 930 s before them. A time from a person is still missing.
12. `docs/DESIGN.md` has this ship's rows now. Honest Shadow's are its own agent's to write.

**Review 5, pictures and sound.** Thirteen faults and one in the picture tool. All taken.
1. Two of the three safety texts could not be seen: one sat on the hidden layer of lead, one was on a door that ignored it. Both show now.
2. The tipped cask did not look open. It is a round pot with half a lid, a banded rim, `OPEN TOP` on the lid and the core in sight. The latch is small and at one side.
3. A hot core looked like stone. It has yellow shoes with signs on four sides and an end that glows.
4. The hot source had no mark on its sides. It has four signs and a dull glow between its ribs.
5. The stays' load bands were specks. Each cable has banded sleeves every two metres, solid to the cutter as well.
6. The clamps on the stays hung in the air. They fit now, over solid sockets.
7. The ion engines looked like rockets. The bell is a flat grid with a small tube beside it, and the front is capped.
8. The menu hid the tail. This ship's camera opens on it.
9. The thruster pods and the housing were plain boxes. They have nozzles, ribs and signs.
10. Hidden and reversed labels moved or turned, and three stock numbers that were never drawn are drawn.
11. The stencil gaps cut through the letter I on every ship. They go through the middle of wide letters only.
12. The ray counter was rusty and its number unreadable. Clean, with a chalk number.
13. Sound: a loaded steel part rings like steel when it goes, and coils that are still draining hum lower and lower until they are empty. The sources stay silent themselves: the meter's ticking is their sound.
14. `T.pos` in `tools/scenes.js` read a rotation instead of a place. Fixed.

Checking this found two traps nobody had reported. A tether from the side could wedge the freed hot source in its housing, shining, for a minute or more, and a loose core could catch under the cask's half lid. Both now lie on rails and can only slide straight out; the hot source has a spring behind it. 36 tethers and 16 pulls by hand are tested.

Known and left: in one of twenty scripted shifts a tether caught the whole core store in one piece and swung it round the yard for half an hour. The tether's rules are shared by every ship; a player lets go with one key.

**Review 6, damage elsewhere.** Fourteen faults. Ships 0 to 5 played exactly as before, old saves were safe, 27 of 33 deliberate breaks were caught. All fourteen taken.
1. Switching this ship's radiation off left every Rust test green. A test now stands in the light until the shift ends, and behind the lead.
2. A shared test had been loosened for Honest Shadow too. It is as strict as before there: a leaking flask fails it again.
3. A door of Winter Assembly said its name twice. Second labels on doors are for this ship only now.
4. The paper said 133 s at the clamps; it is 200 s at the very end of the beam. Paper corrected, limit in the test tightened from 229 s to 205 s.
5. Nothing checked that a source sent with metal on it earns no work order. Checked now.
6. The spring behind the hot source hung on a number the lead tunes. It goes by the part's job now.
7. Two display changes had reached Honest Shadow. Taken back.
8. `examples/bench.rs` timed the first ship every time, since long before this branch. It times each ship now.
9. `docs/DESIGN.md`: slowest ship, checks, mishap costs.
10. The stem is a ninth of the ship and the hot source a twentieth, not a sixth and 6 %.
11. The name of the source, the ring of a loaded part and the draining coils had no test. They do now.
12. A save cut off in the middle of a ship's numbers could shut that ship. Half a block now counts as none.
13. README and progress notes said five ships.
14. A wrong default for a sound. Fixed.

Cannot be fixed from here: an older build that opens this game's save writes back only the ships it knows.

**Review 7, a cold look by a first-time player and the owner.** Fourteen faults. The look stood up beside the best ships; the words on the screen did not. Thirteen taken, one in part.
1. The live plug on the source hid its own shock warning behind the prompt for the breaker. The warning always shows now.
2. The breaker could be opened from the hot end of its cable. The switch works at the box only. Tested.
3. Lead casks, the open cask and the hand shield said only "shield". Each says what to do with it.
4. Half the limit could go at the Vault with no red warning. It comes at half the strength now.
5. A source still held by one clamp gave no hint. It says how many clamps hold it.
6. "Hot cores" could be read as the sealed casks. The order and the menu say "bare cores".
7. Heat source, hot source, source: it is "hot source" everywhere.
8. One line of fire could free the cover on the bench and the core under it, in the dark. The clip is under the lead now, so the cover has to go first. Tested from 20,000 places.
9. Rings filled the rooms. A third as many, and none for a piece that is already loose.
10. The coil warning came up all over the ship. It shows only near a coil that could strike. Not taken: letting the light win when both apply. The coil strikes within a second, the light takes many.
11. Doors carried the name of the room you were in. Each face names the room behind it, and the sill text that a rib cut in two is gone from this ship.
12. A flame sign on cold gas thrusters. It says COLD GAS.
13. Two part texts were close to jokes. Rewritten.
14. Nothing said what was still hot. Each delivery of a source says how many are left.

## Status
Finished and ready to cut from start to end. Eight scripted shifts finish it with everything salvaged, in 7:45 to 10:19, scoring 826 to 918. Par is 15:30. Rule merged from the lead's branch up to 6feea3e. Checked last: all native tests that cover the change, scripted shifts on ships 2 to 6, every browser job. At 1080p on High: 38 draw calls, 1.7 million triangles.

Pictures: `docs/shots/ships/lean-almanac/`.

Not tested: a person playing it, sound by ear, frame rate on a real graphics card, the hand shield in use (the scripted player never needs it).
