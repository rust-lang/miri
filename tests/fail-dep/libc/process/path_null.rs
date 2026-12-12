//@compile-flags: -Zmiri-disable-isolation
//@ignore-target: windows
//@ignore-target: android # No posix_spawnp

use std::ptr;
use std::thread::sleep;
use std::time::Duration;

fn main() {
    test_path_null();
    sleep(Duration::from_millis(100));
}

fn test_path_null() {
    // OS behavior varies between failure and success when path is null
    let mut child_pid: libc::pid_t = -42;
    let a0 = c"echo";
    let a1 = c"test_path_null";
    let argv: [*mut libc::c_char; 3] =
        [a0.as_ptr() as *mut _, a1.as_ptr() as *mut _, ptr::null_mut()];

    unsafe {
        libc::posix_spawnp(
            //~^ ERROR: memory access failed
            /* pid */ &mut child_pid,
            /* path */ ptr::null(),
            /* file_actions */ ptr::null(),
            /* attrp */ ptr::null(),
            /* argv */ argv.as_ptr(),
            /* envp */ ptr::null(),
        );
    }
    assert!(child_pid == -42);
}
