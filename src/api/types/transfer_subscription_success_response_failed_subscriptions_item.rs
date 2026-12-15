pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TransferSubscriptionSuccessResponseFailedSubscriptionsItem {
    /// The ID of the subscription that could not be transferred.
    #[serde(rename = "subscriptionId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_id: Option<String>,
    /// Human-readable explanation of why the transfer failed.
    #[serde(rename = "errorMessage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    /// Machine-readable code categorizing the failure reason.
    #[serde(rename = "errorCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
}

impl TransferSubscriptionSuccessResponseFailedSubscriptionsItem {
    pub fn builder() -> TransferSubscriptionSuccessResponseFailedSubscriptionsItemBuilder {
        <TransferSubscriptionSuccessResponseFailedSubscriptionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TransferSubscriptionSuccessResponseFailedSubscriptionsItemBuilder {
    subscription_id: Option<String>,
    error_message: Option<String>,
    error_code: Option<String>,
}

impl TransferSubscriptionSuccessResponseFailedSubscriptionsItemBuilder {
    pub fn subscription_id(mut self, value: impl Into<String>) -> Self {
        self.subscription_id = Some(value.into());
        self
    }

    pub fn error_message(mut self, value: impl Into<String>) -> Self {
        self.error_message = Some(value.into());
        self
    }

    pub fn error_code(mut self, value: impl Into<String>) -> Self {
        self.error_code = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TransferSubscriptionSuccessResponseFailedSubscriptionsItem`].
    pub fn build(
        self,
    ) -> Result<TransferSubscriptionSuccessResponseFailedSubscriptionsItem, BuildError> {
        Ok(TransferSubscriptionSuccessResponseFailedSubscriptionsItem {
            subscription_id: self.subscription_id,
            error_message: self.error_message,
            error_code: self.error_code,
        })
    }
}
