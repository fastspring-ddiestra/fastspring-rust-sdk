pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TransferSubscriptionsRequest {
    /// Email address of the user initiating the transfer.
    #[serde(rename = "initiatedBy")]
    #[serde(default)]
    pub initiated_by: String,
    /// Identifier of the account that currently owns the subscriptions to transfer.
    #[serde(rename = "sourceAccountId")]
    #[serde(default)]
    pub source_account_id: String,
    #[serde(rename = "targetAccount")]
    #[serde(default)]
    pub target_account: TransferSubscriptionsRequestTargetAccount,
    /// List of subscription IDs to be transferred.
    #[serde(default)]
    pub subscriptions: Vec<String>,
}

impl TransferSubscriptionsRequest {
    pub fn builder() -> TransferSubscriptionsRequestBuilder {
        <TransferSubscriptionsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TransferSubscriptionsRequestBuilder {
    initiated_by: Option<String>,
    source_account_id: Option<String>,
    target_account: Option<TransferSubscriptionsRequestTargetAccount>,
    subscriptions: Option<Vec<String>>,
}

impl TransferSubscriptionsRequestBuilder {
    pub fn initiated_by(mut self, value: impl Into<String>) -> Self {
        self.initiated_by = Some(value.into());
        self
    }

    pub fn source_account_id(mut self, value: impl Into<String>) -> Self {
        self.source_account_id = Some(value.into());
        self
    }

    pub fn target_account(mut self, value: TransferSubscriptionsRequestTargetAccount) -> Self {
        self.target_account = Some(value);
        self
    }

    pub fn subscriptions(mut self, value: Vec<String>) -> Self {
        self.subscriptions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TransferSubscriptionsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`initiated_by`](TransferSubscriptionsRequestBuilder::initiated_by)
    /// - [`source_account_id`](TransferSubscriptionsRequestBuilder::source_account_id)
    /// - [`target_account`](TransferSubscriptionsRequestBuilder::target_account)
    /// - [`subscriptions`](TransferSubscriptionsRequestBuilder::subscriptions)
    pub fn build(self) -> Result<TransferSubscriptionsRequest, BuildError> {
        Ok(TransferSubscriptionsRequest {
            initiated_by: self
                .initiated_by
                .ok_or_else(|| BuildError::missing_field("initiated_by"))?,
            source_account_id: self
                .source_account_id
                .ok_or_else(|| BuildError::missing_field("source_account_id"))?,
            target_account: self
                .target_account
                .ok_or_else(|| BuildError::missing_field("target_account"))?,
            subscriptions: self
                .subscriptions
                .ok_or_else(|| BuildError::missing_field("subscriptions"))?,
        })
    }
}
