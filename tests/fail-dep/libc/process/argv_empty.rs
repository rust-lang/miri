//@ignore-target: windows # No posix_spawnp
//@ignore-target: android # No posix_spawnp
//@compile-flags: -Zmiri-disable-isolation

use std::ptr;
use std::thread::sleep;
use std::time::Duration;

// MIRI DOESNT SUPPORT ARGV EMPTY

fn main() {
    // No support for waiting for a process,
    // so instead sleep for 100ms to give the process time to finish.
    test_argv_empty();
    sleep(Duration::from_millis(100));
}

fn test_argv_empty() {
    let path = c"echo";
    let argv: [*mut libc::c_char; 1] = [ptr::null_mut()];

    unsafe {
        let ret = libc::posix_spawnp(
            //~^ ERROR: unsupported operation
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
