# deadband-primitive

**Thesis.** Deadband/hysteresis should be a provable primitive, not a tuned hack. Emit only when the signal moved ≥width from the last emitted value, and you get a theorem: **#events ≤ 1 + TV/width** (TV = total variation Σ|x_{t+1}−x_t|), because between events the signal travels ≥width and those travels telescope against TV. Corollaries: noise of amplitude <width/2 around a constant emits zero events after the first; held-value reconstruction error <width always. Every run emits a checkable `Receipt`.

## Theory
- `Deadband`: first sample emits; then |x−last_emitted|≥width.
- `Schmitt`: two-threshold switch; flips obey the same bound with width=hi−lo; noise not reaching the far rail cannot chatter it.
- Receipt verification is O(1) arithmetic anyone can redo.

## Worked example (measured, ProArt + Thor identical)
```
100k samples sin + small noise, width 0.5: 96 events, TV=475.9, bound 1+TV/width=952.8, receipt verifies. Adversarial: 100k noise samples amplitude <width/2 around constant -> exactly 1 event; bound holds on 50 adversarial walks x 20k steps.
```
Tests: 100k adversarial noise samples (amplitude 0.49·width… <width/2) → exactly 1 event; bound holds over 50 adversarial random walks; Schmitt ramp = exactly 2 flips/cycle; reconstruction error <width over 50k steps.

## Limitations
Bound is in terms of input TV (a signal with infinite TV gets a vacuous bound — correctly); no adaptive width; f64 samples.

## Uniqueness
SCOUTING.md second lane (crates.io verified 2026-12-27): `hysteresis` 10k dl, last 2023; pieces exist, the composition — filter + proved event bound + receipt — did not.

## Synergy
No-chatter primitive for fleet telemetry/agent loops (deadband is a core Casey vocabulary term); pairs with anytime-valid drift monitors. Siblings in multivalued-logic README.

## Not this? Look next

- Need hysteresis in a *control loop* with dynamics/stability analysis? This crate is only the emit-on-move primitive (`Deadband`, `Schmitt`) with an event-count theorem; it models no plant.
- Need statistical drift detection (is the mean changing?) rather than movement gating? Use [anytime-valid](https://github.com/SuperInstance/anytime-valid). Deadband bounds #events ≤ 1 + TV/width; it tests no hypothesis.
- Need compression of the emitted stream? Events are `(index, value)` pairs; coding them is [entropy-codec](https://github.com/SuperInstance/entropy-codec)'s job. A signal with infinite total variation gets a vacuous bound — correctly.

## Goes with

Recipe: noisy sensor → `Deadband` (width > 2×noise amplitude ⇒ zero spurious events after the first) → sparse events → [anytime-valid](https://github.com/SuperInstance/anytime-valid) e-process for drift, or [conservation-core](https://github.com/SuperInstance/conservation-core) `Ledger` if events move a conserved budget. Every run's `Receipt` (width, events, total_variation) is O(1)-checkable by the receiver.

## Help improve / expand

- Adaptive width with a stated invariant (bound must survive adaptation or be restated): done when adversarial-walk tests still verify receipts.
- Multi-channel deadband (vector norm vs per-coordinate): state which TV the bound uses; test both.
- A trace where events exceed 1 + TV/width falsifies the theorem — submit the trace.

MIT. Zero dependencies.
