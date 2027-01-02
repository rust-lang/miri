use crate::shims::unix::ThreadNameResult;
use crate::shims::unix::thread::EvalContextExt as _;
use crate::*;

impl<'tcx> EvalContextExt<'tcx> for crate::MiriInterpCx<'tcx> {}
pub trait EvalContextExt<'tcx>: crate::MiriInterpCxExt<'tcx> {
    declare_shim! {
        name: _tlv_atexit,
        sig: extern "C" fn(fn(..) -> _, *_) -> (),
    }
    fn _tlv_atexit(
        &mut self,
        [dtor, data]: [&OpTy<'tcx>; 2],
        _dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        let dtor = ecx.read_pointer(dtor)?;
        let dtor = ecx.get_ptr_fn(dtor)?.as_instance()?;
        let data = ecx.read_scalar(data)?;
        ecx.machine.tls.add_thread_atexit(
            ecx.active_thread(),
            dtor,
            data,
            ecx.machine.current_user_relevant_span(),
        )
    }

    declare_shim! {
        name: pthread_get_stackaddr_np,
        sig: extern "C" fn(libc::pthread_t) -> *_,
    }
    fn pthread_get_stackaddr_np(
        &mut self,
        [thread]: [&OpTy<'tcx>; 1],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        ecx.read_target_usize(thread)?;
        ecx.write_int(ecx.machine.stack_addr, dest)
    }

    declare_shim! {
        name: pthread_get_stacksize_np,
        sig: extern "C" fn(libc::pthread_t) -> usize,
    }
    fn pthread_get_stacksize_np(
        &mut self,
        [thread]: [&OpTy<'tcx>; 1],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        ecx.read_target_usize(thread)?;
        ecx.write_int(ecx.machine.stack_size, dest)
    }

    declare_shim! {
        name: pthread_setname_np,
        sig: extern "C" fn(*_) -> i32,
    }
    fn pthread_setname_np(
        &mut self,
        [name]: [&OpTy<'tcx>; 1],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        // The real implementation has logic in two places:
        // * in userland at https://github.com/apple-oss-distributions/libpthread/blob/c032e0b076700a0a47db75528a282b8d3a06531a/src/pthread.c#L1178-L1200,
        // * in kernel at https://github.com/apple-oss-distributions/xnu/blob/8d741a5de7ff4191bf97d57b9f54c2f6d4a15585/bsd/kern/proc_info.c#L3218-L3227.
        //
        // The function in libc calls the kernel to validate
        // the security policies and the input. If all of the requirements
        // are met, then the name is set and 0 is returned. Otherwise, if
        // the specified name is lomnger than MAXTHREADNAMESIZE, then
        // ENAMETOOLONG is returned.
        match ecx.pthread_setname_np_shared(
            None,
            name,
            ecx.eval_libc("MAXTHREADNAMESIZE").to_target_usize(ecx)?,
            /* truncate */ false,
        )? {
            ThreadNameResult::Ok => {
                // Contrary to the manpage, `pthread_setname_np` on macOS still
                // returns an integer indicating success.
                ecx.write_int(0, dest)
            }
            ThreadNameResult::NameTooLong => {
                // Testing on native systems indicates that the error is returned via errno.
                ecx.set_errno_and_return_neg1(LibcError("ENAMETOOLONG"), dest)
            }
        }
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
        // In case of macOS, a truncated name (due to a too small buffer)
        // does not lead to an error.
        //
        // For details, see the implementation at
        // https://github.com/apple-oss-distributions/libpthread/blob/c032e0b076700a0a47db75528a282b8d3a06531a/src/pthread.c#L1160-L1175.
        // The key part is the strlcpy, which truncates the resulting value,
        // but always null terminates (except for zero sized buffers).
        match ecx.pthread_getname_np_shared(
            Some(thread),
            ecx.read_pointer(name)?,
            ecx.read_scalar(len)?,
            /* truncate */ true,
        )? {
            ThreadNameResult::Ok => ecx.write_int(0, dest),
            // `NameTooLong` is possible when the buffer is zero sized,
            ThreadNameResult::NameTooLong => ecx.write_int(0, dest),
        }
    }

    declare_shim! {
        name: pthread_threadid_np,
        sig: extern "C" fn(libc::pthread_t, *u64) -> i32,
    }
    /// The Apple-specific `int pthread_threadid_np(pthread_t thread, uint64_t *thread_id)`, which
    /// allows querying the ID for arbitrary threads, identified by their pthread_t.
    ///
    /// API documentation: <https://www.manpagez.com/man/3/pthread_threadid_np/>.
    fn pthread_threadid_np(
        &mut self,
        [thread_op, tid_op]: [&OpTy<'tcx>; 2],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        let tid_dest = ecx.read_pointer(tid_op)?;
        if ecx.ptr_is_null(tid_dest)? {
            // If NULL is passed, an error is immediately returned
            return ecx.write_scalar(ecx.eval_libc("EINVAL"), dest);
        }

        let thread = ecx.read_int::<i128>(thread_op)?;
        let thread = if thread == 0 {
            // Null thread ID indicates that we are querying the active thread.
            ecx.machine.threads.active_thread()
        } else {
            // Our pthread_t is just the raw ThreadId.
            // macOS documents this to return an error and indeed it does not seem to segfault.
            let Ok(thread) = ecx.thread_id_try_from(thread) else {
                return ecx.write_scalar(ecx.eval_libc("ESRCH"), dest);
            };
            thread
        };

        // This returns an `int`, not a `pthread_t`, so we treat it like we treat `gettid` on Linux.
        let tid = ecx.get_tid(thread);
        let tid_dest = ecx.deref_pointer(tid_op)?;
        ecx.write_int(tid, &tid_dest)?;

        // Possible errors have been handled, return success.
        ecx.write_int(0, dest)
    }
}
