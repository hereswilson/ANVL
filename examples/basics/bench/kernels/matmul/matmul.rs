// Naive N x N integer matrix product over flat arrays; returns the sum of the
// product's entries.
use std::hint::black_box;

fn lcg(seed: u64) -> u64 {
    (seed * 1103515245 + 12345) % 2147483648
}

fn main() {
    let n: usize = black_box({{N}});
    let mut a = vec![0u64; n * n];
    let mut b = vec![0u64; n * n];
    let mut seed: u64 = 9;
    for i in 0..n * n {
        seed = lcg(seed);
        a[i] = seed % 10;
        seed = lcg(seed);
        b[i] = seed % 10;
    }
    let mut total: u64 = 0;
    for row in 0..n {
        for col in 0..n {
            let mut cell = 0u64;
            for k in 0..n {
                cell += a[row * n + k] * b[k * n + col];
            }
            total += cell;
        }
    }
    println!("{}", total);
}
