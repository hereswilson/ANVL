use super::*;

/// Build-local source identity. Transparent syntax wrappers intentionally share
/// a key when they have the same range, as they did with textual identities.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SourceExpressionId {
    module: usize,
    start: usize,
    end: usize,
}

impl SourceExpressionId {
    pub const fn new(module: usize, start: usize, end: usize) -> Self {
        Self { module, start, end }
    }

    pub const fn module(self) -> usize {
        self.module
    }
    pub const fn start(self) -> usize {
        self.start
    }
    pub const fn end(self) -> usize {
        self.end
    }
}

/// Diagnostic labels are rendered only when they are retained or displayed.
pub trait ExpressionSubject {
    fn expression_text(&self, modules: &[Box<str>]) -> Box<str>;
    fn source_id(&self) -> Option<SourceExpressionId> {
        None
    }
}

impl ExpressionSubject for SourceExpressionId {
    fn expression_text(&self, modules: &[Box<str>]) -> Box<str> {
        format!(
            "{}:{:020}:{:020}",
            modules[self.module], self.start, self.end
        )
        .into()
    }
    fn source_id(&self) -> Option<SourceExpressionId> {
        Some(*self)
    }
}

impl ExpressionSubject for str {
    fn expression_text(&self, _: &[Box<str>]) -> Box<str> {
        self.into()
    }
}

impl ExpressionSubject for String {
    fn expression_text(&self, _: &[Box<str>]) -> Box<str> {
        self.as_str().into()
    }
}

impl ExpressionSubject for Box<str> {
    fn expression_text(&self, _: &[Box<str>]) -> Box<str> {
        self.clone()
    }
}

pub fn source_expression_id(module: &ResolvedModule, node: &SyntaxNode) -> SourceExpressionId {
    let span = node.text_range();
    SourceExpressionId::new(module.source_ordinal(), span.start, span.end)
}

impl<T: ExpressionSubject + ?Sized> ExpressionSubject for &T {
    fn expression_text(&self, modules: &[Box<str>]) -> Box<str> {
        (**self).expression_text(modules)
    }
    fn source_id(&self) -> Option<SourceExpressionId> {
        (**self).source_id()
    }
}
impl From<&SourceExpressionId> for SourceExpressionId {
    fn from(id: &SourceExpressionId) -> Self {
        *id
    }
}
