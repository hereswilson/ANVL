//! Regenerate the data line in unicode_xid from the bootstrap's Unicode pin.
#![forbid(unsafe_code)]

fn edges() -> String {
    assert_eq!(unicode_ident::UNICODE_VERSION, (17, 0, 0));
    let mut data = String::new();
    let mut previous = 0;
    for c in '\u{80}'..=char::MAX {
        let class = if unicode_ident::is_xid_start(c) {
            2
        } else if unicode_ident::is_xid_continue(c) {
            1
        } else {
            0
        };
        if class != previous {
            // 21 scalar bits and two class bits fit in four NFC-style digits.
            let record = (u32::from(c) << 2) | class;
            for shift in [18, 12, 6, 0] {
                let byte = b'0' + ((record >> shift) & 63) as u8;
                data.push(char::from(byte + u8::from(byte >= b'\\')));
            }
            previous = class;
        }
    }
    data
}

fn table() -> String {
    format!("    let edges = \"{}\";", edges())
}

fn main() {
    println!("{}", table());
}

#[test]
fn bootstrap_classifier_uses_the_pinned_table() {
    let source = include_str!("../../../examples/bootstrap/lexer.anvl");
    assert!(
        source.contains(&table()),
        "refresh the XID data with cargo run --locked -p anvl-syntax --example lexer_xid"
    );
}

#[test]
fn every_non_ascii_scalar_matches_unicode_17() {
    // Expand runs sequentially, independently of the scanner's binary search.
    let data = edges();
    assert!(!data.is_empty() && data.len().is_multiple_of(4));
    let mut records = data
        .as_bytes()
        .chunks_exact(4)
        .map(|digits| {
            let value = digits.iter().fold(0_u32, |v, &byte| {
                let digit = match byte {
                    b'0'..=b'[' => byte - b'0',
                    b']'..=b'p' => byte - b'1',
                    _ => panic!("invalid XID digit"),
                };
                v * 64 + u32::from(digit)
            });
            (char::from_u32(value / 4).unwrap(), value % 4)
        })
        .peekable();
    let mut class = 0;
    for c in '\u{80}'..=char::MAX {
        if let Some((_, next)) = records.next_if(|&(edge, _)| edge == c) {
            assert_ne!(next, class);
            assert!(next <= 2);
            class = next;
        }
        assert_eq!(class == 2, unicode_ident::is_xid_start(c), "{c:?}");
        assert_eq!(class != 0, unicode_ident::is_xid_continue(c), "{c:?}");
    }
    assert!(records.next().is_none());
}
