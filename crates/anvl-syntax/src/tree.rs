use std::{
    error::Error,
    fmt,
    hash::{Hash, Hasher},
    sync::Arc,
};

use anvl_spec::{SyntaxKind, TokenKind, TriviaKind};

use crate::{ByteSpan, LexicalItem, LexicalKind, SourceText};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum NodeKind {
    Syntax(SyntaxKind),
    Error,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum LeafKind {
    Token(TokenKind),
    Trivia(TriviaKind),
    Missing(TokenKind),
    Skipped(TokenKind),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TreeLimits {
    pub max_text_bytes: usize,
    pub max_elements: usize,
    pub max_open_node_depth: usize,
}

impl TreeLimits {
    pub const fn new(
        max_text_bytes: usize,
        max_elements: usize,
        max_open_node_depth: usize,
    ) -> Self {
        Self {
            max_text_bytes,
            max_elements,
            max_open_node_depth,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TreeLimit {
    TextBytes,
    Elements,
    OpenNodeDepth,
}

impl TreeLimit {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TextBytes => "text_bytes",
            Self::Elements => "elements",
            Self::OpenNodeDepth => "open_node_depth",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TreeError {
    InvalidLeafText,
    InvalidLexicalSpan,
    LeafOutsideNode,
    FinishWithoutNode,
    RootAlreadyComplete,
    NoRoot,
    UnclosedNode,
    InvalidChildIndex,
    WidthOverflow,
    LimitExceeded(TreeLimit),
}

impl TreeError {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InvalidLeafText => "invalid_leaf_text",
            Self::InvalidLexicalSpan => "invalid_lexical_span",
            Self::LeafOutsideNode => "leaf_outside_node",
            Self::FinishWithoutNode => "finish_without_node",
            Self::RootAlreadyComplete => "root_already_complete",
            Self::NoRoot => "no_root",
            Self::UnclosedNode => "unclosed_node",
            Self::InvalidChildIndex => "invalid_child_index",
            Self::WidthOverflow => "width_overflow",
            Self::LimitExceeded(limit) => limit.as_str(),
        }
    }
}

impl fmt::Display for TreeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl Error for TreeError {}

#[derive(Clone)]
pub struct GreenToken(Arc<GreenTokenData>);

#[derive(Debug)]
struct GreenTokenData {
    kind: LeafKind,
    text: Box<str>,
}

impl GreenToken {
    pub fn new(kind: LeafKind, text: impl Into<Box<str>>) -> Result<Self, TreeError> {
        let text = text.into();
        let zero_width = matches!(kind, LeafKind::Missing(_) | LeafKind::Token(TokenKind::Eof));
        if text.is_empty() != zero_width {
            return Err(TreeError::InvalidLeafText);
        }
        Ok(Self(Arc::new(GreenTokenData { kind, text })))
    }

    pub fn kind(&self) -> LeafKind {
        self.0.kind
    }

    pub fn text(&self) -> &str {
        &self.0.text
    }

    pub fn text_len(&self) -> usize {
        self.0.text.len()
    }

    pub fn shares_with(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl fmt::Debug for GreenToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("GreenToken")
            .field("kind", &self.kind())
            .field("text", &self.text())
            .finish()
    }
}

impl PartialEq for GreenToken {
    fn eq(&self, other: &Self) -> bool {
        self.shares_with(other)
    }
}

impl Eq for GreenToken {}

impl Hash for GreenToken {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::ptr::hash(Arc::as_ptr(&self.0), state);
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum GreenElement {
    Node(GreenNode),
    Token(GreenToken),
}

impl From<GreenNode> for GreenElement {
    fn from(node: GreenNode) -> Self {
        Self::Node(node)
    }
}

impl From<GreenToken> for GreenElement {
    fn from(token: GreenToken) -> Self {
        Self::Token(token)
    }
}

impl GreenElement {
    pub fn text_len(&self) -> usize {
        match self {
            Self::Node(node) => node.text_len(),
            Self::Token(token) => token.text_len(),
        }
    }

    pub fn element_count(&self) -> usize {
        match self {
            Self::Node(node) => node.element_count(),
            Self::Token(_) => 1,
        }
    }

    fn node_depth(&self) -> usize {
        match self {
            Self::Node(node) => node.node_depth(),
            Self::Token(_) => 0,
        }
    }

    pub fn text(&self) -> String {
        match self {
            Self::Node(node) => node.text(),
            Self::Token(token) => token.text().to_owned(),
        }
    }

    pub fn into_node(self) -> Option<GreenNode> {
        match self {
            Self::Node(node) => Some(node),
            Self::Token(_) => None,
        }
    }

    pub fn into_token(self) -> Option<GreenToken> {
        match self {
            Self::Node(_) => None,
            Self::Token(token) => Some(token),
        }
    }
}

#[derive(Clone)]
pub struct GreenNode(Arc<GreenNodeData>, usize);

#[derive(Debug)]
enum GreenNodeData {
    Branch {
        kind: NodeKind,
        text_len: usize,
        element_count: usize,
        node_depth: usize,
        children: Box<[GreenElement]>,
    },
    Chain {
        kinds: Vec<NodeKind>,
        target: GreenNode,
    },
}

#[derive(Clone, Copy)]
pub(crate) struct GreenNodeRef<'a>(&'a Arc<GreenNodeData>, usize);

impl<'a> GreenNodeRef<'a> {
    pub(crate) fn to_green(self) -> GreenNode {
        GreenNode(self.0.clone(), self.1)
    }
    fn kind(self) -> NodeKind {
        match self.0.as_ref() {
            GreenNodeData::Branch { kind, .. } => *kind,
            GreenNodeData::Chain { kinds, .. } => kinds[self.1],
        }
    }
    fn text_len(self) -> usize {
        match self.0.as_ref() {
            GreenNodeData::Branch { text_len, .. } => *text_len,
            GreenNodeData::Chain { target, .. } => target.text_len(),
        }
    }
    fn element_count(self) -> usize {
        match self.0.as_ref() {
            GreenNodeData::Branch { element_count, .. } => *element_count,
            GreenNodeData::Chain { target, .. } => target.element_count() + self.1 + 1,
        }
    }
    fn node_depth(self) -> usize {
        match self.0.as_ref() {
            GreenNodeData::Branch { node_depth, .. } => *node_depth,
            GreenNodeData::Chain { target, .. } => target.node_depth() + self.1 + 1,
        }
    }
    pub(crate) fn children_refs(self) -> GreenElementRefs<'a> {
        match self.0.as_ref() {
            GreenNodeData::Branch { children, .. } => GreenElementRefs::Slice(children.iter()),
            GreenNodeData::Chain { target, .. } => GreenElementRefs::Single(Some(if self.1 == 0 {
                target.borrowed()
            } else {
                Self(self.0, self.1 - 1)
            })),
        }
    }
}

pub(crate) enum GreenElementRef<'a> {
    Node(GreenNodeRef<'a>),
    Token(&'a GreenToken),
}
impl GreenElementRef<'_> {
    pub(crate) fn text_len(&self) -> usize {
        match self {
            Self::Node(node) => node.text_len(),
            Self::Token(token) => token.text_len(),
        }
    }
    fn shares_with(&self, other: &GreenElement) -> bool {
        match (self, other) {
            (Self::Node(left), GreenElement::Node(right)) => {
                left.1 == right.1 && Arc::ptr_eq(left.0, &right.0)
            }
            (Self::Token(left), GreenElement::Token(right)) => left.shares_with(right),
            _ => false,
        }
    }
}

pub(crate) enum GreenElementRefs<'a> {
    Slice(std::slice::Iter<'a, GreenElement>),
    Single(Option<GreenNodeRef<'a>>),
}
impl<'a> Iterator for GreenElementRefs<'a> {
    type Item = GreenElementRef<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Single(node) => node.take().map(GreenElementRef::Node),
            Self::Slice(items) => items.next().map(|item| match item {
                GreenElement::Node(node) => GreenElementRef::Node(node.borrowed()),
                GreenElement::Token(token) => GreenElementRef::Token(token),
            }),
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = match self {
            Self::Slice(items) => items.len(),
            Self::Single(node) => usize::from(node.is_some()),
        };
        (len, Some(len))
    }
}
impl ExactSizeIterator for GreenElementRefs<'_> {}

impl GreenNode {
    pub fn new(
        kind: NodeKind,
        children: impl IntoIterator<Item = GreenElement>,
        limits: TreeLimits,
    ) -> Result<Self, TreeError> {
        let mut children = children.into_iter().collect::<Vec<_>>();
        let mut text_len = 0_usize;
        let mut element_count = 1_usize;
        let mut node_depth = 1_usize;
        for child in &children {
            text_len = checked_width(text_len, child.text_len())?;
            element_count = element_count
                .checked_add(child.element_count())
                .ok_or(TreeError::LimitExceeded(TreeLimit::Elements))?;
            node_depth = node_depth.max(
                child
                    .node_depth()
                    .checked_add(1)
                    .ok_or(TreeError::LimitExceeded(TreeLimit::OpenNodeDepth))?,
            );
        }
        validate_totals(text_len, element_count, node_depth, limits)?;
        if children.len() == 1 && matches!(children[0], GreenElement::Node(_)) {
            let GreenElement::Node(mut target) = children.pop().expect("one node child") else {
                unreachable!()
            };
            if let Some(GreenNodeData::Chain { kinds, .. }) = Arc::get_mut(&mut target.0) {
                kinds.truncate(target.1 + 1);
                kinds.push(kind);
                target.1 += 1;
                return Ok(target);
            }
            return Ok(Self(
                Arc::new(GreenNodeData::Chain {
                    kinds: vec![kind],
                    target,
                }),
                0,
            ));
        }
        Ok(Self(
            Arc::new(GreenNodeData::Branch {
                kind,
                text_len,
                element_count,
                node_depth,
                children: children.into_boxed_slice(),
            }),
            0,
        ))
    }
    fn borrowed(&self) -> GreenNodeRef<'_> {
        GreenNodeRef(&self.0, self.1)
    }
    pub fn kind(&self) -> NodeKind {
        self.borrowed().kind()
    }
    pub fn text_len(&self) -> usize {
        self.borrowed().text_len()
    }
    pub fn element_count(&self) -> usize {
        self.borrowed().element_count()
    }
    pub fn node_depth(&self) -> usize {
        self.borrowed().node_depth()
    }
    pub fn child_count(&self) -> usize {
        self.children_refs().len()
    }
    pub(crate) fn children_refs(&self) -> GreenElementRefs<'_> {
        self.borrowed().children_refs()
    }
    pub(crate) fn children_equal(&self, children: &[GreenElement]) -> bool {
        self.child_count() == children.len()
            && self
                .children_refs()
                .zip(children)
                .all(|(left, right)| left.shares_with(right))
    }
    pub(crate) fn is_chain(&self) -> bool {
        matches!(self.0.as_ref(), GreenNodeData::Chain { .. })
    }
    pub(crate) fn hash_chain<H: Hasher>(&self, state: &mut H) {
        if let GreenNodeData::Chain { kinds, target } = self.0.as_ref() {
            kinds[..=self.1].hash(state);
            target.hash(state);
        }
    }
    pub(crate) fn same_chain(&self, other: &Self) -> bool {
        match (self.0.as_ref(), other.0.as_ref()) {
            (
                GreenNodeData::Chain {
                    kinds: left,
                    target: a,
                },
                GreenNodeData::Chain {
                    kinds: right,
                    target: b,
                },
            ) => left[..=self.1] == right[..=other.1] && a.shares_with(b),
            _ => false,
        }
    }
    pub fn child(&self, index: usize) -> Option<GreenElement> {
        match self.0.as_ref() {
            GreenNodeData::Branch { children, .. } => children.get(index).cloned(),
            GreenNodeData::Chain { target, .. } if index == 0 => {
                Some(GreenElement::Node(if self.1 == 0 {
                    target.clone()
                } else {
                    Self(self.0.clone(), self.1 - 1)
                }))
            }
            GreenNodeData::Chain { .. } => None,
        }
    }
    pub fn children(&self) -> GreenChildren {
        GreenChildren {
            node: self.clone(),
            index: 0,
        }
    }
    pub fn text(&self) -> String {
        let mut result = String::with_capacity(self.text_len());
        let mut current = self.children_refs();
        let mut parents = Vec::new();
        loop {
            match current.next() {
                Some(GreenElementRef::Token(token)) => result.push_str(token.text()),
                Some(GreenElementRef::Node(node)) => {
                    parents.push(current);
                    current = node.children_refs();
                }
                None => {
                    if let Some(parent) = parents.pop() {
                        current = parent;
                    } else {
                        break;
                    }
                }
            }
        }
        result
    }
    pub fn id(&self) -> GreenNodeId {
        GreenNodeId(self.clone())
    }
    pub fn shares_with(&self, other: &Self) -> bool {
        self.1 == other.1 && Arc::ptr_eq(&self.0, &other.0)
    }
    fn replace_child(
        &self,
        index: usize,
        replacement: GreenElement,
        limits: TreeLimits,
    ) -> Result<Self, TreeError> {
        if index >= self.child_count() {
            return Err(TreeError::InvalidChildIndex);
        }
        let mut children = self.children().collect::<Vec<_>>();
        children[index] = replacement;
        Self::new(self.kind(), children, limits)
    }
}
impl fmt::Debug for GreenNode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        struct Children<'a>(&'a GreenNode);
        impl fmt::Debug for Children<'_> {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.debug_list().entries(self.0.children()).finish()
            }
        }
        formatter
            .debug_struct("GreenNode")
            .field("kind", &self.kind())
            .field("text_len", &self.text_len())
            .field("children", &Children(self))
            .finish()
    }
}
impl PartialEq for GreenNode {
    fn eq(&self, other: &Self) -> bool {
        self.shares_with(other)
    }
}
impl Eq for GreenNode {}
impl Hash for GreenNode {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::ptr::hash(Arc::as_ptr(&self.0), state);
        self.1.hash(state);
    }
}

#[derive(Clone)]
pub struct GreenNodeId(GreenNode);
impl fmt::Debug for GreenNodeId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("GreenNodeId")
            .field("kind", &self.0.kind())
            .finish_non_exhaustive()
    }
}
impl PartialEq for GreenNodeId {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl Eq for GreenNodeId {}
impl Hash for GreenNodeId {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

pub struct GreenChildren {
    node: GreenNode,
    index: usize,
}

impl Iterator for GreenChildren {
    type Item = GreenElement;

    fn next(&mut self) -> Option<Self::Item> {
        let child = self.node.child(self.index)?;
        self.index += 1;
        Some(child)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.node.child_count().saturating_sub(self.index);
        (remaining, Some(remaining))
    }
}

impl ExactSizeIterator for GreenChildren {}

fn validate_totals(
    text_len: usize,
    element_count: usize,
    node_depth: usize,
    limits: TreeLimits,
) -> Result<(), TreeError> {
    if text_len > limits.max_text_bytes {
        return Err(TreeError::LimitExceeded(TreeLimit::TextBytes));
    }
    if element_count > limits.max_elements {
        return Err(TreeError::LimitExceeded(TreeLimit::Elements));
    }
    if node_depth > limits.max_open_node_depth {
        return Err(TreeError::LimitExceeded(TreeLimit::OpenNodeDepth));
    }
    Ok(())
}

#[derive(Debug)]
struct OpenNode {
    kind: NodeKind,
    children: Vec<GreenElement>,
}

#[derive(Debug)]
pub struct TreeBuilder {
    limits: TreeLimits,
    open: Vec<OpenNode>,
    root: Option<GreenNode>,
    text_bytes: usize,
    elements: usize,
    error: Option<TreeError>,
}

impl TreeBuilder {
    pub const fn new(limits: TreeLimits) -> Self {
        Self {
            limits,
            open: Vec::new(),
            root: None,
            text_bytes: 0,
            elements: 0,
            error: None,
        }
    }

    pub fn start_node(&mut self, kind: NodeKind) -> Result<(), TreeError> {
        self.check_ready()?;
        if self.root.is_some() {
            return self.fail(TreeError::RootAlreadyComplete);
        }
        if self.open.len() >= self.limits.max_open_node_depth {
            return self.fail(TreeError::LimitExceeded(TreeLimit::OpenNodeDepth));
        }
        self.reserve_element()?;
        self.open.push(OpenNode {
            kind,
            children: Vec::new(),
        });
        Ok(())
    }

    pub fn leaf(&mut self, kind: LeafKind, text: impl Into<Box<str>>) -> Result<(), TreeError> {
        self.check_ready()?;
        if self.open.is_empty() {
            return self.fail(TreeError::LeafOutsideNode);
        }
        let token = match GreenToken::new(kind, text) {
            Ok(token) => token,
            Err(error) => return self.fail(error),
        };
        self.reserve_element()?;
        self.reserve_text(token.text_len())?;
        self.open
            .last_mut()
            .expect("open-node presence checked")
            .children
            .push(GreenElement::Token(token));
        Ok(())
    }

    pub fn lexical(&mut self, source: &SourceText, item: &LexicalItem) -> Result<(), TreeError> {
        let Some(text) = source.text() else {
            return self.fail(TreeError::InvalidLexicalSpan);
        };
        if item.span.start > item.span.end
            || item.span.end > text.len()
            || !text.is_char_boundary(item.span.start)
            || !text.is_char_boundary(item.span.end)
        {
            return self.fail(TreeError::InvalidLexicalSpan);
        }
        let kind = match item.kind {
            LexicalKind::Token(kind) => LeafKind::Token(kind),
            LexicalKind::Trivia(kind) => LeafKind::Trivia(kind),
        };
        self.leaf(kind, &text[item.span.start..item.span.end])
    }

    pub fn finish_node(&mut self) -> Result<(), TreeError> {
        self.check_ready()?;
        let Some(frame) = self.open.pop() else {
            return self.fail(TreeError::FinishWithoutNode);
        };
        let node = match GreenNode::new(frame.kind, frame.children, self.limits) {
            Ok(node) => node,
            Err(error) => return self.fail(error),
        };
        if let Some(parent) = self.open.last_mut() {
            parent.children.push(GreenElement::Node(node));
        } else if self.root.replace(node).is_some() {
            return self.fail(TreeError::RootAlreadyComplete);
        }
        Ok(())
    }

    pub fn finish(self) -> Result<GreenNode, TreeError> {
        if let Some(error) = self.error {
            return Err(error);
        }
        if !self.open.is_empty() {
            return Err(TreeError::UnclosedNode);
        }
        self.root.ok_or(TreeError::NoRoot)
    }

    fn check_ready(&self) -> Result<(), TreeError> {
        self.error.map_or(Ok(()), Err)
    }

    fn reserve_element(&mut self) -> Result<(), TreeError> {
        let Some(next) = self.elements.checked_add(1) else {
            return self.fail(TreeError::LimitExceeded(TreeLimit::Elements));
        };
        if next > self.limits.max_elements {
            return self.fail(TreeError::LimitExceeded(TreeLimit::Elements));
        }
        self.elements = next;
        Ok(())
    }

    fn reserve_text(&mut self, bytes: usize) -> Result<(), TreeError> {
        let next = match checked_width(self.text_bytes, bytes) {
            Ok(next) => next,
            Err(error) => return self.fail(error),
        };
        if next > self.limits.max_text_bytes {
            return self.fail(TreeError::LimitExceeded(TreeLimit::TextBytes));
        }
        self.text_bytes = next;
        Ok(())
    }

    fn fail<T>(&mut self, error: TreeError) -> Result<T, TreeError> {
        let error = *self.error.get_or_insert(error);
        Err(error)
    }
}

#[derive(Clone, Debug)]
pub struct SyntaxNode(Arc<SyntaxNodeData>);

#[derive(Debug)]
struct SyntaxNodeData {
    green: GreenNode,
    parent: Option<SyntaxNode>,
    offset: usize,
    index: usize,
}

impl SyntaxNode {
    pub fn view(&self) -> crate::SyntaxNodeView {
        crate::SyntaxNodeView::new(self.green(), self.0.offset)
    }

    pub fn new_root(green: GreenNode) -> Self {
        Self(Arc::new(SyntaxNodeData {
            green,
            parent: None,
            offset: 0,
            index: 0,
        }))
    }

    pub fn green(&self) -> GreenNode {
        self.0.green.clone()
    }

    pub fn id(&self) -> GreenNodeId {
        self.0.green.id()
    }

    pub fn kind(&self) -> NodeKind {
        self.0.green.kind()
    }

    pub fn parent(&self) -> Option<Self> {
        self.0.parent.clone()
    }

    pub fn text_range(&self) -> ByteSpan {
        ByteSpan {
            start: self.0.offset,
            end: self.0.offset + self.0.green.text_len(),
        }
    }

    pub fn text(&self) -> String {
        self.0.green.text()
    }

    pub fn children_with_tokens(&self) -> SyntaxElementChildren {
        SyntaxElementChildren {
            parent: self.clone(),
            index: 0,
            offset: self.0.offset,
        }
    }

    pub fn children(&self) -> impl Iterator<Item = SyntaxNode> {
        self.children_with_tokens()
            .filter_map(SyntaxElement::into_node)
    }

    pub fn tokens(&self) -> SyntaxTokens {
        SyntaxTokens {
            stack: vec![SyntaxElement::Node(self.clone())],
        }
    }

    pub fn previous_sibling_or_token(&self) -> Option<SyntaxElement> {
        sibling(&self.parent()?, self.0.index.checked_sub(1)?)
    }

    pub fn next_sibling_or_token(&self) -> Option<SyntaxElement> {
        sibling(&self.parent()?, self.0.index.checked_add(1)?)
    }

    pub fn shares_green_with(&self, other: &Self) -> bool {
        self.0.green.shares_with(&other.0.green)
    }

    pub fn replace_with(
        &self,
        replacement: GreenNode,
        limits: TreeLimits,
    ) -> Result<GreenNode, TreeError> {
        validate_totals(
            replacement.text_len(),
            replacement.element_count(),
            replacement.node_depth(),
            limits,
        )?;
        replace_path(
            self.parent(),
            self.0.index,
            GreenElement::Node(replacement),
            limits,
        )
    }
}

#[derive(Clone, Debug)]
pub struct SyntaxToken {
    green: GreenToken,
    parent: SyntaxNode,
    offset: usize,
    index: usize,
}

impl SyntaxToken {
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

    pub fn parent(&self) -> SyntaxNode {
        self.parent.clone()
    }

    pub fn previous_sibling_or_token(&self) -> Option<SyntaxElement> {
        sibling(&self.parent, self.index.checked_sub(1)?)
    }

    pub fn next_sibling_or_token(&self) -> Option<SyntaxElement> {
        sibling(&self.parent, self.index.checked_add(1)?)
    }

    pub fn shares_green_with(&self, other: &Self) -> bool {
        self.green.shares_with(&other.green)
    }

    pub fn replace_with(
        &self,
        replacement: GreenToken,
        limits: TreeLimits,
    ) -> Result<GreenNode, TreeError> {
        replace_path(
            Some(self.parent()),
            self.index,
            GreenElement::Token(replacement),
            limits,
        )
    }
}

#[derive(Clone, Debug)]
pub enum SyntaxElement {
    Node(SyntaxNode),
    Token(SyntaxToken),
}

impl SyntaxElement {
    pub fn text(&self) -> String {
        match self {
            Self::Node(node) => node.text(),
            Self::Token(token) => token.text().to_owned(),
        }
    }

    pub fn text_range(&self) -> ByteSpan {
        match self {
            Self::Node(node) => node.text_range(),
            Self::Token(token) => token.text_range(),
        }
    }

    pub fn parent(&self) -> Option<SyntaxNode> {
        match self {
            Self::Node(node) => node.parent(),
            Self::Token(token) => Some(token.parent()),
        }
    }

    pub fn previous_sibling_or_token(&self) -> Option<Self> {
        match self {
            Self::Node(node) => node.previous_sibling_or_token(),
            Self::Token(token) => token.previous_sibling_or_token(),
        }
    }

    pub fn next_sibling_or_token(&self) -> Option<Self> {
        match self {
            Self::Node(node) => node.next_sibling_or_token(),
            Self::Token(token) => token.next_sibling_or_token(),
        }
    }

    pub fn into_node(self) -> Option<SyntaxNode> {
        match self {
            Self::Node(node) => Some(node),
            Self::Token(_) => None,
        }
    }

    pub fn into_token(self) -> Option<SyntaxToken> {
        match self {
            Self::Node(_) => None,
            Self::Token(token) => Some(token),
        }
    }
}

pub struct SyntaxElementChildren {
    parent: SyntaxNode,
    index: usize,
    offset: usize,
}

impl Iterator for SyntaxElementChildren {
    type Item = SyntaxElement;

    fn next(&mut self) -> Option<Self::Item> {
        let child = self.parent.0.green.child(self.index)?;
        let element = materialize_child(self.parent.clone(), child, self.offset, self.index);
        self.offset = element.text_range().end;
        self.index += 1;
        Some(element)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.parent.0.green.child_count().saturating_sub(self.index);
        (remaining, Some(remaining))
    }
}

impl ExactSizeIterator for SyntaxElementChildren {}

pub struct SyntaxTokens {
    stack: Vec<SyntaxElement>,
}

impl Iterator for SyntaxTokens {
    type Item = SyntaxToken;

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(element) = self.stack.pop() {
            match element {
                SyntaxElement::Token(token) => return Some(token),
                SyntaxElement::Node(node) => {
                    // ponytail: materialize one child list per visited node; replace with indexed
                    // traversal frames only if M1A-exit profiles show allocation pressure.
                    let children = node.children_with_tokens().collect::<Vec<_>>();
                    self.stack.extend(children.into_iter().rev());
                }
            }
        }
        None
    }
}

fn materialize_child(
    parent: SyntaxNode,
    child: GreenElement,
    offset: usize,
    index: usize,
) -> SyntaxElement {
    match child {
        GreenElement::Node(green) => SyntaxElement::Node(SyntaxNode(Arc::new(SyntaxNodeData {
            green,
            parent: Some(parent),
            offset,
            index,
        }))),
        GreenElement::Token(green) => SyntaxElement::Token(SyntaxToken {
            green,
            parent,
            offset,
            index,
        }),
    }
}

fn sibling(parent: &SyntaxNode, index: usize) -> Option<SyntaxElement> {
    let mut offset = parent.0.offset;
    for child_index in 0..parent.0.green.child_count() {
        let child = parent.0.green.child(child_index)?;
        if child_index == index {
            return Some(materialize_child(
                parent.clone(),
                child,
                offset,
                child_index,
            ));
        }
        offset = offset.checked_add(child.text_len())?;
    }
    None
}

fn replace_path(
    mut parent: Option<SyntaxNode>,
    mut index: usize,
    mut replacement: GreenElement,
    limits: TreeLimits,
) -> Result<GreenNode, TreeError> {
    while let Some(current) = parent {
        replacement =
            GreenElement::Node(current.0.green.replace_child(index, replacement, limits)?);
        index = current.0.index;
        parent = current.parent();
    }
    replacement.into_node().ok_or(TreeError::InvalidChildIndex)
}

fn checked_width(current: usize, added: usize) -> Result<usize, TreeError> {
    current.checked_add(added).ok_or(TreeError::WidthOverflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_width_addition_reports_overflow() {
        assert_eq!(checked_width(usize::MAX, 1), Err(TreeError::WidthOverflow));
    }

    fn chain_leaf() -> GreenNode {
        GreenNode::new(
            NodeKind::Syntax(SyntaxKind::Path),
            [GreenToken::new(LeafKind::Token(TokenKind::Identifier), "x")
                .unwrap()
                .into()],
            TreeLimits::new(64, 64, 64),
        )
        .unwrap()
    }

    #[test]
    fn compact_chains_keep_logical_nodes_and_distinct_identities() {
        let limits = TreeLimits::new(64, 64, 64);
        let middle = GreenNode::new(
            NodeKind::Syntax(SyntaxKind::PrimaryType),
            [chain_leaf().into()],
            limits,
        )
        .unwrap();
        let top =
            GreenNode::new(NodeKind::Syntax(SyntaxKind::Type), [middle.into()], limits).unwrap();
        let child = top.child(0).unwrap().into_node().unwrap();
        assert!(Arc::ptr_eq(&top.0, &child.0));
        assert_ne!(top.id(), child.id());
        assert_eq!(top.kind(), NodeKind::Syntax(SyntaxKind::Type));
        assert_eq!(child.kind(), NodeKind::Syntax(SyntaxKind::PrimaryType));
        assert_eq!(
            (top.text_len(), top.element_count(), top.node_depth()),
            (1, 4, 3)
        );
        assert_eq!(top.text(), "x");
        assert!(top.child(1).is_none());
        let replaced = top.replace_child(0, chain_leaf().into(), limits).unwrap();
        assert_eq!(replaced.element_count(), 3);
        assert_eq!(top.element_count(), 4);
    }

    #[test]
    fn published_chain_children_and_logical_limits_stay_immutable() {
        let limits = TreeLimits::new(64, 64, 64);
        let middle = GreenNode::new(
            NodeKind::Syntax(SyntaxKind::PrimaryType),
            [chain_leaf().into()],
            limits,
        )
        .unwrap();
        let identity = middle.id();
        let top = GreenNode::new(
            NodeKind::Syntax(SyntaxKind::Type),
            [middle.clone().into()],
            limits,
        )
        .unwrap();
        assert_eq!(top.child(0).unwrap().into_node().unwrap().id(), identity);
        assert_eq!(middle.element_count(), 3);
        assert_eq!(
            GreenNode::new(
                NodeKind::Syntax(SyntaxKind::Type),
                [middle.clone().into()],
                TreeLimits::new(64, 3, 64)
            ),
            Err(TreeError::LimitExceeded(TreeLimit::Elements))
        );
        assert_eq!(
            GreenNode::new(
                NodeKind::Syntax(SyntaxKind::Type),
                [middle.into()],
                TreeLimits::new(64, 64, 2)
            ),
            Err(TreeError::LimitExceeded(TreeLimit::OpenNodeDepth))
        );
    }
}
