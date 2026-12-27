# Honest Shadow

Sixth ship (index 5). Opened by a score on Winter Assembly. File: `src/ships/shadow.rs`.

## Job

A crack finder. A radiograph is a shadow: put a strong source on one side of a steel part and film on the other, and a crack shows as a dark line. Honest Shadow does this to whole ships. It closes its two jaws around a customer's keel or engine mount, runs a sealed source out to the end of one jaw, and exposes a wall of film on the other.

The trade is industrial gamma radiography. A sealed source lives in a shielded flask. A cable pushes it out through a guide tube to a head, where a lead cup (a collimator) lets it shine one way only. The crew stand behind a shield and wind it home when the film is done.

## Drive and shape

The job decides the shape. Seen from above it is a giant pair of calipers:

- **Two jaws** reach forward 18 m from a heavy yoke, 12 m apart, so a customer's keel fits between them. The port jaw carries the source head at its tip. The starboard jaw carries the **film wall**, 11 m long and 9 m high, backed with lead.
- **The shadow wall** stands across the root of the jaws: a wall of lead slabs, 13 m wide and 8 m high. The hull behind it is narrow because it has to fit inside the wall's shadow. This is how crewed ships with a hot end save weight: shield one direction, and put distance in between.
- **The hull** is short, behind the wall, with four rooms.
- **The drive** is one plain engine at the stern and small thruster pods at the jaw tips and the stern corners. It never goes far or fast, but it has to hold dead still beside a customer, so the thrusters stand as far apart as possible. A fuel line runs down each jaw to its tip pod.

Bow is -z, stern is +z.

| z (m) | What is there |
|---|---|
| -20 to -9 | Film wall on the starboard jaw, x = +7 |
| -15 | Source head and lead cup on the port jaw, x = -6.5 |
| -15 to 0 | Guide tube along the inside of the port jaw |
| -1 to 0 | Shadow wall: six lead slabs. The flask sits in it with its mouth forward |
| 0 to 2 | Yoke, with a round knuckle at each end where the jaws hinge |
| 2 to 6 | Winding room: winding gear, control desk, breaker |
| 6 to 11 | Reading room: light tables, drying racks, film boxes |
| 11 to 15 | Bunk room |
| 15 to 19 | Engine room, tanks outside, engine |

## Hazard: exposure

**State on arrival.** The source is out, in the head. A knock has crushed the rear block of the lead cup onto the guide tube, so the source cannot come back.

**The rule.** One rule, everywhere, all the time:

    dose per second = strength / distance² x what gets through everything on the straight line between you and the source

- Lead stops nearly all of it. Machinery (tanks, engine, winding gear) stops most. A hull plate stops some. Trusses, pipes, glass and cloth stop nothing worth counting.
- The line is tested against the same convex pieces the laser and collision use, where they are now. A slab cut out of the wall leaves a lit hole in the shadow. A loose slab casts its shadow wherever it drifts, so a player can hide behind one. A flask cut loose with its lid open sweeps its beam as it turns.
- Dose only goes up. It never heals. At the limit the yard pulls you out and the shift is lost. A quarter, half and three quarters of the limit are each a mishap on the safety score.
- There is no luck in it. Same place, same time, same shields: same dose.

**What the player sees and hears.**
- One line on the display: dose used, and the **stay time**: seconds you could stay here before the limit. In full shadow it says SHADOW.
- Motes: the suit's camera picks up short white streaks in the lit air around you, pointing away from the source. The edge of a shadow is where they stop. Real cameras speckle in gamma fields.
- Clicks, faster with the dose rate. Silence is shadow.
- The laser's risk line says when a seam holds a shield.

**The procedure.**
1. **Free the tube.** Only the rear block of the cup is crushed onto it. Its clamps can be reached from outboard, in the shade of the other blocks. When it goes, the shade behind it goes too, and light falls down the jaw towards the yoke. Cutting any other block first opens a side you may be standing on.
2. **Wind it home** from the winding room, behind the wall. The source travels down the jaw in about 14 s and every shadow swings as it goes. The motor needs power; if the power is already dead, the same gear can be cranked by hand at a third of the speed.
3. **Pull the tube.** Home is not safe. The flask is lead on five sides and the tube mouth is open, so it shines a narrow cone forward. Cut the tube's collar from the side and clear the tube away.
4. **Shut the lid.** It cannot close with the tube in it. When it shuts, the ship is dark and the forward half is ordinary salvage.

**Mistakes and what they cost.** Nothing is a dead end.
- Cut the tube with the source out: it can no longer be wound home and stays in whatever piece holds it. That piece can go in the Vault as it is, for no pay and a mishap.
- Cut the head loose with the source in it: the lit side turns with it.
- Cut a slab from the wall early: the winding room gets a lit hole.
- **Film fogs.** The film boxes in the reading room take dose too. Fogged film is worth a quarter. So a shield protects cargo as well as you.

**Combined with systems already in the game.** Air in the rooms behind the wall. Fuel in the jaw lines, which run past the source. Power: opening the breaker first is the habit the other ships teach, and here it costs you the motor.

**How it differs from Winter Assembly.** The ember is one object with a temperature and a countdown that starts when you release it. Here nothing counts down by itself. The danger is a place, it has edges, you move the edges by cutting, and you can work beside it as long as you like if you stand in the right spot.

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

None yet.
