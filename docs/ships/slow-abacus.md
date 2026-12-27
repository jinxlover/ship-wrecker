# Slow Abacus

A container hauler, about Quiet Thunder's size. New hazard: strong magnets. Original hazard: power. Nothing else on board can hurt you: no air, fuel, loaded steel or ember.

State: paper design. Nothing is built yet.

## The job
Boxes of freight go from a hub to stations that have no crane. A box is floated up to an empty place, a guide magnet pulls it into line, and a clamp magnet and two pins hold it. At the other end one place is let go and the rest stay. So every place has its own clamp.

## What drives it, and the shape that follows
- **The engines are in front and pull.** They sit on a wide yoke at the bow and fire backwards past the load, turned 8 degrees outward so the exhaust misses it. A frame that is pulled straight can be lighter than one that is pushed and can buckle. The owner pays for steel once and for fuel every trip.
- **The crew are at the tail**, as far from the engines as the ship allows, with the whole load between.
- **Side view:** a hammer. Wide head, long shaft with boxes hung on it in steps, one narrow two-storey block at the end.
- **Unlike the five:** none pulls from the front, none is loaded unevenly, none has its crew behind the cargo. Tin Orchard is also a frame with things on it, but its cab leads, its engines push, and its frame is an open triangle with glasshouses slung below. Here the frame is two flat beams, one above the other, and the boxes sit tight against them on both sides, so what shows is boxes and gaps.

Metres. Bow is -z, stern +z, x is across, y up. The standard box is 2.8 x 2.8 x 5.4.

| Piece | z from, to | Size |
|---|---|---|
| Drive tanks, two, empty | -13.6 to -10.6 | radius 1.05, at x +-1.7 |
| Yoke arms, two | -10.5 to -9.0 | tapered, 1.5 deep at the middle, 0.8 at the tip, 0.8 high, out to x +-6 |
| Pull plate | -9.1 to -9.0 | 2.6 wide, 4.7 high. Joins yoke to both beams |
| Engines, two | -11.2 to -7.6 | radius 0.8, at x +-6.9, turned 8 degrees out. Bells to -5.8 |
| Blast plates, two | -9.2 to -5.2 | at x +-4.6, 3.2 high |
| Radiators, two | -10.9 to -9.2 | upright fins above and below the pull plate |
| Top beam (y 2.1) and keel beam (y -2.1) | -9.0 to 10.1 | flat box girders, 2.3 wide, 0.4 deep, three lengths each |
| Stations A, B, C | centres -5.6, 0.6, 6.8 | see below |
| Crew box (y 0.15 to 2.95) over power box | 10.2 to 15.6 | standard boxes, pinned to each other |

### One station
| Part | Count | Where | Held by |
|---|---|---|---|
| Clamp frame | 1 | a steel portal between the beams, inner width 1.24, with a rail along each side at y 0 | one bracket to each beam |
| Box arm | 4 | out from the rails at y 0, 1.8 either side of centre, to x 4.0. In the 0.3 gap between upper and lower boxes | one bracket to the rail |
| Clamp magnet | 4 | on the outer face of the portal, one behind each box | one bracket to the portal |
| Box pin | 2 a box | between box and arm, near the outer end | is the seam |
| Guide post and guide magnet | 1 + 1 | on the top beam, magnet at y 3.65, 0.5 clear of the box tops | bracket, bracket |
| Battery | 1 | on the keel beam, 1.9 aft of centre. It fills the walk | bracket |
| Breaker | 1 | on the bow face of the battery | plug |
| Cable run | 2 | from the breaker to the two clamps on one side | three plugs, one bracket |

- **The walk** is the space between the beams, inside the frames: 1.24 wide, 3.6 high. The two flat beams are its roof and floor, the boxes are its walls. It ends at the pull plate in front and at the crew box door behind.
- **Loads in flight:** engines pull the yoke, the yoke pulls the pull plate, the plate pulls both beams, and each frame hangs from both beams. The upper box sits on its arms, the lower one hangs under them, and the clamp stops both from swinging.
- **Places filled:** A all four. B three, open at upper right. C two, open at upper left and lower right.
- **Why the breaker of A cannot be reached first:** its walk is closed by the pull plate, the beams, four boxes and the battery of A itself, whose breaker faces the bow. The gaps between box ends are 0.8 wide and look at the walk square on, not along it.

About 130 parts and 210 seams (Quiet Thunder: 131 and 207).

## The corporation: Corrow Unit Freight
A freight giant. What a player sees of it:
- **One box size for everything.** The crew live in a freight box with windows cut in it. The machine room is another. Same corners, same number plate in the same place.
- **One station, built three times.** Same frame, arms, clamps, guide magnet, battery, breaker and cable runs at the same pitch, plated STATION 1, 2, 3.
- **Every place is numbered.** The number is on the arm, so an empty place still reads 07.
- **Nothing spare.** Bare galvanised steel, no fairings. Boxes wear one plum primer, faded to pink-grey on the old ones.
- **Barcodes** on every box and arm, always at the same corner. CORROW once on each side, no emblem.

## Two hazards
**Clamp magnets, one per box place.** Fed by the station's own battery through its own breaker. They die with the supply. The pins hold the box when they do, so a failed supply drops nothing.

**Guide magnets, one on top of each station.** Permanent. No cable, no switch, nothing to open. They pull loose steel from the first minute to the moment they are in the Workshop. HSE describes permanent lifting magnets that hold with no supply ([HSE, magnetic lifting devices](https://www.hse.gov.uk/work-equipment-machinery/magnetic-lifting-devices.htm)).

**Power.** Three batteries, three breakers, no main switch. Each cable is live until its own breaker is open.

So the fields never all go out at the start. Two choices last the whole shift:
- Take the guide magnets off first, which costs about a minute and a tether each, or leave them on and work around them.
- Open station A's breaker early by the hard way, or late by the easy way.

### State of a station
| When | Clamps | Guide | Cables | Safe to do | Not safe |
|---|---|---|---|---|---|
| Start, breaker closed | on | on | live | cut a cold box's pins and pull it off | cut a cable; free steel inside the reach |
| Breaker open | off once drained | on | dead | cut pins, cables, clamps; send boxes away from the guide | leave steel loose near the guide |
| Guide in the Workshop | off | gone | dead | everything | |

A guide magnet still pulls while it is towed. Send it when the space around it is empty.

### What each station asks
| Station | Load | Its own problem |
|---|---|---|
| C, by the crew | steel box, cold box, two empty places | The first lesson. The breaker is in sight through an empty place. The guide sits between the two upper places, so the steel box has to leave sideways |
| B, middle | rack with three steel rolls, tank box, steel box, one empty place | The rolls are the densest steel on board. Three pieces to let go one at a time, right below the guide. Free all at once and they fly together |
| A, by the engines | two steel boxes, part box, cold box; full | The breaker faces the walk. Its own battery closes the walk behind it and the pull plate closes it in front. One box must come off while the clamps are live. Only the cold box can: it is aluminium with four steel grip plates, so the clamp holds it weakly. V shows which box that is |

Breakers face the walk because the crew serviced a station when it was empty.

### What I need from the magnet rule (the lead agent owns it)
| Need | Target |
|---|---|
| Steel flag on parts, shown in the V view | paint does not decide it |
| Pull falls with distance | on a steel box: 9000 in contact, 3000 at 1 m, 600 at 3 m, nothing past 5 m |
| A cold box is pulled less | about 2000 in contact |
| Tether pull, for comparison (`tug`) | 1000 with no upgrades, 5200 with all |
| Box weight | about 1300 |
| A stuck piece can be freed | open the breaker, or cut the magnet off |
| Harm | steel flying into the player costs suit and a named mishap, with a warning first |
| A magnet with no switch | the guide |

A tether at the level expected here beats a cold box on a live clamp and does not beat a steel box. That is the whole test at station A. If the rule comes with other numbers, the places change, not the rule.

If the clamps use the coil rule, live ones also hum and arc every 5 seconds. That is the reason to do station A's cold box from outside, at the full length of the cutter, and not from the walk.

## Loads
Nine, in five kinds. All are sent whole except the two that open.
| Load | Count | How it is held and what it is |
|---|---|---|
| Steel box | 4 | sealed, to the Vault |
| Cold box | 2 | aluminium and foam, steel grip plates, a cooling unit on one end that comes off for the Workshop |
| Tank box | 1 | a tank in an open steel frame, empty |
| Roll rack | 1 | open bed, two end frames, three steel rolls |
| Part box | 1 | built of plates. One end stands open. Small freight inside |

## Rooms
All were let down to vacuum by the last crew. The doors stand shut but hold nothing back.
| Room | Lining | In it |
|---|---|---|
| Bridge, upper box, aft end | grey felt over ribs | desk, seat, two side windows, one looking aft |
| Bunk room, upper box, forward end | same felt, orange webbing | two bunks one above the other, lockers, water tank, galley |
| Power box, lower | bare foil | gyro, air scrubber, spare clamps on a rack, cable drums |
| Part box, station A | corrugated wall, ply floor | crates of small freight, strapped |

## Order of work
1. Open C's breaker, then B's.
2. Decide on the guide magnets.
3. C: cold box, then the steel box, sideways.
4. B: rolls one at a time, rack, tank box, steel box.
5. A: tether the cold box, cut its pins, let the tether win. Open the breaker behind it. Then the rest, the part box from inside.
6. Crew box and power box.
7. Engines, blast plates, tanks, yoke.
8. Clamps, arms, frames, ridge beam. Keel beam last.

## Name search
Searched on 2026-12-27 with a web search engine, US results. "No match found" is all this shows.
| Searched | Found |
|---|---|
| "Slow Abacus" | the counting tool only |
| "Slow Abacus" tabletop RPG, starship, band, album, novel | no match |
| Abacus, spaceship, Steam, cargo ship | one unrelated 2D platform game called "Abacus" |
| "Iron Abacus", "Counted Geese" (not used) | no match |
| "Corrow" freight, shipping, logistics, container | no match |
| "Corrow" game, tabletop, Steam, corporation | no company or game in the results |
| "Tarewell" freight, game, brand (dropped, reads as a pun) | no match |

## Shared lines touched
None yet.

## Lead commit used
None yet.

## Review log

### Review 1 of 7: idea, job, corporation, hazards
| Fault | What changed |
|---|---|
| Three switches in a minute and the hazard is over | Permanent guide magnets with no switch; station A's breaker is closed in |
| The "powered clamps let go" version had no ending | Dropped. One behaviour, with a table of states |
| One magnet gripped two boxes, against the job | One clamp per place |
| A magnet cannot hold an aluminium box | Steel grip plates on the cold boxes, so they are held weakly |
| Station A solved itself | The cold box is still the key, but now it has to be pulled off a live clamp |
| No harm, warning or price | Added to what the rule must give |
| Quiet Thunder three times | Each station has its own problem |
| Nine equal boxes | Five kinds of load |
| No numbers | Targets for pull, tether and weight |
| Name read as a pun; HSE overstated; corporation hidden in claims | New name, reworded, visible signs listed |

Kept: rooms at vacuum. Air would be a third hazard, and this ship is allowed two.
