use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::badge::BadgeCountRequest;
use crate::transport::{Method, Request, Transport};
use crate::{
    ApiError, BadgeCountResponse, Devices, Error, LiveActivities, Metrics, Notifications, Result,
    Scheduled, Target,
};

const BASE_URL: &str = "https://activitysmith.com/api";
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The ActivitySmith client.
///
/// Create one and reuse it. Clones are cheap and share their connections.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct ActivitySmith {
    /// Sends, replaces, and dismisses Push Notifications.
    pub notifications: Notifications,
    /// Starts, updates, and ends Live Activities.
    pub live_activities: LiveActivities,
    /// Creates and updates Lock Screen Widget metrics.
    pub metrics: Metrics,
    /// Lists paired iPhones and iPads.
    pub devices: Devices,
    /// Lists, reads, and cancels scheduled Push Notifications and Live Activity updates.
    pub scheduled: Scheduled,
    api: Api,
}

impl ActivitySmith {
    /// A client that uses this API key. [Create a key](https://activitysmith.com/app/keys) in
    /// the web app.
    ///
    /// # Errors
    ///
    /// Returns [`Error::MissingApiKey`] when the key is empty, and an error when the HTTP client
    /// can't be built.
    #[cfg(feature = "reqwest")]
    pub fn new(api_key: impl Into<String>) -> Result<Self> {
        Self::builder(api_key).build()
    }

    /// A builder for a client with other settings, such as a timeout.
    pub fn builder(api_key: impl Into<String>) -> Builder {
        Builder {
            api_key: api_key.into(),
            timeout: Duration::from_secs(30),
            transport: None,
            base_url: BASE_URL.to_owned(),
            sdk: ("rust", VERSION),
        }
    }

    /// Set the App Icon Badge on every device in the account. Pass `0` to clear it.
    ///
    /// # Errors
    ///
    /// Fails when the request fails or ActivitySmith refuses it.
    pub async fn badge_count(&self, badge: u32) -> Result<BadgeCountResponse> {
        self.update_badge(badge, None).await
    }

    /// Set the App Icon Badge for these Channels only. Pass `0` to clear it.
    ///
    /// # Errors
    ///
    /// Fails when the request fails or ActivitySmith refuses it.
    pub async fn badge_count_for_channels<T: Into<String>>(
        &self,
        badge: u32,
        channels: impl IntoIterator<Item = T>,
    ) -> Result<BadgeCountResponse> {
        self.update_badge(badge, Some(Target::channels(channels)))
            .await
    }

    async fn update_badge(&self, badge: u32, target: Option<Target>) -> Result<BadgeCountResponse> {
        self.api
            .send(
                Method::Post,
                "/badge",
                Some(&BadgeCountRequest { badge, target }),
            )
            .await
    }
}

/// Builds an [`ActivitySmith`] client.
#[must_use]
pub struct Builder {
    api_key: String,
    timeout: Duration,
    transport: Option<Arc<dyn Transport>>,
    base_url: String,
    sdk: (&'static str, &'static str),
}

impl Builder {
    /// How long one request may take, including its response. The default is 30 seconds. A
    /// custom [`transport`](Self::transport) sets its own.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Send requests with this transport instead of `reqwest`.
    pub fn transport(mut self, transport: impl Transport) -> Self {
        self.transport = Some(Arc::new(transport));
        self
    }

    /// For ActivitySmith's own tests.
    #[doc(hidden)]
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// For ActivitySmith's own integrations, which report their own name and version.
    #[doc(hidden)]
    pub fn sdk(mut self, name: &'static str, version: &'static str) -> Self {
        self.sdk = (name, version);
        self
    }

    /// Build the client.
    ///
    /// # Errors
    ///
    /// Returns [`Error::MissingApiKey`] when the key is empty, and an error when the HTTP client
    /// can't be built.
    pub fn build(self) -> Result<ActivitySmith> {
        let api_key = self.api_key.trim();
        if api_key.is_empty() {
            return Err(Error::MissingApiKey);
        }
        let (name, version) = self.sdk;
        let api = Api(Arc::new(Inner {
            authorization: format!("Bearer {api_key}"),
            user_agent: format!("activitysmith-{name}/{version}"),
            sdk: format!("{name}-v{version}"),
            base_url: self.base_url,
            transport: match self.transport {
                Some(transport) => transport,
                None => default_transport(self.timeout)?,
            },
        }));

        Ok(ActivitySmith {
            notifications: Notifications::new(api.clone()),
            live_activities: LiveActivities::new(api.clone()),
            metrics: Metrics::new(api.clone()),
            devices: Devices::new(api.clone()),
            scheduled: Scheduled::new(api.clone()),
            api,
        })
    }
}

impl fmt::Debug for Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Builder")
            .field("timeout", &self.timeout)
            .finish_non_exhaustive()
    }
}

#[cfg(feature = "reqwest")]
fn default_transport(timeout: Duration) -> Result<Arc<dyn Transport>> {
    let transport =
        crate::transport::http::ReqwestTransport::new(timeout).map_err(Error::Transport)?;

    Ok(Arc::new(transport))
}

#[cfg(not(feature = "reqwest"))]
fn default_transport(_timeout: Duration) -> Result<Arc<dyn Transport>> {
    Err(Error::InvalidRequest(
        "set a transport, or turn on the `reqwest` feature".to_owned(),
    ))
}

/// The connection that the resources share.
#[derive(Clone)]
pub(crate) struct Api(Arc<Inner>);

struct Inner {
    authorization: String,
    user_agent: String,
    sdk: String,
    base_url: String,
    transport: Arc<dyn Transport>,
}

impl Api {
    /// Send a request to a path, and read the JSON response.
    pub(crate) async fn send<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        body: Option<&(impl Serialize + Sync)>,
    ) -> Result<T> {
        let body = body
            .map(serde_json::to_vec)
            .transpose()
            .map_err(|error| Error::InvalidRequest(error.to_string()))?;
        let mut headers = vec![
            ("accept", "application/json".to_owned()),
            ("authorization", self.0.authorization.clone()),
            ("user-agent", self.0.user_agent.clone()),
            ("x-activitysmith-sdk", self.0.sdk.clone()),
        ];
        if body.is_some() {
            headers.push(("content-type", "application/json".to_owned()));
        }
        let response = self
            .0
            .transport
            .send(Request {
                method,
                url: format!("{}{path}", self.0.base_url),
                headers,
                body,
            })
            .await
            .map_err(Error::Transport)?;

        if !(200..300).contains(&response.status) {
            return Err(ApiError::new(response).into());
        }

        serde_json::from_slice(&response.body).map_err(Error::Decode)
    }
}

impl fmt::Debug for Api {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Leaves out the API key.
        f.debug_struct("Api")
            .field("base_url", &self.0.base_url)
            .finish_non_exhaustive()
    }
}

/// A request without a body.
pub(crate) const NO_BODY: Option<&()> = None;

/// Encodes an ID or key as one path segment. Refuses the ones that would address another path.
pub(crate) fn segment(name: &str, value: &str) -> Result<String> {
    if matches!(value, "" | "." | "..") {
        return Err(Error::InvalidRequest(format!("{name} is not valid")));
    }

    Ok(encode(value))
}

/// Percent-encodes every byte except the unreserved characters, for a path segment or a query
/// value.
pub(crate) fn encode(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                char::from(byte).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_segments_are_encoded() {
        assert_eq!(
            segment("key", "deploy.success_rate").unwrap(),
            "deploy.success_rate"
        );
        assert_eq!(segment("key", "a/b?c d").unwrap(), "a%2Fb%3Fc%20d");
        assert_eq!(segment("key", "é").unwrap(), "%C3%A9");
        for value in ["", ".", ".."] {
            assert!(matches!(
                segment("key", value),
                Err(Error::InvalidRequest(_))
            ));
        }
    }
}
