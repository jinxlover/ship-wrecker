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
| Broken block | (-6, 0, -10.4), clamps on its forward face | lead | jammed on the tube and the jaw | Press |
| Guide tube | four lengths: tip, middle, root, and the loop across to the flask | steel | cups, jaw, flask | Workshop |
| Jaws | x = -7.6 and +7.6, z = -17.5 to -0.8. Upper and lower chords 2.4 m apart, spliced every 5.6 m, posts and braces between | steel | carriages | Press |
| Film wall | x = +6.6, z = -17.6 to -4.8, y = -3.7 to +3.7. Eight holders, eight backing slabs, ribs | steel, lead | starboard jaw | Workshop |
| Shadow wall | z = -1.45, x = -5.7 to +2.3, y = -3.7 to +3.7. Slabs about 2.7 x 2.4 on four posts | lead on steel | yoke rails | Press |
| Slipped slab | just above the tube where it goes through the wall at x = -0.9 | lead | two posts, and jammed on the tube | Press |
| Flask | (-0.9, 0, 0), behind the wall | lead in steel | a cradle on the bow plate | Vault |
| Winding room | z = 2 to 6.2 | hull 5.2 wide, 5 high | keel and ring frames | |
| Reading room | z = 6.2 to 11 | | | |
| Bunk room | z = 11 to 14.2 | | | |
| Engine room | z = 14.2 to 18 | | | |

No piece is longer than 6 m, so all of them fit a bay. Port jaw parts go left to the Press; film wall parts go right to the Workshop, so neither has to cross the gap. Lead weighs what lead should against the steel around it.

**Rooms.** Way in: the stern door to the engine room, then a door to each room forward. Winding room, reading room and bunk room hold air; the engine room does not. Each has a blue valve on the hull. Film goes in and out through a small film lock on the starboard side.
- Winding room: lead sheet on the walls, held by bolted battens. Winding gear, desk, two handles, periscope eyepiece, meter rack.
- Reading room: a dark room. Red safelight, black cloth, light tables, drying racks hung with films, film boxes.
- Bunk room: plain painted board, bunks, lockers, a galley shelf.
- Engine room: bare ribs, battery, breaker, pumps.

**Where the light falls**, worked from the coordinates (a test checks these):
- The hull is dark from both stops while the wall is whole. The widest part, a tank at x = -4, needs the wall to reach x = -5.2; it reaches -5.7.
- With the slipped slab gone, light from the tip passes through the hole and spreads over x = -0.9 to 2.6 at the desk (z = 4), and over the starboard side of the reading room, where the film boxes are.
- The outboard block of the tip cup throws a shade to port. From (-10, 0, -12.2) you are in it, and the line to the broken block's clamps passes between the jaw's chords, 4.5 m away.
- From the middle stop, with that cup whole, only the film side is lit. The wall can then be opened in the dark. Finding that out is the best move on the ship, and it costs a trip to the desk.

**Start** is off the port bow, in the shade, looking into the open jaws, so the first thing seen is the caliper.

**Budget.** 220 to 260 parts. Most outside parts are plain slabs and beams.

## Hazard: exposure

**State on arrival.** Something struck the port jaw while the source was out. The rear block of the tip cup broke off, slid down the tube and is now clamped across it at the middle cup, crushing it. A slab of the shadow wall slipped too, and pinches the tube where it goes through. So the source sits at the tip, cannot come home, and shines two ways: across to the film wall, and aft down the jaw onto the shadow wall.

**The rule.** One rule, everywhere, all the time:

    dose per second = strength / distance² x what gets through everything on the straight line between you and the source

- Lead lets through 2%. Heavy machinery (tanks, engine, winding gear) 30%. A hull plate, deck or frame 70%. Pipes, glass, cloth and trusses stop nothing worth counting.
- The line is tested against the same convex pieces the laser and collision use, where they are now. A slab cut out of the wall leaves a lit hole in the shadow. A loose slab casts its shadow wherever it drifts, so you can push one ahead of you and work behind it.
- Dose only goes up. At the limit the yard pulls you out and the shift is lost. A quarter, half and three quarters of the limit cost 10, 15 and 25 safety.
- No luck in it. Same place, same time, same shields: same dose.
- Left out on purpose: scatter off nearby metal. Real shadows have soft, dim edges. These are hard, so they can be read.

Seconds until the limit, by distance (1.2 s x distance²):

| Distance | In the open | Behind a hull plate | Behind lead |
|---|---|---|---|
| 2 m | 5 | 7 | 240 |
| 5 m | 30 | 43 | 1500 |
| 10 m | 120 | 171 | no matter |
| 14 m, laser range | 235 | 336 | no matter |
| 20 m | 480 | 686 | no matter |

Crossing 10 m of light at 5 m from the source, at the slowest suit's top speed of 7 m/s, costs about 5%.

**Moving the light.** The winding desk has two handles, in and out. The source stops at the tip, at the middle, or home. Each stop lights a different part of the ship, so the player can choose what is dark. On the way between stops it is bare, and every shadow swings.

**Getting it home** is the spine of the shift, and every step takes a shield away:
1. **Clear the middle.** The broken block is clamped across the tube with its clamps facing forward, towards the source. There are three ways to do it: go in fast and take the dose; push something heavy ahead of you as a shield; or find the line from behind the tip cup, where its outboard block shades you and you can still see the clamps. The jaw's fuel line runs right behind the block, so a wide careless cut with fuel in it burns.
2. **Clear the wall.** The slipped slab has to come out, and that opens the winding room, and the desk in it, to the light. The reading room behind is next in line, and **film fogs**: a fogged box is worth a quarter. So either the film goes out first or the bulkhead stays.
   There is a clever order: once the middle is clear, wind the source into the middle cup. That cup is whole, so the wall goes dark.
3. **Wind it home** with the wall open. The source comes down the tube straight at the desk. The motor runs by itself, so you can start it and get behind something. If you opened the breaker first, as every other ship teaches, there is no motor: the crank turns only while you stay at it, and takes three times as long.
4. **Home.** The flask's channel is bent, as real ones are, so a source at home shines nowhere. The rest is ordinary salvage with air, fuel and power, and the flask goes to the Vault.

**Skipping it always loses.** The flask is one of the dearest parts of the ship and is worth a tenth without the source in it. Cutting the tube while the source is out strands it in whatever piece holds it. That piece can still be got rid of in the Vault, for no pay and 40 safety: about 100 points gone for the mishap and about 40 more for the flask and the work order, against a few minutes saved. A test checks this.

**What the player sees and hears.** Nothing is added to the screen while you are in the dark.
- In the light, one line: dose used and seconds left at this spot.
- Motes: the suit's camera picks up short white streaks in lit air, pointing away from the source. They show ahead of you, not just around you, so the edge of a shadow can be read from inside it. Real cameras speckle in gamma fields.
- Aim at something that shields and the air that would become lit shows as hollow rings before you cut.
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

## Name search

Searched 27 December 2026 for "Honest Shadow", "The Honest Shadow" and "Honest Shadows": general web, video games and Steam, itch.io, tabletop and BoardGameGeek, DriveThruRPG, ship and starship names, books, music and film. No exact match came back. Near names seen: Harsh Shadows (a solo card game), Shadow Games (a tabletop game). A search like this does not prove a name is unused.

## Shared lines touched

None yet.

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
