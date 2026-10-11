// Longest Collatz chain below N: tight integer loops and calls.
use std::hint::black_box;

fn chain_length(start: u64) -> u64 {
    let mut n = start;
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
    steps
}

fn main() {
    let limit: u64 = black_box({{N}});
    let (mut best_start, mut best_length) = (1u64, 0u64);
    let mut start = 1;
    while start < limit {
        let length = chain_length(start);
        if length > best_length {
            best_length = length;
            best_start = start;
        }
        start += 1;
    }
    println!("{}", best_start);
}
