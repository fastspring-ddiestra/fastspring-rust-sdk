pub use crate::prelude::*;

/// Error response returned when the request fails.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ErrorResponse {
    /// The action that was attempted
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Result status
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// Map of field names to error messages
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<HashMap<String, String>>,
}

impl ErrorResponse {
    pub fn builder() -> ErrorResponseBuilder {
        <ErrorResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ErrorResponseBuilder {
    action: Option<String>,
    result: Option<String>,
    error: Option<HashMap<String, String>>,
}

impl ErrorResponseBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn error(mut self, value: HashMap<String, String>) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ErrorResponse`].
    pub fn build(self) -> Result<ErrorResponse, BuildError> {
        Ok(ErrorResponse {
            action: self.action,
            result: self.result,
            error: self.error,
        })
    }
}
