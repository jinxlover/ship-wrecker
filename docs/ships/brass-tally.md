# Brass Tally

Working record for one ship. Status is at the bottom, kept current after each step.

## The ship on one page
- **Name:** Brass Tally. A brass tally was the token a dock office gave as proof that the dues were paid.
- **Job:** customs cutter. It holds on to a ship outside a harbour, takes its goods in through the bow, scans them, and keeps what the dues are not paid on.
- **Size:** small. 13.9 m from bow lip to engine bells. Mudlark is 11.9 m.
- **Owner:** Tolmere Port Dues, a fee collector the harbours hire to police their docks.
- **Hazards:** power (six scanner coils) and air (the inspection bay, which is also the boarding lock, and the duty cabin). Nothing new in `src/systems.rs`.
- **Place in the game:** ship index 5, opened by a score on Winter Assembly.
- **The new idea in one sentence:** the scanner is mounted on the outside of the lock, so you work the lock inside the coils' reach, and the switch that kills the coils is on the far side of the air.

## Tolmere Port Dues, as far as the ship shows it
- **Paint:** maroon hull, pale stone upper works, brass fittings. Outside it is kept fresh, because ship masters see it. Inside, paint is worn to the metal and the lining is patched.
- **Lettering:** ship name, `TOLMERE PORT DUES`, `DUES 6`, and on the cabin side `CUSTOMS`. Everything else is a plain instruction.
- **Building habits:** everything that touches a customer is heavy and polished (collar, arms, safe). Everything the crew uses is the cheapest that works (one bunk, one seat, one table).
- **Labels:** goods kept for unpaid dues are marked `HELD`.

## Shape follows the job
Side view, bow to the left. z in metres.

```
                       ____sign____     __________
 arms ==.________.====.___________.\__/          |
        | open   |COILS  inspection | windscreen  |==|>  three engines
 ramp   | dock   |COILS  bay (lock) | duty cabin  |==|>  in a row on
      \_|________|====|_____________|_____________|==|>  the transom
      -6.4     -4.6  -1.9          1.2    2.5    5.2  7.5
```

- **Open bow dock** with a flared, square-shouldered collar, a rubber bumper, two arms that hold the other ship, and a drop ramp. It holds no air and makes no seal. Goods cross the gap in crates.
- **Scanner cheeks:** three coils one above the other on each side of the bay, in open racks. The bay side between them is a thin grey scan panel, not steel, because steel would blind the scanner. Goods only: `CLEAR THE BAY BEFORE SCANNING`.
- **Raised cabin aft** with a sloped windscreen that looks over the low bow, like a harbour launch.
- **Three slim engines in a row** across the transom, like outboard motors on a patrol boat. High push for a short chase, and one can fail without losing steerage.
- Hull section is a launch's: flat roof, flared shoulders, sides that fall in to a narrow belly.

| Existing ship | Seen from far off | How this one differs |
|---|---|---|
| Mudlark | Block, wheelhouse in the middle, crane, two side engines | Low front, high back, coil cheeks forward, engines in a row on the stern |
| Paper Heron | Long needle with wings | No wings, blunt open mouth |
| Tin Orchard | Bare truss with glasshouses | Closed hull |
| Quiet Thunder | Tube through a big ring | Two flat banks of coils close to the hull, no ring |
| Winter Assembly | Tall spires on a dark hull | A tenth of the bulk |

## Rooms
| Room | Air | Inside | Lining |
|---|---|---|---|
| Bow dock | None, open ahead | Ramp, winch, bumper, front door, blue bay valve | Painted steel, scraped by crates |
| Inspection bay | 101 kPa, about 54 m3 | Roller bed, held crates, inspection table, weigh scale, evidence cage. A yellow plate marked `WAIT HERE` in front of the cabin door | Bare worn steel and grey scan panels |
| Duty cabin | 101 kPa, about 55 m3 | Helm, seat, fee desk, safe, bunk, batteries, **breaker**, blue **cabin valve** | Patched grey cloth and bare foil |

## The two hazards work on each other
Numbers are from `src/systems.rs`. A coil reaches 3.0 m plus 0.6 of its own radius from its centre, so 3.5 m. In the bay that runs from the dock lip to 0.3 m short of the `WAIT HERE` plate.

1. The coils run a 5 second cycle: 2.4 quiet, 1.2 hum, 1.4 arc. An arc costs 20 suit a second and 10 safety.
2. The front door, the bay valve and most of the bay are **inside** the reach. The breaker is in the cabin, **outside** it.
3. The front door is on the right and the cabin door on the left, with the roller bed and the evidence cage between them, so there is no straight dash and no line of sight from one to the other.
4. The cabin holds air. Opening its door with the front door still open makes a jet that pushes the player back, about 12 m/s2 at 2 m and more nearer, against 10 of thrust. The wait plate is 1.3 m deep. So the jet holds the player inside the coils' reach until the cabin has emptied, about 2 seconds.
5. With the front door shut the bay fills in a fraction of a second, the jet stops, and the wait plate is safe for as long as you like.

### Order of work
1. Hold outside the lip and watch one pulse. From there, within the 6 m reach of E, press the blue bay valve and open the front door.
2. As an arc ends, go in, round the roller bed, to the plate marked `WAIT HERE`.
3. From the plate, turn and shut the front door. It is in view from there.
4. Open the cabin door. Air fills the bay.
5. Open the breaker. The coils take 14 s to drain.
6. Use that time: press E on the cabin valve. With the cabin door open, both rooms empty through it one after the other.
7. Free the coils, then the skin, the engines, the frames. Keel last.

### Other ways in, and what they cost
All of these work. None is blocked. The aim is that each is a real choice, and the scripted player measures them.

| Way | Cost |
|---|---|
| Leave the front door open and use the jet to empty the cabin | Free if you start right after an arc and are quick. Late, 20 to 30 suit and 10 safety |
| Open the front door without the valve | Saves 3.5 s. The air shoves you away from the door |
| Bleed the cabin by cutting seams from outside, then go in through the hole | About 30 s with one seam, 8 s with four, then the breaker is a short flight away. Never enters the coils. Slower, but calm |
| Shoot a cabin window | 20 safety, up to 40 suit within 7 m |
| Shoot the power run on the roof | 20 safety, a shock within 7 m, and the coils still have to drain |

The valve and the shut door are the calm way, not a rule. What the player learns is to read which room is about to push them, and where the coils are when it does.

### Why it is fair
- Coils, pulse, hum and arc can all be seen from outside before you commit.
- The words already in the game cover it: `Coils charging`, `Coils discharging. Stay clear`, and the door prompt gives the pressure on the far side.
- The safe spot is marked with a word, a raised plate and a colour.

## How it is built
Hull half widths and heights at each frame. The section is the same shape everywhere, only scaled, so every panel is flat. The belly is level at y -1.49.

| Frame | z | Half width | Half height | Centre y | What it is |
|---|---|---|---|---|---|
| S0 | -6.4 | 2.10 | 1.65 | 0.16 | Dock collar, open ring |
| S1 | -4.6 | 1.90 | 1.49 | 0 | Front wall, door right |
| S2 | -1.9 | 1.90 | 1.49 | 0 | Ring |
| S3 | 1.2 | 1.90 | 1.49 | 0 | Cabin wall, door left |
| S4 | 2.5 | 2.40 | 1.88 | 0.39 | Ring under the windscreen head |
| S5 | 5.2 | 2.20 | 1.73 | 0.24 | Transom plate, closed |

- **Keel** in three lengths, joined through S1 and S3, so no part passes through a wall. The yard holds the middle one.
- **Floors** at y -0.70: dock, bay, wait plate, cabin. Each is bolted to the frames at its ends. Headroom 2.0 m in the bay, 2.8 m in the cabin.
- **Coil racks:** a post at each end of the coils, with an arm up to the shoulder plate and an arm down to the bilge plate, both steel. The scan panel between carries nothing. Coils are clamped to both posts.
- **Power:** two battery boxes and the breaker on the cabin floor. A run goes up through the cabin shoulder by a gland, forward along the roof edge outside, then splits across the roof to one feeder down the back post of each rack. Each coil plugs into its feeder.
- **Air:** bay valve on the dock face of S1. Cabin valve on the cabin wall beside the breaker, venting through the wall skin.
- **Engines:** each on its own bracket bolted to the transom. Bells clamp to the engines.
- **Bow gear:** arms pinned to the collar at shoulder height, with padded jaws. Ramp hinged to the collar's lower edge, down and forward. Winch on the dock floor.
- **Roof:** a board on two posts over the bay with the owner's name on both sides. Stop lamps, mast and radiator on the cabin.

## Parts and value
About 100 parts, worth 11,000 marks at seam strength 3.2. Quiet Thunder is 9,800 at 2.9 and Winter Assembly 19,000 at 3.8. It pays the most per minute of any ship, which is the reason to come back to it: a short job for a player whose tools are already good.
Work orders: deliver the scanner coils, deliver the fee safe, lose nothing.

## Name search
Searched on 27 December 2026. A search that finds nothing is not proof that nobody uses a name.

| Searched | Where | Found |
|---|---|---|
| "Brass Tally" game, spaceship, Steam, tabletop | Web | No use of the exact name. Near: the board games Brass and Tally Up |
| "Brass Tally" | Steam, itch.io | No use of the exact name. Near: Brass, Brass & Brine, Brass Lament |
| "Brass Tally" | BoardGameGeek, DriveThruRPG, RPGGeek | No use of the exact name |
| "Brass Tally" company, brand, band, book | Web | No use of the exact name |
| "Tolmere" company, corporation, game faction | Web | No use found |
| "Tolmere Port Dues", "Tolmere Dues", "Tolmere Wharfage", "Tolmere Ltd" | Web | No use found |
| "Tolmere" | BoardGameGeek, DriveThruRPG, RPGGeek | No use found |
| Also looked at and left: Sworn Measure, Harbour Tally, Corrand | Web | Not used here |

## Shared lines touched
None yet.

## Reviews
| # | Subject | Result |
|---|---|---|
| 1 | Paper: idea, job, corporation, hazards | Ten faults. Nine fixed, one half rejected. Layout redrawn |

### Review 1
| Fault found | What was done |
|---|---|
| Cabin can be bled and entered from outside, so the lock and coils can be skipped | True. Cutting holes is what the game is about, so it is kept and listed with its cost. The cabin was made larger (32 to 55 m3), so it bleeds slower. The false claim is gone |
| The blast is beaten by holding W | True of the old layout. The lock is now inside the coils' reach and the safe plate is shorter than the jet's push. To be proved by a scripted test, not claimed |
| Lock valve is pointless | Half true of every ship: doors dump air free. It now sits in the coils' reach and is used from outside the lip. Presented as the calm way, not a rule |
| Cabin valve is pointless, and "the lock door" was unclear | Doors now have different names. The valve fills the 14 s drain wait and is needed by anyone who came in with the front door shut |
| The safe metre was 0.3 m and unmarked | 1.3 m plate in front of the cabin door, 0.9 m of standing room, raised, coloured and marked `WAIT HERE` |
| Crossing the coils is too quick to matter | Doors on opposite sides, roller bed and cage between them |
| Crew walk through a scanner that kills, a rubber lip seals nothing, lock faces the wrong way | Scanner is for goods. Lip is a bumper. The lock is the bay itself, so it opens at the dock |
| Reads as Paper Heron plus Quiet Thunder | The scanner on the lock is the new idea. Coils are flat banks, not a ring |
| Lettering is a threat, and T.P.D. is close to real police short forms | Now `CUSTOMS` and `DUES 6` |
| Value unexplained | 11,000 at strength 3.2, with the reason |

**Rejected:** giving the lock a second docking face. It would add a third way round the coils, and the ship is small.

## Status
Designed on paper. Review 1 done. Nothing built.
