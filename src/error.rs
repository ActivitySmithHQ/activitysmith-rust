use std::error::Error as StdError;
use std::sync::Arc;

use serde_json::Value as Json;

use crate::transport::{BoxError, Response};

/// Why a call to ActivitySmith failed.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The API key is empty.
    #[error("ActivitySmith needs an API key")]
    MissingApiKey,
    /// The request is invalid, so it was not sent.
    #[error("invalid ActivitySmith request: {0}")]
    InvalidRequest(String),
    /// No response arrived, for example because the connection failed or timed out. ActivitySmith
    /// may still have received the request.
    #[error("the request to ActivitySmith failed")]
    Transport(#[source] BoxError),
    /// ActivitySmith answered with an error.
    #[error(transparent)]
    Api(Box<ApiError>),
    /// ActivitySmith accepted the request, but its response could not be read.
    #[error("ActivitySmith sent a response that could not be read")]
    Decode(#[source] serde_json::Error),
}

impl Error {
    /// The API's error response, or `None` when the failure is not one.
    #[must_use]
    pub fn api(&self) -> Option<&ApiError> {
        match self {
            Self::Api(error) => Some(error),
            _ => None,
        }
    }
}

/// An error response from the ActivitySmith API.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct ApiError {
    /// The HTTP status, such as `422`.
    pub status: u16,
    /// The short error, such as `trial_expired`. Empty when the response has none.
    pub error: String,
    /// The machine-readable code, when the response has one.
    pub code: Option<String>,
    /// What went wrong and how to fix it.
    pub message: String,
    /// The whole JSON body, for fields that only some errors have, such as `upgrade_url`. `Null`
    /// when the body is not JSON.
    pub body: Json,
    source: Option<Arc<dyn StdError + Send + Sync + 'static>>,
}

impl ApiError {
    pub(crate) fn new(response: Response) -> Self {
        let body = serde_json::from_slice::<Json>(&response.body).unwrap_or(Json::Null);
        let text = |key: &str| body.get(key).and_then(Json::as_str).map(str::to_owned);
        let error = text("error").unwrap_or_default();

        Self {
            status: response.status,
            code: text("code"),
            message: text("message").unwrap_or_else(|| error.clone()),
            error,
            body,
            source: response.source,
        }
    }

    /// Whether ActivitySmith refused the request because of a rate limit or the Live Activity
    /// limit.
    #[must_use]
    pub fn is_rate_limited(&self) -> bool {
        self.status == 429
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ActivitySmith answered {}", self.status)?;
        if !self.message.is_empty() {
            write!(f, ": {}", self.message)?;
        }

        Ok(())
    }
}

impl StdError for ApiError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        self.source
            .as_ref()
            .map(|source| &**source as &(dyn StdError + 'static))
    }
}

impl From<ApiError> for Error {
    fn from(error: ApiError) -> Self {
        Self::Api(Box::new(error))
    }
}
