# Carbolic Sunday, a hull washer

Branch `claude/gallant-pascal-3afp6c`, from `claude/beautiful-rubin-hh42kg`. Lane: corrosive chemicals (rule built by a lead agent), with air pressure.
Status: seven reviews done, playable start to finish on the lead's acid rule. No person has played it yet and nobody has listened to it.

## Job
Old hulls carry layers of paint and a hard crust of oxide. Both hide cracks, so a hull is stripped before it is inspected. The Carbolic Sunday comes alongside a round hull, presses an open hood over one side of it and creeps along, washing one strip at a time.

The acid is a thick paste that hardly boils in a vacuum. The front gantry throws it on, it works for the length of the hood, and the rear gantry knocks it off with thick rinse. The hood is there to catch what bounces: in a vacuum nothing falls and nothing can be sucked along, so spent paste keeps going until a wall stops it. It collects on the hood walls, is scraped to the grille and pumped into the spent tank. Hull strippers in dry dock use the same three things on a small scale: jets inside a hood, a brush seal round its edge and a pump-out to a dirty tank.

Menu text
- Kind: Hull washer
- Blurb: Strips old paint and scale off other ships with acid, one strip at a time.
- Warning: The pump room can blow one acid line of two. Find more air, and look where each spout points.

## Shape, from job and drive
A cross seen from above. x is starboard, y is up, z is aft, metres. Three rooms in line with a hood gaping out of the **port** side, so the heavy hood plates have a short trip to the Press and the tanks a short trip to the Workshop.

| Piece | Where | Why |
|---|---|---|
| **Hull** | z -12.6 to 4.3, 4.0 wide, 3.5 high, flat sides with cut corners. Frames at -12.6, -10.6, -7.5, -4.3, 0, 4.3 | Three rooms in line and a strong back for the hood |
| **Keel** | outside, in a slot between the belly plates, one length to each room | The yard clamps hold it directly |
| **Hood** | port, eight-sided, on three hoops: root (2.1 m out, against the pump room), middle (4.4), lip (7.0, 7.8 high, 11.8 long). Hoops outside, in quarters | Covers one strip. The hull wall is the back of it |
| **Eaves and cheeks** | from the lip to 9.2 m out, bent inward, with the two ends cut to a curve | Reach round a hull 9 to 12 m across. Brush along the eaves |
| **Stays** | four, from the lip to frames standing 2.6 m above and below the hull | Carry the lip as a real triangle |
| **Two gantries** | inside the hood at z -3.6 and +1.4, bent to follow a round hull | Front one sprays acid, back one rinses |
| **Acid tanks** | starboard, two, one above the other, z -2.2 to 2.2, on two saddles | Far from the work and out of the customer's sight |
| **Rinse tank** | starboard, beside the cab | Water based, harmless |
| **Spent tank** | tucked under the root of the hood | Next to the sump it is filled from |
| **Two pressing engines** | starboard, on the frames at z -4.3 and +4.3, bells to starboard | Push the hood against the customer while the jets push it off. Two, even about the hood, so the ship can also turn |
| **Two drive engines** | stern, side by side on a thrust block | Small. Slow travel between jobs. As acid moves from tank to tank the push is trimmed between the two |

About 22 m long, 15 m wide, 9 m high.

## Corporation: Tarrowby Hull Care
A cleaning contractor. It sells how things look from the customer's side. That is a **building habit** the player's cutter meets, not only paint:
- **Port, bow, roof and hood** (the customer's side): aqua and white with a coral stripe, big lettering. Bolt-on **show panels** cover the lock and cab roof, on a clip each, over plain plate.
- **Starboard and belly** (never seen): bare primer and rust, patches in the wrong colour. No covers, so pipes, valves and saddles are all in the open: ugly, but quicker to take apart. Drip marks under the flanges.
- **Inside the hood**: no paint left. Etched bare steel.
- Lettering: "CARBOLIC SUNDAY", "TARROWBY HULL CARE", and the slogan "BARE METAL IN ONE PASS". On the starboard side only what the law asks for: "ACID", "RINSE", "SPENT".
No story text and no jokes.

## Rooms
| Room | z | Air | Lining | In it |
|---|---|---|---|---|
| Control cab | -12.5 to -7.6 | 101 kPa | White enamel panels, the only clean room: customers sign for the work here | Flight desk facing forward, wash console with a window that looks along the hull into the hood, two seats, test plate case |
| Wash lock | -7.4 to -4.4 | 101 kPa | Green painted sheet | Outer door to starboard, suit locker, hose reel, nozzle case |
| Pump room | -4.2 to 4.2 | 61 kPa | Grey rubber sheet, because acid eats the rest | Acid pump, strainer, nozzle rack, soda drum, paste crates, acid pipe overhead |
| Hood | | open | Etched bare steel | Grille, sump, two gantries, spray pipe |

The outer door is in the wash lock, so the lock is a real lock. The pump room is the far end: one way in. Vent valves for all three rooms are outside on the starboard shoulder.

## Two acid circuits, not one
1. **Feed** (run 0). Two tanks, one lever between them outside on starboard, a pipe through the wall to the acid pump, up and over the pump room ceiling, out through the port wall, across the hood to the front gantry and its four spray heads, then back under the hood to the spent tank so that a blow has somewhere to go.
2. **Spent** (run 1). Sump in the grille, pipe down and under the hood to the spent tank. Its lever stands on the sump, inside the hood, out of sight of the first one.

Each lever clears its own run and no other. The rinse duct is flat with square clips, not a round pipe with collars, so its shape as well as its label says it is not acid.

## The two hazards together: acid and air
The acid rule belongs to the lead agent and is used as it comes: acid leaves by the slot in the collar and goes the way the slot faces, a lever blows a run clear with pump room air, dead legs keep theirs until their seal goes and then empty by their spout, scrap plate stops acid and good parts are spoiled by it.

The original hazard it is paired with is **air pressure**. The pump room has leaked down to 61 kPa and each blow takes 35. That is one blow, and there are two lines. The rest has to come from somewhere: a small spare flask on the starboard belly adds 36 kPa, once, or the pump room door lets the wash lock's air in, enough for the second blow if the lock has not been vented. The flask is good for one blow and no more, so venting the pump room first leaves air for one line of the two. Cutting that room open too early loses it all. All of it is the game's own air rule: rooms, doors, valves.

Thirteen dead legs keep their acid after both blows: four spray heads and nine blank stubs. Each seal has its own fixed time, from 4:30 to 13:20. The first three to go face scrap, so a newcomer loses a little and learns, and the two that face the hood window last past 10:00. `cargo run --release --example washer` lists where each one points. What this ship adds is the choice: some face scrap plate and can be opened at once, others face the hood window, the paste crates, the strainer, a pressing engine or the grille. Take the good part away first, or lose it.

## Order of work
1. Starboard outside: pull the feed lever by the tanks. Get air for the second blow, from the flask under the hull or by opening the pump room door to the lock. Then the spent lever inside the hood, then vent.
2. In the hood: the two outer spray heads and other slots that face scrap can go at once. Take the hood window, rinse ducts and grilles away, then open the ends that faced them.
3. Hood plates, stays, hoops, gantries. Spent tank from under the root.
4. Pump room: paste crates and strainer out through the lock or the opened port wall, then the overhead stubs.
5. Lock, cab, engines, tanks, frames. Keel last.

Any order works. Opening every dead end first is the slow way and costs the most: open one once its target is gone. Emptying a pipe out in open space also works, takes longer, and is a fair trade. Eight careful scripted shifts: 99 to 100% salvage, two of them with no mishap at all, the others one to four.

## Build
218 parts and 349 seams, more than the 135 planned: the hood needed quarters and strips to be liftable.

## Par
Eight scripted shifts, seeds 1, 2, 3, 5, 8, 13, 21, 99: 810, 1125, 933, 709, 705, 650, 879, 759 s. Double the fastest is **1300 s**. They scored 861 to 978 against 1200 s, the par before this one. The spread is the scripted player's: on slow shifts it drifts up to 40 m off to fetch loose pieces and flies back. `tests/play.rs` asks for 200 for speed, and seed 2, the slowest, gets 188 against this par, so that one seed would fail it.
Care test on this build, three players each: by the book averaged 912; not looking at the spouts 745, cutting wet 709, never opening a dead leg 697.

## Names searched
All searches on 27 December 2026. "Nothing found" means these searches found nothing. It does not mean a name is free.

| Name | Searched | Found |
|---|---|---|
| Carbolic Sunday (ship) | Web: exact phrase with ship, game, band, book. Steam, tabletop, board game, spaceship. "Carbolic" in ship lists of Culture, Traveller, Elite Dangerous, EVE Online. "Carbolic" as a Steam title | Nothing with that name. Carbolic is an old soap and disinfectant word |
| Tarrowby (corporation) | Web: cleaning company, game corporation, Traveller | Nothing with that name |
| Rejected: Gleamwell, Merrow Bright | Web: cleaning companies | Close to several real cleaning firms |

## Sources
- Vacuum shroud with brush seal: [US 5628271](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/5628271), [US 6425340](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/6425340). Jets push the machine off the hull and it must be held on: [crawler](https://www.chemicalonline.com/doc/crawler-0001).
- Drain, neutralise with soda ash, rinse to neutral: [BHEL chemical cleaning specification](https://tenders.bhel.com/sites/default/files/NIT_3622_6.pdf).
- Rubber lined acid tanks fail first at their supports: [engineers' forum](https://hghouston.com/discussion-forums/forumid/6/postid/2616/scope/posts/rubber-lining-of-acid-tanks), an opinion, not a standard.

## Shared lines touched
On top of the lead's branch:
- `src/ships/mod.rs`: `mod`, one line in `PAR`, `SHIPS`, `JOBS` and `build`.
- `src/ships/laundry.rs`: `acid`, `flange` and `dead_leg` made `pub(super)`, and the spout split out as `spout`, so this ship builds pipe the same way.
- `src/acid.rs`: which drops hang loose at the start, and what the two runs are called, now depend on the ship (`left_hanging`, `runs`). The rule itself is untouched. Read-only helpers: `acid_hint` says where the lever is, `job_spoiled` says an order can no longer be done. A flask now gives as much air as it holds; the lead's holds a full room, so theirs is unchanged. The spitting message names what the leg faces.
- `src/lib.rs`, `web/src/ui.js`: orders show "Spoiled", a dead leg shows its time when looked at, "Blow the pipes, then vent" while pipes are full. These help the lead's ship too.
- `src/sim.rs` (deliveries): a work order whose text ends in "clean" is not paid for a part acid has marked. Only this ship has one.
- `src/sim.rs`: one more score in `OPENS`; save arrays sized for seven ships; two limits read `SHIPS.len()`.
- `src/lib.rs`: `lw-ext` has three numbers at its end for each ship after the fifth, in the lead's order. `lw-save` still has 12 numbers.
- `src/lib.rs`, `web/src/ui.js`: the warning at a full pipe says where its lever is.
- `web/style.css`, `ui.js`: rows in the ship list shrink as ships are added, so the last ones do not slide under the title.
- `web/src/fx.js`: air from the flask is drawn like vented air.
- `web/src/models.js`: on this ship a cylinder tank shows its label and the small parts of a clamp are drawn only close by; nozzle, rinse duct and rinse bar shapes; a pale name plate on blow levers (Iron Laundry's change too).
- `web/src/audio.js`, `main.js`: this ship's three room tones; hanging acid fizzes close by, and acid near the player or on the suit counts as danger to the music (Iron Laundry gets both).
- `src/acid.rs`: the flask plays the filling sound, not the venting one. `src/lib.rs`: this ship's menu view starts on the hood.
- `web/src/parts.js`, `models.js` (`lining`, big lettering), `main.js` (which berth opens first).
- `tests/play.rs`: the path finder no longer plans a way through a plate when the pilot is close to it (it hung for minutes), and it fetches air from the flask when the room is short. `tests/common/mod.rs`: same for the flask.
- `tests/play.rs`: the scripted player does not cut corners through hanging acid; `careless` takes a ship. Tests, examples and tools that counted ships ask `SHIPS.len()`.

## Lead commit used
`bda37ed` on `claude/fervent-gauss-sy493v`. Iron Laundry is ship 6, this one is ship 7.

## Review log

**Second merge, before Review 6.** The lead's seals, spouts and air main changed this ship:
- The four spray heads now wear a spout too, and every dead leg has its own time.
- The levers and the flask only work if air really reaches them. The feed lever and the flask now hang on a blue air main from a cock on the pump room wall. The spent lever has its own cock behind it.
- A longer spout made one stub block the way out of the hood: 5 of 23 far-side pieces stuck on their tethers and `tests/deliver.rs` failed. The stub moved 0.65 m outboard. Now 2 stick.
- `tests/systems.rs` ended its shifts with dead legs full, which now costs safety, so it empties them first.

**Review 1, idea.** Eleven faults.
- Fixed: a vent makes no draught in this game, so the plan now rests on the hatch, which does. Three tanks in a row was Tin Orchard again: now two, plus a second circuit with its own valve in the hood. Routes through the shift now have costs. The dirty acid has a valve, a label and a count. Rinse duct has its own shape. The paste explains acid in a vacuum, and the hood catches instead of sucking. Show panels make the corporation something you cut through. Slogan changed, warning cut to one idea.
- Rejected: "put loaded gantry arms in the hood". The brief is one new hazard with one original one, and that is air. The hood gets the spent valve and full spray heads instead.
- Rejected: "the name undersells acid". Carbolic is itself an acid, and the blurb says acid.

**Review 2, engineering.** Fourteen faults.
- Fixed: the hatch between the engines had no safe side, so the outer door moved to the wash lock and the stern is solid. The whole ship was mirrored: hood to the Press side, tanks to the Workshop side. Hood ends closed with cheeks cut to a curve. Player now starts off the open mouth. Hood root spans three frames and is welded beside each. Stays rebuilt as triangles. Pressing engines sit on frames and clear of the tanks. Hood is eight-sided on outside hoops, in liftable quarters, from its own sideways loft. Grille in three parts, no show panels behind it. Cab window looks into the hood through a hood window. Keel exposed for the yard clamps. Claims that the gantries block the mouth and that the tanks balance the hood were dropped.
- Rejected: run the acid pipe under the deck. There is 0.25 m under it, and overhead leaves the way clear and puts the pipe where it can be seen.

**Review 3, first playable.** Thirteen faults.
- Fixed: the best score came from cutting the whole acid network loose and sending it full. The wet pieces now hold a tenth of the ship's worth (tantalum nozzles, solid lead stubs, nozzles go to the Vault), and a test holds it there. The two careless tests depended on the seed and proved little: one test now plays three seeds three ways and compares them, and another checks the price of a full pipe. Targets of the dead ends and the places of hanging drops are pinned by tests. Two collars were buried in the pump room wall with their slots hidden, and moved inside. Warnings say where the lever is, or what the slot faces. A part that holds acid says so when aimed at, as does a lever whose pipes are clear or cut off. Spray heads carry the same stripes as the stubs. FEED can be read.
- Not fixed here, belonged to the lead, and since fixed by them: a bundle of wet pieces counted as one mishap; a cut-off lever still offered to blow; the flask filled a leaking room.
- Rejected: "emptying pipes in open space sidesteps the puzzle". It costs time and is something a player can be proud of finding.

**Review 4, the whole shift.** Eleven faults.
- Fixed: air was over in a minute, so the pump room now holds one blow for two lines and the second has to be found. Careful players were still charged for acid that hit loose crates and far-off parts: two crates fewer, the crates that stay sit together, and the rinse gantry stands right behind the acid one, so throws are 4 m and not 6. Soda was never in reach of a slot, so one drum hangs on the acid gantry by the window. Player starts at the mouth of the hood. Eight pieces of busywork gone. Pay is 24000 for a ship of a third fewer parts than Iron Laundry, and the metal is tougher. The tank order was automatic and is now "hood window clean", which acid can spoil. Order of work and score range rewritten from runs. A soda drum moved out of the clear side of the pump room.
- Not mine to change: the ship's place in the list (after the lead's, by the brief), what all upgrades cost together, and a burst soda drum counting as lost.
- Rejected: "acid is no threat to the suit from 13 m away". Standing off is the skill. Inside the pump room there are 4 to 6 m, and a careless player loses suit there.
- Rejected: "level 0 ends in hauling". Tin Orchard does the same.

**Review 5, looks and sound.** Thirteen faults to see, four to hear.
- Fixed: no tank showed its label, now ACID, SPENT and RINSE read from every side but the top, and both acid tanks are one colour with hazard bands. Spray heads were lamps, now steel nozzles with a slit and dried crust. The sump pipe reaches its collar. Rinse gear was cupboards: now a flanged duct, slotted bars, a main through the wall and a pipe from the tank. The menu opens on the hood. Pump room lining is grey rubber in several shades with odd patches, not black, with a third lamp and all three aimed at the walls and lighting them (the light used to stop just short of the lining). Suit locker faces the room. The name is on two lines, three times the height. Starboard and belly are worn hard with streaks, port and roof are kept. Lever names sit on a pale plate. The gantry clamps no longer come through the slogan. The strainer is piped to the pump. Clamps for outside gear stand less far into the rooms, though their backs still show.
- Fixed, sound: each room has its own tone, hanging acid fizzes when close, loose acid raises the music, the flask sounds like filling. Judged from the code and the browser test. Nobody has listened to it.
- Also found while fixing: a warning at a pipe's bracket said "lever" and not where. It says where now.
- Rejected: a stay crosses TARROWBY from one bow view. It is a stay, and it moves clear as you do.
- Tool fault noted for the lead: `T.pos` in `tools/scenes.js` reads the wrong fields.

**Review 6, damage elsewhere.** Twelve faults, and fifteen changes to the ship or the rule that no test noticed.
- Fixed: at the Big size the last ships in the list lay under the title and could not be clicked. Rows now shrink with the list, and every ship's browser test clicks through the list at all four sizes. It fails on the old layout.
- Fixed: Medium drew 1.92 million triangles against 1.8. Bolts and lips on clamps are now drawn only close by (7 m on Medium, 11 m on High). A `presets6` job measures this ship. Average on the menu at 720p: Low 1.12, Medium 1.46, High 1.46, Ultra 1.60 million. Outside at 1080p on High: 1.94 million, 39 draws.
- Fixed: tests now pin all thirteen seal times and play the first one through, the price of acid on a good part, what the ship and its orders pay, where the big parts go, par, the signs on tanks and levers, and that an old save with a good score opens the ship.
- Fixed: Tin Orchard's roof tanks had gained the word FUEL. Tank labels are this ship's only. The flask's puff of gas is back. The ship is known by name and not by its place in the list. The README and `DESIGN.md` have a row for it.
- Fixed: leaving the dead legs until last and never opening them were the same shift here, so the care test plays only one of them.
- Known: a save that goes through an older build loses this ship's score and orders. The older build drops numbers it does not know. The ship opens again from the Iron Laundry's score.
- Known: the list of open ships is eight bits, so it holds eight ships. More than that needs a wider number in `src/sim.rs`, whoever merges.
- Not changed: two of eight seeds were too slow for the play test's speed line. The line stays. After the next merge it is one, see Par.
- Not changed: older commits here use a no-reply address that is not GitHub's. It names nobody. Later ones use GitHub's.
- After this review the lead's `bda37ed` came in: their acid sounds replace mine, except the fizz of drops left hanging.
- For the lead: one bad number in `lw-ext` shifts all the later ones.

**Review 7, a cold look as a first-time player and as the owner.** Thirteen faults. The reviewer's answer for the owner was "no, not yet".
- Fixed: a player who did nothing had no safety left at 6:00 and could lose the hood window order at 4:20. Seals start a minute later, the first three to go face scrap, and the window is safe past 10:00. The same idle player now has 70 at 6:00. An order that can no longer be done says "Spoiled".
- Fixed: the spare flask filled the whole room, so air was never short. It now holds one blow.
- Fixed: the first instruction pointed at tanks nobody could see. It now says "opposite the hood, by the acid tanks".
- Fixed: a spitting leg now names what it faces, and looking at a leg shows its time and that acid leaves by the spout.
- Fixed: "35 of 61 kPa" read like progress. Now "Uses 35 of 61 kPa". The display told the player to vent the room whose air they need. Now "Blow the pipes, then vent".
- Fixed: the company name on the hood was upside down from every place it can be seen.
- Fixed: clamp backs stood in the pump room. The earlier fix had moved the clamp's place but not the copy that is drawn. A nozzle rack fills the bare port wall.
- Fixed: the spray heads carried strips in the acid's own green. Now the dull lamp the other legs have. Three wrong lines in this paper.
- Not fixed, true: with both levers and the flask known, clearing the pipes is still three short trips. The air limit now bites only if the player vents or cuts too early.
- Not fixed, true: it shares its acid rule and its display lines with the Iron Laundry and is a shorter, smaller shift. It is a medium ship and its place after the lead's was given. The owner may want it before the Iron Laundry instead.
- Not fixed: three stubs stand close together over the pump room deck. Each now tells its own time, but the drops there are still hard to match to a spout.
- For the lead: loose acid is clean, glossy green balls and could look dirtier. It is drawn by their code.
- Rejected: the door sill lettering partly under a clamp. It is shared by every ship's doors and still reads.
- After the changes: structure, acid, washer, systems, score, cutting, deliver, the care test, the Iron Laundry's shift and the browser's `ship6` and `flow` jobs pass.

## Pictures
In `docs/shots/ships/carbolic-sunday/`: menu, outside from port and from starboard, pump room, hood, and a hood stub just opened with its acid drifting.
