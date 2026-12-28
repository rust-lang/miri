use crate::machine::{SIGRTMAX, SIGRTMIN};
use crate::*;

impl<'tcx> EvalContextExt<'tcx> for crate::MiriInterpCx<'tcx> {}
pub trait EvalContextExt<'tcx>: crate::MiriInterpCxExt<'tcx> {
    declare_shim! {
        name: __libc_current_sigrtmin,
        sig: extern "C" fn() -> i32,
    }
    fn __libc_current_sigrtmin(
        &mut self,
        []: [&OpTy<'tcx>; 0],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        ecx.write_int(SIGRTMIN, dest)
    }

    declare_shim! {
        name: __libc_current_sigrtmax,
        sig: extern "C" fn() -> i32,
    }
    fn __libc_current_sigrtmax(
        &mut self,
        []: [&OpTy<'tcx>; 0],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        ecx.write_int(SIGRTMAX, dest)
    }

    declare_shim! {
        name: gnu_get_libc_version,
        sig: extern "C" fn() -> *_,
        available_on: |tcx| tcx.sess.target.env == Env::Gnu,
        only_in_std: true,
    }
    fn gnu_get_libc_version(
        &mut self,
        []: [&OpTy<'tcx>; 0],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        // We have to be at least version 2.26 so that std does not call `res_init`.
        // This returns a C string, so we have to add a null terminator.
        let version = "2.26\0";
        let version = ecx.allocate_str_dedup(version)?;
        ecx.write_pointer(version.ptr(), dest)
    }
}
