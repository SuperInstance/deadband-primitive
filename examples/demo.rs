use deadband_primitive::*;
fn main() {
    let mut db = Deadband::new(0.5);
    let mut events = 0;
    for i in 0..100_000 {
        let x = (i as f64 * 0.001).sin() + ((i * 2654435761usize) % 100) as f64 / 10000.0;
        if db.push(i, x).is_some() { events += 1; }
    }
    println!("events={events} receipt={:?} bound={:.1} verify={}", db.receipt(), db.receipt().bound(), db.receipt().verify());
}
