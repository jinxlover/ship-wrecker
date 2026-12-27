# Borrowed Shade

Sixth ship (index 5). A liquid nitrogen carrier. It opens on a score on Winter Assembly.

## Job
Stations breathe a mix that is mostly nitrogen, and few places to live have any. Borrowed Shade fills its tanks where nitrogen is frozen on the ground and carries it, as a liquid at -196 C, to stations that need it. The run is slow, so the whole ship is built around one problem: keeping three tanks cold for months without a refrigerator.

**Menu text.** Kind: Nitrogen carrier. Blurb: "Carries liquid nitrogen to stations, which need it to make air." Warning: "Frosted pipes hold liquid. Shut in, it boils, and in sunlight it bursts the pipe. Drain the pipes before you strip the shade."

## Drive
Four "kettle" engines at the stern. Some of the load always boils off. Electric heaters in the engines heat that gas and blow it out of the nozzle, a resistojet. Low push, no fuel tank, nothing to burn. The cells on the sunny side of the shade make the power.

## Shape
| Element | Why it is there | Size |
|---|---|---|
| Three bare white balls in a row | A ball has the least surface for its volume, so it takes in the least heat. The same reason Moss gas carriers have them | 1.9 m radius, 4.6 m apart |
| Low flat barge under them | Holds the tank skirts, the crew's walkway to the bow and the keel | 19 m long, 5.6 m wide, 2.4 m high |
| A curved hood over the starboard side only, from deck edge to above the crown of the tanks | The shade. Cells outside, foil inside. It hides the tanks and all the deck pipework from the sun, and leaves the dark side open to cold space so the tanks can lose heat | five bowed ribs, twelve panels, 3.4 m from the tank line |
| A taller block at the stern | Control room looking forward along the deck, like a tanker, and the pump room behind it | 6 m long, 5.2 m high |
| A vent mast at the bow and four small bells at the stern | The two ways gas leaves the ship | |

From the dark side it is three white balls on a tray with a dark wing curling over them. From the sunny side it is one long blue-black hood with a block behind it. No other ship is lopsided, and none has a big round shape.

The yard's sun is fixed: it comes from starboard, above and astern, (0.70, 0.53, 0.48). So the shadow of a hood panel falls down, to port and **forward**. The panel that shades a tank is not only the one beside it but also the one behind it.

## The new system: liquid shut in
One thing to learn: **frosted pipe holds liquid. Give it a way out, and keep it out of the sun until it is dry.**

Pipes, tanks and valves form a network, and closed valves divide it into sections. Each pipe section is in one of these states:

| State | How | What happens |
|---|---|---|
| Fed | An open path to a tank | Full and safe. The tank has its own relief valve. It never dries |
| Draining | No tank, an open path to a vent | Dries in about 12 s through one vent, faster through two or with the service kit. Safe |
| Shut in, in the shade | Neither | Pressure settles at about 600 kPa and holds. It waits for you |
| Shut in, in sunlight | Neither, and the sun reaches any pipe of that section | Climbs to 2000 kPa in about 25 s, with creaking from half way, an alarm for the last 8 s, then the pipe bursts |
| Dry | | No frost. Safe to cut |

**Sunlight is real.** The rules cast rays from each pipe towards the sun against the same convex pieces the laser uses. What looks sunlit is sunlit. Anything can cast the shadow: a hood panel, a tank, the hull, or a loose plate the player parks there.

**What goes wrong**
- *Burst.* Hurts within 5 m in proportion to pressure, destroys that pipe, and splashes.
- *Cutting a wet pipe or its collars.* The liquid splashes. Under pressure it is also a burst.
- *Splash.* Carbon steel within 2.5 m frosts over and turns brittle. Cut a brittle plate or its clamps and it **shatters**: the part is lost and the shards hurt within 3 m. It thaws in about 60 s in the shade and 15 s in sunlight. So the sun that is the enemy of the pipes is the friend of the steel.
- *Opening a vent while a tank feeds it.* The load goes overboard. That is money, not damage. Tank value falls with what is left in it.
- *A full tank in sunlight.* Its relief valve lifts and the load slowly boils away, about 1% every 2 s. Money again.

Nothing here is random, and nothing starts until the player shuts a valve, opens a vent, cuts, or takes away the shade.

**As found.** The crew left it half shut down. Tanks 1 and 2 are open to the front of the deck line. Tank 3 is shut and so is the cross valve ahead of it, so the back section is already shut in, sitting at 600 kPa in the shade: the player sees the state before it can hurt them. One of its flanges weeps, and the two deck plates under it are frosted. They stay brittle until that section is dry and they have thawed.

**How the player sees it.** Frost: white rime on wet pipes, tanks and brittle steel; none when dry. Gauge on each section with a needle. Under the crosshair, in words: "Holds liquid", "Shut in, 600 kPa", "Shut in, 1400 kPa, in the sun". The hazard list shows one line, the worst section. Sound: ticking and creaking that rises with pressure.

**Why it is a new skill.** On the other ships the safe order is to shut everything, wait, then cut. Here shutting everything makes the bomb. The player has to trace a pipe from valve to valve and ask where the liquid goes, and has to look at where the shadows fall before taking a panel down.

**With the older systems.**
- *Air:* the pump room and control room hold air and the engine line runs through the pump room. Liquid that gets out in a closed room becomes gas, about 700 times the volume, and adds 100 kPa or more to the room. Then it is the Paper Heron problem at double pressure.
- *Loaded steel:* the shade stays are under tension.
- *Power:* battery, breaker and live runs to the pumps and engine heaters.

**How it is not Tin Orchard or Winter Assembly.** Nothing burns, there is no purge button, and closing every valve is the mistake. The load is cargo, not coolant, there is no countdown once it is loose, and the threat is a place (sunlight) the player changes by working.

### Pipe plan
```
 tank 1        tank 2              tank 3
   |             |                   |
 [valve 1]     [valve 2]           [valve 3 SHUT]
   |             |                   |
 drop pipe     drop pipe           drop pipe
   |             |                   |
 deck line A --[cross valve 1]-- deck line B --[cross valve 2 SHUT]-- deck line C -- bulkhead -- engine line --[kettle valve]-- four kettles
   |
 [mast valve]
   |
 vent mast
```
Vents: the mast at the bow, and the kettle engines at the stern when the kettle valve is open (gas blows out of the nozzles).

### Real practice
Read only as search extracts, because this build machine cannot open the pages. Check them before quoting.
- Liquid must never be shut in between two valves; each such section needs its own relief valve. [CGA PS-28](https://webstore.ansi.org/standards/cga/cgaps282006r2013) is about exactly this. [Argonne National Laboratory](https://www.phy.anl.gov/division/esh/Cryogenic/4%20methods.htm) lists liquid nitrogen trapped in a transfer line by a wrongly operated valve as a failure to plan for. [University of Auckland](https://www.auckland.ac.nz/assets/health-safety-wellbeing/health-safety-topics/safety-in-labs/smou-18-cryogenic-liquid.pdf): never let it sit in a closed system.
- On this ship the small reliefs on the pipes are iced up and the yard treats them as failed. Tank reliefs are checked before a ship is berthed.
- One litre of liquid makes about 700 litres of gas ([University of Glasgow](https://www.gla.ac.uk/myglasgow/seps/az/cryogenicsubstances/) gives 750 as a rough figure).
- Carbon steel goes brittle in the cold. [NTNU](https://ntnuopen.ntnu.no/ntnu-xmlui/handle/11250/2457756) studied a liquid nitrogen spill on ship deck steel; [Sandia](https://www.osti.gov/servlets/purl/1034893) broke ship steel structures with liquid nitrogen. [Malaysia's DOSH](https://intranet.dosh.gov.my/osh-info-2/safety-alert/749-nitrogen-pipeline-ruptured) has an alert on a carbon steel nitrogen pipeline that ruptured from cold.
- Balls on skirts with a heat break between tank and ship: [Moss-Rosenberg patents](https://patents.google.com/patent/US4220255). That is why the skirts here are not brittle.
- Gas carriers drain lines and warm tanks before a dry dock ([outline](https://sea-man.org/tank-warming-up.html)).
- Cold liquid kept for long periods in space behind a sunshade: [NASA depot paper](https://ntrs.nasa.gov/citations/20120010675), [US 8196869](https://patents.google.com/patent/US8196869).
- Engines that heat a waste gas electrically: [resistojets](https://en.wikipedia.org/wiki/Resistojet_rocket), tested on nitrogen at about 190 s ([NASA](https://ntrs.nasa.gov/citations/19890015912)).

## Rooms
| Room | Where | Holds | Lining |
|---|---|---|---|
| Mooring room | bow of the barge, no air | Winch, lines, fenders | bare frames, grey paint |
| Walkway | under tanks, 14 m, no air | Hand rails, lockers, spare gaskets, cable run | foil quilt on the tank side, so it glitters like the inside of the hood |
| Control room | front of the stern block, 101 kPa | Load console, two seats, bunk, window strip looking forward along the tanks | cream panels |
| Pump room | back of the stern block, 101 kPa | Engine line, kettle valve, booster pump, battery, breaker | orange lagging |

## Order of work
A good shift:
1. Look along the deck line. Shut tank valves 1 and 2. Open the mast valve: sections A and B drain together.
2. Open the kettle valve: section C drains through the engines. (Or open cross valve 2 and drain all of it through the mast, slower.)
3. While they drain, open the breaker and vent the control room and pump room.
4. Cut out the dry pipework and the mast from under the hood.
5. Take the tanks out to port, on the dark side, and send them to the Vault full, with the hood still up.
6. Strip the hood. Stand to one side of the stays.
7. Engines, stern block, barge, keel.

A fast shift strips the hood from the bow backwards while the stern drains, one tank at a time, reading which panel shades what.

## Work orders
Deliver the nitrogen tanks (3). Deliver the kettle engines (4). Lose nothing, salvage 75%.

## Name search
Searched on 2026-12-27: general web, Steam, itch.io, BoardGameGeek, DriveThruRPG and Goodreads for "Borrowed Shade", also as a starship name. Found: a skill called Borrowed Shade in the itch.io playtest Jelly Duel, an illustration with that title, a small open source game called Borrowing Shade, and games called Borrowed Shadow. No game, tabletop game, book or ship with this exact title turned up. That is what a search found, not proof that nobody uses it.

## Shared lines touched
None yet.

## Reviews
