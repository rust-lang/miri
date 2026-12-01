//@only-host: windows
//@ignore-target: windows
//@compile-flags: -Zmiri-disable-isolation

use std::ptr;
use std::thread::sleep;
use std::time::Duration;

fn main() {
    // No support for waiting for a process,
    // so instead sleep for 100ms to give the process time to finish.
    test_argv_unconventional();
    sleep(Duration::from_millis(100));
}

/// Windows does not have concept of argv[0] when process spawning,
/// hence when Miri executes on Windows host,
/// warn if argv[0] not equal path.
fn test_argv_unconventional() {
    let mut child_pid: libc::pid_t = 0;
    let path = c"echo";
    let a0 = c"echo4738219047";
    let a1 = c"test_argv_unconventional";
    let argv: [*mut libc::c_char; 3] =
        [a0.as_ptr() as *mut _, a1.as_ptr() as *mut _, ptr::null_mut()];

    unsafe {
        let ret = libc::posix_spawnp(
            /* pid */ &mut child_pid,
            /* path */ path.as_ptr(),
            /* file_actions */ ptr::null(),
            /* attrp */ ptr::null(),
            /* argv */ argv.as_ptr(),
            /* envp */ ptr::null(),
        );
        assert_eq!(ret, 0);
    }
    assert!(child_pid > 0);
}
