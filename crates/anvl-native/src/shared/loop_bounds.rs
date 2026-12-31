//! Optional proofs over verified SSA identities. Keep every original check,
//! site and edge in the shared program. Only the backend consults this plan.
mod products;

use super::*;
use anvl_runtime::BinaryOperator as B;

#[derive(Default)]
pub(super) struct Plan(Vec<bool>);

#[derive(Clone, Copy)]
enum Def<'a> {
    Parameter(usize, usize),
    Operation(usize, &'a Op),
    Missing,
}

type IncomingEdges<'a> = SmallVec<[(usize, bool, &'a Edge); 2]>;

enum Extent {
    Value(Reg),
    Product(Reg, Reg),
}

struct Graph<'a> {
    f: &'a Function,
    defs: Vec<Def<'a>>,
    // Distinguish both edges even if their targets coincide.
    incoming: Vec<IncomingEdges<'a>>,
}

impl Plan {
    pub(super) fn proven(&self, id: CheckId) -> bool {
        self.0.get(id as usize).copied().unwrap_or(false)
    }

    pub(super) fn new(f: &Function, width: anvl_runtime::TargetPointerWidth) -> Self {
        if width != anvl_runtime::TargetPointerWidth::W64 {
            return Self::default();
        }
        // Optimization cutoffs only. Build the index once, linear in the
        // function, then visit at most 256 incoming edges per candidate.
        if f.blocks.len() > 4096
            || f.types.len() > 32768
            || f.operations.len() > 65536
            || !f.checks.iter().any(|c| {
                matches!(
                    c.predicate,
                    Predicate::InBounds { .. }
                        | Predicate::BinaryFits {
                            operation: B::Add | B::Multiply,
                            ..
                        }
                )
            })
        {
            return Self::default();
        }
        let mut g = Graph {
            f,
            defs: vec![Def::Missing; f.types.len()],
            incoming: vec![SmallVec::new(); f.blocks.len()],
        };
        for (b, block) in f.blocks.iter().enumerate() {
            for (i, &r) in f
                .operands(block.parameters)
                .expect("verified parameters")
                .iter()
                .enumerate()
            {
                g.defs[r as usize] = Def::Parameter(b, i);
            }
            for op in &f.operations[block.operations.clone()] {
                if let Some(r) = verify::result(op) {
                    g.defs[r as usize] = Def::Operation(b, op);
                }
            }
            for (k, e) in verify::edges(&block.end).enumerate() {
                g.incoming[e.target as usize].push((b, k == 0, e));
            }
        }
        let mut plan = Self(vec![false; f.checks.len()]);
        for (b, block) in f.blocks.iter().enumerate() {
            let End::Guard { check, .. } = block.end else {
                continue;
            };
            let (r, max) = match f.checks[check as usize].predicate {
                Predicate::InBounds { index, length } if length > 0 => (index, length - 1),
                Predicate::BinaryFits {
                    operation: B::Add,
                    left,
                    right,
                } if g.constant(right) == Some(1) => (left, u64::MAX - 1),
                Predicate::BinaryFits {
                    operation: op @ (B::Add | B::Multiply),
                    left,
                    right,
                } if check != 0
                    && f.types[left as usize].and_then(Ty::scalar_kind)
                        == Some(ScalarType::Usize) =>
                {
                    let (row, stride, col) = if op == B::Multiply {
                        (left, right, None)
                    } else if let Some((row, stride)) = g.local_binary(b, left, B::Multiply) {
                        (row, stride, Some(right))
                    } else {
                        continue;
                    };
                    plan.0[check as usize] = g.flat_fits(b, row, stride, col, check, &mut 256);
                    continue;
                }
                _ => continue,
            };
            if f.types[r as usize].and_then(Ty::scalar_kind) == Some(ScalarType::Usize) {
                let mut fuel = 256;
                plan.0[check as usize] = g.at_most(b, r, max, check, true, &mut fuel);
            }
        }
        products::prove(&g, &mut plan);
        plan
    }
}

impl Graph<'_> {
    fn constant(&self, r: Reg) -> Option<u64> {
        match self.defs[r as usize] {
            Def::Operation(_, Op::Constant { bits, .. }) => u64::try_from(constant_bits(bits)).ok(),
            _ => None,
        }
    }

    // Follow the single copy that lowering may insert on a success edge.
    // Both the copy and the arithmetic must be local to this block.
    fn local_binary(&self, b: usize, r: Reg, op: B) -> Option<(Reg, Reg)> {
        let value = match self.defs[r as usize] {
            Def::Operation(owner, Op::Copy { source, .. }) if owner == b => *source,
            _ => r,
        };
        match self.defs[value as usize] {
            Def::Operation(
                owner,
                Op::Primitive {
                    primitive: Primitive::Binary(found),
                    arguments,
                    ..
                },
            ) if owner == b && *found == op => Some((arguments[0], arguments[1])),
            _ => None,
        }
    }

    // A different stride could skip the reset.
    fn prior_index(&self, b: usize, r: Reg) -> Option<Reg> {
        let (old, step) = self.local_binary(b, r, B::Add)?;
        (self.constant(step) == Some(1)).then_some(old)
    }

    // Substitute exactly one incoming argument for a block parameter. Never
    // transfer a fact through a fresh definition, including a loop update.
    fn before(&self, b: usize, r: Reg, e: &Edge) -> Option<Reg> {
        match self.defs[r as usize] {
            Def::Parameter(owner, i) if owner == b => {
                self.f.operands(e.arguments).ok()?.get(i).copied()
            }
            Def::Operation(owner, _) if owner == b => None,
            Def::Missing => None,
            _ => Some(r),
        }
    }

    // On the false edge of i < end, end <= i. Require a zero seed
    // and a single backedge carrying i+1 after a successful check of i.
    // This proves a numerical bound only, never array initialization.
    fn completed(
        &self,
        b: usize,
        condition: Reg,
        extent: Extent,
        capacity: u64,
        fuel: &mut usize,
    ) -> bool {
        let Some((i, end)) = self.local_binary(b, condition, B::Less) else {
            return false;
        };
        if b == 0 || !matches!(self.defs[i as usize], Def::Parameter(owner, _) if owner == b) {
            return false;
        }
        let &[a, z] = self.incoming[b].as_slice() else {
            return false;
        };
        let Some(left) = fuel.checked_sub(2) else {
            return false;
        };
        *fuel = left;
        let ((seed, _, first), (mut step, _, back)) =
            if self.before(b, i, a.2).and_then(|r| self.constant(r)) == Some(0) {
                (a, z)
            } else if self.before(b, i, z.2).and_then(|r| self.constant(r)) == Some(0) {
                (z, a)
            } else {
                return false;
            };
        if self
            .before(b, i, back)
            .and_then(|r| self.prior_index(step, r))
            != Some(i)
        {
            return false;
        }
        match extent {
            Extent::Value(r) => {
                if r != end {
                    return false;
                }
            }
            Extent::Product(rows, stride) => {
                // The product and both operands must stay identical across
                // the backedge, including parameters carried by the loop.
                if [end, rows, stride]
                    .iter()
                    .any(|&r| self.before(b, r, back) != Some(r))
                {
                    return false;
                }
                let Some((x, y)) = self
                    .before(b, end, first)
                    .and_then(|r| self.local_binary(seed, r, B::Multiply))
                else {
                    return false;
                };
                if self.before(b, rows, first) != Some(x)
                    || self.before(b, stride, first) != Some(y)
                {
                    return false;
                }
            }
        }
        while step != b && step != 0 && *fuel != 0 {
            *fuel -= 1;
            let &[(p, true, _)] = self.incoming[step].as_slice() else {
                return false;
            };
            if let End::Guard { check, .. } = self.f.blocks[p].end
                && let Predicate::InBounds { index, length } =
                    self.f.checks[check as usize].predicate
                && index == i
                && length <= capacity
            {
                return true;
            }
            step = p;
        }
        false
    }

    // row < rows implies row*stride <= rows*stride. With col < stride,
    // row*stride + col < rows*stride too. Capacity additionally needs
    // the exact product bounded on every incoming path.
    // Trace each operand back along the same edge. Replace row with its
    // strict upper bound once, and discharge col only against this stride.
    fn flat_fits(
        &self,
        start: usize,
        row: Reg,
        stride: Reg,
        col: Option<Reg>,
        check: CheckId,
        fuel: &mut usize,
    ) -> bool {
        let mut todo = vec![(start, row, stride, col, false)];
        let mut seen = std::collections::BTreeSet::new();
        let capacity = match self.f.checks[check as usize].predicate {
            Predicate::InBounds { length, .. } => Some(length),
            _ => None,
        };
        while let Some((b, r, s, c, bounded)) = todo.pop() {
            if !seen.insert((b, r, s, c, bounded)) {
                continue;
            }
            if b == 0 || self.incoming[b].is_empty() {
                return false;
            }
            for &(p, yes, edge) in &self.incoming[b] {
                if *fuel == 0 {
                    return false;
                }
                *fuel -= 1;
                let (Some(mut row), Some(stride)) =
                    (self.before(b, r, edge), self.before(b, s, edge))
                else {
                    return false;
                };
                let mut col = c.and_then(|v| self.before(b, v, edge));
                if c.is_some() && col.is_none() {
                    return false;
                }
                let mut bound = bounded;
                match self.f.blocks[p].end {
                    End::Branch { condition, .. } if yes => {
                        if let Def::Operation(
                            owner,
                            Op::Primitive {
                                primitive: Primitive::Binary(B::Less),
                                arguments,
                                ..
                            },
                        ) = self.defs[condition as usize]
                            && owner == p
                        {
                            if !bound && arguments[0] == row {
                                row = arguments[1];
                                bound = true;
                            }
                            if col == Some(arguments[0]) && arguments[1] == stride {
                                col = None;
                            }
                        }
                    }
                    End::Branch { condition, .. } if !yes && bound && col.is_none() => {
                        if let Some(length) = capacity
                            && self.completed(
                                p,
                                condition,
                                Extent::Product(row, stride),
                                length,
                                fuel,
                            )
                        {
                            continue;
                        }
                    }
                    End::Guard { check: prior, .. }
                        if capacity.is_none() && yes && prior < check && bound && col.is_none() =>
                    {
                        if let Predicate::BinaryFits {
                            operation: B::Multiply,
                            left,
                            right,
                        } = self.f.checks[prior as usize].predicate
                            && left == row
                            && right == stride
                        {
                            continue;
                        }
                    }
                    _ => {}
                }
                todo.push((p, row, stride, col, bound));
            }
        }
        true
    }

    // Work backwards from the terminator. A violation must have a finite
    // path to entry or to an unproved definition. Check every incoming edge,
    // closing cycles only on an identical obligation. One nested query may
    // bound a dynamic upper limit or prior cursor, sharing the same budget.
    fn at_most(
        &self,
        start: usize,
        value: Reg,
        max: u64,
        check: CheckId,
        dynamic: bool,
        fuel: &mut usize,
    ) -> bool {
        let mut todo = vec![(start, value, None::<(Reg, bool)>)];
        let mut seen = std::collections::BTreeSet::new();
        while let Some((b, r, required)) = todo.pop() {
            if !seen.insert((b, r, required)) {
                continue;
            }
            if let Some(c) = self.constant(r) {
                if c > max {
                    return false;
                }
                continue;
            }
            if b == 0 || self.incoming[b].is_empty() {
                return false;
            }
            for &(p, yes, edge) in &self.incoming[b] {
                if *fuel == 0 {
                    return false;
                }
                *fuel -= 1;
                let Some(x) = self.before(b, r, edge) else {
                    // A flat index is defined here on the add guard's
                    // success edge. Its product is in the preceding block.
                    if dynamic
                        && b == start
                        && r == value
                        && yes
                        && self.incoming[b].len() == 1
                        && matches!(
                            self.f.checks[check as usize].predicate,
                            Predicate::InBounds { .. }
                        )
                        && let Some((product, col)) = self.local_binary(b, r, B::Add)
                        && let Some(product) = self.before(b, product, edge)
                        && let Some(col) = self.before(b, col, edge)
                        && let Some((row, stride)) = self.local_binary(p, product, B::Multiply)
                    {
                        return self.flat_fits(p, row, stride, Some(col), check, fuel);
                    }
                    return false;
                };
                let mut known = required.and_then(|(c, v)| self.before(b, c, edge).map(|t| (t, v)));
                match self.f.blocks[p].end {
                    End::Guard { check: prior, .. } if yes && prior <= check => {
                        // Even the same guard on an earlier iteration must
                        // have succeeded to reach this edge. A first failing
                        // visit still needs a path from the seed or an update.
                        if let Predicate::InBounds { index, length } =
                            self.f.checks[prior as usize].predicate
                            && index == x
                            && length <= max.saturating_add(1)
                        {
                            continue;
                        }
                    }
                    End::Branch { condition, .. } => {
                        // A short-circuit join can forward the original
                        // predicate on its skipped arm. Only discard an edge
                        // contradicting the exact same boolean SSA value.
                        if known == Some((condition, !yes)) {
                            continue;
                        }
                        if !yes
                            && !dynamic
                            && matches!(
                                self.f.checks[check as usize].predicate,
                                Predicate::InBounds { .. }
                            )
                            && self.completed(p, condition, Extent::Value(x), max, fuel)
                        {
                            continue;
                        }
                        known = matches!(
                            self.defs[condition as usize],
                            Def::Parameter(owner, _) if owner == p
                        )
                        .then_some((condition, yes));
                        if let Def::Operation(
                            _,
                            Op::Primitive {
                                primitive: Primitive::Binary(op),
                                arguments,
                                ..
                            },
                        ) = self.defs[condition as usize]
                            && let [lhs, rhs] = &arguments[..]
                            && *lhs == x
                        {
                            // next != N and old < N imply next < N for
                            // next = old + 1. The reset arm is checked separately.
                            if dynamic
                                && matches!((op, yes), (B::Equal, false) | (B::NotEqual, true))
                                && self.constant(*rhs) == Some(max.saturating_add(1))
                                && let Some(old) = self.prior_index(p, x)
                                && self.at_most(p, old, max, check, false, fuel)
                            {
                                continue;
                            }
                            let limit = match (op, yes) {
                                (B::Less, true) | (B::GreaterEqual, false) => {
                                    Some(max.saturating_add(1))
                                }
                                (B::LessEqual, true) | (B::Greater, false) => Some(max),
                                _ => None,
                            };
                            if let Some(limit) = limit
                                && (limit == u64::MAX
                                    || self.constant(*rhs).is_some_and(|n| n <= limit)
                                    || (dynamic
                                        && self.at_most(p, *rhs, limit, check, false, fuel)))
                            {
                                continue;
                            }
                        }
                    }
                    _ => {}
                }
                todo.push((p, x, known));
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anvl_runtime::TargetPointerWidth;
    use anvl_semantic::{AdmissionBudget, AdmissionLimits};
    use std::num::NonZeroUsize;

    pub(super) fn lower_case(source: &str) -> VerifiedLoweredProgram {
        let mut budget =
            AdmissionBudget::new(AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap());
        let checked = anvl_elaborate::compile_source_with_admission(
            source.as_bytes(),
            TargetPointerWidth::W64,
            &mut budget,
        )
        .unwrap();
        lower_and_verify(
            &checked.program,
            Target::DarwinX64V2,
            Limits::default(),
            NonZeroUsize::MIN,
        )
        .unwrap()
    }

    const SCAN: &str = "module main;
        fn main(end:usize)->u8 !{panic} {
            let a=[7_u8;8]; var i=0_usize; var last=0_u8;
            if end<=8_usize {
                while i<end { last=a[i]; i=i+1_usize; };
            };
            last
        }";

    fn facts(source: &str) -> (Vec<bool>, Vec<bool>) {
        let p = lower_case(source);
        let f = &p.program.functions[p.program.entry as usize];
        let plan = Plan::new(f, p.program.target.pointer_width());
        let (mut bounds, mut adds) = (Vec::new(), Vec::new());
        for (i, c) in f.checks.iter().enumerate() {
            match c.predicate {
                Predicate::InBounds { .. } => bounds.push(plan.proven(i as CheckId)),
                Predicate::BinaryFits {
                    operation: B::Add, ..
                } => adds.push(plan.proven(i as CheckId)),
                _ => {}
            }
        }
        (bounds, adds)
    }

    #[test]
    fn other_widths_keep_all_checks() {
        let p = lower_case(SCAN);
        let f = &p.program.functions[p.program.entry as usize];
        assert!(!f.checks.is_empty());
        let plan = Plan::new(f, TargetPointerWidth::W32);
        assert!((0..f.checks.len()).all(|i| !plan.proven(i as CheckId)));
    }

    #[test]
    fn saved_comparison_does_not_prove_a_reassigned_index() {
        let stale = "module main; fn main(start:usize, extra:u8)->u8 !{panic} {
            var i=start;
            let data=[1_u8;8];
            let inside=i<8_usize;
            i=8_usize;
            if inside { data[i]+extra } else { 0_u8 }
        }";
        // start=0, extra=255: Bounds must precede the possible overflow.
        assert_eq!(facts(stale), (vec![false], vec![false]));
    }

    #[test]
    fn bounded_window_and_changed_loop_limit() {
        assert_eq!(facts(SCAN), (vec![true], vec![true]));
        // end=1, then stop=9: the next iteration range includes index 8.
        let changed = SCAN
            .replace("while i<end", "var stop=end; while i<stop")
            .replace("last=a[i];", "last=a[i]; stop=9_usize;");
        assert_eq!(facts(&changed), (vec![false], vec![true]));
        assert_eq!(
            facts(&SCAN.replace("end<=8", "end<=9")),
            (vec![false], vec![true])
        );
    }

    #[test]
    fn a_for_loop_needs_no_overflow_check_and_can_prove_its_index() {
        let counted = SCAN.replace(
            "while i<end { last=a[i]; i=i+1_usize; };",
            "for at in i..end { last=a[at]; };",
        );
        assert!(counted.contains("for at"));
        assert_eq!(facts(&counted), (vec![true], vec![]));
        // One more pass would read past the array.
        let wider = counted.replace("end<=8", "end<=9");
        assert_eq!(facts(&wider), (vec![false], vec![]));
        assert_eq!(facts(&counted.replace("a[at]", "a[end]")).0, [false]);
    }

    #[test]
    fn short_circuit_bypass_and_distinct_index() {
        let access = "module main; fn main(i:usize,j:usize,enabled:bool)->u8 !{panic} {
            let a=[9_u8;8]; if i<8_usize && enabled { a[i] } else { a[j] }
        }";
        assert_eq!(facts(access).0, [true, false]);
        // i=8, enabled=true must still hit Bounds.
        assert_eq!(facts(&access.replace("&&", "||")).0, [false, false]);
        assert_eq!(facts(&access.replace("i<8", "i<=8")).0, [false, false]);
        assert_eq!(facts(&access.replace("a[i]", "a[j]")).0, [false, false]);
    }

    #[test]
    fn repeated_success_does_not_prove_a_narrower_access_or_wrapping_increment() {
        let two = "module main; fn main(i:usize)->bool !{panic} {
            let a=[1_u8;8]; let b=[2_u8;8]; a[i]==b[i]
        }";
        assert_eq!(facts(two).0, [false, true]);
        assert_eq!(facts(&two.replace("2_u8;8", "2_u8;7")).0, [false, false]);
        let inc = "module main; fn main(i:usize,n:usize)->usize !{panic} {
            if i<n { i+1_usize } else { i }
        }";
        assert_eq!(facts(inc).1, [true]);
        // MAX <= MAX, and MAX-1 < MAX. Neither addition below is total.
        assert_eq!(facts(&inc.replace("i<n", "i<=n")).1, [false]);
        assert_eq!(facts(&inc.replace("1_usize", "2_usize")).1, [false]);
    }

    const RECT: &str = "module main;
        fn main(rows:usize,stride:usize,row:usize,col:usize)->usize !{panic} {
            let cells=rows*stride;
            if row<rows {
                if col<stride { row*stride+col } else { cells }
            } else { cells }
        }";

    #[test]
    fn flat_index_requires_the_exact_checked_product_and_strict_bounds() {
        use anvl_runtime::{IntegerWidth, Outcome, PanicPayload, RuntimeValue};
        let checks = |source: &str| {
            let p = lower_case(source);
            let f = &p.program.functions[p.program.entry as usize];
            let plan = Plan::new(f, TargetPointerWidth::W64);
            f.checks
                .iter()
                .enumerate()
                .filter_map(|(i, c)| {
                    if let Predicate::BinaryFits { operation, .. } = c.predicate {
                        Some((operation, plan.proven(i as CheckId)))
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        };
        let mul = (B::Multiply, false);
        let safe = (B::Multiply, true);
        let add = (B::Add, false);
        assert_eq!(checks(RECT), [mul, safe, (B::Add, true)]);
        // MAX rows, stride=1, row=2: multiplying by rows overflows.
        assert_eq!(
            checks(&RECT.replace("row*stride", "row*rows")),
            [mul, mul, add]
        );
        // MAX rows, stride=1, row=MAX-1, col=2: column spill overflows.
        assert_eq!(
            checks(&RECT.replace("col<stride", "col<rows")),
            [mul, safe, add]
        );
        // row=2 bypasses the checked product and can overflow with stride=MAX.
        let bypass = RECT.replace(
            "rows*stride",
            "if row==0_usize { rows*stride } else { 0_usize }",
        );
        assert_eq!(checks(&bypass), [mul, mul, add]);

        let index = |value: u64| RuntimeValue::Unsigned {
            width: IntegerWidth::Pointer64,
            value: value.into(),
        };
        let run = |s: &str, args: [u64; 4]| {
            interpret(&lower_case(s), &args.map(index), ExecutionLimits::default()).unwrap()
        };
        assert_eq!(
            run(RECT, [3, 5, 2, 3]).outcome(),
            Some(&Outcome::Return(index(13)))
        );
        for (source, args) in [
            (RECT, [u64::MAX, 2, 0, 0]),
            (&bypass[..], [3, u64::MAX, 2, 0]),
        ] {
            assert!(
                matches!(run(source,args).outcome(),Some(Outcome::Panic(p)) if p.payload()==&PanicPayload::Overflow)
            );
        }
    }

    #[cfg(feature = "native-dev")]
    #[test]
    fn flat_index_loop_keeps_dynamic_capacity_and_rejects_changed_limit() {
        let source = "module main; fn main(rows:usize,stride:usize)->u8 !{panic} {
            let a=[9_u8;11]; let cells=rows*stride;
            var last=0_u8; var row=0_usize;
            while row<rows {
                var col=0_usize;
                while col<stride {
                    last=a[row*stride+col]; col=col+1_usize;
                };
                row=row+1_usize;
            };
            last
        }";
        let emit = |s: &str| native::emit_hosted_llvm(&lower_case(s)).unwrap();
        let ir = emit(source);
        let mul = "call { i64, i1 } @llvm.umul.with.overflow.i64";
        let add = "call { i64, i1 } @llvm.uadd.with.overflow.i64";
        assert_eq!(ir.matches(mul).count(), 1);
        assert!(!ir.contains(add));
        assert!(ir.contains(" = mul i64 ") && ir.contains(" = add i64 "));
        // 3x4 fits usize, yet the last cell exceeds the allocation.
        assert!(
            ir.lines()
                .any(|s| s.contains("icmp ult i64") && s.ends_with(", 11"))
        );
        let changed = source
            .replace("while row<rows", "var stop=rows; while row<stop")
            .replace("row=row+", "stop=cells; row=row+");
        let other = emit(&changed);
        assert_eq!(other.matches(mul).count(), 2);
        assert_eq!(other.matches(add).count(), 1);
    }

    const RING: &str = "module main; fn main(n:usize)->u8 !{panic} {
            var a=[0_u8;5]; var i=0_usize; var k=0_usize;
            while k<n {
                a[i]=7_u8;
                i=i+1_usize;
                if i==5_usize { i=0_usize; };
                k=k+1_usize;
            };
            a[0]
        }";
    #[test]
    fn cursor_reset_needs_both_a_safe_seed_and_an_exact_step() {
        let ring = RING;
        // The initial and reset indices are zero. Otherwise the next index
        // after a successful write is in 1..=5 and the edge excludes 5.
        assert_eq!(facts(ring).0, [true, true]);
        for bad in [
            ring.replace("var i=0", "var i=5"), // n=1
            ring.replace("i==5", "i==6"),       // n=6
            ring.replace("i+1", "i+2"),         // n=4
            ring.replace("{ i=0", "{ i=5"),     // n=6
        ] {
            assert_eq!(facts(&bad).0, [false, true], "{bad}");
        }
    }

    #[cfg(feature = "native-dev")]
    #[test]
    fn export_drops_only_proven_conditions() {
        let emit = |s: &str| native::emit_hosted_llvm(&lower_case(s)).unwrap();
        let bounded = emit(SCAN);
        let wider = emit(&SCAN.replace("end<=8", "end<=9"));
        let guard = |ir: &str| {
            ir.lines()
                .any(|s| s.contains("icmp ult i64") && s.ends_with(", 8"))
        };
        assert!(!guard(&bounded));
        assert!(guard(&wider));
        assert!(!bounded.contains("call { i64, i1 } @llvm.uadd.with.overflow.i64"));
        assert!(bounded.contains(" = add i64 "));
        assert!(bounded.contains("call void @anvl_panic("));
        let write_guard = |ir: &str| {
            ir.lines()
                .any(|s| s.contains("icmp ult i64") && s.ends_with(", 5"))
        };
        let ring = emit(RING);
        assert!(!write_guard(&ring));
        assert!(ring.contains("icmp eq i64"));
        assert!(write_guard(&emit(&RING.replace("i+1", "i+2"))));
    }

    #[test]
    fn completed_scan_bounds_only_the_checked_extent() {
        let scan = "module main;
        fn main(n:usize)->u8 !{panic} {
            var a=[0_u8;8]; var i=0_usize;
            while i<n { a[i]=3_u8; i=i+1_usize; };
            var j=0_usize; var last=0_u8;
            while j<n { last=a[j]; j=j+1_usize; };
            last
        }";
        assert_eq!(facts(scan).0, [false, true]);
        // Each variant can reach an out-of-bounds read without a failed write.
        for bad in [
            scan.replace("a[i]=3_u8;", "if i!=8_usize { a[i]=3_u8; };"),
            scan.replace("a[i]=3_u8;", "if i==8_usize { break; }; a[i]=3_u8;"),
            scan.replace("i=i+1", "i=i+3"),
            scan.replace("var i=0", "var i=9"),
            scan.replace("j<n", "j<n+1_usize"),
            scan.replace("var j=", "let b=[1_u8;7]; var j=")
                .replace("last=a[j]", "last=b[j]"),
        ] {
            assert_eq!(facts(&bad).0.last(), Some(&false), "{bad}");
        }
    }

    #[test]
    fn completed_scan_proves_only_its_exact_flat_product() {
        let square = "module main;
        fn main(n:usize)->u8 !{panic} {
            var a=[0_u8;9]; let cells=n*n; var i=0_usize;
            while i<cells { a[i]=3_u8; i=i+1_usize; };
            var row=0_usize; var last=0_u8;
            while row<n {
                var col=0_usize;
                while col<n {
                    last=a[row*n+col]+a[col*n+row]; col=col+1_usize;
                };
                row=row+1_usize;
            };
            last
        }";
        assert_eq!(facts(square).0, [false, true, true]);
        for bad in [
            square.replace("let cells=n*n", "let cells=n*1_usize"),
            square.replace("i=i+1", "i=i+10"),
            square.replace("while row<n", "while row<=n"),
            square
                .replace("let cells=n*n", "var cells=n*n")
                .replace("i=i+1", "cells=1_usize; i=i+1"),
        ] {
            assert_eq!(facts(&bad).0, [false, false, false], "{bad}");
        }
        let rectangle = "module main;
        fn main(rows:usize,stride:usize)->u8 !{panic} {
            var a=[0_u8;6]; let cells=rows*stride; var i=0_usize;
            while i<cells { a[i]=3_u8; i=i+1_usize; };
            var row=0_usize; var last=0_u8;
            while row<rows {
                var col=0_usize;
                while col<stride {
                    last=a[row*stride+col]; col=col+1_usize;
                };
                row=row+1_usize;
            };
            last
        }";
        assert_eq!(facts(rectangle).0, [false, true]);
        // With three rows of two cells the wrong inner limit reaches index six.
        let bad = rectangle.replace("col<stride", "col<rows");
        assert_eq!(facts(&bad).0, [false, false]);
    }
}
