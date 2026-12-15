pub use crate::prelude::*;

/// Response schema for successfully canceling a subscription.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CancelSubscriptionResponse {
    /// A list of subscription cancellation details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriptions: Option<Vec<CancelSubscriptionResponseSubscriptionsItem>>,
}

impl CancelSubscriptionResponse {
    pub fn builder() -> CancelSubscriptionResponseBuilder {
        <CancelSubscriptionResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CancelSubscriptionResponseBuilder {
    subscriptions: Option<Vec<CancelSubscriptionResponseSubscriptionsItem>>,
}

impl CancelSubscriptionResponseBuilder {
    pub fn subscriptions(
        mut self,
        value: Vec<CancelSubscriptionResponseSubscriptionsItem>,
    ) -> Self {
        self.subscriptions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CancelSubscriptionResponse`].
    pub fn build(self) -> Result<CancelSubscriptionResponse, BuildError> {
        Ok(CancelSubscriptionResponse {
            subscriptions: self.subscriptions,
        })
    }
}
