use activitysmith::{LiveActivityStream, LiveActivityStreamEnd, PushNotification};
use laravel::notification;
use serde::{Deserialize, Serialize};

/// Who receives a notification: the whole ActivitySmith account, or some of its Channels.
///
/// Return it from `route` in your `Receives` implementation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Recipients {
    /// Channel slugs, or `None` for the whole account.
    pub channels: Option<Vec<String>>,
}

impl Recipients {
    /// Everyone in the account. Channels that the message itself sets still apply.
    #[must_use]
    pub fn everyone() -> Self {
        Self { channels: None }
    }

    /// The members and devices of these Channels, instead of any that the message sets.
    pub fn channels<T: Into<String>>(channels: impl IntoIterator<Item = T>) -> Self {
        Self {
            channels: Some(channels.into_iter().map(Into::into).collect()),
        }
    }
}

/// The notification channel that sends a [`PushNotification`].
#[derive(Debug, Clone, Copy)]
pub struct PushNotificationChannel;

#[notification::channel(name = "activitysmith-push-notification")]
impl PushNotificationChannel {
    async fn send(recipients: Recipients, message: PushNotification) -> laravel::Result<()> {
        let message = match recipients.channels {
            Some(channels) => message.channels(channels),
            None => message,
        };
        crate::client().await?.notifications.send(message).await?;

        Ok(())
    }

    fn check(message: &PushNotification) -> laravel::Result<()> {
        Ok(message.validate()?)
    }
}

/// The notification channel that streams a [`LiveActivityMessage`].
#[derive(Debug, Clone, Copy)]
pub struct LiveActivityChannel;

#[notification::channel(name = "activitysmith-live-activity")]
impl LiveActivityChannel {
    async fn send(recipients: Recipients, message: LiveActivityMessage) -> laravel::Result<()> {
        let activitysmith = crate::client().await?;
        let live_activities = &activitysmith.live_activities;
        match message {
            LiveActivityMessage::Stream { key, stream } => {
                let stream = match recipients.channels {
                    Some(channels) => stream.channels(channels),
                    None => *stream,
                };
                live_activities.stream(&key, stream).await?;
            }
            LiveActivityMessage::End { key, end: None } => {
                live_activities.end_stream(&key).await?;
            }
            LiveActivityMessage::End {
                key,
                end: Some(end),
            } => {
                live_activities.end_stream_with(&key, *end).await?;
            }
        }

        Ok(())
    }
}

/// What to do with a Live Activity stream.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum LiveActivityMessage {
    /// Show the latest state. The first message with a stream key starts the Live Activity.
    Stream {
        /// The stream key.
        key: String,
        /// The latest state.
        stream: Box<LiveActivityStream>,
    },
    /// End the Live Activity for everyone who has it.
    End {
        /// The stream key.
        key: String,
        /// The final state, or `None` to keep the latest one.
        end: Option<Box<LiveActivityStreamEnd>>,
    },
}

impl LiveActivityMessage {
    /// Show the latest state of the stream with this key.
    pub fn stream(key: impl Into<String>, stream: impl Into<LiveActivityStream>) -> Self {
        Self::Stream {
            key: key.into(),
            stream: Box::new(stream.into()),
        }
    }

    /// End the stream with this key in its latest state.
    pub fn end(key: impl Into<String>) -> Self {
        Self::End {
            key: key.into(),
            end: None,
        }
    }

    /// End the stream with this key in a final state.
    pub fn end_with(key: impl Into<String>, end: impl Into<LiveActivityStreamEnd>) -> Self {
        Self::End {
            key: key.into(),
            end: Some(Box::new(end.into())),
        }
    }
}
