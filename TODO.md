# Auction House Tycoon TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Separate drawing from auction and portfolio mutations.** Refactor mutating
  screen/widget methods under `src/screens/` and `src/app.rs` to return explicit intents, applied by
  one dispatcher. Preserve bidding timing, cancellation, and exactly one transaction per released
  input.

- [ ] **P1 — Complete the local campaign interaction path.** Use agent-controlled browser input for
  research, registration, RAISE/JUMP/WAIT, walk-away/pass-in negotiation, settlement, repairs, rent
  review, refinance/sale, and final results. Exercise both campaign success and week-24 failure; fix
  reproduced blockers and record outcomes.

- [ ] **P1 — Verify dense portfolio and recovery controls.** Exercise the eight-home fixture, page
  changes, selected-home recovery, Help reopening, and malformed/failed save paths at 1280x720 and
  1024x576. Confirm errors survive routine feedback expiry and dialogs consume their own releases.

- [ ] **P2 — Move retained legacy suites into `tests/`.** Use the existing library APIs, remove
  production test-module declarations, and consolidate only enduring data/algorithm/regression
  coverage.

- [ ] **P2 — Externalize remaining finance rules and player copy.** Move authored campaign, finance,
  valuation, auction, rental, and tutorial constants/text into typed assets with semantic
  validation. Have quotes and transaction execution consume the same values.

- [ ] **P2 — Extract cohesive screen and auction responsibilities.** Split oversized functions in
  `src/app.rs`, `src/screens/portfolio_widgets.rs`, `src/sim/auction_sim.rs`, and `src/ui/mod.rs` as
  those areas change; narrow the crate-wide `too_many_arguments` allowance in `src/lib.rs`.
