//@ignore-target: windows
//@ignore-host: windows
//@compile-flags: -Zmiri-disable-isolation
//@run-native

use std::ffi::CStr;
use std::ptr;
use std::thread::sleep;
use std::time::Duration;

fn main() {
    test_pid_null();
    sleep(Duration::from_millis(100));
    test_path_null();
    sleep(Duration::from_millis(100));
    test_path_empty();
    sleep(Duration::from_millis(100));
    test_path_wrong1();
    sleep(Duration::from_millis(100));
    test_argv_empty();
    sleep(Duration::from_millis(100));
    test_argv_unconventional();
    sleep(Duration::from_millis(100));
    test_envp_null();
    sleep(Duration::from_millis(100));
    test_envp_empty();
    sleep(Duration::from_millis(100));
}

// some valid default arguments
const PATH: &CStr = c"/bin/echo";

fn test_pid_null() {
    let path = PATH;
    let a0 = PATH;
    let a1 = c"test_pid_null";
    let argv: [*mut libc::c_char; 3] =
        [a0.as_ptr() as *mut _, a1.as_ptr() as *mut _, ptr::null_mut()];

    unsafe {
        let ret = libc::posix_spawnp(
            /* pid */ ptr::null_mut(),
            /* path */ path.as_ptr(),
            /* file_actions */ ptr::null(),
            /* attrp */ ptr::null(),
            /* argv */ argv.as_ptr(),
            /* envp */ ptr::null(),
        );
        assert_eq!(ret, 0);
    }
}

fn test_path_null() {
    let a0 = PATH;
    let a1 = c"test_path_null";
    let argv: [*mut libc::c_char; 3] =
        [a0.as_ptr() as *mut _, a1.as_ptr() as *mut _, ptr::null_mut()];

    unsafe {
        let ret = libc::posix_spawnp(
            /* pid */ ptr::null_mut(),
            /* path */ ptr::null(),
            /* file_actions */ ptr::null(),
            /* attrp */ ptr::null(),
            /* argv */ argv.as_ptr(),
            /* envp */ ptr::null(),
        );
        assert_eq!(ret, 0);
    }
}

fn test_path_empty() {
    let path = c"";
    let a0 = PATH;
    let a1 = c"test_path_empty";
    let argv: [*mut libc::c_char; 3] =
        [a0.as_ptr() as *mut _, a1.as_ptr() as *mut _, ptr::null_mut()];

    unsafe {
        let ret = libc::posix_spawnp(
            /* pid */ ptr::null_mut(),
            /* path */ path.as_ptr(),
            /* file_actions */ ptr::null(),
            /* attrp */ ptr::null(),
            /* argv */ argv.as_ptr(),
            /* envp */ ptr::null(),
        );
        assert_eq!(ret, libc::ENOENT);
    }
}

/// Testing posix_spawnp with path that doesn't exist.
fn test_path_wrong1() {
    let path = c"/bin/echo432804";
    let a0 = PATH;
    let a1 = c"test_path_wrong1";
    let argv: [*mut libc::c_char; 3] =
        [a0.as_ptr() as *mut _, a1.as_ptr() as *mut _, ptr::null_mut()];

    unsafe {
        let ret = libc::posix_spawnp(
            /* pid */ ptr::null_mut(),
            /* path */ path.as_ptr(),
            /* file_actions */ ptr::null(),
            /* attrp */ ptr::null(),
            /* argv */ argv.as_ptr(),
            /* envp */ ptr::null(),
        );
        assert_eq!(ret, libc::ENOENT);
    }
}

fn test_argv_empty() {
    let argv: [*mut libc::c_char; 1] = [ptr::null_mut()];

    unsafe {
        let ret = libc::posix_spawnp(
            /* pid */ ptr::null_mut(),
            /* path */ ptr::null(),
            /* file_actions */ ptr::null(),
            /* attrp */ ptr::null(),
            /* argv */ argv.as_ptr(),
            /* envp */ ptr::null(),
        );
        assert_eq!(ret, 0);
    }
}

/// Testing posix_spawnp, where the first argument of argv is not equal to the path argument.
fn test_argv_unconventional() {
    let mut child_pid: libc::pid_t = 0;
    let path = PATH;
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

fn test_envp_null() {
    let mut child_pid: libc::pid_t = 0;
    let path = PATH;
    let a0 = PATH;
    let a1 = c"test_envp_null";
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

fn test_envp_empty() {
    let mut child_pid: libc::pid_t = 0;
    let path = PATH;
    let a0 = PATH;
    let a1 = c"test_envp_empty";
    let argv: [*mut libc::c_char; 3] =
        [a0.as_ptr() as *mut _, a1.as_ptr() as *mut _, ptr::null_mut()];
    let envp: [*mut libc::c_char; 1] = [ptr::null_mut()];

    unsafe {
        let ret = libc::posix_spawnp(
            /* pid */ &mut child_pid,
            /* path */ path.as_ptr(),
            /* file_actions */ ptr::null(),
            /* attrp */ ptr::null(),
            /* argv */ argv.as_ptr(),
            /* envp */ envp.as_ptr(),
        );
        assert_eq!(ret, 0);
    }
    assert!(child_pid > 0);
}
