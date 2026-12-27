# Grave Courtesy

Status: on paper. This file is kept current so another worker can pick it up. Branch `claude/upbeat-hypatia-7yskhp`, cut from `claude/beautiful-rubin-hh42kg` at `4a85e67`.

## The ship in one paragraph
A patrol frigate, sixty years old, sold for scrap with its guns taken out. Two narrow armoured hulls lie one above the other with an open slot between them. The guns used to stand in the slot on two drums, so each could turn to either side with armour over it and under it. The drums are still there, empty, and daylight shows through them. Each hull has its own engine, its own control room, its own air and its own firing circuit, so one could be lost and the other would come home.

The player never fights or fires anything.

## Why it is that shape
- **Job.** It stopped other ships and lay beside them while they were searched. It had to keep a thin, hard end towards them, turn quickly, and still work after one hit.
- **Two hulls.** The slot keeps a leak or a fire in one hull out of the other. The crew of a holed hull crosses the slot to the sound one.
- **Sloped sides.** Each hull is a six-sided tube with a sharp edge at mid height. A sloping plate is thicker along the line of a hit than an upright one.
- **Drive.** One engine behind each hull, stacked on the centre line. Lose one and the nose tips, so four bow jets can hold it level.
- **Drums.** They carried the guns, and they are what joins the hulls. That is why nobody took them.

### Silhouette against the others
Mudlark: one stubby tube, a cabin and a crane. Paper Heron: wings. Tin Orchard: a long truss with a glasshouse. Quiet Thunder: a tube through a ring. Winter Assembly: a boat hull with towers. This one: two stacked blades with daylight between them, held apart by two drums, and a crossbar (a rangefinder) above and below.

## The corporation: Ollerby Ordnance
An arms maker. It shows only in how things are built and marked.
- **Serial plates.** Every part, down to a seat, has a small brass plate with four screws, a number and an inspector's stamp. The numbers run on from part to part.
- **Machined, not pressed.** Bevelled edges, milled steps, bolts in fours where two would do.
- **Everything doubled.** Two hulls, two engines, two seats at each desk, two of every pump, two charges on every release.
- **Paint.** Pale sage grey hull under dark green-grey armour. A white band round both hulls. Red only on the edges of things that move. Brass plates and handles.
- **Lettering.** Plain and exact: `OLLERBY ORDNANCE`, `F-62`, `SLAB 07 OF 24`, `CIRCUIT A`, `PROVED`, `TORQUE AND WITNESS`.

## Layout (metres, bow at -z, x to the right looking aft)
Each hull is a six-sided loft: half width 2.1, half height 1.65, flat top and floor 2.1 wide. Upper hull centre y = +2.75, lower y = -2.75. The slot is 2.2 m high.

| Station z | -9.6 | -7.0 | -2.4 | 2.4 | 6.2 |
|---|---|---|---|---|---|
| Half width, half height | 0.55, 0.8 | full | full | full | full |
| What stands there | stem plate | ring frame | bulkhead, door | bulkhead, door | stern plate |

| Hull | Fore, -9.5 to -2.5 | Middle, -2.3 to 2.3 | Aft, 2.5 to 6.1 |
|---|---|---|---|
| Upper | **Conning room**, air. Duck-egg enamel panels, louvred windows, two desks, two seats, circuit A box | **Crew flat**, air. Brown quilted cloth. Two bunk stacks, lockers, table | **Upper engine room**, no air. Bare foil, two pumps, air scrubber |
| Lower | **Plotting room**, air. Dark green enamel. Chart table, instrument racks, circuit B box | **Magazine**, air. Wood from floor to roof, because wood does not spark. Empty racks both sides, an alley 1.3 m wide | **Lower engine room**, no air. Bare foil, two pumps, water tank |

| Outside | Where |
|---|---|
| Gun drums | z = -4.7 and +4.3, radius 1.25, open to both sides, a bearing ring inside each |
| Escape hatches | in the slot at z = 0: floor of the crew flat, roof of the magazine, face to face 2.2 m apart. They slide. This is the way in |
| Armour slabs | 0.24 thick, stood 0.16 off the hull on studs, on all four slopes of both hulls from -7.0 to 6.2: 24 slabs, with gaps at the frames so the welds show |
| Blow-off slabs | the two lower slabs beside the magazine |
| Rangefinders | a 5 m bar with a glass eye at each end, on a post, over the upper conning room and under the lower plotting room |
| Engines | z = 6.4 to 10.2, radius 0.9, bells to 12.2 |
| Bow jets | four, on the cheeks of the bow |
| Radiators | on the roof and the belly over the engine rooms |
| Air valves | four, all in the slot |

The yard holds the lower keel from below. A second yard arm comes up beside the hull and into the slot to hold the upper keel, so neither hull drifts when the drums are cut.

## Hazards
### 1. Charges still fitted (new; the rule belongs to Slate Cricket, branch `claude/friendly-thompson-c55xmb`)
A few things on a warship must come off in a hurry, so they are held by release charges:
- the two **escape hatches**, in case a bent frame jams them,
- the two **blow-off slabs** beside the magazine, so a fire inside goes out and not up.

Someone took the guns and left the charges.

The lead's rule as designed: a line is armed while the key is in its box; cutting an armed line sets it off; a shot within 1.3 m cooks a charge even with the key out; with the key out a charge can be drawn by hand; a drawn charge goes off if it knocks at more than 3 m/s, and sets off others within 3 m.

**What this ship asks that the lead's does not:**
- **Every release has a pair, one charge on circuit A and one on circuit B.** The two boxes are at the far ends of two different hulls. One key out leaves half of every pair live, and the live one is a hand's width from the one you are drawing. A has one white band and the letter A, B has two bands and the letter B. The pin shows which are live, and each cable can be followed to its box.
- **Nothing here can be fired on purpose.** The firing switches left with the guns, so there is no quick way. All eight are drawn and carried.
- **The charges sit on the skin of full rooms, and you go in between them.** The only way to the boxes is through the slot, past four live charges face to face.

### 2. Air (original: Paper Heron's)
Four rooms hold air. The valves are in the slot. The hazards meet at the hatches and the magazine: if a charge goes there with the room full, the room bursts too. Opening a hatch on a full room throws whoever is in the slot at the opposite charges.

No loaded beams, fuel, live power or ember.

## Order of work
1. Into the slot. Four blue valves.
2. Up through the crew flat to the conning room: key A out.
3. Down through the magazine to the plotting room: key B out.
4. Draw the eight charges, carry them clear, send them to the Vault.
5. Strip the armour, open the hulls, clear the rooms.
6. Bearing rings out of the drums. Engines and rangefinders off.
7. Drums, then keels.

The choices: bow, stern, engines and most slabs are far from any charge, so they can be cut while the rooms vent. A player who draws only the four hatch charges can clear the crew flat before touching the magazine side.

## Names searched
Web search, 27 December 2026. No result is a promise that a name is unused.
- **Grave Courtesy**: with game, starship, ship, tabletop, Steam; then with novel, boat, warship, three large space games, itch.io. No title found.
- **Ollerby**: with ordnance, arms, engineering, gunmaker, game faction. No company or faction found. It is a rare surname.
- Passed over: Iron Courtesy (no match found, but sister branches have an Iron Laundry and a Borrowed Iron), Empty Scabbard (no crew would name a working ship that), Second Warning (reads as an alert in the menu). Companies: Marrable (one letter from a real arms firm), Tarrow (one letter from a real shipbuilder), Halvane (no match found).

## Lead agent
Slate Cricket, `claude/friendly-thompson-c55xmb`. On paper when last looked at. Nothing merged yet.

## Shared lines touched
None yet.

## Review log
None yet.

## Sources
- [Queensland regulator](https://www.rshq.qld.gov.au/safety-notices/explosives/decommissioning-disposal-explosives-equipment) and [HSE](https://www.hse.gov.uk/explosives/disposal.htm): things left fitted do turn up at scrap yards.
- [OSHA 1926.906](https://www.osha.gov/laws-regs/regulations/standardnumber/1926/1926.906): a firing circuit is disconnected and shorted when not in use.
- [Naval handling manual](https://constructionloader.tpub.com/TM-55-607/TM-55-6070106.htm): steel magazines are lined with wood.
