use crate::shims::unix::*;
use crate::*;

impl<'tcx> EvalContextExt<'tcx> for crate::MiriInterpCx<'tcx> {}
pub trait EvalContextExt<'tcx>: crate::MiriInterpCxExt<'tcx> {
    declare_shim! {
        name: __error,
        sig: extern "C" fn() -> *_,
        call: |ecx, _args, dest| {
            let errno_place = ecx.last_error_place()?;
            ecx.write_scalar(errno_place.to_ref(ecx).to_scalar(), dest)
        }
    }

    // FreeBSD uses __xuname under the hood to implement uname, see:
    // https://github.com/freebsd/freebsd-src/blob/3542d60fb8042474f66fbf2d779ed8c5a80d0f78/sys/sys/utsname.h#L64
    // https://github.com/freebsd/freebsd-src/blob/3542d60fb8042474f66fbf2d779ed8c5a80d0f78/lib/libc/gen/uname.c#L44
    declare_shim! {
        name: __xuname,
        sig: extern "C" fn(i32, *libc::utsname) -> i32,
        call: |ecx, [size, uname], dest| {
            let result = ecx.uname(uname, Some(size))?;
            ecx.write_scalar(result, dest)
        }
    }

    declare_shim! {
        name: pthread_attr_get_np,
        sig: extern "C" fn(libc::pthread_t, *libc::pthread_attr_t) -> i32,
        only_in_std: true,
        // The caller will `pthread_attr_destroy` this, so it needs to be initialized.
        call: |ecx, [_thread, attr], dest| ecx.pthread_attr_init(attr, dest)
    }
}
