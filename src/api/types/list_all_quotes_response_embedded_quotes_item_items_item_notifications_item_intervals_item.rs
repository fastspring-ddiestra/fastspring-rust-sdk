pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListAllQuotesResponseEmbeddedQuotesItemItemsItemNotificationsItemIntervalsItem {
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

impl ListAllQuotesResponseEmbeddedQuotesItemItemsItemNotificationsItemIntervalsItem {
    pub fn builder(
    ) -> ListAllQuotesResponseEmbeddedQuotesItemItemsItemNotificationsItemIntervalsItemBuilder {
        <ListAllQuotesResponseEmbeddedQuotesItemItemsItemNotificationsItemIntervalsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAllQuotesResponseEmbeddedQuotesItemItemsItemNotificationsItemIntervalsItemBuilder {
    interval_unit: Option<String>,
    interval_length: Option<i64>,
    interval_count: Option<i64>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemItemsItemNotificationsItemIntervalsItemBuilder {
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

    /// Consumes the builder and constructs a [`ListAllQuotesResponseEmbeddedQuotesItemItemsItemNotificationsItemIntervalsItem`].
    pub fn build(
        self,
    ) -> Result<
        ListAllQuotesResponseEmbeddedQuotesItemItemsItemNotificationsItemIntervalsItem,
        BuildError,
    > {
        Ok(
            ListAllQuotesResponseEmbeddedQuotesItemItemsItemNotificationsItemIntervalsItem {
                interval_unit: self.interval_unit,
                interval_length: self.interval_length,
                interval_count: self.interval_count,
            },
        )
    }
}
