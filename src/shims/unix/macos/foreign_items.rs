use rustc_middle::ty::Ty;
use rustc_span::Symbol;
use rustc_target::callconv::FnAbi;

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
            // File related shims
            "close$NOCANCEL" => {
                let [fd] = &ecx
                    .check_shim_sig(shim_sig!(extern "C" fn(i32) -> i32), (link_name, abi, args))?;
                let fd = ecx.read_scalar(fd)?.to_i32()?;
                let result = ecx.close(fd)?;
                ecx.write_scalar(result, dest)?;
            }
            "stat$INODE64" => {
                let [path, buf] = &ecx.check_shim_sig(
                    shim_sig!(extern "C" fn(*_, *libc::stat) -> i32),
                    (link_name, abi, args),
                )?;
                let result = ecx.stat(path, buf)?;
                ecx.write_scalar(result, dest)?;
            }
            "lstat$INODE64" => {
                let [path, buf] = &ecx.check_shim_sig(
                    shim_sig!(extern "C" fn(*_, *libc::stat) -> i32),
                    (link_name, abi, args),
                )?;
                let result = ecx.lstat(path, buf)?;
                ecx.write_scalar(result, dest)?;
            }
            "fstatat$INODE64" => {
                let [dirfd, path, buf, flags] = &ecx.check_shim_sig(
                    shim_sig!(extern "C" fn(i32, *_, *libc::stat, i32) -> i32),
                    (link_name, abi, args),
                )?;
                let result = ecx.fstatat(dirfd, path, buf, flags)?;
                ecx.write_scalar(result, dest)?;
            }
            "opendir$INODE64" => {
                let [name] = &ecx
                    .check_shim_sig(shim_sig!(extern "C" fn(*_) -> *_), (link_name, abi, args))?;
                let result = ecx.opendir(name)?;
                ecx.write_scalar(result, dest)?;
            }
            "realpath$DARWIN_EXTSN" => {
                let [path, resolved_path] = &ecx.check_shim_sig(
                    shim_sig!(extern "C" fn(*_, *_) -> *_),
                    (link_name, abi, args),
                )?;
                let result = ecx.realpath(path, resolved_path)?;
                ecx.write_scalar(result, dest)?;
            }

            // Environment related shims
            "_NSGetEnviron" => {
                let [] =
                    &ecx.check_shim_sig(shim_sig!(extern "C" fn() -> *_), (link_name, abi, args))?;
                let environ = ecx.machine.env_vars.unix().environ();
                ecx.write_pointer(environ, dest)?;
            }

            // Random data generation
            "CCRandomGenerateBytes" => {
                let [bytes, count] = &ecx.check_shim_sig(
                    shim_sig!(extern "C" fn(*_, usize) -> i32),
                    (link_name, abi, args),
                )?;
                let bytes = ecx.read_pointer(bytes)?;
                let count = ecx.read_target_usize(count)?;
                let success = ecx.eval_libc_i32("kCCSuccess");
                ecx.gen_random(bytes, count)?;
                ecx.write_int(success, dest)?;
            }

            // Time related shims
            "mach_absolute_time" => {
                let [] =
                    &ecx.check_shim_sig(shim_sig!(extern "C" fn() -> u64), (link_name, abi, args))?;
                let result = ecx.mach_absolute_time()?;
                ecx.write_scalar(result, dest)?;
            }

            "mach_timebase_info" => {
                let [info] = &ecx.check_shim_sig(
                    shim_sig!(extern "C" fn(*libc::mach_timebase_info) -> i32),
                    (link_name, abi, args),
                )?;
                let result = ecx.mach_timebase_info(info)?;
                ecx.write_scalar(result, dest)?;
            }

            "mach_wait_until" => {
                let [deadline] = &ecx
                    .check_shim_sig(shim_sig!(extern "C" fn(u64) -> i32), (link_name, abi, args))?;
                let result = ecx.mach_wait_until(deadline)?;
                ecx.write_scalar(result, dest)?;
            }

            // Access to command-line arguments
            "_NSGetArgc" => {
                let [] =
                    &ecx.check_shim_sig(shim_sig!(extern "C" fn() -> *_), (link_name, abi, args))?;
                ecx.write_pointer(ecx.machine.argc.expect("machine must be initialized"), dest)?;
            }
            "_NSGetArgv" => {
                let [] =
                    &ecx.check_shim_sig(shim_sig!(extern "C" fn() -> *_), (link_name, abi, args))?;
                ecx.write_pointer(ecx.machine.argv.expect("machine must be initialized"), dest)?;
            }
            "_NSGetExecutablePath" => {
                let [buf, bufsize] = &ecx.check_shim_sig(
                    shim_sig!(extern "C" fn(*_, *u32) -> i32),
                    (link_name, abi, args),
                )?;
                ecx.check_no_isolation("`_NSGetExecutablePath`")?;

                let buf_ptr = ecx.read_pointer(buf)?;
                let bufsize = ecx.deref_pointer(bufsize)?;

                let Some(path) = ecx.machine.current_exe.clone() else {
                    throw_unsup_format!(
                        "_NSGetExecutablePath only works when Miri is run on a file"
                    )
                };
                let (written, size_needed) = ecx.write_path_to_c_str(
                    &path,
                    buf_ptr,
                    ecx.read_scalar(&bufsize)?.to_u32()?.into(),
                )?;

                if written {
                    ecx.write_int(0, dest)?;
                } else {
                    ecx.write_scalar(Scalar::from_u32(size_needed.try_into().unwrap()), &bufsize)?;
                    ecx.write_int(-1, dest)?;
                }
            }

            // Incomplete shims that we "stub out" just to get std to work.
            // These shims are enabled only when the caller is in the standard library.
            "confstr" if ecx.frame_in_std() => {
                // Used by `temp_dir`. Has a fallback to "/tmp".
                let [_key, _buf, _buflen] = &ecx.check_shim_sig(
                    shim_sig!(extern "C" fn(i32, *_, usize) -> usize),
                    (link_name, abi, args),
                )?;
                // We just pretend that no configuration key exists, and return EINVAL.
                ecx.set_last_error(LibcError("EINVAL"))?;
                ecx.write_int(0, dest)?;
            }

            _ => return interp_ok(EmulateItemResult::NotSupported),
        };

        interp_ok(EmulateItemResult::NeedsReturn)
    }
}
