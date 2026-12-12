# Auction House Tycoon TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Route remaining portfolio controls through the dispatcher.** Property selection, paging,
  and transactions use intents. Convert empty-portfolio navigation, finance/sale panel toggles,
  contractor selection, and marketing selection; verify one release causes at most one action.
- [ ] **P1 — Route property research and registration through the dispatcher.** Convert listing,
  detail, negotiation, and report controls to intents while preserving their current state and costs.
- [ ] **P1 — Route remaining navigation and settings through the dispatcher.** Convert the title,
  briefing, dashboard, sale result, header, pause, help, and settings flows; preserve modal input
  consumption and ensure drawing no longer mutates application state.

- [ ] **P1 — Complete the local campaign interaction path.** Use agent-controlled browser input for
  research, registration, RAISE/JUMP/WAIT, walk-away/pass-in negotiation, settlement, repairs, rent
  review, refinance/sale, and final results. Exercise both campaign success and week-24 failure; fix
  reproduced blockers and record outcomes. Verify the queued auction actions execute once per
  release, including cancelled presses, start timing, and modal transitions.

- [ ] **P1 — Verify dense portfolio and recovery controls.** Exercise the eight-home fixture, page
  changes, selected-home recovery, Help reopening, and malformed/failed save paths at 1920x1080.
  Confirm errors survive routine feedback expiry and dialogs consume their own releases.

- [ ] **P2 — Move retained legacy suites into `tests/`.** Use the existing library APIs, remove
  production test-module declarations, and consolidate only enduring data/algorithm/regression
  coverage.

- [ ] **P2 — Check auction-lobby figures at 1920×1080.** Inspect opening-bid labels and amounts;
  reflow or shorten labels if they collide while retaining the figures.

- [ ] **P2 — Externalize remaining finance rules and player copy.** Move authored campaign, finance,
  valuation, auction, rental, and tutorial constants/text into typed assets with semantic
  validation. Have quotes and transaction execution consume the same values.

- [ ] **P2 — Extract cohesive screen and auction responsibilities.** Split oversized functions in
  `src/app.rs`, `src/screens/portfolio_widgets.rs`, `src/sim/auction_sim.rs`, and `src/ui/mod.rs` as
  those areas change; narrow the crate-wide `too_many_arguments` allowance in `src/lib.rs`.

## Desktop resolution

- [ ] **P2 - Verify and fix the actual 1920x1080 client area.** Check the default
  window with a fresh profile and no size overrides. The reference is 1264x681. Check for a capture override before changing startup behavior.
  Correct any mismatch while preserving saved choices and smaller viewports.
  Repeat the hidden capture for `title` at 1920x1080, confirm the PNG
  dimensions and check Settings, gameplay layout and pointer alignment.
