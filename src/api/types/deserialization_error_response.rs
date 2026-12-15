pub use crate::prelude::*;

/// Returned as a true `400 Bad Request` when the request body contains
/// unknown or unsupported fields.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct DeserializationErrorResponse {
    /// Error category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Additional error context. Currently always returns an empty array.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<Vec<serde_json::Value>>,
}

impl DeserializationErrorResponse {
    pub fn builder() -> DeserializationErrorResponseBuilder {
        <DeserializationErrorResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeserializationErrorResponseBuilder {
    message: Option<String>,
    params: Option<Vec<serde_json::Value>>,
}

impl DeserializationErrorResponseBuilder {
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn params(mut self, value: Vec<serde_json::Value>) -> Self {
        self.params = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DeserializationErrorResponse`].
    pub fn build(self) -> Result<DeserializationErrorResponse, BuildError> {
        Ok(DeserializationErrorResponse {
            message: self.message,
            params: self.params,
        })
    }
}
