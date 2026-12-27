# Honest Shadow

Sixth ship (index 5). Opened by a score on Winter Assembly. File: `src/ships/shadow.rs`.

## Job

A crack finder. A radiograph is a shadow: put a strong source on one side of a steel part and film on the other, and a crack shows as a dark line. Honest Shadow does this to ships' keels and engine mounts. Yards carry small sources to thin plate by hand. A keel is half a metre of steel, which needs a source far too strong to carry, a fixed wall of film as long as the part, and two arms that hold both dead still for hours. That is why it is a ship.

The trade is industrial gamma radiography. A sealed source lives in a shielded flask. A cable pushes it out through a guide tube to a stop, where a lead cup (a collimator) lets it shine one way. The crew stand behind a shield and wind it home when the film is done.

## Drive and shape

The job decides the shape. It is a sliding caliper, the measuring tool, the size of a ship:

- **The yoke** is a pair of rails 18 m wide across the bow. **Two jaws** ride on it, each on a carriage pushed by a long screw. They slide sideways and stay parallel, so the source always faces the film squarely. A slack loop in the guide tube takes up the movement.
- **The port jaw** is an open truss, 17 m long. It carries the guide tube, two lead cups and a trim weight.
- **The starboard jaw** is the same truss carrying the **film wall**: 13 m long, 7.4 m high, four columns of holders with lead behind them. The holders are empty: film goes in just before a shot and comes out straight after.
- **Grip pads** near the jaw tips and roots clamp the customer. Once they bite, ship and customer are one body, so nothing has to hover for hours.
- **The shadow wall** is lead slabs on steel posts, bolted to the front of the yoke between the jaws. It is offset to port because the source is to port, and its outline is stepped because it is only as big as the hull's shadow needs. Crewed ships with a hot end save weight the same way: shield one direction, and put distance in between.
- **A periscope** stands over the winding room and looks across the top of the wall. Hot cells use them for the same reason.
- **The hull** is short, behind the wall, with four rooms in a line.
- **The drive** is one engine on a gimbal ring, because the film wall's lead pulls the balance to starboard; the port trim weight takes out most of it. Small thruster pods sit on the jaw tips and the stern. Their jets point up, down and outboard, never into the gap. A fuel line runs down each jaw to its tip pod.

### Layout

Metres. Bow is -z, stern is +z, port is -x. The yard's clamp holds the keel beam under the reading room.

| Thing | Where | Made of | Hangs off | Bay |
|---|---|---|---|---|
| Source stops | tip (-6, 0, -15), middle (-6, 0, -9), home in the flask | | the guide tube | |
| Tip cup | lead blocks outboard, above, below and ahead of the source. Open to the film. The rear block is gone | lead | a shoe on the port jaw | Press |
| Middle cup | five lead blocks, open only to the film | lead | a shoe on the port jaw | Press |
| Broken block | (-6, 0, -10.4), two clamps on its forward face at z = -10.57 | lead | jammed on the tube and the jaw | Press |
| Guide tube | four lengths: tip, middle, root, and the loop across to the flask | steel | cups, jaw, flask | Workshop |
| Jaws | x = -7.6 and +7.6, z = -17.5 to -0.8. Upper and lower chords 2.4 m apart, spliced every 5.6 m, posts and braces between | steel | carriages | Press |
| Film wall | holders x = +6.83, lead x = +7.03, z = -17.4 to -4.9, y = -3.7 to +3.7. Eight holders, eight backing slabs, ribs | steel, lead | starboard jaw | Workshop |
| Shadow wall | z = -0.66, x = -5.7 to +2.3, y = -3.7 to +3.7. Ten slabs, 2.7 wide and 1.6 to 2.1 high, on four posts | lead on steel | yoke rails | Press |
| Slipped slab | just above the tube where it goes through the wall at x = -0.9 | lead | two posts, and jammed on the tube | Press |
| Flask | (-0.9, -0.55, 0.38), behind the wall. Closed in front, open behind | lead in steel | its plug | Vault |
| Flask plug | (-0.9, -0.55, 1.23), two latches to the flask | lead | a cradle on the bow plate | Vault |
| Winding room | z = 2 to 6.2 | hull 5.2 wide, 5 high | keel and ring frames | |
| Reading room | z = 6.2 to 11 | | | |
| Bunk room | z = 11 to 14.2 | | | |
| Engine room | z = 14.2 to 18.6 | | | |

Structure is spliced every 6 m or less; only the fuel lines are longer (14 m), and they still go in. Port jaw parts go left to the Press and film wall parts go right to the Workshop. The film wall has to come out past its own jaw, so take it apart rather than towing it whole. Lead weighs what lead should against the steel around it.

**Rooms.** Ways in: the bow door straight to the winding room, or the stern door to the engine room and a door to each room forward. Winding room, reading room and bunk room hold air; the engine room does not. Each has a blue valve on the hull. Film goes in and out through a small film lock on the starboard side.
- Winding room: lead sheet on the walls, held by bolted battens. Winding gear, desk, two handles, periscope eyepiece, meter rack.
- Reading room: a dark room. Red safelight, black cloth, light tables, drying racks hung with films, film boxes.
- Bunk room: plain painted board, bunks, lockers, a galley shelf.
- Engine room: bare ribs, battery, breaker, pumps, and the lead store for a spent source.

**Where the light falls**, worked from the coordinates (a test checks these):
- The hull is dark from both stops while the wall is whole. The widest part, a tank at x = -4, needs the wall to reach x = -5.2; it reaches -5.7.
- With the slipped slab gone, light from the tip passes through the hole and spreads over x = -0.9 to 2.6 at the desk (z = 4), and over the starboard side of the reading room, where the film boxes are.
- The outboard block of the tip cup throws a shade to port. From (-10, 0, -12.2) you are in it, and the line to the broken block's clamps passes between the jaw's chords, 4.5 m away.
- From the middle stop, with that cup whole, only the film side is lit. The wall can then be opened in the dark. Finding that out is the best move on the ship, and it costs a trip to the desk.

**Start** is off the port side at (-18, 8, 13), out of the light, looking across the hull to the jaws. The keel, the film wall, the lead wall and the fan of streaks all stand against the planet's rings.

**Budget.** 220 to 260 parts. Most outside parts are plain slabs and beams.

## Hazard: exposure

**State on arrival.** Something struck the port jaw while the source was out. The rear block of the tip cup broke off, slid down the tube and is now clamped across it at the middle cup, crushing it. A slab of the shadow wall slipped too, and pinches the tube where it goes through. So the source sits at the tip, cannot come home, and shines two ways: across to the film wall, and aft down the jaw onto the shadow wall.

**The rule.** One rule, everywhere, all the time:

    dose per second = strength / distance² x what gets through everything on the straight line between you and the source

- Lead lets through 1%. The customer's keel is thick steel and lets through 10%. Heavy machinery (tanks, engine, winding gear) 30%. A hull plate, deck or frame 70%. Pipes, glass, cloth and trusses stop nothing worth counting.
- The line is tested against the same convex pieces the laser and collision use, where they are now. A slab cut out of the wall leaves a lit hole in the shadow. A loose slab casts its shadow wherever it drifts, so you can push one ahead of you and work behind it.
- Dose only goes up. At the limit the yard pulls you out and the shift is lost. Every twentieth of the limit costs 5 safety, so the whole limit costs all of it.
- No luck in it. Same place, same time, same shields: same dose.
- Left out on purpose: scatter off nearby metal. Real shadows have soft, dim edges. These are hard, so they can be read.

Seconds until the limit, by distance (1.1 s x distance²):

| Distance | In the open | Behind a hull plate | Behind lead |
|---|---|---|---|
| 2 m | 4 | 6 | 440 |
| 5 m | 28 | 39 | 2750 |
| 10 m | 110 | 157 | no matter |
| 14 m, laser range | 216 | 308 | no matter |
| 20 m | 440 | 629 | no matter |

Crossing 10 m of light at 5 m from the source, at the slowest suit's top speed of 7 m/s, costs about 5%.

**Moving the light.** The winding desk has two handles, in and out. The source stops at the tip, at the middle, or home. Each stop lights a different part of the ship, so the player can choose what is dark. On the way between stops it is bare, and every shadow swings.

**Getting it home** is the spine of the shift, and every step takes a shield away:
1. **Clear the middle.** The broken block is clamped across the tube with its clamps facing forward, towards the source. There are three ways to do it: go in fast and take the dose; push something heavy ahead of you as a shield; or find the line from behind the tip cup, where its outboard block shades you and you can still see the clamps. The jaw's fuel line runs right behind the block, so a wide careless cut with fuel in it burns.
2. **Clear the wall.** The slipped slab has to come out, and that opens the winding room, and the desk in it, to the light. The reading room behind is next in line, and **film fogs**: a fogged box is worth a quarter. So either the film goes out first or the bulkhead stays.
   There is a clever order: once the middle is clear, wind the source into the middle cup. That cup is whole, so the wall goes dark.
3. **Wind it home** with the wall open. The source comes down the tube straight at the desk. The motor runs by itself, so you can start it and get behind something. If you opened the breaker first, as every other ship teaches, there is no motor: the crank turns only while you stay at it, and takes three times as long.
4. **Home.** The flask's channel is bent, as real ones are, so a source at home shines nowhere. The rest is ordinary salvage with air, fuel and power, and the flask goes to the Vault.

**Skipping it always loses.** The flask is one of the dearest parts of the ship and is worth a tenth without the source in it. Cutting the tube while the source is out strands it in whatever piece holds it. That piece can still be got rid of in the Vault, for no pay and 60 safety, and the flask and the work order are lost with it, against a few minutes saved. A test checks this.

**The spent source** is the second radiation job, late in the shift and at the other end of the ship. Worn-out sources wait in a shielded store until they go back to the maker. This one is a third as strong. It sits in an open lead pot inside a lead box in the engine room, under a lid marked STAND CLEAR.
- The lid and the box go to the Workshop, the pot to the Vault, so the light has to be let out.
- Only the mouth of the pot shines: a narrow beam, straight up at first. The pot is thick lead, so beside or behind it you are safe.
- Once it is towed, the beam points wherever the pot points. Stay behind it.

**The periscope** works. Press the use key at its eyepiece in the winding room and you see out over the lead wall, with no dose: the jaws, the streaks, and the source coming down the tube while the motor winds. Moving or shooting steps you back.

**What the player sees and hears.** Nothing is added to the screen while you are in the dark.
- In the light, one line: dose used and time left at this spot, once that is under five minutes.
- The bare source burns white on the camera and lights what is round it, and the burn travels along the tube as it winds.
- The stronger the light where you stand, the more streaks round you, and specks cover the whole picture. The calm setting leaves the specks out.
- Motes: the suit's camera picks up short white streaks in lit air, pointing away from the source. They show ahead of you, not just around you, so the edge of a shadow can be read from inside it. Real cameras speckle in gamma fields.
- Aim at something that shields and the air that would become lit shows as short yellow dashes before you cut. The label says so in words.
- Aim at something that jams the tube and the label says so, with how many are left. The label goes when the source is home.
- Clicks, faster with the dose rate. Silence is shadow.

**Why dose is not suit damage.** Armour does not stop it and nothing about it looks like a bump. It is a budget the player spends, and the stay time is the price.

**How it differs from Winter Assembly.** The ember is one hot object: a temperature, and a countdown that starts when you release it. Here nothing counts down by itself. The danger is a place with edges, the player moves the edges by cutting and by winding, and the question is always where to stand and for how long.

**Aim for the shift.** A par of 20 to 30 minutes. The source should be out for roughly 40% of a good shift.

## Real practice behind it

The pages below were read as search extracts, not in full: the build machine could not open these sites. Check them before quoting them anywhere else.

- The crushed guide tube is a real kind of accident. In NRC event reports a falling magnetic stand crimped the guide tube and the source could not be drawn back; the crew drove it to the end of the tube, laid shielding over it and took the tube apart. https://www.nrc.gov/documents-reports/document-collections/events-reports-associated-with/event-notification-reports/2017/20170628en and https://www.nrc.gov/documents-reports/document-collections/events-reports-associated-with/event-notification-reports/2009/20090619en
- In another, the collimator had to be pulled off before the source would come home. https://www.nrc.gov/documents-reports/document-collections/events-reports-associated-with/event-notification-reports/2015/20150125en

- Time, distance, shielding, and dose falling with the square of distance: OSHA, https://www.osha.gov/ionizing-radiation/control-prevention
- Survey on approach after every exposure, and confirm the source is back in its shield: 10 CFR 34.49, https://www.law.cornell.edu/cfr/text/10/34.49
- Shield one direction and add distance: 2016 NASA study of nuclear engines on a truss, https://ntrs.nasa.gov/citations/20160003181
- Cameras speckle in gamma fields: https://eprints.soton.ac.uk/473476/

## Changes made while building

Where these differ from the text above, these are what the game does.

- Dose at one metre uses the limit in 1.1 s, not 1.2: 4 s at 2 m, 28 s at 5 m, 110 s at 10 m, 216 s at 14 m.
- Every twentieth of the dose limit costs 5 safety, so the whole limit costs all of it.
- Lead lets through 1%. The flask and its plug are far thicker and let through next to nothing.
- **The customer is still in the jaws**: a length of box keel, 6.4 m wide, 5.2 m tall and 9 m long, x -5.4 to 1.0, z -13.2 to -4.2. Four frames, three floors, twelve side plates. It swung onto the port jaw and its torn edges closed on the source tube.
- Thirteen things lie on the tube: the broken block, six torn plates, three floors, two squeezed frames and the slipped slab. Each has to be cut loose **and hauled 0.5 m clear** before the source can pass.
- The keel is thick steel and lets through a tenth. Its frames shade the wall, so the order they go in matters.
- The motor winds at 0.8 m/s, the crank at a third of it.
- A box of film fogs at 5.5% of the dose limit. With slab and keel gone and the source at the tip that is under two minutes; from the middle cup it is over ten.
- The flask is open behind and closed by a bolted plug. Its latches, and the tube's collars while the source is out, sit under a steel lip: only a shot aimed straight at one cuts it.
- Ending the shift, or sending off a piece, with the source bare costs 60 safety.
- A door in the bow plate leads straight into the winding room, so the reading room and bunk room keep their air until they are vented.
- The jaw screws and thrust struts are under load as well as the yoke braces and squeezed frames.
- The first source is out for 12 to 26% of the scripted player's shift, not the 40% hoped for. The spent source is the answer to that.

## Name search

Searched 27 December 2026 for "Honest Shadow", "The Honest Shadow" and "Honest Shadows": general web, video games and Steam, itch.io, tabletop and BoardGameGeek, DriveThruRPG, ship and starship names, books, music and film. No exact match came back. Near names seen: Harsh Shadows (a solo card game), Shadow Games (a tabletop game). A search like this does not prove a name is unused.

## Shared lines touched

All additions sit at the end of the list they belong to.

| File | What |
|---|---|
| `src/ships/mod.rs` | `pub mod shadow`; roles GuideTube to Scope after `Coolant`; styles Lead to FilmRack after `Table`; one entry each in `PAR`, `SHIPS`, `JOBS`; the last arm of `build`; "Yoke brace" in `LOADED`; `role()` fills a film box |
| `src/sim.rs` | `scope` and `before`, for the periscope; `OPENS[4]` = 700; `best`, `orders`, `score` hold six; `rad` field; `load_rays()` after a ship loads; `banked(i)` as a piece is paid for; ship limits 4 to 5 |
| `src/systems.rs` | prompts and use for the two handles and the periscope; `rays()` at the end of `systems()` |
| `src/lib.rs` | the camera takes `lens()`, which is the player's eye unless they are at the periscope; `pub mod rays`; `lw-ext` gains four numbers after the old fifteen, written only once the ship is open; `lw-save` untouched; `rad` and `motes` in the frame's JSON |
| `web/src/models.js` | seven styles at the end of `S`, seven builders after `Pod`, a lining for ship 5 |
| `web/src/parts.js`, `geo.js`, `main.js`, `ui.js`, `fx.js`, `audio.js` | part lines and stencils; trefoil; accent and dose for the sound; one line in the display; streaks, dashes, specks and the burn; "wind" and the dose tick |
| `web/src/engine.js` | room for 4000 pieces in the picture instead of 1200, under 1 MB more each: this ship starts with 1213 |
| `tools/audio/sfx.py`, `web/audio` | `wind` and `geiger` |
| `tests`, `tools/browser-test.mjs`, `tools/shot.mjs` | five became six |

## Review log

### Review 1, on paper: the idea

A fresh reviewer said: not good enough, do not build as written.

| Fault | What changed |
|---|---|
| Played well, the player takes no dose and makes no choice | Both blockages are now in the light. Each can be done fast for a dose or slowly for none |
| "Cutting a shield changes where it is safe" was claimed, not played | The source cannot come home until shields are taken off with it out |
| The ember's four steps again, then safe | The player now moves the source between stops. The "pull the tube, shut the lid" steps are gone |
| Tow the head away and skip it all | Priced: 40 safety, no pay, and the flask loses nine tenths. To be tested |
| No numbers | Dose table added |
| One wide shot could cut several cup blocks, so "which first" was not a real choice | That puzzle is gone. Two blockages, metres apart |
| Dull after the lid | The source is out for longer, and film, fuel and breaker all matter while it is |
| Danger unreadable until you are in it | Motes are drawn ahead of you, and a cut shows what it would light |
| Too much on screen | One line, only in the light. No SHADOW label |
| Film would be ruined already; nothing moved the jaws; why a ship at all | Holders are empty, rams added, job explained |
| Real flasks do not stream from the port | Right. That step is removed |

Kept against the reviewer: distance still makes long shots cheap. That is the lesson. The fix is where the clamps face, not a weaker law. Scatter is left out, now said openly.

### Review 2, on paper: the engineering

A fresh reviewer, playing shipbreaker and naval architect: not good enough to build.

| Fault | What changed |
|---|---|
| Wall far wider than the shadow needs | Sized from the hull's real shadow, offset to port, stepped |
| Opening it at the tube lit nothing that mattered | Tube, slab, desk and film moved onto one line, with numbers |
| The safe shot at the middle clamps was blocked by the jaw | The jaw is an open truss and the spot is worked out |
| Middle stop faced past the end of the film | Film now spans both stops |
| Jaws hinged into the wall and turned the film off square | They slide on rails, with a slack loop in the tube |
| Nothing said how anything is held | Layout table |
| Thrust missed the centre of mass; jets could hit the job | Gimbal, trim weight, jet directions |
| Lead weighed nothing | Lead parts get their own weight; slabs are thin on steel posts |
| Tethers crossed the jaws; no route out for the flask | Bays by side. The flask's way out must be proved by the scripted player |
| Pieces too big for a bay | 6 m limit, splices |
| Rooms were only labels; crew had no way to handle film | Rooms, doors, valves, linings, film lock |
| No view of the job, no grip on the customer, no radiators or aerial | Periscope, grip pads, radiators, aerial, meter rack |
| Seen from astern it is a slab | Start off the bow; stepped wall, periscope, open truss |
| 300 parts with no budget | 220 to 260, mostly plain |

Kept against the reviewer: the caliper still reads best from ahead and above. The jaws are the job, so the start puts the player there.

### Review 3, first playable build

A fresh reviewer played it by script five ways: careful, fast, from far off, towing the source away, and ignoring it. Verdict: not good enough yet.

| Fault | What changed |
|---|---|
| The flask's plug came off by accident in 5 of 8 shifts, in silence, and was then the worst source on the ship | Its latches only part to a shot aimed at them. An open flask is announced at once. A test fires at every seam beside it |
| Being careless cost nothing | Dose costs safety from the first twentieth. The source is stronger and there is a third jam. Rushing now takes about 20% of the limit, a careful player 5 to 8% |
| Walking away with the source out was no mishap (936) | It costs 60 safety and the "lose nothing" order |
| Ignoring the source scored 858, faster than doing it right | Now 710 |
| The middle cup was not worth the trip | Film fogs in under a minute without it |
| Film gave no warning | A warning before the first box is lost, and the slab's label says it when cutting it would light the film |
| A newcomer was never told the job | The opening line says it. Parts that jam the tube say so when aimed at |
| Cutting the way home said nothing | It says so |
| The dose line had a blind band | It shows at a third of the old level |

Found while fixing: a closed flask leaked 1% and cost a dose to stand beside. A wide shot at a jam could also cut the tube next to it and strand the source; the collars are now guarded too.

Kept against the reviewer: a freed block still brushing the tube does not stop the source, because the cable pushes loose things aside. Rushing the source home still scores close to a careful shift, because safety is a quarter of every ship's score.

Checked: eight scripted shifts all finish at 100% salvage in 875 to 1320 s, scoring 884 to 976, with no open flask in any. Par is double the fastest: 1750 s.

### Review 4, the whole shift

A fresh reviewer timed five scripted shifts against Quiet Thunder and Winter Assembly. Verdict: not good enough; the ship's main decision never happened in play. This was the round that changed the most.

| Fault | What changed |
|---|---|
| The slipped slab, once cut, stayed in its hole. The source went home through it and the wall never opened. The tests hid this by deleting the slab | A jam counts until it is hauled 0.5 m clear. The test cuts each one, leaves it, sees it still jam, then moves it |
| Radiation cost almost nothing and the middle cup was pointless | The customer's keel is now in the jaws and most of it has to come off the tube in the light. Over six seeds, working from the shade by way of the middle cup took 24% of the limit; straight from the tip 42%; ignoring the light ended 5 shifts in 12. The source was then made about a quarter weaker |
| The hazards ended at 12% of the shift | 13 to 23% now, and six more members are sprung |
| The rooms emptied themselves through the doors | A bow door goes straight to the winding room; the other two rooms keep their air |
| The money was in empty film holders | Holders and backing slabs cut by 60%. The flask is now 8% of the ship and the film 8% |
| The wind-out handle had no use | Cutting the plate beside the middle cup opens its beam into the keel. Winding back to the tip closes it again |
| The slipped slab did not look slipped | It hangs crooked with a gap over it |
| Two untrue lines in this paper | Corrected |

Found while fixing: once a few seams were cut the whole keel could be towed off in one piece, so its floors are caught on the tube and its parts go to two bays. The check for "clear of the tube" was written in the wrong frame of reference and let the source past too early; the new test caught it.

Not done: the reviewer asked for the source to be out for 35% of the shift. It is out for less for the script, which cuts 40 seams in two minutes and knows where they are. Padding the tube with more jams would only make the same work longer. The point about upgrades running out of things to buy is for the whole game, not this ship.

Checked: eight scripted shifts finish at 100% salvage in 936 to 1206 s, scoring 769 to 969; the 769 took 68% of its dose limit. Par is 1870 s.

### Review 5, looks and sound

A fresh reviewer compared pictures of all six ships and listened to the new sounds. Verdict: not good enough. All fifteen faults were real and none was rejected.

| Fault | What changed |
|---|---|
| The keel in the jaws looked like stacked orange containers | Rebuilt: hull paint outside, red lead inside, sides that lean in under the floors, uneven torn edges of bare steel, stiffeners, lightening holes in the frames, cut pipe stubs, lips folded down over the tube. The lower grip pads swivel to lie flat on it |
| Winding handles hung in the air over a sloping desk, behind their own clamps | Each stands on a flat stand with IN or OUT facing the seat. The clamps are small collars on the far side |
| Streaks of light could hardly be seen, and not at all from the start | Longer, with a bright head, sized for distance; half of them are drawn round the source, so the fan shows from the first second |
| Rings behind a shield hardly appeared | They are looked for along the line from the source through the shield. If other metal still shades the place, the label says so |
| The dose meter was as loud at a trace as at a deadly dose | About 12 dB quieter at a trace |
| Dose warnings used the heat alarm | The dose meter has its own warning. A lost film box, a source stopped part-way and a stopped crank now have a sound too |
| The winding gear sounded close from anywhere, and the crank ran as fast as the motor | It fades with distance; the crank beats a third as often |
| The meter rack was a blank slab, the galley a bare table | Open shelves of small dose meters; a rimmed counter with kettle, cups and tins |
| Name crossed by the fuel line, stencils under ribs, repeated film numbers, film boxes blank on the room side | Moved, centred, numbered as one wall, labelled |

Checked: eight scripted shifts finish at 100% salvage in 957 to 1247 s, scoring 817 to 955. Par is 1910 s. The sound rules check passes.

### Review 6, damage elsewhere

A fresh reviewer compared this branch with its base and broke the rule on purpose more than thirty ways. The rules and models of the first five ships came out the same, seed for seed, and sixteen kinds of old, short and damaged save all loaded with nothing lost.

| Fault | What changed |
|---|---|
| With the menu set to Big, the red name band covered the sixth ship in the list | The band and the list shrink a little when the window is short for the size chosen. `flow` now measures that every ship name can be clicked at all four sizes |
| Over the triangle budget on Low (1.27M against 1.2M), and `presets` only looked at the fifth ship | Torn edges and film ribs are cheaper from afar: 1.14M. A `presets5` job watches this ship |
| A score that ignored the dose passed every test | The safety score is checked after a known dose |
| Loaded frames in the keel never showed "Under load", because the jam label hid it | Both lines show |
| An open flask left aboard was free, though sending one in costs 20 | It costs 20 too |
| Labels, streaks, the dose line, warnings, winding out and winding without the gear had no test | Five new native tests and three browser checks. The breaks were made again in a copy: thirteen of fourteen are caught. The last, winding "with" the wrong part when the gear is gone, still did not wind, so there was nothing to catch |
| Two shared tests kept their old counts after gaining a ship | Raised to match six ships |
| `examples/bench.rs` timed the first ship every time | It opens every ship first |

Rejected:
- "The committed `dist/` has no sixth ship." True and on purpose: built files are not committed on ship branches.
- "An old build drops the sixth ship's scores when it saves." Only if someone goes back to an older game after playing this one. Going forward loses nothing.
- "DESIGN.md still says five ships." It is shared by every ship branch, so it should be brought up to date once, when ships are chosen.

Seen but left alone: `T.pos` in `tools/scenes.js` reads a part's rotation in place of its position. It is older than this branch and the tests that use it still pass.

Triangles a frame, menu view: Low 1.14M, Medium 1.28M, High 1.95M, Ultra 1.96M. The heaviest view found in play on High was 2.85M before this trim. The 3M figure is a guide on High and Ultra.

Checked: `rays` 19, `structure` 9, `cutting` 9, `score` 7; browser `flow`, `zip`, `presets`, `presets5` and all six ships.

### Review 7, a first-time player and the owner

A fresh reviewer came to it cold. Verdict: not good enough yet. The build, the reading room and the lead wall were praised; the hazard was hard to see, the start view was the weakest of the ships compared, and the ship's own danger was over a quarter of the way in.

| Fault | What changed |
|---|---|
| Nine seconds from the limit looked calmer than the start view | Streaks near the player rise with the dose rate, and specks cover the picture |
| The source was a plain yellow pipe | It burns white and lights the lead round it, and the burn travels as it winds |
| Radiation was over at 25% of the shift | A spent source in a lead store astern. In eight scripted shifts it was uncovered between 29% and 99% of the way through |
| "Jams the source tube" was hidden on 57% of views | That line now comes before the shield line |
| Nothing said how much was left | The same line counts: "13 to clear" |
| The climax could not be seen | The periscope works, and the motor is a fifth slower |
| Dark, tangled start view | The start moved to the port side, with the ship against the planet's rings |
| Gold rings looked like arcade coins | Short thin yellow dashes, like the streaks |
| Labels stayed on after the source was home | Shield and jam lines come from where things really are, and end when it is home |
| The menu did not say it harms you | It does, in two lines instead of three |
| Dose line shown when it meant nothing | Only when the limit is under five minutes away |
| Slip wording; IN and OUT printed twice; old lines in this paper | Corrected |

Found while fixing:
- The new pieces took the ship past 1200, the most the picture had room for, and the page crashed on loading. There is now room for 4000, and the browser test checks there is plenty left for pieces cut in two.
- The scripted player ignored the dose, and one shift in eight died cutting away its own cover and then waiting there. It now plans round the light, backs out of it, and retries a stuck source. The dose rule was not softened.

Not done:
- Fewer hull seams. The hull uses the same plates and clamps as the other ships, and thinning it would shrink the job.
- More pay in the first minutes. Clearing the tube is the price of the rest of the ship. This may still feel slow.
- A dearer winding desk. Standing there with the wall open still costs only a few percent.
- Moving the menu camera. It is shared by every ship. The stern is still partly behind the name band; the jaws show.

Triangles a frame, menu view: Low 1.15M, Medium 1.30M, High 1.97M, Ultra 1.98M.

Checked: eight scripted shifts finish at 100% salvage in 1003 to 1424 s, scoring 883 to 947. Par is 2010 s. One of the eight had first ended at 93% and was run again after the scripted player learned to retry; the other seven do not reach that code. `rays` 24, `structure` 9, `cutting` 9, `score` 7, `systems` 17, `deliver` 3; browser `flow`, `zip`, `presets5`, `ship4`, `ship5`. The first five ships' scripted shifts score exactly what they did before. Thirteen new deliberate breaks: ten caught at once, two after a new test, and one only removed a check that another check repeats.

Not tested: no person has played it, and frame rate on a real graphics card is unknown.

Pictures: `docs/shots/ships/honest_shadow/`.
