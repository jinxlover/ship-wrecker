# Honest Shadow

Sixth ship (index 5). Opened by a score on Winter Assembly. File: `src/ships/shadow.rs`.

## Job

A crack finder. A radiograph is a shadow: put a strong source on one side of a steel part and film on the other, and a crack shows as a dark line. Honest Shadow does this to ships' keels and engine mounts. Yards carry small sources to thin plate by hand. A keel is half a metre of steel, which needs a source far too strong to carry, a fixed wall of film as long as the part, and two arms that hold both dead still for hours. That is why it is a ship.

The trade is industrial gamma radiography. A sealed source lives in a shielded flask. A cable pushes it out through a guide tube to a stop, where a lead cup (a collimator) lets it shine one way. The crew stand behind a shield and wind it home when the film is done.

## Drive and shape

The job decides the shape. Seen from above it is a giant pair of calipers:

- **Two jaws** reach forward 18 m from a heavy yoke, 12 m apart, so a customer's keel fits between them. A ram at the root of each jaw opens and closes it. The port jaw carries the guide tube and two lead cups: one at the tip, one half way. The starboard jaw carries the **film wall**, 11 m long and 9 m high, backed with lead. Its holders are empty: film goes in just before a shot and comes out straight after.
- **The shadow wall** stands across the root of the jaws: lead slabs, 13 m wide and 8 m high. The hull behind is narrow because it has to fit inside the wall's shadow. Crewed ships with a hot end save weight the same way: shield one direction, and put distance in between.
- **The hull** is short, behind the wall, with four rooms.
- **The drive** is one plain engine at the stern and small thruster pods at the jaw tips and the stern corners. It never goes far or fast, but it has to hold still beside a customer, so the thrusters stand as far apart as possible. A fuel line runs down each jaw to its tip pod.

Bow is -z, stern is +z.

| z (m) | What is there |
|---|---|
| -20 to -9 | Film wall on the starboard jaw, x = +7 |
| -15 | Tip cup on the port jaw, x = -6.5. The source is here on arrival |
| -8 | Middle cup |
| -15 to 0 | Guide tube along the inside of the port jaw, then across to the flask |
| -1 to 0 | Shadow wall. The flask sits behind it with its port looking forward |
| 0 to 2 | Yoke, with a round knuckle and a ram at each end where the jaws hinge |
| 2 to 6 | Winding room: winding gear and desk |
| 6 to 11 | Reading room: light tables, drying racks, film boxes |
| 11 to 15 | Bunk room |
| 15 to 19 | Engine room, breaker, tanks outside, engine |

## Hazard: exposure

**State on arrival.** Something struck the port jaw while the source was out. The rear block of the tip cup broke off, slid down the tube and is now clamped across it at the middle cup, crushing it. A slab of the shadow wall slipped too, and pinches the tube where it goes through. So the source sits at the tip, cannot come home, and shines two ways: across to the film wall, and aft down the jaw onto the shadow wall.

**The rule.** One rule, everywhere, all the time:

    dose per second = strength / distance² x what gets through everything on the straight line between you and the source

- Lead lets through 2%. Heavy machinery (tanks, engine, winding gear) 30%. A hull plate, deck or frame 70%. Pipes, glass, cloth and trusses stop nothing worth counting.
- The line is tested against the same convex pieces the laser and collision use, where they are now. A slab cut out of the wall leaves a lit hole in the shadow. A loose slab casts its shadow wherever it drifts, so you can push one ahead of you and work behind it.
- Dose only goes up. At the limit the yard pulls you out and the shift is lost. A quarter, half and three quarters of the limit cost 10, 15 and 25 safety.
- No luck in it. Same place, same time, same shields: same dose.
- Left out on purpose: scatter off nearby metal. Real shadows have soft, dim edges. These are hard, so they can be read.

Seconds until the limit, by distance (1.2 s x distance²):

| Distance | In the open | Behind a hull plate | Behind lead |
|---|---|---|---|
| 2 m | 5 | 7 | 240 |
| 5 m | 30 | 43 | 1500 |
| 10 m | 120 | 171 | no matter |
| 14 m, laser range | 235 | 336 | no matter |
| 20 m | 480 | 686 | no matter |

Crossing 10 m of light at 5 m from the source, at the slowest suit's top speed of 7 m/s, costs about 5%.

**Moving the light.** The winding desk has two handles, in and out. The source stops at the tip, at the middle, or home. Each stop lights a different part of the ship, so the player can choose what is dark. On the way between stops it is bare, and every shadow swings.

**Getting it home** is the spine of the shift, and every step takes a shield away:
1. **Clear the middle.** The broken block is clamped across the tube with its clamps facing forward, towards the source. There are three ways to do it: go in fast and take the dose; push something heavy ahead of you as a shield; or find the line from behind the tip cup, where its outboard block shades you and you can still see the clamps. The jaw's fuel line runs right behind the block, so a wide careless cut with fuel in it burns.
2. **Clear the wall.** The slipped slab is held by its neighbours. Taking them off opens the winding room, and the desk in it, to the light. The reading room behind is next in line, and **film fogs**: a fogged box is worth a quarter. So either the film goes out first or the bulkhead stays.
3. **Wind it home** with the wall open. The source comes down the tube straight at the desk. The motor runs by itself, so you can start it and get behind something. If you opened the breaker first, as every other ship teaches, there is no motor: the crank turns only while you stay at it, and takes three times as long.
4. **Home.** The flask's channel is bent, as real ones are, so a source at home shines nowhere. The rest is ordinary salvage with air, fuel and power, and the flask goes to the Vault.

**Skipping it always loses.** The flask is one of the dearest parts of the ship and is worth a tenth without the source in it. Cutting the tube while the source is out strands it in whatever piece holds it. That piece can still be got rid of in the Vault, for no pay and 40 safety: about 100 points gone for the mishap and about 40 more for the flask and the work order, against a few minutes saved. A test checks this.

**What the player sees and hears.** Nothing is added to the screen while you are in the dark.
- In the light, one line: dose used and seconds left at this spot.
- Motes: the suit's camera picks up short white streaks in lit air, pointing away from the source. They show ahead of you, not just around you, so the edge of a shadow can be read from inside it. Real cameras speckle in gamma fields.
- Aim at something that shields and the air that would become lit shows as hollow rings before you cut.
- Clicks, faster with the dose rate. Silence is shadow.

**Why dose is not suit damage.** Armour does not stop it and nothing about it looks like a bump. It is a budget the player spends, and the stay time is the price.

**How it differs from Winter Assembly.** The ember is one hot object: a temperature, and a countdown that starts when you release it. Here nothing counts down by itself. The danger is a place with edges, the player moves the edges by cutting and by winding, and the question is always where to stand and for how long.

**Aim for the shift.** About 300 parts and a par near 25 minutes. The source should be out for roughly 40% of a good shift.

## Real practice behind it

The pages below were read as search extracts, not in full: the build machine could not open these sites. Check them before quoting them anywhere else.

- The crushed guide tube is a real kind of accident. In NRC event reports a falling magnetic stand crimped the guide tube and the source could not be drawn back; the crew drove it to the end of the tube, laid shielding over it and took the tube apart. https://www.nrc.gov/documents-reports/document-collections/events-reports-associated-with/event-notification-reports/2017/20170628en and https://www.nrc.gov/documents-reports/document-collections/events-reports-associated-with/event-notification-reports/2009/20090619en
- In another, the collimator had to be pulled off before the source would come home. https://www.nrc.gov/documents-reports/document-collections/events-reports-associated-with/event-notification-reports/2015/20150125en

- Time, distance, shielding, and dose falling with the square of distance: OSHA, https://www.osha.gov/ionizing-radiation/control-prevention
- Survey on approach after every exposure, and confirm the source is back in its shield: 10 CFR 34.49, https://www.law.cornell.edu/cfr/text/10/34.49
- Shield one direction and add distance: 2016 NASA study of nuclear engines on a truss, https://ntrs.nasa.gov/citations/20160003181
- Cameras speckle in gamma fields: https://eprints.soton.ac.uk/473476/

## Name search

Searched 27 December 2026 for "Honest Shadow", "The Honest Shadow" and "Honest Shadows": general web, video games and Steam, itch.io, tabletop and BoardGameGeek, DriveThruRPG, ship and starship names, books, music and film. No exact match came back. Near names seen: Harsh Shadows (a solo card game), Shadow Games (a tabletop game). A search like this does not prove a name is unused.

## Shared lines touched

None yet.

## Review log

### Review 1, on paper: the idea

A fresh reviewer said: not good enough, do not build as written.

| Fault | What changed |
|---|---|
| Played well, the player takes no dose and makes no choice | Both blockages are now in the light. Each can be done fast for a dose or slowly for none |
| "Cutting a shield changes where it is safe" was claimed, not played | The source cannot come home until shields are taken off with it out |
| The ember's four steps again, then safe | The player now moves the source between stops. The "pull the tube, shut the lid" steps are gone |
| Tow the head away and skip it all | Priced: 40 safety, no pay, and the flask loses nine tenths. To be tested |
| No numbers | Dose table added |
| One wide shot could cut several cup blocks, so "which first" was not a real choice | That puzzle is gone. Two blockages, metres apart |
| Dull after the lid | The source is out for longer, and film, fuel and breaker all matter while it is |
| Danger unreadable until you are in it | Motes are drawn ahead of you, and a cut shows what it would light |
| Too much on screen | One line, only in the light. No SHADOW label |
| Film would be ruined already; nothing moved the jaws; why a ship at all | Holders are empty, rams added, job explained |
| Real flasks do not stream from the port | Right. That step is removed |

Kept against the reviewer: distance still makes long shots cheap. That is the lesson. The fix is where the clamps face, not a weaker law. Scatter is left out, now said openly.
