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

#[derive(Clone)]
pub(super) struct ExpressionLabel {
    source: Option<SourceExpressionId>,
    modules: Arc<[Box<str>]>,
    text: std::sync::OnceLock<Box<str>>,
}

impl ExpressionLabel {
    pub(super) fn new(
        subject: &(impl ExpressionSubject + ?Sized),
        modules: &Arc<[Box<str>]>,
    ) -> Self {
        let source = subject.source_id();
        let text = std::sync::OnceLock::new();
        if source.is_none() {
            let _ = text.set(subject.expression_text(modules));
        }
        Self {
            source,
            modules: modules.clone(),
            text,
        }
    }

    pub(super) fn as_str(&self) -> &str {
        self.text.get_or_init(|| {
            self.source
                .expect("source label")
                .expression_text(&self.modules)
        })
    }

    fn same_source(&self, other: &Self) -> bool {
        self.source.is_some()
            && self.source == other.source
            && Arc::ptr_eq(&self.modules, &other.modules)
    }
}

impl fmt::Debug for ExpressionLabel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_str().fmt(f)
    }
}
impl PartialEq for ExpressionLabel {
    fn eq(&self, other: &Self) -> bool {
        self.same_source(other) || self.as_str() == other.as_str()
    }
}
impl Eq for ExpressionLabel {}
impl PartialOrd for ExpressionLabel {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for ExpressionLabel {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if self.same_source(other) {
            std::cmp::Ordering::Equal
        } else {
            self.as_str().cmp(other.as_str())
        }
    }
}
impl ExpressionSubject for ExpressionLabel {
    fn expression_text(&self, _: &[Box<str>]) -> Box<str> {
        self.as_str().into()
    }
    fn source_id(&self) -> Option<SourceExpressionId> {
        self.source
    }
}

#[cfg(test)]
mod label_tests {
    use super::*;
    #[test]
    fn lazy_labels_keep_lexical_order_and_ignore_cache_state() {
        let modules: Arc<[Box<str>]> = vec!["z".into(), "a".into()].into();
        let label = ExpressionLabel::new(&SourceExpressionId::new(0, 2, 9), &modules);
        let clone = label.clone();
        assert!(label.text.get().is_none());
        assert_eq!(
            label.as_str(),
            "z:00000000000000000002:00000000000000000009"
        );
        assert_eq!(label, clone);
        assert!(clone.text.get().is_none());
        let earlier = ExpressionLabel::new(&SourceExpressionId::new(1, 10, 20), &modules);
        assert!(earlier < label);
        assert_eq!(ExpressionLabel::new(label.as_str(), &modules), label);
    }
}
