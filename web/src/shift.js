// A capital ship takes several shifts. This keeps what is left of it between them, and says how the work stands.
const num = n => Math.round(n).toLocaleString('en-US'), time = s => s >= 3600 ? `${Math.floor(s / 3600)} h ${Math.floor(s / 60 % 60)} min` : `${Math.floor(s / 60)} min`;
/** Where the record of a wreck is kept, by the ship's place on the list of capital ships. */
export const wreckKey = k => 'lw-wreck' + k;
let every = 0, sure = 0;
/** Hand the record of the wreck to the rules. Call it before the ship is loaded. */
export function readWreck(X, store, k) { const b = new TextEncoder().encode(store.get(wreckKey(k), '')); const at = X.wreck_room(b.length); new Uint8Array(X.memory.buffer, at, b.length).set(b); X.load_wreck(b.length) }
/** Keep the wreck as it stands: at the end of a shift, now and then during one, and when the page is left. */
export function keepWreck(X, S, info, store, text, now = true) { if (!S.wreck) return; if (!now && S.time - every < 45 && S.time >= every) return; every = S.time; X.wreck_text(); store.set(wreckKey(info.capital.indexOf(S.ship)), text()) }
/** What the hangar says about a capital ship: how far it is cut, and where the next shift stands. */
export function berth(S, ship) { const w = S.wreck; if (!w || !ship?.sections) return ''; return `<p class="num">Shift ${w.shift}. ${S.pct}% of ${num(S.total)} marks salvaged</p><p class="job"><label for="front">Stand beside </label><select id="front">${ship.sections.map((s, i) => `<option value="${i}" ${i === w.front ? 'selected' : ''}>${Array.isArray(s) ? s[0] : s.name}</option>`).join('')}</select></p>` }
/** The end of a shift with more of the ship still to cut. */
export function rested(S, name, row) { const w = S.wreck; return `<h2>${S.towed ? 'Shift lost' : 'Shift over'}</h2><p>${S.towed || `${name}, shift ${w.shift}`}</p><div class="tot sum"><span>Earned</span><b class="num">${num(w.got)}</b></div>${row('Shift goal, ' + num(w.goal) + ' marks', w.met ? 'Reached' : 'Not reached')}${row('Time', time(w.clock))}${S.fee ? row('Recovery fee', '-' + num(S.fee)) : ''}${row('Whole ship salvaged', S.pct + '%')}${row('Marks', num(S.money))}<p style="margin-top:14px">The wreck stays as you left it. Your score is set when 95% of it is gone, or when you hand it over.</p><div class="foot"><button class="go" id="back">Back to the yard</button><button class="quiet" id="again">Next shift</button></div>` }
/** Hand over a wreck for good, on the second press. */
export function handOver(e, X, then) { if (Date.now() - sure > 4000) { sure = Date.now(); e.target.textContent = 'Press again to hand it over'; return } sure = 0; e.target.textContent = 'Hand over the wreck'; X.release(); then() }
