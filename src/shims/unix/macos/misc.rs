use crate::*;

impl<'tcx> EvalContextExt<'tcx> for crate::MiriInterpCx<'tcx> {}
#[expect(non_snake_case)]
pub trait EvalContextExt<'tcx>: crate::MiriInterpCxExt<'tcx> {
    declare_shim! {
        name: CCRandomGenerateBytes,
        sig: extern "C" fn(*_, usize) -> i32,
    }
    fn CCRandomGenerateBytes(
        &mut self,
        [bytes, count]: [&OpTy<'tcx>; 2],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        let bytes = ecx.read_pointer(bytes)?;
        let count = ecx.read_target_usize(count)?;
        let success = ecx.eval_libc_i32("kCCSuccess");
        ecx.gen_random(bytes, count)?;
        ecx.write_int(success, dest)
    }

    declare_shim! {
        name: _NSGetEnviron,
        sig: extern "C" fn() -> *_,
    }
    fn _NSGetEnviron(&mut self, []: [&OpTy<'tcx>; 0], dest: &MPlaceTy<'tcx>) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        let environ = ecx.machine.env_vars.unix().environ();
        ecx.write_pointer(environ, dest)
    }

    declare_shim! {
        name: _NSGetArgc,
        sig: extern "C" fn() -> *_,
    }
    fn _NSGetArgc(&mut self, []: [&OpTy<'tcx>; 0], dest: &MPlaceTy<'tcx>) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        ecx.write_pointer(ecx.machine.argc.expect("machine must be initialized"), dest)
    }

    declare_shim! {
        name: _NSGetArgv,
        sig: extern "C" fn() -> *_,
    }
    fn _NSGetArgv(&mut self, []: [&OpTy<'tcx>; 0], dest: &MPlaceTy<'tcx>) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        ecx.write_pointer(ecx.machine.argv.expect("machine must be initialized"), dest)
    }

    declare_shim! {
        name: _NSGetExecutablePath,
        sig: extern "C" fn(*_, *u32) -> i32,
    }
    fn _NSGetExecutablePath(
        &mut self,
        [buf, bufsize]: [&OpTy<'tcx>; 2],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        ecx.check_no_isolation("`_NSGetExecutablePath`")?;

        let buf_ptr = ecx.read_pointer(buf)?;
        let bufsize = ecx.deref_pointer(bufsize)?;

        let Some(path) = ecx.machine.current_exe.clone() else {
            throw_unsup_format!("_NSGetExecutablePath only works when Miri is run on a file")
        };
        let (written, size_needed) =
            ecx.write_path_to_c_str(&path, buf_ptr, ecx.read_scalar(&bufsize)?.to_u32()?.into())?;

        if written {
            ecx.write_int(0, dest)
        } else {
            ecx.write_scalar(Scalar::from_u32(size_needed.try_into().unwrap()), &bufsize)?;
            ecx.write_int(-1, dest)
        }
    }

    declare_shim! {
        name: confstr,
        sig: extern "C" fn(i32, *_, usize) -> usize,
        only_in_std: true,
    }
    fn confstr(
        &mut self,
        [_key, _buf, _buflen]: [&OpTy<'tcx>; 3],
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        // We just pretend that no configuration key exists, and return EINVAL.
        ecx.set_last_error(LibcError("EINVAL"))?;
        ecx.write_int(0, dest)
    }
}
