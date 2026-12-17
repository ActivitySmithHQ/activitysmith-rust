use std::time::SystemTime;

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

use crate::client::{Api, NO_BODY, segment};
use crate::macros::{channel_setter, history_setters, schedule_setters, text_setters};
use crate::scheduled::{send_later, send_now};
use crate::transport::Method;
use crate::value::optional_float;
use crate::{
    ActionType, Metadata, Result, ScheduledSendAcceptedResponse, Target, Value, WebhookMethod,
};

/// Starts, updates, and ends Live Activities. Reach it through
/// [`ActivitySmith::live_activities`](crate::ActivitySmith::live_activities).
///
/// Use [`stream`](Self::stream) with a stable key for most cases. ActivitySmith then keeps track
/// of the Live Activity for you. Use [`start`](Self::start), [`update`](Self::update), and
/// [`end`](Self::end) to keep track of its ID yourself.
#[derive(Debug, Clone)]
pub struct LiveActivities {
    api: Api,
}

impl LiveActivities {
    pub(crate) fn new(api: Api) -> Self {
        Self { api }
    }

    /// Show the latest state of a Live Activity. The first call with a stream key starts it, and
    /// later calls with the same key update it.
    ///
    /// Pass a [`ContentState`], or a [`LiveActivityStream`] to add buttons, a sound, Channels,
    /// Tags, or Metadata. A stream key can have letters, digits, `-`, and `_`.
    ///
    /// To apply the update later, use [`schedule_stream`](Self::schedule_stream).
    ///
    /// # Errors
    ///
    /// Fails when the request is invalid or has `send_at` or `send_in_seconds`, the request
    /// fails, or ActivitySmith refuses it.
    pub async fn stream(
        &self,
        stream_key: &str,
        stream: impl Into<LiveActivityStream>,
    ) -> Result<LiveActivityStreamResponse> {
        let stream = stream.into();
        send_now(
            stream.send_at.as_ref(),
            stream.send_in_seconds,
            ("stream", "schedule_stream"),
        )?;
        let key = segment("the stream key", stream_key)?;

        self.api
            .send(
                Method::Put,
                &format!("/live-activity/stream/{key}"),
                Some(&stream),
            )
            .await
    }

    /// Schedule the latest state of a Live Activity for later, like [`stream`](Self::stream)
    /// does now. Set [`send_at`](LiveActivityStream::send_at) or
    /// [`send_in_seconds`](LiveActivityStream::send_in_seconds) first.
    ///
    /// Nothing is sent yet. Keep the returned
    /// [`schedule_id`](ScheduledSendAcceptedResponse::schedule_id) to read or cancel it with
    /// [`ActivitySmith::scheduled`](crate::ActivitySmith::scheduled).
    ///
    /// # Errors
    ///
    /// Fails when the request is invalid or has neither `send_at` nor `send_in_seconds`, the
    /// request fails, or ActivitySmith refuses it.
    pub async fn schedule_stream(
        &self,
        stream_key: &str,
        stream: LiveActivityStream,
    ) -> Result<ScheduledSendAcceptedResponse> {
        send_later(
            stream.send_at.as_ref(),
            stream.send_in_seconds,
            ("stream", "schedule_stream"),
        )?;
        let key = segment("the stream key", stream_key)?;

        self.api
            .send(
                Method::Put,
                &format!("/live-activity/stream/{key}"),
                Some(&stream),
            )
            .await
    }

    /// End the Live Activity of a stream with its latest state.
    ///
    /// # Errors
    ///
    /// Fails when the request fails or ActivitySmith refuses it.
    pub async fn end_stream(&self, stream_key: &str) -> Result<LiveActivityStreamEndResponse> {
        let key = segment("the stream key", stream_key)?;

        self.api
            .send(
                Method::Delete,
                &format!("/live-activity/stream/{key}"),
                NO_BODY,
            )
            .await
    }

    /// End the Live Activity of a stream with a final state.
    ///
    /// Pass a [`ContentState`], or a [`LiveActivityStreamEnd`] to set more.
    ///
    /// To end it later, use [`schedule_end_stream`](Self::schedule_end_stream).
    ///
    /// # Errors
    ///
    /// Fails when the request is invalid or has `send_at` or `send_in_seconds`, the request
    /// fails, or ActivitySmith refuses it.
    pub async fn end_stream_with(
        &self,
        stream_key: &str,
        end: impl Into<LiveActivityStreamEnd>,
    ) -> Result<LiveActivityStreamEndResponse> {
        let end = end.into();
        send_now(
            end.send_at.as_ref(),
            end.send_in_seconds,
            ("end_stream_with", "schedule_end_stream"),
        )?;
        let key = segment("the stream key", stream_key)?;

        self.api
            .send(
                Method::Delete,
                &format!("/live-activity/stream/{key}"),
                Some(&end),
            )
            .await
    }

    /// Schedule the end of a stream's Live Activity for later. Set
    /// [`send_at`](LiveActivityStreamEnd::send_at) or
    /// [`send_in_seconds`](LiveActivityStreamEnd::send_in_seconds) first.
    ///
    /// Nothing is sent yet. Keep the returned
    /// [`schedule_id`](ScheduledSendAcceptedResponse::schedule_id) to read or cancel it with
    /// [`ActivitySmith::scheduled`](crate::ActivitySmith::scheduled).
    ///
    /// # Errors
    ///
    /// Fails when the request is invalid or has neither `send_at` nor `send_in_seconds`, the
    /// request fails, or ActivitySmith refuses it.
    pub async fn schedule_end_stream(
        &self,
        stream_key: &str,
        end: LiveActivityStreamEnd,
    ) -> Result<ScheduledSendAcceptedResponse> {
        send_later(
            end.send_at.as_ref(),
            end.send_in_seconds,
            ("end_stream_with", "schedule_end_stream"),
        )?;
        let key = segment("the stream key", stream_key)?;

        self.api
            .send(
                Method::Delete,
                &format!("/live-activity/stream/{key}"),
                Some(&end),
            )
            .await
    }

    /// Start a Live Activity. Keep the returned
    /// [`activity_id`](LiveActivityStartResponse::activity_id) to update and end it.
    ///
    /// # Errors
    ///
    /// Fails when the request fails or ActivitySmith refuses it.
    pub async fn start(
        &self,
        start: impl Into<LiveActivityStart>,
    ) -> Result<LiveActivityStartResponse> {
        self.api
            .send(Method::Post, "/live-activity/start", Some(&start.into()))
            .await
    }

    /// Update a Live Activity that [`start`](Self::start) started.
    ///
    /// # Errors
    ///
    /// Fails when the request fails or ActivitySmith refuses it.
    pub async fn update(&self, update: LiveActivityUpdate) -> Result<LiveActivityUpdateResponse> {
        self.api
            .send(Method::Post, "/live-activity/update", Some(&update))
            .await
    }

    /// End a Live Activity that [`start`](Self::start) started.
    ///
    /// # Errors
    ///
    /// Fails when the request fails or ActivitySmith refuses it.
    pub async fn end(&self, end: LiveActivityEnd) -> Result<LiveActivityEndResponse> {
        self.api
            .send(Method::Post, "/live-activity/end", Some(&end))
            .await
    }
}

/// What a Live Activity shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum LiveActivityType {
    /// One value.
    Value,
    /// Up to 8 labeled values.
    Stats,
    /// A message with an optional icon and badge.
    Alert,
    /// Two related values with segmented bars.
    Metrics,
    /// Progress through a known number of steps.
    SegmentedProgress,
    /// Percentage progress.
    Progress,
    /// A countdown or an elapsed time.
    Timer,
}

/// A color for a Live Activity, its icon, badge, or metrics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Color {
    /// `lime`
    Lime,
    /// `green`
    Green,
    /// `cyan`
    Cyan,
    /// `blue`
    Blue,
    /// `purple`
    Purple,
    /// `magenta`
    Magenta,
    /// `red`
    Red,
    /// `orange`
    Orange,
    /// `yellow`
    Yellow,
    /// `gray`
    Gray,
}

/// An SF Symbol on a Live Activity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Icon {
    /// The Apple SF Symbol name, such as `server.rack`.
    pub symbol: String,
    /// The icon's color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
}

impl Icon {
    /// An icon with this Apple SF Symbol name, such as `server.rack`.
    pub fn new(symbol: impl Into<String>) -> Self {
        Self {
            symbol: symbol.into(),
            color: None,
        }
    }

    /// Set the icon's color.
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

/// A short label on a Live Activity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Badge {
    /// The badge's text.
    pub title: String,
    /// The badge's color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
}

impl Badge {
    /// A badge with this text.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            color: None,
        }
    }

    /// Set the badge's color.
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

/// A labeled value in a Stats or Metrics Live Activity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ActivityMetric {
    /// The label.
    pub label: String,
    /// The value.
    pub value: Value,
    /// The unit after the value, such as `%`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// The value's color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
}

impl ActivityMetric {
    /// A value with this label.
    pub fn new(label: impl Into<String>, value: impl Into<Value>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            unit: None,
            color: None,
        }
    }

    text_setters! {
        /// Set the unit after the value, such as `%`.
        unit,
    }

    /// Set the value's color.
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

/// The banner that appears when a Live Activity starts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Alert {
    /// The banner's title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The banner's text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
}

impl Alert {
    /// A banner with this title and text.
    pub fn new(title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            title: Some(title.into()),
            body: Some(body.into()),
        }
    }
}

/// A button on a Live Activity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LiveActivityAction {
    /// The button's title.
    pub title: String,
    /// What the button does.
    #[serde(rename = "type")]
    pub kind: ActionType,
    /// The URL to open or call.
    pub url: String,
    /// Whether the Live Activity ends after the button opens its URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dismiss_after_action: Option<bool>,
    /// The HTTP method of a webhook button.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<WebhookMethod>,
    /// The JSON object a webhook button sends.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<Json>,
}

impl LiveActivityAction {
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
            dismiss_after_action: None,
            method: None,
            body: None,
        }
    }

    /// End the Live Activity after the button opens its URL. Only for `open_url` buttons.
    #[must_use]
    pub fn dismiss_after_action(mut self) -> Self {
        self.dismiss_after_action = Some(true);
        self
    }

    /// Set the HTTP method of a webhook button. The default is `POST`.
    #[must_use]
    pub fn method(mut self, method: WebhookMethod) -> Self {
        self.method = Some(method);
        self
    }

    /// Set the JSON object a webhook button sends, such as `json!({ "job_id": 382 })`.
    #[must_use]
    pub fn body(mut self, body: impl Into<Json>) -> Self {
        self.body = Some(body.into());
        self
    }
}

/// What a Live Activity shows.
///
/// Create one with the function for its type, such as [`progress`](Self::progress).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ContentState {
    /// The title. Empty for no title.
    pub title: String,
    /// The type.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<LiveActivityType>,
    /// The line below the title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    /// Segmented Progress: the number of steps.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_of_steps: Option<u32>,
    /// Segmented Progress: the completed steps.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_step: Option<u32>,
    /// Progress: the percentage, from 0 to 100.
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "optional_float",
        default
    )]
    pub percentage: Option<f64>,
    /// Value: the value. Progress: the progress, out of `upper_limit`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
    /// Progress: the value at 100%.
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "optional_float",
        default
    )]
    pub upper_limit: Option<f64>,
    /// Timer: the duration.
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "optional_float",
        default
    )]
    pub duration_seconds: Option<f64>,
    /// Timer: when it started, in RFC 3339.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timer_start_at: Option<String>,
    /// Timer: when it ends, in RFC 3339.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timer_end_at: Option<String>,
    /// Timer: whether it counts down.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counts_down: Option<bool>,
    /// Timer: whether it runs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_running: Option<bool>,
    /// Stats and Metrics: the values.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metrics: Option<Vec<ActivityMetric>>,
    /// Alert: the message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// The icon.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// The badge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub badge: Option<Badge>,
    /// The accent color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    /// Segmented Progress: the color of the current step.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step_color: Option<Color>,
    /// Segmented Progress: the colors of the completed steps.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step_colors: Option<Vec<Color>>,
    /// Streams: seconds before the ended Live Activity disappears.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_dismiss_seconds: Option<u32>,
    /// Minutes before the ended Live Activity disappears.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_dismiss_minutes: Option<u32>,
}

impl ContentState {
    fn new(kind: LiveActivityType, title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            kind: Some(kind),
            ..Self::default()
        }
    }

    /// One value, such as `"$1,240"` or `37`. Text keeps its formatting.
    pub fn value(title: impl Into<String>, value: impl Into<Value>) -> Self {
        Self {
            value: Some(value.into()),
            ..Self::new(LiveActivityType::Value, title)
        }
    }

    /// Up to 8 labeled values.
    pub fn stats(
        title: impl Into<String>,
        metrics: impl IntoIterator<Item = ActivityMetric>,
    ) -> Self {
        Self {
            metrics: Some(metrics.into_iter().collect()),
            ..Self::new(LiveActivityType::Stats, title)
        }
    }

    /// A message.
    pub fn alert(title: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            message: Some(message.into()),
            ..Self::new(LiveActivityType::Alert, title)
        }
    }

    /// Two related values with segmented bars, such as CPU and memory.
    pub fn metrics(
        title: impl Into<String>,
        metrics: impl IntoIterator<Item = ActivityMetric>,
    ) -> Self {
        Self {
            metrics: Some(metrics.into_iter().collect()),
            ..Self::new(LiveActivityType::Metrics, title)
        }
    }

    /// Step `current_step` of `number_of_steps`. Start at step 0 when no step is complete yet.
    pub fn segmented_progress(
        title: impl Into<String>,
        current_step: u32,
        number_of_steps: u32,
    ) -> Self {
        Self {
            current_step: Some(current_step),
            number_of_steps: Some(number_of_steps),
            ..Self::new(LiveActivityType::SegmentedProgress, title)
        }
    }

    /// A percentage, from 0 to 100.
    pub fn progress(title: impl Into<String>, percentage: impl Into<f64>) -> Self {
        Self {
            percentage: Some(percentage.into()),
            ..Self::new(LiveActivityType::Progress, title)
        }
    }

    /// Progress as a value out of an upper limit, such as 340 of 1,200 files.
    pub fn progress_of(
        title: impl Into<String>,
        value: impl Into<f64>,
        upper_limit: impl Into<f64>,
    ) -> Self {
        Self {
            value: Some(Value::Float(value.into())),
            upper_limit: Some(upper_limit.into()),
            ..Self::new(LiveActivityType::Progress, title)
        }
    }

    /// A timer.
    ///
    /// Set [`duration_seconds`](Self::duration_seconds) or [`timer_end_at`](Self::timer_end_at)
    /// for a countdown, or [`count_up`](Self::count_up) for an elapsed time. On later updates,
    /// leave them out to keep the timer as it is.
    pub fn timer(title: impl Into<String>) -> Self {
        Self::new(LiveActivityType::Timer, title)
    }

    text_setters! {
        /// Set the line below the title.
        subtitle,
    }

    /// Set the icon.
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Set the badge. For Value, Alert, Segmented Progress, and Progress.
    #[must_use]
    pub fn badge(mut self, badge: Badge) -> Self {
        self.badge = Some(badge);
        self
    }

    /// Set the accent color. On an Alert, it tints the buttons.
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Segmented Progress: set the color of the current step.
    #[must_use]
    pub fn step_color(mut self, color: Color) -> Self {
        self.step_color = Some(color);
        self
    }

    /// Segmented Progress: set one color for each completed step.
    #[must_use]
    pub fn step_colors(mut self, colors: impl IntoIterator<Item = Color>) -> Self {
        self.step_colors = Some(colors.into_iter().collect());
        self
    }

    /// Timer: count down from this many seconds.
    #[must_use]
    pub fn duration_seconds(mut self, seconds: impl Into<f64>) -> Self {
        self.duration_seconds = Some(seconds.into());
        self
    }

    /// Timer: set when it started, which can be in the past. Accepts any type that converts into
    /// [`SystemTime`], such as the ones in `chrono`, `jiff`, and `time`.
    #[must_use]
    pub fn timer_start_at(mut self, time: impl Into<SystemTime>) -> Self {
        self.timer_start_at = Some(crate::time::rfc3339(time.into()));
        self
    }

    /// Timer: count down to this time. Use it instead of
    /// [`duration_seconds`](Self::duration_seconds).
    #[must_use]
    pub fn timer_end_at(mut self, time: impl Into<SystemTime>) -> Self {
        self.timer_end_at = Some(crate::time::rfc3339(time.into()));
        self
    }

    /// Timer: count up from 00:00.
    #[must_use]
    pub fn count_up(mut self) -> Self {
        self.counts_down = Some(false);
        self
    }

    /// Timer: pause with `false`, and resume with `true`.
    #[must_use]
    pub fn running(mut self, is_running: bool) -> Self {
        self.is_running = Some(is_running);
        self
    }

    /// Set how many seconds the ended Live Activity stays visible. Pass `0` to remove it at once.
    /// Only for ending a stream.
    #[must_use]
    pub fn auto_dismiss_seconds(mut self, seconds: u32) -> Self {
        self.auto_dismiss_seconds = Some(seconds);
        self
    }

    /// Set how many minutes the ended Live Activity stays visible. Pass `0` to remove it at once.
    /// Only for ending a Live Activity.
    #[must_use]
    pub fn auto_dismiss_minutes(mut self, minutes: u32) -> Self {
        self.auto_dismiss_minutes = Some(minutes);
        self
    }
}

/// Adds the builder methods that every Live Activity request has.
macro_rules! request_setters {
    () => {
        text_setters! {
            /// Play this sound, such as `glitch`. Starting a Live Activity plays the sound picked
            /// on the device unless you set one. Updates and ends are silent unless you set one.
            sound,
        }

        /// Add a button.
        #[must_use]
        pub fn action(mut self, action: LiveActivityAction) -> Self {
            self.action = Some(action);
            self
        }

        /// Add a second button. For Value, Alert, Segmented Progress, and Progress.
        #[must_use]
        pub fn secondary_action(mut self, action: LiveActivityAction) -> Self {
            self.secondary_action = Some(action);
            self
        }
    };
}

/// Adds the builder method for the banner.
macro_rules! alert_setter {
    () => {
        /// Set the banner's title and text.
        #[must_use]
        pub fn alert(mut self, alert: Alert) -> Self {
            self.alert = Some(alert);
            self
        }
    };
}

/// Adds the builder method for the order among Live Activities.
macro_rules! relevance_setter {
    () => {
        /// Set the order when several Live Activities run at once, from 0 to 100. iOS shows the
        /// Live Activity with the highest score in the Dynamic Island and first on the Lock
        /// Screen. It changes only the order, never delivery.
        #[must_use]
        pub fn relevance_score(mut self, score: impl Into<f64>) -> Self {
            self.relevance_score = Some(score.into());
            self
        }
    };
}

/// The latest state of a Live Activity stream.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LiveActivityStream {
    /// What it shows.
    pub content_state: ContentState,
    /// The button.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<LiveActivityAction>,
    /// The second button.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_action: Option<LiveActivityAction>,
    /// The banner.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alert: Option<Alert>,
    /// Who receives it, or `None` for the whole account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<Target>,
    /// The sound to play.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound: Option<String>,
    /// The order among Live Activities, from 0 to 100, or `None` to keep the current score.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relevance_score: Option<f64>,
    /// The new Tags, or `None` to keep the stored ones.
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

impl LiveActivityStream {
    /// A stream that shows this state.
    #[must_use]
    pub fn new(content_state: ContentState) -> Self {
        Self {
            content_state,
            action: None,
            secondary_action: None,
            alert: None,
            target: None,
            sound: None,
            relevance_score: None,
            tags: None,
            metadata: None,
            send_at: None,
            send_in_seconds: None,
        }
    }

    request_setters!();
    relevance_setter!();
    alert_setter!();
    channel_setter!();
    history_setters!(clearable);
    schedule_setters!(
        "Apply the update",
        "[`LiveActivities::schedule_stream`](crate::LiveActivities::schedule_stream)"
    );
}

impl From<ContentState> for LiveActivityStream {
    fn from(content_state: ContentState) -> Self {
        Self::new(content_state)
    }
}

/// How to end a Live Activity stream.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LiveActivityStreamEnd {
    /// The final state, or `None` for the latest one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_state: Option<ContentState>,
    /// The button.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<LiveActivityAction>,
    /// The second button.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_action: Option<LiveActivityAction>,
    /// The banner.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alert: Option<Alert>,
    /// The sound to play.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound: Option<String>,
    /// The new Tags, or `None` to keep the stored ones.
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

impl LiveActivityStreamEnd {
    /// End with the latest state.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the final state.
    #[must_use]
    pub fn content_state(mut self, content_state: ContentState) -> Self {
        self.content_state = Some(content_state);
        self
    }

    request_setters!();
    alert_setter!();
    history_setters!(clearable);
    schedule_setters!(
        "End the Live Activity",
        "[`LiveActivities::schedule_end_stream`](crate::LiveActivities::schedule_end_stream)"
    );
}

impl From<ContentState> for LiveActivityStreamEnd {
    fn from(content_state: ContentState) -> Self {
        Self::new().content_state(content_state)
    }
}

/// A Live Activity to start.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LiveActivityStart {
    /// What it shows.
    pub content_state: ContentState,
    /// The button.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<LiveActivityAction>,
    /// The second button.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_action: Option<LiveActivityAction>,
    /// The banner.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alert: Option<Alert>,
    /// Who receives it, or `None` for the whole account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<Target>,
    /// The sound to play.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound: Option<String>,
    /// The order among Live Activities, from 0 to 100, or `None` for the iOS default order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relevance_score: Option<f64>,
    /// The Tags that organize history.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Extra information for the details in ActivitySmith.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

impl LiveActivityStart {
    /// A Live Activity that shows this state.
    #[must_use]
    pub fn new(content_state: ContentState) -> Self {
        Self {
            content_state,
            action: None,
            secondary_action: None,
            alert: None,
            target: None,
            sound: None,
            relevance_score: None,
            tags: None,
            metadata: None,
        }
    }

    request_setters!();
    relevance_setter!();
    alert_setter!();
    channel_setter!();
    history_setters!();
}

impl From<ContentState> for LiveActivityStart {
    fn from(content_state: ContentState) -> Self {
        Self::new(content_state)
    }
}

/// A new state for a Live Activity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LiveActivityUpdate {
    /// The ID that starting the Live Activity returned.
    pub activity_id: String,
    /// What it shows.
    pub content_state: ContentState,
    /// The button.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<LiveActivityAction>,
    /// The second button.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_action: Option<LiveActivityAction>,
    /// The sound to play.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound: Option<String>,
    /// The new order among Live Activities, from 0 to 100, or `None` to keep the current score.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relevance_score: Option<f64>,
    /// The new Tags, or `None` to keep the stored ones.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Extra information for the details in ActivitySmith.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

impl LiveActivityUpdate {
    /// Show this state in the Live Activity with this ID.
    pub fn new(activity_id: impl Into<String>, content_state: ContentState) -> Self {
        Self {
            activity_id: activity_id.into(),
            content_state,
            action: None,
            secondary_action: None,
            sound: None,
            relevance_score: None,
            tags: None,
            metadata: None,
        }
    }

    request_setters!();
    relevance_setter!();
    history_setters!(clearable);
}

/// The final state of a Live Activity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LiveActivityEnd {
    /// The ID that starting the Live Activity returned.
    pub activity_id: String,
    /// What it shows.
    pub content_state: ContentState,
    /// The button.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<LiveActivityAction>,
    /// The second button.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_action: Option<LiveActivityAction>,
    /// The sound to play.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound: Option<String>,
    /// The new Tags, or `None` to keep the stored ones.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Extra information for the details in ActivitySmith.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

impl LiveActivityEnd {
    /// End the Live Activity with this ID in this state.
    pub fn new(activity_id: impl Into<String>, content_state: ContentState) -> Self {
        Self {
            activity_id: activity_id.into(),
            content_state,
            action: None,
            secondary_action: None,
            sound: None,
            tags: None,
            metadata: None,
        }
    }

    request_setters!();
    history_setters!(clearable);
}

/// The response to a stream's latest state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LiveActivityStreamResponse {
    /// Whether ActivitySmith accepted the request.
    pub success: bool,
    /// What happened: `started`, `updated`, `rotated`, `noop`, or `paused`.
    pub operation: String,
    /// The stream key.
    pub stream_key: String,
    /// The Live Activity's ID.
    pub activity_id: Option<String>,
    /// The ID of the Live Activity this one took over from.
    pub previous_activity_id: Option<String>,
    /// Devices that Apple accepted the request for.
    pub devices_notified: Option<u64>,
    /// Devices that will receive the request.
    pub devices_queued: Option<u64>,
    /// Account members with a notified device.
    pub users_notified: Option<u64>,
    /// The Channels that received it, or `None` for the whole account.
    pub effective_channel_slugs: Option<Vec<String>>,
    /// The saved Tags.
    pub tags: Option<Vec<String>>,
    /// A warning, such as about frequent updates.
    pub warning: Option<String>,
    /// When ActivitySmith handled the request, in RFC 3339.
    pub timestamp: String,
    /// Whether there was nothing to do.
    pub ignored: Option<bool>,
    /// Whether a request went to Apple.
    pub remote_push_sent: Option<bool>,
    /// A note about the delivery.
    pub message: Option<String>,
    /// Delivery errors.
    pub errors: Option<Vec<String>>,
}

/// The response to ending a stream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LiveActivityStreamEndResponse {
    /// Whether ActivitySmith accepted the request.
    pub success: bool,
    /// What happened: `ended`.
    pub operation: String,
    /// The stream key.
    pub stream_key: String,
    /// The Live Activity's ID.
    pub activity_id: Option<String>,
    /// Devices that will receive the request.
    pub devices_queued: Option<u64>,
    /// Devices that Apple accepted the request for.
    pub devices_notified: Option<u64>,
    /// When ActivitySmith handled the request, in RFC 3339.
    pub timestamp: String,
    /// Whether there was nothing to do.
    pub ignored: Option<bool>,
    /// A note about the delivery.
    pub message: Option<String>,
    /// Whether the Live Activity was marked as ended without reaching a device.
    pub forced_completion: Option<bool>,
    /// Whether a device received the end.
    pub delivered: Option<bool>,
    /// A warning, such as about frequent updates.
    pub warning: Option<String>,
    /// Delivery errors.
    pub errors: Option<Vec<String>>,
}

/// The response to starting a Live Activity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LiveActivityStartResponse {
    /// Whether ActivitySmith accepted the request.
    pub success: bool,
    /// Devices that Apple accepted the request for.
    pub devices_notified: Option<u64>,
    /// Account members with a notified device.
    pub users_notified: Option<u64>,
    /// The ID to update and end the Live Activity with.
    pub activity_id: String,
    /// The Channels that received it, or `None` for the whole account.
    pub effective_channel_slugs: Option<Vec<String>>,
    /// The saved Tags.
    pub tags: Option<Vec<String>>,
    /// When ActivitySmith handled the request, in RFC 3339.
    pub timestamp: String,
    /// The ID of a Live Activity that ended to make room for this one.
    pub ended_activity_id: Option<String>,
    /// A note about the delivery.
    pub message: Option<String>,
    /// Delivery errors.
    pub errors: Option<Vec<String>>,
}

/// The response to updating a Live Activity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LiveActivityUpdateResponse {
    /// Whether ActivitySmith accepted the request.
    pub success: bool,
    /// The Live Activity's ID.
    pub activity_id: String,
    /// Devices that will receive the request.
    pub devices_queued: Option<u64>,
    /// Devices that Apple accepted the request for.
    pub devices_notified: Option<u64>,
    /// When ActivitySmith handled the request, in RFC 3339.
    pub timestamp: String,
    /// Account members with a notified device.
    pub users_notified: Option<u64>,
    /// The Channels that received it, or `None` for the whole account.
    pub effective_channel_slugs: Option<Vec<String>>,
    /// The saved Tags.
    pub tags: Option<Vec<String>>,
    /// What happened, for a Live Activity of a stream.
    pub operation: Option<String>,
    /// The stream key, for a Live Activity of a stream.
    pub stream_key: Option<String>,
    /// The ID of the Live Activity this one took over from.
    pub previous_activity_id: Option<String>,
    /// Delivery errors.
    pub errors: Option<Vec<String>>,
}

/// The response to ending a Live Activity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LiveActivityEndResponse {
    /// Whether ActivitySmith accepted the request.
    pub success: bool,
    /// The Live Activity's ID.
    pub activity_id: String,
    /// Devices that will receive the request.
    pub devices_queued: Option<u64>,
    /// Devices that Apple accepted the request for.
    pub devices_notified: Option<u64>,
    /// When ActivitySmith handled the request, in RFC 3339.
    pub timestamp: String,
    /// Whether there was nothing to do.
    pub ignored: Option<bool>,
    /// A note about the delivery.
    pub message: Option<String>,
    /// Why the Live Activity ended.
    pub end_reason: Option<String>,
    /// Whether the Live Activity was marked as ended without reaching a device.
    pub forced_completion: Option<bool>,
    /// A warning, such as about frequent updates.
    pub warning: Option<String>,
    /// Delivery errors.
    pub errors: Option<Vec<String>>,
}
