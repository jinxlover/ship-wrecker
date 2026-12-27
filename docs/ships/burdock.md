# Slow Burdock

An asteroid prospector: three grab legs clenched shut round a core drill. Ship 6 (index 5), file `src/ships/burdock.rs`. Opens with a good score on Winter Assembly.

## The job
It backs nothing and lifts nothing. It noses up to a rock, opens its legs, clenches them on the stone and drills. A drill in free fall pushes itself off the rock, so something has to hold on. Here the legs hold and the engine leans on the bit. The inner barrel comes back up through the hollow rods into the core room, where the core is boxed. The rock is claimed or left on the strength of those boxes.

- **Shape follows from that.** One engine, on the same line as the drill, so its push goes straight down the rods. Legs hinged round the front of a short six-sided drum. The driller sits in a cab on the outside of the drum, facing the bit. No wings, no wide hull, no second engine.
- **Side view:** a short fat drum, a bud of three bent legs closing to a point ahead of it, one big bell behind, a cab on one shoulder and an odd tank on the other.

## The corporation: Tenpeg
Holds claims, and rents tired ships to miners by the day. Buys ships old, keeps them working, spends nothing on looks. Ten pegs mark out a claim.

It shows only in paint and habits:
- Putty grey house paint, worn, with a plum band round the drum and the unit number, 31. No white, no gloss.
- Replacement panels stay the colour they came in: olive, slate blue, red primer, bare steel.
- Repairs are riveted patches on top of the hull, never new panels. They are real parts that come off.
- One leg came off another ship and is a different colour, with a splint bolted along its shin.
- A long-range tank strapped on the shoulder, plumbed in wherever a pipe could be reached.
- An hour meter in a cage by the cabin, because the hirer pays by the hour.
- Labels: TENPEG 31, DRY HIRE, LEGS, HIRE TANK, HOURS. Trade words, not jokes.

## Layout
Drill and engine on the z axis, bow at -z. About 19 m long, 7 m across the legs.

| From | To | What |
|---|---|---|
| -10.0 | -9.3 | Core bit, inside the muzzle ring |
| -9.3 | -3.1 | Open drill mast: three rails, two frames, the drill string on the axis, the drill head at the back |
| -9.6 | -2.6 | Three grab legs at 12, 4 and 8 o'clock, hinged to the front ring, claws latched to the muzzle ring |
| -3.0 | 0.3 | Core room: barrel tail, core trough, core boxes, rod rack |
| 0.3 | 3.4 | Cabin: bunk, galley, table, hour meter |
| 3.4 | 9.0 | Open thrust frame: two ball tanks, one engine, one bell |

The drum has six flats. Three carry legs. The belly flat stays clear for the keel and the yard clamps. The driller's cab sits on the upper left flat, open to the core room. The hire tank sits on the upper right flat under two steel straps.

## Hazards
Two, both already in the game: **loaded steel** and **fuel**. No air (the hirer left the hatches open and the rooms are empty), no live power.

**Loaded steel.** A sprung hip throws each leg open. A ram run on fuel pulls it shut. On the way to the yard the legs were latched shut, so all three springs are wound. The last seam that lets go of a leg sends it outward. Tank straps are in tension too.

**Fuel.** The rams use fuel as their hydraulic fluid, as some jet engine actuators do. So the fuel does not stop at the engine: a line runs forward and rings the drum right behind the leg hips.

**Together:**
1. The one safe place to free a leg is behind it or beside it. Behind it is the fuel ring. So the fuel has to be dealt with before the legs, or the cut that frees the leg lights the ring.
2. The network has two halves joined by the **leg valve**. Two ball tanks feed the stern half. The hire tank feeds the ring half. Shutting the two tanks you can see together is not enough: the third is on the shoulder and still feeds the ring.
3. The purge port is on the stern half. Shut the leg valve and the ring keeps its fuel however often you purge. The right order is: shut three tanks, leave the leg valve open, purge once. Every other ship teaches "shut every valve". This one asks what each valve is between.
4. A burning ring runs under all three hips. If the fire reaches the hire tank, the blast tears hips loose and the legs fly.

The way out is always there: open the leg valve, purge again. The display already says "Fuel left in lines".

## Order of work
1. Go round: hire tank valve on the shoulder, then the two ball tank valves aft. Leave the leg valve.
2. Purge at the stern. Check the display is clear.
3. Legs, one at a time: fuel hose, ram, claw latch, then the hip from the side. Tow each whole to the Workshop.
4. Muzzle ring, drill string, drill head, mast.
5. Core room through the front, core boxes to the Vault.
6. Hire tank and cab off the shoulders, then patches, skins, cabin, thrust frame, keel.

A fast player shuts the leg valve on purpose after purging nothing but the stern and works two ends; that is allowed, and risky.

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
- Fuel as hydraulic fluid: [Hackaday on the Saturn V](https://hackaday.com/2024/11/11/why-the-saturn-v-used-kerosene-for-its-hydraulics-fluid).
- Trapped pressure between closed valves: [CSB, Goodyear 2008](https://www.csb.gov/assets/1/20/Case_Study.pdf), [OSHA letter on bleeding trapped fluid](https://www.osha.gov/laws-regs/standardinterpretations/2011-08-30).

## Shared lines touched
None yet.

## Review log
