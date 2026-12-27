# Slow Avalanche

An ore carrier. Very large. New hazard: **machines still running** (the rule belongs to the lead ship, Patient Hammer). Original hazard: **power**.
Branch `claude/peaceful-fermi-xw7q4l`, from `claude/beautiful-rubin-hh42kg`. Status is at the bottom.

## The job
Raw ore is mostly waste rock. Hauling waste is dear, so this ship works through its load on the way home. It crushes the rock, picks out the ore, grinds what is left to sand and **throws the sand out of the back to push itself along**. The waste is the fuel. That is why the crusher never stops: with no waste to throw, there is no engine.

It starts a trip with a full rock hold and empty ore bins, and ends with an empty hold and full bins. That is how it came to the yard. About a quarter of the rock is ore, so the hold is four times the size of the bins.

| Step | Where | What does it |
|---|---|---|
| 1 Hold | Rock hold: the big blunt funnel that makes up the front third. Loaded through a hatch in the bow lid | The push of the engine makes rock settle aft, down the funnel |
| 2 Crush | Jaw house, behind the funnel | **Swing jaw** closes on the fixed jaw. Lumps go in up to 1.2 m and come out the size of a loaf |
| 3 Sort | Sloping gallery over the ore bins | **Drag plate** pushes the rock along in one heap. Each of three **kickers** swings as the heap passes it and knocks the ore out of it, sideways down a chute, into its own bin |
| 4 Grind and throw | Stern house | What is left drops off the head of the gallery into the **mill rolls**. The **loader ram** packs sand into two throwers |

Menu text
- Kind: Ore carrier
- Blurb: Crushes its load on the way home and throws the waste out of the back to push itself along.
- Warning: The line is still running. Stop each machine on its mark, then pin it. Open the breaker before you go near the coils.

## The drive, and why it is this shape
- **Two long coil barrels at the stern** (mass drivers), not bells. No flame and no nozzle anywhere. They sit level with the middle of the load, so the push does not turn the ship.
- **The push makes a faint weight that points aft.** Loose rock creeps aft and nothing else happens by itself. So the hold is a funnel with its point aft, and the bin floors slope aft.
- **The hold is the biggest thing on the ship**, because at the start of a trip all the rock is in it. It is shut at the front, or the rock would leave whenever the engine stopped.
- **The gallery slopes** because it joins two things at different heights. The hold and jaw have to be on the middle line, or a full hold would pull the ship round. The sorting, grinding and throwing are stacked across the stern house, one over the other, so the ship is not half as long again. The line has to come in at the top of that stack. The space under the slope is filled by the bins, so each is deeper than the one before.
- **The crew tower** stands on the jaw house, just high enough to see over the hold to the mine's loading chute.
- **The power plant is gone.** It was lifted out before the tow. Its empty cradle and capped pipes are still on the stern house roof. Batteries keep the line, the pumps and the coils alive.

Silhouette: a huge blunt eight-sided funnel, a narrow neck with a small cab on it, a long straight slope, a tall block, two thin barrels. It is the only ship that is widest at the bow, the only one whose longest line is a slope, and the only one with no engine bells. Unlike Patient Hammer it is closed at the bow and even on both sides.

## Layout (metres, bow at -z, y up)
| z | What | Size |
|---|---|---|
| -22 to -12 | Rock hold. Lid at -22 with a 2.6 m loading hatch | Half width and height 3.9 at -22, 4.6 from -19.5 to -15.5, 2.5 at -12. About 640 m3 |
| -12 to -6.5 | Jaw house, on the middle line. Side door to port | Half width and height 2.5 |
| -11.4 to -8.8 | Crew tower: a 1.2 m trunk, then a cab, 0.9 to starboard | Cab y 4.2 to 6.6 |
| -6.5 to 6 | Gallery on three pairs of legs | Half width and height 1.6. Centre y 0.9 at the foot, 4.2 at the head. 15 degrees |
| -6 to 6 | Three ore bins on the keel, 4 m each. Tops follow the slope, 1 m under the gallery | Half width 2.6. Floors slope from y -2.2 to -4.0 aft. About 165 m3 together |
| 6 to 12.5 | Stern house. Upper level: gallery head and mill rolls. Lower level: pumps, bottles, batteries. Aft: breech bay | Half width 2.6, y -3.6 to 6.2 |
| 12.5 to 21 | Two throwers, three coils each, tied by yokes. Coils at z 16.3, 18.1, 19.9 | x 1.4 and -1.4, y -0.6 |

The first coil is 3.8 m behind the stern wall. An arc reaches about 3.5 m, so no arc reaches indoors.

## Gallery cross-section
Inside: 2.9 wide, 2.9 high. The drag plate is 2.7 by 2.7, so **there is no way past it**: not over, not beside. Each kicker has a pocket in the port wall, 1.3 m deep, 1.8 long, 2.2 high. The kicker is a thin arm hinged at the aft edge of its pocket and folded flat on the pocket's outer wall. A person fits in front of it. When it swings it sweeps the pocket and then the trough. So the pocket hides you from the plate, but not from the kicker, until the kicker is pinned. Opposite each pocket is the chute to that bin.

Each pocket has an open service hole in its forward end, so it can be reached from outside too.

## Machines
All follow the lead's rule as it is: a beat of 14 seconds, a mark, a stop handle outside the reach, 15 seconds, a pin inside the reach.

| Machine | Over the beat | Mark | Stop handle | Pin |
|---|---|---|---|---|
| Swing jaw | 0 to 1 shuts, 1 to 3 shut, 3 to 9 opens, 9 to 14 open | Open | Jaw house, on the port wall by the side door | On the jaw's own face, inside the gap |
| Drag plate | 0 to 5 runs aft, 5 to 7 waits at the head, 7 to 12 back, 12 to 14 waits at the foot. Its lower half is a flap that trails on the way back, so it passes over the next heap | At the **foot** | At the **head**, on the stern house wall | On the plate, at the foot |
| Kicker 1, 2, 3 | Swings across just ahead of the plate, at 0.9, 2.5 and 4.0 seconds, and folds again in 1 second | Folded | Outside, beside its service hole | On the hinge, in the pocket |
| Loader ram | 5 to 7 slides across the breech bay doorway into the breech, 7 to 10 holds, 10 to 12 back | Back | Stern house, lower level | On the ram, in the doorway |

**What this ship asks that Patient Hammer does not**
- **One machine whose reach is 12 m long.** Its handle is at one end and its pin at the other. Pull at the head, then get down the whole gallery to the foot in 15 seconds, past every kicker that is still swinging.
- **Reaches that overlap.** Every kicker pin is inside the drag plate's run. Pin a kicker while the plate runs, or face the kicker while you race for the plate's pin.
- **Riding behind a machine.** The plate leaves the gallery clear behind it for as long as it takes to come back.

Worst easy route, by the numbers: fly to the stern house, stop the plate at its mark, fly 13 m down the gallery at 5 to 7 m/s, about 3 seconds, and pin it. With all three kickers running, each sweeps for 1 second in 14. A player who looks gets through. One who does not is hit about once in five tries. That is easy on purpose for someone who has read the line, and it is still a run through three moving arms.

## Cutting your way in
There is no air here, so a hole costs nothing by itself, and that is fair: breakers cut access holes. What it does not do is save a pin. Every pin is inside its machine's reach, whichever way you came. And the plates that are quickest to open carry something: each kicker hangs from its pocket wall, the plate runs on the gallery floor, the jaw hangs from the jaw house roof. Cutting those loose before the machine is pinned is the lead rule's 20-point mishap. Roof plates are free to take. They also let the light in.

## Power, and why it belongs with the machines
- Batteries and pumps are in the lower stern house. **The breaker is in the breech bay**, a cramped space against the stern wall.
- There are two ways to it. The doorway from the stern house is crossed by the **loader ram**. The stern hatch opens between the throwers, inside the reach of **live coils**, which arc for 1.4 seconds in every 5 with a hum before. One is timed against the 14 second beat, the other against the 5 second one.
- With the breaker open the coils drain in 14 seconds, the pumps stop and the machines run at half speed. That doubles every wait for a mark, and the lights go to dim red. So breaker first is the calm way and machines first is the quick way. Both are right.
- The throwers run empty. There has been no sand since the hold ran out.
- The bottles, four of them, stand along the walls of the lower stern house. They empty when every machine is pinned and the breaker is open.

## Rooms
None has air. The last crew let it down before the tow.

| Room | Lining |
|---|---|
| Rock hold | Bolted wear plates, scraped bright on the aft slope, black in the corners. Almost no light. The biggest room in the game |
| Jaw house | Bare steel, grease round the bearings, one work light on the jaw |
| Gallery | Ribs and thin sheet, dust in every corner, a steel trough. Lamps only at the pockets |
| Stern house | Black sound matting below, grey sheet above |
| Crew tower | Cheap cream enamel panels, two bunks, a desk, one window |

## Ore
Broken ore would drift, so each load is sprayed with a binder in the bin and **sets hard**, one layer on another. The yard finds two blocks of **set ore** in each bin, shaped by the bin. They fill it. They are held by straps to the bin walls. In port the bin gate opens at the low corner and the blocks slide out. They go to the Vault.

## The corporation
**Skarnholt Extraction.** Its ships are made to be worn out. It shows only in how the ship is built:
- One paint: red lead primer, with no top coat. One chalk-white band with the name and hull number.
- Stencils a foreman needs: WEAR LIMIT 20 MM, PLATE 14, TURN AND REFIT.
- New plate bolted over old plate.
- One leg, one bracket, one hatch, used everywhere.
- Large numbers on the line, so a hand can be sent to BIN 2 or KICKER 3.
- One window.
- Ore dust on everything, thickest on faces that look aft or stand in a corner.

## Order of work
1. Read the line. Go in at the jaw house side door. Stop and pin the jaw.
2. Along the outside of the gallery: stop each kicker at its service hole, then slip in and pin it between passes of the plate.
3. In at the stern house. Stop the drag plate from the head, down the gallery, pin it at the foot.
4. Stop and pin the ram. Open the breaker behind it. Wait for coils and bottles.
5. Strip. The hold is far from everything but the jaw, so a player who wants to start cutting there at once can. Its plates are the largest in the game and have to be split. The gallery comes off in one long line from the head down, then the bins open from above and the ore can go. Barrels, tower and stern house in any order. Keel last.

## Where the money is
Set ore to the Vault: six heavy blocks. Coils, pumps, motors, mill rolls, bottles and bearings to the Workshop. The rest is Press metal, and a lot of it.

## Sources
- Machines that hold or push ore, for lines where it will not lie on a belt by itself: [high-angle conveying study](https://stacks.cdc.gov/view/cdc/206598/cdc_206598_DS1.pdf).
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
### Review 1 of 7: idea, job, corporation, hazards (paper)
Fixed:
1. There was no store for raw rock. The bow is now a closed 640 m3 rock hold, four times the ore bins. The open mouth and the feed plate are gone.
2. The gallery solved itself. The plate's handle and pin are now at opposite ends, the plate fills the whole section, and the kickers sweep across the run between them.
3. Steps and handles disagreed. One table now gives beat, mark, handle and pin for each machine, and the order of work was walked against it.
4. Kicker handles were inside their reach and the walkway was a free shelter. Handles moved outside, walkway removed, cross-section written.
5. The breaker was one free switch. It now sits behind the ram on one side and live coils on the other. Cutting in is allowed and its limits are written down.
6. Kickers hit an empty trough. They now swing just ahead of the plate, and there is one for each bin.
7. The slope was justified by gravity that is not there. It now joins an on-axis hold to a stacked stern house.
8. Ore bricks had no press. Now ore set with a binder, in the bin's own shape.
9. Lump size, throat, jaw gap and gallery agree at 1.2 m.
10. Power plant: removed before the tow, empty cradle left. Bottles placed. Throwers said to run empty.
11. Coils moved so that no arc reaches indoors.
12. Corporation lines that read as satire are gone.

Rejected, with reasons:
- "Stripping needs a danger of its own after everything is locked." The brief allows one original hazard. Every ship is calm once made safe, and that is the reward. Instead the hold can be stripped while the line still runs, which is the player's own choice of risk.
- "Coils are already taught by Quiet Thunder." True, and that is what "one original hazard" means. What is new is that they guard the breaker.
