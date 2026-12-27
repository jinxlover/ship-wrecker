# Sober Witness

Hull inspector, small. File `src/ships/witness.rs`. Branch `claude/bold-gauss-7p0sjq`, from `claude/beautiful-rubin-hh42kg`. Status and the review log are at the end.

**One line:** an upright lead drum of a cabin with a 12 m boom wrapped round its waist, both arms drooping like an umbrella. It looks inside hull plates with gamma rays. The source that makes them is stuck in front of the cabin window, and the lead you are here to scrap is what keeps you alive.

## The job
Rust, cracks and missing weld metal hide inside a hull skin. You can only reach one side of it: the other side is full of cargo. So the inspector flies low over the hull and shines gamma rays into the plate. Some bounce back. Flat **scatter trays** beside the source record what comes back, and a hollow spot shows as a hole in the picture. The insurer pays only for plates it has a picture of.

| It has to | So it has |
|---|---|
| Cover a wide strip from one side | A boom 12 m across with four trays, faces down |
| Follow the curve of a hull | Both arms droop 28 degrees, so every tray faces the spot being lit |
| Take the next strip without turning the ship | The boom turns on a **slew ring** round the cabin's waist |
| Not spin when the boom turns | A **counter wheel** on the roof turns the other way |
| Look down at the spot | An upright drum of a cabin with windows round the front |
| Shine at that spot | The **shoe**, a lead cup open downwards, in front of the cabin |
| Shut the source in lead between passes | A **source flask** at the end of the right arm, as far from the crew as the boom goes. A crank in the cabin winds the source along a **source tube** on the front of the boom |
| Balance the flask | A **boom weight** on the left arm |
| Keep one person safe | Lead slabs on the front of the cabin only |
| Keep pictures from fogging | A dark plate store behind the cabin |
| Hold still over a hull, with no flame near it | Everything runs on cold nitrogen: four small jets, one drive nozzle, two big bottles, all empty now. It works round one port and is carried between ports |

**What is wrong with it.** Each tray has a stay to hold it steady. The front right stay lost its outer pin, swung back on its inner one, and its forked end dropped over the source tube while the source was on its way home. The source is trapped 0.7 m out of the shoe. The tube is held shut, not crushed: take the stay away and it runs again. The boom cannot turn past the fallen stay either. A steel **gate guard** covers the gate from outside. It is open only towards the cabin, so the crew could reach the gate from the window. All of it can be seen: a loose tray, a stay lying the wrong way, an open, empty flask.

## Shape
From in front, a pillbox under which two arms droop to either side: a limpet or an open umbrella. From above, a wide open frame with a drum through the middle and a short square tail. Every other ship is a hull along its length. This one is wider than it is long and its cabin stands upright. The arms droop well below the hull, so it does not read as wings. The boom stopped 12 degrees round, so it is not square to anything.

## Attesby Surety, the corporation
An insurer. It inspects before it pays, and it files everything. Only in:
- **Paint:** chalk white, one oxblood band, thin black ruled lines. Kept clean. The dirt is at the engine.
- **Dates:** panels carry a stamped double ring with a date and PASSED. Bottles read DRAINED with a date.
- **Seals:** lead and wire seals on lockers, valves and film boxes.
- **Numbers:** degree marks round the slew ring, slabs numbered 1 OF 3.
- Lettering: ATTESBY SURETY, SOBER WITNESS, AS-114, STAND BEHIND LEAD.

## Size and layout
Bow is -z, up is +y, metres. Mudlark is 11.7 long, 8.6 wide. This is about 11 long, 12 wide and 6 high. The code is the last word on numbers.

| Piece | Where |
|---|---|
| Cabin drum | Axis upright through the middle, 8 sides, 1.9 from axis to flat, y -1.5 to 1.6. Two rows of skins on a sill ring at y 0.1 |
| Windows | Upper row: front and the two beside it. Glass is not counted as cover |
| Lead slabs | Outside the lower front and the two beside it, y -0.85 to 0.1 |
| Stern post | Takes the place of the lower rear skin: a block from the floor to the sill ring. The spine butts against it |
| Spine beam | From the stern post to the drive, under the store. The yard holds the ship by it |
| Slew ring | y -1.4 to -1.0, 2.1 to 2.35 from the axis: 4 cm clear of the drum's corners. Two halves |
| Boom | Two trusses, 2.75 m either side of the axis, on four feet from the ring. Arms droop from x 2 to x 5.9, y -1.2 to -3.2 |
| Source tube | On brackets above the front truss, y -0.7, 3.2 from the axis |
| **Source** | 3.2 m in front of the axis, y -0.7, turned with the boom |
| Fallen stay | Fork over the tube, its two clamps standing up at y -0.2 |
| Plate store | 3.2 wide, 2.0 high, 2.75 long, bottom at y -0.05. Everything on the boom except the fallen stay turns below it |
| Cold gas drive | Behind the store, tilted to push through the centre of mass |

**The sight line.** The source is 3.2 out and 0.7 down, the slab tops at 0.1. From an eye 0.8 in front of the axis, everything below y 0.98 is dark and the clamps show above y 0.48. That is half a metre of good height. Nearer the glass it narrows. A test flies this.

**Roof plan.** Hatch behind the axis, 1.16 square clear. Counter wheel in front of it, 0.8 radius. Blue valve on the left edge.

**How it is built.** The builder lofts along z. The drum is lofted along z and then stood up; the boom is built square and then turned 12 degrees. Both turns live in the ship's own file. The cabin's air box is drawn inside the drum, so nobody outside counts as inside.

## Rooms
| Room | At the start | Lining | What is in it |
|---|---|---|---|
| Cabin | 101 kPa | Lead sheet in pressed squares, painted pale green | Desk under the front window with the **source crank**, seat, picture reader, bunk, water drum |
| Plate store | Empty of air | Black felt on battens, one red lamp | Film boxes in racks both sides, drying cabinet, dose locker |

Ways in: a hatch in the cabin roof; an inner door from the cabin to the store.

## The two hazards
**Radiation: the lead agent's rule, used as it is** (paper on branch `claude/modest-mayer-a1j0zp`). Dose per second is strength over distance squared, times what gets through what is in between. Lead lets through 2%, machinery 30%, plate 70%. At the limit the shift is lost. Dose is its own budget, not suit damage. Seconds to the limit: 1.2 x distance squared in the open, so 5 at 2 m, 30 at 5 m, 235 at 14 m; behind lead, 50 times longer.

**Air (original).** The cabin is full. Its blue valve is on the roof at the back, in the shadow.

### How they work on each other
1. **The best cover is a full room.** The guard hides the stay's clamps from outside. The place that sees them is the front window, over the sill, and there the slabs hide the source. But the window has to come out first, and it is a pressure window.
2. **Get it wrong and the air pulls you at the source.** Free that window while the cabin is full and it bursts, and the leak drags anyone in the cabin towards the hole.
3. **The crank is in that room too**, behind the lead. It has no motor: you stay and turn it for 12 seconds.

### What the player decides
| Way | Costs |
|---|---|
| From cover: vent, in by the roof hatch, window out and pushed away, one level shot over the sill, wind it home | Little dose |
| From outside: a few gaps in the guard show a clamp, close by or at a poor angle; or cut the guard off first | More dose and more shots |
| Strip the stern first | Safe, but the film in the store can fog if its cover goes |

One level shot frees both clamps. A blade held upright, or a shot from the wrong side, runs on through the source tube. The marks on the seams show that before the shot.

**The lead is worth money, and it is your cover.** Take a slab before the source is home and the cabin behind it is lit, crank and all.

### How the player sees it
- The lead agent's signs: streaks in lit air, hollow rings where cutting a shield would let light in, one line of text with the dose and the time to the limit, clicks.
- **Browned paint and glass.** Gamma rays turn glass and paint brown. What faced the tube for years is brown and crazed; what stood behind something is clean, with a sharp edge. The pattern on the front of the drum points at the tube.
- The menu warning: "The source is stuck in front of the cabin. Keep lead between you and it. The cabin still holds air."
- The shift starts off the stern quarter, in the drum's shadow.

## Order of work
1. Vent from the roof valve. In by the roof hatch.
2. Free the front window. Shoot the stay off the tube over the sill: two clamps on the fork, then the pin at its other end.
3. Crank the source home. The flask closes round it.
4. Now it is cold. Flask to the Vault, trays, tube, boom from the ends in.
5. Glass, slabs, slew ring, cabin fittings, film boxes.
6. Skins, store, drive, wheel. Spine last.

### Can it lock?
| If the player first | Then |
|---|---|
| Cuts the tube, flask or boom away with the source out | The source is stranded in the piece that holds it. The lead's rule: it can go to the Vault for no pay and a safety cost |
| Takes the crank | The same |
| Takes the slabs | The cabin is no longer cover. Distance and time still work |
| Bursts the cabin | Nothing is blocked. It costs suit, safety and dose |
| Opens the store door before venting | The air spreads into the store and leaves by the same valve with the door open |

## Pay
Worth 6,500. Work orders: deliver the source flask with the source in it; deliver the film boxes (4); lose nothing at 75%. Vault: flask, lead glass, film boxes, dose locker. Workshop: drive, trays, slew ring, wheel, crank, jets, bottles. Press: boom, lead, skins, frames.

## Where it comes from
- Looking inside a skin from one side: [NASA, backscatter X-ray of the Shuttle tank foam](https://ntrs.nasa.gov/citations/20060047572). Detectors sit round the source. Real sets use an X-ray tube; this one uses a sealed source because hull plate is thicker than foam. That step is ours, not NASA's.
- Pot, tube, crank and a source that will not come home: [IAEA, industrial radiography](https://www.iaea.org/sites/default/files/22/06/industrial-radiography.pdf).
- Lead for cobalt-60: half is stopped by 12 mm, [OSHA](https://www.osha.gov/ionizing-radiation/introduction/shielding-layer-examples).
- Gamma rays turn lead glass amber-brown: [ORAU museum](https://orau.org/health-physics-museum/collection/lichtenberg/glass/leaded.html).

These were read as search extracts, not in full.

## Name search
Done 2026-12-27 by web search. No name is claimed to be free.

| Searched | Found |
|---|---|
| "Sober Witness" with game, ship, Steam, tabletop, starship | No exact match |
| "Attesby Surety", "Attesby Mutual"; "Attesby" with game, Steam, tabletop, character, insurer, company | No insurer or game by that name in the results |
| "Honest Shadow" | Dropped. The radiation lead's branch had already taken it |
| "Sealwright", "Quillhaven" for the insurer | Sealwright is close to Sealright, a real packaging company. Both dropped |

## Shared lines touched
| File | What |
|---|---|
| `src/ships/mod.rs` | Module, par, list entry, work orders, build line: one each, at the end |
| `src/sim.rs` | Sizes follow the ship list. One more opening score: 700 on Honest Shadow |
| `src/lib.rs` | Four save numbers for each later ship, written only once such a ship is open or scored |
| `src/rays.rs` | The tube path, stops and jam words are a table entry per ship. No number of the rule changed |
| `web/src/main.js`, `models.js`, `parts.js` | Accent colour, one import and two hooks, part lines, small stencils |
| `tools/`, `tests/`, `examples/` | Loops follow the ship list. The jam helper looks before it cuts on this ship |

## Lead's rule
Taken from `claude/modest-mayer-a1j0zp`: 7425843 (rule), then 4d9ec31 (meter, streaks, clicks). Used as it is. Its words say "flask" and "film", so this ship's parts do too.

## Par
Double the fastest of eight scripted shifts: 253 s, so 505 s. The eight took 253 to 366 s and 21 to 58% of the dose limit.

## Review log
### Review 1: the idea
Reviewed as "Honest Shadow", a C-shaped arm with film on the far side. The fixes below led to a crushed tube in front of the cabin. The radiation lead turned out to have the same name, the same caliper shape and the same crushed tube, pushed first. So the ship was redrawn: new name, one-sided inspection, upright drum, boom round it.

| Fault | What was done |
|---|---|
| Source "stuck" but then wound in with no fault to fix | Fixed. A fallen tray pinches the tube. Clear it, then wind |
| Source already in its pot | Fixed. Pot, tube and shoe are three places |
| Cutting the pot off first skips everything | Fixed. The pot is empty; cutting it strands the source, which the lead's rule prices |
| "The air guards the winder" was false: a door dumps a room for free | Fixed. Claim dropped. Air now guards the best firing position |
| A burst across a beam was weak | Fixed. No beam. The leak pulls at the source, which `air_flow` already does |
| Nothing can lock, unproven | Table. To be proved by test |
| Ordinary after the wind-in | Partly. The source should be out for about 40% of a good shift. To be measured |
| Taught nothing new | Fixed. Position and cover are the lesson; there are four ways to buy it |
| Slab carried as a shield was assumed | Dropped as a plan. It works if the rule allows it, but nothing depends on it |
| Cobalt does not make X-rays | Fixed. Gamma rays |
| Arm angles disagreed | Gone with the arm |
| No sign of danger | Fixed. Motes, browned paint, start in the shadow |
| Thin name search | Fixed |

### Review 2: engineering
| Fault | What was done |
|---|---|
| The clamps could not be seen from shadow | Fixed with the reviewer's numbers: tube further out, clamps raised. A test checks it |
| The fallen tray could not reach the tube, and a crushed tube stays crushed | Fixed. A short stay on a pin, and the tube is held shut |
| No room for the slew ring; slot too tight | Fixed. Trusses moved out to 2.75. The slot is 1 m, and not offered as a way in: it is 1 m from the source |
| The boom would hit the engine and store | Fixed. Arms droop below them. A test turns the boom all the way round |
| No load path | Fixed. Stern post from floor to sill ring to spine |
| Yard clamp touches the floor, not the held beam | Left. Every ship has it: the clamps are drawn where they first touch the hull |
| Store door did not fit | Fixed. Opening moved off centre, store widened to 3.2, joint closed with a collar |
| Builder cannot loft upright; air box too big | Fixed. Own helpers, smaller box |
| Lead glass is not cover in the lead's rule | Fixed. No claim rests on glass |
| Roof too crowded | Fixed. Roof plan |
| Thrust missed the centre of mass | Boom weight on the left arm, drive tilted. A test measures it |
| No propellant, no power | Fixed. Cold nitrogen for everything, a flat power cell in the store |
| Reads as a stubby aeroplane | Changed: drooping arms, shorter tail, open frame. To be judged on pictures |
