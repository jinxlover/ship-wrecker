# Ordinary Rain

Ship index 5. Opens on a score of 700 on Winter Assembly. Status: **paper design, after review 1**.

## The job
A water carrier. It brings water to stations that have none, and it has run the same round for a century. Water travels in big steel drums that lie **across** the ship, like barrels on a wagon.

- **Why the drums lie across.** A crane can lift one drum out without touching the next. The short way of the drum also lies along the push of the engine, so less water sloshes fore and aft.
- **How the water gets out.** One path: drum, outlet under the drum, pump, loading arm, station. A rubber sheet across each drum keeps the water on the low side and air at 160 kPa on the high side. Without that air behind the water, a pump in space sucks vapour and stops.
- **Why the crew go through a drum.** The air side is always dry. It is the crew's way from the cab to the pump room.
- **Why it has power.** Induction heaters hang on the air side of drum 1 and keep the water from freezing. They have capacitors, which really do hold a lethal charge after the supply is off.
- **What is left aboard.** The heaters in drum 2 failed. The last of its water froze to the shell, and clean ice is worth carrying out whole.
- **What drives it.** Steam. A boiler takes a little of the cargo, boils it and blows it out of one fat nozzle. No fuel aboard, so no fuel hazard. The heat core was taken out before the ship came to the yard.

## The corporation
**Far Stations Water Board**, stencilled F.S.W.B. A public utility: plain, overbuilt, numbered.
- One colour, pale water green, on every part it could reach with a brush: plate, beam, bracket, engine. Only the things you must find are another colour: blue air valves, red breaker handles.
- Everything has a number. Drum 1, drum 2, berth 3. The numerals on the drum ends are 2 m tall.
- Built twice as heavy as it needs to be: deep girders, chocks, rings, lifting eyes.

## Shape
About 34 m long, 11 m wide. Front to back, along z:
1. **Cab**: a plain slab-sided box, flat windows, low on the frame. The only outside door is here.
2. **Drum 1**: 5.8 m across, 9 m wide, lying across the ship. Eight flat sides, dished ends with a big **1**.
3. **Pump room**: a box between the drums. Two loading arms stand folded on its roof.
4. **Drum 2**: the same shell with a big **2**. A dead end.
5. **Berth 3**: empty. Bare chocks and pipe ends where the third drum was lifted off.
6. **Boiler and one engine** on a thrust frame.
All of it stands on a flat frame: a keel beam, two side girders and cross beams.

Silhouette: a row of fat barrels seen end on, a missing one, upright arms. No other ship has drums across the hull, one engine or a gap.

## Rooms
| Room | Air at the start | Lining | In it |
|---|---|---|---|
| Cab | 101 kPa | Painted board, two-tone | Desk, seat, lockers |
| Drum 1 | 162 kPa | White enamel, water stained | Two live heater coils on the middle line, a clear aisle between them |
| Pump room | 101 kPa | Bare green paint, pipes | Two pumps, battery banks, the one **breaker**, the **air valves** for both drums, meters |
| Drum 2 | 162 kPa | White enamel under frost | Ice blocks frozen to the shell. No power |

Hatches: outside to cab, cab to drum 1, drum 1 to pump room, pump room to drum 2. No drum and no pump room opens to space.

## How the two hazards affect each other
**The air says wait. The power says go.** The breaker and the drum valves are both in the pump room, behind drum 1, and drum 1 is live and under pressure at once.
- Heater coils arc for 1.4 s in every 5 s, after a 1.2 s hum. Arcs reach every corner of drum 1, so nobody can float there and let the air settle.
- Opening a hatch between 162 and 101 kPa moves air, and air moves the player. Into the cab, it throws you back. Into the pump room, it carries you in.
- Leave the cab door open behind you and the whole drum empties through the cab, with you in the stream for several seconds.

What the player decides, and what each choice costs:
| Way | Cost |
|---|---|
| Shut the cab door, open the hatch from one side, cross in the quiet 3.6 s, open the pump room hatch right after an arc | Timing. Fastest |
| Leave the doors open and let it all blow out | About ten seconds of wind out of the cab, then the same live drum without air |
| Bleed the pump room from outside and go in through its wall | Slower, but no arcs |
| Bleed drum 1 from outside: cut single clamps, wait for zero, take an end off | Slower. The coils behind it are still live |
| Free a panel while the room is full | 20 safety and up to 64 suit |

One breaker, so "Power live", the hum and the drain figure mean one thing. One rule for fairness, checked by a test: **no arc may reach a player who cannot see the coil**, because arcs in the rules pass through steel.

Quiet Thunder asks "is the power off?" with its breaker behind an ordinary door. This ship asks "which way will the air throw me, and what is there when it does?"

## Engineering
Metres. x is to the right, y up, z towards the engine. The drum middles are at y = 0.

| Piece | Where | How it is held |
|---|---|---|
| Keel beam, 3 lengths | x 0, y -3.75, z -16 to 12, 0.6 x 0.7 | Welded end to end. The middle length is the yard's anchor |
| Side girders, 2 each side | x 3.9 and -3.9, same height, z -12 to 12 | Cross beams |
| Cross beams, 4 | Under keel and girders, z -11.9, -3.3, 5.7, 11.2 | Three clamps each: keel and both girders |
| Drum chocks, 3 to a berth | Between frame and drum, y -3.4 to -3.0 | One clamp down, one up |
| Drum straps, 2 to a drum, each in two halves | Over the drum at x 3.7 and -3.7, buckled on top | Girder and buckle. Under load: they spring when freed |
| Drum 1, drum 2 | Eight flats, 6 m across, z -8.9 and 2.3, x -5.2 to 5.2 | Chocks, straps, necks |
| Cab | 4.6 wide, 4 high, z -16.6 to -12.3, y -2.55 to 1.45 | Two stands on the keel, neck to drum 1 |
| Pump room | 5.4 wide, 4 high, z -5.6 to -1.0 | Two stands on the keel, a neck to each drum |
| Necks, 3, all the same | Short square collars around each hatch | Two welds to each side |
| Loading arms, 2 | Pump room roof, folded upright, to y 6 | Turntable base |
| Water pipes, 3 | From the bottom of each berth to the pump room belly. The third ends in a cap | Collars |
| Thrust frame | z 11.9 | Keel, both girders, two stays forward to the girders |
| Boiler, engine, bell | z 12.2 to 17.6, y -1.0 | Thrust frame |

**A drum.** Four ring frames at x -4.5, -1.4, 1.4, 4.5. The middle bay has single plates, with a hatch plate on the front and back. The outer bays have thick plates bent once, each covering two flats, so there are fewer and heavier pieces. Each end is one dished piece on four welds, with the number on it. Every shell weld is a seal, so cutting one lets air out.

**Thrust.** The engine pushes at y -1.0: below the drums, above the frame, near the middle of the empty ship's mass.

**Air.** Drum 1 holds about 280 m3, the cab 70, the pump room 90. An open door is 1.8 m2. So:
- Outside door open: the cab is empty in about two seconds.
- Outside door shut behind you, then the hatch: the blow lasts about a second and drum 1 settles near 128 kPa.
- Outside door left open, then the hatch: about ten seconds of wind, straight out of the cab.
- Then the pump room hatch: the wind goes your way, from 128 to 101 kPa.

**Power.** Battery banks, breaker, one cable through the hatch plate into drum 1, two branches, two heater coils at x -2.2 and 2.2 on the axis of the drum. Each reaches about 3.35 m. That covers the inside of the drum almost to the ends, and stops before anyone outside the shell, in the cab or in the pump room. The aisle between the hatches is clear of metal. There are no live coils in the pump room: a room that small cannot hold their reach, so it is the safe place you are trying to get to.

**The far hatch.** E works from 6 m. From the first hatchway the far hatch is about 5.8 m away, so a sharp player opens it before entering.

**Valves.** Blue valves for drum 1, drum 2 and the pump room are on the pump room wall. The cab's own valve is outside on its roof.

## Order of work, piece by piece
1. Cab: open the door, let it empty, go in, shut the door.
2. Drum 1: open the hatch from beside it, wait for the wind and the arc, cross, into the pump room.
3. Breaker. Valves. Coils drain in 14 s while the drums empty.
4. Straps first (stand aside), then the drum ends, which open both drums wide.
5. Coils and cables out of drum 1. Ice out of drum 2 through its open ends.
6. Shell plates, rings, necks, chocks.
7. Pump room, arms, cab, boiler and engine, then the frame.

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
None yet.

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

