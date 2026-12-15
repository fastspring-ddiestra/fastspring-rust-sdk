pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TransferSubscriptionsRequestTargetAccountAccount {
    /// First name of the target account owner.
    #[serde(rename = "firstName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// Last name of the target account owner.
    #[serde(rename = "lastName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Company name for the target account owner.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
    /// Phone number for the target account owner.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// Spoken language for the account owner (<a href="https://en.wikipedia.org/wiki/List_of_ISO_639_language_codes">two-letter language code - ISO 639</a>).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(default)]
    pub address: TransferSubscriptionsRequestTargetAccountAccountAddress,
}

impl TransferSubscriptionsRequestTargetAccountAccount {
    pub fn builder() -> TransferSubscriptionsRequestTargetAccountAccountBuilder {
        <TransferSubscriptionsRequestTargetAccountAccountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TransferSubscriptionsRequestTargetAccountAccountBuilder {
    first_name: Option<String>,
    last_name: Option<String>,
    company: Option<String>,
    phone: Option<String>,
    language: Option<String>,
    address: Option<TransferSubscriptionsRequestTargetAccountAccountAddress>,
}

impl TransferSubscriptionsRequestTargetAccountAccountBuilder {
    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.first_name = Some(value.into());
        self
    }

    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }

    pub fn company(mut self, value: impl Into<String>) -> Self {
        self.company = Some(value.into());
        self
    }

    pub fn phone(mut self, value: impl Into<String>) -> Self {
        self.phone = Some(value.into());
        self
    }

    pub fn language(mut self, value: impl Into<String>) -> Self {
        self.language = Some(value.into());
        self
    }

    pub fn address(
        mut self,
        value: TransferSubscriptionsRequestTargetAccountAccountAddress,
    ) -> Self {
        self.address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TransferSubscriptionsRequestTargetAccountAccount`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](TransferSubscriptionsRequestTargetAccountAccountBuilder::address)
    pub fn build(self) -> Result<TransferSubscriptionsRequestTargetAccountAccount, BuildError> {
        Ok(TransferSubscriptionsRequestTargetAccountAccount {
            first_name: self.first_name,
            last_name: self.last_name,
            company: self.company,
            phone: self.phone,
            language: self.language,
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
        })
    }
}
