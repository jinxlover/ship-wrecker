# Evening Ropewalk

Sixth ship (index 5). Lane: danger from things that spin. Branch `claude/exciting-newton-9bxlro`.
Status: **on paper, not built yet.**

## The job
A rope layer. Stations, skyhooks and towed hulls hang on steel rope that is kilometres long. A finished rope that size is too heavy and too stiff to coil up and ship, so this ship carries the wire on bobbins, comes alongside, and lays the rope where it will be used. The rope goes straight out over the stern.

## How it works, and why it looks like that
A ropewalk was a long shed, because rope is made in a straight line. This is the same machine as a wire-rope closing line on Earth, with a ship built round it:

1. **Core reel** (forward): the centre strand comes off it.
2. **Two cages** in line. Each is a pair of open wheels carrying bobbins between them, going round the core. The first lays the inner wires, the second lays the outer wires.
3. The cages turn **opposite ways**. That is how rotation-resistant rope is made: the two layers try to untwist in opposite directions and cancel. In space it also cancels the turning force on the ship.
4. **Closing die** behind each cage squeezes the wires into rope.
5. **Capstan** (aft): two grooved drums pull the rope through.
6. **Fairlead** at the stern: the finished rope leaves over sheaves.

So: a long, open lathe with a small house at the front and a machine house at the back, two big wheels between them, and rope running down the middle. No other ship in the game is open in the middle or has anything that moves by itself.

**Drive.** Four electric thrusters on argon, on outriggers set wide so the exhaust misses the rope. Slow and steady, which is what laying rope needs. Argon does not burn, so there is no fuel line on this ship. Radiators sit on the outrigger arms.

## Layout (metres, bow at -z, cage axis at x=0 y=0)
| z | What | Inside |
|---|---|---|
| -18 to -10 | Forward house, pressurised, 8-sided, about 6 m across | **Crew cabin** (bow), **strand room** (aft, big windows looking at the cages; consoles and wire racks) |
| -10 to -8 | Core reel on its stand, in the open | |
| -7.5 to -2.5 | **Cage A**: two wheels 7 m across, 6 bobbins, turns clockwise | Bearing stands at both ends |
| -2 | Closing die 1 | |
| -1.5 to 6 | **Cage B**: three wheels, 12 bobbins in two rows, turns the other way | Bearing stands at both ends |
| 6.5 | Closing die 2 | |
| 7 to 14 | Machine house, open to space | **Capstan room**: capstan drums, battery banks, breaker |
| 14 to 18 | Stern boom and fairlead sheave, short tail of rope | |

Under everything: a **bed** of two deep rails with cross ties, from house to house, like a lathe bed. Over everything: a **bobbin hoist beam** on posts, which is how full bobbins are lifted in. Outriggers at z=11.

## The new system: spin
**The rule in one line: brake it, cool the brake, pull it through the shaking band in one go, pin it, then cut.**

The cages arrive still turning. Nothing slows a wheel in a vacuum except its own bearings, and the tow crew leave them turning because two opposed wheels hold the ship straight, like a gyro.

Each cage has a **speed**, a **brake heat** and a **shake**.

1. **Brake.** An electric retarder on the bearing stand. `E` switches it on or off. It has no pads: magnets drag on a disc. So it **needs live power**, and all the energy it takes out turns into **heat in the disc**. Energy goes with the square of speed, so the first third of the speed is more than half of the heat. One full stop is about 1.7 times what the disc can hold. When the disc is full the brake lets go by itself until it cools.
2. **Shaking band**, 35% to 55% of full speed. Every long rotor has a speed at which it shakes. Passing through is fine. Staying there builds the shake up over about 6 seconds until a bobbin is thrown. So let the disc cool **above** the band, then go through in one pull.
3. **Pin.** A magnet brake cannot hold a wheel still: no movement, no drag. Under 8% speed, set the **lock pin** (`E` on the pin). A wheel that is only stopped can still turn when you cut it.
4. **Then** open the breaker, and cut.

Two cages turn one long wait into a choice: pull one down, and while its disc cools, work on the other.

### What goes wrong
| Mistake | Result | Safety |
|---|---|---|
| Cut anything holding a turning cage, or any of its bobbins | It leaves in a straight line at the speed it was turning (up to 11 m/s) | -20 |
| Let a cage shake itself full | It throws a bobbin and the shake starts again from half | -20 |
| Cut a stopped cage with no pin in | It rolls and kicks the piece out | -10 |
| Run the brake into its heat limit | It lets go. Time lost, not safety | 0 |
| Fly into a turning wheel | Hit at the speed of the wheel | -5 and suit, as now |

Never a dead end: with the power gone, the bearings still slow a cage, only slowly, and it will go through the band on the way (so breaking the order costs a thrown bobbin, not the shift).

### Works with the other systems
- **Power.** On Quiet Thunder the breaker goes first. Here it goes last, because the brakes need it. The live runs stay live until then, so the player must work round them.
- **Air.** The strand room and cabin are full.
- **Loaded steel.** The bed's tie bars were fitted under tension.

### What the player sees and hears
- The cages turning, the retarder disc glowing from black to red to orange, the pin sliding in, the cage visibly wobbling in the band.
- Near a turning cage, one small strip at the top: speed bar with the band marked in stripes, the brake heat, and one word (`TURNING`, `SHAKING`, `STOPPED`, `PINNED`). Nothing when far away or done.
- A rumble whose pitch follows speed, a whine from the brake, a hard rattle in the band, a clank from the pin.

### Real practice behind it
| Rule | Where it comes from |
|---|---|
| A stopped motor is not a safe machine: stored motion must be let out or held | [OSHA 1910.147(d)(5)](https://www.osha.gov/laws-regs/regulations/standardnumber/1910/1910.147) (stored energy "relieved, disconnected, restrained"); [OSHA toolbox on stored energy](https://www.osha.gov/sites/default/files/2018-12/fy15_sh-27664-sh5_Toolbox_LOTO_Release_Stored_Energy.pdf) names rotating flywheels |
| Keep the power on until it has stopped, then cut the power | Stop category 1 of IEC/EN 60204-1, as summed up by [Schneider Electric](https://www.se.com/us/en/faqs/FA122781) and [Lenze](https://www.lenze.com/en-de/go/akb/200502242/1) |
| A magnet brake fades with heat, and drags nothing at standstill | [Retarder patent on heat and torque](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/9673690), [eddy current brake](https://en.wikipedia.org/wiki/Eddy_current_brake) |
| Do not sit at the critical speed | [Sulzer steam turbine case](https://www.sulzer.com/-/media/files/services/rotating-equipment-services/steam-turbines/case-studies/01_importance_of_startup_vibration_measurements_on_turbomachinery_cs3_revcp.pdf): it shook because it went through too slowly, and going faster fixed it |
| A brake is not a lock | [Vestas V90 manual](https://manualslib.com/manual/2078339/Vestas-V90-3-0mw.html?page=26): use the rotor lock whenever the hub is serviced, never while the rotor turns |
| Stranders throw bobbins | [OSHA bulletin, 12 May 1986](https://www.osha.gov/publications/hib19860512): a fatal accident where a bobbin was thrown out of a turning strander |
| Two layers laid opposite ways, on a planetary closer | [Rotation resistant wire rope patent](https://patents.google.com/patent/US4365467) |

These pages were found and read through search results and their extracts. The build machine cannot open web pages directly, so no page was read in full.

## Order of work (planned)
1. Look. Both cages turning. Vent the strand room and cabin on the way past.
2. Brake cage A to about 65%, stop. Same for cage B while A cools.
3. A through the band to a stop, pin. Then B.
4. Breaker open.
5. Bobbins (Vault), wheels, dies, stands. Hoist beam and rope before the cages, or you work through them.
6. Outriggers and thrusters, stern boom, capstans.
7. Houses, then the bed last.

## Name search
Searched 27 December 2026: `"Evening Ropewalk"` alone, and with game, ship, Steam and tabletop; `Ropewalk` with board game, RPG and BoardGameGeek; `Ropewalk` on store.steampowered.com; `"Long Ropewalk" OR "Patient Ropewalk" OR "Quiet Ropewalk"` with ship, novel and game.
Found: no game, ship, book or tabletop title called Evening Ropewalk in the results. "Ropewalk" by itself is common: streets, museums and an art piece called RopeWalk. Similar game names that are not this one: Rope Walkers, Ropebound. This is what those searches returned, not a legal check.

## Shared lines touched
None yet.

## Review log
None yet.
