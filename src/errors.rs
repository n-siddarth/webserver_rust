use thiserror::Error;

#[derive(Debug)]
pub enum ParseError {
    Method,
    Protocol,
    Target,
    RequestLine,
}

#[derive(Error, Debug)]
pub enum ServerError {
    #[error("Failed to parse request ({0:?})")]
    RequestParseError(ParseError),
}

impl From<ParseError> for ServerError {
    fn from(value: ParseError) -> Self {
        Self::RequestParseError(value)
    }
}
