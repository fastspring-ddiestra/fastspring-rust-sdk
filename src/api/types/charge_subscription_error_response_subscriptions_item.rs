pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ChargeSubscriptionErrorResponseSubscriptionsItem {
    /// Unique identifier of the subscription that failed to charge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// The action performed on the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The result of the subscription charge attempt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ChargeSubscriptionErrorResponseSubscriptionsItemError>,
}

impl ChargeSubscriptionErrorResponseSubscriptionsItem {
    pub fn builder() -> ChargeSubscriptionErrorResponseSubscriptionsItemBuilder {
        <ChargeSubscriptionErrorResponseSubscriptionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChargeSubscriptionErrorResponseSubscriptionsItemBuilder {
    subscription: Option<String>,
    action: Option<String>,
    result: Option<String>,
    error: Option<ChargeSubscriptionErrorResponseSubscriptionsItemError>,
}

impl ChargeSubscriptionErrorResponseSubscriptionsItemBuilder {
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

    pub fn error(mut self, value: ChargeSubscriptionErrorResponseSubscriptionsItemError) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChargeSubscriptionErrorResponseSubscriptionsItem`].
    pub fn build(self) -> Result<ChargeSubscriptionErrorResponseSubscriptionsItem, BuildError> {
        Ok(ChargeSubscriptionErrorResponseSubscriptionsItem {
            subscription: self.subscription,
            action: self.action,
            result: self.result,
            error: self.error,
        })
    }
}
