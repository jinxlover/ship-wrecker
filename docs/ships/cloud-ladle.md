# Cloud Ladle

Gas skimmer. Dunmarrow Fuel. Hazards: corrosive chemicals (new) and fuel (original).

Status: paper design. See the review log at the end.

## The job
Dives into the top of a gas giant, swallows air at speed, and climbs out with fuel. The catch is light gas with a little ammonia and water in it. Ammonia ruins engines, so the ship washes the gas with acid. A cold tower then splits the catch, takes oxygen out of the water and mixes it into the fuel. That is why this fuel burns in a vacuum, like all fuel in the game.

| Step | Where | What is there |
|---|---|---|
| 1 Swallow | Mouth, 10 m wide, tapering to the throat | Mouth plates, guide vanes, grit screen |
| 2 Wash | Two wash towers over the wash room | Acid, pumped up from a sump, falling back through the gas |
| 3 Squeeze | Pump room | Compressor |
| 4 Split and mix | One tall splitter tower | Cold column, full of mixed fuel |
| 5 Store | Two big fuel spheres, one each side | Fuel, each behind its own valve |
| 6 Burn | One big engine | On the same line as the mouth |
| Waste | Salt hopper, vent stack | Acid and ammonia make salt. Gas nobody buys goes up the stack |

It skims below orbital speed, so it has weight, and "down" is the planet. Acid falls down the towers for that reason. The flat belly and the raked lower lip hold it up. Two trim fins at the stern and small thrusters at the bow keep it level.

**What it teaches:** look at what crosses your blade. One shot cuts every clamp on its line, and here full pipes run across the outside of the hull, so the plate you want often has something live in front of it. **The trade it comes from:** pipefitters, who prove a line empty before they open it.

**Menu text.** "Swallows the top of a gas giant and boils it down to fuel." Warning: "Acid and fuel run outside the hull. Empty both before you cut near a pipe."

## The corporation
**Dunmarrow Fuel**, a fuel company that runs its ships like a plant. Seen only in how things are built:
- Pipes run outside on racks, so a fitter can swap a length without opening the hull. The hull behind is plain box work. Some lengths are newer than the rest and do not match.
- Every line, valve and vessel carries a hanging plate with a word and a number: `ACID 2`, `FUEL 3`. Words in full. Pipes and valves draw no lettering today, so this needs one small addition to `models.js`, for this ship only.
- Acid and fuel fittings differ in shape as well as paint. Fuel keeps its red wheel and hazard bands. Acid takes the mark the lead's rule gives it. Neither uses the yellow and black band of loaded steel in a new way.
- Worn ochre hull, dark belly, cream vessels. Run-down stains below each flange, where a joint has wept for years.
- Lettering `DUNMARROW FUEL` on the flanks and `CLOUD LADLE` on the cheeks of the mouth. Ladders and work platforms on the towers.

## Shape
Length 25 m, hull 5 m wide, mouth 10 m wide, towers to 8 m. About the bulk of Quiet Thunder.

```
               __      | |  splitter tower
          ____/ _   _  | |
 brow ___/   | | | | | | |     ___ control room, windows look forward over the plant
 ____/       | | | | | | |____/   \__
 \________ ___|_|_|_|_|_|___      |==\
  \       throat  hull             |   > engine
  /-------____ (   sphere  ) ______|==/
 /___________  
   mouth
```

- **Brow.** Scorched plates slope up from the top lip and take the wind for everything behind. The wash towers stand in its shadow; only the head of the splitter clears it.
- **Spheres** sit inside the shadow of the mouth, which is the widest part of the ship.
- The player starts off the bow, looking into the mouth, because that is the new shape. Every other ship starts from the stern.

Not like the others: Mudlark is a stub with a crane, Paper Heron has wings, Tin Orchard is an open truss, Quiet Thunder is a tube in a ring, Winter Assembly is a tall liner with cones. This is a shovel mouth with a refinery behind it.

### Structure
A keel beam from throat to engine. Ring frames on the keel, lofted plates on the frames. The mouth is three frames of growing size. Towers stand on feet on the roof frames. Spheres sit in saddles on arms from the hull frames. The engine bolts to the stern frame at the end of the keel. Pipe racks stand on the flanks and roof.

### Rooms
The last crew left it open to space, so no room holds air. Air is not a hazard here.

| Room | Inside | Lining |
|---|---|---|
| Mouth (open) | Guide vanes, grit screen | Bare scoured steel |
| Wash room | Sump, acid pumps, soda tank, sample bench | Rubber sheet, drip marks |
| Pump room | Compressor, salt hopper, catalyst crates | Bare foil blanket over frames |
| Control room | Two desks, seats, tag lockers, sample case. Windows look forward over the towers | Cream enamel panels |

Two ways in: through the mouth and the throat door into the wash room, or through the stern door above the engine into the control room. A spill in one room never closes the only way out.

## Hazards
**Fuel**, existing rule, unchanged. The network is new: a hoop over the hull joining three sources at three heights, port sphere, starboard sphere and the splitter tower itself, and one leg back to the engine. The purge port is indoors, in the pump room.

**Acid**, the lead's rule. Two wash towers and a sump, joined by lines on the outside of the hull and the roof.

**How they meet.** Three things, none of which needs a new rule:
- Acid and fuel lines share the racks and cross at marked places. One wide shot at a crossing opens both.
- Racks stand in front of hull plates. Emptying both systems first is slow and clean. Shooting plates between full pipes is quick, and one bad angle costs more than it saves. That is the choice the ship offers.
- Going in by the mouth leads past the acid first, going in by the stern leads to the fuel purge first.

**What this needs from the lead's rule**, to check when it is merged: a full vessel can be told from an empty one outside; spilled drops can be seen in a dark room and outflown; a spill can be survived and cleaned up; the soda tank has a use, or goes. **What would be better still**, if the rule does it: acid eats a fuel line open; a blast tears acid lines open. In today's code a blast parts seams without setting anything off, so this design does not promise it.

## Order of work
1. Round the outside: two sphere valves, then the splitter valve on its platform.
2. In by the stern door: purge from the pump room, then forward to the wash room to make the acid safe. Or the other way, in by the mouth.
3. Racks and pipes, then towers from the top down.
4. Spheres and saddles. The best value is here and in the splitter.
5. Brow and mouth plates: wide, flat, easy Press work.
6. Rooms from the stern forward, engine, keel last.

## Name search
Searched the open web, 27 December 2026. Search results only show what was indexed. They do not prove that a name is unused.

| Name | Searched | Found |
|---|---|---|
| Cloud Ladle | alone; with spaceship, game, Steam, tabletop | Kitchen ladles only. **Chosen** |
| Dunmarrow | with fuel company, game, corporation; with surname, place, business, fictional | Nothing by that name. Near names: Dunmarsh (a fan's game setting), Dunsmuir and Dunsmore (surnames). **Chosen** |
| Slow Baleen | with ship, game, spaceship | Baleen class Heavy Tanker in the Traveller tabletop game. Dropped |
| Sour Ladle, Sour Harvest | with ship, game, Steam, tabletop | Nothing by those names. Not used |
| Nine Fathom | with fuel company, game, spaceship, Steam | Nothing by that name. Not used |

## Sources
[NASA, mining the atmospheres of the outer planets](https://ntrs.nasa.gov/citations/20150023027), [CSB, acid tank explosion during hot work](https://www.csb.gov/assets/1/17/Final_Digest_-_Motiva.pdf) (the vapour there came from what the acid had picked up, not from hydrogen; read as a search summary, not in full), [hydrogen in acid plants](https://metso.com/insights/blog/mining-and-metals/hydrogen-formation-in-sulfuric-acid-plants-and-considerations-for-risk-mitigation).

## Shared lines touched
None yet.

## Lead's rule
Not merged yet.

## Review log

**Review 1 of 7, paper: idea, job, corporation, hazards.** Ten faults. Changed:
- Claimed links between acid and fuel that the code does not have. Removed. The links left come from where pipes run, which works with any rule.
- The "real choice" was false. It is now strip the racks first, or shoot between full pipes.
- Fuel network copied Winter Assembly. Now two spheres and a tower on a hoop, with the purge indoors.
- Fuel had no oxygen. The splitter now takes it from water in the catch and mixes it in.
- Nothing shielded the towers. Added the brow, fins and thrusters, and moved the spheres into the mouth's shadow.
- Tags could not be drawn. Planned the change, dropped letter codes, words in full.
- Only one way out, through the acid. Added the stern door.
- No lesson, trade, blurb, waste. Added.
- The start view hid the mouth. The player now starts off the bow.

Rejected: a line that already weeps when the shift starts. It would punish a player for reading the ship first.
