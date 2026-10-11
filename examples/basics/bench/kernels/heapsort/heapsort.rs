// In-place heapsort of N pseudo-random values; verifies order and returns a
// position-weighted checksum (weights cycle 1..1000).
use std::hint::black_box;

fn sift_down(xs: &mut [u64], start: usize, end: usize) {
    let mut root = start;
    loop {
        let child = root * 2 + 1;
        if child > end { break; }
        let mut largest = root;
        if xs[largest] < xs[child] { largest = child; }
        if child + 1 <= end && xs[largest] < xs[child + 1] { largest = child + 1; }
        if largest == root { break; }
        xs.swap(root, largest);
        root = largest;
    }
}

fn main() {
    let n: usize = black_box({{N}});
    let mut xs = vec![0u64; n];
    let mut seed: u64 = 42;
    for x in xs.iter_mut() {
        seed = (seed * 1103515245 + 12345) % 2147483648;
        *x = seed;
    }
    let mut start = (n - 2) / 2;
    loop {
        sift_down(&mut xs, start, n - 1);
        if start == 0 { break; }
        start -= 1;
    }
    let mut end = n - 1;
    while end > 0 {
        xs.swap(end, 0);
        end -= 1;
        sift_down(&mut xs, 0, end);
    }
    let mut checksum: u64 = 0;
    let mut weight: u64 = 1;
    for p in 0..n {
        if p > 0 && xs[p - 1] > xs[p] { println!("0"); return; }
        checksum += xs[p] * weight;
        weight = if weight == 1000 { 1 } else { weight + 1 };
    }
    println!("{}", checksum);
}
