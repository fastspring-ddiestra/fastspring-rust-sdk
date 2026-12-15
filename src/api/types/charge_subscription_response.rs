pub use crate::prelude::*;

/// Response schema for the charge request as a whole. Note this schema covers both per-subscription successes and per-subscription payment failures (e.g., insufficient funds, soft decline) — those failures no longer trigger a `400` and instead appear here with `result: error`. Only requests that FastSpring rejects outright (hard decline blocking retry, or max retries exceeded) return a `400` with `ChargeSubscriptionErrorResponse` instead.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ChargeSubscriptionResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriptions: Option<Vec<ChargeSubscriptionResponseSubscriptionsItem>>,
}

impl ChargeSubscriptionResponse {
    pub fn builder() -> ChargeSubscriptionResponseBuilder {
        <ChargeSubscriptionResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChargeSubscriptionResponseBuilder {
    subscriptions: Option<Vec<ChargeSubscriptionResponseSubscriptionsItem>>,
}

impl ChargeSubscriptionResponseBuilder {
    pub fn subscriptions(
        mut self,
        value: Vec<ChargeSubscriptionResponseSubscriptionsItem>,
    ) -> Self {
        self.subscriptions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChargeSubscriptionResponse`].
    pub fn build(self) -> Result<ChargeSubscriptionResponse, BuildError> {
        Ok(ChargeSubscriptionResponse {
            subscriptions: self.subscriptions,
        })
    }
}
