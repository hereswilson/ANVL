//! The ANVL collections that `--std` appends to a program file, and where to
//! report an error that falls inside them.
use crate::{CompilationDiagnostic, compile_source_for_process_exit_with_workers};
use anvl_runtime::TargetPointerWidth;
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_spec::TokenKind as T;
use anvl_syntax::{LexLimits, LexicalItem, LexicalKind::Token, NormalizedValue, SourceText, lex};
use std::{collections::BTreeMap, num::NonZeroUsize, path::Path};

/// Each file, named by its path in the ANVL repository.
const FILES: [(&str, &str); 3] = [
    (
        "library/vec.anvl",
        include_str!("../../../library/vec.anvl"),
    ),
    (
        "library/map.anvl",
        include_str!("../../../library/map.anvl"),
    ),
    (
        "library/string_builder.anvl",
        include_str!("../../../library/string_builder.anvl"),
    ),
];

/// Append declarations so application spans and the module header stay intact.
pub fn append(program: &mut Vec<u8>) {
    for (_, text) in FILES {
        program.push(b'\n');
        program.extend_from_slice(text.as_bytes());
    }
}

/// Whether the library has a public declaration with this name.
pub(crate) fn declares(name: &str) -> bool {
    let mut lines = FILES.iter().flat_map(|(_, text)| text.lines());
    lines.any(|line| {
        let declared = ["pub fn ", "pub struct "];
        let mut declared = declared.iter().filter_map(|start| line.strip_prefix(start));
        let rest = declared.next().and_then(|rest| rest.strip_prefix(name));
        rest.is_some_and(|rest| !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
    })
}

/// Move an error that lies past the program's own text to where its reader can
/// act on it. Returns the text and path of the file it now belongs to.
///
/// The library compiles on its own, so the program always has a part in these.
pub fn relocate<'a>(
    program: &'a [u8],
    path: &'a Path,
    issue: &mut CompilationDiagnostic,
) -> (&'a [u8], &'a Path) {
    let Some((file, text, offset)) = locate(program.len(), issue.offset) else {
        return (program, path);
    };
    // The parser only finds fault here when the program ends too early.
    if issue.code.starts_with('P')
        && let Some(own) = syntax_error(program)
    {
        *issue = own;
        return (program, path);
    }
    if let Some((declared, message)) = name_clash(program, file, text, issue.code, offset) {
        issue.code = "N2002";
        issue.offset = declared;
        issue.message = message;
        return (program, path);
    }
    issue.offset = offset;
    (text.as_bytes(), Path::new(file))
}

/// The library file that holds an offset past a program of the given length,
/// with its text and the offset inside it.
pub fn locate(program: usize, offset: usize) -> Option<(&'static str, &'static str, usize)> {
    let mut start = program;
    FILES.into_iter().find_map(|(file, text)| {
        start += 1; // The line break before each file.
        let inside = offset.checked_sub(start);
        start += text.len();
        Some((file, text, inside.filter(|at| *at <= text.len())?))
    })
}

/// The syntax error that the program also has without the library.
fn syntax_error(program: &[u8]) -> Option<CompilationDiagnostic> {
    let mut issue = None;
    let _ = compile_source_for_process_exit_with_workers(
        program,
        TargetPointerWidth::W64,
        &mut AdmissionBudget::new(AdmissionLimits::new(1, 1, 1)?),
        &mut issue,
        NonZeroUsize::MIN,
    );
    issue.filter(|issue: &CompilationDiagnostic| issue.code.starts_with('P'))
}

/// The program's declaration of a name that the library also uses near an
/// error, as its offset and a message for the reader.
fn name_clash(
    program: &[u8],
    file: &str,
    text: &str,
    code: &str,
    offset: usize,
) -> Option<(usize, String)> {
    // These follow from how the program uses the library, not from its names.
    if matches!(code, "T3007" | "T3009" | "CLI0001") {
        return None;
    }
    let (program, library) = (tokens(program), tokens(text.as_bytes()));
    let declared = declarations(&program);
    // The offset can lie in the blanks before the token at fault.
    let offset = library
        .iter()
        .map(|item| item.span.start)
        .find(|start| *start >= offset)?;
    let (used, name, at) = library
        .array_windows::<3>()
        .filter(|[before, ..]| !matches!(before.kind, Token(T::Dot | T::PathSeparator)))
        .filter_map(|[_, item, _]| {
            let name = identifier(item)?;
            Some((item.span.start, name, *declared.get(name)?))
        })
        // N2002 marks the binding whose name clashes. Other errors come after a
        // name that meant the program's declaration, not the library's own.
        .min_by_key(|(used, ..)| {
            let unlikely = if code == "N2002" {
                *used < offset
            } else {
                *used > offset
            };
            (unlikely, used.abs_diff(offset))
        })?;
    let place = SourceText::new(text).position(used).ok()?.human();
    let distinct = (1..).map(|n| format!("{name}_{n}")).find(|distinct| {
        let mut items = program.iter().chain(&library);
        items.all(|item| identifier(item) != Some(distinct))
    })?;
    Some((
        at,
        format!(
            "`{name}` is also a name in {file}:{}:{}, which --std adds to this file. Choose a distinct name, for example `{distinct}`.",
            place.line, place.column
        ),
    ))
}

fn tokens(text: &[u8]) -> Vec<LexicalItem> {
    let Ok(lexed) = lex(&SourceText::new(text), LexLimits::new(text.len())) else {
        return Vec::new();
    };
    let items = lexed.items().iter();
    items
        .filter(|item| matches!(item.kind, Token(_)))
        .cloned()
        .collect()
}

/// An identifier's normalized spelling.
fn identifier(item: &LexicalItem) -> Option<&str> {
    match &item.value {
        Some(NormalizedValue::Identifier(name)) => Some(name),
        _ => None,
    }
}

/// The names a program declares or imports, with their offsets.
fn declarations(program: &[LexicalItem]) -> BTreeMap<&str, usize> {
    let mut names = BTreeMap::new();
    let mut import = false;
    for [before, item, after] in program.array_windows() {
        import = match before.kind {
            Token(T::KwUse) => true,
            Token(T::Semicolon) => false,
            _ => import,
        };
        let declares = match before.kind {
            Token(T::KwFn | T::KwStruct | T::KwEnum | T::KwType | T::KwConst) => true,
            // The local name of an import comes last, as in `use a::{b, c as d};`.
            _ => import && matches!(after.kind, Token(T::Comma | T::RightBrace | T::Semicolon)),
        };
        if declares && let Some(name) = identifier(item) {
            names.entry(name).or_insert(item.span.start);
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_without_a_clash_names_the_library_file_and_its_own_offset() {
        let program = b"module main;\nfn main() -> u8 { 1_u8 }";
        let path = Path::new("app.anvl");
        let mut joined = program.to_vec();
        append(&mut joined);
        let joined = std::str::from_utf8(&joined).unwrap();
        let issue = |code, offset| CompilationDiagnostic {
            code,
            file: 0,
            offset,
            message: "too much".into(),
        };
        for (file, declaration) in [
            ("library/vec.anvl", "// A branch caches its size."),
            ("library/vec.anvl", "pub fn vec_set<T>"),
            ("library/map.anvl", "// AVL tree."),
            ("library/map.anvl", "pub fn map_get<K, V>"),
            ("library/string_builder.anvl", "// Newest chunk first."),
            ("library/string_builder.anvl", "pub fn builder_finish("),
        ] {
            for code in ["T3007", "T3009"] {
                let mut issue = issue(code, joined.find(declaration).unwrap());
                let (text, found) = relocate(program, path, &mut issue);
                assert_eq!(found, Path::new(file));
                assert!(text[issue.offset..].starts_with(declaration.as_bytes()));
                assert_eq!((issue.code, &*issue.message), (code, "too much"));
            }
        }
        for offset in [0, program.len()] {
            let mut issue = issue("T3009", offset);
            assert_eq!(relocate(program, path, &mut issue), (&program[..], path));
            assert_eq!(issue.offset, offset);
        }
    }
}
