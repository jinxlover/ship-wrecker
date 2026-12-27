# Careful Noon

A solar furnace tender, medium size, built by Vennimore Optical.
New hazard: **mirrors**. Original hazard it is paired with: **power**.

Status: ready to cut. All seven reviews done. Source: `src/ships/careful.rs` and `src/mirrors.rs`. Its own tests: `tests/careful.rs` and `tests/mirrors.rs`. 162 parts and 361 seams. Eight scripted shifts with seamless welds and the cutter that closes on one seam took 987 to 1135 s, with 99 to 100% salvaged and scores from 959 to 997 against a par that was a little shorter. Par is double the fastest: 1975 s. Nobody has listened to its sounds, played it as a real newcomer or measured it on a real graphics card.

It was the sixth ship when it was built, so the notes and reviews below compare it with five others, and count parts and times as they were then. It is number 14 now, and the cutter closes on one seam at a time. Numbers measured again since then say so. A few parts have new names, because Unrung Bell has a furnace too: `Sun furnace`, `Sun furnace breaker` and `Furnace shield`. Players see the name **Light of the First Citizen**.

Menu words
- Kind: Solar furnace tender
- Blurb: Melts copper ore with sunlight for camps too small to own a smelter.
- Warning: Mirrors bounce your cut. The dashed line shows where it lands. The shell folds shut if it loses power.

What it teaches: a cut can land somewhere other than where you point. Trade it comes from: laser alignment, where every mirror is a second place the beam can come out, and nobody fires until they know where it ends.

## The job
Small copper camps have ore but no smelter, and hauling rock costs more than the metal in it. The tender parks beside them, turns its shell of mirrors to the sun and lights one small furnace. A ram pushes crushed ore in at one side and pushes ingots out into moulds at the other, since nothing falls or pours by itself out here. The same heat boils water for two steam bells, so it carries no fuel.

Will it melt copper? Five mirrors facing the sun with 28 square metres between them catch about 35 kW at the Earth's distance after losses. Each is ground as a piece of one deep dish, so the sun's image at the mouth is a few centimetres across and nearly all of it goes in. On a mouth 30 cm across that could hold about 1,440 C with no losses; copper melts at 1,085 C. Dirt or a bent mirror eats that margin, which is why nothing on the ship is allowed to get dirty. (The game's mirrors use one radius along and one across. Traced that way they are blurrier, about 55 percent inside a 44 cm circle. The drawing is simpler than the thing it stands for.)

Sources: mirrors heating water for thrust, https://www.mdpi.com/2226-4310/11/1/84 . Row mirrors and pipes, rejected, https://www.energy.gov/eere/solar/linear-concentrator-system-basics-concentrating-solar-thermal-power

## Shape
A long low barge. At its stern stands half a dish: a fan of five tall mirrors facing forward over the open deck like a bandshell. Amidships, at the focus, stands the furnace on its tower, with a tall T-shaped sight mast in front of it. Side on: a tapered bow, a house over the control room, a tower, a mast, a tall leaning fan. Winter Assembly has spires, Paper Heron a tail and Quiet Thunder a dish; this is the only one with an open working deck and a fan standing on it.

## The corporation: Vennimore Optical
It shows only in how things are made and marked. It must not read as another white ship (Paper Heron is white and blue).
- **Instrument finish**: grey-green enamel hull, black lacquer machinery, **brass** at every edge, hinge and handle. Next to no wear: chips, rust and streaks turned well down for this ship only.
- **Every polished or clear face has a cover, and every cover has a number**, painted large. The shell is its own cover: it folds face inwards. Mirrors carry a number on the back.
- **Fitted cases lined in claret felt.** Spares ride in numbered cases with sliding lids.
- **Inspection mirrors**: where a clamp cannot be seen from the front they screwed a small mirror behind it.

## Hazard one: mirrors (new)
**Your cutter bounces off anything polished, and still cuts where it lands.**

- One polished face per mirror. Backs and edges are plain.
- The cutter keeps its one reach of 14 m, shared by all legs. At most four bounces. Only the cutter bounces; grab, tether, push and use act on what the crosshair touches.
- Aimed at a seam, the cutter closes on that seam and cuts nothing else, as on every ship, clips on glass included. Aimed at the glass it is a wide fan and **each ray bounces for itself**, so a blade half on a mirror can land in two places. It then cuts the seam where most of its bounced rays land. Only the plate under the *middle* of the blade is split (its landing place, if it bounced); plates under the rest are only scored.
- A ray that comes back through you stops there: suit damage once per shot, and a mishap.
- Loose mirrors still bounce. The line follows them as they turn.
- **Cut glass cracks.** Polish throws the cut off. The back and edge of a mirror do not, and nor does a bare lens. Any cut that lands there, straight or bounced, cracks it: half its value gone for good, and a mishap. The words under the crosshair say `Cracks <name>` first. This only concerns parts marked as glass by this rule, so windows on other ships are as they were.

**Curved glass comes off narrow end first.** The five shell mirrors are held bent between two clips. Freed at the wide end first, a mirror hangs by its narrow end: it bends away from its plate, creaks faster and faster, and cracks after six seconds. Cut the last clip in that time and it is saved. Freed at the narrow end first it comes to no harm, however long you wait. The words say `Narrow end first, or the glass bends and cracks` before the shot, the last clip beats and is marked on screen afterwards, and the mirror is narrow at the hub and wide at the tip, so the right end is plain to see. The flat spares in the hold are not bent and may be freed in any order.

**Seen before firing, every time any part of the blade is on polish**, not only when the crosshair is:
- the stretch where the bounced part lands is drawn on the far surface, joined to the mirror by one dashed line. The line is drawn along the very ray the words speak of, so it ends where they say;
- seams it would part light up like any other marked seam;
- one short line of words under the crosshair, in place of the usual one, for the costliest thing that would happen, a plain live seam beside the glass included: `Live power on this line`, `Comes back at you`, `Bounces onto live power`, `Bounces to Furnace / Tower`, `Bounces off into space`, `Bounces out of reach`.

- a red cross on every pane that would crack. Each dashed line is red only if its own landing does harm.

**The cutter waits for the warning.** It will not fire through a warning about glass or a bounce until that same warning has been up for a quarter of a second. Hold the trigger and it fires then; let go and nothing is lost. A flick past a mirror never costs anything that was not on screen first. The preview is worked out every step on ships with glass, every fourth step on the rest as before.

A cracked pane counts as value lost, so the bonus for losing nothing goes with the first one, and every pane is a mishap of its own.

Nothing is on screen when no polish is on the blade, so the display stays empty on every other ship.

## Hazard two: power (existing rules)
Two circuits, each with its own battery and breaker, named **Sun furnace breaker** and **Shell breaker** on the part, in the prompt and in the message.
- **Furnace circuit**: a live cable climbs the tower on the side that faces the shell.
- **Shell circuit**: five motors hold the shell open. **When they lose power, springs fold it shut**, polish inwards, to keep the faces clean. It takes three seconds. A petal that meets you pushes you aside and does no harm.

The order matters because of the **sight mast**. It stands in the shell's way while the ship is working. **A leaf that folds into something fixed stops there and cracks its glass.** Once cut loose, a piece in the way is only pushed aside, like any other loose piece. So:
- Furnace breaker, then the mast and whatever else you like in front of the open shell, then the shell breaker. Nothing is lost.
- Both breakers in one dive is quicker and costs the three upper mirrors half their value. Closing the breaker opens them again but does not mend them.
- Taking a petal off the open shell at its hinge means cutting a live collar: a shock. The feed that warms the glass runs through it.
- Unclipping the glass first, off the open shell, is a fair other way. It is ten careful cuts among polish and live motors, and the prompt still names the mast.
- Any live seam that would drop the shell on to the mast says so under the crosshair.
- The shell breaker's prompt says so before you press: `Open the shell breaker. The sight mast is in the shell's way`.

With the shell power off, each petal can be **swung by hand** (E), one at a time, either way.

## Why it lasts the whole shift
Stripping is what bares the polish and the glass.

1. **Lesson, at the start.** The shift starts off the bow, looking down the deck at the open shell. The nearest thing is a small fixed mirror on a stand at the bow, set at an angle so it cannot send a shot straight back. Its bounce lands on the clamp of the window cover. Nothing live or valuable is near it. The first time any part of the blade touches polish the game says, once: `Polished. Your cut will bounce. Follow the dashed line.` A player who skips the lesson still gets told at the first real mirror.
2. **The furnace.** The mouth is a funnel of four polished plates looking at each other, on a tower with a live cable, in front of an open shell, with bare lenses on the mast and beside the mouth.
3. **The shell.** Five big curved mirrors, each clipped to its plate through the front. A shot at a clip takes the clip; a shot that misses it lands on polish and bounces. Free the narrow end first, then the wide one.
4. **The mirror hold.** Cased spares face each other across the aisle, square on, behind flaps that swing up. A lens rack stands at the end.

## Why use a bounce
Free flight reaches everything in the end, so a bounce has to save time. The furnace, the heaviest single piece, is held to its tower by two clamps, one each side, tucked behind **heat shields** that stand on the tower. No straight line reaches either while its shield is on. On the deck under each stands an **inspection mirror**, and a cut sent at the glass goes up behind the shield to the clamp. Two bounced cuts free the furnace and leave the shields for later. The other way is to cut each shield off first and move it aside.

`tests/careful.rs` holds this to it: at most 4 of 20,000 straight lines reach a clamp, and about one standing place in four on that side of the deck reaches it off the mirror when aiming at the middle of the glass.

## State at the start
Working when it was retired: shell open, sight mast up, both circuits on, spare cases and small covers shut. Turned away from the sun by the yard, so the furnace is cold and there is no molten metal. All rooms are already open to space, no air. No fuel, no loaded beams.

## Engineering
Metres. z runs bow (-) to stern (+), y up, deck at y = 0. About 120 parts.

**Hull.** Barge, z -11 to 8.5, 6 m wide, 3.4 m deep, flat deck, cut bilges, bow tapering. Outline points (1, 1) (1, -0.35) (0.62, -1) and mirrored. Plates 14 cm thick on ring frames at z -8, two bulkheads at -2.5 and 3, bow and stern plates. Frames stand on a keel along the floor at y -3.1. The deck is its own plates, port and starboard, with a centre strip that carries the tower, the post and two hatchways.

**Rooms**, all open to space, 2.9 m from deck to floor:
| Room | z | What is in it | Lining |
|---|---|---|---|
| Control room | -11 to -2.5 | desk with instruments, two seats, furnace battery and breaker on the port side at z -4, window in the bow plate with a cover | grey-green panel, brass strip |
| Mirror hold | -2.5 to 3 | four cased spare mirrors, 2.3 m long and 1.2 m high, two a side in racks against the hull; clear aisle 3.4 m wide; lens rack on the after bulkhead | claret felt |
| Machine room | 3 to 8.5 | shell battery and breaker to port at z 5, ram pump and water pump to starboard | bare enamel, pipes |

Ways in: hatchway in the deck at z -6 (1.4 m square) into the control room, another at z 1.8 into the hold, each with a numbered sliding cover. Doorways 1.4 m wide and 2 m high through both bulkheads. Doorway 1.4 m wide in the stern plate, between the bells, out of the machine room. The player is 0.84 m across.

**Furnace tower.** Tower 1.4 x 1.4, deck to y 1.4, bolted to the deck strip at z -0.6. Furnace barrel 1.5 across lies fore and aft on it, axis at y 2.2, z -1.9 to 0.5. Mouth funnel, four plates polished inside, z 0.5 to 1.0. Focus at z 0.8. Live cable up the +z face of the tower. Ore bin on the foredeck, ram between it and the back of the furnace. Mould rack with copper ingots to starboard.

**Sight mast.** Stands on top of the furnace at z 0.2, reaching y 8, with a crossbar 5 m wide carrying three bare sighting lenses. It keeps the shell pointed.

**Shell.** Post on the deck strip at z 4.2, hub drum on it with its centre at y 2.2. Five petals at -80, -40, 0, 40 and 80 degrees from straight up. Each petal, from the hub out: motor on the hub, rib hinged to the motor, back plate on the rib, mirror clipped to the plate through its face. Mirror 5 m long, 0.5 m wide at the root and 2.1 m at the tip. Leans 30 degrees forward when open, 70 when folded, where the tips stand 3.2 m out and need 2.1 m of the 2.3 m each has: they fit side by side. No shell covers: the second draft had five and they passed through the petals as the shell folded.

**Drive.** Two steam bells on the stern plate at x +-1.5. Two water tanks strapped outside the hull. A **heat store**, a lagged drum of hot brick, on the after deck, joined to the back of the furnace by a pipe along the deck and to the bells by a steam pipe. The store is charged facing the sun; then the ship can turn any way and boil water off it.

**Holding on.** Everything hangs off something: hull plates on frames, frames on keel; tower, post, bin, rack and store on deck plates; petals on hub on post.

**What the clips cost.** Measured on the built ship (`tests/careful.rs`, `care_keeps_the_glass_and_haste_does_not`): twenty shifts, five shell mirrors each, one clip every few seconds in a random order. A player who does what the words say cracked none of 100. One who takes the clips as they come cut 45 at the wrong end and cracked 27.

An earlier version kept the blade wide beside glass, so that a bad angle cracked the pane. That broke the rule that the cutter closes on the seam you aim at, and it hung on a few centimetres nobody could see. The order of the clips took its place. Sunlight was looked at first: the backs of the shell mirrors are in the sun both open and folded, so a player could not have shaded them.

**Order of work a good player finds**: lesson at the bow, furnace breaker (control room), mast, furnace and foredeck, shell breaker (machine room, in by the stern door), shell, hold, machine room, then hull bow to stern, keel last. The keel is where the yard holds the ship.

**Bays.** Press: plates, frames, ribs, covers, tower, post, hub, bin, racks, seats. Workshop: motors, cables, batteries, breakers, pumps, bells, heat store, water tanks, furnace, ram. Vault: mirrors, lenses, ingots, instruments, windows.

## Fairness
- Every seam can be reached with a straight shot at some point. No bounce is required.
- Covers and, with the power off, mirrors move by hand. No lost power can leave a player stuck.
- No signal is colour alone: dashes, landing stretch, seam glow, words.

## Name search
Searched 2026-12-27 with a web search engine. "Nothing came up" means only that.
- "Careful Noon" with: game, novel, Steam, tabletop, board game, band, book, spaceship, starship, itch.io. No work of that title came up. One software project called Noon uses the words in its release notes.
- "Second Noon" was the other candidate; dropped, close to other "Second" titles.
- "Vennimore" with: optics, mirrors, company, brand, surname, game, novel. Nothing of that name came up.
- Ship names on the other branches, listed 2026-12-27, no word shared: Borrowed Iron, Borrowed Shade, Brass Tally, Slow Burdock, Carbolic Sunday, Cloud Ladle, Evening Ropewalk, Folded Parish, Grave Courtesy, Honest Shadow, Iron Laundry, Lean Almanac, Linen Hour, Ordinary Rain, Patient Hammer, Patient Harrow, Patient Lantern, Penny Cork, Plain Walnut, Quick Linnet, Slate Cricket, Slate Dovecote, Slow Abacus, Slow Avalanche, Slow Pasture, Slow Quarry, Sober Witness, Standing Lintel, Unrung Bell, and the five in the game.

Checked again later the same day against all 31 remote `claude/` branches: the same names, still no word shared.

## Shared files touched
New files: `src/mirrors.rs`, `src/ships/careful.rs`, `tests/mirrors.rs`, `tests/careful.rs`, `examples/hidden.rs`.

| File | What changed | Mind when merging |
|---|---|---|
| `src/ships/mod.rs` | `Style` + Mirror, Lens, Cover, Case, Ingot. `Role` + Mirror, Lens, Cover, Drive. `Part.hinge`, `hinges` on Ship and Builder, sixth entry in `SHIPS`, `PAR`, `JOBS` and `build` | every other new ship appends here too; the enum order must match `web/src/models.js` |
| `src/sim.rs` | save arrays sized by `SHIPS.len()`, `OPENS` + 700, `fan` follows bounces, `cast` lets no seam show through polish, `fire` waits for an unread warning, plate cuts take the plane of the blade where it lands | all of it does nothing on a ship without glass |
| `src/systems.rs` | covers slide like doors, hinges turn, prompts for covers and petals, breaker prompt uses the part's own name | |
| `src/lib.rs` | text buffer 256 to 1024 bytes; bounce data for the display; each ship after the fifth adds three numbers at the end of the second save string (orders, score, best) | other branches may have picked another layout for the same thing. Keep one |
| `web/src/geo.js`, `shaders.js` | material 25, mirror; `clean`, a scale on wear | the number 25 may be taken elsewhere |
| `web/src/engine.js`, `gl.js` use | `reflect()`: true pictures for the five largest mirrors in view, one or two redrawn a frame; `spick`, a scale on dirt | drawn only when the ship has mirrors, so other ships pay nothing. This one pays up to 9 more draws and 22 MB of textures on High; on Low one 320-pixel picture every second frame |
| `web/src/models.js` | styles Mirror, Lens, Cover, Case, Ingot, Hopper, Shield at the end of the list; `label` now drawn on tanks and breakers that have one | a fuel ball labelled FUEL keeps its own lettering |
| `web/src/models.js`, `parts.js` | drawings, lining and lines for this ship's parts | |
| `web/src/fx.js`, `ui.js`, `audio.js`, `main.js` | dashed line and crosses, bounce words, `glass` and `ring` sounds, sixth accent colour, no fixed count of ships | |
| `tests/`, `tools/`, `examples/` | loops run over all ships instead of five; scripted player opens covers, reads bounce words, leaves live seams for the breaker | |

## Using mirrors on another ship
The rule and its display are in `src/mirrors.rs`. Sliding covers are switched in `src/systems.rs`. A ship adds only parts:
```rust
let m = b.part("Sun mirror", Style::Mirror, Bay::Vault, Mat::Glass, pale, vec![Prim::new(Form::Box, half)], pos, rot);
b.polish(m, 0.0, 0.0);              // +y face of its first piece is polished. Flat, or radii along z and x in metres
b.role(lens, Role::Lens);           // bare glass: no bounce, but it cracks if cut
let h = b.hinge("shell", pin, axis, 40.0, 3.0, None, Some(motor)); // held open by power; None for one moved by hand
b.carry(h, &[rib, mirror]);         // what turns with it
b.hinges[h].foul = Some((mast, 0.5)); // what it runs into half way round, cracking its glass
b.parts[c].role = Role::Cover; b.parts[c].slide = v(1.5, 0.0, 0.0); // a sliding cover; or carry it on a hinge
```
- Keep clips flush and at least 0.3 m in from the edge of the glass, or they can be shot from the side without meeting the polish.
- Angle the first mirror a player meets so that it cannot send a shot straight back. To send a cut from `eye` to `target`, face the glass half way between the two: `((eye - m).norm() + (target - m).norm()).norm()`.
- `framed` in `src/ships/careful.rs` builds a small mirror on a stand. It is private to this ship; copy it.
- Add the part names to `web/src/parts.js`. The preview, words, red crosses, waiting trigger and mishaps come by themselves.
- Curved polish is drawn flat: the curve is in how it bounces and reflects, not in the shape.

## Review log
### 1 of 7, paper: idea
The first draft was a row of flat slats under a melt pipe. Reviewer verdict: not good enough, 3 fatal, 8 serious, 3 minor. All of these changed the design:
- *Hazard could be switched off with two keys, then nothing.* Slats and their park switch are gone. Covers and mirrors go to different bays, so stripping bares the polish; the hazard comes back in the furnace and the hold.
- *Breaker first was simply better.* Now power decides where the shell stands, there are two circuits, and the order is the puzzle.
- *Shots would not land where claimed.* True of the second draft too, when it was tested: the shallow shell sent 99 shots in 100 into space. The shell is now deeper, and the numbers are in the ray table below.
- *A blade half on polish gave no warning; one mark cannot describe a split shot.* Preview now runs for any part of the blade and marks where the bounced stretch lands. What is split and what is scored is written down.
- *Bounce on purpose never worth it.* Given a target in seconds, to be measured.
- *Covers fight the hazard.* The state at the start is written down, with a reason.
- *Lesson could be skipped or bite.* Angled so it cannot come straight back; the one-time message fires at the first polish met anywhere.
- *Flat mirrors on a pipe do not melt metal; ore not named; nothing pushes it.* Curved mirrors on one focus, copper, sums shown, a ram.
- *Looked like Paper Heron; "spotless" had no plan.* New finish, wear turned down.
- *Polishing room was built for the hazard.* Replaced with a hold for cased spares.
- *Words, blurb, warning, air, loaded beams, what it teaches: missing.* Added.

Not taken: *"No bounce is ever required" makes it decoration.* Kept on purpose. A forced bounce could leave a player stuck. The answer is making it quicker, not compulsory.

### 2 of 7, paper: engineering
Reviewer verdict: not good enough to build from, 3 fatal, 8 serious, 3 minor.
- *Both breakers in one dive beat the intended order.* The sight mast now stands in the shell's way, folding into it cracks three mirrors, and that cannot be undone. The prompt says so first.
- *A stray bounce could not spoil anything once the cable was dead.* New half of the rule: cut glass cracks. Bare lenses stand where bounces go.
- *Open covers passed through the petals when it folded.* Shell covers are gone. The folded shell is the cover.
- *Clips could be shot from the side, missing the polish.* True. From there the blade is in line with the glass edge, which now cracks. To be measured in review 3.
- *Lesson had no place and could not be seen from the start.* The start is now off the bow, with the lesson nearest.
- *Inspection mirrors were a promise.* Named, with their targets, and tied to a test.
- *Two breakers could not be told apart.* Named on the part, in the prompt and in the message.
- *Did not melt copper as drawn.* Sums redone for dish-ground mirrors and a smaller mouth, and the simplification is stated.
- *The boiler was in the shade with no heat, and the ship could only thrust at the sun.* Heat store and pipe.
- *Rooms were lists.* Sizes, places, hatches and a way out of the machine room added. Spares are smaller panels that fit.
- *Silhouette weak below the fan, claim untrue.* Bow house and mast added, claim corrected.
- *Cover numbers, bay list.* Fixed.

Not taken: *the whole shell can be cut off at the post and towed clear.* Left in as a choice. Cutting the live feed to do it folds the shell first.


### 3 of 7, first build ready to cut
Reviewer verdict: not good enough, 0 fatal, 4 serious, 5 minor. The reviewer ran 4,533 shots, moving players and 12 random shifts on a copy.
- *A shock hid behind "Cracks Shell mirror"* in 36 of 141 live cuts near glass. The costliest harm now speaks, with a test.
- *Five petals could be cut free with the power on for nothing, which skipped the order.* The hinge collars now carry the live feed. Unclipping the glass first is still allowed, and the page now says so instead of claiming there is one order.
- *The bonus for losing nothing was paid with every pane broken.* Cracks now count as lost value.
- *A moving player was hurt by shots the last picture had not warned about*, 10 to 15 percent of harmful shots. Preview every step, and the cutter waits until a warning has been up for a quarter of a second.
- *The red line pointed at the wrong place.* Each line carries its own colour and each pane its own cross.
- *Some polish let the cut through to a seam behind it*, up to 9 percent of square shots. Fixed.
- *Eight panes in a row counted as one mishap.* One each now.
- *Cutting live shell power did not mention the mast.* It does, and a test cuts every live seam on the ship and compares the words with what cracks.
- *Open hatch covers passed through the ram and the tower.* They slide sideways now, with a test.
- *"Stops against you softly" was untrue.* Corrected here.

The reviewer could not get a player stuck, wedged or hurt by a folding petal, nor find a clip without a harmless place to shoot it from.

After these changes the scripted player finished the ship on all eight seeds: 604, 659, 672, 720, 867, 933, 980 and 1,480 seconds, 97 to 99 percent. The slowest is the script getting wedged against big loose pieces, which it does not plan around.

### 4 of 7, whole shift
Reviewer verdict: not good enough, 1 fatal, 5 serious, 6 minor. The reviewer played 28 scripted shifts in five styles.
- *Fatal: on drifting glass the warning was missing before every one of 16 cracks.* The page asked again after things had moved. The words, lines and crosses are now worked out once and kept, and the cutter waits on exactly what is shown. A test fires at 40 drifting panes and checks that each crack was announced first.
- *Folding the shell on to the mast cost 8 points and saved 115 seconds.* It is now a mishap of its own, 20 percent of safety, on top of the three mirrors. Measured again on the same four seeds: 839 to 869 against 943 to 980 for the careful way.
- *The mirror order paid for broken mirrors.* Only whole ones count, and the order says so.
- *The inspection mirrors saved nothing, because the shields had to come off the furnace anyway.* The shields now stand on the tower.
- *Mirrors were worth less than a locker.* Finished glass is now worth 1.8 to 3 times as much, out of the same total.
- *Every pane cost the same.* A lens costs 3 percent of safety, a mirror 6.
- *The copper order was a gift.* Replaced with the four spare mirrors, uncracked, which sends the player into the hold.
- *The scripted player ignored warnings while firing.* It now holds fire while one is up.
- *`docs/DESIGN.md` had no row for this ship.* Added.

Not taken, with reasons:
- *Money may buy nothing by now, and the ship is smaller than the one before it.* Both true. New ships go at the end of the list on every branch; where this one belongs is the owner's choice. It is a medium ship and would sit well before Winter Assembly.
- *Big mixed lumps come away and drift.* True of every ship whose hull is cut in the middle first. The pilot now survives it. Cutting from the ends in avoids it.
- *Polish is on the blade in 9 to 17 percent of shots.* Accepted. The rest of the shift is the hull, as on every ship.

Eight scripted shifts after these changes: 752, 755, 803, 830, 836, 884, 965 and 1,081 seconds, all 100 percent with no glass cracked. Par 25:05. One seed ended with 4 percent suit left after flying into a live arc four times.

Found on the way, not fixed here: a tether between a heavy and a light loose piece pulls the two ends with different force, so the pair can drive itself round the yard. It is in the shared rules (`physics` in `src/sim.rs`) and touches every ship.

### 5 of 7, pictures and sound
Reviewer verdict: not good enough, 1 fatal, 8 serious, 6 minor, from 50 pictures beside the older ships.
- *Fatal: the mirrors did not look like mirrors.* Blank indoors, blobs outdoors. The five largest in view now carry a true picture of the ship and the yard, curved glass included. The rest fall back to the old rough reflection. The player's own body and the cutter's glow are not in the picture.
- *Both breakers were blank yellow boxes with their faces against the battery.* They face the aisle and say FURNACE and SHELL.
- *"Comes back at you" was drawn as if it were safe.* A red cross marks the glass it would leave from.
- *The spotless ship was spotted and its clamps rusty.* Dirt and wear are scaled down on this ship only.
- *VENNIMORE OPTICAL hid behind the water tanks.* Moved forward of the ship's name.
- *The numbers on the mirror backs hid behind the ribs.* They stand clear.
- *COPPER ORE, HOT WORK, KEEP LAGGED and WATER were never drawn.* They are.
- *The foredeck was plain.* The ore bin is open and heaped, the heat shields are ribbed and strapped, the helm house has brass beading.
- *The shell folded almost in silence.* A crack as the holds let go, a groan and a reel for the travel, a clank at the stop. Nobody has listened to it.
- Minor: broken glass now breaks the picture into leaning shards; harm is drawn in short dots as well as red; only the middle safe line is drawn whole; the machine room has water mains and steam gauges; the cutter ticks while it waits instead of buzzing.
- *Rusty bars beside the mirror clips looked stuck on.* They are the clips' own halves; they are clean now and stand in the mirror's picture.

Eight scripted shifts after the new pipes: 759, 774, 791, 792, 807, 962, 994 and 1,163 seconds, all 100 percent. Par was 25:20 then; review 7 set it to 23:00.

### 6 of 7, damage elsewhere
Reviewer verdict: not good enough to merge, 0 fatal, 2 serious, 5 minor. No damage found to the five older ships or to old saves: seeded play matched the old build step for step on four ships, the scripted player gave the same results on all five, and 60,003 random saves loaded the same.
- *Eight rules of the hazard could be broken with every test still green.* Four new tests and two prompts read off the screen. Each of the eight was broken again on a copy and now turns a test red; the rows are in `docs/PROGRESS.md`.
- *The mirror pictures could vanish and no test would notice.* The browser test now checks that five mirrors carry a picture with real detail.
- *The pictures were dear on Low.* Halved to one every second frame. Not measured on integrated graphics, which stays open.
- *Budget figures were too low.* Over 260 views the most was 54 draws and 2.27 M triangles. Corrected, and the presets test now runs on this ship too.
- *Public text said five ships.* It says six.
- *An old build that saves drops the new ship's record.* Said plainly in `docs/DESIGN.md`. Fixing it would mean changing the old build.
- *Each change of picture quality leaked one framebuffer.* Older than this ship, one line, fixed.
- *The committed `dist/` does not hold this ship.* On purpose. **Whoever merges must run `npm run build`.**

### 7 of 7, a cold look as a first-time player and as the owner
Reviewer verdict: not good enough yet, 0 fatal, 3 serious, 7 minor.
- *The dashed line often pointed somewhere the cut did not land (about half of 562 places tried).* True, and the worst fault left in the hazard. The line followed the middle of the bounced part of the blade while the words named a seam that another part of it hit. Line and words now come from the same ray, and a landing of a single ray gets a dot. A new test checks 300 random places.
- *The words hid what a direct cut would do.* `Bounces off into space` could show with the crosshair on a clamp that the shot then cut. The seam met head on is named first now. Same test.
- *A spotless house with rust everywhere, and brass like mustard paint.* Rust and grime are nearly gone on this ship only; rails, water, steam and heat pipes are bare brass.
- *Both breakers just said "the breaker".* Warnings name the right one, and the corner line says which circuits are live. Ships with one breaker read as before.
- *A cut that ran out of reach said "off into space".* It says out of reach.
- *Words cut through by stiffeners, clamps over the lenses.* Bulkhead names are on enamel plates here; the clamps moved off the glass. The spare cover says SPARE.
- *Two part lines were colour, not fact; the public ship table left this ship out; the prompt said "it".* Fixed.
- *Cutting the mast loose and leaving it there is enough.* Kept: it is how every loose piece behaves, and cutting it loose is the work the order asks for. The text used to promise more; it does not now.
- *Side on, the hull is a long flat slab.* Kept: the mirrors are the shape of this ship, and they fan across it.
- *One scripted shift in eight stopped with two crated mirrors left.* The two crates had drifted face to face, so neither last clip could be seen. The bot gave up there; a player could have pulled them apart. With the bays reeling in the last pieces and coming to rest, that shift now ends with everything sold.

The scripted player now also heeds the live power warning any player sees. Eight shifts: 690, 712, 838, 845, 983, 1,021, 1,137 and 1,214 seconds, all 100 percent, no shocks. Par 23:00. The two slowest would miss the scripted player's own bar for a quick shift (200 of 250 for speed) if run by hand with those seeds; the ship is finished all the same.

## Not checked
- No person has played a shift. Nobody has listened to the sounds.
- Real frame rate, on any graphics card. The mirrors cost most, for what the ship is, on Low.
- Firefox and Safari.
- Two loose pieces of very different weight on one tether can circle each other. It happens on every ship and is older than this one; not fixed here.

## Pictures
In `docs/shots/ships/careful-noon/`, taken before the ship joined the others: two outside, two inside, the dashed line off the lesson mirror, and the menu.
