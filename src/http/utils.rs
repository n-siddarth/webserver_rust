use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
};

use crate::{
    errors::{ParseError, ServerError},
    http::{Request, Response},
};

pub fn parse_req(stream: &TcpStream, max_size: usize) -> Result<Request, ServerError> {
    let mut reader = BufReader::new(stream.take(max_size as u64));
    let mut line = String::new();

    // Request line: <method> <target> <protocol>
    reader
        .read_line(&mut line)
        .map_err(|_| ServerError::RequestParseError(ParseError::RequestLine))?;
    let mut components = line.trim().splitn(3, ' ');
    let mut next = || {
        components
            .next()
            .ok_or(ServerError::RequestParseError(ParseError::RequestLine))
    };
    // Component order in request line
    let method = next()?.parse()?;
    let target = next()?.parse()?;
    let protocol = next()?.parse()?;

    Ok(Request {
        method,
        target,
        protocol,
    })
}

pub fn send_res(stream: &mut TcpStream, res: &Response) {
    {
        write!(stream, "{} {}", res.protocol, res.status).unwrap_or(());
        write!(stream, "\r\n").unwrap_or(());
        write!(stream, "\r\n").unwrap_or(());
        stream.write_all(&res.body).unwrap_or(());
    }
}
