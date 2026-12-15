pub use crate::prelude::*;

/// Schema for an error response when a subscription-related action fails.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RetrieveSubscriptionErrorResponse400 {
    /// The API action performed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The unique identifier for the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// The outcome of the API request. Will be 'error' for an error response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// Details of the error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<RetrieveSubscriptionErrorResponse400Error>,
    /// An array of related subscription responses, including individual results and errors.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriptions: Option<Vec<RetrieveSubscriptionErrorResponse400SubscriptionsItem>>,
}

impl RetrieveSubscriptionErrorResponse400 {
    pub fn builder() -> RetrieveSubscriptionErrorResponse400Builder {
        <RetrieveSubscriptionErrorResponse400Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrieveSubscriptionErrorResponse400Builder {
    action: Option<String>,
    subscription: Option<String>,
    result: Option<String>,
    error: Option<RetrieveSubscriptionErrorResponse400Error>,
    subscriptions: Option<Vec<RetrieveSubscriptionErrorResponse400SubscriptionsItem>>,
}

impl RetrieveSubscriptionErrorResponse400Builder {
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

    pub fn error(mut self, value: RetrieveSubscriptionErrorResponse400Error) -> Self {
        self.error = Some(value);
        self
    }

    pub fn subscriptions(
        mut self,
        value: Vec<RetrieveSubscriptionErrorResponse400SubscriptionsItem>,
    ) -> Self {
        self.subscriptions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RetrieveSubscriptionErrorResponse400`].
    pub fn build(self) -> Result<RetrieveSubscriptionErrorResponse400, BuildError> {
        Ok(RetrieveSubscriptionErrorResponse400 {
            action: self.action,
            subscription: self.subscription,
            result: self.result,
            error: self.error,
            subscriptions: self.subscriptions,
        })
    }
}
