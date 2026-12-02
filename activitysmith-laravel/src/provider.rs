use activitysmith::{ActivitySmith, Error};
use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::ActivitySmithConfig;
use crate::transport::LaravelTransport;

/// Registers the [`ActivitySmith`] client as a singleton and reads its
/// [config](ActivitySmithConfig) from the environment.
///
/// The application boots without an API key. Sending then fails with an error that names the
/// variable.
#[derive(Debug, Clone, Copy, Default)]
pub struct ActivitySmithServiceProvider;

impl ServiceProvider for ActivitySmithServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(async |app| {
            let config = app.config().section::<ActivitySmithConfig>();

            ActivitySmith::builder(config.api_key.clone().unwrap_or_default())
                .transport(LaravelTransport::new(config.timeout))
                .sdk("laravel", env!("CARGO_PKG_VERSION"))
                .build()
                .map_err(|error| match error {
                    Error::MissingApiKey => laravel::abort_with(
                        500,
                        "ActivitySmith needs an API key; set `ACTIVITYSMITH_API_KEY`",
                    ),
                    error => error.into(),
                })
        });
    }
}
