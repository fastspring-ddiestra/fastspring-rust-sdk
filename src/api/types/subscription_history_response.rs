pub use crate::prelude::*;

/// Response schema for subscription changes.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubscriptionHistoryResponse {
    /// The currency in which the transactions are made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// The timezone associated with the changes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// List of changes associated with the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changes: Option<Vec<SubscriptionHistoryResponseChangesItem>>,
}

impl SubscriptionHistoryResponse {
    pub fn builder() -> SubscriptionHistoryResponseBuilder {
        <SubscriptionHistoryResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionHistoryResponseBuilder {
    currency: Option<String>,
    timezone: Option<String>,
    changes: Option<Vec<SubscriptionHistoryResponseChangesItem>>,
}

impl SubscriptionHistoryResponseBuilder {
    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn timezone(mut self, value: impl Into<String>) -> Self {
        self.timezone = Some(value.into());
        self
    }

    pub fn changes(mut self, value: Vec<SubscriptionHistoryResponseChangesItem>) -> Self {
        self.changes = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SubscriptionHistoryResponse`].
    pub fn build(self) -> Result<SubscriptionHistoryResponse, BuildError> {
        Ok(SubscriptionHistoryResponse {
            currency: self.currency,
            timezone: self.timezone,
            changes: self.changes,
        })
    }
}
