pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EstimateSubscriptionErrorResponse404Error {
    /// Detailed error message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
}

impl EstimateSubscriptionErrorResponse404Error {
    pub fn builder() -> EstimateSubscriptionErrorResponse404ErrorBuilder {
        <EstimateSubscriptionErrorResponse404ErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EstimateSubscriptionErrorResponse404ErrorBuilder {
    subscription: Option<String>,
}

impl EstimateSubscriptionErrorResponse404ErrorBuilder {
    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EstimateSubscriptionErrorResponse404Error`].
    pub fn build(self) -> Result<EstimateSubscriptionErrorResponse404Error, BuildError> {
        Ok(EstimateSubscriptionErrorResponse404Error {
            subscription: self.subscription,
        })
    }
}
