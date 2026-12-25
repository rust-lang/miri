use rustc_middle::ty::Ty;
use rustc_span::Symbol;
use rustc_target::callconv::FnAbi;

use self::shims::unix::linux::mem::EvalContextExt as _;
use self::shims::unix::linux_like::syscall::syscall;
use crate::machine::{SIGRTMAX, SIGRTMIN};
use crate::shims::unix::foreign_items::EvalContextExt as _;
use crate::shims::unix::*;
use crate::*;

impl<'tcx> EvalContextExt<'tcx> for crate::MiriInterpCx<'tcx> {}
pub trait EvalContextExt<'tcx>: crate::MiriInterpCxExt<'tcx> {
    fn emulate_foreign_item_inner(
        &mut self,
        link_name: Symbol,
        abi: &FnAbi<'tcx, Ty<'tcx>>,
        args: &[OpTy<'tcx>],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx, EmulateItemResult> {
        let ecx = self.eval_context_mut();

        // See `fn emulate_foreign_item_inner` in `shims/foreign_items.rs` for the general pattern.

        match link_name.as_str() {
            // Dynamically invoked syscalls
            "syscall" => {
                syscall(ecx, link_name, abi, args, dest)?;
            }

            // Miscellaneous
            "mmap64" => {
                let [addr, length, prot, flags, fd, offset] = &ecx.check_shim_sig(
                    shim_sig!(extern "C" fn(*_, usize, i32, i32, i32, libc::off64_t) -> *_),
                    (link_name, abi, args),
                )?;
                let offset = ecx.read_scalar(offset)?.to_i64()?;
                let ptr = ecx.mmap(addr, length, prot, flags, fd, offset)?;
                ecx.write_scalar(ptr, dest)?;
            }
            "mremap" => {
                let ([old_address, old_size, new_size, flags], _) = ecx.check_shim_sig_variadic(
                    shim_sig!(extern "C" fn(*_, usize, usize, i32, ...) -> *_),
                    (link_name, abi, args),
                )?;
                let ptr = ecx.mremap(&old_address, &old_size, &new_size, &flags)?;
                ecx.write_scalar(ptr, dest)?;
            }
            "__xpg_strerror_r" => {
                let [errnum, buf, buflen] = &ecx.check_shim_sig(
                    shim_sig!(extern "C" fn(i32, *_, usize) -> i32),
                    (link_name, abi, args),
                )?;
                let result = ecx.strerror_r(errnum, buf, buflen)?;
                ecx.write_scalar(result, dest)?;
            }
            "__errno_location" => {
                let [] =
                    &ecx.check_shim_sig(shim_sig!(extern "C" fn() -> *_), (link_name, abi, args))?;
                let errno_place = ecx.last_error_place()?;
                ecx.write_scalar(errno_place.to_ref(ecx).to_scalar(), dest)?;
            }
            "__libc_current_sigrtmin" => {
                let [] =
                    &ecx.check_shim_sig(shim_sig!(extern "C" fn() -> i32), (link_name, abi, args))?;

                ecx.write_int(SIGRTMIN, dest)?;
            }
            "__libc_current_sigrtmax" => {
                let [] =
                    &ecx.check_shim_sig(shim_sig!(extern "C" fn() -> i32), (link_name, abi, args))?;

                ecx.write_int(SIGRTMAX, dest)?;
            }

            // Incomplete shims that we "stub out" just to get std to work.
            // These shims are enabled only when the caller is in the standard library.
            "gnu_get_libc_version"
                if ecx.frame_in_std()
                    && ecx.tcx.sess.target.env == rustc_target::spec::Env::Gnu =>
            {
                let [] =
                    &ecx.check_shim_sig(shim_sig!(extern "C" fn() -> *_), (link_name, abi, args))?;
                // We have to be at least version 2.26 so that std does not call `res_init`.
                // This returns a C string, so we have to add a null terminator.
                let version = "2.26\0";
                let version = ecx.allocate_str_dedup(version)?;
                ecx.write_pointer(version.ptr(), dest)?;
            }
            "sendfile64" if ecx.frame_in_std() => {
                let [_out_fd, _in_fd, _offset, _count] = &ecx.check_shim_sig(
                    shim_sig!(extern "C" fn(i32, i32, *libc::off64_t, usize) -> isize),
                    (link_name, abi, args),
                )?;
                // Force std to use a fallback path.
                ecx.set_errno_and_return_neg1(LibcError("ENOSYS"), dest)?;
            }
            "splice" if ecx.frame_in_std() => {
                let [_src_fd, _src_offset, _dst_fd, _dst_offset, _len, _flags] = &ecx.check_shim_sig(
                    shim_sig!(extern "C" fn(i32, *libc::off_t, i32, *libc::off_t, usize, u32) -> isize),
                    (link_name, abi, args),
                )?;
                // Force std to use a fallback path.
                ecx.set_errno_and_return_neg1(LibcError("ENOSYS"), dest)?;
            }

            _ => return interp_ok(EmulateItemResult::NotSupported),
        };

        interp_ok(EmulateItemResult::NeedsReturn)
    }
}
