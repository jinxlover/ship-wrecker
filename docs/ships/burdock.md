# Slow Burdock

An asteroid prospector: three grab legs clenched shut round a core drill and its fuel tank. Ship 6 (index 5), file `src/ships/burdock.rs`. Opens with a good score on Winter Assembly.

## The job
It noses up to a boulder, shuts three legs round it and drills a core out of it. A drill in free fall pushes itself off the rock, so something has to hold on. Here the legs hold and the engine leans on the bit. The inner barrel is winched back through the hollow rods into the core room, where the core is boxed. A rock is claimed or left on the strength of those boxes.

- **Shape follows from that.** One engine on the same line as the drill, so its push goes straight down the rods. Legs hinged round the front of a short six-sided drum, reaching 2.5 m past the bit: the space inside the claws is where the rock goes. The driller sits in a cab on the outside of the drum, facing the bit.
- **Side view:** a short fat drum, a bud of three bent legs closing to a point ahead of it, one big bell behind, a cab on one shoulder and a rack of spare rods on the other.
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

**Loaded steel.** A spring at each hip throws the leg open. The yard crew that brought it in latched the three claws to a **transit stand** on the end of the drill, so all three springs are still wound. The last seam that lets go of a leg sends it outward.

**Fuel.** Small fuel turbines work the leg rams and the drill, as the Space Shuttle's hydrazine units worked its hydraulics. So the fuel does not stop at the engine. A **leg line** runs round the front of the drum, just inside the hips, with a branch into each ram. It has its own **drill tank**, slung under the drill mast, inside the closed legs. A **cross line** joins the leg line to the stern line, with the **cross valve** in the middle. Any tank can then feed everything.

### What the two do to each other
1. **The tank is inside the claws.** Its valve can be reached only between the legs, or by going in with them. If fire reaches it, the blast tears seams within 4.4 m: both ends of the two lower legs. They fly.
2. **Hip and ram sit 0.65 m apart.** A wide blade turned the right way takes both in one shot. With the line purged that is the quick, clean cut. With the line full it lights the ring, and the leg springs too.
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
| Purge refused | "Close every red valve first." | "Shut the valve on every tank first." |
| Purge ends with fuel left | "Lines purged. Safe to cut." | "Purged as far as a shut valve. Fuel is trapped behind it. Open it, then purge again." |

## Layout
Drill and engine on the z axis, bow at -z. 19.7 m long, 6.9 m across the legs, about 100 parts. Angles are clockwise from the top, seen from the stern. "r" is distance from the axis.

| z from | z to | What |
|---|---|---|
| -10.4 | -2.9 | **Grab legs** at 0, 120 and 240 degrees. Each: hip r 2.45 z -2.95, knee r 3.25 z -5.6, wrist r 2.6 z -8.6, claw tip r 0.5 z -10.3. Box-section thigh 0.4 m, shin 0.34 m, tapered claw |
| -10.3 | -7.7 | **Transit stand**: a hub on three rods, welded to the muzzle ring at three points. The three claws latch to the hub |
| -8.3 | -2.7 | **Drill** on the axis: core bit, two rods, drill head |
| -7.7 | -2.7 | **Drill mast** in two sections: three rails at r 0.62 with ties, a rod guide between them, muzzle ring at the end. Three feet on the front bulkhead |
| -7.1 | -5.1 | **Drill tank**, 1 m across, under the mast at 180 degrees, held by two clamps. Valve on its near end |
| -2.85 | | **Leg line**, r 1.75, from 120 round the bottom to 360 degrees. The gap from 0 to 120 is the way in |
| -2.6 | 3.2 | **Drum**: six flats, 4.2 m across the flats, two bays of skin on three bulkheads |
| 3.2 | 9.4 | **Thrust frame** of four struts to a ring round the engine; two ball tanks either side; one engine, one bell |

**Drum, by flat:** top, lower right and lower left carry the hips at the front. The belly is clear for the yard clamps, with the keel beam inside it. Upper left: the driller's cab, 2 m wide, 1.6 m tall, open to the core room through the missing panel. Upper right: rack of three spare rods. Lower left aft: a radiator. Lower right: the cross line, with the cross valve half way along.

**Core room** (z -2.5 to 0.1): lined in scuffed rubber sheet, like a drill floor. Core winch on the front wall in line with the drill, core table, three core boxes on a rack, barrel rack, tool locker. Way in: the opening at the upper right of the front bulkhead, 1.1 m by 1.8 m, between two legs. Open side to the cab.

**Cabin** (z 0.3 to 3.1): lined in cheap brown cloth and bare foil where it has worn off. Bunk, galley locker, table, hour meter, water tank. Doors: one to the core room, one aft into the thrust frame.

**Load path:** bell, engine, thrust ring, four struts, after bulkhead, keel and skins, front bulkhead, mast feet, drill. Legs pull on hip blocks welded to the rim of the front bulkhead, so grip and thrust meet in the same plate.

**Which bay:** legs, rams, drill, engine, tanks, cab controls to the Workshop. Hull, mast, stand, hips to the Press. Core boxes, cab glass to the Vault.

## Order of work
1. Stern: shut the two ball tank valves.
2. Go forward past the cross valve and leave it open. Reach in between the legs and shut the drill tank.
3. Back to the stern line and purge. Look for "Fuel left in lines" to go out.
4. Legs: from the side, hip and ram in one shot, then the claw from the front. Or claw first and the hip last, from inside.
5. Stand, bit, rods, drill head, drill tank, mast.
6. Core room through the front opening: core boxes, winch, table.
7. Cab, rod rack, patches, skins, cabin, stern, keel last.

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
None yet. Expected: `LOADED`, `SHIPS`, `PAR`, `JOBS` and `build` in `src/ships/mod.rs`; ship count and saves in `src/sim.rs` and `src/lib.rs`; the four messages in `src/systems.rs`; lining, stencils and part text in `web/src`; ship lists in the tests.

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
