// Recursive Fibonacci: function-call overhead.
use std::hint::black_box;

fn fib(n: u64) -> u64 {
    if n < 2 { n } else { fib(n - 1) + fib(n - 2) }
}

fn main() {
    let n: u64 = black_box({{N}});
    println!("{}", fib(n));
}
