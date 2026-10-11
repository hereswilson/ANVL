//! B8 research probe: fixed finite effect queries, not ANVL authority.
#![deny(unsafe_code)]
#[allow(unsafe_code, dead_code)]
#[path = "../../crates/anvl-elaborate/examples/support/admission_alloc.rs"]
pub mod allocation;
#[global_allocator]
static ALLOC: allocation::CountedSystem = allocation::CountedSystem;
use std::collections::VecDeque;
use std::hint::black_box;
use std::time::Instant;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub direct: u8,
    pub declared: Option<u8>,
    pub calls: Vec<usize>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Graph {
    pub revision: u64,
    pub rules: u32,
    pub complete: bool,
    pub nodes: Vec<Node>,
}
#[derive(Clone, Copy, Debug)]
pub enum Mode {
    Worklist,
    Rules,
    Demanded,
}
pub const MODES: [Mode; 3] = [Mode::Worklist, Mode::Rules, Mode::Demanded];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Invalid,
    Incomplete,
    Unsupported,
    Exhausted,
    Evidence,
}
struct Budget {
    left: u64,
    spent: u64,
}
impl Budget {
    fn new(left: u64) -> Self {
        Self { left, spent: 0 }
    }
    fn tick(&mut self, n: usize) -> Result<(), Error> {
        if n as u64 > self.left {
            return Err(Error::Exhausted);
        }
        self.left -= n as u64;
        self.spent += n as u64;
        Ok(())
    }
}
pub fn graph(rows: &[(u8, Option<u8>, &[usize])]) -> Graph {
    Graph {
        revision: 1,
        rules: 1,
        complete: true,
        nodes: rows
            .iter()
            .map(|(direct, declared, calls)| Node {
                direct: *direct,
                declared: *declared,
                calls: calls.to_vec(),
            })
            .collect(),
    }
}
pub fn fixtures() -> Vec<(&'static str, Graph, Vec<u8>)> {
    vec![
        ("empty", graph(&[]), vec![]),
        (
            "ungrounded",
            graph(&[(0, None, &[1]), (0, None, &[2]), (0, None, &[0])]),
            vec![0, 0, 0],
        ),
        (
            "grounded",
            graph(&[(0, None, &[1]), (0, None, &[2]), (4, None, &[0])]),
            vec![4, 4, 4],
        ),
        (
            "diamond",
            graph(&[
                (0, None, &[1, 2]),
                (0, None, &[3]),
                (0, None, &[3]),
                (4, None, &[]),
            ]),
            vec![4, 4, 4, 4],
        ),
        (
            "mixed",
            graph(&[
                (0, None, &[1, 2]),
                (0, Some(3), &[]),
                (0, None, &[3, 4]),
                (4, None, &[]),
                (0, Some(0), &[]),
            ]),
            vec![7, 3, 4, 4, 0],
        ),
        (
            "disconnected",
            graph(&[
                (0, None, &[1]),
                (1, None, &[]),
                (0, None, &[3]),
                (2, None, &[]),
                (0, None, &[5]),
                (4, None, &[]),
            ]),
            vec![1, 1, 2, 2, 4, 4],
        ),
    ]
}
// Structurally separate Boolean transitive-closure oracle; no candidate helper.
pub fn oracle(g: &Graph) -> Vec<u8> {
    let n = g.nodes.len();
    let mut reach = vec![vec![false; n]; n];
    for i in 0..n {
        reach[i][i] = true;
        if g.nodes[i].declared.is_none() {
            for &j in &g.nodes[i].calls {
                reach[i][j] = true;
            }
        }
    }
    for k in 0..n {
        for i in 0..n {
            for j in 0..n {
                reach[i][j] |= reach[i][k] && reach[k][j];
            }
        }
    }
    (0..n)
        .map(|i| {
            (0..n).filter(|&j| reach[i][j]).fold(0, |a, j| {
                a | g.nodes[j].declared.unwrap_or(g.nodes[j].direct)
            })
        })
        .collect()
}
#[derive(Clone, Debug)]
struct Certificate {
    snapshot: Graph,
    rules: u32,
    query: usize,
    reached: Vec<(usize, Option<usize>)>,
    paths: [Option<Vec<usize>>; 3],
    mask: u8,
}
fn admit(g: &Graph, queries: &[usize], b: &mut Budget) -> Result<(), Error> {
    if !g.complete {
        return Err(Error::Incomplete);
    }
    if g.rules != 1 {
        return Err(Error::Unsupported);
    }
    let n = g.nodes.len();
    if n > 256 || queries.len() > 256 || queries.iter().any(|&q| q >= n) {
        return Err(Error::Invalid);
    }
    b.tick(1 + n + queries.len())?;
    let mut edges = 0;
    for node in &g.nodes {
        if node.direct > 7 || node.declared.is_some_and(|m| m > 7) {
            return Err(Error::Invalid);
        }
        edges += node.calls.len();
        if edges > 2048 {
            return Err(Error::Invalid);
        }
        b.tick(node.calls.len())?;
        if node.calls.iter().any(|&j| j >= n) {
            return Err(Error::Invalid);
        }
    }
    Ok(())
}
fn certificate(g: &Graph, q: usize, b: &mut Budget) -> Result<Certificate, Error> {
    let n = g.nodes.len();
    let mut seen = vec![false; n];
    let mut parents = vec![None; n];
    let mut queue = VecDeque::from([q]);
    seen[q] = true;
    let mut c = Certificate {
        snapshot: g.clone(),
        rules: 1,
        query: q,
        reached: Vec::new(),
        paths: [None, None, None],
        mask: 0,
    };
    b.tick(n + g.nodes.iter().map(|n| n.calls.len()).sum::<usize>())?;
    while let Some(i) = queue.pop_front() {
        b.tick(1)?;
        c.reached.push((i, parents[i]));
        let node = &g.nodes[i];
        let seed = node.declared.unwrap_or(node.direct);
        for bit in 0..3 {
            b.tick(1)?;
            if seed & (1 << bit) != 0 && c.paths[bit].is_none() {
                let mut path = vec![i];
                let mut cursor = i;
                while let Some(parent) = parents[cursor] {
                    b.tick(1)?;
                    path.push(parent);
                    cursor = parent;
                }
                path.reverse();
                c.paths[bit] = Some(path);
                c.mask |= 1 << bit;
            }
        }
        if node.declared.is_none() {
            let mut children = node.calls.clone();
            children.sort_unstable();
            for child in children {
                b.tick(1)?;
                if !seen[child] {
                    seen[child] = true;
                    parents[child] = Some(i);
                    queue.push_back(child);
                }
            }
        }
    }
    Ok(c)
}
fn verify(g: &Graph, q: usize, c: &Certificate, b: &mut Budget) -> Result<(), Error> {
    admit(g, &[q], b)?;
    b.tick(g.nodes.len() + g.nodes.iter().map(|n| n.calls.len()).sum::<usize>())?;
    if (!cfg!(b8_ignore_binding) && c.snapshot != *g)
        || c.rules != 1
        || c.query != q
        || c.reached.is_empty()
        || c.reached.len() > g.nodes.len()
        || c.reached[0] != (q, None)
    {
        return Err(Error::Evidence);
    }
    let mut seen = vec![false; g.nodes.len()];
    let mut actual = 0;
    for (index, &(node, parent)) in c.reached.iter().enumerate() {
        b.tick(1)?;
        if node >= seen.len() || seen[node] {
            return Err(Error::Evidence);
        }
        if index > 0 {
            let p = parent.ok_or(Error::Evidence)?;
            if p >= seen.len() || !seen[p] || g.nodes[p].declared.is_some() {
                return Err(Error::Evidence);
            }
            b.tick(g.nodes[p].calls.len())?;
            if !g.nodes[p].calls.contains(&node) {
                return Err(Error::Evidence);
            }
        }
        seen[node] = true;
        actual |= g.nodes[node].declared.unwrap_or(g.nodes[node].direct);
    }
    for &(node, _) in &c.reached {
        if g.nodes[node].declared.is_none() {
            for &child in &g.nodes[node].calls {
                b.tick(1)?;
                if !seen[child] {
                    return Err(Error::Evidence);
                }
            }
        }
    }
    if c.mask != actual {
        return Err(Error::Evidence);
    }
    for bit in 0..3 {
        b.tick(1)?;
        let Some(path) = &c.paths[bit] else {
            if actual & (1 << bit) != 0 {
                return Err(Error::Evidence);
            }
            continue;
        };
        if actual & (1 << bit) == 0
            || path.is_empty()
            || path.len() > g.nodes.len()
            || path[0] != q
            || path.iter().any(|&i| i >= g.nodes.len())
        {
            return Err(Error::Evidence);
        }
        for pair in path.windows(2) {
            b.tick(1 + g.nodes[pair[0]].calls.len())?;
            if g.nodes[pair[0]].declared.is_some() || !g.nodes[pair[0]].calls.contains(&pair[1]) {
                return Err(Error::Evidence);
            }
        }
        let end = &g.nodes[*path.last().unwrap()];
        if end.declared.unwrap_or(end.direct) & (1 << bit) == 0 {
            return Err(Error::Evidence);
        }
    }
    Ok(())
}
pub fn solve(
    g: &Graph,
    queries: &[usize],
    mode: Mode,
    limit: u64,
) -> Result<(Vec<u8>, u64), Error> {
    let mut b = Budget::new(limit);
    admit(g, queries, &mut b)?;
    let result = match mode {
        Mode::Worklist => {
            let mut values: Vec<u8> = g
                .nodes
                .iter()
                .map(|n| n.declared.unwrap_or(n.direct))
                .collect();
            let mut reverse = vec![Vec::new(); g.nodes.len()];
            for (i, node) in g.nodes.iter().enumerate() {
                b.tick(1)?;
                if node.declared.is_none() {
                    let count = node
                        .calls
                        .len()
                        .saturating_sub(usize::from(cfg!(b8_drop_last)));
                    for &j in node.calls.iter().take(count) {
                        b.tick(1)?;
                        reverse[j].push(i);
                    }
                }
            }
            let mut queue: VecDeque<usize> = (0..g.nodes.len()).collect();
            let mut queued = vec![true; g.nodes.len()];
            while let Some(j) = queue.pop_front() {
                b.tick(1)?;
                queued[j] = false;
                for &i in &reverse[j] {
                    b.tick(1)?;
                    let next = values[i] | values[j];
                    if next != values[i] {
                        values[i] = next;
                        if !queued[i] {
                            queued[i] = true;
                            queue.push_back(i);
                        }
                    }
                }
            }
            queries.iter().map(|&q| values[q]).collect()
        }
        Mode::Rules => {
            let mut facts: Vec<[bool; 3]> = g
                .nodes
                .iter()
                .map(|n| {
                    let seed = n.declared.unwrap_or(n.direct);
                    [seed & 1 != 0, seed & 2 != 0, seed & 4 != 0]
                })
                .collect();
            loop {
                let mut changed = false;
                for (caller, node) in g.nodes.iter().enumerate() {
                    b.tick(1)?;
                    if node.declared.is_some() {
                        continue;
                    }
                    for &callee in &node.calls {
                        for bit in 0..3 {
                            b.tick(1)?;
                            if facts[callee][bit] && !facts[caller][bit] {
                                facts[caller][bit] = true;
                                changed = true;
                            }
                        }
                    }
                }
                if !changed {
                    break;
                }
            }
            queries
                .iter()
                .map(|&q| (0..3).filter(|&e| facts[q][e]).fold(0, |a, e| a | (1 << e)))
                .collect()
        }
        Mode::Demanded => {
            let mut answers = Vec::with_capacity(queries.len());
            for &q in queries {
                let c = certificate(g, q, &mut b)?;
                verify(g, q, &c, &mut b)?;
                answers.push(c.mask);
            }
            answers
        }
    };
    Ok((result, b.spent))
}
#[cfg(test)]
fn display(path: &[usize], max: usize) -> (&[usize], bool) {
    (&path[..path.len().min(max)], path.len() > max)
}
pub fn history() -> Vec<Graph> {
    let mut g = fixtures().remove(3).1;
    g.nodes[1].calls.clear();
    g.nodes[2].calls.clear();
    let mut out = vec![g.clone()];
    g.revision += 1;
    g.nodes[1].calls.push(3);
    g.nodes[2].calls.push(3);
    out.push(g.clone());
    g.revision += 1;
    g.nodes[1].calls.clear();
    out.push(g.clone());
    g.revision += 1;
    g.nodes[2].calls.clear();
    out.push(g.clone());
    g.revision += 1;
    g.nodes[1].calls.push(3);
    out.push(g);
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn oracle_literal_answers() {
        for (_, g, expected) in fixtures() {
            assert_eq!(oracle(&g), expected);
        }
    }
    fn literals(mode: Mode) {
        for (name, g, expected) in fixtures() {
            let qs = (0..g.nodes.len()).collect::<Vec<_>>();
            assert_eq!(
                solve(&g, &qs, mode, 2_000_000).unwrap().0,
                expected,
                "{name} {mode:?}"
            );
        }
        let g = graph(&[(0, None, &[1]), (4, Some(0), &[])]);
        assert_eq!(
            solve(&g, &[0, 1], mode, 2_000_000).unwrap().0,
            vec![0, 0],
            "declared boundary (not body acceptance)"
        );
    }
    #[test]
    fn worklist_literals() {
        literals(Mode::Worklist);
    }
    #[test]
    fn rules_literals() {
        literals(Mode::Rules);
    }
    #[test]
    fn demanded_literals() {
        literals(Mode::Demanded);
    }
    #[test]
    fn exhaustive_three_node_graphs() {
        for edges in 0..512 {
            for seeds in 0..8 {
                let mut g = graph(&[(0, None, &[]), (0, None, &[]), (0, None, &[])]);
                for i in 0..3 {
                    g.nodes[i].direct = if seeds & (1 << i) != 0 { 4 } else { 0 };
                    for j in 0..3 {
                        if edges & (1 << (i * 3 + j)) != 0 {
                            g.nodes[i].calls.push(j);
                        }
                    }
                }
                let expected = oracle(&g);
                for mode in MODES {
                    assert_eq!(
                        solve(&g, &[0, 1, 2], mode, 2_000_000).unwrap().0,
                        expected,
                        "edges={edges} seeds={seeds} {mode:?}"
                    );
                }
            }
        }
    }
    #[test]
    fn edits_remove_alternate_then_last_support() {
        for mode in MODES {
            for (g, expected) in history().iter().zip([0, 4, 4, 0, 4]) {
                assert_eq!(
                    solve(g, &[0], mode, 2_000_000).unwrap().0,
                    vec![expected],
                    "{mode:?} revision={}",
                    g.revision
                );
            }
        }
    }
    #[test]
    fn admission_and_exhaustion_are_not_absence() {
        let good = fixtures().remove(3).1;
        for mode in MODES {
            assert_eq!(solve(&good, &[0], mode, 0), Err(Error::Exhausted));
            assert_eq!(solve(&good, &[0], mode, 1), Err(Error::Exhausted));
            assert_eq!(solve(&good, &[0], mode, 12), Err(Error::Exhausted));
            let mut g = good.clone();
            g.complete = false;
            assert_eq!(solve(&g, &[0], mode, 1000), Err(Error::Incomplete));
            for rules in [2, 3] {
                g = good.clone();
                g.rules = rules;
                assert_eq!(solve(&g, &[0], mode, 1000), Err(Error::Unsupported));
            }
            g = good.clone();
            g.nodes[0].calls.push(99);
            assert_eq!(solve(&g, &[0], mode, 1000), Err(Error::Invalid));
            g = good.clone();
            g.nodes[0].direct = 8;
            assert_eq!(solve(&g, &[0], mode, 1000), Err(Error::Invalid));
            assert_eq!(solve(&good, &[99], mode, 1000), Err(Error::Invalid));
            assert_eq!(solve(&good, &[0; 257], mode, 10000), Err(Error::Invalid));
            g = good.clone();
            g.nodes.resize(
                257,
                Node {
                    direct: 0,
                    declared: None,
                    calls: vec![],
                },
            );
            assert_eq!(solve(&g, &[0], mode, 10000), Err(Error::Invalid));
            g = good.clone();
            g.nodes[0].calls = vec![1; 2049];
            assert_eq!(solve(&g, &[0], mode, 10000), Err(Error::Invalid));
            g = good.clone();
            g.nodes[0].declared = Some(8);
            assert_eq!(solve(&g, &[0], mode, 10000), Err(Error::Invalid));
        }
    }
    fn cert() -> (Graph, Certificate) {
        let g = fixtures().remove(3).1;
        let c = certificate(&g, 0, &mut Budget::new(100000)).unwrap();
        (g, c)
    }
    #[test]
    fn checked_paths_and_bounded_display() {
        let (g, c) = cert();
        assert_eq!(c.paths[2], Some(vec![0, 1, 3]));
        assert_eq!(verify(&g, 0, &c, &mut Budget::new(100000)), Ok(()));
        assert_eq!(
            verify(&g, 0, &c, &mut Budget::new(20)),
            Err(Error::Exhausted)
        );
        let mut alternate = c.clone();
        alternate.paths[2] = Some(vec![0, 2, 3]);
        assert_eq!(verify(&g, 0, &alternate, &mut Budget::new(100000)), Ok(()));
        assert_eq!(
            display(c.paths[2].as_ref().unwrap(), 2),
            (&[0, 1][..], true)
        );
        assert_eq!(
            display(c.paths[2].as_ref().unwrap(), 3),
            (&[0, 1, 3][..], false)
        );
        let mut truncated = c.clone();
        truncated.paths[2] = Some(vec![0, 1]);
        assert_eq!(
            verify(&g, 0, &truncated, &mut Budget::new(100000)),
            Err(Error::Evidence)
        );
    }
    #[test]
    fn evidence_rejects_missing_invented_and_false_facts() {
        let (g, c) = cert();
        let mut variants = Vec::new();
        let mut bad = c.clone();
        bad.reached.pop();
        variants.push(bad);
        let mut bad = c.clone();
        bad.reached[1].1 = Some(3);
        variants.push(bad);
        let mut bad = c.clone();
        bad.mask = 0;
        bad.paths[2] = None;
        variants.push(bad);
        let mut bad = c.clone();
        bad.mask = 7;
        variants.push(bad);
        let mut bad = c.clone();
        bad.paths[2] = Some(vec![0, 3]);
        variants.push(bad);
        let mut bad = c.clone();
        bad.query = 1;
        variants.push(bad);
        let mut bad = c.clone();
        bad.rules = 2;
        variants.push(bad);
        for bad in variants {
            assert_eq!(
                verify(&g, 0, &bad, &mut Budget::new(100000)),
                Err(Error::Evidence)
            );
        }
    }
    #[test]
    fn evidence_binds_snapshot_content_and_revision() {
        let (g, c) = cert();
        let mut changed = g.clone();
        changed.nodes[1].calls.clear();
        assert_eq!(
            verify(&changed, 0, &c, &mut Budget::new(100000)),
            Err(Error::Evidence),
            "same revision changed input"
        );
        changed = g.clone();
        changed.revision += 1;
        assert_eq!(
            verify(&changed, 0, &c, &mut Budget::new(100000)),
            Err(Error::Evidence),
            "stale revision"
        );
    }
    #[test]
    fn evidence_binds_unchanged_answer_to_exact_input() {
        let (g, c) = cert();
        let mut changed = g.clone();
        changed.nodes.push(Node {
            direct: 1,
            declared: None,
            calls: vec![],
        });
        assert_eq!(oracle(&changed)[0], 4);
        assert_eq!(
            verify(&changed, 0, &c, &mut Budget::new(100000)),
            Err(Error::Evidence),
            "same revision changed unrelated input without changed query answer"
        );
    }
    #[test]
    fn allocator_counter_self_check() {
        allocation::self_check();
    }
}
fn family(n: usize, kind: &str) -> Graph {
    let mut g = Graph {
        revision: 1,
        rules: 1,
        complete: true,
        nodes: vec![
            Node {
                direct: 0,
                declared: None,
                calls: vec![]
            };
            n
        ],
    };
    for i in 0..n - 1 {
        g.nodes[i].calls.push(i + 1);
    }
    g.nodes[n - 1].direct = 7;
    match kind {
        "chain" => {}
        "ring" => g.nodes[n - 1].calls.push(0),
        "split" => {
            g.nodes[3].calls.clear();
            g.nodes[3].direct = 4;
        }
        _ => panic!("unknown family"),
    }
    g
}
fn main() {
    allocation::self_check();
    for round in 0..6 {
        for n in [32, 128] {
            for kind in ["chain", "ring", "split"] {
                let g = family(n, kind);
                let expected = oracle(&g);
                for query_kind in ["one", "all"] {
                    let queries = if query_kind == "one" {
                        vec![0]
                    } else {
                        (0..n).collect()
                    };
                    let expected_query: Vec<u8> = queries.iter().map(|&q| expected[q]).collect();
                    for index in 0..3 {
                        let mode = MODES[(round + index) % 3];
                        assert_eq!(
                            solve(&g, &queries, mode, 2_000_000).unwrap().0,
                            expected_query
                        );
                        let base = allocation::reset();
                        let start = Instant::now();
                        let mut checksum = 0u64;
                        let mut steps = 0;
                        for _ in 0..20 {
                            let (answer, work) =
                                solve(black_box(&g), black_box(&queries), mode, 2_000_000).unwrap();
                            steps += work;
                            checksum += answer.iter().map(|&v| v as u64).sum::<u64>();
                            black_box(answer);
                        }
                        let ns = start.elapsed().as_nanos();
                        let usage = allocation::snapshot(base);
                        assert_eq!(
                            checksum,
                            20 * expected_query.iter().map(|&v| v as u64).sum::<u64>()
                        );
                        assert_eq!(usage[2], 0);
                        assert!(usage[0] <= 20 * 16 * 1024 * 1024 && usage[1] <= 4 * 1024 * 1024);
                        // A separate untimed retained-answer observation, after temporary proofs are dropped.
                        let retained_base = allocation::reset();
                        let answer = solve(&g, &queries, mode, 2_000_000).unwrap().0;
                        let retained = allocation::snapshot(retained_base)[2];
                        drop(answer);
                        assert_eq!(allocation::snapshot(retained_base)[2], 0);
                        println!(
                            "CELL round={round} n={n} family={kind} queries={query_kind} mode={mode:?} analyses=20 ns={ns} steps={steps} requested={} peak={} residual={} retained={retained} checksum={checksum}",
                            usage[0], usage[1], usage[2]
                        );
                    }
                }
            }
        }
    }
    let edits = history();
    for round in 0..6 {
        for index in 0..3 {
            let mode = MODES[(round + index) % 3];
            let base = allocation::reset();
            let start = Instant::now();
            let mut checksum = 0u64;
            let mut steps = 0;
            for _ in 0..20 {
                for (g, expected) in edits.iter().zip([0, 4, 4, 0, 4]) {
                    let (answer, work) = solve(black_box(g), &[0], mode, 2_000_000).unwrap();
                    assert_eq!(answer, [expected]);
                    checksum += answer[0] as u64;
                    steps += work;
                }
            }
            let ns = start.elapsed().as_nanos();
            let usage = allocation::snapshot(base);
            assert_eq!(checksum, 240);
            assert_eq!(usage[2], 0);
            println!(
                "EDIT round={round} mode={mode:?} histories=20 snapshots=100 ns={ns} steps={steps} requested={} peak={} residual={} checksum={checksum}",
                usage[0], usage[1], usage[2]
            );
        }
    }
}
