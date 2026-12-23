//! One successful generation, owned by the fixed-path development session.
use super::*;

pub struct SessionCodegen {
    verify: bool,
    previous: Option<Generation>,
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
            counts: (0, 0, 0),
        }
    }

    /// User bodies compiled on misses, reused, and independently recompiled on hits.
    pub fn counts(&self) -> (usize, usize, usize) {
        self.counts
    }

    pub fn compile<'a>(
        &mut self,
        program: &'a VerifiedLoweredProgram,
        options: &Options,
    ) -> Result<Artifact<'a>, NativeError> {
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
                let same = *slot == p.functions[id];
                if !same {
                    slot.clone_from(&p.functions[id]);
                }
                let hit = same
                    && old.site_starts[id] == meta.site_starts[id]
                    && old.literal_starts[id] == meta.literal_starts[id]
                    && old.debug.by_function.get(id) == debug.by_function.get(id)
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

    fn dev() -> Options {
        Options {
            optimization: Optimization::None,
            verifier: true,
            ..Options::default()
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
