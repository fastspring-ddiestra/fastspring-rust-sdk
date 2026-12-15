pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TransferSubscriptionsRequestTargetAccount {
    /// Email address for the target account owner.
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub account: TransferSubscriptionsRequestTargetAccountAccount,
}

impl TransferSubscriptionsRequestTargetAccount {
    pub fn builder() -> TransferSubscriptionsRequestTargetAccountBuilder {
        <TransferSubscriptionsRequestTargetAccountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TransferSubscriptionsRequestTargetAccountBuilder {
    email: Option<String>,
    account: Option<TransferSubscriptionsRequestTargetAccountAccount>,
}

impl TransferSubscriptionsRequestTargetAccountBuilder {
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn account(mut self, value: TransferSubscriptionsRequestTargetAccountAccount) -> Self {
        self.account = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TransferSubscriptionsRequestTargetAccount`].
    /// This method will fail if any of the following fields are not set:
    /// - [`email`](TransferSubscriptionsRequestTargetAccountBuilder::email)
    /// - [`account`](TransferSubscriptionsRequestTargetAccountBuilder::account)
    pub fn build(self) -> Result<TransferSubscriptionsRequestTargetAccount, BuildError> {
        Ok(TransferSubscriptionsRequestTargetAccount {
            email: self
                .email
                .ok_or_else(|| BuildError::missing_field("email"))?,
            account: self
                .account
                .ok_or_else(|| BuildError::missing_field("account"))?,
        })
    }
}
