# Slate Dovecote

Ship index 5. A prison transport, long empty. Built for the yard as one more ship after Winter Assembly.

## In one paragraph
Six cells hang off a narrow gallery like boxes on a rail. Air can only be let down from inside: every cell valve is on the gallery wall, next to that cell's door coil. The door circuit runs the length of the ship and is **fed from both ends**, so opening one breaker changes nothing. The second breaker is behind the block, past the live coils.

## Corporation: Ostrand Custody
A contractor paid by the head. It shows only in how the ship is built:
- Slate grey outside, off-white block letters, pale green paint inside.
- Everything is numbered: `BERTH 1` to `BERTH 6`, `SUPPLY 1 OF 2`, `SUPPLY 2 OF 2`.
- Nothing has a loose edge: bunks are welded steel, windows sit behind bars, doors slide.
- No doorway lines up with the next one.
- Cells are separate boxes with a gap between them. No shared walls.
- One valve on the outside, at the guard post. All others are inside.

## Menu text and pay
| | |
|---|---|
| Kind | Prison transport |
| Blurb | Six cells on one gallery, run by a contractor paid by the head. Empty for years. |
| Warning | The door circuit is fed from both ends. Open both breakers, let the coils drain, and vent every cell. |
| Worth | 8,600. Toughness 2.7 |
| Work orders | Six door coils, 800. Three property lockers, 450. Lose nothing, 850 |
| Opens at | 700 on Winter Assembly |

## Shape
Bow at -z. About 28 m long, 9 m across the cells, 5 m tall. Reach is between Tin Orchard and Quiet Thunder.

| Section | z | Outside | Room |
|---|---|---|---|
| Guard post | -12.4 to -7.0 | Blunt eight-sided block, barred windows, loading door in the bow | 101 kPa |
| Sally port | -7.0 to -4.0 | Bare square neck, four loaded braces around it | 0 kPa, double doors out of line |
| Gallery | -4.0 to 6.5 | Same square tube, cells both sides, keel under it. Two baffle walls inside, openings left then right | 101 kPa |
| Cells 1 to 6 | three a side | Separate boxes, 2.8 m deep, 0.8 m gaps, on two rails | see below |
| Plant room | 6.5 to 10.5 | Square block, no way in but the gallery | 101 kPa |
| Engine | 10.6 to 15.4 | One fat engine and one bell on the centre line | |

**Load path.** The one engine pushes the stern plate, plant room, keel and the two berth rails. Cells sit on the rails and clamp to the gallery wall. The guard post stands on the front of the keel, steadied by four braces.

**Silhouette.** Blunt head, thin neck, comb of boxes, square tail, single bell. The others: stubby tug with a crane, winged jet, open truss with pods, ring around a hull, spired liner.

### The six cells
| Cell | Air | Inside | Why it is different work |
|---|---|---|---|
| 1 port | full | Two steel bunks | Empty the air and the whole box can go to the Press |
| 2 starboard | full | Two steel bunks | The same, across the gallery |
| 3 port | full | Three property lockers, Vault | Best pay on the ship. Out by the door or the end wall |
| 4 starboard | full | Sick bay: couch and scanner, Workshop, medicine case, Vault | Mixed bays: sort it first |
| 5 port | **0 kPa**, no valve | Holding chair | Opening it from a full gallery pulls you in |
| 6 starboard | full | Ration crates, Vault | Tight. The end wall is the quick way out |

## Hazards, all existing ones
Numbers at upgrade level 0, then level 4, which is what a player here is likely to have.

**Power.** Battery bank and breaker in the guard post. Standby bank and breaker in the plant room. Both feed one bus along the gallery ceiling. Six door coils hang on it, one over each cell door. A coil drives its door; the door still slides by hand with E. Live coils strike anything in sight within about 3.3 m for 1.4 s in every 5 s, after a 1.2 s warning. Drain is 14 s, or 5 s, after the **last** supply is off.

**Air.** Guard post, gallery, plant room and five cells are full. One valve each. Only the guard post valve is outside.

**How they affect each other**
1. The cell valves are beside the coils. Air work waits for electrical work.
2. The second breaker is past six live coils. The baffles make the run a weave, not a straight dash. Steel stops a strike, so a cell or the far side of a door is cover.
3. Supply 2 can be reached from outside, but only by leaking the plant room through a cut clamp and waiting. That is the slow, safe way.
4. Opening a cell puts its air back in an empty gallery: about 17 kPa for one, 29 for two. Over 25 a burst panel costs safety.
5. With the coils dead, open every door and one valve empties the lot. Or use the valves one by one.

## Order of work
1. Vent the guard post from outside, or take the rush at the loading door. Open breaker 1. The display says one supply is still on.
2. Sally port, gallery, weave between strikes, plant room. Open breaker 2.
3. Back through the gallery while the coils drain: open cell doors, let the air down.
4. Clear cells 3, 4 and 6. Strip the coils, doors, valves and bus (Workshop).
5. Take the empty boxes whole: four wall clamps and one rail clamp each, then one tow to the Press.
6. Neck braces from the side. Guard post, plant room, engine, then gallery, rails and keel last.

## Names searched
Web search, 27 December 2026. Not a legal check.

| Searched | Found |
|---|---|
| "Iron Dovecote", "Slate Dovecote", "Grey Dovecote" with game, ship, Steam, tabletop, novel | No match. Dovecote Chess, a room called Dovecote in Blue Prince, a pigeon board game (Columba), garden dovecotes |
| Prison ships in games and tabletop games, with "Dovecote" | No match. Space Prison, Void Bastards, a live game set on a ship called Dove |
| "Ostrand Custody", "Harl & Dunmore", "Corrow Custody", "Corrow Custodial" | No match for a company. "Corrow" dropped: too close in sound to a real prison contractor |

Chosen: ship **Slate Dovecote**, corporation **Ostrand Custody**.

## Shared lines touched
| File | Change |
|---|---|
| `src/ships/mod.rs` | Module line, `PAR`, `SHIPS`, `JOBS`, `build` |
| `src/sim.rs` | Sixth place in saves and scores, fifth entry in `OPENS`, limits read from `SHIPS` |
| `src/lib.rs` | `lw-ext` gains three numbers at the end. `lw-save` keeps its 12 |
| `src/systems.rs` | A strike needs a clear line to the player. Breaker message counts supplies |
| `web/src` | Accent, lining, stencils, part lines, "supplies on" in the display |
| `tests`, `tools`, `examples` | Loops run over every ship |

## Review log
### Review 1, paper: idea, job, corporation, hazards
| Fault | What was done |
|---|---|
| The outside route skipped the live gallery at no cost | Fixed. All valves but one are inside, and the plant room is full, not empty |
| With two supplies the breaker message is false | Fixed. The message and the display count the supplies |
| Coils strike through walls | Fixed. A strike now needs a clear line. This is a shared rule: Quiet Thunder and Winter Assembly only get fairer |
| Coils guard doors nobody needs | Fixed. Cell valves and goods are behind them |
| "A door throws you" has few teeth | Claim cut to what the code does. Numbers given |
| The gallery run is trivial at level 4 | Baffle walls added, so it is a weave. Cover in cells. Level 4 numbers written down. To be timed when it flies |
| Six identical cells | Fixed. Six different jobs, one already empty |
| Cells pay least and are never entered | Fixed. Vault and Workshop goods in three of them |
| Thin freshness | Two supplies on one live run is now the centre of the ship |
| Missing pay, orders, shared lines; story in the text | Added. Backstory cut |
| "Dovecote" is close to a pun | Rejected. It is the plain word for a tower of small cells, and it fits Heron and Orchard |

"Corrow Custody" was also dropped for sounding like a real prison contractor.
