use std::{
    io,
    net::{Ipv4Addr, SocketAddr, SocketAddrV4},
};

use webserver_rust::Server;

fn main() -> io::Result<()> {
    let server = Server::default();
    let addr = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 3000));
    server.listen(addr)?;
    println!("Starting server on {addr}");
    Ok(())
}
