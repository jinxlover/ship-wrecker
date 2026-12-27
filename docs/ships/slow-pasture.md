# Slow Pasture

Ship index 5, file `src/ships/pasture.rs`. A livestock carrier built and run by the Oxgarth Combine. Medium to large: between Tin Orchard and Quiet Thunder in parts, shift length and pay.

Status: paper. See the review log at the end.

## The job
Moves breeding stock between farm stations. She has been empty for years: no animals and no remains aboard, only stalls, troughs, chutes, hoses and a very large air plant.

- **Why it has this shape.** Stock cannot wear magnetic boots, so they need a floor that pulls. One engine burns low and steady for the whole trip, and the push is the gravity. So every floor is a wall across the ship, stern side down, and the pens are stacked along the thrust like storeys in a barn.
- **Sloping sides.** Each pen is a tub: narrow at the ceiling, wide at the floor. Wash water runs down the slope to a gutter at the rim of the floor plate. Four tubs in a stack give a saw-tooth outline that no other ship has.
- **Hammer head.** Animals use far more air than crew. The air plant is a full-width wedge across the bow with a fan drum at each end, and two fat ducts run from it down the shoulders of the stack.
- **Feed.** A hopper on the head drops feed along a chute on the roof, "down" towards the engine, with a spout into each pen.
- **Loading.** A stock race (a short lock with two doors) sticks out of the starboard side of the lowest pen, with the loading ramp still down.
- **Stern.** Three ball tanks round a tripod, one long-burn engine, one big bell.

## The Oxgarth Combine
A farming giant that treats a ship as a shed. It shows only in how she is built:
- One white wash-down coat inside and out, one tin of salmon primer for the air plant, everything else bare galvanised.
- Stencilled lot and pen numbers on every pen, drum and tank. No crest, no trim. The ship's own name appears once.
- Parts repeat: four identical tubs, one door type, one duct section.
- Cheap habits: the heater fuel line runs straight through the pens, because that was the shortest pipe. One dump valve for the whole ship.

## Hazards: AIR and FUEL, and how each one gets in the way of the other
Nothing new in `src/systems.rs`.

- **Air.** Six linked spaces in a row: cab, air plant, pens 1 to 4. All full, all gates shut. Only one dump valve, inside the air plant. It empties whatever is linked to it. A pen with its gate shut keeps its air. Gates between full rooms open calmly; a gate opened between a full and an empty room blows, and drags you with it.
- **Fuel.** One heater main runs from the stern tanks, through a collar in every pen, to a day tank in the air plant. It is fed from **both ends**: three valves outside at the stern, one inside the bow. The purge port is in the air plant too, and refuses while any valve is open.
- **Together.** The last fuel valve is behind all that air, and the fuel line crosses all four pens. You cannot make the fuel safe without going through the air, and you cannot open the pens with a wide blade until the main is purged, because its collars sit beside the floor rims you want to cut.

### Order of work
1. Stern: shut the three red valves.
2. Race: in, shut the outer door behind you, open the inner one.
3. Walk the stack: gates 4-3, 3-2, 2-1, then the plant. Equal pressure, so each opens calmly. Gates alternate side to side.
4. Plant: open the cab door, shut the day tank valve, dump the air, purge the main. All within a few metres.
5. Out through the cab. Strip outside gear, then tubs, then fittings, then keel.

Other ways work and cost something: going in by the nose opens the ship to space with you in the wind; dumping first means five gates that blow; skipping a gate leaves a full pen that the prompt still names with its pressure.

## Sizes
z runs from bow to stern. Cab -15.6 to -12.5, plant -12.4 to -8.6 (10 m wide), pens to +3.8 in 3.1 m storeys (5.8 m wide at the ceiling, 7.4 m at the floor), tanks to 7, engine and bell to 14.4. About 130 parts.

## Names
Searched the web on 2026-12-27, with games, Steam, tabletop games and brands in the queries. A search can miss things, so none of these is claimed to be unused.

| Name | Searched with | Found |
|---|---|---|
| Slow Pasture (ship) | game, Steam, tabletop, novel, spaceship, brand, farm, Traveller, Lancer, Mothership, Starfinder, board game | No exact match. Nearest: The Slow Farming Company, Singing Pastures |
| Oxgarth Combine | company, farm, agriculture, game, tabletop, Steam | No exact match |
| Not used: Hollow Pasture, Patient Drover, Ostermere, Harrowmark | the same | No exact match. Ostermere is close to a real surname |

Real practice behind it: [EU transport rules for livestock vessels](https://legislation.gov.uk/eur/2005/1/annex/I/chapter/IV/data.html) ask for 30 to 40 air changes an hour and drainage that works in all conditions. [Radiant tube heaters](https://ssl.acesag.auburn.edu/poultryventilation/documents/RadiantTubeHeatPaper.pdf) in barns hang near the ceiling and burn gas.

## Shared lines touched
Kept current as they change.

## Review log
