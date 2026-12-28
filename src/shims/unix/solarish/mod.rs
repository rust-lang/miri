use rustc_middle::ty::TyCtxt;

use crate::shims::ShimTable;
use crate::shims::unix::solarish::misc::EvalContextExt as _;
use crate::shims::unix::solarish::thread::EvalContextExt as _;
use crate::*;

pub mod misc;
pub mod thread;

pub fn register_shims<'tcx>(tcx: TyCtxt<'tcx>, shims: &mut ShimTable<'tcx>) {
    // thread.rs
    MiriInterpCx::register_pthread_setname_np(tcx, shims);
    MiriInterpCx::register_pthread_getname_np(tcx, shims);
    // misc.rs
    MiriInterpCx::register_stack_getbounds(tcx, shims);
    MiriInterpCx::register_pset_info(tcx, shims);
}
