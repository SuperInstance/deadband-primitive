//! Deadband / hysteresis as a provable primitive.
//!
//! A deadband filter emits an event only when the signal has moved at least
//! `width` from the last emitted value. **No-chatter theorem**: for any input
//! sequence, #events ≤ 1 + TV/width, where TV is the total variation
//! Σ|x_{t+1}−x_t| of the input. Proof: between consecutive events the signal
//! travels ≥ width, so those travels sum (telescoping against TV) to ≤ TV.
//! Corollaries: noise bounded in amplitude < width/2 around a constant emits
//! **zero** events after the first; a signal with Lipschitz constant L sampled
//! for time T emits ≤ 1 + LT/width events. The bound is emitted as a
//! checkable receipt ([`Receipt::verify`]) alongside the events.
//!
//! Uniqueness (SCOUTING.md second lane, crates.io verified 2026-12-27):
//! `hysteresis` 10k dl last 2023; pieces exist, the composition — filter +
//! proved event bound + receipt — did not.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Event { pub index: usize, pub value: f64 }

/// Deadband filter with width > 0.
#[derive(Clone, Debug)]
pub struct Deadband { width: f64, last_emitted: Option<f64>, events: u64, total_variation: f64, prev: Option<f64> }
impl Deadband {
    pub fn new(width: f64) -> Self {
        assert!(width > 0.0 && width.is_finite());
        Self { width, last_emitted: None, events: 0, total_variation: 0.0, prev: None }
    }
    /// Feed one sample; returns an event iff |x − last_emitted| ≥ width
    /// (first sample always emits).
    pub fn push(&mut self, index: usize, x: f64) -> Option<Event> {
        if let Some(p) = self.prev { self.total_variation += (x - p).abs(); }
        self.prev = Some(x);
        match self.last_emitted {
            None => { self.last_emitted = Some(x); self.events += 1; Some(Event { index, value: x }) }
            Some(last) if (x - last).abs() >= self.width => {
                self.last_emitted = Some(x); self.events += 1; Some(Event { index, value: x })
            }
            _ => None,
        }
    }
    pub fn width(&self) -> f64 { self.width }
    pub fn receipt(&self) -> Receipt {
        Receipt { width: self.width, events: self.events, total_variation: self.total_variation }
    }
}

/// Checkable no-chatter receipt: events ≤ 1 + TV/width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Receipt { pub width: f64, pub events: u64, pub total_variation: f64 }
impl Receipt {
    pub fn bound(&self) -> f64 { 1.0 + self.total_variation / self.width }
    pub fn verify(&self) -> bool { (self.events as f64) <= self.bound() + 1e-9 }
}

/// Two-threshold hysteresis switch (Schmitt trigger): output flips only on
/// crossing the far threshold, so input noise of amplitude < (hi−lo)/2
/// around either rail cannot chatter it. Same TV bound with width = hi−lo.
#[derive(Clone, Debug)]
pub struct Schmitt { lo: f64, hi: f64, state: bool, flips: u64, total_variation: f64, prev: Option<f64> }
impl Schmitt {
    pub fn new(lo: f64, hi: f64) -> Self { assert!(lo < hi); Self { lo, hi, state: false, flips: 0, total_variation: 0.0, prev: None } }
    pub fn push(&mut self, x: f64) -> bool {
        if let Some(p) = self.prev { self.total_variation += (x - p).abs(); }
        self.prev = Some(x);
        if !self.state && x >= self.hi { self.state = true; self.flips += 1; }
        else if self.state && x <= self.lo { self.state = false; self.flips += 1; }
        self.state
    }
    pub fn receipt(&self) -> Receipt {
        Receipt { width: self.hi - self.lo, events: self.flips, total_variation: self.total_variation }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Rng(u64);
    impl Rng { fn next(&mut self) -> f64 { let mut x=self.0; x^=x<<13; x^=x>>7; x^=x<<17; self.0=x; (x%1_000_000) as f64/1_000_000.0 } }
    #[test]
    fn adversarial_noise_zero_chatter() {
        // noise amplitude < width/2 around constant: exactly 1 event
        let mut rng = Rng(3);
        let mut db = Deadband::new(1.0);
        let mut events = 0;
        for i in 0..100_000 {
            let x = 5.0 + (rng.next() - 0.5) * 0.98; // amplitude 0.49 < 0.5
            if db.push(i, x).is_some() { events += 1; }
        }
        assert_eq!(events, 1);
        assert!(db.receipt().verify());
    }
    #[test]
    fn bound_holds_under_adversarial_walks() {
        for seed in 0..50u64 {
            let mut rng = Rng(1000 + seed);
            let width = 0.1 + rng.next();
            let mut db = Deadband::new(width);
            let mut x = 0.0;
            for i in 0..20_000 {
                // adversarial: jumps sized to try to force events cheaply
                x += (rng.next() - 0.5) * 3.0 * width;
                db.push(i, x);
            }
            assert!(db.receipt().verify(), "seed {seed}: {:?}", db.receipt());
        }
    }
    #[test]
    fn schmitt_no_chatter_and_bound() {
        let mut rng = Rng(8);
        let mut s = Schmitt::new(0.4, 0.6);
        for _ in 0..50_000 { s.push(0.5 + (rng.next() - 0.5) * 0.18); } // never reaches rails
        assert_eq!(s.receipt().events, 0);
        // ramp up/down: exactly 2 flips per cycle
        let mut s2 = Schmitt::new(0.4, 0.6);
        for c in 0..10 { for i in 0..=100 { s2.push(i as f64 / 100.0); } for i in (0..=100).rev() { s2.push(i as f64 / 100.0); } let _ = c; }
        assert_eq!(s2.receipt().events, 20);
        assert!(s2.receipt().verify());
    }
    #[test]
    fn reconstruction_error_bounded_by_width() {
        // held value is always within width of true signal
        let mut rng = Rng(11);
        let mut db = Deadband::new(0.25);
        let mut held = 0.0; let mut x = 0.0;
        for i in 0..50_000 {
            x += (rng.next() - 0.5) * 0.1;
            if let Some(e) = db.push(i, x) { held = e.value; }
            assert!((x - held).abs() < 0.25 + 1e-12);
        }
    }
}
