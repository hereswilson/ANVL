//! Diagnostic experiment: equal subjects are observations, not passing safety tests.
use anvl_elaborate::compile_source;
use anvl_runtime::TargetPointerWidth;
use anvl_type::CanonicalType;

fn main() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut identities = Vec::new();
        for fields in [
            "value: u32,",
            "value: bool,",
            "other: u32,",
            "value: u32, extra: u32,",
        ] {
            let source = format!(
                "module main; struct Item {{ {fields} }} fn main() -> u32 !{{}} {{ 0_u32 }}"
            );
            let compiled = compile_source(source.as_bytes(), target).unwrap();
            let symbol = compiled
                .semantic
                .nodes()
                .iter()
                .find_map(|node| match node.ty() {
                    CanonicalType::Nominal { symbol, .. } => Some(symbol.as_ref()),
                    _ => None,
                })
                .unwrap();
            let identity = compiled.semantic.subject(symbol).unwrap().clone();
            println!("{target:?} {fields} {identity:?}");
            identities.push(identity);
        }
        println!(
            "{target:?} all_layout_subjects_equal={}",
            identities.windows(2).all(|pair| pair[0] == pair[1])
        );
    }
}
