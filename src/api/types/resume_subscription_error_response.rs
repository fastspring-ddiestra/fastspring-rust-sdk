pub use crate::prelude::*;

/// Error response schema when resuming a subscription fails.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ResumeSubscriptionErrorResponse {
    /// The action that was attempted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The result of the action, indicating an error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// Details about the error that occurred.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ResumeSubscriptionErrorResponseError>,
}

impl ResumeSubscriptionErrorResponse {
    pub fn builder() -> ResumeSubscriptionErrorResponseBuilder {
        <ResumeSubscriptionErrorResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResumeSubscriptionErrorResponseBuilder {
    action: Option<String>,
    result: Option<String>,
    error: Option<ResumeSubscriptionErrorResponseError>,
}

impl ResumeSubscriptionErrorResponseBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn error(mut self, value: ResumeSubscriptionErrorResponseError) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ResumeSubscriptionErrorResponse`].
    pub fn build(self) -> Result<ResumeSubscriptionErrorResponse, BuildError> {
        Ok(ResumeSubscriptionErrorResponse {
            action: self.action,
            result: self.result,
            error: self.error,
        })
    }
}
