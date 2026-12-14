//! Regenerate the two data lines in unicode_xid from the bootstrap's Unicode pin.
#![forbid(unsafe_code)]

use std::fmt::Write;

fn table() -> String {
    assert_eq!(unicode_ident::UNICODE_VERSION, (17, 0, 0));
    let mut edges = String::new();
    let mut classes = String::from("-");
    let mut previous = '-';
    for c in '\u{80}'..=char::MAX {
        let class = if unicode_ident::is_xid_start(c) {
            's'
        } else if unicode_ident::is_xid_continue(c) {
            'c'
        } else {
            '-'
        };
        if class != previous {
            write!(edges, "{}", c.escape_unicode()).unwrap();
            classes.push(class);
            previous = class;
        }
    }
    format!("    let edges = \"{edges}\";\n    let classes = \"{classes}\";")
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
