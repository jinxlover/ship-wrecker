# Evening Ropewalk

A rope layer. Very large. New hazard: **things that spin**.
Status: ready to cut. All seven reviews done. Source: `src/ships/ropewalk.rs` and `src/spin.rs`. Its own tests: `tests/spin.rs`. Pictures in `docs/shots/ships/evening-ropewalk/`. Par 3200 s: double the fastest of eight scripted shifts with the seamless welds and pulling bays (1600 to 2267 s; seven of the eight salvage 99 to 100% and score 891 to 1000, one sent a load to the wrong bay and ended at 88% and 820). Nobody has listened to its sounds, played it as a real newcomer or measured it on a real graphics card.

It was the sixth ship when it was built, so the log below compares it with five others. It is number 12 now.

## The job
A rope layer. Stations, skyhooks and towed hulls hang on steel rope that is kilometres long. A finished rope that size makes a reel too big to dock and is too stiff to bend tight, so this ship carries the strands on bobbins, comes alongside, and lays the rope where it will be used. The rope goes straight out over the stern.

## How it works, and why it looks like that
A ropewalk was a long shed, because rope is made in a straight line. This is the same machine as a rigid rope closer on Earth, with a ship built round it:

1. **Core reel** (forward): the centre strand comes off it.
2. **Two cages** in line. Each is a row of big open wheels with bobbins held in cradles between them, going round the core. The first lays the inner strands, the second lays the outer strands.
3. The cages turn **opposite ways**. That is how rotation-resistant rope is made: the two layers try to untwist in opposite directions and cancel. The thrusters swivel to take up the turning force that is left.
4. The strands run in through the last wheel's hub, down a **hollow shaft** and out of its nose into a **closing die**, which squeezes them into rope.
5. **Haul wheels** (aft): two driven wheels with rubber tyres squeeze the rope and pull it through, as wheel-pair cable engines do.
6. **Fairlead** at the stern: the finished rope leaves over sheaves.

Each cage has a **cage motor** on its forward stand, a pinion and a ring gear on the first wheel, a **brake disc** on the shaft with a **retarder** round its edge, a **lock pin**, and a small **brake radiator** for the disc. The tension brakes in the cradles are plain springs, so no power has to cross to the turning part.

So: a long, open lathe on a flat bed, a small house at each end, five wheels between them standing taller than the houses, a hoist beam on three portals over the lot.

**Drive.** Four electric thrusters on argon, on four arms in an X at the stern, at least 6 m out and turned 25 degrees outward so the exhaust misses the rope. Radiators on the arms, edge on. The **power unit** that fed them was emptied before the tow, and so were the argon bottles. The **batteries** only run the cage motors, the brakes and the lights.

## Layout (metres, bow at -z, cage axis at x=0 y=0)
| z | What | Inside |
|---|---|---|
| -19.2 to -11.4 | Forward house, 4.8 m across, 8-sided, windows in the upper facets | **Crew cabin**, **strand room**, **suit lock** (empty of air) |
| -11 to -8.8 | Core reel on its stand, 2.2 m across | |
| -8.4 to -3.6 | **Cage A**: two wheels 7 m across, 6 bobbins | Stands at both ends |
| -3.4 to -1.4 | Closing die, and room to work | |
| -1.2 to 5.7 | **Cage B**: three wheels, 12 bobbins in two rows, in line with each other | Stands at both ends |
| 7.6 to 15 | Machine house, open to space | **Haul room**, **power room** |
| 15 to 19 | Stern boom and fairlead sheaves, short tail of rope | |

Under everything: the **bed**, two rails with their tops at y=-4.1 and a keel beam between them, cross ties, and tie bars fitted under tension. The keel under cage B is what the yard clamps hold, and is the last part. The houses stand on the bed on saddles.
Over everything: the **hoist beam** at y=6.2, on portals at z=-10.6, -2.5 and 6.8, never beside a wheel. A bobbin is lifted straight up past its neighbours. Spare bobbins are racked on the machine house roof.
Down the starboard side, outside the wheels: a **walkway** from the suit lock to the machine house.

## The new system: spin
**The rule in one line: brake it in bites the disc can take, go through the shaking band in one pull, pin it, cut the power, then cut the steel.**

The cages arrive still turning. The batteries are live and the cage motors hold their speed, because that is how the ship was handed over. The first touch of the brake trips the motor out. So does opening the breaker, and then the cage coasts.

Each cage has a **speed**, a **brake heat** and a **shake**.

1. **Brake.** An electric retarder on the bearing stand. `E` switches it on or off. It has no pads: magnets drag on a disc. So it **needs live power**, and the energy it takes out turns into **heat in the disc**. Energy goes with the square of speed, so the first third of the speed is more than half of the heat. Overfill the disc and it **burns out**: the brake drops off and will not come back until the disc is cold.
2. **Cooling is driven by the shaft.** The faster the cage still turns, the faster its pump cools the disc. So stopping the pull early means more energy left but quick cooling, and stopping late means less energy but slow cooling. Where to let go is the player's choice, and it is different for the two cages.
3. **Shaking band.** At one range of speed the ship rocks in time with the cage on its yard clamps. Passing through is fine. Staying there builds the shake for about 4 seconds, then a bobbin is thrown. So let the disc cool **above** the band, then go through in one pull.
4. **Pin.** A magnet brake cannot hold a wheel still: no movement, no drag. Under 8% speed, set the **lock pin**. The cage rolls on to the next of six holes and the pin drops. A wheel that has nearly stopped can still turn when you cut it. The pin counts until the cage's bobbins are off, so pins and forward stands come last.
5. **Then** open the breaker, and cut.

Cage A is light and forgiving. Cage B has twice the bobbins, so it carries more energy, turns slower and has a wider band. A teaches, B asks. Two cages also turn one long wait into a choice: while one disc cools, work the other.

### Numbers
| | Cage A | Cage B |
|---|---|---|
| Heat of a full stop (disc holds 1) | 1.9 | 2.6 |
| Full stop at full brake | 8 s | 12 s |
| Shaking band, part of full speed | 34 to 50% | 32 to 54% |
| Cooling per second | 0.02 + 0.06 x speed | same |
| Burnt brake returns at heat | 0.15 | same |
| Bearings alone | about 8 minutes to stop | same |

Measured in the finished game, one full first pull from full speed, brake held:
| Service kit | A burns out at | B burns out at |
|---|---|---|
| None | 60% | 73% |
| Best | 56% | 70% |

So the first pull always ends above the band on a held brake, and a player has to let go before that, wait, and pull again. The service kit helps a disc cool by at most 30%, so the kit cannot take the hazard away. A brake that is held again each time it comes back also burns out inside or just above the band.

### What goes wrong
| Mistake | Result | Safety |
|---|---|---|
| Cut into any part of a turning cage, or into a stand it turns in | The piece leaves in a straight line at the speed it was turning (single bobbins up to 7.5 m/s). A cage let go whole drops on the bed, jams, and the bobbins on its open side fly out | -20, at most three times for each cage |
| Let a cage shake itself full | It throws a bobbin, always off the rising side, so it goes straight up. Only once for each trip through the band | -20 |
| Cut a stopped cage with no pin in | It rolls and kicks the piece out, every time | -10, at most three times for each cage |
| Cut away a cage's lock pin, or the stand that holds it, before its bobbins are off | The cage can roll again: every later cut kicks, as above. The seam warns first | as above |
| Burn out a brake | It drops off until the disc is cold, often inside the band | -10 |
| Tether a turning cage | The tether snaps | 0 |
| Fly into a turning wheel | Hits from 3 m/s up, lower than the usual limit, because a wheel does not give | -5 and suit |

Never a dead end: with the power gone, the bearings still slow a cage, only slowly, and it throws one bobbin on the way through the band. The breaker can also be closed again.

### Works with the other systems
- **Power.** On Quiet Thunder the breaker goes first. Here it goes last, because the brakes need it. The live runs stay live until then, so the player must work round them.
- **Air.** The strand room and cabin are full.
- **Loaded steel.** The bed's tie bars and its keel were fitted under tension. The keel comes off last, and each length springs down.

### What the player sees and hears
- The cages turning, the retarder disc glowing from black to red to orange, the pin sliding in, the cage visibly wobbling in the band.
- Near a turning cage, one small strip at the bottom left: a speed bar with the band in stripes, **one tick showing how far down the brake can pull before it burns out**, and one word (`TURNING`, `BRAKING`, `BRAKE OFF`, `BRAKE NOW`, `IN THE BAND`, `SHAKING`, `BURNT OUT`, `PIN IT`, `PINNING`). The heat itself has no gauge: the disc glows, and the tick moves. Nothing when far away or done.
- A rumble whose pitch follows speed, a whine from the brake, a hard rattle in the band, a clank from the pin.

### Real practice behind it
| Rule | Where it comes from |
|---|---|
| A stopped motor is not a safe machine: stored motion must be let out or held | [OSHA 1910.147(d)(5)](https://www.osha.gov/laws-regs/regulations/standardnumber/1910/1910.147) (stored energy "relieved, disconnected, restrained"); [OSHA toolbox on stored energy](https://www.osha.gov/sites/default/files/2018-12/fy15_sh-27664-sh5_Toolbox_LOTO_Release_Stored_Energy.pdf) names rotating flywheels |
| Keep the power on until it has stopped, then cut the power | Stop category 1 of IEC/EN 60204-1, as summed up by [Schneider Electric](https://www.se.com/us/en/faqs/FA122781) and [Lenze](https://www.lenze.com/en-de/go/akb/200502242/1) |
| A magnet brake fades with heat, and drags nothing at standstill | [Retarder patent on heat and torque](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/10103615), [eddy current brake](https://en.wikipedia.org/wiki/Eddy_current_brake) |
| Do not sit at the critical speed | [Sulzer steam turbine case](https://www.sulzer.com/-/media/files/services/rotating-equipment-services/steam-turbines/case-studies/01_importance_of_startup_vibration_measurements_on_turbomachinery_cs3_revcp.pdf): it shook on start-up because it went through too slowly, and going faster fixed it |
| A brake is not a lock | [Vestas V90 manual](https://manualslib.com/manual/2078339/Vestas-V90-3-0mw.html?page=26): use the rotor lock whenever the hub is serviced, never while the rotor turns |
| Stranders throw bobbins | [OSHA bulletin, 12 May 1986](https://www.osha.gov/publications/hib19860512): a fatal accident where a bobbin was thrown out of a turning strander. That one was a tubular machine with a seized bearing; the shake as a cause is ours |
| Bobbins fixed in a turning frame: a rigid strander, and reels coming loose from them | [Reel locking patent](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/4130985) |
| Two layers laid opposite ways | [Rotation resistant wire rope patent](https://patents.google.com/patent/US4365467) |

These pages were found and read through search results and their extracts. The build machine cannot open web pages directly, so no page was read in full.

## Order of work (planned)
1. Look. Both cages turning. Vent the cabin and strand room on the way past.
2. Brake cage A to about 65%, let go. Cage B to about 78%, let go, while A cools.
3. A through the band to a crawl, pin. Then B.
4. Breaker open.
5. Hoist beam and portals, rope, then bobbins (Vault), cradles, wheel rims, shafts, dies, stands.
6. Thruster arms, stern boom, haul wheels.
7. Houses, then the bed, keel last.

Each cage has its own power run, clipped to the keel, so cutting one does not take both brakes. If both are lost, the cages still coast down in 8 minutes and can be pinned.

## Joints, for the combined game
In the combined game most parts are joined by seamless welds, and only huge sections by clamps. That change is made there, not on this branch, where all 501 seams are still clamps. No new ones are added here.

**Huge sections that deserve a clamp: 24.**

| Joint | How many |
|---|---|
| Bearing stand to bed rail: carries a whole cage | 8 |
| Bearing collar, stand to cage shaft: the shaft turns in it, so it can never be a weld | 4 |
| House saddle to bed rail: carries the bow and stern houses | 8 |
| Bed keel to bed keel | 3 |
| Hoist beam to hoist beam | 1 |

**Fixings the hazard needs, whatever they look like:**

| Fixing | How many | Why |
|---|---|---|
| Lock pin to bearing stand | 2 | The pin holds only while its stand holds it |
| Feet and collar of the stand that carries the pin | counted above | Cutting one frees the pin. The rule warns on them |
| Bobbin to cradle | 36 | A bobbin must come off whole, and a shaking cage throws one |
| Power plugs: breaker, power run, brakes, battery | 8 | Cutting one live gives a shock, and a brake with no power lets go |

The code finds these by part name (`Bearing stand`, `Bed rail`, `Lock pin`), not by kind of joint, so any of them can become a weld without changing `src/spin.rs`. The other 431 can be welds. Two more must come apart in use or be cut in a set order, but need no clamp: brake disc, ring gear and strand halves round the shaft, and the laid rope.

## Name search
Searched 27 December 2026: `"Evening Ropewalk"` alone, and with game, ship, Steam and tabletop; `Ropewalk` with board game, RPG and BoardGameGeek; `Ropewalk` on store.steampowered.com; `"Long Ropewalk" OR "Patient Ropewalk" OR "Quiet Ropewalk"` with ship, novel and game.
Found: no game, ship, book or tabletop title called Evening Ropewalk in the results. "Ropewalk" by itself is common: streets, museums and an art piece called RopeWalk. Similar game names that are not this one: Rope Walkers, Ropebound. This is what those searches returned, not a legal check.

## Shared lines touched
For whoever merges. Everything below is outside `src/ships/ropewalk.rs`, `src/spin.rs` and `tests/spin.rs`, which are new files. All four branches add a "sixth ship", so every item marked (*) will clash and needs a number changed by hand.

| File | What |
|---|---|
| `src/ships/mod.rs` | `mod ropewalk`; roles `Brake`, `Pin`; styles `Bobbin`, `Retarder`, `Drum`, `Rope`, `Pin`, `Rig` at the end of the list (*); `Part.spin`; `rotors` in `Ship` and `Builder`; sixth entries in `PAR`, `SHIPS`, `LOADED`, `JOBS` (*); `match` in `build` (*) |
| `src/sim.rs` | `OPENS` has a fifth number (*); arrays in `Save` and `Ext` go from 5 to 6 (*); limits `i > 5`, `min(5)`, `which < 5` (*); `Game.rotors`; `nick` in `cut_joint` and `cut_part`; `flung` and `flew` where a piece leaves the ship; `fan` is public; `surface` in place of `vel_at` for bumps, and the turning-wheel bump; `Game.shown`; `Slip.last` is public; equal pull at both ends of a tether between two loose pieces |
| `src/systems.rs` | `Brake` and `Pin` in the use key; the breaker's message while a cage is loose; `self.spin()` in the step |
| `src/lib.rs` | `pub mod spin`; the save's extra line (*); six ships in `unlocked` (*); `cages` in the state; three more cut warnings, 4 to 6 |
| `src/render.rs` | Glow value for `Brake`, `Pin` and the brake disc |
| `web/src/models.js` | Six styles at the end of the list and their models (*); room lining for ship 5 (*) |
| `web/src/parts.js` | Lines for the new part names; sixth stencil list (*) |
| `web/src/main.js` | Sixth accent colour (*); `sel < 5` (*); `S.eye`; cages go to the sound and keep shadows redrawn while they turn |
| `web/src/ui.js`, `web/index.html`, `web/style.css` | The cage strip and three warnings |
| `web/src/fx.js`, `web/src/audio.js`, `tools/audio/*.py`, `web/audio/` | Effects and sounds for the cages, brake, pin and throw |
| `web/src/engine.js` | Room for 2400 moving pieces instead of 1200. This ship has more seams than the old limit allowed |
| `tests/common/mod.rs`, `tests/play.rs`, `tests/structure.rs`, `tests/score.rs`, `tests/systems.rs`, `tests/deliver.rs`, `tests/cutting.rs`, `examples/`, `tools/browser-test.mjs`, `tools/shot.mjs` | Loops and lists go from five ships to six (*); the helper that makes a ship safe also stops cages |
| `docs/DESIGN.md`, `docs/PROGRESS.md`, `docs/AUDIO.md`, `README.md` | A row or a line for this ship (*) |

**The save.** The first line (`lw-save`) is unchanged at 12 numbers. In the second line (`lw-ext`), places 15, 16 and 17 hold this ship's work orders, best score and best salvage, written only once there is something to write. A score of 700 already on Winter Assembly opens this ship when the save loads. An older build that opens a newer save keeps everything it knows, but writes this ship's three numbers away.

**When more ships are merged.** The next one takes places 18 to 20, and places 15 to 17 must then always be written. `open` is one byte, so a ninth ship needs `u16`. `build` sends every unknown number to the last ship, so give each ship its own arm. New entries in `Style` go at the end in both lists: a test compares them. Numbers to look for: `i > 5`, `which < 5`, `& 63`, `0..6`, `[0, 1, 2, 3, 4, 5]`.

## Review log
### 1. Idea, on paper
| Fault | What was done |
|---|---|
| Holding the brake on and ignoring everything often won, because the brake cut out just above the band by itself | Fixed. A burnt brake stays off until cold and costs 10. New numbers put the burn-out inside the band. Simulated, table above |
| The right play was the coil timer again: one fixed wait, done twice | Fixed. Cooling now depends on speed, so where to let go is a choice, and the two cages want different answers |
| "Never a dead end" was false: a coasting cage threw a bobbin every 3 seconds | Fixed. One throw for each trip through the band. The breaker can be closed again |
| A turning wheel was mostly harmless to touch | Fixed. Own limit, 3 m/s |
| Opposed wheels do not steady a ship like a gyro | Fixed. Line removed |
| A short steel cage has no bending speed that low | Fixed. The ship rocks on its yard clamps instead |
| Weight is no reason in space; strands and wires mixed up; argon bottles still hold pressure | Fixed in the text |
| Sources overstated: tubular strander, wrong patent number, start-up not stop | Fixed, with the limits said |
| Too many gauges at once | Fixed. One bar with one tick. No heat gauge |
| Cutting loose without braking | Reviewer tried it: costs more than it saves. No change |

### 2. Engineering, on paper
| Fault | What was done |
|---|---|
| The yard's clamp post would have gone up through the bed into a turning cage | Fixed. A keel beam down the middle, held by the clamps |
| Bearings alone stop the cages in 8 minutes, so they would have stopped during the tow | Fixed. The motors hold them until the brake or the breaker trips them |
| Nothing drove the cages | Fixed. Motor, pinion, ring gear |
| The strands had to pass through the bearing stand | Fixed. Hollow shaft |
| One metre between two wheels turning opposite ways | Fixed. Cage A is one row long, which leaves 2 m between the stands and more at the wheels |
| Batteries cannot run the thrusters; the disc had no way to lose its heat | Fixed. Power unit, and a radiator on each brake stand |
| Bed, hoist and posts had no clear heights | Fixed. Numbers in the layout |
| A thrown bobbin could go anywhere, even bounce back out of a bay | Fixed. Always off the rising side, straight up |
| Exhaust over the rope | Fixed. 6 m out, turned 25 degrees |
| Core reel in front of the windows; no way for the crew to get aft | Fixed. Low reel, windows in the upper facets, walkway and suit lock |
| A free stopping angle could hide seams | Fixed. Six pin holes and six-fold symmetry |
| Splitting a rim or cutting the bed away got round the penalty | Fixed. Any cut into a turning cage counts, and so does cutting it free with its stand |
| Tethers and loose pieces near a turning wheel had no rule | Fixed. Tethers on a turning cage snap; loose pieces are hit at the wheel's speed |
| One power run for both brakes | Fixed. Two runs |
| Wheels hidden behind the bow house; might read as Tin Orchard | Fixed on paper: 4.8 m houses, 7 m wheels, nothing hung along the bed. To be checked in pictures |
| Fewer parts and rooms than Winter Assembly (231 parts, 369 seams, four rooms) | Aim is 235 or more parts and five rooms |
| Called a planetary closer but described a rigid one | Fixed. Rigid, and the source changed |

### 3. First build ready to cut
The reviewer wrote its own simulations: cheats, first-time players, clumsy players, 15 full shifts, 344 fly-past tracks.
| Fault | What was done |
|---|---|
| The best service kit cooled the disc three times faster, so holding the brake stopped both cages with no penalty | Fixed. The kit now helps by at most 30%. A test holds the brake at every kit level and must burn out |
| The brake burnt out 3 seconds after the first press, before anything explained the bar | Fixed. The first press says what the yellow mark means, the bar's word changes to "Let go" as it gets close, and the burn-out message says it again |
| Aiming at a live cable said "Open the breaker", which is wrong while the cages turn | Fixed. It now says to leave it until the cages are pinned. The shock message and the breaker message changed too |
| Quick cuts were all one mishap, slow cuts were one each | Fixed. One for each cage and each second, up to three |
| A cage could be let go through its stands with no warning; two cages could go for one charge | Fixed. Stands warn and charge. Each cage is charged |
| A cage let go whole stopped in the air with no danger | Fixed. It jams on the bed and throws its upper bobbins |
| Rolling on to the pin hole counted as "turning" | Fixed. Own word, own rule, tethers stay on |
| A cage kept its speed with its motor gone, or with both stands gone | Fixed. No motor: it coasts. No stand on the bed: it comes off |
| Five messages could be false | Fixed |
| First cut into a cage, and a hit by a wheel, gave no message | Fixed. One line each |
| Leaving the pin out cost 10 once for a whole cage | Fixed. It kicks every time, up to three charges |
| A wheel could charge you, then the wall it knocked you into | Fixed |
| The document did not match the game | Fixed here. Par and the tables in `docs/DESIGN.md` are set after review 4, when the ship has stopped changing |
| Cutting the yard keel first on a sealed ship prints many false "blew out" messages | **Not changed.** That code is shared, and every ship does it. It belongs in a change of its own |

Found while checking these fixes, not by the reviewer: two loose pieces tied together pulled on each other unequally, so the pair sped up from nothing and flew round the yard for ever. One scripted shift chased such a pair for 40 minutes. It is an old fault in `src/sim.rs` and could happen on any ship. Fixed there in two lines, with a test (`a_tied_pair_goes_nowhere`) that fails on the old code by 59 m. All six ships were played again after it.

The scripted player also got two changes, both in how it plays and not in what is asserted: it lets go of a brake a little earlier, and looks back at the brake before flying off to find a new spot.

My own test `an_unpinned_cage_kicks_once` became `an_unpinned_cage_kicks_each_time`, because the rule itself changed.

### 4. The whole shift
The reviewer played eight scripted shifts here and eight on Winter Assembly, with a log of every event.

| Fault | What was done |
|---|---|
| The new danger was over in the first minute, 5% of the shift, and nothing replaced it | Fixed. A pin now counts until its cage's bobbins are off. The pin, the bearing collar and the feet of that stand all warn first. The blade cuts everything on its line, so a careless cut past a pin loses it. Before the scripted player learned to turn its blade, it lost a pin in all three shifts I ran |
| Brake discs, ring gears and strand sets were whole rings round the shaft. Four parts took 46 s each to get off, or never came off | Fixed. All made in halves, as split gears are. Test `rings_come_off_the_shaft` |
| A long list of repeated small jobs | Partly fixed. Rims are two pieces, not three: ten seams fewer. Cradles stay as they are, because the bobbins hang in them |
| Order of work did not matter after the pins | Fixed by the pin rule |
| The opening warning left out the air | Fixed |
| "Worth more than anything else aboard" was false, and a bobbin was as light as a panel | Fixed. New line. Bobbins and the core reel have a weight set by hand |
| The finished rope was scrap for the Press | Fixed. The three laid lengths go to the Vault |
| A battery lead was plugged in too close to the wall | Fixed |
| Par was a guess | Set to 1845: double the fastest of the eight shifts (923 s). Set again after review 7 |
| The pars of the other ships are out of date: Winter Assembly would be 2110, not 2350 | **Not changed.** Four branches share that line, and changing another ship's par moves the owner's saved scores. It is in the final report |
| Money has nothing left to buy by this ship | **Not changed.** It is true of the whole game and is the owner's choice |

`tests/structure.rs` changed in how its player works, not in what it asserts: on a ship with lock pins it cuts what holds them last, and turns the blade when the marks show it would take one.

### 5. Pictures and sound
The reviewer compared it with the five other ships from outside, and with Winter Assembly inside. Its verdict then: better than the first three, level with Quiet Thunder, behind Winter Assembly.

| Fault | What was done |
|---|---|
| The strands came from nowhere: six rods ended in mid-air between the spokes | Fixed. Guide pipes on the wheels run from the underside of each bobbin to the shaft, and the strands come out of them. Cage B has two sets |
| The lock pin was hidden by its own clamp, and pinned looked like unpinned | Fixed. The clamp sits above it, the pin moves 14 cm into the disc, its nose is yellow and disappears, and the green band lights |
| Clamps covered the brake's name and lever | Fixed. All three moved off the outer face |
| A cold disc already looked hot | Fixed. Dark steel with dark slots that glow from about 15% heat. A burnt brake smokes until it is cold |
| The finished rope was coarse | Fixed. Rounder strands, wires at close range, solid ends, a steel band |
| The core strand ended in the air above its reel | Fixed. It follows the reel round |
| The capstan pulled nothing | Fixed by being honest. Two wheels squeezing a straight rope is a wheel-pair cable engine, not a capstan. Renamed **haul wheels**, with rubber tyres and a groove |
| Hoist trolley, hook and pinion were plain blocks | Fixed. Wheels, drum, motor, a curved hook, teeth |
| Cabin and suit lock were thin | Fixed. A galley, a board of knots, a hanging suit |
| The strand window's line was false | Fixed. New line. The window stays where it is |
| The air valve covered the ship's name | Fixed |
| Shaking was hard to see | Fixed. Twice the movement, three times the sparks, and the strip shows at any distance while a cage shakes |
| Burning out a brake was quieter than switching it on | Fixed. A low thump added, and it carries through the hull |
| The brake's whine was under the cage's hum | Fixed. Louder from the start |
| Three events shared one sound; the pitch of cage B jumped if cage A left first | Fixed. Own sound for a snapped tether. Pitch goes by name |
| The hum was too low for small speakers | Partly fixed. More gear and roller noise in it. Nobody has heard it |

Checked again: seams touch, nothing overlaps, spin rules, two whole scripted shifts, the audio check.

### 6. Damage to the rest
The reviewer compared 30 runs of the other five ships, step by step, with the old build: identical, apart from tethers between two loose pieces. It tried 14 old saves, counted triangles at 770 places, and broke 71 rules one at a time.

| Fault | What was done |
|---|---|
| Over the triangle budget at Low, Medium and High, and the test only measured Winter Assembly | Fixed. Averages are now 1.20, 1.6, 2.48 and 2.48 M, all inside the budget. `presets` measures both ships |
| Someone who already had 700 on Winter Assembly found this ship shut | Fixed. The save opens it. Test `an_old_score_opens_the_ship` |
| At the Big interface size the sixth ship's button was hidden behind its own name | Fixed. The list shrinks to fit, with any number of ships. The warning is shorter. `flow` clicks every ship at four sizes and two windows |
| A rules step took 5.8 ms with both cages thrown; the budget is 4 | Fixed. 3.9 ms at first, then 3.6. With every seam cut at once it is still 9.5 ms for two seconds, then about 6. Nobody can do that in play |
| `deliver` and `cutting` left this ship out | Fixed. Both run it. The plates here are smaller, so the plate picked for this ship may be too |
| Twenty-four broken rules went unnoticed | Fourteen new tests. See below |
| The hangar redrew shadows for cages that stand still there | Fixed |
| After 1100 splits in one shift the picture stopped | Fixed. A plate no longer splits once the picture is full |
| The breaker's line spoke of wheels on ships that have none | Fixed. Old line back |
| Tether upgrades do nothing for a light piece tied to a heavy one | **Not changed.** True. The pull is held to what the lighter piece can take, or the pair flies apart. Upgrades still pull harder towards a bay |
| `dist` still holds the old game, so `zip` fails | **Not changed.** Built files stay out of this branch by order. `zip` is run on a local full build |
| Without `WEBGL_multi_draw` there are 2,700 draw calls | **Not changed.** Winter Assembly has 2,200. It is older than this ship |

Rules broken again after the new tests:

| Broken rule | Caught by |
|---|---|
| Cooling ignores speed; the best kit helps too much | `a_disc_cools_faster_at_speed` |
| A burnt brake comes back at once | `a_burnt_brake_stays_off_until_it_is_cold` |
| A cut that frees nothing is free | `a_cut_that_frees_nothing_is_charged` |
| The brake holds with no power | `a_brake_drops_off_with_its_power` |
| Bearings stop a cage four times too fast | `the_bearings_are_slow_and_the_brake_never_quite_stops_it` |
| No warning while turning, or with no pin | `the_blade_warns_of_each_state_of_a_cage` |
| Both stands needed | `one_stand_is_enough_to_carry_a_cage` |
| Any one of the five mishaps costs nothing | `every_mishap_costs_what_the_design_says` |
| Both cages turn the same way; loose pieces ignore a turning cage | `a_turning_cage_carries_what_it_touches` |
| A second trip through the band is free | `a_second_trip_through_the_band_can_throw_again` |
| The breaker does not say that the cages still need it | `a_brake_drops_off_with_its_power` |
| Opens at 500, not 700 | `an_old_score_opens_the_ship` |

Triangles, most in one frame of 770 places looked at from, in 1080p: Low 2.1, Medium 2.9, High 3.1 M. That High figure is one view from a corner of the yard, 5% over the hard limit of 3 M. By a later decision that limit is a guide on High and Ultra, so the close detail stays. Winter Assembly, the same way: 1.9, 2.7, 2.8 M.

Still caught by nothing: the glow of the disc, which only pictures show, and a tether from the hull that goes weak. The brake reaching zero also survives, because the brake lets go at the same step either way.

### 7. A cold look
The reviewer played it from the game's own words first, before reading anything. Its verdict: **slightly worse than Winter Assembly**; the first two faults alone would bring it level.

| Fault | What was done |
|---|---|
| "Let go" told a new player to release a key, but the key is a switch. Doing as told burnt out the brake | Fixed. `BRAKE OFF` in the prompt and the strip, and "Press E again before the bar reaches the yellow mark" |
| The burn-out message said "at" the mark, the first one "before" | Fixed. "Switch it off sooner next time" |
| The breaker faced the wall, so the player saw a blank sheet | Fixed. It faces the room, with handle, lamp and name |
| The names on the brakes lay flat and could not be read. Review 5 called this fixed. It was not | Fixed, and checked in a picture this time |
| The drama is over early. The last third has no event | **Partly fixed.** The keel is now under load, so each of its lengths springs at the very end, with the usual warning. That is less than Winter's ember. A second new system would break the rule of one for each ship |
| The striped band was explained only after a bobbin was lost | Fixed. One line, free, when a cage first enters it |
| The strip said `TURNING` inside the band, and the mark vanished when it was time to brake | Fixed. `IN THE BAND` and `BRAKE NOW` |
| The pin is hidden by its post from in front | Partly fixed. The message says where it is, and its green ring blinks while the cage waits for it. It stays behind the post, because the hole it drops into is there |
| "Brake" meant your suit as well as the cage | Fixed. Shift is now `Stop` |
| A key was shown for a burnt brake; knots repeated; strips showed inside sealed rooms | Fixed, all three |

After it: seams, overlaps, spin rules and loaded beams tested again, and eight new scripted shifts. The fastest took 869 s, so par is 1740 s. All eight reached 100%, with scores from 835 to 979.

**All seven reviews are done.** Pictures: `docs/shots/ships/evening-ropewalk/`.
