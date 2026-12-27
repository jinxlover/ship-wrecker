# Slow Pasture

Ship index 5, file `src/ships/pasture.rs`. A livestock carrier built and run by the Oxgarth Combine. Medium to large: pay is between Tin Orchard and Quiet Thunder; parts and shift length are a little above Quiet Thunder.

Status: playable start to finish. All seven reviews are done; the log is at the end.

## The job
Moves breeding stock between farm stations. She has been empty for years: no animals and no remains aboard, only stalls, troughs, chutes, hoses and a very large air plant.

- **Why it has this shape.** Stock cannot wear magnetic boots, so they need a floor that pulls. One engine burns low and steady for the whole trip, and the push is the gravity. So every floor is a wall across the ship, stern side down, and three pens are stacked along the thrust like storeys in a barn.
- **Stacked tubs.** Each pen is a tub, wide at the floor where the stock stand and narrow at the ceiling, where there is less to heat. All three come out of one mould and nest like buckets for delivery. The step at each floor is 1.3 m deep, so the outline is a coarse saw-tooth.
- **Hammer head.** Animals use far more air than crew. The air plant is a wide flat box across the bow with a fan drum at each end. It is lower than the pens, so from the front the pens still show above and below it.
- **Air duct.** One fat duct runs from the plant down the port side with a boot into each pen. Every boot has a damper, wound shut and stencilled SHUT.
- **Feed.** A hopper on the plant roof drops feed down a chute on the roof ridge, with a capped spout to each pen.
- **Loading.** A stock race (a short lock with two doors) sticks out of the starboard side of the lowest pen, with the loading ramp still down. It is the only way in or out. Crew walk through the pens to reach the cab, because a second hatch cost money.
- **Moving stock up.** Each floor has one hatch. A cleated ramp hooks on the hatch sill for loading, and stows against the pen wall for the trip.
- **Heat.** Each pen has a tube heater under its ceiling, burning engine fuel. The heater main runs outside along the roof, where nobody has to wash round it.
- **Stern.** Three ball tanks round a tripod, one long-burn engine, one big bell.

## The Oxgarth Combine
A farming giant that treats a ship as a shed. It shows only in how she is built:
- One white wash-down coat outside, one flat colour inside each pen (white, straw, green) with its number a metre high, one tin of salmon primer for the air plant, everything else bare galvanised.
- Lot and pen numbers stencilled on every pen, gate, drum and tank. The gate number matches the pen it opens to, so the lettering is how you find your way.
- Parts repeat: three tubs with the same seams in the same places, one gate type.
- Cheap habits: one door for crew and stock, one vent valve for the whole ship, and engine fuel piped to the heaters because it was already aboard.

## Hazards: AIR and FUEL, and how each one gets in the way of the other
Nothing new in `src/systems.rs`.

- **Air.** Six spaces in a row: race (empty), pens 3, 2, 1, air plant, cab. The rest are full and every gate is shut. One vent valve, in pen 2, the middle of the stack. It empties whatever is linked to it, so a space with its gate shut keeps its air. No outside door on the cab or the plant.
- **Fuel.** One line, fed from **both ends**: three valves outside at the stern, one inside the air plant at the day tank, which feeds the plant's start-up burner. The purge port is in the plant too, and refuses while any valve is open.
- **Together.** The main lies along the roof, clamped to every floor rim, so a blade on the roof plates or rims meets a full line. The valve that makes the line safe is behind all the air. Light the main with valves open and the fire runs to a tank; the stern tanks sit within blast range of pen 3 and the day tank sits inside the full plant, so a fuel mistake becomes an air burst.

### Order of work
1. Stern: shut the three red valves.
2. Race: in, shut the outer door behind you, open the inner one. The race takes a little air from pen 3.
3. Up the stack: gates to pen 2, pen 1, the plant, then the cab door. Equal pressure, so each opens calmly. Gates alternate side to side.
4. Plant: shut the day tank valve, purge.
5. Back to pen 2: vent. Out through pen 3 and the race while it drains, and start on the outside gear.
6. Tubs, then fittings, then the tank bay, then the post.

After that the danger is steel. Six tub ties and three thrust legs are still under load, spread along the whole ship, so there is something to stand clear of until the last pen. The middle length of the post is painted yellow and stencilled YARD HOLDS HERE: cut it early and everything drifts.

Other orders work, and each has a result you can see:
- **Go in before shutting the stern valves:** you climb the whole stack twice. The menu hint warns of this.
- **Vent pen 2 on the way up:** the next gate opens with a blast that pushes you back. The prompt shows it, such as "101 kPa, 0 here".
- **Leave a gate shut:** the space behind it stays full, and the message names it.
- **Open both race doors:** the stack empties through them with you in the wind. With no service kit upgrades every room is under 25 kPa in 18 s and under 5 kPa in 37 s. The valve takes 11 s and 20 s. It costs nothing but control of where you are.
- **Slice a hull plate:** that space drains slowly without a mishap, as on every ship. 31 s a pen, 38 s for the plant.
- **Slice every space and fly in through a plant plate:** this skips the climb. It is allowed. It takes about as long as the gates and scored 932 and 936 in a script, against 942 to 974 for the gates. The last fuel valve and the port are still inside.

### Air numbers
Worked with the game's own flow rule at all five service kit levels, all gates open. A burst needs 25 kPa.
- Valve in the middle, as built: no linked space is above 17 kPa when the valve says its room is empty. A test holds this.
- Valve in the plant, full kit: 31 kPa left in pen 3.
- Valve in pen 3, full kit: 26 kPa left in the plant.

## Shape and structure
x is starboard, y up, z towards the stern; the push is towards the bow, so inside, "up" is the bow. Sizes in metres.

| Section | z | Size and make |
|---|---|---|
| Cab | -13.3 to -10.4 | Faceted nose with windows, no outside door. Seat lies on its back against the push |
| Air plant | -10.4 to -6.6 | Flat box 9.6 wide, 3.0 high at the bow and 4.4 at the stern, salmon |
| Fan drums | -8.5 | 3.0 across, axis sideways, x 4.8 to 6.2 each side |
| Pens 1, 2, 3 | -6.6 to 3.3 | 3.3 each. 4.7 x 4.0 at the ceiling, 7.4 x 6.6 at the floor. Floor plates stand 0.1 proud as a gutter |
| Centre post | -10.4 to 7.0 | Steel box post on the engine line through every floor. The load path, and the part the yard holds |
| Tub ties | -6.6 to 3.3 | Two tension rods a tub, port roof corner and starboard belly corner, rim to rim. Under load, like the three thrust legs |
| Race | 1.4 to 3.4, x 2.9 to 5.5 | Box lock on pen 3's sloped side; that side is built as jambs and a header round the doorway |
| Tank bay | 3.3 to 7 | Three 2.4 balls at 1.75 off the post, on saddles; three thrust legs between them from the floor rim to the mount; waste tank at the rim, below the gutters |
| Engine | 7 to 13.7 | Cross mount, one engine 2.3 across, one bell, its own fuel feed off the same line |

- Heater main x 1.2, y 3.5, chute x 0, y 3.75, duct x -4.2, y 0.9. They do not cross. The starboard side and belly stay clear so the teeth show.
- Openings: gates 1.24 x 1.8, race doors 1.24 x 1.5. The player is 0.84 across.
- Gates slide outward on the floor side, clear of the post.

Inside, everything stands on or hangs from a floor plate. Each pen has a stall of three straight rails that fit out through a gate, a trough, a tube heater, and one landmark of its own: pen 1 the calving box, pen 2 the shearing stand and the vent valve, pen 3 the hose reel. The plant holds the blower, two scrubber banks, the day tank and its valve, the burner and the purge port. The cab has a console, a seat and a locker.

151 parts and 245 seams. Tin Orchard has 125, Quiet Thunder 131, Winter Assembly 231.

## Names
Searched the web on 2026-12-27, with games, Steam, tabletop games and brands in the queries. A search can miss things, so none of these is claimed to be unused.

| Name | Searched with | Found |
|---|---|---|
| Slow Pasture (ship) | game, Steam, tabletop, novel, spaceship, brand, farm, Traveller, Lancer, Mothership, Starfinder, board game | No exact match. Nearest: The Slow Farming Company, Singing Pastures |
| Oxgarth Combine | company, farm, agriculture, game, tabletop, Steam | No exact match |
| Not used: Hollow Pasture, Patient Drover, Ostermere, Harrowmark | the same | No exact match. Ostermere is close to a real surname |

Real practice behind it: [EU transport rules for livestock vessels](https://legislation.gov.uk/eur/2005/1/annex/I/chapter/IV/data.html) ask for 30 to 40 air changes an hour and drainage that works in all conditions. [Radiant tube heaters](https://ssl.acesag.auburn.edu/poultryventilation/documents/RadiantTubeHeatPaper.pdf) in barns hang near the ceiling and burn gas.

## Shared lines touched
The number of ships was written as 5 in many places. It is now `COUNT` in `src/ships/mod.rs`, so the next ship changes one number.

| File | Change |
|---|---|
| `src/ships/mod.rs` | Two names added to `LOADED`. `COUNT`, and one line each in `PAR`, `SHIPS`, `JOBS`, `mod` and `build` |
| `src/sim.rs` | Array sizes and limits use `COUNT`. `OPENS` has a fifth score, 650 |
| `src/systems.rs` | No new hazard. Changes for all ships are listed under this table |
| `web/src/audio.js` | A room of 100 m³ gets about 15% hall echo, a 17 m³ cab almost none. Rooms above about 300 m³ are as they were |
| `web/src/ui.js` | The danger line stays under an E prompt for fuel and power, not for air pressure. The pause card repeats the ship's warning, at the top of its right column |
| `src/lib.rs` | The second save key gains three numbers per later ship at its end, once there is progress on it. The first key keeps its 12 numbers. A save that already has 650 on Winter Assembly opens this ship. The pressure warning uses the difference across a part, the same rule as the burst |
| `web/src/stock.js` | New file: this ship's own part models, by part name |
| `web/src/models.js` | One import, one line in `lining`, `model` looks in `stock` first, and MIND THE SILL is not drawn on this ship |
| `web/src/parts.js` | Part texts and one row of stencils |
| `web/src/main.js` | One accent colour; the menu starts on the last open ship, however many there are |
| `tests/*`, `examples/*` | Loops use `COUNT`. The careful-player helpers open gates to rooms with no valve of their own, and press a valve again if air comes back. The scripted player can go through a lock. No shift on the other five ships needs either |
| `tools/browser-test.mjs`, `tools/shot.mjs` | One more ship |
| `docs/DESIGN.md` | One row in three tables |
| `tests/pasture.rs` | New file: tests for this ship |

Rules and messages that changed on every ship:
- A room bursts once however many plates leave together, and only if one side is fuller.
- The blade warns on the last weld holding a full room.
- A valve names a full room left behind a shut door.
- A purge speaks only for its own line. Shut valves with no tank are not counted.
- Moving air through doors and valves is heard and seen.
- A door prompt adds this side's pressure when the two sides differ.
- A shut fuel valve says "Shut. Fuel still in the line" in place of telling you to shut it.

## Review log

### Review 1 of 7: paper, the idea
The reviewer ported the air rule and ran the numbers. Verdict: not ready to build.

| Fault | What was done |
|---|---|
| The puzzle could be skipped by slicing pens from outside | Fixed. Heater main moved outside across the roof rims. The last valve and purge port are inside, so slicing saves no walk |
| Air and fuel sat side by side and did not interact | Fixed. The main guards the outside, its valve is behind the air, and tanks sit in blast range of full rooms |
| Going in by the nose beat the intended order | Fixed. No outside door on the cab or plant |
| One dump valve said "safe" with pen 4 at up to 58 kPa | Fixed. Second valve in pen 3; worst linked room is now 18 kPa. To be held by a test |
| The prompts give an order the player cannot follow | Fixed in the ship's one warning line, with stencils on gates. The shared prompt text is left alone because all ships use it |
| The race was not a room | Fixed. Seventh room, empty at the start |
| "Gates that blow" cost nothing | Claim removed. The wind is the result; hitting something hard costs safety as on every ship |
| No step up after Winter Assembly | Partly rejected. The brief places a medium ship here and opens it from Winter. It asks for a new order of work, not more hazards |
| A pipe stub between tank and valve would never purge | Fixed. Tanks join their valves directly |
| The scripted player cannot open gates | Accepted. The script gets the gate walk |
| Fuel in the pens had nothing to burn it | Fixed. A tube heater in each pen, and the day tank feeds a start-up burner |
| The corporation was only a colour scheme | Fixed. One door, matching gate numbers, identical tubs, two valves for seven spaces |

### Review 2 of 7: paper, engineering and layout
Verdict: not ready to build.

| Fault | What was done |
|---|---|
| Written order leaves pen 4 at up to 48 kPa when the plant says "safe" | Fixed. Back to one valve, now in the middle pen. Nothing linked is above 17 kPa at any kit level |
| Holding both race doors open empties the stack | Rejected. It needs every gate opened first, takes as long as the valve and puts the player in the wind. An interlock would be a new system |
| Stock cannot get between pens | Fixed. Hook-on ramps, stowed in the pens |
| Reason for the sloping sides was backwards | Fixed. Wide floor for stock, small ceiling to heat, one mould that nests. Waste tank moved aft of the last gutter |
| Ducts and chute would leak between sealed pens | Fixed. Shut dampers and capped spouts, stencilled |
| Saw-tooth too shallow and filled in by pipes | Fixed. Teeth 1.3 m, two ducts became one, keel beam gone from the belly, plant lower than the pens |
| Weak load path, head hung on one joint | Fixed. A centre post on the engine line runs from the mount to the cab wall |
| Duct and heater main in the same place | Fixed. Coordinates above |
| Engine had no fuel feed | Fixed |
| Race doors do not fit the usual tools; no openings given | Fixed. Own wall and door builder; openings given |
| Four near-identical pens crossed twice is dull | Fixed. Three bigger pens, one landmark each, and a way out through the plant once empty |
| Paper and code disagreed on the warning; helper cannot reach 2 kPa; cab volume wrong | Fixed. Warning rewritten, helper opens gates and presses the valve again, volumes come from the built rooms |

### Review 3 of 7: first playable, clear and fair
Verdict: not ready.

| Fault | What was done |
|---|---|
| A cab left shut killed at 100 suit in one shot, with a green blade | Fixed. One burst a room, not one a plate, and the blade warns on any weld that is the last hold on a full room. Test added |
| "Safe to cut" while a room behind a shut door was full | Fixed. The valve names the room and its pressure. Test added |
| Cutting a gate between two equally full rooms counted as a burst | Fixed. Only a difference pushes. Test added |
| The climb can be skipped by slicing from outside | Accepted and the claim corrected. It is slower work of its own kind, allowed on every ship, and scored no better. The test that claimed otherwise is renamed for what it checks |
| Nothing said how to get in; the briefing fades | Fixed. The warning names the stock race, the door is stencilled STOCK RACE, the pause card repeats the warning |
| "Lines purged" when a cut-off line was still full | Fixed. Test added |
| At valves and the port, red was the only danger sign | Fixed. The danger line shows under the E prompt |
| The fuel system can be delivered live | Rejected. The same is true of Tin Orchard, it costs a mishap and value, and the reviewer's own estimate is that it loses more than it saves |
| Stencil said KEEP GATES SHUT; valve count wrong after a blast; plant gate sank 4 cm into the blower | Fixed |

### Review 4 of 7: the whole shift
The reviewer traced eight shifts on each of four ships. Verdict: not ready.

| Fault | What was done |
|---|---|
| A smaller, poorer ship opens after the hardest one | Rejected here: the brief sets the place and the unlock. The owner may want to open it from Quiet Thunder instead; that is one condition in `finish` in `src/sim.rs` |
| Nothing dangerous after the first 72 s | Fixed. Six tub ties and the three thrust legs are under load, an existing rule. They hold the nested tubs together. Loaded parts now caught the scripted player in all 8 shifts, spread from 91 s to 457 s |
| Lowest pay a minute of the four | Fixed in part. Worth raised from 7,600 to 9,200, just under Quiet Thunder's 9,800 |
| One unmarked weld sets the ship adrift | Fixed. The held length of post has its own name, yellow paint and stencil |
| Work order is one rule: post last | Accepted in part. Marking the post and loading the ties gives the middle of the shift its own choices. A tub can already go as one piece; the script found that slower |
| Stall rails jam inside shut pens | Fixed. Three straight lengths in place of one U |
| Tank order copied from Tin Orchard; no order sends you inside | Fixed. The order is now the six stall rails |
| Vault bay hardly matters | Fixed in part. Scrubbers are worth 2.5 times as much |
| Par tighter against the median than on other ships | Kept. It follows the owner's rule. Timed again after these changes: fastest 9:46, so par stays 19:30 |
| `docs/DESIGN.md` wrong about the script's upgrades | Fixed |
| Console and burner seams hard to see on a whole ship | Rejected. Both come into view once a plate is off, and every shift freed them |

### Review 5 of 7: pictures and sound
The reviewer took about 125 pictures of all six ships and traced the sound triggers. Verdict: not ready.

| Fault | What was done |
|---|---|
| A 19 s dump made one 3 s sound and no gas; wind through doors was silent | Fixed for all ships. Air moving through an open door or a running valve now drives the existing leak sound and gas. Test added, and the loop was seen running in the built page |
| Two of the race's walls drawn in the wrong material | Fixed. Plates turned the right way round |
| Gate signs half covered | Fixed. Lower board, clear of the panel and handle |
| WASH WATER, WASTE and NO STEP never drawn | Fixed |
| Ship name and lot numbers hidden by the duct | Fixed. Lot numbers on the port corner below the duct, the name and OXGARTH on the starboard roof corner |
| FAN A and FAN B stood off the drums and lost a letter | Fixed. Laid along the drum |
| Hopper ring flickered | Fixed |
| DUMP hidden by its own wheel | Fixed. A DUMP VALVE board on the plate beside it |
| Three pens look like one room | Fixed. A colour and a big number each |
| All rooms sound the same | Fixed as listed above. Nobody has listened to it |
| Calving box had its floor mat as a lid | Fixed. Barred top, mat on the floor |

### Review 6 of 7: damage elsewhere
The reviewer compared the old and new builds: 1,540 pairs of saves both ways, all six ships at all four qualities, and 24 rules broken on purpose. Verdict: not ready.

| Fault | What was done |
|---|---|
| The old-saves test had failed since the first playable build | Fixed in the game, not in the test. The new numbers are only written once this ship has been worked, so an old save comes back identical. This was missed because the earlier runs stopped before that suite |
| "Vent it first" in red under a gate's prompt, the opposite of the ship's order | Fixed on every ship. Browser check added |
| That warning also showed between two equally full rooms, where nothing bursts any more | Fixed. Warning and burst share one rule. This makes some inner doors and walls on ships 2, 4 and 5 quiet that used to burst. It is written in DESIGN.md |
| The echo change from review 5 made small cabins on older ships ring like a hangar | Fixed. Much weaker, and big rooms are back to what they were |
| 11 of 24 broken rules went unnoticed | Seven Rust tests and a par check added. Each of the 11 breaks was made again (one swapped for a break that really changes something) and each now fails a test |
| No browser test covered the new page work | Five checks added to `ship5` and two to `flow`. With the work broken, five of the seven fail. Not tested: wall colours, accent colour and echo, which only a person can judge |
| README, PROGRESS and DESIGN still said five ships | Fixed |
| The speed benchmark timed the Mudlark six times | Fixed. Real numbers below |
| Opening a build from before this ship wipes this ship's record | Rejected as a fix, written in DESIGN.md. It needs a third save key for something only a rolled-back site would cause. Ships 1 to 5 survive |
| Someone who finished Winter Assembly before scores existed finds this ship shut | Kept. The owner's rule is that a ship opens on a score, and that save has none |
| The pause card had grown | Fixed. The warning moved to the short column |

Speed, natively on this machine with other work running: 0.09 ms a step untouched, 5.4 ms with every one of its seams cut at once. Winter Assembly is 7.1 ms in the same state. The 4 ms budget is only checked on untouched ships, and nobody can cut every seam at once in play.

### Review 7 of 7: cold look, as a first-time player and as the owner
The reviewer played the built page before reading any notes. They would keep the ship, below Winter Assembly and Quiet Thunder for looks and above Mudlark. Verdict: not ready, but close.

| Fault | What was done |
|---|---|
| Nothing says to shut the stern valves first, or where the purge is. The reviewer climbed twice | Fixed. That is now the ship's one hint |
| The air order has nothing at stake | The menu no longer states it as a rule. No penalty added: the wind already throws a careless player, and a new cost would change rules on every ship. Left for the owner |
| A calm gate and a blasting gate had the same prompt | Fixed on every ship. "101 kPa, 0 here" |
| Four sentences in the docs did not match the game | Fixed, with measured numbers |
| A shut valve still told you to shut it | Fixed on every ship |
| Signs and prompts used different words | Fixed. Rooms are pen 1, 2 and 3, and the sign, part and prompt all say vent. STOCK RACE stays on the door and is out of the hint |
| MIND THE SILL cut by a wall rib | Removed on this ship. The other five still have it |
| Dense blocks in this file | Fixed. Now lists |
| Grey lump from the bow; pens differ by colour and an item or two; OXGARTH twice on one side | Taste, not changed. Identical pens are the corporation's habit |

## Measured
| | |
|---|---|
| Scripted shifts | Eight of eight deliver 100%. 594 to 1,063 s, scores 847 to 989. Seed 1, the slowest, scores 184 for speed, under the 200 the test asks of its one fixed seed; two Mudlark seeds are also under 200 |
| Triangles at the worst view, Low to Ultra | 1.53, 1.91, 1.92, 1.92 million |
| Draw calls | 39 |

Not tested: a human player, real frame rate, and sound by ear. Only headless Chromium has run it.

Pictures: [docs/shots/ships/slow-pasture](../shots/ships/slow-pasture).
