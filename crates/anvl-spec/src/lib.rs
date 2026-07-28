#![forbid(unsafe_code)]

mod generated;

pub use generated::*;

pub fn is_keyword(value: &str) -> bool {
    KEYWORDS.contains(&value)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn generated_bindings_are_internally_consistent() {
        assert_eq!(RULES.len(), RULE_COUNT);
        assert_eq!(OBLIGATIONS.len(), OBLIGATION_COUNT);
        assert_eq!(DIAGNOSTICS.len(), DIAGNOSTIC_COUNT);

        let mut ids = HashSet::new();
        assert!(KEYWORDS.iter().all(|value| ids.insert(*value)));

        ids.clear();
        assert!(RULES.iter().all(|rule| ids.insert(rule.id)));
        assert!(
            OBLIGATIONS
                .iter()
                .all(|obligation| ids.contains(obligation.rule_id))
        );

        ids.clear();
        assert!(
            OBLIGATIONS
                .iter()
                .all(|obligation| ids.insert(obligation.id))
        );

        ids.clear();
        assert!(
            DIAGNOSTICS
                .iter()
                .all(|diagnostic| ids.insert(diagnostic.code))
        );

        ids.clear();
        assert!(
            SCHEMAS
                .iter()
                .all(|schema| ids.insert(schema.id) && !schema.json.is_empty())
        );

        ids.clear();
        assert!(
            TYPE_FAMILIES
                .iter()
                .all(|family| ids.insert(family.family.as_str()))
        );
    }
}
