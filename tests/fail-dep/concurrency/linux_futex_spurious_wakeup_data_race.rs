//@only-target: linux android
// We are making scheduler assumptions here, see below.
// The rate must come after `-Zmiri-deterministic-concurrency`, which sets it to `0`.
//@compile-flags: -Zmiri-deterministic-concurrency -Zmiri-spurious-wakeup-rate=0.01

// A spurious wakeup is not a synchronization event: it must not acquire the futex's clock.
//
// The waiter blocks with bitset `0b01`, which nobody wakes, so it only returns on a spurious
// wakeup. The main thread writes `DATA` and then calls `FUTEX_WAKE_BITSET` with bitset `0b10`,
// which stores its clock in the futex but wakes nobody. If the spurious wakeup acquired that
// clock, the race on `DATA` would be hidden. The fixed schedule makes the waiter block before the
// wake, and the low rate makes the spurious wakeup come after it.

use std::ptr::{self, addr_of};
use std::sync::atomic::AtomicU32;
use std::thread;

static FUTEX: AtomicU32 = AtomicU32::new(0);
static mut DATA: i32 = 0;

fn main() {
    let t = thread::spawn(|| unsafe {
        // Nobody wakes this bitset, so we only return on a spurious wakeup.
        assert_eq!(
            libc::syscall(
                libc::SYS_futex,
                addr_of!(FUTEX).cast::<u32>(), // uaddr
                libc::FUTEX_WAIT_BITSET,       // op
                0,                             // val
                ptr::null::<libc::timespec>(),
                ptr::null::<u32>(), // uaddr2
                0b01,               // val3 (bitset)
            ),
            0,
        );
        // A spurious wakeup does not acquire the futex clock, so the main thread's write to `DATA`
        // does not happen-before this read, and Miri reports a data race.
        let _val = DATA; //~ ERROR: Data race detected
    });

    // Let the other thread run until it blocks on the futex.
    thread::yield_now();

    unsafe {
        DATA = 1;
        // This releases our clock into the futex, but wakes nobody, as the bitset does not match
        // the waiter. If the spurious wakeup acquired this clock, there would be no data race.
        assert_eq!(
            libc::syscall(
                libc::SYS_futex,
                addr_of!(FUTEX).cast::<u32>(), // uaddr
                libc::FUTEX_WAKE_BITSET,       // op
                1,                             // val (max wake up count)
                ptr::null::<libc::timespec>(),
                ptr::null::<u32>(), // uaddr2
                0b10,               // val3 (bitset)
            ),
            0,
        );
    }

    // Keep yielding (without synchronizing) until the other thread has done its read.
    while !t.is_finished() {
        thread::yield_now();
    }
    t.join().unwrap();
}
