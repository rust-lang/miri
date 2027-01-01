use rustc_middle::ty::TyCtxt;

use crate::shims::ShimTable;
use crate::shims::unix::linux::thread::EvalContextExt as _;
use crate::*;

pub mod foreign_items;
pub mod mem;
pub mod thread;

pub fn register_shims<'tcx>(tcx: TyCtxt<'tcx>, shims: &mut ShimTable<'tcx>) {
    MiriInterpCx::register___pthread_get_minstack(tcx, shims);
    MiriInterpCx::register_pthread_setname_np(tcx, shims);
    MiriInterpCx::register_pthread_getname_np(tcx, shims);
    MiriInterpCx::register_pthread_getattr_np(tcx, shims);
}
