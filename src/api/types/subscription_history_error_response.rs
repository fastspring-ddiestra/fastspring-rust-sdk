pub use crate::prelude::*;

/// Error response when a subscription history cannot be retrieved.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubscriptionHistoryErrorResponse {
    /// Array containing details of the subscription and error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriptions: Option<Vec<SubscriptionHistoryErrorResponseSubscriptionsItem>>,
}

impl SubscriptionHistoryErrorResponse {
    pub fn builder() -> SubscriptionHistoryErrorResponseBuilder {
        <SubscriptionHistoryErrorResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionHistoryErrorResponseBuilder {
    subscriptions: Option<Vec<SubscriptionHistoryErrorResponseSubscriptionsItem>>,
}

impl SubscriptionHistoryErrorResponseBuilder {
    pub fn subscriptions(
        mut self,
        value: Vec<SubscriptionHistoryErrorResponseSubscriptionsItem>,
    ) -> Self {
        self.subscriptions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SubscriptionHistoryErrorResponse`].
    pub fn build(self) -> Result<SubscriptionHistoryErrorResponse, BuildError> {
        Ok(SubscriptionHistoryErrorResponse {
            subscriptions: self.subscriptions,
        })
    }
}
