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
- Every rack is numbered. Lens cases are wood. Drawers are labelled.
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

## Shape
Bow is -z, up is +y, metres. About 38 long, 10 wide, 13 high.

1. **Rack deck**, z -12 to 3. An open grid, not a floor: a keel, five cross frames, inner and outer beams. Eight square racks, four a
   side. Six hold lamps that stand *through* the deck: weights below, lenses above. From the side the ship is a comb.
2. **Launch track**, down the middle from the workshop door, over the bow house, and out past the bow, tilted up. Two rails in three
   lengths each, on insulated chairs.
3. **Bow house**, low, under the track, with its hatch in the bow face. Holds the bow battery and bow breaker.
4. **Workshop hull**, z 3 to 14, tumblehome sides: lamp workshop, crew cabin, engine room. All already empty of air.
5. **Wheelhouse**, eight-sided glass on top of the workshop, windows leaning out, so the pilot sees over the lamps.
6. **Post crane** in the after port rack, boom reaching diagonally forward over the deck, held by a forestay and a backstay.
7. One centreline engine. Four holding thrusters at the corners.

Unlike the others: Mudlark is a chunky hull, Paper Heron has wings, Tin Orchard is a truss with pods *beside* it, Quiet Thunder is a
tube in a ring, Winter Assembly is a tall liner. This one is flat in front, tall behind, lopsided, with uprights through the deck.

## Rooms
| Room | Lining | In it |
|---|---|---|
| Bow house | bare painted steel, red lead | bow battery, bow breaker, chain crates |
| Lamp workshop | cream boards over dark green | main battery, main breaker, lamp bench with a live lamp on test, lens cases, tool drawers, polishing wheel |
| Crew cabin | wood | two bunks, table, stove, log chest |
| Engine room | foil | drive pump, gyro, water tank |
| Wheelhouse | wood below glass | helm, chart table, seat |

## The electrics
```
main battery - MAIN BREAKER - run -+- starboard rail 1 = 2 = 3 -+- run - BOW BREAKER - bow battery
   (workshop)        |             +- port rail 1 = 2 = 3 ------+             (bow house)
                 test lamp            each lamp plugs into the rail beside it
```
The rails carry the current. They are also stretched tight, so they are under load. A lamp flashes on the game's normal five-second
coil cycle: dark, a hum, then a flash that burns anyone within about 3.6 m.

## How the two hazards affect each other
- Open the main breaker and nothing stops: the bow battery still feeds every lamp through the rails. The bench lamp beside the
  breaker keeps flashing, which is the clue. Open both, then wait for the drain.
- Cutting a rail to split the circuit does not help either. Both halves still have a battery, the cut ends arc, and the rail springs.
- A rail held only by its cable springs when the cable goes. Dead first, then aside.
- The crane's stays cross above the lamps. The best place to cut them from is out to the side, not above (in their way) and not
  below (among the flashing lamps).
- The valuable lens is bolted to the coil that holds the charge.

## Order of work (one good way)
1. Workshop: main breaker. The bench lamp still flashes.
2. Around the outside to the bow hatch, or down the deck between flashes. Bow breaker. Fourteen seconds of drain start.
3. Use the wait: crane stays, boom and wheelhouse have no power in them.
4. Lamps: lens to the Vault, coil to the Workshop, weight and rack to the Press.
5. Rails, from the side. Clear the racks first or the rail bounces off the lamps.
6. Workshop, cabin, engine room, engine. Keel last.

## Shared lines touched
(filled in as they change)

## Review log
(filled in after each review)
