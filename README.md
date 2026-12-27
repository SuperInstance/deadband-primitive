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

MIT. Zero dependencies.
