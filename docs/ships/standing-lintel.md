# Standing Lintel, a station builder

Status: design on paper. Branch `claude/eloquent-faraday-8341mn`, from `claude/beautiful-rubin-hh42kg`.
Hazards: **strong magnets** (rule by the lead ship, Patient Harrow, branch `claude/wonderful-tesla-4in1ux`) with **live power**. No air, no fuel, no loaded beams, no ember.

## Job
Standing Lintel builds stations. It carries the steel, cuts and welds it on board, and puts it together in the gap between its two arms. When a section is done, the ship backs away from it and starts the next.

**Menu text.** Kind: Station builder. Blurb: "Builds stations. The work hangs between its arms while the crew weld it." Warning: "Strong magnets pull loose steel. Close them with keepers. Open both breakers before you work beside the weld coils."

## Corporation: Staddle and Cope, contractors
A builder that works for whoever pays. The habits show:
- **Repainted for every contract**, never stripped. Panels come from three jobs: faded blue-green now, brick red and dull cream before, showing where paint has gone. Old contract numbers are struck through with a line of paint and a new one put beside them.
- **Heavy and dented.** Doublers welded over damage, straight sections bought by the length.
- **Tool marks everywhere**: grinder tracks, stubs of lugs burned off, chalk lines, weld beads left as laid.
- **Everything carries its length and lifting weight**, `5.8 M  0.9 T`, because everything aboard gets lifted sooner or later. No other owner does this.

## Why it is this shape
| Element | Why |
|---|---|
| Two arms forward, 8.2 m apart | The work is built between them. The gap has no floor and no roof, so a finished section can leave any way |
| The port arm is half as long again as the other | Long girders are fed along it and started at the far end. The short arm leaves the starboard side open to back a section out |
| Portal over the root of the arms | Takes beams from the hall mouth and sets them on top of the work. This is the lintel |
| Lifting magnets | They hold steel while it is welded. Permanent magnets, so a power cut never drops the work |
| Weld coils beside the arm magnets | Heat a joint until it runs. Fed by capacitors in the coil |
| Fabrication hall where the arms meet | Plate and girders go in raw and come out of the front mouth into the gap |
| Crew block to starboard only, cab on top | Has to see down into the gap. The port roof is kept clear for steel stock |
| Girder racks on the outside of the port arm | Long stock along the longest straight side of the ship |
| Three engines in a wide row at the stern | A half-built section moves the centre of mass sideways. Engines far apart steer against it. Nothing blows forward on the work |

Outline: a lopsided fork, one tine longer, an arch over its root, a tower on one shoulder, three engines abreast. Patient Harrow is a wide bar ahead of a low barge with one engine: the wide thing there runs across the bow, here the long things run fore and aft with an empty gap between them.

## What is steel
As on Patient Harrow: bare metal is steel, painted is not. Hull skins, arms and portal legs are painted aluminium. Ring frames, keel, decks, wear rails, rack posts, girders, stock, machinery beds and lockers are bare steel.
Within 8 m of the magnets that is: both arms' ring frames and walkways, the wear rails down both sides of the gap, the rack and its girders, the portal's crane rails and hoist, the front of the hall floor, the node and all stock. Each of these flies if it is cut free beside an open magnet.

## Dimensions (metres, bow is -z, y up)
| What | x | y | z |
|---|---|---|---|
| Port arm, six-sided, 3 bays | centre -5.6, half width 1.5 | -1.75 to 1.75 | -19 to -1.2 |
| Starboard arm, 2 bays | centre 5.6, half width 1.5 | the same | -13 to -1.2 |
| Gap | -4.1 to 4.1 | open | to -1.2 |
| Open bay in each arm: no roof, no inner side | | | -13 to -7 |
| Portal: legs on the arm roofs, beam, one hung magnet | -7 to 7 | 1.8 to 8.6 | -5.2 to -2.8 |
| Fabrication hall, 2 bays, twelve-sided | -7.2 to 7.2 | -2.7 to 2.7 | -1 to 7 |
| Hall mouth | -2.9 to 2.9 | -1.9 to 1.9 | -1 |
| Aft hull: switch room, then machine room | -3.2 to 3.2 | -2.6 to 2.6 | 7 to 15 |
| Battery house on the port roof, open doorway forward | -6.2 to -3.3 | 2.72 to 5.1 | 3.4 to 6.4 |
| Crew block: mess below | 2.1 to 6.7 | 2.72 to 5.2 | 2 to 7 |
| Control cab on it, overhanging forward | 2.5 to 6.3 | 5.3 to 7.7 | 0.4 to 4.4 |
| Wing engines on thrust beams | centre +-5.4 | 0 | 9.5 to 18.6 |
| Centre engine | 0 | 0 | 15.2 to 22.2 |
| Keel, yard clamps meet it at z 0 and about z 10 | +-0.3 | -2.4 | -0.9 to 14.8 |

## Four magnets, one problem each
All four grip their work on a **side shoe**, and their poles face the open, with a clear slot where the keeper goes. So a load does not block the keeper unless it says so here.

| Magnet | Poles | Holds | The problem |
|---|---|---|---|
| **Stock** (port roof, x -4.7, z 2.2) | up | A steel **shutter plate** across the doorway of the battery house | Behind the plate is the breaker for the port weld coils. Close the magnet, or slide the plate aside and let it stick to the magnet's other side, or cut into the house and take what the field does with the steel inside |
| **Port arm** (x -4.7, z -10) | up | One side of the **station node**, and loose splice plates on its end | Two live weld coils, 1.9 m either side, fed from the battery house |
| **Starboard arm** (x 4.7, z -10) | up | The other side of the node, and a **jig beam** lying across its poles | The beam blocks the keeper. Tether it, slide it off. Two weld coils fed from the switch room |
| **Portal** (x 0, z -4, y 7) | down | The **crossbeam**, 8 m, on its after side | Out of the arcs. Hangs over the hall mouth, so whatever is cut from the hall front goes up to it |

**The station node** is a finished six-way hub, 8.2 m across its stubs, never fitted. The two arm magnets are all that holds it. It is the most valuable part of the ship and comes away with no cutting. With one side closed it is still held by the other, and by then nothing on that side threatens it, so the first side is the place to put it down if something else needs doing.

**Spare**: five keepers for four magnets. Racks on the flanks of the aft hull, out of every reach.

## Live power
Two circuits that do not meet.
| Circuit | Supply and breaker | Feeds | Run |
|---|---|---|---|
| Port | Battery house, port roof | Two coils on the port arm | Outside, along the roof and the top of the arm |
| Starboard | Switch room, inside the aft hull | Two coils on the starboard arm | Inside, under the hall roof and through the arm |

By the rule of Quiet Thunder a live coil arcs for 1.4 s in every 5 and hurts anyone within about 3.5 m. Opening the breaker stops the arcs at once. The charge left in the coil takes 14 s to drain and matters only when a cut touches the coil or its plug.

**How the two hazards meet**
1. *Magnet, then power, then magnet.* The port breaker is behind steel that a magnet holds. The stock magnet has to be dealt with while the port arm is still live.
2. *The arcs guard the keeper slots.* The slots are 1.9 m from the coils. The node fills the gap in front, so a keeper comes in from above. Close in there is 3.6 s between arcs. From 5 m up it can be threaded in with no danger from the coils, with a longer reach to hold steady against the pull. Or open the breaker first. Three answers, and none is the only one.
3. *Coils are copper.* A coil or a cable cut near an open magnet does not fly, it slows and waits.

## Rooms
| Room | Holds | Lining |
|---|---|---|
| Port gallery, inside the arm | cable run, walkway, tool lockers | bare green primer, chalk marks |
| Starboard gallery | the same, shorter, with the cable | the same |
| Fabrication hall | assembly jig, plate rolls, pillar drill, welding set, girder stock, hoist rail under the roof | steel wear plate and peg board |
| Switch room | batteries, breaker, spares | orange rubber sheet |
| Machine room | two gyros, generator, water | foil |
| Battery house | one bank, one breaker | orange rubber sheet |
| Mess | table, seats, galley, bunks | painted board, two colours |
| Control cab | crane desk, seats, plan chest, survey level | cloth |

All are open to space: the tow crew let the air out.

## Order of work
No fixed order. Three that work:
- **Careful.** Switch room breaker on the way in. Keeper to the stock magnet, port breaker, keepers to both arms, send the node, portal, then the quiet hull.
- **Quick.** Leave the port circuit live. Thread the port keeper from above between arcs. Use the time on the stern.
- **Greedy.** Strip painted skins first, since no magnet touches them. This uncovers steel frames beside open magnets, so the easy part is soon gone.

## Work orders
Deliver the station node. Deliver the four weld coils. Lose nothing, salvage 75%.

## Shooting the magnets
Heat is the lead's way out: a mishap of 20 and 60% of the magnet's pay, each. Four of them take safety to 20 and lose about 200 of the 250 safety points. The scoring test will compare that shift with one that uses keepers.

## Why the crane cannot let go by itself
Working magnets of this kind are released with a pulse of current. The tow crew cut the release leads so that nothing could drop a load under tow. The cut leads are on the model, with one plain line in the V view.

## Real practice
Seen as search extracts only.
- Permanent and electro-permanent lifting magnets hold through a power cut; electromagnets drop the load; the second kind uses power to let go: [HSE, magnetic lifting devices](https://www.hse.gov.uk/work-equipment-machinery/magnetic-lifting-devices.htm).
- Capacitors count as energised after the supply is off, and have to be discharged: [OSHA 1910.333](https://www.osha.gov/laws-regs/regulations/standardnumber/1910/1910.333), [OSHA 1910.147](https://www.osha.gov/laws-regs/regulations/standardnumber/1910/1910.147).
- Plan the path of a hung load so nobody is under it: [OSHA 1926.753](https://www.osha.gov/laws-regs/regulations/standardnumber/1926/1926.753).
- Magnets, keepers and slams: see the sources in Patient Harrow's file.

## Name search
Searched 2026-12-27.
- `"Standing Lintel"` with spaceship, video game, Steam, tabletop: no result used the name.
- `"Crooked Lintel"` was the first choice and also turned up nothing. Dropped: on a builder's ship it reads as a joke.
- `"Open Lintel"`, `"Second Lintel"`, `"Long Lintel"`, `"Long Trestle"`, `"Plumb Trestle"`: no result used them. Not chosen.
- `"Staddle and Cope"` with company, builders, contractors, and `"Staddle Works"`, `"Staddle Construction"`: no company by that name. Real firms with *Cope* or *Siddle* in the name exist.
- This is what the searches showed, not proof that nobody uses them.

## Shared lines touched
None yet.

## Lead branch
Read at `dac7982` (paper, after its first review). Not merged yet.

## Reviews

### Review 1 of 7, the idea
Verdict: not good enough to build. Ten faults, worst first.

| Fault | What was done |
|---|---|
| 1. Arcs do not stop anyone closing an arm magnet from 6 m | Fixed in part. The node blocks the way in from the gap and the coils stand 1.9 m from the slots. Threading a keeper from 5 m above stays possible, now as a stated choice that costs control |
| 2. Draining the coils does nothing for the magnets, and the text said it did | Fixed. Warning, order of work and power section corrected |
| 3. One free switch removed the second hazard | Fixed. Two circuits. The port breaker is behind steel held by a magnet |
| 4. The two sides of the node were the same chore twice | Fixed. One side has loose plates, the other a beam across its poles |
| 5. Loads sat where the keepers go | Fixed. Loads are on side shoes, poles face the open |
| 6. The magnets threatened almost nothing | Fixed. Frames, walkways, wear rails, rack and rails in reach are steel |
| 7. A crane that cannot let go | Fixed. Release leads cut for the tow, shown on the model |
| 8. Shooting the magnets skips the puzzle | The lead's costs apply. A test will show the score |
| 9. Too close to Patient Harrow | Fixed. Unequal arms, portal moved aft to the hall, work orders changed |
| 10. Name read as a joke; Weld head; no labelling habit | Fixed. New name, Weld coil, lengths and weights on everything |

Rejected: racking the keepers inside the arcs. It would punish a new player before they had seen what an arc does.
