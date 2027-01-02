use rustc_middle::ty::TyCtxt;

use crate::shims::ShimTable;
use crate::shims::unix::linux_like::fs::EvalContextExt as _;
use crate::shims::unix::linux_like::syscall::EvalContextExt as _;
use crate::shims::unix::linux_like::thread::EvalContextExt as _;
use crate::*;

pub mod fs;
pub mod sync;
pub mod syscall;
pub mod thread;

pub fn register_shims<'tcx>(tcx: TyCtxt<'tcx>, shims: &mut ShimTable<'tcx>) {
    // fs.rs
    MiriInterpCx::register_sendfile(tcx, shims);
    MiriInterpCx::register_sendfile64(tcx, shims);
    MiriInterpCx::register_splice(tcx, shims);
    MiriInterpCx::register_sync_file_range(tcx, shims);
    MiriInterpCx::register_copy_file_range(tcx, shims);
    MiriInterpCx::register_statx(tcx, shims);
    MiriInterpCx::register_fallocate(tcx, shims);
    MiriInterpCx::register_fallocate64(tcx, shims);
    // syscall.rs
    MiriInterpCx::register_syscall(tcx, shims);
    // thread.rs
    MiriInterpCx::register_gettid(tcx, shims);
    MiriInterpCx::register_prctl(tcx, shims);
    MiriInterpCx::register___cxa_thread_atexit_impl(tcx, shims);
}
