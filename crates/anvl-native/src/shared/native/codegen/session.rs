//! One successful generation, owned by the fixed-path development session.
use super::*;

pub struct SessionCodegen {
    verify: bool,
    previous: Option<Generation>,
    #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
    link: Option<Box<process::SavedLink>>,
    counts: (usize, usize, usize),
}

struct Generation {
    program: LoweredProgram,
    debug: DebugLines,
    flags: settings::Flags,
    cpu: Vec<(&'static str, String)>,
    site_starts: Vec<u32>,
    literal_starts: Vec<u32>,
    compiled: Vec<Compiled>,
}

// For the verified development path these scalar operations use only the
// function's own signature and fixed runtime helpers. No function references,
// argument addresses, user calls or entry-specific storage are permitted.
fn independent_leaf(f: &Function, id: usize, before: FunctionId, after: FunctionId) -> bool {
    id != before as usize
        && id != after as usize
        && f.signature.result.scalar_kind().is_some()
        && f.signature
            .parameters
            .iter()
            .all(|(r, mode, _)| *mode == ParameterMode::Read && r.scalar_kind().is_some())
        && f.locals.is_empty()
        && f.types.iter().flatten().all(|r| r.scalar_kind().is_some())
        && f.operations.iter().all(|op| {
            matches!(
                op,
                Op::Constant { .. }
                    | Op::Copy { .. }
                    | Op::Primitive { .. }
                    | Op::CanonicalNaN { .. }
                    | Op::Drop { .. }
            )
        })
}

impl SessionCodegen {
    pub fn new(verify: bool) -> Self {
        Self {
            verify,
            previous: None,
            #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
            link: None,
            counts: (0, 0, 0),
        }
    }

    /// User bodies compiled on misses, reused, and independently recompiled on hits.
    pub fn counts(&self) -> (usize, usize, usize) {
        self.counts
    }

    #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
    pub fn link_reused(&self) -> bool {
        self.link.as_ref().is_some_and(|link| link.reused)
    }

    /// Only an exact source match in the fixed-path session may offer a prior link.
    #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
    pub fn build_dev(
        &mut self,
        program: &VerifiedLoweredProgram,
        options: &Options,
        source: &[u8],
        output: &std::path::Path,
        exact: bool,
        report: impl Fn(&str, std::time::Duration),
    ) -> Result<(), NativeError> {
        let prior = self.link.take().filter(|link| exact && link.llvm.is_none());
        let artifact = self.compile(program, options)?;
        report("Cranelift", artifact.times.cranelift);
        report("native object", artifact.times.object);
        self.link = Some(artifact.save_session(
            options.workers,
            source,
            output,
            prior,
            self.verify,
            report,
        )?);
        Ok(())
    }

    #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
    pub fn llvm_object_reused(&self) -> bool {
        self.link
            .as_ref()
            .and_then(|link| link.llvm.as_ref())
            .is_some_and(|e| e.reused)
    }

    #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
    pub fn llvm_object_compared(&self) -> bool {
        self.link
            .as_ref()
            .and_then(|link| link.llvm.as_ref())
            .is_some_and(|e| e.compared)
    }

    /// A successful LLVM run retains one linked image and its whole object.
    /// There are no per-function Cranelift hits in this mode.
    #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
    pub fn run_llvm(
        &mut self,
        program: &VerifiedLoweredProgram,
        options: &Options,
        input: &anvl_runtime::MachineInput,
        exact: bool,
        report: impl Fn(&str, std::time::Duration),
    ) -> Result<Execution, NativeError> {
        let mut prior = process::SessionLink::from(
            self.link.take().filter(|link| exact && link.llvm.is_some()),
        );
        *self = Self::new(self.verify);
        if !options.verifier || options.optimization != Optimization::Speed {
            return Err(NativeError::Unsupported(
                "verified LLVM speed session required",
            ));
        }
        let (artifact, entry) =
            process::llvm_session::compile(program, options.optimization, &mut prior, self.verify)?;
        report("LLVM IR", artifact.times.llvm);
        report("native object", artifact.times.object);
        let (execution, saved) =
            artifact.run_session(options.workers, input, prior, self.verify, report)?;
        if matches!(
            execution.observation.outcome(),
            Some(anvl_runtime::Outcome::Return(_))
        ) {
            self.link = saved.retain_llvm(entry);
        }
        Ok(execution)
    }

    /// Prepare a fresh private link for the fixed compiler. The caller supplies
    /// each input separately through the ordinary isolated execution path.
    #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
    pub fn link_dev<'a>(
        &mut self,
        program: &'a VerifiedLoweredProgram,
        options: &Options,
        report: impl Fn(&str, std::time::Duration),
    ) -> Result<LinkedProgram<'a>, NativeError> {
        let prior = self.link.take();
        let artifact = self.compile(program, options)?;
        report("Cranelift", artifact.times.cranelift);
        report("native object", artifact.times.object);
        match artifact.link_for_execution(options.workers, prior, self.verify, report) {
            Ok((linked, saved)) => {
                self.link = saved;
                Ok(linked)
            }
            Err(error) => {
                *self = Self::new(self.verify);
                Err(error)
            }
        }
    }

    /// A link hit still requires a new isolated execution for this input.
    #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
    pub fn run_dev(
        &mut self,
        program: &VerifiedLoweredProgram,
        options: &Options,
        input: &anvl_runtime::MachineInput,
        exact: bool,
        report: impl Fn(&str, std::time::Duration),
    ) -> Result<Execution, NativeError> {
        let prior = self.link.take().filter(|link| exact && link.llvm.is_none());
        let artifact = self.compile(program, options)?;
        report("Cranelift", artifact.times.cranelift);
        report("native object", artifact.times.object);
        let result = artifact.run_session(options.workers, input, prior, self.verify, report);
        match result {
            Ok((execution, saved)) => {
                if matches!(
                    execution.observation.outcome(),
                    Some(anvl_runtime::Outcome::Return(_))
                ) {
                    self.link = Some(saved);
                } else {
                    self.previous = None;
                }
                Ok(execution)
            }
            Err(error) => {
                self.previous = None;
                Err(error)
            }
        }
    }

    pub fn compile<'a>(
        &mut self,
        program: &'a VerifiedLoweredProgram,
        options: &Options,
    ) -> Result<Artifact<'a>, NativeError> {
        #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
        {
            self.link = None;
        }
        let result = if options.optimization == Optimization::None
            && options.verifier
            && process::host_target() == Ok(program.target())
        {
            compile_inner(program, options, false, Some(self))
        } else {
            Err(NativeError::Unsupported(
                "verified host development session required",
            ))
        };
        if result.is_err() {
            *self = Self::new(self.verify);
        }
        result
    }

    // Called only after fresh admission, layout checks and site/literal numbering.
    // Direct calls embed the callee slot and use its full lowered signature.
    // Check the ordered table once for all callers.
    pub(super) fn prepare(
        &mut self,
        p: &LoweredProgram,
        debug: &DebugLines,
        meta: &Metadata,
        isa: &dyn isa::TargetIsa,
    ) -> Vec<Option<Compiled>> {
        let cpu = isa
            .isa_flags()
            .into_iter()
            .map(|v| (v.name, v.value_string()))
            .collect::<Vec<_>>();
        let mut hits = Vec::new();
        let program = if let Some(mut old) = self.previous.take().filter(|old| {
            old.compiled.len() == p.functions.len()
                && old.program.target == p.target
                && old.program.layouts == p.layouts
                && old.flags == *isa.flags()
                && old.cpu == cpu
                && old.debug.file == debug.file
        }) {
            let same_table = old.program.entry == p.entry
                && old
                    .program
                    .functions
                    .iter()
                    .map(|f| &f.signature)
                    .eq(p.functions.iter().map(|f| &f.signature));
            // Retain the previous structural inputs in place for unchanged bodies.
            // The two ABI bridges have no cache entries.
            for (id, code) in old.compiled.into_iter().enumerate() {
                let slot = &mut old.program.functions[id];
                let current = &p.functions[id];
                let same_lines = old.debug.by_function.get(slot.source_index as usize)
                    == debug.by_function.get(current.source_index as usize);
                // A digest reorder can change the verified SSA index of an
                // otherwise identical leaf. Its index only selects debug data
                // here. Compare that data before updating the saved binding.
                if slot.source_index != current.source_index
                    && slot.subject == current.subject
                    && independent_leaf(current, id, old.program.entry, p.entry)
                {
                    slot.source_index = current.source_index;
                }
                let same = *slot == *current;
                if !same {
                    slot.clone_from(current);
                }
                let hit = same
                    && old.site_starts[id] == meta.site_starts[id]
                    && old.literal_starts[id] == meta.literal_starts[id]
                    && same_lines
                    && (same_table || independent_leaf(slot, id, old.program.entry, p.entry));
                hits.push(hit.then_some(code));
            }
            old.program.entry = p.entry;
            old.program
        } else {
            p.clone()
        };
        let reused = hits.iter().flatten().count();
        self.counts = (
            p.functions.len() - reused,
            reused,
            if self.verify { reused } else { 0 },
        );
        self.previous = Some(Generation {
            program,
            debug: debug.clone(),
            flags: isa.flags().clone(),
            cpu,
            site_starts: meta.site_starts.clone(),
            literal_starts: meta.literal_starts.clone(),
            compiled: Vec::new(),
        });
        hits
    }

    pub(super) fn comparing(&self) -> bool {
        self.counts.2 != 0
    }

    pub(super) fn finish(
        &mut self,
        mut compiled: Vec<Compiled>,
        hits: Vec<Option<Compiled>>,
        object: &[u8],
        emit: impl FnOnce(&[Compiled]) -> Result<Vec<u8>, NativeError>,
    ) -> Result<(), NativeError> {
        if self.comparing() {
            // All jobs ran fresh. Reassemble with the cached bodies and the
            // current bridges, symbols, contract, unwind and debug information.
            let mut same = true;
            for (current, hit) in compiled.iter_mut().zip(hits) {
                if let Some(saved) = hit {
                    same &= *current == saved;
                    *current = saved;
                }
            }
            if emit(&compiled)? != object || !same {
                return Err(NativeError::Invalid("session codegen mismatch"));
            }
        }
        let next = self.previous.as_mut().expect("prepared generation");
        compiled.truncate(next.program.functions.len());
        next.compiled = compiled;
        Ok(())
    }
}

#[cfg(all(test, target_arch = "x86_64", any(windows, target_os = "linux")))]
mod tests {
    use super::super::test_support::lowered;
    use super::*;

    #[cfg(anvl_native_sdk)]
    impl SessionCodegen {
        pub(in crate::shared::native) fn saved_link_for_test(&mut self) -> &mut process::SavedLink {
            self.link.as_deref_mut().expect("missing prepared link")
        }
    }

    fn dev() -> Options {
        Options {
            optimization: Optimization::None,
            verifier: true,
            ..Options::default()
        }
    }

    #[test]
    #[cfg_attr(not(anvl_native_sdk), ignore = "requires the pinned native SDK")]
    fn edited_family_preserves_checked_leaf_sites_and_debug_lines() {
        use anvl_runtime::{MachineInput, MachineLimits, Outcome, TargetPointerWidth};
        use anvl_semantic::{AdmissionBudget, AdmissionLimits};
        let mut text = String::from("module main;\n");
        for n in 1..=12 {
            text.push_str(&format!(
                "fn add{n}(x:u8)->u8 !{{panic}} {{ x + {n}_u8 }}\n"
            ));
        }
        text.push_str("fn main()->u8 !{panic} {\n");
        for n in 1..=11 {
            text.push_str(&format!("add{n}(1_u8);\n"));
        }
        text.push_str("add12(244_u8) }");
        let mut session = SessionCodegen::new(true);
        let mut initial: Option<Vec<DigestDescriptor>> = None;
        for src in [&text, &text.replace("+ 6_u8", "+ 7_u8")] {
            let mut budget =
                AdmissionBudget::new(AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap());
            let c = anvl_elaborate::compile_source_for_native_with_workers(
                src.as_bytes(),
                TargetPointerWidth::W64,
                &mut budget,
                &mut None,
                NonZeroUsize::MIN,
            )
            .unwrap();
            let mut options = dev();
            let p = lower_and_verify_dev(
                &c.program,
                process::host_target().unwrap(),
                Limits::default(),
                options.workers,
            )
            .unwrap();
            // The final call overflows in add12, not in any of its siblings.
            let input = MachineInput::new([], [], [], MachineLimits::generous())
                .unwrap()
                .with_sufficient_resources();
            let expected = anvl_ssa::SsaInterpreter::new(&c.program, input.clone()).run();
            let Some(Outcome::Panic(info)) = expected.outcome() else {
                panic!("expected overflow")
            };
            assert_eq!(info.payload(), &PanicPayload::Overflow);
            let owner = c
                .program
                .functions()
                .iter()
                .position(|f| f.function().subject() == info.definition())
                .unwrap();
            assert_ne!(info.definition(), c.program.entry());
            assert_eq!(info.node().owner(), info.definition());
            options.debug.by_function = c
                .program
                .functions()
                .iter()
                .map(|f| {
                    let (_, offsets) = c
                        .source_locations
                        .iter()
                        .find(|(s, _)| s == f.function().subject())
                        .unwrap();
                    offsets
                        .iter()
                        .map(|n| {
                            n.map_or(0, |i| {
                                1 + src.as_bytes()[..i].iter().filter(|&&c| c == b'\n').count()
                                    as u32
                            })
                        })
                        .collect()
                })
                .collect();
            let artifact = session.compile(&p, &options).unwrap();
            let result = artifact
                .link(options.workers)
                .unwrap()
                .execute(&input)
                .unwrap();
            assert_eq!(result.observation, expected);
            let slot = p
                .program
                .functions
                .iter()
                .position(|f| &f.subject == info.definition())
                .unwrap();
            let saved = session.previous.as_ref().unwrap();
            assert!(
                saved.compiled[slot]
                    .locations
                    .iter()
                    .any(|&(_, _, l)| l == 13)
            );
            if let Some(indices) = initial.take() {
                assert!(
                    c.program
                        .functions()
                        .iter()
                        .zip(indices)
                        .filter(|(f, previous)| f.function().subject() != previous)
                        .count()
                        > 2
                );
                assert_eq!(session.counts(), (2, 11, 11));
                options.debug.by_function[owner].fill(900);
                session.compile(&p, &options).unwrap();
                assert_eq!(session.counts(), (1, 12, 12));
            } else {
                assert_eq!(session.counts(), (13, 0, 0));
                initial = Some(
                    c.program
                        .functions()
                        .iter()
                        .map(|f| f.function().subject().clone())
                        .collect::<Vec<_>>(),
                );
            }
        }
    }

    #[test]
    #[cfg_attr(not(anvl_native_sdk), ignore = "requires the pinned native SDK")]
    fn reordered_same_signature_calls_keep_operand_order() {
        use anvl_runtime::{IntegerWidth, MachineInput, MachineLimits, Outcome, RuntimeValue};
        use anvl_semantic::{AdmissionBudget, AdmissionLimits};
        let input = MachineInput::new([], [], [], MachineLimits::generous())
            .unwrap()
            .with_sufficient_resources();
        let mut session = SessionCodegen::new(false);
        let options = dev();
        for reverse in [false, true, false] {
            let expr = if reverse {
                "two() - nine()"
            } else {
                "nine() - two()"
            };
            let source = format!(
                "module main;
                fn nine() -> u8 {{ 9_u8 }}
                fn two() -> u8 {{ 2_u8 }}
                fn other() -> u8 {{ 1_u8 }}
                fn main() -> u8 !{{panic}} {{ other(); {expr} }}"
            );
            let mut budget =
                AdmissionBudget::new(AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap());
            let c = anvl_elaborate::compile_source_with_admission(
                source.as_bytes(),
                anvl_runtime::TargetPointerWidth::W64,
                &mut budget,
            )
            .unwrap();
            let p = lower_and_verify_dev(
                &c.program,
                process::host_target().unwrap(),
                Limits::default(),
                options.workers,
            )
            .unwrap();
            let fresh = compile(&p, &options).unwrap();
            let reused = session.compile(&p, &options).unwrap();
            assert!(fresh.object_bytes() == reused.object_bytes());
            if reverse {
                assert_eq!(session.counts(), (3, 1, 0));
            }
            let result = reused
                .link(options.workers)
                .unwrap()
                .execute(&input)
                .unwrap();
            if reverse {
                assert!(
                    matches!(result.observation.outcome(),Some(Outcome::Panic(info)) if info.definition()==c.program.entry() && info.payload()==&PanicPayload::Overflow)
                );
            } else {
                assert_eq!(
                    result.observation.outcome(),
                    Some(&Outcome::Return(RuntimeValue::Unsigned {
                        width: IntegerWidth::W8,
                        value: 7
                    }))
                );
            }
        }
    }

    #[test]
    fn session_checks_positional_inputs_before_reusing_code() {
        let p = lowered(
            "module main;
             fn helper() -> u8 { 42_u8 }
             fn sibling() -> u8 { 2_u8 }
             fn main() -> u8 !{panic} { helper() + sibling() }",
        );
        let mut options = dev();
        options.debug.by_function = vec![vec![1]; 3];
        for verify in [false, true] {
            let mut session = SessionCodegen::new(verify);
            session.compile(&p, &options).unwrap();
            assert_eq!(session.counts(), (3, 0, 0));
            // Each shifted base independently invalidates a different slot.
            let old = session.previous.as_mut().unwrap();
            old.site_starts[0] += 1;
            old.literal_starts[1] += 1;
            session.compile(&p, &options).unwrap();
            assert_eq!(session.counts(), (2, 1, usize::from(verify)));

            options.debug.by_function[2][0] += 1;
            session.compile(&p, &options).unwrap();
            assert_eq!(session.counts(), (1, 2, if verify { 2 } else { 0 }));
            session.compile(&p, &options).unwrap();
            assert_eq!(session.counts(), (0, 3, if verify { 3 } else { 0 }));
        }
    }

    #[test]
    fn only_same_slot_scalar_leaves_survive_table_changes() {
        let p = lowered(
            "module main;
             fn helper(x: u8) -> u8 { x }
             fn forward() -> u8 { helper(42_u8) }
             fn sibling() -> u8 !{panic} {
                 var i = 0_u8;
                 while i < 2_u8 { i = i + 1_u8; };
                 i
             }
             fn main() -> u8 !{panic} { forward() + sibling() }",
        );
        let entry = p.program.entry as usize;
        let functions = &p.program.functions;
        assert_eq!(functions.len(), 4);
        let (caller, helper) = functions
            .iter()
            .enumerate()
            .filter(|(id, _)| *id != entry)
            .find_map(|(id, f)| {
                f.operations.iter().find_map(|op| match op {
                    Op::Call {
                        function: Callee::Direct(to),
                        ..
                    } => Some((id, *to as usize)),
                    _ => None,
                })
            })
            .unwrap();
        let sibling = (0..4)
            .find(|i| ![entry, caller, helper].contains(i))
            .unwrap();
        assert_ne!(functions[helper].signature, functions[entry].signature);
        assert!(independent_leaf(
            &functions[helper],
            helper,
            p.program.entry,
            p.program.entry,
        ));
        assert!(!independent_leaf(
            &functions[helper],
            helper,
            p.program.entry,
            helper as u32,
        ));
        for verify in [false, true] {
            let mut session = SessionCodegen::new(verify);
            session.compile(&p, &dev()).unwrap();
            // Change only the saved callee signature. The non-entry caller is
            // otherwise identical, but only the independent sibling may hit.
            let old = session.previous.as_mut().unwrap();
            old.program.functions[helper].signature = functions[entry].signature.clone();
            session.compile(&p, &dev()).unwrap();
            assert_eq!(session.counts(), (3, 1, usize::from(verify)));

            // The former entry is now a leaf. It must miss, and the next
            // generation must remember the new entry.
            session.previous.as_mut().unwrap().program.entry = helper as u32;
            session.compile(&p, &dev()).unwrap();
            assert_eq!(session.counts(), (3, 1, usize::from(verify)));
            assert_eq!(
                session.previous.as_ref().unwrap().program.entry,
                p.program.entry
            );

            // Moving both leaves changes the ordered signatures as well.
            let old = session.previous.as_mut().unwrap();
            old.program.functions.swap(helper, sibling);
            session.compile(&p, &dev()).unwrap();
            assert_eq!(session.counts(), (4, 0, 0));
        }
    }

    #[test]
    fn session_changed_body_misses_and_corrupt_hit_fails_closed() {
        let a = lowered("module main; fn main() -> u8 { 42_u8 }");
        let b = lowered("module main; fn main() -> u8 { 43_u8 }");
        let mut session = SessionCodegen::new(true);
        session.compile(&a, &dev()).unwrap();
        session.compile(&b, &dev()).unwrap();
        assert_eq!(session.counts(), (1, 0, 0));
        session.previous.as_mut().unwrap().compiled[0].code[0] ^= 1;
        assert!(matches!(
            session.compile(&b, &dev()),
            Err(NativeError::Invalid("session codegen mismatch"))
        ));
        session.compile(&b, &dev()).unwrap();
        assert_eq!(session.counts(), (1, 0, 0));
    }
}
