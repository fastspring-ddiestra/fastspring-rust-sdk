pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RetrieveSubscriptionErrorResponse400SubscriptionsItem {
    /// The API action performed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The unique identifier for the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// The outcome of the API request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// Details of the error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<RetrieveSubscriptionErrorResponse400SubscriptionsItemError>,
}

impl RetrieveSubscriptionErrorResponse400SubscriptionsItem {
    pub fn builder() -> RetrieveSubscriptionErrorResponse400SubscriptionsItemBuilder {
        <RetrieveSubscriptionErrorResponse400SubscriptionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrieveSubscriptionErrorResponse400SubscriptionsItemBuilder {
    action: Option<String>,
    subscription: Option<String>,
    result: Option<String>,
    error: Option<RetrieveSubscriptionErrorResponse400SubscriptionsItemError>,
}

impl RetrieveSubscriptionErrorResponse400SubscriptionsItemBuilder {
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

    pub fn error(
        mut self,
        value: RetrieveSubscriptionErrorResponse400SubscriptionsItemError,
    ) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RetrieveSubscriptionErrorResponse400SubscriptionsItem`].
    pub fn build(
        self,
    ) -> Result<RetrieveSubscriptionErrorResponse400SubscriptionsItem, BuildError> {
        Ok(RetrieveSubscriptionErrorResponse400SubscriptionsItem {
            action: self.action,
            subscription: self.subscription,
            result: self.result,
            error: self.error,
        })
    }
}
