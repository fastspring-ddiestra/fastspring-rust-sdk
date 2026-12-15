pub use crate::prelude::*;

/// Details about the error encountered.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubscriptionHistoryErrorResponseSubscriptionsItemError {
    /// The error message related to the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
}

impl SubscriptionHistoryErrorResponseSubscriptionsItemError {
    pub fn builder() -> SubscriptionHistoryErrorResponseSubscriptionsItemErrorBuilder {
        <SubscriptionHistoryErrorResponseSubscriptionsItemErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionHistoryErrorResponseSubscriptionsItemErrorBuilder {
    subscription: Option<String>,
}

impl SubscriptionHistoryErrorResponseSubscriptionsItemErrorBuilder {
    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubscriptionHistoryErrorResponseSubscriptionsItemError`].
    pub fn build(
        self,
    ) -> Result<SubscriptionHistoryErrorResponseSubscriptionsItemError, BuildError> {
        Ok(SubscriptionHistoryErrorResponseSubscriptionsItemError {
            subscription: self.subscription,
        })
    }
}
