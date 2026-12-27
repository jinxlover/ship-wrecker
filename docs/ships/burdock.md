# Slow Burdock

An asteroid prospector: three grab legs clenched shut round a core drill and its fuel tank. Ship 6 (index 5), file `src/ships/burdock.rs`. Opens with a good score on Winter Assembly.

## The job
It noses up to a boulder, shuts three legs round it and drills a core out of it. A drill in free fall pushes itself off the rock, so something has to hold on. The engine plants the ship against the rock, the legs shut and hold it there, and a feed screw drives the drill head down the mast. Spent turbine gas blown down the rods throws the cuttings out ahead. The inner barrel is winched back through the hollow rods and the core tube into the core room, where the core is boxed. A rock is claimed or left on the strength of those boxes.

- **Shape follows from that.** One engine on the same line as the drill, so planting the claws does not turn the ship. Legs hinged round the front of a short six-sided drum, reaching 2.5 m past the bit: the space inside the claws is where the rock goes. The driller sits in a cab on the outside of the drum, facing the bit.
- **Side view:** a short drum, legs that bow out to twice its width and close to a point ahead of it, one big bell behind, a cab on one shoulder. It is brought in bow towards the player: the first view and the menu show the claw, not the engine.
- **Legs spring open, rams hold them shut.** If the pressure goes, the ship can always let go and leave. Being stuck to a tumbling rock is worse than losing a hole.

## The corporation: Tenpeg
Holds claims, and rents tired ships to miners. Charges by the running hour. Buys ships old, keeps them working, spends nothing on looks.

It shows only in paint and habits:
- Putty grey house paint, worn thin, with a plum band round the middle of the drum and the unit number, 31.
- Every repair is a raised plate riveted over the hole, 0.6 to 1.1 m across, in whatever paint it came with. Six of them, each stencilled with its repair number. They are real parts that come off.
- Two whole hull panels came from other ships: one olive, one slate blue.
- One leg of the three came off another ship. It is primer red, and its shin carries a bolted splint.
- An hour meter in a steel box beside the cabin door.
- Labels: TENPEG 31, HIRE UNIT, HOURS, CROSS, DRILL TANK, R4 to R19. Trade words, not jokes.

## Hazards
Two, both already in the game: **loaded steel** and **fuel**. The rooms hold no air: the hirer left the hatches open. No live power.

**Loaded steel.** The four thrust struts at the stern are drawn up hard with turnbuckles. At the bow, a spring at each hip throws the leg open. The yard crew that brought it in latched the three claws to a **transit stand** on the end of the drill, so all three springs are still wound. The last seam that lets go of a leg sends it outward.

**Fuel.** Small fuel turbines work the leg rams and the drill, as the Space Shuttle's hydrazine units worked its hydraulics. So the fuel does not stop at the engine. A **leg line** runs round the front of the drum, just inside the hips, with a branch into each ram. It has its own **drill tank**, slung under the drill mast, inside the closed legs. A **cross line** joins the leg line to the stern line, with the **cross valve** in the middle. Any tank can then feed everything.

### What the two do to each other
1. **The tank is inside the claws.** Its valve faces aft, between the legs. It can be shut from just outside them too, so going in is quicker but not forced. If fire reaches it, the blast tears seams within 4.4 m: both ends of the two lower legs. They fly.
2. **Hip and ram collar sit about 0.7 m apart.** A wide blade turned the right way takes both in one shot. With the line purged that is the quick, clean cut. With the line full it lights the ring, and the leg springs too.
3. **The safe places cross over.** The fire side is inside, by the leg line. The spring side is outside. Purging first makes the inside safe, and only then is there a good place to stand for the legs.
4. **What a valve is between.** Shutting the three tank valves is enough. Shutting the cross valve as well traps fuel in the front half, where the purge cannot reach. Trapped fuel between two shut valves is an everyday cause of real accidents. The game has to say so plainly (see Messages).

Honest limits: a hip clamp carries no fuel of its own. After a good purge the legs are a question of where you stand and which cut comes last. Tin Orchard already has fuel above loaded braces; what is new here is the trapped section, the tank inside the legs and the shared shot.

### Where the leg swings
The game hits a player within 4 m of the part's own centre and in front of it. The centre is set on the thigh, 1.8 m ahead of the hip. So:
- Outside the hip, where the clamp is easiest to see: **hit**.
- Inside the cage, beside the hip, or out at the claw end: clear.

A leg takes at most its ram and splint with it, three parts, so the rule that lets groups of five or more go quietly does not apply. If all three hips are cut and the stand is cut from the drill, the legs come away as one bundle, still latched to each other, and nothing springs. That is true to life and costs three more cuts, so it is left in as the slow, safe way.

### Messages
The game's fuel messages assume every valve is on a tank. Four small changes in `src/systems.rs` make them true for every ship:

| When | Now | Change |
|---|---|---|
| A valve is shut | Counts every open valve | Counts open valves that still have fuel behind them |
| A valve is opened | "The line is filling." | Only if a tank feeds it |
| Purge refused | "Close every red valve first." | "Close every red valve on a tank first." |
| Purge ends with fuel left | "Lines purged. Safe to cut." | "Purged as far as a shut valve. Fuel is trapped behind it. Open it, then purge again." |

## Layout
Drill and engine on the z axis, bow at -z. 19.5 m long, 7.3 m wide. Angles are clockwise from the top, seen from the stern. "r" is distance from the axis.

| z from | z to | What |
|---|---|---|
| -10.6 | -2.9 | **Grab legs** at 0, 120 and 240 degrees. Hip r 2.0 z -3.1, knee r 4.0 z -5.2, wrist r 3.4 z -8.3, claw tip r 0.5 z -10.5. Box-section thigh 0.4 m, shin 0.34 m, tapered claw |
| -10.5 | -7.5 | **Transit stand**: a hub on three rods, welded to the muzzle ring at three points. The claws latch to the hub |
| -7.9 | -2.7 | **Drill** on the axis: core bit, two rods, drill head parked at the back, 2 m of travel ahead of it |
| -7.5 | -2.7 | **Drill mast** in two sections: three rails at r 0.62 on end frames, muzzle ring, feed screw beside the rods. The gaps between rails are 1.0 m, so head and rods can come out sideways |
| -7.3 | -5.3 | **Drill tank**, 0.9 m across, r 1.25 at 180 degrees, two clamps to the bottom rail, a rock shield ahead of it. Valve on its near end, pipe back to the leg line |
| -7.0 | -4.0 | **Spare rods**: three in a cradle on the upper right rail, next to the string they feed |
| -2.75 | | **Leg line**, r 1.55, from 90 round the bottom to 360 degrees |
| -2.5 | 3.1 | **Drum**: six flats, 3.8 m across the flats, two bays of skin on three bulkheads |
| -2.4 | 5.2 | **Keel beam**: inside the drum, then on aft as the bottom of the thrust frame. The yard holds it, and each bulkhead, on a post of its own |
| 3.2 | 5.1 | **Thrust frame**: four struts to a ring round the engine, a post up from the keel |
| 3.85 | 5.55 | **Ball tanks**, 1.7 m across, centres 1.95 m either side, each on a cradle. Valves on top. The **stern line** joins them over the engine, with the feed and the purge port |
| 4.6 | 8.9 | **Engine**, 1.4 m across and 2.5 m long, and one bell opening to 2.4 m |

**Drum, by flat:** top, lower right and lower left carry the hip blocks, each welded to both the front bulkhead and the hull skin behind it. The belly is clear for the yard posts. Upper left: the driller's cab, 2 m wide and 1.6 m tall. Upper right: the **core hatch**, a missing panel 2.2 by 2.7 m with its cover standing open, where core boxes went out and the player goes in. Along the right corner: the cross line, with the cross valve half way.

**Core room** (z -2.4 to 0.2): a wet-deck workroom, lined in ribbed rubber sheet, never pressurised. The driller works suited, so the cab is open to it. The core tube comes through a 0.6 m hole in the front bulkhead and ends over the core table. The core winch stands to one side of it. Three core boxes in a row under the hatch, the core barrel on the table, tool locker, steel deck.

**Cabin** (z 0.4 to 3.0): the only room that held air, lined in cheap brown cloth, bare foil where that has gone. Bunk, galley locker, hour meter, water tank, steel deck. One door to the core room, one aft into the thrust frame. The yard emptied it.

**Steering and eyes:** three cold gas thrusters on the drum, a search light and a radio mast on the cab, a radiator on the lower left.

**Load path:** bell, engine, thrust ring, struts and keel, after bulkhead, keel and skins, front bulkhead (0.2 m, thicker than the others), hip blocks and mast feet. Grip and drill feed push against each other in the same plate, so little of it reaches the hull.

**Which bay:** legs, rams, drill, engine, tanks, controls to the Workshop. Hull, mast, stand, hip blocks to the Press. Core boxes and cab glass to the Vault.

**Parts, about 100:** drum 11 skins, 3 bulkheads, keel, 2 decks, hatch cover, 2 doors; legs 3, rams 3, hip blocks 3, splint; stand; mast 2, muzzle ring, head, screw, 2 rods, bit, core tube, 3 spare rods and cradle, shield; 3 tanks, 2 cradles, 4 valves, purge, about 8 pipes; 4 struts, ring, post, engine, bell; cab 9; thrusters 3, radiator, light, mast; about 14 room fittings; 6 patches.

## Order of work
The player starts off the bow. One pass from bow to stern makes the ship safe, then it comes apart from either end.
1. Reach in between the legs and shut the drill tank.
2. Go aft past the cross valve. Leave it open.
3. Shut the two ball tanks, then purge. "Fuel left in lines" goes out.
4. Stern while there: engine and tanks, then the four thrust struts, which are under load. Stand clear of the outside.
5. Core boxes and glass go to the Vault, which is on this side. The boxes stand in a row right under the core hatch, so any of them can go first. A tether pulls straight at the Vault, so guide them out by hand if one catches.
6. Forward: cab, skins, rooms. The patches can stay on their plates; both go to the Press.
7. Legs: from the side, hip and ram in one shot, then the claw from the front. Or claw first and the hip last, from inside. Then the stand, drill, tank and mast.
8. Front bulkhead, hip blocks, keel last.

Steps 4 to 7 can go in any order. Loaded steel is at both ends, so neither end is the safe one.

## Work orders
Deliver the three grab legs. Deliver the core boxes. Lose nothing, salvage 75%.

## Name search
Searched on 2026-12-27 with a general web search. A search that finds nothing does not prove a name is unused.

| Searched | Found |
|---|---|
| "Slow Burdock" alone, and with spaceship, game, Steam, tabletop | Only the burdock plant. Nearest game name: "Slow Burn" on itch.io |
| "Burdock" with starship, Traveller, Elite Dangerous, EVE, Starfield, Star Trek | No fictional ship found. HMS Burdock, a real 1940 corvette |
| "Burdock" with mining ship, Steam | No match |
| "Tenpeg" alone; with claims, mining, hire; with tabletop, Steam | No match, only tent pegs |
| "Tenpeg Hire", "Tenpeg Claims", "Ten Peg Hire" | No match. Nearest: Tenbury Plant & Tool Hire, Templant |
| "Oddstake" | Dropped: too close to a gambling firm |
| "Limpet" | Dropped: used in Elite Dangerous |

## Sources
- Drilling in free fall needs an anchor: [IEEE Spectrum on microspine grippers](https://spectrum.ieee.org/jpl-designing-spinyfingered-grippers-for-robotic-drilling-on-asteroids), [NASA drill and anchor brief](https://ntrs.nasa.gov/citations/20130014134).
- Fuel turbines that work hydraulics: [Shuttle auxiliary power units, NASA](https://ntrs.nasa.gov/citations/20100042180).
- Trapped pressure between closed valves: [CSB, Goodyear 2008](https://www.csb.gov/assets/1/20/Case_Study.pdf), [OSHA letter on bleeding trapped fluid](https://www.osha.gov/laws-regs/standardinterpretations/2011-08-30).

## Shared lines touched
- `src/ships/mod.rs`: module, `PAR`, `SHIPS`, `LOADED`, `JOBS`, `build`.
- `src/sim.rs`: `OPENS`, the sizes of `best`, `orders` and `score`, and three checks that assumed five ships.
- `src/lib.rs`: the `lw-ext` save reads and writes three more numbers at the end (best salvage, work orders, score), only once this ship has been worked; `lw-save` is untouched. A menu view that starts at the bow for this ship.
- `src/systems.rs`: four messages, listed under Messages, and prompts that name the valve. Loaded parts of three or more pieces hit along their whole outer side; no other ship has one. A purge port that has come away offers a purge only for lines still on it. A freed loaded part sends the `spring` sound and sounds like its own material.
- `src/sim.rs`: a ship held at more than one frame gets a yard post under each, and the long yard beam reaches the first of them. Only this ship is held that way. The same message is not said twice at once, and "another shot will set it off" is dropped when that shot did. Both heard on every ship.
- `src/systems.rs`: the purge port says "Purge: shut the tanks first" while a tank still feeds it, on every ship with fuel.
- `web/src/ui.js`: "Tank valves open" (was "Fuel valves open"). On the last hold on a loaded part the brackets turn red and the display says so. Seen on every ship.
- `web/style.css`, `main.js`: at interface size Big the ship list is a little tighter, so that six rows fit above the title.
- `web/src/burdock.js`: new, this ship's own part models. `models.js` calls it for this ship only, and draws a plain ring round its core tube hole.
- `web/src/main.js`, `models.js`, `parts.js`: accent colour, lining, stencils, part text.
- `web/src/audio.js`: a cut latch sounds like a latch, and loaded steel that lets go has its own sound. Heard on every ship.
- `web/src/geo.js`: labels that are only a number (or R and a number) have no stencil gaps, which used to slice through the digits. Seen on every ship.
- `tests/`, `examples/`, `tools/`: ship lists. The scripted routines leave a valve open if it is not on a tank. New file `tests/burdock.rs`.

## Numbers
Scripted shifts, seeds 1 2 3 5 8 13 21 99: 191, 278, 206, 263, 188, 256, 312, 293 s. All eight delivered 100%; the script does not look where it stands, so loaded steel hits it in most of them. Fastest 188 s, so par is 375 s, rounded to 5 s like the others. With the first kit it takes 408 s. Worth 3,400 marks. It opens on a score of 700 on the Winter Assembly.

## Review log
### Review 1: idea, job, corporation, hazards (paper)
Fifteen points. Changed:
- The purge would have said "Safe to cut" with fuel trapped. Four messages change, for every ship.
- The link between the hazards did not exist in the rules. The third tank moved inside the closed legs, and hip and ram now sit within one blade.
- The legs threatened nobody. Their centre moved to the thigh, so the obvious place to stand is the wrong one.
- A leg could have gone quietly with five parts on it. Now three at most.
- The legs could not reach round a rock. They now close 2.5 m ahead of the bit.
- Fuel as hydraulic fluid made no sense with fuel that burns by itself. It now drives small turbines.
- Said why the legs spring open rather than shut.
- "DRY HIRE" dropped: it can mean "no fuel". Hire is by the hour, not the day. Patches and odd panels now have sizes and counts.
- The hire tank and its loaded straps are gone.
- Named and placed the cross valve. Listed the shared lines expected.

Not taken: "after one purge the fuel is gone and the rest is Mudlark". Partly true, and now stated under Honest limits. A purge that lasts is how every fuel ship here works, and no new system is allowed.

### Review 2: engineering, silhouette, rooms, order of work (paper)
Twenty-one points. Changed:
- From the side the lower legs hid behind the drum. The legs now bow out to r 4.0 and the drum is slimmer.
- The first view and the menu showed only the stern. The player starts off the bow and the menu view turns to match.
- The front doorway did not fit between the mast and the rim. It is gone; the way in is the open core hatch on the upper right flat.
- The winch blocked the core. The core now comes through a tube in the front bulkhead, with the winch beside it.
- The drill had no feed. Added a feed screw and said which way each force goes.
- The stern had no numbers. It has them now, with the stern line, purge port and struts.
- The rear yard clamp missed the keel. The keel now runs on under the engine.
- The scripted routine would trap fuel. Listed as a test change: it must do what a person would, not be excused.
- Reach is now the 2.5 m claimed. The drill tank has a rock shield. Spare rods moved next to the drill. All pipes routed. Decks, lights, thrusters, aerial added. The core room is a suited workroom, so an open cab and hatch make sense. The hip blocks tie into the skins. Order of work is one pass aft, then apart.

Not taken: moving the drill tank out of the claw. That is where the two hazards meet, and feeding the drill from beside it is short and plausible.

### Review 3: first build ready to cut
Eleven points, from a reviewer who ran its own shifts. Changed:
- Four keel cuts set the whole ship loose as one lump, worth a score of 638 in 19 s. The yard clamp now holds the middle bulkhead as well as the keel, so the ship no longer comes away in one piece.
- Fuel could be cut off from the purge port for good, while the game kept saying to open a valve. It now says the fuel is cut off and has to burn. A port that has come away offers no purge.
- The counter and the messages counted the cross valve, which pushed players into trapping the fuel. They count tank valves only, and the prompt names the valve.
- Only the thigh of a leg was dangerous, and the claw passed through people. Now the whole outside of a leg hits. This applies only to loaded parts made of three or more pieces, which no other ship has.
- Nothing warned the player where they aim. On the last cut that holds a loaded part, the brackets turn red and the display says so. This shows on every ship.
- The keel clamp sat beside the fuel collar. Moved to the other side of the keel.
- The warning now says where the purge port is. The core winch could not be reached with the first cutter. Added tests with the first kit for every seam and for a whole shift.

Not taken:
- Springs go slack when the legs come off as one bundle on the stand. With the hips cut and the claws latched there is nothing left for the springs to push against, and it costs more cuts.
- A leg hit costs too little. It costs the same on every ship, and there are three legs to be hit by. Raising it would change ships that are not mine.
- A blown pipe tears many seams. It already scores worse than doing it properly.

### Review 4: the whole shift
Twelve points. Changed:
- Two big lumps still sold most of the ship for 10 shots. The yard now holds the keel and all three bulkheads.
- The danger was over in 20 s. The four thrust struts are now under load, so there is something to watch for at both ends, all shift.
- The drill paid less than the furniture. Bit, head, rods, tube, barrel and screw are worth three times their weight, core boxes twice.
- The core boxes stood away from the hatch, where a tether could not pull them out. They now stand under it; the locker and winch changed sides.
- The cab drifted off early and took its glass with it. It is now also joined to the skins on both sides.
- The ship paid too well for its place. Worth is down from 4,200 to 3,400 marks, and the work orders pay less.
- The order of work above was wrong about the legs and the patches. `docs/DESIGN.md` had no rows for this ship.

Not taken:
- Hide something under a patch. The patches are there to be seen; six small plates cost nothing if left on.
- Open the ship earlier. The place after the Winter Assembly is the owner's choice.
- A harder work order for the boxes. On every ship here the orders are met by doing the job well.
- Fewer small parts at the end. The cab fix takes away the worst of it.

### Review 5: pictures and sound
Eighteen points. Changed:
- The drill rods, feed screw, core tube and barrel were drawn as radio aerials, with cross-bars and red lamps. They are now drill steel with tool joints and an open bore, a screw with a thread, and a lifting barrel.
- Most pipe collars sat beside their pipe or at right angles to it. They now go round it, on its own axis.
- The claws were smooth cones. They are now tapered box fingers with ribs, bolts, teeth on the gripping side and a tip worn to bare steel.
- Nothing on a leg looked sprung. Each hip pin now has a wound spring at both ends, in lugs on the hip block, and the ram has a bright rod.
- A leg letting go sounded like a tin lid. It now sounds like steel, with a groan and a clack. Latches no longer sound like cable plugs. Heavy frames and tanks are steel and tank to the ear.
- The hour meter was a breaker with a volt sign. It is now a counter in a window.
- "MIND THE SILL" and a door frame round a 60 cm hole: now a bolted ring.
- Labels that were in the data but never drawn: valve tags, the drill tank, a number on each knee.
- Patches overlapped hull fittings and covered nothing. Fittings keep clear of them, and there is a torn hole under each.
- The drill head looked like a jet engine and the bit was a solid lump. Now a ribbed gearbox with motors and a chuck, and a crown with teeth and an open bore.
- The driller's seat hung in the air. It stands on a floor plate, which is one more part to cut.
- The cab side windows left a slot. The rock shield and splint were bare slabs. Short numbers were cut through by stencil gaps.

Checked and not a fault: the drill console faces the driller.

### Review 6: damage elsewhere
Nine points, from a reviewer who compared the game before and after this ship, and broke the code to see which tests noticed. Changed:
- At interface size Big the title covered the sixth ship in the list, so it could not be clicked. The list is tighter there and this ship's text is shorter. The browser test now tries every row at all four sizes.
- On Tin Orchard and Winter Assembly a purge port that came away with full lines on it could no longer purge them. It can again.
- "Last hold on a loaded part" showed up for parts the yard still held, on Tin Orchard too. Fixed.
- The scripted routine purged twice on every ship, which hid faults in the purge. Now only where a valve is not on a tank.
- Fifteen ways to break the ship went unnoticed by its tests. Ten new tests. I redid fourteen of those breaks by hand and each now turns a test red; the rest (pay, worth, work order counts, struts) have a test but were not redone.
- The browser job for a ship passed even if the shift never started, and could not see this ship's own models, warning or sounds. It checks them now.
- The thrust struts are steel and sounded like painted sheet. Par is rounded like the others. The timing example never timed any ship but the first.

Limits that stay:
- Opening the game as it was before this ship and then coming back loses this ship's best, orders and score. Everything else survives.
- The save keeps the sixth ship by place, not by name. If another ship is merged as number six, it takes over these numbers. Whoever merges more ships should give each its own key, and the ship list will need a new layout at size Big.
- With every seam cut at once, a step takes over 4 ms here and on Winter Assembly. Winter Assembly was over before this ship came.
- `T.pos` in `tools/scenes.js` reads a part's rotation, not its place. Older than this ship and left alone; this ship's check does not use it.

### Review 7: a cold look, as a first-time player and as the owner
Thirteen points, from a reviewer who had never seen the game. Changed:
- The main hazard did not work. A freed leg moved 10 cm and stopped, and still cost the player 10 suit. The foot of the ram was caught under the hip block. Moved 12 cm; every leg now flies 3 m in the first second. The same test showed one thrust strut caught under a fuel pipe. That pipe now goes over the drum. Tests check that each leg and strut really moves.
- The ship hung on one post, and with the stern gone the frames hung on nothing. There are now four posts, one under everything the yard holds.
- The core boxes blocked each other. They now stand in one row.
- "TENPEG 31" read as another ship's name. It says "TENPEG HIRE 31".
- The patches looked like signs. They have big rivets and a weld round the edge, and two have a second plate lapped over a corner.
- The start warning left out the struts. Several part texts were wrong or told stories. One shot could give two messages that disagreed. The purge port offered what it would then refuse.
- This page listed a cabin table and a fourth thruster that do not exist. The README table had five ships.

Not taken, or only in part:
- Core boxes can still catch on the way out. From an intact ship each one gets out unaided within a minute, but of three pulled together only two do. The letter crates on Paper Heron do worse (none alone, one of three together), and the game says to guide a snagged piece by hand.
- Hide the drill tank valve so it can only be shut from inside the legs. It would be a shroud with no other reason to be there. The claim above is corrected instead.
- A plainer colour for the drill mast. It is the hirer's own paint; the coils were made brighter.
- Nothing new after the purge. True: this ship uses only hazards the game already had, as asked.
