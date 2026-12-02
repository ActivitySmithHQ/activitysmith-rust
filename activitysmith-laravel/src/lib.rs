#![doc = include_str!("../README.md")]

mod channels;
mod config;
mod provider;
mod transport;

pub use channels::{LiveActivityChannel, LiveActivityMessage, PushNotificationChannel, Recipients};
pub use config::ActivitySmithConfig;
pub use provider::ActivitySmithServiceProvider;

/// The [ActivitySmith Rust SDK](https://docs.rs/activitysmith), which has the client and every
/// request type.
pub use activitysmith;
pub use activitysmith::{ActivitySmith, ContentState, LiveActivityStream, PushNotification};

/// The application's ActivitySmith client. In a handler, inject it with `Inject<ActivitySmith>`
/// instead.
///
/// # Errors
///
/// Fails when the service provider isn't registered, or `ACTIVITYSMITH_API_KEY` isn't set.
pub async fn client() -> laravel::Result<laravel::container::Inject<ActivitySmith>> {
    laravel::container::resolve::<ActivitySmith>().await
}
