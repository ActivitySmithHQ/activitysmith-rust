use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::client::{Api, segment};
use crate::macros::text_setters;
use crate::transport::Method;
use crate::{Result, Value};

/// Creates and updates Lock Screen Widget metrics. Reach it through
/// [`ActivitySmith::metrics`](crate::ActivitySmith::metrics).
#[derive(Debug, Clone)]
pub struct Metrics {
    api: Api,
}

impl Metrics {
    pub(crate) fn new(api: Api) -> Self {
        Self { api }
    }

    /// Set the latest value of a metric. The first value creates the metric.
    ///
    /// Pass a number, text, or a [`MetricValueUpdate`] with the time it was measured.
    ///
    /// # Errors
    ///
    /// Fails when the request fails or ActivitySmith refuses it.
    pub async fn update(
        &self,
        key: &str,
        value: impl Into<MetricValueUpdate>,
    ) -> Result<MetricValueUpdateResponse> {
        let path = format!("/metrics/{}/value", segment("the metric key", key)?);

        self.api
            .send(Method::Post, &path, Some(&value.into()))
            .await
    }

    /// Create a metric, or change the fields you set on an existing one.
    ///
    /// Fields you leave out keep their current values, so you can call this every time your app
    /// starts.
    ///
    /// # Errors
    ///
    /// Fails when the request fails or ActivitySmith refuses it.
    pub async fn create(&self, key: &str, definition: MetricDefinition) -> Result<Metric> {
        let path = format!("/metrics/{}", segment("the metric key", key)?);
        let response: MetricResponse = self.api.send(Method::Put, &path, Some(&definition)).await?;

        Ok(response.metric)
    }
}

/// The latest value of a metric.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MetricValueUpdate {
    /// The value to show.
    pub value: Value,
    /// When it was measured, in RFC 3339.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
}

impl MetricValueUpdate {
    /// A value measured now.
    pub fn new(value: impl Into<Value>) -> Self {
        Self {
            value: value.into(),
            timestamp: None,
        }
    }

    /// Set when the value was measured. Accepts any type that converts into [`SystemTime`], such
    /// as the ones in `chrono`, `jiff`, and `time`.
    #[must_use]
    pub fn measured_at(mut self, time: impl Into<SystemTime>) -> Self {
        self.timestamp = Some(crate::time::rfc3339(time.into()));
        self
    }
}

crate::value::from_scalars!(MetricValueUpdate, |value| Self::new(value));

impl From<Value> for MetricValueUpdate {
    fn from(value: Value) -> Self {
        Self::new(value)
    }
}

/// How widgets display a metric.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum MetricFormat {
    /// A number, such as `1,234`.
    Number,
    /// An amount of money. Needs a [currency code](MetricDefinition::currency_code).
    Currency,
    /// A percentage. Send `99.9` to show `99.9%`.
    Percent,
    /// A number with a [unit](MetricDefinition::unit), such as `120 ms`.
    Unit,
    /// Text of up to 64 characters.
    String,
}

/// Whether a space separates the number and its unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum UnitSpacing {
    /// `120ms`
    None,
    /// `120 ms`
    Space,
}

/// The label and format of a metric.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MetricDefinition {
    /// The name shown on the widget.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// How widgets display the value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<MetricFormat>,
    /// The ISO 4217 code for the currency format, such as `USD`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_code: Option<String>,
    /// The suffix for the unit format, such as `ms`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// Whether a space separates the number and its unit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_spacing: Option<UnitSpacing>,
}

impl MetricDefinition {
    /// A definition that changes nothing on an existing metric. A new metric gets a label made
    /// from its key, and the number format.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    text_setters! {
        /// Set the name shown on the widget.
        label,
        /// Set the ISO 4217 code for the currency format, such as `USD`.
        currency_code,
        /// Set the suffix for the unit format, such as `ms`.
        unit,
    }

    /// Set how widgets display the value.
    #[must_use]
    pub fn format(mut self, format: MetricFormat) -> Self {
        self.format = Some(format);
        self
    }

    /// Set whether a space separates the number and its unit.
    #[must_use]
    pub fn unit_spacing(mut self, unit_spacing: UnitSpacing) -> Self {
        self.unit_spacing = Some(unit_spacing);
        self
    }
}

#[derive(Deserialize)]
struct MetricResponse {
    metric: Metric,
}

/// A Lock Screen Widget metric.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Metric {
    /// The metric's ID.
    pub public_id: String,
    /// The key that updates it.
    pub key: String,
    /// The name shown on the widget.
    pub label: String,
    /// How widgets display it: `number`, `currency`, `percent`, `unit`, or `string`.
    pub format: String,
    /// The ISO 4217 code for the currency format.
    pub currency_code: Option<String>,
    /// The suffix for the unit format.
    pub unit: Option<String>,
    /// `none` or `space`.
    pub unit_spacing: String,
    /// The latest value, or `None` before the first one.
    pub latest_value: Option<Value>,
    /// When the latest value was measured, in RFC 3339.
    pub latest_value_at: Option<String>,
    /// When the metric was created, in RFC 3339.
    pub created_at: String,
    /// When the metric last changed, in RFC 3339.
    pub updated_at: String,
}

/// The response to a metric value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MetricValueUpdateResponse {
    /// Whether the value was saved.
    pub success: bool,
    /// Whether the value created the metric.
    pub created: Option<bool>,
}
