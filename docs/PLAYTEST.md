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
