# Folded Parish

A colony lander, still packed. Hazards: **charges still fitted** (new, rule by the lead agent) and **air** (Paper Heron's).
Branch `claude/happy-edison-9x2cs9`, from `claude/beautiful-rubin-hh42kg`. Status is at the bottom.

## The job
A settlement company sells plots on other worlds and delivers the town in one piece: three buildings stacked behind one heat shield. A carrier ship hauls it there in a cradle, empty. The settlers board for the last hour only. On the way down the stack comes apart, and each building opens its own parachutes, folds out its own legs and lands by itself.

This one is in the yard as built: legs folded, rooms full of air, every separation bolt loaded. The breaker takes it apart without letting it do what it was built to do.

**Menu text.** Kind: Colony lander. Blurb: "Falls to a new world as one ship and lands as three buildings." Warning: "Bolts and parachute shots are live, and four rooms hold air. Vent first, pull the leads off the shots, then fire from cover."

## What drives it, and why it looks like this
It falls. The only push it needs is a few minutes to leave orbit.

| Element | Why it is there | Leaves on the way down |
|---|---|---|
| Carry cradle: one long beam underneath, saddles up to each building | The stack is built to be squeezed by a landing, not hung by its side. The yard clamps hold this beam | Stays with the carrier |
| Drop frame at the stern: an open cage with four short engines and two tanks | Slows it out of orbit. Filled by the carrier just before the drop, so these tanks have never held anything. Marked EMPTY | First, waist D |
| Landing hall: a cone, half of it glass | Narrowest, so it fits the end of the shadow. Settlers ride down here | waist C |
| Homes: broad flat walls, tapering underneath | Flat walls take cots and lockers. Pipes and tanks fit the taper | waist B |
| Works: the widest drum, eight-sided, with a loading ramp for a wall | Carries the heavy things, so it sits next to the shield | waist A |
| Heat shield, 16.4 m across, at the bow | Everything behind it has to stay inside its shadow, which narrows. So the stack is stepped | with waist A |

Silhouette: a mushroom on its side. One huge dish edge on, twice as wide as anything behind it, then three buildings of three shapes, each about a metre smaller all round. Quiet Thunder's dish is a third of this size and its outline is the ring of coils. From the menu camera, astern and to the right, the back of the dish fills the picture behind the stack.

**The rooms lie on their backs.** Floors face the stern, because "down" is towards the shield. The player comes in through a roof hatch and looks down on the whole floor plan at once. Each room has one floor of tread plate and lights in the roof. Tall things reach up from the floor: cot towers, a water column, a lifting beam.

## Corporation: Kindacre
Shows only in paint, lettering and habits:
- **Gloss outside, galvanised underneath.** Salmon pink and cream gloss, petrol lettering. Frames, floors and brackets are bare zinc grey.
- **Cover panels.** The sides a buyer would photograph have a thin gloss panel bolted over the real wall. The breaker takes it off and finds a plain grey wall with a crude bracket grid. Nobody else builds like this, and it changes the order of cuts.
- **Name boards.** Each building has its plot number in large letters and a name plate by the hatch: PLOT 1 WORKS.
- **One cheap bracket** everywhere, one chair, one cot.
- Inside: gloss board to shoulder height, bare insulation above.

## Layout (metres, shield at -z, stack axis at x=0 y=0)
| z | What | Half width | Structure |
|---|---|---|---|
| -15.1 to -12.3 | Heat shield | 8.2 | Rounded cap, 18 tiles, rim in 6 lengths, 6 ribs, hub |
| -12.2 to -10.6 | Waist A | | 5 bolts |
| -10.6 to -6.2 | **Works** | 4.2 | Eight walls. One is the ramp. Floor and roof in two halves, so they fit a bay |
| -6.2 to -4.6 | Waist B | | 4 bolts, trunk, four stub feet |
| -4.6 to -0.4 | **Homes** | 3.3 | Eight walls: roof side, two broad sides, a tapered underside. Partition at y -1.05 |
| -0.4 to 1.2 | Waist C | | 4 bolts, trunk |
| 1.2 to 4.8 | **Landing hall** | 2.45 to 2.1 | Twelve-sided. Six panes, three walls, three legs folded over the other three |
| 4.8 to 6.4 | Waist D | | 3 bolts, hall roof hatch |
| 6.4 to 10.4 | Drop frame | 2.3 | Two rings and four struts, 3.8 m clear down the middle. It only rests on its two saddles: the bolts of waist D are all that hold it. The first firing box sits on the carry beam under it, in the open |
| 8 to 13 | Four engines and bells, two tanks | 3.8 | On the outside of the frame |
| -10.4 to 10.6, y -5.6 | Carry beam in three lengths | | The middle length is the anchor. It spans z -3.4 to 4.0. The yard clamps meet beam at z 0 and about 6, clear of the joints |

28 m long, 16.4 m across. Winter Assembly is 41 m by 7 m. Waists are 1.6 m, so there is room to float between two buildings. Trunks and hatches are 1.3 m square on the centre line, on the half-metre grid the scripted player flies on.

### Round the clock (0 is starboard, 90 is up, 270 is the carry beam)
| | At |
|---|---|
| Waist A, 5 bolts at radius 3.2 | 18, 90, 162, 234, 306 |
| Waist B, 4 bolts at 2.4. Stub feet at 3.1 | bolts 0, 90, 180, 270. Feet 45, 135, 225, 315 |
| Waist C, 4 bolts at 1.8 | 45, 135, 225, 315 |
| Waist D, 3 bolts at 1.87. Hatch slides up | 30, 150, 270 |
| Works walls | 0 ramp. 45, 135, 225, 315 legs. 90 cover with the name. 180 cover, valve. 270 saddles |
| Homes walls | 90 and 0 covers. 180 valve. Tapered sides bare |
| Hall walls | Legs 90, 210, 330. Glass 0, 30, 60, 120, 150, 180. Bare 240, 270, 300 |
| Parachute packs | One for each building, on the wall at the roof end: 90, about 315 and 300 |
| Engines, tanks | 45, 135, 225, 315. Tanks 0 and 180 |

### Openings
| Opening | Closed by | Between |
|---|---|---|
| Hall roof | Roof hatch, outside | hall and space |
| Hall floor | Hall floor hatch, inside. The trunk under it holds the bunk hall's air | hall and bunk hall |
| Homes floor | Homes floor hatch, inside. The trunk under it holds the works' air | bunk hall and works |
| Partition | Plant room door | bunk hall and plant room |
| Ramp | A wall like any other, unbolted | works and space |

Four rooms at 101 kPa. Hall, bunk hall and works have a blue valve outside. The plant room's valve is on the partition, inside the bunk hall.

### Rooms
| Room | What fills it |
|---|---|
| Landing hall | Two rows of seats round a drop desk, hand rails up the walls, six panes |
| Bunk hall | Cot towers three high, lockers, table, stove |
| Plant room | Water column, air plant, pump, low roof, pipes. The shot for the Homes' parachute |
| Works floor | Seed bank by the ramp, plough, fence rolls, tool bench, lifting beam across the roof. The shot for the Works' parachute |

### Parts
| | Parts |
|---|---|
| Shield | 32 |
| Waists: bolts, line, trunks, feet | about 34 |
| Works | about 42 |
| Homes | about 38 |
| Landing hall | about 36 |
| Drop frame | 17 |
| Cradle | 11 |
| **Total** | **about 210** (Winter Assembly 231) |

Triangles a frame at the start of the shift, average (most), from `tools/browser-test.mjs presets6`:

| Low | Medium | High | Ultra |
|---|---|---|---|
| 1.04 M (1.16) | 1.77 M (1.86) | 1.96 M (2.05) | 1.97 M (2.05) |

Medium has a limit of 1.8 M. Winter Assembly uses 1.42 M there, so this ship is the heavier one on Medium. 33 to 38 draws.

## The hazards
### Charges (Slate Cricket's rule)
The rule is the lead's: everything joined to the firing line goes when the box is fired. `E` on a charge takes its lead off or puts it back. Heat within 1.0 m is a warning, the next cut sets it off. What a bolt can see, it hits. Bolts are fired; shots are drawn and carried out.

What is different on this ship:
- **Sixteen release bolts do here what they were made for.** Fire them and the heat shield and the drop frame back away. The three buildings are no longer joined to each other, but they stay where they are on the cradle until their saddle clamps are cut.
- **The gaps aim them.** A bolt sits between two broad walls, so its pieces fly out in a flat ring through the waist. Close beside a wall is safe. In line with a waist is not, at any distance. That is the skill: read the gaps, not the distance.
- **Three boxes, three lines.** The box on the beam fires waists C and D: seven bolts and two shots. The box in the landing hall fires waist B: four bolts and the works shot. The third fires waist A, the five bolts of the heat shield, and it is on the works floor under the seed bank, so the prize has to go first. The beam box stands in the open and its bolts can see it. The hall box can only be reached by going in, and half that hall is glass, so standing in it is not cover by itself.
- **Firing does something.** The drop frame backs away with its engines and tanks, the whole heat shield backs away, and an empty trunk slides out.
- **Loaded legs.** Each folded leg on the works is held down against a spring. Cut free, it kicks out from the hull, and the crosshair warns of it.
- **Three parachute shots** are on those lines and must not be fired. One is outside on the hall, one in the plant room behind two doors, one in the works over the seed bank. They stay dangerous until they are out: walls, pipes and the prize are clamped within a metre of them.

### Why air and bolts matter to each other
Each building carries its own air load in its walls. The trunk is different: it is a sleeve that slides, so that the buildings can part. A sleeve cannot pull, so the air in it pushes the two buildings apart. At 1.7 square metres and 101 kPa that is 17 tonnes, and **the bolts in that waist are what holds it**.

| Fire waist B or C | |
|---|---|
| Trunk vented | The buildings stay in their saddles and the trunk slides free |
| Trunk full | The sleeve comes apart and the room in front of it bursts |

So a player who fires at once loses rooms. A player who vents first loses a few seconds. A player who takes the leads off B and C can fire D while the rooms are still venting.

### Limits I hold it to
- One mistake never ends a shift from full suit with no upgrades. Today's rules break that: freeing a full room with ten walls hits the player ten times. One burst has to be one hit. That is a fault in the shared code and is fixed there, with a test.
- Each building stands on two saddles four metres apart, so no single shot sets one adrift.
- Every bolt is reached from outside. Every seam is checked by test.
- The tanks are marked EMPTY, because they are.

### The prize
The **seed bank** in the works: a cold box the size of a car, the most valuable part, Vault. It stands against the top wall of the works on a hollow plinth, bolted to the floor and strapped to the wall. The third firing box is inside the plinth. The works shot hangs right over it, 0.8 m from the straps, so the shot has to be drawn before the straps are cut. If it goes off there the prize loses about a third of its value. Once the upper half of the roof is off it has to be eased down off its place and back over the sill by hand, and then a tether takes it. A tether alone can hold it against the edge of the roof for a minute.

## Order of work
1. From the start point: bolts, valves and the beam box are in view. Vent the hall, bunk hall and works on the way round.
2. In by the roof hatch, down through the hall and the bunk hall to the plant room: its valve and its shot lead. Down one more trunk for the works shot lead. The hall shot lead is outside.
3. Hall box: fire B. Beam box: fire C and D and get behind a wall. The drop frame backs off and the trunks slide free.
4. Hall shot: carry it off sideways and send it. Then the drop frame, the hall, the shield petals.
5. Each hidden shot once there is a clear run from it: draw it, carry it by hand into the open, then tether it. Leave the wall it hangs on until it is out.
6. Seed bank, once its shot is gone and the upper roof is off.
7. Third box: fire A from behind the works. The heat shield backs away in one piece and is cut down where it floats.
8. Walls, hub, cap, saddles, beam.

Nothing but the rules forces this order. A shot may be left to the end, but not the wall it hangs on.

## Safety practice behind it
General rules only: treat every charge as live until its circuit has been isolated and proved dead, stay out of the line it would move in, take it out before hot work near it. Air is as on Paper Heron.

## Pictures
`docs/shots/ships/folded-parish/`: menu, two outside, two inside, and a release bolt with its line in the gap between two buildings.

## Name search
Web search, December 2026. This records what was looked for, nothing more.
| Name | Searched with | Found |
|---|---|---|
| Folded Parish (ship) | game, ship, novel, Steam, tabletop RPG, board game, video game, spaceship | No page with that phrase. Nearest: *The Parish* (horror game on Steam and itch.io), *Parish the Thought*, *The Pale Parish* |
| Kindacre (company) | company, game | No page with that word |
| Not used: Unwalked Acre, Larkmeadow, Fairholding | | Nearest to the first: *The Little Acre* (Steam) |

## Shared lines touched
| File | Change |
|---|---|
| `src/ships/mod.rs` | Ship 7 in the lists. Role `Sleeve`, style `Parish` |
| `src/sim.rs`, `src/lib.rs` | Lists as long as the ship list. Three save numbers per later ship, in the lead's order |
| `src/systems.rs` | A room bursts once, and it is the fuller side that bursts. One call to `sleeves()` |
| `src/sleeve.rs` | New. A sleeve full of air opens when its last bolt goes. The hub that is too wide for a bay |
| `src/sim.rs`, `src/systems.rs` | One more role, `Wide`: a bay refuses a piece that is too wide. No other ship has it |
| `src/lib.rs`, `web/src/ui.js` | What a charge near the blade is called, what a cut takes off the line, air held by a last bolt. A warning now stays above the `E` prompt on every ship |
| `tests/common`, `structure`, `play`, `bench` | Loops cover every ship. The scripted player fires the line and draws shots |
| `web/src/models.js` | One import, one style, one lining, one line in `Wire` |
| `web/src/parts.js`, `main.js` | Part lines, stencils, accent colour |
| `tools/shot.mjs` | Opens every ship |
| `web/src/geo.js` | Texture on bevelled edges ran in stripes on every ship: one sign was wrong |
| `web/src/models.js` | `Tank` and hatch lettering for this ship. Words on a small hatch sit below its window on every ship |
| `web/src/shaders.js` | Paint with almost no wear is glossy and clean. Only this ship's cover panels use it |
| `web/src/audio.js`, `main.js`, `src/lib.rs` | A `slide` sound and `hums`, small motors heard through air |
| `tools/scenes.js` | `T.pos` gave a part's turn and not its place |
| `src/systems.rs`, `src/sim.rs` | A burst room hits the player once, from the first wall to leave within 7 m. It used to hit once for each wall, so a whole room leaving at once killed |
| `web/src/ui.js`, `main.js` | The ship list and the name band shrink together when they would overlap. The horn warning names the kind of shot |
| `tools/browser-test.mjs` | Every ship in the list can be clicked at every UI size |
| `src/systems.rs`, `src/sleeve.rs`, `src/lib.rs` | A door names the room beyond it, on every ship, also when the player is in a trunk between two rooms. A firing box with a pipe on it is worked from its case only |
| `web/src/ui.js` | The name of a charge shows with its prompt, and the count of charges on a line shows when the player looks at any part of a line |
| `web/src/models.js` | A hatch can carry a different word on each face. This ship is drawn less worn than the others |
| `tests/score.rs`, `systems.rs` | Saves of the later ships, a second shift, a room leaving whole |

## Lead's rule
Slate Cricket, branch `claude/friendly-thompson-c55xmb`, first taken at `df940ca`, then at `dc3c5cd` (models, sounds, words, scripted shift), then at `4f76bfe` (its review 3: one box per line, a cut line that can be joined, each charge counted), then at `7c0cf7c` (its review 4: the box says how many leads are off and how many charges a cut would strand, pieces are pushed apart when their bolts fire), before review 6, then at `9016506` (its review 5: a line cracks bolt by bolt, warm charges glow), before review 7, then at `a9c46c5` (its review 6: a fired bolt no longer sets off a seated bolt whose lead is off, the horn stops when nothing is left on the line), with review 7. All 27 December 2026. Rules in `src/charges.rs`, used as they are.

## Review log
### 1, paper: idea, job, corporation, hazards
| Fault | Answer |
|---|---|
| All danger could be over in minutes | Four circuits, each box deeper than the last. Hardest waist last, beside the prize |
| Three copies of one drum | Three shapes with three structures, ways in and leg types. Legs 12 to 7 long ones and four stubs, tiles 24 to 12, saddles 8 to 5 |
| Firing box inside a pressurised hall was the first step | First box is outside in the open. Written order matches the layout |
| Leaned on a rule nobody has written | Limits listed. Works with the smallest rule |
| Bolts do not carry the air load of a drum | Correct. Rewritten: only the sliding trunk loads the bolts, with the sum |
| No prize | Seed bank over waist A, out through the ramp |
| Dish is a cousin of Quiet Thunder's | Dish is now twice the width of the stack and the buildings differ in shape. To be proved in pictures at review 5 |
| Beam and panels outside the shadow; "months" of flight | Table says what leaves when. Cruise stage and sun panels are gone |
| Harmless lookalikes | Gas bottles, batteries and panels gone. Two tanks left, marked EMPTY |
| Openings undefined | Table of openings |
| Nobody could live aboard | They board for the last hour |
| Thin corporation, some of it story | Backstory and street signs gone. Cover panels, new palette |

Rejected: a shorter haul for the bolts. The Vault stands off the stern of every ship, and tethers do the hauling.

### 2, paper: engineering, silhouette, rooms, order of work
| Fault | Answer |
|---|---|
| A loose building with air in it hits the player once per wall, about 400 | True of the shared code. One burst becomes one hit, with a test. Two saddles for each building |
| Freed whole, a building escapes the air rule and mixes bays | Saddles make that slow and deliberate. Mixed pieces are already warned about and cost the player |
| Yard clamp meets a beam joint | Three lengths, joints at -3.4 and 4.0, anchor named |
| Waist D blocked by a parachute | Parachute moved. Hall, Homes and Works each have their own pack |
| Waists too thin, no angles | 1.6 m, and a table of angles |
| Hatches do not fit open | 1.3 m, on the centre line, checked against each wall |
| Rim and floors wider than a bay | Rim in 6, Works floor and roof in halves |
| Shield catches loose parts | Seed bank by the ramp, off the centre line. To be tested by tether alone at review 3 |
| One tube with a plate on the end | Half widths 4.2, 3.3, 2.45, three different outlines, 18-sided rim |
| Legs not laid out | Works 4, Homes 4 stubs, hall 3, each on its own wall |
| Rooms would look empty | Shorter rooms, tall things listed |
| Flat ending, no counts | Parts counted. The last shot and the prize sit in the last building |

Rejected: 24 rim edges. The rim is 18 edges of 2.9 m, and four more plates a quarter would only add dull cuts. Judge it in pictures at review 5.

### 3, first playable: clear, fair, no cheats, no dead ends
| Fault | Answer |
|---|---|
| Doing what the menu said, first thing, could end a fresh shift | Menu text names all three steps. The box says when rooms are still full. With shots on the line or air in a sleeve the horn text says "stop the horn", never "behind cover" |
| Cutting a beam clamp also cut the firing line in up to 12 of 16 views | The line moved to the other side of the beam and its plugs to 1.5 m from any clamp: 4 of 192 cuts now. The crosshair says how many charges a cut takes off the line, and a message follows if it happens |
| A cut line could not be put right | `E` on a cut end joins it again while both ends are in place. Built here first; the lead then built the same, so this ship now uses the lead's |
| Two of the three shots could be unplugged from outside | Their plugs are now inside the rooms. The line comes through the wall as a stub |
| Cutting outside clamps set off shots nobody could see | Shots, packs and the panel moved apart: no outside clamp is within 1.15 m of a hidden shot. The crosshair names it: "Parachute shot behind this" |
| 55 of 1500 places in reach of the box were already safe | The box moved onto the carry beam: 5 of 1500 |
| The whole shield sold in one piece, or jammed on the way | It is held to the cradle by a stay, and a bay turns the hub away until what hangs on it is off. Found while fixing it: a loose shield could be shoved into a bay mouth and block its own clamps, so the bay now pushes it back out |
| Three fired shots cost the same as one | It was in the lead's rule, so it was left alone here. The lead's own review 3 fixed it, and that fix is merged |
| Cutting the last bolt on a full sleeve gave no warning | The crosshair says so and gives the pressure |
| The `E` prompt hid the charge warning | Both show |
| Box and valves out of sight from the start | The start moved to the port quarter, below the beam. The box and three valves are in view |
| Prompts said "survey shot" | This ship's text says "parachute shot". The line about the firing line is corrected |

### 4, whole shift: flow, value, par
| Fault | Answer |
|---|---|
| Firing the line correctly freed nothing | The drop frame is now held by its bolts alone and backs away. An empty trunk slides free when its last bolt goes. Twenty-odd parts instead of none |
| The prize was the easiest money on the ship, paid at 59 s | It moved from beside the ramp to under the works shot, with two straps within a metre of it. In the scripted shifts it is now paid between 240 s and 930 s, and it lost a third of its value whenever its shot was knocked |
| All hazard was over after 50 s | Two boxes on two lines, one of them inside. Pipes, straps and walls clamped close to the shots. Scripted shifts draw the last shot between 360 s and 940 s |
| Only 10.5% of the value needed any charge dealt with | 22% now, with a test. Slate Cricket has 28% |
| Skipping the whole procedure was cheap | The lead's fix (each shot counts) is merged |
| A shot was worth less than a shield tile | 555 marks each, from 193 |
| Work orders filled themselves | "Deliver the parachute shots" replaces "Deliver the drop engines" |
| 18 identical tiles, 36 cuts | Half rejected. A petal of three tiles, rim and rib already comes away in one piece with four cuts, so it is six petals. A test now shows that. The tiles stay narrow because wide flat ones make the dish a nine-sided box |
| Gaps of 75 s and 93 s with no pay | They were the scripted player waiting for a clear line to carry a shot. Longest now 35 to 83 s in four shifts. Still longer than Winter Assembly's 27 s |
| A stripped building sold whole | Works and Homes are now too wide for a bay until they are opened up, like the shield. Tested |
| The landing hall had nothing to do | The second firing box is there |
| No strong finish | Rejected. The end is whatever the player leaves. With the prize and two shots moved late, the end is no longer only tiles |

Par was 1780 s after this review. It was measured again after the last one, below. The scripted player had to learn to carry a shot by hand into the open before tethering it, and to leave the wall a shot hangs on until last.

### 5, pictures and sound
| Fault | Answer |
|---|---|
| The shield cap looked like silver fur | It is now laid in rings of the same char blocks as the tiles. The silver itself is the game's own shine on whatever is aimed at, on every ship |
| The tanks never said EMPTY | The shared tank drawing was used instead of this ship's. Fixed |
| Hatches did not carry the building names | PLOT 1 WORKS, PLOT 2 HOMES, PLOT 3 HALL, clear of the window |
| Foot plates floated 4 to 5 cm off the legs | Lowered onto the shin, with an ankle drawn between |
| Leg struts joined nothing | Each now runs from wall to leg with a clamp at both ends |
| A sleeve sliding free was silent | It groans and pops. Tested |
| Black and white stripes on thick edges | A sign fault in the shared shape code, fixed for every ship |
| WATER struck through by the sight glass | On a cream band, turned away from the glass |
| Warning words covered by plugs, bands and straps | Moved or made smaller on both boxes, the shots and the legs |
| Clamps piled up in the landing hall | The six seat clamps are behind the seats |
| RAMP turned against the other words | Turned to match |
| Gloss over plain metal did not read | Panels are clean and shiny and show their brackets. One more panel on the port side of the homes. The belly stays plain: nobody photographs it |
| Roofs beside the lamps looked like black plastic | Lamps moved 0.35 m further off |
| All rooms sounded the same | A pump and a fan in the plant room and a cooler in the works, which die as the air goes. Checked running in the browser, not judged by ear |

## Status
- [x] Review 1, paper
- [x] Review 2, paper
- [x] Hull, rooms and look (first pass)
- [x] Lead's rule merged, then the lead's playable build `dc3c5cd` with its models, sounds and words
- [x] Review 3, first playable
- [x] Review 4, whole shift
- [x] Review 5, pictures and sound
- [x] Review 6, damage elsewhere
- [x] Review 7, cold look

### 6, damage elsewhere
| Fault | Answer |
|---|---|
| With seven ships, the last one in the list could not be clicked at the largest UI size | List and name band now shrink together until they clear each other. The browser test clicks every name at four sizes on three screens, and fails with the fix switched off |
| 1.83 M triangles on Medium, over the 1.8 M limit | 1.77 M. Bolts, saddle holes and hose ribs that are only seen close up moved to the close-up level, hidden undersides of the cover panels dropped |
| "A room bursts once" also let a player stand beside a bursting room unhurt, on ships 3 to 6 | A room now hurts once, whichever wall leaves beside the player. Tested against every wall of a room on three ships |
| Save code for the later ships could be broken with every test green | Each later ship is saved alone and together. A six-ship save opens the seventh by score and not otherwise |
| "Too wide" tested only as a sum | A whole building is pushed into a bay: nothing paid, the player told, the piece sent back out |
| New warnings, hums and the word "parachute shot" untested | Tested, the words through the same text the page reads |
| Burst flags could survive into the next shift | Tested over two shifts |
| Slate Cricket's horn warning lost the word "survey" | Each ship names its own kind of shot |
| The scripted player failed one seed of eight and took 20 minutes on another | It tried one hopeless tether for 181 s. It now gives up after 30 s and leaves a boxed-in shot alone for 90 s |
| Winter Assembly's par no longer matches the scripted player | Left alone. The shared player finds routes the old one missed: fastest is now 1007 s, so the rule would give 2015 s and the code says 2350 s. That par is not this ship's to change |
| No test fails if par is 9999 | Rejected. Par is a dial for the owner |
| README and the design document count five ships | This ship has its rows. The counts are left for the merge, when it is known which ships are in |
| A damaged save shifts the numbers after a blank | Rejected. The game did that before, and changing the reader risks good saves |

Eight scripted shifts after this review: 805 to 1365 s, 97 to 100% salvaged, all pass. Four of the eight set off one charge while carrying or towing a shot. Eleven deliberate breaks in the source each turn a test red.

### 7, cold look as a first-time player and as the owner
Verdict on what the reviewer was shown: not yet.
| Fault | Answer |
|---|---|
| From between two buildings, a hatch gave the name and pressure of the room just left, not the one behind it | Fault in the shared code. The door now names what is beyond it. Tested on both hatches from both sides with four different pressures |
| The new hazard was over in the first minute | The heat shield has its own box, under the seed bank. In the eight shifts the third firing comes between 630 s and 960 s in the four that were read. The legs on the works are held against springs, so they are a small hazard of their own |
| A ship built to split never visibly splits | Partly. The shield and the drop frame, the two biggest shapes, now back away when fired. The three buildings stay on the cradle. Letting them go would put three full-size buildings adrift between the player and the bays |
| A piece of firing line hung in the air beside its line | All of them start on their line now. Tested |
| The parachute shot was never named on screen | Its name shows with the prompt, and the can says PARACHUTE |
| The count of charges did not show when looking at a shot or a lead | It does |
| Red firing lines looked like pipes | Yellow with black bands |
| Too worn for a ship that was never used | Worn a little over half as much. The tie plates and clamps still show rust, as on every ship |
| Hatches did not say where they led | Each face names the room behind it, the same one the prompt names |
| Menu warning was a paragraph | Two short sentences |
| Words that did not match the ship: seats and cots, a stencil about lying on its back | Corrected |
| Not very large: 28 m against Winter Assembly's 41 m | Rejected. It is the widest ship at 16.4 m, has about as many parts, and more triangles. Longer would mean a fourth building that plays like the third |
| Par out of date | Measured again on the finished ship |

Found while fixing these:
- The seed bank could be blocked by the edge of the roof. A test now slides it along a way out and fails if anything is in it.
- The scripted player sold the third box with its floor before using it. A player can do that too: the crosshair says how many charges the cut would strand, and the bolts are then drawn or set off one at a time.

Eight scripted shifts on the finished ship: 754 to 1289 s, 96 to 100% salvaged, scores 807 to 990, all pass. **Par 1510 s**, twice the fastest. Four of the eight set off one charge by knocking it while moving a shot, which costs about 600 to 1000 marks of value.

## What has not been tested
- No person has played it. The shifts are scripted, and the scripted player flies better and thinks worse than a person.
- Nobody has listened to it. Sounds are checked to start and stop.
- Frame rate was measured on a software renderer only, so nothing is known about real graphics cards. Triangle counts are above.
