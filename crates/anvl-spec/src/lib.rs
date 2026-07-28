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

    #[test]
    fn source_encoding_diagnostics_are_stable() {
        let diagnostic = |code| {
            DIAGNOSTICS
                .iter()
                .find(|diagnostic| diagnostic.code == code)
                .unwrap()
        };

        assert_eq!(diagnostic("L1001").category, "invalid_utf8");
        assert_eq!(diagnostic("L1002").category, "forbidden_bidi_control");
        assert_eq!(diagnostic("L1003").category, "forbidden_bom");
        assert_eq!(diagnostic("L1004").category, "bare_carriage_return");

        assert_eq!(SOURCE_INVALID_SEQUENCE_DIAGNOSTIC, "L1001");
        assert_eq!(SOURCE_BIDI_CONTROL_DIAGNOSTIC, "L1002");
        assert_eq!(SOURCE_BOM_DIAGNOSTIC, "L1003");
        assert_eq!(SOURCE_BARE_CR_DIAGNOSTIC, "L1004");
        assert_eq!(SOURCE_BYTE_SPAN_CONVENTION, "zero_based_half_open");
        assert_eq!(SOURCE_COLUMN_INDEXING, "zero_based_unicode_scalar");
    }
}
