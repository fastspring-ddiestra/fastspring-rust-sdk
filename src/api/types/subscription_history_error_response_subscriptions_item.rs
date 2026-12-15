pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubscriptionHistoryErrorResponseSubscriptionsItem {
    /// Action being performed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The unique identifier of the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// Result of the action.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// Details about the error encountered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<SubscriptionHistoryErrorResponseSubscriptionsItemError>,
}

impl SubscriptionHistoryErrorResponseSubscriptionsItem {
    pub fn builder() -> SubscriptionHistoryErrorResponseSubscriptionsItemBuilder {
        <SubscriptionHistoryErrorResponseSubscriptionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionHistoryErrorResponseSubscriptionsItemBuilder {
    action: Option<String>,
    subscription: Option<String>,
    result: Option<String>,
    error: Option<SubscriptionHistoryErrorResponseSubscriptionsItemError>,
}

impl SubscriptionHistoryErrorResponseSubscriptionsItemBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn error(mut self, value: SubscriptionHistoryErrorResponseSubscriptionsItemError) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SubscriptionHistoryErrorResponseSubscriptionsItem`].
    pub fn build(self) -> Result<SubscriptionHistoryErrorResponseSubscriptionsItem, BuildError> {
        Ok(SubscriptionHistoryErrorResponseSubscriptionsItem {
            action: self.action,
            subscription: self.subscription,
            result: self.result,
            error: self.error,
        })
    }
}
