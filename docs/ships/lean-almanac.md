# Lean Almanac

Science cruiser. **Oskerry Institute**. Hazards: **radiation** (new, rule by the lead agent) and **power** (original: breaker, live runs, coils that hold charge). Large, about the size of Quiet Thunder. File: `src/ships/almanac.rs`. Status is at the bottom.

## Job
Tells how old dead moons are. It maps a moon's magnetism from above, lowers a drill, brings up rock cores, fires neutrons through them and counts what comes back. That count gives the age. Firing neutrons through rock makes the rock radioactive, so the ship carries hot rock home in lead casks. Buyers of the numbers: miners who want to know which moons are worth a claim.

## Who built it
The Oskerry Institute lives on grants. A grant pays for an instrument, never for a hull. So:
- The hull is three second-hand sections that never matched: an old eight-sided tank, a square cargo box and a short six-sided locker, in three faded paints, bolted in a row on one new keel.
- Between any two things there is an **adapter ring** or an **adapter plate**, because nothing was made to fit anything else.
- The instruments are chalk white with one plum band and a stock number. They are the only clean, straight, expensive things aboard, and they carry most of the pay.
- Lettering is stock-keeping and plain orders: `OI 0371`, `OI 0372`, `TEST BY 09`, `HOT SOURCE`, `STAY BEHIND THE LEAD`. The hull sections carry their old owners' numbers, painted out.

## Drive and shape
Seen from above it is a **Y**. Each leg ends in something that must be far from the other two.
- **Stem, aft:** the heat source that powers the ship, on a 7 m boom behind a small lead shield. The shield is close to the source, so a 2.7 m square throws a shadow big enough for the whole ship.
- **Two arms, forward:** 12 m out each way. The field probe on one tip would only hear the ship's own magnets if it sat on the hull. The ray counter on the other would only count the ship's own heat source.
- **The crotch:** people, in the three hull sections.
- **The drive:** two ion engines, a gentle push for months. Arms this long would snap under a hard one. The engines sit wide so their exhaust passes either side of the stem.
- **The king post:** a mast on the roof with three wire stays, one to each leg. That is the cheap way to stiffen long arms.
- **The drill** hangs under the bow section.

None of the other ships is a Y, has unequal hull sections, or is held up by wire.

Bow is -z. Metres.

| Part | Where |
|---|---|
| Counting room, 8 sides, radius 2.3 | z -8.6 to -3.6, centre y 0.4 |
| Adapter ring | z -3.6 to -3.2 |
| Living box, 4 sides, 4.4 wide, 3.6 high | z -3.2 to 1.6, centre y -0.1 |
| Adapter ring | z 1.6 to 2.0 |
| Core store, 6 sides, radius 1.9 | z 2.0 to 5.6, centre y 0 |
| Keel beam under all three | y -2.3, z -8 to 5.8 |
| Arms: inner truss, hinge, outer truss | (2.4, 0.5, -2.2) to (7.7, 1.0, -6.3) to (12, 1.3, -11.2), both sides |
| Tail boom, two trusses | z 5.8 to 12 |
| Shadow shield, four lead slabs on a frame, 2.7 by 2.7 by 0.3 | z 12.05 to 12.35 |
| Heat source housing, a six-sided tube with six cooling fins, open aft | z 12.6 to 15 |
| Heat source, inside the housing | z 14.2 |
| Engines on pylons | x 4.6 each side, z 2.2 to 8.6, bells last |
| King post | z -0.8, top at y 5.4 |
| Core drill | z -5.5, down to y -7 |

The shadow: from the source to the cold face of the shield is 2.15 m, half the shield is 1.35 m, so the shadow opens 0.63 m sideways per metre. The arm tips need 0.48 and the hull 0.26, so both are dark. The engine bells need 0.82 on their centres, so they stand in the light. They do not mind. The person cutting them does.

The player starts forward of the bow, off to one side, in the shadow. Menu warning: "A hot source on the tail. Stay behind its lead, open the breaker, then cut."

## Rooms
All three were pumped down by the yard before the shift: no air hazard here.
- **Counting room.** White panels, the best room aboard. Window in the bow. A rock tester (two bending magnets with a flight tube between them), a microscope, two desks, and the **counter**: a bench with one bare hot core clipped to it under a lead cover.
- **Living box.** Old quilted cloth and plywood. Bunks, a table, a locker, notebook cases, and the water tank stood against the aft wall, because water stops radiation and the store is next door.
- **Core store.** Lead sheet walls. The **neutron oven**, the machine that makes the rock hot: a thick block with a slot for one core. Three floor-standing lead casks with hot cores in them, and trays of cold cores.

## The hazards together
The heat source is the ship's power supply, so the two hazards are one machine: `Role::Source` is the source itself. Take it away and the ship is dead. Take it away while the breaker is closed and you are cutting its live plug, at arm's length, in its light.

1. **Power.** Until the breaker opens, the two bending magnets and the two engine coils arc every few seconds, and the plug on the source is live. Then the coils take 14 s to drain. The breaker box is on the cold side of the shield; its duct goes round the edge to the hot side, as pipes do on real shadow shields. The way there is down the stem, in a shadow that gets narrower as you near the shield.
2. **The heat source.** Strong. Held in its housing by two latches and the power plug, on three sides of the tube, each seen only through the gap between two fins. So no single spot sees all three, and none is in the shade. Ways to do it: from far out, slowly, moving round the ship; close and quick; or with the **hand shield**, a loose lead plate clipped to the stem, parked in front of you. Then it has to be towed to the Vault, straight aft. While it moves its light sweeps, and the shield stays behind: nothing on the ship is in the shade for those few seconds. Choose where to be before you send it.
3. **The counter.** The cover stands on the bench on two blocks with a hand's width of gap under it, so light already shows along the bench top. Written on it: `HOT CORE UNDER`. Lift the cover and the core is bare in a small room. Think of the way out first: take the bow window off, uncover the core from outside, cut its clip, pull it straight out forward.
4. **The casks.** Two are shut: cut the floor clamps and send them whole. The third has lost half its lid, and a beam stands up out of it across the store. Work from beside it, not over it. Loose, it turns, and the beam turns with it: tether it so the open end leaves pointing away.
5. **The shield.** Lead is worth money. Cut a slab while the source is there and there is a lit hole down the length of the ship.

### Dose, by distance
Target: the whole limit is spent after this long in the open. To be fitted to the lead's strength and limit.

| Distance | Heat source | Bare core |
|---|---|---|
| 1.5 m | 1 s | 20 s |
| 3 m | 4 s | 80 s |
| 6 m | 16 s | 5 min |
| 12 m | 64 s | |
| 14 m (cutter's reach) | 87 s | |
| 24 m (tether's reach) | 4 min | |
| Behind the lead, or the hand shield | over an hour | over an hour |

So the three cuts from 12 m, with the flying between them, cost about half the limit, which is two mishaps. The hand shield makes it nearly free, and costs about 20 s to fetch and place.

### Short cuts, and why they do not pay
- **Cut the whole stem off at the hull and send it.** The bay pays nothing for a source that comes in with other metal on it: a mishap, and everything on the stem is lost, about a sixth of the ship. The test suite must show it scores less than the proper way.
- **Send the bench with core and cover on it.** The same.
- **Open the lids of the good casks.** No gain, and the store is lit.
- **Skip the breaker.** The plug shocks you in the light, and the magnets keep arcing until the source has gone.

Everything else is ordinary salvage once this is done, or done in the shade before it.

**Not a copy of Honest Shadow.** There the source is wound home inside the ship by a machine, and the ship goes dark. Here nothing can be switched off or wound in. Every source leaves the ship by your hand, so the skill is moving a light: the way out, where you stand, and what is between. Quiet Thunder's breaker is one key press; here the wait for the coils is time to spend in the shade fetching the hand shield.

## Real practice
- Power sources on one boom, magnetometer on another, on the opposite side: Voyager. [NASA instruments page](https://science.nasa.gov/mission/voyager/spacecraft), [1977 design paper](https://ntrs.nasa.gov/citations/19790013187)
- Small shield near the source plus a boom: [SP-100 reference design](https://www.osti.gov/servlets/purl/10184673). Pipes bent round the shield edge: [Prometheus shielding study](https://www.osti.gov/servlets/purl/883444)
- Firing neutrons at rock and counting: [USGS neutron activation](https://www.usgs.gov/usgs-triga-reactor/neutron-activation-analysis)
- A lead box round a counter is ordinary laboratory kit, called a castle. The game calls it a lead cover.

Read as search extracts, not in full.

## Names
Searched the web 27 December 2026: "Lean Almanac" with ship, spaceship, game, Steam, tabletop, book, company, brand, novel: no exact match came back, near names are books on lean management and the board games Almanac: The Dragon Road and The Crystal Peaks. "Threadbare Almanac" was the spare. "Oskerry Institute" and "Oskerry" with research, company, game: nothing. "Vellmoor Institute" was dropped, because a page for a Valdermoor Institute exists. A search does not prove a name is unused.

## Shared lines touched
None yet.

## Lead's rule
Lead branch: `claude/modest-mayer-a1j0zp` (Honest Shadow). On paper only when this was written.

## Review log
**Review 1, the idea.** Ten faults, all taken in some form.
1. Cutting the whole stem off in the shade beat the hazard. The bay now pays nothing for a source with other metal on it, and a test must prove the cheat scores less.
2. Three shots from 12 m were nearly free. The latches now sit on three sides between the fins, and there is a dose table. Working from far out stays possible: distance is a real method.
3. It was not said what happens to the power when the source goes. The source is now the supply itself, and its plug is live until the breaker opens.
4. The lead cover hid its trap. It now stands on blocks with a lit gap and a label, and the core has a clip.
5. The engine bells were in the shade by the design's own numbers. Engines moved out to x 4.6.
6. The machine that makes the rock hot was missing. Added the neutron oven.
7. The casks were no hazard. One has now lost half its lid.
8. Too close to Honest Shadow. Moving a source by hand is now the skill, and the text says so.
9. No start position. It is forward, in the shade.
10. Labels read as a joke about a poor institute. Dropped `GRANT 114`, `ON LOAN`, `RETURN TO STORES`, `CAL DUE`. Plain names for converter, castle and spectrometer.

## Status
Review 1 done. Next: review 2.
