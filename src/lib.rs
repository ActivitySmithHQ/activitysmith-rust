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

/// Who receives a request: the members and devices of these Channels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Target {
    /// Channel slugs.
    pub channels: Vec<String>,
}

impl Target {
    /// The members and devices of these Channels.
    pub fn channels<T: Into<String>>(channels: impl IntoIterator<Item = T>) -> Self {
        Self {
            channels: channels.into_iter().map(Into::into).collect(),
        }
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
