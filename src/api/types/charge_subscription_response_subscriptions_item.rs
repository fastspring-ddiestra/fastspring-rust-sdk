pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ChargeSubscriptionResponseSubscriptionsItem {
    /// Identifier of the charged subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// Action performed (e.g., subscription.charge).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Result of the charge attempt for this subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<ChargeSubscriptionResponseSubscriptionsItemResult>,
    /// Present only when `result` is `error`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ChargeSubscriptionResponseSubscriptionsItemError>,
}

impl ChargeSubscriptionResponseSubscriptionsItem {
    pub fn builder() -> ChargeSubscriptionResponseSubscriptionsItemBuilder {
        <ChargeSubscriptionResponseSubscriptionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChargeSubscriptionResponseSubscriptionsItemBuilder {
    subscription: Option<String>,
    action: Option<String>,
    result: Option<ChargeSubscriptionResponseSubscriptionsItemResult>,
    error: Option<ChargeSubscriptionResponseSubscriptionsItemError>,
}

impl ChargeSubscriptionResponseSubscriptionsItemBuilder {
    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: ChargeSubscriptionResponseSubscriptionsItemResult) -> Self {
        self.result = Some(value);
        self
    }

    pub fn error(mut self, value: ChargeSubscriptionResponseSubscriptionsItemError) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChargeSubscriptionResponseSubscriptionsItem`].
    pub fn build(self) -> Result<ChargeSubscriptionResponseSubscriptionsItem, BuildError> {
        Ok(ChargeSubscriptionResponseSubscriptionsItem {
            subscription: self.subscription,
            action: self.action,
            result: self.result,
            error: self.error,
        })
    }
}
