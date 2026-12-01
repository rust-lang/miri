//@compile-flags: -Zmiri-disable-isolation
//@ignore-target: windows
//@ignore-host: windows
//@normalize-stderr-test: "\[0x[a-fx\d.]+\]" -> "[RANGE]"

use std::ptr;
use std::thread::sleep;
use std::time::Duration;

fn main() {
    test_argv_non_null_term();
    sleep(Duration::from_millis(100));
}

/// Testing undefined behaviour of posix_spawnp, when argv is not null-terminated.
fn test_argv_non_null_term() {
    #[repr(C)]
    struct ArgvPremium {
        argv: [*mut libc::c_char; 2],    // not-null terminated argv
        premium: [*mut libc::c_char; 2], // not-intended data
    }

    let mut child_pid: libc::pid_t = 0;
    let path = c"/bin/echo";

    // argv elements
    let a0 = c"/bin/echo";
    let a1 = c"test_pid_null";

    let premium_data = ArgvPremium {
        argv: [a0.as_ptr() as *mut _, a1.as_ptr() as *mut _],
        premium: [c"SECRET-PARTY-BYTES".as_ptr() as *mut _, ptr::null_mut()],
    };
    let argv_ptr = premium_data.argv.as_ptr();

    unsafe {
        // 6 args: pid, path, file_actions, attrp, argv, envp
        let ret = libc::posix_spawnp(
            //~^ ERROR: attempting a read access
            /* pid_t */ &mut child_pid,
            /* path */ path.as_ptr(),
            /* file_actions */ ptr::null(),
            /* attrp */ ptr::null(),
            /* argv */ argv_ptr,
            /* envp */ ptr::null(),
        );
        assert_eq!(ret, 0);
    }
    assert!(child_pid > 0);
}
