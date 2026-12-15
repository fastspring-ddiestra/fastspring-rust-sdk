pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SubscriptionEntriesResponseItem {
    /// Unique identifier for the subscription order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Date when the subscription entry begins.
    #[serde(rename = "beginEntryDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_entry_date: Option<String>,
    /// Start date of the subscription period.
    #[serde(rename = "beginPeriodDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_period_date: Option<String>,
    /// End date of the subscription period.
    #[serde(rename = "endPeriodDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_period_date: Option<String>,
    /// Details about the order associated with the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<SubscriptionEntriesResponseItemOrder>,
}

impl SubscriptionEntriesResponseItem {
    pub fn builder() -> SubscriptionEntriesResponseItemBuilder {
        <SubscriptionEntriesResponseItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionEntriesResponseItemBuilder {
    id: Option<String>,
    begin_entry_date: Option<String>,
    begin_period_date: Option<String>,
    end_period_date: Option<String>,
    order: Option<SubscriptionEntriesResponseItemOrder>,
}

impl SubscriptionEntriesResponseItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn begin_entry_date(mut self, value: impl Into<String>) -> Self {
        self.begin_entry_date = Some(value.into());
        self
    }

    pub fn begin_period_date(mut self, value: impl Into<String>) -> Self {
        self.begin_period_date = Some(value.into());
        self
    }

    pub fn end_period_date(mut self, value: impl Into<String>) -> Self {
        self.end_period_date = Some(value.into());
        self
    }

    pub fn order(mut self, value: SubscriptionEntriesResponseItemOrder) -> Self {
        self.order = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SubscriptionEntriesResponseItem`].
    pub fn build(self) -> Result<SubscriptionEntriesResponseItem, BuildError> {
        Ok(SubscriptionEntriesResponseItem {
            id: self.id,
            begin_entry_date: self.begin_entry_date,
            begin_period_date: self.begin_period_date,
            end_period_date: self.end_period_date,
            order: self.order,
        })
    }
}
