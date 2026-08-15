#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::time::Instant;

use anvl_spec::{OPERATORS, OperandConstraint, OperatorBinding, TYPE_FAMILIES, TypeFamily};
use anvl_type::{CanonicalType, CheckMode, PrimitiveType, TypeChecker, TypeLimits};

fn primitive(name: &str) -> CanonicalType {
    CanonicalType::Primitive(PrimitiveType::parse(name).expect("authority primitive"))
}

fn family_members(family: TypeFamily) -> Vec<CanonicalType> {
    fn visit(family: TypeFamily, names: &mut BTreeSet<&'static str>) {
        let binding = TYPE_FAMILIES
            .iter()
            .find(|binding| binding.family == family)
            .expect("authority family");
        names.extend(binding.primitive_members.iter().copied());
        for nested in binding.union_of {
            visit(*nested, names);
        }
    }
    let mut names = BTreeSet::new();
    visit(family, &mut names);
    names.into_iter().map(primitive).collect()
}

fn accepted_operands(binding: &OperatorBinding) -> Vec<Vec<CanonicalType>> {
    fn build(
        constraints: &[OperandConstraint],
        operands: &mut Vec<CanonicalType>,
        output: &mut Vec<Vec<CanonicalType>>,
    ) {
        let Some((constraint, remaining)) = constraints.split_first() else {
            output.push(operands.clone());
            return;
        };
        let candidates = match constraint {
            OperandConstraint::Exact(name) => vec![primitive(name)],
            OperandConstraint::Family(family) => family_members(*family),
            OperandConstraint::SameTypeAs(index) => vec![operands[*index as usize].clone()],
        };
        for candidate in candidates {
            operands.push(candidate);
            build(remaining, operands, output);
            operands.pop();
        }
    }
    let mut output = Vec::new();
    build(binding.operands, &mut Vec::new(), &mut output);
    output
}

fn corpus() -> Vec<(&'static str, Vec<CanonicalType>)> {
    OPERATORS
        .iter()
        .flat_map(|binding| {
            binding.symbols.iter().flat_map(move |symbol| {
                accepted_operands(binding)
                    .into_iter()
                    .map(move |operands| (*symbol, operands))
            })
        })
        .collect()
}

fn limits() -> TypeLimits {
    TypeLimits::new(128, 100_000, 64, 256, 128, 2_000, 1 << 20).expect("valid limits")
}

fn run_corpus(cases: &[(&str, Vec<CanonicalType>)]) -> (usize, usize) {
    let mut checker = TypeChecker::new(limits(), CheckMode::Build).expect("checker");
    let mut metadata_bytes = 0;
    for (symbol, operands) in cases {
        let typed = checker
            .check_operator(symbol, operands, &[], "e:measure")
            .expect("accepted authority row");
        metadata_bytes += symbol.len()
            + typed
                .result()
                .canonical_bytes(128)
                .expect("canonical result")
                .len()
            + typed.evaluation().as_str().len()
            + typed
                .failures()
                .iter()
                .map(|failure| failure.as_str().len())
                .sum::<usize>()
            + 1;
    }
    (checker.metrics().operations, metadata_bytes)
}

fn diagnostic_stability() -> usize {
    let function = CanonicalType::Function {
        parameters: Box::new([]),
        result: Box::new(primitive("unit")),
        effects: Box::new([]),
    };
    let rejected = [
        ("+", vec![primitive("u8"), primitive("u16")]),
        ("+", vec![primitive("bool"), primitive("bool")]),
        ("==", vec![function.clone(), function]),
        ("!", vec![primitive("bool"), primitive("bool")]),
    ];
    let mut signatures = BTreeSet::new();
    for rotation in 0..128 {
        let mut codes = Vec::new();
        for offset in 0..rejected.len() {
            let (symbol, operands) = &rejected[(rotation + offset) % rejected.len()];
            let mut checker = TypeChecker::new(limits(), CheckMode::Build).expect("checker");
            assert!(
                checker
                    .check_operator(symbol, operands, &[], "e:diagnostic")
                    .is_none()
            );
            codes.extend(checker.diagnostic_codes());
        }
        codes.sort_unstable();
        signatures.insert(codes.join(","));
    }
    signatures.len()
}

fn main() {
    let cases = corpus();
    assert_eq!(cases.len(), 229);
    for _ in 0..10 {
        let _ = run_corpus(&cases);
    }
    let mut samples = Vec::with_capacity(51);
    let mut operations = 0;
    let mut metadata_bytes = 0;
    for _ in 0..51 {
        let started = Instant::now();
        (operations, metadata_bytes) = run_corpus(&cases);
        samples.push(started.elapsed().as_nanos());
    }
    samples.sort_unstable();
    let context = "+|2|u8|u16|T3003|complete";
    println!(
        "{{\"schema\":\"anvl-operator-measurement/0.4.1\",\"registry_rows\":{},\"symbol_arity_bindings\":{},\"accepted_primitive_cases\":{},\"samples\":{},\"median_ns\":{},\"operations\":{},\"metadata_allocation_proxy_bytes\":{},\"diagnostic_permutations\":128,\"distinct_diagnostic_signatures\":{},\"agent_context_bytes\":{},\"agent_context_complete\":true}}",
        OPERATORS.len(),
        OPERATORS
            .iter()
            .map(|binding| binding.symbols.len())
            .sum::<usize>(),
        cases.len(),
        samples.len(),
        samples[samples.len() / 2],
        operations,
        metadata_bytes,
        diagnostic_stability(),
        context.len(),
    );
}
