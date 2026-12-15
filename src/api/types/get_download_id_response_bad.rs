pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetDownloadIdResponseBad {
    /// HTTP status code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Timestamp indicating when the error occurred.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
    /// A unique identifier for this particular error instance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// An error message describing the issue.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Additional details or context about the error, if available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<GetDownloadIdResponseBadErrorsItem>>,
}

impl GetDownloadIdResponseBad {
    pub fn builder() -> GetDownloadIdResponseBadBuilder {
        <GetDownloadIdResponseBadBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetDownloadIdResponseBadBuilder {
    status: Option<String>,
    timestamp: Option<String>,
    id: Option<String>,
    message: Option<String>,
    details: Option<String>,
    errors: Option<Vec<GetDownloadIdResponseBadErrorsItem>>,
}

impl GetDownloadIdResponseBadBuilder {
    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn timestamp(mut self, value: impl Into<String>) -> Self {
        self.timestamp = Some(value.into());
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

    pub fn errors(mut self, value: Vec<GetDownloadIdResponseBadErrorsItem>) -> Self {
        self.errors = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetDownloadIdResponseBad`].
    pub fn build(self) -> Result<GetDownloadIdResponseBad, BuildError> {
        Ok(GetDownloadIdResponseBad {
            status: self.status,
            timestamp: self.timestamp,
            id: self.id,
            message: self.message,
            details: self.details,
            errors: self.errors,
        })
    }
}
