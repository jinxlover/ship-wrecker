# Linen Hour

Ship index 5. File `src/ships/linen.rs`. Opened by a score of 700 on Winter Assembly. Base branch `claude/beautiful-rubin-hh42kg`.

## The ship
**Job.** An ambulance. It goes to ships and stations that cannot dock anywhere, backs up to them, and takes the sick in through its stern. It treats them on the way home.

**Corporation.** Ostrey Vale, a private hospital group. It bills by the minute. That shows in what it builds, never in a story:
- A time meter at the treatment room, a meter on every bed and a supply meter on each breaker. The supply meters are lettered MAINS 1 OF 2 and STANDBY 2 OF 2, so the count is in front of the player at the first switch.
- White and pale green panels, a plum stripe and doors, corners rounded with two narrow plates instead of one.
- Lettering: OSTREY VALE, LINEN HOUR, BED 1, METERED. No cross, no crescent, no other medical sign.
- Two of every supply, because a bed that goes dark stops earning.

**Drive.** Two engines in front, high and wide on a yoke, with bells turned outward. They pull the ship. That keeps heat and exhaust away from the stern, where people are carried across, and puts the noise far from the beds.

**Silhouette.** A blunt, round-cornered van with a glass bubble nose, engines out ahead on a hammerhead yoke, and two shield coils low on outriggers beside the ward. From the front it is an X. The stern is one big docking collar.

**What it teaches.** A switch you opened is not a dead line. One line can have two supplies, and each hazard sits in the way of the other's switch. The trade it comes from is lockout: find and open every supply before you touch the work.

## Layout, in metres
z runs along the hull, bow negative. The hull is 4.4 wide and 4.7 high with twelve sides: four broad flats and two narrow plates at each corner.

| Room | z | At the start | What is in it |
|---|---|---|---|
| Cab | -9.7 to -6.7 | 101 kPa | Flight desk, two seats, bubble window |
| Ward | -6.7 to -0.3 | 101 kPa | Three beds with meters, blood chest, standby bank, **standby breaker** at the bow end behind the bank |
| Treatment room | -0.3 to 6.9 | 101 kPa | Treatment table between two **scan coils**, upper and lower, at z 3.3; surgery lamp, drug cabinet |
| Stretcher lock | 6.9 to 9.6 | Closed and empty | Stretchers, oxygen, mains bank, **mains breaker**, the treatment room's vent |

Outside: two water tanks along the ward roof, a yoke across the cab roof at y 3, engines at its ends (x 5, bells turned 20 degrees out and 15 up, clear of the coils), a ward coil on an outrigger each side (x 6.2, y -1.2, z -3.5), a docking collar round the stern door. The power run lies outside along the roof corner, in plain sight, and dips through the skin to each thing it feeds.

## The two hazards
**Power.** One run, two supplies, four coils. The mains bank feeds it from the lock, the standby bank from the ward. The standby is always on the line, so a bed never blinks. Opening one breaker changes nothing. The run is dead only when both are open; then the coils drain.

The coils are magnets that lost their coolant in lay-up. They cannot hold the current steady, so they build and dump.

**Air.** Three full rooms in a row behind a closed, empty lock. Vents: treatment room in the lock, ward on the right side plate, cab on the roof.

**Coil reach.** A coil hurts within 3.0 + 0.6 x its radius, measured from its middle, with no regard for walls. So walls have to stand outside the reach:

| Coil | Reach | Nearest place that must be safe | Distance |
|---|---|---|---|
| Scan coils, z 3.3 | 3.5 | Lock wall z 6.9, ward wall z -0.3 | 3.6 |
| Ward coils, x 6.2 | 3.7 | Ward side plate x 2.2 | 4.0 |

Nobody is hit through a wall. A test measures this.

**How they act on each other**
- The breaker that ends the job is in a full room, beyond a live coil.
- The scan coils reach all of the treatment room and nothing past its walls. Cross it in the 3.6 s gap or take 28 damage.
- Open the ward door while the ward is full and the wind pushes you back towards the coils. A player who holds forward beats it; one who drifts is late for the gap.
- The ward's vent faces a live ward coil. Reach for it from the bow or stern side, not from straight out.
- A full room opened into an empty one fills it again. The bulkheads then burst if cut.

**Ways through**
1. *Short.* Lock, mains breaker, treatment vent, ward vent from outside, then through the treatment room in the gap to the standby breaker.
2. *Long.* Vent cab and ward from outside, cut two bubble panes, go in through the cab door to the standby breaker, then back round to the lock for the mains. No coil to pass, more cutting and flying.
3. *Paying.* Cut a live plug from beyond 7 m. It costs 20 safety each time, as on every ship. That is a price, not a hole.

## Order of work
Both breakers, vents, drain. Then the outriggers, tanks and yoke, then skins, then rooms, then frames. Keel last.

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
### 1. Idea, job, corporation, hazards
| Fault found | What was done |
|---|---|
| After the first breaker the game says "Supply off" while the standby still feeds the run | Real. `press_use` will say another supply still feeds it, with a test |
| Wind does not decide the crossing; claim too strong | Real. Claim cut back to what the code does |
| Standby breaker reachable through one roof plate or the cab | Partly. The bank now hides the breaker from the door and roof side. The cab way stays as an honest long way round |
| Coils strike through walls | Real. Rooms and outriggers sized so no reach crosses a wall, with a test |
| Lock "open to space" is not how rooms work | Real. The lock is now closed and empty |
| Order of the three rooms does not matter much | Partly. With a closed lock, doors alone no longer empty the ship |
| Live plugs can be shot from afar for 20 safety | Rejected. Same price on every ship, and changing it would change four other ships |
| Cable next to the opened breaker is safe to cut while the run is live | Rejected. It is a shared rule. The display still says Power live |
| "Barely new", lesson not stated | Lesson and trade now stated. Two supplies on one line is on no other ship |
| Scan coil round a patient that arcs is not believable | Real. Now two drums above and below the table, as in an open scanner, and a stated reason why they dump |
| Scripted player would play it wrong | Real. It gets this ship's order and waits for the gap |
| Meters are chores | Real. Fewer, and the supply meters now carry the count the player needs |

