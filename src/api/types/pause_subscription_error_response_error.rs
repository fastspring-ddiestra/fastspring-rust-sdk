pub use crate::prelude::*;

/// Details about the error that occurred.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PauseSubscriptionErrorResponseError {
    /// Error message specific to the pause subscription action.
    #[serde(rename = "subscriptions.pause")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriptions_pause: Option<String>,
}

impl PauseSubscriptionErrorResponseError {
    pub fn builder() -> PauseSubscriptionErrorResponseErrorBuilder {
        <PauseSubscriptionErrorResponseErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PauseSubscriptionErrorResponseErrorBuilder {
    subscriptions_pause: Option<String>,
}

impl PauseSubscriptionErrorResponseErrorBuilder {
    pub fn subscriptions_pause(mut self, value: impl Into<String>) -> Self {
        self.subscriptions_pause = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PauseSubscriptionErrorResponseError`].
    pub fn build(self) -> Result<PauseSubscriptionErrorResponseError, BuildError> {
        Ok(PauseSubscriptionErrorResponseError {
            subscriptions_pause: self.subscriptions_pause,
        })
    }
}
