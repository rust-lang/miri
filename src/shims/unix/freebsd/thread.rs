use crate::shims::unix::*;
use crate::*;

impl<'tcx> EvalContextExt<'tcx> for crate::MiriInterpCx<'tcx> {}
pub trait EvalContextExt<'tcx>: crate::MiriInterpCxExt<'tcx> {
    declare_shim! {
        name: pthread_getthreadid_np,
        sig: extern "C" fn() -> i32,
    }
    fn pthread_getthreadid_np(
        &mut self,
        []: [&OpTy<'tcx>; 0],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        // For most platforms the return type is an `i32`, but some are unsigned. The TID
        // will always be positive so we don't need to differentiate.
        let tid = ecx.get_tid(ecx.active_thread());
        ecx.write_int(tid, dest)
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
        let max_len = u64::MAX; // FreeBSD does not seem to have a limit.
        let res = match ecx.pthread_setname_np_shared(
            Some(thread),
            name,
            max_len,
            /* truncate */ false,
        )? {
            ThreadNameResult::Ok => Scalar::from_u32(0),
            ThreadNameResult::NameTooLong => unreachable!(),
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
        // FreeBSD's pthread_getname_np uses strlcpy, which truncates the resulting value,
        // but always adds a null terminator (except for zero-sized buffers).
        // https://github.com/freebsd/freebsd-src/blob/c2d93a803acef634bd0eede6673aeea59e90c277/lib/libthr/thread/thr_info.c#L119-L144
        let res = match ecx.pthread_getname_np_shared(
            Some(thread),
            ecx.read_pointer(name)?,
            ecx.read_scalar(len)?,
            /* truncate */ true,
        )? {
            ThreadNameResult::Ok => Scalar::from_u32(0),
            // `NameTooLong` is possible when the buffer is zero sized,
            ThreadNameResult::NameTooLong => Scalar::from_u32(0),
        };
        ecx.write_scalar(res, dest)
    }

    declare_shim! {
        name: pthread_attr_get_np,
        sig: extern "C" fn(libc::pthread_t, *libc::pthread_attr_t) -> i32,
        only_in_std: true,
        // The caller will `pthread_attr_destroy` this, so it needs to be initialized.
        call: |ecx, [_thread, attr], dest| ecx.pthread_attr_init(attr, dest)
    }

    declare_shim! {
        name: cpuset_getaffinity,
        sig: extern "C" fn(i32, i32, i64, usize, *_) -> i32,
    }
    /// The "same" kind of api as `sched_getaffinity` but more fine grained control for FreeBSD specifically.
    fn cpuset_getaffinity(
        &mut self,
        [level, which, id, set_size, mask]: [&OpTy<'tcx>; 5],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();
        let level = ecx.read_scalar(level)?.to_i32()?;
        let which = ecx.read_scalar(which)?.to_i32()?;
        let id = ecx.read_scalar(id)?.to_i64()?;
        let set_size = ecx.read_target_usize(set_size)?; // measured in bytes
        let mask = ecx.read_pointer(mask)?;

        if ecx.machine.thread_cpu_affinity.is_none() {
            throw_unsup_format!("`cpuset_getaffinity` is not supported on #![no_core] programs")
        }

        let _level_root = ecx.eval_libc_i32("CPU_LEVEL_ROOT");
        let _level_cpuset = ecx.eval_libc_i32("CPU_LEVEL_CPUSET");
        let level_which = ecx.eval_libc_i32("CPU_LEVEL_WHICH");

        let _which_tid = ecx.eval_libc_i32("CPU_WHICH_TID");
        let which_pid = ecx.eval_libc_i32("CPU_WHICH_PID");
        let _which_jail = ecx.eval_libc_i32("CPU_WHICH_JAIL");
        let _which_cpuset = ecx.eval_libc_i32("CPU_WHICH_CPUSET");
        let _which_irq = ecx.eval_libc_i32("CPU_WHICH_IRQ");

        // For sched_getaffinity, the current process is identified by -1.
        // TODO: Use gettid? I'm (LorrensP-2158466) not that familiar with this api .
        let id = match id {
            -1 => ecx.active_thread(),
            _ =>
                throw_unsup_format!(
                    "`cpuset_getaffinity` is only supported with a pid of -1 (indicating the current thread)"
                ),
        };

        // We only support CPU_LEVEL_WHICH and CPU_WHICH_PID for now.
        // This is the bare minimum to make the tests pass.
        if level != level_which || which != which_pid {
            throw_unsup_format!(
                "`cpuset_getaffinity` is only supported with `level` set to CPU_LEVEL_WHICH and `which` set to CPU_WHICH_PID."
            );
        } else if let Some(cpuset) = ecx.machine.thread_cpu_affinity.as_ref().unwrap().get(&id) {
            // `cpusetsize` must be large enough to contain the entire CPU mask.
            // FreeBSD only uses `cpusetsize` to verify that it's sufficient for the kernel's CPU mask.
            // If it's too small, the syscall returns ERANGE.
            // If it's large enough, copying the kernel mask to user space is safe, regardless of the actual size.
            // See https://github.com/freebsd/freebsd-src/blob/909aa6781340f8c0b4ae01c6366bf1556ee2d1be/sys/kern/kern_cpuset.c#L1985
            if set_size < u64::from(ecx.machine.num_cpus).div_ceil(8) {
                ecx.set_errno_and_return_neg1(LibcError("ERANGE"), dest)
            } else {
                let cpuset = cpuset.clone();
                let byte_count = Ord::min(cpuset.as_slice().len(), set_size.try_into().unwrap());
                ecx.write_bytes_ptr(mask, cpuset.as_slice()[..byte_count].iter().copied())?;
                ecx.write_int(0, dest)
            }
        } else {
            // `id` is always that of the active thread, so this is currently unreachable.
            unreachable!();
        }
    }
}
