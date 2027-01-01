use std::{
    io::Result,
    net::{SocketAddr, TcpListener, TcpStream},
};

use crate::{
    errors::ServerError,
    http::{HttpProtocol, Response, Status, parse_req, send_res},
};

pub struct Server {}

impl Server {
    const MAX_REQ_SIZE: usize = 8192;

    const fn new() -> Self {
        Self {}
    }
    /// # Errors
    ///
    /// Lifts any errors when binding to the TCP socket. Request-related errors are ignored
    pub fn listen(&self, addr: SocketAddr) -> Result<()> {
        let listener = TcpListener::bind(addr)?;
        for stream in listener.incoming().filter_map(Result::ok) {
            Self::handle_stream(stream);
        }
        Ok(())
    }
    // Handling of any streams must not throw
    fn handle_stream(mut stream: TcpStream) {
        let req = parse_req(&stream, Self::MAX_REQ_SIZE);
        match req {
            Ok(req) => {
                // On good request, just echo back request data in response
                send_res(
                    &mut stream,
                    &Response {
                        protocol: req.protocol,
                        status: Status::Ok,
                        body: format!(
                            "Method: {}\nPath: {}\nParams: {}\nProtocol: {}\n",
                            req.method,
                            req.target.path,
                            serde_json::to_string(&req.target.params)
                                .unwrap_or_else(|_| "Could not parse params".into()),
                            req.protocol,
                        )
                        .into_bytes(),
                    },
                );
            }
            Err(e) => match e {
                ServerError::RequestParseError(_) => send_res(
                    &mut stream,
                    &Response {
                        protocol: HttpProtocol::V1_1,
                        status: Status::BadRequest,
                        body: format!("Bad input: {e}").into(),
                    },
                ),
            },
        }
    }
}

impl Default for Server {
    fn default() -> Self {
        Self::new()
    }
}
