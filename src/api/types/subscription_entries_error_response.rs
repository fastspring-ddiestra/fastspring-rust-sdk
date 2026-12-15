pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubscriptionEntriesErrorResponse {
    /// Descriptive error message explaining the issue.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// List of parameters related to the error. Typically empty in this scenario.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<Vec<String>>,
}

impl SubscriptionEntriesErrorResponse {
    pub fn builder() -> SubscriptionEntriesErrorResponseBuilder {
        <SubscriptionEntriesErrorResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionEntriesErrorResponseBuilder {
    message: Option<String>,
    params: Option<Vec<String>>,
}

impl SubscriptionEntriesErrorResponseBuilder {
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn params(mut self, value: Vec<String>) -> Self {
        self.params = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SubscriptionEntriesErrorResponse`].
    pub fn build(self) -> Result<SubscriptionEntriesErrorResponse, BuildError> {
        Ok(SubscriptionEntriesErrorResponse {
            message: self.message,
            params: self.params,
        })
    }
}
