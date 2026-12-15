pub use crate::prelude::*;

/// Spring Security's default error body, sent by the quote, invoice and data services on authentication failures.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AuthFailureResponse {
    /// When the request was rejected. The invoice service returns epoch milliseconds (for example `1795609058048`); the quote and data services return an ISO 8601 string (for example `2026-11-25T12:17:33.195+00:00`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<AuthFailureResponseTimestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Error message. Only the data service returns it, usually empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

impl AuthFailureResponse {
    pub fn builder() -> AuthFailureResponseBuilder {
        <AuthFailureResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AuthFailureResponseBuilder {
    timestamp: Option<AuthFailureResponseTimestamp>,
    status: Option<i64>,
    error: Option<String>,
    message: Option<String>,
    path: Option<String>,
}

impl AuthFailureResponseBuilder {
    pub fn timestamp(mut self, value: AuthFailureResponseTimestamp) -> Self {
        self.timestamp = Some(value);
        self
    }

    pub fn status(mut self, value: i64) -> Self {
        self.status = Some(value);
        self
    }

    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AuthFailureResponse`].
    pub fn build(self) -> Result<AuthFailureResponse, BuildError> {
        Ok(AuthFailureResponse {
            timestamp: self.timestamp,
            status: self.status,
            error: self.error,
            message: self.message,
            path: self.path,
        })
    }
}
