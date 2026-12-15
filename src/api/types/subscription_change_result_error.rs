pub use crate::prelude::*;

/// Error details if the operation failed for this subscription.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubscriptionChangeResultError {
    /// Error code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Error message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl SubscriptionChangeResultError {
    pub fn builder() -> SubscriptionChangeResultErrorBuilder {
        <SubscriptionChangeResultErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionChangeResultErrorBuilder {
    code: Option<String>,
    message: Option<String>,
}

impl SubscriptionChangeResultErrorBuilder {
    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubscriptionChangeResultError`].
    pub fn build(self) -> Result<SubscriptionChangeResultError, BuildError> {
        Ok(SubscriptionChangeResultError {
            code: self.code,
            message: self.message,
        })
    }
}
