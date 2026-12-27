// Who flew each ship last, and the name they gave it. Rust keeps the yard's own short names, which saves, files and tests use.
// The rules behind the names are in docs/WORLD.md.
const E = (d, o = '') => `<svg class="em" viewBox="-12 -12 24 24" aria-hidden="true"><g fill="currentColor" ${o}>${d}</g></svg>`, R = (n, f) => Array.from({ length: n }, (_, i) => f(i * 360 / n)).join('');
export const FACTION = {
  corvane: { name: 'Corvane Combine', emblem: E('<path d="M-11-3L0-11 11-3H6L0-7-6-3z"/><path d="M-11 3L0 11 11 3H6L0 7-6 3z"/><rect x="-11" y="-1.5" width="22" height="3"/>') }, // a price between two hands
  bastion: { name: 'Bastion Navy', emblem: E('<path fill-rule="evenodd" d="M-10-10H-5V-7H-2.5V-10H2.5V-7H5V-10H10V3L0 11-10 3zM-5-2V1.500L0 5.500 5 1.500V-2z"/>') }, // a wall
  sennard: { name: 'Sennard Mandate', emblem: E('<path d="M-11 9A11 11 0 0 1 11 9H6A6 6 0 0 0-6 9z"/>' + [-60, -30, 0, 30, 60].map(a => `<rect x="-1.300" y="-11.500" width="2.600" height="7" transform="translate(0 9) rotate(${a}) translate(0 -9)"/>`).join('')) }, // a sun coming up
  quorum: { name: 'The Quorum', emblem: E([[-9, 6], [-9, 0], [-3, 6], [-3, 0], [-3, -6], [3, 3], [3, -3], [3, -9], [9, 6], [9, -6]].map(([x, y]) => `<rect x="${x - 2}" y="${y - 2}" width="4" height="4"/>`).join('')) }, // a count
  oskerry: { name: 'Oskerry Institute', emblem: E('<path fill-rule="evenodd" d="M0-11A11 11 0 1 0 0 11 11 11 0 0 0 0-11M0-7.500A7.500 7.500 0 1 1 0 7.500 7.500 7.500 0 0 1 0-7.500"/><rect x="-1.300" y="-5" width="2.600" height="10"/><rect x="-5" y="-1.300" width="10" height="2.600"/>') }, // cross hairs
  keepers: { name: 'Keepers of the Ember', emblem: E('<path d="M0-11C5-5 8-2 8 3A8 8 0 0 1-8 3C-8 0-6-2-4-4-3-1-1-1 0-3 1-6 0-8 0-11"/><rect x="-9" y="9" width="18" height="2.500"/>') }, // a flame on its plate
  haulers: { name: 'Free Haulers', emblem: E(R(3, a => `<path transform="rotate(${a})" d="M-3-11H3L1.500-2H-1.500z"/>`) + '<circle r="3.200"/>') }, // a painted propeller
};
/** By ship number: the owner, the name, and who flew it and why it is here. */
export const SHIPLORE = [
  ['haulers', 'Mudlark', 'A harbour tug, one family for thirty years. The harbour bought two new ones and stopped calling.'],
  ['corvane', 'CCV Priority Dispatch', 'Carried letters and data, since no signal outruns a ship. The lease ran out while it was still delivering.'],
  ['sennard', 'Bounty of the First Citizen', 'Grew fruit for dry stations. A border shut eleven days before it arrived, and the cargo spoiled at the line.'],
  ['oskerry', 'OSV Proof by Storm', 'Read the storms on gas giants. The grant ended one season before the storm it was built to meet.'],
  ['keepers', 'Pilgrimage of the Last Ember', 'Carried families between stars for forty years. It came in with its ember failing and half its berths empty.'],
  ['corvane', 'CCV Market Leader', 'Raced round buoys to sell engines. It won, the engine sold, and nobody needed the skiff.'],
  ['haulers', 'Stubborn Claim', 'Gripped boulders and drilled for a strike. The third core was good. The bank had already moved.'],
  ['bastion', 'BNS Cold Resolve', 'Kept a fleet in nitrogen, so it could make air. The fleet was sent home, and the order for the tanker never came.'],
  ['oskerry', 'OSV Age of Dead Moons', 'Dated old moons by drilling them. The last crew left the samples labelled and the lights on.'],
  ['quorum', 'Collector 31', 'Gathered loose metal and never stopped to unload. The Quorum took it over with the crew rooms still furnished.'],
  ['bastion', 'BNS Final Warning', 'Stood between convoys and trouble. It waited nineteen days for one that never came.'],
  ['quorum', 'Digester 7', 'Ate rock and made metal, with nobody aboard. It ran until there was nothing left to feed it.'],
  ['corvane', 'CCV Binding Agreement', 'Spun cable long enough to hang a station from. The buyer folded with half the order on the drum.'],
  ['keepers', 'Hymn of the Poured Bell', 'Cast a bell for each new port. The last one was poured and never collected.'],
  ['sennard', 'Light of the First Citizen', 'Turned sunlight on dark farms. The mirrors in front were kept polished. The rest was not.'],
];
/** The same for the capital ships, by their place on their own list. */
const CAPITAL = [
  ['keepers', 'Vigil of the Hundredth Winter', 'Someone stood watch at her bow for a hundred winters. Then most of her stokers signed off, and four could not feed her ember for long.'],
];
const OLD = { 'PAPER HERON': 1, 'TIN ORCHARD': 2, 'QUIET THUNDER': 3, 'WINTER ASSEMBLY': 4, 'QUICK LINNET': 5, 'SLOW BURDOCK': 6, 'BORROWED SHADE': 7, 'LEAN ALMANAC': 8, 'PATIENT HARROW': 9, 'GRAVE COURTESY': 10, 'SLOW AVALANCHE': 11, 'EVENING ROPEWALK': 12, 'UNRUNG BELL': 13, 'CAREFUL NOON': 14 };
/** What is painted on the hull in place of the yard's name. */
export const painted = t => t in OLD ? SHIPLORE[OLD[t]][1].toUpperCase() : t;
/** Give every ship on the list its owner's name. */
export function lore(info) { info.ships.forEach((s, i) => { const [f, name, past] = SHIPLORE[i] || CAPITAL[info.capital.indexOf(i)] || []; if (f) { s.faction = FACTION[f]; s.name = name; s.past = past } }); return info }
