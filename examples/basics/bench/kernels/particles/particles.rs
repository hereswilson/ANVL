// P particles with signed positions and velocities bouncing inside a
// 10,000 x 10,000 box for S steps: records in arrays, signed arithmetic.
use std::hint::black_box;

#[derive(Clone, Copy)]
struct Particle { x: i64, y: i64, vx: i64, vy: i64 }

fn next(seed: i64) -> i64 {
    (seed * 1103515245 + 12345) % 2147483648
}

fn main() {
    let count: usize = black_box({{P}});
    let steps: u64 = black_box({{S}});
    let mut ps = vec![Particle { x: 0, y: 0, vx: 0, vy: 0 }; count];
    let mut seed: i64 = 5;
    for p in ps.iter_mut() {
        seed = next(seed); let x = seed % 10000;
        seed = next(seed); let y = seed % 10000;
        seed = next(seed); let vx = seed % 41 - 20;
        seed = next(seed); let vy = seed % 41 - 20;
        *p = Particle { x, y, vx, vy };
    }
    for _ in 0..steps {
        for p in ps.iter_mut() {
            p.x += p.vx;
            p.y += p.vy;
            if p.x < 0 { p.x = -p.x; p.vx = -p.vx; }
            if p.x > 10000 { p.x = 20000 - p.x; p.vx = -p.vx; }
            if p.y < 0 { p.y = -p.y; p.vy = -p.vy; }
            if p.y > 10000 { p.y = 20000 - p.y; p.vy = -p.vy; }
        }
    }
    let checksum: i64 = ps.iter().map(|p| p.x * 3 + p.y).sum();
    println!("{}", checksum);
}
