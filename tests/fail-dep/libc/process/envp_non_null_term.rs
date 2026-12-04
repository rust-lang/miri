//@compile-flags: -Zmiri-disable-isolation
//@ignore-target: windows
//@ignore-host: windows
//@normalize-stderr-test: "\[0x[a-fx\d.]+\]" -> "[RANGE]"

use std::ptr;
use std::thread::sleep;
use std::time::Duration;

fn main() {
    test_envp_non_null_term();
    sleep(Duration::from_millis(100));
}

/// Testing undefined behaviour of posix_spawnp, when envp is not null-terminated.
fn test_envp_non_null_term() {
    #[repr(C)]
    struct EnvpPremium {
        envp: [*mut libc::c_char; 2],    // not-null terminated envp
        premium: [*mut libc::c_char; 2], // not-intended data
    }

    let mut child_pid: libc::pid_t = 0;
    let path = c"/bin/echo";
    let a0 = c"/bin/echo";
    let a1 = c"test_pid_null";
    let argv: [*mut libc::c_char; 3] =
        [a0.as_ptr() as *mut _, a1.as_ptr() as *mut _, ptr::null_mut()];

    // envp elements
    let ev0 = c"k1=v1";
    let ev1 = c"k2=v2";

    let premium_data = EnvpPremium {
        envp: [ev0.as_ptr() as *mut _, ev1.as_ptr() as *mut _],
        premium: [c"SECRET-PARTY-BYTES".as_ptr() as *mut _, ptr::null_mut()],
    };
    let envp_ptr = premium_data.envp.as_ptr();

    unsafe {
        // 6 args: pid, path, file_actions, attrp, argv, envp
        let ret = libc::posix_spawnp(
            //~^ ERROR: attempting a read access
            /* pid_t */ &mut child_pid,
            /* path */ path.as_ptr(),
            /* file_actions */ ptr::null(),
            /* attrp */ ptr::null(),
            /* argv */ argv.as_ptr(),
            /* envp */ envp_ptr,
        );
        assert_eq!(ret, 0);
    }
    assert!(child_pid > 0);
}
