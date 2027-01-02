//@only-target: linux android freebsd darwin windows
// Make every blocked futex waiter wake up spuriously at the next scheduling point.
//@compile-flags: -Zmiri-spurious-wakeup-rate=1.0

// Nobody ever wakes the futex in these tests, so a wait only returns due to a spurious wakeup.
// It must look like a regular wakeup, and the waiter must be removed from the futex queue.

use std::ptr;

#[cfg(any(target_os = "linux", target_os = "android"))]
fn spurious_wakeup() {
    let futex: u32 = 0;
    unsafe {
        assert_eq!(
            libc::syscall(
                libc::SYS_futex,
                ptr::addr_of!(futex),
                libc::FUTEX_WAIT,
                0,
                ptr::null::<libc::timespec>(),
            ),
            0,
        );
        // We are no longer waiting, so there is nobody left to wake.
        assert_eq!(libc::syscall(libc::SYS_futex, ptr::addr_of!(futex), libc::FUTEX_WAKE, 10), 0);
    }
}

#[cfg(target_os = "freebsd")]
fn spurious_wakeup() {
    let futex: u32 = 0;
    unsafe {
        assert_eq!(
            libc::_umtx_op(
                ptr::from_ref(&futex).cast_mut().cast(),
                libc::UMTX_OP_WAIT_UINT_PRIVATE,
                0,
                ptr::null_mut::<libc::c_void>(),
                ptr::null_mut::<libc::c_void>(),
            ),
            0,
        );
        // `UMTX_OP_WAKE` does not report how many threads it woke, but if we were still in the
        // waiter queue, Miri would try to unblock a thread that is not blocked.
        assert_eq!(
            libc::_umtx_op(
                ptr::from_ref(&futex).cast_mut().cast(),
                libc::UMTX_OP_WAKE_PRIVATE,
                i32::MAX as libc::c_ulong,
                ptr::null_mut::<libc::c_void>(),
                ptr::null_mut::<libc::c_void>(),
            ),
            0,
        );
    }
}

#[cfg(target_vendor = "apple")]
fn spurious_wakeup() {
    use std::io;

    let futex: i32 = 0;
    unsafe {
        // Returns the number of remaining waiters.
        assert_eq!(
            libc::os_sync_wait_on_address(
                ptr::from_ref(&futex).cast_mut().cast(),
                0,
                size_of::<i32>(),
                libc::OS_SYNC_WAIT_ON_ADDRESS_NONE,
            ),
            0,
        );
        // We are no longer waiting, so there is nobody left to wake.
        assert_eq!(
            libc::os_sync_wake_by_address_any(
                ptr::from_ref(&futex).cast_mut().cast(),
                size_of::<i32>(),
                libc::OS_SYNC_WAKE_BY_ADDRESS_NONE,
            ),
            -1,
        );
        assert_eq!(io::Error::last_os_error().raw_os_error().unwrap(), libc::ENOENT);
    }
}

#[cfg(windows)]
fn spurious_wakeup() {
    use windows_sys::Win32::Foundation::TRUE;
    use windows_sys::Win32::System::Threading::{INFINITE, WaitOnAddress, WakeByAddressSingle};

    let futex: u32 = 0;
    let compare: u32 = 0;
    unsafe {
        assert_eq!(
            WaitOnAddress(
                ptr::from_ref(&futex).cast(),
                ptr::from_ref(&compare).cast(),
                size_of::<u32>(),
                INFINITE,
            ),
            TRUE,
        );
        // `WakeByAddressSingle` does not report how many threads it woke, but if we were still in
        // the waiter queue, Miri would try to unblock a thread that is not blocked.
        WakeByAddressSingle(ptr::from_ref(&futex).cast());
    }
}

fn main() {
    spurious_wakeup();
}
