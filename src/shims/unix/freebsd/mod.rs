use rustc_middle::ty::TyCtxt;

use crate::shims::ShimTable;
use crate::shims::unix::freebsd::misc::EvalContextExt as _;
use crate::shims::unix::freebsd::sync::EvalContextExt as _;
use crate::shims::unix::freebsd::thread::EvalContextExt as _;
use crate::*;

pub mod misc;
pub mod sync;
pub mod thread;

pub fn register_shims<'tcx>(tcx: TyCtxt<'tcx>, shims: &mut ShimTable<'tcx>) {
    // thread.rs
    MiriInterpCx::register_pthread_getthreadid_np(tcx, shims);
    MiriInterpCx::register_pthread_setname_np(tcx, shims);
    MiriInterpCx::register_pthread_getname_np(tcx, shims);
    MiriInterpCx::register_pthread_attr_get_np(tcx, shims);
    MiriInterpCx::register_cpuset_getaffinity(tcx, shims);

    // misc.rs
    MiriInterpCx::register___error(tcx, shims);
    MiriInterpCx::register___xuname(tcx, shims);
    MiriInterpCx::register_sysctl(tcx, shims);

    // sync.rs
    MiriInterpCx::register__umtx_op(tcx, shims);
}
