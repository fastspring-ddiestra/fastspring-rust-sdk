pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EstimateSubscriptionErrorResponse404 {
    /// The action performed by the API call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The subscription ID relevant to the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// The outcome of the API request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<EstimateSubscriptionErrorResponse404Error>,
}

impl EstimateSubscriptionErrorResponse404 {
    pub fn builder() -> EstimateSubscriptionErrorResponse404Builder {
        <EstimateSubscriptionErrorResponse404Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EstimateSubscriptionErrorResponse404Builder {
    status: Option<String>,
    subscription: Option<String>,
    result: Option<String>,
    error: Option<EstimateSubscriptionErrorResponse404Error>,
}

impl EstimateSubscriptionErrorResponse404Builder {
    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn error(mut self, value: EstimateSubscriptionErrorResponse404Error) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EstimateSubscriptionErrorResponse404`].
    pub fn build(self) -> Result<EstimateSubscriptionErrorResponse404, BuildError> {
        Ok(EstimateSubscriptionErrorResponse404 {
            status: self.status,
            subscription: self.subscription,
            result: self.result,
            error: self.error,
        })
    }
}
