#![forbid(unsafe_code)]

//! Compiler-private native input admission. This is not an execution permit.

pub mod emit;
pub mod layout;
pub mod scalar;
pub mod shared;
pub mod toolchain;

#[cfg(feature = "native-dev")]
#[allow(dead_code)] // Shared with build.rs, which uses the compiler-side SDK routines.
mod dev_sdk;

use anvl_runtime::TargetPointerWidth;
use anvl_semantic::AdmissionBudget;
use anvl_ssa::{LoweringError, VerifiedProgram};

/// First native target; tool execution host and SDK qualification are separate.
pub const TARGET_TRIPLE: &str = "x86_64-unknown-linux-gnu";

#[derive(Debug)]
pub struct NativeInput {
    program: VerifiedProgram,
}

impl NativeInput {
    pub fn program(&self) -> &VerifiedProgram {
        &self.program
    }
}

#[derive(Debug, Eq, PartialEq)]
pub enum NativeAdmissionError {
    TargetPointerWidthMismatch,
    CheckedSsa(LoweringError),
}

/// Consume and re-admit SSA using the caller's existing source admission budget.
/// Native subset/tool/artifact admission must follow before lowering/execution.
pub fn admit(
    program: VerifiedProgram,
    budget: &mut AdmissionBudget,
) -> Result<NativeInput, NativeAdmissionError> {
    if program.target_pointer_width() != TargetPointerWidth::W64 {
        return Err(NativeAdmissionError::TargetPointerWidthMismatch);
    }
    let program = program
        .admit(budget)
        .map_err(NativeAdmissionError::CheckedSsa)?;
    Ok(NativeInput { program })
}
