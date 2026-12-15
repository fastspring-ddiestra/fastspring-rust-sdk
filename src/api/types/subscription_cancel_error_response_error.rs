pub use crate::prelude::*;

/// Details about the error that occurred during the cancellation attempt.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubscriptionCancelErrorResponseError {
    /// A message describing why the cancellation failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
}

impl SubscriptionCancelErrorResponseError {
    pub fn builder() -> SubscriptionCancelErrorResponseErrorBuilder {
        <SubscriptionCancelErrorResponseErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionCancelErrorResponseErrorBuilder {
    subscription: Option<String>,
}

impl SubscriptionCancelErrorResponseErrorBuilder {
    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubscriptionCancelErrorResponseError`].
    pub fn build(self) -> Result<SubscriptionCancelErrorResponseError, BuildError> {
        Ok(SubscriptionCancelErrorResponseError {
            subscription: self.subscription,
        })
    }
}
