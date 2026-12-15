pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QuoteItemsItemNotificationsItemIntervalsItem {
    /// Unit of interval (day, week, etc.).
    #[serde(rename = "intervalUnit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_unit: Option<String>,
    /// Length of each interval.
    #[serde(rename = "intervalLength")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_length: Option<i64>,
    /// Number of times to repeat, if applicable.
    #[serde(rename = "intervalCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_count: Option<i64>,
}

impl QuoteItemsItemNotificationsItemIntervalsItem {
    pub fn builder() -> QuoteItemsItemNotificationsItemIntervalsItemBuilder {
        <QuoteItemsItemNotificationsItemIntervalsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QuoteItemsItemNotificationsItemIntervalsItemBuilder {
    interval_unit: Option<String>,
    interval_length: Option<i64>,
    interval_count: Option<i64>,
}

impl QuoteItemsItemNotificationsItemIntervalsItemBuilder {
    pub fn interval_unit(mut self, value: impl Into<String>) -> Self {
        self.interval_unit = Some(value.into());
        self
    }

    pub fn interval_length(mut self, value: i64) -> Self {
        self.interval_length = Some(value);
        self
    }

    pub fn interval_count(mut self, value: i64) -> Self {
        self.interval_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QuoteItemsItemNotificationsItemIntervalsItem`].
    pub fn build(self) -> Result<QuoteItemsItemNotificationsItemIntervalsItem, BuildError> {
        Ok(QuoteItemsItemNotificationsItemIntervalsItem {
            interval_unit: self.interval_unit,
            interval_length: self.interval_length,
            interval_count: self.interval_count,
        })
    }
}
