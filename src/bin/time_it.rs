use std::time::Instant;

fn calculate() -> u32 {
    let mut total: u32 = 0;
    for _ in 0..100_000_000 {
        total += 1;
    }
    total
}

fn main() {
    let now = Instant::now();
    let total = calculate();
    let elapsed = now.elapsed();

    dbg!(total);
    println!("That took: {:?}", elapsed);

    // cargo run --release --bin time_it
}
