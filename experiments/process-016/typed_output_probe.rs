//! Isolated proposal model, NOT ANVL runtime/admission or evidence of authentic execution.
//! Flat nominal/generic tokens and byte vectors stand in for checked recursive values.
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind { Return, Panic, Abort, None }
#[derive(Clone, Copy, Debug, PartialEq)]
enum Error { Context, Contradiction, Type, Limit, InvalidBudget, Reservation }
#[derive(Debug)]
struct Payload { nominal: u8, generic: u8, bytes: Vec<u8>, drops: Rc<Cell<usize>> }
impl Drop for Payload {
    fn drop(&mut self) { self.drops.set(self.drops.get() + 1); }
}
#[derive(Debug)]
struct Observation {
    context: u64, entry: u64, target: u8,
    kind: Kind, complete: bool, invalid: bool, limit: bool,
    returned: Option<Payload>, inout: Vec<Payload>, events: Vec<String>,
}
#[derive(Debug)]
struct Typed(Payload); // private, non-Clone proof wrapper
#[derive(Debug)]
struct Envelope { raw: Observation, returned: Option<Typed>, inout: Vec<Typed> }
impl Envelope {
    // Prototype only: collect may allocate. Production reconstruction must reserve
    // before consuming this envelope and retain it on recoverable reservation failure.
    fn into_raw(self) -> Observation {
        let mut raw = self.raw;
        raw.returned = self.returned.map(|value| value.0);
        raw.inout = self.inout.into_iter().map(|value| value.0).collect();
        raw
    }
}
#[derive(Debug)]
enum Export { Typed(Envelope), Stopped(Observation) }
#[derive(Debug)]
struct Failure { original: Observation, reason: Error }
struct Contract { context: u64, entry: u64, target: u8, result: (u8,u8), inout: Vec<(u8,u8)> }
struct Budget { remaining: usize }
impl Budget {
    fn new(nodes: usize) -> Result<Self, Error> {
        if nodes == 0 { Err(Error::InvalidBudget) } else { Ok(Self { remaining: nodes }) }
    }
    fn charge(&mut self) -> Result<(), Error> {
        self.remaining = self.remaining.checked_sub(1).ok_or(Error::Limit)?;
        Ok(())
    }
}
fn validate(raw: &Observation, contract: &Contract, budget: &mut Budget) -> Result<bool, Error> {
    if (raw.context, raw.entry, raw.target) != (contract.context, contract.entry, contract.target) {
        return Err(Error::Context);
    }
    // Candidate coherence matrix, not accepted runtime policy.
    if !raw.complete {
        return if raw.kind == Kind::None && raw.returned.is_none() && raw.invalid != raw.limit { Ok(false) }
            else { Err(Error::Contradiction) };
    }
    if raw.invalid || raw.limit || raw.kind == Kind::None
        || (raw.kind == Kind::Return) != raw.returned.is_some() {
        return Err(Error::Contradiction);
    }
    if raw.inout.len() != contract.inout.len() { return Err(Error::Type); }
    fn payload(value: &Payload, expected: (u8,u8), budget: &mut Budget) -> Result<(), Error> {
        budget.charge()?;
        if (value.nominal, value.generic) != expected { return Err(Error::Type); }
        for _ in &value.bytes { budget.charge()?; }
        Ok(())
    }
    if let Some(value) = &raw.returned { payload(value, contract.result, budget)?; }
    for (value, expected) in raw.inout.iter().zip(&contract.inout) { payload(value, *expected, budget)?; }
    Ok(true)
}
fn export(raw: Observation, contract: &Contract, budget: &mut Budget) -> Result<Export, Failure> {
    export_with_reservation(raw, contract, budget, false)
}
fn export_with_reservation(mut raw: Observation, contract: &Contract, budget: &mut Budget, simulate_failure: bool) -> Result<Export, Failure> {
    match validate(&raw, contract, budget) {
        Err(reason) => Err(Failure { original: raw, reason }),
        Ok(false) => Ok(Export::Stopped(raw)),
        Ok(true) => {
            let mut inout = Vec::new();
            if simulate_failure || inout.try_reserve_exact(raw.inout.len()).is_err() {
                return Err(Failure { original: raw, reason: Error::Reservation });
            }
            let returned = raw.returned.take().map(Typed);
            for value in std::mem::take(&mut raw.inout) { inout.push(Typed(value)); }
            Ok(Export::Typed(Envelope { raw, returned, inout }))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture(kind: Kind, bytes: usize) -> (Observation, Contract, Rc<Cell<usize>>) {
        let drops = Rc::new(Cell::new(0));
        let payload = |generic| Payload { nominal: 7, generic, bytes: vec![9; bytes], drops: drops.clone() };
        (Observation { context: 11, entry: 22, target: 64, kind,
            complete: kind != Kind::None, invalid: false, limit: kind == Kind::None,
            returned: (kind == Kind::Return).then(|| payload(1)),
            inout: vec![payload(1), payload(2)],
            events: vec!["host:write completed".into(), "alloc:success".into()],
        }, Contract { context: 11, entry: 22, target: 64, result: (7,1), inout: vec![(7,1),(7,2)] }, drops)
    }
    fn fingerprint(raw: &Observation) -> String { format!("{raw:?}") }
    fn typed(raw: Observation, contract: &Contract, nodes: usize) -> Envelope {
        match export(raw, contract, &mut Budget::new(nodes).unwrap()).unwrap() {
            Export::Typed(value) => value, Export::Stopped(_) => panic!("expected typed"),
        }
    }
    #[test]
    fn late_failure_preserves_everything_without_partial_export() {
        let (raw, contract, drops) = fixture(Kind::Return, 2);
        let before = fingerprint(&raw);
        let pointer = raw.inout[1].bytes.as_ptr();
        let failure = export(raw, &contract, &mut Budget::new(8).unwrap()).unwrap_err();
        assert_eq!(failure.reason, Error::Limit); // all 3 values need 9 nodes
        assert_eq!(fingerprint(&failure.original), before);
        assert_eq!(failure.original.events, ["host:write completed", "alloc:success"]);
        assert_eq!(failure.original.inout[1].bytes.as_ptr(), pointer);
        assert_eq!(drops.get(), 0);
        drop(failure);
        assert_eq!(drops.get(), 3);
    }
    #[test]
    fn exact_budget_move_and_consuming_recovery_keep_payload_allocations() {
        for target in [32,64] {
        for kind in [Kind::Return, Kind::Panic, Kind::Abort] {
            let (mut raw, mut contract, drops) = fixture(kind, 2);
            raw.target = target;
            contract.target = target;
            let before = fingerprint(&raw);
            let addresses: Vec<_> = raw.returned.iter().chain(raw.inout.iter())
                .map(|v| (v.bytes.as_ptr(), v.bytes.capacity())).collect();
            let nodes = addresses.len() * 3;
            let mut budget = Budget::new(nodes).unwrap();
            let Export::Typed(envelope) = export(raw, &contract, &mut budget).unwrap() else { panic!() };
            assert_eq!(budget.remaining, 0);
            assert_eq!(drops.get(), 0);
            let raw = envelope.into_raw();
            assert_eq!(fingerprint(&raw), before);
            assert_eq!(raw.returned.iter().chain(raw.inout.iter())
                .map(|v| (v.bytes.as_ptr(), v.bytes.capacity())).collect::<Vec<_>>(), addresses);
            drop(raw);
            assert_eq!(drops.get(), addresses.len());
        }
        }
    }
    #[test]
    fn context_precedes_type_and_limit_and_stopped_is_untyped() {
        for field in 0..3 {
            let (mut raw, contract, _) = fixture(Kind::Return, 2);
            match field { 0 => raw.context += 1, 1 => raw.entry += 1, _ => raw.target = 32 }
            raw.inout[0].generic = 99;
            assert_eq!(export(raw, &contract, &mut Budget::new(1).unwrap()).unwrap_err().reason, Error::Context);
        }
        for invalid in [false, true] {
            let (mut raw, contract, _) = fixture(Kind::None, 2);
            raw.invalid = invalid;
            raw.limit = !invalid;
            let before = fingerprint(&raw);
            match export(raw, &contract, &mut Budget::new(1).unwrap()).unwrap() {
                Export::Stopped(raw) => assert_eq!(fingerprint(&raw), before),
                Export::Typed(_) => panic!("stopped execution exported values"),
            }
        }
    }
    #[test]
    fn exact_types_order_coherence_and_first_failure() {
        for mutation in 0..8 {
            let (mut raw, contract, _) = fixture(Kind::Return, 2);
            let expected = match mutation {
                0 => { raw.returned.as_mut().unwrap().nominal = 8; Error::Type },
                1 => { raw.returned.as_mut().unwrap().generic = 2; Error::Type },
                2 => { raw.inout.swap(0,1); Error::Type },
                3 => { raw.inout.pop(); Error::Type },
                4 => { raw.complete = false; Error::Contradiction },
                5 => { raw.invalid = true; Error::Contradiction },
                6 => { raw.limit = true; Error::Contradiction },
                _ => { raw.returned = None; Error::Contradiction },
            };
            assert_eq!(export(raw, &contract, &mut Budget::new(100).unwrap()).unwrap_err().reason, expected);
        }
        let (mut raw, contract, _) = fixture(Kind::Return, 2);
        raw.inout[1].generic = 9;
        assert_eq!(export(raw, &contract, &mut Budget::new(6).unwrap()).unwrap_err().reason, Error::Limit);
        assert!(matches!(Budget::new(0), Err(Error::InvalidBudget)));
    }
    #[test]
    fn raw_revalidation_preserves_generic_token_and_shared_fuel() {
        let (raw, contract, _) = fixture(Kind::Return, 2);
        let envelope = typed(raw, &contract, 9);
        let raw = envelope.into_raw();
        let mut budget = Budget::new(9).unwrap();
        assert_eq!(validate(&raw, &contract, &mut budget), Ok(true));
        assert_eq!(validate(&raw, &contract, &mut budget), Err(Error::Limit));
        let wrong = Contract { result: (7,2), ..contract };
        assert_eq!(validate(&raw, &wrong, &mut Budget::new(9).unwrap()), Err(Error::Type));
    }
    #[test]
    fn retained_byte_capacity_comparison_is_not_rss() {
        let (raw, contract, drops) = fixture(Kind::Return, 1_048_576);
        let original: usize = raw.returned.iter().chain(raw.inout.iter()).map(|v| v.bytes.capacity()).sum();
        let baseline: Vec<Vec<u8>> = raw.returned.iter().chain(raw.inout.iter()).map(|v| v.bytes.clone()).collect();
        let clone_capacity: usize = baseline.iter().map(Vec::capacity).sum();
        assert_eq!(original, 3_145_728);
        assert_eq!(clone_capacity, original);
        drop(baseline);
        let envelope = typed(raw, &contract, original + 3);
        let raw = envelope.into_raw();
        let moved: usize = raw.returned.iter().chain(raw.inout.iter()).map(|v| v.bytes.capacity()).sum();
        assert_eq!(moved, original);
        assert_eq!(drops.get(), 0);
        println!("payload_capacity_bytes: move={moved}, raw_plus_clone={}, extra_move=0; excludes wrapper/vector metadata, allocator traffic, RSS", original + clone_capacity);
    }
    #[test]
    fn reservation_failure_is_recoverable_before_moves_without_refund() {
        let (raw, contract, drops) = fixture(Kind::Return, 2);
        let before = fingerprint(&raw);
        let mut budget = Budget::new(9).unwrap();
        let failure = export_with_reservation(raw, &contract, &mut budget, true).unwrap_err();
        assert_eq!(failure.reason, Error::Reservation);
        assert_eq!(fingerprint(&failure.original), before);
        assert_eq!(drops.get(), 0);
        assert_eq!(budget.remaining, 0);
        // Simulated fallible Vec reservation is not an OOM-abort recovery guarantee.
    }
    #[test]
    fn exhaustive_header_matrix() {
        let mut cases = 0;
        for complete in [false,true] { for kind in [Kind::Return,Kind::Panic,Kind::Abort,Kind::None] {
        for returned in [false,true] { for limit in [false,true] { for invalid in [false,true] {
            let (mut raw, contract, _) = fixture(Kind::Return, 2);
            raw.complete = complete; raw.kind = kind; raw.limit = limit; raw.invalid = invalid;
            if !returned { raw.returned = None; }
            let expected = if complete && !limit && !invalid && kind != Kind::None
                && returned == (kind == Kind::Return) { Ok(true) }
                else if !complete && kind == Kind::None && !returned && limit != invalid { Ok(false) }
                else { Err(Error::Contradiction) };
            assert_eq!(validate(&raw, &contract, &mut Budget::new(100).unwrap()), expected,
                "{complete:?}/{kind:?}/{returned:?}/{limit:?}/{invalid:?}");
            cases += 1;
        }}}}}
        assert_eq!(cases, 64);
    }
    #[test]
    fn late_type_failure_and_real_capacity_overflow() {
        let (mut raw, contract, drops) = fixture(Kind::Return, 2);
        raw.inout[1].generic = 99;
        let before = fingerprint(&raw);
        let failure = export(raw, &contract, &mut Budget::new(100).unwrap()).unwrap_err();
        assert_eq!(failure.reason, Error::Type);
        assert_eq!(fingerprint(&failure.original), before);
        assert_eq!(drops.get(), 0);
        let mut reserved: Vec<Typed> = Vec::new();
        assert!(reserved.try_reserve_exact(usize::MAX).is_err());
        assert_eq!(reserved.capacity(), 0);
        // Actual capacity overflow, not allocator-OOM simulation or recovery proof.
    }
}
