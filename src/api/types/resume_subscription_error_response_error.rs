pub use crate::prelude::*;

/// Details about the error that occurred.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ResumeSubscriptionErrorResponseError {
    /// Error message specific to the pause subscription action.
    #[serde(rename = "subscriptions.resume")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriptions_resume: Option<String>,
}

impl ResumeSubscriptionErrorResponseError {
    pub fn builder() -> ResumeSubscriptionErrorResponseErrorBuilder {
        <ResumeSubscriptionErrorResponseErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResumeSubscriptionErrorResponseErrorBuilder {
    subscriptions_resume: Option<String>,
}

impl ResumeSubscriptionErrorResponseErrorBuilder {
    pub fn subscriptions_resume(mut self, value: impl Into<String>) -> Self {
        self.subscriptions_resume = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ResumeSubscriptionErrorResponseError`].
    pub fn build(self) -> Result<ResumeSubscriptionErrorResponseError, BuildError> {
        Ok(ResumeSubscriptionErrorResponseError {
            subscriptions_resume: self.subscriptions_resume,
        })
    }
}
