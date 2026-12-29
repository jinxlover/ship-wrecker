// The mouse filter in web/src/mouse.js: false jumps never reach the view, real movement always does.
import { Mouse } from '../web/src/mouse.js';
import assert from 'node:assert/strict';
const run = (list, step = 16, m = new Mouse(), t = 5000) => { let x = 0, y = 0; for (const [a, b] of list) { const r = m.move(a, b, t += step); x += r[0]; y += r[1] } return [x, y].map(Math.round) };
const calm = Array.from({ length: 40 }, (_, i) => [3 + i % 4, -2]), sum = l => l.reduce((a, b) => [a[0] + b[0], a[1] + b[1]], [0, 0]);
const near = (a, b, why) => assert(Math.hypot(a[0] - b[0], a[1] - b[1]) < 1.5, `${why}: ${a} instead of ${b}`);
// one false report among calm movement, at rest, as a pair that cancels out, and at every rate a mouse has
for (const step of [1, 8, 16, 50]) for (const jump of [[640, 0], [-960, 20], [0, 540], [300, -300], [120, 0], [8000, 8000]]) {
  near(run([...calm, jump, ...calm], step), sum([...calm, ...calm]), `a jump of ${jump} every ${step} ms`);
  near(run([jump, [2, 1], [3, 1]], step), [5, 2], 'a jump at rest'); near(run([...calm, jump, jump.map(v => -v), ...calm], step), sum([...calm, ...calm]), 'there and back');
}
// a real flick: it speeds up over a few reports, or arrives in lumps when frames are slow
for (const f of [[8, 30, 90, 180, 220, 160, 70, 20], [40, 150, 300, 260, 90], [160, 240, 200, 80], [3, 2, 130, 180, 120, 30]]) for (const s of [1, -1]) near(run(f.map(v => [v * s, v * .3])), sum(f.map(v => [v * s, v * .3])).map(Math.round), `a flick of ${f}`);
// steady fast turning, and slow careful aim, lose nothing
near(run(Array(60).fill([90, 5])), [5400, 300], 'steady turning'); near(run(Array(200).fill([1, 0])), [200, 0], 'careful aim');
// right after the pointer is captured even a modest report is doubted
{ const m = new Mouse(); m.captured(5000); near(run([[60, 40], [2, 0], [2, 0]], 16, m), [4, 0], 'just captured') }
console.log('mouse: false jumps are dropped, real movement is kept');
