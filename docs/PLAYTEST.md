# Play notes, and what was done about them

Newest last. Each entry: what was found, what changed, whether it was kept.

## The owner's notes, 27 December

### 1. The cutter should close on the seam
Before: a fixed bar that had to be turned by hand and cut whatever clamps lay across it. Now the blade swings, moves and narrows onto the seam under the crosshair, and the shot burns only that seam. A seam longer than the blade takes several shots along its length. **Kept.**

Consequence: at Quick Linnet's side latches the blade no longer catches the fuel collar beside them, so that ship's "turn the blade" puzzle was gone. It has a new one: its stays pull in pairs, so freeing one starts a ten second count on the other. Eight scripted shifts: seven had no trouble with it, one let a stay tear and lost 26 points for it. Par is unchanged at 5:30.

### 2 and 3. Seamless welds, and clamps only between huge sections
Every joint used to be drawn as a clamp or bracket. Now nearly all are welds that lie on the real line of contact.

| Ship | Joints drawn as clamps or brackets before | Clamps now | Welds now |
|---|---|---|---|
| Mudlark | 90 | 2 | 88 |
| Paper Heron | 144 | 2 | 141 |
| Tin Orchard | 211 | 3 | 208 |
| Quiet Thunder | 189 | 2 | 187 |
| Winter Assembly | 326 | 8 | 312 |
| Quick Linnet | 61 | 0 | 56 |
| Slow Burdock | 137 | 1 | 133 |
| Borrowed Shade | 301 | 0 | 286 |

Pipe collars, cable plugs and spring latches stay, because the hazard needs them to be seen. Count them again with `cargo run --release --example seams`.

Before and after: [Mudlark](shots/play/mudlark-before.jpg), [now](shots/play/mudlark-after.jpg). [Paper Heron](shots/play/heron-before.jpg), [now](shots/play/heron-after.jpg). [The blade on a weld](shots/play/blade.jpg), [and after the shot](shots/play/blade-shot.jpg).

### 4. Bad cutting costs money
A clean job loses nothing. One cut across a big plate costs 2% of it, and a plate cut into scraps loses a quarter to a half. The crosshair shows what a part has lost and the pay slip says how much went to bad cuts. **Kept.**

### 5. Huge bays that pull things in
Before: three boxes with a 7 m opening, and pieces had to be flown or tethered inside. Now each bay is a riveted ring 25 m across with a 19 m opening. A field fills the mouth, pulls loose pieces in and throws the player back out. **Kept.**

- **Look.** Press: red, a square, four hydraulic jaws. Workshop: teal, a circle, two arms and parts racks. Vault: amber, a diamond in a diamond, twelve blades that close behind each piece. Dust and scraps stream in. A piece going in sends a ripple across the field, and a piece over 200 kg adds sparks, a flash and a shake. The code is `web/src/portal.js` and `web/src/bays.js`.
- **Rules.** Each material pays only in its own bay. A whole ship sent to one bay pays half at most and scores under 500. Flying in hurts the suit badly and costs 15 safety. The warning is a line on screen, three falling notes and a rising hum.
- **Fixed on the way.** The first field was flat and too bright, and the flash hid it. The swirl jumped when a bay started feeding. A square and a diamond are the same mark to a player who has rolled over, so the Vault has a second diamond inside. The new sounds were almost all below 120 Hz, which small speakers cannot play, so more was put above that.

Before and after, same camera: Mudlark [press](shots/play/bays-before-mudlark-press.jpg), [now](shots/play/bays-after-mudlark-press.jpg); [vault](shots/play/bays-before-mudlark-vault.jpg), [now](shots/play/bays-after-mudlark-vault.jpg); [yard](shots/play/bays-before-mudlark-yard.jpg), [now](shots/play/bays-after-mudlark-yard.jpg). Winter Assembly [workshop](shots/play/bays-before-winter-shop.jpg), [now](shots/play/bays-after-winter-shop.jpg); [yard](shots/play/bays-before-winter-yard.jpg), [now](shots/play/bays-after-winter-yard.jpg). Borrowed Shade [press](shots/play/bays-before-shade-press.jpg), [now](shots/play/bays-after-shade-press.jpg); [vault](shots/play/bays-before-shade-vault.jpg), [now](shots/play/bays-after-shade-vault.jpg).
Pieces going in: [Press](shots/play/bays-after-mudlark-feed-press.jpg), [Workshop](shots/play/bays-after-winter-feed-shop.jpg), [Vault](shots/play/bays-after-mudlark-feed-vault.jpg). [The warning](shots/play/bays-after-mudlark-warn.jpg). [The menu](shots/play/bays-after-winter-menu.jpg).

**Colour blindness.** [Simulated picture](shots/play/bays-colour-blind.jpg): rows are full colour, then no red, green or blue cones. The numbers are the colour difference between two mouths (CIE76; about 2 is just visible).

| | Press and Workshop | Press and Vault | Workshop and Vault |
|---|---|---|---|
| Full colour | 72 | 27 | 62 |
| No red cones | 42 | 22 | 51 |
| No green cones | 50 | 13 | 55 |
| No blue cones | 82 | 24 | 60 |

Without green cones, Press and Vault are both olive. The marks, the names and the machinery tell them apart. No colour-blind player has tried it.

**Reduced flashing.** The setting slows the swirl to 45%, cuts the flash and ripple to about a quarter and the shock to 30%. With Mudlark's engine going in, the largest change in brightness between two frames falls from 0.8% to 0.2% of full, and the part of the picture that changes by over 10% falls from 2.2% to 0.7%.

**Cost.** Winter Assembly, 640 by 360, drawn by software on a busy machine. The times only compare views with each other: **frame rate on a real graphics card is untested.** Times were taken just before the last small cut in triangles.

| View | Low, triangles | Low, time | Medium, triangles | Medium, time |
|---|---|---|---|---|
| Press fills the view | 0.44M | 949 ms | 0.54M | 1,374 ms |
| Vault fills the view | 0.45M | 952 ms | 0.54M | 1,404 ms |
| The yard | 0.87M | 969 ms | 1.01M | 1,622 ms |
| The ship, close | 1.20M | 1,596 ms | 1.54M | 2,741 ms |

On Mudlark, a mouth that fills the view takes 8% longer than the ship does on Low. The close view of Winter Assembly is just inside the Low budget of 1.2M (1,197,813), and 1.10M of that is not the bays.

**Sound.** Measured only; nobody has listened to it.

| Sound | Length | Loudness in the mix | Peak | Energy below 120 Hz |
|---|---|---|---|---|
| Pull of a field, loop | 12 s | -20 LUFS | -1.6 dBTP | 81% |
| Heavy piece, 4 takes | 4.6 s | -13 LUFS | -1.4 dBTP | 62 to 69% |
| Player thrown out, 3 takes | 2.2 s | -13 LUFS | -1.3 dBTP | 65 to 70% |
| Pull warning, 2 takes | 0.7 s | -20 LUFS | -1.9 dBTP | 0% |

`tools/audio-check.py` passes: the mixed scene is -18.5 LUFS with a true peak of -2.6 dBTP.

**Every part through its bay.** On Mudlark, Winter Assembly and Borrowed Shade every part was cut loose and thrown at its own bay in the real page. None was left over. Winter Assembly lost 5 of its 231 parts to blown tanks, because everything was cut at once.

## First-time player

A fresh save, the normal page, real keys and mouse, acting only on what the screen shows. The player here is a script steered from pictures, so it shows what the screen says and how the game answers. It cannot show whether anyone enjoys it. Drawing was slow (software), so times are in game seconds.

### Round 1. Pulled in from behind, with no word until it was too late. **Kept.**
- **Seen.** The third thing tried was S, then Shift: 0.6 s backwards. That stops in the Vault's pull, and the Vault is behind the player. With no key held the player drifted for 5 s in silence. The warning came between second 7 and 9, the mouth took them by second 11: suit at 40%, 15 safety gone, and nothing seen coming. "Fly away from it" does not help with a bay that is not in view.
- **Against it.** The script sat still, and a person might have moved on. But someone reading the tip at the top of the screen does sit still.
- **Changed.** The warning now also counts being drawn in, not only flying in, and it says where the bay is and which key leads away: "The Vault on your left is pulling you in. Hold D". The pull itself is the same.
- **After.** Same keys: warned at 4.7 s. One key for under a second, and the suit stayed at 100%. Work at the ship still sets off no warning (`tests/bays.rs`). [Picture](shots/play/first-warning.jpg).

### Round 2. The sixth tip taught the wrong thing. **Kept.**
- **Seen.** After the first piece was paid for, the tip said "Shoot the middle of a big plate to split it. Cutting metal burns a little of its worth", and stayed until the player did it. The player followed it: four shots into the wheelhouse back, 7 seconds, 4 marks burned, and the plate was still held by its seam. Someone who cut well kept that tip on screen for the whole shift (it was still there at 72% salvaged). The next tip, about sorting parts by bay, never came.
- **Against it.** Splitting a plate is a real tool. But no part of Mudlark needs it, and the key list in the pause card explains it.
- **Changed.** "Keep to the green lines. Cutting plain metal burns its worth", for 12 s, then the sorting tip for 12 s, then no more tips. The clock for this is the shift clock, so pausing does not use it up.
- **After.** Same opening, no wasted shot. The last tip is gone 24 s after the first pay.

### Round 3. Which bay does this piece want? **Kept.**
- **Seen.** The dot beside a part's name says which bay it needs. But the name goes as soon as the player looks away to find the bay. From then on the screen showed all three bays the same way, and "F to tether here" at any of them, right or wrong. A wrong bay costs the whole piece and 10 safety. The marks also hid each other: "Press" sat under the clock, and later under the tip.
- **Against it.** Three bays with three colours can be learned. But the red rope locker belongs in the Vault, and nothing on screen says so once it is hooked.
- **Changed.** With a piece held or hooked, only its own bay is marked. The corner line names it ("Aim at the Workshop, press F") and the wrong mouth says "Wrong bay for this piece". Tethering there still works. Marks keep clear of the clock and the tip. V still shows all three.
- **After.** The winch was hooked and the Press was in view: one mark, pointing at the Workshop, and the Press said no. Less on screen than before. [Picture](shots/play/first-bay.jpg).

### Round 4. The cutter would not close on a green line that was in plain view. **Kept.**
- **Seen.** Mudlark's winch says "1 seam left", and the seam glows in the gap under the drum. With the crosshair exactly on that line the cutter stayed open and white. Four tries, no cut. Two shots there burned 4 marks off the winch and left the seam whole.
- **Against it.** The first tries were 20 pixels off, which is the script's hand. The last was on the line. The cause is in the game: the winch is a solid cylinder to the aim, but it is drawn as a drum on feet with a gap under it.
- **Changed.** Aimed through that gap, the cutter closes on the winch's own seam. From above, with the drum in the way, it still does not. New test in `tests/cutting.rs`; it fails without the change.
- **After.** Same spot, same two clicks: the winch is free and nothing is burned. [Before and after](shots/play/first-winch.jpg).

### Round 5. When am I done? **Kept.**
- **Seen.** A shift ends by itself only when every part is gone. Otherwise the player has to know that Esc has an "End shift" button, and that the score is already enough. At 72% salvaged, with 699 points against the 500 needed, nothing on screen said either. The speed score was running down.
- **Against it.** Most people press Esc sooner or later. But they would not know they can stop with a good score, and the last few parts of a ship are the slowest.
- **Changed.** The first time a score is enough for the next ship, one line shows for 14 s: "That is enough to unlock CCV Market Leader. Carry on, or press Esc to end the shift." It never shows once that ship is open. No new thing on screen: it uses the tip's place.
- **After.** It showed at 727 points. Getting there was skipped with a test call, so nobody has yet played a whole shift up to this line.

### Round 6. "Stay 1 is about to tear loose. Cut it. 9." Which one? **Kept.**
- **Seen.** On CCV Market Leader the player freed one stay and the countdown began. Nothing in the picture showed which of the five others was Stay 1. After three seconds the player was still looking. "Stay" also reads as an order to someone who does not know the word.
- **Against it.** The V view tells what a stay is, and the creak comes from the right place. Neither helps inside ten seconds.
- **Changed.** A red "Cut 9" points at the seam to cut, and counts down there instead of in the warning. The warning now reads "A wire stay is about to tear loose. Cut it".
- **After.** Seen, aimed and cut in one shot, with 8 s left and no mishap. [Before and after](shots/play/first-stay.jpg).

### Round 7. The cutter said "do not" while the words said "clear". **Kept.**
- **Seen.** At the end of a loaded stay the cutter closed in red, as it does on a live power line, with "Under load. You are clear of it" in amber below. The player stopped to look twice before shooting.
- **Against it.** Red could mean "take care". But everywhere else it means a shot will hurt you or cost you.
- **Changed.** Red now only when the player stands in the way. Out of its path, the cutter and the line are green, as on any other seam.
- **After.** Same seam, same place: green, one shot, nothing hit.

### Round 8. The small print. **Kept.**
- **Seen.** The next ship in the list said "500 to open", with "Upgrades 1,137" across the screen. That reads as a price the player can already pay. At "very small" on a 1280 by 720 window, that line and the par time were 7 pixels high.
- **Against it.** The pay slip had just said "Score 500 here to unlock". But the list is where the player looks later, and "very small" is the player's own choice, so only the smallest words needed a floor.
- **Changed.** "Score 500 to open". At "very small" the par time, that line and the bay names are now about 10 pixels at 720p. The other sizes did not change.
- **After.** Both can be read at the smallest size, and the list still fits.

### Seen and left alone
- The wheelhouse roof says "3 seams left" and none show from above, because the roof hangs over them. Flying lower shows them. That is the puzzle.
- Short taps carry the player far, and Shift takes about a second to stop them. The script overshot often, but its key presses are coarser than a finger's. A person must judge this.
- The yard's advice for a ship shows for about 4 s at the start of the shift. It is also on the menu, and the cutter warns again at each seam.
- CCV Priority Dispatch was only looked at for its first ten seconds or so. Nothing there needed a change.
- Nobody has played a whole ship this way. The end of the Mudlark shift was reached by skipping time.

## Whole shifts and pace

Is a whole shift good from the first cut to the last piece, and where does it drag? Four ships were played from start to end, in opening order: Mudlark, Paper Heron, Slow Burdock and Tin Orchard.

**How.** A scripted player works a shift out in the game's own code, at a person's speed: it turns no faster than 200 degrees a second and waits a quarter of a second at each new target. Its key presses and mouse moves are then played on the real page, one game step at a time, and its place and percent are checked every half second. One shift was replayed this way before the changes, five on the way and four at the end, about 8,000 to 23,000 key and mouse events each. All stayed on course to the pay slip with no page error. The comparisons below are the same shifts in the game's own code, with the same player and the same seeds before and after. It cannot say whether anyone enjoys a shift.

### Where the time goes
Average of 11 shifts per ship, after the changes. The kit is the one a player would have by then.

| Ship | Shift | Flying | Aiming | Cutting | Sending pieces | Waiting | Missed tries | Score |
|---|---|---|---|---|---|---|---|---|
| Mudlark | 188 s | 34% | 24% | 13% | 19% | 3% | 6% | 995 |
| Paper Heron | 379 s | 38% | 21% | 6% | 21% | 2% | 11% | 993 |
| Slow Burdock | 320 s | 31% | 31% | 2% | 32% | 3% | 1% | 996 |
| Tin Orchard | 457 s | 38% | 26% | 4% | 20% | 3% | 11% | 994 |

Seconds for each ten percent of the ship's worth:

| Ship | 10 | 20 | 30 | 40 | 50 | 60 | 70 | 80 | 90 | end | Longest wait between two cuts or deliveries |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Mudlark | 31 | 16 | 22 | 18 | 25 | 21 | 19 | 12 | 13 | 12 | 13 s |
| Paper Heron | 98 | 49 | 37 | 46 | 31 | 27 | 22 | 26 | 26 | 14 | 27 s |
| Slow Burdock | 66 | 26 | 41 | 34 | 28 | 22 | 30 | 34 | 22 | 17 | 25 s |
| Tin Orchard | 99 | 51 | 48 | 39 | 40 | 36 | 43 | 39 | 31 | 29 | 30 s |

A shift now starts slowly, while the ship is made safe, and speeds up to the end. Pieces worth 2% of the ship or more are 10 to 14 of 56 to 100 deliveries, and bring in 35 to 50% of the pay.

### Round 1. Sending a piece took longer than cutting it free. **Kept.**
- **Seen.** After each cut the player pressed F on the piece, turned to find its bay, often flew round the ship to see it, and pressed F again: 50 to 120 times a shift. It took 34 to 53% of the time. Cutting took 1 to 9%.
- **Against it.** Knowing which bay a piece needs is part of the job. So a piece that holds parts for two bays is still refused.
- **Changed.** F twice on a loose piece sends it to its own bay. Aiming at a bay works as before. A mixed piece says "Parts for two bays. Cut it apart, or aim at a bay". [Picture](shots/play/pace-twice.jpg).
- **After** (three shifts a ship). Mudlark 256 to 206 s, Paper Heron 848 to 382, Slow Burdock 415 to 344, Tin Orchard 608 to 475. One of the three Heron shifts before the change was 1,637 s, because the script lost its way, so that ship gained less than it looks.

### Round 2. A careless shot could stop the game. **Kept.**
- **Seen.** A second player who shoots into bare plates between seams froze the game: a seam cut in the middle of a short stretch, and a sum that rounded the wrong way.
- **Changed.** The sum. The new test in `tests/cutting.rs` fails without it.

### Round 3. Chasing the last scraps. **Kept.**
- **Seen.** At the end, a few loose pieces drift far off, and the last tenth was flying from one to the next.
- **Against it.** Clearing the yard is the job. But by then no cut is left to think about.
- **Changed.** Once nothing is fixed to the yard and a twelfth of the parts or fewer are left, the bays reel in the loose ones. A piece for two bays still has to be cut, and it comes to rest instead of tumbling away.
- **After** (11 shifts a ship). Mudlark 193 to 188 s, Heron 387 to 379, Burdock 326 to 320, Orchard 506 to 481. Two Orchard shifts used to end with scraps left behind; now none do.

### Round 4. A big section was treated as stuck. **Kept.**
- **Seen.** A player who cuts only between bays frees whole sections, which is the smart way to work. On Paper Heron such a section of 62 parts was still out after four minutes, with "A tether is snagged". A tether called a piece snagged if it was slow for 1.3 s, and a heavy piece is slow for longer than that just getting going. So it was dragged sideways again and again.
- **Against it.** Heavy should feel heavy, and it still does.
- **Changed.** The wait before "snagged" now grows with the weight. New test in `tests/deliver.rs`.
- **After.** That section goes home in 32 s, Mudlark's largest in 19 s instead of 157. Two whole shifts worked this way on Heron: one had stalled at 47% and one took 976 s; now 515 and 422 s. Players who cut everything apart see no difference over 11 shifts.

### Round 5. Thirty-two panes of glass. **Kept.**
- **Seen.** Tin Orchard's glasshouses took a quarter of the shift: 64 cuts that are all the same, and 32 trips.
- **Against it.** The glasshouses are what the ship is about, and the glass pays well.
- **Changed.** Two neighbouring panes are now one bent sheet: 16 sheets, 32 cuts. The same glass, the same look. [Before and after](shots/play/pace-glass.jpg).
- **After** (11 shifts). 481 to 457 s, with less aiming and less sending. The first try drew each sheet as one pane in the wrong place, which only a picture showed.

### Rounds 6 to 8. Nothing to change
- **Slow Burdock, 27 to 30 s without a cut or a delivery.** The script hovered on one spot between two places to stand. Its fault, not the ship's.
- **Tin Orchard, 26 to 28 s before the first cut.** Three tank valves, the purge and the cab air. That is what the ship teaches.
- **Slow Burdock, 41 pieces worth less than half a percent each.** Many are patches on plates for the same bay. They can stay on, and after round 4 a section with its patches flies home whole.

### The owner's note 4 again: bad cutting pays less
It works, so nothing changed. A careless player put one or three wasted shots into bare plate before every second seam. Out of 500 for salvage: Mudlark 489 and 461, Slow Burdock 481 and 448, Tin Orchard 477 and 434, Paper Heron 438 with three. The part's label says how much is burned off, the message says so when it happens, and the pay slip has a line "Lost to bad cuts". [A clean slip](shots/play/pace-slip.jpg).

### Seen and left alone
- A piece for two bays, thrown by hand at one of them, counts as sent to the wrong bay. It cost 60 marks and 10 safety in one shift. The rule is right, but it can surprise.
- Working in big sections can finish a ship in half the time. The pay is the same. Whether that is the reward it should be, or too easy, is for a person to say.
- One Tin Orchard shift worked in sections stopped at 53%: the script gave up on an engine seam that every other shift cut.

### Pars
Every ship goes faster now, so pars were measured again: eight scripted shifts a ship, double the fastest. Mudlark 6:50 to 4:35, Quick Linnet 5:30 to 3:10, Paper Heron 12:20 to 9:20, Tin Orchard 17:15 to 10:50, Slow Burdock 10:40 to 7:10. The rest are in [DESIGN.md](DESIGN.md). The script never hesitates or gets lost, so a person must say whether these are fair.

## Hazards: fair and readable
The question: does a player who meets a hazard for the first time see it coming, know what to do, and hear what went wrong? Measured in two ways: the rules alone, for numbers (a player who does the obvious thing, from hundreds of spots), and the real page, stepped by 1/60 s, for what is on screen and when. The careful player is the scripted one, on every ship with four seeds before and after. "At the cut" means the words are under the crosshair before the shot, for as long as the player looks.

| Hazard | Before it happens | Warning | Cost: safety, suit with the first kit | Named afterwards | Verdict |
| --- | --- | --- | --- | --- | --- |
| Air behind a panel | "101 kPa behind it. Vent it first", red cutter | At the cut | 20, up to 40 | Yes | Fair |
| Full fuel line | "Fuel on this line", red cutter | At the cut | 20 | Yes | Fair |
| Cooking tank | Words, alarm, fire | 3 s, up to 5.8 from the cut | 30, often the shift | Yes | Which tank was never said: round 6 |
| Live cable | "Live power on this line" | At the cut | 20, 26 | Yes | Fair |
| Coil arc | Words, glow, hum | 1.2 s, now 2.1 | 10, 8 to 17 for staying | Yes, by the words at the top | Too short: round 5 |
| Sprung stay or leg | "Under load. You are in its path" | At the cut | 10, 10 | Yes | Fair |
| Engine | Harms nobody by itself; its fuel line and struts do | - | - | - | Not a hazard |
| Ember latch with the feed open | Green cutter, no words | None, now at the cut | 15, 12 | Yes | Unfair: round 4 |
| Cold pipe | "This pipe still holds liquid"; the pipe about to burst is named | At the cut | 15 or 20 | Yes | Fair |
| Hot sources | "Get behind lead", lit dust | Words from a dose of 1 to 2% a second; a mark is 5% | 5 a mark | Yes | Fair |
| Pulled steel | At the cut: which magnet will take it. In flight: "Move aside" | Median 0.5 s in flight | 15, about 7 with the fourth kit | Yes | Fair at the cut |
| Loose charge | "A knock sets it off", then "tether it to the Vault" | The advice itself set it off, after 0.4 and 1.3 s | 20, up to 15 with the fifth kit | Yes | Unfair: round 3 |
| Running machine | "You are in reach of the sweep. It moves in 3 s" | Up to 7 s, but the picture stopped | 10, 15 to 45 | Yes | Broken: round 1 |
| Turning cage | "Turning" on its bar; red cutter with words | Seen, not said | 5, about 6 | Yes | Fair and rare: 4 of 366 spots |
| Molten metal | "Will spill into open space" | At the cut | 15, and 10 for standing in it | Yes | Fair: 3 of 36 shots reached the player, all from within 2 m of a pot |
| Bounced cut | Dashed line, "Cracks sighting mirror" | At the cut | 15 | Yes | Fair |
| Bay | Which bay pulls, from which side, and the key to press | About 2.3 s | 15, 60 | Yes | Fair |
| Hitting something at speed | Nothing for a piece from behind | None | 5, 2 to 8 | Only on the pay slip | Unfair: round 2 |

### Round 1. The picture stopped inside a machine's reach. **Kept.**
- **Seen.** On Slow Avalanche, "It moves in 3 s" held a character written in a way the page could not read. Each picture failed for as long as a machine stood still with the player in its reach: 34 errors in one second beside the swing jaw. The clock ran on, so the machine then struck out of a frozen picture.
- **Changed.** A plain space. The new test in `tests/machines.rs` reads the words in the reach of all five machines, and fails on the old code.
- **After.** No errors from the same spot, and [the words count down](shots/play/hazard-machine.jpg).

### Round 2. Hit from behind, and blamed for it. **Kept.**
- **Seen.** "Hit something at speed" was the commonest mishap of careful play. All 15 cases in four seeds were the same: one of the player's own pieces, on its tether to a bay, ran into a player who was slow. In 11 of them it was out of view.
- **Against it.** Keeping out of the way of a tether is a skill. But nothing shows a piece that comes from behind, and the pay slip said the player had hit something.
- **Changed.** Only the player's own speed counts. The piece still shoves. A real crash now says "You hit that too fast. Shift brakes." when it happens.
- **After** (same four seeds). 15 to 0. The other mishaps did not rise.

### Round 3. The advice set off the charge. **Kept, at the third try.**
- **Seen.** Grave Courtesy says to tether a loose charge to the Vault. Pressing F twice where it was pulled set off two of the three charges that can be reached at the start.
- **First try.** A slow start until the charge was 1.5 m clear of everything. None of the three went off, but one hung between the two hulls on a tether that never gave up, and seed 1 ran into the script's limit of an hour. **Undone.**
- **Second try.** The tether let go of a stuck charge. Then a charge that had come clear sped up and hit the yard, and was told "Slower", which nobody on a tether can do. **Undone.**
- **Changed.** A tether never pulls a charge faster than the grapple may carry one, 2.2 m/s, and lets go of one that is stuck, with the words "Grab the piece and guide it out". Cutting too close, sparks, sprung steel and careless carrying still set charges off.
- **After.** None of the three goes off; two get home alone, the third has to be led out. Over eight scripted shifts two charges went off before and two after, both late in the shift and not on the way from being pulled. The fastest shift is still 641 s, so par stays. Seed 1 took 1,067 s instead of 798.

### Round 4. A green cutter on a latch that bites. **Kept.**
- **Seen.** With its feed open, cutting an ember latch costs 15 safety and 12 suit. Every other cut that costs turns the cutter red and says why. This one was green.
- **Against it.** The steps at the top do say "1 Shut feed". But the cutter's colour is what the other ships teach.
- **Changed.** Red, with "The ember feed is still open. Shut it first". [Before and after](shots/play/hazard-latch.jpg).

### Round 5. The coils gave 1.2 seconds. **Kept.**
- **Seen.** A player who backs off 0.7 s after the words was still hit at 31 of 120 spots.
- **Changed.** The words, the glow and the louder hum start 2.1 s before the arc. The rising note still fills the last 1.2 s. The arc is as long and as strong as before.
- **After.** 16 of 120. On Slow Avalanche fewer were hit, 3 instead of 6 of 18, but the mean cost rose from 2 to 4, for a reason not looked into.

### Round 6. Which tank? **Kept.**
- **Seen.** "A tank is cooking. Get clear", but in about half the cases the tank was out of view, and backing away from the cut can mean backing towards it.
- **Changed.** The tank is marked for the three seconds it cooks, with the same red tag as a stay that is about to tear, at the edge of the screen if it is out of view. [Before and after](shots/play/hazard-tank.jpg). How much it helps a person was not measured.

### Round 7. Thrown out of a bay into the hull. **Undone.**
- **Seen.** With the last kit, a player thrown out of a bay who touches nothing usually hits the ship as well, a second mishap.
- **Against it.** Braking 0.7 s after the throw avoided it in all 45 cases, and the words say what happened. Nothing changed.

### Round 8. Cages, metal and pulled steel. Nothing to change
The numbers are in the table. Pulled steel gives little time in flight, but the cutter names the magnet before the shot.

### Colour and flashing
In a simulation of red-green blindness the red and green of the cutter come close together. [Every danger still has words](shots/play/hazard-colour-blind.jpg), and the two tags have a shape and a word. With reduced flashing on and shaking off, the words and the tank's tag are the same.

### Pars
Unchanged. Over the four seeds every shift took the same time as before to the second, except on Grave Courtesy, where eight were run.

### For a person to judge
- Whether 2.1 s feels like enough at a coil, and whether the words are read at all in a busy moment.
- Whether being shoved from behind without a cost feels right, or like nothing.
- Whether a charge that takes 15 s or so to get home is tense or dull.
- How the warnings sound. Only their timing was checked. The real frame rate is untested.
