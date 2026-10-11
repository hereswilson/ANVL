//! B9 source-bound identity comparison, not a persistent artifact cache.
#![deny(unsafe_code)]
use anvl_elaborate::compile_source;
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue,
    TargetPointerWidth,
};

const BASE: &str = "module main; fn helper() -> u8 { 1_u8 } pub fn main() -> u8 !{} { helper() }";
const CHANGED: &str =
    "module main; fn helper() -> u8 { 2_u8 } pub fn main() -> u8 !{} { helper() }";
#[derive(Clone, Copy, Debug)]
enum Policy {
    Cold,
    Source,
    Interface,
    Subject,
}
const POLICIES: [Policy; 4] = [
    Policy::Cold,
    Policy::Source,
    Policy::Interface,
    Policy::Subject,
];
struct Snapshot {
    name: &'static str,
    source: String,
    target: TargetPointerWidth,
    expected: RuntimeValue,
    observed: RuntimeValue,
    interface: String,
    subject: String,
}
fn uint(width: IntegerWidth, value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned { width, value }
}
fn snapshots() -> Vec<Snapshot> {
    [
        (
            "base",
            BASE.to_owned(),
            TargetPointerWidth::W32,
            IntegerWidth::W8,
            1,
        ),
        (
            "trivia",
            format!("\n{BASE}\n"),
            TargetPointerWidth::W32,
            IntegerWidth::W8,
            1,
        ),
        (
            "rename",
            BASE.replace("helper", "renamed"),
            TargetPointerWidth::W32,
            IntegerWidth::W8,
            1,
        ),
        (
            "behavior",
            CHANGED.to_owned(),
            TargetPointerWidth::W32,
            IntegerWidth::W8,
            2,
        ),
        (
            "rollback",
            BASE.to_owned(),
            TargetPointerWidth::W32,
            IntegerWidth::W8,
            1,
        ),
        (
            "unused",
            format!("{BASE} fn unused() -> u8 {{ 9_u8 }}"),
            TargetPointerWidth::W32,
            IntegerWidth::W8,
            1,
        ),
        (
            "target",
            BASE.to_owned(),
            TargetPointerWidth::W64,
            IntegerWidth::W8,
            1,
        ),
        (
            "signature",
            BASE.replace("u8", "u32"),
            TargetPointerWidth::W32,
            IntegerWidth::W32,
            1,
        ),
    ]
    .into_iter()
    .map(|(name, source, target, width, value)| {
        let compiled = compile_source(source.as_bytes(), target).expect("source fixture compiles");
        let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
        let observation = Interpreter::new(&compiled.graph, input)
            .run()
            .into_semantic_observation();
        assert!(observation.complete(), "{name}");
        assert_eq!(observation.invalid(), None, "{name}");
        assert_eq!(observation.limit(), None, "{name}");
        assert!(observation.host_events().is_empty(), "{name}");
        assert!(observation.allocation_events().is_empty(), "{name}");
        assert!(observation.inout_outputs().is_empty(), "{name}");
        let Some(Outcome::Return(observed)) = observation.outcome() else {
            panic!("non-return {name}")
        };
        let observed = if cfg!(wrong_answer) && width == IntegerWidth::W8 {
            uint(width, 1)
        } else {
            observed.clone()
        };
        Snapshot {
            name,
            source,
            target,
            expected: uint(width, value),
            observed,
            interface: compiled.interface.fingerprint().digest().to_owned(),
            subject: compiled.program.entry().digest().to_owned(),
        }
    })
    .collect()
}
fn key(policy: Policy, snapshot: &Snapshot) -> Option<String> {
    let identity = match policy {
        Policy::Cold => return None,
        Policy::Source => &snapshot.source,
        Policy::Interface => &snapshot.interface,
        Policy::Subject if cfg!(interface_as_subject) => &snapshot.interface,
        Policy::Subject => &snapshot.subject,
    };
    Some(format!("{:?}:{identity}", snapshot.target))
}
fn simulate(policy: Policy, snapshots: &[Snapshot]) -> (usize, usize, usize) {
    // ponytail: eight-entry linear table; this is a witness, not a cache framework.
    let mut cache: Vec<(String, RuntimeValue)> = Vec::new();
    let (mut hits, mut misses, mut wrong) = (0, 0, 0);
    for snapshot in snapshots {
        let k = key(policy, snapshot);
        let cached = k
            .as_ref()
            .and_then(|k| cache.iter().find(|(old, _)| old == k));
        let answer = if let Some((_, answer)) = cached {
            hits += 1;
            answer.clone()
        } else {
            misses += 1;
            if let Some(k) = k {
                cache.push((k, snapshot.observed.clone()));
            }
            snapshot.observed.clone()
        };
        wrong += usize::from(answer != snapshot.expected);
    }
    (hits, misses, wrong)
}
fn main() {
    let snapshots = snapshots();
    for s in &snapshots {
        assert_eq!(s.observed, s.expected, "fresh outcome {}", s.name);
        println!(
            "SNAPSHOT name={} target={:?} source_bytes={} interface={} subject={} outcome={:?}",
            s.name,
            s.target,
            s.source.len(),
            s.interface,
            s.subject,
            s.observed
        );
    }
    for policy in POLICIES {
        let (hits, misses, wrong) = simulate(policy, &snapshots);
        println!("POLICY mode={policy:?} hits={hits} misses={misses} wrong={wrong}");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unsupported_signature_is_not_silently_migrated() {
        let result = compile_source(
            BASE.replace("u8", "u16").as_bytes(),
            TargetPointerWidth::W32,
        );
        assert_eq!(result.err().as_deref(), Some("Unsupported(\"signature\")"));
    }
    #[test]
    fn literal_execution_oracles() {
        for s in snapshots() {
            assert_eq!(s.observed, s.expected, "fresh outcome {}", s.name);
        }
    }
    #[test]
    fn interface_is_not_behavior() {
        let s = snapshots();
        assert_eq!(key(Policy::Interface, &s[0]), key(Policy::Interface, &s[3]));
        assert_ne!(s[0].observed, s[3].observed);
        assert_ne!(
            key(Policy::Subject, &s[0]),
            key(Policy::Subject, &s[3]),
            "changed behavior needs new executable key"
        );
        assert_ne!(key(Policy::Interface, &s[0]), key(Policy::Interface, &s[7]));
    }
    #[test]
    fn exact_subject_and_target_relations() {
        let s = snapshots();
        assert_ne!(key(Policy::Source, &s[0]), key(Policy::Source, &s[1]));
        assert_eq!(
            key(Policy::Subject, &s[0]),
            key(Policy::Subject, &s[1]),
            "trivia"
        );
        assert_ne!(
            key(Policy::Subject, &s[0]),
            key(Policy::Subject, &s[2]),
            "rename retains distinct exact subject"
        );
        assert_eq!(
            key(Policy::Subject, &s[0]),
            key(Policy::Subject, &s[4]),
            "rollback"
        );
        assert_eq!(
            key(Policy::Subject, &s[0]),
            key(Policy::Subject, &s[5]),
            "unused private declaration"
        );
        assert_ne!(
            key(Policy::Subject, &s[0]),
            key(Policy::Subject, &s[6]),
            "target"
        );
    }
    #[test]
    fn history_against_literal_outcomes() {
        let s = snapshots();
        assert_eq!(simulate(Policy::Cold, &s), (0, 8, 0));
        assert_eq!(simulate(Policy::Source, &s), (1, 7, 0));
        assert_eq!(
            simulate(Policy::Interface, &s),
            (5, 3, 1),
            "negative control must expose stale behavior"
        );
        assert_eq!(
            simulate(Policy::Subject, &s),
            (3, 5, 0),
            "semantic identity must not reuse changed behavior"
        );
    }
}
