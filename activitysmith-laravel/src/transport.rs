use std::sync::LazyLock;
use std::time::Duration;

use activitysmith::transport::{Method, Request, Response, Transport, TransportFuture};
use laravel::http::client::{self, Client, reqwest};

/// Follows no redirects, so the API key only reaches ActivitySmith, and never retries on its own,
/// so a queued notification's attempts are the only ones.
static HTTP: LazyLock<Client> = LazyLock::new(|| {
    Client::new().configure_transport(|transport| {
        transport
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
    })
});

/// Sends requests with Laravel's HTTP client, so that `client::fake()` intercepts them in tests.
pub(crate) struct LaravelTransport {
    timeout: Duration,
}

impl LaravelTransport {
    pub(crate) fn new(timeout: Duration) -> Self {
        Self { timeout }
    }
}

impl Transport for LaravelTransport {
    fn send(&self, request: Request) -> TransportFuture<'_> {
        Box::pin(async move {
            let method = match request.method {
                Method::Get => laravel::http::Method::GET,
                Method::Post => laravel::http::Method::POST,
                Method::Put => laravel::http::Method::PUT,
                Method::Delete => laravel::http::Method::DELETE,
            };
            let mut pending = HTTP
                .request(method, request.url)
                .timeout(self.timeout)
                .headers(request.headers);
            if let Some(body) = request.body {
                pending = pending.body(body, "application/json");
            }
            let response = pending.send().await?;
            let answer = Response::new(response.status().as_u16(), response.bytes().to_vec());
            if response.successful() {
                return Ok(answer);
            }

            // The queue reads the HTTP status from this source to decide whether to try again.
            Ok(answer.with_source(client::Error::Status(Box::new(response))))
        })
    }
}
