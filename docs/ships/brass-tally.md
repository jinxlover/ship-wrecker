# Brass Tally

Working record for one ship. Status is at the bottom, kept current after each step.

## The ship on one page
- **Name:** Brass Tally. A brass tally was the token a dock office gave as proof that the dues were paid.
- **Job:** customs cutter. It holds on to a ship outside a harbour, takes its goods in through the bow, scans them, and keeps what the dues are not paid on.
- **Size:** small. hull 11.7 m, 16.3 m from arm pads to engine bells. Mudlark is 10 m of hull and 12 m over all.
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
                                          ___
  arms ==\\                    __board__   /  | signal arch
         [ ]___________________________ _/____|___
         [ ] open  |COILS  inspection  /  duty    |==>  three engines
         [ ] dock  |COILS  bay (lock) | cabin     |==>  in a row on
  ramp __[ ]_______|COILS______|shield|___________|==>  the transom
 -8.6   -6.7     -4.6             1.2  2.6       5.3  7.9
```

- **Open bow dock** behind a square brass collar, clearly wider and taller than the hull, with rubber fenders, two arms that hold the other ship, and a ramp. It holds no air and makes no seal. Goods cross the gap in crates.
- **Scanner cheeks:** three coils one above the other on each side of the bay, in open racks. The bay side between them is a thin grey scan panel, not steel, because steel would blind the scanner. Goods only.
- **Raised cabin aft**, 1.1 m above the bay roof and wider, with a sloped windscreen that looks over the low bow. A signal arch over it, as on a harbour patrol launch, brings the ship's highest point to 5.6 m with the mast.
- **Three slim engines in a row** across the transom, like outboard motors. High push for a short chase, and one can fail without losing steerage.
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
| Inspection bay | 101 kPa, about 53 m3 | Roller bed in line with the front door, held crates, scale and table on the left, a barred evidence cage floor to roof, and a **shield wall** the inspector stood behind. Behind it a brass plate marked `WAIT HERE`, the suit locker and the cabin door | Bare worn steel and grey scan panels |
| Duty cabin | 101 kPa, about 64 m3 | Helm, seat, fee desk, safe, bunk, batteries, **breaker**, blue **cabin valve** | Patched grey cloth and bare foil |

## The two hazards work on each other
Numbers are from `src/systems.rs`. A coil reaches 3.0 m plus 0.6 of its bounding radius from its centre. These are 1.6 m long and 0.56 m thick, so 3.5 m. Their centres are at x 2.45 either side and z -3.5. The reach runs from z -6.5 to -0.5 in the middle lanes and from -6.9 to -0.2 beside the walls. So the wait plate (z -0.4 to 1.1) is clear, and so is anywhere ahead of the fenders (z -7.1).

1. The coils run a 5 second cycle: 2.4 quiet, 1.2 hum, 1.4 arc. An arc costs 20 suit a second and 10 safety.
2. The front door, the bay valve and most of the bay are **inside** the reach. The breaker is in the cabin, **outside** it.
3. The front door is on the right, the cabin door on the left, and the shield wall stands to the roof between them. The way in bends once.
4. The cabin holds air. With the front door open, opening the cabin door throws anyone who is **not already pushing forward** back up the bay, by 1 to 2.5 m, into the reach. Pushing before the door moves beats it. That is the skill.
5. With the front door shut the two rooms level out at about 50 kPa each and the push is short. The plate is long enough to stay clear of the coils.

### Order of work
1. Hold ahead of the fenders and watch one pulse. From there, within the 6 m reach of E, press the blue bay valve and open the front door.
2. As an arc ends, go in over the crates and left of the shield wall, to the plate marked `WAIT HERE`.
3. From the plate, look back down the left lane and shut the front door. It slides on the bay side of the wall, so it is in view and within the 6 m reach of E.
4. Open the cabin door. Air fills the bay.
5. Open the breaker. The coils take 14 s to drain.
6. Use that time: press E on the cabin valve. With the cabin door open, both rooms empty through it one after the other.
7. Free the coils, then their racks, because the racks hang on the shoulder and bilge plates. Then skin, engines, frames. Keel last.

### Other ways in, and what they cost
All of these work. None is blocked. The aim is that each is a real choice, and the scripted player measures them.

| Way | Cost |
|---|---|
| Leave the front door open and use the jet to empty the cabin | Free if you start right after an arc and push before the door moves. Otherwise 20 to 30 suit and 10 safety |
| Open the front door without the valve | Saves 3.5 s. The air shoves you away from the door |
| Bleed the cabin by cutting seams from outside, then go in through the hole | About 7 s with four seams, then the breaker is a short flight away. Never enters the coils. As quick as the doors. Every ship in the game allows this, and it stays |
| Shoot a cabin window | 20 safety, up to 40 suit within 7 m |
| Shoot the power run on the roof | 20 safety, a shock within 7 m, and the coils still have to drain |

The valve and the shut door are the calm way, not a rule. What the player learns is to read which room is about to push them, and where the coils are when it does.

### Why it is fair
- Coils, pulse, hum and arc can all be seen from outside before you commit.
- The words already in the game cover it: `Coils charging`, `Coils discharging. Stay clear`, and the door prompt gives the pressure on the far side.
- The safe spot is marked with a word, a raised plate and a colour.

## How it is built
Hull half widths and heights at each frame. The section is the same shape everywhere, only scaled, so every panel is flat. The belly is level at y -1.49. Section, as parts of half width and half height, right side from the top: (0.62, 1.0), (1.0, 0.25), (0.72, -0.6), (0.22, -1.0).

| Frame | z | Half width | Half height | Centre y | What it is |
|---|---|---|---|---|---|
| S0 | -6.4 | 2.10 | 1.65 | 0.16 | Open ring, with the square collar (2.4 by 1.75) in front of it |
| S1 | -4.6 | 1.90 | 1.49 | 0 | Front wall. Door centre x 0.60, half width 0.56, sill -0.64, head 1.0. Slides left on the bay side |
| S2 | -1.9 | 1.90 | 1.49 | 0 | Ring |
| S3 | 1.2 | 1.90 | 1.49 | 0 | Cabin wall. Door centre x -0.60, same size. Slides right on the cabin side |
| S4 | 2.6 | 2.60 | 2.04 | 0.55 | Ring under the windscreen head |
| S5 | 5.3 | 2.35 | 1.84 | 0.35 | Transom plate, closed |

- **Keel** at y -0.96, 0.28 m deep, in three lengths, joined through S1 and S3, so no part passes through a wall. The yard holds the middle one.
- **Floors** at y -0.70: dock, bay, wait plate, cabin. Each is bolted to the frames at its ends. Headroom 2.0 m in the bay, up to 3.1 m in the cabin.
- **Coil racks:** a post at each end of the coils, with an arm up to the shoulder plate and an arm down to the bilge plate, both steel. The scan panel between carries nothing. Coils are clamped to both posts.
- **Power:** two battery boxes and the breaker on the cabin floor. A run goes out through the right side of the cabin by a gland and forward along the outside to the right rack, then across the roof to the left one. Each coil plugs into its feeder.
- **Air:** bay valve on the dock face of S1. Cabin valve on the cabin wall beside the breaker, venting through the wall skin.
- **Engines:** each on its own bracket bolted to the transom. Bells clamp to the engines.
- **Bow gear:** arms pinned to the top of the collar, with padded jaws. Ramp hinged to its lower edge. Winch on the dock floor. Side thrusters to hold station against a customer.
- **Roof:** a board on two posts over the bay with the owner's name on both sides. Stop lamps, hailer and mast on the arch. Radiators on the cabin shoulders. Two sealed, empty propellant bottles in the hollow under the cabin.

## Parts and value
About 100 parts, worth 11,000 marks. Quiet Thunder is 9,800 and Winter Assembly 19,000. It pays the most per minute of any ship, which is the reason to come back to it: a short job for a player whose tools are already good.
Work orders: deliver the scanner coils, deliver the held crates, lose nothing.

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
| Value unexplained | 11,000, with the reason. Seam strength is set but nothing in the game reads it any more |

**Rejected:** giving the lock a second docking face. It would add a third way round the coils, and the ship is small.

### Review 2
| Fault found | What was done |
|---|---|
| The jet cannot hold a player who pushes forward (push is capped at 9 m/s2, thrust is 10.5 or more) | True. The claim is rewritten: it throws a player who is not braced. To be tested in the real game |
| The shut-door way still drifts you into the reach | Coils moved forward, plate made longer and wholly clear, shield wall on its coil side |
| Coil reach wrong at both ends | Coil size and place now stated, reach worked out per lane, hold mark moved ahead of the fenders |
| The door has to be seen from the plate, but the paper said both yes and no | Door slides on the bay side. Left lane kept clear |
| Outline and doors not given | Given |
| Nothing makes the path bend | Shield wall to the roof |
| Cutting in from outside is as quick as going in | True and now said. See below |
| Cabin step is 7 pixels at 60 m, and the collar was not really square | Cabin 1.1 m above the bay and wider, signal arch above it, separate square collar |
| Cabin overfilled | Cabin wider and longer, bunk hung on the wall, desk and safe on one side |
| Goods land beside the bed, not on it | Bed in line with the front door |
| No tank, side thrusters, hailer or suit locker | All added |
| Small errors: fill time, length, keel height, when the racks come off | Corrected |

**Rejected:** making the outside route pay less. Bleeding a room through a cut seam and going in through the skin works on all the ships that hold air, and cutting your own way is what this game is. Blocking it here would teach a false rule. The cabin step stays at 1.1 m, not 1.5, because the arch does that work and a taller cabin would make the ship top-heavy.

## Status
Designed on paper. Reviews 1 and 2 done. First build under way.
