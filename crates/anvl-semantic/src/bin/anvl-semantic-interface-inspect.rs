use anvl_semantic::{
    DeclarationKind, DigestDescriptor, HashContext, SemanticLimits, SourceInterfaceEntry,
    source_interface,
};
use anvl_type::{CanonicalType, PrimitiveType};

const SYMBOL: &str = "s:sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn digest(domain: &str, value: char) -> DigestDescriptor {
    DigestDescriptor::parse(
        "anvl-digest/1",
        domain,
        "sha256",
        &value.to_string().repeat(64),
    )
    .unwrap()
}

fn main() {
    let context = HashContext::new(
        "core0-2026",
        "anvl-semantic/1",
        digest("anvl-rule-set-v1", '1'),
        digest("anvl-semantic-configuration-v1", '2'),
    )
    .unwrap();
    let limits = SemanticLimits::new(
        8,
        16,
        32,
        1024,
        16,
        32,
        16,
        32,
        16 * 1024,
        16 * 1024,
        32,
        16,
        16,
        32 * 1024,
    )
    .unwrap();
    let entry = SourceInterfaceEntry::new(
        true,
        "answer",
        SYMBOL,
        DeclarationKind::Const,
        0,
        CanonicalType::Primitive(PrimitiveType::U8),
    )
    .constant_value([1_u8]);
    println!(
        "{}",
        source_interface(&context, &[entry], limits)
            .unwrap()
            .inspection_json()
            .unwrap()
    );
}
