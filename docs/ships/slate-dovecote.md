# Slate Dovecote

Ship index 5. A prison transport, long empty. Built for the yard as one more ship after Winter Assembly.

## In one paragraph
Four cells, two high and two long, and one tall store stand against one side of a tall gallery, facing the Press. Shut doors split the gallery into three landings, each its own sealed room. The door circuit runs through all three and is **fed from both ends**: opening the first breaker changes nothing. The second is past five live coils, in the open on the last landing. The landings fire one after another. Each door has a steel screen in front of it, the surest cover from the coils (a few low corners are out of reach too). It says `STAND HERE` on that side and `COIL SIDE` on the other. The way in is: wait behind the screen. The window of the shut door flashes when the coils behind it fire, and its prompt says whether they are firing, charging or quiet. Open, go. On the last landing, leave cover to pull the breaker.

## Corporation: Ostrand Custody
A contractor paid by the head. It shows only in how the ship is built:
- Slate grey outside, off-white block letters, pale green paint inside.
- Everything is numbered: `CELL 1` to `CELL 4`, `STORE`, `LANDING 1` to `LANDING 3`, `SUPPLY 1`, `SUPPLY 2`. Each landing has its number painted 1.2 m high on both end walls.
- Nothing has a loose edge: bunks are bare welded steel, the cell light is in a cage, windows sit behind bars, doors slide.
- No doorway lines up with the next one: low, low, high, low, high.
- Cells are separate boxes. No two share a wall.
- One valve on the outside, beside the loading door. All others are inside.

## Menu text and pay
| | |
|---|---|
| Kind | Prison transport |
| Blurb | Four cells and a store, run by a contractor paid by the head. |
| Warning | Two breakers feed the door coils. Open both, let the coils drain, and vent rooms at the blue wheels. |
| Worth | 10,500. Toughness 2.7 |
| Work orders | Five door coils, 900. Three property lockers, 600. Lose nothing, 900 |
| Opens at | 700 on Winter Assembly |

## Shape
Bow at -z, sizes in metres. Everything is off-centre on purpose: the head and gallery run on x 0, the cells stand to port, facing the Press, the engine sits at x -1.5 behind the weight. The ship file is laid out with the cells at +x and mirrored at the end.

| Section | z | Size | Outside |
|---|---|---|---|
| Guard post | -12.0 to -7.0 | 5.2 wide, 4.6 tall, low | Blunt eight-sided head on the middle line, set low. Barred windows, loading door in the bow |
| Neck | -7.0 to -4.0 | 3.2 wide, 3.2 tall | Bare square tube, four loaded braces |
| Gallery | -4.0 to 6.5 | 3.2 wide, 6.2 tall | Tall blank starboard wall with ribs and block letters |
| Cells | three bays of 3.5 | Each 3.0 deep, 2.8 long, 2.8 tall. Gaps 0.7 fore and aft, 0.4 between tiers | Four numbered boxes and a tall store 6.0 high, x -1.6 to -4.6 |
| Plant room | 6.5 to 9.4 | 6.8 by 7.0, down to 3.4 square | Four-sided wedge that spreads the push of the engine |
| Engine | 9.5 to 13.6 | 1.3 radius | One fat engine, one bell |

**One bay, drawn to scale (metres from the bay wall).** Bay wall 0 to 0.07. Dropper cable 0.2. Cell box 0.3 to 3.1. Doorway 0.42 to 1.58. Door slab shut 0.34 to 1.66, open 1.60 to 2.92. Cell valve 2.5, above the open slab. Next bay's door slab 3.31 to 3.42. Doorways are 1.16 by 1.9, centred on y +1.5 and -1.5. Coils lie along the wall over each doorway. A grating runs between the tiers at y 0 and leaves 1.75 m clear beside it.

**Load path.** Engine, stern plate, wedge, plant wall, gallery tube, front wall, neck, guard post. One keel runs under the whole length at y -3.3, from the guard post wall to the plant wall, in three lengths. The four cells bolt to the gallery wall and to one rail between the tiers, held by three cross bearers. The store hangs on four clamps on the gallery wall. **The yard holds the middle keel length.**

**What comes loose at each cut**
| Cut | Loose |
|---|---|
| Two wall clamps and one rail clamp | One whole cell, Press only if emptied |
| Four wall clamps | The store |
| Rail bearers | The rail |
| Neck skins, braces, front keel joint | The guard post. Strip battery, breaker, desk and valve first, they are Workshop goods |
| Plant wall clamps, rear keel joint | Wedge and engine |

**Silhouette.** Low head on the middle line, bare neck, tall slab with a rack of boxes on one side only, wedge, single bell. The other ships are all the same on both sides.

### The rooms
| Room | Air | Walls | Fixed in it |
|---|---|---|---|
| Guard post | 101 kPa | Grey-green steel, warm light | Desk and seat, crew bunk, battery bank, breaker `SUPPLY 1` |
| Neck | 0 kPa | Bare steel, cold light | Head-count recorder. The first landing's valve |
| Landings 1 to 3 | 101 kPa each | Pale green steel, cold light | Grating and two coils (the last landing: no grating, one coil, and breaker 2), cable, cell valves, steel screen and the valve for the next room. Walls are green, buff and grey in turn |
| Cell 1, fore low | 101 kPa | Pale steel | Steel bunk, steel toilet and basin |
| Cell 2, fore high | 101 kPa | Pale steel | Steel bunk, steel toilet and basin |
| Cell 3, middle low | 101 kPa | White | Sick couch and scanner, Workshop. Medicine case, Vault |
| Cell 4, middle high | **0 kPa**, no valve | Padded | Holding chair |
| Store, aft, both tiers | 101 kPa | Pale steel | Three ration crates and three property lockers, Vault |
| Plant room | 101 kPa | Dark insulation, red light | Standby bank (its breaker is through the wall, on landing 3), gyro, air scrubber, water tank |

## Hazards, all existing ones
**Power.** Battery and breaker at each end. One cable, five door coils, one over each cell door. A coil drives its door; the door still slides by hand with E. A live coil strikes within about 3.3 m for 1.4 s in every 5 s, after a 1.2 s warning. The three landings take turns, the far one first. Steel wall, skin or a shut door stops the strike. A grating does not. Drain is 14 s at upgrade level 0 and 5 s at level 4, after the **last** supply is off.

**Air.** Eleven rooms, nine full. A room that bursts costs safety, and dropping the whole ship with every room full costs all nine. A shut door is the only thing between a full landing and an empty one.

**How they affect each other**
1. The landings are never all quiet for more than 0.3 s, so nobody crosses all three without watching the beat. One landing at a time costs no damage at any upgrade level (measured: 14 s from the neck to the plant door).
2. Opening a door on a full room pushes you back up to 1.7 m, out from behind the screen, and slows the crossing by half. A straight dash at level 0 through full rooms always costs 6 to 25 of the suit. Through vented rooms it costs 4 to 22. From level 2 a well timed dash can get through unhurt.
3. The valve for the next room is behind the screen, so venting ahead is safe but slow.
4. A cell opened into an empty landing fills it again. A cut then bursts the panel and costs safety above 25 kPa.
5. A clamp leaks only the room it holds shut. Freeing an empty cell leaves the landing behind it full.
6. With everything dead and every door open to space, the whole ship empties by itself. That is the reward for doing the electrics first.

## Order of work
1. Vent the guard post from outside, or take the rush at the loading door. Open breaker 1. The display says one supply is still on.
2. Through the neck. For each landing: valve, wait for the beat, door, across to the next screen. On the last one, come out from the screen in the quiet and open breaker 2.
3. Wait for the drain. Open cell doors on the way back.
4. Clear the cells and the store. Strip coils, doors, valves and cable (Workshop).
5. Take the empty boxes whole: three clamps each, four for the store, then one tow straight across to the Press.
6. Guard post, plant room and engine, then gallery and rail. Keel last.

## Size, measured
| | Tin Orchard | Quiet Thunder | Slate Dovecote |
|---|---|---|---|
| Length | 36.6 m | 24.0 m | 26.1 m |
| Mass | 12.6 t | 19.1 t | 23.6 t |
| Parts | 125 | 131 | 152 |
| Seams | 224 | 207 | 254 |
| Worth per minute of par | 457 | 692 | 483 |

Length sits between the two. Parts, seams and mass are a little above both: eleven rooms need walls. Par is 1,305 s: the fastest of eight scripted shifts took 653 s.

## Names searched
Web search, 27 December 2026. Not a legal check.

| Searched | Found |
|---|---|
| "Iron Dovecote", "Slate Dovecote", "Grey Dovecote" with game, ship, Steam, tabletop, novel | No match. Dovecote Chess, a room called Dovecote in Blue Prince, a pigeon board game (Columba), garden dovecotes |
| Prison ships in games and tabletop games, with "Dovecote" | No match. Space Prison, Void Bastards, a live game set on a ship called Dove |
| "Ostrand Custody", "Harl & Dunmore", "Corrow Custody", "Corrow Custodial" | No match for a company. "Corrow" dropped: too close in sound to a real prison contractor |

Chosen: ship **Slate Dovecote**, corporation **Ostrand Custody**.

## Shared lines touched
| File | Change |
|---|---|
| `src/ships/mod.rs` | Module line, `PAR`, `SHIPS`, `JOBS`, `build` |
| `src/sim.rs` | Sixth place in saves and scores, fifth entry in `OPENS`, limits read from `SHIPS` |
| `src/lib.rs` | The menu camera starts on the cell side. The sixth ship has its own save key, `lw-six`. `lw-save` and `lw-ext` keep their form |
| `src/systems.rs`, `src/render.rs` | A strike needs a clear line to the player. Coils may fire in turn (all others keep one beat). A room bursts once however many plates leave, each room counts, and the message names the full side of the wall. A clamp leaks the room its two parts share. A suit lost to coils says so, and the slip is "Struck by a coil". Breaker and "safe to cut" messages tell the truth |
| `web/src` | Accent, lining, stencils, part lines, "breakers on" in the display. Models of the cells, bunk, screen and counter. Coil light stays in its own room. Coils that take turns have their own pitch and sound duller through steel. Bolts stop at the walls of the room. A shut door's window flashes with the coils behind it, on ships whose coils take turns. A loose piece names the part that still ties it to another bay. Menu rows a little closer together |
| `tools/scenes.js` | `T.pos` read the turn of a part instead of its place |
| `tests`, `tools`, `examples` | Loops run over every ship |
| `README.md`, `docs/DESIGN.md`, `docs/PROGRESS.md` | A row or line for the sixth ship |

## Review log
### Review 1, paper: idea, job, corporation, hazards
| Fault | What was done |
|---|---|
| The outside route skipped the live gallery at no cost | Fixed. All valves but one are inside, and the plant room is full, not empty |
| With two supplies the breaker message is false | Fixed. The message and the display count the supplies |
| Coils strike through walls | Fixed. A strike now needs a clear line. This is a shared rule: Quiet Thunder and Winter Assembly only get fairer |
| Coils guard doors nobody needs | Fixed. Cell valves and goods are behind them |
| "A door throws you" has few teeth | Claim cut to what the code does. Numbers given |
| The gallery run is trivial at level 4 | Baffle walls added, so it is a weave. Cover in cells. Level 4 numbers written down. To be timed when it flies |
| Six identical cells | Fixed. Six different jobs, one already empty |
| Cells pay least and are never entered | Fixed. Vault and Workshop goods in three of them |
| Thin freshness | Two supplies on one live run is now the centre of the ship |
| Missing pay, orders, shared lines; story in the text | Added. Backstory cut |
| "Dovecote" is close to a pun | Rejected. It is the plain word for a tower of small cells, and it fits Heron and Orchard |

"Corrow Custody" was also dropped for sounding like a real prison contractor.

### Review 2, paper: engineering, silhouette, rooms, order of work
| Fault | What was done |
|---|---|
| Open doors empty the gallery, so no valve matters | Fixed. The gallery is three sealed landings with shut doors. Claims rewritten from the flow code |
| The live gallery is one free dash | Fixed. A shut door in each bay wall, high then low |
| Cell doors do not fit the bays | Fixed. One bay drawn to scale, narrower doorways |
| Silhouette is Tin Orchard again | Fixed. Cells two high on one side only, head low and to port, wedge at the tail |
| Load path broken at neck and rails | Fixed. Keel runs guard post to plant wall. Rail on bearers and the plant wall |
| Order of work fails in code; anchor not named | Fixed. Anchor is the middle keel length. Table of what comes loose |
| The builder cannot make side doors or doorways in side walls | True. The ship file makes its own. Rejected in part: `LOADED` needs no change, "Truss brace" is already in it |
| Scripted player's 0.5 m grid misses the doorways | Fixed. Every doorway centre is on the grid |
| Rooms have no identity | Fixed. Table of walls, light and fixtures |
| Size, pay and par disagree | Kept 8,600: the parts are plain steel. Par will be measured, not guessed. Aim is 150 parts or fewer |
| Tests ask for upgrade level 5 on ship 6 | Fixed in the shared tests |

### Review 3, first playable: clear, fair, cheats, stuck
Reviewer's numbers came from key-driven runs at upgrade levels 0, 2 and 4.

| Fault | What was done |
|---|---|
| A freed cell charged burst damage once per plate, up to 200 | Fixed in the rules, with a test. One room, one burst |
| The rail clamp gave no pressure warning | Fixed. It is a sealed seam like the others |
| One dash clears the gallery in 4 s, unhurt at level 4 | Fixed. The landings strike in turn |
| No cover in a landing | Fixed. A steel screen at each way out, with a test |
| Venting ahead is pointless | Fixed by the two changes above. Numbers under "How they affect each other" |
| "Safe to cut" shown with the line live | Fixed in the rules, with a test |
| Fails its own test, par is a guess | Fixed. All eight seeds finish at 100%. Fastest 690 s, so par is 1,380 s |
| The plant room can be reached from outside | Kept. It is the slow, safe way: about 100 s against 14 s, and other ships leak the same way. A charge for it would be a new rule |
| Bunk cells come off from outside without going in | Kept for the same reason. It pays the plain steel only |

Also found: the middle keel hung on four outside seams, so the scripted player could drop the whole ship at 29%. It now has six and spans two joints.

### Review 4, whole shift: flow, dull parts, value, par
| Fault | What was done |
|---|---|
| Worst paid big job per minute | Fixed. Worth 10,500, fewer parts, shorter par: 565 a minute, between Winter Assembly (485) and Quiet Thunder (692) |
| Bigger than Quiet Thunder, not between | Partly fixed. 165 parts to 150, 273 seams to 251. Real numbers above. Cutting further would cost a landing or the plant room |
| Hazards end after two minutes | Kept. Making safe first is the job, and Quiet Thunder works the same way. Sprung neck braces and full cells still punish a careless strip. A third supply would only be switched off with the other two |
| A whole cell is slower than five plates | Fixed. The ship is mirrored, so the cells face the Press. Measured tow times now match within a few seconds, for 3 cuts instead of 9 |
| Plain walls pay more than goods | Fixed. Goods, coils and instruments up, plate down. Vault share 12% to 18% |
| Orders are nearly free | Fixed. Lockers stand in three rooms. A coil pays 93, was 22. "Lose nothing" is the same on every ship |
| Par is stale | Fixed, 1,115 s |
| Guard post locker takes 400 s to tow out | Fixed. Locker and neck bench removed |
| Dropping the ship with every room full costs one mishap and throws it 56 m | Fixed in the rules, with a test. Each room counts, and a room that leaves whole gives no push |
| Same box six times | Fixed. Two cells became one tall store on its own clamps, and the last landing is an open shaft |

Not taken: "skipping the vents still finishes". A first cut leaks the room before the plate is free. That is the same on every ship.

### Review 5, pictures and sound
| Fault | What was done |
|---|---|
| The coil warning follows the wrong landing | Fixed in the rules, with a test. It follows the coils with a clear line to the player |
| Coil light passes through steel, inside and out | Fixed. Light and flash stay in the coil's own room |
| Sound does not say which landing fires | Fixed. Each landing has its own pitch, and steel in the way makes it quieter. **Nobody has listened to it: checked in code only** |
| The menu title covers the sixth name at UI size Big | Fixed. Looked at in all four sizes, 1280 by 720, and Big at 1024 by 600 and 1920 by 1080 |
| The screen does not read as cover | Fixed. White plate, hazard border, `STAND HERE` and `COIL SIDE`. It still casts no shadow from the coils: the renderer has no such light |
| Nothing inside is numbered | Fixed. Doors and landing walls |
| Straps and clamps cut the lettering | Fixed on the screens and number walls. `MIND THE SILL` is still partly under a clamp, as on the older ships |
| Starboard side is a blank slab | Fixed. Name across all three panels, cover plates, pipe runs |
| Cells are one room with different furniture | Fixed. Quilted holding cell, bare steel bunks, caged lights, wall rings |
| Dark neck, blank recorder | Fixed. Brighter lamp, `HEAD COUNT` and four counter wheels |
| "The cell 2" | Fixed |

The reviewer also found the picture tool reading the wrong numbers for part positions. Fixed.

### Review 6, damage elsewhere
| Fault | What was done |
|---|---|
| Going back to the older game wiped this ship's record | Fixed. It has its own key, `lw-six`, which older builds never touch. `lw-ext` keeps its old length |
| Three doors on older ships changed their lettering | Fixed. Door labels are used on this ship only |
| README, DESIGN and PROGRESS described five ships | Fixed |
| Eight broken rules passed every test | Fixed. Each now has a check. All eight were broken again in a copy, one at a time, and a test failed every time |
| The cutting test could lose a whole ship and pass | Fixed. It needs seven tries per ship |
| The sound check used an old input | Fixed. It runs the coils charging and firing. It does not measure the pitch of each landing |
| No page test for the new display | Fixed. `ship5` opens a breaker and reads the count, and checks every coil has a light box |
| `examples/bench.rs` timed Mudlark six times | Fixed. It did so before this branch too |
| "Vent every cell" when one is empty, "three clamps" when the store has four | Fixed |
| Low preset passes 1.2 M triangles close to the ship | **Not fixed.** Winter Assembly is heavier from the same place (1.84 M against 1.48 M) and was so before. Noted in PROGRESS and DESIGN as a menu budget |
| "Wait bench" had a line but no part | Removed |
| A save with a full Winter Assembly but no score does not open this ship | Kept. Ships open by score |

Found clean: the five older ships' parts, seams, rooms, values, pars and orders are identical to before. Old saves load the same.

Moving one thruster in Review 5 changed the scripted shifts, so par was set again from eight new ones: 592 to 999 s, all at 100%.

### Review 7, cold look
The reviewer played the opening by hand and died on the first landing after 65 seconds.

| Fault | What was done |
|---|---|
| The lost shift blames an open breaker, not the coils | Fixed. "The coils struck you too often. Keep steel between you and them until they stop." |
| The next landing's beat cannot be seen through its shut door | Fixed. The window flashes, and the prompt says "coils firing", "coils charging" or "coils quiet" |
| Lightning is drawn through steel | Fixed. The light was held in its room in Review 5, the bolts were not. Now they are |
| Freeing an empty cell drains the landing behind it | Fixed in the shared rule. The scripted shifts of the older ships take the same time to the second |
| One landing three times, and too many valves | **Partly.** The last landing now has its own problem: the breaker is out in the open. Each landing has its own wall colour. The nine valves stay: every cell being its own sealed room is the brief. This is still the ship's weakest point |
| Nothing says how to vent | Fixed. The outside valve is beside the loading door, facing the start. The menu names the blue wheels |
| A freed cell does not say what still ties it | Fixed. It names the part and its bay |
| The coils could be skipped through the plant room, two cuts | Fixed. Breaker 2 moved to landing 3. No spot behind the screen can see it. Opening the landing itself from outside still leads past a live coil |
| Belongings locked in with the prisoner, no toilet, the store called a cell | Fixed. All lockers in the store. Steel toilet and basin in cells 1 and 2. Store plates have their own name |
| The hole left by a cell looks like an indoor wall | Fixed. Red primer, rubber seal, bolt line |
| "Open the breaker" when one is already open, lettering upside down, stray mark in the numbers | Fixed |
| `MIND THE SILL` cut by clamps | Removed from cell doors. Still cut on some landing walls, as on older ships |
| Notes wrong about the head and the cover, no pictures | Fixed |

## Not tested
- No person has played it. A scripted player finishes it on eight seeds, and a reviewer flew the opening by hand.
- Nobody has listened to the sound.
- Real frame rate, Firefox and Edge.

Pictures: [`docs/shots/ships/slate-dovecote`](../shots/ships/slate-dovecote)
