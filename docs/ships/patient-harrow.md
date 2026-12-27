# Patient Harrow, a lane sweeper

Status: design on paper. Branch `claude/wonderful-tesla-4in1ux`, from `claude/beautiful-rubin-hh42kg`.

## Job
Ships lose steel: bolts, hatches, anchors, whole girders. It drifts along the lanes in streams. The Patient Harrow matches speed with a stream, spreads its magnets across it and lets the steel come to them. It is the airfield magnet bar, the kind towed down a runway to pick up nails, built for space.

How it empties itself: the crew lays a **keeper**, a thick steel bar, across a magnet's poles. The field closes, the catch lets go, and a gentle push from the engine drops it back down the chute into the hold. There a floor magnet keeps it. Keepers come off again to sweep. This ship was laid up after its last sweep with every keeper on its rack and the catch still on the poles.

Menu text
- Kind: Lane sweeper
- Blurb: Combs lost steel out of the shipping lanes, so nothing hits it at speed.
- Warning: The magnets need no power and never switch off. Loose steel flies to them. Cover the poles with a keeper first.

## Why it is this shape
- A **sweep beam** 19 m wide goes first, held ahead of the hull on two booms. The width is the job: one pass, one wide strip.
- Three **sweep magnets** face forward on the beam. Bronze **tines** between them turn steel towards the poles. Bronze, because steel tines would stick.
- A **steering jet** on each end of the beam swings the long bar round. Steel, and close to the wing magnets.
- A **chute** leads from behind the beam to the **open catch hold** in a wide, low hull, like a hopper barge.
- The **cab** stands aft and high, so the operator sees over the hold to the beam, as in a bulk carrier.
- **One big slow engine** on the centre line at the very stern: a steady push for weeks, and no exhaust near the catch. The other five ships have two or more.
- Outline: a harrow. A wide toothed bar in front, a low open barge, a tall cab at the back.

## What is steel and what is not
Skin, frames, beam and booms are aluminium or titanium and are **painted**. Tines and chute floor are bronze. Steel is used where nothing softer lasts: chute rails, wear plates, boom braces, steering jets, winches, keel, decks, lockers, keepers, and the catch. **On this ship bare metal is steel**: dark, rust-streaked, stencilled `FE`, and bearded with filings when a field reaches it. The display says `Steel` before every cut that would send a piece flying, and draws the way it would go.

## New system: magnets that never switch off
| Rule | What happens | Numbers |
|---|---|---|
| **Pull** | Loose steel speeds up towards the nearest open poles | Reach 8 m. Push at distance d: 9 x (1 - d/8)^2 m/s2. A piece gets the same push whatever it weighs |
| **Tether against pull** | A tether pulls light steel at up to 12 m/s2 and always wins. On heavy steel its strength runs out: at 5200 N, about 900 kg next to the poles | Existing tether numbers |
| **Grip** | Steel that touches an open magnet stays. A tether cannot take it off | |
| **Slide** | The grapple can: drag it **sideways** along the face, never straight off. Then keep hold, or it flies back | 1.2 m sideways |
| **Slam** | Steel over 30 kg that lands at 4 m/s or more cracks the magnet. From closer than about 3 m it cannot reach that speed | Mishap 15. Magnet loses 35% of its pay, the piece half |
| **Struck** | Pulled steel that hits the player at 3.5 m/s or more | Mishap 15, up to 25 suit |
| **Keeper** | Carry it to the front of the poles with the grapple. Below 4 m/s it seats and latches. Faster is a slam. The field closes and the whole catch lets go at once | Keeper 300 kg, so the pull on it stays near 2700 N at most, and 1400 N where you must start to brake |
| **Blocked** | Steel across the poles keeps a keeper out. Slide it off first | |
| **Loose magnet** | An open magnet cut free is pulled to the nearest steel itself, and to other magnets. It drags its beam along | Same numbers |
| **Sent open** | It snaps on to the Vault gate | Mishap 15, half its pay |
| **Heat** | The way out. Shots heat a magnet; past the limit the field is gone for good. The display says what it costs before the shot that does it | Mishap 20, 60% of its pay |
| **Not steel** | Not pulled. Moving through a field stirs currents in it that brake it, so aluminium and bronze freed near a magnet drift to a stop there. That helps: they wait for a tether. Titanium, glass and wood hardly notice | Up to 1.5 per second at the poles |

### The skill
Every cut near a magnet asks one question: *where will this go when it is free?* Four good answers, and choosing is the game:
1. Tether it first, if it is light enough for the tether to win.
2. Let it go when it is close. A short fall lands soft, and the magnet holds it like a third hand.
3. Close the magnet first.
4. Cut the big piece smaller until 1 or 2 works.

And one trick: tether the whole catch while it is gripped. Seat the keeper, and it all leaves for the bays together.

### How the player sees it
- **Steel dust** hangs round each open magnet in the curved lines of its field. No field, no lines. The outer edge of the dust is the reach.
- **Beards** of filings stand on steel inside a field, pointing at the magnet.
- **Pull line**: aim at steel that would fly, and grit streams from it to the magnet that would take it. The display says `Steel. Will fly to the port magnet` and, if it is far enough to do harm, `and hit hard`.
- A field meter in the suit clicks faster as the field rises.
- A closed magnet has a bar across it. No permanent counter on the display.
- A tether on a piece that a magnet holds says so by name, and does not go on its usual detours.

### Not Quiet Thunder
There the danger is touching the coil, and the cure is one switch and a wait. Here touching a magnet is safe. The danger is everything else on the ship moving, the magnets are useful while they are open, and the cure is something you carry past them.

## Four magnets, four problems
| Magnet | What it threatens | What makes it different |
|---|---|---|
| Starboard | Steering jet 2.6 m away, two boom braces under load | Clear face. The place to learn |
| Port | The same, mirrored | The **lost anchor** lies across the poles. Slide it off, and it wants to fly back: tether it first |
| Middle | Both chute rails, the bow winch, front wear plates | A live magnet on each side if you come here first. A keeper that strays goes to the wrong one |
| Hold | Wear plates, deck, keel, and through the wall the crew's lockers | Down through the open roof, past bales gripped round the poles |

Five keepers for four magnets, so one mistake is not the end. Two racks on each stern flank, out of every reach, and a spare on the cab's back wall.

## Combined with
- **Air**: the crew cabin and the cab are under pressure. A field goes through an aluminium wall, so a steel locker freed in the cabin flies forward at the hold bulkhead.
- **Loaded steel**: the boom braces are steel, under tension, and next to a magnet. They spring outward first, then turn for the poles.

## Layout (metres; bow is -z)
| Where | What |
|---|---|
| z -10.6 | Three sweep magnets, x -6.4, 0, 6.4, poles forward, each with its catch |
| z -9.5 | Sweep beam in three sections, x -9.4 to 9.4, tines between the magnets, a steering jet at each end |
| z -9 to -5.5 | Two booms, four loaded steel braces, the chute between them |
| z -5.6 to 3.4 | Low hull, 6 m wide, 3.4 m high. Catch hold from z -4.2 to 3.4, no roof. Steel wear plates on floor and walls. Hold magnet in the floor, scrap bales gripped to it |
| z 3.4 to 7 | Crew cabin, under pressure |
| z 7 to 9.4 | Machine room, no air |
| on the roof, z 3.4 to 7 | Cab, under pressure, windows forward over the hold |
| stern flanks, z 5 to 9 | Keeper racks, two each side |
| z 9.4 to 16 | One engine and its nozzle |

Lining: hold bare steel and rubber matting, crew cabin painted board, cab cloth, machine room silver foil.

## Order of work
1. Vent the cabin and cab.
2. A keeper to the starboard magnet. Tether its catch first, so it leaves when the field closes.
3. Middle, then the anchor and the port magnet.
4. The hold magnet through the open roof.
5. The rest is quiet.

It is not the only order. The stern, the engine and everything painted can go at any time, and a careful player can tether most light steel out of an open field.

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

### Review 1 of 7, the idea on paper
Verdict: not ready to build. Ten faults, worst first.

| Fault | What was done |
|---|---|
| 1. The wing magnets had almost nothing to pull | Fixed. Braces, chute rails, winch and wear plates are steel, and a steel steering jet sits 2.6 m from each wing magnet. The plan now lists what each magnet threatens |
| 2. The hazard could be skipped by towing the beam away or shooting the magnets | Fixed. A loose open magnet is pulled to steel itself. Sending one open and burning one out have stated costs |
| 3. Gripped steel and stray keepers were dead ends | Fixed. The grapple can slide them off sideways, which is how magnet handlers do it. A fifth keeper is a spare |
| 4. The keeper was "hold the key", four times | Fixed. Speed at the poles decides, the pull is scaled to the weakest grapple, and each magnet is a different problem |
| 5. The machine could not empty itself | Fixed. The keepers are how it empties, and the text says why they are off now. It matches speed with the stream, it does not stop bolts at lane speed |
| 6. Steel could not be told from aluminium | Fixed. Bare metal is steel, painted is not, with a stencil, filings and the display as further signs. The permanent counter is gone |
| 7. The tether's detours would fight the field | Fixed in the design: a held piece is named and does not detour |
| 8. Same structure as Quiet Thunder | Mostly answered by 1 and 4: open magnets are useful, and closing them first is only one of four answers |
| 9. Braking of other metals was a tax | Changed. It is weaker, titanium is left out, and it makes loose plates wait in place |
| 10. No numbers | Added |

Rejected: nothing outright. The reviewer noted that carrying a big keeper by hand is weakly supported by real practice. True: real keepers of this size go on with a jig or a crane. The grapple is the crane here.
