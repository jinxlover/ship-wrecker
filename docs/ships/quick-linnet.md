# Quick Linnet

A one-seat racing skiff from **Halvane Race Engines**, a racing team that sells engines. Hazards: **fuel** and **loaded steel**. Ship index 5, opened by a score on Winter Assembly. Smaller than Mudlark (target under 60 parts, 90 seams, and a hull half as wide).

Status: ready to cut. 48 parts, 81 seams. Source: `src/ships/linnet.rs`. Its own tests: `tests/linnet.rs`.

## Job
Races around marker buoys: hard burn, turn end for end, hard burn again. It carries one pilot, one race of fuel and nothing else. What the team really sells is the engine, so the ship is built to be taken apart round it.

## Shape, and why
A wedge cockpit, a bare ball, a short bay and an engine in a line, slung inside a long diamond of taut rods.

- **Engine**: one, with a wide bell. A quarter of the length and the best thing to sell.
- **Ball tank**: a ball holds the most fuel for the least metal. It is the widest thing on the hull and sits bare on a cradle of three rails.
- **Three arms** reach out from the frame behind the ball. Each ends in a turn jet. Long arms make weak jets turn the ship fast, which is what wins at a buoy.
- **Six stays**: tight rods from each arm tip forward to the cockpit and aft to the engine. A turn jet firing at the end of a long thin arm would bend it and whip the nose and tail; the stays stop that. The rails carry the push of the engine, not the stays.
- **Cockpit**: two big flat side plates, a wedge from above, open at the top because the pilot wears a suit. A roll hoop behind the seat takes the top stay.
- **Pump bay**: between ball and engine, closed by two **pump covers** that meet at the top. Each is sprung: bent over the bay and latched under tension so it cannot rattle.

Quiet Thunder also holds things out from its hull, on a closed ring. This is the opposite: an open spindle of thin rods, nothing round it, with a bare ball in the middle. The cockpit is open to space, which no other ship's is.

## Corporation: Halvane Race Engines
Shows only in paint, lettering, labels and habits.
- Bare polished metal wherever paint can be left off, violet where it cannot, white race number 117 on the bow.
- Everything that comes in more than one is numbered, down to the stays. Numbers are painted on, not stencilled.
- Nothing is thicker than it needs to be, so strength comes from tension.
- Very little rust: it was cleaned after every race. Walls and rails are bare brushed metal.

## Size and layout
Metres. The ship points along -z; angles run clockwise from the top, seen from behind. About 11.7 long, 5.8 across the arms, hull 2.6 at the ball. Mudlark is 11.9 long, 8.6 across, hull 4.5.

| Where (z) | What |
|---|---|
| -5.5 to -4.35 | Nose cowl, one part, drooped, with cooling slots, a tow eye and two small lamps |
| -4.35 to -2.15 | Cockpit: front frame, two side plates 2.2 x 1.6 with four corner brackets each, belly plate, windscreen, bulkhead. The reserve tank lies beside the pilot's legs, its valve on top. Half width 0.62 at the front, 1.0 at the back |
| -2.25 | Roll hoop, top at y 1.6 |
| -0.6 | Ball tank, radius 1.3, centre y 0.1. At least 0.1 clear of the hub and 0.15 of the bulkhead |
| 0.95 | Hub frame, radius 1.05. The arms stand at 0, 125 and 235 degrees, 3.3 to the tips |
| 1.1 to 2.85 | Pump bay, inside radius 1.0. Floor from 108 to 252 degrees, covers over the rest, lapped over the floor and both end frames |
| 3.0 | Engine mount. The start line passes through it to the engine |
| 3.15 to 5.2 | Race engine, radius 0.9, with three lugs near the back for the aft stays |
| 5.2 to 6.2 | Engine bell, part of the engine |
| -2.3 to 3.45 | Backbone, y -1.5, with a riser to each of the three walls. The yard clamps hold it at z 0 and about z 2.9. Last to go |
| -2.2 to 3.1 | Two side rails at 125 and 235 degrees, 1.5 out, with a foot to each wall |

The ball leaves upward at about 40 degrees: 1.36 clear of the rail and 1.42 of the top stay, against a radius of 1.3.

## The hazards together
Only rules already in `src/systems.rs`. What each line of this section rests on is in brackets.

**Fuel.** Three tanks on one set of lines, each with a red valve: the ball tank's **tank valve** is outside on the right, the **reserve tank's** valve is in the cockpit beside the pilot's legs, the **start bottle's** valve is inside the pump bay. The feed line runs along the right side to the engine and the drain line along the left side from the engine to the purge port. The jet line runs from the cockpit wall to the same port. The start line meets the engine through its mount. While any valve is open every line is full and the port refuses to purge. So the engine, the best thing to sell, cannot leave cleanly until all three are shut. [`nets`, `press_use`]

**Loaded steel.** Two pump covers and six stays spring outward when their LAST seam goes. On this ship a big loose piece stays under load until it is taken apart, so taking it off in lumps moves the danger but does not remove it. [`detached`, `tight`]

How they lock together:
1. The fuel cannot be made safe until the bottle's valve is reached, and it is behind a sprung cover. So the first cuts on this ship are made beside full lines.
2. Each cover has two fixings: a **latch** low on its side, to the rail, and the **top latch** it shares with the other cover. The cutter closes on the one seam it is aimed at, so the fuel collar beside each side latch is safe as long as the latch is what lights up.
3. A cover leaves up and to its own side. Anyone within 4 m and within about 53 degrees of that way is hit. So the top latch is cut from straight above or from the far side, not from the side of the cover being freed. Before the shot the words under the crosshair say whether the player is in the way. If both side latches go first, the top latch tears and both covers spring at once: a quicker way in, with two parts to stand clear of.
4. The stays put the same question six more times. Three of them end on the engine: cut its mounts first and all three spring at once.
5. **The stays pull in pairs**, one forward and one aft on each jet arm: 1 and 2, 3 and 4, 5 and 6. Free one and its partner has the whole load. It shivers, creaks faster and faster and its seams beat, the display counts down, and after 10 seconds it tears loose and bends the arm and its turn jet: half their worth and 10 safety. So plan before the first cut: free the far end of both stays, then stand beside the arm's tip, out of the way of both, and cut the two near ends one after the other. This is the ship's own idea, in `src/pairs.rs`. It replaced a puzzle about turning a wide blade, which ended when the cutter began to close on one seam by itself. [`unpaired`, `pairs`]

No way round it:
- Sixty random orders of cutting, half of them starting by setting the whole ship adrift: all eight sprung parts spring in every one. Tested.
- Shutting only the outside valve and taking what is left scored 290 to 584 over eight scripted shifts, against 940 to 996 for the whole job.
- The covers are built of several plates, so one shot cannot split them [`spans`]. Nothing in the bay can be seen from outside with the covers on. Both tested.
- Blowing the bottle on purpose from out of range opens the bay but costs 80 safety and the valuable parts. Tested: it scores under 700, against 940 to 1000 for doing the job.

What a mistake costs:
- Cutting the feed or drain with the tank valve shut: the line burns, 20 safety, and hurts anyone within 1.7 m. It stops at the mount, because a flame only passes to a full line or a valve. So shutting the tank valve first really does make the first cuts survivable.
- The same on the feed with the tank valve open: at least 1.4 s along the line, 3 s cooking, then the ball tank goes and takes the bottle with it.
- Cutting the drain off its port: the lines can no longer be purged from there. Once both valves are shut they empty by themselves through the cut end in 10 seconds.

## Order of work
What the ship asks for. After step 5 the order is the player's.
1. Shut the tank valve on the right side, then the jet valve in the cockpit.
2. The display still says one valve is open. The covers say FUEL VALVE INSIDE.
3. Cut a side latch. Cut the top latch from the far side. The cover springs away.
4. Shut the bottle's valve through the opening. Purge at the yellow port on the left.
5. Now the lines, the engine and the tanks can come off. The stays spring, and they go two at a time.
6. Cockpit fittings, shell, rails, backbone.

## Numbers
Worth 2300, with the engine, the bay parts and the recorder worth more than their size. Work orders 500 in all, 22% of worth: deliver the race engine, deliver the start bottle, lose nothing. A scripted shift takes 90 to 149 s, which pays about 1150 a minute in the middle; Quiet Thunder pays about 1500. Opens at 700 on Winter Assembly.

Warning on the menu: "Three fuel valves. One is under the pump covers, and the covers are under load."

## Rooms
- **Cockpit**: one seat, controls, lap recorder. 2.2 long and 1.6 high, open above the seat. Lined with quilted blue fire cloth.
- **Pump bay**: 1.75 long and 2.0 across, reached by taking a cover off. It holds the start bottle, its valve, the pump and the start lines. The start fuel runs from bottle to valve to pump to engine, so the bay explains itself. Lined with white heat-proof tile, to keep engine heat off the tank.

## Names
Searched on the web, 27 December 2026. None of this proves that a name is unused.

| Search | What came up |
|---|---|
| "Quick Linnet" with ship, spaceship, game | Nothing with that name |
| "Quick Linnet" with Steam, board game, tabletop RPG | Nothing with that name. Near: Linkee, Linx, Linop |
| "Linnet" with Elite Dangerous, EVE, Star Citizen, Traveller, racing boat | Nothing in the results. A linnet is a small finch; navies have used the name |
| "Halvane" with racing engines, company, game | Nothing with that name |
| "Halvane" with Steam, tabletop RPG, board game, faction | One user-made place on a world-building site, "Halvane, The Dust Republic" |
| Halvane as a company or trade mark | None. Near: Halvana, a food brand |

Not searched: company registers, shop fronts inside Steam itself.

## Shared lines touched
For whoever merges. Everything is added at the end of its list unless it says otherwise.

| File | What |
|---|---|
| `src/ships/mod.rs` | `mod linnet`, five `Style`s (Cover, Stay, Liner, Tube, Jet), one entry each in `PAR`, `SHIPS`, `JOBS`, two in `LOADED`, one arm in `build()`, array lengths |
| `src/sim.rs` | `OPENS` gains 700; `best`, `orders`, `score` hold six; `start`, `menu` and `finish` use `SHIPS.len()` in place of 4 |
| `src/systems.rs` | All ships: a shut-off line that is cut off from every purge port empties itself; the purge says so if it missed a line; a truer fire message; no loaded-beam mishap when a blast freed the part; several springs on one piece never throw it faster than 3 m/s; `springing()` for the words under the crosshair. This ship only (`tight`): big loose pieces stay under load. And because no other ship has two loaded parts latched together, that latch tears when nothing else holds them |
| `src/systems.rs`, `src/lib.rs`, `web/src/ui.js` | All ships with fuel: a fire under two seconds from a tank says to get clear. All ships: a sprung "part", not "beam". An old save with half of Winter Assembly salvaged opens this ship |
| `web/style.css` | All ships: the menu's list of ships is set tighter and higher, so six fit at the biggest size |
| `web/src/ui.js` | words under the crosshair: blade also crosses fuel, under load and whether the player is in the way; risk stays up beside the E prompt; a tank cooking has its own banner |
| `src/lib.rs` | `lw-ext` may end in three more numbers (work orders, best score, best salvage of ship six), written only once there is something to keep. The `open` number may hold bit 32. `lw-save` is still 12 numbers. A saved Winter Assembly score of 700 opens the ship |
| `web/src/main.js` | sixth `ACCENTS` entry, menu picks up to the last ship, less wear on this ship's seams |
| `web/src/geo.js` | `keep`: a share of wear, 1 for every other ship. Flags `CLEAN` and `QUILT`, `markBall` for lettering on a ball, `plain` for lettering without stencil gaps |
| `web/src/shaders.js` | the two flags: less rust and fewer spots, quilted cloth. Nothing else sets them |
| `web/src/audio.js`, `web/src/fx.js` | one new event, `spring`, made from sounds already in the game |
| `web/src/models.js` | the five styles and `tiles`; a cockpit lining; ship 5 only: less wear, bare metal ribs, fewer fittings on skins, race number; valves made of more than one piece; a label on an engine that has one |
| `web/src/parts.js` | a line for each new part name, stencils |
| `tests/`, `examples/`, `tools/` | loops run to six; upgrade level capped at 4; opening the pump bay in `make_safe` and in the scripted player; `tools/shot.mjs` opens every ship |

## Review log

### Review 1 of 7: the idea, on paper
| Fault found | Answer |
|---|---|
| A blade crossing a full pipe does nothing; only collars light | Fixed: collars, not pipe, now sit beside both band lugs |
| Spring only fires on the last seam, so the paper's own order dodges it | Kept, and now stated. Working out that order is the skill. The other orders put you in its path or in the fuel |
| Distance beats every spring | Rejected. Standing back is a fair answer on all five ships and changing the 4 m reach would change them. It does not help with the fuel collars |
| "From below it crosses, from the side it misses" is not a rule | Fixed: now written as blade across or along the ship |
| Unclear what can be seen with the covers shut | Fixed: stated, and to be tested |
| A cover might be split by one shot | Fixed: covers are several plates; to be tested |
| First mistake has no answer, shutting the tank valve is false safety | Checked in the code: a line fire stops at the engine, so it is real safety for feed and return. The start line is the exception, now stated |
| Fire timing and blast reach were wrong | Fixed |
| Blow the bottle from far away as a short cut | To be tested: it must score worse |
| Nothing interacts after the purge | Improved: aft stay feet now share the hoop with fuel collars. After the purge it is ordinary work, as on every ship |
| Engine half the value makes the rest filler | Fixed: about a third |
| No dimensions, worth, orders, warning | Added |
| Bay lining same as the outside, 41 near Heron's 22, jokey and jargon stencils, BOTTLE INSIDE unclear | Fixed: tile lining, 117, stencils dropped, FUEL VALVE INSIDE |

### Review 2 of 7: engineering, on paper
Fourteen faults. The layout was drawn again.

| Fault found | Answer |
|---|---|
| Freeing the bay floor from below took both lugs and covers off as one body of 5 parts, with no spring | Fixed: the latches hold to the rails, the floor is fixed from inside, and cover and spring are one part. To be tested |
| The ball overlapped the cockpit wall and could not leave its ring | Fixed: no ring. It sits on open rails and lifts out, with clearances worked out |
| The tail hoop trapped the engine | Fixed: the hoop is gone, the engine has its own lugs |
| The seam test and the scripted player cannot reach a hidden valve | Accepted: both must open the cover by real key presses |
| No plate big enough for the plate-cutting tests | Fixed: the cockpit sides are flat plates 2.2 x 1.6, which also carry the race number |
| The yard clamp would grip the engine | Fixed: the backbone runs to z 3.45 |
| "Lug last, seen from the side, is in the way" is mostly false | Fixed: the danger is now stated as the cone the rule really uses |
| Stays covered the band joints | Fixed: at the latches the stays are now more than 1.2 m clear of the cover |
| Sideways gap from latch to collar had no number | Fixed: the collar is now 0.9 m along the ship. That also makes the blade's starting position the wrong one, so turning it matters |
| Stays do not help an engine's push; one beam under the ball would bend | Fixed: three rails carry the push, the stays hold the arms, nose and tail against the turn jets |
| Backbone ran into other parts | Fixed: y -1.5 with risers |
| Rooms too small to enter, top stay across the opening | Fixed: sizes given, top stay lands on the roll hoop behind the seat |
| Few pieces for the far-side tether test | Arm middles are at x 2.0 and jets at 2.7, both sides |
| Weak outline: ball narrower than what is beside it | Fixed: the ball is now the widest part of the hull |
| Pay claim wrong | Fixed: 2700 |

### Review 3 of 7: first build ready to cut
Eleven faults.

| Fault found | Answer |
|---|---|
| "Lines purged. Safe to cut." was false once the drain was cut off its port, and the player could never fix it | Fixed for every ship: the message tells the truth, and stranded lines empty through the cut end in 10 seconds. Tested |
| Both side latches first: the covers jammed together and no spring ever fired | Fixed: the top latch tears and both spring. Tested |
| The fire advice told the player to cut ahead of the fire, which lights the tank sooner. The banner still said to shut a valve once the tank was cooking | Fixed: the advice is one thing that works, and a cooking tank has its own banner |
| At the latch the only advice was to purge, which cannot be done yet | Fixed: "The blade also crosses fuel. R turns it" |
| One level shot can cost both tanks and nearly half the ship | Kept. The words before the shot now name the danger and the key. Fire speed and blast reach are the same on every ship |
| A blast that frees a cover was charged as standing in front of a beam | Fixed and tested |
| "Under load" vanished when aiming at the latch itself | Fixed: it shows on any seam that would free a loaded part |
| "Stand to one side" could put the player in the way | Fixed: the words say "You are in its path" or "You are clear of it", worked out from the same rule that hits. The scripted player that heeds it was hit in 1 shift of 8, against 5 before |
| The purge port was a blank dark box | Fixed: yellow like the Tin Orchard's, with PURGE on three sides |
| The port offered a purge it would refuse, and hid the red warning | Fixed: "Purge, once every red valve is shut", with the warning beside it |
| At the first two cutter levels the blade never reached the collar, so there was no puzzle | Fixed: collar and port moved aft, now 0.5 m from the latch. Tested at all five levels |

Par went from 170 to 200 seconds, double the new fastest scripted shift.

### Review 4 of 7: the whole shift
Fourteen faults. The worst was real: the puzzle could be skipped for full pay.

| Fault found | Answer |
|---|---|
| Shutting one valve and leaving the bay alone scored 706 to 807 and paid every order | Fixed: the feed, drain and start lines now end on the engine, so it needs all three valves shut. The same skip now scores 290 to 584 |
| The engine left with three stays as one piece of 5 and none of them sprang | Fixed: engine and bell are one part, and big pieces stay under load. Tested |
| Springs were lost whenever a lump came off. Four cuts at the backbone killed all eight | Fixed: on this ship a loose piece keeps its load until it is down to 4 parts. Tested over 60 random orders |
| No hazard after 21 seconds | Better: a third tank with its valve inside the cockpit, a purge that everything aft depends on, and springs that last to the end. It is still front-loaded, like every ship with fuel |
| Value lopsided: the ball worth most, the seat worth more than the pump | Fixed: set by hand |
| Work orders came by themselves | Fixed: the stays order is now the start bottle, which is in the bay |
| Best pay a minute in the game | Fixed: worth 2300 and orders 500 |
| Loose arms flew off at 6 m/s | Fixed: one piece is never thrown faster than one spring could |
| Too much small junk | Fixed: the nose went from five plates to one cowl, the clips joined the saddle, the bell joined the engine |
| The cockpit was only passed by | Fixed: a small tank (now the reserve tank), its valve and line are in it |
| The written order of work was not what happens | Fixed: the document now claims only what the ship enforces |
| Pump and bottle brackets hard to see | Pump bracket turned to face the opening. The bottle's is left: it shows once the bottle's valve and line are off |
| Par to be set again | 180 s, double the fastest of eight |
| Vault bay almost unused | Better: the recorder is worth three and a half times as much. It still has two parts |

Also found while fixing: the tank valve could be seen from 6% of the spots around it, because its own collar hid it. Now 72%.

### Review 5 of 7: pictures and sound
Fourteen faults.

| Fault found | Answer |
|---|---|
| FUEL floated off the ball as a flat card | Fixed: lettering is bent round the ball |
| The engine maker's name was cut up by cooling fins | Fixed: it has its own bolted plate outside the fins |
| Stencil gaps in the wrong places made 117 read "1.17'" | Fixed: this ship's lettering is painted, without gaps |
| Standard clamps buried the light parts | Fixed: stays, jets, hoop, screen and nose have brackets under half that length, the rest are a third shorter |
| The springs had no sound of their own | Fixed: stays ring like a struck wire, covers whip like sheet, and two at once are both heard. Built from existing sounds. Not judged by ear |
| The bow was a blunt box, hidden in the menu | Fixed: longer, drooped and narrower, with slots, a tow eye and lamps. It shows in the menu |
| Quilted cloth was flat blue | Fixed: darker, with stitched diamonds |
| Bare metal looked like plaster | Fixed: end walls are brushed steel. The rails keep the common steel surface |
| Still rusty | Fixed on steel, clamps and nozzles |
| The same round spots everywhere | Fixed: much fainter on this ship. Scorch marks were not added |
| Wall names cut up by ribs and hidden | Fixed: placed between two ribs, high enough to clear the seat and lines |
| Nothing on the stays was numbered, jet numbers upside down | Fixed: tags 1 to 6 and upright jet numbers. Arms and covers have none and the document no longer says so |
| The stay's warning band looked like a stray box | Fixed: a striped sleeve on the rod |
| Cut lines emptied in silence | Fixed: they hiss and show gas, with a sound and a line of text at the end |

Par is 225 s after the bracket change, double the new fastest of eight (113 s).

### Review 6 of 7: damage elsewhere
Ships 0 to 4 against the build before this ship: shapes byte for byte the same, one outside and one inside picture of each the same to the pixel, 36 same-seed runs a ship with only the changes named below.

| Fault found | Answer |
|---|---|
| At the biggest interface size the sixth name in the menu sat under the red band | Fixed: the list is set tighter, for all ships. A browser test measures the gap at all four sizes |
| "The cut lines are empty" could be said while they were full, on three ships, and was often never said when true | Fixed: it is said only for lines that ran dry, and waits for a fire to end. Tested on every fuel seam of ships 2, 4 and 5 |
| Someone who finished Winter Assembly before scores were saved did not get this ship | Fixed: the old half-salvage rule covers it |
| Playing once in an old build drops this ship's three records | Not changed: an old build cannot keep what it does not know. Stated in `docs/DESIGN.md` |
| Untrue or missing lines in `docs/DESIGN.md` | Fixed, including the changes that reach older ships |
| Twelve ways to break the ship that no test noticed | Tests added in `tests/linnet.rs`, `tests/systems.rs` and `tests/play.rs`. Any part on any ship without a line in `parts.js` now fails |
| The warning about a loaded part replaced the part's name and bay | Fixed: it stands under them |
| The older ships' browser test no longer opened ships from an old save | Fixed: back to the old save alone |
| `dist/` at this commit is the five-ship build | Rejected: this branch must not commit `dist/`. Run `node build.mjs` after a merge |

Also found while fixing: the scripted player now stands square to a seam, which makes it quicker on Winter Assembly (1085 s with the default seed, 1273 s before). The pars of the first five ships were timed with the older player and are left alone, because changing them would change scores already earned.

### Review 7 of 7: a cold look, as a first-time player and as the owner
The reviewer's verdict was "put it in after named fixes: 1, 2, 3 and 5", with 4 to go in alongside. All five are done.

| Fault found | Answer |
|---|---|
| 1. The pump was joined to no fuel line, and the jet tank fed no jet, on a ship whose lesson is to trace the fuel | Fixed: the start fuel runs through the pump by two lines. The jet tank is now the reserve tank, which feeds the engine, as its line always did. A test follows every tank to the engine and the port |
| 2. A freed stay drifted over 30 m and vanished against the dark | Fixed: loose pieces of this ship slow down sooner. All six settle within 18 m, tested |
| 3. The ship did not carry its name, and the maker's name was hard to read | Fixed: QUICK LINNET under the race number, HALVANE 9 white on violet and larger |
| 4. "Shut a valve in its path" was shown when there was no time to | Fixed for every ship with fuel: under two seconds from a tank the game says to get clear. Tested at every fuel seam |
| 5. A cover that hit the player was called a beam | Fixed: "part", on every ship |
| 6. After the purge, fuel and loaded steel no longer meet | Rejected: that is what a purge is for, and the shift is three minutes long. `docs/DESIGN.md` now says so plainly. The owner may see it differently |
| 7. It opens after the longest ship and pays little | Rejected: the place in the order was set by the task. The owner may see it differently |
| 8. Blurb too long; a sprung stay still said "Under load" in the V view | Fixed |
| 8. A stay cut at one end stays straight and loaded | Rejected: the shared rule for loaded steel on every ship |
| 8. `T.pos` in `tools/scenes.js` reads the wrong numbers | Not changed: a test helper from before this ship, and the tests that use it still find their targets |

Par is 180 s: the fastest of eight now takes 90 s.

Pictures: `docs/shots/ships/quick-linnet/`.
