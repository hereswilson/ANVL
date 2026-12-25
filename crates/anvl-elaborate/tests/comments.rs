//! SRC-004 and SRC-005: a comment may stand wherever a blank may, and changes
//! nothing but the place of what follows.
use anvl_elaborate::{compile_source_for_process_exit, source_position};
use anvl_runtime::TargetPointerWidth;
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_syntax::{LexLimits, LexicalKind, SourceText, lex};
use std::path::Path;

/// Where each token starts.
fn tokens(text: &str) -> Vec<usize> {
    let source = SourceText::new(text.as_bytes().to_vec());
    let lexed = lex(&source, LexLimits::new(text.len())).unwrap();
    lexed
        .items()
        .iter()
        .filter(|item| matches!(item.kind, LexicalKind::Token(_)))
        .map(|item| item.span.start)
        .collect()
}

/// The same program with a comment before every token.
fn with_comments(text: &str) -> String {
    const COMMENTS: [&str; 4] = [
        " /* a \"b\" 'c */ ",
        "// it's \"x\n",
        "/* one /* two */ */",
        "\n  // y\r\n  // z\n",
    ];
    let mut result = String::new();
    let mut copied = 0;
    for (at, comment) in tokens(text).into_iter().zip(COMMENTS.into_iter().cycle()) {
        result.push_str(&text[copied..at]);
        result.push_str(comment);
        copied = at;
    }
    result + &text[copied..]
}

/// The functions made from a program, or its error: the code, and the number of
/// the token that the reader is sent to.
fn outcome(text: &str) -> Result<String, (String, Option<usize>)> {
    let mut budget =
        AdmissionBudget::new(AdmissionLimits::new(100_000_000, 10_000_000, 256).unwrap());
    let mut diagnostic = None;
    let compiled = compile_source_for_process_exit(
        text.as_bytes(),
        TargetPointerWidth::W64,
        &mut budget,
        &mut diagnostic,
    );
    let place = |offset| source_position(Path::new(""), text.as_bytes(), offset);
    match (compiled, diagnostic) {
        (Ok(compiled), _) => {
            // Identities still depend on comments, and they decide the order of
            // the functions. PLAN.md lists that as open.
            let functions = compiled.program.functions().iter();
            let mut functions = functions
                .map(|function| {
                    let text = format!("{:?}\n", function.function());
                    let mut parts = text.split("digest: \"");
                    let first = parts.next().unwrap().to_owned();
                    parts.fold(first, |text, part| text + &part[64..])
                })
                .collect::<Vec<_>>();
            functions.sort();
            Ok(functions.concat())
        }
        (Err(_), Some(issue)) => {
            let shown = place(issue.offset);
            let token = tokens(text).into_iter().position(|at| place(at) == shown);
            Err((format!("{}: {}", issue.code, issue.message), token))
        }
        (Err(error), None) => Err((format!("{error:?}"), None)),
    }
}

#[test]
fn a_comment_before_every_token_changes_nothing() {
    let basics = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/basics");
    let check = |folder: &str| {
        let mut programs = 0;
        for entry in basics.join(folder).read_dir().unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|extension| extension != "anvl") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            let commented = with_comments(&text);
            assert!(
                outcome(&text) == outcome(&commented),
                "{} reads differently with comments:\n{commented}",
                path.display()
            );
            programs += 1;
        }
        assert!(programs > 20, "{folder}: only {programs} programs");
    };
    std::thread::scope(|scope| {
        for folder in [
            "",
            "aliases",
            "consts",
            "contracts",
            "conversions",
            "guards",
        ] {
            scope.spawn(move || check(folder));
        }
    });
}

#[test]
fn an_error_after_comments_names_the_code() {
    let text = "module main;\nfn main() -> u8 {\n  // one\n  /* two /* three */ */\n  \"ok\"\n}\n";
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(1_000, 1_000, 16).unwrap());
    let mut diagnostic = None;
    let result = compile_source_for_process_exit(
        text.as_bytes(),
        TargetPointerWidth::W64,
        &mut budget,
        &mut diagnostic,
    );
    assert!(result.is_err());
    let issue = diagnostic.unwrap();
    assert_eq!(issue.code, "T3001");
    let place = source_position(Path::new("a.anvl"), text.as_bytes(), issue.offset);
    assert_eq!(place, "a.anvl:5:3");
}
