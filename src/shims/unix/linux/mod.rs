use rustc_middle::ty::TyCtxt;

use crate::shims::ShimTable;
use crate::shims::unix::linux::mem::EvalContextExt as _;
use crate::shims::unix::linux::misc::EvalContextExt as _;
use crate::shims::unix::linux::thread::EvalContextExt as _;
use crate::*;

pub mod mem;
pub mod misc;
pub mod thread;

pub fn register_shims<'tcx>(tcx: TyCtxt<'tcx>, shims: &mut ShimTable<'tcx>) {
    // thread.rs
    MiriInterpCx::register___pthread_get_minstack(tcx, shims);
    MiriInterpCx::register_pthread_setname_np(tcx, shims);
    MiriInterpCx::register_pthread_getname_np(tcx, shims);
    MiriInterpCx::register_pthread_getattr_np(tcx, shims);
    // mem.rs
    MiriInterpCx::register_mremap(tcx, shims);
    // misc.rs
    MiriInterpCx::register___libc_current_sigrtmin(tcx, shims);
    MiriInterpCx::register___libc_current_sigrtmax(tcx, shims);
    MiriInterpCx::register_gnu_get_libc_version(tcx, shims);
}
