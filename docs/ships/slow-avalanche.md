# Slow Avalanche

An ore carrier. Very large. New hazard: **machines still running**. Original hazard: **power**.
Status: ready to cut. All seven reviews done. Source: `src/ships/avalanche.rs` and `src/machines.rs`. Its own tests: `tests/avalanche.rs` and `tests/machines.rs`. Pictures in `docs/shots/ships/slow-avalanche/`. Par 2290 s: double the fastest of eight scripted shifts with the seamless welds and pulling bays (1146 to 1771 s, 99 to 100%, scores 896 to 948). Nobody has listened to its sounds, played it as a real newcomer or measured it on a real graphics card.

The machine rule was written on another ship, Patient Hammer, which is not in the game. Where the log below says "the lead", it means that ship.

## The job
Raw ore is mostly waste rock. Hauling waste is dear, so this ship works through its load on the way home. It crushes the rock, picks out the ore, grinds what is left to sand and **throws the sand out of the back to push itself along**. The waste is the fuel. That is why the line never stops: with no waste to throw, there is no engine.

It starts a trip with a full rock hold and empty cribs, and ends with an empty hold and full cribs. That is how it came to the yard.

Menu text
- Kind: Ore carrier
- Blurb: Crushes ore on the way home and throws the waste out behind it.
- Warning: Every machine is still running. Stop it, pin it, then bleed it. The coils stay live until the breaker is open.

## How the rock moves
The drive gives a faint weight that points **aft**. Nothing falls down. Every hand-over is either aft, or pushed.

| Step | From | To | What moves it |
|---|---|---|---|
| 1 | Rock hold | Throat, z -11.6, y 0.4 | Weight aft, down the funnel. The **sweep** arm turns round the hold and scrapes the walls so rock does not hang up |
| 2 | Throat | Foot of the gallery, z -7 | The **swing jaw** hangs over a fixed jaw. The gap narrows aft, so rock works its way through as it breaks. It leaves over the top edge of the drag plate |
| 3 | Foot, y 1.5 | Head, z 6.5, y 5.6 | The **drag plate**, a low blade in the bottom of the trough, shoves the bed of rock up the slope a stroke at a time |
| 4 | Top of the bed | Three cribs | The **kicker bar**, outside on the port side, drives three heads through the port wall, over the top of the plate. Each head knocks ore off the top of the bed into a chute on the starboard side, and the chute turns it down into a crib |
| 5 | Head | Mill, then a bent chute to the loader wheel | The mill is a drum in a closed casing. It runs off the breaker and nothing outside it moves |
| 6 | Mill chute, y 3.6 | Breech, y 0.4 | The **loader wheel**, a thick disc with one pocket. It takes sand at the top, turns half round and gives it to the breech at the bottom |
| 7 | Breech | Out | The thrower: four rails through three coil hoops |

The plate works in the bottom 1.1 m of the trough and the kicker heads never come lower than 1.3 m. The sweep, the jaw and the wheel are each in a room of their own. So no machine can touch another, wherever either is stopped. A test walks every pair through every position.

## Shape
Side view, bow to the left:

```
     ______      [cab]                      ____mill
  __/      \__   [   ]              ___---===|    |
 |   rock     \__|jaw |     ___---===         |    |___
 |   hold      __|house|---===   |   ore  ore  |stern|===O====O====O=|
  \__      __/  |____|  [ore][ore] |  [ore]   |house|
     \____/ =====================keel=========|=====|
```

- A huge blunt eight-sided hold, a small two-storey cab behind it, then **one long conveyor climbing over a level row of ore cribs** to a tall mill house. Sky shows through the wedge between the conveyor and the cribs.
- The ore is in plain sight. The cribs are open ribs with rough set ore bulging between them.
- The kicker bar, 8.4 m long, heaves in and out on the outside of the port side. This is the first motion a player sees.
- The thrower is an open frame with hoops round it. You can see through it and fly through it. No bells, and not a closed barrel.
- No existing ship is widest at the bow, has a slope for its longest line, or carries its load in the open.

## Why it is this shape
- The hold, throat, jaw, breech and thrower share one line at y 0.4, so the push goes through the middle of the load.
- The line has to pass over the cribs to fill them, so it climbs. The wheel brings the sand back down to the thrower.
- The cab is just high enough to see over the hold to the mine's loading chute.
- The power plant was lifted out before the tow. An empty cradle and capped pipes are left on the stern house roof. Batteries and bottles still run the line.

## Layout (metres, bow at -z, y up, outside sizes)
| z | What | Size |
|---|---|---|
| -21.5 to -11.6 | Rock hold. Eight-sided. Loading hatch 2.6 m, open, in the bow lid | Centre y 0.4. Radius 3.9 at the lid, 4.4 from -19.5 to -15.5, 2.4 at the throat |
| -11.6 to -6.4 | Jaw house. Open side door to port, 1.5 by 2.2 | Half width 2.4, y -2.4 to 3.2 |
| -10.9 to -7.9 | Crew cab on the jaw house roof, two storeys, 0.9 to starboard. Door aft. 1.4 m opening in the floor between | Half width 1.4, y 3.3 to 7.7 |
| -6.4 to 6.4 | Gallery. 17 degrees. Clear inside 2.4 wide, 2.5 high. The port side is open between the ribs above the trough wall | Centre y 1.5 at the foot, 5.6 at the head |
| -5.6 to 5.4 | Three cribs, 3.4 m long each, with gaps | Half width 2.3, y -2.4 to 0.1 |
| 6.4 to 12.5 | Stern house. Pump room, then the wheel and its wall at z 9.2, then the breech bay | Half width 2.7, y -2.4 to 4.4 |
| 6.4 to 10.6 | Mill house on top of it | Half width 1.9, y 4.4 to 7.6 |
| 12.5 to 21.5 | Thrower. Four rails, hoops at z 15.9, 17.7 and 19.5 | Hoops 1.9 m radius, on the middle line |

**Keel.** One straight box keel at y -3.1, z -13.5 to 13.5, in butted lengths. The jaw house, cribs and stern house stand on saddles on it. Its front end goes under the narrowing funnel and carries it on a saddle; four long struts tie the widest hold frame back to the jaw house. Its back end carries a thrust post under the breech. The length under the middle crib is the anchor and goes last.

**Gallery ends.** The jaw house and mill house walls each have a square opening. A frame closes the gap where the slope meets the upright wall.

**Gallery legs.** Pairs of legs splay round the cribs to the keel saddles, not on to the ore.

## Ways in
Each is at least 1.4 m clear.

| Way | Where | What guards it |
|---|---|---|
| Loading hatch | Bow lid into the hold | The sweep, 1.5 m inside |
| Throat | Hold to jaw house | The swing jaw |
| Side door | Port side of the jaw house | Nothing |
| Cab door | Aft face of the cab, on the roof | Nothing |
| Gallery | Any opening between ribs on the port side | Kicker heads high, drag plate low |
| Pump room door | Port side of the stern house | Nothing |
| Mill hatch | Opening in the mill house floor from the pump room | Nothing |
| The wheel's pocket | Pump room to breech bay, 1.4 m, open to you only while the pocket waits at the bottom | The wheel |
| Stern hatch | Above the thrower into the breech bay | The first hoop's arc |

## Machines
Stop, pin, bleed, as the lead ship has it. Beat 12 seconds. Pins go in from outside the reach while the pointer is in the notch; a stopped machine creeps; only DEAD is safe to cut.

| Machine | Over the beat | Mark | Handle | Pin | What it asks |
|---|---|---|---|---|---|
| Kicker bar | rests out 0-7, strikes 7-7.45, rests in to 8.4, back out by 10, rests out | out | forward face of the port gallery leg | the kicker rail, about 5 m from the handle | The plain one, out in the open. A good first |
| Sweep | one full turn in 11.2 seconds, rests to 12 | arm straight up | bow lid, beside the hatch | on the hub, from in front | It passes its mark once a beat. Pull early |
| Swing jaw | snaps shut 0-0.45, shut to 2, opens 2-7, open to 12 | open | outside the jaw house, aft of the side door | same wall, forward of the door | Heavy. Handle and pin are on two faces of the same wall |
| Drag plate | aft 0-4, waits to 5.5, back 5.5-9.5, waits at the foot | foot | mill house, at the **head** | jaw house, at the **foot** | 13 metres apart. Fly the outside |
| Loader wheel | half turn 0-2.5, waits to 6, half turn 6-8.5, waits | pocket at the bottom | pump room | breech bay, on the **far side** | It is a door. Stopped short, it shuts you out |

The bow bottle (sweep and jaw) stands on the jaw house wall, off the pump. The line bottle (drag plate and kicker bar) and the stern bottle (wheel) stand in the pump room, on the pump.

## Power
- The breaker is in the breech bay, on the aft face of the wheel's wall, so you have to be in the bay to see it.
- Two ways: through the wheel's pocket (12 second beat) or in at the stern hatch, inside the reach of the first hoop (arcs for 1.4 seconds in every 5, hum first). The arc reaches about 4 m, so it covers the hatch and the last metre of the bay. The breaker and the wheel pin are more than a metre clear of it.
- The line and stern bottles do not stay bled until the breaker is open. The bow bottle does. The hoops then drain for 14 seconds.

## Rooms
None has air. The last crew let it down before the tow.

| Room | Lining | What is in it, what you do there |
|---|---|---|
| Rock hold | Bolted wear plates, scraped bright in rings by the sweep, black in the corners | Sweep, hub on a three-legged spider, last lumps of rock wedged above the throat. Stop and pin the sweep; take the biggest space on the ship apart from inside |
| Jaw house | Bare steel, grease round the bearings | Fixed jaw, swing jaw, motor, plate pin. Pin the jaw and the plate |
| Gallery | Ribs, thin sheet, a steel trough worn bright, dust in the corners | Drag plate, three chute mouths |
| Pump room | Black sound matting | One pump, two bottles, two battery banks, wheel handle. Bleed the bottles |
| Mill house | Grey sheet, dust | Mill drum, bent chute, plate handle |
| Breech bay | Black sound matting, scorched near the breech | Breech, breaker, wheel pin |
| Crew cab | Cheap cream enamel | Down: two bunks, locker. Up: desk and seat at the one big window |

## Ore
Broken ore would drift, so each load is sprayed with a binder and **sets hard**. That is why the cribs need no walls. Each crib holds two blocks of set ore, port and starboard, about 1.9 wide, 2.1 high and 3 long, strapped to the crib ribs. Cut the straps and the side rail and a block goes straight out **sideways**, with nothing in its way. They go to the Vault. A block cannot be split, so a test sends one from each side home.

## The corporation
**Skarnholt Extraction.** Its ships are made to be worn out. It shows only in how the ship is built:
- One paint: red lead primer, with no top coat. One chalk-white band with the name and hull number.
- Stencils a foreman needs: WEAR LIMIT 20 MM, PLATE 14, TURN AND REFIT.
- New plate bolted over old plate.
- One leg, one bracket, one hatch, used everywhere.
- Large numbers on the line, so a hand can be sent to BIN 2 or KICKER.
- One window.
- Ore dust on everything, thickest on faces that look aft or stand in a corner.

## Order of work
1. Along the port side: stop and pin the kicker bar.
2. In at the jaw house side door: jaw. Back out and forward to the bow lid: sweep.
3. Aft to the pump room and up into the mill house: stop the drag plate, race it to the foot, pin it in the jaw house.
4. Stop the wheel on its mark, go through, pin it from the far side, open the breaker. Or come in past the hoops.
5. Back to the pump room and bleed the two bottles there. The bow bottle is on the jaw house wall and can go first.
6. Strip, in any order. The ore hangs off nothing that moves, but the kicker's rail struts pass close to its latches, so pin the kicker first. Conveyor from the head down, chutes, mill house, cab, thrower, stern house, hold from the lid aft, jaw house, keel.

The bow is a job of its own: pin the sweep and the jaw, bleed the bow bottle beside the jaw's handle, and the hold and jaw house can be stripped while the line still runs behind you.

The hold struts and thrust struts are still under load, so there is something to stand clear of late in the shift.

## Where the money is
Set ore to the Vault: six heavy blocks. Coils, pumps, mill drum, motor, bottles and machines to the Workshop. The rest is Press metal.

## Part budget
The drawing batch holds 1200 (two for each seam, one for each part, and the pieces the player cuts). Winter Assembly uses 969. The aim is 950 or less.

| Section | Hangs from | Parts | Seams |
|---|---|---|---|
| Hold, lid, spider, sweep, rock | Keel saddle, four struts, jaw house front wall | 38 | 66 |
| Jaw house, jaws, motor | Keel saddles | 20 | 36 |
| Cab | Jaw house roof | 14 | 26 |
| Gallery, legs, chutes, plate, kicker bar | Legs to keel saddles, both end walls | 38 | 68 |
| Cribs and ore | Keel saddles | 24 | 48 |
| Stern house, wheel, breech | Keel saddles | 26 | 44 |
| Mill house, mill | Stern house roof | 14 | 24 |
| Thrower | Stern wall, thrust post on the keel | 14 | 28 |
| Keel, saddles | Yard clamps | 12 | 18 |
| Handles, pins, bottles, pipes, power | Whatever they stand on | 30 | 38 |
| Total planned | | 230 | 396 |
| Total built | | 207 | 352, 911 entries in the batch |

## Sources
- Machines that hold or push ore, for lines where it will not lie on a belt by itself: [high-angle conveying study](https://stacks.cdc.gov/view/cdc/206598/cdc_206598_DS1.pdf).
- Sorting ore on a belt after the first crusher, with air jets or mechanical paddles, to drop waste early: [US11247241B2](https://patents.google.com/patent/US11247241), [CA955890A](https://patents.google.com/patent/CA955890A/en).
- Mass drivers as engines that throw waste rock: [Mass Drivers III, NASA Ames study](https://space.nss.org/settlement/nasa/spaceres/III-3.html), [Retrieval of asteroidal materials](https://space.nss.org/settlement/nasa/spaceres/IV-2.html).
- A swing jaw must be blocked itself; a stopped flywheel is not enough: [MSHA final report, 4 January 2023](https://www.msha.gov/data-reports/fatality-reports/2023/january-4-2023-fatality/final-report). A locked-out crusher still let go of stored energy: [MSHA, 10 November 2014](https://www.msha.gov/data-reports/fatality-reports/2014/fatality-25-november-10-2014/final-report).

These were read as search summaries, not in full.

## Name search
2026-12-27, web search, plus a search limited to Steam, BoardGameGeek, DriveThruRPG, itch.io and Fandom.
- "Slow Avalanche": no exact match. Near: Avalanches and SGS Avalanche (Steam), Avalanche Crash (board game), several itch.io games called Avalanche.
- "Skarnholt": no exact match. Near: Carnholt (itch.io and Steam), Skarn (a Diablo Immortal boss), Skarhult Castle.
- "Dunmarrow" was dropped: another ship in this yard uses it.

That is what the searches showed. It is not a clearance.

## Lead's rule
The rule is `src/machines.rs`. Since the reviews: a cut that would tear a live machine loose now waits until the same seam has been marked for a quarter of a second, and a machine that was started again takes its full time to stop.
- The lead's newer rule warns about any cut that frees a live handle or pin, so this ship's own longer lists of what holds a machine are gone.
- The drag plate's straight slide is given to the rule as an arc of 800 m radius, because a straight slide is guarded by one upright box and this one climbs a slope.

## Shared lines touched
All small, all at the end of a list where there is one.
- `src/ships/mod.rs`: module, `PAR`, `SHIPS`, `JOBS`, `build`. `src/sim.rs`: `N` (how many ships) in place of a written five or six, one more number in `OPENS`.
- `src/lib.rs`: save numbers for any count of ships, three more for each ship past the fifth and only once it has been worked; `gears` (where each machine is, for sound) and `dials`.
- `web/src/main.js` accent, `lw-more` (later ships' numbers, safe from older builds), `--row` (ship list height; also `web/style.css`), `parts.js` lines and stencils, `models.js` one hook to `avalanche.js`, `fx.js` dial pointers and gas, `audio.js` one loop for a running machine, `main.js` hands it `gears` and lets the menu open on any ship.
- `tests/`: loops run over every ship, one more `finish`, one more seam test, helpers wait for coils to drain. `tools/`: open masks, views.

## Review log
### Review 1 of 7: idea, job, corporation, hazards (paper)
Fixed:
1. There was no store for raw rock. The bow is now a closed 640 m3 rock hold, four times the ore bins. The open mouth and the feed plate are gone.
2. The gallery solved itself. The plate's handle and pin are now at opposite ends, the plate fills the whole section, and the kickers sweep across the run between them.
3. Steps and handles disagreed. One table now gives beat, mark, handle and pin for each machine, and the order of work was walked against it.
4. Kicker handles were inside their reach and the walkway was a free shelter. Handles moved outside, walkway removed, cross-section written.
5. The breaker was one free switch. It now sits behind the ram on one side and live coils on the other. Cutting in is allowed and its limits are written down.
6. Kickers hit an empty trough. They now swing just ahead of the plate, and there is one for each bin.
7. The slope was justified by gravity that is not there. It now joins an on-axis hold to a stacked stern house.
8. Ore bricks had no press. Now ore set with a binder, in the bin's own shape.
9. Lump size, throat, jaw gap and gallery agree at 1.2 m.
10. Power plant: removed before the tow, empty cradle left. Bottles placed. Throwers said to run empty.
11. Coils moved so that no arc reaches indoors.
12. Corporation lines that read as satire are gone.

Rejected, with reasons:
- "Stripping needs a danger of its own after everything is locked." The brief allows one original hazard. Every ship is calm once made safe, and that is the reward. Instead the hold can be stripped while the line still runs, which is the player's own choice of risk.
- "Coils are already taught by Quiet Thunder." True, and that is what "one original hazard" means. What is new is that they guard the breaker.

### Review 2 of 7: engineering, silhouette, rooms, order of work (paper)
Fixed:
1. The lead's rule had changed. Machines, handles, pins, bottles and order rewritten against `0598f08`.
2. Kickers could not reach across the trough. Now one bar outside with three heads that slide straight through.
3. Plate and kickers collided. They now work at different heights and can never meet.
4. The coils did not guard the breaker. One thrower on the middle line, first hoop moved in, breaker placed where it can only be seen from inside the bay.
5. The stern house had no door. Every way in is now listed with its place and guard.
6. No keel line. One straight keel, saddles, hold struts, thrust post, anchor named.
7. Set ore could not get out. Open cribs, blocks side by side, out sideways.
8. "No way past the plate" was false. The claim is gone: over the plate and between the heads is a way through.
9. The line did not connect. A table gives every hand-over and what moves it. The wheel brings the sand down.
10. The gallery did not fit the jaw house. Taller jaw house, closing frames at both ends.
11. The outline did not say ore carrier. Ore in the open, conveyor clear of the cribs, motion outside, open hoops for barrels.
12. Two rooms were boxes. The sweep gives the hold a machine and a task; the stern house is now three rooms with contents. The wrong "largest plates" claim is gone.
13. Tight places. Every way in is at least 1.4 m; the trunk is gone.
14. Supports and part count. Table above.

Rejected: nothing. A plan drawing to scale was asked for; the numbers above stand in for it until the hull can be drawn by the game itself.

### Review 3 of 7: first built
Verdict: no. Eleven faults.

| Fault | What was done |
|---|---|
| The coil banner hid the reach warning 2.6 seconds in every 5, all over the ship | Being in a machine's reach is now said first (`ui.js`, one condition moved) |
| Two green cuts could send a live machine's handle and pin to a bay, and lock a second machine for good | Whatever carries a handle or pin now counts as holding its machine: marked live, and 20 safety to cut. New test |
| The first hoop's arc came through the stern wall to where the breaker and wheel pin are worked | First two hoops moved aft (15.9 and 17.7). Every control is now at least 1.6 m plus a margin clear. New test |
| Every scripted shift took one arc | The script now waits for the quiet part, as a person can. No arc in any of eight shifts |
| No test covered the wheel as a door | New test flies it: stop, through the pocket, pin, breaker, from handle to pin in 4 seconds, no damage. The scripted player goes that way too |
| The tests excused the arc and ignored arcs at controls | The excuse is gone; new test above |
| Machines struck at 0.42 m, warned at 0.3 m | Warns at 0.6 m (`lib.rs`, one number). New test: no unannounced blow |
| Handles and pins all looked and read the same, red on red | Yellow plates with the machine's name on the plate and in the aim label: Kicker, Sweep, Jaw, Plate, Wheel |
| The jaw's handle was inside the jaw's room, partly in its reach | Moved outside, on the same wall as its pin, the door between them |

Not taken:
- "Nothing is in clear view from the start." No ship shows its valves from the start point, and finding them is part of the job. The plates can now be read from about 10 m.
- Controls still work on a part that is adrift, and a torn-off machine can be charged for again when another one hits it: both are in the lead's rule. The first can no longer happen here without the 20 safety cut.

No cheaper way than the proper one was found: a careful shift scored 906 to 960, wrecking all five machines 641 to 724.

### Review 4 of 7: the whole shift
Verdict: not yet. Five faults, measured on scripted shifts.

| Fault | What was done |
|---|---|
| Three cuts freed the whole stern, five the whole bow; in 3 of 8 shifts 78 to 121 parts drifted off | The yard now clamps the bow, middle and stern keel. A third post and beam under the bow. New test: with every keel butt cut nothing comes adrift |
| Danger ended at 85 seconds and nothing replaced it; the only ship with no loaded parts | Four hold struts and four thrust struts are under load. The scripted player is caught by one in about half of shifts |
| No plan was rewarded: no bottle could be bled before the trip to the breaker | The bow has its own bottle off the pump, on the wall by the jaw's handle. Bow first, with the line still running, is now a real choice. New test |
| The ore was 30% of the ship for 12 latches | Its extra half again in value is gone |
| "The ore can go first" was unsafe advice | The note now says pin the kicker first |

Not taken: more drag far out for loose lumps. That is every ship's physics, not this one's.

Still true: a player who makes the whole ship safe first is done with the machines in about 90 seconds of a shift three times that of a small ship. The rest is stripping, loaded struts, and keeping clear of what floats.

Par: eight shifts took 845 to 1082 seconds, all 100%, so 1690. (Later 1625; now 2290, see below.)

### Review 5 of 7: pictures and sound, beside the other ships
Verdict: do not ship yet. Twelve faults.

| Fault | What was done |
|---|---|
| Running machines made no sound: the page never passed them to the sound engine | Passed on. Checked in a real page: loud beside the sweep, silent 80 m away. The browser test now checks that the sound is told |
| Bottle names were mirrored and faced the wall, gauges too | Both face where you stand, name on a plate no wider than the tank |
| The thrower began at a blank wall | A bore tube comes out through the stern wall, collared and bolted, with its own seams |
| The sweep's sound was more than four times too loud, and it had no cue | The lead's own machine sounds are used, with a fixed level. The sweep now rests 0.8 s in every 12, so the rule announces it |
| The wheel's seam bracket turned through its yoke | The seam is on the hub |
| The kicker's ram drove nothing | A rodless ram: its tube spans the stroke and two cheeks on the bar ride along it |
| Crib floors bright green below, ore poking through | Own floor model, primer below. Stones stay inside their block |
| Ore striped like a zebra under the lamp | Broken-stone surface without the stripes |
| Ribs cut through lettering | Sill notices are on plates. Chute lettering has a clear gap |
| The menu showed the dull side | The menu opens on the kicker side |
| Too much flat red | Bare roofs and mill sides, a ladder, conduit and junction box on the crew cab |
| Slam and tear had no visible effect | Sparks and dust on a slam, sparks and gas on a tear |

Rejected: nothing. Not given pictures of their own: the pin, lever, knock and seat events, which are heard and seen as moving parts.

Par: eight shifts took 704 to 1175 seconds, all 100%, scores 938 to 1000, so 1410. All seven ships are finished by the scripted player.

### Review 6 of 7: damage elsewhere
Verdict: do not ship yet. Twelve faults. Ships 1 to 6 are unchanged in shape and rules, old saves load whole, no assertion was weakened.

| Fault | What was done |
|---|---|
| At UI size Big the seventh row of the menu was hidden under the name band | Rows, and the band a little, shrink to fit the count and the window. Checked with every ship chosen. New browser check: every row can be clicked at four sizes in three windows |
| Opening an older build once wiped the later ships' scores | They are also kept in `lw-more` and put back. Checked with a six-ship and a five-ship save; erasing still erases |
| No test for how an old save opens ship seven | 749 and 750 are tested |
| Four tests could not fail: blow announced, keel held, arcs clear, holds paid for | Now they ask the display itself, check three clamps and the beams under them, share the game's own arc reach, and name what must hold each machine. Each was seen to fail with its fault put back |
| `bench` measured the first ship seven times | Fixed. This ship: step 0.10 ms, all seams cut 6.0 ms (Winter Assembly 5.8, native, on a slow shared machine) |
| Dials and running sound untested, and the sound had spread to Patient Hammer | Tested in the page. The loop is this ship's alone until the lead wants it |
| Score table and README out of date | Filled in |

Not taken, and why:
- **Low and Medium go over the triangle budget inside a shift** (1.52 M of 1.2, 2.14 of 1.8). True, but the budget check has always been made in the menu, and Winter Assembly (1.72, 2.41) and Patient Hammer (1.79, 2.41) go over by more. It is the renderer's to settle for all ships. High and Ultra are inside.
- **Patient Hammer's par** (1305; the reviewer's fastest run was 665 s, so 1330). The lead's number, left to the lead.
- **A damaged `lw-save` resets.** The same as before either ship.

After the lead's `34ff725` the scripted player steers round marked seams, so it is slower: eight shifts took 813 to 1104 seconds, all 100%, scores 891 to 987 against the old par. Par is now 1625.

Triangles are a guide on High and Ultra, not a limit (the owner's decision). Nothing was trimmed from this ship to meet it. In a shift: 1.52 M at Low, 2.14 M at Medium, 2.16 M at High, 2.21 M at Ultra.

### Review 7 of 7: the cold look, as a first-time player and as the owner
Verdict: not yet; the ship is sound, none of it needs a rebuild. Nine faults.

| Fault | What was done |
|---|---|
| The menu hid the bow behind a bay | The view now sways in front of the planet with hold, chutes, mill house and thrower in sight |
| "Wait for it" could mean minutes (381 s at worst) | The sign gives the seconds, up to 15. Beyond that it says to let the machine run and stop it again. New test compares the sign with what happens, for 24 pulls on each machine |
| The coil banner flashed half the time all over the ship | On this ship it shows within 12 m of a hoop. The arc reaches about 4 m |
| The scripted shift missed its own speed bar on two of eight seeds | It was held to the older par of 1410, set from one lucky run. After the lead's last change the par is 1625 and all eight seeds pass. The bar was not touched |
| Lines in this file did not match the ship | Corrected: hoops, bar, sweep, pin, bottles, pump, counts, strut hits |
| "Hold lid", "Hold desk" read as orders | Bow lid, Rock hold plate, Bow strut, Cab desk, Lookout window, Gallery foot, Gallery wall |
| MIND THE SILL cut by a rib; the reach warning left one letter on a second line | Moved between ribs; lines are balanced |

Not done:
- **The machines are done with early** (about 80 s of a shift ten times that long), then it is stripping with eight loaded struts. The same is true of Patient Hammer. The owner's call.
- "Its bottle drives another machine; pin that too" does not name it. That is the lead's rule. Aiming at the bottle does name it.
- Mostly one dark red, and the pump room is plain beside Winter Assembly's ember room. Fair. The red is the corporation's; bare steel, chalk plates and yellow machines break it up.

After this review: eight shifts, 813 to 1104 seconds, all 100%, scores 908 to 1000.

Not taken in: the lead's `75b7f5e` (its review 5), which came after this ship's last review. Pictures: `docs/shots/ships/slow-avalanche/`.
