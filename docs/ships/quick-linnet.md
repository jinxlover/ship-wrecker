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

No existing ship has stays, a bare ball in the middle of the hull, or an open cockpit.

## Corporation: Halvane Race Engines
Shows only in paint, lettering, labels and habits.
- Bare polished metal wherever paint can be left off, violet where it cannot, white race number 41.
- Everything numbered and torque-marked: STAY 3 OF 6, ENGINE 7, ONE RACE ONLY, TORQUE 40 NM.
- Nothing is thicker than it needs to be, so strength comes from tension.
- Very little rust: it was cleaned after every race.

## The hazards together
Only rules already in `src/systems.rs`.

Fuel: ball tank with a **tank valve** outside, and a small **start bottle** with a **bottle valve** inside the pump bay. Both feed the engine, so while either is open every line stays full and the purge port refuses. The line is short: a fire reaches a tank in about three seconds, and a tank going up tears the whole skiff apart.

Loaded steel: the band halves and the six stays spring outward when their last seam goes.

How they lock together:
1. The fuel cannot be made safe until the bottle valve is reached, and the bottle valve is behind a cover held by a loaded band. So the first cut on this ship is made beside full fuel lines.
2. Each band half ends in a lug on the bay floor. A full line runs a hand's width from each lug: the feed line on the right, the purge port on the left.
3. **Where you stand decides which hazard you face.** From the side, a level blade runs along the ship and misses the fuel, but the band springs at you. From below, the band springs away from you, but a level blade crosses the fuel line, so it has to be turned with R. From far enough back the band cannot reach you.
4. The cutter at full upgrade is 3.4 m wide, wider than this hull. The blade that was a prize on Winter Assembly is a danger here until the lines are empty.

## Order of work
1. Shut the tank valve.
2. The purge refuses. The display still says one valve is open. The cover says BOTTLE INSIDE.
3. Cut the band lug on the right, blade along the ship. Cut the top joint from above. The cover springs off.
4. Shut the bottle valve. Purge.
5. Free cutting: lines, bottle, pump. Lift the tank out.
6. Free the stays one by one, out of their way, then the arms.
7. Take the engine whole: half the value of the ship.
8. Cockpit, then the backbone last.

## Rooms
- **Cockpit**: one seat, wheel and gauges, lap recorder. Lined with quilted blue fire cloth.
- **Pump bay**: a crawl space with the start bottle, bottle valve, pump and start line. Bare polished metal.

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
