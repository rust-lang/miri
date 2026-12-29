//@ignore-target: windows # No libc socket on Windows
//@compile-flags: -Zmiri-disable-isolation -Zmiri-fixed-schedule
//@run-native

#[path = "../../utils/libc.rs"]
#[macro_use]
mod libc_utils;
#[path = "../../utils/mod.rs"]
mod utils;

use std::time::Duration;
use std::{ptr, thread};

use libc_utils::*;

const TEST_BYTES: &[u8] = b"these are some test bytes!";

fn yield_now() {
    if cfg!(miri) {
        // We control the scheduler so we know this is enough.
        thread::yield_now();
    } else {
        // Without scheduler control, we hope that sleeping a bit is enough.
        thread::sleep(Duration::from_millis(20));
    }
}

fn main() {
    test_send_peek_recv();
    test_write_read();

    test_getsockname_ipv4_connect();

    test_getpeername_ipv4();
    test_getpeername_ipv6();
}

/// Test sending bytes into a transmitting UDP socket and then peeking and receiving
/// them from the receiving UDP socket.
/// We especially want to test that the peeking doesn't remove the bytes from
/// the queue.
fn test_send_peek_recv() {
    let (rx_sockfd, addr) = net::make_local_ipv4(libc::SOCK_DGRAM).unwrap();
    let tx_sockfd =
        unsafe { errno_result(libc::socket(libc::AF_INET, libc::SOCK_DGRAM, 0)).unwrap() };

    // Set the default destination address of the transmitting socket.
    net::connect_ipv4(tx_sockfd, addr).unwrap();

    // Test that a recv with a zero length isn't a nop and would block.
    // when the read buffer is empty.
    unsafe {
        // Make socket non-blocking.
        errno_check(libc::fcntl(rx_sockfd, libc::F_SETFL, libc::O_NONBLOCK));

        let err = errno_result(libc::recv(
            rx_sockfd,
            ptr::without_provenance_mut(0x16),
            /* len */ 0 as libc::size_t,
            /* flags */ 0,
        ))
        .unwrap_err();
        assert_os_err!(err, libc::EWOULDBLOCK);

        // Make socket blocking again.
        errno_check(libc::fcntl(rx_sockfd, libc::F_SETFL, 0));
    };

    // A send with a zero length isn't a nop and sends a zero-sized UDP datagram.
    unsafe {
        errno_result(libc::send(
            tx_sockfd,
            ptr::without_provenance(0x16),
            /* len */ 0 as libc::size_t,
            /* flags */ 0,
        ))
        .unwrap()
    };

    // Receive the zero-sized UPD datagram.
    let bytes_received = unsafe {
        errno_result(libc::recv(
            rx_sockfd,
            ptr::without_provenance_mut(0x16),
            /* len */ 0,
            /* flags */ 0,
        ))
        .unwrap()
    };
    assert_eq!(bytes_received, 0);

    // Spawn the transmitter thread.
    let tx_thread = thread::spawn(move || {
        // Yield back to the main thread to ensure that the receiver
        // is blocked on the sender.
        yield_now();

        // Write the bytes into the stream.
        let bytes_sent = unsafe {
            errno_result(libc::send(
                tx_sockfd,
                TEST_BYTES.as_ptr().cast(),
                TEST_BYTES.len(),
                /* flags */ 0,
            ))
            .unwrap()
        };
        assert_eq!(bytes_sent as usize, TEST_BYTES.len());
    });

    let mut buffer = [0; TEST_BYTES.len()];
    let bytes_received = unsafe {
        errno_result(libc::recv(
            rx_sockfd,
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            libc::MSG_PEEK,
        ))
        .unwrap()
    } as usize;
    assert_eq!(bytes_received as usize, TEST_BYTES.len());
    assert_eq!(&buffer, TEST_BYTES);

    // Since the bytes aren't removed from the queue by peeking, we should be
    // able to read the same bytes again into a new buffer.

    let mut buffer = [0; TEST_BYTES.len()];
    let bytes_received = unsafe {
        errno_result(libc::recv(
            rx_sockfd,
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            /* flags */ 0,
        ))
        .unwrap()
    } as usize;
    assert_eq!(bytes_received as usize, TEST_BYTES.len());
    assert_eq!(&buffer, TEST_BYTES);

    tx_thread.join().unwrap();
}

/// Test writing bytes into a transmitting UDP socket and then reading
/// them from the receiving UDP socket.
fn test_write_read() {
    let (rx_sockfd, addr) = net::make_local_ipv4(libc::SOCK_DGRAM).unwrap();
    let tx_sockfd =
        unsafe { errno_result(libc::socket(libc::AF_INET, libc::SOCK_DGRAM, 0)).unwrap() };

    // Set the default destination address of the transmitting socket.
    net::connect_ipv4(tx_sockfd, addr).unwrap();

    // A read with a zero length is a nop and doesn't block despite
    // the read buffer being empty.
    let bytes_read = unsafe {
        errno_result(libc::read(
            rx_sockfd,
            ptr::without_provenance_mut(0x16),
            /* len */ 0 as libc::size_t,
        ))
        .unwrap()
    };
    assert_eq!(bytes_read, 0);

    // A write with a zero length writes a zero-sized UDP datagram.
    let bytes_written = unsafe {
        errno_result(libc::write(
            tx_sockfd,
            ptr::without_provenance(0x16),
            /* len */ 0 as libc::size_t,
        ))
        .unwrap()
    };
    assert_eq!(bytes_written, 0);

    // A read with a zero length is a nop and doesn't actually read our zero-sized UDP datagram.
    let bytes_read = unsafe {
        errno_result(libc::read(rx_sockfd, ptr::without_provenance_mut(0x16), /* len */ 0)).unwrap()
    };
    assert_eq!(bytes_read, 0);

    // Only once we provide a non-zero length, the zero-sized UDP datagram is actually read.
    let bytes_read = unsafe {
        errno_result(libc::read(rx_sockfd, ptr::without_provenance_mut(0x16), /* len */ 5)).unwrap()
    };
    assert_eq!(bytes_read, 0);

    // Spawn the transmitter thread.
    let tx_thread = thread::spawn(move || {
        // Yield back to the main thread to ensure that the receiver
        // is blocked on the sender.
        yield_now();

        // Write the bytes into the stream.
        let bytes_written = unsafe {
            errno_result(libc::write(tx_sockfd, TEST_BYTES.as_ptr().cast(), TEST_BYTES.len()))
                .unwrap()
        };
        assert_eq!(bytes_written as usize, TEST_BYTES.len());
    });

    let mut buffer = [0; TEST_BYTES.len()];
    let bytes_read = unsafe {
        errno_result(libc::read(rx_sockfd, buffer.as_mut_ptr().cast(), buffer.len())).unwrap()
    } as usize;
    assert_eq!(bytes_read as usize, TEST_BYTES.len());
    assert_eq!(&buffer, TEST_BYTES);

    tx_thread.join().unwrap();
}

/// Test the `getsockname` syscall on a IPv4 UDP socket for which the default
/// destination address has been set using `connect` but which has not been
/// explicitly bound to a local address.
/// The socket should be implicitly bound, resulting in a non-unspecified address
/// with a non-zero port being returned.
fn test_getsockname_ipv4_connect() {
    let sockfd = unsafe { errno_result(libc::socket(libc::AF_INET, libc::SOCK_DGRAM, 0)).unwrap() };

    // Destiniation address of the UDP socket.
    // There is no deeper meaning behind choice of the address and the port.
    let addr = net::sock_addr_ipv4([127, 0, 1, 3], 7564);

    net::connect_ipv4(sockfd, addr).unwrap();

    let (_, sock_addr) =
        net::sockname_ipv4(|storage, len| unsafe { libc::getsockname(sockfd, storage, len) })
            .unwrap();

    // We want to ensure that the local address is not the unspecified address.
    // Because the bound address could be of any local interface, we cannot
    // test for localhost.
    let addr = net::sock_addr_ipv4([0, 0, 0, 0], 0);

    assert_eq!(addr.sin_family, sock_addr.sin_family);
    assert_ne!(addr.sin_addr.s_addr, sock_addr.sin_addr.s_addr);
    assert!(sock_addr.sin_port > 0);
}

/// Test `getpeername` on an IPv4 socket.
/// For a socket whose default destination has been set using `connect`,
/// this should return the address of the specified default destination.
/// Otherwise, errno should be set to ENOTCONN.
fn test_getpeername_ipv4() {
    let sockfd = unsafe { errno_result(libc::socket(libc::AF_INET, libc::SOCK_DGRAM, 0)).unwrap() };

    // When no default destination has been set using `connect`,
    // `getpeername` should fail and set errno to ENOTCONN.
    let err = net::sockname_ipv4(|storage, len| unsafe { libc::getpeername(sockfd, storage, len) })
        .unwrap_err();
    assert_eq!(err.raw_os_error(), Some(libc::ENOTCONN));

    let addr = net::sock_addr_ipv4(net::IPV4_LOCALHOST, 1234);
    // Explicitly set default destination address.
    net::connect_ipv4(sockfd, addr).unwrap();

    let (_, dest_addr) =
        net::sockname_ipv4(|storage, len| unsafe { libc::getpeername(sockfd, storage, len) })
            .unwrap();

    assert_eq!(addr.sin_family, dest_addr.sin_family);
    assert_eq!(addr.sin_port, dest_addr.sin_port);
    assert_eq!(addr.sin_addr.s_addr, dest_addr.sin_addr.s_addr);
}

/// Test `getpeername` on an IPv6 socket.
/// For a socket whose default destination has been set using `connect`,
/// this should return the address of the specified default destination.
/// Otherwise, errno should be set to ENOTCONN.
fn test_getpeername_ipv6() {
    let sockfd =
        unsafe { errno_result(libc::socket(libc::AF_INET6, libc::SOCK_DGRAM, 0)).unwrap() };

    // When no default destination has been set using `connect`,
    // `getpeername` should fail and set errno to ENOTCONN.
    let err = net::sockname_ipv6(|storage, len| unsafe { libc::getpeername(sockfd, storage, len) })
        .unwrap_err();
    assert_eq!(err.raw_os_error(), Some(libc::ENOTCONN));

    let addr = net::sock_addr_ipv6(net::IPV6_LOCALHOST, 1234);
    // Explicitly set default destination address.
    net::connect_ipv6(sockfd, addr).unwrap();

    let (_, dest_addr) =
        net::sockname_ipv6(|storage, len| unsafe { libc::getpeername(sockfd, storage, len) })
            .unwrap();

    assert_eq!(addr.sin6_family, dest_addr.sin6_family);
    assert_eq!(addr.sin6_port, dest_addr.sin6_port);
    assert_eq!(addr.sin6_flowinfo, dest_addr.sin6_flowinfo);
    assert_eq!(addr.sin6_scope_id, dest_addr.sin6_scope_id);
    assert_eq!(addr.sin6_addr.s6_addr, dest_addr.sin6_addr.s6_addr);
}
