# Borrowed Iron

Ship index 5. Opens on a score on Winter Assembly. File: `src/ships/borrowed.rs`.

**One line:** a rival breaker's salvage ship, welded from other hulls, with a wreck still in its jaws. Its cutting gas has two sides. The front side can be made safe at once. The hold side's shut-offs are behind loaded steel, so that steel comes out with gas beside it. The engines burn gas from a tank of their own, shut off in the same way, and that waits at the far end of the ship.

## The job
It flies up to a dead ship, bites it, hauls it in with the winch, burns it into pieces and packs the pieces in its hold. Everything follows from that.

| It has to | So it has |
|---|---|
| Creep up to a wreck and stop | Steering pods, two in front and two at the stern |
| Hold a wreck still while it is cut | Two side jaws on a heavy frame round the mouth, and a big overhead boom with a claw |
| Pull the wreck in as it gets shorter | A winch on the roof, a cable over the knee of the boom down to the wreck, a ramp with rollers |
| Cut | Gas to a torch in the elbow of each jaw arm, through a swivel on the hinge pin, and to a torch rack in the hold |
| Carry what it cut | A tall hold behind the mouth. Scrap comes in through the mouth, over the rollers |
| Stop the load shifting | A stack brace: a wide pad pressed down on the stack from two beams across the open hatch |
| Push a mass that is never in the middle | Three engines that do not match: one long one low on the right, held by stretched stays, and two short ones on the left |
| See the bite | A cockpit cut off a courier and welded on over the mouth |

## The yard it belongs to
**Harrow Slip**, a competing breaker's yard. It never makes a part it can cut off something else. Shown only by:
- plates from other hulls side by side: tug ochre, courier white, liner red, hauler green, survey grey, bare rust. Cut-off lettering from the old hulls (`RVICE`, `LINE 4`, `NO ST`)
- a rough yard stencil in white, `HARROW SLIP`, sprayed on the biggest plate each side, and `HS-9`
- join straps: heavy plates bolted across the line where the square left half meets the rounded right half
- pairs that do not match: jaws, engines, tanks
- a lining of bare primed metal and odd squares of other ships' lining, in no order

## Hazards
Only two, both already in the game.
- **Loaded steel** (yellow and black band): two jaw arms, the boom arm, the tow cable, the stack brace, two engine stays.
- **Fuel (ready mixed cutting gas):** four tanks and three systems. A front side and a hold side with a cross valve between them and a port each, and the engines' own gas at the stern with its own port.

### What it teaches: make one side safe and work there while the other is still live
| | Front side | Hold side |
|---|---|---|
| Feeds | Both jaw arms | Torch rack in the hold |
| Tanks | Tank 1, outside on the right, valve in plain sight | Tank 2, outside on the left. Tank 3, in the hold |
| What hides the valves | Nothing | Tank 2: the skirt plate on the left jaw arm, which keeps scrap off the valve while the jaw is shut. Tank 3: the pad of the stack brace lies over its locker |
| Purge port | On the head beam over the mouth | In the hold, on the left wall |

The third system is not joined to these two. Tank 4 hangs on the stern wall and feeds the three engines. Its valve sits in a box behind a guard plate on the upper engine stay, and its only port is in the machine room, on the other side of the stern wall. From the port a line goes on to a blanked fitting on the hold wall. So the stern cannot come off, whole or in pieces, until a joint in this gas system is cut.

The cross valve is on the roof, at the open back of the cockpit.

### How the two hazards affect each other
1. **The left jaw arm is fed by the front side and hides a valve of the hold side.** Its gas swivel is a real gas joint and has to be cut to free the arm. So the front side must be purged first, and that cannot be done while the hold side feeds it, and the hold side cannot be shut off until the arm is gone. The cross valve is the only clean way through. Without it: a cut gas joint, 20 safety, and a fire that runs through the open cross valve to tanks 2 and 3.
2. **The hold side stays live beside loaded clamps.** A collar of the hold side stands beside the left hinge clamp. Another is under the left clamp of the stack brace, and one is behind its right clamp. Beside, under and behind need different blades: upright, flat, upright. There is no single habit that works. A careful player can also take the brace off together with its two beams, at four cuts instead of two, with no gas beside them. That is a fair way round.
3. **Where to be.** The brace leaves straight up through the hatch, which is the way in. Its clamps are seen best from inside, so the player has to go past it and get beside or below. The jaw arms go outward, where their hinge clamps face.
4. **It comes back at the end.** Taking the stern apart from outside, a shot through the stern wall or past an engine can reach a full line, and cutting the last section loose sets a live tank adrift.
5. **What a mistake costs changes as the work goes on.** With tank 2 shut, a fire in the hold can reach only tank 3, which is under the player.

### Loaded pieces, checked against the rule in `systems.rs`
A piece springs when it leaves the ship in a group of four parts or fewer, straight out from the ship's long axis. It hits a player within 4 m of its middle who is on the side it goes to.

In a bigger group it loses its load without a kick. That is a hole in the shared rule, on every ship: cut the clamps between the hull and its keel first, and the whole hull comes off in one lump with every loaded piece in it made harmless. Clamps needed: Mudlark 3, Paper Heron 3, Tin Orchard 12, Quiet Thunder 2, Winter Assembly 2, Borrowed Iron 5. It was there before this ship and is not changed here, because the change would alter how the other five play.

| Piece | Goes | What can leave with it |
|---|---|---|
| Left jaw arm, right jaw arm | Outward, to its own side | Claw, ram: 3 |
| Boom arm | Up | Claw, ram, cable: 4 |
| Tow cable | Up | Alone, or with the boom |
| Stack brace | Straight up. Nothing is over it: the beams stand outside the pad | Alone |
| Engine stays, the upper one with the guard plate | Out to the right | Alone |

If the wreck is cut off the ramp first, the cable goes slack and leaves with it without a kick. That is right: nothing is holding against the pull any more.

### Why the gas cannot be skipped
The lines are copper and go to the Vault. The tanks and valves go to the Workshop. Joined together they cannot all be paid for, and they are joined by gas collars, so the lines have to be cleared before they are cut. A scripted player who never touches the gas and throws the whole system into one bay is in `tests/play.rs`: under 90 percent of the ship and under 880 points, against 900 and up for the proper order.

### Every hold on the pieces that matter
| Piece | Holds |
|---|---|
| Left and right jaw arm | Two hinge clamps to the post, one in front with hold-side gas beside it on the left, one on the outer face where the arm springs; ram, gas swivel (front side) |
| Stack brace | One clamp at each end of its top bar, to the hatch beams. The pad only presses |
| Valve box, tank 2 | One clamp to the tank, inside the box |
| Gas locker, tank 3 | Clamps to the floor and the tank, inside the locker |
| Upper engine stay | One clamp to the stern wall, one to the long engine with its gas collar beside it |
| Valve box, tank 4 | One clamp to the valve, inside the box |

The boxes are closed on every other side, cannot be split, and their own clamps are inside, so they do not come away before the loaded piece does. A test cuts every other clamp on the ship that is not a gas joint, takes away every plate and beam that can be split, and still finds no line of sight to any of the three valves.

## Order of work
1. Right side: shut tank 1.
2. Roof, behind the cockpit: shut the cross valve.
3. Head beam: purge the front side.
4. Left jaw arm: ram, gas swivel, then the hinge with the blade upright, from above or behind. Tether it before it drifts off. Shut tank 2 in the box behind its skirt.
5. Hold: under the hatch, beside the stack. Free the brace, one end with the blade flat, the other upright, and tether it. Shut tank 3 in the locker below it.
6. Hold, left wall: purge the hold side. Nothing forward of the machine room burns now.
7. Right jaw arm, cable, boom. Pull the wreck off the ramp.
8. Cargo, cockpit, forward plates. Keep the blade off the machine room: its clamps hold the stern on.
9. Stern: free the upper engine stay, shut tank 4 behind it, go into the machine room and purge the engine gas.
10. Lower stay, engines, machine room. Keel last.

**Getting stuck:** if the front or hold port is cut off early, the other one does the job through the open cross valve. The stern has only one. If both are gone the lines can only be burnt out. With tanks still open that also costs tanks and what stands near them, about a fifth of the ship. The shift can still be finished, but not well.

## Shape and size
z runs from the wreck's nose (-14.6) to the engine bells (+14). About 29 m, against 36 m for Tin Orchard. From behind and from the side the boom is what is seen: it rises from the middle of the roof to 6 m, bends at a knee and comes down in front of the mouth like a scorpion's tail. The side jaws stand out past the hull at two different heights. The hull itself is lopsided.

| Piece | Where (x, y, z in metres) |
|---|---|
| Keel beam, two lengths, inside the belly under the floor | x 0, y -1.65, z -6.5 to 8.2 |
| Hull corners, as shares of 3.0 wide and 2.2 tall | (.45, 1) (1, .5) (1, -.7) (.75, -1) (-1, -1) (-1, 1) |
| Hold, 3 sections. Machine room, 1 section | z -6.4, -2.6, 1.0, 4.4, and 8.2 |
| Hatch, open | z -2.6 to 1.0, between two hatch beams at x ±1.8 |
| Mouth frame: sill, two posts, head beam | z -6.85 |
| Ramp and rollers | z -7.2 to -11.6, on the keel |
| Side jaws | hinges x ±3.95 z -7.2, elbows x ±5.9 z -9.9, teeth on the wreck at z -12.6 |
| Boom | foot on the roof z -3.2, knee y 6.2 z -7.7, claw down to the wreck |
| Wreck, six-sided, 3.5 m wide, tilted | z -14.6 to -9.9 |
| Cockpit, open at the back | left side of the roof, z -6.3 to -3.6 |
| Tanks 1 and 2 | outside right and left, behind the mouth posts |
| Tank 4, its valve box and the engine lines | right half of the stern wall, over the long engine, z 8.3 to 11 |
| Tank 3 in its locker between two plate stacks, brace over all three | hold floor under the hatch |

The walls across the hull have their own left and right widths, because the hull tools in `mod.rs` only draw even ones. Exact positions are in `src/ships/borrowed.rs`; `tests/structure.rs` checks that nothing sits inside anything else.

## Rooms
| Room | What is in it | Why go in | Lining |
|---|---|---|---|
| Cockpit | Console, seat. Open at the back, where the cross valve is | The cross valve, and Workshop goods | Courier's quilted cloth, still in place |
| Hold | Taken engine, taken wing, plate stacks, crates, drum of copper, gas locker under its brace, torch rack. One side plate is missing, so freed pieces can come out | Tank 3, the hold side's port | Bare primed plate and odd squares of other linings |
| Machine room | Generator, nitrogen bottles, the stern's purge port, winch pump, water tank. Doorway from the hold | The only port for the engine gas | Foil |

No air in any room: it is worked in suits, with the mouth and hatch open to space.

## Names
Searched on 2026-12-27. A search shows what was found, not that a name is unused.

| Name | Searched | Found |
|---|---|---|
| Borrowed Iron | web, with "video game", "spaceship", "novel"; with "Steam game"; with "tabletop RPG", "board game", "itch.io", "album", "book" | No match for the phrase. Near names on Steam: Old Iron, Ironweld, Iron Danger, Ironcast |
| Harrow Slip | web, with "company", "shipyard", "game"; with "science fiction", "tabletop", "Steam", "breaking yard", "salvage" | No match for the phrase. Real shipbuilders with nearby sounds: Yarrow, Barrow |
| Marl Slip, Rag Harvest, Hungry Magpie, Second Helping | web, with "game", "ship", "shipyard" | No match. Not used |

## Shared lines touched
- `src/systems.rs`: purging starts from the port that was pressed, and the message no longer says every line is safe while gas is left behind a shut valve. Ships with one port and one side are purged as before, except that letting a tank back in now stops the purge.
- `src/ships/mod.rs`: module line, build arm, last entry of `SHIPS`, `PAR` and `JOBS`, five loaded names, three part styles.
- `src/sim.rs`: ship count, the score on Winter Assembly that opens this ship (700).
- `src/lib.rs`, `web/src/main.js`: sixth place in the menu, scores and saves. Three numbers are added at the end of the second save string, so old saves load as they are.
- `web/src/models.js`: three part models (cable, jaw, ram), this ship's lining and colours. `web/src/parts.js`: part lines and stencils.
- For every ship, from review 5: `web/src/models.js` (stencils and fittings are placed by the uncut plate and trimmed by the cut), `src/ships/mod.rs`, `src/sim.rs`, `src/systems.rs`, `web/src/audio.js` (tanks ring hollow, loaded pieces knock with their own material, a loose cable whips).
- `web/src/ui.js`, `src/lib.rs`, `src/systems.rs`, words for every ship: a valve's prompt uses the part's own name; a clamp that holds a loaded piece says so (before, only the piece itself did); a port that is still fed asks for the valves between it and the tank. A purge now stops if a tank is let back in.
- `web/style.css`: ship names in the menu are a little smaller, because six did not fit at the Big size.
- From reviews 6 and 7, for every ship: `src/lib.rs` (an unreadable save field keeps its place), `web/src/main.js` (`lw-six`), `src/systems.rs` (a port offers itself only while it can reach fuel, `piece` for `beam` in two lines), `tools/scenes.js` (where a part is).
- Tests and tools: loops run over six ships; the scripted player has the two-sided order for this ship only.
- `examples/bench.rs`: it did not open the ships it measured, so it timed Mudlark five times. Fixed, because the size of this ship had to be measured.

## Review log
### Review 1, idea on paper
| Fault | Result |
|---|---|
| The jack did not really guard valve 3 | Fixed. The brace is the locker's lid, in several pieces that cannot be split, and covers the valve by itself |
| Jaws too long to hurt anyone at the hinge | Fixed. Each jaw is an arm and a claw; the arm's middle is 2.6 m from its clamps |
| Freeing the wreck with the jaws discharged the load silently | Fixed. Nothing loaded is clamped to the wreck; no group in the table is over four parts |
| Gas hoses kept the "quick" jaw attached | Fixed. Every hold is listed; one bracket lets the hose go |
| The jack sprang into the wall, not up | Fixed. It stands on the centre line above the axis. All directions are in the table |
| The two hazards met once | Fixed. Three places, two of them needed to reach a valve |
| A blast freeing a jaw is a penalty, not play | Agreed. No longer claimed as a feature |
| Fuel system the same as Tin Orchard's | Fixed. Two sides, a cross valve, a port each, two hidden valves |
| No new skill named, too soft after Winter Assembly | Skill named: isolate one side and work beside the live one. The damage from a loaded piece stays at the game's own figure, because changing it changes Mudlark |
| The wedged door was a story and hard to believe | Fixed. The brace and the jaw heel cover the valves as part of their own work |
| Loaded names, warning, jobs and pay missing | Names are in the table. The band is drawn on the first piece of a part, so the arm's main girder is listed first. Warning, jobs and pay are set with the build |

### Review 2, engineering on paper
| Fault | Result |
|---|---|
| The cross valve did not matter | Fixed. The left arm carries a front-side gas joint and hides a hold-side valve, so the cross valve is the only clean way through |
| A torch at the elbow could hold the arm on, or make the group too big | Fixed. The torch is part of the arm; the gas joint is at the hinge and is listed |
| Locker and valve box could be dragged from under their lids | Fixed. Their own clamps are inside. The planned test is the stronger one the reviewer asked for |
| The brace would hit the hatch beam and braced nothing | Fixed. Two beams, outside the pad. The pad lies on two plate stacks and the locker |
| Could not haul, load or steer | Fixed. The cable pulls the wreck, scrap comes in over the rollers, four steering pods |
| The jaw heel moved the wrong way | Fixed. A skirt forward of the hinge, on the arm, which swings out with it |
| Reads as Mudlark from the menu | Fixed on paper: the two-legged winch frame is gone, an arched boom takes its place, jaws are wider and at two heights. To be judged on pictures in review 5 |
| Lopsided hull does not fit the hull tools | Fixed. Corners listed, own cross walls, join straps |
| Three decisions were one | Fixed. Beside, under and behind. The winch-feet place is dropped |
| Loaded steel can be ignored from more than 4 m | Partly rejected. It is the game's rule on every ship and changing it changes four others. The brace is the exception: its clamps are inside the hold |
| Rooms with no purpose, nothing to decide at the stern | Fixed. Each room holds one step of the job; the engine stays are loaded |
| Positions missing | They are in the source file, checked by the overlap test |

### Review 3, first playable
The reviewer played it with its own scripts. Verdict: no.

| Fault | Result |
|---|---|
| The gas could be skipped for 1000 points: the whole live system came away as one piece for one bay | Fixed. Lines are copper and go to the Vault. A scripted player who skips the gas is now a test and has to score under 880 |
| Valve 3 could be reached by splitting the keel and floor under it | Fixed. The locker has a floor. The test now takes away everything that can be split |
| The jaw arm could not hit anyone at its hinge | Fixed. A second hinge clamp on the outer face, and the arm's middle is nearer its heavy hinge. A test counts, for all seven loaded pieces, how many firing spots are in the way and how many are not |
| The load warning was missing on the clamp itself | Fixed for every ship, on the line that is already there |
| One careless cut costs a fifth of the ship | Kept. It is what the ship is about. The text on getting stuck was wrong and is corrected |
| Words: tank 1 missing from the menu, "every red valve", "fuel valve" for a gas valve | Fixed |
| The brace can be taken off with its beams, away from the gas | Accepted and written down. It costs two more cuts |
| A purge kept going after a valve was opened again | Fixed for every ship |
| Tests that proved less than they said | Two made stronger, two added |

Not on this ship: Tin Orchard's gas system is also one piece for one bay, so it probably has the same way round. Not checked and not changed.

### Review 4, whole shift
The reviewer timed all eight scripted shifts here, on Tin Orchard and on Winter Assembly. Verdict: no.

| Fault | Result |
|---|---|
| The last gas was gone in the first tenth of the shift, and the stern asked nothing | Fixed. The engines have their own gas: tank 4, a valve behind the upper engine stay, a port in the machine room. It cannot be reached through the cross valve |
| The machine room had no necessary use | Fixed. It holds the only port for the engine gas. The hold side's port moved into the hold |
| Par was wrong by its own rule | Fixed. Fastest of eight 7:48, par 15:35 (set again in review 5) |
| Too much pay for its length | Fixed. 11,000 marks and smaller jobs: about 1,400 a minute at the fastest, as Quiet Thunder |
| Freed loaded pieces drift far and cost a long flight | Fixed in the order of work: tether them at once. The scripted player does the same |
| Pieces jammed in the closed rear half of the hold | Fixed. One side plate of the hold is missing |
| Clamps under the taken engine and on the desk could hardly be shot | Fixed. Moved to where they can be seen |
| Dull small pieces | Cockpit has six sides instead of eight, three patches are gone |
| The start faced the stern, away from the first job | Fixed. The shift starts ahead of the mouth, on tank 1's side |
| All three jobs come without trying | Same as on the other ships. Losing nothing now asks for clean gas work at both ends |

### Review 5, looks and sound
The reviewer took pictures from all sides, beside the five other ships and in Low quality. Verdict: no.

| Fault | Result |
|---|---|
| Jaw teeth and boom tooth stopped 0.3 to 0.8 m short of the wreck | Fixed. All four tips touch solid plate or frame |
| The winch rope was a painted stick that ended in the air; the tow cable hung from a clamp | Fixed. One line of twisted steel from the drum, over a grooved wheel on the boom's knee, down to the wreck |
| The left side was eight equal squares in eight colours | Fixed. Four donor hulls: ochre, white with one red stripe over both plates, rust and grey below, green. Three more doubler plates, all set crooked |
| Lettering vanished or appeared when a plate was cut | Fixed for all ships. The uncut plate decides what goes where, and a cut trims the paint |
| Engine stays looked like tangled wire | Fixed. Round rod, turnbuckle, forked ends |
| Open wedge at every claw bend | Fixed with a knuckle at each |
| Join straps lay beside the join | Fixed. Bent over the edge, clamped to roof and shoulder |
| Engines looked like one engine | Fixed. Own collar colours, one longer and narrower bell |
| Lettering half hidden by pods, patches, tank and port | Fixed by moving or removing |
| The wreck and the cockpit carried this yard's stencils | Fixed |
| Taken wing a blank slab, plate stacks like bricks | Fixed. Tapered, numbered wing with a red tip and torn ribs. Thirteen thin sheets a stack |
| Stern edge flickered | Fixed. The wall sits 0.02 m inside the plates |
| A snapping cable and a tank both sounded like a flat panel | Fixed. Loaded pieces knock with their own material, the cable adds a whip, tanks ring hollow on every ship |
| A freed cable stays straight | Rejected. Parts are rigid in this game, and a soft rope would be a new system |
| The title covers the engines in the menu | Rejected. All six ships share one menu camera, and moving it is a change to the other five |

Sound was checked by reading the code only. Nobody has listened to it.

The scripted player now cuts the small boxed valves out while the ship still holds them, and clears the stern gas at about 40 percent, before the stern is cut loose. It used to do both last, chase tumbling valves for minutes and sometimes burn. All eight shifts end at 100 percent with no gas accident: 9:03 to 12:54. Par 18:05, about 1,200 marks a minute at the fastest.

### Review 6, damage elsewhere
The reviewer compared this version with the one before the ship: 17 save strings both ways, five views of each old ship, 2,419 lines of rules output, eight seeds, and deliberate breaks to see which tests notice. Verdict: safe to put beside the other ships. Pay, par, jobs and scores of the old five are the same.

| Fault | Result |
|---|---|
| Opening an older build wiped this ship's score, salvage and jobs | Fixed. The three numbers are kept a second time under `lw-six` and put back |
| Nineteen promises had no test that could fail | Fixed. Three new native tests and seven new browser checks. Each break was made again and each one goes red |
| The triangle budget was measured on Winter Assembly only | Fixed. `presets` measures both. Rope strands and sheet edges are left out at Low |
| The step time given was for an untouched ship | Fixed. `examples/bench.rs` and `docs/DESIGN.md` have a figure for a shift under way |
| One unreadable field in a save moved all later ones | Fixed. It counts as nothing and keeps its place |
| Small wrong words in this page, a comment in the wrong place, a style set twice | Fixed |
| The README picture shows five names in the menu | Rejected for now. It is a picture of Quiet Thunder, and it needs one new picture when it is settled which ships go in |
| A hand-made save can open this ship | Rejected. No build of the game writes such a save |

Triangles a frame on average from outside, this ship: Low 0.86 M, Medium 1.40 M, High 1.64 M, Ultra 1.64 M. Winter Assembly: 1.10, 1.42, 2.06, 2.06 M. Up to 2.0 M at High from close views of this ship.

### Review 7, a cold look as a first-time player and as the owner
The reviewer played from the screen alone, first in order and then wrong on purpose. Verdict: not today, because the stern could be sold with its gas live; yes once the first four faults were dealt with.

| Fault | Result |
|---|---|
| Ten plain clamps freed the whole stern with its gas live, and it sold for a profit | Fixed. The gas line runs on from the port to a fitting on the hold wall, so a gas joint has to be cut. A test cuts every plain clamp aft of the hold wall and finds the engines still held |
| Cutting the stern loose first took the load out of both stays, with no word | Fixed at the stern by the same line, with a test. Not fixed in the shared rule: see "Loaded pieces" above |
| The first order says "tank 1" and no tank had a number | Fixed. GAS 1 to GAS 4 are painted on the tanks, on four sides |
| A finished port still offered to purge | Fixed for every ship. A port offers itself only while a line it can reach holds fuel |
| The message after a kick said "beam" for a jaw, a cable or a stay | Fixed. It says "piece", also on the pay slip |
| `T.pos` in `tools/scenes.js` read a part's turn as its place | Fixed. All browser tests were run again and pass |
| Nothing outside says that the stern port is inside | Fixed. PORT INSIDE is painted on the stern wall above the pipe that goes in |

After these changes the eight scripted shifts take 8:34 to 13:42, all complete, with no gas accident, and score 950 to 1000. So par went from 18:05 to 17:10. A scripted shift that does everything right but leaves the stern gas alone sells 96 percent and scores 789 to 940. One that never touches any gas scores 613 to 815. Both were measured before par was lowered, so they are now a little lower.

## Pictures
In `docs/shots/ships/borrowed-iron/`: `menu`, `outside-front`, `outside-stern`, `inside-hold`, `inside-machine-room`, `hazard-gas-fire`. Taken from the built game at Ultra.
