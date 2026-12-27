# Borrowed Iron

Ship index 5. Opens on a score on Winter Assembly. File: `src/ships/borrowed.rs`.

**One line:** a rival breaker's salvage ship, welded from other hulls, with a wreck still in its jaws. Its gas has two sides. One can be made safe at once; the other's shut-offs are behind loaded steel, so that steel comes out with the gas on.

## The job
It flies up to a dead ship, bites the end of it, hauls it in with the winch, burns it into pieces and packs the pieces in its hold. Everything follows from that.

| It has to | So it has |
|---|---|
| Hold a wreck still while it is cut | Two side jaws and a top jaw on a heavy frame round the mouth, each shut by a ram |
| Pull the wreck in as it gets shorter | A winch on two legs that lean out over the mouth, a taut tow cable, a feed ramp with rollers |
| Cut | A torch at the elbow of each side jaw, fed with ready mixed gas through a hose along the arm |
| Carry what it cut | A tall square-sided hold behind the mouth, an open hatch in its roof |
| Shift a mass that is never in the middle | Three engines that do not match: one long one low on the right, a pair of short ones on the left |
| See the bite | A cockpit cut off a courier and welded on over the mouth |

## The yard it belongs to
**Harrow Slip**, a competing breaker's yard. It never makes a part it can cut off something else. Shown only by:
- plates from other hulls side by side: tug ochre, courier white, liner red, hauler green, survey grey, bare rust. Cut-off lettering from the old hulls (`RVICE`, `LINE 4`, `NO ST`)
- a rough yard stencil in white, `HARROW SLIP`, sprayed on the biggest plate each side, and `HS-9`
- patch plates welded over joins instead of a new skin
- the hull itself is two hulls: the left half is a square container hull, the right half a rounded freighter hull, joined down the middle
- pairs that do not match: jaws, engines, tanks
- a lining of bare primed metal and odd squares of other ships' lining, in no order

## Hazards
Only two, both already in the game.
- **Loaded steel** (yellow and black band): two jaw arms, the top jaw, two winch legs, the tow cable, the stack brace in the hold.
- **Fuel (ready mixed cutting gas):** three tanks, two gas sides, a cross valve between them, a purge port on each side.

### What it teaches: work on one side while the other is still live
| | Left side | Right side |
|---|---|---|
| Tanks | Tank 1, outside, valve in plain sight | Tank 2, outside. Tank 3, in the hold |
| What hides the valves | Nothing | Tank 2: the heel of the right jaw arm covers its valve box while the jaw is shut. Tank 3: the pad of the stack brace is the lid of its locker |
| Steel beside it | Left jaw arm | Right jaw arm, stack brace, both winch legs |
| Purge port | On the head beam | On the roof |

The cross valve sits on the head beam. Shut tank 1 and the cross valve and the left side can be purged and worked safely, while the right side stays full. The right side cannot be made safe until two pieces of loaded steel have been cut out beside full gas lines. A player who shuts every valve they can see and presses purge on the right is refused.

### How the two hazards affect each other
1. **Steel hides the gas valves.** Two of the three tank valves open up only when a loaded piece comes out. That steel has to be cut with the gas still on. The jaw arm and the brace each cover a valve because of what they are for: the jaw stands open when the ship is not working, and the brace is what keeps the locker shut and the stack still.
2. **Gas runs past the clamps.** At the right jaw hinge, at the stack brace and between the winch feet a gas collar is close enough for a straight blade to take both. Turned a quarter, the blade clears it. Three separate places, one decision each: which way to lay the blade, and from where.
3. **The way out of one hazard is in the way of the other.** The place with the best view of the clamp is in front of the steel. The place out of its way looks along the gas line.
4. **The cross valve limits a mistake.** Left open, a fire on the right runs to every tank. Shut, it stops there.
5. **Purging early is slower and safer.** Freeing the winch legs before the last purge clears the way sooner. After it, one sweep takes both feet.

A tank that blows also tears the seams within 4.4 m, so it can let a jaw go. That is what the game already does, not a selling point.

### Loaded pieces, checked against the rule in `systems.rs`
A piece springs when it leaves the ship in a group of four parts or fewer, straight out from the ship's long axis. It hits a player within 4 m of its middle who is on the side it goes to.

| Piece | Middle (x, y, z) | Furthest clamp from the middle | Goes | What can leave with it |
|---|---|---|---|---|
| Left jaw arm | -4.5, 0, -9.2 | 2.6 m | Out to the left | Claw, ram, hose: 4 |
| Right jaw arm | 4.5, 0.1, -9.2 | 2.6 m | Out to the right | Claw, ram, hose: 4 |
| Top jaw | -0.9, 3.2, -10 | 2.9 m | Up | Ram: 2 |
| Winch legs | -0.1 and 0.9, 3.5, -6.1 | 2 m | Up | Each other, sheave beam, cable: 4 |
| Tow cable | 1.6, 1.4, -9.1 | 3.4 m | Up and right | Alone, or with the winch frame: 4 |
| Stack brace | 0, 0.5, -0.8 | 2.2 m | Straight up, out of the hatch | Alone, or with the hatch beam: 2 |

The jaws bite the wreck but are not clamped to it. The cable straps the wreck down and is made fast to the ramp, not to the wreck. So no order of cutting carries a loaded piece away inside a big lump, unless the player first cuts the mount it stands on out of the hull.

### Every hold on the pieces that matter
| Piece | Holds | With the gas on |
|---|---|---|
| Jaw arm | Hinge clamp to the post, ram clamp, one bracket to its gas hose | Cut those three. The hose stays on its collar and the gas stays in |
| Stack brace | Two clamps to the hatch beam, one to the locker | Cut those three |
| Winch leg | Foot clamp to the roof, head clamp to the sheave beam | Cut either |

Several convex pieces make up the brace, the locker, the jaw arm and the valve box, so a shot cannot split them. A test looks for a line of sight to each hidden valve from outside and in, with every skin plate taken away.

## Order of work
1. Shut tank 1 and the cross valve. Purge the left side.
2. Free the left jaw arm, which is the right one without the gas. Stand above, below or behind it, not outside it.
3. Free the right jaw arm the same way, with the gas on. Turn the blade so it misses the collar. The valve box is behind its heel. Shut tank 2.
4. Go in by the hatch and get under the pad's edge. Free the stack brace from beside or below. It leaves through the hatch. Shut tank 3 in the locker.
5. Purge the right side. The whole ship is safe from fire.
6. Top jaw, cable, winch. Pull the wreck off the ramp.
7. Cockpit, cargo through the mouth and hatch, plates, machine room, engines. Keel last.

A quicker, riskier order leaves the cross valve open, frees both arms and the brace first and purges once.

## Shape and size
z runs from the jaw tips (-15) to the engine bells (+14). About 29 m, against 36 m for Tin Orchard. Seen from the front or above it is a pair of open pincers on a lopsided box; no other ship has a mouth, and none is lopsided.

| Piece | Where (x, y, z in metres) |
|---|---|
| Keel beam, two lengths, under the belly | x 0, y -2.4, z -10.4 to 8.2 |
| Hold hull, 3 sections, seven corners, 6 m wide, 4.4 m tall | z -6.4, -2.6, 1.0, 4.4 |
| Machine room, 1 section | z 4.4 to 8.2 |
| Roof hatch, left open, crossed by the hatch beam | z -2.6 to 1.0 |
| Mouth frame: sill, two posts, head beam | z -6.85 |
| Feed ramp, two rollers, cable cleat | z -7.2 to -11.6, on the keel |
| Side jaws: arm from the post to an elbow, claw from the elbow to the tip | hinges x ±3.9, elbows x ±4.9 z -11.4, tips x ±1.6 |
| Top jaw | hinge on the head beam, x -0.9, tip z -13 |
| Wreck, a six-sided bow section, tilted, on the ramp | z -14.2 to -9.8 |
| Winch drum, two legs leaning forward, sheave beam | right of the middle of the roof, beam at y 4.7, z -7.6 |
| Cockpit | left side of the roof, over the mouth, turned slightly in |
| Tanks 1 and 2 | outside the left and right walls behind the mouth posts, z -5.9 to -2.2 |
| Tank 3 in its locker, stack brace over it | on the hold floor under the hatch, z -2.2 to 0.6 |
| Engines | long one low right, two short ones on the left, z 8.6 to 14 |

## Rooms
| Room | What is in it | Lining |
|---|---|---|
| Cockpit | Console, seat, locker. Way in from behind, off the roof | Courier's quilted cloth, still in place |
| Hold | Taken engine, taken wing, plate stack, crates, drum of copper, gas locker under its brace, torch rack | Bare primed plate and odd squares of other linings |
| Machine room | Generator, winch pump, water tank, bunk | Foil |

No air in any room. The mouth and hatch are open to space.

## Names
Searched on 2026-12-27. A search shows what was found, not that a name is unused.

| Name | Searched | Found |
|---|---|---|
| Borrowed Iron | web, with "video game", "spaceship", "novel"; with "Steam game"; with "tabletop RPG", "board game", "itch.io", "album", "book" | No match for the phrase. Near names on Steam: Old Iron, Ironweld, Iron Danger, Ironcast |
| Harrow Slip | web, with "company", "shipyard", "game"; with "science fiction", "tabletop", "Steam", "breaking yard", "salvage" | No match for the phrase. Real shipbuilders with nearby sounds: Yarrow, Barrow |
| Marl Slip, Rag Harvest, Hungry Magpie, Second Helping | web, with "game", "ship", "shipyard" | No match. Not used |

## Shared lines touched
- `src/systems.rs`: purging starts from the port that was pressed, and the message no longer says every line is safe while gas is left behind a shut valve. Ships with one port and one side behave as before.
- The rest is filled in as it changes.

## Review log
### Review 1, idea on paper
| Fault | Result |
|---|---|
| The jack did not really guard valve 3 | Fixed. The brace is the locker's lid, in several pieces that cannot be split, and covers the valve by itself |
| Jaws too long to hurt anyone at the hinge | Fixed. Each jaw is an arm and a claw; the arm's middle is 2.6 m from its clamps |
| Freeing the wreck with the jaws discharged the load silently | Fixed. Nothing loaded is clamped to the wreck; no group is over four parts |
| Gas hoses kept the "quick" jaw attached | Fixed. Every hold is listed; one bracket lets the hose go |
| The jack sprang into the wall, not up | Fixed. It stands on the centre line above the axis. All directions are in the table |
| The two hazards met once | Fixed. Three places, two of them needed to reach a valve |
| A blast freeing a jaw is a penalty, not play | Agreed. No longer claimed as a feature |
| Fuel system the same as Tin Orchard's | Fixed. Two sides, a cross valve, a port each, two hidden valves |
| No new skill named, too soft after Winter Assembly | Skill named: isolate one side and work beside the live one. The damage from a loaded piece stays at the game's own figure, because changing it changes Mudlark |
| The wedged door was a story and hard to believe | Fixed. The brace and the jaw heel cover the valves as part of their own work |
| Loaded names, warning, jobs and pay missing | Names are in the table. The band is drawn on the first piece of a part, so the arm's main girder is listed first. Warning, jobs and pay are set with the build |
