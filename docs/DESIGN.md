# Design decisions

Goal: the same game, rebuilt to look, sound and work like a real breaking yard. Gritty industrial realism. No story, no automation. The game is the job: learn each ship's systems, then do it faster and cleaner.

## Split of work
- **Rust/wasm** (`src`) owns every rule: shapes, ships, physics, cutting, air, fuel, power, ember, pay, saves, and the light volume. All of it runs in native tests.
- **JavaScript** (`web/src`) owns pictures, sound, input and menus. The renderer is plain WebGL2 with our own shaders, because every surface needs layered wear, cut faces and heat, and the whole ship draws in a few calls.
- `build.mjs` bundles with esbuild. Wasm and audio are packed into script files, so the game also runs from a double-clicked `index.html`, with no server.

## Ships
- A **part** is one or more convex pieces (box, four-sided plate with slanted sides, cone or cylinder, ball). The laser, collision and the visible model all use the same pieces, so they cannot disagree.
- Hulls are lofted: flat facets with thickness, welded to ring frames, standing on a keel. Rooms are the spaces between bulkheads.
- A **seam** is whatever holds two parts: see [How parts are held](#how-parts-are-held). When cut, each half stays on its own part.
- Aimed at bare plate, a shot of the **cutter** splits it exactly along the blade, at any angle. A piece can take four slanted cuts; after that it is cut straight, along its own axes. Plates beside it get a scorch line.
- The yard's beams are solid, as boxes that match what is drawn. Each bay is a solid ring round an open mouth, and everything about it (mouth, pull, distance from the ship) grows from one size number in `src/bays.rs`.
- Each ship has its own lining inside: foil, quilted cloth, white panels, or wood and cloth by room.
- Plates follow their own taper when split, and both halves keep the surface pattern of the original.

## How parts are held
This is a rule for every ship, helper and reviewer.

- **A seamless weld is the default.** Two parts look grown together: no bracket, bolt or plate. `src/weld.rs` finds the real line of contact from the shapes and lays the weld along it, so it is right on any ship without hand work. A ship may still give a joint by hand where the rule picks badly.
- **Clamps are for huge sections only**: an engine block on its mount, a mast on its foot, two long halves of a spine, a docked craft. Few, big, sized to the joint, and an event when one lets go. Never more than eight on a ship of today's size.
- **Other visible fixings only where the job needs them**: a collar on a pipe, a plug on a cable, a spring latch.
- **Finding a weld must be easy.** Within about 10 m it shows as a fine dashed line of light, and in the V view from anywhere. The seams of the part under the crosshair light up, and the words say how many are left. Dashes and place carry the meaning, not colour alone. What has been burned is a dark, hot scar.
- **The cutter closes on the seam** under or close to the crosshair: it swings, moves and narrows to lie on it, with a small tick. The shot burns that seam and nothing else, and wastes nothing. One shot takes up to 2.7 m of a long seam. The key that turns the blade is for cutting across plates.
- **Cutting into metal burns it.** One cut across a big plate costs 2% of it. Each further cut costs more, so scraps are worth far less. A shot into something that will not part burns 3 to 6%. The crosshair shows what a part has lost, and the pay slip has a line for it. No amount of bad cutting stops a shift from being finished.

A reviewer must fail a ship if small parts are held by clamps, if clamps repeat across the hull, if a clamp is out of scale with its joint, if a new player could not find a weld, or if a weld floats off the line where the parts meet. A reviewer must not ask for more clamps, bolts or brackets.

## Systems: one new one per ship for the first five
| Ship | New |
|---|---|
| Mudlark | Cutting, tethers, bays |
| Quick Linnet | No new system: fuel and loaded steel, locked together until the lines are purged |
| Paper Heron | Air: rooms, doors, vent valves, bursts |
| Tin Orchard | Fuel: tanks, valves, purge, line fires |
| Slow Burdock | Nothing new: sprung legs with a fuel tank inside them |
| Quiet Thunder | Power: breaker, live runs, coils |
| Lean Almanac | Radiation from several bare sources at once, beside power |
| Borrowed Shade | Cold liquid shut in pipes: valves, vents, sunlight |
| Patient Harrow | Magnets: pull, grip, slams, keepers |
| Slow Avalanche | Machines still running: stop each on its mark, pin it, then bleed its bottle |
| Careful Noon | Mirrors: polish bounces the cutter, bent glass comes off narrow end first, a shell that folds without power |
| Evening Ropewalk | Spin: brakes, disc heat, the shaking band, lock pins |
| Grave Courtesy | Charges: lead off, draw, carry slowly. Some sit on sprung steel |
| Unrung Bell | Molten metal: taps, moulds, setting |
| Winter Assembly | Ember: feed, coolant, latches, extraction |

- Air leaves through real holes: a cut seam leaks slowly, a missing panel empties a room at once. Doors equalise. The prompt on a door or valve gives the pressure on the other side.
- Fuel burns along the line at 1.6 m/s towards the tank. A closed valve ahead of the fire stops it. So does a cut that parts the line there, but cutting a full line lights it too, so the game only advises the valve. If the fire is under two seconds from a tank there is no time for that, and the game says to get clear instead. Full lines stay dangerous until purged. A line cut off from both the tanks and the purge port empties itself in about 10 seconds, with a hiss and gas at the line, and the game says when it is done.
- A freed loaded part leaves at 3 m/s at most, even when several are on one piece. When the blade is about to free one, the line under the crosshair says whether you stand in its path. On Quick Linnet a big loose piece stays under load; on the other ships it goes slack. Loose pieces of Quick Linnet slow down sooner, because its thin rods vanish against the dark.
- Power reaches whatever is connected to a source through closed breakers. A cut live end keeps arcing until the breaker opens.
- The ember starts to heat only when its own latches are cut, not when the hull around it comes away.
- Ember mistakes cost heat and some suit, not the shift.
- Molten metal leaves a vessel through the hole you cut, straight out from the wall, one tap at a time. In a mould it becomes a casting. Anywhere else it is lost, and it spoils what it hits. A vessel sets once its heater is off or it is loose, and thick metal sets last. Cut any seam of a vessel that is still full and it floods out at you. Rules in `src/melt.rs`.

## The working world
People live around many stars. Nothing carries a message faster than a ship, and old ships are worth more as metal than as ships, so yards like this one exist. None of this is told as a story. It shows in what each ship is built to do, in the labels on its parts and in how it can hurt you.

| Ship | Its job | What drives it | What it teaches | The trade it comes from |
|---|---|---|---|---|
| Mudlark | Pushes dead hulls into dock, lifts heavy parts | Short nozzles, high push. Crane held up by its own stays | Loaded steel springs when freed. Stand to one side | Riggers, demolition |
| Quick Linnet | Races round marker buoys | One engine behind a ball of fuel, steered by small jets on long arms | A valve you cannot see may still be open. Look at everything the blade crosses, not only what you aim at | Isolation work, race engineering |
| Paper Heron | Carries letters and data between stars | Long nozzles for speed. Wings brake in thin air to save fuel | Air pressure. Vent a room before cutting it | Confined-space work |
| Tin Orchard | Feeds dry stations with live trees | Slow engines on a fuel that holds its own oxygen | Isolate, purge, then hot work | Gas fitters, shipbreakers |
| Slow Burdock | Grips an asteroid and drills out a core | Engine, drill and leg rams on one fuel line | Fuel trapped between shut valves. Sprung legs around a tank | Mineral drilling |
| Quiet Thunder | Reads storms on gas giants for fuel skimmers | Superconducting coils bend charged dust away | Lock out the supply, then wait for stored charge to drain | Electricians |
| Lean Almanac | Drills cores out of dead moons and reads their age | Two ion engines, a gentle push for months, set wide of the stem | A source cannot be switched off. Time, distance, lead, and thinking about the way out before it moves | Isotope handling, health physics |
| Borrowed Shade | Carries liquid nitrogen to stations that need it for air | Four electric engines that blow out the gas that boils off | Give the liquid a way out before the sun reaches it | Cryogenic pipework, gas carriers |
| Patient Harrow | Sweeps loose steel out of shipping lanes | One argon engine and wide radiators. A long beam out front with magnets that never switch off | Loose steel flies to an open magnet. Close it with its keeper before you free steel nearby | Magnet handlers, lifting magnets |
| Slow Avalanche | Crushes ore on the way home | Throws the waste sand out behind it through three coil hoops | A stop is not a lock. Halt a machine on its mark, pin it, then let the pressure out | Machine lockout, mining plant |
| Careful Noon | Melts copper ore with sunlight for small camps | Steam from water boiled by its own mirrors | A cut can land somewhere other than where you point | Laser alignment |
| Evening Ropewalk | Lays the long ropes stations hang on | Thrusters on arms, clear of the rope. Two bobbin cages turn opposite ways | Brake in pulls the disc can take, pin, then cut the power | Wire-rope stranding, turbine crews |
| Grave Courtesy | Patrolled shipping lanes behind thick plate; sold with its guns gone | One engine behind each of two stacked hulls. Lose one and four bow jets hold it level | Draw the charge first, then free the steel it sits on | Ordnance clearance, demolition |
| Unrung Bell | Flew to ships with burnt-out engines and cast them new bells | Four slow argon engines. It stands on them like a tower | Drain the furnace before you take it apart | Foundry and furnace demolition |
| Winter Assembly | Carried passengers between stars for forty years | One reactor core, the ember, cooled by the spires | Shut the feed, run the coolant, move the core cold | Nuclear decommissioning |

### Real practice behind each hazard
- **Stored charge.** Lockout rules treat residual energy as live until it is released and checked. Opening the breaker stops the supply; the coils take 14 seconds to drain, and the display counts it down.
- **Loaded steel.** Crane legs, wing spars, truss braces, ring sections, hull stringers, pump covers and stays were fitted under tension. They carry a yellow and black band and spring outward when the last seam goes.
- **Fuel.** Real hot-work rules isolate, drain, purge with nitrogen, then cut. The fuel here is ready mixed with oxygen, which is why it can burn in a vacuum.
- **Pressure.** Vent through a valve. Cutting a full room throws the plate, the air and you.
- **Decay heat.** A real reactor still makes about 6% of its power at the moment it shuts down, so it needs cooling after it is off. The ember behaves the same way, faster.
- **Shut-in cold liquid.** A cold liquid between two shut valves has nowhere to go when it warms, so it bursts the pipe. Real lines get a relief for every section that can be shut in. The details and sources are in [ships/borrowed-shade.md](ships/borrowed-shade.md).
- **Machines on stored pressure.** A stop button does not hold a slide up. Real press and crusher work puts a block or pin in the machine first, then vents what drives it. Sources are in [ships/slow-avalanche.md](ships/slow-avalanche.md).
- **Stored motion.** Lockout rules treat a turning machine as live until it has stopped and is held. Magnet brakes fade with heat and hold nothing at rest, so turbine crews set a lock pin. Sources are in [ships/evening-ropewalk.md](ships/evening-ropewalk.md).
- **Molten metal.** Before a furnace is taken down, what is left inside is let out through a hole made for it while it is still liquid. Sources in [the ship's own notes](ships/unrung-bell.md).
- **Mirrors.** In laser work every mirror is a second place the beam can come out, so nobody fires until they know where it ends. Sources in [ships/careful-noon.md](ships/careful-noon.md).

Every part has one line saying what it does or is made of, in `web/src/parts.js`. It shows only in the V view, so the normal display stays clear.

Sources: [OSHA 1910.147, hazardous energy](https://www.osha.gov/laws-regs/regulations/standardnumber/1910/1910.147), [OSHA shipbreaking, hot work](https://www.osha.gov/etools/shipyard/shipbreaking/hot-work), [CSB hot work bulletin](https://www.csb.gov/assets/1/20/csb_hot_work_safety_bulletin_embargoed_until_10_a_m__3_4_10.pdf?13921), [HSE inerting](https://www.hse.gov.uk/Comah/sragtech/techmeasinerting.htm), [decay heat](https://en.wikipedia.org/wiki/Decay_heat).

## What the capital ships take from submarines
A submarine is the nearest real thing to a ship people live in for months with death on the other side of the wall. Boats of several countries and of a hundred years were read about; what follows is common to many of them, and no one boat is copied.

| What real boats do | Why | What it becomes here |
|---|---|---|
| A strong round hull on ring frames holds the air. A light outer hull of another shape stands round it | A circle bears pressure best. The outer one only has to be smooth | Every section is a round strong hull on frames, with thin casing plates on ribs outside it |
| The gap between them is open to the sea and full of tanks, air bottles and pipes | It costs nothing to flood | The gap is open to space, can be crawled, and is a second way round when a passage is shut |
| Few openings, all flush: rows of slots that let water in and out, hatches, tiles glued over all | Anything that sticks out makes noise | Slots, hatches, tile joints and marks lie flat on the plates. Nothing stands out unless it has work to do |
| Bulkheads with small round doors, a high sill and a wheel that throws bolts all round | One flooded length must not take the next | Ring bulkheads across the long passages. Their doors stand open |
| Pipes run overhead, painted by what is in them, with name and arrow | One must find the right valve in the dark | Six colours: water blue, air green, heat red, power bone, wash light blue, drain grey. They are the same in every passage |
| Bunks in threes, food hung in passages until it is eaten | There is never room | Nets of stores in the long passages, and the stokers sleep three high |
| Heavy machines stand on a raft on rubber feet | Quiet, and shocks do not reach them | Pumps, governors, winches and heat exchangers stand on rails with rubber feet |
| An escape trunk: a small lock between two hatches | The way out when all else fails, and the way in for divers | Still to come. The side locks are only shut doors so far |
| Breakers drain the systems, take the ends off, then cut the hull ring by ring | Thick steel comes off best in rings | Peel the casing, clear the gap, check the air behind a plate, then cut frame by frame |

Read for this: public articles on hull types, escape trunks and the dismantling of retired boats. The rest is general knowledge of such ships and has not been checked against one source each.

Done so far on the Vigil: the casing and the gap run from the bow to the engines, with lamps in the gap, and the chapel is the sail. One can crawl from the hole in the bow to the engine house without going through a room, and a test checks it. The long passages have rings, pipes and stores. Still to come: jammed round doors, a tight control room, and escape trunks that open.

## Names
Code, saves and tests use the yard's names in this file. Players see the names their operators gave them: the table is in [COMBINE.md](COMBINE.md) and the rules for naming in [WORLD.md](WORLD.md).

## No upgrades, no locks, no money
The owner, 27 December: "just remove upgrades for now, the goal is just in having fun taking apart the ships for now. The challenges are self imposed and the in world hazards."

- Every ship is open from the start. The menu's order runs from simple to hard and is only a suggestion.
- Everybody has the same tools on every ship. They are constants at the top of `src/sim.rs`:

| Tool | Now | Old level, 0 to 4 |
|---|---|---|
| Cutter | cuts 2.7 m, a shot every 0.37 s | 3 |
| Grapple | pulls with 10,000 | 4 |
| Tethers | eight, each pulling with 5,200 | 3 for the number, 4 for the pull |
| Thrusters | 12 m/s at most | 3 |
| Service kit | vents, purges and drains 1.7 times as fast as bare hands | 2 |
| Suit | lets 62% of a knock through | 2 |

- The pull is at the top level so the biggest pieces move. The suit and kit are in the middle so the hazards still hurt and still take planning.
- There is no money. The pay slip says what the salvage was worth. It lists the work orders that were done and says nothing about the rest.
- Old saves load. Their shop numbers are kept and written back untouched, so nobody loses a best score, and upgrades could come back later.

## Scoring
Salvage 500, speed 250, safety 250. The clock only counts toward the score. It never ends a shift.

| Ship, in menu order | Fastest scripted shift | Par |
|---|---|---|
| Mudlark | 1:38 | 3:15 |
| Quick Linnet | 1:48 | 3:35 |
| Paper Heron | 3:44 | 7:30 |
| Tin Orchard | 5:25 | 10:50 |
| Slow Burdock | 3:33 | 7:05 |
| Quiet Thunder | 6:55 | 13:50 |
| Lean Almanac | 7:19 | 14:40 |
| Borrowed Shade | 12:18 | 24:35 |
| Patient Harrow | 11:17 | 22:35 |
| Slow Avalanche | 12:12 | 24:25 |
| Careful Noon | 9:38 | 19:15 |
| Evening Ropewalk | 16:29 | 33:00 |
| Grave Courtesy | 12:49 | 25:40 |
| Unrung Bell | 9:57 | 19:55 |
| Winter Assembly | 14:30 | 29:00 |

- **Par** is double the fastest of eight scripted shifts, rounded to 5 seconds, all measured with pieces that find their own bay (F twice). A shift that sent a piece to the wrong bay does not count. Winter Assembly's shifts are far apart, 14:30 to 23:44, because the scripted player often loses its way there: treat that par as the roughest. The scripted player has the same tools as everybody. All the pars are in one line, `PAR` in `src/ships/mod.rs`, ready for the owner's own times. Scores already earned are kept as they are.
- **Speed** is full at half of par, two thirds at par and gone at twice par.
- **Nothing depends on the score.** Score, par, best score and work orders are goals a player can take up or leave.
- **Suit** damage lasts for the whole shift. At zero the shift is lost and scores nothing. The best score stays. There is no air meter.
- **Mishaps** cost safety and are named on the pay slip, so a bad shift says what to do better. Costs: burst a room, cut live power, a charged coil or a full fuel line 20; blow up a tank 30; set off a charge 20, or send a live one into a bay 30; burst a cold pipe 20; cut a cold pipe wet or send one to a bay wet 15; let the ember burn out 40; send a hot source in with metal on it 40; leave one on the ship 60; every twentieth of the dose limit 5; cut a latch with the feed open 15; wrong bay, burning fuel, an arc or standing in front of a loaded beam 10; cut a turning cage, or let one shake a bobbin loose, 20; burn out a brake 10; spill metal, cut a casting before it sets or send liquid metal to a bay 15; cut a full vessel loose 20; let metal freeze in a vessel 10; cut a cage with no pin in 10; hit something at speed, or get hit by a turning cage, 5. Only the player's own speed counts: a loose piece that drifts into them from behind shoves, and costs nothing.
- **Warnings.** A cut that costs turns the cutter red and says why before the shot. A danger that comes by itself is said about two seconds ahead. A tether brings a charge home at carrying speed, 2.2 m/s, so doing what the words say never sets it off.
- Both bonuses are multiplied by the salvage share, so leaving early earns nothing.

## Interface
Screen print: torn slabs in three inks with heavy condensed capitals. The owner picked it from five directions. In a shift only salvage, time and the thing under the crosshair stay on screen; the rest appears when it matters. Colour is never the only sign: bays also have shapes, and warnings have words. Sizes: very small, small, medium, big.

## Picture
- One vertex buffer per detail level holds the whole ship; each part's matrix, heat and state come from a small texture. The whole ship is one draw call per pass, in every browser.
- Linear HDR, own PBR lighting (GGX), sun with two fitted shadow maps, shadowed helmet lamp, boxed work lights, sky-lit ambient from the game's own sky.
- **Light volume**: the core voxelises the ship and works out, per cell, how much sky is visible and how much sunlight bounces there. Rooms are properly dark until you open them, then daylight comes in.
- Materials are generated by our own scripts, so there is nothing to license and nothing to tile badly: triplanar at two scales with wear driven by distance to panel edges.

## Saves
`lw-save` keeps its 12 numbers unchanged, so old saves load here and an old build still reads new ones. Extra progress is in `lw-ext`. The sixth ship's best score, best salvage and work orders are three more numbers at its end: playing once in a build from before that ship drops those three, and nothing else.

Ships open from an old save if the one before was at least half salvaged when saves held no scores, and Quick Linnet opens for any save with 700 or more on Winter Assembly.

## Budgets
Set for 60 fps at 1080p on an RTX 3060 at High, and integrated graphics at Low. Real frame rate has not been measured: the tests run on a software renderer.

| | Measured | Budget | Checked by |
|---|---|---|---|
| Draw calls | 39 at most | 150 | `browser-test.mjs ship0` to `ship5` |
| Triangles a frame, High at 1080p, heaviest ship | 2.8 M | a guide: 3 M | the same |
| Triangles a frame on that ship: Low, Medium, High, Ultra | 1.1, 1.4, 2.1, 2.1 M on average | Low 1.2 M and Medium 1.8 M are limits. High and Ultra are only reported | `browser-test.mjs presets` |
| Texture memory: Low, Medium, High, Ultra | 56, 146, 188, 248 MB at 720p. High at 1080p: 269 MB | none set | the same |
| Rules step, largest ship | 0.3 to 0.8 ms on a whole ship. About 5 ms with every seam of Winter Assembly or Borrowed Shade cut at once, which no shift reaches | 4 ms | `browser-test.mjs ship4`, `ship7` |
| Download | 23 MB, 17 MB zipped | 40 MB | `build.mjs` |
