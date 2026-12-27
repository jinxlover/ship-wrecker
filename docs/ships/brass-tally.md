# Brass Tally

Working record for one ship. Status is at the bottom, kept current after each step.

## The ship on one page
- **Name:** Brass Tally. A brass tally was the token a dock office gave as proof that the dues were paid.
- **Job:** customs cutter. It holds on to a ship outside a harbour, takes its goods in through the bow, scans them, and keeps what the dues are not paid on.
- **Size:** small. hull 11.7 m, about 16.5 m from arm pads to engine bells. Mudlark is 10 m of hull and 12 m over all.
- **Owner:** Tolmere Port Dues, a fee collector the harbours hire to police their docks.
- **Hazards:** power (six scanner coils) and air (the inspection bay, which is also the boarding lock, and the duty cabin). Nothing new in `src/systems.rs`.
- **Place in the game:** ship index 5, opened by a score on Winter Assembly.
- **The new idea in one sentence:** the scanner is mounted on the outside of the lock, so you work the lock inside the coils' reach, and the switch that kills the coils is on the far side of the air.

## Tolmere Port Dues, as far as the ship shows it
- **Paint:** maroon hull and dock collar, pale stone upper works, slate gear, brass doors and scale. Outside it is kept fresh, because ship masters see it. Inside, paint is worn to the metal and the lining is patched.
- **Lettering:** ship name, `TOLMERE PORT DUES`, `DUES 6`, and on the cabin side `CUSTOMS`. Everything else is a plain instruction.
- **Building habits:** everything that touches a customer is heavy and polished (collar, arms, safe). Everything the crew uses is the cheapest that works (one bunk, one seat, one table).
- **Labels:** goods kept for unpaid dues are marked `HELD`.

## Shape follows the job
Side view, bow to the left. z in metres.

```
                                          ___
  arms ==\\                    __board__   /  | signal arch
         [ ]___________________________ _/____|___
         [ ] open  |COILS  inspection  /  duty    |==>  three engines
         [ ] dock  |COILS  bay (lock) | cabin     |==>  in a row on
  ramp __[ ]_______|COILS______|shield|___________|==>  the transom
 -8.6   -6.7     -4.6             1.2  2.6       5.3  7.9
```

- **Open bow dock** behind a square maroon collar, clearly wider and taller than the hull, with rubber fenders, two arms that hold the other ship, and a ramp. It holds no air and makes no seal. Goods cross the gap in crates.
- **Scanner cheeks:** three coils one above the other on each side of the bay, in open racks. The bay side between them is a thin grey scan panel, not steel, because steel would blind the scanner. Goods only.
- **Raised cabin aft**, 1.1 m above the bay roof and wider, with a sloped windscreen that looks over the low bow. A signal arch over it, as on a harbour patrol launch, brings the ship's highest point to 5.6 m with the mast.
- **Three slim engines in a row** across the transom, like outboard motors. High push for a short chase, and one can fail without losing steerage.
- Hull section is a launch's: flat roof, flared shoulders, sides that fall in to a narrow belly.

| Existing ship | Seen from far off | How this one differs |
|---|---|---|
| Mudlark | Block, wheelhouse in the middle, crane, two side engines | Low front, high back, coil cheeks forward, engines in a row on the stern |
| Paper Heron | Long needle with wings | No wings, blunt open mouth |
| Tin Orchard | Bare truss with glasshouses | Closed hull |
| Quiet Thunder | Tube through a big ring | Two flat banks of coils close to the hull, no ring |
| Winter Assembly | Tall spires on a dark hull | A tenth of the bulk |

## Rooms
| Room | Air | Inside | Lining |
|---|---|---|---|
| Bow dock | None, open ahead | Winch, suit locker, a held crate, outer door, blue bay valve | Painted steel, scraped by crates |
| Inspection bay | 101 kPa, about 53 m3 | Roller bed in line with the outer door, held crates, scale and table on the left, a barred evidence cage floor to roof, and a **shield wall** the inspector stood behind. Behind it a brass-coloured plate marked `WAIT HERE` and the cabin door | Bare worn steel and grey scan panels |
| Duty cabin | 101 kPa, about 64 m3 | Helm, seat, fee desk, safe, bunk, batteries, **breaker**, blue **cabin valve** | Patched grey cloth and bare foil |

## The two hazards work on each other
Numbers are from `src/systems.rs`. A coil reaches 3.0 m plus 0.6 of its bounding radius from its centre. These are 1.6 m long and 0.56 m thick, so 3.5 m. Their centres are at x 2.45 either side and z -3.5. The reach runs from z -6.5 to -0.5 in the middle lanes and from -6.9 to -0.2 beside the walls. So the wait plate (z -0.1 to 1.1) is clear, and so is anywhere ahead of the fenders (z -7.1).

1. The coils run a 5 second cycle: 2.4 quiet, 1.2 hum, 1.4 arc. An arc costs 20 suit a second and 10 safety.
2. The outer door, the bay valve and most of the bay are **inside** the reach. The breaker is in the cabin, **outside** it, behind the air.
3. The outer door is on the right, the cabin door on the left, and the **shield wall** stands to the roof in front of the wait plate (yellow). The half in line with the door is a separate red plate marked `KEEP CLEAR`.
4. The cabin holds air. Whoever opens its door gets the blast. In line with the door it throws you back up the bay into the coils. Behind the shield, beside the door, it blows past.

Measured in the real game by `tests/tally.rs`, at no upgrades, outer door open, hands off the keys for the first second:

| Where you stand | What the air does |
|---|---|
| In front of the cabin door | Thrown from z 0.4 to z -4.8, and struck |
| Behind the shield | Moved 0.2 m, untouched |
| In front of the door, already pushing forward | In the cabin in 0.7 s, untouched |

The test stands on the painted plates themselves, so the words can not point at the wrong place without failing it.

### How big the idea really is
It is an opening puzzle of about half a minute. After the coils drain the shift is cutting and hauling, with four sprung parts (arms and racks) that go off up to about two thirds of the way through. A player who pushes hard, or cuts in from outside, can skip most of it. This is a tidy short job, not a rival to Quiet Thunder for spectacle.

### Order of work
1. Hold ahead of the fenders and watch one pulse. From there, within the 6 m reach of E, open the outer door, or let the bay down first with the blue valve.
2. As an arc ends, cross the bay to the left of the shield wall and get behind it, onto the plate marked `WAIT HERE`.
3. Open the cabin door from there. Wait for the air to pass.
4. Open the breaker. The coils take 14 s to drain.
5. Free the coils, then their racks, because the racks hang on the shoulder and bilge plates. Then skin, engines, frames. Keel last.

### Other ways, and what they cost
All of these work. None is blocked.

| Way | Cost |
|---|---|
| Push hard through the cabin door as it opens | **The quickest way**, about 9 s sooner than the shield, and free if you time the pulse and keep pushing. The shield is the calm way, not the only one |
| Shut the outer door first | Slower. The rooms level out at about 50 kPa and the push is shorter, but in line with the door it still reaches the coils |
| Vent both rooms with their valves | Calm. The cabin valve is inside the cabin, so it only helps after the door |
| Bleed the cabin by cutting seams from outside, then go in through the hole | About 7 s with four seams. Never enters the coils. Every ship in the game allows this, and it stays |
| Shoot a cabin window | 20 safety, up to 40 suit within 7 m |
| Shoot the power run on the right side | 20 safety, a shock within 7 m, and the coils still have to drain |

### Why it is fair
- Coils, pulse, hum and arc can all be seen from outside before you commit.
- The words already in the game cover it: `Coils charging`, `Coils discharging. Stay clear`, and the door prompt gives the pressure on the far side.
- The safe spot is marked with words on the floor and on the shield, and a yellow plate. The unsafe half says `KEEP CLEAR` on red.

## How it is built
Hull half widths and heights at each frame. The section is the same shape everywhere, only scaled, so every panel is flat. The belly is level at y -1.49. Section, as parts of half width and half height, right side from the top: (0.62, 1.0), (1.0, 0.25), (0.72, -0.6), (0.22, -1.0).

| Frame | z | Half width | Half height | Centre y | What it is |
|---|---|---|---|---|---|
| S0 | -6.4 | 2.10 | 1.65 | 0.16 | Open ring, with the square collar (2.4 by 1.75) in front of it |
| S1 | -4.6 | 1.90 | 1.49 | 0 | Front wall. Door centre x 0.60, half width 0.56, sill -0.64, head 1.0. Slides left on the bay side |
| S2 | -1.9 | 1.90 | 1.49 | 0 | Ring |
| S3 | 1.2 | 1.90 | 1.49 | 0 | Cabin wall. Door centre x -0.60, same size. Slides right on the cabin side |
| S4 | 2.6 | 2.60 | 2.04 | 0.55 | Ring under the windscreen head |
| S5 | 5.3 | 2.35 | 1.84 | 0.35 | Transom plate, closed |

- **Keel** at y -0.96, 0.28 m deep, in three lengths, joined through S1 and S3, so no part passes through a wall. The yard holds the middle one.
- **Floors** at y -0.70: dock, bay, wait plate, cabin. Each is bolted to the frames at its ends. Headroom 2.0 m in the bay, up to 3.1 m in the cabin.
- **Coil racks:** a post at each end of the coils, with an arm up to the shoulder plate and an arm down to the bilge plate, both steel. The scan panel between carries nothing. Coils are clamped to both posts.
- **Power:** two battery boxes and the breaker on the cabin floor. A run goes out through the right side of the cabin by a gland and forward along the outside to the right rack, then across the roof to the left one. Each coil plugs into its feeder.
- **Air:** bay valve on the dock face of S1. Cabin valve on the cabin wall left of the door, across the cabin from the breaker, venting through the wall skin.
- **Engines:** each on its own bracket bolted to the transom. Bells clamp to the engines.
- **Bow gear:** arms pinned to the top of the collar, with padded jaws. Ramp hinged to its lower edge. Winch on the dock floor. Side thrusters to hold station against a customer.
- **Roof:** a board on two posts over the bay with the owner's name on both sides. Stop lamps, hailer and mast on the arch. Radiators on the cabin shoulders. Two sealed, empty propellant bottles in the hollow under the cabin.

## Parts and value
About 120 parts, worth 11,000 marks. Quiet Thunder is 9,800 and Winter Assembly 19,000. It pays the most per minute of any ship, but by the time it opens a player has little left to buy. The reason to come back is the score.
Work orders: deliver the scanner coils, deliver the held crates, lose nothing.

## Name search
Searched on 27 December 2026. A search that finds nothing is not proof that nobody uses a name.

| Searched | Where | Found |
|---|---|---|
| "Brass Tally" game, spaceship, Steam, tabletop | Web | No use of the exact name. Near: the board games Brass and Tally Up |
| "Brass Tally" | Steam, itch.io | No use of the exact name. Near: Brass, Brass & Brine, Brass Lament |
| "Brass Tally" | BoardGameGeek, DriveThruRPG, RPGGeek | No use of the exact name |
| "Brass Tally" company, brand, band, book | Web | No use of the exact name |
| "Tolmere" company, corporation, game faction | Web | No use found |
| "Tolmere Port Dues", "Tolmere Dues", "Tolmere Wharfage", "Tolmere Ltd" | Web | No use found |
| "Tolmere" | BoardGameGeek, DriveThruRPG, RPGGeek | No use found |
| Also looked at and left: Sworn Measure, Harbour Tally, Corrand | Web | Not used here |

## Shared lines touched
All small, all for a sixth ship. The rules, parts, values and pars of the first five ships are byte for byte the same. Two small things show on ships with coils (Quiet Thunder and Winter Assembly): an arc hit prints a message, and a draining coil hums and glows.

| File | What |
|---|---|
| `src/ships/mod.rs` | Two names in `LOADED` (docking arm, scanner rack), module line, one row each in `PAR`, `SHIPS` and `JOBS`, one arm in `build` |
| `src/sim.rs` | Fifth value in `OPENS` (700 on Winter Assembly), save arrays from five to six, limits taken from the ship list |
| `src/lib.rs` | Three numbers added at the end of `lw-ext`: work orders, best score and best salvage of ship six. The 12 numbers of `lw-save` are untouched. A save from before with 700 or more on Winter Assembly opens ship six |
| `src/systems.rs` | One message the first time an arc hits |
| `src/lib.rs` (page data), `web/src/fx.js`, `web/src/main.js` | A list of coils that still hold charge without power, so they hum and glow. Ship six gets bolts across its bay |
| `web/style.css` | Menu title, list and name band moved to fit six rows |
| `web/src/main.js` | Accent colour, menu start index from the list |
| `web/src/models.js` | Lining, light wear outside, brass doors, desk, mass gauge and label size for ship six, a painted label on deck plates that have one (only the two threshold plates do) |
| `web/src/parts.js` | One line for each new part name, stencils |
| `tests/`, `examples/`, `tools/` | Loops cover every ship. `make_safe` in `tests/common` now also waits for the coils to drain. `tests/tally.rs` is new |

## Reviews
| # | Subject | Result |
|---|---|---|
| 1 | Paper: idea, job, corporation, hazards | Ten faults. Nine fixed, one half rejected. Layout redrawn |

### Review 1
| Fault found | What was done |
|---|---|
| Cabin can be bled and entered from outside, so the lock and coils can be skipped | True. Cutting holes is what the game is about, so it is kept and listed with its cost. The cabin was made larger (32 to 55 m3), so it bleeds slower. The false claim is gone |
| The blast is beaten by holding W | True of the old layout. The lock is now inside the coils' reach and the safe plate is shorter than the jet's push. To be proved by a scripted test, not claimed |
| Lock valve is pointless | Half true of every ship: doors dump air free. It now sits in the coils' reach and is used from outside the lip. Presented as the calm way, not a rule |
| Cabin valve is pointless, and "the lock door" was unclear | Doors now have different names. The valve fills the 14 s drain wait and is needed by anyone who came in with the front door shut |
| The safe metre was 0.3 m and unmarked | 1.3 m plate in front of the cabin door, 0.9 m of standing room, raised, coloured and marked `WAIT HERE` |
| Crossing the coils is too quick to matter | Doors on opposite sides, roller bed and cage between them |
| Crew walk through a scanner that kills, a rubber lip seals nothing, lock faces the wrong way | Scanner is for goods. Lip is a bumper. The lock is the bay itself, so it opens at the dock |
| Reads as Paper Heron plus Quiet Thunder | The scanner on the lock is the new idea. Coils are flat banks, not a ring |
| Lettering is a threat, and T.P.D. is close to real police short forms | Now `CUSTOMS` and `DUES 6` |
| Value unexplained | 11,000, with the reason. Seam strength is set but nothing in the game reads it any more |

**Rejected:** giving the lock a second docking face. It would add a third way round the coils, and the ship is small.

### Review 2
| Fault found | What was done |
|---|---|
| The jet cannot hold a player who pushes forward (push is capped at 9 m/s2, thrust is 10.5 or more) | True. The claim is rewritten: it throws a player who is not braced. To be tested in the real game |
| The shut-door way still drifts you into the reach | Coils moved forward, plate made longer and wholly clear, shield wall on its coil side |
| Coil reach wrong at both ends | Coil size and place now stated, reach worked out per lane, hold mark moved ahead of the fenders |
| The door has to be seen from the plate, but the paper said both yes and no | Door slides on the bay side. Left lane kept clear |
| Outline and doors not given | Given |
| Nothing makes the path bend | Shield wall to the roof |
| Cutting in from outside is as quick as going in | True and now said. See below |
| Cabin step is 7 pixels at 60 m, and the collar was not really square | Cabin 1.1 m above the bay and wider, signal arch above it, separate square collar |
| Cabin overfilled | Cabin wider and longer, bunk hung on the wall, desk and safe on one side |
| Goods land beside the bed, not on it | Bed in line with the front door |
| No tank, side thrusters, hailer or suit locker | All added |
| Small errors: fill time, length, keel height, when the racks come off | Corrected |

**Rejected:** making the outside route pay less. Bleeding a room through a cut seam and going in through the skin works on all the ships that hold air, and cutting your own way is what this game is. Blocking it here would teach a false rule. The cabin step stays at 1.1 m, not 1.5, because the arch does that work and a taller cabin would make the ship top-heavy.

### Review 3, first playable
No blockers. Nothing wedged, no dead end, no repeatable payout, and a cross-and-back in the quiet window works with no upgrades.

| Fault found | What was done |
|---|---|
| The shield is not needed. A player who holds forward beats the air every time and is about 9 s quicker | True. The air can not push harder than a player flies, and that rule is shared by every ship. The menu no longer tells players to use the slow way, and this record says plainly that the shield is the calm choice |
| No coil shows from the hold spot, and nothing marks the reach | `ARC ZONE` sign on the collar, where the reach starts. The yellow wait plate starts where it ends |
| Being struck shows no message, only a red screen | "An arc hit you. Get clear." on the first hit. One line in `src/systems.rs`, so Quiet Thunder says it too |
| The menu never mentions the breaker, and the seat hides it from the doorway | Text says where it is. Helm and seat moved aside. It is now in plain view from the door |
| `WAIT HERE` was behind the shield | Moved to the open half of the plate |
| Front edge of the plate was struck near the walls | Plate starts 0.28 m further back. The test now covers its whole width and its very edge |
| The cabin valve's clamp could be shot from outside | Clamp moved below the valve |

**Rejected:** moving the breaker so that cutting in from outside is slower. Same reason as in review 2, and those shifts scored lower (927 and 950 against 987 and 995). Changing the general "Coils discharging" line by distance: the sign, the plate and the new hit line answer the same need without touching the display.

### Review 4, whole shift
No blockers. Every order of work tried reached 100% with nothing lost: front door first, racks before coils, breaker cut out live, middle keel first.

| Fault found | What was done |
|---|---|
| Danger ends after 26 s, 6% of the shift, and nothing follows. Every other ship has loaded steel | The docking arms (sprung to grip) and scanner racks (preloaded so the coils stay true) are now under load, with the yard's usual band. The last one goes at a median 53% of the shift |
| Par was out of date | Set again from all eight seeds after the changes: 441, 313, 257, 397, 361, 348, 345, 320 s. Par 515 |
| One lucky seed set the par, with a spread of 2.1 times | Spread is 1.7 times. Par is 1.5 times the median shift, inside the range of the other ships (1.4 to 1.9) |
| Cabin and bay goods snag inside the hull, 42 times over eight shifts | 28, against 28 to 33 on Quiet Thunder. Ledger case folded into the desk, desk moved into the open, cage open on its inner side |
| Money is no reason to come back | Claim removed |
| Seams nearly hidden at the start | Sealed case clamps face the open side, wait plate and aft keel clamps moved |
| Fiddly pieces | Four fenders are now two long ones. Part count corrected |

**Rejected:** harder work orders. They are met by any clean full shift on all six ships, and changing that rule is the owner's call.

### Review 5, pictures and sound
Compared with all five ships. No flicker in six pairs of pictures a centimetre apart, and no part floats.

| Fault found | What was done |
|---|---|
| Too rusty outside for a ship that is kept up | Hull, collar, arms, arch, board, racks and mounts wear far less on this ship. Inside stays worn |
| The brass is mustard paint | Doors and scale are real brass metal |
| The scale looks like a mallet | It has a dial with ticks and a needle, and a tread plate |
| The owner's name is hard to read | Letters larger, board raised clear of its clamps |
| The goods ramp leads nowhere | Hinged on the end of the dock floor |
| Two tables are the same orange slab | Bay table is bare steel. Fee desk has drawers |
| Docking arms run through the collar | They start on top of it |
| Bay and cabin valves cut into the doors | Moved 6 cm clear |
| `MIND THE SILL` is covered by a clamp | Left off this ship |
| Draining coils are silent | They hum and glow until they are empty. So do the coils on Quiet Thunder and Winter Assembly |
| `DUES 6` covered by a thruster | Thruster moved to the bilge |

**Rejected:** hiding the inner halves of clamps that hold outside parts. Every ship shows them, and they mark where a part lets go. A different menu angle: that view is shared.

**Par after this review:** eight seeds took 371, 329, 265, 284, 317, 403, 363, 295 s, all 100% with nothing lost. Par 530.

### Review 6, damage elsewhere
Old and new builds compared. The parts, joints, values, texts, scores, models and scripted shifts of the first five ships are identical. 130 old, broken and extreme saves load the same.

| Fault found | What was done |
|---|---|
| At UI size Big the name band covers the sixth row of the menu | Band a little slimmer, list a little higher. The browser test now checks it at all four sizes |
| Nothing tested the step that opens ship six for a returning player, and the old 15 number save was no longer tested | Both tested: 699 stays shut, 700 opens, the rest is kept |
| A coil cut off from power could show false lightning while other coils arc | The page gets charged, unpowered coils as a separate list. They glow and hum, and never arc |
| `examples/bench.rs` timed Mudlark for every ship (an old bug) | It opens the ships first |
| Going back to a five ship build drops ship six's record | True, and now stated in `docs/DESIGN.md` |
| Statements that were wrong here, in DESIGN and in PROGRESS | Corrected |
| No test for the arc message, the loaded arms and racks, or the painted words | Tested |

**Rejected:** a test that pins the par to a number. It would only repeat the constant, and the owner means to change it. `dist/` still holds five ships on purpose: it is not committed from this branch and must be rebuilt after a merge.

### Review 7, cold look as first-time player and owner
Verdict: fix first, not a reject.

| Fault found | What was done |
|---|---|
| **Blocker.** `WAIT HERE` stood in line with the cabin door, so a player who obeyed it was thrown into the coils. The move made after review 3 caused it | Two plates. Yellow `WAIT HERE` behind the shield, red `KEEP CLEAR` in the path of the air. A test stands on each plate and checks what happens there |
| The idea is mostly on paper | Said plainly above |
| From inside, an arc is only a blue wash | Bolts jump across the bay from bank to bank, and the wash is a third as strong. This ship only |
| The scanner line says crates stop between the coils | They roll past them. Line corrected |
| A dial scale where nothing weighs anything | It is a mass gauge: it shakes a crate on springs and times it |
| Loose or wrong part lines, two that lean towards story | Rewritten |
| Menu text too long and does not say the air throws you into the coils | Shorter, and says it |
| One door with three names | `OUTER DOOR`, as the prompt calls it |
| `MAIN BREAKER` hidden by a clamp, owner's board small | Floor clamp removed (the breaker is held by its two battery plugs), board 23% longer |
| Overall length wrong in this record | Corrected |

**Left for the owner:** the last ship to open is a step down in value from Winter Assembly (11,000 against 19,000). Where it belongs in the order is the owner's choice.
**Rejected:** the round stains on pale plates. They come from the paint shader every ship uses.
**Noted, not touched:** the reviewer reports that `T.pos` in `tools/scenes.js` reads a part's rotation, not its place. That is older than this branch and not checked here.

**Final par:** eight seeds took 336, 287, 312, 353, 304, 368, 347, 337 s, all 100% with nothing lost. Double the fastest is 575. The slowest run is now 1.3 times the fastest.

**Real load:** 1.23 million triangles and 38 draws a frame on High at 1080p. No detail was cut to stay under a limit.

**Pictures:** `docs/shots/ships/brass-tally/`.

## Status
All seven reviews done. Not tested: a person playing it, sound by ear, a real graphics card, any browser but Chromium.
