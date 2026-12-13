//! Error types returned by [`crate::Client`] and [`crate::BlockingClient`].

use std::fmt;

/// Convenience result alias used throughout the `tradinglookup` crate.
pub type Result<T> = std::result::Result<T, Error>;

/// Errors that can occur when fetching or decoding TradingLookup open datasets.
#[derive(Debug)]
pub enum Error {
    /// Underlying HTTP transport failure from `reqwest`.
    Http(reqwest::Error),
    /// Non-success HTTP status code returned by the remote server.
    Status {
        /// Numeric HTTP status code (for example `404` or `503`).
        status: u16,
        /// Fully resolved request URL.
        url: String,
        /// Optional truncated response body snippet for diagnostics.
        body: String,
    },
    /// JSON decoding error while parsing a dataset response.
    Json(serde_json::Error),
    /// CSV decoding error while parsing a tabular dataset response.
    Csv(csv::Error),
    /// Invalid caller-supplied argument (such as an empty base URL).
    InvalidArgument(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Http(err) => write!(f, "HTTP request failed: {err}"),
            Error::Status { status, url, body } => {
                if body.is_empty() {
                    write!(f, "HTTP {status} from {url}")
                } else {
                    write!(f, "HTTP {status} from {url}: {body}")
                }
            }
            Error::Json(err) => write!(f, "failed to parse JSON payload: {err}"),
            Error::Csv(err) => write!(f, "failed to parse CSV payload: {err}"),
            Error::InvalidArgument(msg) => write!(f, "invalid argument: {msg}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Http(err) => Some(err),
            Error::Json(err) => Some(err),
            Error::Csv(err) => Some(err),
            Error::Status { .. } | Error::InvalidArgument(_) => None,
        }
    }
}

impl From<reqwest::Error> for Error {
    fn from(err: reqwest::Error) -> Self {
        Error::Http(err)
    }
}

impl From<serde_json::Error> for Error {
    fn from(err: serde_json::Error) -> Self {
        Error::Json(err)
    }
}

impl From<csv::Error> for Error {
    fn from(err: csv::Error) -> Self {
        Error::Csv(err)
    }
}
