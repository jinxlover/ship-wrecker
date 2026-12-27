# Lean Almanac

Science cruiser. **Oskerry Institute**. Hazards: **radiation** (new, rule by the lead agent) and **power** (original: breaker, live runs, coils that hold charge). Large, about the size of Quiet Thunder. File: `src/ships/almanac.rs`. Status is at the bottom.

## Job
Tells how old dead moons are. It maps a moon's magnetism from above, lowers a drill, brings up rock cores, fires neutrons through them and counts what comes back. That count gives the age. Firing neutrons through rock makes the rock radioactive, so the ship carries hot rock home in lead casks. Buyers of the numbers: miners who want to know which moons are worth a claim.

## Who built it
The Oskerry Institute lives on grants. A grant pays for an instrument, never for a hull. So:
- The hull is three second-hand sections that never matched: an old eight-sided tank, a square cargo box and a short six-sided locker, in three faded paints, bolted in a row on one new keel.
- Between any two things there is an **adapter ring** or an **adapter plate**, because nothing was made to fit anything else.
- The instruments are chalk white with one plum band and a stock number. They are the only clean, straight, expensive things aboard, and they carry most of the pay.
- Lettering is stock-keeping: `OI 0371`, `RETURN TO STORES`, `CAL DUE`, `GRANT 114`, `ON LOAN`. Nothing is named after anybody.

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
| Converter with six cooling fins, open aft | z 12.6 to 15 |
| Heat source, inside the converter | z 14.2 |
| Engines on pylons | x 3.9 each side, z 1.8 to 7.4 |
| King post | z -0.8, top at y 5.4 |
| Core drill | z -5.5, down to y -7 |

The shadow: from the source to the cold face of the shield is 2.15 m, half the shield is 1.35 m, so the shadow opens 0.63 m sideways per metre. The arm tips need 0.48. The hull needs 0.18. The engine bells need 0.74, so they stand in the light. They do not mind. The person cutting them does.

## Rooms
All three were pumped down by the yard before the shift: no air hazard here.
- **Counting room.** White panels, the best room aboard. Window in the bow. A mass spectrometer (two bending magnets with a flight tube between them), a microscope, two desks, and the **lead castle**: a lead cover on a bench with one bare hot core left under it, on the counter.
- **Living box.** Old quilted cloth and plywood. Bunks, a table, a locker, notebook cases, and the water tank stood against the aft wall, because water stops radiation and the store is next door.
- **Core store.** Lead sheet walls. Three floor-standing casks with hot cores sealed inside, and trays of cold cores.

## The hazards together
The heat source makes the ship's power, so the two hazards are one machine.

1. **Power.** The converter cannot be switched off. The breaker box is on the cold side of the shield; its bus duct goes round the edge to the hot side, as pipes do on real shadow shields. Until it is open the bending magnets in the counting room and the coils on the engines arc every few seconds, and after that they need 14 s to drain. So the breaker comes first, and the way to it is down the stem, in a shadow that gets narrower as you near the shield.
2. **The heat source.** Strong, bare at its aft end, held in the converter by three latches that can only be seen from aft or from the side: in the light. Ways to do it: work from 12 m out and be quick; bring a **hand shield** (a loose lead plate clipped to the stem, meant for this) and park it in front of you; free the latches a few seconds at a time from the edge of the shield. Then tether it to the Vault, which is straight aft, so it leaves away from the ship.
3. **The lead castle.** It is a cover with no floor. Lift it and the core is bare in a small room, on the counter. Think of the way out first: take the bow window off, uncover the core from outside, pull it straight out forward.
4. **The casks.** Sealed. Cut the floor clamps and send the whole cask to the Vault. Cutting a lid off gains nothing and lights up the store.
5. **The shield.** Lead is worth money and it is tempting. Cut a slab while the source is still there and there is a lit hole down the length of the ship.

Everything else is ordinary salvage once 1 to 4 are done, or done in the shade before that.

**Not a copy of Honest Shadow.** There the source is wound home inside the ship and the ship ends dark. Here nothing can be made dark: every source has to be carried past you and out.

## Real practice
- Power sources on one boom, magnetometer on another, on the opposite side: Voyager. [NASA instruments page](https://science.nasa.gov/mission/voyager/spacecraft), [1977 design paper](https://ntrs.nasa.gov/citations/19790013187)
- Small shield near the source plus a boom: [SP-100 reference design](https://www.osti.gov/servlets/purl/10184673). Pipes bent round the shield edge: [Prometheus shielding study](https://www.osti.gov/servlets/purl/883444)
- Firing neutrons at rock and counting: [USGS neutron activation](https://www.usgs.gov/usgs-triga-reactor/neutron-activation-analysis)
- A counting castle is the ordinary name for a lead box round a detector.

Read as search extracts, not in full.

## Names
Searched the web 27 December 2026: "Lean Almanac" with ship, spaceship, game, Steam, tabletop, book, company, brand, novel: no exact match came back, near names are books on lean management and the board games Almanac: The Dragon Road and The Crystal Peaks. "Threadbare Almanac" was the spare. "Oskerry Institute" and "Oskerry" with research, company, game: nothing. "Vellmoor Institute" was dropped, because a page for a Valdermoor Institute exists. A search does not prove a name is unused.

## Shared lines touched
None yet.

## Lead's rule
Lead branch: `claude/modest-mayer-a1j0zp` (Honest Shadow). On paper only when this was written.

## Review log
None yet.

## Status
Paper design done. Next: review 1.
