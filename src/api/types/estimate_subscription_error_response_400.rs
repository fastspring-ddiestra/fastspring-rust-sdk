pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EstimateSubscriptionErrorResponse400 {
    /// The action performed by the API call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The subscription ID relevant to the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// The outcome of the API request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<EstimateSubscriptionErrorResponse400Error>,
}

impl EstimateSubscriptionErrorResponse400 {
    pub fn builder() -> EstimateSubscriptionErrorResponse400Builder {
        <EstimateSubscriptionErrorResponse400Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EstimateSubscriptionErrorResponse400Builder {
    action: Option<String>,
    subscription: Option<String>,
    result: Option<String>,
    error: Option<EstimateSubscriptionErrorResponse400Error>,
}

impl EstimateSubscriptionErrorResponse400Builder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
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

    pub fn error(mut self, value: EstimateSubscriptionErrorResponse400Error) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EstimateSubscriptionErrorResponse400`].
    pub fn build(self) -> Result<EstimateSubscriptionErrorResponse400, BuildError> {
        Ok(EstimateSubscriptionErrorResponse400 {
            action: self.action,
            subscription: self.subscription,
            result: self.result,
            error: self.error,
        })
    }
}
