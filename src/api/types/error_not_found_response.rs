pub use crate::prelude::*;

/// Standard error response for a 404 Not Found status.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ErrorNotFoundResponse {
    /// Status identifier for the error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Time when the error occurred (ISO 8601 format).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub timestamp: Option<DateTime<FixedOffset>>,
    /// Unique trace ID for debugging and request tracking.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Summary of the error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Additional details about the error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
}

impl ErrorNotFoundResponse {
    pub fn builder() -> ErrorNotFoundResponseBuilder {
        <ErrorNotFoundResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ErrorNotFoundResponseBuilder {
    status: Option<String>,
    timestamp: Option<DateTime<FixedOffset>>,
    id: Option<String>,
    message: Option<String>,
    details: Option<String>,
}

impl ErrorNotFoundResponseBuilder {
    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn timestamp(mut self, value: DateTime<FixedOffset>) -> Self {
        self.timestamp = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn details(mut self, value: impl Into<String>) -> Self {
        self.details = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ErrorNotFoundResponse`].
    pub fn build(self) -> Result<ErrorNotFoundResponse, BuildError> {
        Ok(ErrorNotFoundResponse {
            status: self.status,
            timestamp: self.timestamp,
            id: self.id,
            message: self.message,
            details: self.details,
        })
    }
}
