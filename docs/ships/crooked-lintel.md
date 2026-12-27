# Crooked Lintel, a station builder

Status: design on paper. Branch `claude/eloquent-faraday-8341mn`, from `claude/beautiful-rubin-hh42kg`.
Hazards: **strong magnets** (rule by the lead ship, Patient Harrow, branch `claude/wonderful-tesla-4in1ux`) with **live power**. No air, no fuel, no loaded beams, no ember.

## Job
Crooked Lintel builds stations. It carries the steel, cuts and welds it on board, and puts it together in the gap between its two arms. When a section is done, the ship backs away from it and starts the next.

**Menu text.** Kind: Station builder. Blurb: "Builds stations. The work hangs between its arms while the crew weld it." Warning: "Open the breaker and let the weld heads drain. Then close each magnet with a keeper before you free the steel."

## Corporation: Staddle and Cope, contractors
A builder that works for whoever pays. Nothing on the ship says so in words other than the name plate, but the habits show:
- **Repainted for every contract**, never stripped. Panels come from three jobs: faded blue-green (the current one), brick red and dull cream under it, showing where paint has gone. Contract numbers are stencilled one over another.
- **Heavy and dented.** Thick plate, doublers welded over damage, straight steel sections bought by the length.
- **Tool marks everywhere**: grinder tracks, stubs of lugs burned off, chalk lines and lengths, weld beads left as they were laid.
- Names are what the crew call things: Rack post, Weld head, Mess table.

## Why it is this shape
| Element | Why |
|---|---|
| Two long arms forward, 8 m apart | The work is built between them. Seen from above the ship is a fork. The gap has no floor or roof, so a finished section can leave any way |
| Portal crane across the arms | Two legs, one beam, on rails. It sets beams on top of the work. This is the lintel |
| Lifting magnets on the arms and the portal | They hold steel from both sides while it is welded. They hold with no power, so a power cut never drops the work |
| Weld heads beside the arm magnets | Induction coils on capacitors. They heat a joint until it runs |
| Fabrication hall where the arms meet | Plate and girders go in raw and come out of the front mouth straight into the gap |
| Crew block to starboard only, cab on top | It has to see down into the gap past the portal. The port roof is left clear for steel stock. It makes the ship lopsided |
| Girder racks on the outside of the arms | Long stock rides along the longest straight side of the ship |
| Three engines in a wide row at the stern | A half-built section moves the centre of mass from side to side. Engines far apart steer against it. Nothing blows forward on the work |

Outline: a fork with a goalpost standing on it and a tower on one shoulder. The other five are a tug, a winged courier, a truss with glasshouses, a tube in a ring and a tall liner.

## What is steel
Front of the ship: arms, portal, rack posts and mounts are aluminium, so the magnets leave them alone. Everything behind the front wall of the hall is steel, and so is all the stock. The V view says which each part is, as on Patient Harrow.

## Dimensions (metres, bow is -z, y up)
| What | x | y | z |
|---|---|---|---|
| Arm hulls, six-sided, 3 bays each | centre +-5.6, half width 1.5 | -1.75 to 1.75 | -19 to -1.2 |
| Gap between arms | -4.1 to 4.1 | open | -19 to -1.2 |
| Open bay in the inside of each arm, holding the magnet and weld heads | +-4.1 | -1.75 to 0.6 | -13 to -7 |
| Portal: legs, beam, two hung magnets | -7 to 7 | 1.8 to 8.0 | centre -15.5 |
| Fabrication hall, 2 bays, twelve-sided | -7.2 to 7.2 | -2.7 to 2.7 | -1 to 7 |
| Hall mouth | -2.9 to 2.9 | -1.9 to 1.9 | -1 |
| Aft hull: switch room, then machine room | -3.2 to 3.2 | -2.6 to 2.6 | 7 to 15 |
| Crew block: mess below | 2.1 to 6.7 | 2.7 to 5.2 | 1.3 to 6.8 |
| Control cab on it | 2.5 to 6.3 | 5.3 to 7.7 | -0.2 to 4.0 |
| Wing engines on thrust beams | centre +-5.4 | 0 | 9.5 to 18.6 |
| Centre engine | 0 | 0 | 15.2 to 22.2 |
| Keel | +-0.3 | -2.4 | -0.9 to 14.8 |

## Magnets
| Magnet | Where | Gripping |
|---|---|---|
| Port arm, starboard arm | face each other across the gap, z -10 | One **station node** between them, finished and never fitted. 6.2 m across. Nothing else holds it |
| Portal port, portal starboard | under the beam, facing down | One **crossbeam**, 8 m |
| Stock magnet | on a post on the port roof of the hall, facing down | The top plate of the **plate stack** |

Five keepers: two in racks under each arm, one on the stern quarter.

The new thing this ship asks for: **two magnets share one load.** Close one and the node is still held, and still hangs beside a live magnet. Close both and the most valuable part of the ship comes away in one piece with no cutting at all.

## Live power
Two battery banks and one breaker in the switch room feed four weld heads, two in each open bay, through cable runs along the hall roof and the arms. While power is on the heads arc every five seconds and reach about 3 m, which covers both arm magnets. After the breaker opens they hold charge for 14 s, by the rule of Quiet Thunder.

**How the two hazards meet.** The arm magnets cannot be closed safely while the weld heads are live. The heads and their cables are copper, so magnets do not pull them. The portal and stock magnets are out of reach of the arcs and can be done at any time.

## Rooms
| Room | Holds | Lining |
|---|---|---|
| Arm galleries, two | cable run, walkway, tool lockers | bare green primer, chalk marks |
| Fabrication hall | assembly jig, plate rolls, pillar drill, welding set, girder stock, hoist rail under the roof | steel wear plate and peg board |
| Switch room | batteries, breaker, spares | orange rubber sheet |
| Machine room | two gyros, generator, water | foil |
| Mess | table, seats, galley, bunks | painted board, two colours |
| Control cab | crane desk, seats, plan chest, survey level | cloth |

All are open to space: the tow crew let the air out.

## Order of work
1. In through the hall mouth or the port side to the switch room. Open the breaker. Work somewhere else for 14 s.
2. Bring keepers to the portal magnets, send the crossbeam.
3. Bring keepers to both arm magnets. Shove the node out of the gap and send it.
4. Weld heads, cables, portal, girders off the racks.
5. Arms, hall, crew block, engines, aft hull, keel.

Quick way: unlatch keepers from outside the arcs while the heads are still draining, and strip the stern, which no magnet reaches, between trips.

## Work orders
Deliver the station node. Deliver the five lifting magnets. Lose nothing, salvage 75%.

## Real practice
Seen as search extracts only.
- Permanent and electro-permanent lifting magnets hold through a power cut; electromagnets drop the load: [HSE, magnetic lifting devices](https://www.hse.gov.uk/work-equipment-machinery/magnetic-lifting-devices.htm).
- Capacitors count as energised after the supply is off, and have to be discharged: [OSHA 1910.333](https://www.osha.gov/laws-regs/regulations/standardnumber/1910/1910.333), [OSHA 1910.147](https://www.osha.gov/laws-regs/regulations/standardnumber/1910/1910.147).
- Plan the path of a hung load so nobody is under it: [OSHA 1926.753](https://www.osha.gov/laws-regs/regulations/standardnumber/1926/1926.753).
- Magnets, keepers and slams: see the sources in Patient Harrow's file.

## Name search
Searched 2026-12-27.
- `"Crooked Lintel"` with ship, spaceship, game, novel, and again with Steam, itch.io, BoardGameGeek, DriveThruRPG: no result used the name.
- `"Open Lintel"`, `"Second Lintel"`, `"Long Trestle"`, `"Plumb Trestle"`: no result used them. Not chosen.
- `"Staddle and Cope"` with company, builders, contractors, and `"Staddle Works"`, `"Staddle Construction"`: no company by that name. Real firms with *Cope* or *Siddle* in the name exist.
- This is what the searches showed, not proof that nobody uses them.

## Shared lines touched
None yet.

## Lead branch
Read at `2dad012` (paper only). Not merged yet.

## Reviews
