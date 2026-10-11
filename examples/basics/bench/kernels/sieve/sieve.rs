// Sieve of Eratosthenes: large array writes and branches.
use std::hint::black_box;

fn main() {
    let n: usize = black_box({{N}});
    let mut composite = vec![false; n];
    let mut count: u64 = 0;
    let mut i: usize = 2;
    while i < n {
        if !composite[i] {
            count += 1;
            let mut j = i * i;
            while j < n {
                composite[j] = true;
                j += i;
            }
        }
        i += 1;
    }
    println!("{}", count);
}
