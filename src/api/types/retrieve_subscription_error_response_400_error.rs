pub use crate::prelude::*;

/// Details of the error.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RetrieveSubscriptionErrorResponse400Error {
    /// Error message related to the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
}

impl RetrieveSubscriptionErrorResponse400Error {
    pub fn builder() -> RetrieveSubscriptionErrorResponse400ErrorBuilder {
        <RetrieveSubscriptionErrorResponse400ErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrieveSubscriptionErrorResponse400ErrorBuilder {
    subscription: Option<String>,
}

impl RetrieveSubscriptionErrorResponse400ErrorBuilder {
    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RetrieveSubscriptionErrorResponse400Error`].
    pub fn build(self) -> Result<RetrieveSubscriptionErrorResponse400Error, BuildError> {
        Ok(RetrieveSubscriptionErrorResponse400Error {
            subscription: self.subscription,
        })
    }
}
