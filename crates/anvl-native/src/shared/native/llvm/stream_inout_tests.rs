//! Fixed LOG and CSV controllers, before the object toolchain or worker runs.
use super::*;
use anvl_ssa::csv_meter::Event;
use stream::tests::admitted_log;

fn body(ir: &str, id: usize) -> &str {
    let name = format!(" @f{id}(");
    ir.split("define internal ")
        .find(|s| s.lines().next().unwrap().contains(&name))
        .unwrap()
        .split_once('\n')
        .unwrap()
        .1
        .split_once("\n}")
        .unwrap()
        .0
}

#[test]
fn log_index_inout_keeps_charges_without_whole_array_moves() {
    let source = admitted_log();
    let verified = stream::lower_and_verify(
        &source,
        "log-stream-0.1",
        Target::WindowsX64V2,
        Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap();
    let p = &verified.program;
    let (identity, starts) = codegen::artifact_identity(p).unwrap();
    let (hooks, _) = stream_meter::hooks(p, &source).unwrap();
    assert_eq!(
        module(p, &identity, &starts, None),
        Err(NativeError::Unsupported("private stream route"))
    );
    let ir = module(p, &identity, &starts, Some(&hooks)).unwrap();

    // W64: length, 256 key bytes, count, sum and maximum. The hash table
    // holds one usize per cell. Identify index_record by its two inouts.
    let sizes = [4096 * (8 + 256 + 3 * 8), 16381 * 8];
    let mut candidates = p.functions.iter().enumerate().filter(|(_, f)| {
        f.signature
            .parameters
            .iter()
            .filter(|(_, mode, _)| *mode == ParameterMode::Inout)
            .map(|(r, _, _)| r.aggregate_id().map(|i| p.layouts[i as usize].size))
            .eq(sizes.map(Some))
    });
    let (index, _) = candidates.next().expect("missing LOG index_record");
    assert!(candidates.next().is_none());
    let mut callers = p.functions.iter().enumerate().filter(|(_, f)| {
        f.operations.iter().any(|op| {
            matches!(op, Op::Call { function: Callee::Direct(to), .. } if *to as usize == index)
        })
    });
    let (caller_id, _) = callers.next().expect("missing call to index_record");
    assert!(callers.next().is_none());
    let caller = body(&ir, caller_id);
    let callee = body(&ir, index);
    let call = format!(" @f{index}(");
    assert_eq!(caller.matches(&call).count(), 1);
    let (before, after) = caller.split_once(&call).unwrap();
    // Include both reloads through the status branch. Later read-only calls
    // to sorted_order and the renderer are outside the inout proof.
    let (reloads, _) = after.split_once("\n  br ").unwrap();

    // The two functions have only fixed debits. Each nonempty SSA point
    // needs exactly one tick in its emitted block. Include the call in the
    // sequence so moving a debit across the inout boundary also fails.
    let charges = source.stream_charges().unwrap();
    for (id, text, ticks) in [(caller_id, caller, 371), (index, callee, 121)] {
        let f = &p.functions[id];
        let mut expected = Vec::new();
        for b in &f.blocks {
            for op in &f.operations[b.operations.clone()] {
                match *op {
                    Op::Point { block, pos } => {
                        let events = charges.ordered(&f.subject, block, pos);
                        if events.is_empty() {
                            continue;
                        }
                        assert!(events.iter().all(|e| matches!(e, Event::Fixed(_))));
                        let [Hook::Tick(tick, _)] = hooks[&(f.source_index, block, pos)].as_slice()
                        else {
                            panic!("missing fixed charge at {id}/{block}/{pos}");
                        };
                        expected.push(Some(*tick));
                    }
                    Op::Call {
                        function: Callee::Direct(to),
                        ..
                    } if to as usize == index => {
                        expected.push(None);
                    }
                    _ => {}
                }
            }
        }
        assert_eq!(expected.iter().flatten().count(), ticks, "debits in f{id}");
        assert!(!text.contains("call void @anvl_shape("));
        let actual = text.lines().filter_map(|line| {
            if line.contains(&call) {
                return Some(None);
            }
            let arg = line.trim().strip_prefix("call void @anvl_tick(i64 ")?;
            Some(Some(
                arg.strip_suffix(')').unwrap().parse::<usize>().unwrap(),
            ))
        });
        assert!(actual.eq(expected), "missing or reordered ticks in f{id}");
    }

    let mut copies = Vec::new();
    for (stage, region) in [
        ("arguments", before),
        ("reloads", reloads),
        ("index", callee),
    ] {
        for line in region.lines() {
            if line.contains("call void @copy_bulk(")
                || line.contains("@llvm.memmove")
                || line.contains("@llvm.memcpy")
            {
                let (_, args) = line.split_once(", i64 ").unwrap();
                let bytes = args
                    .split([',', ')'])
                    .next()
                    .unwrap()
                    .parse::<usize>()
                    .unwrap();
                if sizes.contains(&bytes) {
                    copies.push((stage, line));
                }
            }
        }
    }
    assert!(copies.is_empty(), "whole inout moves: {copies:#?}");

    check_snapshot(p, caller_id, index, &hooks);

    // Insert a real debit immediately before the first group store. Only
    // inspect IR: an interrupted commit must keep both parameter snapshots.
    let f = &p.functions[index];
    let (point, tick) = first_commit(f, &hooks);
    let mut interrupted = hooks.clone();
    let events = interrupted.get_mut(&point).unwrap();
    assert!(events.is_empty());
    events.push(tick);
    let guarded_ir = module(p, &identity, &starts, Some(&interrupted)).unwrap();
    let guarded = body(&guarded_ir, index);
    let Hook::Tick(n, _) = tick else {
        unreachable!()
    };
    let debit = format!("call void @anvl_tick(i64 {n})");
    assert_eq!(guarded.matches(&debit).count(), 2);
    for (i, size) in sizes.into_iter().enumerate() {
        assert!(guarded.contains(&format!(", ptr %inout{i}, i64 {size})")));
    }
}

fn first_commit(f: &Function, hooks: &Hooks) -> ((u32, u32, u32), Hook) {
    let ops = &f.operations;
    let set = ops
        .iter()
        .position(|op| matches!(op, Op::ArraySet { .. }))
        .unwrap();
    let store = set
        + ops[set..]
            .iter()
            .position(|op| matches!(op, Op::Store { .. }))
            .unwrap();
    let Op::Point { block, pos } = ops[store - 1] else {
        panic!("missing pre-store point");
    };
    let id = f.source_index;
    let post = hooks.range((id, block, pos + 1)..=(id, block, u32::MAX));
    let Some(tick @ Hook::Tick(..)) = post.flat_map(|(_, v)| v).next().copied() else {
        panic!("missing post-store debit");
    };
    ((id, block, pos), tick)
}

// Carry the old hash table around the loop instead of the reloaded one.
// Only the slot planner sees this clone. Both values must coexist at Load.
fn check_snapshot(p: &LoweredProgram, caller: usize, index: usize, hooks: &Hooks) {
    let mut saved = p.functions[caller].clone();
    let at = saved.operations.iter().position(|op| {
        matches!(op, Op::Call { function: Callee::Direct(to), .. } if *to as usize == index)
    }).unwrap();
    let Op::Load {
        address,
        result: reload,
    } = saved.operations[at + 2]
    else {
        panic!("missing second reload");
    };
    let old = saved.operations[..at]
        .iter()
        .find_map(|op| match *op {
            Op::LocalAddress {
                result, initial, ..
            } if result == address => Some(initial),
            _ => None,
        })
        .unwrap();
    let alias = saved.operations[at + 3..]
        .iter()
        .find_map(|op| match *op {
            Op::Copy { result, source } if source == reload => Some(result),
            _ => None,
        })
        .unwrap();
    // The error continuation also carries the alias, but does not return
    // to the controller loop entered after initialization.
    let End::Jump(start) = &saved.blocks[0].end else {
        panic!("missing jump to controller loop");
    };
    let mut backedges = saved
        .blocks
        .iter()
        .skip(1)
        .filter_map(|b| {
            let End::Jump(edge) = &b.end else { return None };
            (edge.target == start.target).then_some(edge.arguments)
        })
        .flat_map(|args| {
            let start = args.start as usize;
            start..start + args.len()
        })
        .filter(|&j| saved.operand_data[j] == alias);
    let operand = backedges.next().expect("missing alias on loop backedge");
    assert!(backedges.next().is_none());
    assert_eq!(saved.types[old as usize], saved.types[alias as usize]);
    let tagged = aggregate::tagged_layouts(p);
    let plan = |f: &Function| slots::Slots::plan(f, p, &tagged, Some(hooks)).unwrap();
    let ordinary = plan(&saved);
    assert_eq!(ordinary.root(old), ordinary.root(reload));
    saved.operand_data[operand] = old;
    let guarded = plan(&saved);
    assert_ne!(guarded.root(old), guarded.root(reload));
    assert_eq!(guarded.root(alias), guarded.root(reload));
}

#[test]
fn csv_append_row_byte_commits() {
    // Opening quote, six loop writes, closing quote, two keys (8 + 9), "}" and LF.
    check_byte_commits(stream::tests::admitted_csv(), 5, 27);
}

#[test]
fn log_emit_report_literal_byte_commits() {
    check_byte_commits(admitted_log(), 4, 1);
}

fn check_byte_commits(source: anvl_ssa::VerifiedProgram, arity: usize, writes: usize) {
    let verified = stream::lower_and_verify(
        &source,
        "log-stream-0.1",
        Target::WindowsX64V2,
        Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap();
    let p = &verified.program;
    // Unique writer in each controller with this arity, first inout and usize return.
    let mut writers = p.functions.iter().enumerate().filter(|(_, f)| {
        let sig = &f.signature;
        sig.parameters.len() == arity
            && sig.result.scalar_kind() == Some(ScalarType::Usize)
            && sig.parameters[0].1 == ParameterMode::Inout
            && sig.parameters[0]
                .0
                .aggregate_id()
                .is_some_and(|i| p.layouts[i as usize].size == 4096)
    });
    let (id, f) = writers.next().expect("missing output writer");
    assert!(writers.next().is_none());
    let (identity, starts) = codegen::artifact_identity(p).unwrap();
    let (mut hooks, _) = stream_meter::hooks(p, &source).unwrap();
    let ir = module(p, &identity, &starts, Some(&hooks)).unwrap();
    let normal = body(&ir, id);

    // The real debit after the commit now also interrupts its empty marker.
    // Inspect only. Never execute the altered schedule.
    let (point, tick) = first_commit(f, &hooks);
    let Hook::Tick(n, _) = tick else {
        unreachable!()
    };
    let debit = format!("call void @anvl_tick(i64 {n})");
    assert_eq!(normal.matches(&debit).count(), 1);
    assert!(hooks[&point].is_empty());
    hooks.get_mut(&point).unwrap().push(tick);
    let interrupted = module(p, &identity, &starts, Some(&hooks)).unwrap();
    let guarded = body(&interrupted, id);
    assert_eq!(guarded.matches(&debit).count(), 2);
    let (before, after) = guarded.split_once(&debit).unwrap();
    assert!(before.contains(", ptr %inout0, i64 4096,"));
    let commit = after.split_once(&debit).unwrap().0;
    assert!(commit.contains(", i64 4096, i1 false)"));

    if arity == 5 {
        // Move the injected tick to the nested reload's commit, leaving the
        // first commit clear. Require the reload before it and writeback after.
        assert_eq!(hooks.get_mut(&point).unwrap().pop(), Some(tick));
        let (call, store) = decimal_reload(p, f, &hooks);
        assert_eq!(normal.matches(&call).count(), 1);
        let Op::Point { block, pos } = f.operations[store - 1] else {
            panic!("missing nested commit marker");
        };
        let marker = hooks.get_mut(&(f.source_index, block, pos)).unwrap();
        assert!(marker.is_empty());
        marker.push(tick);
        let nested = module(p, &identity, &starts, Some(&hooks)).unwrap();
        let guarded = body(&nested, id);
        assert_eq!(guarded.matches(&debit).count(), 2);
        let (entry, tail) = guarded.split_once(&call).unwrap();
        assert_eq!(entry.matches(&debit).count(), 1);
        assert!(entry.contains(", ptr %inout0, i64 4096,"));
        let (reload, writeback) = tail.split_once(&debit).unwrap();
        assert!(reload.contains(", i64 4096, i1 false)"));
        let Op::Store { value, .. } = f.operations[store] else {
            unreachable!()
        };
        assert!(writeback.contains(&format!(", ptr %r{value}, i64 4096,")));
    }

    // Both the bounds guards and actual byte writes must survive.
    assert_eq!(
        normal
            .lines()
            .filter(|l| l.contains("icmp ult i64 ") && l.ends_with(", 4096"))
            .count(),
        writes
    );
    let mut seen = 0;
    for op in &f.operations {
        if let Op::ArraySet { result, value, .. } = *op {
            let dst = format!(" = getelementptr i8, ptr %r{result}, i64 %");
            let mut lines = normal.lines();
            let ptr = lines
                .find_map(|l| l.split_once(&dst).map(|(v, _)| v.trim()))
                .unwrap();
            assert_eq!(
                lines.next().unwrap().trim(),
                format!(
                    "call void @llvm.memmove.p0.p0.i64(ptr {ptr}, ptr %r{value}, i64 1, i1 false)"
                )
            );
            seen += 1;
        }
    }
    assert_eq!(seen, writes);
    for line in normal.lines() {
        if line.contains("@llvm.memmove")
            || line.contains("@llvm.memcpy")
            || line.contains("@copy_bulk(")
        {
            assert!(
                !line.contains(", i64 4096,") && !line.ends_with(", i64 4096)"),
                "whole buffer move in f{id}: {line}"
            );
        }
    }
}

// csv_append_row calls exactly one inout writer: put_decimal(out, usize, u64).
fn decimal_reload(p: &LoweredProgram, f: &Function, hooks: &Hooks) -> (String, usize) {
    let ops = &f.operations;
    let mut loads = ops.iter().enumerate().filter_map(|(at, op)| match *op {
        Op::Load { result, .. } => Some((at, result)),
        _ => None,
    });
    let (at, reload) = loads.next().expect("missing put_decimal reload");
    assert!(loads.next().is_none());
    let Op::Call {
        function: Callee::Direct(id),
        ..
    } = ops[at - 1]
    else {
        panic!("expected a direct nested call");
    };
    let sig = &p.functions[id as usize].signature;
    let ty = f.signature.parameters[0].0;
    assert_eq!(sig.parameters.len(), 3);
    assert_eq!(sig.parameters[0].0, ty);
    assert_eq!(sig.parameters[0].1, ParameterMode::Inout);
    assert_eq!(sig.parameters[1].0.scalar_kind(), Some(ScalarType::Usize));
    assert_eq!(
        sig.parameters[2].0.scalar_kind(),
        Some(ScalarType::Unsigned(64))
    );

    // Keep the last committed output live past Load. Only the slot planner
    // sees this clone. The reload may no longer share its storage.
    let old = ops[..at]
        .iter()
        .rev()
        .find_map(|op| match *op {
            Op::Store { value, .. } => Some(value),
            _ => None,
        })
        .unwrap();
    let store = at
        + ops[at..]
            .iter()
            .position(|op| matches!(op, Op::Store { .. }))
            .unwrap();
    let mut saved = f.clone();
    let Op::Store { value, .. } = &mut saved.operations[store] else {
        unreachable!()
    };
    assert_eq!(f.types[old as usize], Some(ty));
    *value = old;
    let tagged = aggregate::tagged_layouts(p);
    for (writer, allowed) in [(f, true), (&saved, false)] {
        let mut plan = slots::Slots::plan(writer, p, &tagged, Some(hooks)).unwrap();
        assert_eq!(
            plan.join_reload(ty, plan.root(old), plan.root(reload)),
            allowed
        );
        assert_eq!(plan.root(old) == plan.root(reload), allowed);
    }
    (format!(" @f{id}("), store)
}

// Check the debit and stack predicates on the actual SSA values. A failed
// attempt must reach the original ordered replay with an unchanged ledger.
fn check_tick_guard(ir: &str) {
    let helper = ir
        .split_once("define internal i1 @try_tick(")
        .unwrap()
        .1
        .split_once("\n}")
        .unwrap()
        .0;
    let (guard, writes) = helper.split_once("\ncommit:").unwrap();
    let (commit, miss) = writes.split_once("\nreplay:").unwrap();
    assert!(!guard.contains("store ") && !guard.contains("call void"));
    assert_eq!(miss.trim(), "ret i1 false");
    let result = |rhs: &str| {
        helper
            .lines()
            .find_map(|line| {
                let (name, op) = line.trim().split_once(" = ")?;
                op.starts_with(rhs).then_some(name)
            })
            .unwrap_or_else(|| panic!("missing {rhs}"))
    };
    let mut args = helper
        .split_once(')')
        .unwrap()
        .0
        .split(", ")
        .map(|a| a.split_whitespace().next_back().unwrap());
    let left = result("load <4 x i32>, ptr @csv_left");
    let base = result("load <4 x i32>, ptr @csv_active");
    let next = result(&format!("sub <4 x i32> {left}, {}", args.next().unwrap()));
    let peak = result(&format!("add <4 x i32> {base}, {}", args.next().unwrap()));
    let room = result(&format!(
        "sub <4 x i32> <i32 65536, i32 65536, i32 65536, i32 65536>, {peak}"
    ));
    let combined = result(&format!("or <4 x i32> {next}, {room}"));
    let neg = result(&format!("icmp slt <4 x i32> {combined}, zeroinitializer"));
    let mask = result(&format!("bitcast <4 x i1> {neg} to i4"));
    let fits = result(&format!("icmp eq i4 {mask}, 0"));
    let depth = result("load i32, ptr @stream_depth");
    let flat = result(&format!("icmp eq i32 {depth}, 0"));
    let ok = result(&format!("and i1 {flat}, {fits}"));
    let fast = result(&format!("call i1 @llvm.expect.i1(i1 {ok}, i1 true)"));
    assert!(
        guard
            .trim_end()
            .ends_with(&format!("br i1 {fast}, label %commit, label %replay"))
    );
    let high = result("load <4 x i32>, ptr @csv_high");
    let max = result(&format!(
        "call <4 x i32> @llvm.smax.v4i32(<4 x i32> {high}, <4 x i32> {peak})"
    ));
    assert_eq!(commit.matches("store ").count(), 2);
    assert!(commit.contains(&format!("store <4 x i32> {next}, ptr @csv_left")));
    assert!(commit.contains(&format!("store <4 x i32> {max}, ptr @csv_high")));
    assert!(commit.trim_end().ends_with("ret i1 true"));
}

#[test]
fn stream_ticks_speculate_only_plain_groups_and_replay_unpaid() {
    // Hand sums of fixed events. Sum debits but take maxima of frame heights.
    // Ticks are counted from the first one in the named function.
    for (log, source, name, id, individual, run, lanes) in [
        // CSV 14 charges eight bytes. Run has 3 x 8 and 5 x 1 bytes.
        (
            false,
            stream::tests::admitted_csv(),
            "main",
            14,
            [2, 1, 8, 5, 3],
            13..=21,
            [19, 8, 29, 13, 10],
        ),
        // LOG 51 charges two eight-byte values. Run includes a zero-byte value.
        (
            true,
            admitted_log(),
            "preflight",
            51,
            [4, 2, 16, 6, 6],
            23..=26,
            [4, 2, 1, 5, 6],
        ),
    ] {
        let verified = stream::lower_and_verify(
            &source,
            "log-stream-0.1",
            Target::WindowsX64V2,
            Limits::default(),
            NonZeroUsize::MIN,
        )
        .unwrap();
        let p = &verified.program;
        let (identity, starts) = codegen::artifact_identity(p).unwrap();
        let (hooks, _) = stream_meter::hooks(p, &source).unwrap();
        let names = stream::tests::function_names(log);
        let index = |name: &str| {
            let mut functions = p.functions.iter();
            functions.position(|f| &*names[&f.subject] == name).unwrap()
        };
        let first_tick = |function: usize| {
            let source = p.functions[function].source_index;
            let points = hooks.iter().filter(|((f, ..), _)| *f == source);
            let ticks = points.flat_map(|(_, group)| group).map(|hook| match hook {
                Hook::Tick(n, _) => *n,
                Hook::Shape(..) => usize::MAX,
            });
            ticks.min().unwrap()
        };
        let function = index(name);
        let base = first_tick(function);
        let (id, run) = (base + id, base + run.start()..=base + run.end());
        assert!(
            hooks
                .values()
                .flatten()
                .any(|h| *h == Hook::Tick(id, Some(individual)))
        );
        let ir = module(p, &identity, &starts, Some(&hooks)).unwrap();
        check_tick_guard(&ir);

        // One conditional for the entire run. No deferred store may split the
        // replay or disappear from the common continuation.
        let [t, e, b, c, l] = lanes;
        let tick = |n: usize| format!("call void @anvl_tick(i64 {n})");
        let caller = body(&ir, function);
        let lines: Vec<_> = caller
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        let start = tick(*run.start());
        let first = lines.iter().position(|&line| line == start).unwrap();
        let end = first + run.clone().count();
        let (paid, call) = lines[first - 3].split_once(" = ").unwrap();
        assert_eq!(
            call,
            format!(
                "call i1 @try_tick(<4 x i32> <i32 {t}, i32 {e}, i32 {b}, i32 0>, \
            <4 x i32> <i32 {c}, i32 {l}, i32 0, i32 0>)"
            )
        );
        let slow = lines[first - 1].strip_suffix(':').unwrap();
        let join = lines[end + 1].strip_suffix(':').unwrap();
        assert_eq!(
            lines[first - 2],
            format!("br i1 {paid}, label %{join}, label %{slow}")
        );
        for (i, n) in run.enumerate() {
            assert_eq!(lines[first + i], tick(n));
            assert_eq!(caller.matches(&tick(n)).count(), 1);
        }
        assert_eq!(lines[end], format!("br label %{join}"));
        let stores = lines[end + 2..]
            .iter()
            .map_while(|s| s.strip_prefix("store "))
            .map(|s| s.split_once(',').unwrap().0)
            .collect::<Vec<_>>();
        let expected = if log {
            "i8 1"
        } else {
            "i64 0,i64 0,i64 0,i8 0,i8 0,i8 0,i8 1,i8 1,i64 0"
        };
        assert_eq!(stores.join(","), expected);

        // Reject even a later position in a conditional replay for a singleton,
        // frame, recursive operation or fixed charge sharing a dynamic point.
        let replays: Vec<_> = ir
            .split("call i1 @try_tick(")
            .skip(1)
            .map(|s| s.split_once("br label ").unwrap().0)
            .collect();
        assert!(
            replays
                .iter()
                .all(|r| r.matches("call void @anvl_tick(").count() >= 2)
        );
        let plain = |n: usize| {
            let token = tick(n);
            assert_eq!(ir.matches(&token).count(), 1);
            assert!(
                !replays.iter().any(|r| r.contains(&token)),
                "conditional tick {n}"
            );
        };
        if log {
            let scan = index("scan_value");
            plain(id); // isolated before checked subtraction
            plain(first_tick(scan)); // ordinary-looking transitions inside recursive scan
            assert!(!body(&ir, scan).contains("@try_tick("));
        } else {
            plain(base + 22); // enter csv_fields_begin
            plain(base + 23); // exit csv_fields_begin
        }
        let mut shapes = 0;
        for group in hooks
            .values()
            .filter(|g| g.iter().any(|h| matches!(h, Hook::Shape(..))))
        {
            for hook in group {
                match *hook {
                    Hook::Tick(n, _) => plain(n),
                    Hook::Shape(..) => shapes += 1,
                }
            }
        }
        assert_eq!(shapes, if log { 6 } else { 4 });
        assert_eq!(ir.matches("call void @anvl_shape(").count(), shapes);
    }
}
