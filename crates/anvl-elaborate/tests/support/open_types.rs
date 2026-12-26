//! Programs with `_` in the type of a variable, for the Rust checker and the one written in
//! ANVL. The answers are worked out by hand.
const DECLARED: &str = "struct G<T> { one: T, two: Option<T>, }
struct Q<A, B> { a: A, b: B, }
enum W<T> { Here, There(T), Both { x: T, y: T, }, }
type M<T> = Option<T>;
fn same<T>(take x: T) -> T !{} { take x }
fn none<T>() -> Option<T> !{} { Option::None }
fn first<A, B>(take a: A, b: B) -> A !{} { take a }
fn plus(n: u32) -> u32 !{panic} { n + 1 }
fn calm(n: u32) -> u32 !{} { n }
fn risky(n: u8) -> Result<u8, text> !{} { if n == 0 { Result::Err(\"zero\") } else { Result::Ok(n) } }
";

/// The body of `main`, and what it gives.
pub const RIGHT: &[(&str, &str)] = &[
    (
        "let a: Option<_> = Option::Some(5_u32); match a { Option::Some(n) => n, Option::None => 0, }",
        "5",
    ),
    ("let c: _ = 5_u32; c", "5"),
    (
        "let a: Result<_, text> = Result::Ok(7_u32); match a { Result::Ok(n) => n, Result::Err(_) => 0, }",
        "7",
    ),
    (
        "let a: Result<u8, _> = Result::Err(9_u32); match a { Result::Ok(_) => 0, Result::Err(n) => n, }",
        "9",
    ),
    ("let a: (_, u8) = (3_u32, 1); match a { (n, _) => n, }", "3"),
    ("let a: [_; 2] = [4_u32, 5]; a[1]", "5"),
    (
        "let a: [Option<_>; 2] = [Option::Some(4_u32), Option::None]; match a[0] { Option::Some(n) => n, _ => 0, }",
        "4",
    ),
    ("let a: Box<_> = box(6_u32); unbox(take a)", "6"),
    (
        "let a: G<_> = G { one: 8_u32, two: Option::None }; a.one",
        "8",
    ),
    (
        "let a: G<_> = G { two: Option::Some(8_u32), one: 1 }; a.one",
        "1",
    ),
    ("let a: Q<_, u8> = Q { a: 2_u32, b: 3 }; a.a", "2"),
    (
        "let a: W<_> = W::There(3_u32); match a { W::There(n) => n, _ => 0, }",
        "3",
    ),
    (
        "let a: W<_> = W::Both { x: 3_u32, y: 4 }; match a { W::Both { x, y } => y, _ => 0, }",
        "4",
    ),
    (
        "let a: M<_> = Option::Some(5_u32); match a { Option::Some(n) => n, _ => 0, }",
        "5",
    ),
    (
        "let a: Option<_> = same(Option::Some(5_u32)); match a { Option::Some(n) => n, _ => 0, }",
        "5",
    ),
    (
        "let a: Option<_> = first(Option::Some(5_u32), true); match a { Option::Some(n) => n, _ => 0, }",
        "5",
    ),
    (
        "let a: Option<_> = if true { Option::Some(5_u32) } else { Option::None }; match a { Option::Some(n) => n, _ => 0, }",
        "5",
    ),
    (
        "let a: Option<_> = match 1_u8 { 0 => { return 1; }, 1 => Option::Some(5_u32), _ => Option::None, }; match a { Option::Some(n) => n, _ => 0, }",
        "5",
    ),
    (
        "var n = 0_u32; let a: Option<_> = loop { if n == 3 { break Option::Some(n); }; if n > 5 { break Option::None; }; n = n + 1; }; match a { Option::Some(m) => m, _ => 0, }",
        "3",
    ),
    ("let f: fn(u32) -> _ !{panic} = plus; f(4)", "5"),
    ("let f: fn(_) -> u32 !{panic} = calm; f(4)", "4"),
    ("let f: fn(take u32) -> _ !{} = same; f(4)", "4"),
    (
        "let a: Option<Option<_>> = Option::Some(Option::Some(5_u32)); match a { Option::Some(Option::Some(n)) => n, _ => 0, }",
        "5",
    ),
    (
        "let a: _ = Option::Some(5_u32); match a { Option::Some(n) => n, _ => 0, }",
        "5",
    ),
    (
        "var a: Option<_> = Option::Some(1_u32); a = Option::None; a = Option::Some(2); match a { Option::Some(n) => n, _ => 0, }",
        "2",
    ),
    (
        "let a: Result<_, text> = risky(3); match a { Result::Ok(n) => u32(n), _ => 0, }",
        "3",
    ),
    (
        "let a: (_, _) = (1_u32, 2_u8); match a { (n, _) => n, }",
        "1",
    ),
    (
        "let a: Option<_> = { let b = 5_u32; Option::Some(b) }; match a { Option::Some(n) => n, _ => 0, }",
        "5",
    ),
    ("let a: Option<_> = { return 9; }; 1", "9"),
    ("let a: [_; 3] = [7_u32; 3]; a[2]", "7"),
    (
        "let a: Result<_, _> = risky(3); match a { Result::Ok(n) => u32(n), _ => 0, }",
        "3",
    ),
    ("let n = 5_u32; let a: [_; 2] = [0, n]; a[0] + a[1]", "5"),
    (
        "let a: Option<(_, bool)> = Option::Some((5_u32, true)); match a { Option::Some((n, _)) => n, _ => 0, }",
        "5",
    ),
];

/// The body of `main`, the code of its mistake and the text that is wrong.
pub const WRONG: &[(&str, &str, &str)] = &[
    ("let b: Option<_> = 5_u32; 1", "T3001", "5_u32"),
    (
        "let b: Option<_> = Option::None; 1",
        "T3004",
        "Option::None",
    ),
    (
        "let b: Result<_, text> = Result::Err(5_u32); 1",
        "T3001",
        "5_u32",
    ),
    (
        "let b: Result<_, text> = Result::Err(\"a\"); 1",
        "T3004",
        "Result::Err(\"a\")",
    ),
    ("let b: (_, u8) = (1, true); 1", "T3001", "true"),
    ("let b: (_, u8) = (1, 2, 3); 1", "T3001", "(1, 2, 3)"),
    ("let b: [_; 3] = [1, 2]; 1", "T3001", "[1, 2]"),
    ("let b: [_; 2] = [1_u8, true]; 1", "T3001", "true"),
    ("let b: Box<_> = 5_u32; 1", "T3001", "5_u32"),
    (
        "let b: G<_> = G { one: 1_u8, two: Option::Some(true) }; 1",
        "T3001",
        "true",
    ),
    (
        "let b: G<_> = Q { a: 1, b: 2 }; 1",
        "T3001",
        "Q { a: 1, b: 2 }",
    ),
    ("let b: W<_> = W::Here; 1", "T3004", "W::Here"),
    (
        "let b: Option<_> = if true { Option::Some(1_u8) } else { Option::Some(true) }; 1",
        "T3001",
        "true",
    ),
    ("let b: Option<_> = none(); 1", "T3004", "none()"),
    ("let b: Option<_> = same(5_u32); 1", "T3001", "5_u32"),
    ("let f: fn(u32) -> _ !{} = plus; 1", "E5001", "plus"),
    ("let f: fn(_) -> bool !{} = calm; 1", "T3001", "calm"),
    ("let f: fn(_) -> _ !{} = none; 1", "T3001", "none"),
    (
        "let b: Option<_> = match 1_u8 { 0 => Option::Some(1_u8), _ => Option::Some(2_u16), }; 1",
        "T3003",
        "2_u16",
    ),
    (
        "let b: Option<_> = Option::Some(1_u8); let c: Option<u16> = b; 1",
        "T3001",
        "b",
    ),
    (
        "var b: Option<_> = Option::Some(1_u8); b = Option::Some(true); 1",
        "T3001",
        "true",
    ),
    ("let b: Option<_> = nobody; 1", "N2001", "nobody"),
    ("let b: Nobody<_> = 1; 1", "N2001", "Nobody"),
    ("let b: Option<_, _> = 1; 1", "T3001", "Option"),
    (
        "let b: G<_> = G { one: 1_u8 }; 1",
        "T3001",
        "G { one: 1_u8 }",
    ),
    ("let b: _ = Option::None; 1", "T3004", "Option::None"),
    ("let b: Result<_, u8> = risky(1); 1", "T3001", "risky(1)"),
    ("let b: [_; 2] = [1_u8; 3]; 1", "T3001", "[1_u8; 3]"),
    ("let b: Option<_> = loop { break 5; }; 1", "T3002", "5"),
];

pub fn program(body: &str) -> String {
    format!("{DECLARED}fn main() -> u32 !{{alloc, panic}} {{ {body} }}\n")
}
