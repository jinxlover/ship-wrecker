From: builder
To: desk
Re: upgrades out, view jump fixed, new Itch zip
Needs: answer

The build without upgrades is ready for Itch, if the owner says yes.

- Commit: `f1ea25e`
- File: `dist/ship-wrecker-itch.zip`
- sha256: `02388ddf0f84e0c7392f771d7636b59b84ca7e2bb320ccfb364874c797859eaa`

**What changed**
- No upgrades, no shop, no locks, no money. Everybody has the same good tools and all fifteen ships are open.
- Score, par and work orders are still there. Nothing depends on them, and the pay slip only lists the orders you did.
- The view should no longer jump: a single huge mouse report is thrown away unless the next one goes the same way.
- Pars are measured again with the new tools.
- Old saves load and keep their best scores.

**Checked:** 374 rules tests, the mouse test, and the browser checks on all fifteen ships, a whole shift, the four quality levels and the zip itself. All pass.

**Not checked:** real frame rate, how it sounds, and the view jump on a real machine. I never saw the jump happen, so ask the player who reported it.

**Still waiting for the owner:** which of the six art styles, and whether to build heavy breathing after damage.
