# Unrung Bell, a flying bell foundry

A bell foundry. Large, and the only ship that stands up. New hazard: **molten metal**.
Status: ready to cut. All seven reviews done. Source: `src/ships/unrung.rs` and `src/melt.rs`. Its own tests: `tests/melt.rs`. Pictures in `docs/shots/ships/unrung-bell/`. 225 parts and 469 seams. Eight scripted shifts with seamless welds and the cutter that closes on one seam took 897 to 1163 s, with 96 to 100% salvaged and scores from 856 to 1000 against a par that was still too long. Par is double the fastest: 1795 s. Nobody has listened to its sounds, played it as a real newcomer or measured it on a real graphics card.

It was the sixth ship when it was built, so the notes below compare it with five others and count parts, seams and times as they were then. It is number 13 now, and the cutter closes on one seam at a time.

## The job
Engine bells burn out. A ship with a dead bell far from a dock cannot fly to a foundry, so the foundry flies to it. The Unrung Bell takes the burnt bell and scrap copper aboard, melts it, and casts a new bell.

A furnace like this is kept hot between jobs, because cooling cracks its lining. So it came into the yard on its own batteries, still holding metal. **The breaker's job is to drain it before taking it apart,** as in a real furnace demolition. Nobody is asked to finish the dead ship's last casting. The metal goes into plain ingots, "pigs", and to the Vault.

## The drive, and why it stands up
Four slow argon engines at the foot push along the length of the ship. Under that gentle push "down" is towards the engines, so the ship is built like a blast furnace: levels stacked over each other, each doing one step of the job.

- The furnace hangs in the open upper frame, above the holding pot, so that metal ran down under way.
- The frame is open on four sides because a furnace house has to shed heat and let a spill out, not hold either in.
- The crew live above the furnace, so nothing that spills can fall on them. A heat shield lies between.
- The plant and batteries sit below everything, near the engines.
- **Energy.** A sealed core pack drove the generator. It was lifted out at the dock, as it would be before any ship goes to a breaker. What is left is batteries, and they can only hold the heat, not melt a new charge.
- **Waste heat** goes to four radiator panels beside the plant room.
- Argon feeds the engines and covers the melt. It does not burn.

**Why metal comes out in free fall.** The windings do not only heat, they stir. The stirred metal is thrown to the wall and the gas gathers in the middle, so a hole in the side meets metal, not gas. About a third of an atmosphere of argon then pushes it out through a hand-sized hole at a few metres a second.

## Silhouette
A blast furnace that flies. An open square frame with a glowing furnace in it, a skip track slanting up one side from foot to top, a hoist rail with a finished engine bell on the other side, wide radiator fins low down, and a blunt boxy crew house on top with a glazed cab hanging off its front edge. It is lopsided on purpose: each side does a different job. The five other ships all lie along the ground plane: a stubby tug, a winged plane, a long truss, a cylinder in a ring, a liner with spires.

## Layout
World heights in metres, y up. The frame is 4.6 m square and the ship about 26 m tall.

| Height | What | Contents |
|---|---|---|
| 10 to 13 | Roof | Mast, water tank, hoist winch |
| 6.9 to 10 | Crew house, 101 kPa | Bunks, table, lockers, air scrubber. Stern door onto the ladder. With no separate airlock, the crew suit up and let the house down |
| 7 to 9.6, front | Pour cab, 101 kPa | Glazed nose, sides and floor, over the front of the furnace. Desk, seat, door to the crew house |
| 6.8 | Heat shield | Flush with the frame at the front, so the cab can see past it |
| 0.6 to 6.6 | Furnace level, open | Furnace, eight flat sides, 0.9 m from middle to side, 3.2 m tall. Three live winding bands with a bare gap 0.6 m high between each. Four tie rods at the corners. One mould on each side, 0.8 m wide, mouth 1.9 m from the middle |
| -5 to 0.6 | Casting level, open | Holding pot under the furnace, its shut gate and cold runner, two moulds, and below it the bell mould with a new bell in it and the hot top over it, a mould each side of that. Two more moulds hang mouth down under the heat shield, eight metres up |
| -8.7 to -5.2 | Plant room, no air | Two batteries, each with its own breaker: one for the furnace and pot, one for the hot top; generator, argon pump, stores. Door at the back |
| -9.2 | Thrust frame | Two thrust beams and the thrust block (the yard clamp holds this) |
| -13.1 to -9.2 | Foot | Four engines and bells on straight arms |
| Left side, -8.4 to 6.9 | Skip track | Slanting truss, skip car part way up, skip head, charge chute to the lid |
| Right side, -5 to 6.6 | Hoist rail | Reaches the casting level, so a bell goes from its mould out to the side and up to a customer |

A dead bell is cut up in the shears at the foot of the skip track; pieces fit the furnace mouth, whole bells do not. The ladder runs down the back from the crew house door to the plant room door.

## The new system: the melt
Two rules.

1. **Metal leaves by the hole you cut, straight out from it.** A shot into a vessel's side makes a small hole that freezes shut again after one mould's worth. A seam cut on a vessel that still holds metal is a big hole, and it does not freeze shut.
2. **Off the heat, metal sets from the outside in, and thick pieces take longest.** The skin goes dark in seconds. The middle is still liquid while the cracks in the skin glow.

Everything else follows from those two.

### What the player does
- Look at the furnace. Pick a bare spot between the windings that faces an empty mould. **Stand to one side**, because the metal comes straight out of the wall, not back along the shot. Shoot. A quarter of the furnace runs across the gap into the mould.
- If something stands in the way, cut it out first.
- Whatever the stream hits that is not an empty mould is a spill. So is a second tap into a mould that is already full. If the stream hits the player, it burns.
- Aiming at a full vessel says in one short line where the metal would go: "Runs into the pig mould", "Will hit the splash screen", "Will hit you", "Runs into open space".
- A filled mould holds a pig. Cut the pig out once no cracks glow, and send it to the Vault. Cut it early and the rest runs out of that hole, by rule 1.

### Where the cutting decisions are
| Vessel | Holds | The problem |
|---|---|---|
| Furnace, front | one tap | Lower gap. Clear line. This is where the rule is learned |
| Furnace, right | one tap | Lower gap. Clear, with the hoist rail close behind |
| Furnace, back | one tap | Upper gap. Wrong gap and it goes under the mould |
| Furnace, left | one tap | Upper gap. The slag pan hangs in the line. Cut it out and take it away first |
| Holding pot, back | one tap | Clear, low |
| Holding pot, front | one tap | A splash screen and the pot's own power feeder cross the line. The screen can go at any time. The feeder cannot be cut safely while it is live, and once it is cut **the pot has no heat again, ever** |
| Hot top, straight up | two taps | Its winding covers the sides, so the bare top is the only way in. The pot and the whole furnace stand over it: drain them and take them out, and the metal runs eight metres up into the ceiling moulds. Cut the heat shield down first and there is nothing up there to catch it |
| Hot top, left and right | one tap each | Behind the winding. Open its breaker, take the winding off, and tap both sides before it sets. Nothing but the player's own straps and stands holds those moulds up |

A mould takes one pour. After that its lining is burnt out, so a clear mould cannot be used again to get round a blocked one.

When the crosshair is on a full vessel the shot goes into the vessel only. It parts no seams, however wide the blade is. Everywhere else the cutter works as it always does.

### Numbers to start from
Set time follows Chvorinov's rule on each piece's real shape: a constant times (volume / surface) squared. The metal, not the shell: a furnace is mostly lining.

| | Metal, m | Volume / surface | Sets in, off the heat |
|---|---|---|---|
| Furnace, full | 0.84 across, 1.05 deep | 0.150 | about 270 s |
| Hot top, full | 0.96 across, 0.9 deep | 0.157 | about 290 s |
| Holding pot, full | 1.0 across, 0.37 deep | 0.106 | about 135 s |
| Pig mould | 0.76 x 0.6 x 0.32 | 0.082 | about 81 s |
| Block mould | 0.52 x 0.52 x 0.54 | 0.088 | about 93 s |

One tap is 25 of the 250 units on board and takes about 6 s. The new bell itself is thin and set long before the ship came in. The reservoir over it is kept hot on purpose, which is what a hot top is for.

### It cannot be skipped, and it cannot trap you
- Cutting a full vessel loose empties it out of that seam: a slip and the metal is gone.
- Letting it freeze is allowed. The metal is then one lump grown to its lining, a "salamander". The vessel can be sent off safely, but 80% of the metal's worth is lost. Closing the breaker again before it is solid melts the furnace back, and the pot too unless its feeder has been cut.
- Tapping all four sides quickly, one after another, is the best play, not a cheat: each needs its own spot and its own place to stand.
- Metal in a vessel is never invisible: it is the brightest thing on the ship.

### What it combines with
- **Power:** the heat keeps metal liquid, and the windings and power runs are live while it does.
- **Air:** the crew house and pour cab are full and must be vented.
- **Loaded steel:** the furnace tie rods are under tension and spring outward.

No fuel, no charged coils, no ember. The ember is one object to cool and then rush out. This is a quantity to split up and send somewhere, and the tool is the cutter: where the hole goes, which way it points, what stands in front of it.

## Order of work
1. Tap the furnace into the front, right and back moulds. Cut the slag pan out, send it off, tap the left.
2. Tap the pot into its back mould. Cut the splash screen out, send it off.
3. Open the breaker. Cut the pot's feeder and get it out of the line. Tap the pot's front before it sets.
4. Vent the crew house and pour cab. The hot top stays live meanwhile, on its own breaker.
5. Take the pot and furnace out: windings, tie rods from the side, lid, cradle. Leave the heat shield up.
6. Pour the hot top up into the ceiling moulds. Keep the line clear: a loose piece that drifts into it is hit.
7. Open the hot top's breaker, take its winding off, tap both sides.
8. Pigs as their cracks go dark; crew house, skip track, hoist, frame, plant room, engines, thrust block.

Any order works. Opening both breakers at the start makes every wire safe to cut and puts all ten taps on three clocks. Stripping other parts of the ship first costs nothing, as long as the moulds stay up.

## Size of the job
219 parts and 373 seams (Quiet Thunder 131 and 207, Winter Assembly 231 and 369). The scripted player takes 621 to 1020 s, median 800 s, against about 500 for Quiet Thunder and 1175 to 1668 for Winter Assembly. Par is double its fastest shift: 1240 s.

Measured in the browser at 1080p on High: 39 draw calls, 2.05 M triangles with two floods running, 2.15 M in the heaviest view tried. A rules step takes 0.31 ms with four streams. The whole download is 23.4 MB.

## Real practice behind it
- **Drain it before you wreck it.** Before a blast furnace is taken down, the metal left below the tap hole (the *salamander*) is let out through a hole made for it while it is still liquid, with some gas pressure kept on to push it. If it freezes in place it has to be broken out in huge lumps. [Salamander tapping, IspatGuru](https://www.ispatguru.com/salamander-tapping-for-capital-repairs-of-blast-furnace/), [Danieli Corus](https://www.danieli-corus.com/services/salamander-tapping-services), [US2810634A, piercing the hearth with a lance](https://patents.google.com/patent/US2810634A/en).
- **Empty an induction furnace if its power will be off for long.** [Foundry Management & Technology, part 2](https://www.foundrymag.com/feature/molten-metal-splash-and-furnace-refractory-safety-part-2).
- **Leave a casting in its mould until it is safe.** The time depends on the metal, the mould and the size and shape of the casting. [US Navy Foundry Manual, part 3](https://maritime.org/doc/foundry/part3.php).
- **Thick sets last.** Chvorinov's rule: setting time grows with the square of volume over surface. [Chvorinov's rule](https://en.wikipedia.org/wiki/Chvorinov%27s_rule).
- **The furnace coil is held in tension on purpose.** Tie rods squeeze the winding so that it cannot shake or creep; one patent describes the coil as "preferably prestressed". [US5987054A](https://patents.google.com/patent/US5987054A/en).
- **Hot top.** A reservoir over a casting that has to set last, so that it can feed the casting as it shrinks. Insulating it or heating only it are both real aids. [Riser (casting)](https://en.wikipedia.org/wiki/Riser_%28casting%29), read as a search extract. That the heater is an electric winding is our choice; no source was found for one.
- **Pigs.** Plain ingots are named after the row of small moulds along the runner. Pouring can be helped by gas pressure. [Penn State](https://engr.psu.edu/MTAH/essays/pigiron.htm), [foundry overview](https://en.wikipedia.org/wiki/Foundry).
- **Cold linings crack.** Metal gets into the cracks and runs out. [Foundry Management & Technology, lining life](https://www.foundrymag.com/meltpour/maximizing-lining-life-and-coil-life). That a furnace is held hot between jobs to avoid this is a reasonable step from the source, not a quote.
- **Leaking metal kills.** [OSHA news release on a mould pit leak, 2024](https://www.osha.gov/news/newsreleases/chicago/20240627), [HSE, molten metals](https://www.hse.gov.uk/moltenmetals/).

Honest limits: these pages were read as search extracts, because the session's network blocks most page fetches. Set times and pour times are game times. No source was found for a tap hole that freezes shut after a fixed amount; that is our simplification of a small hole in a cold wall.

## Name
Unrung Bell: every bell it makes is for an engine that has not run yet. Pattern: adjective, plain noun, like Quiet Thunder and Paper Heron.

Searched on 2026-12-27:
| Search | Found |
|---|---|
| "Unrung Bell" game, ship, Steam, tabletop | No game, ship or product of that name in the results. Similar: Eight Bells, Bellsworn, The Bell Echoes, Bell Knight |
| "Unrung Bell" on Steam, BoardGameGeek, RPGGeek, DriveThruRPG, itch.io only | "Unrung Bells" is a spell's effect in *The Spell Brigade* patch notes. No title |
| "Unrung Bell" starship, spaceship, novel, album, video game | Nothing of that name |
| "The Unrung Bell" book, song, poem | A 2019 song by Paint Thinner, a poem by Scott DuRoff, "Prayer for the Unrung Bell" by Dick Westheimer, and a blog story |

So the phrase is in use for songs and poems, and as a spell effect in one game. No game, ship or tabletop title turned up. That is what was found, not a promise that nothing exists.

Looked at and dropped: Slow Carillon, Iron Carillon (several games called Carillon), Iron, Slow and Copper Vesper (several games called Vesper).

## Joints, for the change to seamless welds
The owner has decided that most parts are welded without a visible joint, and only huge sections are clamped. That change is made once for every ship, not here. No clamp was added after review 6. What this ship needs from it:

**Huge sections that deserve a clamp** (six places):
- thrust block to the plant room
- lower ring beam to the plant room
- crew house to the upper ring beams
- furnace cradle to its two bearers
- pot hangers to the bearers
- the two halves of the bell mould

**Fixings the hazard needs.** They can look like anything, but the player must be able to cut them, and see them:
- vessel to its seat: furnace to cradle, pot to hangers, hot top to bell mould. Cutting one while the vessel is full is the flood
- casting to its mould. Cutting one early is the bleed
- mould to its stand or hanger, because a mould that comes away takes no metal
- the two halves of each furnace winding, the pot's winding and the hot top's winding (live power)
- the power plugs from battery to breaker to winding
- slag pan and splash screen, the two things to clear out of a stream's way
- tie rods, which are the loaded parts

Everything else can be a plain weld: linings, plates, posts, braces, racks, track, ladders, radiators.

`tests/melt.rs` finds seams by the parts they join, not by kind. It needs at least one seam on each fixing above.

## Shared lines touched
New files: `src/ships/unrung.rs`, `src/melt.rs`, `tests/melt.rs`, `examples/melt.rs`, 20 sounds in `web/audio`.

| File | What was added or changed |
|---|---|
| `src/ships/mod.rs` | Sixth entry in `PAR`, `SHIPS`, `JOBS`, `build`. Roles `Vessel`, `Mould`, `Casting`. Six styles. `Tie rod` is a loaded part. `Part.holes`, `Ship.melts`, `Ship.upright`. The metal's value is shared out at the end of `finish` |
| `src/sim.rs` | 700 in `OPENS`. Save arrays of six. Metal fields in `Game`. One press lets out one tap. A shot at a full vessel cuts no seams. Pieces freed on an upright ship pass it sideways. `deliver` charges for liquid metal |
| `src/systems.rs` | Calls to `flood` and `metal`. Loaded beams on an upright ship spring away from its own axis. A breaker's prompt uses its name, which changes nothing on the older ships |
| `src/lib.rs` | Three numbers at the end of `lw-ext`. `holes`, `tap`, `pours`, `hot`, `vats` in the page's state. Menu camera steps back for a tall ship |
| `src/render.rs` | How brightly a vessel or casting glows. Mould clamps show before there is a casting |
| `web/src` | `models.js`, `parts.js`, `fx.js`, `audio.js`, `shaders.js`, `geo.js`: new shapes, lines, streams, sounds, the melt surface. `ui.js`: the lines for vessels and taps. `main.js`: sixth accent colour, stream sounds, menu starts at the newest open ship out of six |
| `web/style.css` | The ship list sits 10 px higher with tighter rows, so six fit at every size |
| `tests` | Loops over five ships now run over all of them. `play.rs` and `common/mod.rs`: how the scripted player handles metal, used only on a ship that has some |
| `tools` | `browser-test.mjs`: job `ship5`, six ships in the list. `scenes.js`: `T.pos` read a rotation where it should read a position. `shot.mjs`: opens the sixth ship. `tools/audio`: the new sounds |
| Documents | README, CREDITS, DESIGN, PROGRESS, AUDIO |

## Review log
### Review 1, on paper: the idea
The first design was a pour: open a tap, open gates to bell moulds in turn, wait for lamps. The reviewer took it apart and was right.

| Fault found | What was done |
|---|---|
| Opening every gate at once fills everything perfectly; the claimed skills of order and timing vanish (worked out: small bells full at 31 s, set at 35 s) | Fixed by replacing the system. No gates, tap switch or flow sharing |
| The hazard lasts 38 seconds | Fixed. Six taps with different obstacles, one of them on a clock the player starts, plus seven castings that stay soft at different lengths |
| It is waiting for a lamp, like the ember and the coils | Mostly fixed. The main act is now where to cut. Setting still takes time, but work elsewhere fills it |
| Five lamps and a percentage cancel "dark does not mean solid" | Fixed. No lamps, no percentage. Glowing cracks in the skin are the sign, with words under the crosshair |
| It tests pressing E, not cutting | Fixed. The cutter is the tap. This was the reviewer's strongest suggestion |
| The warn-once rule gives a free test for liquid | Fixed. No warning shot. The aim line says what will happen before the shot |
| Lancing and rupture are one action with opposite results | Fixed. Lancing is gone |
| A pile of rules | Fixed. Two rules |
| A yard drains metal, it does not finish castings and get graded on them; and why was it still hot? | Fixed. The metal goes to pigs. A furnace is kept hot to save its lining |
| The metal did not add up (tundish and runners) | Fixed. Four taps of 25 in the furnace, two in the pot |
| Sources stretched: NASA page, electromagnetic pump, tie rods | Fixed. NASA and pump claims removed. Tie rods now have a source for this kind of furnace |

Rejected: "cut wide and it floods, cut small and it drains cleanly". The blade is one width per upgrade level, so the player could not choose. A shot hole and an open seam give the same lesson with tools the player has. Also rejected: moulds the player must carry into place. They can be moved, and the stream will follow the same rule, but needing it would mean holding a loose tray in place in zero g while the cutter is locked, which is fiddly.

### Review 2, on paper: engineering, silhouette, layout, order of work
| Fault found | What was done |
|---|---|
| A bell with a 40 mm wall sets in 2 s, not 240 s; the design broke its own rule | Fixed. The slow piece is the feeder head, a cube 1.1 m on a side. Every set time now comes from a stated size |
| Cutting the chute would empty the furnace; a hot runner joins furnace and pot into one vessel | Fixed. The chute is not fixed to the furnace. The runner is cold and its gate is shut |
| The breaker and pot dilemma is side-stepped: close the breaker again and the clock resets; one clear mould takes every tap | Fixed. The thing in the way is the pot's own feeder, so clearing the line ends the heat for good. Moulds take one pour. The screen must be hauled clear |
| The blade is 1.2 to 3.4 m wide and would cut everything beside the tap | Fixed. A shot aimed at a full vessel only taps |
| Tethers and springing beams assume a ship lying down | Accepted. A ship can say it stands upright, and both use that |
| Reads as a lighthouse or belfry; a bell in a bell frame is a pun; splayed legs say rocket | Fixed. No bell frame, no brim, no splayed legs. Blast furnace with a slanting skip track |
| The hoist cannot reach the bell mould; a dead bell does not fit the furnace | Fixed. Outside hoist rail down to the casting level. Shears at the foot of the skip |
| No energy source, no heat rejection | Fixed. Core pack lifted out at the dock, generator left, four radiators |
| Gas pressure alone does not push metal out in free fall | Fixed. The stirring throws metal to the wall |
| The casting level does not fit side by side | Fixed. Stacked on the axis: runner, pot, feeder head, bell mould |
| Jet and standing room only work with tight sizes; a round wall needs a 22 cm bullseye | Fixed. Eight flat sides, moulds 0.8 m wide, posts and rods at the corners |
| The pourer cannot see the furnace | Fixed. The shield stops at the frame and the cab has a glazed floor |
| Crew cannot get out | Fixed. Stern door, ladder, plant room door |
| Posts not braced; clamp cannot reach the king post | Fixed. Ring beams at three levels with knees; the clamp holds the thrust block, which is the lowest thing on the middle line |
| No part count or shift length | Fixed. See above |

Rejected: a pot that sets in 40 s. A new player has to cut two plugs, move a cable and find a place to stand. 80 s is short but fair. To be tested in review 3.

### Review 3, first build ready to cut: clear, fair, cannot be cheated or ignored
| Fault found | What was done |
|---|---|
| The pot feeder was a thin cable: aim 13 cm higher and the pour went past it, power on, no mishap | Fixed. The feeder is now a stack of bare copper bars as high as the mould mouth. A test tries every 5 cm of the wall and finds no way round any of the three blocks |
| Six quick spills counted as one mishap, slow ones as six | Fixed. Wasted metal is charged by the tap, however fast it goes. Same for metal left to freeze and metal sent to a bay liquid |
| Holding the trigger opened more holes and ruined a good pour, worse with a better cutter | Fixed. One press makes one hole |
| Ignoring the metal scored 784 against 937 | Fixed. The intended gap is 250 points or more: a careful shift scores 890 to 1000, a lazy one about 700, with 64 of 250 for safety. A test plays the lazy shift |
| Par was a guess, far too long | Fixed. Double the fastest of the eight scripted shifts, 527 s: 1055 s |
| Furnace, cradle and lid could float off full and be sold full | Fixed. It warns when it comes loose, it has no heat any more, and a bay does not pay for liquid metal |
| The aim line called the mould "used" during a good pour | Fixed. "Already filling the pig mould" |
| "TAP" painted on the answer; little thought needed | Fixed. The paint is gone, and three of the six taps now need work first |
| Opening a full furnace never hurt anyone | Fixed. It bursts from the whole seam and burns anyone within 5 m |
| The pot was logged as a furnace | Fixed |

Rejected: "`dist/` is stale". The built page is left out of commits on purpose; it is built locally for every test.

Held up: the value adds up to the mark in every odd case tried, nothing got stuck, the aim line was right at every spot fired at, and seams warn before they burst.

### Review 4, a whole shift: flow, pacing, value, par
| Fault found | What was done |
|---|---|
| The metal was over by 87 s, about a tenth of the shift; the second half was plain clamps | Fixed by building more of the job. The feeder head, which only had to be waited for, is now the hot top: a third full vessel with four taps, two of them straight up through where the furnace was |
| Asked for: a tap after 60% of the clock in 6 of 8 seeds | Partly met at the time: the last tap came at 40 to 74% of the clock, after 60% in 3 of 8. Measured again after review 7 it is worse: 28 to 78%, after 60% in 1 of 8. Metal is still liquid until 50 to 86%. The order is free, so a player who goes for it first is done sooner |
| Too short after Winter Assembly (median 687 s) | Partly met. Median now 793 s, from new work only. It sits between Quiet Thunder and Winter Assembly. Padding it with clamps would be worse |
| The clocks made nobody choose, and the pot froze on every slow player | Fixed. Setting takes 1.7 times longer. A script that stops 4 s to think before every act (about 3.5 times slower) saved every drop in the three shifts that finished; a fourth ran past the test's own time limit and is not counted. The two breakers give a real choice: dead wires early, or time |
| Par tight for real players, resting on one lucky run | Better. The two fastest shifts are now 695 and 702 s, not 527 and 592. The rule, double the fastest, is the owner's and stays |
| "Deliver both engine bells" counted only new bells | Fixed. "Deliver both new bells" |
| One frozen pot failed two orders | Fixed. Eight pigs of ten |
| A finished bell paid less than a suit locker | Fixed. Bells pay four times as much, argon tanks 40% |
| Money has no use this late | Not this ship's to fix. Left for the owner |

Found while fixing: the hot top's winding had a 2 cm slot facing both side moulds, so the aim line could promise a pour nobody could shoot. Covered, and a test now looks for it.

### Review 5, pictures and sound
The reviewer photographed the ship beside the other five and measured the sounds. Nobody listened to them.

| Fault found | What was done |
|---|---|
| A flood looked like lightning, and a spill like the ship's own laser that stopped in mid-air | Fixed. The metal is now a solid body, not a beam. It necks, breaks into lumps, cools to orange and thins out before its end, and beads fly on past it. A cut seam lets go in a fan |
| No hole where you cut | Fixed. Scorched shell, a lip of spilt copper, and a dark plug that stays |
| Four or five status lines | Fixed. A vessel is listed only while it is setting or while you aim at it, two at most. Two lines in normal play |
| Frozen looked the same as empty | Fixed. Drained is black, frozen is plain copper, nearly empty glows low. Aiming says "Set solid. Safe to cut" or "Empty. Safe to cut" |
| The set pig looked like a cupboard door | Fixed. It dishes as it shrinks, with rings round the pipe, and shows bright copper under dark oxide |
| Clamps popped onto the mould when metal landed | Fixed. They are there from the start with their lamps out |
| Heat shield painted green over a furnace | Fixed. Fire brick. Not done: darkest above the furnace |
| Ship's name and plant labels blocked | Fixed. The name runs over both side plates, clear of clamps and valve. Radiators moved to the outer edges. "HIGH VOLTAGE" was too long for its plate and is now "BREAKERS" |
| Menu cut the engine off, and no molten metal could be seen | Half fixed. The whole ship is in the picture, but the furnace is small in it. Pouring metal in the menu would show something the ship is not doing |
| Slag pan was a slab | Fixed. A pan on edge with rims, ribs and black slag |
| Spatter ticked every 0.4 s | Fixed. Uneven, and no two streams in step. Still the same for the same shift |
| Spatter had no bright part | Fixed in the script. In vacuum the game still muffles it, as it does every sound out there |
| No sound where the metal lands | Fixed. The pour loop also plays, lower, at the far end |
| Pour loops swapped holes | Fixed. Each is named by its own stream |
| "Set" was mostly ring | Ticks raised |

The hot top pouring into the ceiling moulds, which the reviewer could not reach, was photographed afterwards and works. Not photographed: a casting bleeding from an early cut.

### Review 6, damage to the rest
The reviewer looked for harm to the other five ships, old saves, budgets and the tests. The five ships' parts, seams, values, jobs and pictures came out identical, twelve kinds of old save loaded whole, and every budget held.

| Fault found | What was done |
|---|---|
| At UI size Big the sixth row of the menu ran under the name slab, on every ship | Fixed, and a browser test looks for it at all four sizes |
| The scripted player's new habits had changed its shifts on the old ships, so their pars rested on a different player | Fixed. Those habits are only used where there is metal. Seeds 1 and 5 on all five ships now give the same results, to the byte, as before this ship. One of those ten shifts fails, and it fails the same way in the original |
| The scripted player failed this ship on 2 of 8 seeds | Fixed in the player. It fired from the same bad spot over and over, listed seams it would never cut, and could be shoved against a bay by a stream. All eight finish at 98 to 100%. Its rules for passing are unchanged |
| Par and lengths out of date | Measured again: 890, 847, 927, 664, 760, 747, 697, 714 s. Par 1330 s |
| Both breakers said "Open the breaker" | Fixed. The prompt names the breaker |
| The frame budget was only checked at 720p, with no metal running | Fixed. Checked at 1080p with two floods running |
| 21 rules could be broken without a test noticing | Fixed. See below |
| README, DESIGN, PROGRESS, AUDIO, CREDITS and comments still said five ships | Fixed |
| A build from before this ship erases its three numbers when it saves | Not fixed, written down in DESIGN. Old saves in the new build lose nothing. Avoiding it would need a third key for one ship |
| The commit author is not a GitHub noreply address | Later commits use one. Pushed history was not rewritten |

Rejected: "`dist/` still has five ships". It is left out of commits on purpose. **Whoever merges must run `node build.mjs`.**

**Rules broken on purpose.** Each was broken alone in a copy, and `melt` failed each time: tap rate, burst damage, stream damage, suit upgrade against streams, shove, set times, a loose vessel losing heat, melting again, the cost of a spill, the cost of liquid at a bay, the pay for a liquid casting, the cost of an early cut, the warning on an early cut, a casting staying with its mould, its clamps moving with it, the aim line, moulds facing the stream, spoiling what a spill hits, eight pigs in the order, and beams springing the wrong way or by the lying-down rule.

Found while fixing: a helper in `tools/scenes.js` read a part's rotation as its position, so browser tests that said "beside this part" stood near the middle of the ship. Fixed, and all browser jobs were run again.

### Review 7, a cold look
The reviewer played the first steps with real clicks and keys, first as a new player, then as the owner. Verdict: not as good as Winter Assembly, for the first four reasons below. No new clamp was asked for or added.

| Fault found | What was done |
|---|---|
| "Drain it or let it set" is bad advice: a heated furnace never sets, and one that does set costs points. A casting cannot be drained | Fixed. "Full of liquid metal. Shoot its side to drain it" for a furnace, "Casting still liquid inside. Leave it to set" for a casting |
| With both breakers open, the third vessel froze without being listed | Fixed. One line lists every vessel that is setting. A browser test opens both breakers and looks for all three |
| Both breakers were blank from the room and painted MAIN BREAKER. "Power live" did not say which circuit | Fixed. They face the room and say FURNACE and HOT TOP. With one open: "Hot top power live". Opening one says the metal is now setting |
| Spilled metal near the eye looked like paper lanterns on a laser | Fixed. The stream stays whole for the first stretch, then breaks into round drops with a darkening skin, as a real thin stream does. The bright line is gone. It also draws fewer cards: 1056 at most in the flood test, 1793 before |
| A spill cost 15 points and said nothing | Fixed. One message for each spilled tap, and the aim line says "Will spill into open space" |
| The last tap comes early, then it is plain cutting | Not fixed. Taps end at 28 to 78% of the clock. The planned change to welds should shorten the rest. Nothing was added to pad it |
| A full furnace did not look full | Fixed. The shell glows in patches, strongest at its joints, and fades as the metal drains or sets |
| Weak menu picture | Fixed. The camera is closer and looks at the furnace. The engine bells are partly cropped, which review 5 had complained about; the glow matters more |
| Moulds are easy to throw away unknowingly | Fixed. Cutting an empty one loose while there is still metal says so |
| The tap count lagged by six seconds | Fixed. It drops when you shoot |

Not from the review: moving the breakers changed the scripted shifts, and two of eight then lost metal. The cause was the script, not the ship. It missed a clamp by a hair and split the beam its own mould hung from, or fired while still drifting. While there is metal to pour it now fires only on a clamp and nearly still. All eight finish at 98 to 100%: 838, 935, 1020, 621, 852, 746, 761, 669 s for seeds 1, 2, 3, 5, 8, 13, 21, 99. Seven of the eight pass every line of the test at the new par. Seed 3 finishes at 99% and 906 points but scores 196 for speed, four under the test's 200, because it is slow. The test normally runs the seed that passes. The test was not loosened.

The four new rules (spill message, empty mould message, tap count, breaker message) were each broken on purpose, and `melt` failed each time.

## Not tested
- No person has played it, and nobody has listened to the sounds.
- Real frame rate, a real graphics card, Firefox and Edge.
- More than two floods at once in the browser.
- The scripted player checks that the job can be done. It cannot say whether it is fun.

## Pictures
In `docs/shots/ships/unrung-bell/`: two outside, two inside, a spill, the menu.

## Status
All seven reviews done. Built and tested. `dist/` is not committed, so whoever merges must run `node build.mjs`.
