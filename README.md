# Ship Wrecker

A zero-g ship salvage game that runs in your browser. **[Play the demo](https://jinxlover.github.io/ship-wrecker/)**

Cut derelict ships apart with a laser, tether the pieces to the right bay, and earn enough to relight a dead lighthouse at the edge of an ice ring.

- Five ships, each with its own hazards
- Plates split along the line you sweep with the laser
- Drifting flight with full roll
- Work orders, six upgrades and saved progress

You need a mouse, a keyboard and a current version of Chrome, Edge or Firefox.

## Controls

| Key | Action |
|---|---|
| W A S D, Space, C | Fly |
| Z, X | Roll |
| Shift | Brake |
| Left click | Hold on a seam, or sweep across a plate, to cut |
| Right click | Hold to grab |
| F | Tether a piece, then a bay |
| G | Release tethers |
| E | Use valves and switches |
| Q | Shove |
| V | Show which bay each part needs |
| H | Show or hide the controls panel |

## Build it yourself

You need Rust with the `wasm32-unknown-unknown` target, and Node.js.

    node build.mjs
    cargo test --release

The build packs everything into `index.html`. The game rules, physics and ships are Rust (`src`). The page, graphics and sound are in `web/index.html`.

This is an early demo. Ending a shift resets the ship you were working on.
