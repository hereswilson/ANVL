//! Count calls to at (one text::scalar_at each) in an injected scan_item
//! prefix walk. These are source reads, not the runtime's internal UTF-8 steps.
use super::{Compilation, bootstrap, compile, measure, whole_source_limits};

fn instrumented(source: &str, pos: &str, offset: &str) -> Compilation {
    let site = "let kind = read_item(src, inout cur, inout errors);";
    assert_eq!(source.matches(site).count(), 1);
    // Both variants report one extra line per item. Bias the counter by 100
    // so even a zero-trip walk pays for the same three decimal digits.
    let probe = format!(
        r#"var probe = Cursor {{ pos: {pos}, offset: {offset} }};
    var reads = 0_usize;
    while probe.pos < cur.pos {{
        let ch = at(src, probe.pos);
        advance(ch, inout probe);
        reads = reads + 1_usize;
    }};
    diagnostic(inout errors, "prefix", 100_usize + reads, probe.offset);
    {site}"#
    );
    compile(&source.replacen(site, &probe, 1))
}

#[test]
#[ignore = "scanner growth diagnostic in both interpreters, run in release mode"]
fn detect_token_prefix_rescan() {
    let source = bootstrap::program("scan");
    let original = compile(&source);
    let control = instrumented(&source, "cur.pos", "cur.offset");
    let rescan = instrumented(&source, "0_usize", "0_usize");

    for (pair, width) in [("x0;", 2_usize), ("π0;", 3)] {
        let mut previous = None;
        for n in [4, 8, 16, 32] {
            let src = pair.repeat(n);
            let tokens = format!("token identifier {width}\ntoken semicolon 1\n").repeat(n);
            let expected = format!("{tokens}token eof 0");
            assert_eq!(bootstrap::reference("scan", &src).unwrap(), expected);
            let scan =
                |program: &Compilation| measure(program, &src, 65_536, whole_source_limits());
            let (plain, cost) = scan(&original);
            assert_eq!(plain, expected);

            // Independent starts in scalars and bytes. Check the extra lines
            // separately so no missing token or unexpected diagnostic can hide.
            let check = |program, restart: bool| {
                let (report, cost) = scan(program);
                let mut lines = report.split_inclusive('\n');
                let mut reads = 0;
                let mut output = String::new();
                for i in 0..n {
                    let byte = (width + 1) * i;
                    for (pos, start) in [(3 * i, byte), (3 * i + 2, byte + width)] {
                        let line = lines.next().unwrap().strip_prefix("prefix ").unwrap();
                        let (count, offset) = line.split_once(' ').unwrap();
                        let calls = count.parse::<usize>().unwrap() - 100;
                        assert_eq!(calls, if restart { pos } else { 0 });
                        assert_eq!(offset, format!("{start}\n"));
                        reads += calls;
                        output.push_str(lines.next().unwrap());
                    }
                }
                output.extend(lines);
                assert_eq!(output, expected);
                (cost.transitions, reads)
            };
            let (matched, zero) = check(&control, false);
            let (fault, calls) = check(&rescan, true);
            assert_eq!(zero, 0);
            assert_eq!(calls, n * (3 * n - 1));
            assert!(fault > matched, "{pair} n={n} missing prefix work");
            let extra = fault - matched;
            let plain = cost.transitions;
            eprintln!(
                "{pair} n={n} transitions plain={plain} matched={matched} rescan={fault} \
                 scan_item prefix delta={extra} scalar_at calls={calls}"
            );
            if let Some((p, m, d)) = previous {
                assert!(plain <= 3 * p && matched <= 3 * m, "{pair} n={n} control");
                assert!(extra > 3 * d, "{pair} n={n} scan_item prefix");
            }
            previous = Some((plain, matched, extra));
        }
    }
}
