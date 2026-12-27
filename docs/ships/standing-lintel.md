# Standing Lintel, a station builder

Status: finished, seven reviews done, waiting for the owner. The scripted player reaches the end of the shift on eight of eight seeds with the best tools and with the first ones. No person has played it. Branch `claude/eloquent-faraday-8341mn`, from `claude/beautiful-rubin-hh42kg`.
Hazards: **strong magnets** (rule by the lead ship, Patient Harrow, branch `claude/wonderful-tesla-4in1ux`) with **live power**. No air, no fuel, no loaded beams, no ember.

## Job
Standing Lintel builds stations. It carries the steel, cuts and welds it on board, and puts it together in the gap between its two arms. When a section is done, the ship backs away from it and starts the next.

**Menu text.** Kind: Station builder. Blurb: "Builds stations. The work hangs between its arms while the crew weld it." Warning: "Strong magnets pull loose steel. Close them with keepers. Open both breakers before you work beside the weld coils."

## Corporation: Staddle and Cope, contractors
A builder that works for whoever pays. The habits show:
- **Repainted for every contract**, never stripped. Panels come from three jobs: faded blue-green now, brick red and dull cream before, showing where paint has gone. Old contract numbers are struck through with a line of paint and a new one put beside them.
- **Heavy and dented.** Doublers welded over damage, straight sections bought by the length.
- **Tool marks everywhere**: grinder tracks, stubs of lugs burned off, chalk lines, weld beads left as laid.
- **Everything carries its length and lifting weight**, `5.8 M  0.9 T`, because everything aboard gets lifted sooner or later. No other owner does this.

## Why it is this shape
| Element | Why |
|---|---|
| Two arms forward, a gap 8 m wide | The work is built between them. The gap has no floor and no roof, so a finished section can leave forward, up or down |
| The starboard arm is half as long again as the other | Long girders are fed along it and started at the far end. The short arm leaves the port side open to back a section out |
| Portal over the root of the arms, taller than anything else | Takes beams from the hall mouth and sets them on top of the work. This is the lintel |
| Lifting magnets | They hold steel while it is welded. Permanent magnets, so a power cut never drops the work |
| Weld coils beside the arm magnets | Heat a joint until it runs. Fed by capacitors in the coil |
| Fabrication hall where the arms meet, tapering aft | Plate and girders go in raw and come out of the front mouth into the gap |
| Crew block to port only, cab on top | Has to see down into the gap. The starboard roof is kept clear for steel stock |
| Girder racks on the outside of the long arm | Long stock along the longest straight side of the ship |
| Three engines in a wide row at the stern | A half-built section moves the centre of mass sideways. Engines far apart steer against it. Thrust goes through a pylon to the aft hull and a strut to the hall's rear wall |
| Two braking jets on the hall shoulders, turned 25 degrees outboard | Back the ship off a finished section without blowing on it or on the arms |

Outline: a lopsided fork, one tine longer, a tall arch over its root, a tower on one shoulder, a waist, three engines abreast. The menu opens from starboard aft, so the long arm, its girders and the arch are on that side. Patient Harrow is a wide bar ahead of a low barge with one engine: the wide thing there runs across the bow, here the long things run fore and aft with an empty gap between them.

## What is steel
As on Patient Harrow: bare metal is steel, painted is not. Hull skins, frames, arms and portal are painted aluminium. Keel, arm girders, decks, walkways, wear rails, rack posts, girders, stock, machinery beds, hooks and lockers are bare steel.
Within 8 m of the magnets that is: both arm girders and walkways, the wear rails, the rack and its girders, the hooks in the rigging loft, the portal's hoist and its hanging hook, the bar stock lashed on the roof, the front of the hall floor, the node and all stock.

## Dimensions (metres, bow is -z, starboard is +x, y up)
| What | x | y | z |
|---|---|---|---|
| Long arm, upright sides, bevelled roof, 3 bays | 4.1 to 7.1 | -1.75 to 1.75 | -19 to -1.25 |
| Short arm, 2 bays | -7.1 to -4.1 | the same | -13 to -1.25 |
| Arm girder, one per arm, on the frames | +-5.6 | -1.23 | whole length |
| Window in each arm's inner side and roof, over the magnet | | | -13 to -7 |
| Portal: legs on the arm roots, beam, one hung magnet | -7 to 7 | 1.8 to 10.2 | -5 to -3 |
| Fabrication hall, flat roof and floor, cut corners, 2 bays | +-7.2, tapering to +-4.6 | -2.7 to 2.7 | -1 to 7 |
| Hall front: mouth, and a doorway into each arm | +-2.9; +-4.9 to 6.3 | -1.8 to 1.9; -1 to 1 | -1 |
| Aft hull: switch room, then machine room | +-3.2 | -2.6 to 2.6 | 7 to 15 |
| Battery house on the starboard roof, doorway forward | 3.4 to 6.0 | 2.72 to 4.8 | 1.16 to 4 |
| Mess on the port roof | -6.3 to -2.5 | 2.72 to 5.2 | -0.8 to 4 |
| Control cab on it, overhanging forward | -6.2 to -2.6 | 5.3 to 7.6 | -2.2 to 2.2 |
| Keeper racks: three port, two starboard | +-3.5 | +-1 | 8.2 to 14.1 |
| Wing engines | centre +-6.2 | 0 | 10 to 19 |
| Centre engine | 0 | 0 | 15.2 to 22 |
| Keel in three lengths, split at the bulkheads | +-0.3 | -2.13 | -0.9 to 14.9 |

The builder only lofts hulls centred on x 0, so arms and houses are lofted there and then moved, in the ship's own file.

## Five magnets, one problem each
What touches a magnet stays on it, on any face. Only steel across the **poles** keeps a keeper out. So a load can hang on the side of a magnet and leave the poles clear. Both are the lead's rules as written. Nothing here depends on two magnets sharing a load.

| Magnet | Poles | Holds | The problem |
|---|---|---|---|
| **Stock** (starboard roof) | forward | A steel **shutter plate** across the doorway of the battery house | Behind the plate is the breaker for the long arm's weld coils. Tether the plate, then close the magnet. The plate weighs 900 kg, so the first grapple cannot slide it. The house is one welded box and the live supply cable runs out through its side, so lifting it off means cutting live power |
| **Long arm** (z -10) | up, open to the sky | Nothing yet. The **station node** is 7 cm away and goes to it when its clamps are cut | Both weld coils of the arm reach it. Open the starboard breaker first, or move between arcs |
| **Short arm** (z -10) | up, open to the sky | A **jig beam** lying across its poles, splice plates | The beam blocks the keeper. Tether it, slide it off |
| **Portal** (y 8) | down | The **crossbeam**, 8 m, on its after side | Out of the arcs. Hangs over the hall mouth, so whatever is cut from the hall front goes up to it. It hangs to port, clear of the stock magnet, so that closing one does not feed the other |
| **Hall** (floor of the hall) | up, under a steel cover | Its own cover, 260 kg | It sleeps until the cover is cut, by the rule the lead wrote for its engine magnet. The hall is full of loose steel, so clear that first and keep a keeper back. Then slide the cover out through the mouth |

**The station node** is a finished six-way hub, 7.4 m across its stubs, never fitted. Two **jig clamps** on the short arm hold it. Cut them and the long arm's magnet takes it, gently, because it has no room to pick up speed. It is the most valuable part of the ship. An empty shell of 500 kg, bound for the Workshop, so the first tether can lift it out of the gap over the long arm.

**Five keepers**, none to spare. Three on the port flank of the aft hull, two on the starboard flank. All out of every reach.

Changed while building, because the scripted player got stuck on it: the stock magnet's poles face forward, not up, or the shutter behind them stops a level keeper. The arms are open above their magnets: a plate lay there and fell on the poles, and no crane could have lifted with it in place. The starboard keepers sit ahead of the engine, not in the pocket behind it.

## The lead's rule
Used as it is, from `src/magnets.rs`: grip on any face, blocked poles, a keeper that seats in a tunnel, and `Kind::Grip` for steel held only by a field at the start of a shift. Two lines changed there: the names of the five magnets, and any magnet may sleep under a steel cover, not only the lead's engine magnet.

## Live power
Two circuits that do not meet.
| Circuit | Supply and breaker | Feeds | Run |
|---|---|---|---|
| Starboard | Battery house, starboard roof | Two coils on the long arm | Outside, along the roof and the top of the arm |
| Port | Switch room, inside the aft hull | Two coils on the short arm | Inside, through the hall and the arm |

By the rule of Quiet Thunder a live coil arcs for 1.4 s in every 5 and hurts anyone within 3.6 m of a coil this size. Opening the breaker stops the arcs at once. The charge left in the coil takes 14 s to drain and matters only when a cut touches the coil or its plug.

**How the two hazards meet**
1. *Magnet, then power, then magnet.* The starboard breaker is behind steel that a magnet holds. The stock magnet has to be dealt with while the long arm is still live.
2. *The arcs guard the ways to the arm magnets.* In each arm one coil stands in the tunnel between the hall and the magnet, the other beside the opening above it, so it covers the way in from above. Ways past, live: move between arcs, 3.6 s at a time, or hold the keeper at arm's length. Or open the breaker.
3. *Coils are copper.* A coil or a cable cut near an open magnet does not fly, it slows and waits.

## Rooms
| Room | Holds | Lining |
|---|---|---|
| Long gallery, inside the starboard arm | cable, walkway, magnet, line-up bench | bare green primer, chalk marks |
| Rigging loft, inside the port arm | slings, hooks and blocks on a rail, chain bin | tarred plank |
| Fabrication hall | a large unfinished section on the jig, plate rolls, pillar drill, welding set, stock, hoist rail | steel wear plate and peg board |
| Switch room | batteries, breaker, spares | orange rubber sheet |
| Machine room | gyro, generator, water | foil |
| Battery house, one welded box | one bank, one breaker | grey fibre board |
| Mess | table, seats, galley, bunks | painted board, two colours |
| Control cab | crane desk, seats, plan chest, survey level | cloth |

All are open to space: the tow crew let the air out.

## Order of work
No fixed order. Two that work, the first played by the scripted player in `tests/play.rs`, the second by a copy of it in Review 4:
- **Careful.** Switch room breaker on the way in. Keeper to the stock magnet, starboard breaker, portal, both arms, send the node. Then empty the hall: hoist, jig, section and plate stack. Uncover the hall magnet and close it while the hull is still in one piece, then cut up the hull. Cutting up the hull first is the trap: every floor plate and girder freed near the open magnet lands on it.
- **Quick.** Leave the starboard circuit live and set the long arm's keeper between arcs. Use the time on the stern.

## Part budget
Planned: 220. Built: 242 (the one-piece battery house and crane seat paid for the hall magnet and its cover). Winter Assembly has about 215. The extra ones are the keepers, their racks and proper floors in the cab and mess.
| Arms and what stands on them | Hall | Aft hull | Battery house, stock | Mess and cab | Portal | Engines, jets, tanks | Racks, keepers, node, cables, small parts |
|---|---|---|---|---|---|---|---|
| 50 | 34 | 30 | 9 | 26 | 12 | 17 | 40 |

## Work orders
Deliver the station node. Deliver the five lifting magnets closed. The last of these comes from the hall, so this order runs to the end of the shift. Lose nothing, salvage 75%.

## Shooting the magnets
Heat is the lead's way out: a mishap of 20 and 80% of the magnet's pay, each. The five magnets are a large share of the ship's worth, and a burned one does not count for the work order. `tests/lintel.rs` checks that a shift with all four burned scores at least 150 below one with keepers.

## Why the crane cannot let go by itself
Working magnets of this kind are released with a pulse of current. The tow crew cut the release leads so that nothing could drop a load under tow. The cut leads are on the model, with one plain line in the V view.

## Real practice
Seen as search extracts only.
- Permanent and electro-permanent lifting magnets hold through a power cut; electromagnets drop the load; the second kind uses power to let go: [HSE, magnetic lifting devices](https://www.hse.gov.uk/work-equipment-machinery/magnetic-lifting-devices.htm).
- Capacitors count as energised after the supply is off, and have to be discharged: [OSHA 1910.333](https://www.osha.gov/laws-regs/regulations/standardnumber/1910/1910.333), [OSHA 1910.147](https://www.osha.gov/laws-regs/regulations/standardnumber/1910/1910.147).
- Plan the path of a hung load so nobody is under it: [OSHA 1926.753](https://www.osha.gov/laws-regs/regulations/standardnumber/1926/1926.753).
- Magnets, keepers and slams: see the sources in Patient Harrow's file.

## Name search
Searched 2026-12-27.
- `"Standing Lintel"` with spaceship, video game, Steam, tabletop: no result used the name.
- `"Crooked Lintel"` was the first choice and also turned up nothing. Dropped: on a builder's ship it reads as a joke.
- `"Open Lintel"`, `"Second Lintel"`, `"Long Lintel"`, `"Long Trestle"`, `"Plumb Trestle"`: no result used them. Not chosen.
- `"Staddle and Cope"` with company, builders, contractors, and `"Staddle Works"`, `"Staddle Construction"`: no company by that name. Real firms with *Cope* or *Siddle* in the name exist.
- This is what the searches showed, not proof that nobody uses them.

## Shared lines touched
| File | What |
|---|---|
| `src/ships/mod.rs` | `mod lintel`, one entry in `PAR`, `SHIPS`, `JOBS`, one arm in `build` |
| `src/sim.rs` | One number in `OPENS`. Arrays sized by `SHIPS.len()` instead of a fixed count |
| `src/lib.rs` | `apply_ext` and `save_ext` loop over the ships. The first 15 numbers of `lw-ext` and all 12 of `lw-save` stay as they were; each later ship adds work orders, best score, best salvage |
| `src/magnets.rs` | Four names in `magnet_name` |
| `web/src/models.js` | Import of `lintel.js`, three hooks, an export, `FE` stamps from the sixth ship on |
| `web/src/parts.js` | Part texts, one stencil list |
| `web/src/main.js` | One accent colour |
| `src/lib.rs`, `web/src/audio.js`, `web/src/main.js`, `web/src/fx.js` | A coil carries its part number, so its hum stays with it. Danger music only near a live coil |
| `src/magnets.rs` (second line), `src/sim.rs` | Any magnet may sleep under a shield, not only one labelled ENGINE. A tether that loses to a magnet says which one |
| `src/systems.rs` | The "drained" message goes by the coils that are off, since this ship has two circuits. Nothing changes on a ship with one |
| `web/src/ui.js`, `src/lib.rs` | Number of closed breakers on a ship with more than one, drain shown per circuit, each magnet called by its own name |
| `src/lib.rs` | A damaged number in the second save counts as 0. A ninth ship stops the build |
| `web/src/ui.js`, `src/lib.rs`, `src/systems.rs` | The warning line: steel on its way comes first, coils only within about 14 m, and it says when you are in reach. A live coil and a keeper that sits wrong say so at the crosshair. Same damage as before |
| Tests, examples, tools | Loops over `SHIPS.len()`, one line per ship, the way of a keeper round this ship in `tests/play.rs`. New file `tests/lintel.rs` |

## Lead branch
Merged at `db78800` (first playable build), `687eebc` (pull line fix), `759b1a8` (its Review 3), `6a317c0` (steel let go stays where it was), `13234ba` (its Reviews 5 and 6: steel you can tell by its finish, clearer dust, new sounds) `d874c72` (its Review 4: loose magnets, last keeper kept) and `2e444f1` (its Review 7: the words at a clamp name the piece that goes). Goes after Patient Harrow in the list.

## Par
Scripted player, best tools, seeds 1, 2, 3, 5, 8, 13, 21, 99, on the ship after Review 5 and the lead's Review 7. Fastest 1264 s (seed 99), so par is 2530 s. All eight finish at 96 to 100%, in 1264 to 1724 s. With the first tools, which nobody should still have by the seventh ship, all eight end the shift too: seven at 96 to 99% in 1597 to 3131 s, and seed 3 at 93% in 3255 s after it slammed a plate on to the portal magnet, buried it and had to burn it out.

## Reviews

### Review 1 of 7, the idea
Verdict: not good enough to build. Ten faults, worst first.

| Fault | What was done |
|---|---|
| 1. Arcs do not stop anyone closing an arm magnet from 6 m | Fixed in part. The node blocks the way in from the gap and the coils stand 1.9 m from the slots. Threading a keeper from 5 m above stays possible, now as a stated choice that costs control |
| 2. Draining the coils does nothing for the magnets, and the text said it did | Fixed. Warning, order of work and power section corrected |
| 3. One free switch removed the second hazard | Fixed. Two circuits. The port breaker is behind steel held by a magnet |
| 4. The two sides of the node were the same chore twice | Fixed. One side has loose plates, the other a beam across its poles |
| 5. Loads sat where the keepers go | Fixed. Loads are on side shoes, poles face the open |
| 6. The magnets threatened almost nothing | Fixed. Frames, walkways, wear rails, rack and rails in reach are steel |
| 7. A crane that cannot let go | Fixed. Release leads cut for the tow, shown on the model |
| 8. Shooting the magnets skips the puzzle | The lead's costs apply. A test will show the score |
| 9. Too close to Patient Harrow | Fixed. Unequal arms, portal moved aft to the hall, work orders changed |
| 10. Name read as a joke; Weld head; no labelling habit | Fixed. New name, Weld coil, lengths and weights on everything |

Rejected: racking the keepers inside the arcs. It would punish a new player before they had seen what an arc does.

### Review 2 of 7, engineering on paper
Verdict: not buildable as dimensioned. Twelve faults, worst first.

| Fault | What was done |
|---|---|
| 1. Twelve-sided hall: roof houses and arm roots miss the hull by up to 1.7 m | Fixed. Flat roof with cut corners, houses kept on the flat |
| 2. Node as wide as the gap | Fixed. Arms with upright sides, node 7.4 m, wear rails stop at the windows |
| 3. Leans on rules the lead has not written | Fixed. Node held by clamps on one side, one magnet on the other. What is still needed from the lead is listed, with a fallback |
| 4. Hovering 3 m up made the power hazard optional | Fixed in part. Coils moved: one in the tunnel, one on the roof, a steel plate over the poles. Skilled ways past stay, and the coils themselves cannot be taken without the breakers |
| 5. Gallery sealed by its own coils, no way into the arms | Fixed. Doorways from the hall, a hatch in the long arm's nose |
| 6. Keeper racks inside a field and behind an engine | Fixed. Racks moved, engines out to 6.2 m |
| 7. No way to back off the work; engines hung off the hull | Fixed. Braking jets, thrust struts to the hall's rear wall |
| 8. Weak first view on the menu | Fixed. Mirrored, waisted, portal raised to 10 m |
| 9. Sending the node early is a trap | Kept as a consequence and written down: the portal comes before the node. The node is kept under 1 t so the weakest tether still wins |
| 10. Open bay without structure | Fixed. One steel girder per arm on all frames, the magnet bed between frames |
| 11. Keel through frames; lofts off centre | Fixed. Keel raised and split; hulls moved after lofting |
| 12. Twin rooms, no part count | Fixed. Rigging loft, unfinished section in the hall, a budget of 220 |

Rejected: folding the machine room into the switch room. The aft hull is 8 m long and would be one long room with a single lining.

### Review 3 of 7, first playable build
Verdict: not good enough. With the first tools the shift often collapsed. Eleven faults, worst first.

| Fault | What was done |
|---|---|
| 1. With the first tools three of six scripted shifts ended near 0% | Fixed. Arms open above the magnets, portal magnet and shutter out of each other's way, a lighter node. The scripted player also learned to brake a keeper and to keep out of arcs. First tools now: eight of eight finish, 98% or more. The magnet stage with the first tools is a test |
| 2. Closing the stock magnet threw the shutter at the portal | Fixed. The portal magnet moved 2.3 m to port, and the shutter goes to the starboard bay, away from it. The lead's new display also says what closing a magnet throws where |
| 3. The node jammed against the hall on its tether | Fixed. It goes to the Workshop at the side, and weighs 500 kg. Tested at three tool levels |
| 4. The shutter could be dragged off without a keeper | Fixed for the first grapple: the plate weighs 900 kg. Better grapples can, by the lead's rule. Cutting into the house stays as a second way |
| 5. Burning the magnets was cheap | Fixed. The lead's new costs, magnets worth 4.6 times as much, and a work order that counts only closed ones |
| 6. The display knew one circuit | Fixed. It counts breakers, shows the drain while the other side is live, and says when one side is done. Now a test |
| 7. "Hard enough to crack" was mostly false | Fixed by the lead: the display now flies the piece ahead of time |
| 8. All magnets were called "Lifting magnet" | Fixed. Each shows its own name |
| 9. No magnets, keepers or breakers in view at the start | Fixed. The shift starts off the port bow with three magnets and three keepers in view. Now a test |
| 10. Arcs reach 3.6 m, not 3.3 | Corrected here |
| 11. "Cut the piece smaller" about a node that cannot be cut | Left. The line is the lead's, and closing the magnet, the other half of it, works |

Rejected: painting the reach of the arcs on the hull. The coils hum and glow before they fire, as on Quiet Thunder. A count of open magnets on the display: one more line to read, and each magnet says it when looked at.

### Review 4 of 7, the whole shift
Verdict: not good enough. The ship peaked in the first four minutes, and two of its rules could be walked round.

| Fault | What was done |
|---|---|
| 1. The starboard breaker could be reached by lifting the roof off the battery house, with no mishap | Fixed. The house is one welded box, and the live supply cable goes out through its side. Lifting it off means cutting live power. Now a test |
| 2. The station node paid 5202 marks inside a minute, and its tether could stall with no word why | Fixed. The node and its order together now pay about 2800, and the magnets order went up from 1800 to 3000. When a tether loses to a magnet, a message names the magnet and says to close it first. Now a test |
| 3. Nothing dangerous after the first four minutes | Fixed. A fifth magnet lies on the floor of the hall under a steel cover, below the hoist and among loose steel. It has to be met about halfway through, and its keeper has to be kept back from the start |
| 4. The "Greedy" order in this file did not work | Removed from this file |
| 7. Side plates and power runs snag most | Left. They come free by themselves, or with one tap |

Rejected: pay per minute below Patient Harrow. That was measured before the lead cut the Harrow's worth from 26000 to 17000. Rejected: burning magnets earns more marks per minute. It does, and it costs about 300 points of 1000; the score is what opens ships.

What it cost: shifts are longer and rougher than before this review. The scripted player had to learn to clear the hall first, to wait until no steel drifts near it, and to stop a keeper before letting go. Heating the hall magnet until it dies stays as the way out.

### Review 5 of 7, pictures and sound
Verdict: not good enough. The outline and the outside held up against the other ships. Several things faced the wrong way, and the hall looked unfinished.

| Fault | What was done |
|---|---|
| 1. Both breakers showed their backs | Fixed. The starboard one faces the doorway. The port one faces the room, between two banks that moved apart for it. Now a test |
| 2. The hall magnet's cover looked like scrap plate | Fixed. A ribbed lid with a hazard edge, lifting eyes and MAGNET UNDER, twice |
| 3. Weights and contract numbers upside down to port | Fixed |
| 4. Starboard keepers upside down | Fixed |
| 5. Bare hall, lockers facing the wall | Fixed. Lockers turned, two tool boards on the rear wall, a brighter lamp aimed there |
| 6. Ship and owner names behind other parts | Fixed. STANDING LINTEL is on the aft half of the hall's sides, the owner's name on top of the long arm |
| 7. Old paint looked like one stamp | Fixed. Four kinds now: a masked band along a seam, a ragged cloud, a painted-out block, and rollers |
| 8, 9. Battery house a plain, dim box | Fixed. Corner posts, drip edge, louvres, lifting eyes, a patch. The lamp hangs forward of the breaker |
| 10. Door signs cut by ribs | Fixed on this ship: they sit on small plates |
| 11, 12. Plain coil arms and stern plate | Fixed. Fabricated brackets with a cable; pads, rungs, capped pipes and lettering |
| 13. A coil's hum jumped to another coil when a breaker opened | Fixed. Each hum belongs to its part |
| 14. Danger music far from the arcs | Fixed for every ship: only within 25 m of a live coil |

Rejected: nothing. Nobody has listened to it.

Triangles in the heaviest view found, from the machine room through the ship: 1.96 M at Low, 2.90 M at Medium, 2.92 M at High, 2.94 M at Ultra, in 39 draws. Winter Assembly at Medium, from inside: 2.62 M.

### Review 6 of 7, damage elsewhere
Verdict: not ready. Two shared changes had hurt older ships, and no test saw either.

| Fault | What was done |
|---|---|
| 1. Coils went to the page with a fourth number, and the arc light passed it on. Frames were lost while coils arced on Quiet Thunder, Winter Assembly and this ship | Fixed in `web/src/fx.js`. The browser job of every ship with coils now draws frames during arcs, in a small window. With the fault put back, 6 of 24 break |
| 2. A merge put Patient Harrow's pay back to 26000 | Fixed: 17000, as the lead set it. A test holds what each ship pays |
| 3. The open flags hold eight ships | Not widened here: about 20 branches share those lines. A ninth ship now stops the build with a message. **Whoever merges a ninth ship must widen `Ext::open` and `Game::old_open`, and the test helpers that write them** |
| 4. Nothing guarded the seventh ship's unlock | Test added: a round trip, a six-ship save, one point too few |
| 6. Text that had become false | Fixed in README, DESIGN, PROGRESS and the tests |
| 7. One damaged number in a save moved all after it | Fixed: it counts as 0 and the rest stay put |
| Rules that could be broken unseen: stall delay, drain, port breaker, number of keepers, node, shutter, work order, magnet names, coil numbers, breaker count, part texts, models on other ships | Tests added. Each break was put in again, one at a time, and each is caught |

Rejected: 5, rule step over 4 ms. That came from cutting half of all seams at the same moment. Through whole scripted shifts the worst two seconds average 0.79 ms on this ship and 0.85 ms on Winter Assembly, native, with no single step over 4 ms.

Old saves from five and six ships load with nothing lost. Nothing older than this ship changed its rules or its par.

### Review 7 of 7, a cold look
Verdict: not today, but yes once faults 1 and 2 are fixed. "It looks at least as good as Winter Assembly from outside and half dismantled."

| Fault | What was done |
|---|---|
| 1. The coil warning hid "Pulled steel coming at you" for more than half the time | Fixed: steel comes first. A browser check sets both and reads the line |
| 2. Arcs reach through closed hull, and nothing said you were in reach | Fixed as a warning: "Coil charging. You are too close", about a second before it fires, wherever an arc can hurt. A test walks round every coil of every ship. A live coil says so at the crosshair. The arcs still go through hull: changing that would change two older ships |
| 3. A keeper caught on a magnet's corner was told to come off, with no reason | Fixed: "Not across the poles. Drag it off, then lay it over N and S" |
| 4. The coil warning was on screen half the time | Fixed: only near a live coil |
| 5. HIGH VOLTAGE ran under a corner post | Fixed: moved up and inboard |
| 6. Tools drawn through each other on the boards | Fixed: spaced by their width. The board now says TOOLS |
| 7. A bolted keeper did not say it must be cut free | Fixed |

Rejected: nothing.

## Not tested
- No person has played it. Whether the carrying is fun, and whether a shift of 42 minutes drags, is open.
- Nobody has listened to it.
- Real frame rate. Everything ran on a software renderer.
- Firefox, Safari and Edge.

## Pictures
`docs/shots/ships/standing-lintel/`: two outside, two inside, two of the hazards, the menu.
