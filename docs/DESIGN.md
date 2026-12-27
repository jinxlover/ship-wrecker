# Design decisions

Goal: the same game, rebuilt to look, sound and work like a real breaking yard. Gritty industrial realism. No story, no automation. The game is the job: learn each ship's systems, then do it faster and cleaner.

## Split of work
- **Rust/wasm** (`src`) owns every rule: shapes, ships, physics, cutting, air, fuel, power, ember, pay, saves, and the light volume. All of it runs in native tests.
- **JavaScript** (`web/src`) owns pictures, sound, input and menus. The renderer is plain WebGL2 with our own shaders, because every surface needs layered wear, cut faces and heat, and the whole ship draws in a few calls.
- `build.mjs` bundles with esbuild. Wasm and audio are packed into script files, so the game also runs from a double-clicked `index.html`, with no server.

## Ships
- A **part** is one or more convex pieces (box, four-sided plate with slanted sides, cone or cylinder, ball). The laser, collision and the visible model all use the same pieces, so they cannot disagree.
- Hulls are lofted: flat facets with thickness, welded to ring frames, standing on a keel. Rooms are the spaces between bulkheads.
- A **seam** is a clamp, collar, plug or latch with its own direction. When cut, each half stays on its own part.
- One shot of the **cutter** severs every seam on the blade's line and splits the plate under the crosshair exactly along it, at any angle. A piece can take four slanted cuts; after that it is cut straight, along its own axes. Plates beside it get a scorch line.
- The yard's beams and bay walls are solid, as boxes that match what is drawn.
- Each ship has its own lining inside: foil, quilted cloth, white panels, or wood and cloth by room.
- Plates follow their own taper when split, and both halves keep the surface pattern of the original.

## Systems, one new one per ship
| Ship | New |
|---|---|
| Mudlark | Cutting, tethers, bays |
| Paper Heron | Air: rooms, doors, vent valves, bursts |
| Tin Orchard | Fuel: tanks, valves, purge, line fires |
| Quiet Thunder | Power: breaker, live runs, coils |
| Winter Assembly | Ember: feed, coolant, latches, extraction |
| Unrung Bell | Molten metal: taps, moulds, setting |
| Crooked Kettle | Molten metal and fuel together: a flame keeps a furnace hot and its pipe full |

- Air leaves through real holes: a cut seam leaks slowly, a missing panel empties a room at once. Doors equalise. The prompt on a door or valve gives the pressure on the other side.
- Fuel burns along the line at 1.6 m/s towards the tank. A closed valve or a cut ahead of the fire stops it. Full lines stay dangerous until purged.
- Power reaches whatever is connected to a source through closed breakers. A cut live end keeps arcing until the breaker opens.
- The ember starts to heat only when its own latches are cut, not when the hull around it comes away.
- Molten metal leaves a vessel through the hole you cut, straight out from the wall, one tap at a time. In a mould it becomes a casting. Anywhere else it is lost, and it spoils what it hits. A vessel sets once its heater is off or it is loose, and thick metal sets last. Cut any seam of a vessel that is still full and it floods out at you. Rules in `src/melt.rs`.
- On a ship that heats its furnaces with fuel, a lit burner keeps its furnace hot for as long as its pipe has fuel in it. Shut the supply and it burns the pipe dry in about four seconds and goes out: the pipe is then safe and the metal starts to set. Metal that lands on a full pipe lights it. The rule is `src/burner.rs`.
- Ember mistakes cost heat and some suit, not the shift.

## The working world
People live around many stars. Nothing carries a message faster than a ship, and old ships are worth more as metal than as ships, so yards like this one exist. None of this is told as a story. It shows in what each ship is built to do, in the labels on its parts and in how it can hurt you.

| Ship | Its job | What drives it | What it teaches | The trade it comes from |
|---|---|---|---|---|
| Mudlark | Pushes dead hulls into dock, lifts heavy parts | Short nozzles, high push. Crane held up by its own stays | Loaded steel springs when freed. Stand to one side | Riggers, demolition |
| Paper Heron | Carries letters and data between stars | Long nozzles for speed. Wings brake in thin air to save fuel | Air pressure. Vent a room before cutting it | Confined-space work |
| Tin Orchard | Feeds dry stations with live trees | Slow engines on a fuel that holds its own oxygen | Isolate, purge, then hot work | Gas fitters, shipbreakers |
| Quiet Thunder | Reads storms on gas giants for fuel skimmers | Superconducting coils bend charged dust away | Lock out the supply, then wait for stored charge to drain | Electricians |
| Winter Assembly | Carried passengers between stars for forty years | One reactor core, the ember, cooled by the spires | Shut the feed, run the coolant, move the core cold | Nuclear decommissioning |
| Unrung Bell | Flew to ships with burnt-out engines and cast them new bells | Four slow argon engines. It stands on them like a tower | Drain the furnace before you take it apart | Foundry and furnace demolition |
| Crooked Kettle | Ate dead satellites and melted them into ingots | Two odd engines on fuel drained from the satellites | Choose which fire to put out, and in what order | Scrap smelting, line isolation |

### Real practice behind each hazard
- **Stored charge.** Lockout rules treat residual energy as live until it is released and checked. Opening the breaker stops the supply; the coils take 14 seconds to drain, and the display counts it down.
- **Loaded steel.** Crane legs, wing spars, truss braces, ring sections and hull stringers were fitted under tension. They carry a yellow and black band and spring outward when the last seam goes.
- **Fuel.** Real hot-work rules isolate, drain, purge with nitrogen, then cut. The fuel here is ready mixed with oxygen, which is why it can burn in a vacuum.
- **Pressure.** Vent through a valve. Cutting a full room throws the plate, the air and you.
- **Molten metal.** Before a furnace is taken down, what is left inside is let out through a hole made for it while it is still liquid. Sources in [the ship's own notes](ships/unrung-bell.md).
- **Decay heat.** A real reactor still makes about 6% of its power at the moment it shuts down, so it needs cooling after it is off. The ember behaves the same way, faster.

Every part has one line saying what it does or is made of, in `web/src/parts.js`. It shows only in the V view, so the normal display stays clear.

Sources: [OSHA 1910.147, hazardous energy](https://www.osha.gov/laws-regs/regulations/standardnumber/1910/1910.147), [OSHA shipbreaking, hot work](https://www.osha.gov/etools/shipyard/shipbreaking/hot-work), [CSB hot work bulletin](https://www.csb.gov/assets/1/20/csb_hot_work_safety_bulletin_embargoed_until_10_a_m__3_4_10.pdf?13921), [HSE inerting](https://www.hse.gov.uk/Comah/sragtech/techmeasinerting.htm), [decay heat](https://en.wikipedia.org/wiki/Decay_heat).

## Scoring
Salvage 500, speed 250, safety 250. The clock only counts toward the score. It never ends a shift.

| Ship | Fastest scripted shift | Par | Score that opens the next ship |
|---|---|---|---|
| Mudlark | 2:07 | 4:15 | 500 |
| Paper Heron | 5:03 | 10:05 | 550 |
| Tin Orchard | 6:08 | 12:15 | 600 |
| Quiet Thunder | 7:06 | 14:10 | 650 |
| Winter Assembly | 19:34 | 39:10 | 700 |
| Unrung Bell | 11:04 | 22:10 | 750 |
| Crooked Kettle | 15:56 | 31:52 | |

- **Par** is double the fastest of eight scripted shifts, rounded to 5 seconds. The scripted player carries one more upgrade level on each later ship. All the pars are in one line, `PAR` in `src/ships/mod.rs`, ready for the owner's own times.
- **Speed** is full at half of par, two thirds at par and gone at twice par.
- **Unlocking** is by score (`OPENS` in `src/sim.rs`). A whole ship with no speed and no safety is 500, so each later ship asks for cleaner, quicker work. The ships are the tutorial: each one proves the skill the next one needs. Ships already open in an old save stay open.
- **Suit** damage lasts for the whole shift. At zero the shift is lost: it scores nothing and costs 15% of what was earned. There is no air meter.
- **Mishaps** cost safety and are named on the pay slip, so a bad shift says what to do better. Costs: burst a room, cut live power, a charged coil or a full fuel line 20; blow up a tank 30; let the ember burn out 40; cut a latch with the feed open 15; spill metal, cut a casting before it sets or send liquid metal to a bay 15; cut a full vessel loose 20; pour metal on a full fuel pipe 20; let metal freeze in a vessel 10; wrong bay, burning fuel, an arc or standing in front of a loaded beam 10; hit something at speed 5.
- Both bonuses are multiplied by the salvage share, so leaving early earns nothing.
- The old air tank upgrade is now a **service kit**: rooms vent, lines purge and coils drain faster. Levels already bought carry over.

## Interface
Screen print: torn slabs in three inks with heavy condensed capitals. The owner picked it from five directions. In a shift only salvage, time and the thing under the crosshair stay on screen; the rest appears when it matters. Colour is never the only sign: bays also have shapes, and warnings have words. Sizes: very small, small, medium, big.

## Picture
- One vertex buffer per detail level holds the whole ship; each part's matrix, heat and state come from a small texture. The whole ship is one draw call per pass, in every browser.
- Linear HDR, own PBR lighting (GGX), sun with two fitted shadow maps, shadowed helmet lamp, boxed work lights, sky-lit ambient from the game's own sky.
- **Light volume**: the core voxelises the ship and works out, per cell, how much sky is visible and how much sunlight bounces there. Rooms are properly dark until you open them, then daylight comes in.
- Materials are generated by our own scripts, so there is nothing to license and nothing to tile badly: triplanar at two scales with wear driven by distance to panel edges.

## Saves
`lw-save` keeps its 12 numbers unchanged, so old saves load here and an old build still reads new ones. Extra progress is in `lw-ext`. The sixth ship's marks, score and best salvage sit after the older numbers there. The seventh ship's three follow them. An older build can read all of this, but when it saves it drops the numbers of the ships it does not know.

## Budgets
Set for 60 fps at 1080p on an RTX 3060 at High, and integrated graphics at Low. Real frame rate has not been measured: the tests run on a software renderer.

| | Measured | Budget | Checked by |
|---|---|---|---|
| Draw calls | 39 at most | 150 | `browser-test.mjs ship0` to `ship6` |
| Triangles a frame, High, heaviest ship, whole ship in view | 2.9 M | 3 M | the same |
| Triangles a frame on that ship, menu view: Low, Medium, High, Ultra | 1.15, 1.5, 2.2, 2.2 M on average | 1.2, 1.8, 2.5, 3 M | `browser-test.mjs presets6`; `presets` does the Winter Assembly |
| Texture memory: Low, Medium, High, Ultra | 56, 146, 188, 248 MB at 720p. High at 1080p: 269 MB | none set | the same |
| Rules step, largest ship | 0.3 ms | 4 ms | `browser-test.mjs ship4` |
| Download | 23 MB, 17 MB zipped | 40 MB | `build.mjs` |
