#![forbid(unsafe_code)]

use std::{collections::BTreeMap, env, process};

use anvl_spec::{SYNTAX_KINDS, TOKEN_KINDS, TRIVIA_KINDS, TokenKind, TriviaKind};
use anvl_syntax::{
    ByteSpan, GreenNode, GreenToken, LeafKind, LexicalItem, LexicalKind, NodeKind, SourceText,
    SyntaxElement, SyntaxNode, TreeBuilder, TreeError, TreeLimits,
};

fn main() {
    match inspect(env::args().skip(1)) {
        Ok(output) => println!("{output}"),
        Err(error) => {
            eprintln!("{error}");
            process::exit(2);
        }
    }
}

fn inspect(arguments: impl Iterator<Item = String>) -> Result<String, String> {
    let mut arguments = arguments.peekable();
    expect_argument(&mut arguments, "--scenario")?;
    let scenario = next_argument(&mut arguments, "scenario")?;
    let mut trees = BTreeMap::new();
    let mut errors = Vec::new();
    let mut assertions = Vec::new();
    let mut report_tree = None;

    while let Some(option) = arguments.next() {
        match option.as_str() {
            "--program" => run_program(&mut arguments, &mut trees, &mut errors)?,
            "--token-edit" => {
                apply_token_edit(&next_argument(&mut arguments, "token edit")?, &mut trees)?
            }
            "--node-edit" => {
                apply_node_edit(&next_argument(&mut arguments, "node edit")?, &mut trees)?
            }
            "--report" => report_tree = Some(next_argument(&mut arguments, "report tree")?),
            "--assert" => assertions.push(Assertion::parse(&next_argument(
                &mut arguments,
                "assertion",
            )?)?),
            _ => return Err(format!("unknown option: {option}")),
        }
    }

    let checks = assertions
        .iter()
        .map(|assertion| assertion.evaluate(&trees))
        .collect::<Result<Vec<_>, _>>()?;
    let mut report = match report_tree {
        Some(id) => Report::from_tree(
            SyntaxNode::new_root(tree(&trees, &id)?.green.clone()),
            checks,
        ),
        None if checks.is_empty() => Report::empty(),
        None => return Err("assertions require a report tree".into()),
    };
    report.errors = errors;
    Ok(report.to_json(&scenario))
}

#[derive(Clone)]
struct StoredTree {
    green: GreenNode,
    limits: TreeLimits,
}

fn run_program(
    arguments: &mut std::iter::Peekable<impl Iterator<Item = String>>,
    trees: &mut BTreeMap<String, StoredTree>,
    errors: &mut Vec<&'static str>,
) -> Result<(), String> {
    let id = next_argument(arguments, "program id")?;
    let limits = TreeLimits::new(
        parse_usize(&next_argument(arguments, "text limit")?)?,
        parse_usize(&next_argument(arguments, "element limit")?)?,
        parse_usize(&next_argument(arguments, "depth limit")?)?,
    );
    let expected_error = next_argument(arguments, "expected error")?;
    let expected_error = (!expected_error.is_empty()).then_some(expected_error);
    let mut builder = Some(TreeBuilder::new(limits));
    let mut root = None;
    let mut actual_error = None;

    loop {
        let option = next_argument(arguments, "program event or end")?;
        if option == "--end-program" {
            break;
        }
        if option != "--event" {
            return Err(format!("expected --event or --end-program, found {option}"));
        }
        let encoded = next_argument(arguments, "tree event")?;
        if actual_error.is_some() {
            continue;
        }
        if builder.is_none() {
            return Err(format!("program {id} has an event after finish_tree"));
        }
        match execute_event(builder.as_mut(), &encoded) {
            Ok(EventResult::Continue) => {}
            Ok(EventResult::Finish) => {
                let finished = builder
                    .take()
                    .ok_or("finish_tree may appear only once")?
                    .finish();
                match finished {
                    Ok(tree) => root = Some(tree),
                    Err(error) => actual_error = Some(error),
                }
            }
            Err(error) => actual_error = Some(error),
        }
    }

    match (expected_error, actual_error) {
        (Some(expected), Some(actual)) if expected == actual.as_str() => {
            errors.push(actual.as_str())
        }
        (Some(expected), Some(actual)) => {
            return Err(format!(
                "program {id} expected {expected}, received {actual}"
            ));
        }
        (Some(expected), None) => return Err(format!("program {id} expected {expected}")),
        (None, Some(actual)) => return Err(format!("program {id} failed: {actual}")),
        (None, None) => {
            let green = root.ok_or_else(|| format!("program {id} did not finish a tree"))?;
            if trees
                .insert(id.clone(), StoredTree { green, limits })
                .is_some()
            {
                return Err(format!("duplicate tree id: {id}"));
            }
        }
    }
    Ok(())
}

enum EventResult {
    Continue,
    Finish,
}

fn execute_event(
    builder: Option<&mut TreeBuilder>,
    encoded: &str,
) -> Result<EventResult, TreeError> {
    let fields = encoded.split('|').collect::<Vec<_>>();
    let Some(builder) = builder else {
        return Err(TreeError::InvalidChildIndex);
    };
    match fields.as_slice() {
        ["start", kind] => {
            builder.start_node(parse_node_kind(kind).map_err(|_| TreeError::InvalidChildIndex)?)
        }
        ["leaf", kind, name, text_hex] => {
            let text = decode_text(text_hex).map_err(|_| TreeError::InvalidLeafText)?;
            builder.leaf(
                parse_leaf_kind(kind, name).map_err(|_| TreeError::InvalidChildIndex)?,
                text,
            )
        }
        ["lexical", kind, name, source_hex, start, end] => {
            let source =
                SourceText::new(decode_hex(source_hex).map_err(|_| TreeError::InvalidLexicalSpan)?);
            let item = LexicalItem {
                kind: parse_lexical_kind(kind, name).map_err(|_| TreeError::InvalidLexicalSpan)?,
                span: ByteSpan {
                    start: start.parse().map_err(|_| TreeError::InvalidLexicalSpan)?,
                    end: end.parse().map_err(|_| TreeError::InvalidLexicalSpan)?,
                },
                value: None,
            };
            builder.lexical(&source, &item)
        }
        ["finish_node"] => builder.finish_node(),
        ["finish_tree"] => return Ok(EventResult::Finish),
        _ => return Err(TreeError::InvalidChildIndex),
    }?;
    Ok(EventResult::Continue)
}

fn apply_token_edit(encoded: &str, trees: &mut BTreeMap<String, StoredTree>) -> Result<(), String> {
    let fields = exact_fields::<6>(encoded)?;
    let source = tree(trees, fields[0])?.clone();
    let token = token_at(&source.green, fields[1])?;
    let replacement = GreenToken::new(
        parse_leaf_kind(fields[2], fields[3])?,
        decode_text(fields[4])?,
    )
    .map_err(|error| error.to_string())?;
    let green = token
        .replace_with(replacement, source.limits)
        .map_err(|error| error.to_string())?;
    insert_tree(
        trees,
        fields[5],
        StoredTree {
            green,
            limits: source.limits,
        },
    )
}

fn apply_node_edit(encoded: &str, trees: &mut BTreeMap<String, StoredTree>) -> Result<(), String> {
    let fields = exact_fields::<4>(encoded)?;
    let source = tree(trees, fields[0])?.clone();
    let replacement = tree(trees, fields[2])?.green.clone();
    let green = node_at(&source.green, fields[1])?
        .replace_with(replacement, source.limits)
        .map_err(|error| error.to_string())?;
    insert_tree(
        trees,
        fields[3],
        StoredTree {
            green,
            limits: source.limits,
        },
    )
}

fn insert_tree(
    trees: &mut BTreeMap<String, StoredTree>,
    id: &str,
    tree: StoredTree,
) -> Result<(), String> {
    if trees.insert(id.to_owned(), tree).is_some() {
        return Err(format!("duplicate tree id: {id}"));
    }
    Ok(())
}

struct Assertion {
    name: String,
    predicate: String,
    left_tree: String,
    left_path: String,
    right_tree: String,
    right_path: String,
    text_hex: String,
    other_text_hex: String,
}

impl Assertion {
    fn parse(encoded: &str) -> Result<Self, String> {
        let fields = exact_fields::<8>(encoded)?;
        Ok(Self {
            name: fields[0].to_owned(),
            predicate: fields[1].to_owned(),
            left_tree: fields[2].to_owned(),
            left_path: fields[3].to_owned(),
            right_tree: fields[4].to_owned(),
            right_path: fields[5].to_owned(),
            text_hex: fields[6].to_owned(),
            other_text_hex: fields[7].to_owned(),
        })
    }

    fn evaluate(&self, trees: &BTreeMap<String, StoredTree>) -> Result<Check, String> {
        let left = element_at(&tree(trees, &self.left_tree)?.green, &self.left_path)?;
        let passed = match self.predicate.as_str() {
            "text_eq" => encode_hex(left.text().as_bytes()) == self.text_hex,
            "width_eq" => left
                .clone()
                .into_node()
                .is_some_and(|node| node.green().text_len() == node.text().len()),
            "parent_id_eq" => {
                let right = node_at(&tree(trees, &self.right_tree)?.green, &self.right_path)?;
                left.parent()
                    .is_some_and(|parent| parent.id() == right.id())
            }
            "siblings_text_eq" => {
                let previous = left
                    .previous_sibling_or_token()
                    .map(|element| encode_hex(element.text().as_bytes()));
                let next = left
                    .next_sibling_or_token()
                    .map(|element| encode_hex(element.text().as_bytes()));
                previous.as_deref() == Some(self.text_hex.as_str())
                    && next.as_deref() == Some(self.other_text_hex.as_str())
            }
            "node_id_eq" | "node_id_ne" => {
                let left = left
                    .into_node()
                    .ok_or("left assertion target is not a node")?;
                let right = node_at(&tree(trees, &self.right_tree)?.green, &self.right_path)?;
                (left.id() == right.id()) == (self.predicate == "node_id_eq")
            }
            _ => return Err(format!("unknown assertion predicate: {}", self.predicate)),
        };
        Ok(Check::new(self.name.clone(), passed))
    }
}

fn tree<'a>(trees: &'a BTreeMap<String, StoredTree>, id: &str) -> Result<&'a StoredTree, String> {
    trees
        .get(id)
        .ok_or_else(|| format!("unknown tree id: {id}"))
}

fn element_at(green: &GreenNode, path: &str) -> Result<SyntaxElement, String> {
    let mut element = SyntaxElement::Node(SyntaxNode::new_root(green.clone()));
    if path.is_empty() {
        return Ok(element);
    }
    for part in path.split('/') {
        let index = parse_usize(part)?;
        let node = element.into_node().ok_or("tree path traverses a leaf")?;
        element = node
            .children_with_tokens()
            .nth(index)
            .ok_or_else(|| format!("tree path is out of bounds: {path}"))?;
    }
    Ok(element)
}

fn node_at(green: &GreenNode, path: &str) -> Result<SyntaxNode, String> {
    element_at(green, path)?
        .into_node()
        .ok_or_else(|| format!("tree path is not a node: {path}"))
}

fn token_at(green: &GreenNode, path: &str) -> Result<anvl_syntax::SyntaxToken, String> {
    element_at(green, path)?
        .into_token()
        .ok_or_else(|| format!("tree path is not a token: {path}"))
}

fn parse_node_kind(value: &str) -> Result<NodeKind, String> {
    if value == "error" {
        return Ok(NodeKind::Error);
    }
    SYNTAX_KINDS
        .iter()
        .copied()
        .find(|kind| kind.as_str() == value)
        .map(NodeKind::Syntax)
        .ok_or_else(|| format!("unknown node kind: {value}"))
}

fn parse_leaf_kind(kind: &str, name: &str) -> Result<LeafKind, String> {
    match kind {
        "token" => token_kind(name).map(LeafKind::Token),
        "trivia" => trivia_kind(name).map(LeafKind::Trivia),
        "missing" => token_kind(name).map(LeafKind::Missing),
        "skipped" => token_kind(name).map(LeafKind::Skipped),
        _ => Err(format!("unknown leaf kind: {kind}")),
    }
}

fn parse_lexical_kind(kind: &str, name: &str) -> Result<LexicalKind, String> {
    match kind {
        "token" => token_kind(name).map(LexicalKind::Token),
        "trivia" => trivia_kind(name).map(LexicalKind::Trivia),
        _ => Err(format!("unknown lexical kind: {kind}")),
    }
}

fn token_kind(value: &str) -> Result<TokenKind, String> {
    TOKEN_KINDS
        .iter()
        .copied()
        .find(|kind| kind.as_str() == value)
        .ok_or_else(|| format!("unknown token kind: {value}"))
}

fn trivia_kind(value: &str) -> Result<TriviaKind, String> {
    TRIVIA_KINDS
        .iter()
        .copied()
        .find(|kind| kind.as_str() == value)
        .ok_or_else(|| format!("unknown trivia kind: {value}"))
}

fn expect_argument(
    arguments: &mut impl Iterator<Item = String>,
    expected: &str,
) -> Result<(), String> {
    let actual = next_argument(arguments, expected)?;
    if actual != expected {
        return Err(format!("expected {expected}, found {actual}"));
    }
    Ok(())
}

fn next_argument(
    arguments: &mut impl Iterator<Item = String>,
    description: &str,
) -> Result<String, String> {
    arguments
        .next()
        .ok_or_else(|| format!("missing {description}"))
}

fn parse_usize(value: &str) -> Result<usize, String> {
    value
        .parse()
        .map_err(|_| format!("invalid non-negative integer: {value}"))
}

fn exact_fields<const N: usize>(value: &str) -> Result<[&str; N], String> {
    value
        .split('|')
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| format!("expected {N} pipe-delimited fields: {value}"))
}

fn decode_text(value: &str) -> Result<String, String> {
    String::from_utf8(decode_hex(value)?).map_err(|_| "tree text must be UTF-8".into())
}

fn decode_hex(value: &str) -> Result<Vec<u8>, String> {
    if !value.len().is_multiple_of(2) {
        return Err("hex input must contain complete bytes".into());
    }
    value
        .as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            let high = (pair[0] as char).to_digit(16).ok_or("invalid hex input")?;
            let low = (pair[1] as char).to_digit(16).ok_or("invalid hex input")?;
            Ok(((high << 4) | low) as u8)
        })
        .collect()
}

struct Report {
    text_hex: String,
    nodes: Vec<NodeRecord>,
    leaves: Vec<LeafRecord>,
    checks: Vec<Check>,
    errors: Vec<&'static str>,
}

impl Report {
    fn empty() -> Self {
        Self {
            text_hex: String::new(),
            nodes: Vec::new(),
            leaves: Vec::new(),
            checks: Vec::new(),
            errors: Vec::new(),
        }
    }

    fn from_tree(root: SyntaxNode, checks: Vec<Check>) -> Self {
        let text_hex = encode_hex(root.text().as_bytes());
        let mut report = Self {
            text_hex,
            nodes: Vec::new(),
            leaves: Vec::new(),
            checks,
            errors: Vec::new(),
        };
        let mut stack = vec![(SyntaxElement::Node(root), String::new(), None)];
        while let Some((element, path, parent)) = stack.pop() {
            match element {
                SyntaxElement::Node(node) => {
                    report.nodes.push(NodeRecord {
                        path: path.clone(),
                        kind: node_kind(node.kind()),
                        span: node.text_range(),
                        parent: parent.clone(),
                    });
                    let children = node.children_with_tokens().collect::<Vec<_>>();
                    for (index, child) in children.into_iter().enumerate().rev() {
                        let child_path = if path.is_empty() {
                            index.to_string()
                        } else {
                            format!("{path}/{index}")
                        };
                        stack.push((child, child_path, Some(path.clone())));
                    }
                }
                SyntaxElement::Token(token) => {
                    let (kind, name) = leaf_kind(token.leaf_kind());
                    report.leaves.push(LeafRecord {
                        path,
                        kind,
                        name,
                        span: token.text_range(),
                        text_hex: encode_hex(token.text().as_bytes()),
                    });
                }
            }
        }
        report
    }

    fn to_json(&self, scenario: &str) -> String {
        let nodes = self
            .nodes
            .iter()
            .map(NodeRecord::to_json)
            .collect::<Vec<_>>()
            .join(",");
        let leaves = self
            .leaves
            .iter()
            .map(LeafRecord::to_json)
            .collect::<Vec<_>>()
            .join(",");
        let checks = self
            .checks
            .iter()
            .map(Check::to_json)
            .collect::<Vec<_>>()
            .join(",");
        let errors = self
            .errors
            .iter()
            .map(|error| json_string(error))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{{\"scenario\":{},\"text_hex\":{},\"nodes\":[{nodes}],\"leaves\":[{leaves}],\"checks\":[{checks}],\"errors\":[{errors}]}}",
            json_string(scenario),
            json_string(&self.text_hex)
        )
    }
}

struct NodeRecord {
    path: String,
    kind: &'static str,
    span: ByteSpan,
    parent: Option<String>,
}

impl NodeRecord {
    fn to_json(&self) -> String {
        let parent = self
            .parent
            .as_ref()
            .map_or_else(|| "null".to_owned(), |parent| json_string(parent));
        format!(
            "{{\"path\":{},\"kind\":{},\"start\":{},\"end\":{},\"parent\":{parent}}}",
            json_string(&self.path),
            json_string(self.kind),
            self.span.start,
            self.span.end
        )
    }
}

struct LeafRecord {
    path: String,
    kind: &'static str,
    name: &'static str,
    span: ByteSpan,
    text_hex: String,
}

impl LeafRecord {
    fn to_json(&self) -> String {
        format!(
            "{{\"path\":{},\"kind\":{},\"name\":{},\"start\":{},\"end\":{},\"text_hex\":{}}}",
            json_string(&self.path),
            json_string(self.kind),
            json_string(self.name),
            self.span.start,
            self.span.end,
            json_string(&self.text_hex)
        )
    }
}

struct Check {
    name: String,
    passed: bool,
}

impl Check {
    fn new(name: impl Into<String>, passed: bool) -> Self {
        Self {
            name: name.into(),
            passed,
        }
    }

    fn to_json(&self) -> String {
        format!(
            "{{\"name\":{},\"passed\":{}}}",
            json_string(&self.name),
            self.passed
        )
    }
}

fn node_kind(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Syntax(kind) => kind.as_str(),
        NodeKind::Error => "error",
    }
}

fn leaf_kind(kind: LeafKind) -> (&'static str, &'static str) {
    match kind {
        LeafKind::Token(kind) => ("token", kind.as_str()),
        LeafKind::Trivia(kind) => ("trivia", kind.as_str()),
        LeafKind::Missing(kind) => ("missing", kind.as_str()),
        LeafKind::Skipped(kind) => ("skipped", kind.as_str()),
    }
}

fn json_string(value: &str) -> String {
    let mut output = String::with_capacity(value.len() + 2);
    output.push('"');
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character.is_control() => {
                output.push_str(&format!("\\u{:04x}", character as u32));
            }
            character => output.push(character),
        }
    }
    output.push('"');
    output
}

fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0f) as usize] as char);
    }
    output
}
