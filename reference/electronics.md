# Electronics, control panels, screens and power

Reference chapter for the starter ship: a working harbour tender, 16 x 6.6 x 5 m, crew of two.
Rooms: Engine room, Hold, Cabin (with the small air Lock), Bridge. Portals: Metal, Machines, Goods.

How sure is this? **[opened]** = the document or picture was opened and read for this chapter.
**[search]** = only a search summary of the page was read; open it before relying on a detail.
Sizes and masses in the table are design estimates; only the battery was compared with [a real product](https://relionbattery.com/products/lithium/rb100-dhp). Counts and screen values are examples.

## 1. What the examples have in common

1. **Power is a tree you can follow:** source, main switch, panel, cable, box, device. A ship's main board is fed directly by the main source, and a separate emergency board takes over if it fails. [search: [marine encyclopedia](https://www.wartsila.com/encyclopedia/term/switchboards)]
2. **The live parts are behind a closed front.** Ship rules want "dead-front" boards, insulating mats, and about 60 cm of clear floor in front. [search: [class rules](https://ww2.eagle.org/content/dam/eagle/rules-and-resources/vendor-rule-books/Switchboards_Offshore.pdf), [US rules](https://www.law.cornell.edu/cfr/text/46/120.330)]
3. **Every switch has an address.** Airliner breaker walls use a letter for the row and a number for the place in it; the shuttle numbered every panel by position. [search: [airliner manual](https://www.smartcockpit.com/docs/Bombardier_CRJ_00-Electrical.pdf); opened: [shuttle cockpit paper](https://ntrs.nasa.gov/api/citations/19850008585/downloads/19850008585.pdf)]
4. **Good panels draw the system.** Several shuttle panels, power distribution among them, have lines printed between the switches so the panel is also a diagram. [opened: same shuttle paper]
5. **Status is read at a glance, by group.** Old submarines had one board of red and green lights for every hull opening, and dived only when all were green. [search: [museum control room](https://cavalla.org/tour_controlroom.html)]
6. **Switches are protected from bodies.** The shuttle put small guard loops beside most switches and sank those likely to be stepped on; NASA guidance lists covers, spacing and two-step actions. [opened: shuttle paper, [crew controls brief](https://www.nasa.gov/wp-content/uploads/2026/10/ochmo-tb-052-crew-controls.pdf?emrc=5f5f11)]
7. **Everything opens for repair.** The shuttle had over 80 separate panels, many hinged, with units swapped from the front; station racks use removable boxes and front connectors. [opened: shuttle paper, [rack overview](https://ntrs.nasa.gov/api/citations/20140010107/downloads/20140010107.pdf)]
8. **Off is not yet safe.** Industrial practice is a fixed order: shut down, isolate, lock, release stored energy, verify. Capacitors must be discharged. [search: [lock-out steps](https://www.osha.gov/etools/lockout-tagout/tutorial/application-energy-control), [electrical rule](https://www.osha.gov/laws-regs/regulations/standardnumber/1910/1910.333)]
9. **Faults are visible before they hurt.** Ships carry three earth-fault lamps; one going dim while two brighten means a cable is touching the hull. [search: [how the lamps work](https://marineengineeringonline.com/?p=982)]
10. **The most believable fiction is built like the real thing:** scrap aircraft parts, worn surfaces, corded phones, one style per ship, controls that work by touch. [search: [Alien](https://theasc.com/articles/behind-the-scenes-of-alien), [Moon](https://colorculture.org/?p=10631), [Battlestar Galactica](https://scifiinterfaces.com/2016/10/11/the-galactica-phone-network/), The Expanse [review](https://www.hudsandguis.com/home/2021/theexpanse) and [interview](https://www.pushing-pixels.org/?p=18324)]

### Seen in real pictures [opened]

- [Station laboratory, wide view](https://www.nasa.gov/image-article/nasa-astronauts-work-u-s-destiny-laboratory-module/): cables cover the ceiling and both walls; white tags on many of them; tablets, arm-mounted screens, loose power boxes on the floor, orange and yellow leads crossing the room. Blue handrails run through all of it.
- [Station maintenance at a rack](https://www.nasa.gov/image-article/work-destiny-laboratory-of-international-space-station/): rack door swung open, laptop on a jointed arm, small parts in a clear bag, white cable bundles tied every few centimetres, a coil of spare black cable, yellow-black labels, a head lamp on the worker.
- [Work behind a rack](https://www.nasa.gov/image-article/astronaut-shannon-walker-works-communications-maintenance/): behind the clean front there is bare hull, a black electronics box full of connectors, and service loops of slack cable.
- Rack front in the rack overview (page 7): grey doors roughly half a metre wide (judged by eye) with corner bolts, two connector strips each with its own small switches, paper labels on every door, thick grey plugs with metal collars.
- Shuttle panel drawing (paper, figure 2): hinges on one side, screws round the rim, rows of toggles joined by printed flow lines, group titles above each block.

### What the games add [search]

- [Alien: Isolation](https://news.xbox.com/en-us/2014/09/24/games-8-awesome-retro-gadgets-in-alien-isolation/): wall terminals with a two-tone screen move power between doors, lights and other systems. Power is a choice, not a decoration.
- [Barotrauma](https://www.ludo.guide/guide/barotrauma/submarine-management-systems/power-electrical-systems): wires, breakers and junction boxes are real objects the crew must keep working.
- [Duskers](https://en.wikipedia.org/wiki/Duskers): a room without power has doors that will not answer. Losing power changes what you can do.
- [Objects in Space](https://www.pcgamer.com/objects-in-space-will-make-your-space-trucker-fantasy-come-true): modules hold small parts, and a player can strip one unit to fix another.
- [Dead Space](https://www.thegamer.com/dead-space-horror-ui/): readings live on objects in the world, so the screen itself stays clear.

## 2. The objects

**One power tree.** Battery rack -> main switch -> breaker panel -> four room cables -> room junction box -> devices.
"Live" names the lever that makes it safe: **E** Engine, **H** Hold, **C** Cabin and Lock, **B** Bridge, **M** main switch only.
Room cables carry raised rings: 1 ring Engine, 2 Hold, 3 Cabin, 4 Bridge. Rings work without colour vision.
**Every live object has at least two signs:** the live lamp, plus sound, movement, heat glow or a lit screen. The live lamp is always the same part: small, round, amber, in a square black frame. Nothing safe ever carries one lit.
Portals: Metal is plain metal and cable, Machines is anything with a motor or circuit, Goods is loose things the crew carry. All pieces together weigh about 1,050 kg.
Size is width x depth x height. Mass is for one piece. **+** marks objects added on the second pass.

| # | Object (how many) | Why it is there | Size cm | kg | Material | Portal | Live, and how you see it | Mounted | How to recognise it | Need |
|---|---|---|---|---|---|---|---|---|---|---|
| | **ENGINE ROOM** | | | | | | | | | |
| 1 | Battery rack frame (1) | Holds the modules against thrust and knocks | 130x45x150 | 65 | Steel | Metal | No | Deck and wall bolts | Open frame, two shelves, a clamp bar across each | must |
| 2 | Battery module (8) | Runs the ship when the engine is off | 40x30x25 | 28 | Lithium cells, steel case | Machines | M: amber lamp, low hum | Slides in rack, two latches | Grey brick, two handles, two capped posts on the front | must |
| 3 | Main switch (1) | Cuts everything in one move | 40x25x60 | 18 | Steel, copper | Machines | M: loud hum, lever up | Wall, between rack and panel | One long red handle with a clear up and down | must |
| 4 | Breaker panel (1) | One lever per room | 80x25x110 | 48 | Steel, copper | Machines | M: four amber lamps, hum | Wall, chest height, clear floor in front | Four big levers in a printed ship plan, hinged door | must |
| 5 | Main feeder cable (1) | Battery to panel | 160x6x6 | 14 | Copper, rubber | Metal | M: hum when close | Clamped along the wall | Thickest cable on the ship, no rings | must |
| 6 | Charger and converter (1) | Turns generator power into ship power | 50x25x70 | 38 | Aluminium, copper | Machines | E: fan turns, lamp; lamp fades 4 s after off | Wall on rubber feet | Cooling fins on both sides, a grille on top | must |
| 7 | Engine control box (1) | Starts, stops and protects the engine | 60x30x80 | 34 | Steel | Machines | E: lamp, small lit screen | Wall by the engine | Door with six gauges, one screen, a covered stop button | must |
| 8 | Motor starter box (3) | Switches pumps and fans | 30x20x40 | 11 | Steel, copper | Machines | E: lamp, click when it starts | In a row on the wall | Same small box three times, green and black buttons | should |
| 9 | Earth-fault lamps (1) | Shows a cable touching the hull | 25x12x15 | 2.5 | Steel, glass | Machines | M: three lamps lit | Above the breaker panel | Three round lamps in a row; one dim means a fault | should |
| 10 | Outside power inlet (1) | Feeds the ship at the dock | 30x25x30 | 9 | Bronze, steel | Metal | No, nothing is plugged in | Through the hull wall | Round capped socket with a chain on the cap | should |
| 11 | + Insulating mat (1) | Keeps the worker off the metal deck | 120x80x1 | 11 | Rubber | Goods | No | Deck under the panel, clipped | Ribbed black sheet, worn pale in the middle | must |
| 12 | + Lock and tag board (1) | Holds a lever off while someone works | 40x8x50 | 4 | Steel | Goods | No | Beside the panel | Hooks with padlocks and plain tags, one hook empty | must |
| 13 | + Spare fuse and breaker drawer (1) | The parts that fail most often | 45x30x15 | 9 | Steel, copper | Goods | No | Under the panel | Shallow drawer, divided, paper list on the lid | should |
| 14 | + Battery gas sniffer (1) | Warns of a failing cell | 14x7x14 | 0.6 | Plastic | Machines | E: slow blink | Above the rack | Small box with slots and one lamp | nice |
| | **HOLD** | | | | | | | | | |
| 15 | Door motor controller (1) | Runs the cargo door | 40x20x50 | 16 | Steel, copper | Machines | H: lamp, hum; fades 4 s after off | Wall by the cargo door | Box with a thick cable to the door frame | must |
| 16 | Door control station (1) | Open, close, stop | 20x12x30 | 3 | Steel | Machines | H: buttons lit | Beside the door, shoulder height | Two arrows and one large round stop button | must |
| 17 | Flood light (4) | Lights cargo work | 40x20x30 | 6 | Aluminium, glass | Machines | H: lit, warm haze | Corners, on brackets | Finned back, wire cage on the front | must |
| 18 | Hoist control on a lead (1) | Moves loads from a safe place | 10x8x30 | 1.5 | Rubber, plastic | Machines | H: lit button | Hangs on a hook, curly lead | Thick yellow handset with up and down | should |
| 19 | Cargo power outlet (2) | Runs chilled boxes and tools | 18x14x24 | 3 | Steel | Machines | H: lamp by the socket | Low on both walls | Spring lid over a round socket | should |
| 20 | + Cable reel (1) | Brings power to a job outside | 45x25x50 | 19 | Steel, copper | Metal | H only while plugged in: lamp on plug | Wall hook by the door | Drum with a crank handle, orange cable | should |
| 21 | + Hold camera (2) | Lets the Bridge see the cargo | 14x18x12 | 1.4 | Aluminium, glass | Machines | H: lamp, slow pan | Two upper corners | Small hooded box on a swivel | nice |
| 22 | + Work light on a stand (1) | Light where the fixed lamps do not reach | 30x30x90 | 5 | Aluminium | Goods | No, unplugged and strapped | Strapped to the wall | Folded legs, coiled lead | nice |
| | **CABIN AND LOCK** | | | | | | | | | |
| 23 | Air circulator (1) | Air does not mix by itself in zero gravity | 60x30x40 | 17 | Aluminium, plastic | Machines | C: fan turns, ribbon on grille flutters | Ceiling corner | Square grille, filter door with a quarter-turn catch | must |
| 24 | Food warmer (1) | Hot meals for two | 45x35x30 | 12 | Steel | Machines | C: orange glow, clock lit | In the galley shelf, latched | Small door with a window, worn dial | should |
| 25 | Cold box (1) | Food and medicine | 50x50x70 | 27 | Steel, foam | Machines | C: hum, lamp | Under the galley shelf | Thick door, two latches, notes under a magnet | should |
| 26 | Bunk lamp (2) | Reading without waking the other person | 20x10x12 | 0.8 | Plastic | Machines | C: lit | Head of each bunk | Small lamp on a bendy neck | should |
| 27 | Lock control panel (1) | Pumps air in and out, both doors | 35x15x50 | 10 | Aluminium | Machines | C: screen lit, pump sound | Wall at the inner door | Round gauge, covered handle, small screen | must |
| 28 | Lock pump box (1) | Saves the air instead of losing it | 55x35x40 | 29 | Steel, copper | Machines | C: hum, shakes; fades 4 s after off | Low, behind a grille | Motor and two pipes, one cable with 3 rings | should |
| 29 | Suit charging stand (2) | Suits need power and data between jobs | 30x25x60 | 8 | Aluminium | Machines | C: lamp, one per suit | Beside the Lock | Curled lead with a chunky plug, hip-height hook | must |
| 30 | + Personal tablet (2) | Manuals, letters home, music | 26x2x18 | 0.7 | Aluminium, glass | Goods | No, sealed battery | Elastic strap by bunk or table | Scuffed corners, one with a taped edge | should |
| 31 | + Tablet and radio charger (1) | Small things run flat first | 40x15x12 | 2.5 | Plastic | Machines | C: row of small lamps | Shelf, strapped | Six slots, two empty | should |
| | **BRIDGE** | | | | | | | | | |
| 32 | Working screen (4) | Air, power, ship outline, position | 45x12x35 | 7 | Aluminium, glass | Machines | B: lit | Console, on a hinged frame | Thick glass, side buttons, small hood | must |
| 33 | Alarm panel (1) | Names the fault and its room | 40x12x25 | 5 | Aluminium | Machines | B: lamp, tiles lit; after off the lamp is dark, tiles stay on a sealed cell | Centre, eye height | Grid of twelve word tiles | must |
| 34 | Overhead switch panel (1) | Lights, radio, heating, pumps | 90x20x40 | 21 | Aluminium | Machines | B: small lamps over the switches | Ceiling over the seats, hinged | Rows of toggles with guard loops between | must |
| 35 | Hand controller (2) | Fly and turn the ship | 15x20x30 | 3.5 | Aluminium, rubber | Machines | B: lamp on base | Both ends of the console | Worn grip on a rubber boot | must |
| 36 | Radio (1) | Talks to harbour traffic | 48x35x18 | 13 | Steel | Machines | B: dial lit, soft hiss | Rack under the console | Big tuning knob, handset on a curly cord | must |
| 37 | Navigation computer (1) | Position, approach, stored charts | 48x45x27 | 22 | Aluminium | Machines | B: fan, blinking lamps | Rack under the console, on slides | Pull handles and a row of plugs | should |
| 38 | Back-up gauges (3) | Still read when every screen is dark | 12x10x12 | 0.9 | Brass, glass | Metal | No, driven by a thin pipe | Console edge | Round dial, needle, no cable | should |
| 39 | + Trip recorder (1) | Shows what happened before a fault | 30x25x18 | 14 | Steel | Machines | B: slow blink | Low on the rear wall | Bright solid box with rounded corners | should |
| 40 | + Paper checklist holder (2) | Procedures that need no power | 24x4x32 | 1.2 | Aluminium, card | Goods | No | Clipped by each seat | Ring-bound cards with thumb marks | must |
| | **ALL FOUR ROOMS** | | | | | | | | | |
| 41 | Room junction box (4) | One place where the room's cables split | 45x18x45 | 15 | Steel, copper | Machines | Own room: lamp, hum | Wall, where the ringed cable arrives | Four corner screws, cables in from every side | must |
| 42 | Room cable in tray, 1.5 m piece (16) | Carries power along the walls | 150x15x8 | 9 | Copper, steel | Metal | Own room: faint tick; cut end spits sparks | Upper wall, clamp each 50 cm | Rings every 50 cm, tags at each end | must |
| 43 | Wall intercom (5, one in the Lock) | Calls between rooms and to a suit | 20x12x28 | 2.5 | Steel | Machines | Own room: lamp, click | By each hatch | Speaker slots, talk bar, five buttons | must |
| 44 | + Emergency lamp (5) | Shows the way out when a lever is off | 25x10x12 | 2 | Plastic, glass | Machines | No, sealed cell: white light when power goes | Over each hatch | Small twin lamps, test button | must |
| 45 | + Smoke and air sensor (5) | Feeds the air screen and the alarm | 14x7x14 | 0.5 | Plastic | Machines | Own room: slow blink | Ceiling in the air path | White slotted disc on a thin cable | must |

### Second look: what each room lacked

- **Engine room.** Had the power, not the worker. Added the mat, locks and tags, spares, and a cell warning. A service gap of 60 cm in front of the panel must stay clear.
- **Hold.** Had fixed equipment only. Added what a job outside needs: a reel, a stand light, a camera so one person can work alone.
- **Cabin.** Felt like a store room. Two people live here, so small battery things need charging, and every day.
- **Bridge.** Everything depended on power. Added paper and a recorder; the pipe-driven gauges already cover a blackout.
- **All rooms.** Nothing told the crew there was a fault, and nothing worked after one. Sensors and emergency lamps solve both.
- **Cheap dressing, not worth a table row:** cable ties, slack loops, tag numbers, bonding straps from box to hull, blank cover plates, an unused bracket, a repair splice, tape with a date, a pencil on a string, a magnet strip with screws.
- **How much is enough:** from any point in a room the player should see the junction box, at least two cable runs, one lamp, the intercom, and one thing opened or half repaired.

## 3. Eight working screens

Shared rules: amber on black, about 40 x 14 characters, one page per screen. State is written as a word and a shape, never colour alone.
`####` is a bar. A changed line blinks three times, then stays steady with a `>` in front. Nothing scrolls without a reason.
**A sensor with no power shows `NO SIGNAL`, never zero.** That difference matters to a player: zero means vacuum, no signal means unknown.
These readings are on the ship, so the player's own display can stay nearly empty.

**1. AIR BY ROOM** (Bridge, screen A)
```
AIR                        kPa
ENGINE   ##########  101   HOLDS
HOLD     ##########  101   HOLDS
CABIN    ##########  101   HOLDS
LOCK     ..........    0   VACUUM
BRIDGE   ##########  101   HOLDS
DOORS OPEN   HOLD-CABIN
```
Cut a hull plate: that bar falls in time with the real air loss, word becomes `LEAKING`, then `VACUUM`. An open door makes both rooms fall together, and the last line says why.

**2. POWER BY ROOM** (Bridge, screen B)
```
POWER             kW   BREAKER
1 ENGINE   ####  3.2   ON
2 HOLD     #     0.9   ON
3 CABIN    ##    1.4   ON
4 BRIDGE   #     1.1   ON
TOTAL            6.6
BATTERY 82%      2.5 h LEFT
```
Hold lever off: `2 HOLD  0.0  OFF`, total 5.7, time left 2.9 h. Cut a live cable: `TRIPPED` instead of `OFF`. Remove a working device and its room's number drops.

**3. SHIP OUTLINE** (Bridge, screen C, the widest)
```
        AFT                      FORE
   .--------+--------+-------+-------.
  <| ENGINE |  HOLD  | CABIN | BRIDGE >
   | ON AIR | ON AIR | ON AIR| ON AIR|
   '--------+--[ ]---+--(L)--+-------'
   [ ] CARGO DOOR SHUT   (L) LOCK READY
```
Each room is lit when powered, outlined when off, hatched when in vacuum. A removed wall leaves a gap in the line. A room cut free from the ship disappears and is replaced by `GONE`.

**4. ALARM PANEL** (Bridge, twelve tiles, own sealed cell)
```
| AIR     | SMOKE   | EARTH   | BATTERY |
| ENGINE  | BREAKER | DOOR    | LOCK    |
| RADIO   | HEAT    | SENSOR  | TEST    |
ROOM: HOLD     FIRST: BREAKER  14:02
```
A tile lights and sounds once. The last line names the room and the first fault, so later alarms do not hide the cause. Pressing it stops the sound; the tile stays lit until the fault is gone. It outlives the Bridge lever.

**5. POSITION AND DRIFT** (Bridge, screen D)
```
POSITION     BERTH 6     HELD
DRIFT    0.00 m/s
TURN     0.0 deg/s
MASS     41.2 t
        . . + . .
```
Mass is the sum of what is still attached and falls with every large cut. Hard pushes or a sudden vent move the dot off the cross. Clamp released: `HELD` becomes `FREE`.

**6. ENGINE CONTROL** (Engine room, item 7)
```
ENGINE      STOPPED
FUEL VALVE  SHUT     LINE  EMPTY
COOLANT     38 C     PUMP  ON
GENERATOR   0.0 kW
CHARGER     OFF
READY TO REMOVE:  NO - PUMP ON
```
The last line always gives the one thing still in the way. Engine lever off: the screen goes dark, so the round gauges on the door must also show pressure and temperature.

**7. LOCK PANEL** (Cabin side of the Lock)
```
LOCK          VACUUM     0 kPa
INNER DOOR    SHUT       SEALED
OUTER DOOR    OPEN
PUMP          OFF
SUIT POINTS   1 FULL   2 64%
```
Pumping moves the number and the round gauge together. Cabin lever off: screen dark, pump stops, doors only move with the hand crank. Cut the outer door away and it reads `NO SIGNAL`, while the gauge still shows vacuum.

**8. BATTERY RACK** (small strip on the rack, Engine room)
```
MODULE  1  2  3  4  5  6  7  8
CHARGE  84 83 82 84 82 80 81 80  %
STATE   OK OK OK OK OK OK OK OK
MAIN SWITCH   ON
```
Pull a module: its column becomes `--` and hours left on screen 2 fall. A knocked module reads `HOT` some seconds before it smokes. Main switch off: the strip goes blank and the room falls silent.

## 4. How a player learns power safety without being told

### What Hardspace: Shipbreaker does [search]

- Electrical dangers arrive after the first ships, not at once ([guide](https://www.thegamer.com/hardspace-shipbreaker-electrical-hazard-power-tips-guide/)).
- Fuses come out before the generator; the wrong order sends arcs round the room and damages salvage ([guide](https://www.thegamer.com/hardspace-shipbreaker-how-to-safely-remove-power-generators-fuses-guide/)).
- A fuse has red blinking lights and is safe to pull while they are off, so the danger is a rhythm you can watch ([guide](https://www.gamespot.com/articles/hardspace-shipbreaker-how-to-survive-radiation-depressurization-and-other-hazards/1100-6503811/)).
- Terminals and other devices are said to keep a charge even after the power source is gone (same first guide).
- **Where it confuses people:** players disagree about whether cut cables are live and which device started an arc ([discussion](https://steamcommunity.com/app/1161580/discussions/0/3198120360738546124/)).
- **Take:** visible rhythm, order matters, mistakes cost salvage. **Avoid:** "dead" things that still shock with no sign.

### The steps on this ship

1. **Hear it.** The Hold hums and small amber lamps are lit. In the first room worked, one lamp is already off and its device is silent: a safe example next to live ones.
2. **See it hurt something else.** A damaged light in the Hold spits a spark every 2 seconds. A loose bolt drifts near and is struck. Nobody is harmed, and the reach of the spark is now known. This is real: shuttle designers coated bare terminals because floating metal scraps could bridge them.
3. **Warning before touch.** Moving a hand or cutter close to a live thing raises a crackle and makes its lamp flicker, about half a second before contact. Pulling back always works.
4. **A small first shock.** Bright flash, tool drops out for a second, light damage, body pushed away. It says "this object, now", and it is not the end of the shift.
5. **Follow the cable.** The shocked player looks at the object. A ringed cable leads from it to the junction box and on through the wall. The lever at the end has the same two rings.
6. **Pull the lever.** A heavy clunk, the hum winds down, lamps go out along the cable in order, emergency lamps come on. One action, five signs.
7. **Come back and touch it.** The lamp is dark, there is no crackle, the same object now lifts off cleanly. The rule is learned.
8. **Pull the wrong lever.** Another room goes dark and the crackle is still there. The rings and the plan printed on the panel explain the mistake.
9. **Wait for the fade.** Items 6, 15 and 28 store charge. Their lamp fades over 4 seconds after the lever. Touching early shocks; waiting does not. The lamp always tells the truth.
10. **Cut a live cable.** Bang, sparks, and the room's lever drops to a middle position: tripped. The lever remembers what happened and so does screen 2.
11. **Power has a price.** Bridge off means no screens; Cabin off means no Lock pump; Hold off means the cargo door must be cranked. Players start to plan: read first, use the doors, then switch off.
12. **The main switch is last.** Battery, feeder and panel stay live while the room levers are off, because they sit before the levers. They hum louder and carry no rings. Only the red handle silences them.

### Fair rules to keep

- Live lamp lit means live, live lamp dark means safe, with no exception on this ship. Emergency lamps are white and alarm tiles are square, so neither can be mistaken for it. If a live lamp is broken off, that object sparks or crackles instead.
- Nothing switches itself back on. A lock and tag on a lever is a habit to show here and a need on later ships.
- Emergency lamps, tablets and the alarm cell never shock. They are small, sealed and look it.
- One kindness to the player: with the main switch off, the battery posts count as safe under their caps. On a real ship a battery's own posts stay live.
- Cutting off at the wall counts as disconnected: a removed device is dead at once, apart from the 4 second fade.
- Vacuum hides sound. In an airless room carry the hum and crackle through touch and suit, and lean on lamps, flicker and sparks.
- Plain sign texts only: `DANGER LIVE`, `SWITCH OFF AT PANEL`, `KEEP CLEAR 60 CM`, `WAIT FOR LAMP`, `DO NOT OPERATE - WORK IN PROGRESS`, `LOCK 1 OF 2`.

## 5. What makes panels and screens look fake

1. **Lights with no job.** Random blinking, rainbow colours, lamps with no word beside them. Most lamps on a healthy ship are steady or dark.
2. **Evenly spaced buttons.** Real panels have groups, gaps, titles, one large control and many small ones.
3. **No labels, or labels nobody could use.** `SYSTEM 01` says nothing. `HOLD LIGHTS` does. Write what the crew does, not what an engineer calls it.
4. **Cables that start and end nowhere.** Every cable needs a source, clamps, a slack loop, a plug and a tag.
5. **A box with no way in.** No hinge, screws, latch or handle means nobody ever repaired it.
6. **Screens with moving nonsense.** Scrolling code, spinning globes, changing numbers without cause. If the player waits a minute and nothing happens on the ship, almost nothing should change.
7. **Screens that lie.** The room is in vacuum and the screen still shows air. One wrong reading spoils trust in all of them.
8. **Glowing glass in a clean frame.** Missing: thickness, hood, scratches at the buttons, dust in the corners, a hinge, a cable behind.
9. **All one age.** A working ship has one new unit beside old ones, a blank plate where something was removed, a label printed over an older label.
10. **Wear in the wrong place.** Paint goes at handles, levers and the two switches used daily, not evenly over everything.
11. **Panels where no person fits.** Controls need a handhold, clear space and a seat or foot rail. In zero gravity bodies hit things, so switches need guards.
12. **Everything glows equally.** A dim room with three meaningful lights reads better than one with fifty.
13. **Power with no weight.** A lever that turns a room off needs travel, a clunk, a dying hum and darkness.
14. **Switch off, nothing changes.** If the lever is down and a fan still turns, the player stops believing the whole ship.
15. **Copied icons.** Draw this ship's own signs: plain words, one arrow style, one frame shape.
