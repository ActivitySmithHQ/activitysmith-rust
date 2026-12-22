use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

use crate::client::{Api, NO_BODY, segment};
use crate::macros::{channel_setter, history_setters, schedule_setters, text_setters};
use crate::scheduled::{send_later, send_now};
use crate::transport::Method;
use crate::{
    ActionType, Error, Metadata, Result, ScheduledSendAcceptedResponse, Target, WebhookMethod,
};

/// Sends, replaces, and dismisses Push Notifications. Reach it through
/// [`ActivitySmith::notifications`](crate::ActivitySmith::notifications).
#[derive(Debug, Clone)]
pub struct Notifications {
    api: Api,
}

impl Notifications {
    pub(crate) fn new(api: Api) -> Self {
        Self { api }
    }

    /// Send a Push Notification now.
    ///
    /// To send it later, set [`send_at`](PushNotification::send_at) or
    /// [`send_in_seconds`](PushNotification::send_in_seconds) and call
    /// [`schedule`](Self::schedule) instead.
    ///
    /// # Errors
    ///
    /// Fails when the request is invalid or has `send_at` or `send_in_seconds`, the request
    /// fails, or ActivitySmith refuses it.
    pub async fn send(&self, notification: PushNotification) -> Result<PushNotificationResponse> {
        notification.validate()?;
        send_now(
            notification.send_at.as_ref(),
            notification.send_in_seconds,
            ("send", "schedule"),
        )?;

        self.api
            .send(Method::Post, "/push-notification", Some(&notification))
            .await
    }

    /// Schedule a Push Notification for later. Set
    /// [`send_at`](PushNotification::send_at) or
    /// [`send_in_seconds`](PushNotification::send_in_seconds) first.
    ///
    /// Nothing is sent yet. Keep the returned
    /// [`schedule_id`](ScheduledSendAcceptedResponse::schedule_id) to read or cancel it with
    /// [`ActivitySmith::scheduled`](crate::ActivitySmith::scheduled).
    ///
    /// # Errors
    ///
    /// Fails when the request is invalid or has neither `send_at` nor `send_in_seconds`, the
    /// request fails, or ActivitySmith refuses it.
    pub async fn schedule(
        &self,
        notification: PushNotification,
    ) -> Result<ScheduledSendAcceptedResponse> {
        notification.validate()?;
        send_later(
            notification.send_at.as_ref(),
            notification.send_in_seconds,
            ("send", "schedule"),
        )?;

        self.api
            .send(Method::Post, "/push-notification", Some(&notification))
            .await
    }

    /// Silently replace a Push Notification you already sent.
    ///
    /// Pass the [`notification_id`](PushNotificationResponse::notification_id) that
    /// [`send`](Self::send) returned. The replacement takes the original's place on the Lock
    /// Screen and in history.
    ///
    /// # Errors
    ///
    /// Fails when the request is invalid, the request fails, or ActivitySmith refuses it.
    pub async fn replace(
        &self,
        notification_id: &str,
        replacement: PushNotificationReplacement,
    ) -> Result<PushNotificationReplaceResponse> {
        replacement.validate()?;
        let id = segment("the notification ID", notification_id)?;

        self.api
            .send(
                Method::Put,
                &format!("/push-notification/{id}"),
                Some(&replacement),
            )
            .await
    }

    /// Clear a Push Notification you already sent from the Lock Screen and Notification Center.
    /// History keeps it.
    ///
    /// # Errors
    ///
    /// Fails when the request fails or ActivitySmith refuses it.
    pub async fn dismiss(&self, notification_id: &str) -> Result<PushNotificationDismissResponse> {
        let id = segment("the notification ID", notification_id)?;

        self.api
            .send(
                Method::Post,
                &format!("/push-notification/{id}/dismiss"),
                NO_BODY,
            )
            .await
    }
}

/// How urgently iOS presents a Push Notification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum InterruptionLevel {
    /// Appears quietly in the list, without sound or waking the screen.
    Passive,
    /// Normal delivery, the same as not setting a level.
    Active,
    /// Can bypass Scheduled Summary and Focus when the user allows Time Sensitive Notifications
    /// for ActivitySmith.
    TimeSensitive,
}

/// A button on a Push Notification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PushNotificationAction {
    /// The button's title.
    pub title: String,
    /// What the button does.
    #[serde(rename = "type")]
    pub kind: ActionType,
    /// The URL to open or call.
    pub url: String,
    /// The HTTP method of a webhook button.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<WebhookMethod>,
    /// The JSON object a webhook button sends.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<Json>,
}

impl PushNotificationAction {
    /// A button that opens a web page, an iOS Shortcut, or an installed app.
    pub fn open_url(title: impl Into<String>, url: impl Into<String>) -> Self {
        Self::new(ActionType::OpenUrl, title, url)
    }

    /// A button that calls an HTTPS URL from the ActivitySmith backend.
    pub fn webhook(title: impl Into<String>, url: impl Into<String>) -> Self {
        Self::new(ActionType::Webhook, title, url)
    }

    fn new(kind: ActionType, title: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            kind,
            url: url.into(),
            method: None,
            body: None,
        }
    }

    /// Set the HTTP method of a webhook button. The default is `POST`.
    #[must_use]
    pub fn method(mut self, method: WebhookMethod) -> Self {
        self.method = Some(method);
        self
    }

    /// Set the JSON object a webhook button sends, such as `json!({ "plan": "pro" })`.
    #[must_use]
    pub fn body(mut self, body: impl Into<Json>) -> Self {
        self.body = Some(body.into());
        self
    }
}

fn validate(media: Option<&String>, actions: Option<&Vec<PushNotificationAction>>) -> Result<()> {
    if media.is_some() && actions.is_some_and(|actions| !actions.is_empty()) {
        return Err(Error::InvalidRequest(
            "media cannot be combined with actions".to_owned(),
        ));
    }

    Ok(())
}

/// Adds the builder methods that a Push Notification and its replacement share.
macro_rules! content_setters {
    () => {
        text_setters! {
            /// Set the text below the title.
            message,
            /// Set the line between the title and the message.
            subtitle,
            /// Show the image at this public HTTPS URL as the icon. iOS may omit the subtitle.
            icon,
            /// Attach the image, video, or audio at this public HTTPS URL. Can't be combined with
            /// actions.
            media,
            /// Open this web page, iOS Shortcut, or app when someone taps the notification.
            redirection,
        }

        /// Add a button. Call it again for more, up to 4. Can't be combined with media.
        #[must_use]
        pub fn action(mut self, action: PushNotificationAction) -> Self {
            self.actions.get_or_insert_default().push(action);
            self
        }

        /// Set the JSON object to deliver with the notification.
        #[must_use]
        pub fn payload(mut self, payload: impl Into<Json>) -> Self {
            self.payload = Some(payload.into());
            self
        }

        /// Set the App Icon Badge together with the notification.
        #[must_use]
        pub fn badge(mut self, badge: u32) -> Self {
            self.badge = Some(badge);
            self
        }
    };
}

/// A Push Notification to send.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PushNotification {
    /// The title.
    pub title: String,
    /// The text below the title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// The line between the title and the message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    /// The HTTPS URL of the icon.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// How urgently iOS presents it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interruption_level: Option<InterruptionLevel>,
    /// The HTTPS URL of an image, video, or audio file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media: Option<String>,
    /// The URL a tap opens.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirection: Option<String>,
    /// The buttons.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actions: Option<Vec<PushNotificationAction>>,
    /// The JSON object to deliver with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<Json>,
    /// The App Icon Badge to set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub badge: Option<u32>,
    /// The sound to play.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound: Option<String>,
    /// Who receives it, or `None` for the whole account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<Target>,
    /// The Tags that organize history.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Extra information for the details in ActivitySmith.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
    /// When to send it, in RFC 3339 with a time zone, or `None` to send it now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_at: Option<String>,
    /// How many seconds to wait before sending it, or `None` to send it now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_in_seconds: Option<u32>,
}

impl PushNotification {
    /// A Push Notification with this title.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            message: None,
            subtitle: None,
            icon: None,
            interruption_level: None,
            media: None,
            redirection: None,
            actions: None,
            payload: None,
            badge: None,
            sound: None,
            target: None,
            tags: None,
            metadata: None,
            send_at: None,
            send_in_seconds: None,
        }
    }

    content_setters!();
    channel_setter!();
    history_setters!();
    schedule_setters!(
        "Send the Push Notification",
        "[`Notifications::schedule`](crate::Notifications::schedule)"
    );

    /// Check the rules that ActivitySmith would otherwise refuse the request for.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidRequest`] when media and actions are combined, when both
    /// `send_at` and `send_in_seconds` are set, or when the target names both Channels and team
    /// members.
    pub fn validate(&self) -> Result<()> {
        validate(self.media.as_ref(), self.actions.as_ref())?;
        crate::scheduled::is_scheduled(self.send_at.as_ref(), self.send_in_seconds)?;
        if self
            .target
            .as_ref()
            .is_some_and(Target::names_channels_and_users)
        {
            return Err(Error::InvalidRequest(
                "send either channels or users, not both".to_owned(),
            ));
        }

        Ok(())
    }

    /// Send only to these team members, by the email of their ActivitySmith account. Only their
    /// devices get the Push Notification.
    ///
    /// It replaces Channels set with [`channels`](Self::channels), and `channels` replaces it, so
    /// the last call wins. ActivitySmith refuses an email that belongs to no team member, and an
    /// empty list. With an API key scoped to Channels, a team member gets it only on devices in
    /// those Channels.
    #[must_use]
    pub fn users<T: Into<String>>(mut self, users: impl IntoIterator<Item = T>) -> Self {
        self.target = Some(Target::users(users));
        self
    }

    text_setters! {
        /// Play this sound, such as `coin`. Use `none` for silence, or `default` for the sound
        /// picked on the device.
        sound,
    }

    /// Set how urgently iOS presents the notification.
    #[must_use]
    pub fn interruption_level(mut self, level: InterruptionLevel) -> Self {
        self.interruption_level = Some(level);
        self
    }
}

/// New content for a Push Notification you already sent.
///
/// It replaces all of the original's content. Metadata and Tags stay unless you set or clear them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PushNotificationReplacement {
    /// The title.
    pub title: String,
    /// The text below the title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// The line between the title and the message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    /// The HTTPS URL of the icon.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// The HTTPS URL of an image, video, or audio file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media: Option<String>,
    /// The URL a tap opens.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirection: Option<String>,
    /// The buttons.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actions: Option<Vec<PushNotificationAction>>,
    /// The JSON object to deliver with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<Json>,
    /// The App Icon Badge to set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub badge: Option<u32>,
    /// The new Tags, or `None` to keep the stored ones.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// The new Metadata, or `None` to keep what is stored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

impl PushNotificationReplacement {
    /// A replacement with this title.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            message: None,
            subtitle: None,
            icon: None,
            media: None,
            redirection: None,
            actions: None,
            payload: None,
            badge: None,
            tags: None,
            metadata: None,
        }
    }

    content_setters!();
    history_setters!(clearable);

    /// Check the rules that ActivitySmith would otherwise refuse the request for.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidRequest`] when media and actions are combined.
    pub fn validate(&self) -> Result<()> {
        validate(self.media.as_ref(), self.actions.as_ref())
    }
}

/// The response to a sent Push Notification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PushNotificationResponse {
    /// Whether ActivitySmith accepted the notification.
    pub success: bool,
    /// The ID to replace or dismiss the notification with.
    pub notification_id: Option<String>,
    /// Devices that Apple accepted the notification for.
    pub devices_notified: Option<u64>,
    /// Account members with a notified device.
    pub users_notified: Option<u64>,
    /// The Channels that received it, or `None` for the whole account.
    pub effective_channel_slugs: Option<Vec<String>>,
    /// The saved Tags.
    pub tags: Option<Vec<String>>,
    /// When ActivitySmith handled the request, in RFC 3339.
    pub timestamp: String,
    /// Devices the notification was meant for.
    pub devices_targeted: Option<u64>,
    /// Devices turned off because they can no longer receive Push Notifications.
    pub devices_deactivated: Option<u64>,
    /// Devices that Apple reported as unregistered.
    pub devices_unregistered: Option<u64>,
    /// Whether the request only tested the API key.
    pub credential_test: Option<bool>,
    /// A note about the delivery.
    pub message: Option<String>,
}

/// The response to a replaced Push Notification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PushNotificationReplaceResponse {
    /// Whether ActivitySmith accepted the replacement.
    pub success: bool,
    /// The notification's ID.
    pub notification_id: String,
    /// Devices that Apple accepted the replacement for.
    pub devices_notified: Option<u64>,
    /// Account members with a notified device.
    pub users_notified: Option<u64>,
    /// The Channels that received it, or `None` for the whole account.
    pub effective_channel_slugs: Option<Vec<String>>,
    /// The saved Tags.
    pub tags: Option<Vec<String>>,
    /// When ActivitySmith handled the request, in RFC 3339.
    pub timestamp: String,
}

/// The response to a dismissed Push Notification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PushNotificationDismissResponse {
    /// Whether ActivitySmith accepted the request.
    pub success: bool,
    /// The notification's ID.
    pub notification_id: String,
    /// When it was dismissed, in RFC 3339.
    pub dismissed_at: String,
}
