use crate::*;

impl<'tcx> EvalContextExt<'tcx> for crate::MiriInterpCx<'tcx> {}
pub trait EvalContextExt<'tcx>: crate::MiriInterpCxExt<'tcx> {
    declare_shim! {
        name: sendfile,
        sig: extern "C" fn(i32, i32, *libc::off_t, usize) -> isize,
        available_on: |tcx| matches!(tcx.sess.target.os, Os::Android | Os::Linux),
        only_in_std: true,
    }
    fn sendfile(
        &mut self,
        [_out_fd, _in_fd, _offset, _count]: [&OpTy<'tcx>; 4],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        // Force std to use a fallback path.
        ecx.set_errno_and_return_neg1(LibcError("ENOSYS"), dest)
    }
}
