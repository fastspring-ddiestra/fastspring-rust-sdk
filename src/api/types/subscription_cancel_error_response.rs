pub use crate::prelude::*;

/// Response schema for errors that occur during subscription cancellation.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubscriptionCancelErrorResponse {
    /// The unique identifier of the subscription for which the cancellation failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// The action attempted on the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The result of the cancellation attempt (e.g., success or error).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// Details about the error that occurred during the cancellation attempt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<SubscriptionCancelErrorResponseError>,
}

impl SubscriptionCancelErrorResponse {
    pub fn builder() -> SubscriptionCancelErrorResponseBuilder {
        <SubscriptionCancelErrorResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionCancelErrorResponseBuilder {
    subscription: Option<String>,
    action: Option<String>,
    result: Option<String>,
    error: Option<SubscriptionCancelErrorResponseError>,
}

impl SubscriptionCancelErrorResponseBuilder {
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

    pub fn error(mut self, value: SubscriptionCancelErrorResponseError) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SubscriptionCancelErrorResponse`].
    pub fn build(self) -> Result<SubscriptionCancelErrorResponse, BuildError> {
        Ok(SubscriptionCancelErrorResponse {
            subscription: self.subscription,
            action: self.action,
            result: self.result,
            error: self.error,
        })
    }
}
