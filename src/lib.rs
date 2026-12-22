#![doc = include_str!("../README.md")]
#![cfg_attr(docsrs, feature(doc_cfg))]

mod badge;
mod client;
mod devices;
mod error;
mod live_activities;
mod macros;
mod metrics;
mod notifications;
mod scheduled;
mod time;
pub mod transport;
mod value;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub use badge::BadgeCountResponse;
pub use client::{ActivitySmith, Builder};
pub use devices::{Device, DeviceList, DeviceListMeta, DeviceListOptions, Devices};
pub use error::{ApiError, Error};
pub use live_activities::{
    ActivityMetric, Alert, Badge, Color, ContentState, Icon, LiveActivities, LiveActivityAction,
    LiveActivityEnd, LiveActivityEndResponse, LiveActivityStart, LiveActivityStartResponse,
    LiveActivityStream, LiveActivityStreamEnd, LiveActivityStreamEndResponse,
    LiveActivityStreamResponse, LiveActivityType, LiveActivityUpdate, LiveActivityUpdateResponse,
};
pub use metrics::{
    Metric, MetricDefinition, MetricFormat, MetricValueUpdate, MetricValueUpdateResponse, Metrics,
    UnitSpacing,
};
pub use notifications::{
    InterruptionLevel, Notifications, PushNotification, PushNotificationAction,
    PushNotificationDismissResponse, PushNotificationReplaceResponse, PushNotificationReplacement,
    PushNotificationResponse,
};
pub use scheduled::{
    Scheduled, ScheduledSend, ScheduledSendAcceptedResponse, ScheduledSendCancelResponse,
    ScheduledSendDetail, ScheduledSendKind, ScheduledSendList, ScheduledSendListMeta,
    ScheduledSendListOptions, ScheduledSendStatus,
};
pub use value::{MetadataValue, Value};

/// The result of a call to ActivitySmith. The error type has a default, so importing this alias
/// doesn't get in the way of other `Result` types.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Metadata for a Push Notification or Live Activity, by key.
pub type Metadata = BTreeMap<String, MetadataValue>;

/// Who receives a request: the members and devices of these Channels, or, for a Push
/// Notification, these team members.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct Target {
    /// Channel slugs. Empty when the target names team members.
    #[serde(default)]
    pub channels: Vec<String>,
    /// Emails of team members, or `None` when the target names Channels.
    #[serde(default)]
    pub users: Option<Vec<String>>,
}

impl Target {
    /// The members and devices of these Channels.
    pub fn channels<T: Into<String>>(channels: impl IntoIterator<Item = T>) -> Self {
        Self {
            channels: channels.into_iter().map(Into::into).collect(),
            users: None,
        }
    }

    /// The devices of these team members, by the email of their ActivitySmith account. Only
    /// Push Notifications accept it; ActivitySmith refuses it on every other request.
    pub fn users<T: Into<String>>(users: impl IntoIterator<Item = T>) -> Self {
        Self {
            channels: Vec::new(),
            users: Some(users.into_iter().map(Into::into).collect()),
        }
    }

    /// Whether the target names both Channels and team members, which ActivitySmith refuses.
    pub(crate) fn names_channels_and_users(&self) -> bool {
        !self.channels.is_empty() && self.users.is_some()
    }
}

impl Serialize for Target {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;

        let mut map = serializer.serialize_map(None)?;
        // An empty list of Channels still goes out, so ActivitySmith refuses it instead of
        // sending to everyone. A team member target leaves it out.
        if self.users.is_none() || !self.channels.is_empty() {
            map.serialize_entry("channels", &self.channels)?;
        }
        if let Some(users) = &self.users {
            map.serialize_entry("users", users)?;
        }
        map.end()
    }
}

/// What a button does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ActionType {
    /// Opens a web page, an iOS Shortcut, or an installed app.
    OpenUrl,
    /// Calls an HTTPS URL from the ActivitySmith backend.
    Webhook,
}

/// The HTTP method of a webhook button. ActivitySmith uses `POST` when you don't set one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
#[non_exhaustive]
pub enum WebhookMethod {
    /// `GET`
    Get,
    /// `POST`
    Post,
}
