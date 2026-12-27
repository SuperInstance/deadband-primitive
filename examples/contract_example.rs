// Compile-verified copy of the CONTRACT.md example.
fn main() {
    use deadband_primitive::Deadband;
    let mut gate = Deadband::new(0.5);
    assert!(gate.push(0, 1.0).is_some()); // first sample always emits
    assert!(gate.push(1, 1.2).is_none()); // moved < width: silent
    assert!(gate.push(2, 1.6).is_some()); // moved >= width from last emitted
    assert!(gate.receipt().verify()); // events <= 1 + TV/width
}
