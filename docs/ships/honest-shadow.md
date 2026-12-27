# Honest Shadow

Weld inspector, small. File `src/ships/shadow.rs`. Base branch `claude/beautiful-rubin-hh42kg`. Status and the review log are at the end.

**One line:** a horseshoe arm that grips a hull and X-rays its welds, with a cobalt source on one end, a film plate on the other and a lead-lined strongbox for a crew of one behind it. The source is stuck out. The beam is still on.

## The job
A hull weld can look sound and be cracked inside. The inspector puts its open arm round the hull, shines a sealed source through the weld onto film, slides the arm along and takes the next picture. The insurer pays only for welds it has a picture of.

| It has to | So it has |
|---|---|
| Put the source on one side of a hull and film on the other, in line | A stiff C-shaped arm 11 m across, source pot on one end, film plate on the other, always facing |
| Move the shot round the hull without moving the ship | The arm is a rack that slides through a carriage of rollers. Degrees are painted on it, because each picture is filed by angle |
| Not spin the ship when the arm slides | A counter wheel on the roof, on the same axis as the arm, turns the other way |
| Hold still beside a hull and never blow exhaust on it | Four cold gas jets fed by nitrogen bottles. The one engine is behind and under everything, for travel only |
| Keep one person safe | Distance (the arm), a lead cabin, a window of lead glass, and slabs of lead only on the two sides that can see the source |
| Keep film from fogging | A dark film store behind the cabin, black inside, with a red lamp |

**Drive.** One engine on the keel below the film store. The heavy lead cabin sits above the keel, so the engine is tilted to push through the centre of mass. A test measures that.

## Shape
From above, a horseshoe with a box in its heel. The arm opens forward. It is parked slid 20 degrees to the right, so the source end reaches furthest from the cabin and the plate end is tucked back. That is the insurer's own rule: park the source as far away as the arm allows. It makes the ship lopsided from every side.

- Nothing else has an open claw. Quiet Thunder's ring is upright, closed and goes round a hull. This one lies flat, is open and has nothing inside it.
- The two ends differ: a fat ribbed pot with a black mouth, and a thin square plate.
- The cabin is square with cut corners, like a safe, not a round hull.

## Attesby Surety, the corporation
An insurer. It inspects before it pays, and it files everything. This shows only as:
- **Paint:** chalk white, one oxblood band, thin black ruled lines. Kept clean. The dirt is at the engine and on the pot.
- **Dates:** panels carry a stamped double ring with a date and PASSED. Bottles read DRAINED with a date.
- **Seals:** lead and wire seals on lockers, valves and film boxes.
- **Numbers:** arm sections read 0 to 200 degrees; slabs are numbered 1 OF 6, 2 OF 6.
- Lettering: ATTESBY SURETY, HONEST SHADOW, AS-114, KEEP OUT OF BEAM.

## Size and layout
Bow is -z, up is +y, metres. Mudlark is 11.7 long and 8.6 wide. This is about 15 long and 12 wide, but most of that is the arm: the hull itself is 6 by 3.4.

| Piece | Where |
|---|---|
| Arm | Centre (0, -0.35, -4.2), radius 5.0, box section 0.7 deep and 0.56 high, 10 sections |
| Source pot | On the left end, (-4.7, -0.35, -5.9). Mouth faces the plate |
| Film plate and beam stop | On the right end, (4.7, -0.35, -2.5). Beam stop is a lead slab behind the film |
| Carriage | z 1.2 to 1.6, holds the heel of the arm between two jaws of rollers |
| Cabin | z 1.6 to 4.6, 3.4 wide, 3.2 high, centre height 0.55 |
| Film store | z 4.6 to 6.9, 2.6 wide, 2.4 high, floor level with the cabin |
| Keel, engine | Keel below the cabin, engine z 5 to 7.4 and its bell to 9 |

## Rooms
| Room | At the start | Lining | What is in it |
|---|---|---|---|
| Cabin | 101 kPa | Lead sheet in pressed squares, painted pale green, with bare lead at the edges | Desk facing the window, **source winder**, seat, film reader, plan chest, bunk folded on the wall |
| Film store | Empty of air | Black felt over battens, one red lamp | Film boxes in racks both sides, drying cabinet, dose locker |

Ways in: a hatch in the cabin's right side, away from the source; an inner door; a loading hatch in the stern of the film store.

## The two hazards
**Radiation (the lead agent's rule).** The source sits in its pot with the mouth open. In front of the mouth is a beam that ends on the plate. Everywhere else round the pot is mild unless you stay close. What the ship asks of the rule: dose by time, by distance, and less behind solid parts.

**Air (original).** The cabin is full. Its blue valve is on the roof at the back.

### How they work on each other
1. **The air guards the winder.** The source is wound in by hand from the desk. The desk is in the full cabin. Vent, go in by the hatch, wind it in.
2. **A burst throws you into the beam.** The cabin's front plate and window face the open arm. Cut them full of air and you are thrown forward, across the beam.
3. **The lead is worth money, and it is what keeps you safe.** Take the slabs and the beam stop first, and there is less to hide behind.
4. **The plate ends the beam.** Take plate and stop off while the source is out, and the beam runs on across the yard to the mouth of the Workshop bay, where the engine has to go.
5. **A loose slab is a shield.** Grapple a lead slab, hold it in front of you and fly up the beam with it.

## Order of work
1. Look: the mouth of the pot, the plate it points at. Stay out of the line between them.
2. Vent the cabin from the roof.
3. In by the hatch. Wind the source in from the desk. The meter falls.
4. Cut the pot off from behind and send it to the Vault, whole.
5. Plate and stop, then the arm, from the ends to the heel.
6. Film boxes and cabin fittings through the hatches. Slabs, skins, frames. Engine. Keel last.

**Quicker and riskier:** leave the source out, come at the pot from behind, and take it first with the beam running. Saves the trip inside, costs dose if you dawdle, and a pot that turns while loose turns its beam with it.

Nothing can lock: the cabin can be bled through one cut weld, the winder can be reached through any hole, and the pot can be taken with the source out.

## Pay
Worth 6,500. Work orders: deliver the source pot; deliver the film boxes (4); lose nothing at 75%. Vault: pot, film boxes, lead glass, dose locker. Workshop: engine, jets, winder, counter wheel, carriage. Press: arm, lead, plates.

## Where the hazard comes from
- [IAEA, industrial radiography](https://www.iaea.org/sites/default/files/22/06/industrial-radiography.pdf): time, distance, shielding; the source not going back into its container is the classic accident.
- [IAEA module 4.1](https://iaea.org/sites/default/files/22/05/iaea_2021_4.1_industrial_radiography_rf.pdf): a sealed source in a shielded container, wound out and in by a hand crank on a long cable; collimators.
- [US rules, 10 CFR 34 subpart C](https://www.ecfr.gov/current/title-10/chapter-I/part-34/subpart-C): survey with a meter after every exposure.
- Arms like this one are used in hospitals, where the C slides through its own mount.

## Name search
Done 2026-12-27 by web search. No name is claimed to be free.

| Searched | Found |
|---|---|
| "Honest Shadow" with game, ship, Steam, tabletop, novel, album | No exact match. Near: Shadow Gambit, Undershadows |
| "Attesby Surety", "Attesby Mutual" | No match |
| "Sealwright", "Quillhaven" for the insurer | Sealwright is close to Sealright, a real packaging company. Both dropped |

## Shared lines touched
None yet.

## Lead's rule
No branch covers radiation yet (looked 2026-12-27).

## Review log
None yet.
