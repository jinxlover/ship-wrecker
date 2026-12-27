# Penny Cork

Lifeboat carrier, small. Ship index 5, after Winter Assembly. File: `src/ships/cork.rs`. Branch: `claude/great-hopper-lhp7ha`.

## Job and shape
Ports and old liners must have lifeboats beside them. When their own are away for service, a carrier parks alongside and stands in. It holds still, takes people in through the trunk on its roof and throws its boats clear on springs, so they need no power.

- Short, fat eight-sided hull with upright sides, 11 m long. Its middle is one room, the **boarding hall**. A blunt **cab** sits in front, behind a bulkhead with a door.
- Round-nosed **rescue boats** stick straight out of the sides, tails plugged into the hall. With them the ship is about 10 m wide. From above it is a cross. One of the four places is empty, on the left front, so the menu view (from the right and behind) shows two boats.
- A square **boarding trunk**, 1.5 m tall, stands on the roof with a bolted lid.
- Two engines, one above the other, because the sides are full of boats. They do not match. The big one (0.8 m) sits 0.32 m below the middle line and the small one (0.45 m) 1 m above it. Push goes with the area of the nozzle, so the pair balances to within a centimetre.

## Rooms
- **Boarding hall**, 5.2 m long. Fold-down benches between the hatchways, a grab post from floor to roof, grab rails overhead, a stretcher rack and a ration locker against the aft bulkhead, a flare crate and a medical crate. Lined to shoulder height, bare primer above.
- **Cab**, 2.8 m long. One flat window, helm, one seat, a radio set and a locker. The door is on the hall side, off centre, and slides across the bulkhead.

## Corporation: Corrow Safety Supply
Builds safety gear down to a price. It shows only in what the player can see and cut:
- One vent valve for two rooms.
- One spring for each boat, on one side of it. The cradle rail keeps the boat straight.
- A tug engine and a smaller engine from another maker, on one mount. One boat is an older kind in other paint.
- The place where a fourth boat stood is closed with a blank plate. Its spring was never let down.
- Thin plate with patches. The hall lining stops at shoulder height, with bare primer above.
- Labels in place of guards. Each one is flat and true: VENT HALL FIRST, NO VALVE IN CAB, CAB VENTS THROUGH HALL, BLEED 20 S AT ONE WELD, SPRING IS COCKED, SPRING FOOT IS A SEAL, STAND CLEAR OF BOATS, BOAT 1, BOAT 2, BOAT 3, PLACE 4 CLOSED, 12 PERSONS, LID BOLTED, PLATE 3 MM, NO STEP, CORROW SAFETY SUPPLY. The yellow and black band stays on loaded steel only, as on every other ship.

## Launch gear
Each spring stands in a port through the wall. Its **foot** is inside, hooked to a **spring post** that stands on the keel. Its **head** is pinned to an arm on the boat. The foot hook is what holds it cocked: trip the foot and the spring throws whatever is on its head. That is how the ship launches a boat.

The foot hook sits 0.2 m or more inside every outer face, so no shot from outside the room reaches it. A post carries one spring and nothing else, and it stands on the keel, so nothing else on the ship can come away with a spring and take the load off it.

A boat is one piece: shell, flange, arm. It has two hatch collars and one cradle latch, all outside, plus the spring. Boat and spring both belong to the Workshop, so the two go home as one.

| Place | What is there | Spring foot is in |
|---|---|---|
| 1, right front | Boat | Cab |
| 2, right rear | Boat | Hall |
| 3, left rear | Older boat with a second latch | Hall |
| 4, left front | Blank plate, empty cradle, cocked spring held by a strap | Cab |

## Hazards and how they meet
**Air** is in the hall and the cab. **Loaded steel** is the four springs.
1. The feet can only be seen from inside. So the springs decide which rooms you must empty and enter, and the air decides when.
2. A foot is a pressure seal. Let a spring go while its room is full and the push of the spring and the air come together, and the room bursts.
3. The blue valve empties the hall only. The two front springs stand in the cab, which has no valve. The cab empties through the hall door once you are in, or in about 20 seconds through one cut weld if you thought of it early. The cab roof says so.
4. A way in is a hole in the hall: a boat's hatchway, or the blank plate.
5. Opening the cab door sends its air past you and out of the hole you made. It shoves you and drags loose pieces. It does not hurt by itself.

## Order of work
1. Blue valve on the roof. While it vents, cut one cab weld and let the cab bleed (quick players).
2. Cut the collars and latch of a boat from outside, but leave its spring. It cannot move yet.
3. Tether the boat to the Workshop. Take the blank plate off and go in.
4. Trip the spring foot from behind. The boat is thrown clear and the tether takes it home, spring and all.
5. Cab: open the door, or walk in if it has bled. Trip the front two.
6. Strip the trunk, hall, cab and engines. Keel last.

The slow way: cut the head pin outside, take the boat off by hand, then deal with a cocked spring on its own. The wrong way: trip the foot first, then cut the last collar from in front of the boat. It jumps at you.

Nothing can lock: every sealed room can be bled through a weld, and every seam shows from somewhere a person can be.

## Pay
Worth 6,500 for a short shift, the best rate of any ship. It is small and quick, and opens last. Jobs: three boats; the four launch springs; lose nothing.

## Name search
Searched the web on 2026-12-27 (general search, plus Steam, itch.io, BoardGameGeek and DriveThruRPG for the ship name). No result used the name for a ship, game or company. That is not proof that nobody uses it.

| Name | Searches | Found |
|---|---|---|
| Penny Cork | "Penny Cork"/"Pennycork" with game, ship, boat, Steam; with spaceship, tabletop, board game, novel; and on the four stores | Nothing by that name. Near: Penny's Big Breakaway, Corks (card game), Commander Cork |
| Corrow Safety Supply | "Corrow" with safety, supply, lifeboats; with video game, tabletop, megacorp | Nothing by that name |
| Not used | Spare Mercy, Varnum Safety, Tarn & Oddy, Ostrel | Varnum, Tarn, Oddy and Optrel are close to real firms |

## Shared lines touched
(filled in as built)

## Review log
### Review 2 (paper: engineering, silhouette, rooms, order of work)
Fixed:
- The foot hooks could be shot through the bulkheads and walls. They now sit on posts well inside the room, and a test will shoot at each from outside.
- Cutting a bulkhead free took the load off its springs without a word. Each spring now has its own post on the keel.
- A boat of several parts would not launch, because groups over four parts lose the load. A boat is now one piece, all Workshop.
- The shared test helpers and the scripted player knew only valves. They will learn the real procedure for a room without one: cut one weld and wait. No assert is loosened.
- Ports sat on the hull welds and the flange was taller than the wall. The side walls are now built by hand with their own welds, and the upright side is 1.86 m tall.
- The menu showed the empty side. The empty place is now left front. The trunk is taller.
- The rooms had no contents. Listed now. The door is on the hall side and has room to slide.
- "The push balances" was false. Heights changed so that it is true.
- The front springs pushed 1.95 m off their boat's line. The cab bulkhead moved aft, so it is 1.6 m.
- The danger zone lay behind the boat's nose. It is measured from the head of the spring now, so it reaches past the boat.
- Hatchways are 1.6 m long, so there is room to get in.

Rejected: nothing.

### Review 1 (paper: idea, job, corporation, hazards)
Fixed:
- Springs launched nothing. Now the foot hook holds the boat back, and tripping it throws the boat.
- "Behind it is full of air" was never a real choice. Claim removed. The feet are now hidden from outside, so the player has to go in.
- One press of the valve ended the air hazard. Two of the four springs now stand in the room without a valve.
- "Its air can only leave through the hall" was false. A cut weld bleeds any room. Now described as the quick player's way.
- Springs could be cut from far away without entering. Feet are inside.
- Bigger groups than four parts lose their spring without a word. Feet are hooked on bulkheads, not on wall plates, and a test will cut everything round a spring first.
- Fake shortcuts removed. The trunk has a bolted lid, not a door.
- Four copies of one station. Now three boats of two kinds and one closed place with a cocked spring.
- Labels written out. Punchlines removed. Hazard band kept for loaded steel only.
- "Wider than long" was wrong.

Rejected:
- Rename the ship. "Penny Cork" is a small cheap thing that floats, in the same style as Mudlark and Tin Orchard.
- Cutting from 8 m away avoids harm. True on every ship and it is what real crews do. Changing it is a rule change for five other ships.
- Make the rush of air from the cab cause damage. That would be a new rule.
