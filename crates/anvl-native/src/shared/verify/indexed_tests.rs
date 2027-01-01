use super::super::tests::{compile, draft};
use super::*;

#[test]
fn indexed_addresses_bind_the_parameter_guard_token_and_reload() {
    let source = compile(
        "module main;
         fn change(inout a:u8, inout b:u8) -> u8 !{panic} {
             a = a + 50; b = b + 70; 1 / 0
         }
         fn main(inout row:[u8;3], inout other:[u8;3]) -> u8 !{panic} {
             change(inout row[2], inout row[0])
         }",
    );
    let program = draft(&source);
    verify(
        &source,
        program.clone(),
        Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap();
    let entry = program.entry as usize;
    let f = &program.functions[entry];
    let indexed: Vec<_> = f
        .operations
        .iter()
        .enumerate()
        .filter_map(|(pos, op)| match op {
            Op::IndexAddress {
                result,
                index,
                guard,
                ..
            } => Some((pos, *result, *index, *guard)),
            _ => None,
        })
        .collect();
    assert_eq!(indexed.len(), 2);
    let (first, x, i, _) = indexed[0];
    let (second, y, j, _) = indexed[1];
    let other = match f.operations[f.blocks[0].operations.start + 1] {
        Op::ParameterAddress { result, ordinal: 1 } => result,
        _ => panic!("missing second entry address"),
    };
    let reject = |mutate: &dyn Fn(&mut Function), reason: &'static str| {
        let mut bad = program.clone();
        mutate(&mut bad.functions[entry]);
        assert_eq!(
            verify(&source, bad, Limits::default(), NonZeroUsize::MIN),
            Err(Error::Invalid(reason))
        );
    };
    reject(
        &|f| {
            if let Op::IndexAddress { base, .. } = &mut f.operations[first] {
                *base = other;
            }
        },
        "indexed parameter binding",
    );
    reject(
        &|f| {
            if let Op::IndexAddress { base, .. } = &mut f.operations[first] {
                *base = x;
            }
        },
        "definition does not dominate use",
    );
    reject(
        &|f| {
            if let Op::IndexAddress { guard, .. } = &mut f.operations[second] {
                *guard = u32::MAX;
            }
        },
        "bounds guard",
    );
    reject(
        &|f| {
            if let Op::IndexAddress { index, .. } = &mut f.operations[first] {
                *index = u32::MAX;
            }
        },
        "undefined value",
    );
    reject(
        &|f| {
            f.origins[second] = f.origins[first];
        },
        "call access source binding",
    );
    // The second address uses a valid, dominating pair from the first loan.
    reject(
        &|f| {
            let guard = indexed[0].3;
            if let Op::IndexAddress {
                index,
                guard: target,
                ..
            } = &mut f.operations[second]
            {
                *index = i;
                *target = guard;
            }
        },
        "indexed source binding",
    );
    reject(
        &|f| {
            let op = f
                .operations
                .iter_mut()
                .find(|op| matches!(op, Op::Constant {result, ..} if *result == j))
                .unwrap();
            *op = Op::constant(j, 2);
        },
        "indexed constant binding",
    );
    reject(
        &|f| {
            let args = f
                .operations
                .iter()
                .find_map(|op| match op {
                    Op::Call { arguments, .. } => Some(arguments.start as usize),
                    _ => None,
                })
                .unwrap();
            f.call_argument_data.swap(args, args + 1);
        },
        "call access source binding",
    );
    reject(
        &|f| {
            let op = f
                .operations
                .iter_mut()
                .find(|op| matches!(op, Op::Load {address, ..} if *address == y))
                .unwrap();
            if let Op::Load { address, .. } = op {
                *address = x;
            }
        },
        "indexed reload binding",
    );
}

#[test]
fn indexed_reload_results_follow_their_checked_success_projections() {
    use anvl_runtime::{IntegerWidth, Outcome, RuntimeValue};
    let source = compile(
        "module main;
         fn change(inout a:u8, inout b:u8) -> u8 !{panic} {
             a = a + 50; b = b + 70; 11
         }
         fn main(inout row:[u8;3]) -> u8 !{panic} {
             change(inout row[2], inout row[0])
         }",
    );
    let program = draft(&source);
    let verified = verify(
        &source,
        program.clone(),
        Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap();
    let byte = |value| RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value,
    };
    let row = |values: [u128; 3]| RuntimeValue::Array(Box::new(values.map(byte)));
    let seen = interpret(&verified, &[row([2, 5, 9])], ExecutionLimits::default()).unwrap();
    assert_eq!(seen.outcome(), Some(&Outcome::Return(byte(11))));
    assert_eq!(seen.inout_outputs(), &[row([72, 5, 59])]);

    // Both addresses and the order of the reads stay valid. Exchanging just
    // the destinations feeds the wrong bytes to the two writebacks.
    let mut bad = program;
    let ops = &mut bad.functions[bad.entry as usize].operations;
    let mut loads = ops.iter_mut().filter_map(|op| match op {
        Op::Load { result, .. } => Some(result),
        _ => None,
    });
    std::mem::swap(loads.next().unwrap(), loads.next().unwrap());
    assert!(loads.next().is_none());
    assert_eq!(
        verify(&source, bad, Limits::default(), NonZeroUsize::MIN),
        Err(Error::Invalid("indexed reload projection"))
    );
}
