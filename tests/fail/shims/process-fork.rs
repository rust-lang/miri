//! If `Command` has to fork, we don't support that (with a reasonable error).

//@ignore-target: windows android # No posix_spawnp
//@ignore-target: solaris # `std::process::Command::spawn` implemented without `posix_spawnp`, might have a reason
//@compile-flags: -Zmiri-disable-isolation

//@normalize-stderr-test: "OS `.*`" -> "OS `...`"
//@error-in-other-file: fork

use std::process::Command;

/// The simplest use of `std::process::Command`.
fn main() {
    Command::new("echo")
        .arg("test_std_command_spawn")
        .env_remove("PATH") // changing PATH forces the use of `fork`
        .spawn()
        .expect("should work");
}
