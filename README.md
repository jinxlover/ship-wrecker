# Ship Wrecker

A zero-g ship salvage game that runs in your browser. **[Play it](https://jinxlover.github.io/ship-wrecker/)**

Work a breaking yard. Cut derelict ships apart with a laser, tether each piece to the right bay, and deal with the air, fuel, power and heat still inside them. Every shift is scored on salvage, speed and safety.

- Seven ships. The first six each bring in a new system to learn. The last puts two of them together.
- One shot cuts along the whole line of the blade, at any angle
- Drifting flight with full roll
- Work orders, six upgrades and a best score for each ship
- Four picture presets and four interface sizes

You need a mouse, a keyboard and a current version of Chrome, Edge or Firefox.

![Quiet Thunder in the yard](docs/shots/after/ship4-menu.jpg)

## Controls

| Key | Action |
|---|---|
| W A S D, Space, C | Fly |
| Z, X | Roll |
| Shift | Brake |
| Left click | Fire the cutter. One shot cuts every clamp on its line, or splits a plate |
| R or middle click | Turn the blade |
| Right click | Hold to grab |
| Mouse wheel | Move a held piece nearer or further |
| F | Tether a piece, then a bay |
| G | Release tethers |
| E | Use doors, valves, breakers and pumps |
| Q | Shove |
| V | Show which bay each part needs, and what the part does |
| H | Show or hide the key list |
| Esc | Pause and settings |

## The ships

| Ship | Job | Deal with |
|---|---|---|
| Mudlark | Harbour tug | Crane legs under load |
| Paper Heron | Mail courier | Rooms full of air |
| Tin Orchard | Fruit hauler | Fuel that burns in a vacuum |
| Quiet Thunder | Storm surveyor | Live power, and coils that stay charged after it is off |
| Winter Assembly | Star liner | All of these, and a reactor core that stays hot |
| Patient Hammer | Block ship | Five machines that never stopped |
| Slow Avalanche | Ore carrier | A line of five machines still running, with the breaker behind the last one |

## Scoring

| Part | Points | How |
|---|---|---|
| Salvage | 500 | The share of the ship's value you deliver |
| Speed | 250 | Full at half of par, two thirds at par, none at twice par |
| Safety | 250 | Full with no mishaps. The pay slip names each one |

Speed and safety points shrink if you leave salvage behind. Suit damage lasts for the whole shift, and losing the suit loses the shift. A good enough score on a ship opens the next one.

## Build it yourself

You need Rust with the `wasm32-unknown-unknown` target, and Node.js.

    npm install
    node build.mjs
    npm test

The build goes to `dist/`. Open `dist/index.html` to play, or upload `dist/ship-wrecker-itch.zip` to itch.io.

- `src`: rules, physics and ships, in Rust
- `web`: page, graphics, sound and interface
- `tests`, `tools`: tests, and the scripts that make textures, sounds and pictures
- [Design](docs/DESIGN.md), [audio](docs/AUDIO.md), [progress](docs/PROGRESS.md), [credits](CREDITS.md)
