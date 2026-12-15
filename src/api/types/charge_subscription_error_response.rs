pub use crate::prelude::*;

/// Error response schema returned when a subscription is rejected outright and cannot be charged. This is now limited to two cases: a hard decline on the last rebill attempt with no payment method update since, or a subscription that has exceeded its max retry limit. Routine payment failures (insufficient funds, soft decline, etc.) no longer return this response — see `ChargeSubscriptionResponse` (200) instead.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ChargeSubscriptionErrorResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriptions: Option<Vec<ChargeSubscriptionErrorResponseSubscriptionsItem>>,
}

impl ChargeSubscriptionErrorResponse {
    pub fn builder() -> ChargeSubscriptionErrorResponseBuilder {
        <ChargeSubscriptionErrorResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChargeSubscriptionErrorResponseBuilder {
    subscriptions: Option<Vec<ChargeSubscriptionErrorResponseSubscriptionsItem>>,
}

impl ChargeSubscriptionErrorResponseBuilder {
    pub fn subscriptions(
        mut self,
        value: Vec<ChargeSubscriptionErrorResponseSubscriptionsItem>,
    ) -> Self {
        self.subscriptions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChargeSubscriptionErrorResponse`].
    pub fn build(self) -> Result<ChargeSubscriptionErrorResponse, BuildError> {
        Ok(ChargeSubscriptionErrorResponse {
            subscriptions: self.subscriptions,
        })
    }
}
