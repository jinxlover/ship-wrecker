# Brass Tally

Working record for one ship. Status is at the bottom, kept current after each step.

## The ship on one page
- **Name:** Brass Tally. A brass tally was the token a dock office gave as proof that the dues were paid.
- **Job:** customs cutter. It catches a ship outside a harbour, mates bow to hatch, brings crew and goods through a scanner, and takes port fees.
- **Size:** small. Hull 11.4 m, 14 m with engines and docking arms. Mudlark is 12 m.
- **Owner:** Tolmere Port Dues, a fee collector the harbours hire to police their docks.
- **Hazards:** power (six scanner coils) and air (a boarding lock and the duty cabin behind it). Nothing new in `src/systems.rs`.
- **Place in the game:** ship index 5, opened by a score on Winter Assembly. Short and exact after a long ship.

## Tolmere Port Dues, as far as the ship shows it
- **Paint:** maroon hull, pale stone upper works, brass fittings. Outside it is kept fresh, because ship masters see it. Inside, paint is worn to the metal and the lining is patched.
- **Lettering:** ship name, `TOLMERE PORT DUES`, `T.P.D. 6`, and on a board over the roof `STAND BY TO BE BOARDED`. Stencils are instructions, never slogans.
- **Building habits:** everything that touches a customer is heavy and polished (collar, arms, safe). Everything the crew uses is the cheapest that works (one bunk, one seat, one table).
- **Labels:** goods taken for unpaid dues are marked `HELD`.

## Shape follows the job
Side view, bow to the left. z in metres.

```
                          ______board______
                         /‾‾‾‾‾‾‾‾‾‾‾‾‾‾‾‾‾‾|  
 arms ==[  ]O O O O[____/ screen | duty    |===> three engines
 collar [  ] coils [ bay | lock  | cabin   |===>   in a row on
      ==[__]O O O O[_____|_______|_________|===>   the transom
       -5.2  -4.5  -2.7  0.5     2.1       6.2       8.7
```

- A **low bow with an open mouth**: a square-shouldered collar with a rubber lip, and two docking arms that reach ahead and hold the other ship.
- A **bare waist**: no steel skin where the scanner is, because steel would blind it. Six coils run fore and aft between two frames, like ribs, and you can see through them.
- A **raised cabin aft** with a sloped windscreen that looks over the low bow, like a harbour launch.
- **Three slim engines in a row** across the transom, like outboard motors on a patrol boat. High push for a short chase, and one can fail without losing steerage.
- Hull section is a launch's: flat roof, flared shoulders, narrow belly. Not the regular tube of Paper Heron and Quiet Thunder, nor the even cut corners of Mudlark.

| Existing ship | Seen from far off | How this one differs |
|---|---|---|
| Mudlark | Block, wheelhouse in the middle, crane, two side engines | Low front, high back, open ribs, nothing on the sides |
| Paper Heron | Long needle with wings | No wings, blunt open mouth |
| Tin Orchard | Bare truss with glasshouses | Closed hull aft |
| Quiet Thunder | Tube through a big ring | Coils are ribs inside the hull line |
| Winter Assembly | Tall spires on a dark hull | A tenth of the bulk |

## Rooms
| Room | Air | Inside | Lining |
|---|---|---|---|
| Inspection bay | None. Open at the bow and through the ribs | Roller bed with held crates, inspection table, weigh scale, evidence cage. Lock door and blue lock valve at the back | Bare painted steel, scraped |
| Boarding lock | 101 kPa | Empty but for a hand rail and a glove box, so there is room to turn round. Two doors | Ribbed rubber matting, black and worn |
| Duty cabin | 101 kPa | Helm, seat, fee desk, safe, bunk, batteries, **breaker**, blue **cabin valve** | Patched grey cloth and bare foil |

## The two hazards work on each other
1. The **breaker for the coils is in the duty cabin**, behind air.
2. The **only door to the cabin is through the lock**, and the lock opens into the bay, **behind the live coils**.
3. The coils fire every 5 seconds: 2.4 s quiet, 1.2 s hum, 1.4 s arc. They reach 3.5 m. The last metre of the bay, in front of the lock door, is out of reach.
4. The **cabin valve is inside the cabin**, so the cabin cannot be let down from outside.
5. If both lock doors are open at once, the cabin's air leaves through the lock and **throws you back up the bay, into the coils**. If you shut the first door behind you, the air has nowhere to go: it only fills the lock.

So the order is a real one: test the lock, vent it, go in, shut the door behind you, open the next. No existing ship asks for the door behind you to be shut.

### Order of work
1. Watch one pulse from outside the bow. Fly in through the mouth as an arc ends.
2. In the clear metre by the lock door, press E on the blue lock valve. Open the door.
3. Go in, turn, shut the door.
4. Open the cabin door. Air fills the lock.
5. Open the breaker. The coils take 14 s to drain.
6. While they drain, press E on the cabin valve. With the lock door open both rooms empty.
7. The ship is safe. Free the skin of the cabin, the coils, the bay, then the engines. Keel last.

### Quicker, riskier
- Fly in during the hum instead of after the arc.
- Leave the doors open and take the blast. It empties the cabin at once, but it may put you in an arc: 20 suit a second and 10 safety.
- Shoot a cabin window: 20 safety and up to 40 suit if you are near.
- Shoot the power run on the roof: 20 safety, a shock if near, and the coils still have to drain.

None of these is blocked. Each is worse for the score than the clean way.

### Why it is fair
- Coils, pulse, hum and arc can all be seen from outside the ship before you commit.
- The words already in the game cover it: `Coils charging`, `Coils discharging. Stay clear`, and the door prompt gives the pressure on the far side.
- Stencils in the bay: `SCANNER LIVE`, `SHUT DOOR BEHIND YOU`.
- The menu warning says it in one line.

## How it is held together
- Keel in three lengths, joined through the bulkheads, so no part passes through a wall. The yard holds the middle one.
- Frames: collar plate, two coil frames, lock wall, cabin wall, windscreen frame, transom plate. All skins are lofted panels welded to these.
- A roof spine and the keel carry the load across the bare waist, because the coils cannot.
- Coils sit in saddles on the two coil frames, with a plug at the aft end to a power ring.
- Batteries and breaker stand on the cabin deck. The power run goes up through a gland in the roof, forward along the outside, and down to the ring.
- Engines hang on brackets bolted to the transom.

## Parts and value
About 100 parts, worth 7,200 marks. Most of the weight goes to the Press, coils and engines to the Workshop. Held crates, safe and glass go to the Vault.
Work orders: deliver the scanner coils, deliver the fee safe, lose nothing.

## Name search
Searched on 27 December 2026. A search that finds nothing is not proof that nobody uses a name.

| Searched | Where | Found |
|---|---|---|
| "Brass Tally" game, spaceship, Steam, tabletop | Web | No use of the exact name. Near: the board games Brass and Tally Up |
| "Brass Tally" | Steam, itch.io | No use of the exact name. Near: Brass, Brass & Brine, Brass Lament |
| "Brass Tally" | BoardGameGeek, DriveThruRPG, RPGGeek | No use of the exact name |
| "Brass Tally" company, brand, band, book | Web | No use of the exact name |
| "Tolmere" company, corporation, game faction | Web | No use found |
| "Tolmere Port Dues", "Tolmere Dues", "Tolmere Wharfage", "Tolmere Ltd" | Web | No use found |
| "Tolmere" | BoardGameGeek, DriveThruRPG, RPGGeek | No use found |
| Also looked at and left: Sworn Measure, Harbour Tally, Corrand | Web | Not used here |

## Shared lines touched
None yet.

## Reviews
| # | Subject | Result |
|---|---|---|

## Status
Designed on paper. Nothing built.
