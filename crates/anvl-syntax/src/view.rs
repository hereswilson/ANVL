use crate::tree::{GreenElementRef as GreenElement, GreenElementRefs};
use crate::{ByteSpan, GreenNode, GreenNodeId, GreenToken, LeafKind, NodeKind};

/// Read-only compiler view: child iteration keeps green ownership and byte
/// positions without allocating parent-linked editor nodes.
#[derive(Clone, Debug)]
pub struct SyntaxNodeView {
    green: GreenNode,
    offset: usize,
}

impl SyntaxNodeView {
    pub fn new_root(green: GreenNode) -> Self {
        Self::new(green, 0)
    }
    pub(crate) fn new(green: GreenNode, offset: usize) -> Self {
        Self { green, offset }
    }
    pub fn green(&self) -> GreenNode {
        self.green.clone()
    }
    pub fn id(&self) -> GreenNodeId {
        self.green.id()
    }
    pub fn kind(&self) -> NodeKind {
        self.green.kind()
    }
    pub fn shares_green_with(&self, other: &Self) -> bool {
        self.green.shares_with(&other.green)
    }
    pub fn text_range(&self) -> ByteSpan {
        ByteSpan {
            start: self.offset,
            end: self.offset + self.green.text_len(),
        }
    }
    pub fn text(&self) -> String {
        self.green.text()
    }
    /// The tokens of this node, without the blanks and comments around them.
    /// Those belong to the node that follows them, so its text can start with one.
    pub fn code(&self) -> String {
        self.tokens()
            .filter(|token| !matches!(token.leaf_kind(), LeafKind::Trivia(_)))
            .map(|token| token.text().to_owned())
            .collect()
    }
    pub fn children_with_tokens(&self) -> SyntaxElementViewChildren<'_> {
        SyntaxElementViewChildren {
            elements: self.green.children_refs(),
            offset: self.offset,
        }
    }
    pub fn children(&self) -> SyntaxNodeViewChildren<'_> {
        SyntaxNodeViewChildren(self.children_with_tokens())
    }
    pub fn direct_tokens(&self) -> SyntaxTokenViewChildren<'_> {
        SyntaxTokenViewChildren(self.children_with_tokens())
    }
    pub fn tokens(&self) -> SyntaxViewTokens<'_> {
        SyntaxViewTokens {
            current: self.children_with_tokens(),
            parents: Vec::new(),
            done: false,
        }
    }
    /// Borrow the first matching token's spelling, without cloning a token or its text.
    pub fn first_token_text(&self, kind: LeafKind) -> Option<&str> {
        let mut current = self.green.children_refs();
        let mut parents = Vec::new();
        loop {
            match current.next() {
                Some(GreenElement::Token(token)) if token.kind() == kind => {
                    return Some(token.text());
                }
                Some(GreenElement::Node(node)) => {
                    parents.push(current);
                    current = node.children_refs();
                }
                None => current = parents.pop()?,
                _ => {}
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct SyntaxTokenView {
    green: GreenToken,
    offset: usize,
}

impl SyntaxTokenView {
    pub fn leaf_kind(&self) -> LeafKind {
        self.green.kind()
    }
    pub fn text(&self) -> &str {
        self.green.text()
    }
    pub fn text_range(&self) -> ByteSpan {
        ByteSpan {
            start: self.offset,
            end: self.offset + self.green.text_len(),
        }
    }
}

#[derive(Clone, Debug)]
pub enum SyntaxElementView {
    Node(SyntaxNodeView),
    Token(SyntaxTokenView),
}

impl SyntaxElementView {
    pub fn into_node(self) -> Option<SyntaxNodeView> {
        match self {
            Self::Node(node) => Some(node),
            Self::Token(_) => None,
        }
    }
    pub fn into_token(self) -> Option<SyntaxTokenView> {
        match self {
            Self::Token(token) => Some(token),
            Self::Node(_) => None,
        }
    }
    pub fn text_range(&self) -> ByteSpan {
        match self {
            Self::Node(node) => node.text_range(),
            Self::Token(token) => token.text_range(),
        }
    }
}

pub struct SyntaxElementViewChildren<'a> {
    elements: GreenElementRefs<'a>,
    offset: usize,
}

impl<'a> SyntaxElementViewChildren<'a> {
    fn next_green(&mut self) -> Option<(GreenElement<'a>, usize)> {
        let child = self.elements.next()?;
        let offset = self.offset;
        self.offset += child.text_len();
        Some((child, offset))
    }
}

impl Iterator for SyntaxElementViewChildren<'_> {
    type Item = SyntaxElementView;
    fn next(&mut self) -> Option<Self::Item> {
        self.next_green().map(|(child, offset)| match child {
            GreenElement::Node(green) => {
                SyntaxElementView::Node(SyntaxNodeView::new(green.to_green(), offset))
            }
            GreenElement::Token(green) => SyntaxElementView::Token(SyntaxTokenView {
                green: green.clone(),
                offset,
            }),
        })
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.elements.len();
        (remaining, Some(remaining))
    }
}
impl ExactSizeIterator for SyntaxElementViewChildren<'_> {}

pub struct SyntaxNodeViewChildren<'a>(SyntaxElementViewChildren<'a>);

impl Iterator for SyntaxNodeViewChildren<'_> {
    type Item = SyntaxNodeView;
    fn next(&mut self) -> Option<Self::Item> {
        while let Some((child, offset)) = self.0.next_green() {
            if let GreenElement::Node(green) = child {
                return Some(SyntaxNodeView::new(green.to_green(), offset));
            }
        }
        None
    }
}

pub struct SyntaxTokenViewChildren<'a>(SyntaxElementViewChildren<'a>);

impl Iterator for SyntaxTokenViewChildren<'_> {
    type Item = SyntaxTokenView;
    fn next(&mut self) -> Option<Self::Item> {
        while let Some((child, offset)) = self.0.next_green() {
            if let GreenElement::Token(green) = child {
                return Some(SyntaxTokenView {
                    green: green.clone(),
                    offset,
                });
            }
        }
        None
    }
}

pub struct SyntaxViewTokens<'a> {
    current: SyntaxElementViewChildren<'a>,
    parents: Vec<SyntaxElementViewChildren<'a>>,
    done: bool,
}

impl Iterator for SyntaxViewTokens<'_> {
    type Item = SyntaxTokenView;
    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        loop {
            match self.current.next_green() {
                Some((GreenElement::Token(green), offset)) => {
                    return Some(SyntaxTokenView {
                        green: green.clone(),
                        offset,
                    });
                }
                Some((GreenElement::Node(green), offset)) => {
                    let next = SyntaxElementViewChildren {
                        elements: green.children_refs(),
                        offset,
                    };
                    self.parents
                        .push(std::mem::replace(&mut self.current, next));
                }
                None => {
                    if let Some(parent) = self.parents.pop() {
                        self.current = parent;
                    } else {
                        self.done = true;
                        return None;
                    }
                }
            }
        }
    }
}
