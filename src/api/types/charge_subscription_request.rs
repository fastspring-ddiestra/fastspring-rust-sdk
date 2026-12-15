pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ChargeSubscriptionRequest {
    /// List of subscriptions to charge.
    #[serde(default)]
    pub subscriptions: Vec<ChargeSubscriptionRequestSubscriptionsItem>,
}

impl ChargeSubscriptionRequest {
    pub fn builder() -> ChargeSubscriptionRequestBuilder {
        <ChargeSubscriptionRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChargeSubscriptionRequestBuilder {
    subscriptions: Option<Vec<ChargeSubscriptionRequestSubscriptionsItem>>,
}

impl ChargeSubscriptionRequestBuilder {
    pub fn subscriptions(mut self, value: Vec<ChargeSubscriptionRequestSubscriptionsItem>) -> Self {
        self.subscriptions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChargeSubscriptionRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`subscriptions`](ChargeSubscriptionRequestBuilder::subscriptions)
    pub fn build(self) -> Result<ChargeSubscriptionRequest, BuildError> {
        Ok(ChargeSubscriptionRequest {
            subscriptions: self
                .subscriptions
                .ok_or_else(|| BuildError::missing_field("subscriptions"))?,
        })
    }
}
