# Cloud Ladle

Gas skimmer. Dunmarrow Fuel. Hazards: corrosive chemicals (new) and fuel (original).

Status: seven reviews done. Built and playable, seventh in the list, after Iron Laundry. The review log is at the end. Where the paper design and the built ship differ, "As built" is right.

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

**Menu text.** "Swallows the top of a gas giant and boils it down to fuel." Warning: "Shut the red valves and purge first: a dead leg over FUEL 2 lets go in three minutes. Then blow the pipes out from the roof levers, and vent."

## The corporation
**Dunmarrow Fuel**, a fuel company that runs its ships like a plant. Seen only in how things are built:
- Pipes run outside on racks, so a fitter can swap a length without opening the hull. The hull behind is plain box work. Some lengths are newer than the rest and do not match.
- Every line, valve and vessel carries a hanging plate with a word and a number: `ACID 2`, `FUEL 3`. Words in full. Pipes and valves draw no lettering today, so this needs one small addition to `models.js`, for this ship only.
- Acid and fuel fittings differ in shape as well as paint. Fuel keeps its red wheel and hazard bands. Acid takes the mark the lead's rule gives it. Neither uses the yellow and black band of loaded steel in a new way.
- Worn ochre hull, dark belly, cream vessels. Run-down stains below each flange, where a joint has wept for years.
- Lettering `DUNMARROW FUEL` on the flanks and `CLOUD LADLE` on the cheeks of the mouth. Ladders and work platforms on the towers.

## Shape
27 m long, 11 m across the mouth, hull 4.6 m wide. Heights are from the centreline.

```
                                    || splitter, to 8.2
        brow, to 5.7       __       ||
      ____________________/  | _  _ ||
     /  /strut  ==duct==>|   ||   |[]|  vent
    /__/________________ |___||___|__|____/---------\
 mouth  vanes  screen   throat wash |  pump  |control |==mount==(engine)==bell
    \___________________ |__________|(sphere)|________|
```

- **Brow.** Two scorched plates slope from the top lip up to 5.7 m and take the wind for the wash towers. Only the splitter clears them. They stand on two struts and a cross beam.
- **Gas ducts.** Two fat ducts climb out of the throat and run aft into the wash towers. Clean gas leaves the tower heads, drops into the compressor on the pump room roof, and goes from there to the splitter. All of it is outside, for repair.
- **Spheres** are 2.9 m across and 12.8 cubic metres each, the biggest tanks in the yard. They hang low at the flanks, 5.45 m out, inside the 5.5 m half width of the mouth.
- Towers are unequal and off the centreline, so they do not read as a row.
- The player starts 40 degrees off the starboard bow, on the sunny side. Work lamps light the mouth.

Not like the others: Mudlark is a stub with a crane, Paper Heron has wings, Tin Orchard is an open truss, Quiet Thunder is a tube in a ring, Winter Assembly is a tall liner with cones. This is a shovel mouth with a refinery behind it.

### Frames
| Station | z | Half width | Half height | Centre height | Made of |
|---|---|---|---|---|---|
| Lip | -13.0 | 5.5 | 3.2 | -0.5 | Four parts, longest 6.8 m |
| Gullet | -9.8 | 3.9 | 2.8 | -0.25 | Four parts |
| Throat | -6.6 | 2.3 | 2.3 | 0 | Bulkhead with door |
| Wash / pump | -2.2 | 2.3 | 2.3 | 0 | Bulkhead with door |
| Pump / control | 2.4 | 2.3 | 2.3 | 0 | Bulkhead with door |
| Control front | 3.7 | 2.3 | 2.9 | 0.6 | Ring. The step between is the window |
| Stern | 7.0 | 2.3 | 2.9 | 0.6 | Bulkhead with door above the engine |

A keel in lengths under 5 m runs from throat to stern. Two chin beams carry the lower lip back to the throat, and two cheek beams carry the sides. Anything outside clamps to the plate it stands on, over a frame, with a wide foot. So a tower always comes off before the roof under it.

### Rooms
The pump room holds air, which is what blows the acid pipes clear. The other two are open to space. Every lane is at least 1.2 m clear.

| Room | Inside | Lining |
|---|---|---|
| Mouth (open) | Two guide vanes 3 m apart, grit screens each side of a 1.4 m gap where the middle panel is gone | Bare scoured steel |
| Wash room, 4.4 m | Sump under the deck, acid pumps, soda tank, sample bench | Rubber sheet, drip marks |
| Pump room, 4.6 m | Fuel pump, drive motor, salt hopper, catalyst crates | Bare foil blanket over frames |
| Control room, 4.6 m | Two desks, seats, tag lockers, sample case. Windows look over the plant | Cream enamel panels |

Two ways in: the mouth and the throat door, or the stern door above the engine. A spill in one room never closes the only way out. Two lamps a room, on different frames.

## Hazards
**Fuel**, existing rule, unchanged. The network is new: a hoop over the hull joining three sources at three heights, port sphere, starboard sphere and the splitter vessel itself, and one leg down the starboard flank to the engine. Each valve clamps straight onto its vessel. The purge port sits where the leg leaves the hoop, so no cut can leave more than the end of one leg full.

**Acid**, the lead's rule. Two wash towers and a sump, joined by lines on the outside of the hull and the roof.

**How they meet.** Three things, none of which needs a new rule:
- Acid and fuel lines share the racks and cross at marked places. One wide shot at a crossing opens both.
- Racks stand in front of hull plates. Emptying both systems first is slow and clean. Shooting plates between full pipes is quick, and one bad angle costs more than it saves. That is the choice the ship offers.

**What this needs from the lead's rule**, to check when it is merged: a full vessel can be told from an empty one outside; spilled drops can be seen in a dark room and outflown; a spill can be survived and cleaned up; the soda tank has a use, or goes. **What would be better still**, if the rule does it: acid eats a fuel line open; a blast tears acid lines open. In today's code a blast parts seams without setting anything off, so this design does not promise it.

## As built
Seventh ship (index 6), opened by a score of 700 on Iron Laundry. Built in `src/ships/ladle.rs`; its own models are in `web/src/ladle.js`.

**The acid plant** uses the lead's rule. One change of plan came with it: the levers blow with the pump room's air, so the pump room now holds air and has an air valve on the roof. The other two rooms are open to space.

| Run | Lever | Path | Ends in |
|---|---|---|---|
| Top, the feed | TOP, on the roof behind the wash towers | Tower 2, over the roof, wash pump on the starboard flank, then up again to both tower heads | Acid drum, starboard |
| Bottom, the drain | BOTTOM, beside it | Tower 1, down the port shoulder, along the flank under the fuel hoop | Slop drum, port, aft |

A blow takes 35 kPa of the 101 in the pump room. A spare flask on the roof fills it once more. The two towers, the two drums and the sump under the wash room deck stay full. They can be sent to the Workshop whole.

**Dead legs** stay full after a blow. Where each slot points (`cargo run --release --example acid -- 6`):

| Hangs on | First hit | When that is gone | Lesson |
|---|---|---|---|
| Acid drum, starboard | Catch meter on the mouth | Mouth cheek plate | Small, dear and far off. Learn it here |
| Roof pipe | Compressor | Space | Take the compressor off first |
| Roof pipe, starboard end | **Fuel valve 2** | Fuel line, then fuel sphere | Acid opens fuel. Shut and purge first |
| Wash tower 2 | Compressor | Fuel line | As above |
| Wash tower 1 | Splitter | Space | Dear, and far enough off to miss |
| Port flank, forward | **Fuel valve 1** | Fuel line, then space | As valve 2 |
| Port flank, middle | **Fuel hoop** | Space | Take the hoop off first |
| Slop drum, port | Skimmer engine | Engine bell | Take the engine off first |
| Port flank, aft | Side plate | Plant window | Plate shields glass, until you take it |
| Wash room pipe | Throat door | Cheek beam | Do not stand in the doorway |
| Pump room pipe | Fuel pump | Side plate | Take the pump out first |
| Two on the bilge pipe, under the pump room | **Catalyst bed** | Deck plate | The last job, see below |

`no_slot_marker_lies` in `tests/ladle.rs` opens every leg with none, one and two of these taken away, and checks that only the marked part is spoiled.

**The last job.** The catalyst bed is the dearest thing on the ship. It lies in the bilge under the pump room deck, out of reach from outside. It lies in a box: a floor on the keel, and skirts that hang from the deck. `the_bed_is_reached_from_the_deck` holds that no shot from outside reaches its clamps, with every belly, bilge and side plate gone. Blow the acid, vent the room, lift the deck, then cut two clamps with a full dead leg beside each. Turn the blade so it misses them.

Four legs hang on vessels worth real money, not on cheap pipe. Sending a vessel with a full leg on it is a mishap, so leaving the legs shut costs more than opening them well.

This is how the two hazards meet, with no new rule: acid that lands within 0.45 m of a seam opens it after five seconds, and a fuel seam that opens while full burns.

**Soda drums:** one on each forward flank, one on each flank by the fuel spheres, one in the wash room.

## Order of work
| Job | Biggest piece | Free it first | Frees |
|---|---|---|---|
| Make safe: three fuel valves, purge, then the acid | | | |
| Pipes and brackets, 10 to 14 lengths of 3 to 5 m | 5 m | | Flank and roof plates |
| Ducts, compressor, splitter, wash towers | 4 m | Pipes on them | Roof plates |
| Spheres, then saddles | 2.9 m | Hoop | Side plates |
| Brow, mouth plates, vanes, screens | 6.8 m wide lip beam | | Mouth beams |
| Rooms from the stern | 3 m | Roof or side plate | Decks |
| **Sump, under the wash room deck.** The last hazard: the acid that ran down from the towers ends here | 3 m | Deck | Keel |
| Engine, keel | 4.6 m | | |

The mouth and the plant can be done in either order. Every part is under 7 m on its longest side and the bays are 8.4 m.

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
| File | What |
|---|---|
| `src/ships/mod.rs` | `mod ladle`, one entry each in `PAR`, `SHIPS`, `JOBS`, one arm in `build` |
| `src/sim.rs` | `N`, the number of ships. Save arrays and limits use it instead of 5 or 6. One entry in `OPENS` |
| `src/systems.rs` | The prompt on a door to the room whose air clears the acid pipes |
| `web/src/ui.js`, `web/style.css`, `web/src/geo.js` | The ship list shrinks to fit; a full lettering sheet is reported |
| `src/lib.rs` | The extra save adds three numbers a ship after the fifth, in the lead's order. The first 15 and the 12 in the main save are unchanged |
| `src/acid.rs` | `acid_start` only: this ship's six loose beads hang in its own mouth, not where Iron Laundry's throat is |
| `tests/`, `examples/` | Loops run over `N`. `plays_the_cloud_ladle`, `seams_of_the_cloud_ladle`. The scripted player does not send a piece that still holds acid |
| `web/src/models.js` | An import and two one-line hooks to `ladle.js` |
| `web/src/main.js`, `web/src/parts.js` | One accent colour, words for new parts, one stencil list |
| `tools/browser-test.mjs`, `tools/shot.mjs` | Know the new ship |

## Lead's rule
Branch `claude/fervent-gauss-sy493v`. Merged at `ed03b6d`, `8504c11` (acid spoils good parts), `4c9dbc4` (their drawing, sounds, lever and dead leg models), `abb3e24` (seals that give out, spouts, soda that hangs), `24dc44d` and last `bda37ed`. Parts with the same name on both ships use the lead's words.

With `abb3e24` every dead leg here has a spout and a seal with its own time, 3:00 to 18:00, set in the list in `ladle.rs`. The leg over fuel valve 2 goes first, at 3:00. If the fuel is still in the lines then, three tanks can go up. If it was shut and purged, only the valve is spoiled. Their Iron Laundry finishes again at this commit.

Merged again at `24dc44d`, their review 4, before Review 6 here: a shot dead leg now empties through its spout. Eight shifts after it: 95 to 100%, 618 to 901 s, 779 to 971 points, so par is 1235.

Measured then: by the book 870 to 958 over eight shifts, all at 98 to 100%, 650 to 1143 s, so par is 1300. Means of four: by the book 930, legs never opened 695, legs last 689, no looking 670, cut wet 644, sent off wet 621.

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

**Review 2 of 7, paper: engineering, silhouette, rooms, order.** Ten faults. Changed:
- No gas path from mouth to towers. Added big ducts all the way through, outside, and moved the compressor out onto the roof.
- The grit screen blocked the bow way in. The middle panel is gone, 1.4 m clear.
- Mouth frames were 10 m rings, too big for a bay and impossible to cut. Now four parts each, with chin and cheek beams back to the throat.
- Spheres were too small where they stood. Slimmer hull, wider mouth, numbers given.
- Towers and arms stood on frames that plates cover. They now clamp to the plates.
- Valves were not on their vessels and the purge port sat at a dead end. Both moved.
- The brow had no support. Added struts and a cross beam.
- Dim start view and no numbers for any room. Added a start point, lamps, a station table and a lane width.
- The order of work faded out. The sump is now the last hazard.

Rejected: dropping work platforms because they go to another bay. Platforms are built into the tower part they belong to.
Kept as a risk: from the stern quarter in the menu it still shows round vessels and an engine, as Winter Assembly does. The ducts, the splitter and the wide lip have to carry it. Review 5 checks this in pictures.

**Review 3 of 7, first playable: clear, fair, no cheats, no dead ends.** Ten faults. The worst was real: players who left every dead leg shut scored 903 against 864 for doing the job. Changed:
- Four dead legs moved onto the towers and drums, so leaving them shut costs a dear vessel. Means of four players each: by the book 892, legs left shut 826, opened without looking 731, sent off wet 713, all cut wet 705. The `ladle_` tests in `tests/play.rs` hold that order.
- The menu warning left out venting and the dead legs. Rewritten in the order the job is done.
- The two levers could not be told apart. Each has a plate on a post, tipped to be read from above and aft, and towers and pipes carry the same word as their lever.
- Loose beads hung in the throat door and the way in. Moved off both.
- Soda was out of reach of most dead legs. Two more drums, by the fuel spheres.
- Par was a placeholder. Now double the fastest of eight shifts.
- Full pipes now point their slots at a chosen thing, not along an axis.

Also changed: the seam test opened dead legs in list order onto parts still in place, and caught others with a wide shot. Its player now uses the marks, turns the blade, opens dead legs last and puts freed parts aside while the acid flies. It still allows no mishap at all. The lead allowed their ship to lose parts to acid in this test. With the player fixed it does not need that, so neither ship is allowed any.

Not changed, because the rule is the lead's:
- The spare flask can be emptied into an open room, and still says the room is full.
- The air valve says its air clears the pipes. That can be read as "vent to clear them".
- Cutting a dead leg first and then blowing sprays from the stub with no warning on the lever.
- A pipe that moves while it drips throws acid where the slot did not point.

Not accepted in full: skipping the acid altogether still scores about 705, just over the 700 that opens a later ship. Safety is worth 250 and is all lost. More would need a change to the shared scoring.

**Review 4 of 7, whole shift.** Nine faults. All parts could be reached with no upgrades, level 2 and level 4. Changed:
- A dead leg said "clear" and then spoiled a fuel sphere, 531 marks. Re-aimed. A new test found three more that were a little off, also re-aimed.
- No ending: every dear part was open to space from the start. Added the catalyst bed, sealed in and guarded by two dead legs.
- Nothing at stake at the mouth. The leg that points there now faces a dear instrument.
- Two of three orders came by themselves. "Deliver the wash towers" is now "Deliver the catalyst bed".
- The dead leg table was wrong. Redone from what the rule says.
- Par is 1080, double the fastest of eight shifts (541 to 952 s). All eight finish, 96 to 100%, scores 772 to 938, one with no mishap at all. By the book 886, legs left shut 836, no looking 690, sent off wet 620, cut wet 628.

Rejected:
- Purge port inside the pump room, so that fuel waits on the acid. A good idea, but a purge only runs through joined pipe and no pipe can pass through a hull plate. It would need a new rule.
- Loaded steel in the mouth. It would be a third hazard; this ship has two.
- Set par only after review 7. It is set now and checked again then.
- Longer because it is last in the list. Length should come from the work, not the place in the list.

### Review 5, pictures and sound (built before the spouts were merged)

The verdict was that the outline and roof hold up beside Quiet Thunder and Winter Assembly, and the joints, lettering and prize vessel did not.

| Fault | Done |
|---|---|
| 29 of 33 plain and fuel rings hung beside their pipes, one held no pipe | Every ring is now put on the end of its pipe and square to it, by `cap` and `ring` in `ladle.rs`. `every_collar_holds_a_pipe` keeps it so. The gap between the levers has a real length of air main |
| Catalyst bed looked like a water tank | Its own model: finned core, cage of tie rods, sight glasses, its name on a white band |
| Drums carried no name | ACID, USED ACID, AIR and CATALYST are painted on both sides |
| Tags cut through by upright pipes | Set off by their own width |
| Flat lettering floating on round things | Bent to the surface on spheres, drums and towers. No dark box behind it |
| Levers faced the wrong way | Handles face aft, plates stand above and behind them |
| Company name hidden on both sides | Moved to the second cheek plate, clear on both sides |
| Rust runs looked stamped on | They start at the top edge of the plate, with a ragged top, five drawings |
| Wash room black, bench bare | Lighter rubber, a steel bench with a rack of samples |

The first try made the rings on the fuel valves so thick that a player aiming at the valve hit the ring. The scripted player blew up a tank in six shifts of eight. The rings there are now half as thick and all eight finish again.

Not changed, and why:

- `blow` is longer than the blow itself, a failed blow makes no sound, and eating and burning go quiet early. True, but these are the acid rule's sounds and belong to the lead. Reported to the owner.
- Purge shares its sound with venting on every ship, and tanks sound like steel plate on every ship. Shared code, left alone.
- SODA hangs past the edge of its drum: the lead's model, on both ships.
- The rings on the other ships have the same fault, from the shared `join_as`. Not this ship's to change.
- Nobody has listened to the sound. It was checked by reading code and clip lengths.

Measured after: eight shifts at 98 to 100%, 594 to 1342 s, 811 to 996 points, so par is 1190. Means of four: by the book 869, legs last 724, never opened 676, cut wet 616, sent off wet 615, no looking 589.

### Review 6, damage elsewhere

| Fault | Done |
|---|---|
| Iron Laundry's seam test failed after the last merge. It had not been run since | The test's player now waits until what a spout faces is loose before opening that leg. Both acid ships pass with no exception for either |
| At the big UI size the seventh ship in the list lay under the red name band and could not be clicked | The list shrinks to end above the band (`fitList` in `ui.js`). `flow` clicks through every row at all four sizes in two window sizes, and fails without the fix |
| The save test could not see one ship's numbers land on another | Every ship has its own numbers in the test, and the six-ship save is there word for word |
| Nothing tested that an old Iron Laundry score opens this ship | Tested at the score and one below it |
| The mask of open ships was full at eight ships | 32 bits. The saved text is the same |
| Browser tests passed with the ship missing from the menu, or without its own models | Rows are compared with the number of ships, and `ship6` looks for lettering only this ship's models draw |
| Careless-play tests had up to 175 points of slack | Limits near today's scores, and each must be fined for the thing it is named after |
| `examples/bench.rs` timed the Mudlark every time | It opens the ships first |
| When the shared lettering sheet is full, words vanish silently | It says so in the console now, which fails the browser tests. With one more ship like this one it may fill |

Not changed: `dist/` is not committed on this branch, by instruction, so it has to be rebuilt at the merge. A save with a blank in the middle still shifts what follows, as it always did.

Timing: a step of the rules takes 0.13 ms, with every part loose 4.7 ms. Winter Assembly takes 7.1 and Iron Laundry 11.0. The 4 ms budget is for a normal step. Triangles, average over a shift view: 1.02 M on Low, 1.58 M on Medium, 1.83 M on High and Ultra, 2.45 M at most at 1080p on High. No detail was cut to stay under a limit.

Means of four at this point: by the book 888, never opened 672, legs last 662, no looking 657, sent off wet 607, cut wet 605.

### After Review 6: the lead's review 5, and the hull that floated off

Merged `bda37ed`: acid sounds that last as long as the acid does, a warning spit from a seal, duller lamps on full pipes. That answers most of what Review 5 said about sound.

One scripted shift in eight kept taking twice as long as the rest, up to 1425 s. The yard held only the aft length of keel, so when the hull was cut in the middle the other half floated off, and the player spent the shift chasing it, up to 55 m away. The yard now grips all three lengths. Eight shifts after that: 95 to 100%, 608 to 771 s, 767 to 971 points, so par is 1215.

The seam test opens dead legs last, among loose parts it never delivers. With the keel held, that litter hid two of them. The test now requires a clear view of each leg in the whole ship, then moves its litter.

Means of four: by the book 894, no looking 710, legs last 704, never opened 691, sent off wet 674, cut wet 648.

### Review 7, cold look as first-time player and owner

Its verdict was: not as it stands; keep it if the first three are fixed. All three are.

| Fault | Done |
|---|---|
| The "last job" could be the first. Vent, take one bilge plate off, cut both bed clamps from outside, all in under a minute | The bed lies in a box that is part of the deck and the keel, so it can only be reached once the deck is lifted. Tested with every plate below and beside it gone |
| The door from the wash room throws away the air that clears the acid, and nothing says so | The door says so, as the air valve already did. One line in `systems.rs`, so it holds on Iron Laundry too |
| Acid opening a fuel line, the thing only this ship has, came at 6:30, long after a careful player had purged | The leg over fuel valve 2 goes at 3:00. The menu says so, the display counts it down, and the seal spits for 20 s first. Left alone it blew all three tanks at 3:06 to 3:14 |
| "Next goes in 5:00" does not say which leg | The menu names the first one and what it hangs over. The line on the display is the lead's and is unchanged |
| The purge port had no name | A PURGE plate on two sides |
| Saddles and belly looked unfinished | Webs, a knee, bolts and an edge band on the saddles; rubbing strips and drains on the belly |
| Five lines in this file were wrong | Corrected |

Not changed, and why:

- **Nothing says that full legs are fined, or when you are done.** True. It is shared by every acid ship and belongs on the pause card, which is not this ship's.
- **The flask can still be spent into a room with a door open.** The lead's rule counts holes and not open doors. Reported.
- **The middle has little to decide.** Partly true and still so. The scripted player opens most legs in the first five minutes, then cuts for some minutes. Legs aimed at the brow would guard cheap plate. The bed now has to come after the deck, which gives the end more to do.
- **Start with the planet behind the mouth.** Not possible. The planet is on the bow side of the sky and the mouth faces it, so anyone who looks into the mouth has the planet behind them.

The seam test needed care. Its player now looks at what a spout faces with the loose parts put aside, clears loose parts to reach a safe leg before it opens an unsafe one, and cuts the bed free between its two full legs without touching either. Iron Laundry had failed since `bda37ed`; both ships now pass with no mishap allowed.

Eight shifts at the end: 98 to 100%, 556 to 821 s, 831 to 990 points, and par is 1110. Means of four: by the book 955, legs last 705, no looking 688, never opened 680, cut wet 665, sent off wet 650.

Checked at the end: every Rust test, and the browser tests `flow`, `zip`, `presets`, `ship5` and `ship6`. Not checked: nobody has listened to it, and no person has played it. The scripted player reads the rules and not the screen, so how hard three minutes is for a newcomer is not known.

Pictures are in `docs/shots/ships/cloud-ladle/`.
