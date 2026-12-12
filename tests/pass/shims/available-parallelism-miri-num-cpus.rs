//@compile-flags: -Zmiri-num-cpus=1024

use std::num::NonZero;
use std::thread::available_parallelism;

fn main() {
    // On 32-bit Android, std queries affinity with a 32-bit cpu_set_t.
    let expected =
        if cfg!(all(target_os = "android", target_pointer_width = "32")) { 32 } else { 1024 };
    assert_eq!(available_parallelism().unwrap(), NonZero::new(expected).unwrap());
}
