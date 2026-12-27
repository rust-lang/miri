use std::io::ErrorKind;

use crate::shims::os_str::PathConversion;
use crate::shims::unix::*;
use crate::*;

impl<'tcx> EvalContextExt<'tcx> for crate::MiriInterpCx<'tcx> {}
pub trait EvalContextExt<'tcx>: crate::MiriInterpCxExt<'tcx> {
    declare_shim! {
        name: __error,
        sig: extern "C" fn() -> *_,
    }
    fn __error(&mut self, []: [&OpTy<'tcx>; 0], dest: &MPlaceTy<'tcx>) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();
        let errno_place = ecx.last_error_place()?;
        ecx.write_scalar(errno_place.to_ref(ecx).to_scalar(), dest)
    }

    declare_shim! {
        name: __xuname,
        sig: extern "C" fn(i32, *libc::utsname) -> i32,
    }
    // FreeBSD uses __xuname under the hood to implement uname, see:
    // https://github.com/freebsd/freebsd-src/blob/3542d60fb8042474f66fbf2d779ed8c5a80d0f78/sys/sys/utsname.h#L64
    // https://github.com/freebsd/freebsd-src/blob/3542d60fb8042474f66fbf2d779ed8c5a80d0f78/lib/libc/gen/uname.c#L44
    fn __xuname(
        &mut self,
        [size, uname]: [&OpTy<'tcx>; 2],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();
        let result = ecx.uname(uname, Some(size))?;
        ecx.write_scalar(result, dest)
    }

    declare_shim! {
        name: sysctl,
        sig: extern "C" fn(*i32, u32, *_, *u32, *_, usize) -> i32,
    }
    /// The  `sysctl()`  function  retrieves  system information and allows processes
    /// with appropriate privileges to get/set system  information
    /// The state is described using a ``Management Information Base'' (MIB)  style
    /// name, listed in `name`, which is a `name_len`length array of integers.
    ///
    /// Currently this shim only supports the name used by `std::env::current_exe`.
    fn sysctl(
        &mut self,
        [names, name_len, old_p, old_len_p, new_p, new_p_len]: [&OpTy<'tcx>; 6],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        let names = ecx.deref_pointer(names)?;
        let name_len = ecx.read_scalar(name_len)?.to_u32()?;

        let old_p = ecx.read_pointer(old_p)?; // "old value"
        let old_len_place = ecx.deref_pointer(old_len_p)?;
        let old_len_p = old_len_place.ptr();

        let ctl_maxname = u32::try_from(ecx.eval_libc_i32("CTL_MAXNAME"))
            .expect("CTL_MAXNAME is always positive");
        let ctl_kern = ecx.eval_libc_i32("CTL_KERN");
        let kern_proc = ecx.eval_libc_i32("KERN_PROC");
        let kern_proc_path = ecx.eval_libc_i32("KERN_PROC_PATHNAME");

        // Reject if isolation is enabled.
        if let IsolatedOp::Reject(reject_with) = ecx.machine.isolated_op {
            ecx.reject_in_isolation("`sysctl`", reject_with)?;
            ecx.set_errno_and_return_neg1(ErrorKind::PermissionDenied, dest)?;
            return interp_ok(());
        }

        // Man page: If a new value is not to be set, newp should be set to NULL and
        // newlen set to 0
        // So we make sure the user never wants to update a name.
        if !ecx.ptr_is_null(ecx.read_pointer(new_p)?)?
            || ecx.read_scalar(new_p_len)?.to_target_isize(ecx)? != 0
        {
            throw_unsup_format!("`sysctl` does not support setting new values");
        }

        // Man page: If	the old value is not desired, oldp and oldlenp should be set to NULL.
        //
        // If either `old_p` or `old_len_p` are null, it depends (see below in this function):
        //    - old_p is null: `old_len_p` would be overwritten with the length of the current name
        //    - old_p_len is null: the buffer in `old_p` is considered empty and nothing is written
        //
        // Nothing to do for us here.
        if ecx.ptr_is_null(old_p)? && ecx.ptr_is_null(old_len_p)? {
            return interp_ok(());
        }

        // Man page [EINVAL]: The name array is less than two or greater than CTL_MAXNAME.
        if name_len < 2 || name_len > ctl_maxname {
            ecx.set_errno_and_return_neg1(LibcError("EINVAL"), dest)?;
            return interp_ok(());
        }

        // Now we check that the name input is `CTL_KERN.KERN_PROC.KERN_PROC_PATHNAME.-1` to
        // support `current_exe`.

        let first_name = ecx.read_scalar(&ecx.project_c_array_field(&names, 0)?)?.to_i32()?;
        let second_name = ecx.read_scalar(&ecx.project_c_array_field(&names, 1)?)?.to_i32()?;

        if first_name != ctl_kern {
            throw_unsup_format!(
                "`sysctl` only accepts `CTL_KERN` as top-level name to support `std::env::current_exe`"
            )
        }
        if second_name != kern_proc {
            throw_unsup_format!(
                "`sysctl` only accepts `KERN_PROC` as a second-level name to support `std::env::current_exe`"
            );
        }
        // Man page: `CTL_KERN.KERN_PROC` does not support name lengths less than 4, return ENOTDIR.
        // [ENOTDIR]: The name array specifies an intermediate rather than a terminal name.
        if name_len < 4 {
            ecx.set_errno_and_return_neg1(LibcError("ENOTDIR"), dest)?;
            return interp_ok(());
        };

        let third_name = ecx.read_scalar(&ecx.project_c_array_field(&names, 2)?)?.to_i32()?;
        let last_name = ecx.read_scalar(&ecx.project_c_array_field(&names, 3)?)?.to_i32()?;

        if third_name != kern_proc_path {
            throw_unsup_format!(
                "`sysctl` only accepts `KERN_PROC_PATHNAME` as a third-level name to support `std::env::current_exe`"
            );
        }
        // We only support the current process due to `std::env::current_exe`.
        if last_name != -1 {
            throw_unsup_format!("`sysctl` only supports returning the current process' path");
        }

        let old_len = u64::from(ecx.read_scalar(&old_len_place)?.to_u32()?);
        let Some(path) = ecx.machine.current_exe.clone() else {
            throw_unsup_format!("KERN_PROC_PATHNAME only works when Miri is run on a file")
        };
        // On failure, we want to still write something, so we cannot use `write_path_to_c_str`.
        let path = ecx.convert_path(path.as_os_str().into(), PathConversion::HostToTarget);
        let path_name_len = u64::try_from(path.len().strict_add(1)).unwrap();

        if ecx.ptr_is_null(old_p)? {
            // Man page: The size of the available data can be determined by calling
            // sysctl() with the NULL argument for oldp.
            ecx.write_int(path_name_len, &old_len_place)?;
            ecx.write_int(0, dest)?
        } else {
            if path_name_len <= old_len {
                // The null-terminated path fits in the supplied buffer, write it completely.
                let (path_written, _size_needed) =
                    ecx.write_os_str_to_c_str(&path, old_p, old_len)?;
                assert!(
                    path_written,
                    "Only reason path can't be written if it is too large, which we explicitly checked."
                );
                ecx.write_int(0, dest)?
            } else {
                let path_bytes = path.as_encoded_bytes();
                // Man page: If the amount of data available is greater than the size of the buffer
                // supplied, the call supplies as much data as fits in the buffer provided and
                // returns with the error code ENOMEM.
                ecx.write_bytes_ptr(
                    old_p,
                    path_bytes.iter().copied().take(usize::try_from(old_len).unwrap()),
                )?;
                ecx.set_errno_and_return_neg1(LibcError("ENOMEM"), dest)?
            }
        }

        interp_ok(())
    }
}
