pub mod foreign_items;

mod env;
mod epoll;
mod eventfd;
mod fd;
mod fs;
mod mem;
mod poll;
mod process;
mod socket;
mod socket_address;
mod sync;
mod tcp_socket;
mod thread;
mod udp_socket;
mod virtual_socket;

mod freebsd;
mod linux;
mod linux_like;
mod macos;
mod solarish;

use rustc_middle::ty::TyCtxt;
use rustc_target::spec::Os;

// All the Unix-specific extension traits, and some types needed elsewhere
pub use self::env::{EvalContextExt as _, UnixEnvVars};
pub use self::epoll::EvalContextExt as _;
pub use self::eventfd::EvalContextExt as _;
pub use self::fd::{EvalContextExt as _, UnixFileDescription};
pub use self::foreign_items::EvalContextExt as _;
pub use self::fs::{DirTable, EvalContextExt as _};
pub use self::mem::EvalContextExt as _;
pub use self::poll::EvalContextExt as _;
pub use self::process::EvalContextExt as _;
pub use self::socket::EvalContextExt as _;
pub use self::socket_address::EvalContextExt as _;
pub use self::sync::EvalContextExt as _;
pub use self::thread::{EvalContextExt as _, ThreadNameResult};
pub use self::virtual_socket::EvalContextExt as _;
use crate::shims::ShimTable;
use crate::*;

// Make up some constants.
const UID: u32 = 1000;
const HOSTNAME: &[u8] = b"Miri";

pub fn register_shims<'tcx>(tcx: TyCtxt<'tcx>, shims: &mut ShimTable<'tcx>) {
    // foreign_items.rs
    MiriInterpCx::register_sysconf(tcx, shims);
    MiriInterpCx::register___sysconf_xpg7(tcx, shims);
    MiriInterpCx::register_strerror_r(tcx, shims);
    MiriInterpCx::register___xpg_strerror_r(tcx, shims);
    MiriInterpCx::register_signal(tcx, shims);
    MiriInterpCx::register_getentropy(tcx, shims);
    MiriInterpCx::register_getrandom(tcx, shims);
    MiriInterpCx::register___errno(tcx, shims);
    MiriInterpCx::register____errno(tcx, shims);
    MiriInterpCx::register___errno_location(tcx, shims);
    MiriInterpCx::register___error(tcx, shims);
    // socket.rs
    MiriInterpCx::register_socket(tcx, shims);
    MiriInterpCx::register___xnet_socket(tcx, shims);
    MiriInterpCx::register___xnet7_socket(tcx, shims);
    MiriInterpCx::register_bind(tcx, shims);
    MiriInterpCx::register___xnet_bind(tcx, shims);
    MiriInterpCx::register_listen(tcx, shims);
    MiriInterpCx::register_accept(tcx, shims);
    MiriInterpCx::register_accept4(tcx, shims);
    MiriInterpCx::register_connect(tcx, shims);
    MiriInterpCx::register___xnet_connect(tcx, shims);
    MiriInterpCx::register_send(tcx, shims);
    MiriInterpCx::register_sendto(tcx, shims);
    MiriInterpCx::register___xnet_sendto(tcx, shims);
    MiriInterpCx::register_sendmsg(tcx, shims);
    MiriInterpCx::register___xnet_sendmsg(tcx, shims);
    MiriInterpCx::register_recv(tcx, shims);
    MiriInterpCx::register_recvfrom(tcx, shims);
    MiriInterpCx::register_setsockopt(tcx, shims);
    MiriInterpCx::register_getsockopt(tcx, shims);
    MiriInterpCx::register___xnet_getsockopt(tcx, shims);
    MiriInterpCx::register_getsockname(tcx, shims);
    MiriInterpCx::register_getpeername(tcx, shims);
    MiriInterpCx::register_shutdown(tcx, shims);
    // virtual_socket.rs
    MiriInterpCx::register_socketpair(tcx, shims);
    MiriInterpCx::register___xnet_socketpair(tcx, shims);
    MiriInterpCx::register_pipe(tcx, shims);
    MiriInterpCx::register_pipe2(tcx, shims);
    // socket_address.rs
    MiriInterpCx::register_getaddrinfo(tcx, shims);
    MiriInterpCx::register___xnet_getaddrinfo(tcx, shims);
    MiriInterpCx::register_freeaddrinfo(tcx, shims);
    // poll.rs
    MiriInterpCx::register_poll(tcx, shims);
    // eventfd.rs
    MiriInterpCx::register_eventfd(tcx, shims);
    // fs.rs
    MiriInterpCx::register_open(tcx, shims);
    MiriInterpCx::register_open64(tcx, shims);
    MiriInterpCx::register_openat(tcx, shims);
    MiriInterpCx::register_openat64(tcx, shims);
    MiriInterpCx::register_fstat(tcx, shims);
    MiriInterpCx::register_fstat64(tcx, shims);
    MiriInterpCx::register_fstat_inode64(tcx, shims);
    MiriInterpCx::register_fstatat(tcx, shims);
    MiriInterpCx::register_fstatat_inode64(tcx, shims);
    MiriInterpCx::register_stat(tcx, shims);
    MiriInterpCx::register_stat_inode64(tcx, shims);
    MiriInterpCx::register_lstat(tcx, shims);
    MiriInterpCx::register_lstat_inode64(tcx, shims);
    MiriInterpCx::register_rename(tcx, shims);
    MiriInterpCx::register_renameat(tcx, shims);
    MiriInterpCx::register_renameat2(tcx, shims);
    MiriInterpCx::register_futimens(tcx, shims);
    MiriInterpCx::register___futimens64(tcx, shims);
    MiriInterpCx::register_utimensat(tcx, shims);
    MiriInterpCx::register_lseek(tcx, shims);
    MiriInterpCx::register_lseek64(tcx, shims);
    MiriInterpCx::register_ftruncate(tcx, shims);
    MiriInterpCx::register_ftruncate64(tcx, shims);
    MiriInterpCx::register_posix_fallocate(tcx, shims);
    MiriInterpCx::register_posix_fallocate64(tcx, shims);
    MiriInterpCx::register_opendir(tcx, shims);
    MiriInterpCx::register_opendir_inode64(tcx, shims);
    MiriInterpCx::register_readdir(tcx, shims);
    MiriInterpCx::register_readdir64(tcx, shims);
    MiriInterpCx::register_readdir_inode64(tcx, shims);
    MiriInterpCx::register_realpath(tcx, shims);
    MiriInterpCx::register_realpath_darwin_extsn(tcx, shims);
    // fd.rs
    MiriInterpCx::register_close(tcx, shims);
    MiriInterpCx::register_close_nocancel(tcx, shims);
    MiriInterpCx::register_fcntl(tcx, shims);
    MiriInterpCx::register_read(tcx, shims);
    MiriInterpCx::register_pread(tcx, shims);
    MiriInterpCx::register_pread64(tcx, shims);
    MiriInterpCx::register_readv(tcx, shims);
    MiriInterpCx::register_preadv(tcx, shims);
    MiriInterpCx::register_write(tcx, shims);
    MiriInterpCx::register_pwrite(tcx, shims);
    MiriInterpCx::register_pwrite64(tcx, shims);
    MiriInterpCx::register_writev(tcx, shims);
    MiriInterpCx::register_pwritev(tcx, shims);
    // epoll.rs
    MiriInterpCx::register_epoll_create1(tcx, shims);
    MiriInterpCx::register_epoll_ctl(tcx, shims);
    MiriInterpCx::register_epoll_wait(tcx, shims);
    // env.rs
    MiriInterpCx::register_unsetenv(tcx, shims);
    MiriInterpCx::register___unsetenv13(tcx, shims);
    // mem.rs
    MiriInterpCx::register_mmap(tcx, shims);
    MiriInterpCx::register_mmap64(tcx, shims);
    // sync.rs
    MiriInterpCx::register_pthread_cond_timedwait(tcx, shims);
    MiriInterpCx::register_pthread_cond_timedwait_relative_np(tcx, shims);

    if matches!(tcx.sess.target.os, Os::Linux | Os::Android) {
        linux_like::register_shims(tcx, shims);
    }

    match tcx.sess.target.os {
        Os::FreeBsd => freebsd::register_shims(tcx, shims),
        Os::Linux => linux::register_shims(tcx, shims),
        Os::MacOs => macos::register_shims(tcx, shims),
        Os::Solaris | Os::Illumos => solarish::register_shims(tcx, shims),
        _ => {}
    }
}
