# Borrowed Shade

Sixth ship (index 5). A liquid nitrogen carrier. It opens on a score on Winter Assembly.

## Job
Stations breathe a mix that is mostly nitrogen, and few places to live have any. Borrowed Shade fills its tanks where nitrogen is frozen on the ground and carries it, as a liquid at -196 C, to stations that need it. The run is slow, so the whole ship is built around one problem: keeping three tanks cold for months without a refrigerator.

**Menu text.** Kind: Nitrogen carrier. Blurb: "Carries liquid nitrogen to stations, which need it to make air." Warning: "Sunlight boils the liquid in the pipes. Shut the tank valves and open the vents before you open the shade."

## Drive
Four "kettle" engines at the stern. Some of the load always boils off. Electric heaters in the engines heat that gas and blow it out of the nozzle, a resistojet. Low push, no fuel tank, nothing to burn. The cells on the sunny side of the shade make the power.

The load is most of the weight and sits high. The bells are set in a square on a thrust frame, centred between the full and the empty centre of mass, and each one swivels to take up the rest.

## Shape
Height is measured from y = 0, metres. The tank line is at y = 1.0. Bow is towards -z.

| Element | Why it is there | Size and place |
|---|---|---|
| Three big balls in a row | A ball has the least surface for its volume, so it takes in the least heat. Moss gas carriers have them for the same reason | Radius 2.15, centres at z -7.4, -2.5, 2.4. The deck cuts them 1.43 below centre |
| Barge under them | Holds the skirts, the crew's walkway to the bow and the keel | z -11.6 to 11.2, 5.8 wide, deck at y -0.43, bottom at y -3.63. 2 m clear under the balls |
| Eight-sided skirt round the foot of each ball | Carries the ball, with a heat break | Fills the hole in the deck |
| A curved hood over the starboard side only | The shade. Cells outside, foil inside. It keeps the sun off the tanks and deck pipes and leaves the dark side open so the tanks can lose heat to space | Arc of radius 4.0 round the tank line, from -34 to 77 degrees. Four bays of three strips, on five bowed ribs at z -9.0, -5.3, -1.3, 2.7 and 6.9 that stand on the barge side, outside the hood |
| Edge rails along the top of the hood | Pull the foil tight so it does not shake when the engines push. Built in under tension | Between the rib tips |
| Tower | Control room that sees over the tanks, like a tanker's bridge. Narrower than the barge | z 7.1 to 10.4, 4.2 wide, top at y 5.4, window sill at y 3.5. Ball tops are at 3.15 |
| Vent mast at the bow, thrust frame and four small bells at the stern | The two ways gas leaves the ship | |

```
 looking forward from the stern                sun
                  ___ edge rail                /
               .-'   '-._  high strip         /  37 degrees up
             .-""""-.    '\
            /        \     \  middle strip
           |  ball    |     |
   deck ___|__________|_o___|_ low strip   o = deck line, x 2.55
       |   \_skirt___/       |\ rib foot
       |      walkway        |
       |_________keel________|
      port                starboard
```

From the dark side it is a row of balls on a tray with a dark wing curling over them and a tower behind. No other ship is lopsided. The menu shows this ship from the dark side for that reason.

The yard's sun is fixed: it comes from starboard, above and astern, (0.70, 0.53, 0.48), the same line the picture is lit by. Seen along the ship it stands 37 degrees up. Each strip shades one thing:

| Strip | Arc | Shades |
|---|---|---|
| Low | -34 to 6 degrees | the deck line and the foot of each tank spur |
| Middle | 6 to 41 | the top of the tank spurs and the lower half of the tanks |
| High | 41 to 77 | the upper half of the tanks |

Light also runs forward: about 1 m by the time it reaches the deck line, about 2 m at the tanks. The bay joints do not line up with the valves, so most low panels light parts of two lines.

## The new system: sunlight and shut-in liquid
The one rule: **sunlight boils the liquid in a pipe. With a way out, that empties the pipe. With no way out, it bursts it.** Joined pipes share one pressure, but each dries only by the light that reaches it. **Gas has to push past every full pipe between it and the nearest way out**, so pipes dry in order, from a vent inwards.

The hood is what makes the pipes dangerous to cut and also what keeps them quiet. In the shade the liquid just sits there, as it has for months. There is no purge button. The only way to dry a pipe is to let the sun on it, and that has to be set up first.

Closed valves divide the pipes into sections. An open end, where a valve or pipe has been cut away, counts as one more vent. In the shade it freezes over and nothing leaves, so no cut can empty a pipe without the sun. That is what liquid nitrogen does at a hole into a vacuum.

| Section is | In the shade | In sunlight |
|---|---|---|
| Open to a vent or an open end, no tank | Sits full | Each lit pipe boils dry in about 16 s when fully lit, slower when partly lit. A pipe in the dark stays full, even when it is joined to one that is dry. Safe while the vent keeps up |
| Open to a tank | Sits full | Never dries. Gas backs up for about 10 s, then the boil-off comes out of that tank: the load is lost, which is money |
| Shut in | Sits full at 300 kPa | Pressure climbs to 2000 kPa in about 25 s when fully lit. Ticks and knocks from a third of the way, alarm for the last 8 s, then it bursts |
| Dry | Safe to cut | Safe to cut |

**A vent has a limit.** One vent carries off the boil from 3.2 m of lit pipe, less than one line. With both vents open, one or two low panels at a time from the bow back is a fair pace. The whole low strip at once bursts a line even so. Upgrades do not change that. Light more than that at once and the pressure climbs anyway, slowly. So the hood comes off at the pace the vents can take. Two vents, or cross valves that keep the lines apart, let you go faster. This is the ordinary sizing rule for a blowdown.

**A full pipe is in the way.** Each full pipe between a boiling line and its nearest way out cuts what the ways out can carry to 0.3 of what it was. So with every valve set right, light on the front line does nothing, light on the middle line behind a full front line climbs to about 1770 kPa, and light on the aft line behind two full ones bursts it. From the bow back, the same panels stay under 300. The warning says which pipe to dry first: "The middle line is boiling behind a full pipe. Shade it, and dry the front line first." That liquid holds back the gas behind it is plain reasoning. No source was found for the figure 0.3, which is chosen for play.

**Sunlight is real.** The rules cast rays from points along each pipe and tank towards the sun, against the same convex pieces the laser uses. What looks sunlit is sunlit. Anything casts a shadow: a panel, a tank, the hull, or a loose plate the player holds or parks there. Holding a panel in front of a climbing pipe stops the climb.

**Tanks** have their own working relief valve and thick lagging. They never burst. The lagging soaks up about 80 seconds of full sun before the load starts to boil. The label says "warming in the sun" first, and there is a message at the half way point. After that a tank empties in about two and a half minutes. A tow to the Vault costs nothing. Leaving a tank in the sun does. A strip of windows on the tank and the words under the crosshair show how full it is. A tank has a check valve of its own, so taking its valve off does not empty it.

**What goes wrong**
- *Burst.* Hurts within 6 m, by pressure, and destroys that pipe. Steel in between stops it. However many lines let go together, they take at most 45 of 100 before armour.
- *Cutting a wet pipe.* The liquid flashes to gas and jets out: a shove, up to 45 damage by pressure, 12 at the resting 300 kPa, a safety cost for every pipe cut, half of that pipe's price and a third of the line's liquid. The rest freezes at the cut and still has to be dried. If a tank is still open to it, the tank runs out until its valve is shut. The collar between an open tank valve and its tank counts as wet too.
- *Sending a wet pipe to a bay.* The bay pays nothing for it, and it is a mishap.
- *Opening a vent while a tank feeds a sunlit pipe.* The load goes overboard.

Nothing is random. Nothing moves until the player lets the sun in.

**It lasts the whole shift.** Three groups of pipe need the light let in at three different times:
1. The deck lines and tank spurs lie behind the low strip.
2. The loading line crosses the deck between tanks 1 and 2 to a flange on the port side, where stations plug in. It lies behind the middle and high strips and behind tank 2, so the tanks have to go and most of the hood has to come off before the sun reaches it. It was left full with its valve shut. This is the real trap called a dead leg. Someone who forgets it gets a burst late in the shift.
3. The engine line runs indoors, through the lock and the pump room. It stays full until the barge side over it is off, which means venting the rooms first.

How late the last pipe goes dry depends on the route: anywhere from a third of the way through a scripted shift to its last minute.

**As found.** Tank valves 1 and 2 open, 3 shut. Both cross valves, both vents and the loading valve shut. Every pipe is full, everything is in the shade, and nothing moves.

**How the player sees it.** There is no air here, so no frost. Each pipe has a window with the liquid level in it and a strip of eight lamps that fills as the pressure climbs, blue, then amber, then red. A valve lever lies along the pipe when it is open and across it when it is shut. The gas from a working vent is a visible plume, and it stops when the section is dry. Under the crosshair, only when aimed at a pipe: "Shut in, in the shade, 300 kPa", "Boiling off, 40% left, 150 kPa", "70% full, end frozen over. Needs sun", "Dry, safe to cut". In the hazard list at most one line, and only while a pressure is climbing. It names the line: "Aft line 1550 of 2000 kPa". The warnings name the pipe that will let go, once, again past half way, and again if the way to help it changes. They offer only what can still be done: a vent, a named valve that leads to a way out, or shade. Sound: ticking and creaking that rises with pressure.

**Prompts.** "Shut tank valve 1", "Open the bow vent", "Open the stern vent, through the engines", "Open the valve between the front and middle lines", "Open the valve between the front and loading lines". Every line carries its name in stencil, the same words the prompts use. Past half way to a burst its collars weep gas, more as the pressure climbs. A burst pipe is torn in two and the stubs stay in their clamps, worth nothing.

**The new skill.** On the other ships you make the danger go away and then take the ship apart. Here taking the ship apart is what changes the danger. The player asks two questions before every panel: where will the light land, and where will the gas go?

**With the older systems.**
- *Air:* the aft line runs through the pump room, which holds air. A cut or burst inside a closed room adds 60 kPa to it, never past 200 in all, and the room then follows the Paper Heron rules.
- *Loaded steel:* the edge rails that pull the hood tight are under tension, so opening the top of the shade means standing to one side.
- *Power:* the hood's cells and the battery feed the pumps and engine heaters through one breaker.

**How it is not Tin Orchard or Winter Assembly.** Nothing burns. There is no purge: the thing that empties the pipe is the thing that bursts it. The load is cargo that pays by how full it arrives. The threat is a place, and the player moves its edges with every cut.

### Pipe plan
```
      tank 1            tank 2            tank 3
        |                 |                 |
    [valve 1]         [valve 2]         [valve 3 SHUT]
        |                 |                 |
 +-- FRONT line --[X]-- MIDDLE line --[X]-- AFT line -- wall -- pump room --[stern vent SHUT]-- four engines
 |      |
 |   [loading valve SHUT] -- loading line, across the deck to the port flange
[bow vent SHUT] -- mast                              [X] cross valves, SHUT
```

### Real practice
Read only as search extracts, because this build machine cannot open the pages. Check them before quoting.
- Liquid must not be shut in between two valves, and each such section needs its own relief: [Berkeley Lab](https://ehs.lbl.gov/service/cryogenic-liquid-safety/pressurization-and-explosion-hazards/), [Argonne National Laboratory](https://www.phy.anl.gov/division/esh/Cryogenic/4%20methods.htm) (liquid nitrogen trapped in a transfer line by a wrongly operated valve), [CGA PS-28](https://webstore.ansi.org/standards/cga/cgaps28) on the small relief valves fitted for it.
- Why this ship has no working pipe reliefs: the tow crew capped them, because a pipe venting to space pushes a towed ship off line. The caps are on the model.
- One litre of liquid makes about 700 litres of gas ([University of Glasgow](https://www.gla.ac.uk/myglasgow/seps/az/cryogenicsubstances/) gives 750 as a rough figure).
- Liquid nitrogen let straight out into a vacuum partly freezes. The vents hold back pressure for that reason, and only gas leaves them. A cut pipe does throw some snow.
- Balls on skirts with a heat break: [Moss-Rosenberg patents](https://patents.google.com/patent/US4220255).
- Gas carriers drain their lines and warm them before a dry dock ([outline](https://sea-man.org/tank-warming-up.html)). Here the sun does the warming.
- Cold liquid kept for months in space behind a sunshade: [NASA depot paper](https://ntrs.nasa.gov/citations/20120010675), [US 8196869](https://patents.google.com/patent/US8196869).
- Engines that heat a waste gas electrically: [resistojets](https://en.wikipedia.org/wiki/Resistojet_rocket), tested on heated nitrogen at 191.6 s ([NASA](https://ntrs.nasa.gov/citations/19850057477)).

## Rooms
| Room | Where | Holds | Lining |
|---|---|---|---|
| Mooring room | bow of the barge, no air | Winch, lines, fenders | bare frames, grey paint |
| Walkway | barge, under the balls, 14.7 m, no air | The balls bulge through the ceiling in their skirts. Lockers, spare pipe, gaskets, the cable run, the booster pumps under each tank | foil quilt |
| Lock | barge, z 4.6 to 6.4, 101 kPa | Two doors, suit locker, the aft line coming down from the deck | bare paint |
| Pump room | barge, z 6.4 to 11.2, 101 kPa | Engine line, stern vent valve, battery, breaker, heater set | green paint |
| Control room | tower, 101 kPa, reached by a hatch from the pump room | Load console and seats at the window, a bunk deck below | cream panels |

## Order of work
A good shift:
1. Shut tank valves 1 and 2. Open the bow vent, the stern vent, and the valves that give the middle and loading lines a way out.
2. Vent the two rooms and open the breaker.
3. Take the low hood panels off one bay at a time. Watch the plume and the gauges, and wait or work elsewhere when the pressure starts to climb.
4. Cut out the dry pipes and valves.
5. Free the tanks from their skirts, from the deck and from the walkway. Take them out to port while the middle and high strips still shade them, well clear of the tower, and on to the Vault, full.
6. Open the loading valve before the rest of the hood goes. Strip the hood, wait for the loading line to dry, cut it out. Stand to one side of the edge rails.
7. Take off the starboard side of the stern to let the sun onto the engine line. Cut it out when it is dry.
8. Engines, tower, barge, keel.

Which strip comes off first does not matter much, as long as the tanks are gone before they have warmed through. Starting inside does matter: the tanks sit in the sun while the player works below.

## Work orders
Deliver the nitrogen tanks, 75% full (3). Deliver the kettle engines (4). Lose nothing, salvage 75%.

## Name search
Searched on 2026-12-27: general web, Steam, itch.io, BoardGameGeek, DriveThruRPG and Goodreads for "Borrowed Shade", also as a starship name. Found: a skill called Borrowed Shade in the itch.io playtest Jelly Duel, an illustration with that title, a small open source game called Borrowing Shade, and games called Borrowed Shadow. No game, tabletop game, book or ship with this exact title turned up. That is what a search found, not proof that nobody uses it.

## Shared lines touched
Added at the end of a list or beside like lines, unless it says otherwise.

| File | What |
|---|---|
| `src/ships/mod.rs` | module, five roles, four styles, `Line::Cold`, two part fields (`kpa`, `sun`), a sixth row in `PAR`, `SHIPS`, `LOADED`, `JOBS`, and the sixth arm of `build` |
| `src/sim.rs` | `deliver` pays nothing for a wet pipe and does not count a tank under 75% full; `slip_each`; fifth score in `OPENS`; `Ext.more`, which holds best, orders and score for ships after the fifth; `score_of` and `orders_of`, used where the arrays were read directly; `which < 4` became `which < SHIPS.len() - 1`; a few cold fields |
| `src/systems.rs` | one line in each of `systems`, `usable`, `press_use`, and two in the cutting code |
| `src/render.rs` | lit state of the new valves and pipes |
| `src/lib.rs` | save tail for later ships, six-long lists in the state, crosshair words, gas and pressure in the state, menu camera starts to port for this ship |
| `src/cold.rs` | new file: the whole system |
| `web/src/models.js` | four styles, cold pipe, cold valve, room lining, a flat hatch in `Door`, `param[3]` turns a breaker to face the room, no sill words over a window. **Seen on other ships too:** MIND THE SILL now sits on a small plate clear of the ribs, box-shaped `Gauge` parts get dials (Quiet Thunder's Barometer rack was a blank box), upright `Pump` parts swap a stray slab for a round foot (Quiet Thunder's gyro) |
| `web/src/shaders.js`, `geo.js` | solar cell material, level and pressure lamps |
| `web/src/parts.js`, `ui.js`, `main.js`, `fx.js`, `audio.js` | words, one hazard line, one warning, accent colour, gas jets, five sounds; the menu starts on the last open ship for any number of ships |
| `tools/audio/sfx.py`, `loops.py` | `flash`, `pipe_burst`, `pipe_tick`, `boiloff`, `simmer` |
| `tools/browser-test.mjs`, `shot.mjs` | sixth ship |
| `tools/scenes.js` | **A bug fixed:** `T.pos` read a piece's rotation as its position, so the older browser tests aimed near the origin and passed by luck. They still pass now that it reads the position |
| `web/style.css` | the ship list is set a little smaller so six names fit where five did; a smaller title on windows under 480 px high |
| `README.md`, `docs/DESIGN.md`, `docs/AUDIO.md`, `docs/PROGRESS.md`, `examples/bench.rs`, `examples/names.rs`, `web/audio/manifest.json` | the sixth ship, its numbers and its sounds |
| `tests/` (`cutting`, `score`, `structure`, `systems`, `deliver`, `play`) | loops over six ships, a structure test for this ship, the scripted player learns the cold valves and takes low panels from the bow back |

**Saves.** The 12-number save is unchanged. The second key gains three numbers at its end, only once this ship has been scored. A player who had already scored 700 on Winter Assembly finds this ship open.

## Reviews

### Review 1: is the idea good enough? (on paper)
Reviewer saw the design, the rules of the five ships and their pictures. Verdict: not ready. Twelve faults.

| Fault | Answer |
|---|---|
| 1. The good shift drained every pipe with four valve presses, so the sun never mattered | **Fixed.** Pipes no longer dry by themselves. Only sunlight dries them, so every player has to let the sun on every pipe, with the valves set right |
| 2. Leaving a tank open made pipes safe in the sun for free | **Fixed.** Now the boil-off comes out of that tank and the pipe never dries |
| 3. It was Tin Orchard with a slower purge, and three pale tanks in a row look like it too | **Fixed for the rule** (no purge, the hazard is the tool). **Partly for the look:** balls are now 4.3 m wide and sunk in the deck. Three stays: the silhouette of a ball-tank gas carrier is the point |
| 4. Frost needs damp air, and there is none in a vacuum. The iced reliefs fail the same way | **Fixed.** Sight glass, gauge and cold paint instead of frost. Reliefs were capped for the tow |
| 5. Five rules, not one | **Fixed.** Brittle steel, thawing and splash are gone. One rule with a way out or without |
| 6. A weeping flange in a shut-in section contradicts the rule | **Fixed.** Gone |
| 7. Brittle deck plates were an unannounced trap | **Fixed.** Gone |
| 8. Towing a full tank through sunlight punishes the right order | **Fixed.** Loss is over five minutes, shown on the label, and the same in any order |
| 9. A splash in the pump room was close to losing the shift | **Fixed.** Damage and room pressure are capped |
| 10. Open ends, reopened valves and jets were undefined | **Fixed.** Stated above |
| 11. No prompts were written, vents were not named as vents, too many gauges on the display | **Fixed.** Prompts written, valves renamed, gauges are on the pipes and not on the display |
| 12. Brittle frozen steel is already in Hardspace: Shipbreaker | **Fixed.** Removed |

### Review 2: would an engineer laugh? (on paper)
Reviewer ray-traced the drawing with the game's own sun. Verdict: not buildable as drawn. Twelve faults.

| Fault | Answer |
|---|---|
| 1. "Sunk to a third" could be read two ways, and in one of them the low strip shaded nothing that mattered | **Fixed.** Deck is 1.43 m below centre, line at x 2.55, strip split moved to 6 degrees. A test will check that each strip shades what the table says |
| 2. The loading line was hidden by the hood, not only by tanks, so the text was wrong | **Fixed.** Text now says what really hides it: middle and high strips and tank 2 |
| 3. A walkway under the balls did not fit | **Fixed.** Barge is 3.2 m deep, 2 m clear under the balls |
| 4. The control room looked into the back of tank 3 | **Fixed.** Tower to y 5.4, sill above the ball tops |
| 5. The lengths did not add up | **Fixed.** Every z is given |
| 6. Tanks would snag on the stern block | **Fixed on paper:** the tower is 4.2 m wide, narrower than the barge. Will be checked with a scripted tow |
| 7. The stays had nowhere to land and crossed the tanks | **Fixed.** No stays. Tensioned edge rails between rib tips |
| 8. Tight under the hood | **Fixed.** Radius 4.0, ribs outside. 1.6 m between ball and hood |
| 9. No thrust line | **Fixed.** Bells in a square, swivelling |
| 10. A false claim about round shapes, and a menu camera that would show only the hood | **Fixed.** Claim removed, camera to port |
| 11. "Lights the pipe ahead" was overstated | **Fixed.** 1 m at the pipes |
| 12. No lock, a valve named two ways, an empty walkway | **Fixed.** Lock added, names settled, skirts and pumps are worked from the walkway |

### Review 3: is the hazard clear, fair and impossible to cheat or ignore? (first build ready to cut)
Reviewer wrote experiments against the rules and changed the scripted player. Verdict: not good enough. Ten faults, nearly all proven by running.

| Fault | Answer |
|---|---|
| 1. One cut on the plain weld between an open valve and its tank emptied every pipe in the shade, free | **Fixed.** That joint is now a marked cold collar that bites when wet, and an open end no longer empties anything in the shade. A test cuts every seam on the pipework in turn and checks that nothing dries |
| 2. The warning named a tank or a spur while another line went on to burst | **Fixed.** A line on its way to a burst is named first, and all of them in one message. The display and the banner name the worst one |
| 3. A burst hurt through the deck, and three at once took 71 suit | **Fixed.** Steel stops it. Together they take at most 45 in two seconds. Each burst is its own mishap |
| 4. Ignoring the cold cost only 120 to 175 points | **Fixed.** Each wet cut counts and halves the price of the pipe. The same careless player now loses all 250 safety points, 450 to 1,200 marks and 30 suit, for 11 to 108 seconds saved, worth nothing in speed points |
| 5. One cut from out of range dried everything | **Fixed** with 1 |
| 6. "Open a vent" when both were already open | **Fixed.** The words come from what is still shut |
| 7. A full pipe earned full pay | **Fixed.** It earns nothing and is a mishap |
| 8. Opening a valve onto a missing pipe drained in the shade | **Fixed** with 1 |
| 9. The service kit upgrade removed the pacing | **Fixed.** Upgrades do not change the vents |
| 10. A dry pipe could refill without a word | **Fixed.** "Open. Liquid ran into a dry pipe. It is not safe to cut now." |

Two existing checks, both written for this ship, were changed because the rule changed. A cut end used to empty its pipe within 4 s in the shade; now it must not, and must dry it once the sun is on it. The browser test looks for the name of the line instead of the word "Pipe".

It found no way to get stuck. It did not cover a held plate as shade, a split hull with a pipe attached, taking the ship out from under the hood, the breaker left on, or a loose tank in the sun.

### Review 4: the whole shift
Reviewer timed the scripted player minute by minute, tried eight other orders of work and compared the last four ships. Verdict: not ready. Twelve faults.

| Fault | Answer |
|---|---|
| 1. The hazard was over 11 to 22% of the way into the shift | **Fixed.** Each pipe now dries only by its own light, so the loading line and the engine line have to be opened to the sun later, at different times. The last pipe now goes dry at 81 to 90% |
| 2. One set of valves removed the hazard: the whole low strip could go at once | **Fixed.** Vents carry less and pipes take longer to dry. The whole strip at once bursts a line even with both vents open. One or two panels at a time is fine. Tested |
| 3. The first mistake lost "Lose nothing" in 0.17 s | **Fixed.** Ten seconds pass before a tank starts to lose its load, and the menu warning now says to shut the tank valves |
| 4. The tank order paid in full for empty tanks | **Fixed.** A tank under 75% full is paid by what is left and does not count. The order says so |
| 5. Order of work barely matters | **Partly fixed.** The pipes now force three stages. High strip first still scores the same (960 and 987 on two seeds). The false line about it in these notes is gone |
| 6. The tanks can go out before any pipe is dry | **Rejected.** Shutting a tank and taking the cargo out cold, in the shade, is the right way to do it, and it means cutting beside full pipes |
| 7. The dead leg only catches someone who skipped a valve | **Fixed** with 1. Opening the valve early makes it safe, not dry |
| 8. No notice before a tank starts to lose its load | **Fixed.** Label and message |
| 9. The same warning every 6 s | **Fixed.** Tank warnings wait 25 s, and the hazard list shows which tank is losing its load |
| 10. The start view showed no pipe, no valve and no lit hood, and the advice under the crosshair did not say how to dry a pipe | **Fixed.** The shift starts off the starboard bow, looking into the pipe lane. "Liquid in this pipe. Sun dries it if a vent is open" |
| 11. The pipe indoors dried in the dark with the rest | **Fixed** with 1. It now ties the cold to the air in the rooms |
| 12. Marks buy nothing by the sixth ship | **Rejected here.** That is about the whole game's prices |

Found while fixing: the yard clamp held only one keel beam, so when the keel was cut through half the hull floated 65 m off. There are now clamps at the bow, the middle and the stern.

In `tests/cold.rs`, this ship's own test file, the vent test and the drying test were rewritten for the new rule, and got stricter.

`tests/deliver.rs` empties every pipe and wire before it takes a ship apart. It already left fuel tanks full; it now leaves nitrogen tanks full too, because they are cargo. What it checks is the same.

A careless player who ignores the cold now scores 665 and 737 on two seeds, against 1000 and 995.

### Review 5: pictures and sound
Reviewer took about sixty pictures beside the other five ships and measured the sounds. Nobody can listen here. Verdict: not good enough. Fifteen faults.

| Fault | Answer |
|---|---|
| 1. Winch, gauge board, tank gauges and signal box were blank boxes | **Fixed.** Rope drum with motor and brake, dials with needles on their zero stops, lamps and a horn |
| 2. A nitrogen burst looked like burning fuel: fireball, orange sparks, glowing tanks | **Fixed.** It no longer uses the fuel blast. A white cloud, a shock ring, ice, and nothing glows. Tested |
| 3. It sounded like burning fuel | **Fixed.** Own sound, `pipe_burst`: crack, push of gas, torn steel ringing, roar |
| 4. A burst pipe vanished | **Fixed.** Straight pipes tear in two and leave stubs with peeled ends in their clamps. The short bent spurs still go to pieces |
| 5. The lines carried no names, though the game names them | **Fixed** |
| 6. Pipe lettering upside down from the side you work from | **Fixed.** On the upper face, right way up from both sides |
| 7. Tank lettering in a dirty box, letters sliced | **Fixed.** Closer to the shell, between the ribs |
| 8. Level windows sunk in the blue belt | **Fixed.** On a raised rail |
| 9. Ship's name hidden by a rib foot, SHADE alone on the tower | **Fixed.** The name is on two plates on each side; the tower carries the ship's number |
| 10. A loose slab beside every upright pump, and the pumps were drums | **Fixed** |
| 11. Control and bunk rooms dark and bare | **Fixed.** A second lamp each, a notice board, a shelf and pipe runs |
| 12. Tank valve lever hard to read | **Fixed.** Longer, with a banded grip. It is still a tight corner; the prompt says what it will do |
| 13. Pressure lamps cannot be read at 6 m, and unlit ones looked lit | **Fixed.** Unlit lenses are dark, and the collars weep gas as pressure climbs |
| 14. Stern and tower dull | **Fixed.** Ladder, louvres, pipe runs, lamp and number |
| 15. Signs cut by ribs and clamps | **Fixed.** Sign plates, and the breaker label fits its box |

Also: `boiloff` measured too close to the old `vent`, so it is now darker and chugs.

### Review 6: damage to the rest
Reviewer compared this build with the one before it: 30 shifts of the same random input on the five older ships, 259,428 steps, state and save strings identical. Eighteen old and damaged saves lost nothing. Then they broke 36 rules on purpose. Verdict: older ships intact, two visible faults outside the ship, and tests that miss rules.

| Fault | Answer |
|---|---|
| 1. At the biggest UI size the sixth name in the menu was half hidden, and fully on a phone-sized window | **Fixed.** The list is tighter. The browser test now checks every name at every size on three windows |
| 2. Paper Heron's suit locker got this ship's words, because the same key was in the list twice | **Fixed.** Tested for every key |
| 3. The test named after the damage limit passed without the limit | **Fixed.** A new test sets off several bursts at once beside the player. The old test is unchanged |
| 4. Five more rules could break unseen: drained tank fills the order, bursts and wet cuts cost nothing, bursts dent nothing, an old save with 700 does not open the ship, pressure lamps dark | **Fixed.** One test each. Each rule was broken again and each test failed |
| 5. A part without words or a sound without a file was silent. Floor plate and Fender had no words | **Fixed.** Words added, both tested |
| 6. An old build that opens a new save drops the sixth ship's score | **Kept, now stated** in `DESIGN.md`. Old saves loading here is what was promised |
| 7. With every seam cut at once the rules step is 4.7 ms, over the 4 ms budget | **Not fixed.** Winter Assembly already takes 5.0 ms in the same test. Making loose pieces cheaper is a change to the shared core. Now stated in `DESIGN.md` |
| 8. The quality presets were only tested on ship 5 of 5, budgets out of date, a round foot not mentioned | **Fixed** |

### Review 7: a cold look, as a first-time player and as the owner
Reviewer played altered copies of the scripted player: one that ignores the cold, one that does only what the menu says, one that sets the valves right and then cuts whatever is nearest. Verdict: still worse than Winter Assembly, because one round of valves nearly turned the new hazard off.

| Fault | Answer |
|---|---|
| 1. Set seven valves once and the hazard is gone. Six thoughtless shifts, no bursts, pressure at nought in four | **Fixed with a stronger rule.** Gas has to push past every full pipe between it and the nearest way out. The order of the panels now matters all shift. The same thoughtless player on four seeds now scores 667 to 872 and bursts pipes in two of them. Taking the low strip from the bow back scores 912 to 1000 on eight |
| 2. The menu's advice led beginners to burst pipes: nothing about joining the lines, or where the stern vent is | **Fixed.** The menu names all three steps and the order. Warnings name the valve that leads to a way out, and say the stern vent is in the pump room |
| 3. The warning named one pipe and another burst | **Fixed.** One choice for both: the longest full pipe with the sun on it. Spurs go by the number of their tank. Tested |
| 4. The same warning up to 24 times | **Fixed.** Once, again past half way, again if the way to help changes. Tested |
| 5. The words at a wet seam said sun would dry it even when a tank fed it | **Fixed.** The seam now shows the state of that pipe and what to do |
| 6. A room open to space "is filling with gas" | **Fixed.** Tested |
| 7. The notes gave a false figure for when the last pipe goes dry | **Fixed.** Now says it depends on the route |
| 8. A shorter job than Winter Assembly for more pay | **Rejected in part.** Pay rises with each ship and par is measured, not chosen. It is shorter, by half. The owner sets the final order and may move it before Winter Assembly |
| 9. The hood hid the pipes at the start | **Fixed.** The shift starts lower and nearer the middle, looking down the pipe lane past the bow vent's mast |
| Sources: one link gave the wrong figure, one was out of date | **Fixed** |

**Changes to the scripted player.** It took low panels in any order. With the stronger rule that burst a pipe in three of eight shifts. It now takes them from the bow back, as the menu says. What it has to reach is unchanged. It still burst one pipe in one shift of eight.

**Par.** Fastest of eight is 584 s, so par is 1170 s. Times: 802, 785, 609, 654, 690, 694, 736 and 584 s, 98% or more every time.

## Pictures
In [docs/shots/ships/borrowed-shade](../shots/ships/borrowed-shade): two outside, two inside, the hazard (the aft line close to bursting with the shade off), and the menu.
