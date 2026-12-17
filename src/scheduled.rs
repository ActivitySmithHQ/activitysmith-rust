use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as Json};

use crate::client::{Api, NO_BODY, encode, segment};
use crate::transport::Method;
use crate::{Error, Result};

/// Lists, reads, and cancels the Push Notifications and Live Activity updates you scheduled. Reach
/// it through [`ActivitySmith::scheduled`](crate::ActivitySmith::scheduled).
///
/// Schedule them with [`Notifications::schedule`](crate::Notifications::schedule),
/// [`LiveActivities::schedule_stream`](crate::LiveActivities::schedule_stream), and
/// [`LiveActivities::schedule_end_stream`](crate::LiveActivities::schedule_end_stream).
#[derive(Debug, Clone)]
pub struct Scheduled {
    api: Api,
}

impl Scheduled {
    pub(crate) fn new(api: Api) -> Self {
        Self { api }
    }

    /// List scheduled sends with their send time, status, and result. ActivitySmith keeps finished
    /// ones for 30 days.
    ///
    /// Filter by [`ScheduledSendStatus::Scheduled`] to see what is still waiting. With that
    /// filter, or [`ScheduledSendStatus::Sending`], the list starts with the soonest send.
    /// Otherwise it starts with the latest.
    ///
    /// # Errors
    ///
    /// Fails when the request fails or ActivitySmith refuses it.
    pub async fn list(&self, options: ScheduledSendListOptions) -> Result<ScheduledSendList> {
        let mut query = Vec::new();
        if let Some(status) = options.status {
            query.push(format!("status={}", status.as_str()));
        }
        if let Some(kind) = options.kind {
            query.push(format!("kind={}", kind.as_str()));
        }
        if let Some(stream_key) = &options.stream_key {
            query.push(format!("stream_key={}", encode(stream_key)));
        }
        if let Some(limit) = options.limit {
            query.push(format!("limit={limit}"));
        }
        if let Some(offset) = options.offset {
            query.push(format!("offset={offset}"));
        }
        let path = if query.is_empty() {
            "/scheduled".to_owned()
        } else {
            format!("/scheduled?{}", query.join("&"))
        };

        self.api.send(Method::Get, &path, NO_BODY).await
    }

    /// Read one scheduled send, with its status and, after it goes out, its result.
    ///
    /// # Errors
    ///
    /// Fails when the request fails or ActivitySmith refuses it, such as with `404` for an
    /// unknown ID.
    pub async fn get(&self, schedule_id: &str) -> Result<ScheduledSendDetail> {
        let id = segment("the schedule ID", schedule_id)?;

        self.api
            .send(Method::Get, &format!("/scheduled/{id}"), NO_BODY)
            .await
    }

    /// Cancel a scheduled send before it goes out. Cancelling one that is already cancelled
    /// returns the same response.
    ///
    /// # Errors
    ///
    /// Fails when the request fails or ActivitySmith refuses it: `404` for an unknown ID, and
    /// `409` when it was already sent, failed, or is being sent now.
    pub async fn cancel(&self, schedule_id: &str) -> Result<ScheduledSendCancelResponse> {
        let id = segment("the schedule ID", schedule_id)?;

        self.api
            .send(Method::Delete, &format!("/scheduled/{id}"), NO_BODY)
            .await
    }
}

/// Whether a request has a send time. Refuses a request with both `send_at` and
/// `send_in_seconds`.
pub(crate) fn is_scheduled(send_at: Option<&String>, send_in_seconds: Option<u32>) -> Result<bool> {
    match (send_at, send_in_seconds) {
        (Some(_), Some(_)) => Err(Error::InvalidRequest(
            "send either send_at or send_in_seconds, not both".to_owned(),
        )),
        (None, None) => Ok(false),
        _ => Ok(true),
    }
}

/// Refuses a request with a send time, so a method that sends now never sends it early. The
/// last argument names the method that sends now and the one that schedules.
pub(crate) fn send_now(
    send_at: Option<&String>,
    send_in_seconds: Option<u32>,
    (send, schedule): (&str, &str),
) -> Result<()> {
    if is_scheduled(send_at, send_in_seconds)? {
        return Err(Error::InvalidRequest(format!(
            "send_at and send_in_seconds schedule the request, so call `{schedule}` instead of \
             `{send}`"
        )));
    }

    Ok(())
}

/// Refuses a request without a send time. The last argument names the method that sends now and
/// the one that schedules.
pub(crate) fn send_later(
    send_at: Option<&String>,
    send_in_seconds: Option<u32>,
    (send, schedule): (&str, &str),
) -> Result<()> {
    if !is_scheduled(send_at, send_in_seconds)? {
        return Err(Error::InvalidRequest(format!(
            "set send_at or send_in_seconds to call `{schedule}`, or call `{send}` to send it now"
        )));
    }

    Ok(())
}

/// The state of a scheduled send.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ScheduledSendStatus {
    /// Waiting for its send time.
    Scheduled,
    /// Being sent now.
    Sending,
    /// Went through.
    Sent,
    /// Did not go through.
    Failed,
    /// Stopped before it went out.
    Cancelled,
}

impl ScheduledSendStatus {
    /// The status as the API writes it, such as `scheduled`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Scheduled => "scheduled",
            Self::Sending => "sending",
            Self::Sent => "sent",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }
}

/// What a scheduled send does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ScheduledSendKind {
    /// Sends a Push Notification.
    PushNotification,
    /// Starts or updates the Live Activity of a stream.
    LiveActivityStreamSet,
    /// Ends the Live Activity of a stream.
    LiveActivityStreamEnd,
}

impl ScheduledSendKind {
    /// The kind as the API writes it, such as `push_notification`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PushNotification => "push_notification",
            Self::LiveActivityStreamSet => "live_activity_stream_set",
            Self::LiveActivityStreamEnd => "live_activity_stream_end",
        }
    }
}

/// Which scheduled sends to list. The default lists up to 50 of every status and kind.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ScheduledSendListOptions {
    /// Only scheduled sends with this status.
    pub status: Option<ScheduledSendStatus>,
    /// Only scheduled sends of this kind.
    pub kind: Option<ScheduledSendKind>,
    /// Only updates and ends for this Live Activity stream.
    pub stream_key: Option<String>,
    /// The most scheduled sends to return, from 1 to 100.
    pub limit: Option<u32>,
    /// Scheduled sends to skip, for paging.
    pub offset: Option<u32>,
}

impl ScheduledSendListOptions {
    /// Up to 50 scheduled sends of every status and kind.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Return only scheduled sends with this status.
    #[must_use]
    pub fn status(mut self, status: ScheduledSendStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Return only scheduled sends of this kind.
    #[must_use]
    pub fn kind(mut self, kind: ScheduledSendKind) -> Self {
        self.kind = Some(kind);
        self
    }

    /// Return only updates and ends for this Live Activity stream.
    #[must_use]
    pub fn stream_key(mut self, stream_key: impl Into<String>) -> Self {
        self.stream_key = Some(stream_key.into());
        self
    }

    /// Return at most this many scheduled sends, from 1 to 100.
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Skip this many scheduled sends. Pass
    /// [`next_offset`](ScheduledSendListMeta::next_offset) to read the next page.
    #[must_use]
    pub fn offset(mut self, offset: u32) -> Self {
        self.offset = Some(offset);
        self
    }
}

/// Declares a type with every field of a scheduled send, after its own fields.
macro_rules! scheduled_send {
    (
        $(#[$meta:meta])*
        $name:ident { $($(#[$field_meta:meta])* $field:ident: $type:ty,)* }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
        #[non_exhaustive]
        pub struct $name {
            $($(#[$field_meta])* pub $field: $type,)*
            /// The ID to read or cancel it with.
            pub schedule_id: String,
            /// What it does: `push_notification`, `live_activity_stream_set` for a stream's
            /// latest state, or `live_activity_stream_end` for the end of a stream. See
            /// [`ScheduledSendKind`].
            pub kind: String,
            /// `scheduled` while it waits, then `sending`, `sent`, `failed`, or `cancelled`. See
            /// [`ScheduledSendStatus`].
            pub status: String,
            /// Why it failed or was cancelled, such as `cancelled_by_request`, or `None`.
            pub status_reason: Option<String>,
            /// When it goes out, in RFC 3339. It goes out within a few seconds of this time.
            pub send_at: String,
            /// The Live Activity stream key, or `None` for a Push Notification.
            pub stream_key: Option<String>,
            /// The request body it sends, without `send_at` and `send_in_seconds`.
            pub request: Map<String, Json>,
            /// `None` until it goes out. Then the HTTP status and the main fields of the
            /// response, such as `notification_id`.
            pub result: Option<Map<String, Json>>,
            /// When it was scheduled, in RFC 3339.
            pub created_at: String,
            /// When it was sent, failed, or was cancelled, in RFC 3339.
            pub finished_at: Option<String>,
        }
    };
}

scheduled_send! {
    /// A Push Notification or Live Activity update that you scheduled.
    ScheduledSend {}
}

scheduled_send! {
    /// The response to a scheduled Push Notification or Live Activity update. Nothing is sent
    /// yet.
    ScheduledSendAcceptedResponse {
        /// Whether ActivitySmith accepted the request.
        success: bool,
        /// Always `true`: ActivitySmith stored the request and sends it at `send_at`.
        scheduled: bool,
        /// When it goes out, in words.
        message: String,
    }
}

scheduled_send! {
    /// One scheduled send, read with [`Scheduled::get`].
    ScheduledSendDetail {
        /// The server's clock, in RFC 3339. Compare it with `send_at` to see how long is left.
        server_time: String,
    }
}

scheduled_send! {
    /// The response to a cancelled scheduled send.
    ScheduledSendCancelResponse {
        /// Whether ActivitySmith cancelled it.
        success: bool,
    }
}

/// One page of scheduled sends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ScheduledSendList {
    /// The scheduled sends.
    pub scheduled: Vec<ScheduledSend>,
    /// Where this page is in the whole list.
    pub meta: ScheduledSendListMeta,
    /// The server's clock, in RFC 3339. Compare it with `send_at` to see how long is left.
    pub server_time: String,
}

/// Where a page is in the whole list of scheduled sends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ScheduledSendListMeta {
    /// Scheduled sends that match the options.
    pub total: u32,
    /// The most scheduled sends in this page.
    pub limit: u32,
    /// Scheduled sends skipped before this page.
    pub offset: u32,
    /// Whether there is another page.
    pub has_more: bool,
    /// The offset of the next page, or `None` on the last one.
    pub next_offset: Option<u32>,
}
