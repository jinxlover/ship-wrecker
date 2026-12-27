# Patient Harrow, a lane sweeper

Status: ready to cut. All seven reviews done. Source: `src/ships/harrow.rs` and `src/magnets.rs`. Its own tests: `tests/magnets.rs`.

## Job
Ships lose steel: bolts, hatches, anchors, whole girders. It drifts along the lanes in streams. The Patient Harrow matches speed with a stream, spreads its magnets across it and lets the steel come to them. It is the airfield magnet bar, the kind towed down a runway to pick up nails, built for space.

How it empties itself: the poles face **aft**, over a wide chute. The crew lays a **keeper**, a thick steel bar, across a magnet's poles. The field closes and the catch lets go. Then a gentle push from the engine moves the ship ahead, and the catch is left behind: down the chute and into the hold. There a floor magnet keeps it. Keepers come off again to sweep. This ship was laid up after its last sweep with every keeper on its rack and the catch still on the poles.

Menu text
- Kind: Lane sweeper
- Blurb: Combs lost steel out of the shipping lanes, so nothing hits it at speed.
- Warning: The magnets need no power and never switch off. Loose steel flies to them. Cover the poles with a keeper first.

## Why it is this shape
- A **sweep beam** 19 m wide goes first, held ahead of the hull on two booms. The width is the job: one pass, one wide strip. It sits level with the top of the hull, so its ends stand out on both sides from any angle.
- Three **sweep magnets** hang on its aft face. Bronze **tines** hang from its front edge like the teeth of a harrow and turn big pieces aside, poles down. Bronze, because steel tines would stick.
- A **bronze chute** 16 m wide at the beam narrows to 6 m at the hold. It catches what all three magnets drop. The booms carry it from below.
- **Braces** under tension tie the ends of the beam back to the hull, because the beam hangs 5 m past its booms.
- A **steering jet** on each end of the beam swings the long bar round, and brakes and pitches the ship. Steel, and close to the wing magnets.
- A low, wide **hold with no roof**, like a hopper barge. The yard lifts the catch straight out. A **gate** at its mouth, worked by two winches, lies flat while the ship sweeps.
- The **cab** stands high on a stand at the back of the hold. The operator looks over the hold straight at the poles.
- **One big slow engine** on the centre line at the very stern: a steady push for weeks, and no exhaust near the catch. It heats argon, which does not burn, from four tanks round it, and a permanent magnet keeps the hot gas off its walls. A sealed power plant, run down by the last crew, and two radiators serve it. The other five ships have two or more engines.
- The crew goes in through the hold door, into the cabin. The cab has its own hatch in its back wall.
- Outline: a harrow. A wide toothed bar and a funnel in front, a low open barge, a tall cab.

## What is steel and what is not
Skin, frames, beam and booms are aluminium or titanium and are **painted**. Tines and chute floor are bronze. Steel is used where nothing softer lasts: chute rails, wear plates, hold gate, winches, boom braces, steering jets, keel, decks, lockers, engine, keepers, and the catch. **On this ship bare metal is steel**: dark, rust-streaked, stencilled `FE`, and bearded with filings when a field reaches it. The display says `Steel` before the cut that would send a piece flying, at the clamp as well as on the piece, and draws the way it would go.

## New system: magnets that never switch off
| Rule | What happens | Numbers |
|---|---|---|
| **Pull** | Loose steel speeds up towards open poles, from any side | Reach 8 m. Push at distance d: 7 x (1 - d/8)^2 m/s2, the same for any weight |
| **Tether against pull** | A tether pulls light steel at up to 12 m/s2 and wins. On heavy steel its strength runs out | At the poles, tether levels hold 143, 214, 329, 500 and 743 kg. Further out, more |
| **Grip** | Steel that touches an open magnet, or steel already on one, stays. A tether cannot take it off | Any face of the magnet |
| **Slide** | The grapple can: drag it **sideways** along the face, never straight off. Then keep hold, or it flies back | It creeps at 1.6 m/s and lets go after 1.2 m |
| **Slam** | Steel over 30 kg that lands too fast cracks the magnet | 4.8 m/s, which needs a clear fall of about 2.5 m. Mishap 15, once for a crash however many pieces follow, and never twice for the same piece on the same magnet. Magnet loses 20% of its pay, the piece half |
| **Struck** | Pulled steel that hits the player | From 3.5 m/s. Mishap 15, up to 25 suit |
| **Keeper** | Bring it to the front of the poles with the grapple. Slow, it seats and latches; its faces are ground flat, so it allows less than other steel. The field closes and the catch lets go | 600 kg, so the pull on it reaches 4200 N. The starting grapple (1700 N) loses it about 3 m out, the best one never does. It must seat below 3 m/s |
| **Blocked** | Steel lying across the poles keeps a keeper out. Slide it off first. Steel on the sides of a magnet does not matter | |
| **Loose magnet** | An open magnet cut free is pulled to the nearest steel itself, and to other magnets. It drags its beam along | Same numbers |
| **Sent open** | It snaps on to the Vault gate | Mishap 15, half its pay, and it does not count for the work order |
| **Heat** | The way out. Shots heat a magnet; past the limit the field is gone for good. The display warns after the first | Three shots, at least 1.2 s apart to count. Mishap 20, 80% of its pay |
| **Not steel** | Not pulled. Moving through a field stirs currents in it that brake it, so aluminium and bronze freed near a magnet drift to a stop there. That helps: they wait for a tether. Titanium, glass and wood hardly notice | Up to 1.5 per second at the poles |

Weights are set for each piece of steel in `src/ships/harrow.rs`: scrap 90, hatch 150, chute rail 160, brace 210, winch 240, girder 260, wear plate 300, bale 340, steering jet 380, gate 420, anchor and keel 520, keeper 600, deck 650, hold floor 900 kg. A magnet is 780. Magnets and keepers both go to the Vault, and a seated keeper is paid with its magnet.

### The skill
Every cut near a magnet asks one question: *where will this go when it is free?* Four good answers, and choosing is the game:
1. Tether it first, if it is light enough for the tether to win.
2. Let it go when it is close. A short fall lands soft, and the magnet holds it like a third hand.
3. Close the magnet first.
4. Cut the big piece smaller until 1 or 2 works.

And one trick: tether a magnet's catch while it is gripped, two or three pieces. Seat the keeper, and they all leave for the bays together.

### How the player sees it
- **Steel dust** hangs round each open magnet in the curved lines of its field. No field, no lines. The outer edge of the dust is the reach.
- **Poles** are red for north and white for south, and an open one bristles with filings. A closed one does not.
- **Pull line**: aim at steel that would fly, and grit streams from it to the magnet that would take it. The game flies the piece ahead of time through the real shapes, so the words are right: `Steel. The port magnet will take it`, with `hard enough to crack` only when it is. If you stand in the path it says so before you cut.
- **What to do with a magnet** is the line under its name: drag the steel off, lay a keeper across it, or take its shield off.
- **Closing a magnet**: aim at what it holds, or at the magnet with a keeper in the grapple, and the display says what would be thrown at which other magnet. Put a tether on that piece and the warning goes.
- A field meter in the suit clicks faster as the field rises. Close to the poles the display says `Strong field`.
- A closed magnet has a bar across it. No permanent counter on the display.
- A tether on a piece that a magnet holds says so by name, and does not go on its usual detours.

### Not Quiet Thunder
There the danger is touching the coil, and the cure is one switch and a wait. Here touching a magnet is safe. The danger is everything else on the ship moving, the magnets are useful while they are open, and the cure is something you carry past them.

## Five magnets, five problems
| Magnet | What it threatens | What makes it different |
|---|---|---|
| Hold | Hold floor, wear plates, gate, winches, keel, and through the wall the crew's lockers | Its keeper hangs on a truss right over it, inside the field. Cut it loose and the magnet takes it down by itself, soft, because the fall is short. The place to see what a field does |
| Starboard | Steering jet 3 m away, one brace to the tip and one overhead, both under load | Clear poles. The first keeper to carry, 17 m from the stern, past the open hold |
| Middle | Both chute rails right under it, the gate, two braces | A live magnet on each side if you come here first |
| Port | The same as starboard | The **lost anchor** lies across the poles. Slide it off, and it wants to fly back: tether it first |

| Engine | Four argon tanks beside it, the keel, the decks, the lockers | It sleeps. A thick steel **field shield** is bolted across its poles. Cut the shield loose and the magnet wakes, holding its own shield, and that has to be slid off before a keeper goes on |

Five keepers for five magnets: one on the truss over the hold magnet, three on the stern flanks, too far off for the hold magnet to move, and the engine magnet's own **inside the machine room**, on the plate the engine is bolted to. The roof has to come off to get it out, so the last magnet waits until the hull is open. None is spare. Send one away while a magnet still needs it and the game says so. A magnet with no keeper left can still be burned out, at a loss.

## Combined with
- **Air**: the crew cabin and the cab are under pressure. A field goes through an aluminium wall, so a steel locker freed in the cabin flies forward at the hold bulkhead.
- **Loaded steel**: the boom braces are steel, under tension, and next to a magnet. They spring outward first, then turn for the poles.

## Layout (metres; bow is -z)
| Where | What |
|---|---|
| z -11.4 | Sweep beam in three sections, x -9.3 to 9.3, y 1. Twelve tines, a steering jet at each end, two posts down to the booms |
| z -10.6 | Three sweep magnets, x -6.4, 0, 6.4, poles facing aft |
| z -9.9 to -5.2 | Chute: bronze floor in three pieces, two walls, two steel rails, two booms under it. Four loaded steel braces over it |
| z -5 to 3.2 | Low hull, 6 m wide, 3.8 m high. Hold with no roof, steel floor and wear plates, gate and winches at its mouth, hold magnet and bales, hold truss |
| z 3.2 to 7 | Crew cabin, under pressure. Hold door, bunks, suit lockers, table, finds crates |
| z 7 to 10 | Machine room, no air. Power plant, switchboard, argon pump, scrubber, spare argon, tool chest, the last keeper |
| on a stand, z 3.3 to 6.9, y 2.5 to 4.8 | Sweep cab, under pressure, window forward over the hold, hatch aft |
| flanks, z 7.8 to 9.8 | Keeper racks, two to starboard, one to port |
| z 10 to 17.3 | One engine and its nozzle, four argon tanks. Radiators at z 3.8 to 6.2 |

Lining: hold pale primer, crew cabin painted board, cab cloth, machine room silver foil.

## Order of work
1. Vent the cabin and the cab.
2. Drop the keeper on the truss on to the hold magnet. The hold is safe.
3. Tether the anchor, slide it off and close the port magnet. Then the middle one, then starboard. Tether each catch first. Going from one end to the other means no catch is let go between two open magnets.
4. Chute, beam, hold, cab. Leave the stern bolted on.
5. The engine magnet: take the machine room roof off, bring its keeper out and park it out of reach, clear the steel round the magnet, cut the shield, slide it off, lay the keeper.
6. Cabin, stern, engine.

It is not the only order. The stern plates and everything painted can go at any time. Light steel can be tethered out of an open field, and a brace cut near a wing magnet lands on it and waits there. A quick player mixes these, because each keeper is a round trip of 40 m.

## Work orders
- Deliver the three sweep magnets closed
- Deliver the engine magnet closed
- Lose nothing, salvage 75%

## Sources
The pages themselves are blocked from the machine this was written on. What follows is what a web search reported about them, not a reading of the full text.
- [HSE, magnetic lifting devices](https://www.hse.gov.uk/work-equipment-machinery/magnetic-lifting-devices.htm): permanent magnets hold the load and power is used to let go.
- [Magnet keeper](https://en.wikipedia.org/wiki/Magnet_keeper): a steel bar across the poles closes the circuit and stops outside metal being attracted.
- [K&J Magnetics, safety](https://www.kjmagnetics.com/safety.asp) and [Radial Magnet, handling](https://radialmagnet.com/magnet-handling-and-safety/): magnets that slam shatter; bring them together slowly, slide them, never pry.
- [VA patient safety, MR hazards](https://webarchive.library.unt.edu/web/20201218010316/https://www.patientsafety.va.gov/professionals/hazards/mr.asp): steel becomes a missile; mark the 5 gauss line and let nothing past it that is not proven.
- [Shipping magnets by air, packing instruction 953](https://radialmagnet.com/shipping-magnets-by-air/): keeper bars fitted where possible.
- [National Academies, debris on airfields](https://www.nap.edu/read/14572/chapter/6): magnetic bars on vehicles.
- [Heat-treated magnets for reuse](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC11643009/): 380 °C is past the point where neodymium magnets stay magnetic, and is used in recycling.
- [Eddy currents](https://openstax.org/books/college-physics/pages/23-4-eddy-currents-and-magnetic-damping): moving metal that is not magnetic is braked.
- [NASA, cylindrical Hall thruster with permanent magnets](https://ntrs.nasa.gov/citations/20100006898) and [Princeton Plasma Physics Laboratory, the same](https://bp-pub.pppl.gov/pub_report/2011/PPPL-4568.pdf): electric engines steered by permanent magnet rings in place of coils, with a stronger field outside the engine, and a magnetic shield to cut that field down. Those tests ran on xenon. Argon and the bolted shield are ours.

**Where the game bends the truth.** A real pull falls off far faster with distance and never quite reaches zero. Here it has an edge, so the player can learn it. Neodymium magnets do not need a keeper to stay strong; keepers are used here for the other reason, to close the field for handling and transport.

## Name
Searched 2026-12-27 on the web, with games, tabletop games, novels and Steam in the words: `"Patient Harrow"`, `"Slow Harrow"`, `"Iron Harrow"`, `"Iron Gleaner"`, `"Second Gleaning"`, `"Evening Rake"`, and `Harrow` as a ship name.
- `Patient Harrow`: nothing found as a ship, game or book.
- `Harrow` alone is used: an Imperial Star Destroyer in Star Wars, the tabletop game *Harrow: The Blighted Plane*, a Warframe character.
- That is what the searches showed. It is not a legal check.
- `Hardspace: Shipbreaker`: hazards found were reactors, pressure, fuel and electrics. No magnet hazard turned up.

## Shared lines touched
The ship is `src/ships/harrow.rs` and its rule is `src/magnets.rs`. Everything else is a few lines in shared files:

| File | What changed |
|---|---|
| `src/ships/mod.rs` | `mod harrow`; sixth row in `PAR`, `SHIPS`, `LOADED`, `JOBS`; `build` match; `Role::Magnet`, `Role::Keeper`, `Role::Shield`; `Style::Magnet`, `Keeper`, `Scrap`, `Tine`, `Stay`; `Kind::Grip` (a joint that is only a field) |
| `src/sim.rs` | Fifth number in `OPENS`; six slots in `best`, `orders`, `score`; `Game.mag`; hooks in `load_ship`, `fire`, `grapple`, `physics`, `collide`, `touch`, `deliver`, `press_tether`. All of them do nothing on a ship without magnets |
| `src/lib.rs` | Four numbers added to the END of the second save string: open ships already there, then the sixth ship's work orders, best score, best salvage. The first save string keeps its twelve. The state gains `mags`, `field`, `incoming`, and what a magnet would do with the part in view |
| `src/render.rs` | Grips are not drawn; a magnet reports whether it is open |
| `web/src` | `models.js`: five models, a lining, the FE stamp, and a finish for steel that only this ship uses. The underside of a bronze deck is bronze. `fx.js`: dust, pull line, bent tethers. `ui.js`: warnings. `audio.js`: five events, one loop. `parts.js`: part lines and stencils. `main.js`: accent colour, last ship from the list |
| `tools/audio` | Six one-shots and one loop, from our own script |
| `tests` | `0..5` became `0..6`; `common` closes magnets as part of making a ship safe; the scripted player can carry a keeper; new `tests/magnets.rs` |
| `tools` | `browser-test.mjs`: job `ship5`. `shot.mjs`: opens the sixth ship. `scenes.js`: `pos()` read a part's rotation, not its place |

## Reviews

### Review 1 of 7, the idea on paper
Verdict: not ready to build. Ten faults, worst first.

| Fault | What was done |
|---|---|
| 1. The wing magnets had almost nothing to pull | Fixed. Braces, chute rails, winch and wear plates are steel, and a steel steering jet sits 2.6 m from each wing magnet. The plan now lists what each magnet threatens |
| 2. The hazard could be skipped by towing the beam away or shooting the magnets | Fixed. A loose open magnet is pulled to steel itself. Sending one open and burning one out have stated costs |
| 3. Gripped steel and stray keepers were dead ends | Fixed. The grapple can slide them off sideways, which is how magnet handlers do it. A fifth keeper is a spare |
| 4. The keeper was "hold the key", four times | Fixed. Speed at the poles decides, the pull is scaled to the weakest grapple, and each magnet is a different problem |
| 5. The machine could not empty itself | Fixed. The keepers are how it empties, and the text says why they are off now. It matches speed with the stream, it does not stop bolts at lane speed |
| 6. Steel could not be told from aluminium | Fixed. Bare metal is steel, painted is not, with a stencil, filings and the display as further signs. The permanent counter is gone |
| 7. The tether's detours would fight the field | Fixed in the design: a held piece is named and does not detour |
| 8. Same structure as Quiet Thunder | Mostly answered by 1 and 4: open magnets are useful, and closing them first is only one of four answers |
| 9. Braking of other metals was a tax | Changed. It is weaker, titanium is left out, and it makes loose plates wait in place |
| 10. No numbers | Added |

Rejected: nothing outright. The reviewer noted that carrying a big keeper by hand is weakly supported by real practice. True: real keepers of this size go on with a jig or a crane. The grapple is the crane here.

### Review 2 of 7, engineering on paper
Verdict: not ready to build. Thirteen faults, worst first. The reviewer checked the numbers against the code.

| Fault | What was done |
|---|---|
| 1. The catch could not reach the hold: thrust pushed it into the magnet, and the wing magnets missed the hull | Fixed. Poles face aft, and a 16 m chute narrows to the hold |
| 2. Most steel was behind the poles | Fixed by the same change. Any face of a magnet grips |
| 3. The slam distance was wrong, 1 m and not 3 m | Fixed. New pull and slam numbers, and a table from the game's own step |
| 4. The tether figures were wrong, and the bay set the weight | Fixed. Every piece of steel has its own weight, listed above |
| 5. The keeper took no skill and only the first grapple level mattered | Fixed. Twice as heavy, seats below 3 m/s, and each grapple level holds it closer in |
| 6. "Blocked" and "every magnet starts with a catch" clashed | Fixed. Only steel across the poles blocks. Two or three pieces a magnet. Keeper and magnet share the Vault |
| 7. Close all four, then the hazard is over | Partly. The hold keeper is now a different action, and the racks sit nearer. Fewer keepers than magnets was rejected: a magnet leaves with its keeper, so one would always have to be burned out |
| 8. The engine had no supply | Fixed. Argon tanks, pump, power plant, radiators. All run down, because other ships teach fuel and power |
| 9. No way in for the crew, no way out for the catch | Fixed. Hold door, machine room door, cab hatch, two vent valves. The yard lifts through the open roof |
| 10. The operator could not see the poles | Fixed: they face the cab |
| 11. No load path for the beam | Fixed. Booms under the chute, posts, braces to the tips |
| 12. Weak outline from the stern | Changed: beam level with the hull top, a cab on a stand, a radar bar. To be judged on pictures in Review 5 |
| 13. "Bare metal is steel" will not read beside rusty paint | Kept, with stencils, filings, the pull line and the words. To be judged on pictures |

### Review 3 of 7, first build ready to cut
Verdict: not good enough. The warning was usually wrong, the advice on screen caused the crash it warned about, and skipping the hazard paid. Eleven faults, worst first.

| Fault | What was done |
|---|---|
| 1. "Hard enough to crack it" was false for 20 of 22 pieces | Fixed. The display flies the piece ahead of time against the real shapes. Every loose steel piece on the ship was cut free to compare: 32 of 35 match, and no crack comes without a warning. Now a test |
| 2. "Tether it, then close the magnet" caused slams, and no order was clean | Fixed. Tethers lead steel round open magnets. Aiming at a magnet or its catch says what closing it throws where. Hold, port, middle, starboard is clean at the first and the best tools. Now a test |
| 3. Burning the magnets was a cheap skip and still filled the order | Fixed. The four magnets are now a quarter of the ship. A burned one keeps a fifth of its pay, and only closed, working magnets count for the order. Now a test |
| 4. Ignoring the magnets still finished the ship | Fixed the same way. It can still be finished, on purpose, but not at a profit |
| 5. One contact was charged every 3 s | Fixed. A body and a magnet must part before they can crash again |
| 6. A held trigger killed a magnet in under a second | Fixed. Three heated shots at least 1.2 s apart, with a warning at the first and the second. A closed magnet can still be burned: heat does not care about the keeper |
| 7. Pulled steel hit a player at the cutting spot with under half a second of warning | Fixed. "You are in its way" shows before the cut |
| 8. Rack keepers were inside the hold magnet's reach | Fixed. Racks and radiators swapped places |
| 9. A plate carrying steel gave no warning | Fixed. It says "Steel on it" |
| 10. Sliding was a flick of the view | Fixed. The piece creeps along the face, and a keeper dragged round from a wrong face seats |
| 11. Not clear to a first timer | Changed. The shift starts where the beam, the magnets, the hold and the keepers are all in view. Keepers are clean bright steel with their name the right way up. The magnet's line says where keepers hang |

Rejected: nothing. The underside of a wing magnet stays untested by the reviewer; a keeper stuck there can be reached from below, or a spare used.

### Review 4 of 7, the whole shift
Verdict: not good enough. The reviewer ran 24 normal shifts, 15 with the magnets in another order, and shifts of two other ships to compare. Ten faults, worst first.

| Fault | What was done |
|---|---|
| 1. Two loose open magnets pushed each other round the yard for ever, and some shifts never ended | Fixed. Both sides now feel the same pull. All eight shifts that leave the magnets for late now end. Now a test |
| 2. A tether between two loose pieces also pushes them along by itself | **Not changed.** True, but it is an old fault in the shared tether code and is on all six ships. Changing it moves how every ship plays, so it is the owner's call. It is in the known limits |
| 3. The magnets were over after 100 seconds | Fixed with new work. The engine has its own magnet, asleep behind a steel shield until the player takes the shield off. In three traced shifts a magnet was open for the first 96 to 107 s, and again somewhere between 178 and 392 s |
| 4. Closing everything first is the safest order | Partly. That is how the trade does it, and it should be safest. The late order now always ends, at 91 to 100 %, but it was safer in only one of eight and quicker in three. The scripted player is crude at it |
| 5. The pay was out of line | Fixed. Worth went from 26,000 to 17,000, and par went up. Pay per par minute is 788 against 692 on Quiet Thunder. By then a player can have bought every upgrade: true of the game before this ship too |
| 6. The work orders finished themselves | Changed. The anchor order is now the engine magnet, closed. It needs a keeper kept back |
| 7. The pay sat away from the skill | Fixed. Catch, braces, winches and gate pay three times as much, engine, nozzle and tanks less. The five magnets are 28 % of the ship |
| 8. Par was stale | Set again from the eight seeds, 1295 s at the time. The reviewer wants a median of more seeds. Rejected: double the fastest of eight is the owner's rule |
| 9. The first tools still cracked magnets | Not fixed. "Clean at the first tools" in Review 3 was tested with the keeper already at the poles, not carried there. Few players reach the sixth ship with no upgrades |
| 10. Small stretches: 54 s with no delivery, thin frames with many seams | Left. Winter Assembly has 92 s |

Found while fixing: the sweep cab had a "Mind the sill" sign over its window. It now says "Watch the poles".

### Review 5 of 7, pictures and sound
Verdict: not good enough yet. The outline held up beside the old ships. The picture language of the hazard did not. Twelve faults, worst first.

| Fault | What was done |
|---|---|
| 1. Steel could not be told from the rest by eye | Fixed. Every steel part now has one bare, dark, rusty finish. Painted parts and bronze on this ship no longer rust. The hold and chute are lined with pale primer. FE is on the broad faces |
| 2. The hold magnet sent you to the stern for a keeper that hangs right above it | Fixed. "Open. Cut loose the keeper above it" |
| 3. Field dust looked like scratches | Fixed. Short grains along the arcs, half the loose streaks, nothing right in front of the visor |
| 4. Open and closed looked alike from a distance | Fixed. Red and white pole faces, dust seen from 44 m, filings only on an open magnet |
| 5. The tines were radio masts with red lamps | Fixed. Bent bronze teeth with worn points. The braces had the same fault and are tension rods now |
| 6. Bronze looked like yellow paint, green underneath | Fixed. Brown bronze on both sides |
| 7. Broken or missing lettering | Fixed: upside-down FE and NEVER OFF, FE hanging off the scrap, the missing chute sign. Not fixed: a letter of the sign over a doorway is covered. The old ships have the same. Review 7 found the cause |
| 8. Too many words | Fixed. One line under the name, the most urgent one. The field percentage is gone |
| 9. The crack had no crack in it | Fixed. The bright band rose from 30 dB below the total to 17 |
| 10. The slide sound said "let go" three times | Fixed. Scrape and release are two sounds, with five takes of the scrape |
| 11. The field tick would grate | Fixed. 10 dB quieter, at most about 4 a second instead of 9 |
| 12. Small: hum tied to a list position, blank lane plotter, bare machine room, wrong test helper, old numbers in AUDIO.md | Fixed. The machine room has a switchboard and two spare argon bottles |

Found while fixing: five of eight scripted players cracked the engine magnet. Traced, not guessed. They swung a 600 kg keeper into the poles at 4 to 6 m/s because they never stopped first. With a stop over the poles, seven of eight finish clean at 100 %. The eighth opened the magnet with loose deck plate beside it, buried the poles and had to burn the magnet out: 93 %. The rule was not changed.

Nobody has listened to the sounds. They are measured only.

### Review 6 of 7, damage elsewhere
Verdict: the five old ships are untouched and old saves lose nothing. The tests were the weak part. The reviewer broke 51 rules on purpose, and 16 breaks got through.

Held: identical state, draw data and shapes on the old ships over 4 seeds of random input; identical scores in the scripted shifts; 14 kinds of old, short and broken saves; every budget. Winter Assembly stays the heaviest ship.

| Fault | What was done |
|---|---|
| 1. The runaway-magnet test passed with the old bug put back, because both magnets weighed the same | Fixed. It now also uses one three times heavier, and watches the whole run. The old bug fails it |
| 2. `ship5` passed with the ship locked | Fixed for all six ship jobs: the shift has to start |
| 3. No test saw the words, the dust or the sounds | Fixed for the dust, three kinds of line and the four open magnets on the page. A missing sound was already caught by `audio-check.py`. The look of steel is still checked by eye only |
| 4. `dist/` is the old game | Rejected. The owner's rule is that `dist/` is never committed here. PROGRESS says so now |
| 5. An old build that opens a new save drops the sixth ship's score | Not changed, written in DESIGN. Only a rollback in the same browser does this, and the old build cannot be taught a key it does not know |
| 6. A save from before scores existed does not open the sixth ship | Rejected. A score on Winter Assembly is the rule and that save has none. There is a test for it now |
| 7. Magnet rules without a test | Fixed: six new tests and three made stricter. Two breaks are still not caught, below |
| 8. `examples/bench.rs` timed the first ship six times | Fixed. All loose: this ship 4.0 ms, Winter Assembly 6.9 ms |
| 9. Old numbers in CREDITS and DESIGN | Fixed |

Still not caught, and no harm found in either: taking out only the counter-push between two magnets, since each also pulls the other; and letting pieces on one magnet collide, since a held piece is put back every step.

### Review 7 of 7, a cold look
Verdict: better than Quiet Thunder, not yet as good as Winter Assembly. Nine faults, worst first.

| Fault | What was done |
|---|---|
| 1. At the clamp, where the player cuts, the display was silent or named the wrong piece in 20 of 36 cases. Both gate winches cracked a magnet with no warning | Fixed. The side that hangs on the ship only through the other is the one that goes. New test over every last clamp of every steel piece. With the old rule put back it fails |
| 2. The magnets never said what to do | Fixed. The line under a magnet is the next step. What closing it throws shows on the catch, or while a keeper is in the grapple |
| 3. Keepers did not say what they are for, and a part called Keeper bridge was not one | Fixed. One line on a racked keeper. The part is now the hold truss |
| 4. The magnets were done at 11 to 15% salvage and the rest was plain cutting | Fixed. The engine magnet's keeper hangs inside the machine room. The scripted players now close the last magnet 52 to 71% of the way through the shift. A player can still open the roof first and do it early |
| 5. "Every magnet is closed" while a fifth still slept | Fixed. It says the engine magnet is left |
| 6. "Keeper on" came before the bar landed | Fixed, words and sound |
| 7. A closed magnet with the rack still on its keeper read as not closed | Fixed |
| 8. Letters missing in the signs | Fixed on this ship with a sign plate. Wall ribs ran over them, not clamps as this log said before. The old ships have the same and were left alone |
| 9. Two false claims in this file | Fixed |

Found while fixing: a scripted player cut the whole stern loose with the live engine magnet on it, and the wreck drifted back into its own line of fire. It now leaves the stern bolted on until that magnet is closed.

Eight scripted shifts with the seamless welds and the pulling bays: seven clean ones, 98 to 100%, scores 931 to 964, and one that sent a joined piece to the wrong bay for 877. The fastest clean one is 15:36, so par was 31:10. Now that pieces find their own bay the shifts take 631 to 747 s, and par is 21:00.

Measured on this ship: 1.09 million triangles at High, 38 draws. Nothing was cut to save triangles.

## Not tested
- No person has played it. Every shift was flown by a script.
- Nobody has listened to the sounds.
- Real frame rate, Firefox and Edge.
- Whether a newcomer finds the last keeper without help.
