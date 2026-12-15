pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ChargeSubscriptionErrorResponseSubscriptionsItemError {
    /// Description of the error encountered during the subscription charge attempt. New cases: "Last transaction was hard decline. Retry is blocked until payment method updated." when the buyer has had a hard decline on the last rebill attempt and hasn't updated their payment method, and "Max retries reached." when the buyer has had repeated soft failures over the max retry limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
}

impl ChargeSubscriptionErrorResponseSubscriptionsItemError {
    pub fn builder() -> ChargeSubscriptionErrorResponseSubscriptionsItemErrorBuilder {
        <ChargeSubscriptionErrorResponseSubscriptionsItemErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChargeSubscriptionErrorResponseSubscriptionsItemErrorBuilder {
    subscription: Option<String>,
}

impl ChargeSubscriptionErrorResponseSubscriptionsItemErrorBuilder {
    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ChargeSubscriptionErrorResponseSubscriptionsItemError`].
    pub fn build(
        self,
    ) -> Result<ChargeSubscriptionErrorResponseSubscriptionsItemError, BuildError> {
        Ok(ChargeSubscriptionErrorResponseSubscriptionsItemError {
            subscription: self.subscription,
        })
    }
}
