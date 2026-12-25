use crate::shims::unix::thread::{EvalContextExt as _, ThreadNameResult};
use crate::*;

// The documentation of glibc complains that the kernel never exposes
// TASK_COMM_LEN through the headers, so it's assumed to always be 16 bytes
// long including a null terminator.
const TASK_COMM_LEN: u64 = 16;

impl<'tcx> EvalContextExt<'tcx> for crate::MiriInterpCx<'tcx> {}
pub trait EvalContextExt<'tcx>: crate::MiriInterpCxExt<'tcx> {
    declare_shim! {
        name: __pthread_get_minstack,
        sig: extern "C" fn(*libc::pthread_attr_t) -> usize,
        only_in_std: true,
    }
    fn __pthread_get_minstack(
        &mut self,
        [_attr]: [&OpTy<'tcx>; 1],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        let val = ecx.eval_libc("PTHREAD_STACK_MIN");
        ecx.write_scalar(val, dest)
    }

    declare_shim! {
        name: pthread_setname_np,
        sig: extern "C" fn(libc::pthread_t, *_) -> i32,
    }
    fn pthread_setname_np(
        &mut self,
        [thread, name]: [&OpTy<'tcx>; 2],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        let res = match ecx.pthread_setname_np_shared(
            Some(thread),
            name,
            TASK_COMM_LEN,
            /* truncate */ false,
        )? {
            ThreadNameResult::Ok => Scalar::from_u32(0),
            ThreadNameResult::NameTooLong => ecx.eval_libc("ERANGE"),
        };
        ecx.write_scalar(res, dest)
    }

    declare_shim! {
        name: pthread_getname_np,
        sig: extern "C" fn(libc::pthread_t, *_, usize) -> i32,
    }
    fn pthread_getname_np(
        &mut self,
        [thread, name, len]: [&OpTy<'tcx>; 3],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        // The function's behavior isn't portable between platforms.
        // In case of glibc, the length of the output buffer must
        // be not shorter than TASK_COMM_LEN.
        let len = ecx.read_scalar(len)?;
        let res = if len.to_target_usize(ecx)? >= TASK_COMM_LEN {
            match ecx.pthread_getname_np_shared(
                Some(thread),
                ecx.read_pointer(name)?,
                len,
                /* truncate */ false,
            )? {
                ThreadNameResult::Ok => Scalar::from_u32(0),
                ThreadNameResult::NameTooLong => unreachable!(),
            }
        } else {
            ecx.eval_libc("ERANGE")
        };
        ecx.write_scalar(res, dest)
    }

    declare_shim! {
        name: pthread_getattr_np,
        sig: extern "C" fn(libc::pthread_t, *libc::pthread_attr_t) -> i32,
        only_in_std: true,
    }
    fn pthread_getattr_np(
        &mut self,
        [_thread, attr]: [&OpTy<'tcx>; 2],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        // The caller will `pthread_attr_destroy` this, so it needs to be initialized.
        ecx.pthread_attr_init(attr, dest)
    }
}
