pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CancelSubscriptionResponseSubscriptionsItem {
    /// The unique identifier of the subscription that was canceled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// The action performed on the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The result of the cancellation request (e.g., success or error).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

impl CancelSubscriptionResponseSubscriptionsItem {
    pub fn builder() -> CancelSubscriptionResponseSubscriptionsItemBuilder {
        <CancelSubscriptionResponseSubscriptionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CancelSubscriptionResponseSubscriptionsItemBuilder {
    subscription: Option<String>,
    action: Option<String>,
    result: Option<String>,
}

impl CancelSubscriptionResponseSubscriptionsItemBuilder {
    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CancelSubscriptionResponseSubscriptionsItem`].
    pub fn build(self) -> Result<CancelSubscriptionResponseSubscriptionsItem, BuildError> {
        Ok(CancelSubscriptionResponseSubscriptionsItem {
            subscription: self.subscription,
            action: self.action,
            result: self.result,
        })
    }
}
