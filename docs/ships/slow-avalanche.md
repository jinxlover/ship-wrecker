# Slow Avalanche

An ore carrier. Very large. New hazard: **machines still running** (the rule belongs to the lead ship, Patient Hammer). Original hazard: **power**.
Branch `claude/peaceful-fermi-xw7q4l`, from `claude/beautiful-rubin-hh42kg`. Status is at the bottom.

## The job
Raw ore is mostly waste rock. Hauling waste is dear, so this ship digs through its load on the way home. It crushes the rock, picks out the ore, grinds what is left to sand and **throws the sand out of the back to push itself along**. The waste is the fuel. That is why the crushers never stop: with no waste to throw, there is no engine.

Rock moves through the ship in one line, bow to stern:

| Step | Where | Machine |
|---|---|---|
| 1 Take in | Open mouth at the bow. A mine backs its loading chute into it | **Feed plate** pushes rock down the throat |
| 2 Crush | Jaw house | **Swing jaw** closes on the fixed jaw |
| 3 Lift and sort | Long sloping gallery over the ore bins | **Drag plate** shoves rock up the trough. Two **kickers** knock the ore sideways down chutes into the bins |
| 4 Grind and throw | Stern house | Mill rolls grind the waste. The **loader ram** packs sand into two throwers |

Menu text
- Kind: Ore carrier
- Blurb: Crushes its load on the way home and throws the waste out of the back to push itself along.
- Warning: The line is still running. Stop each machine on its mark, then pin it. Open the breaker before you go near the coils.

## The drive, and why it is this shape
- **Two long coil barrels at the stern** (mass drivers). Barrels, not bells: no flame and no nozzle anywhere on the ship. They sit level with the middle of the load, so the push does not turn the ship.
- **The push is weak and points forward, so weight is a feather and points aft.** Nothing can be left to fall. Every step has a plate or a ram that shoves. The one help it gives is that ore creeps aft, so the bin floors slope down and aft.
- **Wide square mouth at the bow**, because rock comes in lumps the size of a van.
- **The gallery climbs over the bins** because each bin has to be filled from above, and it is cheaper to run one long machine than four short ones.
- **Tall stern house**, because the gallery ends high and the barrels are low. The mill sits in the drop between.
- **Small crew tower** on one corner of the jaw house. It is the least the rules allow. From it you can see the mouth and nothing else.

Silhouette: a wide funnel at one end, a long diagonal over a saw-toothed row of bins, a tall block, two thin barrels. Against the five: no wings, no truss of tanks, no ring, no spires, no stubby hull. It is the only ship with a slope as its longest line and the only one without engine bells.

## Layout (metres, bow at -z)
| z | What | Size |
|---|---|---|
| -21 to -15 | Mouth: eight flared wear plates in a cut-cornered funnel, a rim, three grizzly bars across it 2 m apart | 9 m wide at the rim, 4.4 m at the throat |
| -15 to -8.5 | Jaw house, on the centre line | 5.2 wide, 5.2 tall |
| -13.5 to -10.5 | Crew tower on the roof, port corner: a trunk, then a cab | cab 2.6 square, top at y 7.6 |
| -8.5 to 7.5 | Four ore bins in a row on the keel, 4 m each, sloped floors | 5.6 wide, y 0.6 down to -3.8 at each tooth |
| -8.5 to 8 | Gallery, on trestle legs that stand on the bin walls | 2.6 wide, 2.6 tall, centre from y 1.2 up to y 5 |
| 8 to 14 | Stern house | 5 wide, y -3 to 7 |
| 14 to 22 | Two throwers side by side, four coils on each, tied by yokes | at x 1.5 and -1.5, y -0.6 |

## Machines
All follow the lead's rule: one beat, a mark, a stop handle outside the reach, a pin inside it.

| Machine | Motion | Mark | Stop handle | Where the player is caught out |
|---|---|---|---|---|
| Feed plate | slides aft down the throat and back | forward, by the bars | on the mouth rim | it shoves you into the jaw |
| Swing jaw | swings shut fast, holds, opens slowly | open | jaw house wall, by the side door | the gap is the straight way through |
| Drag plate | runs the whole gallery, aft fast, forward slow | aft end | both the foot and the head of the gallery look at it; one handle at the foot | fills the trough. Two side pockets at the kickers are the only shelter |
| Kicker 1, 2 | arm sweeps across the gallery from its pocket | folded in its pocket | opposite wall | they sweep just after the drag plate has gone by |
| Loader ram | slides aft into the barrel breech and back | forward | stern house, upper level | it stands between the breaker and the stern hatch |

**The gallery is the ship's own puzzle.** The drag plate goes one way fast and the other way slowly. Follow it, duck into a pocket before it turns, but the pocket is where the kicker lives. So a kicker is stopped and pinned first, and its pocket is then a safe place for good.

## Power, and why it belongs with the machines
- Batteries and breaker are low in the stern house. The coils on the barrels are fed from there and hold charge for 14 seconds after.
- **Two ways in.** The stern hatch is quick but lies between the barrels, where live coils arc every five seconds. The gallery is longer and has the drag plate. Either can be beaten by timing.
- The breaker also stops the pumps, so under the lead's rule the machines fall to half speed. Breaker first: slow machines and no arcs, but only red emergency light. Machines first: full light, full speed.
- The bottles empty only when every machine is pinned and the breaker is open.

## Rooms
| Room | Air | Lining |
|---|---|---|
| Jaw house | none | Bolted wear plates, worn bright where rock hits, black grease round the bearings |
| Gallery | none | Bare ribs and sheet, dust caked in every corner, a trough and a walkway |
| Stern house | none | Soot-black sound matting on the lower level, grey sheet above |
| Crew tower | none, let down before the tow | The only soft room: cheap cream enamel panels, three bunks for six people, a desk and one window |

## The corporation
**Skarnholt Extraction.** It buys a ship for twelve trips and plans to throw it away. It shows only in how the ship is made:
- One paint: red lead primer, never a top coat. One chalk-white band where the port rules ask for it, with the name and a hull number.
- Plates carry a stencilled count of trips left. Worn ones get a new plate bolted over the old.
- Parts have numbers, not names: BIN 1 to BIN 4, LINE 2, KICKER 1.
- One part used everywhere: the same leg, bracket and hatch.
- Nothing for show, nothing smooth, one window.
- Ore dust over all of it, thick on every face that looks up or forward.

## Order of work
1. Fly round the ship and read the line. The feed plate and jaw show through the mouth.
2. Lock the feed plate and jaw from the bow.
3. Go up the gallery behind the drag plate. Kicker 1, kicker 2, then the drag plate at the top.
4. Down through the stern house to the loader ram and the breaker. Wait for the coils to drain and the bottles to empty.
5. Strip from the top: tower, gallery roof, machines, legs. Ore comes out of the bins from above once the gallery is off, or from below through the bin gates.
6. Barrels and coils, stern house, bins, mouth, jaw house, keel last.

## Where the money is
Ore is pressed into steel-strapped **ore bricks** at each chute, so it cannot drift. Two in each bin, to the Vault. Coils, pumps, motors and mill rolls go to the Workshop. Everything else is Press metal, and a lot of it.

## Sources
- Sandwich and drag conveyors carry ore up steep slopes by holding or pushing it: [high-angle conveying study](https://stacks.cdc.gov/view/cdc/206598/cdc_206598_DS1.pdf).
- Sorting ore on a belt after the first crusher, with air jets or mechanical paddles, to drop waste early: [US11247241B2](https://patents.google.com/patent/US11247241), [CA955890A](https://patents.google.com/patent/CA955890A/en).
- Mass drivers as engines that throw waste rock: [Mass Drivers III, NASA Ames study](https://space.nss.org/settlement/nasa/spaceres/III-3.html), [Retrieval of asteroidal materials](https://space.nss.org/settlement/nasa/spaceres/IV-2.html).
- A swing jaw must be blocked itself; a stopped flywheel is not enough: [MSHA final report, 4 January 2023](https://www.msha.gov/data-reports/fatality-reports/2023/january-4-2023-fatality/final-report). A locked-out crusher still let go of stored energy: [MSHA, 10 November 2014](https://www.msha.gov/data-reports/fatality-reports/2014/fatality-25-november-10-2014/final-report).

These were read as search summaries, not in full.

## Name search
2026-12-27, web search, plus a search limited to Steam, BoardGameGeek, DriveThruRPG, itch.io and Fandom.
- "Slow Avalanche": no exact match. Near: Avalanches and SGS Avalanche (Steam), Avalanche Crash (board game), several itch.io games called Avalanche.
- "Skarnholt": no exact match. Near: Carnholt (itch.io and Steam), Skarn (a Diablo Immortal boss), Skarhult Castle.
- "Dunmarrow" was dropped: another ship in this yard uses it.

That is what the searches showed. It is not a clearance.

## Lead's rule
Branch `claude/serene-lovelace-ojwjct`. Read on paper at commit `4a822a5`. Not merged yet.

## Shared lines touched
(filled in while building)

## Review log
