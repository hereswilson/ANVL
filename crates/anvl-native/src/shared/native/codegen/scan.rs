//! Strip-mine proven immutable text scans. The original loop is still
//! responsible for tails, Unicode, exits and all potentially failing checks.
use super::*;

mod proof;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
pub(in crate::shared::native) use proof::whole_scan;

enum Plan {
    Count(u128),
    Runs(u128),
    FirstHit {
        prefixes: Vec<u128>,
        hit: u128,
        keep: u128,
    },
}

impl Plan {
    fn cheap(&self) -> bool {
        let cost = |class: u128| class.count_ones().min(class.count_zeros());
        let comparisons = match self {
            Self::Count(c) | Self::Runs(c) => cost(*c),
            Self::FirstHit {
                prefixes,
                hit,
                keep,
            } => cost(*hit) + cost(*keep) + prefixes.iter().copied().map(cost).sum::<u32>(),
        };
        comparisons <= 8
    }
}

impl Builder<'_, '_> {
    pub(super) fn try_scan(
        &mut self,
        header: usize,
        budget: &mut usize,
    ) -> Result<(), NativeError> {
        let block = &self.f.blocks[header];
        let Some(&Op::TextScalar { source, index, .. }) =
            self.f.operations[block.operations.clone()].first()
        else {
            return Ok(());
        };
        let Some(scalars) = self.input_scalars(source) else {
            return Ok(());
        };
        let params = self
            .f
            .operands(block.parameters)
            .map_err(|_| NativeError::Invalid("scan parameters"))?;
        if !params.starts_with(&[source, index]) || !matches!(block.end, End::Branch { .. }) {
            return Ok(());
        }
        *budget -= 1;
        let Some(plan) = proof::prove(self.f, header) else {
            return Ok(());
        };
        let head = self.blocks[header];
        let mut args = self.b.block_params(head).to_vec();
        let [ptr, bytes, _, pos, count, flags @ ..] = &mut args[..] else {
            return Err(NativeError::Invalid("scan layout"));
        };
        let vector = self.b.create_block();
        let scalar = self.b.create_block();
        let ascii = self.b.ins().icmp(IntCC::Equal, *bytes, scalars);
        let inside = self
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, *pos, *bytes);
        let left = self.b.ins().isub(*bytes, *pos);
        let full = self
            .b
            .ins()
            .icmp_imm_u(IntCC::UnsignedGreaterThanOrEqual, left, 16);
        let limit = self.int(u64::MAX - 16);
        let safe = self
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, *count, limit);
        let ok = self.b.ins().band(ascii, inside);
        let ok = self.b.ins().band(ok, full);
        let ok = self.b.ins().band(ok, safe);
        self.b.ins().brif(ok, vector, &[], scalar, &[]);

        self.b.switch_to_block(vector);
        let address = self.b.ins().iadd(*ptr, *pos);
        let bytes = self
            .b
            .ins()
            .load(types::I8X16, MemFlagsData::new(), address, 0);
        let hits = self.scan_hits(bytes, &plan, flags);
        let n = self.b.ins().popcnt(hits);
        let n = self.b.ins().uextend(types::I64, n);
        *count = self.b.ins().iadd(*count, n);
        *pos = self.b.ins().iadd_imm_u(*pos, 16);
        let args = args.into_iter().map(BlockArg::Value).collect::<Vec<_>>();
        self.b.ins().jump(head, &args);
        self.b.switch_to_block(scalar);
        Ok(())
    }

    fn class_mask(&mut self, bytes: Value, mut class: u128) -> Value {
        let invert = class.count_ones() > 64;
        if invert {
            class = !class
        }
        let mut matches = None;
        while class != 0 {
            let c = self
                .b
                .ins()
                .iconst(types::I8, i64::from(class.trailing_zeros()));
            class &= class - 1;
            let splat = self.b.ins().splat(types::I8X16, c);
            let eq = self.b.ins().icmp(IntCC::Equal, bytes, splat);
            matches = Some(match matches {
                None => eq,
                Some(mask) => self.b.ins().bor(mask, eq),
            });
        }
        let Some(mask) = matches else {
            return self
                .b
                .ins()
                .iconst(types::I32, if invert { 65535 } else { 0 });
        };
        let bits = self.b.ins().vhigh_bits(types::I16, mask);
        let bits = self.b.ins().uextend(types::I32, bits);
        if invert {
            self.b.ins().bxor_imm_u(bits, 65535)
        } else {
            bits
        }
    }

    // Bit 0 describes the first byte. Shift in the state from the scalar
    // loop or preceding vector, and save bit 15 for the next iteration.
    fn previous(&mut self, mask: Value, flag: &mut Value) -> Value {
        let incoming = self.b.ins().uextend(types::I32, *flag);
        let high = self.b.ins().ushr_imm_u(mask, 15);
        *flag = self.b.ins().ireduce(types::I8, high);
        let shifted = self.b.ins().ishl_imm_u(mask, 1);
        self.b.ins().bor(shifted, incoming)
    }

    fn scan_hits(&mut self, bytes: Value, plan: &Plan, flags: &mut [Value]) -> Value {
        match plan {
            Plan::Count(class) => self.class_mask(bytes, *class),
            Plan::Runs(class) => {
                let mask = self.class_mask(bytes, *class);
                let prev = self.previous(mask, &mut flags[0]);
                self.b.ins().band_not(mask, prev)
            }
            Plan::FirstHit {
                prefixes,
                hit,
                keep,
            } => {
                let mut prev = self.b.ins().iconst(types::I32, 65535);
                for (&class, flag) in prefixes.iter().zip(flags.iter_mut()) {
                    let mask = self.class_mask(bytes, class);
                    let mask = self.b.ins().band(mask, prev);
                    prev = self.previous(mask, flag);
                }
                let hits = self.class_mask(bytes, *hit);
                let hits = self.b.ins().band(hits, prev);
                let keep = self.class_mask(bytes, *keep);
                let matched = &mut flags[prefixes.len()];
                let incoming = self.b.ins().uextend(types::I32, *matched);
                // Every hit is a keep. Adding the two masks sets carry on
                // hits, clears it on delimiters and propagates it elsewhere.
                // XOR recovers carry into each bit, suppressing repeat hits.
                let sum = self.b.ins().iadd(keep, hits);
                let sum = self.b.ins().iadd(sum, incoming);
                let high = self.b.ins().ushr_imm_u(sum, 16);
                *matched = self.b.ins().ireduce(types::I8, high);
                let xor = self.b.ins().bxor(keep, hits);
                let carry = self.b.ins().bxor(xor, sum);
                self.b.ins().band_not(hits, carry)
            }
        }
    }
}
