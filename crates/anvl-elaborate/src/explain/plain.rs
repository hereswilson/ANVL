//! Find the plain number that gave a variable the wrong type.
//!
//! `let n = 0;` makes an `i32`. If `n` then meets an `i64`, the error stands
//! where they meet, and the fix belongs to the `let`.
use super::{Explained, range};
use anvl_spec::{SyntaxKind as S, TokenKind as T};
use anvl_syntax::{LeafKind, NodeKind, SyntaxNode, SyntaxToken};

impl Explained<'_> {
    /// What to write where the variable starts, if one is to blame.
    pub(super) fn plain_variable(&self) -> Option<String> {
        let (start, end) = range(self.issue.expression())?;
        let (start, end) = (self.position(start), self.position(end));
        let (expected, actual) = (self.expected()?, self.actual()?);
        let partner = self.partner(start, end).unwrap_or(start);
        // The code at fault has the variable, or what stands on its left.
        let inside = (start..end).map(|at| (at, &actual, &expected));
        let left = (partner..start).map(|at| (at, &expected, &actual));
        inside
            .chain(left)
            .find_map(|(at, has, wanted)| self.plain_start(at, has, wanted))
    }

    /// Where the operator or assignment begins that the code at fault ends.
    fn partner(&self, start: usize, end: usize) -> Option<usize> {
        let place = |node: &SyntaxNode| {
            let range = node.text_range();
            (self.position(range.start), self.position(range.end))
        };
        let mut node = self.tokens.get(start)?.parent();
        while place(&node).0 >= start && place(&node).1 <= end {
            node = node.parent()?;
        }
        matches!(
            syntax(&node)?,
            S::AssignmentStatement
                | S::Equality
                | S::Comparison
                | S::BitOr
                | S::BitXor
                | S::BitAnd
                | S::Additive
                | S::Multiplicative
        )
        .then(|| place(&node).0)
    }

    fn plain_start(&self, at: usize, has: &str, wanted: &str) -> Option<String> {
        let before = at.checked_sub(1).and_then(|before| self.kind(before));
        let variable = self.kind(at) == Some(T::Identifier)
            && !matches!(before, Some(T::Dot | T::PathSeparator))
            && !matches!(
                self.kind(at + 1),
                Some(T::LeftParen | T::PathSeparator | T::Colon)
            );
        if !variable {
            return None;
        }
        let name = self.tokens[at].text();
        let start = declaration(&self.tokens[at])?;
        let fits = has == "i32" || wanted.starts_with('f');
        if !fits || start.children().any(|node| is(&node, S::Type)) {
            return None;
        }
        let mut values = start.children().filter(|node| is(node, S::Expression));
        if is(&start, S::ForExpression) {
            let bounds = values.take(2).collect::<Vec<_>>();
            let number = first_number(&bounds, has)?;
            return (!wanted.starts_with('f')).then(|| {
                format!(
                    "`{name}` is `{has}`, because its range has only plain numbers. Write `{number}_{wanted}` there."
                )
            });
        }
        let value = values.next()?;
        if self.kind(at + 1) == Some(T::LeftBracket) {
            let number = first_number(&elements(value)?, has)?;
            return Some(format!(
                "`{name}` holds `{has}`, because it starts with plain numbers. Write `{number}_{wanted}` there."
            ));
        }
        let word = if is(&start, S::VarStatement) {
            "var"
        } else {
            "let"
        };
        (plain_type(&value)? == has).then(|| {
            format!(
                "`{name}` is `{has}`, because it starts as a plain number. Write `{word} {name}: {wanted} = ...`."
            )
        })
    }
}

/// The statement or loop that names a variable. A visible name is never taken
/// again, so the first one on the way out is the right one.
fn declaration(variable: &SyntaxToken) -> Option<SyntaxNode> {
    let mut inner = variable.parent();
    loop {
        let node = inner.parent()?;
        if is(&node, S::Block) {
            let start = inner.text_range().start;
            let mut earlier = node
                .children()
                .take_while(|statement| statement.text_range().start < start)
                .filter_map(|statement| statement.children().next())
                .filter(|statement| {
                    is(statement, S::LetStatement) || is(statement, S::VarStatement)
                });
            if let Some(found) = earlier.find(|statement| names(statement, variable)) {
                return Some(found);
            }
        }
        if is(&node, S::ForExpression) && is(&inner, S::Block) && names(&node, variable) {
            return Some(node);
        }
        inner = node;
    }
}

/// Whether the one name that a statement or a `for` makes is this one.
fn names(statement: &SyntaxNode, variable: &SyntaxToken) -> bool {
    let first = statement.children().next();
    first.is_some_and(|name| {
        matches!(syntax(&name), Some(S::Pattern | S::Identifier))
            && name.view().code() == variable.text()
    })
}

/// The first number of several values, if plain numbers give them all this type.
fn first_number(values: &[SyntaxNode], ty: &str) -> Option<String> {
    let plain = values.iter().all(|value| plain_type(value) == Some(ty));
    let number = |token: &SyntaxToken| {
        let kind = token.leaf_kind();
        kind == LeafKind::Token(T::IntegerLiteral) || kind == LeafKind::Token(T::FloatLiteral)
    };
    let mut value = values.first()?.clone();
    // The number in a condition is not the one that counts.
    while let Some(branch) = branches(&value) {
        value = branch.into_iter().next()?;
    }
    let number = value.tokens().find(number)?;
    plain.then(|| number.text().to_owned())
}

/// What an array is written with. A repeated one has a single value.
fn elements(mut value: SyntaxNode) -> Option<Vec<SyntaxNode>> {
    while !is(&value, S::ArrayExpression) && !is(&value, S::ArrayRepeatExpression) {
        let mut parts = value.children().collect::<Vec<_>>();
        value = parts.pop().filter(|_| parts.is_empty())?;
    }
    let values = value.children().filter(|node| is(node, S::Expression));
    Some(values.collect())
}

/// The type that a value has if only plain numbers decide it.
fn plain_type(value: &SyntaxNode) -> Option<&'static str> {
    if let Some(branches) = branches(value) {
        let mut types = branches.iter().map(plain_type);
        let first = types.next()??;
        return types.all(|ty| ty == Some(first)).then_some(first);
    }
    let fraction = |token: SyntaxToken| token.leaf_kind() == LeafKind::Token(T::FloatLiteral);
    anvl_type::is_plain_number(&value.view()).then(|| {
        if value.tokens().any(fraction) {
            "f64"
        } else {
            "i32"
        }
    })
}

/// What a value can be when it is a block, an `if` or a `match`.
fn branches(value: &SyntaxNode) -> Option<Vec<SyntaxNode>> {
    let mut parts = value.children().collect::<Vec<_>>();
    match syntax(value)? {
        S::IfExpression if parts.len() == 3 => Some(parts.split_off(1)),
        S::MatchExpression => {
            let arms = parts.into_iter().filter(|part| is(part, S::MatchArm));
            Some(arms.filter_map(|arm| arm.children().last()).collect())
        }
        S::Block => parts
            .pop()
            .filter(|last| is(last, S::Expression))
            .map(|last| vec![last]),
        _ if parts.len() == 1 => branches(&parts[0]),
        _ => None,
    }
}

fn syntax(node: &SyntaxNode) -> Option<S> {
    match node.kind() {
        NodeKind::Syntax(kind) => Some(kind),
        _ => None,
    }
}

fn is(node: &SyntaxNode, kind: S) -> bool {
    syntax(node) == Some(kind)
}
