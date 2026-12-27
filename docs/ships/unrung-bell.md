# Unrung Bell, a flying bell foundry

Sixth ship. Hazard: molten metal. Status is at the bottom of this file.

## The job
Engine bells burn out. A ship with a dead bell far from a dock cannot fly to a foundry, so the foundry flies to it. The Unrung Bell takes the burnt bell and any scrap copper aboard, melts it, and casts a new bell. It arrives in the yard with a full furnace: the last charge was melted and never poured.

## The drive, and why it is a tower
Four slow argon engines at the foot push along the length of the ship. Under that gentle push "down" is towards the engines, so the ship is built like a building: decks lie across the thrust, not along it.

- The furnace sits above the moulds. Under way, metal runs down into them, and gas bubbles rise out of it. That is the reason for the shape.
- The crew live above the furnace, so nothing that spills can fall on them. A heat shield brim lies between.
- The plant and batteries sit below everything, low and near the engines.
- Argon does two jobs: it feeds the engines, and it covers the melt. It does not burn. This ship has no fuel hazard on purpose.
- In the yard the engines are off, so nothing runs down by itself. An electromagnetic pump at the tap moves the metal. **The pump needs power.** That is the root of the whole procedure.

The metal is bell copper, a copper alloy. Rocket chamber liners have really been vacuum cast in copper alloys, and an electromagnetic pump is a real foundry tool for non-ferrous metal (it does not suit iron).

## Silhouette
A tall, narrow, upright tower on four splayed legs, open in the middle, with a finished bell hanging in an A-frame at the top and an inclined skip track up its back like a blast furnace. The five other ships all lie along the ground plane: a stubby tug, a winged plane, a long truss, a cylinder in a ring, a liner with spires.

## Layout
World heights in metres. The tower is about 5 m square with cut corners, and about 29 m tall.

| Height | What | Contents |
|---|---|---|
| 11 to 15 | Bell frame | Two A-frames, hoist, sheave, a finished bell on the hook, mast |
| 7.2 to 10.6 | Crew house, 101 kPa | Bunks, galley, table, lockers, water tank, air scrubber, roof hatch |
| 7.3 to 9.6, front | Pour cab, 101 kPa | A glazed box that leans out over the casting floor, so the pourer can see every mould. Desk, seat, door to the crew house |
| 6.9 to 7.2 | Heat shield | A brim wider than the tower |
| 1.9 to 6.9 | Furnace house, no air | Furnace in its cradle, four live winding sections, lid, charge door, radiators. The corners are open and hold the four tie rods |
| -5.2 to 1.9 | Casting floor, open | Four posts with knee braces. Tap pump, down runner, tundish in the middle, four runners, four gates, four moulds standing in the four arches |
| -8.7 to -5.2 | Plant room, no air | Battery banks, breaker, argon pump, king post (the yard clamp holds this), mould stores |
| -14 to -8.7 | Foot | Four splayed legs, four engines, four bells. Argon tanks stand round the plant room |
| Back, -9 to 7 | Skip track | Scrap hopper at the foot, inclined track, skip car part way up, charge door at the top |

## The new system: the melt
Three rules.

1. **Metal stays liquid only in the furnace, and only while the power is on.** Everywhere else it starts to set at once. Thin things set first, thick things last.
2. **It goes wherever a gate is open.** If every open mould is full it backs up into the tundish, and if the tundish is full it bursts out.
3. **Dark does not mean solid.** A skin forms in seconds; the middle stays liquid. Cut into it early and it comes out.

### What the player does
- E on the tap starts the pump. E on a gate opens that mould. The prompt says what it holds: "Close the gate to the large bell, 64% full".
- Every mould carries five tell-tale lamps on its side, fed by thermocouples. They light one after another as the metal sets. Five lit means set. The word under the crosshair says the same: "Large bell mould, 60% set".
- Molten metal that escapes flies out as glowing blobs. They drift, stick to what they hit, and go dark. Touching a hot one burns the suit.
- A runner that has frozen part way can be **lanced**: one shot of the cutter into it melts it open again. A shot into a vessel that still holds liquid warns once, and the next one lets it out. This follows the shot-once-warns rule that fuel tanks already have.

### Numbers to start from
| | Holds | Sets in |
|---|---|---|
| Furnace | 100 | never with power; about 95 s without |
| Tundish | 6 | 25 s |
| Runner | small | 12 s |
| Large bell | 30 | 60 s |
| Small bells, two | 20 each | 35 s |
| Pig mould (plain ingots) | 40 | 120 s |

Flow is 2.6 units a second, shared between open gates. A full pour takes about 40 s.

### Where the skill is
- **Order.** The charge fills the three bells and 30 of the pig mould's 40. Pour the pig first and the last bell runs short. A short bell is scrap, worth half. But the pig is also the slowest to set, so leaving it to last costs time at the end.
- **Timing.** Open the next gate before the last mould is full, or the tundish backs up. Open them all together and each gets a thin stream; a thin stream sets before the mould is full (a misrun).
- **Overlap.** The set times are long enough to do other work in, and the player has to remember what is still soft.
- **Reversed habit.** Quiet Thunder teaches "breaker first". Here the breaker comes after the pour. Opening it early does not kill the player or end the shift: the furnace starts to freeze, a message says so, and closing it again recovers it.

### It cannot be skipped
- Cutting the furnace, tap, tundish, a runner or a mould while it holds liquid spills it: blobs, a slip of 20, and the metal is lost.
- Opening the breaker and waiting for the furnace to freeze solid is allowed. Then it is one great lump grown to its lining, a "salamander", and 70% of the metal's worth goes with it. Slow and poor, but never stuck.
- The windings round the furnace are live until the breaker is open, so the furnace cannot be stripped with the power on without a shock.

### What it combines with
- **Power:** the pump and furnace need it, the windings shock while it is on.
- **Air:** the crew house and pour cab are full and must be vented.
- **Loaded steel:** the four furnace tie rods are under tension and spring outward.

No fuel, no charged coils, no ember. The ember is one object cooled and then rushed out against a clock. The melt is a quantity that is moved, divided and left alone, and the player acts before cutting, not after.

## Order of work
1. Tap and gates: large bell, small bells, pig last. Keep the stream moving.
2. Vent the crew house and the pour cab while the moulds fill.
3. Furnace empty: shut the tap, open the breaker.
4. While the moulds set: skip track, bell frame, crew house, engines.
5. Bells: break each mould when its fifth lamp is lit. Castings to the Vault.
6. Windings, furnace, tie rods from the side, posts, plant room, king post.

## Real practice behind it
- **Drain it before you wreck it.** Before a blast furnace is taken down, the iron left below the tap hole (the *salamander*) is tapped out while it is still liquid, with some pressure kept on to push it. If it freezes in place it has to be broken out in huge lumps. [Salamander tapping, IspatGuru](https://www.ispatguru.com/salamander-tapping-for-capital-repairs-of-blast-furnace/), [Danieli Corus](https://www.danieli-corus.com/services/salamander-tapping-services), [US2810634A](https://patents.google.com/patent/US2810634A/en).
- **Never let it freeze in the furnace.** "In the event of a prolonged power failure, a loss of coolant or other prolonged furnace shutdown, the furnace must be emptied." [Foundry Management & Technology, part 2](https://www.foundrymag.com/feature/molten-metal-splash-and-furnace-refractory-safety-part-2).
- **Leave a casting in its mould until it is safe.** The time depends on the metal, the mould and the size and shape of the casting. [US Navy Foundry Manual, part 3](https://maritime.org/doc/foundry/part3.php).
- **Thick sets last.** Chvorinov's rule: setting time grows with the square of volume over surface. [Chvorinov's rule](https://en.wikipedia.org/wiki/Chvorinov%27s_rule).
- **Slow or broken pouring spoils the casting.** Misruns and cold shuts come from metal that freezes before the mould is full; causes include thin sections and "slow and intermitted pouring". [Casting defect](https://en.wikipedia.org/wiki/Casting_defect).
- **Spills travel, and pits below furnaces kill.** [OSHA news release on a mould pit leak, 2024](https://www.osha.gov/news/newsreleases/chicago/20240627), [HSE, molten metals](https://www.hse.gov.uk/moltenmetals/).
- **Tie rods are stretched on purpose.** They squeeze a brick furnace together as it swells and shrinks, and need slacking as it cools. [US6814012B2](https://patents.google.com/patent/US6814012B2/en).
- **Copper alloy, cast in vacuum.** Shuttle main engine liners were vacuum cast copper alloy. [NASA report](https://ntrs.nasa.gov/citations/19870007469). Electromagnetic pump casting: [US5205346A](https://patents.google.com/patent/US5205346A/en).

Not sourced: lancing a frozen runner with the cutter is our own version of opening a frozen tap hole with an oxygen lance. The salamander patent above lances iron, but no source found describes runners. Set times are game times, not real ones.

## Name
Unrung Bell: every bell it makes is for an engine that has not run yet. Pattern: adjective, plain noun, like Quiet Thunder and Paper Heron.

Searched on 2026-12-27:
| Search | Found |
|---|---|
| "Unrung Bell" game, ship, Steam, tabletop | No game, ship or product of that name in the results. Similar: Eight Bells, Bellsworn, The Bell Echoes, Bell Knight |
| "Unrung Bell" on Steam, BoardGameGeek, RPGGeek, DriveThruRPG, itch.io only | "Unrung Bells" is a spell's effect in *The Spell Brigade* patch notes. No title |
| "Unrung Bell" starship, spaceship, novel, album, video game | Nothing of that name |
| "The Unrung Bell" book, song, poem | A 2019 song by Paint Thinner, a poem by Scott DuRoff, "Prayer for the Unrung Bell" by Dick Westheimer, and a blog story |

So the phrase is in use for songs and poems, and as a spell effect in one game. No game, ship or tabletop title turned up. That is what was found, not a promise that nothing exists.

Looked at and dropped: Slow Carillon, Iron Carillon (several games called Carillon), Iron, Slow and Copper Vesper (several games called Vesper).

## Shared lines touched
None yet.

## Review log
None yet.

## Status
Paper design only. Next: review 1.
