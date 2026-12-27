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

## What the player reads
- Kind: **Buoy tender**. Blurb: "Sets marker lamps in open space and brings dead ones home for repair."
- Warning: "Two breakers feed the lamps, one at each end. Open both, then let the coils drain. Rails, stays and the bow hatch are under load."
- Work orders: deliver the lamp lenses (6), deliver the flash coils (6), lose nothing with 75% salvaged.
- Stencils: BOTH ENDS LIVE, RAILS UNDER LOAD, KEEP LAMPS LIT.
- The word "lighthouse" is not used anywhere a player can see. Lamps are cargo. They have nothing to do with score or unlocking.
- Worth about 14,000 (a medium ship, but opened after Winter Assembly). Target for the scripted player: 8 to 11 minutes.

## Shape
Bow is -z, up is +y, metres. About 38 long, 10 wide, 13 high.

1. **Rack deck**, z -12 to 3. An open grid, not a floor: a keel, five cross frames, inner and outer beams, a narrow walkway down
   the middle that stops short of the bow. Eight square racks, four a side. Six hold lamps that stand *through* the deck: weights
   below, lenses above. From the side the ship is a comb.
2. **Launch track**, on trestles above the walkway, from the workshop door, over the bow house and out past the bow, tilted up. Two
   rails in three lengths each. A lamp stands on a sled between them.
3. **Bow house**, a small blunt hull at the front. Bow battery and bow breaker inside. Its hatch faces aft, into the well between
   the two foremost lamps, off centre to starboard.
4. **Workshop hull**, z 3 to 14, tumblehome sides: lamp workshop, crew cabin, engine room. All already empty of air.
5. **Wheelhouse**, eight-sided glass on top of the workshop, windows leaning out, so the pilot sees over the lamps.
6. **Post crane** in the after port rack, boom reaching diagonally forward over the deck, held by a forestay and a backstay.
7. One centreline engine. Four holding thrusters at the corners.

Unlike the others: Mudlark is a chunky hull, Paper Heron has wings, Tin Orchard is a truss with pods *beside* it, Quiet Thunder is a
tube in a ring, Winter Assembly is a tall liner. This one is flat in front, tall behind, lopsided, with uprights through the deck.

## Rooms
| Room | Lining | In it |
|---|---|---|
| Bow house | bare steel in red lead | bow battery, bow breaker, line crates |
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
Why it is built like this:
- A flash coil is superconducting. Let it go flat and it warms up and has to be rebuilt, so lamps are kept charged in the rack and leave lit.
- The rails drive the launch sled, so they carry current. They are stretched between end fittings to stay dead straight, so they are under load.
- The track is long because a lamp must leave slowly, without tipping.
- Two supplies, one at each end, because a dark lamp is the one thing the trust will not allow.

A lamp follows the game's normal five-second coil cycle: dark, a hum, then a flash that burns anyone within about 3.6 m, walls or not.
Each battery plugs straight into its breaker, so with both open nothing on the ship is live.

## How the two hazards affect each other
1. **Power hides behind power.** Open the main breaker and nothing stops. The bow battery still feeds every lamp through the rails.
   The bench lamp keeps flashing, and the message says another breaker is still closed.
2. **Steel guards the second breaker.** The bow hatch is held by a sprung storm bar, under load. It can only be reached in the well
   between the two foremost lamps, which are still flashing. The bar jumps to starboard. So: stand to port or on the middle line,
   work in the dark part of the flash, and do not stand in front of the bar. There is a patient way too: from above and behind there
   are spots with a view of the hatch that the flash cannot reach.
3. **Another way in.** The bow house can be opened from the front by cutting off a plate, clear of the lamps. Safer and slower. Meant.
4. **Power guards the steel.** The rails are loaded *and* live. Dead first, then aside. A rail can also be left hanging by its cable:
   then cutting the plug is what makes it spring.
5. **The money sits on the charge.** Each lens is bolted to the coil below it.

A freed member springs away from the ship's centre line. Rails sit above it, so they jump mostly up. The forestay jumps up, the
backstay up and to port, the storm bar to starboard.

## Order of work (one good way)
1. Workshop: main breaker, from the starboard side, out of the bench lamp's reach.
2. Bow well: storm bar between flashes, then the bow breaker. Now the coils drain (14 s with no service kit, 5 s with the best one).
3. Lamps: lens to the Vault, coil to the Workshop, weight and rack to the Press. Working down the deck clears the track.
4. Rails, trestles, crane stays, boom and post.
5. Wheelhouse, workshop, cabin, engine room, engine. Keel last.

## Shared lines touched
(filled in as they change)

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

