# Quick Linnet

A one-seat racing skiff from **Halvane Race Engines**, a racing team that sells engines. Hazards: **fuel** and **loaded steel**. Ship index 5, opened by a score on Winter Assembly. Smaller than Mudlark (target under 60 parts, 90 seams, and a hull half as wide).

Status: paper design. Nothing built yet.

## Job
Races around marker buoys: hard burn, turn end for end, hard burn again. It carries one pilot, one race of fuel and nothing else. What the team really sells is the engine, so the ship is built to be taken apart round it.

## Shape, and why
Seen from the side it is a long diamond of taut rods with a ball and an engine threaded through the middle.

- **Engine**: one, as wide as the hull, with a wide bell. A third of the length.
- **Ball tank**: a ball holds the most fuel for the least metal. It sits bare in a ring, between the seat and the engine.
- **Three arms**, at the top and to either side below, reach out from the tank ring. Each ends in a turn jet. Long arms make weak jets turn the ship fast, which is what wins at a buoy.
- **Six stays**: rods from each arm tip forward to the nose and aft to a hoop round the engine. Arms and cockpit are too thin to stand the push alone. The stays are wound tight so nothing goes slack at full burn. That is the loaded steel.
- **Cockpit**: a V-bottomed shell like a racing hull, open at the top, because the pilot wears a suit. It hangs off the front of the backbone and the three forward stays hold its nose steady.
- **Pump bay**: between tank and engine, closed by two curved covers that a **clamp band** squeezes on. Clamp bands are real: rockets hold satellites on with them, and the stored tension is the danger when one is undone.

Quiet Thunder also holds things out from its hull, on a closed ring. This is the opposite: an open spindle of thin rods, nothing round it, with a bare ball in the middle. The cockpit is open to space, which no other ship's is.

## Corporation: Halvane Race Engines
Shows only in paint, lettering, labels and habits.
- Bare polished metal wherever paint can be left off, violet where it cannot, white race number 117 on the bow.
- Everything numbered, down to the stays.
- Nothing is thicker than it needs to be, so strength comes from tension.
- Very little rust: it was cleaned after every race.

## Size and layout
Metres. The ship points along -z; angles run clockwise from the top, seen from behind. About 10.0 long, 6.0 across the arms, hull 2.6 across. Mudlark is 11.9 long, 8.6 across, hull 4.5.

| Where (z) | What |
|---|---|
| -4.1 | Nose plate, with three lugs for the forward stays |
| -4.1 to -1.95 | Cockpit: five-sided, flat on top, V below. Windscreen on the front of the flat; the back of it is open |
| -1.95 | Cockpit bulkhead |
| -0.9 | Ball tank, radius 1.0, in the tank ring. Arms at 0, 120 and 240 degrees, 3.1 to the tip jets |
| 0.3 | Tank bulkhead |
| 0.3 to 1.9 | Pump bay, radius 1.4. Fixed floor below (120 to 240 degrees), covers above left and right, one clamp band half on each cover at z 1.1 |
| 1.9 | Engine mount |
| 2.0 to 4.7 | Race engine, radius 0.95. Tail hoop round it at 4.0, where the three aft stays end |
| 4.7 to 5.9 | Engine bell |
| -2.1 to 2.1 | Backbone beam under tank and bay. The yard clamps hold it. It is the last part to go |

What holds what: the backbone carries the cockpit bulkhead, tank ring, tank bulkhead and engine mount. The nose hangs from the forward stays as well as the cockpit shell. The engine hangs from its mount and is steadied by the hoop. The covers are held by nothing but the band. The band halves meet at the top and each ends in a lug on the bay floor, at 120 and 240 degrees.

## The hazards together
Only rules already in `src/systems.rs`. What each line of this section rests on is in brackets.

**Fuel.** Two tanks, each with a red valve: the ball tank's **tank valve** is outside, the **start bottle's** valve is inside the pump bay. The feed line runs from the tank valve along the lower right side to the back of the engine. The return line, with the purge port on it, runs along the lower left. The start line goes from the bottle through the engine mount to the engine. While either valve is open every line is full and the port refuses to purge. [`nets`, `press_use`]

**Loaded steel.** Two band halves and six stays spring outward when their LAST seam goes. [`detached`]

How they lock together:
1. The fuel cannot be made safe until the bottle's valve is reached, and it is behind a cover held by a loaded band. So the first cuts on this ship are made beside full lines.
2. A fuel **collar** sits a hand's width from each band lug: the joint in the feed line on the right, the purge port's collar on the left. A blade laid across the ship takes lug and collar together and lights the line. Laid along the ship it takes the lug alone. The collars are outside the covers, in plain sight, and both light up under the blade before the shot. [`fan`, `marked`]
3. Order decides the spring. Lug last, seen from the side: you are in the band's way. Top joint last, seen from above: it passes you. So the good order is lug first, blade along the ship, then the top joint from above.
4. The aft stays end on the hoop beside the feed and return collars at the back of the engine. Starting on the stays before the purge puts the same question again.
5. The cutter at full upgrade is 3.4 m wide, more than this hull, and it cannot be made narrower.

What a mistake costs:
- Cutting the feed or return with the tank valve shut: the line burns, 20 safety, and hurts anyone within 1.7 m. It stops at the engine, because a flame does not cross it. It cannot reach the bottle. So shutting the tank valve first really does make the first cuts survivable.
- The same with the tank valve open: at least 1.4 s along the line, 3 s cooking, then the ball tank goes and takes the bottle with it. The blast tears every seam within 4.4 m.
- Cutting the start line's collar at the engine: the bottle goes, and the ball tank within 4.5 m of it goes too, shut or not.
- Blowing the bottle on purpose from out of range opens the covers for nothing, but costs 80 safety and scorches or destroys the tank, bottle, valves and engine. A test must show that it scores worse than doing the job.

The covers are built of several plates, so one shot cannot split them and open a side door [`spans`]. A test must show that the bottle's valve cannot be seen from anywhere outside while the covers are on.

## Order of work
1. Shut the tank valve.
2. Try the purge: it refuses, and the display still says one valve is open. The right cover says FUEL VALVE INSIDE.
3. Cut the right lug, blade along the ship. Cut the top joint from above. The cover springs away.
4. Shut the bottle's valve through the opening. Purge.
5. Lines, bottle and pump out. Tank out of its ring.
6. The stays, one at a time and from one side. Then arms and jets.
7. The engine, whole: about a third of the ship's value.
8. Cockpit fittings, then the shell, then the backbone.

## Numbers
Worth 3600 (Mudlark 1400, Paper Heron 3000), set by a shift of about two minutes: near Quiet Thunder's pay per minute, no better. Opens at 700 on Winter Assembly. Work orders: deliver the race engine, deliver all six stays, lose nothing.

Warning on the menu: "A second fuel valve is under the pump cover. The band that holds the cover is under load."

## Rooms
- **Cockpit**: one seat, controls, lap recorder. Lined with quilted blue fire cloth.
- **Pump bay**: a crawl space with the start bottle, its valve, the pump and the start line. Lined with white heat-proof tile, to keep engine heat off the tank.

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
None yet.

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
