//! PROCESS-018 B2 host representation probe; not an ANVL runtime or JSON parser.
#![deny(unsafe_code)]
#[allow(unsafe_code, dead_code)]
#[path = "../../crates/anvl-elaborate/examples/support/admission_alloc.rs"]
mod allocation;

#[global_allocator]
static ALLOCATOR: allocation::CountedSystem = allocation::CountedSystem;

#[derive(Clone, Copy, Debug)]
enum Mode { Sorted, Tree, HashThenSort }
const MODES: [Mode; 3] = [Mode::Sorted, Mode::Tree, Mode::HashThenSort];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Stats { count: u64, sum: u64, max: u32 }
#[derive(Debug, PartialEq, Eq)]
struct Failure { line: usize, kind: &'static str }
type Grouped = Vec<(String, Stats)>;

fn advanced(stats: Stats, duration: u32, ceiling: u64, line: usize) -> Result<Stats, Failure> {
    let overflow = || Failure { line, kind: "overflow" };
    let count = stats.count.checked_add(1).filter(|n| *n <= ceiling).ok_or_else(overflow)?;
    let sum = stats.sum.checked_add(duration.into()).filter(|n| *n <= ceiling).ok_or_else(overflow)?;
    Ok(Stats { count, sum, max: stats.max.max(duration) })
}

fn new_stats(len: usize, groups: usize, duration: u32, ceiling: u64, line: usize)
    -> Result<Stats, Failure>
{
    if len >= groups { return Err(Failure { line, kind: "groups" }); }
    advanced(Stats::default(), duration, ceiling, line)
}

fn aggregate(mode: Mode, input: &[(&str, u32)], groups: usize, ceiling: u64)
    -> Result<Grouped, Failure>
{
    use std::collections::{BTreeMap, HashMap};
    enum Store { Sorted(Grouped), Tree(BTreeMap<String, Stats>), Hash(HashMap<String, Stats>) }
    let mut store = match mode {
        Mode::Sorted => Store::Sorted(Vec::new()),
        Mode::Tree => Store::Tree(BTreeMap::new()),
        Mode::HashThenSort => Store::Hash(HashMap::new()),
    };
    for (index, &(key, duration)) in input.iter().enumerate() {
        let line = index + 1;
        let len = match &store {
            Store::Sorted(rows) => rows.len(),
            Store::Tree(map) => map.len(),
            Store::Hash(map) => map.len(),
        };
        #[cfg(early_capacity)]
        if len >= groups { return Err(Failure { line, kind: "groups" }); }
        match &mut store {
            Store::Sorted(rows) => match rows.binary_search_by(|row| row.0.as_str().cmp(key)) {
                Ok(position) => rows[position].1 = advanced(rows[position].1, duration, ceiling, line)?,
                Err(position) => {
                    let stats = new_stats(len, groups, duration, ceiling, line)?;
                    rows.insert(position, (key.to_owned(), stats));
                }
            },
            Store::Tree(map) => {
                if let Some(stats) = map.get_mut(key) {
                    *stats = advanced(*stats, duration, ceiling, line)?;
                } else {
                    let stats = new_stats(len, groups, duration, ceiling, line)?;
                    map.insert(key.to_owned(), stats);
                }
            }
            Store::Hash(map) => {
                if let Some(stats) = map.get_mut(key) {
                    *stats = advanced(*stats, duration, ceiling, line)?;
                } else {
                    let stats = new_stats(len, groups, duration, ceiling, line)?;
                    map.insert(key.to_owned(), stats);
                }
            }
        }
    }
    let mut output = match store {
        Store::Sorted(rows) => rows,
        Store::Tree(map) => map.into_iter().collect(),
        Store::Hash(map) => map.into_iter().collect(),
    };
    if matches!(mode, Mode::HashThenSort) {
        output.sort_unstable_by(|left, right| left.0.cmp(&right.0));
    }
    #[cfg(reverse_output)]
    output.reverse();
    Ok(output)
}

fn literal_contract(mode: Mode) {
    let row = |key: &str, count, sum, max| (key.to_owned(), Stats { count, sum, max });
    assert_eq!(aggregate(mode, &[], 0, 0), Ok(vec![]), "empty");
    // First record order deliberately differs from output order.
    assert_eq!(aggregate(mode, &[("z", 7), ("a", 2), ("z", 3)], 2, u64::MAX),
        Ok(vec![row("a", 1, 2, 2), row("z", 2, 10, 7)]), "sorted-values");
    assert_eq!(aggregate(mode, &[("é", 3), ("e\u{301}", 4)], 2, u64::MAX),
        Ok(vec![row("e\u{301}", 1, 4, 4), row("é", 1, 3, 3)]), "no-normalization");
    assert_eq!(aggregate(mode, &[("a", 2), ("a", 3)], 1, u64::MAX),
        Ok(vec![row("a", 2, 5, 3)]), "existing-at-full");
    assert_eq!(aggregate(mode, &[("a", 2), ("b", 1)], 1, u64::MAX),
        Err(Failure { line: 2, kind: "groups" }), "new-at-full");
    assert_eq!(aggregate(mode, &[("a", 0)], 0, u64::MAX),
        Err(Failure { line: 1, kind: "groups" }), "zero-capacity");
    assert_eq!(aggregate(mode, &[("a", 0), ("a", 0)], 1, 1),
        Err(Failure { line: 2, kind: "overflow" }), "count-overflow");
    assert_eq!(aggregate(mode, &[("a", 3), ("a", 3)], 1, 5),
        Err(Failure { line: 2, kind: "overflow" }), "sum-overflow");
    assert_eq!(aggregate(mode, &[("a", 2), ("b", 6)], 1, 5),
        Err(Failure { line: 2, kind: "groups" }), "group-before-counter");
}

#[test] fn sorted_contract() { literal_contract(Mode::Sorted); }
#[test] fn tree_contract() { literal_contract(Mode::Tree); }
#[test] fn hash_contract() { literal_contract(Mode::HashThenSort); }
#[test] fn allocation_accounting() { allocation::self_check(); }

fn main() {
    allocation::self_check();
    for mode in MODES { literal_contract(mode); }
    if std::env::args().nth(1).as_deref() != Some("measure") { return; }
    println!("groups,key_bytes,rounds,sample,mode,ns,requested,peak,retained");
    for groups in [1, 32, 4096] {
        for key_bytes in [12, 256] {
            let keys: Vec<String> = (0..groups).map(|n| {
                format!("{}service-{n:04}", "x".repeat(key_bytes - 12))
            }).collect();
            assert!(keys.iter().all(|key| key.len() == key_bytes));
            for rounds in [1, 8] {
                let input: Vec<(&str, u32)> = (0..groups * rounds).map(|step| {
                    (keys[(step * 17) % groups].as_str(), (step / groups + 1) as u32)
                }).collect();
                let expected: Grouped = keys.iter().map(|key| (key.clone(), Stats {
                    count: rounds as u64,
                    sum: (rounds * (rounds + 1) / 2) as u64,
                    max: rounds as u32,
                })).collect();
                for sample in 0..6 {
                    for offset in 0..3 {
                        let mode = MODES[(offset + sample) % 3];
                        let base = allocation::reset();
                        let clock = std::time::Instant::now();
                        let output = aggregate(mode, std::hint::black_box(&input), groups, u64::MAX)
                            .expect("valid bounded measurement");
                        let ns = clock.elapsed().as_nanos();
                        let [requested, peak, retained] = allocation::snapshot(base);
                        assert_eq!(output, expected, "complete output: {mode:?}/{groups}/{key_bytes}/{rounds}");
                        assert!(requested <= 64 * 1024 * 1024, "request budget");
                        assert!(peak <= 16 * 1024 * 1024, "peak budget");
                        drop(output);
                        assert_eq!(allocation::live(), base, "release-to-baseline");
                        if sample != 0 {
                            println!("{groups},{key_bytes},{rounds},{sample},{mode:?},{ns},{requested},{peak},{retained}");
                        }
                    }
                }
            }
        }
    }
}
