# Vigil of the Hundredth Winter

The first capital ship: a ship of her own, not a larger copy of any other. About 260 metres from stem to engine bells, eight sections, and a hall of boats. The yard calls her Hundredth Winter. She is on the list of capital ships, which is there with `&big` in the address until she has passed her review. The code is in `src/ships/giant/`; the letter maps in `vigil.rs` are the floor plans.

## Job
The Keepers of the Ember send a ship to the place where the first crossing's ember was lit. Whole families go. It is seven to eight months out and as long back, so the ship is a town: homes, a kitchen, a children's room, a school room, a sick bay, workshops, and boats to land with. It is driven by an ember, so it also has to get rid of a great deal of heat, all the time.

## Her age
Every date on the ship follows from this.
- She has flown on her present ember for forty years and made thirty voyages with it, one every sixteen months. This is the thirty-first.
- The bow and the nave are older. They are a whole ship of a hundred years ago, whose own ember went out.
- Forty years ago the Keepers were given a new ember and built her up around the old ship: the waist, the stokers' deck and the engine house.
- Twenty-five years ago, on her twelfth voyage, more families wanted to go than she could hold, and the berths and the long table were added.
- Ten years ago, on her twenty-third voyage, she got the boat hall. Before that she had to hire boats at each port.

## Her name
When the old ship was launched, her people promised to keep a watch at the bow and one at the hearth every night until she came home for good. They count years by winters, wherever the ship is, and paint the count over the helm. The present name was given at the last repainting: this voyage was to be the hundredth winter. The promise was kept. The four who stayed to feed the ember were the last watch, and it ended when the yard signed for her.

## The other Keepers ship
Pilgrimage of the Last Ember (index 4) is a liner a fraction of her size, and the two know each other. When the Vigil's berths were built, many families moved over to her, which is one reason the Pilgrimage flew half empty at the end. The Pilgrimage called at Tarn Landing on day 151, while the Vigil lay there waiting. Her ember was failing too, so neither could help the other. She went on to the yard with what she had. Nothing from the one ship is aboard the other but a line on a board in the chart room.

## Weight
Under way there is weight on the decks, and at the yard there is none (see WORLD.md). So there are benches, bunks, stairs and pots that pour, and the player floats past all of them. Everything loose was strapped down when the drive was shut.

**Menu text.** Kind: Capital ship, pilgrim carrier. Past: "Someone stood watch at her bow for a hundred winters. Then most of her stokers signed off, and four could not feed her ember for long." Warning: "Air, fuel, power and an ember. You will not finish in one shift. Pick a section and start there."

## What it looks like and why
She was built in four goes, each in the way of its time. Read from the bow, at 200 metres:

| Section | Along the ship (z) | Shape, half width and height | Age and make | Why it is that shape |
|---|---|---|---|---|
| Bow watch | -126 to -90 | Narrow, 7.5 wide and 15 high, drawn to a tall stem. A stayed lattice mast 19 m high stands on it, a lookout cab stands out on a beam to each side, and the anchors hang in houses like cheeks | A hundred years. Small riveted plates, soot black under a bone roof, plate over plate | Someone always keeps watch ahead, and from the cabs one can look along the whole side. The first ship was only this and the chapel |
| Berths | -90 to -42 | Broad and flat topped, 11 wide, 19 high. Eleven small cabins stick out over the sides, no two rows alike. A wash house and four water tanks on the roof | Twenty-five years. Long straight plates, winter blue with a band of bone under the windows, black below | Homes want space and flat walls. A family that grew built one more bed out over the side |
| Long table | -42 to -24 | As the berths, with a row of tall windows, a terrace along them, a raised roof light and four grain hoppers below | Twenty-five years | Everyone eats together, by daylight when there is some. Carts are filled at the necks of the hoppers |
| Chapel | -24 to 0 | A tall round nave, 13.5 wide, 32 high, ten metres above every other roof. Stepped buttresses down its sides, glass along its ridge, and eight flues in two rows that lean out like a crown | A hundred years, and mended most. Soot black with copper gone green, many patches | Four hundred people can see the ember at once, from a gallery on every deck. The height also gives room to swing the ember up out of its hearth for service, and the flues carry its heat away, which needs length |
| Waist | 0 to 24 | Only 4 wide and 12 high. Open pipes, four long braces, and six great radiators standing out from it | Forty years. Bare steel | Distance and radiators keep the ember's heat from the boats' fuel |
| Boat hall | 24 to 66 | The widest part, 14.5 wide, 22 high, square. Eight ribs on the blind side, a mouth 30 m long in the starboard side with a hood over it, two jibs that reach out past it, two docking arms | Ten years, the newest. Grey, big plain plates in frames | Boats must go in and out whole |
| Stokers' deck | 66 to 96 | 12 wide, 20 high, with four vent stacks on the roof, heat shields on both sides, six slag hoppers hanging below and two slag boxes on the port side | Forty years. Brown iron, thick pipes and louvres | Metal is melted here. Four fuel tanks ride outside, away from the fire |
| Engine house | 96 to 114 | 8 wide, 16 high, with four engines close round it and one bell in the middle, to z 134 | Forty years | Short pipes, and the thrust close to the middle |

Where a wide section meets a narrow one there is a flat end wall. Those steps are what the eye reads. No two neighbours share plate size, paint and roof line.

The skin is made of plates one or two frames long, in uneven courses, and `web/src/hull.js` lays on it what people fixed there: ladders of body width, hand rails that run on from plate to plate, small lit windows, vents, lamps, pipes, drains, and plates over plates. Each section has its own mix, so the homes are full of windows and the stokers' deck of pipes. Dark streaks run aft from vents and drains. The same list, as a few flat pieces, stands for it from far off.

Ochre is kept for doors and for what moves. She shares no colour plan with the Pilgrimage, which is ivory over red with gold spires.

## Inside
The walls inside follow the age of the hull: riveted old iron in the bow watch and the chapel, painted boards over a dark rail in the berths and at the long table, bare steel with ribs in the waist and aft, big plain plates in the boat hall. Every room people lived in has a lamp of its own, and the Keepers left them on. The rooms that are dark hold no clue.

Decks are numbered from the top, 1 to 7, three metres apart. The main deck is 4. Five lanes: two outboard, two inboard, and the passage in the middle, 2.6 metres wide. Rooms are 6 metres long or a whole number of that. Doors are 1.1 by 2.1 metres.

| Section | Decks | Rooms, and what they are for |
|---|---|---|
| Bow watch | 3 to 5 | Helm, chart room with the voyage logs, anchor winches, chain lockers, a shaft up to the foot of the mast |
| Berths | 2 to 7 | Family cabins on decks 2 to 4 (each six metres of the ship is one family's: box beds, a press for clothes, a shelf of their own things, a planter or a seat under the window), trunks, stores and a wash room on deck 5, the children's room, the school room, the young people's berth, wash rooms, sick bay, water tanks |
| Long table | 2 to 6 | The table (two decks high, starboard side, one table with places for two hundred at a sitting), galley and bakery, wall of names, grain store below |
| Chapel | 1 to 6 | The nave, one room six decks high with the ember in its hearth at the foot. A gallery on every deck, benches round the hearth. Singers' loft forward |
| Waist | 3 to 5 | Spine passage with pipe trunks on both sides, upper gangway, lower pipe way |
| Boat hall | 1 to 6 | The hall, three decks high and as wide as the ship. Over it: boat workshop, net loft, travellers' trunks. Under it: door engines |
| Stokers' deck | 2 to 7 | The melting hall with three crucibles, mould shop, switch room, stokers' bunks and mess, pump room |
| Engine house | 2 to 6 | Governors, gauge boards, the way into the engine mounts |

### Boats and small craft
She carries five big boats, which can cross from ship to port, and fourteen small craft, which cannot. A hall this size is only worth its weight if it is full, so everything that lands four hundred people somewhere without a port is in it.

| What | How many and where | What it is for | Why it is still aboard |
|---|---|---|---|
| Boats one, three and five | On cradles across the hall | Ship to port, 20 people | Dry. On the slow run in there was fuel for two boats and no more, so it was all put into two and four, which had the newest engines |
| Boats two and four | Gone. Their cradles stand open with clear floor on all sides, a board on each, and the end of a fuel hose lies beside them | The same | They went in to port ahead of the ship (event 9) and stayed there |
| Launches, seven | Two racked, two under the racks, one on the work stand, one on the forward docking arm, one at the stage on the port side | Twelve people from orbit to a landing place and back. An hour of flight | An hour of flight is not enough to reach port. Tanks drained for the boats |
| One-person tugs, four | Racked and under the racks | Moving boats and cargo close to the ship | Too small to go anywhere, and dry |
| Stores lighters, three | One racked, one below, one on the after docking arm | Grain, water and tents for a landing | The landing never came. The stores are still tied down |

The launch on the stand, Slow Hare, was being repaired when the news came. Her motors are on blocks beside her, and her roof and one side went to mend others. Trolleys, hoses and the gantry stand where the hands left them. The yard takes each craft whole through the mouth, or cut up in the hall.

## Ways through
The first plan had five straight passages one above the other, joined by shafts that went through every deck. One could see for 118 metres, and every shaft led everywhere. Now no deck can be walked from end to end, and no passage can be seen for more than 27 metres.

Bow to the left, one letter for each 6 metres. `=` passage amidships, `p` and `s` a passage to port or starboard of something, `%` and `#` where they meet, `X` a deck where it is shut, `^` a shaft beside it.

```
frame     1   5       13  16  20  24     31   36
deck 2:     =^=%p%^=^==h        ==^%p%=^%s%^
deck 3:   ^==^==%s^  =^=    =======^s%==^%s^==
deck 4: ==^%s%=^%pp%=^=    =%s%
deck 5: ==^%pp^==^s%=^=    ====
deck 6:     ==^=X^s%=^=
deck 7:     ==^%p#^s%=^=       ===%p%==%s^
```

- **What it goes round.** Stores, a lift shaft amidships on decks 5 to 7, and in three places pipes that cross it low and then high: go over, then under.
- **Shut for good.** The main water trunk on deck 6 froze when the heat went off, burst and came down. Go round by the hatches through the water tanks, over by deck 5, under by deck 7, or cut it. On deck 3 the passage stops at a cold store between the berths and the galley; a hatch at the foot of the last cabin's wall leads through.
- **Shafts.** Three in the berths, and none joins more than four decks: the first decks 2 to 4, the second 4 to 7, the third 2 and 3 only, the lift 5 to 7. The one at the long table joins all six. One in the bow, two over the boat hall, two at the stokers' deck, one down into the engine hall.
- **Hatches.** Nine low hatches at the foot of a wall: helm and charts to the bow shaft, the children's room and the school to the cabin next door, between two cabins, sick bay to a cabin, and those above.
- **Two ways.** Every one of the fourteen places can be reached from every other by at least two ways that share no passage and no shaft. Before, five of them had one.
- **Outside.** Plates the yard took off on arrival: the side of the bow, one in the berths' roof, one in the grain store, one in the engine house. The boat hall mouth is always open.
- **No traps.** Every room has a door to a passage or a shaft, every passage has two ends, and any wall can be cut. A test walks the plan and checks it.
- **Signs.** At every shaft, and on a board wherever a passage stops and goes round: deck number, section name, and an arrow to the nearest way out. Painted by hand. From most places one of three lights shows the way: the ember, daylight from the hall mouth, or the bow lantern.

## The last voyage
**The plan was:** home to Tarn Landing, 140 days. Tarn to the first hearth, 75 days, with one crossing on the way, due about day 230. Three weeks there. Then back to Tarn with a second crossing, and home with a third. That is 451 days, and leaves about five weeks at home before the next voyage. Tarn Landing is the Keepers' port in "The late grain" (WORLD.md) and the last port before the first hearth.

**People.** 412 leave home. 38 sign off at Tarn. 374 go on: 273 grown and 101 children. Of 40 stokers, 29 are among the 38 who leave, so 11 are left. Four of those stay to the end.

**Grain.** Tarn to the first hearth, three weeks there and back to Tarn is 171 days. 270 bins feed 412 people for 200 days on full bowls, three a day, which leaves a month to spare. Tarn can sell 90. For 374 people that is 73 days on full bowls, 110 on two bowls, 220 on one. The first hearth has people and fields, but its harvest is months away and it has none to spare. So the bowls stay short all the way.

**Feed.** The ember eats metal: three bars at six in the morning and three at six at night, every day, moving or not. The ship leaves home with 1,500 bars, enough for 250 days. The first hearth keeps a store of them. Tarn has none to sell. The first 1,200 lie loose in the bunkers. The last 300 are in sealed crates.

Events in order. All are always true but the sixth, which has three versions.

1. The Vigil leaves home on her thirty-first voyage with this ember. The ember is forty years old. It has the three crossings in it that this voyage needs, and not many more.
2. **Day 140.** Tarn Landing. A Mandate garden ship should be there with 270 bins. It is not. Nobody knows why.
3. **Days 140 to 166.** They wait. The young find work ashore and 38 sign off. Each day of waiting costs six bars.
4. **Day 163.** A courier brings the news: the garden ship was turned back at a border that had shut eleven days before it got there. **Day 166.** 504 bars are left, 84 days' worth, and the first hearth is 75 days off. They go now or not at all, so they go with 90 bins.
5. Two bowls a day. From **day 200**, one. The children's bowls are kept full.
6. What goes wrong (below), before the crossing that was due about day 230. No crossing has been spent yet in any version, but the harm to the ember costs it two of its three.
7. **The vote**, at the long table, everyone aboard. With one crossing left they can go on to the first hearth and stay there for good, or use it to reach the port where the breaker's yard is and end the voyage. They cannot go back to Tarn: it has no feed, no grain and no yard to take the ship. They turn back for the yard port.
8. **The crossing.** It is the ember's last.
9. **The slow run in to port**, nine days, with the port in reach of the boats. Now boats two and four go ahead.
10. The ship comes in. Everyone goes ashore but four stokers, who move their bunks beside the ember and feed it until the yard signs for it. Then they go too.

Nobody dies. The player comes aboard after event 10.

### What goes wrong: three versions
The seed picks one whole version for a wreck. Everything in a version belongs together. The vote is held three days after.

**A. The spill. Day 201.** The stokers are casting scrap brass into feed bars. Tilting a crucible to pour takes four people. With 11 stokers left there are two on the watch. It tips too far. Brass runs across the floor of the melting hall and under the doors of the passage to the engine hall, on deck 6, where it sets. On its way it breaks the ember's cooling line beside the melting hall, and the ember runs too hot for a day before the line is patched. Fourteen people are burned. On the run in, the two boats make four trips each, with the hurt and the children.
- Aboard: a crucible tipped off its stand, the deck 6 passage between the melting hall and the engine hall with brass on its floor and both doors set fast in it, a patched cooling line beside the melting hall, cradles two and four empty.

**B. The bad bins. Day 206.** To make the good grain last they open six bins left over from the voyage before. Sixty-one people fall ill, 57 of them grown, nine of them stokers. Nobody knows what it is, so the deck 5 passage in the berths is closed off with the sick behind it. Two stokers cannot keep the ember fed, and it burns too low until day 215. Then the cook finds it was the grain, and it was never catching. The sick stay where they are, because their beds are there, and do not vote. The vote is on day 218.
- Aboard: a barrier across the deck 5 passage in the berths, sick bay beds standing in the wash room behind it, six open bins marked as bad in the grain store, cradles two and four empty.

**C. The light bars. Day 214.** The good bars run out on day 200 and the sealed crates are opened. All 300 bars in them are hollow and filled with slag by the caster who sold them. They burn away in half the time. The hearth takes three bars at a time, so for two weeks the ember starves before anyone sees why, and by day 214 it is badly low. The 216 bars left must now be fed twice as often and last 18 days, to day 232. The first hearth is not before day 241. The stokers melt what can be spared: the brass caps off the flues, lamp racks, the organ's pipes. It is not enough. At the vote people also decide what will not be melted. The boats go ahead to ask for bars.
- Aboard: flues without their caps, empty lamp racks, an organ without pipes, a split bar full of slag on the bench in the mould shop, the deck 5 passage in the waist stacked with what the vote saved, cradles two and four empty.

### Clues
Passed by the story reader after the second reading. Names are first names, made up. Lettering is painted by hand and painted again each voyage. This voyage nobody finished the job: from the long table aft, half of each sign is fresh and half is faded.

True in every version:

One thing to remember in each room: the star globe in the bow watch, the model of the first ship, the paper planets over the children's beds, the drawings, the hand prints, the great soup pot, the grain scale with one day's bread on it, the four bowls at the end of the long table, the ember, and forty coat hooks with eleven coats at the stokers' bunks.

| Room | What is there | Words |
|---|---|---|
| Helm | Slate | "One crossing left" struck out. Under it: "Last one done. Nine days to the yard port." |
| Chart room | Course board | "Day 140 Tarn. Day 166 left. No garden ship." |
| Helm | The count, painted over at each new year | "Winter 100. Watch kept." |
| Chart room | A second board | "Day 151. Pilgrimage is in. Her ember is failing too." |
| Chart room | The courier's note, pinned | "Garden ship turned back. Border shut." |
| Grain store | Most bins never filled, a tally board | "90 bins of 270" |
| Young people's berth | Stripped bunks, folded blankets, 38 hand prints in paint on the wall | "38 off at Tarn. Keep their blankets dry." |
| Stokers' bunks | Stripped bunks, folded blankets | "29 of the 38 were ours." |
| Children's room | The one shelf still full of bowls | "Kids get full bowls. Don't ask." |
| School room | Small desks with slates, a wall of drawings, a chart of the voyage with a pin for each day. The pins stop at the vote | |
| Galley | Ration board, the first line struck out | "Two bowls" and "One bowl" |
| Long table, the after end | Places for hundreds, and four bowls left out at one end | |
| Long table | The vote, on a board | A and C: "Turn back 212. Go on and stay 61." B: "Turn back 171. Go on and stay 45." |
| Wall of names | Thirty-one plates, each with the voyage and the families aboard. The last one is fresh | "Voyage 31. Turned back. All ashore but four." |
| Singers' loft | Board | "Short service. Sit if you need to." |
| Chapel | A case strapped to the wall, thirty jars and one empty place | "Ash from the first hearth. One jar each voyage." |
| Chapel, by the hearth | Feed bars in a rack, each stamped, and a feed board | "Feed 6 and 6. Joss, Adel, Wren, Tomas." |
| Chapel, by the hearth | Four bunks, and a bench from the long table with a kettle and four cups: they slept by the ember, to be near it | |
| Trunk room | A tag with no trunk | "Berth 40. Ines. Trunk left at Tarn." |
| Boat hall | On cradles one, three and five | "One. Patience.", "Three. Thrift." and "Five. Warm Hands." |
| Boat hall | Forward wall | "All the fuel is in Two and Four. The rest are dry." |

One version each:

| Room | A. The spill | B. The bad bins | C. The light bars |
|---|---|---|---|
| Stokers' mess, watch board | "Only two on tilt again. Need four." | "Nine sick. Two of us. Can't keep up." | "Bars are light. Weigh them all." |
| Closed passage, a board at each end | "Brass set hard. Go up a deck." | "Closed. Leave food at the door." | "Not melting these. Come and get yours." |
| Grain store | | "It was the grain. Bins 4 to 9. Don't use." | |
| Cradles two and four | "14 hurt and the kids. Gone in." | "Took the worst 20 in to port." | "Gone in to ask for bars." |

The two rations, the vote and the empty berths are on the main way. The rest is for people who look.

## Hazards by place
| Place | Hazard | How to deal with it |
|---|---|---|
| Chapel | The ember. It heats once it is let go | Shut the feed and run the coolant pump, both behind the hearth. Cut the three latches last. The Vault bay is across the ship |
| Stokers' deck, deck 4 port | Battery bank, breaker, three engine coils that hold charge | Open the breaker, wait, then cut |
| Stokers' deck, outside | Four fuel tanks, their lines, purge port under the hull | Shut four valves, purge, cut the collars |
| Berths forward | Two passages that still hold air | Vent them, or cut from the outside and stand clear |
| Waist | Four braces under load | Cut the pair on one side evenly. They spring outwards |
| Boat hall | Boats are hard to stop once they move, and are held by clamps; each has its own fuel and wiring | Shut the boat's valve, free the clamp, tow it out whole or strip it in the hall |
| Melting hall | Crucibles on tilting stands. Nothing weighs anything here, but they are very hard to stop once they move | Free the clamp with the way clear |

## Taking it apart
A shift is meant to last 20 to 40 minutes and stands beside one section. The bays move with it. There are three honest ways to work: strip the rooms by hand, cut the hull ring by ring and send whole pieces, or go for the valuable places (chapel, boat hall, engines) and hand the rest over. A ring of hull is made to pass the bay mouths. Leaving costs nothing and the wreck is kept as it was left. The score is set when 95% is gone or when it is handed over.

## Sizes to keep to
Up to 5,000 parts. On Low: 1.2 million triangles, 1,200 draws. On Medium: 1.8 million triangles.

## Finding the way

- Every shaft has a sign on the wall of the passage beside it: the deck in a large figure, the section, the frame (one frame is 6 m, counted from the bow), and arrows to the chapel, the long table, the boat hall and the way out. Where the way is not along the passage, the sign says so: up the shaft, down the shaft, through here, behind you.
- Every place where a shaft meets a passage has a brighter lamp, and lamps further along the passage in view come first, so a long passage is lit to its end.
- The scan view shows the ship as a bar of eight sections, bow to the left, with the one the player is in lit and named, and the deck and frame.
- The helm has the wheel, gauge desks to port, voice pipes to starboard and light in the forepeak ahead.
- Boards and notes are written in a hand drawn for this game (`web/src/hand.js`), so no font is needed for them. Brass plates are engraved in type.

## In the list of ships

Capital ships have a list of their own beside the other one: two words over the list, "Ships" and "Capital ships", say which is shown. She has her own number (the next after the last ordinary ship), her own score, best salvage and work orders, kept under `lw-capital`, and the record of her wreck under `lw-wreck0`. Nothing she does is written into what is kept of the ordinary ships, and old saves load as they did. She opens with 700 points on the last ship of the ordinary list. Until she has passed her review the switch is only there with `?big`, and then she is open at once.

Work orders: the ember, the five engine bells, and nothing lost with three quarters salvaged.
