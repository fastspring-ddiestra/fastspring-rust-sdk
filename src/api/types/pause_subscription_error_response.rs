pub use crate::prelude::*;

/// Error response schema when pausing a subscription fails.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PauseSubscriptionErrorResponse {
    /// The action that was attempted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The result of the action, indicating an error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// Details about the error that occurred.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<PauseSubscriptionErrorResponseError>,
}

impl PauseSubscriptionErrorResponse {
    pub fn builder() -> PauseSubscriptionErrorResponseBuilder {
        <PauseSubscriptionErrorResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PauseSubscriptionErrorResponseBuilder {
    action: Option<String>,
    result: Option<String>,
    error: Option<PauseSubscriptionErrorResponseError>,
}

impl PauseSubscriptionErrorResponseBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn error(mut self, value: PauseSubscriptionErrorResponseError) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PauseSubscriptionErrorResponse`].
    pub fn build(self) -> Result<PauseSubscriptionErrorResponse, BuildError> {
        Ok(PauseSubscriptionErrorResponse {
            action: self.action,
            result: self.result,
            error: self.error,
        })
    }
}
