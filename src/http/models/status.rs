use std::fmt::Display;

#[derive(Clone, Copy)]
pub enum Status {
    Ok,
    BadRequest,
}

impl Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Ok => "200 OK",
            Self::BadRequest => "400 Bad Request",
        })
    }
}
