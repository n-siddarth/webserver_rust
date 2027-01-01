use std::{fmt::Display, str::FromStr};

use crate::errors::ParseError;

#[derive(Clone, Copy)]
pub enum HttpProtocol {
    V1_1,
}

impl FromStr for HttpProtocol {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "HTTP/1.1" => Self::V1_1,
            _ => return Err(ParseError::Protocol),
        })
    }
}

impl Display for HttpProtocol {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::V1_1 => "HTTP/1.1",
        })
    }
}
