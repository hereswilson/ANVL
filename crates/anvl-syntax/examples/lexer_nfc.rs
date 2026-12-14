//! Derive the ANVL normalizer's Unicode data using only the pinned bootstrap API.
#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt::Write;
use unicode_normalization::char::{canonical_combining_class, compose, decompose_canonical};

// Fixed-width, big-endian digits at ASCII 0x30..=0x70, skipping backslash.
// Tables remain plain ASCII literals that the value reader can borrow.
fn pack(output: &mut String, value: u32, width: u32) {
    assert!(value < (1 << (6 * width)));
    for shift in (0..width).rev() {
        let digit = ((value >> (6 * shift)) & 63) as u8;
        let byte = b'0' + digit;
        output.push(char::from(byte + u8::from(byte >= b'\\')));
    }
}

fn tables() -> String {
    assert_eq!(unicode_normalization::UNICODE_VERSION, (17, 0, 0));
    let mut classes = String::new();
    let mut previous = 0;
    let mut keys = String::new();
    let mut parts = String::new();
    let mut pairs = BTreeMap::new();
    let mut decomposition = Vec::new();
    for c in '\0'..=char::MAX {
        let class = canonical_combining_class(c);
        if class != previous {
            pack(&mut classes, c.into(), 3);
            pack(&mut classes, class.into(), 2);
            previous = class;
        }
        if ('\u{ac00}'..='\u{d7a3}').contains(&c) {
            continue; // Hangul is algorithmic.
        }
        decomposition.clear();
        decompose_canonical(c, |part| decomposition.push(part));
        if decomposition == [c] {
            continue;
        }
        pack(&mut keys, c.into(), 3);
        pack(&mut keys, (parts.len() / 3).try_into().unwrap(), 2);
        // Rebuild the allowed pairs in canonical order. Using compose here
        // keeps exclusions and singleton mappings out of the inverse table.
        let mut first = decomposition[0];
        pack(&mut parts, first.into(), 3);
        for &second in &decomposition[1..] {
            pack(&mut parts, second.into(), 3);
            if let Some(joined) = compose(first, second) {
                pairs.insert((first, second), joined);
                first = joined;
            } else {
                first = second;
            }
        }
    }
    let mut joins = String::new();
    for ((first, second), joined) in pairs {
        for scalar in [first, second, joined] {
            pack(&mut joins, scalar.into(), 3);
        }
    }
    let mut source = String::new();
    for (name, data) in [
        ("classes", classes),
        ("keys", keys),
        ("parts", parts),
        ("joins", joins),
    ] {
        writeln!(source, "fn nfc_{name}() -> text {{ \"{data}\" }}").unwrap();
    }
    source
}

fn main() {
    print!("{}", tables());
}

#[test]
fn bootstrap_normalizer_uses_the_pinned_tables() {
    let source = include_str!("../../../examples/bootstrap/nfc.anvl");
    assert!(
        source.ends_with(&tables()),
        "refresh the NFC data with cargo run --locked -p anvl-syntax --example lexer_nfc"
    );
}
