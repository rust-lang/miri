//@compile-flags: -Zmiri-tree-borrows -Zmiri-permissive-provenance
use std::cell::UnsafeCell;

const ITERATIONS: u32 = (u16::MAX as u32) + 1;
fn main() {
    let mut x = UnsafeCell::new(0u8);
    let mut addr = 0;
    // We create `u16::MAX+1` exposed children of `x` which would overflow the local counts to 0.
    for _ in 0..ITERATIONS {
        addr = (x.get_mut() as *mut u8).expose_provenance();
    }
    // Writing through a wildcard reference should be valid, as there are exposed children for `x`.
    let p = std::ptr::with_exposed_provenance_mut::<u8>(addr);
    unsafe { *p = 1 };

    // We create an additional exposed reference, that can't be disabled by a foreign write.
    addr = (&x as *const UnsafeCell<u8>).expose_provenance();

    // We perform a foreign write on all our exposed references, disabling `u16::MAX + 1` of them.
    *x.get_mut() = 1;

    // The write should still go through, since our last reference didn't get disabled.
    // Note that with the current implementation this write would also go through if we didn't
    // add the additional reference even tough this would be UB.
    let p = std::ptr::with_exposed_provenance_mut::<u8>(addr);
    unsafe { *p = 1 };
}
