use std::time::Duration;

use crate::*;

impl<'tcx> EvalContextExt<'tcx> for crate::MiriInterpCx<'tcx> {}
pub trait EvalContextExt<'tcx>: crate::MiriInterpCxExt<'tcx> {
    declare_shim! {
        name: mach_absolute_time,
        sig: extern "C" fn() -> u64,
    }
    fn mach_absolute_time(
        &mut self,
        []: [&OpTy<'tcx>; 0],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        // This returns a u64, with time units determined dynamically by `mach_timebase_info`.
        // We return plain nanoseconds.
        let duration =
            ecx.machine.monotonic_clock.now().duration_since(ecx.machine.monotonic_clock.epoch());
        let res = u64::try_from(duration.as_nanos()).map_err(|_| {
            err_unsup_format!("programs running longer than 2^64 nanoseconds are not supported")
        })?;
        ecx.write_int(res, dest)
    }

    declare_shim! {
        name: mach_timebase_info,
        sig: extern "C" fn(*libc::mach_timebase_info) -> i32,
    }
    fn mach_timebase_info(
        &mut self,
        [info_op]: [&OpTy<'tcx>; 1],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        let info = ecx.deref_pointer(info_op)?;

        // Since our emulated ticks in `mach_absolute_time` *are* nanoseconds,
        // no scaling needs to happen.
        let (numerator, denom) = (1, 1);
        ecx.write_int_fields(&[numerator.into(), denom.into()], &info)?;

        ecx.write_int(0, dest) // KERN_SUCCESS
    }

    declare_shim! {
        name: mach_wait_until,
        sig: extern "C" fn(u64) -> i32,
    }
    fn mach_wait_until(
        &mut self,
        [deadline_op]: [&OpTy<'tcx>; 1],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        let deadline = ecx.read_scalar(deadline_op)?.to_u64()?;
        // Our mach_absolute_time "ticks" are plain nanoseconds.
        let deadline = Duration::from_nanos(deadline);
        // This is *absolute* time.
        let deadline = ecx.machine.monotonic_clock.epoch().add_lossy(deadline);

        ecx.block_thread(
            BlockReason::Sleep,
            Some(deadline.into()),
            callback!(
                @capture<'tcx> {}
                |_ecx, unblock: UnblockKind| {
                    assert_eq!(unblock, UnblockKind::TimedOut);
                    interp_ok(())
                }
            ),
        );

        ecx.write_int(0, dest) // KERN_SUCCESS
    }
}
