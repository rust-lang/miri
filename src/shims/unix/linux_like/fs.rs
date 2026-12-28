use crate::*;

impl<'tcx> EvalContextExt<'tcx> for crate::MiriInterpCx<'tcx> {}
pub trait EvalContextExt<'tcx>: crate::MiriInterpCxExt<'tcx> {
    declare_shim! {
        name: sendfile,
        sig: extern "C" fn(i32, i32, *libc::off_t, usize) -> isize,
        only_in_std: true,
    }
    declare_shim! {
        name: sendfile64,
        sig: extern "C" fn(i32, i32, *libc::off64_t, usize) -> isize,
        only_in_std: true,
        call: |ecx, args, dest| ecx.sendfile(args, dest),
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

    declare_shim! {
        name: splice,
        sig: extern "C" fn(i32, *libc::off_t, i32, *libc::off_t, usize, u32) -> isize,
    }
    fn splice(
        &mut self,
        [_src_fd, _src_offset, _dst_fd, _dst_offset, _len, _flags]: [&OpTy<'tcx>; 6],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        // Force std to use a fallback path.
        ecx.set_errno_and_return_neg1(LibcError("ENOSYS"), dest)
    }
}
