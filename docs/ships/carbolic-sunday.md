# Carbolic Sunday, a hull washer

Branch `claude/gallant-pascal-3afp6c`, from `claude/beautiful-rubin-hh42kg`. Lane: corrosive chemicals (rule built by a lead agent), with air pressure.
Status: **design on paper.**

## Job
Old hulls carry layers of paint and a hard crust of oxide. Both hide cracks, so a hull is stripped before it is inspected. The Carbolic Sunday comes alongside a round hull, presses an open hood over one side of it and creeps along, washing one strip at a time.

The acid is a thick paste that hardly boils in a vacuum. The front gantry throws it on, it works for the length of the hood, and the rear gantry knocks it off with thick rinse. The hood is there to catch what bounces: in a vacuum nothing falls and nothing can be sucked along, so spent paste keeps going until a wall stops it. It collects on the hood walls, is scraped to the grille and pumped into the spent tank. Hull strippers in dry dock use the same three things on a small scale: jets inside a hood, a brush seal round its edge and a pump-out to a dirty tank.

Menu text
- Kind: Hull washer
- Blurb: Strips old paint and scale off other ships with acid, one strip at a time.
- Warning: Acid is still in the pipes, and it eats suits and steel. Shut it off and flush it before you cut a pipe.

## Shape, from job and drive
A cross seen from above. x is starboard, y is up, z is aft, metres. From the bow it is an open claw. None of the five ships is lopsided or has an open mouth.

| Piece | Where | Why |
|---|---|---|
| **Hull** | z -12.6 to 4.4, 4.0 wide, 3.5 high, flat sides with cut corners. Frames at -12.6, -10.6, -7.5, -4.3, 0, 4.3 | Three rooms in line and a strong back for the hood |
| **Hood** | starboard, centred on z 0. Throat x 2.3, 2.6 high, 7.4 long. Middle hoop x 4.4, 4.4 high, 9.2 long. Lip x 7.0, 7.8 high, 11.8 long | Covers one strip. Opens sideways because the ship travels along the customer, not at it. The middle hoop carries four struts back to the hull next to the pump room bulkheads |
| **Eaves** | top and bottom, x 7.0 to 9.4, bent inward to y 3.3, with cheek plates at the four ends | Reach round a hull 9 to 12 m across. Brush seal along the edges |
| **Two gantries** | inside the hood at z -4.0 and +4.0, bent to follow a round hull, hung from the lip above and below | Front one sprays acid, rear one rinses |
| **Acid tanks** | port side, two, one above the other, z -2.7 to 2.7, on saddles | Balance the hood across the thrust line |
| **Rinse tank** | port side, z -8.0 to -4.6 | Water based, harmless |
| **Spent tank** | starboard, under the throat, z -2.5 to 2.5 | Next to the grille it is filled from. Out of the customer's sight |
| **Two pressing engines** | port side at z -3.6 and +3.6, bells pointing to port, level with the middle of the hood | Push the hood against the customer while the jets push it off. Two, evenly spaced about the hood, so the ship can also turn |
| **Two drive engines** | stern, x -1.5 and +1.5, z 5 to 9.6 | Small. Slow travel between jobs. The aft hatch opens between them |
| **Keel beam** | centre line, under the decks, one length to each room | Last to go. The yard holds the ship by it |

About 23 m long, 15 m wide, 8 m high. Tin Orchard is longer and thinner.

## Corporation: Tarrowby Hull Care
A cleaning contractor. It sells how things look from the customer's side. That is a **building habit** the player's cutter meets, not only paint:
- **Starboard, bow, roof and hood** (the customer's side): aqua and white with a coral stripe, big lettering. Bolt-on **show panels** hide the real skin and the pipes. Many small neat clips, and good plate behind.
- **Port and belly** (never seen): bare primer and rust, patches in the wrong colour. No covers, so pipes, valves and saddles are all in the open: ugly, but quicker to take apart. Drip marks under the flanges.
- **Inside the hood**: no paint left. Etched bare steel.
- Lettering: "CARBOLIC SUNDAY", "TARROWBY HULL CARE", and the slogan "BARE METAL IN ONE PASS". On the port side only what the law asks for: "ACID", "RINSE", "SPENT".
No story text and no jokes.

## Rooms
| Room | z | Air | Lining | In it |
|---|---|---|---|---|
| Control cab | -12.5 to -7.6 | 101 kPa | White enamel panels, the only clean room: customers sign for the work here | Flight console facing forward, wash console facing the hood, two seats, sample case |
| Wash lock | -7.4 to -4.4 | 101 kPa | Green painted sheet | Suit locker, hose reel, nozzle case |
| Pump room | -4.2 to 4.2 | 101 kPa | Black rubber sheet, because acid eats the rest | Acid pump, soda feed, strainer, spare paste drums |
| Hood | | open | Etched bare steel | Grille, two gantries, spray pipe |

Doors in line: cab, lock, pump room, then the aft hatch to space. Vent valves for all three rooms are outside on the port side.

## Two acid circuits, not one
1. **Feed.** Two tanks, a hand valve on each, one header through the port wall to the acid pump, across the pump room, through the starboard wall and along the hood to the front gantry and its four spray heads.
2. **Spent.** Grille to spent tank. Its valve is **inside the hood**, beside the grille. Shutting the two feed tanks does nothing for it. It is labelled SPENT and counted on the display with the others.

The **soda feed** in the pump room flushes whatever circuit is shut off. That is the real order for acid plant: drain, neutralise with soda ash, rinse until the water comes out neutral.

The rinse pipe is a flat duct with square clips, not a round pipe with collars, so its shape as well as its label says it is not acid.

## The two hazards together: acid and air
What the game's air rule does today: a **vent valve** lowers a room's pressure and moves nothing. An **open door or a cut hole** makes a draught that drags people and loose things to it. That gives the pump room two honest ways to empty:

| Way | Gain | Cost |
|---|---|---|
| Vent valve, port side | Still. Anything loose stays where it is | A trip round the outside, and any acid loose in the room is still there |
| Aft hatch | One key, empty in seconds, and the draught clears loose acid out of the room | It throws you and the acid through the same door. Stand to the side of it, outside, with a hand on the hull |

If the lead's drops do not follow air, the hatch still pulls the player towards or away from drops that hang in the way, and a cut pipe in the pump room means drops in the smallest space on the ship. Either way it is not a fourth step in a list but a choice of where to let the acid go.

## Order of work, and the choices in it
The clean way, for any player: shut the two feed valves (port) and the spent valve (hood), flush in the pump room, vent, cut.
What a good player gains by knowing more:
- **Skip the flush on the feed** and cut the spray pipe at the lip, blade across, standing back. The pipe's load goes into the open. Cost: a short time when the hood mouth, the best paid work, is not a place to be. Do it, then go and work the port side while it drifts off.
- **Take the spent tank first.** Shut one valve, cut one collar. It frees the hood without going inside at all.
- **Flush early**, then use the wait inside the pump room, which is the room with the most small valuable things.
Both routes are to be timed with the scripted player in review 4. If one always wins, it changes.

To keep the hood from being a run of plates: the gantries block the mouth and come out first, the spray heads go to the Workshop and still hold acid if nothing was flushed, and the hood plates are few and large (22).

## Build budget
About 135 parts and 270 seams. Worth and par are set after review 4.

## Names searched
All searches on 27 December 2026. "Nothing found" means these searches found nothing. It does not mean a name is free.

| Name | Searched | Found |
|---|---|---|
| Carbolic Sunday (ship) | Web: exact phrase with ship, game, band, book. Steam, tabletop, board game, spaceship. "Carbolic" in ship lists of Culture, Traveller, Elite Dangerous, EVE Online. "Carbolic" as a Steam title | Nothing with that name. Carbolic is an old soap and disinfectant word |
| Tarrowby (corporation) | Web: cleaning company, game corporation, Traveller | Nothing with that name |
| Rejected: Gleamwell, Merrow Bright | Web: cleaning companies | Close to several real cleaning firms |

## Sources
- Vacuum shroud with brush seal: [US 5628271](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/5628271), [US 6425340](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/6425340). Jets push the machine off the hull and it must be held on: [crawler](https://www.chemicalonline.com/doc/crawler-0001).
- Drain, neutralise with soda ash, rinse to neutral: [BHEL chemical cleaning specification](https://tenders.bhel.com/sites/default/files/NIT_3622_6.pdf).
- Rubber lined acid tanks fail first at their supports: [engineers' forum](https://hghouston.com/discussion-forums/forumid/6/postid/2616/scope/posts/rubber-lining-of-acid-tanks), an opinion, not a standard.

## Shared lines touched
None yet.

## Lead commit used
None yet. No branch covered corrosive chemicals when this was written.

## Review log

**Review 1, idea.** Eleven faults.
- Fixed: a vent makes no draught in this game, so the plan now rests on the hatch, which does. Three tanks in a row was Tin Orchard again: now two, plus a second circuit with its own valve in the hood. Routes through the shift now have costs. The dirty acid has a valve, a label and a count. Rinse duct has its own shape. The paste explains acid in a vacuum, and the hood catches instead of sucking. Show panels make the corporation something you cut through. Slogan changed, warning cut to one idea.
- Rejected: "put loaded gantry arms in the hood". The brief is one new hazard with one original one, and that is air. The hood gets the spent valve and full spray heads instead.
- Rejected: "the name undersells acid". Carbolic is itself an acid, and the blurb says acid.
