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
