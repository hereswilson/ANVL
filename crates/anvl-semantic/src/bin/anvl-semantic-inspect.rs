use anvl_semantic::{
    DeclarationKind, DefinitionSpec, DigestDescriptor, HashContext, NodeSpec, SemanticGraphBuilder,
    SemanticKind, SemanticLevel, SemanticLimits, SourceOrigin,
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
    let mut builder = SemanticGraphBuilder::new(SemanticLevel::Elaborated, context, limits);
    let provenance = builder
        .add_source_origin(SourceOrigin::new("representative.anvl", 1, 0, 1).unwrap())
        .unwrap();
    let root = builder
        .add_node(
            NodeSpec::new(
                SemanticKind::Literal,
                CanonicalType::Primitive(PrimitiveType::U8),
                provenance,
            )
            .integer(false, 8, None, 1)
            .unwrap(),
        )
        .unwrap();
    builder
        .add_definition(DefinitionSpec::new(SYMBOL, DeclarationKind::Const, root))
        .unwrap();
    let graph = builder.finish_build().unwrap();
    println!("{}", graph.inspection_json().unwrap());
}
