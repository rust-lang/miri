use rustc_middle::ty::TyCtxt;

use crate::shims::ShimTable;
use crate::shims::unix::freebsd::foreign_items::EvalContextExt as _;
use crate::shims::unix::freebsd::sync::EvalContextExt as _;
use crate::shims::unix::freebsd::thread::EvalContextExt as _;
use crate::*;

pub mod foreign_items;
pub mod sync;
pub mod thread;

pub fn register_shims<'tcx>(tcx: TyCtxt<'tcx>, shims: &mut ShimTable<'tcx>) {
    MiriInterpCx::register_pthread_getthreadid_np(tcx, shims);

    // Miscellaneous
    MiriInterpCx::register_sysctl(tcx, shims);

    // Synchronization primitivies
    MiriInterpCx::register__umtx_op(tcx, shims);
}
