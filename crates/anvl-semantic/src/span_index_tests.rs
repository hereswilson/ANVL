//! Literal selection rules and a narrow lookup-cost regression, not a compiler benchmark.
use super::*;
use anvl_syntax::{GreenElement, GreenNode, GreenToken, TreeLimits};
use std::cell::Cell;

thread_local! {
    static SPAN_READS: Cell<usize> = const { Cell::new(0) };
}

pub(super) fn span_read() {
    SPAN_READS.with(|count| count.set(count.get() + 1));
}

fn node(kind: SyntaxKind, text: &str) -> SyntaxNode {
    let children = if text.is_empty() {
        Vec::new()
    } else {
        vec![GreenElement::Token(
            GreenToken::new(LeafKind::Token(TokenKind::Identifier), text).unwrap(),
        )]
    };
    SyntaxNode::new_root(
        GreenNode::new(
            NodeKind::Syntax(kind),
            children,
            TreeLimits::new(4096, 16, 8),
        )
        .unwrap(),
    )
}

#[test]
fn exact_span_priority_last_tie_and_module_isolation() {
    let additive = node(SyntaxKind::Additive, "x");
    let multiply = node(SyntaxKind::Multiplicative, "x");
    let contract = node(SyntaxKind::ContractExpression, "x");
    let empty = node(SyntaxKind::Expression, "");
    let unicode = node(SyntaxKind::Expression, "é");
    let nodes = vec![
        contract.clone(),
        additive.clone(),
        multiply.clone(),
        empty.clone(),
        unicode.clone(),
    ];
    let index = syntax_span_index(&nodes);
    assert!(
        best_syntax_node(&index, 0, 1)
            .unwrap()
            .shares_green_with(&contract)
    );
    assert!(
        best_syntax_node(&index, 0, 0)
            .unwrap()
            .shares_green_with(&empty)
    );
    assert!(
        best_syntax_node(&index, 0, 2)
            .unwrap()
            .shares_green_with(&unicode)
    );
    assert!(best_syntax_node(&index, 1, 2).is_none());
    assert!(best_syntax_node(&index, 0, 3).is_none());
    let tied = vec![additive.clone(), multiply.clone()];
    let index = syntax_span_index(&tied);
    assert!(
        best_syntax_node(&index, 0, 1)
            .unwrap()
            .shares_green_with(&multiply)
    );
    let reversed = vec![multiply, additive.clone()];
    let index = syntax_span_index(&reversed);
    assert!(
        best_syntax_node(&index, 0, 1)
            .unwrap()
            .shares_green_with(&additive)
    );
    let other = node(SyntaxKind::ContractExpression, "z");
    let separate_module = vec![other.clone()];
    let index = syntax_span_index(&separate_module);
    assert!(
        best_syntax_node(&index, 0, 1)
            .unwrap()
            .shares_green_with(&other)
    );
}

#[test]
fn repeated_span_queries_do_not_rescan_all_nodes() {
    let nodes = (1..=256)
        .map(|length| node(SyntaxKind::Expression, &"x".repeat(length)))
        .collect::<Vec<_>>();
    SPAN_READS.with(|count| count.set(0));
    let index = syntax_span_index(&nodes);
    for end in 257..385 {
        assert!(best_syntax_node(&index, 0, end).is_none());
    }
    let reads = SPAN_READS.with(Cell::get);
    assert!(
        reads <= 2 * nodes.len(),
        "setup plus repeated lookup span reads {reads} exceed linear construction bound"
    );
}
