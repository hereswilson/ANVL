use super::*;
use anvl_semantic::{
    AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits, CheckedNominalContext,
};
use std::collections::HashMap;

pub(super) type InstanceKey = (Box<str>, Box<[CanonicalType]>);

pub(super) struct InstancePlan<'a> {
    pub functions: Vec<(&'a Symbol, SyntaxNode, Box<[CanonicalType]>)>,
    pub indexes: HashMap<InstanceKey, DefinitionIndex>,
    pub subjects: Box<[DigestDescriptor]>,
    pub context: Arc<CheckedNominalContext>,
}

pub(super) fn plan<'a>(
    source: &[(&'a Symbol, SyntaxNode)],
    checked: &CheckedGraph,
    semantic: &BuildMetadata,
    entry: &str,
    limits: ElaborationLimits,
) -> Result<InstancePlan<'a>, ElaborationError> {
    let context = semantic
        .nominal_context()
        .ok_or(ElaborationError::InvalidInput)?;
    if let Some((symbol, _)) = source
        .iter()
        .find(|(symbol, _)| symbol.id() == entry && symbol.generic_arity() != 0)
    {
        let span = symbol.span();
        return Err(ElaborationError::Rejected {
            expression: format!("main:{}:{}", span.start, span.end).into(),
            code: "CLI0001",
            message: "`main` cannot have type parameters, because no call says which types to use."
                .into(),
        });
    }
    let mut functions = Vec::new();
    let mut indexes = HashMap::<InstanceKey, DefinitionIndex>::new();
    let every_function =
        limits.every_function || source.iter().all(|(symbol, _)| symbol.generic_arity() == 0);
    for (symbol, node) in source.iter().filter(|(symbol, _)| {
        symbol.generic_arity() == 0 && (every_function || symbol.id() == entry)
    }) {
        indexes.insert(
            (symbol.id().into(), Box::new([])),
            DefinitionIndex::new(functions.len() as u32),
        );
        functions.push((*symbol, node.clone(), Box::<[CanonicalType]>::default()));
    }
    let definitions = source
        .iter()
        .map(|(symbol, node)| (symbol.id(), (*symbol, node)))
        .collect::<BTreeMap<_, _>>();
    let mut uses = BTreeMap::<&str, Vec<_>>::new();
    for usage in checked.lowering_facts().function_uses() {
        uses.entry(usage.owner()).or_default().push(usage);
    }
    let mut budget = AdmissionBudget::new(
        AdmissionLimits::new(
            limits.max_nodes.saturating_mul(32),
            limits.max_nodes.saturating_mul(32),
            limits.max_depth,
        )
        .ok_or(ElaborationError::InvalidInput)?,
    );
    let mut counts = BTreeMap::<&str, usize>::new();
    let mut next = 0;
    while next < functions.len() {
        let (symbol, _, arguments) = functions[next].clone();
        for usage in uses.get(symbol.id()).into_iter().flatten() {
            let Some((target, node)) = definitions.get(usage.definition()) else {
                continue;
            };
            let arguments = usage
                .arguments()
                .iter()
                .map(|ty| {
                    context
                        .instantiate_closed_type(
                            ty,
                            &arguments,
                            checked.target_pointer_width(),
                            &mut budget,
                        )
                        .map_err(|error| match error {
                            AdmissionError::Limit(AdmissionLimit::TypeParts) => {
                                ElaborationError::Rejected {
                                    expression: usage.expression().into(),
                                    code: "T3007",
                                    message: pipeline::TYPE_TOO_LARGE.into(),
                                }
                            }
                            _ => ElaborationError::LimitExceeded("instantiation_types"),
                        })
                })
                .collect::<Result<Box<[_]>, _>>()?;
            let key = (Box::<str>::from(target.id()), arguments.clone());
            if indexes.contains_key(&key) {
                continue;
            }
            let count = *counts.entry(target.id()).or_default();
            if target.generic_arity() != 0
                && (count == 8192 || counts_total(&counts) == limits.max_instantiations)
            {
                return Err(ElaborationError::GenericLimit {
                    definition: target.name().into(),
                    expression: usage.expression().into(),
                    count: *counts.get(target.id()).unwrap_or(&0),
                    total: counts_total(&counts),
                });
            }
            if target.generic_arity() != 0 {
                *counts.get_mut(target.id()).expect("inserted count") += 1;
            }
            indexes.insert(key, DefinitionIndex::new(functions.len() as u32));
            functions.push((*target, (*node).clone(), arguments));
        }
        next += 1;
    }
    let instances = functions
        .iter()
        .map(|(symbol, _, arguments)| (symbol.id(), arguments.as_ref()))
        .collect::<Vec<_>>();
    let (context, subjects) = semantic
        .instantiate_functions(checked, &instances, &mut budget)
        .map_err(|_| ElaborationError::LimitExceeded("instantiation_types"))?;
    Ok(InstancePlan {
        functions,
        indexes,
        subjects,
        context,
    })
}

fn counts_total(counts: &BTreeMap<&str, usize>) -> usize {
    counts.values().sum()
}
