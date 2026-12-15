pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TransferSubscriptionSuccessResponse {
    /// HTTP status code indicating the result of the transfer operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Unique identifier of the site where the subscriptions reside.
    #[serde(rename = "siteId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site_id: Option<String>,
    /// Unique identifier of the account from which subscriptions were transferred.
    #[serde(rename = "sourceAccountId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_account_id: Option<String>,
    /// Unique identifier of the account to which subscriptions were transferred.
    #[serde(rename = "targetAccountId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_account_id: Option<String>,
    /// List of subscription IDs that were successfully transferred.
    #[serde(rename = "transferredSubscriptions")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transferred_subscriptions: Option<Vec<String>>,
    /// Details of any subscriptions that failed to transfer.
    #[serde(rename = "failedSubscriptions")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed_subscriptions:
        Option<Vec<TransferSubscriptionSuccessResponseFailedSubscriptionsItem>>,
    /// List of subscription IDs still associated with the source account after the transfer.
    #[serde(rename = "remainingSubscriptions")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remaining_subscriptions: Option<Vec<String>>,
}

impl TransferSubscriptionSuccessResponse {
    pub fn builder() -> TransferSubscriptionSuccessResponseBuilder {
        <TransferSubscriptionSuccessResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TransferSubscriptionSuccessResponseBuilder {
    status: Option<String>,
    site_id: Option<String>,
    source_account_id: Option<String>,
    target_account_id: Option<String>,
    transferred_subscriptions: Option<Vec<String>>,
    failed_subscriptions: Option<Vec<TransferSubscriptionSuccessResponseFailedSubscriptionsItem>>,
    remaining_subscriptions: Option<Vec<String>>,
}

impl TransferSubscriptionSuccessResponseBuilder {
    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn site_id(mut self, value: impl Into<String>) -> Self {
        self.site_id = Some(value.into());
        self
    }

    pub fn source_account_id(mut self, value: impl Into<String>) -> Self {
        self.source_account_id = Some(value.into());
        self
    }

    pub fn target_account_id(mut self, value: impl Into<String>) -> Self {
        self.target_account_id = Some(value.into());
        self
    }

    pub fn transferred_subscriptions(mut self, value: Vec<String>) -> Self {
        self.transferred_subscriptions = Some(value);
        self
    }

    pub fn failed_subscriptions(
        mut self,
        value: Vec<TransferSubscriptionSuccessResponseFailedSubscriptionsItem>,
    ) -> Self {
        self.failed_subscriptions = Some(value);
        self
    }

    pub fn remaining_subscriptions(mut self, value: Vec<String>) -> Self {
        self.remaining_subscriptions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TransferSubscriptionSuccessResponse`].
    pub fn build(self) -> Result<TransferSubscriptionSuccessResponse, BuildError> {
        Ok(TransferSubscriptionSuccessResponse {
            status: self.status,
            site_id: self.site_id,
            source_account_id: self.source_account_id,
            target_account_id: self.target_account_id,
            transferred_subscriptions: self.transferred_subscriptions,
            failed_subscriptions: self.failed_subscriptions,
            remaining_subscriptions: self.remaining_subscriptions,
        })
    }
}
