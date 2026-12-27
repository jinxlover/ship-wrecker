# Ordinary Rain

Ship index 5. Opens on a score of 700 on Winter Assembly. Status: **built and playable, all seven reviews done**.

## The job
A water carrier. It brings water to stations that have none, and it has run the same round for a century. Water travels in big steel drums that lie **across** the ship, like barrels on a wagon.

- **Why the drums lie across.** A crane can lift one drum out without touching the next. The short way of the drum also lies along the push of the engine, so less water sloshes fore and aft.
- **How the water gets out.** One path: drum, outlet under the drum, pump, loading arm, station. A rubber sheet across each drum keeps the water on the low side and air above it. Now the drums are empty, the air has pressed the sheet flat against the floor. Without that air behind the water, a pump in space sucks vapour and stops.
- **Why the crew go through a drum.** The air side is always dry. It is the crew's way from the cab to the pump room.
- **Why there is a baffle.** Water that sloshes can turn a ship over. A steel wall across the middle of each drum stops it. In drum 1 it is open at one end. In drum 2 it was carried right across.
- **Why the pump room is above the first drum.** So a leaking hatch lets air out and never water in.
- **Why it has power.** Induction heaters stand in the baffles and keep the water from freezing. They have capacitors, which really do hold a lethal charge after the supply is off.
- **What is left aboard.** One of the two heaters in drum 2 was taken out and the other cannot keep up. The last of its water froze to the shell, and clean ice is worth carrying out whole.
- **What drives it.** Steam. A boiler takes a little of the cargo, boils it and blows it out of one fat nozzle. No fuel aboard, so no fuel hazard. The heat core was taken out before the ship came to the yard.

## The corporation
**Far Stations Water**. A public utility: plain, overbuilt, numbered.
- One colour, pale water green, on every part it could reach with a brush: plate, beam, bracket, engine. Only the things you must find are another colour: blue air valves, red breaker handles.
- Everything has a number. Drum 1, drum 2, berth 3. The numerals on the drum ends are 2 m tall.
- Built twice as heavy as it needs to be: deep girders, chocks, rings, lifting eyes.

## Shape
About 36 m long, 10.5 m wide. Front to back, along z:
1. **Cab**: a plain slab-sided box, flat windows, low on the frame. The only outside door is in its right side.
2. **Drum 1**: 6 m across, 10.5 m wide, lying across the ship. Eight flat sides, deep dished ends with a big **1**.
3. **Pump room**: a box between the drums. Two loading arms stand 6 m up from its roof, folded over the drums.
4. **Drum 2**: the same shell with a big **2**, its baffle closed right across. A dead end: no hatch at the back.
5. **Berth 3**: empty. Bare chocks and a capped pipe where the third drum was lifted off.
6. **Boiler and one engine** on a thrust frame.
All of it stands on a flat frame: a keel beam, two side girders and cross beams.

The shift starts out to the front right, where the drum ends, the arms and the gap all show.

## Rooms
| Room | Air at the start | Lining | In it |
|---|---|---|---|
| Cab | 101 kPa | Painted board, two-tone | Desk, seat, lockers |
| First drum | 142 kPa | White enamel, rust runs, black rubber floor | The baffle with two live heater coils in it, hand rails, level gauge |
| Pump room | 152 kPa | Bare green paint, pipes | Two pumps, battery banks, the **breaker** for the first drum, **air valves** for this room and both drums, meters |
| Second drum | 152 kPa | The same under frost | Baffle closed right across, ice frozen to the shell, a third live heater with its own battery and **breaker** behind the baffle |
| Boiler | 152 kPa | None, nobody goes in | Its **air valve** is on top |

Doors slide on the inner faces of the cab and the pump room, never on a drum. The hatch between the pump room and the second drum was left open. Every room's valve is inside the ship: the cab's on the suit locker, the other three in the pump room. Only the boiler's is outside.

## How the two hazards affect each other
**The air decides how long you spend beside the coils.** The breaker is in the pump room. The way there is through the first drum, round the open end of the baffle, inside the reach of two live coils.
- Coils arc for 1.4 s in every 5 s, after a 1.2 s hum. The arcs reach nearly all of the drum. That leaves 3.6 s to get through.
- The far hatch is more than 6 m from anywhere safe, so it cannot be opened ahead.
- Shut the cab door behind you and the air on both sides of the first hatch evens out. You cross in still air.
- Leave it open and the drum blows out through the cab with you in it. The wind drags you back beside the coils for about ten seconds. This is the mistake the ship punishes.
- Let the drum empty and shut the door too late, and 430 m3 of air at 152 kPa waits behind the far hatch. The pump room and the second drum are one body of air, because the hatch between them was left open.
- The valves for the pump room and both drums stand inside, in the pump room. The screen says so.

Measured with the scripted player in `tests/play.rs`, breaker off, stock gear, best of three. The test fails if any other way comes within twice the time without costing safety points:
| Way | Time | Suit left | Safety |
|---|---|---|---|
| Cab door shut, through the drum | 20 s | 100 | 100 |
| Drum emptied first, then the door shut | 54 s | 100 | 100 |
| Cab door left open | 43 s | 72 | 90 |
| Pump room and second drum bled through cut clamps, in through the wall | 50 to 55 s | 90 to 100 | 90 to 100 |
| The same, in through the second drum | 53 to 57 s | 90 to 100 | 80 to 100 |

Going in through a wall is allowed. It is the patient way, and it costs time.

A safety rule with its own test: **no arc may reach a player who cannot see a coil**, because arcs in the rules pass through steel. That is why the coils stand in holes in the baffle, seen from both sides.

Quiet Thunder asks "is the power off?" with its breaker behind an ordinary door. This ship asks "what will the air do to me in there?"

## Engineering
Metres. x is to the right, y up, z towards the engine. Drum middles are at y 0. Half sizes are given as (x, y, z).

| Piece | Where | How it is held |
|---|---|---|
| Keel beam, 3 lengths | x 0, y -3.75, half (.3, .35), joints at z -4.4 and 4.6, from -15.5 to 12.9 | Welded end to end. The middle one is the yard's anchor |
| Side girders, 2 a side | x 3.9 and -3.9, same height, half (.2, .35), z -12.4 to 12.9, joint at 0.2 | Cross beams |
| Cross beams, 4 | Under them, y -4.29, half (4.15, .18, .2), z -12.1, -3.3, 5.7, 11.9 | Keel and both girders |
| Drum chocks, 3 a berth | On keel and girders, top at y -3.0 | One clamp down, one up |
| Drum straps, 2 a drum, each in two halves | Over the drum at x 3.8 and -3.8, 7 cm thick, latched on top | Girder and latch. Under load: each half springs away from the drum, forward or aft |
| Drums | Flat to flat 6.0. Middles at z -9.1 and 2.3. Rings at x 1.4 and 4.45 each side, dished ends out to 5.25 | Chocks, straps, necks |
| Baffles | z of the drum middle, 8 cm thick. In drum 1 from the left end to x 2.7, in drum 2 from end to end, a hole round each heater | The two inner rings |
| Cab | Half (2.3, 2.0), middle y -.55, z -16.8 to -12.5 | Two stands, neck |
| Pump room | Half (2.7, 2.0), middle y -.55, z -5.5 to -1.1 | Two stands, two necks |
| Necks, 3 | Square collars between a wall and a drum's hatch plate | A collar at each end |
| Water pipes, 3 | Berth to pump room, under the drums. The third ends in a cap, with a branch to the boiler | Collars |
| Thrust frame | z 12.6, standing on top of keel and girders | Keel and girders |
| Boiler, engine, bell | z 12.9 to 19, y -1.0, r 1.45 | Thrust frame, end to end |

Berth 3 runs from z 5.6 to 11.6, clear of drum 2 and of the thrust frame.

**A drum.** The middle bay has single plates, with a hatch plate on the front and on the back of drum 1, and on the front only of drum 2. The outer bays have thick plates bent once, each covering two flats, so there are fewer and heavier pieces. Each end is one dished piece on four welds. Every shell weld is a seal.

**Taking a drum apart in big pieces.** Four welds on an inner ring free a whole outer third: ring, four bent plates and the dished end, 4 m long and 6 m across, all for the Press. It fits the bay. Five or six cuts free one, against 14 or more piece by piece. The ice and the arm rests stand on the middle bay so they are not in the way.

**Thrust.** The engine pushes at y -1.0: below the drums, above the frame, near the middle of the empty ship's mass.

**Air.** Drum 1 holds about 290 m3, the cab 70, the pump room 90. An open door is 1.8 m2.

**Power.** Two circuits. The first: battery banks and breaker in the pump room, one cable through the hatch plate into drum 1, two coils at x 2.1 and -2.1 on the drum's axis. The second is all in drum 2: battery, breaker and wire on the far side of the baffle, one coil at x -2.1. Each coil reaches 3.3 m: almost the whole inside, and nobody outside the shell, in the cab or in the pump room.

## Order of work
1. Cab: open the door, let it empty, go in, shut the door.
2. Open the drum hatch from beside it. Wait for the wind and for an arc to end. Round the baffle, far hatch, through.
3. First breaker. Drum 1's coils drain in 14 s. Three valves.
4. Second breaker, behind drum 2's closed baffle. Vent, go round to the stern, take off the plate marked BREAKER BEHIND and press it from outside, clear of the arcs. When to do it is the player's choice; until then the ice sits beside a live coil.
5. Straps, standing clear. Coils, wires, ice, arms.
6. Outer thirds of the drums whole, five or six cuts each, then the middles.
7. Vent the boiler before touching it. Boiler and engine, pump room, cab, then the frame.

## Bays
Press: plates, rings, ends, girders. Workshop: engine, boiler, pumps, coils, wires, doors, valves, arms. Vault: ice, water meters, cab glass.

## Work orders
Heater coils, all the ice, lose nothing with 75% salvage.

## Name search
Searched on 2026-12-27 with a web search engine. Steam's own site search could not be reached from the build machine, so Steam was checked through indexed pages only.

| Searched | Found |
|---|---|
| "Ordinary Rain" with game, Steam, itch.io, spaceship, tabletop, board game, band, novel; and on store.steampowered.com pages alone | No exact match shown |
| "Far Stations Water Board", "Forty Stations Water Board" | No exact match shown. Many real bodies are called water board, so the first two words carry the name |
| "Cold Cistern", "Slow Cistern", "Standing Cistern" | No exact match shown. Dropped: a cistern is also a toilet tank |
| Water hauler ships in games | The Artesian (itch.io) moves water between planets. Name and design not used here |

No match found is not proof that a name is unused.

## Shared lines touched
- `src/ships/mod.rs`: one entry added to `mod`, `PAR`, `SHIPS`, `JOBS`, `LOADED` and `build`. `Room` has a new `chop`, zero for every other ship, so a round drum's room does not stick out through its sloping sides.
- `src/sim.rs`: `OPENS`, and three arrays one longer. Two fixed "4"s now follow the number of ships.
- `src/systems.rs`: a loaded part that states a direction springs that way. No other ship states one. A nearly empty room is rounded to zero only when it is not filling: the old rule destroyed air flowing into a very large room. A door cut loose bursts on the difference between its two rooms, not on the higher one. This changes doors on every ship.
- `src/sim.rs`: a message when a part sent to the wrong bay ends a work order. Every ship.
- `src/sim.rs`: a crack when a weld on ice is cut. Only this ship has ice.
- `src/systems.rs`: the "drained" message and chime come per room. One circuit sounds as before.
- `src/lib.rs`, `web/src/fx.js`: each live coil carries its room. Arcs jump only to coils in the same room and light only that room.
- `web/src/ui.js`: the drain percentage shows while another circuit is still live.
- `web/src/audio.js`, `web/src/main.js`: coil hum follows the coil; no engine room noise in the drums.
- `web/src/geo.js`, `web/src/shaders.js`: materials ICE and FROST. No stencil bridge through a single character.
- `src/systems.rs`, `src/lib.rs`: any clamp on a one-piece tank shows its pressure; switching off one of two supplies says the other is live. Every ship.
- `web/src/ui.js`: coil warnings only show near a coil that is inside a room. Coils outside rooms warn as before.
- `web/src/models.js`: "MIND THE SILL" stands on a small plate, clear of the ribs. Every ship.
- `tools/scenes.js`: `T.pos` read a rotation as a place.
- `src/systems.rs`: the burst message names the fuller room and gives a door's difference as a difference. Every ship.
- `web/src/ui.js`: from outside, a room whose only valve is inside says "Vent it from inside first". Every ship.
- `web/style.css`, `web/src/main.js`: closer menu rows at the biggest UI size, so six ships fit.
- `examples/bench.rs`: it timed the first ship six times.
- `src/lib.rs` and `web/src/ui.js`: the pressure warning also shows on a door's bracket, and says so when a room's only valve is inside the ship.
- `src/lib.rs`: ship six is saved at the end of `lw-ext`, and only once it has been worked. `lw-save` is unchanged.
- `web/src`: one entry each in `main.js` and `parts.js`, a lining and two small model additions in `models.js`.

## Review log
### 1. Paper: idea, job, corporation, hazards
| Fault | What was done |
|---|---|
| Heater coils outside did not guard the valves: use range is 6 m, arcs reach 4.1 m | Valves moved inside, next to the breaker |
| A hatch from drum 2 to space let the player empty everything from outside | Hatch removed. Only the cab opens to space |
| The hazards formed a key chain, not a knot; a second breaker in the cab was free | One breaker, behind a drum that is live and full of air at the same time |
| 202 kPa could kill in one mistake and was no decision | 162 kPa: 64 suit at worst without armour |
| Arcs pass through steel | Coils placed so their reach stays in their own room, with a test |
| Two circuits, one set of signals | One circuit |
| Crew would swim through the cargo | A rubber sheet keeps one side of the drum dry |
| Pumps, air and loading arms did not agree | One path from drum to station |
| Heaters do not hold charge | Induction heaters with capacitors, which do |
| Repeats Quiet Thunder | See the last paragraph under the hazards |
| Two identical, empty drums | Drum 1 is a live crossing. Drum 2 is dark, cold and full of ice to bring out whole |
| No step up | Opens at 700, not 650 |
| "Silver doser", "swash plate" | Gone. "Baffle" |

Kept: a careful player can bleed a room by cutting single clamps from outside. The rules allow that on every ship, and here it costs time and does not touch the power.

### 2. Paper: engineering, silhouette, rooms, order of work
| Fault | What was done |
|---|---|
| The player can wait in the cab, so air and power never meet | Redesigned: pump room above drum pressure, baffle, far hatch out of reach from safety. Times worked out with the real formula |
| Going in through the pump room wall is about as quick | 202 kPa takes longer to bleed. To be timed in review 3 |
| After the first minute the rest is a grind | Whole outer thirds can go to the Press. Heaters, ice and arms must come off first |
| Drum 3 could not have fitted berth 3 | Thrust frame moved 0.7 m aft. Stays removed |
| Heater hangers, rubber sheet and boiler water missing | Heaters stand in the baffle. The sheet is the drum floor. A branch pipe feeds the boiler |
| Doors had no stated wall; far hatch 5.97 m away | Stated. Now 6.2 m |
| Silhouette reads only from the side | The shift starts far out to the side. Arms 6 m tall. Kept at eight flats, because a hatch needs a flat 2.4 m high |
| Thrust frame clashes with the frame | Stands on top of it |
| Room boxes: gaps in the hatches, corners through the drum | Rooms meet in the necks. `chop` cuts the corners |
| Straps spring along the drum | They now spring away from it, forward or aft |
| Drum 2 had a hatch at the back | Plain plate |
| Empty rooms | Baffle, rails, gauge |
| Dimensions missing or conflicting | Table completed |
| "Arcs reach every corner" | Now "nearly all" |

Rejected: rings directly under the straps. The strap would cover the end welds and bury them. The strap sits 0.5 m from the end ring instead.

### 3. First playable: clear, fair, cannot be cheated or get stuck
| Fault | What was done |
|---|---|
| Second drum is a free back door to the breaker | Pump room and second drum are one body of air, 430 m3. Their valves are inside. Bleeding it takes over 30 s |
| Through the pump room wall is free | The same change. Now 50 s against 20. The test demands twice the time or lost safety points |
| "Air left in the drum softens the blow" makes no real difference | True: about half a second. Claim and text dropped. The rule is now "shut the cab door", which costs 23 s and 28 suit if ignored |
| One shot on a hatch bracket cost 59 to 96 suit, with equal air on both sides and no warning | A door now feels the difference only. The bracket shows the pressure. New test |
| 202 kPa brings back the near-kill | 152 kPa at most. The worst burst is 61, from a full suit of 100 |
| The screen says "Vent it first" while the advice says keep the air | The advice is gone. Where the valve is inside, the screen says so |
| Nothing says where the pump room's valve is | "Its valve is inside too" |
| "Feed pipe" had the ember's description | Renamed "Boiler pipe" |
| Hatch note reads backwards and replaced Tin Orchard's cab door note | Both fixed |
| Start warning long, and silent about the rhythm | Shorter, names the 5 seconds and the door |
| Estimates in this paper do not hold | Replaced by measurements |

Rejected: a painted line where the arcs stop. The hatch mouth is safe for anyone who gets there, the coils are in plain sight, and one more marking would be clutter.

### 4. The whole shift: flow, dull parts, value, par
| Fault | What was done |
|---|---|
| Nothing can hurt after 50 s | Drum 2 has its own live heater, battery and breaker, and the boiler keeps its pressure until vented. How early they are dealt with is the player's choice |
| Drum 2 is drum 1 without the danger | Baffle open on the other side, own circuit, ice beside the live coil, no way out at the back |
| Whole thirds do not pay: 10 cuts each on drum 2 | Ice only on the middle bay, arm rests on the inner rings. Five or six cuts for every third |
| Right-hand thirds need hauling by hand | At level 4 both sides fly in alone. The test no longer helps them. With weak tethers they are slow: that is what the tether upgrade is for |
| Pump room side plate is tied to the breaker | The breaker stands on its own post on the deck |
| "Deliver the ice whole" promises a rule that does not exist | "Deliver all the ice" |
| One mistake loses a work order and nothing says so | New message, "Work order lost", with a test |
| Two live coils worth 52 each, meters an order for nothing | The meter order is now "Deliver the heater coils", 900. Ice 1,000 |
| Cab valve outside while the others are inside | On the suit locker. One rule: every room's valve is inside |
| `docs/DESIGN.md` does not list the ship | Rows added |

Rejected:
- Splitting plates works on less of this ship than on others, because bent plates and drum ends are one piece each. That is also why there are fewer near-identical welds. Middle plates, room plates, girders and keel still split.
- Leaving a third of drum 2 already stripped: the drum could not hold air.

For the owner: by the time this ship opens, a careful player can own every upgrade, so its pay has nothing left to buy. That needs a decision about prices, not a change to this ship.

After these changes eight shifts took 702 to 996 s, all 100% salvage. Par went from 1280 to 1405 s.

### 5. Pictures beside the existing ships, and sound
| Fault | What was done |
|---|---|
| Arcs fly through steel from one drum to the other, across the safe pump room and outside the hull | Arcs stay between coils in one room |
| The flash lights rooms through closed steel | Its light is boxed to the room, like the work lights |
| Ice looks like grey rock under loose glass sheets | New ice material: glossy and dark where sound, white where cracked. The glass shell is gone |
| Level gauge is a yellow pole | Glass tube, brass fittings, scale rings, guard rods |
| Water meters are blank boxes | Brass body, dial facing the room |
| Loading nozzles are floodlights and cut into the roof | Hose couplings with a red blanking plate, 9 cm clear of the roof |
| Boiler pipe runs through the berth 3 cap | Pipe moved outboard, a readable 3 on top of the cap |
| Boiler valve floats off the rounded end | Moved to the straight part of the tank |
| Engine room rumble in the empty drums, none in the pump room | The other way round |
| "Safe to cut" waits for both circuits | One message per drum, tested. The drain percentage and the warning on a coil now follow its own circuit too |
| Coil hum can slide from one drum to the other | Hum is tied to the part |
| Freeing ice sounds like plate | A glass crack is added |
| Drum numbers damaged by stencil bridges | No bridge in a single character |
| Drum floors are black holes | Paler rubber in drum 1 |
| Both drums look like the same room, no frost | Frost on drum 2's walls, floor, ends and baffle |

Nothing was rejected. One part does not apply: an ice block cannot be split, so it has no slicing sound. Nobody has listened to any of this.

### 6. Damage elsewhere: old saves, other ships, budgets, tests that cannot fail
| Fault | What was done |
|---|---|
| At the biggest UI size the sixth ship's row is hidden under the name band | Closer rows and a slightly smaller band at that size. Every ship's browser job now checks that every row can be clicked at all four sizes |
| Paper Heron no longer says "Vent it first" on its full rooms | It does again. Only from outside, and only where the one valve is inside, it says "Vent it from inside first" |
| The burst message gives a door's difference as the room's pressure, and can name the empty room | It names the fuller room. With air on both sides it says "more than the other side". Tested both ways round |
| `examples/bench.rs` times the first ship six times | It opens every ship and checks which one it has |
| No browser test notices broken picture code | New checks: arcs and their light stay in one room, ice colour, hatch pressure, live coil warning. The arc, ice and menu checks were seen to fail on a broken copy |
| Changing a par is not caught | A test compares `docs/DESIGN.md` with the game: par, fastest shift, opening score |
| Part names without a description are not caught | A test for every part of every ship |
| Straps, drum corners, ice welds and the ice crack are not tested | A test for each |
| Two old tests got weaker with a sixth ship | Limits raised in step |
| An older build erases ship six progress | True, and it cannot be fixed from here: old builds rewrite the whole string. Stated in `docs/DESIGN.md` |
| Three false lines here, three in `docs/DESIGN.md` | Corrected |
| Tin Orchard gets 70 extra crack sounds a shift | Only ice cracks, and without sparks |

Not changed: with every seam on the ship cut at once a step takes 8.9 ms, against 7.6 on Winter Assembly. The 4 ms budget is for normal play, where it is 0.12. The ship's worth is not pinned by a test: it is a number for the owner to change.

### 7. A cold look, as a first-time player and as the owner
| Fault | What was done |
|---|---|
| The boiler's clamps burst it for 60 suit with no warning | Every clamp on it shows its pressure. Tested: cut every seam that shows none and nothing bursts |
| The danger is over in the first tenth | Drum 2's baffle is closed. Its breaker is reached from the stern through the back plate, which means venting, leaving and choosing the right plate, with the ice beside a live coil until then |
| After the first breaker nothing says there is a second supply | "This supply is off. The second drum has its own, and it is still live." The display names the drum that is live |
| "WATER BOARD" reads as torture, and names real public bodies | "WATER" |
| "F.S.W.B." is a code nobody can read | "FAR STATIONS WATER" on the cab, "BOILER" on the boiler |
| The way round the baffle is hard to see | Yellow and black edge on the open end in drum 1, BREAKER BEHIND on the closed one |
| Coil warnings flash all over the ship | Only in the coil's room or beside it |
| The engine bell's note speaks of fuel | It is a "Steam bell" with its own note |
| The start warning is slightly wrong | Rewritten |
| "MIND THE SILL" is cut by ribs | On its own small plate |

Rejected:
- "It brings nothing new, one new system per ship is the rule." The brief for this ship was to use existing hazards only. The heading in `docs/DESIGN.md` now says so.
- "MAIN BREAKER is half hidden by a plug." True from some angles. The handle, the red lamp and the prompt name it, and the label's place is shared with two other ships.

Still true: a player who does all the safety work first has it done in about 80 s, and the rest is cutting. The second breaker makes that a choice, not a certainty. Quiet Thunder can also burst a room without a warning, if its keel is cut through first. That is older than this ship and was left alone.

After these changes eight shifts took 555 to 884 s, all 100% salvage, no suit lost to arcs. Par went from 1405 to 1110 s.

## Measured cost
1.65 M triangles a frame on High at 1080p, 39 draws, 58.8 MB of mesh (Winter Assembly: 2.06 M, 39, 67.8 MB). No detail was trimmed to get under the triangle limit.
