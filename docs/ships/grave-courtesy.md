# Grave Courtesy

Status: on paper, review 1 done. This file is kept current so another worker can pick it up. Branch `claude/upbeat-hypatia-7yskhp`, cut from `claude/beautiful-rubin-hh42kg` at `4a85e67`.

## The ship in one paragraph
A patrol frigate, sixty years old, sold for scrap with its guns taken out. Two narrow armoured hulls lie one above the other with an open slot between them. The guns stood in the slot on two drums, so each could turn to either side with a hull over it and under it. The drums are still there, empty, and daylight shows through them. Each hull has its own engine, its own control room and its own firing circuit, so one could be lost and the other would come home.

The player never fights or fires anything.

**Menu line:** "Stopped smugglers and lay alongside while they were searched. Two hulls, so one could be lost."
**Warning:** "Its guns are gone but six charges are not. Pull a key, check the pin, draw the charge, then free the tie."

## Why it is that shape
- **Job.** It stopped other ships, lay beside them, and sent a search party across. The party left through the slot, with a hull above and below for cover. A short gangway, a search lamp and rubber fenders on the right-hand edges are still there.
- **Two hulls.** The slot keeps a fire in one hull out of the other. Hatches face each other across it, so the crew of a holed hull can cross.
- **Sloped sides.** Each hull is a six-sided tube with a sharp edge at mid height. A sloping plate is thicker along the line of a hit. The bow comes to a thin armoured edge, and that end was kept towards trouble.
- **Drive.** One engine behind each hull, stacked on the centre line. Lose one and the nose tips, so four bow jets can hold it level.
- **Drums and ties.** The drums carry the push between the hulls. Two ties beside each drum, pulled up tight, hold the hulls down on it. If the shells in a drum caught fire, charges on the ties let go so the drum could be thrown out of the side.

### Silhouette against the others
Mudlark: one stubby tube, a cabin and a crane. Paper Heron: wings. Tin Orchard: a long truss with a glasshouse. Quiet Thunder: a tube through a ring. Winter Assembly: a boat hull with towers. This one: two stacked blades with daylight between them, held apart by two drums, and a long crossbar above and below.

## The corporation: Ollerby Ordnance
An arms maker. It shows in how things are built and marked.
- **Machined, not pressed.** The main signature: armour slabs with milled steps along every edge, bright bevels, and four big studs where two would do.
- **Armour is not cut.** The laser does not go through a slab. It comes off whole, by its studs. No other ship has a skin like that.
- **Serial plates.** Large brass plates on the main parts, big enough to read at 5 m, with a number and a stamp. Small parts carry a small one.
- **Everything doubled.** Two hulls, engines, hatches, sight bars, key boxes, seats at each desk, pumps in each engine room.
- **Paint.** Pale sage armour over a red-lead hull. The red shows in the gaps, and more of it with every slab that comes off.
- **Lettering.** Plain: `OLLERBY ORDNANCE`, `F-62`, `SLAB 07`, `PROVED`. White bands are kept for the two circuits and nothing else.

## Layout (metres, bow at -z, x to the right looking aft)
Each hull is a six-sided loft: half width 2.1, half height 1.65, flat top and floor 2.1 wide. Upper hull centre y = +2.75, lower y = -2.75. The slot is 2.2 m high.

| Station z | -9.6 | -7.0 | -2.4 | 2.4 | 6.2 |
|---|---|---|---|---|---|
| Half width, half height | 0.55, 0.8 | full | full | full | full |
| What stands there | stem plate | ring frame | bulkhead, door | bulkhead, door | stern plate |

| Hull | Fore, -9.5 to -2.5 | Middle, -2.3 to 2.3 | Aft, 2.5 to 6.1 |
|---|---|---|---|
| Upper | **Control room.** Duck-egg enamel, shuttered windows, two desks, two seats, key box A | **Crew cabin.** Brown quilted cloth. Two bunk stacks, lockers, table | **Upper engine room.** Bare foil, two pumps. A hole in the right side where the gun motors came out |
| Lower | **Chart room.** Dark green enamel. Chart table, racks, key box B. Its door is barred from the store side | **Shell store.** Wood from floor to roof, because wood does not spark. Empty racks both sides, an alley 1.3 m wide | **Lower engine room.** Bare foil, two pumps, tank. A hole in the left side |

No room holds air: the ship was opened up to get the guns out.

| Outside | Where |
|---|---|
| Gun drums | z = -4.7 and +4.3, radius 1.25. Two curved walls fore and aft, open to both sides, a gun ring at the top and the bottom |
| Ties | two beside each drum, one ahead and one behind, 0.75 m off the centre line on opposite sides, 2.0 m long |
| Hatches | in the slot at z = 0: floor of the crew cabin, roof of the shell store. They slide |
| Armour slabs | 0.24 thick, stood 0.16 off the hull. Each wraps over the sharp edge as one folded piece: three a side on each hull, less one, and four on the bow |
| The missing slab | left side of the shell store. The bare panel there is a **blow-off panel**, so a fire inside went out and not up |
| Roof slab | a flat, sprung slab 0.4 m above the crew cabin roof, over an **escape panel** |
| Sight bars | a 5 m bar with a glass eye at each end, over the upper hull and under the lower one |
| Engines | z = 6.4 to 10.2, radius 0.9, bells to 12.2 |
| Gangway, lamp, fenders | right side, in and beside the slot |
| Bow jets, radiators | cheeks of the bow; roof and belly over the engine rooms |

The yard holds the lower keel from below. A second yard arm comes up beside the hull and into the slot to hold the upper keel, so neither hull drifts when the drums are cut.

## Hazards
### 1. Charges still fitted (new; the rule belongs to Slate Cricket, branch `claude/friendly-thompson-c55xmb`)
The firing switches were on the gun desks and left with them. The keys are still in their boxes. Six charges are left, and each site asks something else:

| Charge | Circuit | What makes it different |
|---|---|---|
| Two ties at the fore drum | A | In the open. The first lesson: key, pin, draw, tie |
| Escape panel in the cabin roof | A | Under the sprung roof slab. The slab has to go first, by the studs at its ends, which are clear of the charge |
| Two ties at the aft drum | B | Charge at the low end, facing the other way, close to the lower hull |
| Blow-off panel | B | Fitted inside the shell store. The bare panel outside looks like the easy way in through the armour. A shot there cooks it. It has to be drawn in the alley and carried out past the racks |

- **Circuit A** has one white band, its key box in the control room, an easy walk. It makes the fore drum and the roof safe.
- **Circuit B** has two bands, its key box in the chart room, behind a bar with two latches. The way there is the alley, past a live charge, so watch where the beam lands.
- The circuits are apart, so work on A's side can start while B is still live. The pin on each charge shows which is which.

### 2. Loaded steel (original: Mudlark's)
The four ties and the roof slab are sprung. They jump outwards when the last seam goes.

**Where the two meet.** A tie carries its charge. Free the tie with the charge still on it and the tie takes the charge with it, sideways at speed, until it hits something. Cut the tie's near end and the shot lands beside the charge. The far end is clear of it, so a careful cutter can start there while the circuit is live.

No air, fuel, live power or ember.

## Order of work
1. Bow slabs, engines, sight bars and side slabs are nowhere near a charge. A crew can cut from the first second.
2. Hatch or engine room hole, cabin, control room: key A out.
3. Draw the fore ties' charges, free the ties from the end. Roof slab off, escape charge out.
4. Shell store, bar off, chart room: key B out. Draw the store charge and bring it out by the hatch.
5. Aft ties.
6. Drums out through the sides. Then hulls, rooms, keels.

Choices: upper hull first or lower; tow each charge at once or park it more than 3 m from the next; strip a slab in the way or reach round it.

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
| Round | Found | Done | Rejected |
|---|---|---|---|
| 1, idea | The A and B pairs changed nothing. Eight identical draws. Air was over in four presses. The hatches could set each other off. Nothing on the ship served boarding. Charges on everyday doors. Same pair of hazards as Folded Parish. 24 dull slabs. Drums with no job in the shift. Plates as clutter. Hard words | Circuits now cover different places. Six charges, four kinds of site. Air swapped for loaded steel. Charges moved to ties, an escape panel and a blow-off panel. Gangway, lamp, fenders, bow armour. 16 big slabs that come off whole. Ties make the drums the main job. Plain room names, menu line and warning written | Rename the ship: "grave" is meant as "serious", ships of this kind are named for manners, and nothing in the game plays on it. A way to fire charges on purpose: the player fires nothing on this ship |

## Sources
- [Queensland regulator](https://www.rshq.qld.gov.au/safety-notices/explosives/decommissioning-disposal-explosives-equipment) and [HSE](https://www.hse.gov.uk/explosives/disposal.htm): things left fitted do turn up at scrap yards.
- [OSHA 1926.906](https://www.osha.gov/laws-regs/regulations/standardnumber/1926/1926.906): a firing circuit is disconnected and shorted when not in use.
- [Naval handling manual](https://constructionloader.tpub.com/TM-55-607/TM-55-6070106.htm): steel magazines are lined with wood.
