# Linen Hour

Ship index 5. File `src/ships/linen.rs`. Opened by a score of 700 on Winter Assembly. Base branch `claude/beautiful-rubin-hh42kg`.

## The ship
**Job.** An ambulance. It goes to ships and stations that cannot dock anywhere, backs up to them, and takes the sick in through its stern. It treats them on the way home.

**Corporation.** Ostrey Vale, a private hospital group. It bills by the minute. That shows in what it builds, never in a story:
- A time meter at the treatment room, a meter on every bed and a supply meter on each breaker. The breakers are lettered MAINS, STANDBY and RESERVE.
- White and pale green panels, a plum stripe and doors, corners rounded with two narrow plates instead of one.
- Lettering: OSTREY VALE, LINEN HOUR, BED 1, METERED, BILLED BY THE MINUTE. The treatment room has smooth white panels with a plum bump rail. No cross, no crescent, no other medical sign.
- Two of every supply, because a bed that goes dark stops earning.

**Drive.** Two engines on swept spars, wholly ahead of the nose, level with the ship's middle so it does not tumble. Bells turn 20 degrees out, which costs 6% of the push and keeps the plumes 10 m clear of the stern. They pull the ship, so heat and noise are far from the beds. Main engines are off for the approach. Four cold gas thrusters do the docking.

**Silhouette.** A slab-sided van with rounded corners and a lower, narrower glass cab, two engines held out in front like a pair of lamps, two coils slung low like skids, tanks on the roof and a fat docking collar on a flat stern. The player starts off the stern quarter, facing the collar with the planet behind.

**What it teaches.** A switch you opened is not a dead line. One line can have two supplies, a third can hide under a floor, and each hazard sits in the way of the other's switch. The trade it comes from is lockout: find and open every supply before you touch the work.

## Layout, in metres
z runs along the hull, bow negative. The hull is 4.4 wide and 4.7 high. Four flat sides; each rounded corner is one part made of two narrow plates.

| Room | z | At the start | What is in it |
|---|---|---|---|
| Cab | -9.6 to -6.0 | 101 kPa | Flight desk, two seats, big windows and one in the nose |
| Ward | -6.0 to -0.05 | 101 kPa | Left: two beds, blood chest. Right: one bed, linen locker, standby bank, **standby breaker**. A meter on each bed |
| Treatment room | -0.05 to 7.2 | 101 kPa | Right: table between two **scan coils** on a gantry, at z 3.1. Behind the entry a **lead screen**, 3 m wide, that hides the scanner. Left: scrub sink, wall locker, drug cabinet, gas rail, scan console and viewer. Surgery lamp over the head of the table |
| Stretcher lock | 7.2 to 10.7 | Closed and empty | Mains bank, **mains breaker**, stretchers, oxygen, the treatment room's vent |

All four doors stand in one line, x -1.07 to 0.37, so a stretcher goes straight from stern to ward.

Outside:
- Spars leave the hull through thick roots welded to the cab bulkhead. Path of the push: engine, spar, root, bulkhead, keel.
- Ward coils at x 4.6, y -4.6, z -2.8, each on two arms. They bend radiation away from the beds.
- Two water tanks on the ward roof. The engines boil the water and throw it out. It shields the beds until it is used. One pipe runs from each tank to its spar.
- The power run: lock breaker, out through the right side, along the right side at y 1.3, in again to the scan coils and the standby breaker, down to the right ward coil, under the belly to the left one. Every pass through the skin is two pieces with a plug.

## The two hazards
**Power.** One run with two supplies feeds the four coils. The beds have a third supply of their own, the reserve, under the ward floor. The mains bank feeds it from the lock, the standby bank from the ward. The standby is always on the line, so a bed never blinks. Opening one breaker changes nothing, and the game says so and names the room the other is in. The run is dead only when both are open; then the coils drain.

The coils are magnets that lost their coolant in lay-up. They cannot hold the current steady, so they build and dump.

**Air.** Three full rooms in a row behind a closed, empty lock. Vents: treatment room in the lock, ward and cab side by side on the roof, in sight of the start. Doors can empty the ship too: leave the stern door open and the inner doors pour out through it. That is an old rule on every ship, and the wind is the price.

**Coil reach.** A coil hurts within 3.0 + 0.6 x its radius of its middle. The code took no notice of walls, which was fine while every coil hung outside. A coil inside a room is now stopped by any wall still standing. Take the roof off and it can reach out. The other ships have no coil in a room, so nothing changes for them. The ward coils (reach 3.7) hang far enough out that they do not reach into the ward. Tests measure both.

**How they act on each other**
- The breaker that ends the job is in a full room, beyond live coils.
- The scan coils reach nearly all of the treatment room and nothing outside it. A lead screen stands across the entry end. From behind it neither the scanner nor the ward door can be seen, so the way on bends round it, and the ward door can only be opened from inside the coils' reach. A test tries 12,000 safe spots and none opens it.
- Measured with starting kit and a quick hand: 2.2 s from screen to ward. About 7 starts in 20 are free, a bad one costs up to 28 suit. A slow, careful crossing takes about 5 s and always costs some. With full service kit the worst is 8.
- A full room opened into an empty one fills it again, and the game says so. Its walls then burst if cut.

**Ways through**
1. *Short.* Lock, mains breaker, treatment vent, ward vent, then through the treatment room in the gap to the standby breaker.
2. *Long.* Vent cab and ward from outside, cut out a cab window, go in through the cab door to the standby breaker, then back round to the lock for the mains. No coil to pass. On the layout of review 3 it cost about five seconds more. It was not timed again after the lead screen went in.
3. *Paying.* Cut a live plug from beyond 7 m. It costs 20 safety each time, as on every ship.

## Order of work
Mains and standby breakers, vents, drain. Then engines and spars, coils and arms, the outside run and pipes, tanks, collar. Then roof and windows, the room contents out through the open top, sides, floors, frames. The main bulkhead last: the yard holds the ship by it. The belly plate marked RESERVE comes off early, to reach the last breaker.

## Name search
Done 2026-12-27 by web search. No name here is claimed to be free.

| Searched | Result |
|---|---|
| "Linen Hour" with Steam, game, tabletop, ship, brand; then novel, song, podcast, shop, spaceship, starship | No use found. Nearest: a story called Afternoon in Linen |
| "Ostrey Vale", "Ostrey" with hospital group, clinic, company, game, corporation | No use found |
| Hardspace: Shipbreaker ship names; medical companies in Star Citizen, Starfinder, Mothership | Neither name appears |
| Dropped: "Borrowed Minute" (too near Borrowed Time, a game and albums), "Averill Stroud" (Stroud has real hospitals), "Corvane" (near CorVent Medical), "Linen Swift", "Tessamer", "Marlow Teasel" | |

## Sources for the working parts
- Hospitals run critical loads from two independent supplies: [NEC and NFPA 99 overview](https://www.ecmweb.com/content/nfpa-99-and-nec-basis-healthy-electrical-system). Lockout has to cover every supply: [OSHA 1910.147](https://www.osha.gov/laws-regs/regulations/standardnumber/1910/1910.147).
- Superconducting coils round a crew room to bend radiation away: [CREW HaT, NASA](https://www.nasa.gov/directorates/spacetech/niac/2022/CREW_HaT).

## Shared lines touched
| File | Change |
|---|---|
| `src/ships/mod.rs` | Module, `PAR`, `SHIPS`, `JOBS`, `build`, and style `Meter` at the end of `Style` |
| `src/sim.rs` | `OPENS` gets a fifth number (700 on Winter Assembly), save arrays hold six, limits 4 to 5 |
| `src/lib.rs` | `lw-save` unchanged at 12 numbers, `lw-ext` unchanged at 15. This ship keeps its orders, score, best and open mark in a key of its own, `lw-linen`, so older builds and other ship branches cannot touch it |
| `src/systems.rs` | Breaker message when another supply still feeds the run; a coil inside a room stops at standing walls; warnings say "every breaker" where there are several; the door message names a room that fills |
| `web/src/models.js` | `Meter`, rounded corners, linings for this ship, breaker lettering from its label |
| `web/src/ui.js` | Breaker count, drain of a cut-off coil, coil warning only near a coil |
| `web/src/parts.js`, `fx.js`, `main.js`, `audio.js` | New part lines and stencils, no bolts between far coils on this ship, accent colour |
| `docs/DESIGN.md`, `docs/PROGRESS.md`, `README.md` | One row for the ship in each table; five became six; 700 on Winter Assembly opens it |
| `tests/*`, `tools/*`, `examples/*` | Six ships instead of five; new tests for the three supplies, coil reach and saves; an own order for the scripted player |

## Review log
### 1. Idea, job, corporation, hazards
| Fault found | What was done |
|---|---|
| After the first breaker the game says "Supply off" while the standby still feeds the run | Real. `press_use` will say another supply still feeds it, with a test |
| Wind does not decide the crossing; claim too strong | Real. Claim cut back to what the code does |
| Standby breaker reachable through one roof plate or the cab | Partly. The bank now hides the breaker from the door and roof side. The cab way stays as an honest long way round |
| Coils strike through walls | Real. Rooms and outriggers sized so no reach crosses a wall, with a test |
| Lock "open to space" is not how rooms work | Real. The lock is now closed and empty |
| Order of the three rooms does not matter much | Partly. With a closed lock, doors alone no longer empty the ship |
| Live plugs can be shot from afar for 20 safety | Rejected. Same price on every ship, and changing it would change four other ships |
| Cable next to the opened breaker is safe to cut while the run is live | Rejected. It is a shared rule. The display still says Power live |
| "Barely new", lesson not stated | Lesson and trade now stated. Two supplies on one line is on no other ship |
| Scan coil round a patient that arcs is not believable | Real. Now two drums above and below the table, as in an open scanner, and a stated reason why they dump |
| Scripted player would play it wrong | Real. It gets this ship's order and waits for the gap |
| Meters are chores | Real. Fewer, and the supply meters now carry the count the player needs |


### 2. Engineering, silhouette, rooms, order of work
| Fault found | What was done |
|---|---|
| Thrust passed 5 m above the middle of the ship | Real. Engines moved level with it, bells turned out only |
| Coils strike 1.3 m through the sides and 2.3 m through the roof | Real, and my table missed it. Coils inside a room now reach only that room. One shared line in `electric()`, no effect on other ships |
| Yoke hung on a pressure skin | Real. Spars now go through the sides to the cab bulkhead |
| From the start point it read as Quiet Thunder without its ring | Real. Flat sides, lower cab, engines ahead of the nose, fat collar, start off the bow |
| Table and coils blocked the way of a stretcher | Real. One door lane to the left, scanner to the right |
| 72 skins, most of them narrow strips | Real. Corners are single parts; 46 skins in all |
| Braking would throw exhaust at the patient's ship; no small thrusters | Real. Four cold gas thrusters, main engines off for the approach |
| Tanks joined to nothing | Real. Reaction water, one pipe each |
| Ward too full, breaker wedged in | Real. New ward plan, a metre clear in front of the breaker |
| Treatment room mostly empty | Real. 5.6 long instead of 7.2, more fittings, length given to the lock |
| Power run not laid out | Real. Written down above |
| Order of work did not match the fastenings; collar would block a sliding door | Real. Order rewritten, stern door slides inside |

### 3. First playable: clear, fair, no cheating, no dead ends
Measured by a reviewer who drove the game in code.

| Fault found | What was done |
|---|---|
| Doors alone empty all three rooms, no valve needed | Rejected as a fault, claim corrected. It takes as long as the vents (45 s against 49 s) and is how doors work on every ship. An interlock would be a new system |
| Crossing took 1.3 s of a 3.6 s gap, so it hardly mattered | Real. Room made longer. **This fix did not hold:** the 4.8 s was my own slow script, and review 7 crossed in 1.25 s. See review 7 |
| "Supply off" could still be said with coils live | Real. The message now looks at the whole run |
| Nothing showed progress or where the second breaker is | Real. "1 of 2 breakers open" on screen, the message names the room, the prompt reads the breaker's lettering |
| Warnings said "the breaker" and gave wrong advice on a cut-off coil | Real. "Both breakers", and drain shown for the coil itself |
| 28% of the places to reach the ward vent were inside a coil's reach, with no sign | Real. Vent moved to the roof. A test checks 200 or more places |
| Coil warning shown 52% of the time, 23 m away | Real. Shown only near a coil, on every ship |
| Long way costs little | Accepted. Claim corrected |
| Several quick live cuts count once | Rejected here. Shared scoring rule on every ship. Noted for the owner |
| Par out of date | Set after the layout settled: 915 s |
| "Empty. Safe to cut" goes stale when a door refills the room | Real. The game now says which room is filling |
| Coil harmless once its roof is off | Real. Only standing walls stop it, with a test |

### 4. Whole shift: flow, dull or unreachable parts, value, par
Measured over 8 to 16 scripted shifts on this ship and two others.

| Fault found | What was done |
|---|---|
| Every hazard was off by 36 s of a 280 to 750 s shift | Real. The beds now have a third supply under the ward floor, wired straight to them. Its breaker can only be reached once the belly plate marked RESERVE is off, so live line stays in the ward while that work goes on. The coils still need only two breakers. Be honest about the size of it: the scripted player goes straight for the plate and has the reserve off at 50 to 100 s, so it adds a step, not a long threat |
| Cutting the ward keel early set the hull adrift: 3 of 8 shifts, up to 754 s | Real. The yard now holds the ship by the main bulkhead. Eight shifts took 448 to 687 s |
| Par would rest on one lucky run | Solved by the two changes above. Fastest shift now sets a fair par, see review 5 for the number |
| Two-piece corner plates cannot be sliced and are a chore | Partly taken. Ward corners now run its full length, so 4 fewer parts and 8 fewer seams. Still not sliceable: flat corners would lose the rounded hull |
| A ward bed sent with its meter lost marks and an order | Real. Bed meters now go to the Workshop with the bed |
| Work orders thin for this ship | Real. 1200, 900 and 1400 |
| Nothing rewards the order after the first step | Eased by the reserve |
| Cab door and bed meters sometimes need several tether tries | Accepted. Little worse than Quiet Thunder, and every shift ends at 100% |
| `tough` is never read | True on every ship. Not this ship's to change |

The scripted player and the careful test player now heed the live power warning: they do not fire while the blade also crosses a live line. Two scripted shifts in eight still take one shock.

### 5. Pictures beside the other ships, and sound

| Fault found | What was done |
|---|---|
| RESERVE on the belly plate half hidden by a yard clamp | Real. Smaller and moved forward |
| Scan coil bolts and light went through the closed hull | Real. Held inside the room until one of its walls comes off, like the damage |
| MAINS and STANDBY hidden by floor clamps | Real. Clamps moved to the end, lettering large and yellow on the breaker's panel |
| Bed meters and time meter smothered by their own clamps | Real. Meters stand on a post and are clamped at the end; real digits |
| METER RUNS, METERED, LINEN, OXYGEN never drawn; beds not numbered | Real. All drawn now, on this ship only |
| Surgery lamp was a yellow searchlight over nothing | Real. A white dish with seven lamps over the head of the table, with its own light |
| Pilots faced a blank wall | Real. The nose has a window |
| Docking collar was a ring of loose bricks | Real. Mitred ring, one rubber seal, three guide petals |
| Reserve battery looked like a blank sheet from below | Real. Cells and warning sign face down |
| Last live supply was silent | Real. Each live breaker hums low, so the reserve can be heard once the coils stop |
| Treatment room walls bare and dark | Real. Scan viewer, wall locker, gas rail with two suction jars, one more light |
| Scan gantry was a plain slab | Real. Two uprights, ties, a foot and a deep arm |

Found while checking: one scripted shift took 3082 s. It had cut the main bulkhead at 61% and a forgotten tether then swung the freed hull round the yard. Letting go of the tether ended it, so nothing was stuck for good. The scripted player now follows the scanner's note to cut that wall last. Eight shifts take 458 to 680 s, so par is 915 s.

Nobody has listened to the hum. It was checked in code only.

### 6. Damage elsewhere
A reviewer ran the old scripted player on both builds. Every score and message of the five other ships matched, and 13 pictures taken from the same spots matched.

| Fault found | What was done |
|---|---|
| Committed `dist/` still holds the five-ship game | Rejected. `dist/` is not to be committed from a ship branch. It must be rebuilt with `node build.mjs` after a merge |
| Sixth menu row ran under the name band at the largest UI size | Real. Rows shrink when there are more than five. Checked at all four sizes. Many more ships will need a new menu |
| Opening an older build wiped this ship's marks | Real. Own key, `lw-linen` |
| Two ship branches would claim the same save numbers | Real for this ship, solved by the same key |
| `open` holds only 8 ships | True, old, and enough for this branch. Must be widened before the ninth ship |
| Nine deliberate breaks in the page code passed the browser test | Real. The `ship5` job now checks models, prompt, warnings, breaker count, hum and shut-in bolts. Five breaks tried again, all caught |
| Twelve deliberate breaks in the rules passed the tests | Real. All twelve caught now |
| "Cab belly" changed a scanner text on Tin Orchard | Real. Renamed "Cab underside", with a test on all part names |
| Door message false or badly worded on Winter Assembly | Real. Names the room only if it can hold air |
| Coil warning shown through standing walls | Real. Hidden behind walls |
| Number 5 written into shared code | Partly. Rules now go by the length of the ship list. Page code goes by one constant, `LINEN` in `web/src/parts.js`. Change it if the ship moves in the list |
| Budget table not updated | Real. Updated |

Small changes the other ships do see: coil warnings only when a coil is close, drain shown while power is live, and doors that name the room they fill.

### 7. Cold look, as a first-time player and as the owner
| Fault found | What was done |
|---|---|
| Message for the third breaker sent the player into the ward, where it cannot be opened | Real. It now says to reach it from below, behind the plate marked RESERVE. The live line warning names that breaker too |
| Coil crossing still took 1.25 s. The far door could be opened from safety | Real, and my claim after review 3 was wrong. Lead screen added, ward wall and scanner moved. No safe spot opens the door now, and a test proves it |
| Danger ends early in the shift | Rejected after measuring every ship with the same scripted player. Last live power: Quiet Thunder 7 s, Winter Assembly 37 s, this ship 54 s. Only the fuel ships stay dangerous longer |
| Third supply is mostly a chore | Partly. Ignoring it costs 90 to 240 points by the reviewer's own runs, so it matters. It is still a step rather than a hard choice |
| "Vent it first" never said where | Real. Ward and cab doors are lettered VENT ON ROOF. Water pipes are no longer blue, only valves are |
| Outside does not say ambulance, opening view weak | Partly. The shift now opens on the stern quarter, collar first, planet behind. With no cross allowed, the outside still reads as a van that docks |
| Tank called drinking water | Real. It is a Reaction tank with its own scanner line |
| Design table named the ward floor | Real. Corrected |
| Meters on breakers were claimed but not built | Real. Built |
| "Vent it first" while already venting | Real. Says "Venting" while air is leaving. Shown on every ship |
| MIND THE SILL cut by a rib, door names too long, METER RUNS unclear | Real. Sill text gone on this ship, short door words, stern door reads BILLED BY THE MINUTE |
| Rooms look alike | Real for the treatment room, now in smooth white panels. Clamps by the beds stay where they can be reached |

Times after this layout, eight scripted shifts: 421 to 686 s, all 100%. Par 840 s.
Real counts at 1920 x 1080 on High: 39 draws, 1.15 M triangles in the last test run, 1.56 M in the busiest view a reviewer found. Nothing was trimmed to meet a limit.
