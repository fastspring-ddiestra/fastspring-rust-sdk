pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EstimateSubscriptionErrorResponse400Error {
    /// Detailed error message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl EstimateSubscriptionErrorResponse400Error {
    pub fn builder() -> EstimateSubscriptionErrorResponse400ErrorBuilder {
        <EstimateSubscriptionErrorResponse400ErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EstimateSubscriptionErrorResponse400ErrorBuilder {
    message: Option<String>,
}

impl EstimateSubscriptionErrorResponse400ErrorBuilder {
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EstimateSubscriptionErrorResponse400Error`].
    pub fn build(self) -> Result<EstimateSubscriptionErrorResponse400Error, BuildError> {
        Ok(EstimateSubscriptionErrorResponse400Error {
            message: self.message,
        })
    }
}
