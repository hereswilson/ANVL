use anvl_elaborate::ReplayEngine::{self, Reference, Ssa};
use anvl_runtime::TargetPointerWidth::{self, W32, W64};

pub fn replays(ordinary: bool) -> (&'static [TargetPointerWidth], &'static [ReplayEngine]) {
    if ordinary && !cfg!(feature = "cli") && std::env::var_os("CI").is_none() {
        match std::env::var("ANVL_EDIT_W64").as_deref() {
            Ok("reference") => return (&[W64], &[Reference]),
            Ok("both") => return (&[W64], &[Reference, Ssa]),
            _ => {}
        }
    }
    (&[W32, W64], &[Reference, Ssa])
}
