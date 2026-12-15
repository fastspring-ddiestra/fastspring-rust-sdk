pub use crate::prelude::*;

/// Details of the error.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RetrieveSubscriptionErrorResponse400SubscriptionsItemError {
    /// Error message related to the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
}

impl RetrieveSubscriptionErrorResponse400SubscriptionsItemError {
    pub fn builder() -> RetrieveSubscriptionErrorResponse400SubscriptionsItemErrorBuilder {
        <RetrieveSubscriptionErrorResponse400SubscriptionsItemErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrieveSubscriptionErrorResponse400SubscriptionsItemErrorBuilder {
    subscription: Option<String>,
}

impl RetrieveSubscriptionErrorResponse400SubscriptionsItemErrorBuilder {
    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RetrieveSubscriptionErrorResponse400SubscriptionsItemError`].
    pub fn build(
        self,
    ) -> Result<RetrieveSubscriptionErrorResponse400SubscriptionsItemError, BuildError> {
        Ok(RetrieveSubscriptionErrorResponse400SubscriptionsItemError {
            subscription: self.subscription,
        })
    }
}
