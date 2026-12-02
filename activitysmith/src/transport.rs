//! How requests reach the ActivitySmith API.

use std::error::Error as StdError;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

/// The error a [`Transport`] returns or attaches to a [`Response`].
pub type BoxError = Box<dyn StdError + Send + Sync + 'static>;

/// The future a [`Transport`] returns.
pub type TransportFuture<'a> =
    Pin<Box<dyn Future<Output = Result<Response, BoxError>> + Send + 'a>>;

/// Sends API requests.
///
/// The default transport uses `reqwest`. Implement this trait to send requests with another HTTP
/// client, and pass it to [`Builder::transport`](crate::Builder::transport).
///
/// A transport must not follow redirects, because requests carry the API key.
pub trait Transport: Send + Sync + 'static {
    /// Send one request. Return `Ok` for every HTTP response, whatever its status, and `Err` only
    /// when no response arrived.
    fn send(&self, request: Request) -> TransportFuture<'_>;
}

/// The HTTP method of a [`Request`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    /// `GET`
    Get,
    /// `POST`
    Post,
    /// `PUT`
    Put,
    /// `DELETE`
    Delete,
}

impl Method {
    /// The method's name, such as `POST`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Delete => "DELETE",
        }
    }
}

/// A request for a [`Transport`] to send.
#[derive(Clone)]
#[non_exhaustive]
pub struct Request {
    /// The HTTP method.
    pub method: Method,
    /// The full URL, with its query string.
    pub url: String,
    /// Every header to send, including `authorization`. Names are lowercase.
    pub headers: Vec<(&'static str, String)>,
    /// The JSON body, or `None` for a request without a body.
    pub body: Option<Vec<u8>>,
}

impl fmt::Debug for Request {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Headers hold the API key, and the body can hold customer data.
        f.debug_struct("Request")
            .field("method", &self.method)
            .field("url", &self.url)
            .finish_non_exhaustive()
    }
}

/// The API's response to a [`Request`].
#[derive(Debug, Clone)]
pub struct Response {
    pub(crate) status: u16,
    pub(crate) body: Vec<u8>,
    pub(crate) source: Option<Arc<dyn StdError + Send + Sync + 'static>>,
}

impl Response {
    /// A response with this HTTP status and body.
    #[must_use]
    pub fn new(status: u16, body: impl Into<Vec<u8>>) -> Self {
        Self {
            status,
            body: body.into(),
            source: None,
        }
    }

    /// Attach the HTTP client's own error. It becomes the
    /// [`source`](std::error::Error::source) of the [`ApiError`](crate::ApiError) when the status
    /// is not `2xx`.
    #[must_use]
    pub fn with_source(mut self, source: impl StdError + Send + Sync + 'static) -> Self {
        self.source = Some(Arc::new(source));
        self
    }
}

#[cfg(feature = "reqwest")]
pub(crate) mod http {
    use std::time::Duration;

    use super::{BoxError, Method, Request, Response, Transport, TransportFuture};

    /// Sends requests with `reqwest`.
    pub(crate) struct ReqwestTransport(reqwest::Client);

    impl ReqwestTransport {
        pub(crate) fn new(timeout: Duration) -> Result<Self, BoxError> {
            let client = reqwest::Client::builder()
                .timeout(timeout)
                .redirect(reqwest::redirect::Policy::none())
                .build()?;

            Ok(Self(client))
        }
    }

    impl Transport for ReqwestTransport {
        fn send(&self, request: Request) -> TransportFuture<'_> {
            Box::pin(async move {
                let method = match request.method {
                    Method::Get => reqwest::Method::GET,
                    Method::Post => reqwest::Method::POST,
                    Method::Put => reqwest::Method::PUT,
                    Method::Delete => reqwest::Method::DELETE,
                };
                let mut pending = self.0.request(method, request.url);
                for (name, value) in request.headers {
                    pending = pending.header(name, value);
                }
                if let Some(body) = request.body {
                    pending = pending.body(body);
                }
                let response = pending.send().await?;
                let status = response.status().as_u16();

                Ok(Response::new(status, response.bytes().await?))
            })
        }
    }
}
