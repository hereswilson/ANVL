use std::collections::HashSet;

use anvl_spec::{SYNTAX_KINDS, SyntaxKind, TOKEN_KINDS, TRIVIA_KINDS, TokenKind};
use anvl_syntax::{
    GreenNode, GreenToken, LeafKind, LexLimits, NodeKind, SourceText, SyntaxElement, SyntaxNode,
    TreeBuilder, TreeError, TreeLimit, TreeLimits, lex,
};

fn limits() -> TreeLimits {
    TreeLimits::new(4_096, 512, 32)
}

fn build_nested(text: &str) -> GreenNode {
    let mut builder = TreeBuilder::new(limits());
    builder
        .start_node(NodeKind::Syntax(SyntaxKind::SourceFile))
        .unwrap();
    builder
        .leaf(LeafKind::Token(TokenKind::KwFn), "fn")
        .unwrap();
    builder
        .leaf(
            LeafKind::Trivia(anvl_spec::TriviaKind::HorizontalWhitespace),
            " ",
        )
        .unwrap();
    builder
        .start_node(NodeKind::Syntax(SyntaxKind::FunctionDecl))
        .unwrap();
    builder
        .leaf(LeafKind::Token(TokenKind::Identifier), text)
        .unwrap();
    builder
        .start_node(NodeKind::Syntax(SyntaxKind::ParameterList))
        .unwrap();
    builder
        .leaf(LeafKind::Token(TokenKind::LeftParen), "(")
        .unwrap();
    builder
        .leaf(LeafKind::Token(TokenKind::RightParen), ")")
        .unwrap();
    builder.finish_node().unwrap();
    builder.finish_node().unwrap();
    builder.leaf(LeafKind::Token(TokenKind::Eof), "").unwrap();
    builder.finish_node().unwrap();
    builder.finish().unwrap()
}

fn build_from_lexer(text: &str) -> GreenNode {
    let source = SourceText::new(text.as_bytes());
    let lexed = lex(&source, LexLimits::new(text.len())).unwrap();
    let mut builder = TreeBuilder::new(limits());
    builder
        .start_node(NodeKind::Syntax(SyntaxKind::SourceFile))
        .unwrap();
    for item in lexed.items() {
        builder.lexical(&source, item).unwrap();
    }
    builder.finish_node().unwrap();
    builder.finish().unwrap()
}

#[test]
fn preserves_lexer_text_and_excludes_normalized_values() {
    let text = "fn café() { /* exact */ 0Xf_f_u8 }";
    let root = build_from_lexer(text);
    let syntax = SyntaxNode::new_root(root);

    assert_eq!(syntax.text(), text);
    assert_eq!(syntax.text_range().start, 0);
    assert_eq!(syntax.text_range().end, text.len());
    assert_eq!(
        syntax
            .tokens()
            .map(|token| token.text().to_owned())
            .collect::<String>(),
        text
    );
    assert!(syntax.tokens().any(|token| token.leaf_kind()
        == LeafKind::Token(TokenKind::IntegerLiteral)
        && token.text() == "0Xf_f_u8"));
}

#[test]
fn navigates_parent_children_siblings_tokens_and_absolute_ranges() {
    let root = SyntaxNode::new_root(build_nested("name"));
    let function = root.children().next().unwrap();
    let parameter_list = function.children().next().unwrap();
    let tokens = root.tokens().collect::<Vec<_>>();

    assert_eq!(root.text(), "fn name()");
    assert_eq!(function.text(), "name()");
    assert_eq!(function.text_range().start, 3);
    assert_eq!(function.text_range().end, 9);
    assert_eq!(parameter_list.parent().unwrap().id(), function.id());
    assert_eq!(parameter_list.text_range().start, 7);
    assert_eq!(
        tokens.iter().map(|token| token.text()).collect::<String>(),
        "fn name()"
    );
    assert_eq!(function.previous_sibling_or_token().unwrap().text(), " ");
    assert_eq!(function.next_sibling_or_token().unwrap().text(), "");
    assert!(matches!(
        root.children_with_tokens().nth(2),
        Some(SyntaxElement::Node(_))
    ));
}

#[test]
fn path_copy_replacement_preserves_old_tree_and_unaffected_allocations() {
    let old_root = SyntaxNode::new_root(build_nested("old"));
    let old_function = old_root.children().next().unwrap();
    let old_parameters = old_function.children().next().unwrap();
    let old_name = old_function.tokens().next().unwrap();
    let replacement = GreenToken::new(LeafKind::Token(TokenKind::Identifier), "new").unwrap();

    let new_green = old_name.replace_with(replacement, limits()).unwrap();
    let new_root = SyntaxNode::new_root(new_green);
    let new_function = new_root.children().next().unwrap();
    let new_parameters = new_function.children().next().unwrap();

    assert_eq!(old_root.text(), "fn old()");
    assert_eq!(new_root.text(), "fn new()");
    assert_ne!(old_root.id(), new_root.id());
    assert_ne!(old_function.id(), new_function.id());
    assert!(old_parameters.shares_green_with(&new_parameters));

    let whole_replacement = build_nested("whole")
        .children()
        .nth(2)
        .unwrap()
        .into_node()
        .unwrap();
    let newest_root = SyntaxNode::new_root(
        new_function
            .replace_with(whole_replacement, limits())
            .unwrap(),
    );
    assert_eq!(newest_root.text(), "fn whole()");
}

#[test]
fn green_identity_tracks_reuse_not_structural_equality() {
    let first = build_nested("same");
    let clone = first.clone();
    let rebuilt = build_nested("same");
    let mut ids = HashSet::new();

    assert!(first.shares_with(&clone));
    assert!(!first.shares_with(&rebuilt));
    assert_eq!(first.text(), rebuilt.text());
    assert!(ids.insert(first.id()));
    assert!(!ids.insert(clone.id()));
    assert!(ids.insert(rebuilt.id()));
}

#[test]
fn represents_every_authority_kind_and_zero_width_policy() {
    for kind in SYNTAX_KINDS {
        assert_eq!(
            GreenNode::new(NodeKind::Syntax(*kind), [], limits())
                .unwrap()
                .kind(),
            NodeKind::Syntax(*kind)
        );
    }
    assert_eq!(
        GreenNode::new(NodeKind::Error, [], limits())
            .unwrap()
            .kind(),
        NodeKind::Error
    );

    for kind in TOKEN_KINDS {
        let text = if *kind == TokenKind::Eof { "" } else { "x" };
        GreenToken::new(LeafKind::Token(*kind), text).unwrap();
        GreenToken::new(LeafKind::Missing(*kind), "").unwrap();
        GreenToken::new(LeafKind::Skipped(*kind), "x").unwrap();
    }
    for kind in TRIVIA_KINDS {
        GreenToken::new(LeafKind::Trivia(*kind), "x").unwrap();
    }

    assert_eq!(
        GreenToken::new(LeafKind::Token(TokenKind::Identifier), "").unwrap_err(),
        TreeError::InvalidLeafText
    );
    assert_eq!(
        GreenToken::new(LeafKind::Missing(TokenKind::Identifier), "x").unwrap_err(),
        TreeError::InvalidLeafText
    );
}

#[test]
fn rejects_malformed_events_and_each_declared_limit_without_partial_roots() {
    let mut outside = TreeBuilder::new(limits());
    assert_eq!(
        outside.leaf(LeafKind::Token(TokenKind::Identifier), "x"),
        Err(TreeError::LeafOutsideNode)
    );
    assert_eq!(outside.finish(), Err(TreeError::LeafOutsideNode));

    let mut unclosed = TreeBuilder::new(limits());
    unclosed
        .start_node(NodeKind::Syntax(SyntaxKind::SourceFile))
        .unwrap();
    assert_eq!(unclosed.finish(), Err(TreeError::UnclosedNode));

    let mut text_limited = TreeBuilder::new(TreeLimits::new(1, 10, 4));
    text_limited
        .start_node(NodeKind::Syntax(SyntaxKind::SourceFile))
        .unwrap();
    assert_eq!(
        text_limited.leaf(LeafKind::Token(TokenKind::Identifier), "xx"),
        Err(TreeError::LimitExceeded(TreeLimit::TextBytes))
    );
    assert_eq!(
        text_limited.finish(),
        Err(TreeError::LimitExceeded(TreeLimit::TextBytes))
    );

    let mut element_limited = TreeBuilder::new(TreeLimits::new(10, 1, 4));
    element_limited
        .start_node(NodeKind::Syntax(SyntaxKind::SourceFile))
        .unwrap();
    assert_eq!(
        element_limited.leaf(LeafKind::Token(TokenKind::Eof), ""),
        Err(TreeError::LimitExceeded(TreeLimit::Elements))
    );

    let mut depth_limited = TreeBuilder::new(TreeLimits::new(10, 10, 1));
    depth_limited
        .start_node(NodeKind::Syntax(SyntaxKind::SourceFile))
        .unwrap();
    assert_eq!(
        depth_limited.start_node(NodeKind::Syntax(SyntaxKind::FunctionDecl)),
        Err(TreeError::LimitExceeded(TreeLimit::OpenNodeDepth))
    );

    let green = build_nested("old");
    let exact = TreeLimits::new(8, 9, 3);
    GreenNode::new(green.kind(), green.children(), exact).unwrap();
    for (limits, expected) in [
        (TreeLimits::new(7, 9, 3), TreeLimit::TextBytes),
        (TreeLimits::new(8, 8, 3), TreeLimit::Elements),
        (TreeLimits::new(8, 9, 2), TreeLimit::OpenNodeDepth),
    ] {
        assert_eq!(
            GreenNode::new(green.kind(), green.children(), limits),
            Err(TreeError::LimitExceeded(expected))
        );
        let root = SyntaxNode::new_root(green.clone());
        assert_eq!(
            root.replace_with(green.clone(), limits),
            Err(TreeError::LimitExceeded(expected))
        );
        assert_eq!(root.text(), "fn old()");
    }
}

#[test]
fn bounded_generated_trees_are_deterministic_lossless_and_panic_free() {
    for seed in 0_u64..1_024 {
        let expected = format!("n{seed} //{}\n", seed.wrapping_mul(6364136223846793005));
        let first = build_from_lexer(&expected);
        let second = build_from_lexer(&expected);
        let root = SyntaxNode::new_root(first);
        let mut cursor = 0;

        assert_eq!(root.text(), expected);
        assert_eq!(root.text(), second.text());
        assert!(!root.green().shares_with(&second));
        for token in root.tokens() {
            assert_eq!(token.text_range().start, cursor);
            cursor = token.text_range().end;
        }
        assert_eq!(cursor, expected.len());
    }
}

#[test]
fn compiler_views_preserve_utf8_ranges_and_green_identity_without_parent_ownership() {
    use anvl_syntax::ByteSpan;
    let root = SyntaxNode::new_root(build_nested("α"));
    let old_function = root.children().next().unwrap();
    let view = root.view();
    let function = view.children().next().unwrap();
    assert_eq!(function.id(), old_function.id());
    assert_eq!(function.text_range(), ByteSpan { start: 3, end: 7 });
    let parameters = function.children().next().unwrap();
    assert_eq!(
        parameters.kind(),
        NodeKind::Syntax(SyntaxKind::ParameterList)
    );
    assert_eq!(parameters.text_range(), ByteSpan { start: 5, end: 7 });
    let expected = [
        (LeafKind::Token(TokenKind::KwFn), "fn", 0, 2),
        (
            LeafKind::Trivia(anvl_spec::TriviaKind::HorizontalWhitespace),
            " ",
            2,
            3,
        ),
        (LeafKind::Token(TokenKind::Identifier), "α", 3, 5),
        (LeafKind::Token(TokenKind::LeftParen), "(", 5, 6),
        (LeafKind::Token(TokenKind::RightParen), ")", 6, 7),
        (LeafKind::Token(TokenKind::Eof), "", 7, 7),
    ]
    .map(|(kind, text, start, end)| (kind, text.to_owned(), ByteSpan { start, end }));
    assert_eq!(
        view.tokens()
            .map(|token| (
                token.leaf_kind(),
                token.text().to_owned(),
                token.text_range()
            ))
            .collect::<Vec<_>>(),
        expected
    );
    assert_eq!(
        view.direct_tokens()
            .map(|token| token.text().to_owned())
            .collect::<Vec<_>>(),
        ["fn", " ", ""]
    );
    let mut elements = view.children_with_tokens();
    assert_eq!(elements.len(), 4);
    assert_eq!(
        elements.nth(2).unwrap().text_range(),
        ByteSpan { start: 3, end: 7 }
    );
    assert_eq!(elements.len(), 1);
    assert_eq!(
        elements.next().unwrap().text_range(),
        ByteSpan { start: 7, end: 7 }
    );
    assert!(elements.next().is_none());
    drop(view);
    drop(root);
    drop(old_function);
    assert_eq!(function.text(), "α()");
    assert_eq!(parameters.text(), "()");
}

#[test]
fn compiler_views_keep_recovery_leaves_and_empty_nodes() {
    use anvl_syntax::ByteSpan;
    let mut builder = TreeBuilder::new(limits());
    builder
        .start_node(NodeKind::Syntax(SyntaxKind::SourceFile))
        .unwrap();
    builder.start_node(NodeKind::Error).unwrap();
    builder
        .leaf(LeafKind::Missing(TokenKind::Semicolon), "")
        .unwrap();
    builder
        .leaf(LeafKind::Skipped(TokenKind::Identifier), "bad")
        .unwrap();
    builder.finish_node().unwrap();
    builder
        .start_node(NodeKind::Syntax(SyntaxKind::Block))
        .unwrap();
    builder.finish_node().unwrap();
    builder.leaf(LeafKind::Token(TokenKind::Eof), "").unwrap();
    builder.finish_node().unwrap();
    let root = SyntaxNode::new_root(builder.finish().unwrap());
    let view = root.view();
    assert_eq!(
        view.children()
            .map(|node| (node.kind(), node.text_range()))
            .collect::<Vec<_>>(),
        [
            (NodeKind::Error, ByteSpan { start: 0, end: 3 }),
            (
                NodeKind::Syntax(SyntaxKind::Block),
                ByteSpan { start: 3, end: 3 }
            ),
        ]
    );
    assert_eq!(
        view.tokens()
            .map(|token| (token.leaf_kind(), token.text_range()))
            .collect::<Vec<_>>(),
        [
            (
                LeafKind::Missing(TokenKind::Semicolon),
                ByteSpan { start: 0, end: 0 }
            ),
            (
                LeafKind::Skipped(TokenKind::Identifier),
                ByteSpan { start: 0, end: 3 }
            ),
            (
                LeafKind::Token(TokenKind::Eof),
                ByteSpan { start: 3, end: 3 }
            ),
        ]
    );
}
