# Slow Pasture

Ship index 5, file `src/ships/pasture.rs`. A livestock carrier built and run by the Oxgarth Combine. Medium to large: between Tin Orchard and Quiet Thunder in parts, shift length and pay.

Status: paper. See the review log at the end.

## The job
Moves breeding stock between farm stations. She has been empty for years: no animals and no remains aboard, only stalls, troughs, chutes, hoses and a very large air plant.

- **Why it has this shape.** Stock cannot wear magnetic boots, so they need a floor that pulls. One engine burns low and steady for the whole trip, and the push is the gravity. So every floor is a wall across the ship, stern side down, and the pens are stacked along the thrust like storeys in a barn.
- **Sloping sides.** Each pen is a tub: narrow at the ceiling, wide at the floor. Wash water runs down the slope to a gutter at the rim of the floor plate. Four tubs in a stack give a saw-tooth outline that no other ship has.
- **Hammer head.** Animals use far more air than crew. The air plant is a full-width wedge across the bow with a fan drum at each end, and two fat ducts run from it down the shoulders of the stack.
- **Feed.** A hopper on the head drops feed along a chute on the roof, "down" towards the engine, with a spout into each pen.
- **Loading.** A stock race (a short lock with two doors) sticks out of the starboard side of the lowest pen, with the loading ramp still down. It is the only way in or out. Crew walk through the pens to reach the cab, because a second hatch cost money.
- **Heat.** The pens are warmed by burning engine fuel in a tube heater under each ceiling. The heater main runs outside, along the roof edge, where nobody has to wash round it.
- **Stern.** Three ball tanks round a tripod, one long-burn engine, one big bell.

## The Oxgarth Combine
A farming giant that treats a ship as a shed. It shows only in how she is built:
- One white wash-down coat inside and out, one tin of salmon primer for the air plant, everything else bare galvanised.
- Lot and pen numbers stencilled on every pen, gate, drum and tank. The gate number matches the pen it opens to, so the lettering is how you find your way.
- Parts repeat: four identical tubs with the same seams in the same places, one gate type, one duct section. Learn one pen and you know four.
- Cheap habits: one door for crew and stock, two dump valves for seven spaces, and engine fuel piped to the heaters because it was already aboard.

## Hazards: AIR and FUEL, and how each one gets in the way of the other
Nothing new in `src/systems.rs`.

- **Air.** Seven spaces in a row: race (empty), pens 4, 3, 2, 1, air plant, cab. The rest are full and every gate is shut. Two dump valves: one in pen 3, one in the air plant. Each empties whatever is linked to it, so a pen with its gates shut keeps its air. No outside door on the cab or the plant.
- **Fuel.** One heater main, fed from **both ends**: three valves outside at the stern, one inside the air plant at the day tank, which feeds the plant's start-up burner. The purge port is in the plant too, and refuses while any valve is open.
- **Together.** The main lies along the roof, clamped to every deck rim, so a blade on the roof plates or rims meets a full line. The valve that makes the line safe is behind all the air. Light the main with valves open and the fire runs to a tank; the stern tanks sit within blast range of pen 4 and the day tank sits inside the full plant, so a fuel mistake becomes an air burst.

### Order of work
1. Stern: shut the three red valves.
2. Race: in, shut the outer door behind you, open the inner one. The race takes a little air from pen 4.
3. Walk the stack: gates 4 to 3, 3 to 2, 2 to 1, then the plant, then the cab door. Equal pressure, so each opens calmly. Gates alternate side to side.
4. Plant: shut the day tank valve, dump, purge.
5. Back down through the pens, dumping pen 3 on the way, and out through the race.
6. Strip outside gear, then tubs, then fittings, then keel.

Other orders work, and each has a result you can see. Dump pen 3 on the way in and the next gate blows at you. Leave a gate shut and the pen behind it stays full. Open both race doors and the whole stack empties through them, with you in the wind. Slicing a hull plate lets a pen down slowly without a mishap, as on every ship, but it does not save the walk: the last fuel valve and the purge port are still in the plant.

### Air numbers
Worked with the game's own flow rule at every service kit level, all gates open, pens 72 m3, plant 142, cab 28. When either valve says its room is empty, no linked space is above 18 kPa. A burst needs 25. One valve alone left pen 4 at 45 to 58 kPa with a full kit, which is why there are two. A test holds this.

## Shape and structure
x is starboard, y up, z towards the stern; the push is towards the bow, so inside, "up" is the bow.

| Section | z | Size and make |
|---|---|---|
| Cab | -15.6 to -12.5 | Small faceted nose, 2.7 to 3.4 m wide, windows, no outside door |
| Air plant | -12.4 to -8.6 | Wedge 9.2 to 10 m wide, 4.4 to 6.2 m high, salmon plates on two frames |
| Fan drums | plant ends | 3.2 m across, axis sideways, one each end, clamped to the end plates |
| Pens 1 to 4 | -8.6 to 3.8 | Four tubs 3.1 m long: 5.8 x 5.0 m at the ceiling, 7.2 x 6.2 at the floor. Deck plates stand proud as a rim |
| Keel | -8.5 to 8 | Box beam under the rims, welded to each deck, tied to the engine mount |
| Race | z 1.2 to 3.7, starboard | Box lock off pen 4's sloped side, held by the wall and a strut, ramp hinged below its outer door |
| Tank bay | 3.8 to 7 | Three 2.5 m balls on saddles off the last deck, two thrust legs and the keel passing between them |
| Engine | 7.8 to 14.4 | One long engine on a cross mount, one bell |

Outside: two trunk ducts down the shoulders from the plant with a branch into each pen, feed hopper on the plant roof and a chute along the roof ridge with a spout to each pen, wash tank low to port, waste tank low to starboard with a drain pipe, heater main along the starboard roof edge with a branch to each pen.

Inside each pen, all fixed to a deck or wall that is "down" or "beside": two stall rails with a corridor between, a trough under the feed spout, a tube heater under the ceiling. Pen 3 has the dump valve and stacked hurdles, pen 4 a hose reel. The plant holds the blower, two scrubber banks, the day tank and its valve, the purge port and the second dump valve. The cab has a console, a seat facing the bow with its back to the push, and a locker.

About 130 parts and 230 seams.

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

### Review 1 of 7: paper, the idea
The reviewer ported the air rule and ran the numbers. Verdict: not ready to build.

| Fault | What was done |
|---|---|
| The puzzle could be skipped by slicing pens from outside | Fixed. Heater main moved outside across the roof rims. The last valve and purge port are inside, so slicing saves no walk |
| Air and fuel sat side by side and did not interact | Fixed. The main guards the outside, its valve is behind the air, and tanks sit in blast range of full rooms |
| Going in by the nose beat the intended order | Fixed. No outside door on the cab or plant |
| One dump valve said "safe" with pen 4 at up to 58 kPa | Fixed. Second valve in pen 3; worst linked room is now 18 kPa. To be held by a test |
| The prompts give an order the player cannot follow | Fixed in the ship's one warning line, with stencils on gates. The shared prompt text is left alone because all ships use it |
| The race was not a room | Fixed. Seventh room, empty at the start |
| "Gates that blow" cost nothing | Claim removed. The wind is the result; hitting something hard costs safety as on every ship |
| No step up after Winter Assembly | Partly rejected. The brief places a medium ship here and opens it from Winter. It asks for a new order of work, not more hazards |
| A pipe stub between tank and valve would never purge | Fixed. Tanks join their valves directly |
| The scripted player cannot open gates | Accepted. The script gets the gate walk |
| Fuel in the pens had nothing to burn it | Fixed. A tube heater in each pen, and the day tank feeds a start-up burner |
| The corporation was only a colour scheme | Fixed. One door, matching gate numbers, identical tubs, two valves for seven spaces |
