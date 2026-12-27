# Sober Witness

Hull inspector, small. File `src/ships/witness.rs`. Branch `claude/bold-gauss-7p0sjq`, from `claude/beautiful-rubin-hh42kg`. Status and the review log are at the end.

**One line:** a round lead cabin with a 13 m boom wrapped round its waist. It looks inside hull plates with gamma rays. The source that makes them is stuck in front of the cabin window, and the lead you are here to scrap is what keeps you alive.

## The job
Rust, cracks and missing weld metal hide inside a hull skin. You can only reach one side of it: the other side is full of cargo. So the inspector flies low over the hull and shines gamma rays into the plate. Some bounce back. Flat **scatter trays** beside the source record what comes back, and a hollow spot shows as a hole in the picture. The insurer pays only for plates it has a picture of.

| It has to | So it has |
|---|---|
| Cover a wide strip from one side | A boom 13 m across with a tray in each corner, faces down |
| Follow a hull that curves, without turning the whole ship | The boom turns on a **slew ring** round the cabin's waist |
| Not spin when the boom turns | A **counter wheel** on the roof, on the same axis, turns the other way |
| Look straight down at the plate from the middle of the strip | An upright drum of a cabin, in the middle, with windows round the front |
| Keep a strong source shut in lead between passes | A **source pot** at the right end of the boom, away from the crew |
| Move it to the plate | A crank in the cabin winds it along a **source tube** on the front of the boom, from the pot, past the cabin, to the **shoe** at the left end |
| Keep one person safe while it passes | Lead slabs on the front of the cabin only, and lead glass |
| Keep pictures from fogging | A dark plate store behind the cabin, on the far side from the tube |
| Hold still over a hull and not blow exhaust on it | Cold gas jets fed by bottles. One small engine at the stern, for travel only |

**What is wrong with it.** The right front tray tore off its outer hanger and folded back onto the boom. Its frame came down across the source tube and pinched it while the source was on its way home. The source is stuck in front of the cabin, 4.5 m short of its pot. All of it can be seen: a hanging tray, a flattened tube, an open, empty pot.

## Shape
From in front, a pillbox on a long bar. From above, a wide plank with a drum through the middle and a short tail. Every other ship is a hull along its length; this one is widest across, and its cabin stands upright. Nothing else has a turning arm with the hull inside it: Quiet Thunder's ring stands up and carries coils. The boom stopped 12 degrees round, and one tray hangs, so it is not square to anything.

## Attesby Surety, the corporation
An insurer. It inspects before it pays, and it files everything. Only in:
- **Paint:** chalk white, one oxblood band, thin black ruled lines. Kept clean. The dirt is at the engine.
- **Dates:** panels carry a stamped double ring with a date and PASSED. Bottles read DRAINED with a date.
- **Seals:** lead and wire seals on lockers, valves and plate boxes.
- **Numbers:** degree marks round the slew ring, slabs numbered 1 OF 3.
- Lettering: ATTESBY SURETY, SOBER WITNESS, AS-114, STAND BEHIND LEAD.

## Size and layout
Bow is -z, up is +y, metres. Mudlark is 11.7 long, 8.6 wide. This is about 12 long and 13 wide, 4.5 high with the wheel.

| Piece | Where |
|---|---|
| Cabin drum | Axis upright through the middle, 8 sides, 3.8 across, y -1.5 to 1.6. Two rows of skins on a sill ring at y 0.1 |
| Windows | Upper row: front and the two beside it. Lead glass |
| Lead slabs | Lower row, front and the two beside it, outside, 0.16 thick, y -0.75 to 0.1 |
| Slew ring | Round the drum, y -1.35 to -0.85, two halves |
| Boom | Two trusses either side of the drum, 2.4 m off the axis, y -1.3 to -0.8, joined at the ends |
| Trays | Four, 2.7 by 1.9, hung under the boom |
| Source tube | Front of the front truss, from the shoe at the left end to the pot at the right end |
| **Source** | About (0, -0.7, -2.8) |
| Plate store | Behind the drum, 2.4 wide, 2.0 high, y -0.25 to 1.75, z 1.95 to 5.4. It stays above the boom, so the boom can turn |
| Spine beam | Under the store, from the drum to the engine mount. The yard holds the ship by it |
| Engine | On the middle line behind the store, z 5.9 to 8, bell to 9.2 |

## Rooms
| Room | At the start | Lining | What is in it |
|---|---|---|---|
| Cabin | 101 kPa | Lead sheet in pressed squares, painted pale green | Desk under the front window with the **source crank**, seat, picture reader, fold-down bunk, water drum |
| Plate store | Empty of air | Black felt on battens, one red lamp | Plate boxes in racks both sides, drying cabinet, dose locker |

Ways in: a hatch in the cabin roof; an inner door from the cabin to the store.

## The two hazards
**Radiation: the lead agent's rule, used as it is** (paper on branch `claude/modest-mayer-a1j0zp`). Dose per second is strength over distance squared, times what gets through what is in between. Lead lets through 2%, machinery 30%, plate 70%. At the limit the shift is lost. Dose is its own budget, not suit damage. Seconds to the limit: 1.2 x distance squared in the open, so 5 at 2 m, 30 at 5 m, 235 at 14 m; behind lead, 50 times longer.

**Air (original).** The cabin is full. Its blue valve is on the roof at the back, in the shadow.

### How they work on each other
1. **The best cover is a full room.** The cabin is a metre and a half from the source and shaded. The two clamps that pinch the tube face back, towards the cabin: the fallen tray hides them from in front and from above. Through the front window opening you can shoot down at them while the sill and the slabs still hide the source. But the window has to come out first, and it is a pressure window.
2. **Get it wrong and the air pulls you at the source.** Free that window while the cabin is full and it bursts: up to 40 of suit, 20 safety, and the leak drags anyone in the cabin towards the hole. The hole is where the source is.
3. **The crank is in that room too.** It works; the tube does not. It can wind the source out to the shoe, 5.6 m away, at any time. It can only wind it home once the tray is off.

### What the player decides
The lead agent's ship moves big shadows with several stops. This one is small and close: **can I see the clamp and not the source?**

| Way | Costs |
|---|---|
| From cover: vent, in by the roof, window out, shoot the clamps over the sill, wind it home | Little dose. The shortest route if you line up well |
| Send it away first: vent, in, wind it out to the shoe, clear the tray from outside, back in, wind it home | Little dose, two trips |
| From outside, in the slot between drum and tray | About 2 m from the source: 5 seconds in all |
| Leave it out and strip the stern first | Safe, the drum covers it. But the front half has to be done some time |

After the pinch is clear the source still has to come home past the front of the ship. Anyone waiting on the right-hand side is in its path.

**The lead is worth money, and it is your cover.** Take a slab before the source is home and the cabin behind it is lit, crank and all.

### How the player sees it
- The lead agent's signs: motes in lit air, one line of text only when you are in it, clicks.
- **Browned paint and glass.** Gamma rays turn glass and paint brown. What faced the tube for years is brown and crazed; what stood behind something is clean, with a sharp edge. The pattern on the front of the drum points at the tube.
- The menu warning: "The source is stuck in front of the cabin. Keep lead between you and it. The cabin still holds air."
- The shift starts off the stern quarter, in the drum's shadow.

## Order of work
1. Vent from the roof valve. In by the roof hatch.
2. Free the front window. Shoot the two tray clamps over the sill.
3. Crank the source home. The pot closes round it.
4. Now it is cold. Pot to the Vault, trays, tube, boom from the ends in.
5. Glass, slabs, slew ring, cabin fittings, plate boxes.
6. Skins, store, engine, wheel. Spine last.

### Can it lock?
| If the player first | Then |
|---|---|
| Cuts the tube, pot or boom away with the source out | The source is stranded in the piece that holds it. The lead's rule: it can go to the Vault for no pay and a safety cost |
| Takes the crank | The same |
| Takes the slabs | The cabin is no longer cover. Distance and time still work |
| Bursts the cabin | Nothing is blocked. It costs suit, safety and dose |
| Opens the store door before venting | The air spreads into the store and leaves by the same valve with the door open |

## Pay
Worth 6,500. Work orders: deliver the source pot with the source in it; deliver the plate boxes (4); lose nothing at 75%. Vault: pot, lead glass, plate boxes, dose locker. Workshop: engine, trays, slew ring, wheel, crank, jets, bottles. Press: boom, lead, skins, frames.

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
None yet.

## Lead's rule
Paper only so far (commit f2948b2). No code yet.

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
