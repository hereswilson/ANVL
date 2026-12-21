/// Extract the two real kernel functions in dependency order, regardless of
/// their file order. Only the outer closing brace is at column zero.
pub fn functions(kernel: &str) -> [&str; 2] {
    ["fn valid_utf8(", "fn preflight("].map(|declaration| {
        let start = kernel.find(declaration).expect("missing kernel function");
        let body = &kernel[start..];
        let end = body.find("\n}").expect("unterminated kernel function");
        &body[..end + 2]
    })
}
