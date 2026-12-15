pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QuoteItemsItemNotificationsItem {
    /// Type of notification (e.g., PAYMENT_REMINDER).
    #[serde(rename = "notificationType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_type: Option<String>,
    /// Indicates if the notification is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Interval definitions for sending notifications.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intervals: Option<Vec<QuoteItemsItemNotificationsItemIntervalsItem>>,
    /// Unit for the first notification interval.
    #[serde(rename = "firstIntervalUnit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_interval_unit: Option<String>,
    /// Length of the first interval.
    #[serde(rename = "firstIntervalLength")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_interval_length: Option<i64>,
    /// How many times the first interval repeats.
    #[serde(rename = "firstIntervalCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_interval_count: Option<i64>,
}

impl QuoteItemsItemNotificationsItem {
    pub fn builder() -> QuoteItemsItemNotificationsItemBuilder {
        <QuoteItemsItemNotificationsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QuoteItemsItemNotificationsItemBuilder {
    notification_type: Option<String>,
    enabled: Option<bool>,
    intervals: Option<Vec<QuoteItemsItemNotificationsItemIntervalsItem>>,
    first_interval_unit: Option<String>,
    first_interval_length: Option<i64>,
    first_interval_count: Option<i64>,
}

impl QuoteItemsItemNotificationsItemBuilder {
    pub fn notification_type(mut self, value: impl Into<String>) -> Self {
        self.notification_type = Some(value.into());
        self
    }

    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn intervals(mut self, value: Vec<QuoteItemsItemNotificationsItemIntervalsItem>) -> Self {
        self.intervals = Some(value);
        self
    }

    pub fn first_interval_unit(mut self, value: impl Into<String>) -> Self {
        self.first_interval_unit = Some(value.into());
        self
    }

    pub fn first_interval_length(mut self, value: i64) -> Self {
        self.first_interval_length = Some(value);
        self
    }

    pub fn first_interval_count(mut self, value: i64) -> Self {
        self.first_interval_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QuoteItemsItemNotificationsItem`].
    pub fn build(self) -> Result<QuoteItemsItemNotificationsItem, BuildError> {
        Ok(QuoteItemsItemNotificationsItem {
            notification_type: self.notification_type,
            enabled: self.enabled,
            intervals: self.intervals,
            first_interval_unit: self.first_interval_unit,
            first_interval_length: self.first_interval_length,
            first_interval_count: self.first_interval_count,
        })
    }
}
