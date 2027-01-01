use std::{borrow::Cow, collections::HashMap, fmt::Display, str::FromStr};

use urlencoding::{decode as url_decode, encode as url_encode};

use crate::errors::ParseError;

fn decode(comp: &str) -> Result<String, ParseError> {
    url_decode(&comp.replace('+', " "))
        .map(Cow::into_owned)
        .map_err(|_| ParseError::Target)
}

pub struct Target {
    pub path: String,
    pub params: HashMap<String, Vec<String>>,
}

impl FromStr for Target {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // Query is optional
        let (path, query_str) = s.split_once('?').unwrap_or((s, ""));

        if !path.starts_with('/') {
            return Err(ParseError::Target);
        }
        let path = decode(path)?;

        let mut params: HashMap<String, Vec<String>> = HashMap::new();
        for param in query_str
            .split('&')
            .filter(|p| !p.is_empty())
            // Query params can be like '?x' (with no value)
            .map(|p| p.split_once('=').unwrap_or((p, "")))
        {
            let (key, val) = param;
            let key = decode(key)?;
            let val = decode(val)?;
            params.entry(key).or_default().push(val);
        }

        Ok(Self { path, params })
    }
}

impl Display for Target {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(
            &self
                .path
                .split('/')
                .map(url_encode)
                .intersperse("/".into())
                .collect::<String>(),
        )?;
        for (i, (key, val)) in self
            .params
            .iter()
            // Convert any array param types to repeated key-val entries
            .flat_map(|(key, vals)| vals.iter().map(move |val| (key, val)))
            .enumerate()
        {
            let sep = if i == 0 { "?" } else { "&" };
            write!(f, "{sep}{}={}", url_encode(key), url_encode(val))?;
        }
        Ok(())
    }
}
