pub use method::*;
pub use protocol::*;
pub use status::*;

use crate::http::models::target::Target;

mod method;
mod protocol;
mod status;
mod target;

// Simplified request struct
pub struct Request {
    pub method: Method,
    pub target: Target,
    pub protocol: HttpProtocol,
}

// Simplified response struct
pub struct Response {
    pub protocol: HttpProtocol,
    pub status: Status,
    pub body: Vec<u8>,
}
