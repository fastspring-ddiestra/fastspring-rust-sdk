pub use crate::prelude::*;

/// Comprehensive schema for the response returned by the "Update a Subscription" endpoint.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateSubscriptionResponse {
    /// List of subscription updates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriptions: Option<Vec<UpdateSubscriptionResponseSubscriptionsItem>>,
}

impl UpdateSubscriptionResponse {
    pub fn builder() -> UpdateSubscriptionResponseBuilder {
        <UpdateSubscriptionResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSubscriptionResponseBuilder {
    subscriptions: Option<Vec<UpdateSubscriptionResponseSubscriptionsItem>>,
}

impl UpdateSubscriptionResponseBuilder {
    pub fn subscriptions(
        mut self,
        value: Vec<UpdateSubscriptionResponseSubscriptionsItem>,
    ) -> Self {
        self.subscriptions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateSubscriptionResponse`].
    pub fn build(self) -> Result<UpdateSubscriptionResponse, BuildError> {
        Ok(UpdateSubscriptionResponse {
            subscriptions: self.subscriptions,
        })
    }
}
