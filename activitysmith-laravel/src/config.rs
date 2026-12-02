use std::fmt;
use std::time::Duration;

use laravel::config::Section;

/// The ActivitySmith config section. The service provider reads it from the environment.
#[derive(Clone, Section)]
#[non_exhaustive]
pub struct ActivitySmithConfig {
    /// The API key, from `ACTIVITYSMITH_API_KEY`.
    #[env("ACTIVITYSMITH_API_KEY")]
    pub api_key: Option<String>,
    /// How long one request may take, from `ACTIVITYSMITH_TIMEOUT` in seconds. The default is 30.
    #[env("ACTIVITYSMITH_TIMEOUT", seconds, default = 30)]
    pub timeout: Duration,
}

impl fmt::Debug for ActivitySmithConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ActivitySmithConfig")
            .field("api_key", &self.api_key.as_ref().map(|_| "[redacted]"))
            .field("timeout", &self.timeout)
            .finish()
    }
}
