//! Name resolution in ANVL: declare.anvl lists what each file declares and
//! imports, then resolve.anvl connects the files. Expected answers come from
//! hand-worked files, the frozen resolver cases, and generated files whose
//! facts are known as they are written. The Rust resolver must agree as well.
use super::{
    BUILDER, LEXER, LITERALS, NAMES, NFC, PARSER, PLACES, RECOVER, TARGET, VALUES, budget, measure,
    run, run_with_limits, whole_source_limits,
};
use anvl_elaborate::{Compilation, ModuleSource, compile_modules_for_process_exit_with_workers};
use anvl_resolve::{ModuleInput, ResolveLimits, ResolvedGraph, resolve_graph};
use anvl_syntax::{LexLimits, ParseLimits, Parsed, SourceText, TreeLimits, lex, parse};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    num::NonZeroUsize,
};

const DECLARE: &[u8] = include_bytes!("../../../../examples/bootstrap/declare.anvl");
const RESOLVE: &[u8] = include_bytes!("../../../../examples/bootstrap/resolve.anvl");
pub(super) const LINES: ModuleSource = ModuleSource {
    path: "lines",
    bytes: include_bytes!("../../../../examples/bootstrap/lines.anvl"),
};
const MAP: ModuleSource = ModuleSource {
    path: "map",
    bytes: include_bytes!("../../../../library/map.anvl"),
};
const VEC: ModuleSource = ModuleSource {
    path: "vec",
    bytes: include_bytes!("../../../../library/vec.anvl"),
};

struct Resolver {
    declare: Compilation<()>,
    resolve: Compilation<()>,
}

impl Resolver {
    fn new() -> Self {
        let compile = |main, modules: &[ModuleSource]| {
            compile_modules_for_process_exit_with_workers(
                main,
                modules,
                TARGET,
                &mut budget(),
                &mut None,
                NonZeroUsize::MIN,
            )
            .unwrap()
        };
        Self {
            declare: compile(DECLARE, &[LEXER, PARSER, NFC, BUILDER]),
            resolve: compile(RESOLVE, &[LEXER, LINES, MAP, BUILDER]),
        }
    }

    fn declare(&self, source: &str) -> String {
        run(&self.declare, source, 0)
    }

    fn resolve(&self, facts: &str) -> String {
        run(&self.resolve, facts, 0)
    }

    /// Run both steps on `(package, path, source)` files.
    fn files(&self, files: &[(&str, &str, &str)]) -> String {
        let mut facts = String::new();
        for (package, path, source) in files {
            writeln!(facts, "file {package} {path}").unwrap();
            // The command line prints a line break after each result.
            facts.push_str(&self.declare(source));
            facts.push('\n');
        }
        self.resolve(&facts)
    }
}

fn parsed(source: &str) -> Parsed {
    let text = SourceText::new(source.as_bytes());
    let lexed = lex(&text, LexLimits::new(source.len())).unwrap();
    let tree = TreeLimits::new(source.len(), 1_000_000, 512);
    let limits = ParseLimits::new(2_000_000, 500_000, 256, tree);
    parse(&text, &lexed, limits).unwrap()
}

fn rust(files: &[(&str, &str, &str)]) -> ResolvedGraph {
    let parsed: Vec<_> = files.iter().map(|(_, _, source)| parsed(source)).collect();
    let inputs: Vec<_> = std::iter::zip(files, &parsed)
        .map(|((package, path, _), parsed)| ModuleInput::new(package, path, parsed))
        .collect();
    let most = 10_000_000;
    resolve_graph(
        &inputs,
        ResolveLimits::new(most, most, most, most, most, most),
    )
    .unwrap()
}

/// The Rust result in the ANVL format. Rust diagnostics omit the package.
/// N2006 needs the Unicode confusables table, which ANVL does not have yet.
fn expected(graph: &ResolvedGraph) -> (Vec<String>, BTreeSet<String>) {
    let mut declared = BTreeMap::new();
    for module in graph.modules() {
        for symbol in module.symbols() {
            let (package, path) = (module.package_id(), module.module_path());
            let name = format!("{package} {path} {}", symbol.normalized_name());
            declared.insert(symbol.id(), name);
        }
    }
    let access = |public| if public { "pub" } else { "priv" };
    let mut names = BTreeSet::new();
    for module in graph.modules() {
        let place = format!("name {} {}", module.package_id(), module.module_path());
        let mut exported = BTreeSet::new();
        for symbol in module.symbols() {
            let (name, public) = (symbol.normalized_name(), symbol.is_public());
            let line = format!(
                "{place} {name} {} {}",
                access(public),
                declared[symbol.id()]
            );
            exported.extend(public.then(|| line.clone()));
            assert!(names.insert(line));
        }
        for binding in module.bindings() {
            let (name, public) = (binding.normalized_name(), binding.is_public());
            let target = &declared[binding.target_id()];
            let line = format!("{place} {name} {} {target}", access(public));
            exported.extend(public.then(|| line.clone()));
            assert!(names.insert(line));
        }
        // Public names are exactly the exports, so comparing names covers both.
        let exports = module.exports().iter().map(|export| {
            let target = &declared[export.target_id()];
            format!("{place} {} pub {target}", export.normalized_name())
        });
        assert_eq!(exports.collect::<BTreeSet<_>>(), exported);
    }
    let diagnostics = graph
        .diagnostics()
        .iter()
        .filter(|found| found.code() != "N2006")
        .map(|found| {
            let (path, span) = (found.module_path(), found.span());
            format!("{} {path} {} {}", found.code(), span.start, span.end)
        })
        .collect();
    (diagnostics, names)
}

/// Split an ANVL result, dropping each diagnostic's package.
fn split(output: &str) -> (Vec<String>, BTreeSet<String>) {
    let mut diagnostics = Vec::new();
    let mut names = Vec::new();
    for line in output.lines() {
        if line.starts_with("name ") {
            names.push(line.to_owned());
        } else {
            assert!(names.is_empty(), "diagnostics come first: {output}");
            let mut words: Vec<_> = line.split(' ').collect();
            words.remove(1);
            diagnostics.push(words.join(" "));
        }
    }
    assert!(names.is_sorted(), "{output}");
    let count = names.len();
    let names = BTreeSet::from_iter(names);
    assert_eq!(names.len(), count, "a name is listed once: {output}");
    (diagnostics, names)
}

#[test]
fn facts_match_hand_worked_ranges() {
    // A range starts where the previous token ended, so it includes the
    // spaces and comments before the name. The accent below is a separate
    // character in the source and joins its letter in the fact.
    let source = concat!(
        "// lead\nmodule  main ; // tail\n\n",
        "  /* c */ use a::b::{x, /* k */ y as  z , };\n",
        "\tpub use  q::w as r;\nuse q :: v;\n // d\n",
        "pub /*p*/ fn  fo\u{301}o<T, U>(a: T) -> u8 !{} { 1_u8 }\n",
        "struct S { a: u8, }\n",
        "enum E { A, B(u8, fn(u8) -> u8 !{panic}), C { x: u8, }, A, }\n",
        "fn S() -> u8 { 1_u8 }\n",
    );
    let resolver = Resolver::new();
    assert_eq!(
        resolver.declare(source),
        "module main 0 22\n\
         use a::b x x priv 53 54\n\
         use a::b y z priv 55 71\n\
         use q w r pub 76 97\n\
         use q v v priv 97 109\n\
         fn f\u{f3}o pub 2 128 135\n\
         struct S priv 0 173 175\n\
         enum E priv 0 191 193\n\
         variant A 195 197\n\
         variant B 198 200\n\
         variant C 228 230\n\
         variant A 242 244\n\
         fn S priv 0 250 252\n"
    );
    for (source, facts) in [
        ("", ""),
        ("use a;", "use - a a priv 0 6\n"),
        ("use a::b::c as d;", "use a::b c d priv 0 17\n"),
        ("pub use a::{b,};", "use a b b pub 12 13\n"),
        (
            "type N<T,> = Vec<Vec<T>>; const K: u8 = 1_u8;",
            "type N priv 1 4 6\nconst K priv 0 31 33\n",
        ),
        // The error is the end of the first token that cannot follow.
        ("fn f() -> u8 { 1_u8 }\nuse a::b;", "error 25"),
        ("module a", "error 8"),
        ("use a::b::{};", "error 12"),
        // Unfinished files, and a typed hole, which a build refuses.
        ("use a::{b", "error 9"),
        ("enum E { A,", "error 11"),
        ("fn f<T", "error 6"),
        ("const K: u8 = 1_u8", "error 18"),
        ("fn f() -> u8 { ?todo }", "A7001 14 16"),
        ("enum E { A }", "error 12"),
    ] {
        assert_eq!(resolver.declare(source), facts, "{source}");
    }
}

#[test]
fn imports_follow_the_naming_rules() {
    let resolver = Resolver::new();
    let shapes = "module shapes;\npub struct Rect {}\nstruct Secret {}\n";
    for (rule, files, wanted) in [
        (
            "each failure has its own code",
            vec![
                ("p", "shapes", shapes),
                (
                    "p",
                    "main",
                    "use shapes::Rect;\nuse shapes::Secret;\nuse shapes::Gone;\nuse x;\n",
                ),
            ],
            "N2005 p main 17 37\nN2001 p main 37 55\nN2001 p main 55 62\n\
             name p main Rect priv p shapes Rect\n\
             name p shapes Rect pub p shapes Rect\n\
             name p shapes Secret priv p shapes Secret\n",
        ),
        (
            "re-exports keep the original declaration, in any file order",
            vec![
                ("p", "a", "pub use b::Y as X;"),
                ("p", "b", "pub use c::Z as Y;"),
                ("p", "c", "pub enum Z {}"),
            ],
            "name p a X pub p c Z\nname p b Y pub p c Z\nname p c Z pub p c Z\n",
        ),
        (
            "a cycle without a declaration is unresolved",
            vec![
                ("p", "a", "pub use b::X;"),
                ("p", "b", "pub use a::X;"),
                ("p", "c", "use a::X;"),
            ],
            "N2001 p a 0 13\nN2001 p b 0 13\nN2001 p c 0 9\n",
        ),
        (
            "a private import is not visible elsewhere",
            vec![
                ("p", "a", "pub struct X {}"),
                ("p", "b", "use a::X;"),
                ("p", "c", "use b::X;"),
            ],
            "N2001 p c 0 9\nname p a X pub p a X\nname p b X priv p a X\n",
        ),
        (
            "a module can rename its own private name but not publish it",
            vec![(
                "p",
                "a",
                "use a::X as Y; pub use a::Y as Z; pub use a::X as W; struct X {}",
            )],
            "N2005 p a 14 33\nN2005 p a 33 52\n\
             name p a X priv p a X\nname p a Y priv p a X\n",
        ),
        (
            "a public declaration can be published through a private import",
            vec![
                ("p", "a", "pub struct X {}"),
                ("p", "b", "use a::X as Y; pub use b::Y as Z;"),
                ("p", "c", "pub use b::Z;"),
            ],
            "name p a X pub p a X\nname p b Y priv p a X\n\
             name p b Z pub p a X\nname p c Z pub p a X\n",
        ),
        (
            "another module's private import is missing, or private if its declaration is",
            vec![
                ("p", "a", "pub struct X {}"),
                ("p", "b", "use a::X; use b::P as Q; struct P {}"),
                ("p", "c", "pub use b::X; pub use b::Q;"),
            ],
            "N2001 p c 0 13\nN2005 p c 13 27\n\
             name p a X pub p a X\nname p b P priv p b P\n\
             name p b Q priv p b P\nname p b X priv p a X\n",
        ),
        (
            "one local name cannot be imported twice, even for the same target",
            vec![
                ("p", "a", "pub struct X {}"),
                ("p", "b", "use a::X; use a::X; use a::X;"),
                // The conflicting import is unusable from other modules too.
                ("p", "c", "use b::X;"),
            ],
            "N2003 p b 9 19\nN2001 p c 0 9\nname p a X pub p a X\n",
        ),
        (
            "a declaration conflicts with an import of its name",
            vec![
                ("p", "a", "pub struct X {}"),
                ("p", "b", "use a::X; pub struct X {}"),
                ("p", "c", "use b::X;"),
            ],
            "N2002 p b 20 22\nname p a X pub p a X\n\
             name p b X pub p b X\nname p c X priv p b X\n",
        ),
        (
            "the first of two declarations or variants keeps the name",
            vec![(
                "p",
                "a",
                // The second E is dropped, so its repeated B is not reported.
                "enum E { A, A, } fn E() -> u8 { 1_u8 } pub enum E { B, B, } enum F { B, }",
            )],
            "N2002 p a 11 13\nN2002 p a 19 21\nN2002 p a 47 49\n\
             name p a E priv p a E\nname p a F priv p a F\n",
        ),
        (
            "the importer's package comes first, then a single other package",
            vec![
                ("p", "a", "struct X {}"),
                ("q", "a", "pub struct X {}"),
                ("s", "a", "pub struct X {}"),
                ("q", "b", "pub struct Y {}"),
                ("p", "main", "use a::X; use b::Y;"),
                ("r", "main", "use a::X;"),
            ],
            // p's own private X wins over the public ones. r sees three.
            "N2001 r main 0 9\nN2005 p main 0 9\n\
             name p a X priv p a X\nname p main Y priv q b Y\n\
             name q a X pub q a X\nname q b Y pub q b Y\nname s a X pub s a X\n",
        ),
        (
            "the same mistake in two packages is reported for both",
            vec![("p", "a", "use gone::X;"), ("q", "a", "use gone::X;")],
            "N2001 p a 0 12\nN2001 q a 0 12\n",
        ),
        (
            "a module declaration must match the supplied path",
            vec![("p", "a", " module b;"), ("p", "c::d", "module c :: d;")],
            "N2004 p a 0 10\n",
        ),
        (
            "names are compared after normalization",
            vec![
                ("p", "a", "pub struct \u{e9} {}"),
                ("p", "b", "use a::e\u{301} as x;"),
                // One module path in two spellings, so the later import is reported.
                ("p", "c", "use \u{e9}::X; use e\u{301}::X;"),
            ],
            "N2003 p c 10 22\n\
             name p a \u{e9} pub p a \u{e9}\nname p b x priv p a \u{e9}\n",
        ),
    ] {
        assert_eq!(resolver.files(&files), wanted, "{rule}");
        let mut reversed = files.clone();
        reversed.reverse();
        assert_eq!(resolver.files(&reversed), wanted, "{rule}, files reversed");
        assert_eq!(expected(&rust(&files)), split(wanted), "{rule}, in Rust");
    }
    for (facts, refused) in [
        ("file p a\nfile p b\nerror 7", "rejected p b"),
        ("file p a\nfile p b\nCLI0001 48 49\n", "rejected p b"),
        (
            "file p a\nfile p b\nrefused 13804 13805 large\n",
            "rejected p b",
        ),
        (
            "file p a\nfile p b\nA7001 14 16\nfile p a\n",
            "rejected p b",
        ),
        ("file p a\nfile q a\nfile p a\n", "duplicate p a"),
    ] {
        assert_eq!(resolver.resolve(facts), refused);
    }
}

#[test]
fn frozen_resolver_cases_match() {
    let hex = |value: &serde_json::Value| {
        let digits = value.as_str().unwrap().as_bytes();
        let bytes = digits
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap());
        String::from_utf8(bytes.collect()).unwrap()
    };
    let text = |value: &serde_json::Value| value.as_str().unwrap().to_owned();
    let resolver = Resolver::new();
    let mut warnings = 0;
    for case in [
        include_str!("../../../../conformance/cases/resolver/diagnostics.json"),
        include_str!("../../../../conformance/cases/resolver/fixed-point.json"),
        include_str!("../../../../conformance/cases/resolver/imports.json"),
        include_str!("../../../../conformance/cases/resolver/package-instance-module-key.json"),
        include_str!("../../../../conformance/cases/resolver/symbols.json"),
    ] {
        let case: serde_json::Value = serde_json::from_str(case).unwrap();
        let files: Vec<_> = case["modules"]
            .as_array()
            .unwrap()
            .iter()
            .map(|module| {
                let source = hex(&module["source_hex"]);
                (
                    hex(&module["package_id_hex"]),
                    text(&module["module_path"]),
                    source,
                )
            })
            .collect();
        let files: Vec<_> = files
            .iter()
            .map(|(package, path, source)| (&**package, &**path, &**source))
            .collect();

        let modules = case["expected"]["modules"].as_array().unwrap();
        let place = |module: &serde_json::Value| {
            format!(
                "{} {}",
                text(&module["package_id"]),
                text(&module["module_path"])
            )
        };
        let mut declared = BTreeMap::new();
        for module in modules {
            for symbol in module["symbols"].as_array().unwrap() {
                let name = format!("{} {}", place(module), text(&symbol["normalized_name"]));
                declared.insert(text(&symbol["id"]), name);
            }
        }
        let mut names = BTreeSet::new();
        for module in modules {
            for (list, id) in [("symbols", "id"), ("bindings", "target_id")] {
                for name in module[list].as_array().unwrap() {
                    names.insert(format!(
                        "name {} {} {} {}",
                        place(module),
                        text(&name["normalized_name"]),
                        if name["public"].as_bool().unwrap() {
                            "pub"
                        } else {
                            "priv"
                        },
                        declared[&text(&name[id])],
                    ));
                }
            }
        }
        let mut diagnostics = Vec::new();
        for found in case["expected"]["diagnostics"].as_array().unwrap() {
            if found["severity"] == "warning" {
                assert_eq!(found["code"], "N2006");
                warnings += 1;
                continue;
            }
            let (code, path) = (text(&found["code"]), text(&found["module_path"]));
            diagnostics.push(format!("{code} {path} {} {}", found["start"], found["end"]));
        }
        let output = resolver.files(&files);
        assert_eq!(split(&output), (diagnostics, names), "{}", case["id"]);
    }
    assert_eq!(warnings, 1, "the one frozen result that ANVL leaves out");
}

/// A repeatable source of choices (SplitMix64).
struct Pick(u64);

impl Pick {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        usize::try_from((z ^ (z >> 31)) % n as u64).unwrap()
    }

    fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }

    fn of<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.below(items.len())]
    }
}

/// Write a file one token at a time. Ranges follow from what was written, so
/// the facts do not come from either resolver.
struct Writer<'a> {
    pick: &'a mut Pick,
    /// Names other modules may be able to import, as (module, name).
    offered: &'a mut Vec<(&'static str, String)>,
    path: &'static str,
    source: String,
    facts: String,
}

impl Writer<'_> {
    fn token(&mut self, text: &str) -> (usize, usize) {
        let start = self.source.len();
        let gaps = [" ", "\n", " /* } use */ ", "\r\n// ; \u{e9}\n\t"];
        if self.pick.one_in(4) {
            self.source.push_str(self.pick.of(&gaps));
        } else {
            self.source.push(' ');
        }
        self.source.push_str(text);
        (start, self.source.len())
    }

    fn tokens(&mut self, text: &str) -> (usize, usize) {
        let ranges: Vec<_> = text.split(' ').map(|text| self.token(text)).collect();
        (ranges[0].0, ranges[ranges.len() - 1].1)
    }

    /// Write a name, sometimes with its accent as a separate character.
    fn name(&mut self, name: &str) -> (usize, usize) {
        let apart = self.pick.one_in(2);
        self.token(&name.replace('\u{e9}', if apart { "e\u{301}" } else { "\u{e9}" }))
    }

    fn any_name(&mut self) -> String {
        self.pick.of(&["X", "Y", "Z", "w", "\u{e9}t"]).to_owned()
    }

    /// Write one imported name and return its local name. Two in three local
    /// names are new, so that not every module has a conflict.
    fn imported(&mut self, name: &str, access: &str) -> String {
        self.name(name);
        let local = match self.pick.below(6) {
            0 => name.to_owned(),
            1 => {
                self.token("as");
                let local = self.any_name();
                self.name(&local);
                local
            }
            _ => {
                self.token("as");
                let local = format!("n{}", self.source.len());
                self.name(&local);
                local
            }
        };
        if access == "pub" || self.pick.one_in(4) {
            self.offered.push((self.path, local.clone()));
        }
        local
    }

    fn import(&mut self) {
        let start = self.source.len();
        let access = if self.pick.one_in(3) { "priv" } else { "pub" };
        if access == "pub" {
            self.token("pub");
        }
        self.token("use");
        // Most imports name something that this package offered recently.
        let aimed = !self.offered.is_empty() && !self.pick.one_in(4);
        let (module, mut name) = if aimed {
            let newest = self.offered.len() - 1 - self.pick.below(self.offered.len().min(6));
            self.offered[newest].clone()
        } else {
            (
                self.pick.of(&["a", "b", "c::d", "gone", "-"]),
                self.any_name(),
            )
        };
        if module != "-" {
            self.tokens(&module.replace("::", " :: "));
            self.token("::");
        }
        if module == "-" || self.pick.one_in(2) {
            let local = self.imported(&name, access);
            let end = self.token(";").1;
            writeln!(
                self.facts,
                "use {module} {name} {local} {access} {start} {end}"
            )
            .unwrap();
            return;
        }
        self.token("{");
        for _ in 0..=self.pick.below(2) {
            let start = self.source.len();
            let local = self.imported(&name, access);
            let end = self.source.len();
            writeln!(
                self.facts,
                "use {module} {name} {local} {access} {start} {end}"
            )
            .unwrap();
            self.token(",");
            name = self.any_name();
        }
        self.tokens("} ;");
    }

    /// Pass the name `ring` on from `next`, or declare it here.
    fn ring(&mut self, next: Option<&str>) {
        self.offered.push((self.path, "ring".to_owned()));
        let start = self.token("pub").0;
        if let Some(next) = next {
            self.token("use");
            self.tokens(&next.replace("::", " :: "));
            let end = self.tokens(":: ring ;").1;
            writeln!(self.facts, "use {next} ring ring pub {start} {end}").unwrap();
        } else {
            self.token("struct");
            let (start, end) = self.token("ring");
            writeln!(self.facts, "struct ring pub 0 {start} {end}").unwrap();
            self.tokens("{ }");
        }
    }

    fn declaration(&mut self) {
        let access = if self.pick.one_in(2) { "pub" } else { "priv" };
        if access == "pub" {
            self.token("pub");
        }
        let kind = self.pick.of(&["struct", "enum", "fn", "const", "type"]);
        self.token(kind);
        let name = self.any_name();
        let (start, end) = self.name(&name);
        if access == "pub" || self.pick.one_in(4) {
            self.offered.push((self.path, name.clone()));
        }
        let generics = if kind == "const" {
            0
        } else {
            self.pick.below(3)
        };
        if generics > 0 {
            self.tokens(["< T >", "< T , U , >"][generics - 1]);
        }
        writeln!(
            self.facts,
            "{kind} {name} {access} {generics} {start} {end}"
        )
        .unwrap();
        match kind {
            "struct" => self.tokens("{ X : fn ( u8 ) -> u8 !{} , }"),
            "fn" => self.tokens("( Y : u8 ) -> u8 !{panic} { let Z = { 1_u8 } ; Z }"),
            "const" => self.tokens(": u8 = 1_u8 ;"),
            "type" => self.tokens("= Vec<Vec<u8>> ;"),
            _ => {
                self.token("{");
                for _ in 0..self.pick.below(4) {
                    let name = self.any_name();
                    let (start, end) = self.name(&name);
                    writeln!(self.facts, "variant {name} {start} {end}").unwrap();
                    let payloads = [
                        ",",
                        "( w , fn ( Y ) -> X !{panic} ) ,",
                        "{ X : Z , w : Y , } ,",
                    ];
                    let payload = self.pick.of(&payloads);
                    self.tokens(payload);
                }
                self.token("}")
            }
        };
    }
}

struct Generated {
    package: String,
    path: &'static str,
    source: String,
    facts: String,
}

/// Few names make conflicts common. Half the packages also pass one name from
/// module to module, ending at a declaration or going round in a cycle.
fn generated(pick: &mut Pick) -> Vec<Generated> {
    let mut files = Vec::new();
    let packages = 1 + pick.below(2) + usize::from(pick.one_in(6));
    for package in 0..packages {
        let mut offered = Vec::new();
        let mut paths = vec!["a", "b", "c::d", "e"];
        paths.retain(|_| !pick.one_in(4));
        let (ring, cycle) = (pick.one_in(2), pick.one_in(2));
        for (index, path) in paths.iter().copied().enumerate() {
            let mut file = Writer {
                pick,
                offered: &mut offered,
                path,
                source: String::new(),
                facts: String::new(),
            };
            if !file.pick.one_in(3) {
                let declared = if file.pick.one_in(8) { "c" } else { path };
                let start = file.token("module").0;
                file.tokens(&declared.replace("::", " :: "));
                let end = file.token(";").1;
                writeln!(file.facts, "module {declared} {start} {end}").unwrap();
            }
            let next = match paths.get(index + 1) {
                None if cycle => Some(paths[0]),
                next => next.copied(),
            };
            if ring && next.is_some() {
                file.ring(next);
            }
            for _ in 0..file.pick.below(3) {
                file.import();
            }
            if ring && next.is_none() {
                file.ring(None);
            }
            for _ in 0..file.pick.below(3) {
                file.declaration();
            }
            let (source, facts) = (file.source, file.facts);
            files.push(Generated {
                package: format!("p{package}"),
                path,
                source,
                facts,
            });
        }
    }
    files
}

/// Count imports that resolve through other imports, and those whose path spans
/// modules and ends in a cycle. The cycle itself can lie within one module.
/// Only targets in the importer's own package are followed.
fn count_trails(files: &[Generated], names: &BTreeSet<String>, seen: &mut BTreeMap<String, usize>) {
    let mut targets = BTreeMap::new();
    for file in files {
        let lines: Vec<Vec<_>> = file
            .facts
            .lines()
            .map(|line| line.split(' ').collect())
            .collect();
        let local = |words: &Vec<&str>| match words[0] {
            "module" | "variant" => String::new(),
            "use" => words[3].to_owned(),
            _ => words[1].to_owned(),
        };
        for words in lines.iter().filter(|words| words[0] == "use") {
            if lines
                .iter()
                .filter(|other| local(other) == words[3])
                .count()
                == 1
            {
                let key = format!("{} {} {}", file.package, file.path, words[3]);
                targets.insert(key, format!("{} {} {}", file.package, words[1], words[2]));
            }
        }
    }
    for start in targets.keys() {
        let mut passed = vec![start];
        let mut at = &targets[start];
        while let Some((key, next)) = targets.get_key_value(at)
            && !passed.contains(&key)
        {
            passed.push(key);
            at = next;
        }
        let modules: BTreeSet<_> = passed
            .iter()
            .map(|key| key.rsplit_once(' ').unwrap().0)
            .collect();
        let bound = names
            .iter()
            .any(|line| line.starts_with(&format!("name {start} ")));
        for (kind, reached) in [
            ("one re-export", bound && passed.len() > 1),
            ("two re-exports", bound && passed.len() > 2),
            ("cycle", targets.contains_key(at) && modules.len() > 1),
        ] {
            *seen.entry(kind.into()).or_insert(0) += usize::from(reached);
        }
    }
}

/// Compare `graphs` generated graphs, and the facts of every tenth one.
fn check_generated(resolver: &Resolver, seed: u64, graphs: usize) -> BTreeMap<String, usize> {
    let mut pick = Pick(seed);
    let mut seen = BTreeMap::new();
    for graph in 0..graphs {
        let mut files = generated(&mut pick);
        let inputs: Vec<_> = files
            .iter()
            .map(|file| (&*file.package, file.path, &*file.source))
            .collect();
        let want = expected(&rust(&inputs));
        // File order must not matter. Check that on every third graph.
        for reversed in [false, true] {
            if reversed && graph % 3 != 0 {
                continue;
            }
            let mut facts = String::new();
            for file in &files {
                writeln!(facts, "file {} {}", file.package, file.path).unwrap();
                facts.push_str(&file.facts);
            }
            let found = split(&resolver.resolve(&facts));
            assert_eq!(found, want, "graph {graph}, reversed {reversed}:\n{facts}");
            files.reverse();
        }
        for file in files.iter().filter(|_| graph % 10 == 0) {
            let facts = resolver.declare(&file.source);
            assert_eq!(facts, file.facts, "graph {graph}:\n{}", file.source);
        }
        for line in &want.0 {
            *seen.entry(line[..5].to_owned()).or_insert(0) += 1;
        }
        count_trails(&files, &want.1, &mut seen);
        *seen.entry("names".into()).or_insert(0) += want.1.len();
    }
    seen
}

/// Check several seeds at once. The counts show that the generator still
/// reaches what it is meant to test.
fn check_seeds(seeds: std::ops::Range<u64>, graphs: usize) {
    let resolver = &Resolver::new();
    let mut seen = BTreeMap::<String, usize>::new();
    std::thread::scope(|scope| {
        let runs: Vec<_> = seeds
            .map(|seed| scope.spawn(move || check_generated(resolver, seed, graphs)))
            .collect();
        for run in runs {
            for (kind, count) in run.join().unwrap() {
                *seen.entry(kind).or_insert(0) += count;
            }
        }
    });
    println!("{seen:?}");
    for kind in [
        "N2001",
        "N2002",
        "N2003",
        "N2004",
        "N2005",
        "one re-export",
        "two re-exports",
        "cycle",
    ] {
        assert!(seen.get(kind).is_some_and(|count| *count >= 10), "{seen:?}");
    }
}

#[test]
fn generated_graphs_match_rust_and_known_facts() {
    check_seeds(0..4, 13);
}

#[test]
#[ignore = "many more generated graphs in two interpreters, run in release mode"]
fn many_generated_graphs_match_rust() {
    check_seeds(4..12, 150);
}

#[test]
#[ignore = "large graphs in both interpreters, run in release mode with --include-ignored"]
fn standalone_resolution_indexes_large_graphs() {
    let resolver = Resolver::new();
    let graph = |count: usize| {
        let mut facts = String::from("file p a\nfn X pub 0 7 9\nfile q a\n");
        for i in 2..count {
            writeln!(facts, "file p m{i}").unwrap();
        }
        facts
    };
    let costs = [512, 1024].map(|count| {
        let mut facts = graph(count);
        // Local a wins despite q's empty a. Only r has b. A third package sees a as ambiguous.
        facts.push_str("file p c\nuse a X X priv 0 9\nuse b Y Y priv 9 19\n");
        facts.push_str("file r b\nfn Y pub 0 7 9\nfile r c\nuse a X X priv 0 9\n");
        assert!(facts.len() <= 65_536);
        let (output, cost) = measure(&resolver.resolve, &facts, 0, whole_source_limits());
        assert_eq!(
            output,
            "N2001 r c 0 9\nname p a X pub p a X\nname p c X priv p a X\n\
             name p c Y priv r b Y\nname r b Y pub r b Y\n"
        );
        cost.transitions
    });
    // Allow logarithmic index growth. A scan of every preceding file nearly quadruples.
    assert!(costs[1] < 3 * costs[0], "{costs:?}");

    let duplicate = graph(1024) + "file p a\nerror 7\n";
    assert_eq!(
        run_with_limits(&resolver.resolve, &duplicate, 0, whole_source_limits()),
        "duplicate p a"
    );
}

#[test]
fn a_long_import_chain_is_not_rescanned() {
    let resolver = Resolver::new();
    let costs = [23, 47, 97].map(|size: usize| {
        // Stepping by three fifths of a prime scatters neighbouring links, so
        // scanning in name order, either way, meets few of them in sequence.
        let name = |link: usize| format!("n{:02}", link * (size * 3 / 5) % size);
        let mut facts = format!("file p a\nfn {} pub 0 0 1\n", name(0));
        let mut names = BTreeSet::from(["name p a n00 pub p a n00".to_owned()]);
        for link in 1..size {
            let (from, to) = (name(link - 1), name(link));
            writeln!(facts, "use a {from} {to} pub {link} {link}").unwrap();
            names.insert(format!("name p a {to} pub p a n00"));
        }
        let limits = whole_source_limits();
        let (output, costs) = measure(&resolver.resolve, &facts, 0, limits);
        assert_eq!(split(&output), (Vec::new(), names));
        costs.transitions
    });
    // Twice the imports may cost a little more than twice, because the names come out sorted.
    for pair in costs.windows(2) {
        assert!(pair[1] * 10 <= pair[0] * 26, "{costs:?}");
    }
}

#[test]
#[ignore = "whole-source runs in two interpreters, run in release mode with --include-ignored"]
fn resolver_connects_every_file_of_its_own_program() {
    let resolver = Resolver::new();
    let module = |path, bytes| ModuleSource { path, bytes };
    let modules = [
        LEXER,
        PARSER,
        NFC,
        LITERALS,
        LINES,
        BUILDER,
        MAP,
        VEC,
        module("values", VALUES),
        module("main", RECOVER),
        module("places", PLACES),
        module("names", NAMES),
        module("declare", DECLARE),
        module("resolve", RESOLVE),
    ];
    let files = modules.map(|module| {
        let source = std::str::from_utf8(module.bytes).unwrap();
        ("anvl", module.path, source)
    });
    let facts = std::thread::scope(|scope| {
        let runs = files.map(|(_, _, source)| {
            let declare = &resolver.declare;
            scope.spawn(move || run_with_limits(declare, source, 0, whole_source_limits()))
        });
        runs.map(|run| run.join().unwrap())
    });
    let mut input = String::new();
    for ((package, path, _), facts) in std::iter::zip(files, facts) {
        write!(input, "file {package} {path}\n{facts}").unwrap();
    }
    let output = run_with_limits(&resolver.resolve, &input, 0, whole_source_limits());
    assert_eq!(split(&output), expected(&rust(&files)));
    let (diagnostics, names) = split(&output);
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    for name in [
        "name anvl parser parse_file pub anvl parser parse_file",
        "name anvl declare parse_file priv anvl parser parse_file",
        "name anvl resolve Slots priv anvl resolve Slots",
        "name anvl resolve Map priv anvl map Map",
    ] {
        assert!(names.contains(name), "{name}");
    }
}
