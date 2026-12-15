pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PauseSubscriptionRequest {
    /// Number of periods the subscription should be paused.
    #[serde(rename = "pausePeriodCount")]
    #[serde(default)]
    pub pause_period_count: i64,
}

impl PauseSubscriptionRequest {
    pub fn builder() -> PauseSubscriptionRequestBuilder {
        <PauseSubscriptionRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PauseSubscriptionRequestBuilder {
    pause_period_count: Option<i64>,
}

impl PauseSubscriptionRequestBuilder {
    pub fn pause_period_count(mut self, value: i64) -> Self {
        self.pause_period_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PauseSubscriptionRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`pause_period_count`](PauseSubscriptionRequestBuilder::pause_period_count)
    pub fn build(self) -> Result<PauseSubscriptionRequest, BuildError> {
        Ok(PauseSubscriptionRequest {
            pause_period_count: self
                .pause_period_count
                .ok_or_else(|| BuildError::missing_field("pause_period_count"))?,
        })
    }
}
