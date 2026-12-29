/** Browsers now and then report one enormous mouse movement that no hand made, mostly while they put the captured pointer back in the middle.
 * It turned the view at once to somewhere else. A hand speeds up over several reports, so a big one out of nowhere waits for the next:
 * if that goes on the same way it was a real flick and both count, otherwise it is thrown away. */
const REST = 100, JUST = 30, MOST = 800;
export class Mouse {
  constructor() { this.captured(-1e9) }
  /** The pointer has just been captured: for a moment only small movements are believed. */
  captured(t) { this.since = t; this.at = -1e9; this.peak = 0; this.held = null }
  /** What to turn by for one report of `x`, `y` at `t` milliseconds. */
  move(x, y, t) {
    const m = Math.hypot(x, y), old = this.held; this.held = null; this.peak *= Math.exp(-Math.max(0, t - this.at) / 120); this.at = t;
    const on = old && t - old[2] < 150 && x * old[0] + y * old[1] > .7 * m * Math.hypot(old[0], old[1]) && m > Math.hypot(old[0], old[1]) / 3;
    if (!on && m > Math.max(t - this.since < 150 ? JUST : REST, this.peak * 5)) { this.held = [x, y, t]; return [0, 0] }
    this.peak = Math.max(this.peak, m); if (on) { x += old[0]; y += old[1] }
    const k = Math.min(1, MOST / Math.max(1, Math.hypot(x, y))); return [x * k, y * k]
  }
}
