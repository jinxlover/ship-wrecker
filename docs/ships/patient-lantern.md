# Patient Lantern

A buoy tender. Medium, about the size of Tin Orchard. Ship index 5, opened by a score on Winter Assembly.
Hazards: **power** (lamps, stored charge) and **loaded steel** (launch rails, crane stays). No new system.

## The job
Ships steer by lamps set in open space around moons and planets. Each lamp is a flash coil, a glass lens above it and a
long weight below, so the planet's pull keeps it upright. The tender carries lamps standing in racks, brings dead ones home,
mends them in a workshop on board and slides them out over the bow on a pair of rails. The job is standing still beside
something fragile, so she has one slow engine and four holding thrusters.

## The corporation: Orrow Lights Trust
Old, careful, unhurried. It shows only in things you can see:
- Thick lead-white and buff paint, oxblood deck gear, black below. Brass where hands go.
- Every lamp has a brass number plate. Lens cases and chests are wood.
- Everything has a second supply. The deck lamps are fed from **both ends** of the ship, so they never go dark. That habit is the hazard.
- Hand gear stays: a stayed post crane, not a folding arm.
- Port lamps have a flat (can) weight and red bands, starboard ones a pointed (cone) weight and green bands: shape as well as colour.

## Name search
Searched 2026-12-27 with a general web search. This shows only what those searches returned. It is not a legal clearance.

| Searched | Exact match returned | Near names seen |
|---|---|---|
| "Patient Lantern" + ship, game, Steam, tabletop RPG | none | The Lantern Boat (itch.io), Eternal Lantern (ModDB), LUMENTIDE (Steam) |
| "Patient Lantern" + boat, vessel, spaceship, novel, BoardGameGeek, itch.io | none | the same |
| "Orrow Lights Trust", "Orrow Lights", "Orrow Trust" | none | Orilights (a lamp trademark) |
| "Tallow Wren" + ship, game, Steam, tabletop | none (not used: a second bird after Paper Heron) | Tallowmere, The Black Wren |
| "Pellow Lights Trust" | none (not used: a real surname) | Positive Lights Trust, Leading Lights Trust |
| "Corran", "Hessel", "Skerry Lights Trust" | none (not used: real places and real lights) | Northern Lighthouse Board, Trinity House |

## What the player reads
- Kind: **Buoy tender**. Blurb: "Sets marker lamps in open space and brings dead ones home for repair."
- Warning: "Two breakers feed the lamps, one at each end. Open both, then let the coils drain. Rails, stays and the bow hatch are under load."
- Work orders: deliver the lamp lenses (6), deliver the flash coils (6), lose nothing with 75% salvaged.
- Stencils: BOTH ENDS LIVE, RAILS UNDER LOAD, KEEP LAMPS LIT.
- The word "lighthouse" is not used anywhere a player can see. Lamps are cargo. They have nothing to do with score or unlocking.
- Worth about 14,000 (a medium ship, but opened after Winter Assembly). Target for the scripted player: 8 to 11 minutes.

## Shape
Bow is -z, up is +y, metres. About 38 long, 10 wide, 13 high.

1. **Rack deck**, z -13 to 3. An open grid, not a floor: a keel, five deep cross frames whose webs run down to it in a V, inner and
   outer beams, a narrow walkway down the middle. Eight square racks, four a side. Six hold lamps that stand *through* the deck:
   a short weight below, the lens above, 5.7 m in all.
2. **Launch track** on trestles above the walkway, from the workshop wall over the bow house and out past the bow, tilted up. Two
   rails in three lengths each. A lamp **lies** on a sled between them, lens forward. It has no coil yet: that one is on the bench.
   Lamps go in and out of the workshop in four pieces (weight, coil, frame, lens), never whole.
3. **Bow house**, a small blunt hull at the front, on a stem that rises from the keel. Bow battery and bow breaker inside, against the
   port side. Its hatch is a plain plate in the **starboard** side, held only by a storm bar.
4. **Workshop hull**, z 3 to 14.6, tumblehome sides: lamp workshop, crew cabin, engine room. All already empty of air.
5. **Wheelhouse**, eight-sided glass on top of the workshop, windows leaning out, open to the workshop below by a ladder hole.
6. **Post crane** in the after port rack. The boom is high enough to lift a standing lamp clear of the deck. Forestay to the boom,
   backstay past the wheelhouse to the workshop roof.
7. One centreline engine. Four holding thrusters at the corners.

The shift starts off the starboard bow, so the first sight is the comb of lamps and the track, not the workshop.

Unlike the others: Mudlark is a chunky hull, Paper Heron has wings, Tin Orchard is a truss with pods *beside* it, Quiet Thunder is a
tube in a ring, Winter Assembly is a tall liner. This one is flat in front, tall behind, lopsided, with uprights through the deck.
The lamps, coils, weights and rails get their own models. Quiet Thunder's coil, globe and mast are not reused.

## Rooms
| Room | Lining | In it |
|---|---|---|
| Bow house | bare steel in red lead | bow battery, bow breaker |
| Lamp workshop | cream boards over dark green, windows to port | main battery, main breaker, lamp bench with a live coil on test, hoist with a half-stripped lamp, lens rack, polishing wheel |
| Crew cabin | wood | bunks, table, stove, log chest |
| Engine room | foil | drive pump, gyro, water tank |
| Wheelhouse | wood below glass | helm, chart table, seat |

## The electrics
```
main battery - MAIN BREAKER - run -+- starboard rail 1 = 2 = 3 -+- run - BOW BREAKER - bow battery
   (workshop)        |             +- port rail 1 = 2 = 3 ------+             (bow house)
                 bench coil           each lamp plugs into the rail beside it
```
Why it is built like this:
- A flash coil is superconducting. Let it go flat and it warms up and has to be rebuilt, so lamps are kept charged in the rack and leave lit.
- The rails drive the launch sled, so they carry current. They are stretched between end fittings to stay dead straight, so they are under load.
- The track is long because a lamp must leave slowly, without tipping.
- Two supplies, one at each end, because a dark lamp is the one thing the trust will not allow.

A coil follows the game's normal five-second cycle: dark, a hum, then a flash that burns anyone within about 3.5 m, walls or not.
Each battery plugs straight into its breaker, so with both open nothing on the ship is live.

## How the two hazards affect each other
1. **Power hides behind power.** Open the main breaker and nothing stops. The bow battery still feeds every lamp through the rails.
   The bench coil keeps flashing, and the message counts the breakers still closed.
2. **Both hazards cross at the bow hatch.** The storm bar springs straight out to starboard, at whoever stands in front of the hatch.
   Close to the hatch you are also inside the flash of the foremost starboard lamp. So: free the bar from well back or from one
   side, then go in during the dark part of the flash. Inside the bow house is out of reach of the flash. There is a patient way
   too: come round the bow and keep close to the hull, ahead of the flash.
3. **Another way in.** Any other plate of the bow house can be cut off, clear of bar and lamps. Slower. Meant.
4. **Power guards the steel.** The rails are loaded *and* live. Dead first, then aside. A rail can also be left hanging by its cable:
   then cutting the plug is what makes it spring.
5. **The money sits on the charge.** Each lens is bolted to the frame on top of the coil.

A freed member springs away from the ship's centre line. Rails sit above it, so they jump mostly up. The forestay jumps up, the
backstay up and to port, the storm bar to starboard.

## Order of work (one good way)
1. Workshop: main breaker, on the starboard side by the door, out of the bench coil's reach.
2. Bow: storm bar from a distance, then in between flashes, then the bow breaker. Now the coils drain (14 s with no service kit, 5 s with the best).
3. Forward rails first, or they trap the bow house roof. Then lenses, starboard coils and port weights, which have a clear way out,
   then the port coils and starboard weights through the gap they leave.
4. Trestles, crane stays, boom and post.
5. Wheelhouse, workshop, cabin, engine room, engine. Keel last.

## Shared lines touched
All changes to files the other ships use. Everything is generic or added at the end of a list.

| File | What |
|---|---|
| `src/ships/mod.rs` | `mod lantern`, seven styles at the end of `Style`, a sixth entry in `PAR`, `SHIPS` and `JOBS`, three names at the end of `LOADED`, one arm in `build` |
| `src/sim.rs` | lists sized by `SHIPS.len()`, a fifth entry in `OPENS` (Winter Assembly, 700) |
| `src/lib.rs` | a tail on `lw-ext` for ships after the fifth, written only when it holds something. `lw-save` keeps its 12 numbers. `breakers` in the page state |
| `src/systems.rs` | `live_seam`, `breakers`, the message for a circuit fed from the other end, breaker names in the prompt when there is more than one |
| `src/render.rs` | a lens glows with the coil under it (only the new `Lens` style) |
| `web/src/models.js`, `web/src/parts.js` | seven models, one lining case, lines for the new part names, a sixth set of stencils |
| `web/src/ui.js`, `web/src/main.js` | breaker count when there is more than one, a sixth accent colour, the menu picks the furthest open ship |
| `tests/`, `tools/`, `examples/` | loops over all ships, the scripted player frees a barred hatch and keeps out of live coils, a sixth camera view |

## Measured
Eight scripted shifts, all 100% salvaged: 527, 529, 592, 753, 765, 846, 860, 915 s. Par 1055 s. Scores 889 to 966.
The scripted Winter Assembly shift scores 956, so its gate of 700 can be reached.

## Review log
### Review 1: idea, job, corporation, hazards (paper)
| Fault | Answer |
|---|---|
| The breaker message says "wait for them to drain" while the other battery still feeds the lamps | Fixed in the design: a new message when another breaker still feeds the coils. Quiet Thunder keeps its wording |
| The two hazards never meet in the intended route | Fixed: the bow breaker now sits behind a sprung storm bar in the well between two live lamps |
| Only Quiet Thunder with one more press of E | Same fix. The second supply now changes where you work and when |
| "Use the wait" fails with a good service kit (5 s) | Removed. The order comes from reach, not from waiting |
| The far side of an open breaker can be live, but the rules and the warning call that seam dead | Fixed in the design: such a seam counts as live. Nothing changes on ships with one supply |
| A live rail could be sawn in half with no shock | Rails are built from two pieces, head and foot, so the cutter only parts their fittings. Wrong claim removed |
| The bench lamp could burn the player who reads the clue | Breaker and lamp go in opposite corners, more than 4.5 m apart. A test will check there is safe standing room |
| Both breakers read the same on screen, and nothing counts them | Fixed in the design: named in the prompt, counted in the display, only on ships with more than one |
| Loaded parts always spring away from the centre line; "rail bounces off lamps" costs nothing | Claims rewritten to match the rules |
| No reason for charged lamps, tight rails, long track | Reasons added |
| Player words missing | Added |
| Close to the theme the owner removed (a lighthouse and earned lamps) | The brief asks for this trust, so it stays, but the word is not shown to players and lamps are only cargo |

### Review 2: engineering, silhouette, rooms, order of work (paper)
| Fault | Answer |
|---|---|
| A 6.9 m lamp cannot be launched, lifted or repaired | Fixed: weights shortened to 1.9 m, lamps launched lying down, boom raised, lamps enter the workshop in pieces |
| The bow cross frame blocks the bow hatch | Fixed: bow house moved clear of the frame and the hatch moved to its side |
| The bar never springs at anyone and the flash does not guard it | Fixed: the hatch now faces starboard, so the bar springs at whoever stands in front, inside the flash of the nearest lamp. The text now says what really happens. The cutter still reaches the bar from a safe distance: that is the skill, so it stays |
| A bar does not hold a sliding door shut | Fixed: a plain plate held only by the bar |
| The scripted player and test helpers cannot reach the bow breaker, and could still pass with no safety | Fixed in the plan: both learn to free the bar and to keep out of the flash. The test must also show that no live power was cut |
| The bench coil burns people in the next room | Fixed: smaller coil, longer workshop, windows on that side so it can be seen from outside |
| Seen from the stern she is a second Mudlark | Fixed: the shift starts off the starboard bow |
| Lamps would look like Quiet Thunder's parts | Fixed in the plan: own models |
| Deck, bow house and rails have no support | Fixed: V webs to the keel, a rising stem, trestles on the bow house, a strut under the overhang |
| Loose parts will jam | Order of work rewritten. To be measured on the first scripted run |
| Workshop is a big empty box | Fixed: roof lowered, hoist, lens rack and polishing wheel added |
| Wheelhouse has no way in, backstay lands on nothing | Fixed: ladder hole, backstay lands on the after roof |
