# Ordinary Rain

Ship index 5. Opens on a score of 700 on Winter Assembly. Status: **paper design, after review 2**.

## The job
A water carrier. It brings water to stations that have none, and it has run the same round for a century. Water travels in big steel drums that lie **across** the ship, like barrels on a wagon.

- **Why the drums lie across.** A crane can lift one drum out without touching the next. The short way of the drum also lies along the push of the engine, so less water sloshes fore and aft.
- **How the water gets out.** One path: drum, outlet under the drum, pump, loading arm, station. A rubber sheet across each drum keeps the water on the low side and air at 162 kPa on the high side. Now the drums are empty, the air has pressed the sheet flat against the floor. Without that air behind the water, a pump in space sucks vapour and stops.
- **Why the crew go through a drum.** The air side is always dry. It is the crew's way from the cab to the pump room.
- **Why there is a baffle.** Water that sloshes can turn a ship over. A steel wall across the middle of each drum stops it, open at one end only.
- **Why the pump room is kept at 202 kPa.** Higher than the drums, so a leaking hatch lets air out and never water in.
- **Why it has power.** Induction heaters stand in the baffle of drum 1 and keep the water from freezing. They have capacitors, which really do hold a lethal charge after the supply is off.
- **What is left aboard.** The heaters in drum 2 failed. The last of its water froze to the shell, and clean ice is worth carrying out whole.
- **What drives it.** Steam. A boiler takes a little of the cargo, boils it and blows it out of one fat nozzle. No fuel aboard, so no fuel hazard. The heat core was taken out before the ship came to the yard.

## The corporation
**Far Stations Water Board**, stencilled F.S.W.B. A public utility: plain, overbuilt, numbered.
- One colour, pale water green, on every part it could reach with a brush: plate, beam, bracket, engine. Only the things you must find are another colour: blue air valves, red breaker handles.
- Everything has a number. Drum 1, drum 2, berth 3. The numerals on the drum ends are 2 m tall.
- Built twice as heavy as it needs to be: deep girders, chocks, rings, lifting eyes.

## Shape
About 36 m long, 10.5 m wide. Front to back, along z:
1. **Cab**: a plain slab-sided box, flat windows, low on the frame. The only outside door is in its right side.
2. **Drum 1**: 6 m across, 10.5 m wide, lying across the ship. Eight flat sides, deep dished ends with a big **1**.
3. **Pump room**: a box between the drums. Two loading arms stand 6 m up from its roof, folded over the drums.
4. **Drum 2**: the same shell with a big **2**. A dead end: no hatch at the back.
5. **Berth 3**: empty. Bare chocks and a capped pipe where the third drum was lifted off.
6. **Boiler and one engine** on a thrust frame.
All of it stands on a flat frame: a keel beam, two side girders and cross beams.

The shift starts out to the front right, where the drum ends, the arms and the gap all show.

## Rooms
| Room | Air at the start | Lining | In it |
|---|---|---|---|
| Cab | 101 kPa | Painted board, two-tone | Desk, seat, lockers |
| First drum | 162 kPa | White enamel, rust runs, black rubber floor | The baffle with two live heater coils in it, ladder rails, level gauge |
| Pump room | 202 kPa | Bare green paint, pipes | Two pumps, battery banks, the one **breaker**, its own **air valve**, meters |
| Second drum | 162 kPa | The same under frost | Baffle, ice frozen to the shell, a burnt heater. No power |

Doors slide on the inner faces of the cab and the pump room, never on a drum. Valves for the cab and both drums are outside, on top. The pump room's valve is inside.

## How the two hazards affect each other
**The air in the drum is your cushion, and the power is why you need it.** The breaker is in the pump room. The way there is through the first drum, round the open end of the baffle, inside the reach of two live coils.
- Coils arc for 1.4 s in every 5 s, after a 1.2 s hum. The arcs reach nearly all of the drum. That leaves 3.6 s to get through.
- The far hatch is more than 6 m from anywhere safe, so it cannot be opened ahead. Behind it is 202 kPa. It blows at you, back towards the coils.
- The more air is left in the drum, the softer that blow. The blue valve for the drum is on top, in plain sight. Vent it first, as every other ship teaches, and the blow is at its worst.
- Leave the outside door open and the drum empties through the cab while you are in it. The wind drags you back all the way.

Worked out from the real push formula (`FLOW`, `DT`, 7 m/s top speed) on a clean line round the baffle:
| What the player did | Time to the pump room | Result |
|---|---|---|
| Shut the outside door, kept the air | 2.6 s, slower hand 3.2 s | Through in one quiet spell |
| Vented the drum first | 2.9 s, slower hand 3.6 s | No room for a mistake |
| Left the outside door open | 4.5 s | Arced every time |
| Opened the far hatch, went back, waited one round | About 9 s | Safe and slow |
| Bled the pump room through its clamps and went in through the wall | To be timed with the scripted player | Safe, no arcs |

With the best thrusters all of this is easier. That is what they are for.

A safety rule with its own test: **no arc may reach a player who cannot see a coil**, because arcs in the rules pass through steel. That is why the coils stand in holes in the baffle, seen from both sides.

Quiet Thunder asks "is the power off?" with its breaker behind an ordinary door. This ship asks "which way will the air throw me, and what is behind me when it does?"

After the breaker there is still air. The second drum has a valve on top, or its hatch can be opened to blow it through the pump room.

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
| Baffles | z of the drum middle, from the left end to x 2.7, 8 cm thick, a hole round each heater | The two inner rings |
| Cab | Half (2.3, 2.0), middle y -.55, z -16.8 to -12.5 | Two stands, neck |
| Pump room | Half (2.7, 2.0), middle y -.55, z -5.5 to -1.1 | Two stands, two necks |
| Necks, 3 | Square collars between a wall and a drum's hatch plate | A collar at each end |
| Water pipes, 3 | Berth to pump room, under the drums. The third ends in a cap, with a branch to the boiler | Collars |
| Thrust frame | z 12.6, standing on top of keel and girders | Keel and girders |
| Boiler, engine, bell | z 12.9 to 19, y -1.0, r 1.45 | Thrust frame, end to end |

Berth 3 runs from z 5.6 to 11.6, clear of drum 2 and of the thrust frame.

**A drum.** The middle bay has single plates, with a hatch plate on the front and on the back of drum 1, and on the front only of drum 2. The outer bays have thick plates bent once, each covering two flats, so there are fewer and heavier pieces. Each end is one dished piece on four welds. Every shell weld is a seal.

**Taking a drum apart in big pieces.** Four welds on an inner ring free a whole outer third: ring, four bent plates and the dished end, 4 m long and 6 m across, all for the Press. It fits the bay. But a heater, a block of ice or an arm rest still fixed to it makes it a mixed load, so those must come off first. That is the skill the second half of the shift rewards.

**Thrust.** The engine pushes at y -1.0: below the drums, above the frame, near the middle of the empty ship's mass.

**Air.** Drum 1 holds about 290 m3, the cab 70, the pump room 90. An open door is 1.8 m2.

**Power.** Battery banks, breaker, one cable through the hatch plate into drum 1, two branches, two coils at x 2.1 and -2.1 on the drum's axis. Each reaches 3.3 m: almost the whole inside, and nobody outside the shell, in the cab or in the pump room.

## Order of work
1. Cab: open the door, let it empty, go in, shut the door.
2. Open the drum hatch from beside it. Wait for the wind and for an arc to end. Round the baffle, far hatch, through.
3. Breaker. Valve. Coils drain in 14 s.
4. Straps, standing clear. Coils, wires, ice, arms.
5. Outer thirds of the drums whole, then the middles.
6. Pump room, cab, boiler and engine, then the frame.

## Bays
Press: plates, rings, ends, girders. Workshop: engine, boiler, pumps, coils, wires, doors, valves, arms. Vault: ice, water meters, cab glass.

## Work orders
Ice blocks, water meters, lose nothing with 75% salvage.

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
- `src/systems.rs`: a loaded part that states a direction springs that way. No other ship states one.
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
