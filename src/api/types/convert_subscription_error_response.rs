pub use crate::prelude::*;

/// Error response when a subscription can't be converted (not found, not canceled or deactivated, or payment already collected).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ConvertSubscriptionErrorResponse {
    /// Action being performed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Result of the action.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// Details about the error encountered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ConvertSubscriptionErrorResponseError>,
}

impl ConvertSubscriptionErrorResponse {
    pub fn builder() -> ConvertSubscriptionErrorResponseBuilder {
        <ConvertSubscriptionErrorResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConvertSubscriptionErrorResponseBuilder {
    action: Option<String>,
    result: Option<String>,
    error: Option<ConvertSubscriptionErrorResponseError>,
}

impl ConvertSubscriptionErrorResponseBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn error(mut self, value: ConvertSubscriptionErrorResponseError) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ConvertSubscriptionErrorResponse`].
    pub fn build(self) -> Result<ConvertSubscriptionErrorResponse, BuildError> {
        Ok(ConvertSubscriptionErrorResponse {
            action: self.action,
            result: self.result,
            error: self.error,
        })
    }
}
