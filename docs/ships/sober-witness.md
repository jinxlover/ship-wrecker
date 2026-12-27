# Sober Witness

Hull inspector, small. File `src/ships/witness.rs`. Branch `claude/bold-gauss-7p0sjq`, from `claude/beautiful-rubin-hh42kg`. Status and the review log are at the end.

**One line:** an upright lead drum of a cabin with a 12 m boom wrapped round its waist, both arms drooping like an umbrella. It looks inside hull plates with gamma rays. The source that makes them is stuck in front of the cabin window, and the lead you are here to scrap is what keeps you alive.

## The job
Rust, cracks and missing weld metal hide inside a hull skin. You can only reach one side of it: the other side is full of cargo. So the inspector flies low over the hull and shines gamma rays into the plate. Some bounce back. Flat **scatter trays** beside the source record what comes back, and a hollow spot shows as a hole in the picture. The insurer pays only for plates it has a picture of.

| It has to | So it has |
|---|---|
| Cover a wide strip from one side | A boom 12 m across with four trays, faces down |
| Follow the curve of a hull | Both arms droop 28 degrees, so every tray faces the spot being lit |
| Take the next strip without turning the ship | The boom turns on a **slew ring** round the cabin's waist |
| Not spin when the boom turns | A **counter wheel** on the roof turns the other way |
| Look down at the spot | An upright drum of a cabin with windows round the front |
| Shine at that spot | The **shoe**, a lead cup open downwards, in front of the cabin |
| Shut the source in lead between passes | A **source flask** at the end of the right arm, as far from the crew as the boom goes. A crank in the cabin winds the source along a **source tube** on the front of the boom |
| Balance the flask | A **boom weight** on the left arm |
| Keep one person safe | Lead slabs on the front of the cabin only |
| Keep pictures from fogging | A dark plate store behind the cabin |
| Hold still over a hull, with no flame near it | Everything runs on cold nitrogen: four small jets, one drive nozzle, two big bottles, all empty now. It works round one port and is carried between ports |

**What is wrong with it.** Each tray has a stay to hold it steady. The front right stay broke off its post and flew in at the open end of the **gate guard**, a steel hood over the tube gate. Its spring fork clipped over the gate while the source was on its way home. The source is trapped 0.7 m out of the shoe. On its way it knocked a tube bracket off the front right arm, and that **bent bracket** pinches the tube further out. The tube is held shut in two places, not crushed: clear both and it runs again. The guard is open only through a slot facing the cabin window, so the crew could reach the gate. All of it can be seen: a loose tray, a stay lying the wrong way, a yellow bracket askew on the tube, an open, empty flask.

## Shape
From in front, a pillbox under which two arms droop to either side: a limpet or an open umbrella. From above, a wide open frame with a drum through the middle and a short square tail. Every other ship is a hull along its length. This one is wider than it is long and its cabin stands upright. The arms droop well below the hull, so it does not read as wings. The boom stopped 12 degrees round, so it is not square to anything.

## Attesby Surety, the corporation
An insurer. It inspects before it pays, and it files everything. Only in:
- **Paint:** chalk white, one oxblood band, thin black ruled lines. Kept clean. The dirt is at the engine.
- **Dates:** panels carry a stamped double ring with a date and PASSED. Bottles read DRAINED with a date.
- **Seals:** lead and wire seals on lockers, valves and film boxes.
- **Numbers:** degree marks round the slew ring, slabs numbered 1 OF 3.
- Lettering: ATTESBY SURETY, SOBER WITNESS, AS-114, STAND BEHIND LEAD.

## Size and layout
Bow is -z, up is +y, metres. Mudlark is 11.7 long, 8.6 wide. This is about 11 long, 12 wide and 6 high. The code is the last word on numbers.

| Piece | Where |
|---|---|
| Cabin drum | Axis upright through the middle, 8 sides, 1.9 from axis to flat, y -1.5 to 1.6. Two rows of skins on a sill ring at y 0.1 |
| Windows | Upper row: front and the two beside it. Glass is not counted as cover |
| Lead slabs | Outside the lower front and the two beside it, y -0.85 to 0.1 |
| Stern post | Takes the place of the lower rear skin: a block from the floor to the sill ring. The spine butts against it |
| Spine beam | From the stern post to the drive, under the store. The yard holds the ship by it |
| Slew ring | y -1.4 to -1.0, 2.1 to 2.35 from the axis: 4 cm clear of the drum's corners. Two halves |
| Boom | Two trusses, 2.75 m either side of the axis, on four feet from the ring. Arms droop from x 2 to x 5.9, y -1.2 to -3.2 |
| Source tube | On brackets above the front truss, y -0.7, 3.2 from the axis |
| **Source** | 3.2 m in front of the axis, y -0.7, turned with the boom |
| Fallen stay | Fork over the tube, its two clamps standing up at y -0.2 |
| Plate store | 3.2 wide, 2.0 high, 2.75 long, bottom at y -0.05. Everything on the boom except the fallen stay turns below it |
| Cold gas drive | Behind the store, tilted to push through the centre of mass |

**The sight line.** The source is 3.2 out and 0.7 down, the slab tops at 0.1. From an eye 0.8 in front of the axis, everything below y 0.98 is dark and the clamps show above y 0.48. That is half a metre of good height. Nearer the glass it narrows. A test flies this.

**Roof plan.** Hatch behind the axis, 1.16 square clear. Counter wheel in front of it, 0.8 radius. Blue valve on the left edge.

**How it is built.** The builder lofts along z. The drum is lofted along z and then stood up; the boom is built square and then turned 12 degrees. Both turns live in the ship's own file. The cabin's air box is drawn inside the drum, so nobody outside counts as inside.

## Rooms
| Room | At the start | Lining | What is in it |
|---|---|---|---|
| Cabin | 101 kPa | Lead sheet in pressed squares, painted pale green | Desk under the front window with the **source crank**, seat, picture reader, bunk, water drum |
| Plate store | Empty of air | Black felt on battens, one red lamp | Film boxes in racks both sides, date press, dose locker |

Ways in: a hatch in the cabin roof; an inner door from the cabin to the store.

## The two hazards
**Radiation: the lead agent's rule, used as it is** (paper on branch `claude/modest-mayer-a1j0zp`). Dose per second is strength over distance squared, times what gets through what is in between. Lead lets through 1%, machinery 30%, plate 70%. At the limit the shift is lost. Seconds to the limit: 1.1 x distance squared in the open, so 4 at 2 m, 28 at 5 m, 216 at 14 m; every twentieth of the limit costs 5 safety; behind lead, 100 times longer.

**Air (original).** The cabin is full. Its blue valve is on the left rear of the roof. Reached from behind it is dark; reached from in front or from the side it costs about 1% of the limit a second.

### How they work on each other
1. **The best cover is a full room.** The guard hides the stay's clamps. The place that sees them well is the front window, over the sill, and there the slabs hide the source. But the window has to come out first, and it is a pressure window.
2. **Air shuts the way in.** The roof hatch opens inwards, so a full cabin holds it shut. The crank is inside. The cabin has to be vented before the source can go home.
3. **Get it wrong:** free that window while the cabin is full and it bursts. It costs suit and safety. It does not pull anyone at the source; review 3 measured that and the claim was dropped.
4. **The crank is behind the lead.** It has no motor: you stay and turn it for about 17 seconds. Near the end the source passes the film store.

### What the player decides
| Way | Costs |
|---|---|
| Stay, from cover: vent, in by the roof hatch, window out and pushed away, a level shot over the sill | Next to no dose |
| Stay, from far outside: a small gap in the guard shows a clamp from about 14 m | About 2% of the limit for a five second shot, and a hard shot. It saves the window, nothing else |
| Stay, from close outside: cut the guard off first | A lot of dose |
| Bent bracket: it is out on the arm with no cover, so back off, or put the drum between | Distance is the answer here |
| Strip the slabs first | The cabin and the store are lit. The film fogs in seconds, where with the slabs on it keeps for many minutes |
| Stop the crank with the source out on the arm | The film in the front rack is lost. Wound straight home, the worst box keeps about a third |
| The red plug | It covers a real hole. Cut it off with the source home and the back of the flask gives 40% of the limit a second at 1.5 m |
| The three tray stays | They are pulled tight and spring when cut. Stand to one side |

One level shot frees both clamps. A blade held upright, or a shot from the wrong side, runs on through the source tube or the crank. The marks on the seams show that before the shot. If the source can no longer be wound home, the game says so at that moment, and what to do instead.

**The lead is worth money, and it is your cover.** Take the middle slab before the source is home and the cabin is lit, crank and all. The right one matters while the source winds past it. The left one covers nothing once the source is stuck where it is, so a player who works that out can take it early.

### How the player sees it
- The lead agent's signs: streaks in lit air, hollow rings where cutting a shield would let light in, one line of text with the dose and the time to the limit, clicks.
- **Browned paint and glass.** Gamma rays turn glass and paint brown. What faced the tube for years is brown and crazed; what stood behind something is clean, with a sharp edge. The pattern on the front of the drum points at the tube.
- The menu warning: "The source is stuck in front of the cabin. Keep lead between you and it. The cabin still holds air."
- The shift starts off the stern quarter, in the drum's shadow.

## Order of work
1. Vent from the roof valve. In by the roof hatch.
2. Free the front window. Shoot the stay off the gate over the sill: two clamps. Then the bent bracket on the right arm, from far off.
3. Haul both off the tube. The stay can be hooked from the dark of the cabin; then go out by the roof hatch and fire the other end from behind the drum.
4. Crank the source home. The flask closes round it.
5. Now it is cold. Flask to the Vault, trays, tube, boom from the ends in.
6. Glass, slabs, slew ring, cabin fittings, film boxes.
7. Skins, store, drive, wheel. Spine last.

### Can it lock?
| If the player first | Then |
|---|---|
| Cuts the tube, flask or boom away with the source out | The source is stranded in the piece that holds it. The lead's rule: it can go to the Vault for no pay and a safety cost |
| Takes the crank | The same |
| Takes the slabs | The cabin is no longer cover. Distance and time still work |
| Bursts the cabin | Nothing is blocked. It costs suit and safety |
| Opens the store door before venting | The air spreads into the store and leaves by the same valve with the door open |

## Pay
Worth 6,500. Work orders: deliver the source flask with the source in it; deliver the film boxes (4); lose nothing at 75%. Vault: flask, lead glass, film boxes, dose locker. Workshop: drive, trays, slew ring, wheel, crank, jets, bottles. Press: boom, lead, skins, frames.

## Where it comes from
- Looking inside a skin from one side: [NASA, backscatter X-ray of the Shuttle tank foam](https://ntrs.nasa.gov/citations/20060047572). Detectors sit round the source. Real sets use an X-ray tube; this one uses a sealed source because hull plate is thicker than foam. That step is ours, not NASA's.
- Pot, tube, crank and a source that will not come home: [IAEA, industrial radiography](https://www.iaea.org/sites/default/files/22/06/industrial-radiography.pdf).
- Lead for cobalt-60: half is stopped by 12 mm, [OSHA](https://www.osha.gov/ionizing-radiation/introduction/shielding-layer-examples).
- Gamma rays turn lead glass amber-brown: [ORAU museum](https://orau.org/health-physics-museum/collection/lichtenberg/glass/leaded.html).

These were read as search extracts, not in full.

## Name search
Done 2026-12-27 by web search. No name is claimed to be free.

| Searched | Found |
|---|---|
| "Sober Witness" with game, ship, Steam, tabletop, starship | No exact match |
| "Attesby Surety", "Attesby Mutual"; "Attesby" with game, Steam, tabletop, character, insurer, company | No insurer or game by that name in the results |
| "Honest Shadow" | Dropped. The radiation lead's branch had already taken it |
| "Sealwright", "Quillhaven" for the insurer | Sealwright is close to Sealright, a real packaging company. Both dropped |

## Shared lines touched
| File | What |
|---|---|
| `src/ships/mod.rs` | Module, par, list entry, work orders, build line: one each, at the end |
| `src/sim.rs` | Sizes follow the ship list. One more opening score: 700 on Honest Shadow |
| `src/lib.rs` | Four save numbers for each later ship, written only once such a ship is open or scored |
| `src/rays.rs` | The tube path, stops and words are a table entry per ship. A line when the source is stranded, only for ships that ask for it. No number of the rule changed |
| `src/systems.rs` | A hatch marked as opening inwards is held shut by air. Only this ship marks one |
| `web/src/main.js`, `models.js`, `parts.js` | Accent colour, one import and two hooks, part lines, small stencils |
| `tools/`, `tests/`, `examples/` | Loops follow the ship list. The jam helper looks before it cuts on this ship |

## Lead's rule
Taken from `claude/modest-mayer-a1j0zp`: 7425843 (rule), 4d9ec31 (meter, streaks, clicks), then 67c2151 (dose costs safety by the twentieth, what is cut free must be hauled off the tube, a closed flask does not leak, leaving the source out costs 60, slower winding), 6feea3e (light you can see, its own dose warning and quieter clicks at a trace), d2812d3 (menu at Big, an open flask left aboard costs 20, more tests). Used as it is. Its words say "flask" and "film", so this ship's parts do too.

## Par
Double the fastest of eight scripted shifts: 228 s, so 455 s. The eight took 228 to 326 s, scored 917 to 995, and all pass the same bar as the other ships. No person has been timed.

## Review log
### Review 1: the idea
Reviewed as "Honest Shadow", a C-shaped arm with film on the far side. The fixes below led to a crushed tube in front of the cabin. The radiation lead turned out to have the same name, the same caliper shape and the same crushed tube, pushed first. So the ship was redrawn: new name, one-sided inspection, upright drum, boom round it.

| Fault | What was done |
|---|---|
| Source "stuck" but then wound in with no fault to fix | Fixed. A fallen tray pinches the tube. Clear it, then wind |
| Source already in its pot | Fixed. Pot, tube and shoe are three places |
| Cutting the pot off first skips everything | Fixed. The pot is empty; cutting it strands the source, which the lead's rule prices |
| "The air guards the winder" was false: a door dumps a room for free | Fixed. Claim dropped. Air now guards the best firing position |
| A burst across a beam was weak | Fixed. No beam. The leak pulls at the source, which `air_flow` already does |
| Nothing can lock, unproven | Table. To be proved by test |
| Ordinary after the wind-in | Partly. The source should be out for about 40% of a good shift. To be measured |
| Taught nothing new | Fixed. Position and cover are the lesson; there are four ways to buy it |
| Slab carried as a shield was assumed | Dropped as a plan. It works if the rule allows it, but nothing depends on it |
| Cobalt does not make X-rays | Fixed. Gamma rays |
| Arm angles disagreed | Gone with the arm |
| No sign of danger | Fixed. Motes, browned paint, start in the shadow |
| Thin name search | Fixed |

### Review 2: engineering
| Fault | What was done |
|---|---|
| The clamps could not be seen from shadow | Fixed with the reviewer's numbers: tube further out, clamps raised. A test checks it |
| The fallen tray could not reach the tube, and a crushed tube stays crushed | Fixed. A short stay on a pin, and the tube is held shut |
| No room for the slew ring; slot too tight | Fixed. Trusses moved out to 2.75. The slot is 1 m, and not offered as a way in: it is 1 m from the source |
| The boom would hit the engine and store | Fixed. Arms droop below them. A test turns the boom all the way round, and lets the gate guard touch the ship within 50 degrees of straight back, where the source never points. Nothing in the game turns the boom, so no player can meet it |
| No load path | Fixed. Stern post from floor to sill ring to spine |
| Yard clamp touches the floor, not the held beam | Left. Every ship has it: the clamps are drawn where they first touch the hull |
| Store door did not fit | Fixed. Opening moved off centre, store widened to 3.2, joint closed with a collar |
| Builder cannot loft upright; air box too big | Fixed. Own helpers, smaller box |
| Lead glass is not cover in the lead's rule | Fixed. No claim rests on glass |
| Roof too crowded | Fixed. Roof plan |
| Thrust missed the centre of mass | Boom weight on the left arm, drive tilted. A test measures it |
| No propellant, no power | Fixed. Cold nitrogen for everything, a flat power cell in the store |
| Reads as a stubby aeroplane | Changed: drooping arms, shorter tail, open frame. To be judged on pictures |

### Review 3: first playable
| Fault | What was done |
|---|---|
| Cheated: 48 dark places outside see the clamps, home at 21 s | Fixed. The guard narrows to a slot facing the window. A test looks from 183,489 places outside and finds no dark one. 267 lit ones remain, 0.29% of the limit a second or more: a long shot that skips the window only |
| Air and radiation hardly met: the hatch dumped the air for free | Fixed. Air holds the hatch shut, so the valve comes first. The claim that a burst drags you to the source was false and is gone |
| Both clamps cut, still "Stuck", because of a pin nobody could see | Fixed. The pin is gone. Each jam has its own message saying where it is |
| Nothing said when the source can no longer go home | Fixed. Said once, at that moment, with what to do. A test cuts four different parts |
| Source home after 13 to 19% of the shift; the target was 40% | Partly. A second jam was added, but the scripted player still has it home at about 33 s of 236 to 367 s, so 9 to 14%. 40% was a guess on paper and is dropped. Review 4 judges the rest of the shift |
| Film never in danger | Fixed by the slab route: 36 s with the slabs off, 3,578 s with them on. A test holds both. Keep the lead on and the job is easy, which is the point of the lead |
| "Safe to be near" while the closed flask gives 0.9% a second at 1 m | Texts changed. The leak itself is the lead's rule |
| Hatch prompt from inside shows no pressure | Fixed on this ship by the held hatch |
| Air valve half exposed | Moved back 0.5 m; 23% of the places it can be used from are dark, the rest about 1% a second. Kept: coming at it from behind is the skill |
| Par timed on the wrong route | Measured again. The scripted player had also been planning routes through the cabin wall and losing 40 s against it; fixed for this ship only |

### Review 4: the whole shift
The first run of this review was stopped after three minutes, because the lead had just changed the rule it was judging.

| Fault | What was done |
|---|---|
| The flask's hole did not exist, yet it was warned about and fined | Fixed. The back is open under the plug: 0.008% a second with the plug on, 40% behind it with the plug off |
| Nothing can hurt you after the source is home | Fixed in part. Three tray stays are under load and the flask must be handled plug on. Most of the shift is still cutting and hauling, as on Paper Heron |
| Too many small bits | 109 parts to 100. Posts went into the stays, boom feet, cradle and gas line became one piece each, one tube bracket went |
| The fallen stay rattled about in its guard | Fixed. One wall flares out and the stay goes to the Press. 12 of 12 hooks clear the tube in 11 s and reach the bay in 19 s |
| A flawless wind home was scolded about the film | Fixed. Said only if the source stops out there, or the film is nearly gone |
| A box with a third of its film left pays in full | Left. That is the lead's rule, the same on both ships |
| The lead was not worth taking early | A slab is now worth six times as much |
| Part lines that promised cover from glass and thin sheet | Fixed |
| Work orders ask for nothing extra | Left. They match the five older ships |
| The bent bracket was hard to hook | Bigger. Half a degree of wobble misses 8% of the time, was 16% |
| Par is tight | Left. It follows the owner's rule |

### Review 5: pictures and sound
About 40 pictures of this ship beside 14 of older ones. Verdict: did not match the best ship. Eleven of the twelve faults were real in full.

| Fault | What was done |
|---|---|
| The fallen stay could not be understood by looking | The window clamp moved off the sight line, stays are white with red bands, a broken end sticks out of the guard, and a lamp under the lid lights the gate |
| The crank was hidden and did not turn | A flat winding cabinet with the whole dial in view, the clamp below it, an arrow for the way home, and a crank that turns with the source |
| Lead slabs flickered at the straps | The lead is set back from the strap faces |
| Browned glass did not show | The glass shader now uses it: amber at the windows that faced the tube. Browned paint is stronger |
| Lettering upside down, cut or covered | The name, owner and number are read level, above the ring. Jets moved off the name. Door, sill, felt walls and film boxes have their own lettering, clear of ribs and windows |
| The menu picture hid the ship | It starts from the front |
| Neither clean nor dirty on purpose | Paint and clamps are half as worn forward of the drive. The grey blotches fade out on clean paint. Some rust stays: it is a wreck |
| The film store was the weaker room | Quilted felt on both ends, smaller latches, and a hand press that dates every film in place of the drying cabinet |
| The seat looked dropped on the floor | Pedestal, two rails, belt |
| The bent bracket did not look bent | A squeezed clamp and a folded, torn foot in white and red |
| Dark red arms sank into black | The boom is white, the tray frames red |
| Borrowed sounds | New: hand crank, cable snag, hand hatch, and a cabin with nothing running. Synthesised by `tools/audio`, nobody has listened to them yet |

Shared lines touched here: one event each in `src/rays.rs` and `src/systems.rs`, the crank's turn in `src/render.rs`, the menu's first angle in `src/lib.rs`, two in `web/src/shaders.js`, two each in `web/src/main.js` and `web/src/audio.js`, four sounds in `tools/audio`. Honest Shadow is touched too: winding by hand there now plays the latch, crank and snag instead of the breaker, motor and refusal sounds. Its motor sounds as before. Triangles in view at 1280 by 720: 0.8 to 1.7 million, 39 draws.

### Review 6, damage elsewhere
The lead's d2812d3 (its own review 6) was merged first. The reviewer broke the code on purpose 28 ways and compared ships one to six with the lead's build: same shifts, shot for shot, and the same pictures.

| Fault | What was done |
|---|---|
| With the menu at Big, this ship could not be clicked | The lead's smaller name band was enough for six rows, not seven: 32% of the last name could be clicked. The rows shrink a little more at Big (one number in `web/style.css`). Every name is now at least 89% clear |
| Deleting the puzzle left every test green | A test now needs both jams gone before the source comes home. Writing it showed that **the bent bracket had never jammed anything**: it was marked 3.9 m along the tube and lies at 4.7. Fixed. The scripted player always cleared both, so it hid this from every check so far |
| One damaged number in a save moved every number after it | It counts as 0 and keeps its place |
| Pay, sounds, hatch, warnings, saves: breaks that no test noticed | Nine new tests. Thirteen breaks made again, all thirteen turn a test red |
| A jam under the motor on Honest Shadow played the hand crank's sound | Back to the old one |
| The boom test left out a collision without saying so | Said above |
| The scripted shift had no opening score for the last ship | Uses 700, like the one before |
| Sound file count out of date | 358 in `CREDITS.md` and `docs/AUDIO.md` |

Rejected:
- "Going back to an older build erases the later ships' scores." True. It cannot be fixed in builds already out, and a second copy of the save would hand this ship the scores of whichever other ship once sat in seventh place. Going forward loses nothing.
- "README says five ships." Shared by every ship branch, so it should change once, when ships are chosen.
- The menu's first camera angle has no test. It is a view, checked by picture.

Triangles, menu view: Low 0.71M, Medium 1.02M, High 1.02M, Ultra 1.03M. Draws: 39 at most. Zip 17.3 MB.

### Review 7, a cold look
A reviewer who knew nothing about the ship played it from the labels alone, then judged it as the owner. Verdict: "No, not as it is: it works and looks decent, but it is a short repeat of Honest Shadow whose one danger is over in the first seventh of the shift."

| Fault | What was done |
|---|---|
| Nothing said what the job is | The menu says it: free the source, crank it home from inside, stay behind lead |
| The two jams were not labelled as jams | Both say "Jams the source tube". `ship6` checks the bracket's label |
| The film warning blamed the wrong thing | It says too little metal covers the film, unless the source really was left out on the arm. A test holds it |
| At the dose limit it said "Three quarters gone" | It no longer does. Shared line, so Honest Shadow gains too |
| The source looked harmless and the empty flask looked dangerous | The shoe beside the source has a yellow SOURCE sign. The film screen's sign lay flat inside the sheet and now faces out |
| "Out on the right arm" could be either of two | "Out on the arm by the red flask" |
| "Every slab is your cover" was false | True words: the middle slab covers the crank, the right one covers it during the wind. The left one is spare |
| A "loose tray" that does not exist | The stay struck the bracket as it flew off |
| Work orders copied from Honest Shadow, one of them untrue | Deliver all three lead slabs; lose no film and deliver all four boxes; lose nothing |
| A blank black block under the store door | Lined and trimmed like the rest of the cabin |

Real, and **not fixed**. The owner should weigh these before picking the ship:
- **It is close to Honest Shadow.** Same rule, and the same two steps: clear the tube, wind the source home. Its own ideas are the hatch held shut by air, one safe firing spot over the sill, a crank worked by hand behind lead, and lead that pays but should stay on. The rule belongs to the lead ship and was used as it is.
- **The danger is over early.** The source is home after 9 to 19% of a scripted shift. After that come sprung stays, the flask's plug and plain cutting.
- **Winding home is 17 seconds of waiting.**
- From the side and the stern it is a box, a drum and two bottles. The shape that nothing else has is the front.
- The clamps are big for a cabin this small. Every ship shares them.

Rejected:
- "The crank has stopped" repeats every 2 seconds. That is the lead's, on both ships, and it stops when you go back.
- `DESIGN.md` tables stop at ship five and `dist/` is old. Both on purpose on a ship branch.

These last changes have had no review of their own.

## Pictures
In `docs/shots/ships/sober-witness/`: menu, two outside, two inside, and the jam seen from the cabin window.

