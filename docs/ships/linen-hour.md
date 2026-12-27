# Linen Hour

Ship index 5. File `src/ships/linen.rs`. Opened by a score of 700 on Winter Assembly. Base branch `claude/beautiful-rubin-hh42kg`.

## The ship
**Job.** An ambulance. It goes to ships and stations that cannot dock anywhere, backs up to them, and takes the sick in through its stern. It treats them on the way home.

**Corporation.** Ostrey Vale, a private hospital group. It bills by the minute. That shows in what it builds, never in a story:
- A time meter beside every door and a bed meter on every bed, each with its own bracket.
- White and pale green panels, a plum stripe and doors, corners rounded with two narrow plates instead of one.
- Lettering: OSTREY VALE, LINEN HOUR, BED 1, METERED. No cross, no crescent, no other medical sign.
- Two of every supply, because a bed that goes dark stops earning.

**Drive.** Two engines in front, high and wide on a yoke, with bells turned outward. They pull the ship. That keeps heat and exhaust away from the stern, where people are carried across, and puts the noise far from the beds.

**Silhouette.** A blunt, round-cornered van with a glass bubble nose, engines out ahead on a hammerhead yoke, and two shield coils low on outriggers beside the ward. From the front it is an X. The stern is one big docking collar.

## Rooms, bow to stern
| Room | At the start | What is in it |
|---|---|---|
| Cab | 101 kPa | Flight desk, two seats, bubble window |
| Ward | 101 kPa | Three beds with meters, blood chest, standby bank and **standby breaker** at the far end |
| Treatment room | 101 kPa | Treatment table inside the **scan coil**, surgery lamp, drug cabinet |
| Stretcher lock | Open to space | Stretchers, linen locker, oxygen, mains bank and **mains breaker**, vent valve for the treatment room |

## The two hazards
**Power.** One run goes the whole length of the ship. The mains bank feeds it from the stern, the standby bank from the ward. It carries three coils: the scan coil inside the treatment room and a ward coil on each outrigger. Opening one breaker makes nothing safe. The run is dead only when both are open, and then the coils still need to drain.

**Air.** Three rooms in a row are full. Vents: treatment room from inside the lock; ward from outside, below an outrigger and near a live coil; cab from outside on the far side.

**How they act on each other**
- The breaker that finishes the job is inside the deepest full room, behind the live scan coil. Coils arc for 1.4 s in every 5 s, after a 1.2 s warning.
- A door with pressure behind it blows the player back. Behind the ward door that means back into the scan coil. So the air decides whether the coil can be passed.
- Opening a full room into an empty one fills the empty one again.

**Ways through, all fair**
1. *Fast.* Mains off. Vent the treatment room from the lock and the ward from outside. Wait for the scan coil to finish an arc, then cross in the 3.6 s gap and open the standby breaker.
2. *Careful.* Vent the ward, free one ward roof plate from outside, drop in beside the standby breaker. The scan coil is never passed.
3. *Rough.* Open doors at pressure, get thrown about, and probably arced.

## Order of work
Mains breaker, vents, standby breaker, drain. Then outriggers and yoke, then skins, then rooms, then frames. Keel last.

## Name search
Done 2026-12-27 by web search. No name here is claimed to be free.

| Searched | Result |
|---|---|
| "Linen Hour" with Steam, game, tabletop, ship, brand; then novel, song, podcast, shop, spaceship, starship | No use found. Nearest: a story called Afternoon in Linen |
| "Ostrey Vale", "Ostrey" with hospital group, clinic, company, game, corporation | No use found |
| Hardspace: Shipbreaker ship names; medical companies in Star Citizen, Starfinder, Mothership | Neither name appears |
| Dropped: "Borrowed Minute" (too near Borrowed Time, a game and albums), "Averill Stroud" (Stroud has real hospitals), "Corvane" (near CorVent Medical), "Linen Swift", "Tessamer", "Marlow Teasel" | |

## Sources for the working parts
- Hospitals run critical loads from two independent supplies: [NEC and NFPA 99 overview](https://www.ecmweb.com/content/nfpa-99-and-nec-basis-healthy-electrical-system). Lockout has to cover every supply: [OSHA 1910.147](https://www.osha.gov/laws-regs/regulations/standardnumber/1910/1910.147).
- Superconducting coils round a crew room to bend radiation away: [CREW HaT, NASA](https://www.nasa.gov/directorates/spacetech/niac/2022/CREW_HaT).

## Shared lines touched
Filled in as they are made.

## Review log
