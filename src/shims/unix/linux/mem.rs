//! This follows the pattern in src/shims/unix/mem.rs: We only support uses of mremap that would
//! correspond to valid uses of realloc.

use rustc_abi::Size;

use crate::shims::sig::Varargs;
use crate::*;

impl<'tcx> EvalContextExt<'tcx> for crate::MiriInterpCx<'tcx> {}
pub trait EvalContextExt<'tcx>: crate::MiriInterpCxExt<'tcx> {
    declare_shim! {
        name: mremap,
        sig: extern "C" fn(*_, usize, usize, i32, ...) -> *_,
    }
    fn mremap(
        &mut self,
        [old_address, old_size, new_size, flags]: [&OpTy<'tcx>; 4],
        _varargs: Varargs<'tcx, '_>,
        dest: &MPlaceTy<'tcx>,
    ) -> InterpResult<'tcx> {
        let ecx = self.eval_context_mut();

        let old_address = ecx.read_pointer(old_address)?;
        let old_size = ecx.read_target_usize(old_size)?;
        let new_size = ecx.read_target_usize(new_size)?;
        let flags = ecx.read_scalar(flags)?.to_i32()?;

        // old_address must be a multiple of the page size
        if !old_address.addr().bytes().is_multiple_of(ecx.machine.page_size) || new_size == 0 {
            ecx.set_last_error(LibcError("EINVAL"))?;
            return ecx.write_scalar(ecx.eval_libc("MAP_FAILED"), dest);
        }

        if flags & ecx.eval_libc_i32("MREMAP_FIXED") != 0 {
            throw_unsup_format!("Miri does not support mremap wth MREMAP_FIXED");
        }

        if flags & ecx.eval_libc_i32("MREMAP_DONTUNMAP") != 0 {
            throw_unsup_format!("Miri does not support mremap wth MREMAP_DONTUNMAP");
        }

        if flags & ecx.eval_libc_i32("MREMAP_MAYMOVE") == 0 {
            // We only support MREMAP_MAYMOVE, so not passing the flag is just a failure
            ecx.set_last_error(LibcError("EFAULT"))?;
            return ecx.write_scalar(ecx.eval_libc("MAP_FAILED"), dest);
        }

        let align = ecx.machine.page_align();
        let ptr = ecx.reallocate_ptr(
            old_address,
            Some((Size::from_bytes(old_size), align)),
            Size::from_bytes(new_size),
            align,
            MiriMemoryKind::Mmap.into(),
            AllocInit::Zero,
        )?;

        ecx.write_scalar(Scalar::from_pointer(ptr, ecx), dest)
    }
}
