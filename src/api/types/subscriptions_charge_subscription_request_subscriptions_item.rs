pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ChargeSubscriptionRequestSubscriptionsItem {
    /// Unique identifier of the subscription to charge. We recommended a max of 50 subscription IDs in a request body batch.
    #[serde(default)]
    pub subscription: String,
    /// Optional. Simulates the charge outcome instead of performing a real transaction, for testing purposes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub simulate: Option<ChargeSubscriptionRequestSubscriptionsItemSimulate>,
    /// Only used when `simulate` is `failure`. The FastSpringReasonCode to trigger on this simulated renewal, allowing callers to test handling of a specific decline reason.
    #[serde(rename = "reasonCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason_code: Option<String>,
}

impl ChargeSubscriptionRequestSubscriptionsItem {
    pub fn builder() -> ChargeSubscriptionRequestSubscriptionsItemBuilder {
        <ChargeSubscriptionRequestSubscriptionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChargeSubscriptionRequestSubscriptionsItemBuilder {
    subscription: Option<String>,
    simulate: Option<ChargeSubscriptionRequestSubscriptionsItemSimulate>,
    reason_code: Option<String>,
}

impl ChargeSubscriptionRequestSubscriptionsItemBuilder {
    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    pub fn simulate(mut self, value: ChargeSubscriptionRequestSubscriptionsItemSimulate) -> Self {
        self.simulate = Some(value);
        self
    }

    pub fn reason_code(mut self, value: impl Into<String>) -> Self {
        self.reason_code = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ChargeSubscriptionRequestSubscriptionsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`subscription`](ChargeSubscriptionRequestSubscriptionsItemBuilder::subscription)
    pub fn build(self) -> Result<ChargeSubscriptionRequestSubscriptionsItem, BuildError> {
        Ok(ChargeSubscriptionRequestSubscriptionsItem {
            subscription: self
                .subscription
                .ok_or_else(|| BuildError::missing_field("subscription"))?,
            simulate: self.simulate,
            reason_code: self.reason_code,
        })
    }
}
