# Grave Courtesy

Status: finished, all seven reviews done. Pictures in `docs/shots/ships/grave-courtesy/`. Nobody has listened to its sounds, played it as a real newcomer or measured it on a real graphics card. This file is kept current so another worker can pick it up. Branch `claude/upbeat-hypatia-7yskhp`, cut from `claude/beautiful-rubin-hh42kg` at `4a85e67`.

## The ship in one paragraph
A patrol frigate, sixty years old, sold for scrap with its guns taken out. Two narrow armoured hulls lie one above the other with an open slot between them. The guns stood in the slot on two drums, so each could turn to either side with a hull over it and under it. The drums are still there, empty, and daylight shows through them. Each hull has its own engine and its own control room, so one could be lost and the other would come home.

The player never fights or fires anything.

**Menu line:** "Stopped smugglers. Two hulls, so one could be lost."
**Warning:** "Six charges are still fitted. Look for the word CHARGE before you cut, and pull each one out before you free the steel it sits on."

## Why it is that shape
- **Job.** It stopped other ships, lay beside them, and sent a search party across. The party left through the slot, with a hull above and below for cover. A short gangway, a search lamp and rubber fenders on the right-hand edges are still there.
- **Two hulls.** The slot keeps a fire in one hull out of the other. Hatches face each other across it, so the crew of a holed hull can cross.
- **Sloped sides.** Each hull is a six-sided tube with a sharp edge at mid height. A sloping plate is thicker along the line of a hit. The bow comes to a thin armoured edge, and that end was kept towards trouble.
- **Drive.** One engine behind each hull, stacked on the centre line. Lose one and the nose tips, so four bow jets can hold it level.
- **Drums and ties.** The drums carry the push between the hulls. Two ties beside each drum, pulled up tight, hold the hulls down on it. If the shells in a drum caught fire, a charge on one tie of each pair lets go so the drum could be thrown out of the side.

### Silhouette against the others
Mudlark: one stubby tube, a cabin and a crane. Paper Heron: wings. Tin Orchard: a long truss with a glasshouse. Quiet Thunder: a tube through a ring. Winter Assembly: a boat hull with towers. This one: two stacked blades with daylight between them, held apart by two drums, and a long crossbar above and below.

## The corporation: Ollerby Ordnance
An arms maker. It shows in how things are built and marked.
- **Machined, not pressed.** The main signature: armour slabs with milled steps along every edge, bright bevels, and four big studs where two would do.
- **Armour is not cut.** The laser does not go through a slab. It comes off whole, by its studs. No other ship has a skin like that.
- **Serial plates.** Large brass plates on the main parts, big enough to read at 5 m, with a number and a stamp. Small parts carry a small one.
- **Everything doubled.** Two hulls, engines, hatches, sight bars, seats at each desk, pumps in each engine room.
- **Paint.** Pale sage armour over a red-lead hull. The red shows in the gaps, and more of it with every slab that comes off.
- **Lettering.** Plain: `OLLERBY ORDNANCE`, `F-62`, `SLAB 07`, `PROVED`. White bands are kept for charge cables and nothing else.

## Layout (metres, bow at -z, x to the right looking aft)
Each hull is a six-sided loft: half width 2.4, half height 1.65, flat top and floor 2.4 wide. Upper hull centre y = +3.05, lower y = -3.05. The slot is 2.8 m high.

| Station z | -10.4 | -7.2 | -4.8 | -2.4 | 2.4 | 4.8 | 7.2 |
|---|---|---|---|---|---|---|---|
| What stands there | stem plate, 0.7 x 0.9 | ring | **drum frame** | bulkhead, door | bulkhead, door | **drum frame** | stern plate |

| Hull | Fore | Middle | Aft |
|---|---|---|---|
| Upper | **Control room.** Duck-egg enamel, shuttered windows, two desks, two seats, the board that lists the charges | **Crew cabin.** Slate-blue quilted cloth. Bunk stacks on one side only, lockers, table | **Upper engine room.** Bare foil, two pumps. A hole in the right side where the gun motors came out |
| Lower | **Chart room.** Dark green enamel. Chart table and racks on one side | **Shell store.** Wood from floor to roof, because wood does not spark. Shallow empty racks, an alley 1.9 m wide | **Lower engine room.** Bare foil, two pumps, tank. A hole in the left side |

No room holds air: the ship was opened up to get the guns out. Decks sit 0.9 m below each centre line, on twin keel rails at x = ±0.95, so a hatch 1.44 m wide fits between them.

| Outside | Where |
|---|---|
| Gun drums | z = ±4.8, radius 1.1, between the drum frames of the two hulls. Two curved walls fore and aft, open to both sides, a gun ring at the top and the bottom |
| Ties | one on each side of each drum at x = ±1.3, frame to frame, 2.9 m long. They pull the hulls together on the drum and bar its way out |
| Hatches | in the slot at z = 0: floor of the crew cabin, roof of the shell store. Each is a heavy machined frame with a plate that slides aft |
| Armour slabs | 0.24 thick, 0.16 off the hull, folded over the sharp edge, held by a stud at each end on the sharp edge. Nine on the sides, four on the bow. Studs are 3 m from any charge |
| No slab | over the two engine room holes, and over the **blow-off panel** on the left of the shell store |
| Roof slab | sprung, in two leaves, 0.5 m above the crew cabin roof, held at its two ends. Under it an **escape panel** |
| Sight bars | a 5 m bar with a glass eye at each end, on a post on the fore drum frame, over the upper hull and under the lower one |
| Engines | z = 7.3 to 10.8, radius 0.95, bells to 12.8 |
| Gangway, lamp, fenders | right side, in and beside the slot |
| Bow jets, radiators | cheeks of the bow; pairs of fins on the roof and the belly aft, clear of the clamps |

The yard holds the lower hull from below, like the other ships. A second arm stands on the yard's cross beam, left of the ship, and holds a lug on the sharp edge of the upper hull's frame. It stays out of the slot. Neither hull drifts when the drums go.

## Hazards
### 1. Charges still fitted (new; the rule belongs to Slate Cricket, branch `claude/friendly-thompson-c55xmb`)
The lead changed the rule on paper after this ship's review 1: no keys. A charge has a lead that comes off with `E`, then it can be drawn with `E` again. Heat within 1.0 m warns once, then sets it off. A loose charge that touches anything at 3 m/s goes off, and sets off others within 3 m. This ship follows that.

The firing box was on the gun desks and left with them, so nothing here can be fired. Six charges are left. A board in the control room says `6 FITTED: DRUMS 2, ROOF 1, STORE 1, DECKS 2`. Each has a short cable with white bands.

| Charge | What makes it different |
|---|---|
| Two on drum ties, fore right and aft left | In the open, but on sprung steel. Draw the charge, then free the tie |
| Escape panel in the cabin roof | Under the sprung roof slab, closed in by its skirts, which say `CHARGE BELOW`. The slab has to go first, by its ends, 2.4 m from the charge |
| Blow-off panel | Inside the shell store. Draw it in the alley and bring it out through a hatch or a door, or free the panel or the plate below it by its welds (over 1 m clear) and reach in from outside |
| Under two decks: chart room, upper engine room | On a keel rail in the low space under the deck. The deck says `CHARGE BELOW`, the belly plate says `CHARGE INSIDE`. Take the belly plate off to reach it. The second plate has the aft drum in front of it, so the drum goes first. Until they are drawn, everything within a metre of them has to wait |

### 2. Loaded steel (original: Mudlark's)
The four ties and the roof slab are sprung. Two of the ties carry no charge. They jump outwards when the last seam goes.

**Where the two meet.** A tie carries its charge. Free the tie with the charge still on it and it springs out at 5 m/s, tears its lead off, and the jolt sets the charge off half a second later. The far end is safe to cut; the near end warms the charge.

No air, fuel, live power or ember.

## Order of work
1. Two tie charges in the slot. Bow slabs, engines, sight bars and side slabs can be cut from the first second.
2. Roof slab off, escape charge out. In by a hatch for the one in the shell store; the board is in the control room.
3. Lower bow: belly plate off, charge out, then the chart room.
4. Aft drum out through the side, belly plate off, last charge out, then the upper engine room.
5. Hulls, rooms, keels.

Choices: tow each charge at once or park it more than 3 m from the next; which hole to carry the sixth out of; strip a slab in the way or reach round it.

## Names searched
Web search, 27 December 2026. No result is a promise that a name is unused.
- **Grave Courtesy**: with game, starship, ship, tabletop, Steam; then with novel, boat, warship, three large space games, itch.io. No title found.
- **Ollerby**: with ordnance, arms, engineering, gunmaker, game faction. No company or faction found. It is a rare surname.
- Passed over: Iron Courtesy (no match found, but sister branches have an Iron Laundry and a Borrowed Iron), Empty Scabbard (no crew would name a working ship that), Second Warning (reads as an alert in the menu). Companies: Marrable (one letter from a real arms firm), Tarrow (one letter from a real shipbuilder), Halvane (no match found).

## Lead agent
Slate Cricket, `claude/friendly-thompson-c55xmb`. Merged at `df940ca`, then at `dc3c5cd` with its sounds, words and smoke, `4f76bfe` and `7c0cf7c` (its review 4): its rule (`src/charges.rs`) is used as it is. This ship comes after it in the list, at index 6. Every charge here is the kind that can be drawn. Only the wording changes with the part's name ("charge" here, "shot" there).

## Shared lines touched
| File | What |
|---|---|
| `src/ships/mod.rs` | `mod`, `COUNT`, one entry each in `PAR`, `SHIPS`, `JOBS`, two names in `LOADED`, one arm in `build` |
| `src/sim.rs` | array sizes by `COUNT`, one entry in `OPENS`, a second yard arm for a ship with a part called "Clamp lug" |
| `src/systems.rs` | a sprung part tears off a charge lead that is all that holds it, and a charge still on it goes off half a second later; doors give no pressure on a ship with no air; drum ties kick at 5 m/s; a sliding door's seams move the right way when the door is turned |
| `src/lib.rs` | a damaged number in a save no longer shifts the ones after it; loose, warm and firing-box counts for the display; save text for ships after the fifth, three numbers each: best salvage, work orders, best score. A ship added later opens for anyone who had already earned it |
| `web/src/audio.js`, `web/src/main.js` | a warmed charge hisses and a warm or loose charge brings the danger music, on every ship with charges; a `groan` event; a faint hum through the hull in this ship's airless rooms |
| `web/src/ui.js` | charge warning shows together with the `E` prompt and with nothing under the crosshair; loose charges counted |
| `src/charges.rs` | `word`: "charge" in place of "shot" on other ships |
| `web/src/models.js`, `parts.js`, `main.js` | hooks for `courtesy.js`, part lines, stencils, one accent, menu loop without a fixed count |
| `README.md`, `docs/DESIGN.md`, `docs/PROGRESS.md` | this ship's rows, ship counts, two missing table entries |
| `tests/`, `examples/`, `tools/` | the budget job takes the worst of all views and the graphics settings are measured on this ship too; the scripted player leaves a piece it cannot reach for 15 s, on every ship; loops by `COUNT`; the scripted player can draw and carry charges; `shot.mjs` opens every ship |

## Timing
Eight scripted shifts with the current ship and scripted player: 625, 640, 713, 774, 818, 904, 970 and 1002 s. One of them loses a charge. Par is double the fastest: 1250 s.

The scripted player only looks, moves and presses keys, but it knows more than a newcomer: where all six charges are, which seams are within reach of one, and a sensible order. With that taken away, three of four shifts fail (63 to 98% salvage). So it shows the ship can be finished, not that a first-time player will do it.

## Review log
| Round | Found | Done | Rejected |
|---|---|---|---|
| 1, idea | The A and B pairs changed nothing. Eight identical draws. Air was over in four presses. The hatches could set each other off. Nothing on the ship served boarding. Charges on everyday doors. Same pair of hazards as Folded Parish. 24 dull slabs. Drums with no job in the shift. Plates as clutter. Hard words | Circuits now cover different places. Six charges, four kinds of site. Air swapped for loaded steel. Charges moved to ties, an escape panel and a blow-off panel. Gangway, lamp, fenders, bow armour. 16 big slabs that come off whole. Ties make the drums the main job. Plain room names, menu line and warning written | Rename the ship: "grave" is meant as "serious", ships of this kind are named for manners, and nothing in the game plays on it. A way to fire charges on purpose: the player fires nothing on this ship |
| 2, engineering | A sprung tie was too slow to set its charge off. Both engine room holes lay behind slabs. No room for hatches between keel, deck and skin. Slab studs 0.6 m from charges. Drums and ties hung on thin skin. Alley too tight. Circuit B could be skipped. Fore charges tow straight into the aft drum. Slot barely visible. Bunks shut the cabin. Yard arm in the slot held only skin | Ties kick at 5 m/s. Holes left bare. Twin keel rails, split decks, machined hatch frames. Studs moved to slab ends on the sharp edge, 3 m clear. Drums and ties now stand on their own frames, and the ties bar the drums. Hull 0.6 m wider, slot 0.6 m higher, alley 1.9 m, furniture on one side. Circuits and keys dropped, because the lead's rule dropped them. Yard arm outside the slot on a lug. Shift starts lower and further to the side | Shorter grapple hold: a rule for all ships, the player can back off down the alley. Detour for tethers: carrying it out sideways is the job |
| 3, first playable | The roof slab did not guard its charge. A tie freed with its charge on did something different on each side. Menu gave the wrong order. One mistake set off two charges. Charge warning hidden by the `E` prompt. No clue to where the charges are. Drawing one changed nothing on screen. No order for them. Doors quoted 0 kPa. | Skirts and wide posts close the slab in. The lead tears and the charge always goes off, once. Charges on opposite ties sit at opposite ends. New menu line, board with places, `n loose`, work order for the six charges, plain door text, both warnings shown. Drawing now says to carry it into the open first. Tests with real shots for all of it | Reaching the sixth charge from outside by taking a side plate off first: kept, it is work and a fair second way. In the lead's rule, left to it: a fitted charge ignores knocks, ramming one is safe, the first warm cut still cuts |
| 4, whole shift | Worth less than the ships before it. All charges gone by minute 2. A charge paid 17 marks. 39% cheap plate. Second hull repeats the first. Notes wrong about the blow-off panel | Worth 30,000. Two tie charges moved under decks in opposite ends of the two hulls, behind labelled belly plates and one behind a drum: the last draw now comes at 180 to 528 s. A charge pays about 300, gun rings and cradles two and three times more. 14 plates and 28 seams fewer. Order asks for five charges of six. Notes corrected. My own check also found clamps hiding the two new charges; moved, with a test | Moving the ship earlier in the list: the brief puts it last. Ignoring the charges still finishes a shift, but now costs far more |
| 5, pictures and sound | The word on the charge was misprinted and on two sides only. Warm and loose charges raised no music. Two labels upside down or behind the drum. Steel floor in the wooden store. Ties sprang with a paint thud and met the hull with no foot. Letters under eyes, plates and collars. White bands on the sight bars. Rooms silent. Cabin and store look alike | Word clear of the band, five times round, with a pull that shows whether the lead is on. Music, hiss, groan and torn lead wired up. Labels moved into the open. Plank floor. Forged feet on the ties. Plates and eyes moved, bands red. Hull hum. Cabin blue. Shorter menu line. Under-deck charges turned to hang down, out of the deck | One showpiece room: a patrol ship is six working rooms, and the slot with its two drums is the showpiece. Long bare bow ends: that is where the armour comes to its edge |
| 6, damage elsewhere | Other ships' rules unchanged (state compared step by step). Slate Cricket failed its speed check, as on the lead's branch (fixed by the lead in `7c0cf7c`). Par out of date. Eight rules no test guarded. A damaged save moved numbers to the wrong ship. Budget never measured outside or on this ship's graphics settings. Tables out of date. Danger music held for good once a charge was warm | Par 1250. Tests for all eight, each proved by breaking the rule. Save reading fixed. Budget takes the worst view: 39 draws, 2.19 M triangles. Tables filled in. Music fades after 25 s | Slate Cricket's time and its rows in the README and DESIGN: the lead's to settle. Room for a ninth ship in the save: for whoever joins the branches |
| 7, cold look | Keep after fixes. A second cut, a knock against the yard and one charge setting off another all blew up without a word. The screen never said a charge goes to the Vault, and hid its card. A freed panel with a charge on it read as an ordinary mixed piece. V could not explain a charge. The board's text said to keep count, which the screen does. Tables and the quoted menu line out of date | Every explosion now says what did it. A loose charge shows its name, value and `To the Vault. A knock sets it off`; a loose piece says `Charge still on it`. The blow-off panel reads `CHARGE BEHIND`. V explains a fitted charge. A loaded tie shows both warnings. `Too close to cut`, `Pull the charge out`. Shorter menu line. Tests for the messages and the card. One of those tests showed that a charge could never set off another, on any ship, because its own case blocked the line to it: fixed in `src/charges.rs` (`face`), a change to the lead's rule that the lead does not have yet | Bay markers over the clock: shared display, on every ship. Dropping `carry it slowly`: a charge tethered with a clear way does arrive, but speed is what sets it off |

## Sources
- [Queensland regulator](https://www.rshq.qld.gov.au/safety-notices/explosives/decommissioning-disposal-explosives-equipment) and [HSE](https://www.hse.gov.uk/explosives/disposal.htm): things left fitted do turn up at scrap yards.
- [OSHA 1926.906](https://www.osha.gov/laws-regs/regulations/standardnumber/1926/1926.906): a firing circuit is disconnected and shorted when not in use.
- [Naval handling manual](https://constructionloader.tpub.com/TM-55-607/TM-55-6070106.htm): steel magazines are lined with wood.
