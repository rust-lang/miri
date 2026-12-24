//@ignore-target: windows android # No posix_spawnp
//@ignore-target: solaris # `std::process::Command::spawn` implemented without `posix_spawnp`, might have a reason
//@ignore-host: windows # Miri does not support `waitpid` on Windows.
//@compile-flags: -Zmiri-disable-isolation
//@run-native

use std::process::{Child, Command, ExitStatus};
use std::thread::sleep;
use std::time::Duration;
use std::{io, ptr};

// Used for macro: `errno_check_err!()`
#[path = "../../../utils/libc.rs"]
#[macro_use]
mod libc_utils;

fn main() {
    // Open a pipe, just to ensure that this does not trigger a non-CLOEXEC warning.
    let _pipe = std::io::pipe().unwrap();

    test_waitpid_still_running();
    test_waitpid_exitstatus();
    test_trywait_success();
    test_trywait_reaped();
}

/// Helper function to improve code readability.
fn spawn(program: &str, args: &[&str]) -> (libc::pid_t, Child) {
    let child = Command::new(program).args(args).spawn().unwrap();
    let pid: libc::pid_t = child.id().try_into().unwrap();
    (pid, child)
}

/// Helper function for busy waiting using `Child::try_wait()`.
fn busy_trywait(child: &mut Child) -> io::Result<ExitStatus> {
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        sleep(Duration::from_millis(10));
    }
}

/// Helper function for busy waiting using `waitpid`.
/// Returns `wstatus` and the return value of `waitpid` as tuple (i32, pid_t).
fn busy_waitpid(pid: libc::pid_t) -> (i32, libc::pid_t) {
    let mut wstatus = -1;
    loop {
        let ret = unsafe { libc::waitpid(pid, &mut wstatus, libc::WNOHANG) };
        // `waitpid` with `WNOHANG` returns 0 when exit status not ready.
        if ret != 0 {
            return (wstatus, ret);
        }
        sleep(Duration::from_millis(10));
    }
}

// The child is still running, so `waitpid` returns 0.
fn test_waitpid_still_running() {
    let (pid, _) = spawn("sleep", &["1"]);
    let ret = unsafe { libc::waitpid(pid, ptr::null_mut(), libc::WNOHANG) };
    assert_eq!(ret, 0);
    // Child not reaped yet.
    let (wstatus, ret_pid) = busy_waitpid(pid);
    assert_eq!(ret_pid, pid);
    assert!(libc::WIFEXITED(wstatus));
    assert_eq!(libc::WEXITSTATUS(wstatus), 0);
}

// Confirm that `wstatus` is set properly,
// i.e. check the `WIFEXITED` and `WEXITSTATUS` libc macros.
fn test_waitpid_exitstatus() {
    println!("test_waitpid_exitstatus");
    for code in [0, 1, 42] {
        print!("\tSpawning `exit {code}`. ");
        let (pid, _) = spawn("sh", &["-c", &format!("exit {code}")]);
        let (wstatus, ret_pid) = busy_waitpid(pid);
        assert_eq!(ret_pid, pid);
        assert!(libc::WIFEXITED(wstatus));
        assert_eq!(libc::WEXITSTATUS(wstatus), code);
        println!("Done.");
    }
}

// Busy wait for a spawned process using `child.try_wait()` and expect success.
fn test_trywait_success() {
    let (_, mut child) = spawn("echo", &["test_trywait_success"]);
    let status = busy_trywait(&mut child).unwrap();
    assert!(status.success());
    assert_eq!(status.code(), Some(0));
}

// Call `waitpid` on a reaped child.
fn test_trywait_reaped() {
    let (pid, mut child) = spawn("echo", &["test_trywait_reaped"]);
    let status = busy_trywait(&mut child).unwrap();
    assert!(status.success());
    assert_eq!(status.code(), Some(0));
    errno_check_err!(unsafe { libc::waitpid(pid, ptr::null_mut(), libc::WNOHANG) }, libc::ECHILD);
}
