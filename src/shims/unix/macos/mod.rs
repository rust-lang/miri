use rustc_middle::ty::TyCtxt;

use crate::shims::ShimTable;
use crate::shims::unix::macos::misc::EvalContextExt as _;
use crate::shims::unix::macos::sync::EvalContextExt as _;
use crate::shims::unix::macos::thread::EvalContextExt as _;
use crate::shims::unix::macos::time::EvalContextExt as _;
use crate::*;

pub mod misc;
pub mod sync;
pub mod thread;
pub mod time;

pub fn register_shims<'tcx>(tcx: TyCtxt<'tcx>, shims: &mut ShimTable<'tcx>) {
    // sync.rs
    MiriInterpCx::register_os_sync_wait_on_address(tcx, shims);
    MiriInterpCx::register_os_sync_wait_on_address_with_deadline(tcx, shims);
    MiriInterpCx::register_os_sync_wait_on_address_with_timeout(tcx, shims);
    MiriInterpCx::register_os_sync_wake_by_address_any(tcx, shims);
    MiriInterpCx::register_os_sync_wake_by_address_all(tcx, shims);
    MiriInterpCx::register_os_unfair_lock_lock(tcx, shims);
    MiriInterpCx::register_os_unfair_lock_trylock(tcx, shims);
    MiriInterpCx::register_os_unfair_lock_unlock(tcx, shims);
    MiriInterpCx::register_os_unfair_lock_assert_owner(tcx, shims);
    MiriInterpCx::register_os_unfair_lock_assert_not_owner(tcx, shims);
    MiriInterpCx::register_dispatch_semaphore_create(tcx, shims);
    MiriInterpCx::register_dispatch_semaphore_wait(tcx, shims);
    MiriInterpCx::register_dispatch_semaphore_signal(tcx, shims);
    MiriInterpCx::register_dispatch_release(tcx, shims);
    MiriInterpCx::register_dispatch_time(tcx, shims);
    // thread.rs
    MiriInterpCx::register__tlv_atexit(tcx, shims);
    MiriInterpCx::register_pthread_get_stackaddr_np(tcx, shims);
    MiriInterpCx::register_pthread_get_stacksize_np(tcx, shims);
    MiriInterpCx::register_pthread_setname_np(tcx, shims);
    MiriInterpCx::register_pthread_getname_np(tcx, shims);
    MiriInterpCx::register_pthread_threadid_np(tcx, shims);
    // time.rs
    MiriInterpCx::register_mach_absolute_time(tcx, shims);
    MiriInterpCx::register_mach_timebase_info(tcx, shims);
    MiriInterpCx::register_mach_wait_until(tcx, shims);
    // misc.rs
    MiriInterpCx::register_CCRandomGenerateBytes(tcx, shims);
    MiriInterpCx::register__NSGetEnviron(tcx, shims);
    MiriInterpCx::register__NSGetArgc(tcx, shims);
    MiriInterpCx::register__NSGetArgv(tcx, shims);
    MiriInterpCx::register__NSGetExecutablePath(tcx, shims);
    MiriInterpCx::register_confstr(tcx, shims);
}
