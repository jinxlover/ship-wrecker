# Patient Harrow, a lane sweeper

Status: design on paper. Branch `claude/wonderful-tesla-4in1ux`, from `claude/beautiful-rubin-hh42kg`.

## Job
Ships lose steel: bolts, hatches, anchors, whole girders. At lane speed a loose bolt goes through a hull. The Patient Harrow flies the lanes ahead of traffic and pulls the steel out. It is the airfield magnet bar, the kind towed down a runway to pick up nails, built for space.

Menu text
- Kind: Lane sweeper
- Blurb: Combs lost steel out of the shipping lanes, so nothing hits it at speed.
- Warning: The magnets hold without power and pull loose steel. Close each one with its keeper before you cut near it.

## Why it is this shape
- A **sweep beam** 19 m wide goes first, held 5 m ahead of the hull on two booms. The width is the job: one pass, one wide strip.
- Three **sweep magnets** face forward on the beam. Between them stand bronze **tines** that guide steel on to the poles. Bronze, because steel tines would stick.
- Behind it a wide, low hull with an **open catch hold**, like a hopper barge. A fourth **hold magnet** in its floor keeps the catch from floating out.
- The **cab** stands aft and high, so the operator sees over the hold to the beam, as in a bulk carrier.
- **One big slow engine** on the centre line at the very stern: a steady push for weeks, and no exhaust near the catch. The other five ships have two or more.
- Outline: a harrow. A wide toothed bar in front, a low open barge, a tall cab at the back.

## What is steel and what is not
The builders kept steel away from the magnets where they could: skin and frames are aluminium, beam and tines bronze or aluminium, booms titanium. Steel is used where it has to be: wear plates and floor in the hold (scrap grinds through anything softer), keel, decks, machinery, keepers, and the catch.
A part's own line in the V view says which it is. Steel parts carry a stencilled `FE` and the display says `Steel`.

## New system: magnets that stay on
**Rule 1, pull.** Each open magnet pulls every loose steel piece inside its reach. The pull is nothing at the edge of the reach and strongest at the poles. A light piece on a tether can win against it. A heavy one cannot.
**Rule 2, grip.** Steel that touches an open magnet is held. Neither grapple nor tether gets it off.
**Rule 3, slam.** Steel that arrives fast cracks the magnet: value lost on both, and a mishap. Steel that hits the player hurts.
**Rule 4, keeper.** A keeper is a thick steel bar that bridges both poles. It gives the field a short way round, so almost none is left outside and everything gripped comes free. Four keepers are racked at the stern, out of reach. Unlatch one, carry it to the magnet with the grapple and keep hold while it goes in. Held: it seats softly. Let go early: it slams.
**Rule 5, what is not steel.** Aluminium, copper and bronze are not pulled, but currents in the metal drag on them, so they crawl through the field. Glass, rubber, wood and cloth do not care.
**Rule 6, taking a keeper off** opens the field again. A closed magnet goes to the Vault with its keeper on. Sent open, it is a mishap.
**Rule 7, the way out.** Heat kills a magnet. Three quick shots into one take it past the point where it stays magnetic: the field is gone for good, and so is most of its value, with a mishap. Nobody can get stuck by losing a keeper.

Also: tethers are steel cable and bend towards an open magnet. The player's own tools are steel, so near the poles the suit drifts in.

### How the player sees it
- **Steel dust** hangs round each open magnet in the curved lines of its field. No field, no lines. The outer edge of the dust is the reach.
- **Pull line**: aim at steel that would fly, and grit streams from it to the magnet that would take it. The display says `Steel. Will fly to the port magnet`.
- A field meter in the suit clicks faster as the field rises (sound), and the display lists `Magnets open: 3`.
- A closed magnet has a bar across it.

### Not Quiet Thunder
There the danger is touching the coil: open one switch, wait 14 seconds. Here there is no switch and no wait. The danger is the rest of the ship moving, and the cure is a thing the player carries.

## Combined with
- **Air**: the crew cabin and the cab are under pressure. A steel locker or bulkhead freed by a burst goes to the magnets.
- **Loaded steel**: the braces of the sweep booms are under tension and spring outward.

## Layout (metres; bow is -z)
| Where | What |
|---|---|
| z -10.6 | Three sweep magnets, x -6.4, 0, 6.4, poles forward. Steel caught on their tops, bottoms and ends |
| z -9.5 | Sweep beam in three sections, x -9.4 to 9.4, with tines at the ends and between magnets |
| z -9 to -5.5 | Two booms and four loaded braces |
| z -5.6 to 3.4 | Low hull, 6 m wide, 3.4 m high. Catch hold from z -4.2 to 3.4, no roof. Steel wear plates on floor and walls. Hold magnet in the floor, scrap bales gripped to it |
| z 3.4 to 7 | Crew cabin, under pressure |
| z 7 to 9.4 | Machine room, no air |
| on the roof, z 3.4 to 7 | Cab, under pressure, windows forward over the hold |
| stern flanks, z 5 to 9 | Keeper racks, two each side |
| z 9.4 to 16 | One engine and its nozzle |

Lining: hold bare steel and rubber matting, crew cabin painted board, cab cloth, machine room silver foil.

## Order of work
1. Vent the cabin and cab. Strip the stern, which no magnet reaches: engine, racks, machinery.
2. Carry a keeper round one side to the nearest wing magnet. Its catch comes free. Send it.
3. Then the centre, which now has one live neighbour, then the far wing.
4. The hold magnet through the open roof, past the bales.
5. The rest is quiet: hold, beam, booms, cabin, keel.

The quick way is to do some of 5 before 2: everything that is not steel can go at any time.

## Work orders
- Deliver the three sweep magnets
- Deliver the lost anchor
- Lose nothing, salvage 75%

## Sources
The pages themselves are blocked from the machine this was written on. What follows is what a web search reported about them, not a reading of the full text.
- [HSE, magnetic lifting devices](https://www.hse.gov.uk/work-equipment-machinery/magnetic-lifting-devices.htm): permanent magnets hold the load and power is used to let go.
- [Magnet keeper](https://en.wikipedia.org/wiki/Magnet_keeper): a steel bar across the poles closes the circuit and stops outside metal being attracted.
- [K&J Magnetics, safety](https://www.kjmagnetics.com/safety.asp) and [Radial Magnet, handling](https://radialmagnet.com/magnet-handling-and-safety/): magnets that slam shatter; bring them together slowly, slide them, never pry.
- [VA patient safety, MR hazards](https://webarchive.library.unt.edu/web/20201218010316/https://www.patientsafety.va.gov/professionals/hazards/mr.asp): steel becomes a missile; mark the 5 gauss line and let nothing past it that is not proven.
- [Shipping magnets by air, packing instruction 953](https://radialmagnet.com/shipping-magnets-by-air/): keeper bars fitted where possible.
- [National Academies, debris on airfields](https://www.nap.edu/read/14572/chapter/6): magnetic bars on vehicles.
- [Heat-treated magnets for reuse](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC11643009/): 380 °C is past the point where neodymium magnets stay magnetic, and is used in recycling.
- [Eddy currents](https://openstax.org/books/college-physics/pages/23-4-eddy-currents-and-magnetic-damping): moving metal that is not magnetic is braked.

**Where the game bends the truth.** A real pull falls off far faster with distance and never quite reaches zero. Here it has an edge, so the player can learn it. Neodymium magnets do not need a keeper to stay strong; keepers are used here for the other reason, to close the field for handling and transport.

## Name
Searched 2026-12-27 on the web, with games, tabletop games, novels and Steam in the words: `"Patient Harrow"`, `"Slow Harrow"`, `"Iron Harrow"`, `"Iron Gleaner"`, `"Second Gleaning"`, `"Evening Rake"`, and `Harrow` as a ship name.
- `Patient Harrow`: nothing found as a ship, game or book.
- `Harrow` alone is used: an Imperial Star Destroyer in Star Wars, the tabletop game *Harrow: The Blighted Plane*, a Warframe character.
- That is what the searches showed. It is not a legal check.
- `Hardspace: Shipbreaker`: hazards found were reactors, pressure, fuel and electrics. No magnet hazard turned up.

## Shared lines touched
None yet.

## Reviews
None yet.
