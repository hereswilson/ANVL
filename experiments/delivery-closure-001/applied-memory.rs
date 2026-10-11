#![forbid(unsafe_code)]
use std::collections::BTreeSet;
use std::io::{self, Write};

fn main() {
    println!("ready");
    io::stdout().flush().unwrap();
    let mut line = String::new();
    io::stdin().read_line(&mut line).unwrap();
    let count: usize = line.trim().parse().unwrap();
    assert!(count <= 65_536);
    let mut applied = BTreeSet::<String>::new();
    for ordinal in 0..count {
        assert!(applied.insert(format!("sha256:{ordinal:064x}")));
    }
    assert_eq!(applied.len(), count);
    let bytes: usize = applied.iter().map(String::len).sum();
    assert_eq!(bytes, count * 71);
    println!("{count} {bytes}");
    io::stdout().flush().unwrap();
    line.clear();
    io::stdin().read_line(&mut line).unwrap();
    // Keep the collection live across the parent's external memory observation.
    assert_eq!(std::hint::black_box(&applied).len(), count);
}
