//@ignore-target: windows
//@run-native
#![feature(io_error_inprogress)]

use std::net::SocketAddr;
use std::os::fd::OwnedFd;

use mio::net::TcpStream;
use mio::{Events, Interest, Poll, Token};

fn main() {
    if cfg!(miri) {
        return; // we are debugging native beahvior
    }

    let mut poll = Poll::new().unwrap();

    let family = socket2::Domain::IPV4;
    let socket =
        socket2::Socket::new(family, socket2::Type::STREAM, Some(socket2::Protocol::TCP)).unwrap();
    socket.set_nonblocking(true).unwrap();

    let address = "192.0.2.1:12321".parse::<SocketAddr>().unwrap();
    let res = socket.connect(&socket2::SockAddr::from(address));
    assert_eq!(res.unwrap_err().kind(), std::io::ErrorKind::InProgress);

    let mut socket = TcpStream::from(OwnedFd::from(socket));
    let token = Token(42);
    let interest = Interest::READABLE | Interest::WRITABLE;
    poll.registry().register(&mut socket, token, interest).unwrap();

    let mut events = Events::with_capacity(4);
    poll.poll(&mut events, None).unwrap();
    let event = events.iter().next().unwrap();
    assert_eq!(event.token(), token);
    dbg!(event);
}
